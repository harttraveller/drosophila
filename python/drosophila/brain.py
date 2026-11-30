"""The neuron-level handle on the real kernel.

`KernelBrain` is `vocabulary.Brain` with a simulation behind it: one fly of the Rust
core on the MaleCNS graph built for a `Model`, under the literature harness.
Everything written against the handle (senses, decoders, `Fly`) runs on it unchanged.

What the kernel cannot do yet is refused with a `NotImplementedError` that names
the part, instead of being silently ignored: separate gains for excitation and
inhibition, gains by class, thresholds by cell type, holding input that reaches a
refractory neuron, a sign for unpredicted neurons by class majority, and any rule
for the refractory period of driven neurons but the default.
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
from drosophila.harness import literature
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

    The fly is the Rust core's (`rs.Fly`): a brain, a harness and a clock. Channel
    values held with `sense` go to the harness each tick, and `actuators` holds
    what the harness read back. Inputs held on populations with `drive` and `fire`
    reach the same neurons beside the harness's and add to them.

    Attributes:
        file (rs.GraphFile): The graph file the brain runs on.
        engine (rs.Fly): The fly of the Rust core.
    """

    applies_conditions = True

    def __init__(
        self,
        model: Model | None = None,
        dataset: str = "malecns-1.0",
        *,
        seed: int = 0,
        condition: Condition = Condition.INTACT,
        kernel: KernelName = "lazy",
        file: rs.GraphFile | None = None,
        harness: str | None = None,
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
            harness (str | None): A harness as JSON; the literature harness if None.

        Raises:
            NotImplementedError: Raised if the model or dataset is not supported.
            ValueError: Raised if the harness does not fit the graph.
            connectome.MissingSourceError: Raised if the graph has to be built and
                the datasets are not downloaded.
        """
        super().__init__(model, dataset, seed=seed, condition=condition)
        if dataset != "malecns-1.0":
            raise NotImplementedError(f"only malecns-1.0 runs on the kernel, not {dataset}")
        if self.model.driven_refractory != "while_driven":
            raise NotImplementedError(
                f"driven_refractory={self.model.driven_refractory!r}: the kernel's harness "
                "removes a neuron's refractory period only while it is driven"
            )
        self.file = file or graph_file(policy_of(self.model))
        name = cast("ConditionName", condition.name.lower())
        self.engine = rs.Fly(
            literature() if harness is None else harness,
            self.file,
            model={"weight": self.model.weight_mv},
            kernel=kernel,
            seed=seed,
            condition=name,
            control_seed=seed,
            tick_ms=TICK_MS,
        )
        self.engine.count_neurons(True)
        sensor_names, self._actuator_names = rs.channel_values()
        self._sensor_slot = {name: slot for slot, name in enumerate(sensor_names)}
        neurons = self.file.neuron_count
        self._columns: dict[str, list[str | None]] = {}
        self._rows: dict[tuple[str, Side | None], Rows] = {}
        self._populations: dict[str, Population] = {}
        self._mv = np.zeros(neurons)
        self._hz = np.zeros(neurons)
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
        """Gives the kernel what is being held on populations: currents add, forced
        rates combine by maximum, and a muted population is held far below
        threshold. The kernel adds all of it to the harness's own input."""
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
        hz = np.clip(hz, 0.0, None)

        for value in np.unique(mv[mv != self._mv]).tolist():
            neurons = np.flatnonzero((mv == value) & (mv != self._mv)).tolist()
            self.engine.drive_current(neurons, value)
        for value in np.unique(hz[hz != self._hz]).tolist():
            neurons = np.flatnonzero((hz == value) & (hz != self._hz)).tolist()
            self.engine.drive_rate(neurons, value)
        self._mv, self._hz = mv, hz

    def _sensors(self) -> list[float]:
        """The channel values now held, as the kernel takes them: one per element
        of every sensor channel.

        Raises:
            KeyError: Raised if a held value names a channel the list does not have.
        """
        sensors = [0.0] * len(self._sensor_slot)
        for name, value in self.sensed().items():
            if name not in self._sensor_slot:
                raise KeyError(f"no sensor value {name!r} in the channel list")
            sensors[self._sensor_slot[name]] = value
        return sensors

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
        self.engine.set_silenced(self.rows(population).tolist(), factor < 0.5)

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
        self.engine.set_gain(self.rows(population, side).tolist(), factor)

    # ---- time -------------------------------------------------------------

    def _ticked(self, actuators: list[float], ms: float) -> None:
        """Takes in what one tick of the kernel returned."""
        self.actuators = dict(zip(self._actuator_names, actuators, strict=True))
        self._counts = None
        super().advance(ms)

    @override
    def advance(self, ms: float = TICK_MS) -> None:
        """Runs the kernel for `ms` of fly time, in whole ticks of 20 ms."""
        for _ in range(max(1, round(ms / TICK_MS))):
            self._apply()
            sensors = self._sensors()
            started = time.perf_counter()
            actuators = self.engine.tick(sensors)
            self.kernel_seconds += time.perf_counter() - started
            self._ticked(actuators, TICK_MS)

    @override
    def reset(self, seed: int | None = None) -> None:
        super().reset(seed)
        # The kernel's reset removes every input, the harness's and those held on
        # populations; anything still held here is given again at the next tick.
        self.engine.reset(self.seed)
        self._mv[:] = 0.0
        self._hz[:] = 0.0
        self._base[:] = 0
        self._counts = None

    @override
    def calibrate(self) -> None:
        self.engine.calibrate()

    @override
    def veto(self, channel: str, ms: float) -> None:
        name, _, element = channel.partition(".")
        self.engine.veto(name, ms, element=element)

    # ---- readout ----------------------------------------------------------

    def _totals(self) -> npt.NDArray[np.int64]:
        """Spikes per neuron since `reset`."""
        if self._counts is not None:
            return self._counts
        fresh = np.frombuffer(self.engine.neuron_counts(), dtype="<u4").astype(np.int64)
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
            "sensed": copy.deepcopy(self._sensed),
            "actuators": dict(self.actuators),
            "pulses": list(self._pulses),
            "pulse_id": self._pulse_id,
            "gain": dict(self._gain),
            "muted": set(self._muted),
            "engine": self.engine.checkpoint(),
            "totals": self._totals().copy(),
            "mv": self._mv.copy(),
            "hz": self._hz.copy(),
        }
        return {"identity": (self.model, self.dataset, self.condition), "state": state}

    @override
    def restore(self, checkpoint: Mapping[str, Any]) -> None:
        if checkpoint["identity"] != (self.model, self.dataset, self.condition):
            raise ValueError("checkpoint was made with a different model, dataset or condition")
        state = checkpoint["state"]
        self.time_ms, self.seed = state["time_ms"], state["seed"]
        self._held = copy.deepcopy(state["held"])
        self._sensed = copy.deepcopy(state["sensed"])
        self.actuators = dict(state["actuators"])
        self._pulses = list(state["pulses"])
        self._pulse_id = state["pulse_id"]
        self._gain, self._muted = dict(state["gain"]), set(state["muted"])
        self.engine.restore(state["engine"])
        # The kernel's counters are not part of its checkpoint, so they start again
        # from zero on top of the totals saved here.
        self._base = state["totals"].copy()
        self._counts = None
        self._mv, self._hz = state["mv"].copy(), state["hz"].copy()

    # ---- recording and replay ---------------------------------------------

    def record(self) -> None:
        """
        Starts recording everything that enters the brain, with a state hash every
        second.

        Raises:
            RuntimeError: Raised unless the brain is new or has just been reset.
        """
        self.engine.record(hash_every=round(1000.0 / TICK_MS))

    def finish_recording(self) -> str | None:
        """Ends the recording and returns it as JSON, or None if there was none."""
        return self.engine.finish_recording()

    def start_replay(self, recording: str) -> None:
        """
        Resets the brain and prepares to run a recording again, one tick per
        `step_replay`.

        Raises:
            ValueError: Raised if the recording was made on another graph, harness,
                model or condition.
        """
        seed = json.loads(recording)["seed"]
        Brain.reset(self, seed)
        self._mv[:] = 0.0
        self._hz[:] = 0.0
        self._base[:] = 0
        self._counts = None
        self.engine.start_replay(recording)

    def step_replay(self) -> bool:
        """
        Runs the next tick of the replay, giving the kernel exactly what it was
        given then. Returns False when the recording has been run to its end.

        Raises:
            rs.ReplayDiverged: Raised if the brain does not reach the state the
                recording did.
        """
        actuators = self.engine.step_replay()
        if actuators is None:
            return False
        self._ticked(actuators, TICK_MS)
        return True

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
                "input_weight": float(shiu.default_params["w_syn"] * shiu.default_params["f_poi"]),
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
