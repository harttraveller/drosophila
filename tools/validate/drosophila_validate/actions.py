"""What the fly does: every action the literature harness reads, under every stimulus.

Three questions, each under both model presets:

- **The walking drive.** The model is silent without input, so nothing in it starts
  a walk. The harness has a sensor value, `walk_drive`, that stands in for the urge
  a real fly has from inside. How does the forward command follow it, and does
  driving it start activity that does not stop?
- **What changes the fly's actions.** With the fly walking and with it standing,
  each stimulus is given for half a second and every action is read. This is the
  model's repertoire as the harness sees it.
- **A minute of it.** A walking fly meets food, image motion and a looming object in
  turn, and the position of a body that obeys its walking commands is followed.

Only the last part is compared with a control: whether a stimulus changes the
walking of a fly on the real wiring more than on a graph with the same neurons
connected at random. The rest describes and does not test.
"""

import math
from collections.abc import Mapping, Sequence
from dataclasses import dataclass

import numpy as np
import numpy.typing as npt
from drosophila import preset, rs
from drosophila.literal import ConditionName

from .literature import PATH
from .measure import graph_file, repository, table

type Floats = npt.NDArray[np.float64]

FLIES = 6
TICK_MS = 20.0
SENSORS, ACTUATORS = rs.channel_values()

LEGS = ("LF", "LM", "LH", "RF", "RM", "RH")

STIMULI: dict[str, dict[str, float]] = {
    "nothing": {},
    "sugar": {"taste_labellum.sugar": 1.0},
    "bitter": {"taste_labellum.bitter": 1.0},
    "high salt": {"taste_labellum.high_salt": 1.0},
    "water": {"taste_labellum.water": 1.0},
    "loom, left eye": {"loom_expansion.left": 1.5, "loom_size.left": 1.0},
    "image motion, left eye": {"flow_yaw.left": 5.0},
    "touch, left front leg": {"leg_contact.LF": 1.0},
    "all six legs touching": {f"leg_contact.{leg}": 1.0 for leg in LEGS},
    "wind on both antennae": {"antenna_deflection.left": 1.0, "antenna_deflection.right": 1.0},
    "smell, every glomerulus": {name: 1.0 for name in SENSORS if name.startswith("odor.")},
}

LEVELS = (
    "walk_forward",
    "walk_turn",
    "walk_halt",
    "flight_yaw",
    "proboscis_extend",
    "ingest",
    "groom.antenna",
    "groom.head",
    "groom.front_legs",
    "song.pulse",
    "abdomen_bend",
)
EVENTS = ("jump", "takeoff", "land")


def sensors(values: Mapping[str, float]) -> list[float]:
    out = [0.0] * len(SENSORS)
    for name, value in values.items():
        out[SENSORS.index(name)] = value
    return out


@dataclass(frozen=True, kw_only=True)
class Stretch:
    """What several flies did over one stretch of time."""

    actuators: Floats
    """Tick by fly by actuator value."""
    spikes_per_second: float
    """Over the whole network, mean over flies."""

    def level(self, name: str, *, last: float = 0.6) -> float:
        """An actuator's mean over the last part of the stretch and over flies."""
        ticks = self.actuators.shape[0]
        start = ticks - max(1, round(ticks * last))
        return float(self.actuators[start:, :, ACTUATORS.index(name)].mean())

    def per_fly(self, name: str, *, last: float = 0.6) -> Floats:
        """As `level`, for each fly."""
        ticks = self.actuators.shape[0]
        start = ticks - max(1, round(ticks * last))
        return self.actuators[start:, :, ACTUATORS.index(name)].mean(axis=0)

    def events(self, name: str) -> float:
        """How many times an event fired in the stretch, mean over flies."""
        return float(self.actuators[:, :, ACTUATORS.index(name)].sum(axis=0).mean())


class Flies:
    """Several flies on one graph, each with its own rig, ticked together."""

    def __init__(
        self,
        file: rs.GraphFile,
        graph: rs.Graph,
        model: Mapping[str, float],
        *,
        condition: ConditionName = "intact",
        seed: int = 0,
    ) -> None:
        harness = (repository() / PATH).read_text()
        self.flies = rs.Population(
            graph,
            [seed + fly for fly in range(FLIES)],
            kernel="lazy",
            precision="f32",
            model=model,
        )
        self.flies.count_neurons(True)
        self.steps = round(TICK_MS / self.flies.model["dt"])
        self.rigs = [rs.Rig(harness, file, condition=condition) for _ in range(FLIES)]
        for fly, rig in enumerate(self.rigs):
            rig.attach(self.flies, fly)

    def run(self, seconds: float, values: Mapping[str, float]) -> Stretch:
        """Holds these sensor values for a stretch and reads every tick."""
        given = sensors(values)
        ticks = round(seconds * 1000.0 / TICK_MS)
        out = np.zeros((ticks, FLIES, len(ACTUATORS)))
        for fly, rig in enumerate(self.rigs):
            self.flies.clear_counts(fly)
            rig.apply(self.flies, fly, given)
        for tick in range(ticks):
            self.flies.advance(self.steps)
            for fly, rig in enumerate(self.rigs):
                out[tick, fly] = rig.read(self.flies, fly, TICK_MS)
        spikes = sum(
            int(np.frombuffer(self.flies.neuron_counts(fly), dtype="<u4").sum())
            for fly in range(FLIES)
        )
        return Stretch(actuators=out, spikes_per_second=spikes / FLIES / seconds)


def number(value: float) -> str:
    return "0" if abs(value) < 0.005 else f"{value:+.2f}" if value < 0 else f"{value:.2f}"


def drive_curve(file: rs.GraphFile, graph: rs.Graph, model: Mapping[str, float]) -> None:
    """The forward command against the urge, and whether anything outlasts it."""
    body: list[Sequence[object]] = []
    for urge in (0.0, 0.1, 0.25, 0.5, 0.75, 1.0):
        flies = Flies(file, graph, model)
        during = flies.run(1.0, {"walk_drive": urge})
        after = flies.run(1.0, {})
        body.append([
            f"{urge:g}",
            number(during.level("walk_forward")),
            number(during.level("walk_turn")),
            f"{during.spikes_per_second:,.0f}",
            number(after.level("walk_forward")),
            f"{after.spikes_per_second:,.0f}",
        ])
    print(
        table(
            [
                "`walk_drive`",
                "Forward command",
                "Turn command",
                "All spikes/s",
                "Forward command, the second after",
                "All spikes/s, the second after",
            ],
            body,
        )
    )


def repertoire(
    file: rs.GraphFile, graph: rs.Graph, model: Mapping[str, float], urge: float
) -> None:
    """Every action under every stimulus, with the fly walking or standing."""
    body: list[Sequence[object]] = []
    for name, values in STIMULI.items():
        flies = Flies(file, graph, model)
        flies.run(0.5, {"walk_drive": urge})
        stretch = flies.run(0.5, {"walk_drive": urge, **values})
        body.append([
            name,
            *(number(stretch.level(level)) for level in LEVELS),
            *(number(stretch.events(event)) for event in EVENTS),
            f"{stretch.spikes_per_second:,.0f}",
        ])
    print(table(["Stimulus", *LEVELS, *EVENTS, "All spikes/s"], body))


SCHEDULE: tuple[tuple[float, float, str], ...] = (
    (15.0, 20.0, "sugar"),
    (30.0, 35.0, "image motion, left eye"),
    (45.0, 45.5, "loom, left eye"),
)
TOP_SPEED = 30.0  # mm/s at a forward command of 1
TOP_TURN = math.radians(300.0)  # rad/s at a turn command of 1


def minute(file: rs.GraphFile, graph: rs.Graph, model: Mapping[str, float]) -> None:
    """A walking fly for a minute, with a body that obeys its walking commands."""
    flies = Flies(file, graph, model)
    x = np.zeros(FLIES)
    y = np.zeros(FLIES)
    heading = np.zeros(FLIES)
    body: list[Sequence[object]] = []
    for start in range(0, 60, 5):
        pieces: list[tuple[float, dict[str, float], str]] = []
        cursor = float(start)
        for begin, end, name in SCHEDULE:
            if begin < start + 5 and end > start:
                if begin > cursor:
                    pieces.append((begin - cursor, {}, ""))
                pieces.append((min(end, start + 5.0) - max(begin, cursor), STIMULI[name], name))
                cursor = min(end, start + 5.0)
        if cursor < start + 5:
            pieces.append((start + 5.0 - cursor, {}, ""))

        stretches: list[Stretch] = []
        for seconds, values, _ in pieces:
            stretch = flies.run(seconds, {"walk_drive": 0.5, **values})
            stretches.append(stretch)
            forward = stretch.actuators[:, :, ACTUATORS.index("walk_forward")]
            turn = stretch.actuators[:, :, ACTUATORS.index("walk_turn")]
            halt = stretch.actuators[:, :, ACTUATORS.index("walk_halt")]
            for tick in range(forward.shape[0]):
                speed = TOP_SPEED * forward[tick] * (1.0 - halt[tick])
                heading += TOP_TURN * turn[tick] * TICK_MS / 1000.0
                x += speed * np.cos(heading) * TICK_MS / 1000.0
                y += speed * np.sin(heading) * TICK_MS / 1000.0
        actuators = np.concatenate([stretch.actuators for stretch in stretches])
        whole = Stretch(
            actuators=actuators,
            spikes_per_second=float(np.mean([s.spikes_per_second for s in stretches])),
        )
        body.append([
            f"{start} to {start + 5}",
            ", ".join(name for _, _, name in pieces if name) or "",
            number(whole.level("walk_forward", last=1.0)),
            number(whole.level("walk_turn", last=1.0)),
            number(whole.level("proboscis_extend", last=1.0)),
            number(whole.events("jump")),
            f"{math.hypot(float(x.mean()), float(y.mean())):.0f}",
            f"{math.degrees(float(heading.mean())):+.0f}",
            f"{whole.spikes_per_second:,.0f}",
        ])
    print(
        table(
            [
                "Seconds",
                "Given",
                "Forward command",
                "Turn command",
                "Proboscis",
                "Jumps",
                "Distance from the start, mm",
                "Heading, degrees to the left",
                "All spikes/s",
            ],
            body,
        )
    )


REWIRINGS = 2
CONDITIONS: tuple[tuple[ConditionName, tuple[int, ...]], ...] = (
    ("intact", (0,)),
    ("rewired", tuple(range(1, REWIRINGS + 1))),
)


def against_rewired(file: rs.GraphFile, model: Mapping[str, float]) -> None:
    """Does a stimulus change a walking fly's commands because of the wiring? The
    same second of walking and second of stimulus, on the real graph and on graphs
    in which every neuron keeps its numbers of inputs and outputs, its weights and
    its sign but is connected at random."""

    def text(values: Floats) -> str:
        return f"{values.mean():.2f} ± {values.std():.2f}"

    body: list[Sequence[object]] = []
    for name in ("sugar", "bitter", "loom, left eye", "image motion, left eye"):
        row: list[object] = [name]
        for condition, seeds in CONDITIONS:
            before: list[Floats] = []
            during: list[Floats] = []
            turn: list[Floats] = []
            for seed in seeds:
                graph = rs.control_graph(file.graph(), condition, seed)
                flies = Flies(file, graph, model, condition=condition, seed=seed * FLIES)
                before.append(flies.run(1.0, {"walk_drive": 0.5}).per_fly("walk_forward"))
                stretch = flies.run(1.0, {"walk_drive": 0.5, **STIMULI[name]})
                during.append(stretch.per_fly("walk_forward"))
                turn.append(stretch.per_fly("walk_turn"))
            row += [
                text(np.concatenate(before)),
                text(np.concatenate(during)),
                text(np.concatenate(turn)),
            ]
        body.append(row)
    header = ["Stimulus"]
    for graph_name in ("real graph", "rewired graph"):
        header += [
            f"Forward before, {graph_name}",
            f"Forward during, {graph_name}",
            f"Turn during, {graph_name}",
        ]
    print(table(header, body))


def run() -> None:
    for model in (preset.SETTLED, preset.SHIU):
        file = graph_file("malecns-v1.0", model.policy())
        graph = file.graph()
        print(f"\n## Model `{model.name}`, graph file id {file.id[:16]}. {FLIES} flies, mean.\n")
        print("The walking drive, held for 1 s:\n")
        drive_curve(file, graph, model.model)
        for urge, state in ((0.5, "walking (`walk_drive` 0.5)"), (0.0, "standing")):
            print(f"\nEvery action, 0.5 s of each stimulus, the fly {state}:\n")
            repertoire(file, graph, model.model, urge)
        if model is preset.SETTLED:
            print("\nA minute, `walk_drive` 0.5 throughout:\n")
            minute(file, graph, model.model)
            print(
                f"\nA walking fly's commands, a second before and a second during each "
                f"stimulus, on the real graph ({FLIES} flies) and on {REWIRINGS} rewired "
                f"graphs ({REWIRINGS * FLIES} flies). Mean and standard deviation over flies:\n"
            )
            against_rewired(file, model.model)
