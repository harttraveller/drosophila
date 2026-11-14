"""The neuron-level handle on the real kernel.

`KernelBrain` is `vocabulary.Brain` with a simulation behind it: one fly on the
MaleCNS graph built for a `Model`. Everything written against the handle (senses,
decoders, `Fly`) runs on it unchanged.

What the kernel cannot do yet is refused with a `NotImplementedError` that names
the part, instead of being silently ignored: separate gains for excitation and
inhibition, gains by class, thresholds by cell type, holding input that reaches a
refractory neuron, and a sign for unpredicted neurons by class majority.
"""

import copy
import hashlib
import json
import math
import re
import time
from collections.abc import Iterable, Mapping
from typing import Any, cast, override

import numpy as np
import numpy.typing as npt

from drosophila import connectome, preset, rs, shiu
from drosophila.literal import ConditionName, KernelName, Side
from drosophila.vocabulary import (
    STEP_MS,
    TICK_MS,
    Brain,
    Condition,
    Model,
    Population,
    SelectorError,
)

type Rows = npt.NDArray[np.int64]

MUTE_MV = -1.0e6
"""A held current that no input can overcome: how a population is muted."""
_SIDE_CODE: dict[Side, str] = {"left": "L", "right": "R"}

_files: dict[str, rs.GraphFile] = {}
"""Graph files already opened, by path: several flies share one."""


def policy_of(model: Model) -> str:
    """
    The MaleCNS build policy for a model, as JSON.

    Raises:
        NotImplementedError: Raised if the model asks for something the kernel
            cannot do.
    """
    unsupported = [
        name
        for name, off in (
            ("excitatory_gain", math.isclose(model.excitatory_gain, 1.0)),
            ("inhibitory_gain", math.isclose(model.inhibitory_gain, 1.0)),
            ("class_gain", not model.class_gain),
            ("threshold_gap_mv", not model.threshold_gap_mv),
            ("refractory_input='hold'", model.refractory_input == "drop"),
            ("signs.unpredicted='class_majority'", isinstance(model.signs.unpredicted, int)),
        )
        if not off
    ]
    if unsupported:
        raise NotImplementedError(
            f"the kernel does not support these parts of the model yet: {', '.join(unsupported)}"
        )
    signs = model.signs
    monoamine: int | str = signs.monoamine or "modulatory"
    table: dict[str, object] = {
        "acetylcholine": signs.acetylcholine,
        "gaba": signs.gaba,
        "glutamate": signs.glutamate,
        "histamine": signs.histamine,
        "dopamine": monoamine,
        "serotonin": monoamine,
        "octopamine": monoamine,
        "unknown": signs.unpredicted,
        "by_type": dict(sorted(signs.by_type.items())),
    }
    # A model that is one of the presets shares the preset's graph file. Any other
    # gets a name made from its content.
    name = "model-" + hashlib.sha256(json.dumps(table).encode()).hexdigest()[:8]
    for known in preset.PRESETS.values():
        if {**json.loads(known.policy())["sign"]["transmitter"], "name": ""} == {
            **table,
            "name": "",
        }:
            name = known.name
    policy = json.loads(
        rs.malecns_policy("shiu", min_contacts=model.graph.min_contacts, self_connections=True)
    )
    policy["neurons"] = model.graph.nodes
    policy["sign"]["transmitter"] = {"name": name, **table}
    return json.dumps(policy, separators=(",", ":"))


def graph_file(policy: str) -> rs.GraphFile:
    """The MaleCNS graph file for a policy, built first if it is not there yet."""
    path = connectome.malecns.graph_path(policy)
    key = str(path)
    if key not in _files:
        if not path.is_file():
            connectome.malecns.build(policy)
        _files[key] = rs.GraphFile.open(path)
    return _files[key]


class KernelBrain(Brain):
    """One fly's nervous system on the kernel.

    Attributes:
        file (rs.GraphFile): The graph file the brain runs on.
        flies (rs.Population): The kernel's population, holding this one fly.
    """

    def __init__(
        self,
        model: Model | None = None,
        dataset: str = "malecns-1.0",
        *,
        seed: int = 0,
        condition: Condition = Condition.INTACT,
        kernel: KernelName = "lazy",
        file: rs.GraphFile | None = None,
    ) -> None:
        """
        Args:
            model (Model | None): The model; the published one if None.
            dataset (str): Only "malecns-1.0" is supported.
            seed (int): Decides every random input. A control graph is made with it too.
            condition (Condition): What this brain is a control for.
            kernel (KernelName): Which kernel runs.
            file (rs.GraphFile | None): A graph file to run on instead of the one
                built for the model, for tests.

        Raises:
            NotImplementedError: Raised if the model or dataset is not supported.
            connectome.MissingSourceError: Raised if the graph has to be built and
                the datasets are not downloaded.
        """
        super().__init__(model, dataset, seed=seed, condition=condition)
        if dataset != "malecns-1.0":
            raise NotImplementedError(f"only malecns-1.0 runs on the kernel, not {dataset}")
        if self.model.driven_refractory not in {"while_driven", "registered", "keep"}:
            raise NotImplementedError(self.model.driven_refractory)
        self.file = file or graph_file(policy_of(self.model))
        name = cast("ConditionName", condition.name.lower())
        graph = rs.control_graph(self.file.graph(), name, seed)
        self.flies = rs.Population(
            graph, [seed], kernel=kernel, model={"weight": self.model.weight_mv}
        )
        self.flies.count_neurons(True)
        neurons = self.file.neuron_count
        if condition is Condition.RECURRENCE_OFF:
            self.flies.set_silenced(0, list(range(neurons)))
        self._dt = self.flies.model["dt"]
        self._columns: dict[str, list[str | None]] = {}
        self._rows: dict[tuple[str, Side | None], Rows] = {}
        self._populations: dict[str, Population] = {}
        self._mv = np.zeros(neurons)
        self._hz = np.zeros(neurons)
        self._registered = np.zeros(neurons, dtype=np.bool_)
        self._base = np.zeros(neurons, dtype=np.int64)
        self._counts: npt.NDArray[np.int64] | None = None
        self.kernel_seconds = 0.0
        """Wall-clock time spent inside the kernel so far, for measuring overhead."""

    # ---- populations ------------------------------------------------------

    def _column(self, name: str) -> list[str | None]:
        if name not in self._columns:
            self._columns[name] = self.file.neuron_text(name)
        return self._columns[name]

    def rows(self, population: Population, side: Side | None = None) -> Rows:
        """
        The graph rows of a population's neurons, ascending.

        Raises:
            SelectorError: Raised if the selector matches nothing, or not the number
                of neurons the population declares.
        """
        key = (population.name, side)
        if key in self._rows:
            return self._rows[key]
        where = {
            column: [accepted] if isinstance(accepted, str) else list(accepted)
            for column, accepted in population.where.items()
        }
        exact = {
            column: [option for option in options if not option.startswith("~")]
            for column, options in where.items()
        }
        if exact == where:
            found = self.file.select(where)
        else:
            # A "~" option is a regular expression that must match in full.
            found = list(range(self.file.neuron_count))
            for column, options in where.items():
                values = self._column(column)
                found = [
                    row
                    for row in found
                    if (value := values[row]) is not None
                    and any(
                        re.fullmatch(option[1:], value)
                        if option.startswith("~")
                        else option == value
                        for option in options
                    )
                ]
        if side is not None:
            sides = self._column("side")
            found = [row for row in found if sides[row] == _SIDE_CODE[side]]
        if not found:
            raise SelectorError(f"{population.name}: selector matches no neurons")
        if side is None and population.count is not None and len(found) != population.count:
            raise SelectorError(
                f"{population.name}: expected {population.count} neurons, found {len(found)}"
            )
        self._rows[key] = np.asarray(found, dtype=np.int64)
        return self._rows[key]

    @override
    def size(self, population: Population, side: Side | None = None) -> int:
        return len(self.rows(population, side))

    # ---- input ------------------------------------------------------------

    @override
    def _hold(self, population: Population, side: Side | None, source: str, value: Any) -> None:
        self._populations[population.name] = population
        super()._hold(population, side, source, value)

    @override
    def pulse(
        self,
        population: Population,
        ms: float,
        *,
        mv: float = 0.0,
        hz: float = 0.0,
        side: Side | None = None,
    ) -> None:
        self._populations[population.name] = population
        super().pulse(population, ms, mv=mv, hz=hz, side=side)

    def _apply(self) -> None:
        """Gives the kernel what is being held: currents add, forced rates combine
        by maximum, and a muted population is held far below threshold."""
        mv = np.zeros_like(self._mv)
        hz = np.zeros_like(self._hz)
        for (_, name, side), value in self._held.items():
            rows = self.rows(self._populations[name], side)
            mv[rows] += value.mv
            hz[rows] = np.maximum(hz[rows], value.hz)
        for name in self._muted:
            rows = self.rows(self._populations[name])
            mv[rows] = MUTE_MV
            hz[rows] = 0.0
        hz = np.clip(hz, 0.0, 1000.0 / self._dt)

        for value in np.unique(mv[mv != self._mv]).tolist():
            self.flies.set_current(
                0, np.flatnonzero((mv == value) & (mv != self._mv)).tolist(), value
            )
        mode = self.model.driven_refractory
        for value in np.unique(hz[hz != self._hz]).tolist():
            neurons = np.flatnonzero((hz == value) & (hz != self._hz)).tolist()
            self.flies.drive(0, neurons, value, exempt=False)
            if mode == "while_driven":
                self.flies.set_exempt(0, neurons, value > 0.0)
        if mode == "registered":
            # The published rule: once an input neuron, never refractory again.
            fresh = np.flatnonzero((hz > 0.0) & ~self._registered)
            self.flies.set_exempt(0, fresh.tolist(), True)
            self._registered[fresh] = True
        self._mv, self._hz = mv, hz

    # ---- changes to the network -------------------------------------------

    @override
    def scale(self, population: Population, factor: float) -> None:
        """Only 0 (the same as `silence`) and 1 (undo it) are supported: the kernel
        scales what a neuron receives (`gain`), not what it sends."""
        if factor not in {0.0, 1.0}:
            raise NotImplementedError(
                "the kernel cannot scale a population's output; use gain() on its targets"
            )
        self._populations[population.name] = population
        super().scale(population, factor)
        self.flies.set_silenced(0, self.rows(population).tolist(), factor < 0.5)

    @override
    def silence(self, population: Population) -> None:
        self.scale(population, 0.0)

    @override
    def mute(self, population: Population) -> None:
        self._populations[population.name] = population
        super().mute(population)

    @override
    def clamp(self, population: Population) -> None:
        """Makes a population deaf to the network: only what is held on it drives it."""
        self.gain(population, 0.0)

    def gain(self, population: Population, factor: float, *, side: Side | None = None) -> None:
        """Scales the synaptic input a population receives. 1 is neutral. This is
        the hook for slow influences such as hunger: engineered, not in the
        published model."""
        self.flies.set_gain(0, self.rows(population, side).tolist(), factor)

    # ---- time -------------------------------------------------------------

    @override
    def advance(self, ms: float = TICK_MS) -> None:
        self._apply()
        started = time.perf_counter()
        self.flies.advance(max(1, round(ms / self._dt)))
        self.kernel_seconds += time.perf_counter() - started
        self._counts = None
        super().advance(ms)

    @override
    def reset(self, seed: int | None = None) -> None:
        super().reset(seed)
        self.flies.reset(0)
        self.flies.set_seed(0, self.seed)
        self.flies.clear_counts(0)
        self._base[:] = 0
        self._counts = None
        self._apply()

    # ---- readout ----------------------------------------------------------

    def _totals(self) -> npt.NDArray[np.int64]:
        """Spikes per neuron since `reset`."""
        if self._counts is not None:
            return self._counts
        fresh = np.frombuffer(self.flies.neuron_counts(0), dtype="<u4").astype(np.int64)
        totals = self._base + fresh
        self._counts = totals
        return totals

    @override
    def spikes(self, population: Population, *, side: Side | None = None) -> float:
        return float(self._totals()[self.rows(population, side)].sum())

    # ---- lifecycle and validation -----------------------------------------

    @override
    def checkpoint(self) -> dict[str, Any]:
        state = {
            "time_ms": self.time_ms,
            "seed": self.seed,
            "held": copy.deepcopy(self._held),
            "pulses": list(self._pulses),
            "pulse_id": self._pulse_id,
            "gain": dict(self._gain),
            "muted": set(self._muted),
            "kernel": self.flies.checkpoint(0),
            "totals": self._totals().copy(),
            "mv": self._mv.copy(),
            "hz": self._hz.copy(),
            "registered": self._registered.copy(),
        }
        return {"identity": (self.model, self.dataset, self.condition), "state": state}

    @override
    def restore(self, checkpoint: Mapping[str, Any]) -> None:
        if checkpoint["identity"] != (self.model, self.dataset, self.condition):
            raise ValueError("checkpoint was made with a different model, dataset or condition")
        state = checkpoint["state"]
        self.time_ms, self.seed = state["time_ms"], state["seed"]
        self._held = copy.deepcopy(state["held"])
        self._pulses = list(state["pulses"])
        self._pulse_id = state["pulse_id"]
        self._gain, self._muted = dict(state["gain"]), set(state["muted"])
        self.flies.restore(0, state["kernel"])
        # The kernel's counters are not part of its checkpoint, so they start again
        # from zero on top of the totals saved here.
        self.flies.clear_counts(0)
        self._base = state["totals"].copy()
        self._counts = None
        self._mv, self._hz = state["mv"].copy(), state["hz"].copy()
        self._registered = state["registered"].copy()

    @override
    def run_exp(
        self,
        excite: Iterable[int],
        *,
        excite2: Iterable[int] = (),
        silence: Iterable[int] = (),
        rate_hz: float = 150.0,
        rate2_hz: float = 0.0,
        seconds: float = 1.0,
        trials: int = 30,
    ) -> dict[int, float]:
        """Shiu's experiment by body ID on this brain's graph: the mean rate in Hz of
        every neuron that fired, over `trials` flies seeded from this brain's seed."""
        ids = self.file.body_ids()
        row_of = {body_id: row for row, body_id in enumerate(ids)}
        spikes = shiu.run_trials(
            self.file.graph(),
            [row_of[body_id] for body_id in excite],
            [row_of[body_id] for body_id in excite2],
            [row_of[body_id] for body_id in silence],
            {
                "r_poi": rate_hz,
                "r_poi2": rate2_hz,
                "t_run": seconds * 1000.0,
                "n_run": trials,
                "w_syn": self.model.weight_mv,
                "dt": STEP_MS,
            },
            seed=self.seed,
        )
        counts = np.zeros(len(ids), dtype=np.int64)
        for _, neurons in spikes:
            counts += np.bincount(neurons, minlength=len(ids))
        return {
            ids[row]: float(counts[row]) / (trials * seconds)
            for row in np.flatnonzero(counts).tolist()
        }
