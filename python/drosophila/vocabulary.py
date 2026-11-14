"""The vocabulary of the Python API: populations, signals, senses, decoders, actions.

Which neuron populations exist, which fly features are built on them, what value
each feature carries, how a feature turns that value into neural input or reads it
back out, and the neuron-level handle on a brain.

`Brain` here is that handle with no kernel behind it: it records what it is told
and reports no spikes. `ScriptedBrain` reports whatever rates a test sets, so
encoders, decoders and the loop can be exercised without a simulation.
`drosophila.brain.KernelBrain` is the same handle on the real kernel.

This module began as `drosophila.prototype.core`, which is kept as the written-down
expectation. Function-valued encoders and decoders like the ones here are for robots
and experiments; the searchable, data-only form of the same mapping is the harness
(`drosophila.harness`, `crates/drosophila-core/src/harness/`).

Revised after the review of the reference repositories. Section numbers in
comments ("review 3.6") point into meta/agent/docs/reference-review.md, which
gives the evidence. Selectors and cell counts are for MaleCNS v1.0 and were
checked against the annotation file. Gains marked UNCALIBRATED are placeholders.
"""

from __future__ import annotations

import copy
import math
import re
import time
from collections import deque
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Literal

from drosophila.literal import Side

type Image = Any  # H x W x 3 uint8 array once numpy is a dependency
SIDES: tuple[Side, Side] = ("left", "right")

TICK_MS = 20.0  # one control tick of fly time; user code runs once per tick
STEP_MS = 0.1  # kernel substep; 200 per tick
GAP_MV = 7.0  # spike threshold above rest (Shiu). A held drive at or below this never fires a silent cell
MAX_DRIVE_MV = 30.0  # about 133 Hz for an isolated cell


# --------------------------------------------------------------------------
# Neuron populations
# --------------------------------------------------------------------------


class SelectorError(LookupError):
    """A population matched no neurons, or not the number it declares."""


type Where = Mapping[str, str | tuple[str, ...]]


def side_of(row: Mapping[str, Any]) -> Side | None:
    """Soma side, falling back to the nerve-entry side: sensory neurons have no
    soma in the volume, so only `rootSide` is set for them (review 3.3)."""
    code = row.get("somaSide") or row.get("rootSide")
    return "left" if code == "L" else "right" if code == "R" else None


@dataclass(frozen=True)
class Population:
    """A named group of neurons, selected by exact annotation values.

    `where` maps an annotation column to the value or values it may take. A
    value starting with "~" is a regular expression that must match in full.
    Columns are those of the MaleCNS v1.0 body-annotations table. Another
    dataset needs its own selector: names differ (MN9 is CB0701 in FlyWire).
    """

    name: str
    where: Where
    count: int | None = None  # expected cells; `resolve` fails if this drifts
    sides: tuple[int, int] | None = None  # expected (left, right), where known
    source: str = ""  # who says these cells carry this signal
    dataset: str = "malecns-1.0"

    def matches(self, row: Mapping[str, Any]) -> bool:
        for column, accepted in self.where.items():
            value = row.get(column)
            options = (accepted,) if isinstance(accepted, str) else accepted
            if not isinstance(value, str) or not any(
                re.fullmatch(o[1:], value) if o.startswith("~") else o == value for o in options
            ):
                return False
        return True

    def resolve(self, rows: Iterable[Mapping[str, Any]], *, side: Side | None = None) -> list[int]:
        """Body IDs of the matching neurons. Never returns an empty list: a
        selector that matches nothing is the silent failure this guards against."""
        ids = [
            row["bodyId"]
            for row in rows
            if self.matches(row) and (side is None or side_of(row) == side)
        ]
        if not ids:
            raise SelectorError(f"{self.name}: selector matches no neurons")
        if side is None and self.count is not None and len(ids) != self.count:
            raise SelectorError(f"{self.name}: expected {self.count} neurons, found {len(ids)}")
        return ids


def of_type(
    name: str,
    *types: str,
    count: int | None = None,
    sides: tuple[int, int] | None = None,
    source: str = "",
) -> Population:
    """A population of one or more exact cell types (the name, if none are given)."""
    return Population(name, {"type": types or (name,)}, count, sides, source)


# Vision. T4/T5 are graded cells in the fly; injecting there is an engineering choice.
T4T5 = {
    "front_to_back": of_type("T4a/T5a", "T4a", "T5a", count=3348),
    "back_to_front": of_type("T4b/T5b", "T4b", "T5b", count=3405),
    "upward": of_type("T4c/T5c", "T4c", "T5c", count=3498),
    "downward": of_type("T4d/T5d", "T4d", "T5d", count=3329),
}
LLPC1 = of_type("LLPC1", count=285, sides=(143, 142))
HS = of_type(
    "HS",
    "HSE",
    "HSN",
    "HSS",
    count=6,
    sides=(3, 3),
    source="closed-loop-fly: reaches DNa02 directly",
)
LPLC2 = of_type("LPLC2", count=185, sides=(94, 91))
LC4 = of_type("LC4", count=126, sides=(71, 55))
LC9 = of_type("LC9", count=219, sides=(104, 115))
LC10 = of_type("LC10c/d", "LC10c-1", "LC10c-2", "LC10d", count=469)

# Body senses.
JO_WIND_GRAVITY = Population(
    "Johnston's organ wind/gravity",
    {"class": "mechanosensory", "subclass": "wind_gravity"},
    475,
    source="annotation subclass; Shiu drives these cells to trigger antennal grooming",
)
LEG_CHORDOTONAL = Population(
    "leg chordotonal",
    {
        "class": "mechanosensory_proprioceptive",
        "subclass": "chordotonal organ",
        "entryNerve": ("ProLN", "MesoLN", "MetaLN"),
    },
    392,  # front 36, middle 163, hind 193; position, movement and vibration cells mixed
)
LEG_TOUCH = Population(
    "leg touch",
    {
        "class": "mechanosensory_tactile",
        "entryNerve": ("ProLN", "MesoLN", "MetaLN"),
    },
    source="Jhongdlp--FlyBrain: survived a crossed-wiring control",
)
_LABELLAR = "labellar bristle"
SUGAR = Population("sugar GRN", {"subclass": _LABELLAR, "type": ("LB3b", "LB3c")}, 34)
WATER = Population("water GRN", {"subclass": _LABELLAR, "type": "LB3a"}, 17)
SALT = Population("high-salt GRN", {"subclass": _LABELLAR, "type": "LB3d"}, 26)
BITTER = Population(
    "bitter GRN", {"subclass": _LABELLAR, "type": ("LB1a", "LB1b", "LB1c", "LB1d")}, 38
)
ORN = Population("olfactory receptor neurons", {"class": "olfactory"}, 2639)

# Descending and motor neurons. Functions are from the MaleCNS authors' table
# (2025malecns, dnan_cluster_function) unless a source says otherwise.
_PAIR = (1, 1)
DNG100 = of_type("DNg100", count=2, sides=_PAIR, source="walking (BDN2)")
DNG97 = of_type("DNg97", count=2, sides=_PAIR, source="walking (oDN1)")
DNP09 = of_type(
    "DNp09",
    count=2,
    sides=_PAIR,
    source="defensive responses, forwards turning, halting",
)
DNA02 = of_type("DNa02", count=2, sides=_PAIR, source="turning during forwards walking")
DNA01 = of_type("DNa01", count=2, sides=_PAIR, source="turning during forwards walking")
MDN = of_type("MDN", count=4, sides=(2, 2), source="backwards walking")
GIANT_FIBER = of_type("Giant Fiber", "DNp01", count=2, sides=_PAIR, source="escape takeoff")
DNG62 = of_type("DNg62", count=2, sides=_PAIR, source="antennal grooming (aDN1)")
DNGE078 = of_type("DNge078", count=2, sides=_PAIR, source="antennal grooming (aDN2)")
MN9 = of_type("MN9", count=2, sides=_PAIR, source="proboscis extension (Shiu)")
LEG_MOTOR = Population(
    "leg motor neurons",
    {"superclass": "vnc_motor", "subclass": ("fl", "ml", "hl")},
    381,
)
MOTOR = Population("motor neurons", {"superclass": ("vnc_motor", "cb_motor")}, 815, (409, 406))
MOTOR_DOMAINS = {  # subclass code -> body part
    "fl": "front leg",
    "ml": "middle leg",
    "hl": "hind leg",
    "wm": "wing",
    "hm": "haltere",
    "nm": "neck",
    "ad": "abdomen",
    "pm": "proboscis",
    "am": "antenna",
}


# --------------------------------------------------------------------------
# Model configuration
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Addition:
    """Something engineered that is not the connectome or the published model.

    `claim` says what goes wrong without it, so it can be tested by switching
    it off. `source` is a citation, or "unverified".
    """

    name: str
    claim: str
    source: str = "unverified"


@dataclass(frozen=True)
class Graph:
    """Which neurons and connections are kept. "MaleCNS v1.0" alone is
    ambiguous: these rules give 166,700, 165,122 or 164,506 neurons."""

    nodes: Literal["superclass", "traced", "typed"] = "superclass"
    min_contacts: int = 1  # 5 keeps 24% of connections and 72% of contacts


@dataclass(frozen=True)
class Signs:
    """Sign of a neuron's output, from its transmitter (`consensus_nt`).

    0 means no fast effect. Projects disagree on every row but the first three
    (review 3.5); on MaleCNS `unpredicted` touches 3,177 neurons.
    """

    acetylcholine: int = +1
    gaba: int = -1
    glutamate: int = -1
    histamine: int = -1  # photoreceptors. FlyWire predictions have no such class
    monoamine: int = +1  # dopamine, serotonin, octopamine
    unpredicted: int | Literal["class_majority"] = +1
    by_type: Mapping[str, int] = field(default_factory=dict)  # cell type -> sign


@dataclass(frozen=True)
class Model:
    """Everything about the simulation that is not input or output wiring."""

    graph: Graph = Graph()
    weight_mv: float = 0.275  # jump in g per contact; 0.043 mV at the membrane
    excitatory_gain: float = 1.0
    inhibitory_gain: float = 1.0
    class_gain: Mapping[str, float] = field(default_factory=dict)  # presynaptic superclass -> gain
    signs: Signs = Signs()
    threshold_gap_mv: Mapping[str, float] = field(
        default_factory=dict
    )  # cell type or class -> mV above rest
    # Input reaching a refractory neuron. Brian2 drops it; several ports hold it
    # (about 20% more spikes). Disputed between reviewers: review 3.1.
    refractory_input: Literal["drop", "hold"] = "drop"
    # Shiu removes the refractory period of every registered input neuron, even
    # at 0 Hz. The default removes it only while a neuron is being driven, so
    # attaching a silent sense does not change its neurons.
    driven_refractory: Literal["while_driven", "registered", "keep"] = "while_driven"
    additions: tuple[Addition, ...] = ()

    @classmethod
    def shiu(cls) -> Model:
        """Shiu et al. 2024, applied literally: GABA and glutamate inhibit and every
        other neuron excites, histamine included. On MaleCNS this model does not
        come back to rest after an input (`meta/agent/docs/fidelity.md`)."""
        return cls(signs=Signs(histamine=+1))

    @classmethod
    def settled(cls) -> Model:
        """The published model with the five declared additions of the `settled`
        preset (`drosophila.preset`), under which MaleCNS falls silent again after
        sugar, bitter, light and smell."""
        from drosophila import preset

        return cls(
            weight_mv=0.2,
            signs=Signs(
                histamine=-1,
                monoamine=0,
                unpredicted=0,
                by_type={"lLN1_bc": -1, "GLNO": -1},
            ),
            additions=tuple(
                Addition(addition.name, addition.claim, addition.evidence)
                for addition in preset.SETTLED.additions
            ),
        )

    @classmethod
    def strandbeest(cls) -> Model:
        """The Strandbeest rig's "live model". Each deviation from `shiu` is declared."""
        return cls(
            weight_mv=0.31,
            signs=Signs(unpredicted="class_majority", by_type={"lLN1_bc": -1, "GLNO": -1}),
            threshold_gap_mv={"Kenyon_Cell": 21.5},
            additions=(
                Addition(
                    "weight 0.31 mV",
                    "MN9 falls short of 80% of its maximum under sugar",
                    "Strandbeest finding 4. Other MaleCNS refits give 0.075 to 0.21 mV",
                ),
                Addition(
                    "lLN1_bc inhibitory",
                    "the olfactory circuit holds a self-sustaining state",
                    "Strandbeest. The published consensus transmitter is acetylcholine",
                ),
                Addition(
                    "GLNO inhibitory",
                    "the same state, through 4 unpredicted cells",
                    "Strandbeest",
                ),
                Addition(
                    "class-majority sign for unpredicted neurons",
                    "unpredicted inhibitory cells excite",
                    "Strandbeest",
                ),
                Addition(
                    "Kenyon cell threshold 21.5 mV",
                    "the mushroom body fires densely",
                    "Turner, Bazhenov and Laurent, via Strandbeest",
                ),
            ),
        )


class Condition(Enum):
    """What a run is a control for. Every result is labelled with it (review 3.9)."""

    INTACT = "intact"
    BLANK_INPUT = "every sense reports its blank value"
    FROZEN_INPUT = "every sense repeats its first sample"
    NO_INPUT = "senses are not delivered"
    SIDES_CROSSED = "left input drives right-side neurons"
    RECURRENCE_OFF = "spikes are counted but never delivered"
    EDGES_REMOVED = "same drive, no connections"
    REWIRED = "degree-preserving rewiring"
    WEIGHTS_SHUFFLED = "contact counts permuted over the real edges"
    SIGNS_SHUFFLED = "signs permuted over neurons"


# --------------------------------------------------------------------------
# The neuron-level handle
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Input:
    """What is being applied to a population right now."""

    mv: float = 0.0  # steady-state depolarisation
    hz: float = 0.0  # forced firing rate


class Brain:
    """Neuron-level access to one simulated nervous system.

    This is the surface the Rust kernel sits behind, and the open-loop
    experiment interface. The null kernel never spikes.

    Inputs are held until replaced and are owned by a `source`, so several
    channels can use one population: currents add, forced rates combine by
    maximum.
    """

    def __init__(
        self,
        model: Model | None = None,
        dataset: str = "malecns-1.0",
        *,
        seed: int = 0,
        condition: Condition = Condition.INTACT,
    ) -> None:
        self.model = model or Model.shiu()
        self.dataset = dataset
        self.seed = seed
        self.condition = condition
        self.time_ms = 0.0
        self._held: dict[tuple[str, str, Side | None], Input] = {}
        self._pulses: list[tuple[float, tuple[str, str, Side | None]]] = []
        self._pulse_id = 0
        self._gain: dict[str, float] = {}
        self._muted: set[str] = set()

    # ---- input -----------------------------------------------------------

    def drive(
        self,
        population: Population,
        mv: float,
        *,
        side: Side | None = None,
        source: str = "user",
    ) -> None:
        """Hold a current on a population, given as the depolarisation the
        cells would settle at. Nothing fires at or below `GAP_MV` (7 mV)
        without other input; 15 mV is about 68 Hz, 30 mV about 133 Hz.
        The cell stays free to respond to the network."""
        self._hold(population, side, source, Input(mv=mv))

    def fire(
        self,
        population: Population,
        hz: float,
        *,
        side: Side | None = None,
        source: str = "user",
    ) -> None:
        """Force a population to spike at about `hz` (Shiu's Poisson input: a
        68.75 mV kick per event). A rate clamp: use it for sensory neurons."""
        self._hold(population, side, source, Input(hz=hz))

    def pulse(
        self,
        population: Population,
        ms: float,
        *,
        mv: float = 0.0,
        hz: float = 0.0,
        side: Side | None = None,
    ) -> None:
        """A drive that removes itself after `ms` of fly time."""
        self._pulse_id += 1
        key = (f"pulse-{self._pulse_id}", population.name, self._crossed(side))
        self._held[key] = Input(mv, hz)
        self._pulses.append((self.time_ms + ms, key))

    def clear(self, source: str) -> None:
        """Drop everything `source` is holding."""
        self._held = {k: v for k, v in self._held.items() if k[0] != source}

    def applied(self, population: Population, side: Side | None = None) -> Input:
        """The combined input on one side of a population (or on all of it)."""
        parts = [
            value
            for (_, name, held_side), value in self._held.items()
            if name == population.name and held_side in (None, side)
        ]
        return Input(sum(p.mv for p in parts), max((p.hz for p in parts), default=0.0))

    def _crossed(self, side: Side | None) -> Side | None:
        if self.condition is Condition.SIDES_CROSSED and side is not None:
            return "right" if side == "left" else "left"
        return side

    def _hold(self, population: Population, side: Side | None, source: str, value: Input) -> None:
        self._held[source, population.name, self._crossed(side)] = value

    # ---- changes to the network -----------------------------------------

    def scale(self, population: Population, factor: float) -> None:
        """Multiply the output weights of a population. The hook for internal
        state (hunger, arousal): engineered, not in the published model."""
        self._gain[population.name] = factor

    def silence(self, population: Population) -> None:
        """Shiu's silencing: zero the connections FROM a population. Its
        neurons still integrate and spike, so a readout of them is unchanged."""
        self._gain[population.name] = 0.0

    def mute(self, population: Population) -> None:
        """Stop a population from spiking at all, whatever drives it."""
        self._muted.add(population.name)

    def clamp(self, population: Population) -> None:
        """Mark a population as externally driven: its synaptic input is
        ignored. For encoders that replace an early processing stage."""

    # ---- time ------------------------------------------------------------

    def advance(self, ms: float = TICK_MS) -> None:
        """Run the kernel for `ms` of fly time."""
        self.time_ms += ms
        for expires, key in self._pulses:
            if expires <= self.time_ms:
                self._held.pop(key, None)
        self._pulses = [p for p in self._pulses if p[0] > self.time_ms]

    def reset(self, seed: int | None = None) -> None:
        """Back to rest at time zero. Held inputs are dropped; changes to the
        network (`scale`, `silence`, `mute`) are kept."""
        self.seed = self.seed if seed is None else seed
        self.time_ms = 0.0
        self._held.clear()
        self._pulses.clear()

    # ---- readout ---------------------------------------------------------

    def size(self, population: Population, side: Side | None = None) -> int:
        """Number of cells. The null kernel uses the counts the population declares."""
        if side is not None and population.sides:
            return population.sides[SIDES.index(side)]
        total = population.count or 2
        return total if side is None else max(1, total // 2)

    def spikes(self, population: Population, *, side: Side | None = None) -> float:
        """Spikes since `reset`, summed over the cells. Cumulative, so each
        reader keeps its own last value and chooses its own window."""
        return 0.0

    # ---- lifecycle and validation ---------------------------------------

    def checkpoint(self) -> dict[str, Any]:
        """Everything needed to continue: clock, seed, held inputs and, in a
        real kernel, voltages, delay buffers and the random generator."""
        state = copy.deepcopy({
            k: v for k, v in vars(self).items() if k not in ("model", "dataset")
        })
        return {"identity": (self.model, self.dataset), "state": state}

    def restore(self, checkpoint: Mapping[str, Any]) -> None:
        if checkpoint["identity"] != (self.model, self.dataset):
            raise ValueError("checkpoint was made with a different model or dataset")
        vars(self).update(copy.deepcopy(checkpoint["state"]))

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
        """Shiu's experiment by neuron ID, so the published validation runs on
        this kernel unchanged: mean rate in Hz per neuron that fired. Stub."""
        return {}


class ScriptedBrain(Brain):
    """A stand-in kernel whose firing rates are set by the test, so decoders,
    limits and events can be exercised without a simulation."""

    def __init__(self, model: Model | None = None, **kwargs: Any) -> None:
        super().__init__(model, **kwargs)
        self._rates: dict[tuple[str, Side], float] = {}
        self._counts: dict[tuple[str, Side], float] = {}

    def script(self, population: Population, hz: float, *, side: Side | None = None) -> None:
        """Make each cell of a population fire at `hz` from now on."""
        for s in SIDES if side is None else (side,):
            self._rates[population.name, s] = hz

    def advance(self, ms: float = TICK_MS) -> None:
        super().advance(ms)
        for (name, side), hz in self._rates.items():
            if name not in self._muted:
                self._counts[name, side] = self._counts.get((name, side), 0.0) + (hz * ms / 1000.0)

    def reset(self, seed: int | None = None) -> None:
        super().reset(seed)
        self._counts.clear()

    def spikes(self, population: Population, *, side: Side | None = None) -> float:
        return sum(
            self._counts.get((population.name, s), 0.0) * self.size(population, s)
            for s in (SIDES if side is None else (side,))
        )


# --------------------------------------------------------------------------
# Signals: the plain values user code exchanges with the fly
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Flow:
    """Image motion seen by one eye, deg/s, each component >= 0."""

    front_to_back: float = 0.0
    back_to_front: float = 0.0
    upward: float = 0.0
    downward: float = 0.0


@dataclass(frozen=True)
class OpticFlow:
    left: Flow = Flow()
    right: Flow = Flow()


@dataclass(frozen=True)
class Loom:
    """An expanding patch seen by one eye. A patch that is not growing is not a loom."""

    size_deg: float = 0.0
    growth_deg_s: float = 0.0


@dataclass(frozen=True)
class Looming:
    left: Loom = Loom()
    right: Loom = Loom()


@dataclass(frozen=True)
class SmallTarget:
    """Strength of a small dark moving object per eye, 0 to 1."""

    left: float = 0.0
    right: float = 0.0


@dataclass(frozen=True)
class Tilt:
    roll_rad: float = 0.0  # positive = left side down
    pitch_rad: float = 0.0


@dataclass(frozen=True)
class LegSpeed:
    """Actual speed of each side's legs or wheels, -1 to 1."""

    left: float = 0.0
    right: float = 0.0


@dataclass(frozen=True)
class Touch:
    """Contact on each side's legs, 0 to 1. A bump switch is 0 or 1."""

    left: float = 0.0
    right: float = 0.0


@dataclass(frozen=True)
class Taste:
    """Receptor firing rates in Hz."""

    sugar: float = 0.0
    water: float = 0.0
    salt: float = 0.0
    bitter: float = 0.0


@dataclass(frozen=True)
class Smell:
    """Odour concentration at each antenna, 0 to 1, keyed by glomerulus
    ("DM1", "DA2", "V"). Which odour excites which glomerulus is the user's
    table for now (the DoOR database is the usual source)."""

    left: Mapping[str, float] = field(default_factory=dict)
    right: Mapping[str, float] = field(default_factory=dict)


@dataclass(frozen=True)
class Walk:
    forward: float = 0.0  # -1 (reverse) to 1
    turn: float = 0.0  # -1 (right) to 1 (left), like ROS angular.z

    def wheels(self) -> tuple[float, float]:
        """Differential-drive mix: (left, right), each -1 to 1. Also the
        two-value descending signal a FlyGym-style gait controller takes."""
        clamp = lambda x: max(-1.0, min(1.0, x))
        return clamp(self.forward - self.turn), clamp(self.forward + self.turn)


# --------------------------------------------------------------------------
# Senses: a value becomes input on populations
# --------------------------------------------------------------------------


class Evidence(Enum):
    VALIDATED = "peer-reviewed pathway"
    REPORTED = "measured by hobby projects, not reproduced here"
    PROPOSED = "untested"


class Port:
    """What an encoder writes through: a brain, bound to the sense's name (so
    its inputs add to other senses' instead of replacing them) and its gain."""

    def __init__(self, brain: Brain, source: str, gain: float = 1.0) -> None:
        self._brain, self._source, self._gain = brain, source, gain

    def drive(self, population: Population, mv: float, *, side: Side | None = None) -> None:
        self._brain.drive(population, mv * self._gain, side=side, source=self._source)

    def fire(self, population: Population, hz: float, *, side: Side | None = None) -> None:
        self._brain.fire(population, hz * self._gain, side=side, source=self._source)


@dataclass(frozen=True)
class Sense[T]:
    """An input channel: a value of type T becomes drive on populations."""

    name: str
    signal: Any  # the type T, for documentation and validation
    populations: tuple[Population, ...]
    evidence: Evidence
    doc: str
    encoder: Callable[[Port, T], None]
    blank: T  # the value that means "nothing there"; used by Condition.BLANK_INPUT
    reafferent: bool = False  # the fly's own movement shows up in this sense
    warning: str = ""
    engineered: tuple[str, ...] = ()  # hand-set parts of the encoder

    def encode(self, brain: Brain, value: T, gain: float = 1.0) -> None:
        """Replace this sense's contribution. `gain` scales it: lower it while
        the fly is causing the sensation itself (review 3.7)."""
        brain.clear(self.name)
        self.encoder(Port(brain, self.name, gain), value)


def level_mv(level: float) -> float:
    """UNCALIBRATED map from 0..1 to a held drive. Zero stays zero; anything
    above it lands above the 7 mV gap, because a smaller drive does nothing."""
    if level <= 0.0:
        return 0.0
    return GAP_MV + min(1.0, level) * (MAX_DRIVE_MV - GAP_MV)


FLOW_FULL_SCALE_DEG_S = 300.0  # UNCALIBRATED
LOOM_GATE_DEG_S = 4.6  # growth below this fades the size term (xhoxe2--fly-brain: 0.08 rad/s)
RECEPTOR_FULL_SCALE_HZ = 150.0  # UNCALIBRATED rate of a body receptor at full stimulus


def _encode_optic_flow(port: Port, v: OpticFlow) -> None:
    for side, eye in zip(SIDES, (v.left, v.right)):
        for direction, population in T4T5.items():
            port.drive(
                population,
                level_mv(getattr(eye, direction) / FLOW_FULL_SCALE_DEG_S),
                side=side,
            )
        yaw = level_mv(eye.front_to_back / FLOW_FULL_SCALE_DEG_S)
        port.drive(LLPC1, yaw, side=side)
        port.drive(HS, yaw, side=side)


def _encode_looming(port: Port, v: Looming) -> None:
    for side, eye in zip(SIDES, (v.left, v.right)):
        # Size counts only while the patch grows, so a wall the robot is parked
        # in front of is not a standing escape drive.
        growing = max(0.0, min(1.0, eye.growth_deg_s / LOOM_GATE_DEG_S))
        port.drive(LPLC2, min(0.2 * eye.size_deg, MAX_DRIVE_MV) * growing, side=side)
        port.drive(LC4, min(0.35 * max(eye.growth_deg_s, 0.0), MAX_DRIVE_MV), side=side)


def _encode_small_target(port: Port, v: SmallTarget) -> None:
    for side, strength in zip(SIDES, (v.left, v.right)):
        port.drive(LC9, level_mv(strength), side=side)
        port.drive(LC10, level_mv(strength), side=side)


def _encode_tilt(port: Port, v: Tilt) -> None:
    # Roll is split between the antennae, pitch goes to both. The sign of pitch
    # is lost: JO-C and JO-E prefer opposite deflections and are merged here.
    for side, roll in zip(SIDES, (max(v.roll_rad, 0.0), max(-v.roll_rad, 0.0))):
        port.drive(
            JO_WIND_GRAVITY,
            level_mv((abs(v.pitch_rad) + roll) / (math.pi / 2)),
            side=side,
        )


def _encode_leg_speed(port: Port, v: LegSpeed) -> None:
    for side, speed in zip(SIDES, (v.left, v.right)):
        port.fire(LEG_CHORDOTONAL, RECEPTOR_FULL_SCALE_HZ * min(abs(speed), 1.0), side=side)


def _encode_touch(port: Port, v: Touch) -> None:
    for side, contact in zip(SIDES, (v.left, v.right)):
        port.fire(LEG_TOUCH, RECEPTOR_FULL_SCALE_HZ * max(0.0, min(contact, 1.0)), side=side)


def _encode_taste(port: Port, v: Taste) -> None:
    for population, hz in (
        (SUGAR, v.sugar),
        (WATER, v.water),
        (SALT, v.salt),
        (BITTER, v.bitter),
    ):
        port.fire(population, hz)


def _encode_smell(port: Port, v: Smell) -> None:
    for side, antenna in zip(SIDES, (v.left, v.right)):
        for glomerulus, c in antenna.items():
            receptors = Population(f"ORN_{glomerulus}", {"type": f"ORN_{glomerulus}"})
            port.fire(receptors, 150.0 * c / (c + 0.5), side=side)  # flyverse-core


def see(image: Image) -> tuple[OpticFlow, Looming, SmallTarget]:
    """The camera encoder: de-rotate roll, split into two eyes, Farneback flow,
    robust radial expansion, small-dark-target detector (Strandbeest section 3). Stub."""
    return OpticFlow(), Looming(), SmallTarget()


def _encode_camera(port: Port, image: Image) -> None:
    if image is None:  # the blank value: nothing in view
        return
    flow, looming, target = see(image)
    _encode_optic_flow(port, flow)
    _encode_looming(port, looming)
    _encode_small_target(port, target)


_FLOW_CELLS = (*T4T5.values(), LLPC1, HS)
_PER_SIDE = "one value for every cell on a side; left and right populations are unequal"

OPTIC_FLOW = Sense(
    "optic_flow",
    OpticFlow,
    _FLOW_CELLS,
    Evidence.REPORTED,
    "Directional image motion per eye.",
    _encode_optic_flow,
    blank=OpticFlow(),
    reafferent=True,
    warning="the fly's own forward motion and a rolled camera both read as flow",
    engineered=("injection at graded cells (T4/T5)", "full-scale 300 deg/s", _PER_SIDE),
)
LOOMING = Sense(
    "looming",
    Looming,
    (LPLC2, LC4),
    Evidence.REPORTED,
    "An approaching object: angular size and growth rate per eye.",
    _encode_looming,
    blank=Looming(),
    reafferent=True,
    warning="self-motion leaks in through LC4; LPLC2 is the cleaner port",
    engineered=(
        "gains 0.2 mV/deg and 0.35 mV/(deg/s), capped at 30 mV (Strandbeest)",
        "size gated by growth",
        _PER_SIDE,
    ),
)
SMALL_TARGET = Sense(
    "small_target",
    SmallTarget,
    (LC9, LC10),
    Evidence.REPORTED,
    "A small dark moving object.",
    _encode_small_target,
    blank=SmallTarget(),
    warning="one project measures an onset burst downstream, another no response",
    engineered=("drive level", _PER_SIDE),
)
CAMERA = Sense(
    "camera",
    Image,
    (*_FLOW_CELLS, LPLC2, LC4, LC9, LC10),
    Evidence.REPORTED,
    "A raw frame. Shorthand for optic_flow + looming + small_target.",
    _encode_camera,
    blank=None,
    reafferent=True,
    warning="feature detectors are computed in ordinary code; the connectome's early visual wiring is bypassed",
    engineered=("the whole feature pipeline (`see`)",),
)
TILT = Sense(
    "tilt",
    Tilt,
    (JO_WIND_GRAVITY,),
    Evidence.PROPOSED,
    "Body tilt from an IMU's accelerometer.",
    _encode_tilt,
    blank=Tilt(),
    warning="these cells drive antennal grooming (Shiu) and are also the wind sense; no reviewed project feeds tilt into them successfully",
    engineered=("drive level", "pitch sign discarded"),
)
LEG_SPEED = Sense(
    "leg_speed",
    LegSpeed,
    (LEG_CHORDOTONAL,),
    Evidence.REPORTED,
    "How fast each side is actually moving.",
    _encode_leg_speed,
    blank=LegSpeed(),
    reafferent=True,
    warning="proprioceptive drive shifted unrelated pathways by 37 to 81% in flyverse-core",
    engineered=(
        "wheel speed stands in for joint movement",
        "position, movement and vibration cells are driven alike",
    ),
)
TOUCH = Sense(
    "touch",
    Touch,
    (LEG_TOUCH,),
    Evidence.REPORTED,
    "Contact on each side's legs: a bump switch or a short-range sensor.",
    _encode_touch,
    blank=Touch(),
    reafferent=True,
    warning="footfalls are touch too; lower the gain while walking",
    engineered=("rate at full contact",),
)
TASTE = Sense(
    "taste",
    Taste,
    (SUGAR, WATER, SALT, BITTER),
    Evidence.VALIDATED,
    "Taste receptor rates. Any scalar 'food' sensor can be mapped to sugar.",
    _encode_taste,
    blank=Taste(),
    engineered=("tastant assigned by cell type, which is approximate",),
)
SMELL = Sense(
    "smell",
    Smell,
    (ORN,),
    Evidence.PROPOSED,
    "Odour per antenna, by glomerulus.",
    _encode_smell,
    blank=Smell(),
    engineered=("rate law 150 c / (c + 0.5) Hz", "the odour-to-glomerulus table"),
)


# --------------------------------------------------------------------------
# Decoders: spike counts become a value. Their only input is the brain.
# --------------------------------------------------------------------------


class Meter:
    """Smoothed firing rate per cell of one population, in Hz."""

    def __init__(
        self, population: Population, side: Side | None = None, tau_ms: float = 100.0
    ) -> None:
        self.population = population
        self.side: Side | None = side
        self.tau_ms = tau_ms
        self.hz = 0.0
        self._seen = 0.0

    def update(self, brain: Brain, dt_ms: float) -> float:
        total = brain.spikes(self.population, side=self.side)
        new, self._seen = max(0.0, total - self._seen), total
        instant = new / brain.size(self.population, self.side) * 1000.0 / dt_ms
        self.hz += (1.0 - math.exp(-dt_ms / self.tau_ms)) * (instant - self.hz)
        return self.hz

    def reset(self) -> None:
        self.hz = self._seen = 0.0


class Decoder[T]:
    """Stateful readout. One instance per fly per action."""

    def step(self, brain: Brain, dt_ms: float) -> T:
        raise NotImplementedError

    def calibrate(self) -> None:
        """Take the present smoothed rates as rest. Call after warm-up, with actuators off."""

    def reset(self) -> None:
        """Forget everything, including calibration."""


@dataclass(frozen=True)
class Term:
    """One population's share of a decoded value."""

    population: Population
    weight: float = 1.0
    full_scale_hz: float = 50.0  # rate above rest that counts as "fully on"; hand-set


class Level(Decoder[float]):
    """0 to 1: weighted sum of each population's rate above rest, as a
    fraction of its full-scale rate."""

    def __init__(self, *terms: Term, tau_ms: float = 100.0) -> None:
        self.terms = terms
        self.meters = [Meter(t.population, None, tau_ms) for t in terms]
        self.rest = [0.0] * len(terms)

    def step(self, brain: Brain, dt_ms: float) -> float:
        total = 0.0
        for term, meter, rest in zip(self.terms, self.meters, self.rest):
            above = max(0.0, meter.update(brain, dt_ms) - rest)
            total += term.weight * min(1.0, above / term.full_scale_hz)
        return max(0.0, min(1.0, total))

    def calibrate(self) -> None:
        self.rest = [m.hz for m in self.meters]

    def reset(self) -> None:
        for meter in self.meters:
            meter.reset()
        self.rest = [0.0] * len(self.terms)


class Difference(Decoder[float]):
    """-1 to 1: left minus right, positive when the left side fires more.

    Two safeguards, both needed (review 3.6):
    - A baseline. These pairs fire unequally at rest in every model examined.
      It starts at the calibrated rest and follows the difference slowly.
    - An evidence gate. With rest subtracted, two silent neurons would read as
      a fixed turn. The output fades as the pair's activity falls below rest.
    """

    def __init__(
        self,
        *terms: Term,
        full_scale_hz: float = 25.0,
        tau_ms: float = 150.0,
        recenter_s: float | None = 8.0,
    ) -> None:
        self.terms, self.full_scale_hz, self.recenter_s = (
            terms,
            full_scale_hz,
            recenter_s,
        )
        self.left = [Meter(t.population, "left", tau_ms) for t in terms]
        self.right = [Meter(t.population, "right", tau_ms) for t in terms]
        self.rest_sum = 0.0  # left + right at calibration, for the gate
        self.baseline = 0.0  # left - right to subtract
        self._l = self._r = 0.0

    def step(self, brain: Brain, dt_ms: float) -> float:
        weight = sum(t.weight for t in self.terms)
        self._l = (
            sum(t.weight * m.update(brain, dt_ms) for t, m in zip(self.terms, self.left)) / weight
        )
        self._r = (
            sum(t.weight * m.update(brain, dt_ms) for t, m in zip(self.terms, self.right)) / weight
        )
        raw = self._l - self._r
        gate = min(1.0, (self._l + self._r) / self.rest_sum) if self.rest_sum else 1.0
        value = gate * (raw - self.baseline) / self.full_scale_hz
        if self.recenter_s:
            self.baseline += min(1.0, dt_ms / (self.recenter_s * 1000.0)) * (raw - self.baseline)
        return max(-1.0, min(1.0, value))

    def calibrate(self) -> None:
        self.rest_sum, self.baseline = self._l + self._r, self._l - self._r

    def reset(self) -> None:
        for meter in (*self.left, *self.right):
            meter.reset()
        self.rest_sum = self.baseline = self._l = self._r = 0.0


class Event(Decoder[bool]):
    """True on the tick a population fires `spikes` times within `window_ms`
    (all cells pooled), then nothing for `refractory_ms`.

    A rate cannot express this: a real loom is one or two Giant Fiber spikes.
    `veto` suppresses the event for a while, for example after the robot's own
    contact or turn has just caused the looming it sees.
    """

    def __init__(
        self,
        population: Population,
        *,
        spikes: float = 4.0,
        window_ms: float = 50.0,
        refractory_ms: float = 1000.0,
    ) -> None:
        self.population, self.spikes = population, spikes
        self.window_ms, self.refractory_ms = window_ms, refractory_ms
        self.reset()

    def step(self, brain: Brain, dt_ms: float) -> bool:
        self._now += dt_ms
        total = brain.spikes(self.population)
        self._recent.append((self._now, max(0.0, total - self._seen)))
        self._seen = total
        while self._recent and self._recent[0][0] <= self._now - self.window_ms:
            self._recent.popleft()
        if self._now < self._quiet_until:
            return False
        if sum(n for _, n in self._recent) < self.spikes:
            return False
        self._quiet_until = self._now + self.refractory_ms
        return True

    def veto(self, ms: float) -> None:
        self._quiet_until = max(self._quiet_until, self._now + ms)

    def reset(self) -> None:
        self._now = self._seen = self._quiet_until = 0.0
        self._recent: deque[tuple[float, float]] = deque()


class Switch(Decoder[bool]):
    """A level turned into on/off with two thresholds and a minimum dwell, so
    a behaviour does not flicker. A dead band is not enough for this."""

    def __init__(
        self,
        level: Decoder[float],
        *,
        on: float = 0.5,
        off: float = 0.3,
        dwell_ms: float = 400.0,
    ) -> None:
        self.level, self.on, self.off, self.dwell_ms = level, on, off, dwell_ms
        self.state, self._age = False, 0.0

    def step(self, brain: Brain, dt_ms: float) -> bool:
        value = self.level.step(brain, dt_ms)
        self._age += dt_ms
        wanted = value >= self.on if not self.state else value > self.off
        if wanted != self.state and self._age >= self.dwell_ms:
            self.state, self._age = wanted, 0.0
        return self.state

    def calibrate(self) -> None:
        self.level.calibrate()

    def reset(self) -> None:
        self.level.reset()
        self.state, self._age = False, 0.0


def _turn() -> Difference:
    return Difference(Term(DNA02, 1.0), Term(DNA01, 0.6))


REVERSE_ABOVE_HZ = 20.0  # MDN idles at about 13 Hz under strong sensory input
REVERSE_AFTER_MS = 200.0  # and bursts for a tick or two during looming


class WalkDecoder(Decoder[Walk]):
    """Forward from the walking descending neurons, turn from the steering
    pair, reverse when MDN stays above its idle for a whole window."""

    def __init__(self) -> None:
        self.forward = Level(
            Term(DNG100, 0.4, 30.0), Term(DNG97, 0.4, 30.0), Term(DNP09, 0.2, 30.0)
        )
        self.turn = _turn()
        self.mdn = Meter(MDN, tau_ms=150.0)
        self._reversing_ms = 0.0

    def step(self, brain: Brain, dt_ms: float) -> Walk:
        forward, turn = self.forward.step(brain, dt_ms), self.turn.step(brain, dt_ms)
        mdn = self.mdn.update(brain, dt_ms)
        self._reversing_ms = self._reversing_ms + dt_ms if mdn > REVERSE_ABOVE_HZ else 0.0
        if self._reversing_ms >= REVERSE_AFTER_MS:
            forward = -0.5 * min(1.0, mdn / (2 * REVERSE_ABOVE_HZ))
        return Walk(forward, turn)

    def calibrate(self) -> None:
        self.forward.calibrate()
        self.turn.calibrate()

    def reset(self) -> None:
        self.forward.reset()
        self.turn.reset()
        self.mdn.reset()
        self._reversing_ms = 0.0


BODY_MAP_ORDER: tuple[tuple[str, Side], ...] = tuple(
    (part, side) for part in MOTOR_DOMAINS.values() for side in SIDES
)
_DOMAIN_CELLS = [
    Population(part, {"superclass": ("vnc_motor", "cb_motor"), "subclass": code})
    for code, part in MOTOR_DOMAINS.items()
]


class BodyMapDecoder(Decoder[tuple[float, ...]]):
    """Firing rate in Hz per body part and side, in `BODY_MAP_ORDER`. For
    display: motor pools carry the cord's own background, not a command."""

    def __init__(self) -> None:
        self.meters = [Meter(p, s, 150.0) for p in _DOMAIN_CELLS for s in SIDES]

    def step(self, brain: Brain, dt_ms: float) -> tuple[float, ...]:
        return tuple(meter.update(brain, dt_ms) for meter in self.meters)

    def reset(self) -> None:
        for meter in self.meters:
            meter.reset()


# --------------------------------------------------------------------------
# Actions: population activity becomes a value
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Action[T]:
    """An output channel. `decoder` builds the stateful readout for one fly.

    `event=True` channels are discrete: a callback is called with no arguments
    when the event fires, instead of once per tick with a level.
    """

    name: str
    signal: Any  # the type T, for documentation and validation
    populations: tuple[Population, ...]
    evidence: Evidence
    doc: str
    rest: T
    decoder: Callable[[], Decoder[T]]
    event: bool = False
    warning: str = ""
    engineered: tuple[str, ...] = ()  # hand-set parts of the decoder

    def deliver(self, sink: Callable[..., None], value: T) -> None:
        if not self.event:
            sink(value)
        elif value:
            sink()


_TURN_PARTS = (
    "8 s baseline on left minus right",
    "evidence gate",
    "full-scale 25 Hz",
    "DNa01 weighted 0.6",
)

WALK = Action(
    "walk",
    Walk,
    (DNG100, DNG97, DNP09, DNA02, DNA01, MDN),
    Evidence.REPORTED,
    "Forward from DNg100 and DNg97 (DNp09 at a fifth), turn from DNa02 and "
    "DNa01 left minus right, reverse when MDN stays above 20 Hz for 200 ms.",
    rest=Walk(),
    decoder=WalkDecoder,
    warning="no reviewed MaleCNS project obtained a reliable forward signal; legged robots must supply their own gait",
    engineered=(
        *_TURN_PARTS,
        "forward weights and 30 Hz full scale",
        "reverse threshold and persistence",
    ),
)
STEER = Action(
    "steer",
    float,
    (DNA02, DNA01),
    Evidence.REPORTED,
    "Turn only, -1 (right) to 1 (left). For vehicles whose speed and altitude "
    "come from their own controller: no flight pathway has been identified.",
    rest=0.0,
    decoder=_turn,
    engineered=_TURN_PARTS,
)
ESCAPE = Action(
    "escape",
    bool,
    (GIANT_FIBER,),
    Evidence.REPORTED,
    "The Giant Fiber pair fired 4 times within 50 ms. Then quiet for 1 s.",
    rest=False,
    decoder=lambda: Event(GIANT_FIBER),
    event=True,
    warning="carries no direction; the clean response depends on injecting LC4/LPLC2 directly",
    engineered=("spike count, window and refractory period",),
)
FEED = Action(
    "feed",
    float,
    (MN9,),
    Evidence.VALIDATED,
    "Proboscis extension drive, 0 to 1.",
    rest=0.0,
    decoder=lambda: Level(Term(MN9, 1.0, 30.0), tau_ms=120.0),
    warning="one-sided on MaleCNS; the scale depends on the model preset",
    engineered=("30 Hz full scale",),
)
GROOM = Action(
    "groom",
    bool,
    (DNG62, DNGE078),
    Evidence.VALIDATED,
    "Antennal grooming is commanded.",
    rest=False,
    decoder=lambda: Switch(Level(Term(DNG62, 0.5, 40.0), Term(DNGE078, 0.5, 40.0))),
    engineered=("40 Hz full scale", "on 0.5, off 0.3, 400 ms dwell"),
)
BODY_MAP = Action(
    "body_map",
    tuple,
    (MOTOR,),
    Evidence.REPORTED,
    "Firing rate per body part and side, in BODY_MAP_ORDER, for display.",
    rest=(0.0,) * len(BODY_MAP_ORDER),
    decoder=BodyMapDecoder,
    warning="not a command: motor pools carry the nerve cord's own background activity",
)

SENSES: dict[str, Sense[Any]] = {
    s.name: s
    for s in (
        CAMERA,
        OPTIC_FLOW,
        LOOMING,
        SMALL_TARGET,
        TILT,
        LEG_SPEED,
        TOUCH,
        TASTE,
        SMELL,
    )
}
ACTIONS: dict[str, Action[Any]] = {a.name: a for a in (WALK, STEER, ESCAPE, FEED, GROOM, BODY_MAP)}


# --------------------------------------------------------------------------
# Timing and a stand-in robot for the examples
# --------------------------------------------------------------------------


class Pace:
    """Wall-clock pacing for a real-time run.

    Fly time is never skipped and never queued. When the brain is slower than
    real time the fly runs slow: lateness beyond `max_debt_ms` is written off
    instead of being chased, and `factor` reports fly time over wall time.
    """

    def __init__(self, max_debt_ms: float = 50.0) -> None:
        self.max_debt_ms = max_debt_ms
        self._start = time.monotonic()
        self._written_off_ms = 0.0
        self.factor = 1.0

    def wait(self, fly_ms: float) -> None:
        """Call after each tick with the fly time reached so far."""
        late_ms = (time.monotonic() - self._start) * 1000.0 - self._written_off_ms - fly_ms
        if late_ms < 0:
            time.sleep(-late_ms / 1000.0)
        elif late_ms > self.max_debt_ms:
            self._written_off_ms += late_ms - self.max_debt_ms
        elapsed_ms = (time.monotonic() - self._start) * 1000.0
        self.factor = fly_ms / elapsed_ms if elapsed_ms else 1.0


class SimRover:
    """A two-wheel robot with its own vocabulary, as a user's robot would have."""

    def __init__(self) -> None:
        self.wheels = (0.0, 0.0)

    def read_frame(self) -> Image | None:
        return None  # no new frame this tick

    def read_imu(self) -> tuple[float, float]:
        return 0.0, 0.0  # roll, pitch in radians

    def read_wheels(self) -> tuple[float, float]:
        return self.wheels

    def read_bumpers(self) -> tuple[bool, bool]:
        return False, False

    def set_wheels(self, left: float, right: float) -> None:
        self.wheels = (left, right)

    def jump(self) -> None:
        print("rover: jump")
