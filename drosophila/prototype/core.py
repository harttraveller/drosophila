"""Shared vocabulary for the API prototypes.

Everything here is the part that does not change between the prototypes: which
neuron populations exist, which "fly features" (channels) are built on them,
what value each channel carries, and the neuron-level handle on the simulation.
The prototype modules differ only in how a user attaches their own code to
these channels.

Nothing here simulates anything. `Brain` records what it is told and reports
0 Hz for every population, so the examples run and exercise the plumbing only.

Sources: meta/agent/docs/research-and-design.md (sections 4, 6, 7, 9) and the
Strandbeest write-up in meta/resource/. Gains marked UNCALIBRATED are
placeholders. Population selectors are free text until the data layer defines a
real annotation query.
"""

from __future__ import annotations

import time
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass, field
from enum import Enum
from typing import Any, Literal

type Image = Any  # H x W x 3 uint8 array once numpy is a dependency
type Side = Literal["left", "right"]
SIDES: tuple[Side, Side] = ("left", "right")

TICK_MS = 20.0  # one control tick of fly time; user code runs once per tick
STEP_MS = 0.1  # kernel substep; 200 per tick
UNCALIBRATED = 1.0  # placeholder gain


# --------------------------------------------------------------------------
# Neuron populations
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Population:
    """A named group of neurons, resolved against the annotation table."""

    name: str
    select: str  # placeholder for an annotation query
    count: int | None = None  # cells in MaleCNS v1.0 where the sources give it


T4T5 = {
    d: Population(f"T4{s}/T5{s}", f"type in (T4{s}, T5{s})")
    for d, s in (
        ("front_to_back", "a"),
        ("back_to_front", "b"),
        ("upward", "c"),
        ("downward", "d"),
    )
}
LLPC1 = Population("LLPC1", "type = LLPC1", 72)
LPLC2 = Population("LPLC2", "type = LPLC2")
LC4 = Population("LC4", "type = LC4")
LC9 = Population("LC9", "type = LC9")
LC10 = Population("LC10c/d", "type in (LC10c, LC10d)")
JO_CE = Population("JO-CE", "Johnston's organ gravity cells")
LEG_CHORDOTONAL = Population("leg chordotonal", "femoral chordotonal organ afferents")
SUGAR = Population("sugar GRN", "labellar taste neurons, sugar", 34)
WATER = Population("water GRN", "labellar taste neurons, water", 17)
SALT = Population("high-salt GRN", "labellar taste neurons, high salt", 26)
BITTER = Population("bitter GRN", "labellar taste neurons, bitter", 38)

DNA02 = Population("DNa02", "type = DNa02", 2)
DNP09 = Population("DNp09", "type = DNp09", 2)
MDN = Population("MDN", "type = MDN")
GIANT_FIBER = Population("Giant Fiber", "type = DNp01", 2)
MN9 = Population("MN9", "type = MN9", 2)
LEG_MOTOR = Population("leg motor pools", "motor neurons of T1-T3 legs")
MOTOR = Population("motor neurons", "superclass = motor", 815)


# --------------------------------------------------------------------------
# Model configuration and the neuron-level handle
# --------------------------------------------------------------------------


@dataclass(frozen=True)
class Model:
    """Everything about the simulation that is not input or output wiring."""

    weight_mv: float = 0.275  # per synaptic contact
    sign_overrides: Mapping[str, int] = field(
        default_factory=dict
    )  # cell type -> +1 / -1
    threshold_gap_mv: Mapping[str, float] = field(
        default_factory=dict
    )  # cell type -> mV above rest
    adaptation: Literal["off", "uniform", "per_class"] = "off"
    control: Literal["rewired", "shuffled_sign"] | None = None  # research doc 8.7

    @classmethod
    def shiu(cls) -> Model:
        """Shiu et al. 2024, unmodified."""
        return cls()

    @classmethod
    def strandbeest(cls) -> Model:
        """The Strandbeest rig's "live model": Shiu plus five recorded deviations."""
        return cls(
            weight_mv=0.31,
            sign_overrides={
                "lLN1_bc": -1,
                "GLNO": -1,
            },  # plus class-majority sign for unpredicted cells
            threshold_gap_mv={"Kenyon cell": 21.5},
        )


class Brain:
    """Neuron-level access to one simulated nervous system.

    This is the surface the Rust kernel would sit behind. All four prototypes
    are built on it, and it is also the open-loop experiment interface
    ("hold 15 mV on LC9 for 0.5 s, read DNp09").
    """

    def __init__(
        self, model: Model | None = None, dataset: str = "malecns-1.0"
    ) -> None:
        self.model = model or Model.shiu()
        self.dataset = dataset
        self.time_ms = 0.0
        self.inputs: dict[tuple[str, Side | None], tuple[str, float]] = {}

    def drive(
        self, population: Population, mv: float, *, side: Side | None = None
    ) -> None:
        """Hold a steady depolarisation on a population until replaced."""
        self.inputs[population.name, side] = ("mV", mv)

    def fire(
        self, population: Population, hz: float, *, side: Side | None = None
    ) -> None:
        """Hold Poisson input at a rate on a population until replaced."""
        self.inputs[population.name, side] = ("Hz", hz)

    def silence(self, population: Population) -> None:
        """Zero every connection to and from a population."""

    def advance(self, ms: float = TICK_MS) -> None:
        """Run the kernel for `ms` of fly time."""
        self.time_ms += ms

    def rate(self, population: Population, *, side: Side | None = None) -> float:
        """Mean firing rate in Hz over the last `advance`. Null kernel: always 0."""
        return 0.0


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
    """An expanding patch seen by one eye."""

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
class Taste:
    """Receptor firing rates in Hz."""

    sugar: float = 0.0
    water: float = 0.0
    salt: float = 0.0
    bitter: float = 0.0


@dataclass(frozen=True)
class Walk:
    forward: float = 0.0  # -1 (reverse) to 1
    turn: float = 0.0  # -1 (right) to 1 (left), like ROS angular.z

    def wheels(self) -> tuple[float, float]:
        """Differential-drive mix: (left, right), each -1 to 1."""
        clamp = lambda x: max(-1.0, min(1.0, x))  # noqa: E731
        return clamp(self.forward - self.turn), clamp(self.forward + self.turn)


# --------------------------------------------------------------------------
# Channels: the "fly features"
# --------------------------------------------------------------------------


class Evidence(Enum):
    VALIDATED = "peer-reviewed pathway"
    REPORTED = "measured by one hobby project, not reproduced here"
    PROPOSED = "untested"


@dataclass(frozen=True)
class Sense[T]:
    """An input channel: a value of type T becomes drive on populations."""

    name: str
    signal: Any  # the type T, for documentation and validation
    populations: tuple[Population, ...]
    evidence: Evidence
    doc: str
    encoder: Callable[[Brain, T], None]

    def encode(self, brain: Brain, value: T) -> None:
        self.encoder(brain, value)


@dataclass(frozen=True)
class Action[T]:
    """An output channel: population firing rates become a value of type T.

    `event=True` channels are discrete: a callback is called with no arguments
    when the event fires, instead of once per tick with a level.
    """

    name: str
    signal: Any  # the type T, for documentation and validation
    populations: tuple[Population, ...]
    evidence: Evidence
    doc: str
    rest: T
    event: bool = False

    def decode(self, brain: Brain) -> T:
        """Null decoder. The real ones carry state per fly (a slow baseline of
        about 4.5 s, a dead band, a persistence window for reverse), so this
        becomes a factory for a stateful decoder object."""
        return self.rest

    def deliver(self, sink: Callable[..., None], value: T) -> None:
        if not self.event:
            sink(value)
        elif value:
            sink()


def _encode_optic_flow(brain: Brain, v: OpticFlow) -> None:
    for side, eye in zip(SIDES, (v.left, v.right)):
        for direction, population in T4T5.items():
            brain.drive(population, UNCALIBRATED * getattr(eye, direction), side=side)
        brain.drive(LLPC1, UNCALIBRATED * eye.front_to_back, side=side)


def _encode_looming(brain: Brain, v: Looming) -> None:
    for side, eye in zip(SIDES, (v.left, v.right)):
        brain.drive(LPLC2, min(0.2 * eye.size_deg, 30.0), side=side)
        brain.drive(LC4, min(0.35 * eye.growth_deg_s, 30.0), side=side)


def _encode_small_target(brain: Brain, v: SmallTarget) -> None:
    for side, strength in zip(SIDES, (v.left, v.right)):
        brain.drive(LC9, UNCALIBRATED * strength, side=side)
        brain.drive(LC10, UNCALIBRATED * strength, side=side)


def _encode_tilt(brain: Brain, v: Tilt) -> None:
    # Roll is split between the antennae, pitch goes to both.
    brain.drive(
        JO_CE, UNCALIBRATED * (abs(v.pitch_rad) + max(v.roll_rad, 0.0)), side="left"
    )
    brain.drive(
        JO_CE, UNCALIBRATED * (abs(v.pitch_rad) + max(-v.roll_rad, 0.0)), side="right"
    )


def _encode_leg_speed(brain: Brain, v: LegSpeed) -> None:
    brain.drive(LEG_CHORDOTONAL, UNCALIBRATED * abs(v.left), side="left")
    brain.drive(LEG_CHORDOTONAL, UNCALIBRATED * abs(v.right), side="right")


def _encode_taste(brain: Brain, v: Taste) -> None:
    for population, hz in (
        (SUGAR, v.sugar),
        (WATER, v.water),
        (SALT, v.salt),
        (BITTER, v.bitter),
    ):
        brain.fire(population, hz)


def see(image: Image) -> tuple[OpticFlow, Looming, SmallTarget]:
    """The camera encoder: split into two eyes, Farneback flow, robust radial
    expansion, small-dark-target detector (Strandbeest section 3). Stub."""
    return OpticFlow(), Looming(), SmallTarget()


def _encode_camera(brain: Brain, image: Image) -> None:
    flow, looming, target = see(image)
    _encode_optic_flow(brain, flow)
    _encode_looming(brain, looming)
    _encode_small_target(brain, target)


_VISION = (*T4T5.values(), LLPC1)

OPTIC_FLOW = Sense(
    "optic_flow",
    OpticFlow,
    _VISION,
    Evidence.REPORTED,
    "Directional image motion per eye.",
    _encode_optic_flow,
)
LOOMING = Sense(
    "looming",
    Looming,
    (LPLC2, LC4),
    Evidence.REPORTED,
    "An approaching object: angular size and growth rate per eye.",
    _encode_looming,
)
SMALL_TARGET = Sense(
    "small_target",
    SmallTarget,
    (LC9, LC10),
    Evidence.REPORTED,
    "A small dark moving object. Gives only an onset burst downstream.",
    _encode_small_target,
)
CAMERA = Sense(
    "camera",
    Image,
    (*_VISION, LPLC2, LC4, LC9, LC10),
    Evidence.REPORTED,
    "A raw frame. Shorthand for optic_flow + looming + small_target.",
    _encode_camera,
)
TILT = Sense(
    "tilt",
    Tilt,
    (JO_CE,),
    Evidence.REPORTED,
    "Body tilt from an IMU's accelerometer.",
    _encode_tilt,
)
LEG_SPEED = Sense(
    "leg_speed",
    LegSpeed,
    (LEG_CHORDOTONAL,),
    Evidence.REPORTED,
    "How fast each side is actually moving.",
    _encode_leg_speed,
)
TASTE = Sense(
    "taste",
    Taste,
    (SUGAR, WATER, SALT, BITTER),
    Evidence.VALIDATED,
    "Taste receptor rates. Any scalar 'food' sensor can be mapped to sugar.",
    _encode_taste,
)

WALK = Action(
    "walk",
    Walk,
    (DNA02, LEG_MOTOR, DNP09, MDN),
    Evidence.REPORTED,
    "Turn from DNa02 left minus right, throttle from the leg motor pools, "
    "reverse when MDN out-spikes forward for a whole window.",
    rest=Walk(),
)
ESCAPE = Action(
    "escape",
    bool,
    (GIANT_FIBER,),
    Evidence.REPORTED,
    "The Giant Fiber fired.",
    rest=False,
    event=True,
)
FEED = Action(
    "feed",
    float,
    (MN9,),
    Evidence.VALIDATED,
    "Proboscis extension drive, 0 to 1.",
    rest=0.0,
)
BODY_MAP = Action(
    "body_map",
    dict,
    (MOTOR,),
    Evidence.REPORTED,
    "Firing rate above baseline per muscle group, for display.",
    rest={},
)

SENSES: dict[str, Sense[Any]] = {
    s.name: s
    for s in (CAMERA, OPTIC_FLOW, LOOMING, SMALL_TARGET, TILT, LEG_SPEED, TASTE)
}
ACTIONS: dict[str, Action[Any]] = {a.name: a for a in (WALK, ESCAPE, FEED, BODY_MAP)}


# --------------------------------------------------------------------------
# Timing and a stand-in robot for the examples
# --------------------------------------------------------------------------


def ticks(seconds: float, *, realtime: bool = False) -> Iterator[int]:
    """Yield once per tick. Lockstep by default; `realtime` sleeps so fly time
    does not run ahead of the wall clock. Falling behind is an open question."""
    start = time.monotonic()
    for i in range(round(seconds * 1000 / TICK_MS)):
        yield i
        if realtime:
            time.sleep(max(0.0, start + (i + 1) * TICK_MS / 1000 - time.monotonic()))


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

    def set_wheels(self, left: float, right: float) -> None:
        self.wheels = (left, right)

    def jump(self) -> None:
        print("rover: jump")
