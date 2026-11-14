"""The four short pathways of the literature harness, each against three controls.

Each pathway is given its stimulus through the harness for 0.5 s, on the left side
where the stimulus has a side, and read at the neurons the harness's action reads.
The same run is repeated:

- **blank**: with every sensor at zero;
- **crossed**: with left and right exchanged in the input, so a response that
  depends on the wiring's sides moves to the other side;
- **rewired**: on a graph in which every neuron keeps its numbers of inputs and
  outputs, its weights and its sign, but is connected at random.

A pathway beats a control when its response differs from the control's by more
than 3 standard errors of the difference, over 12 flies each.
"""

from dataclasses import dataclass

import numpy as np
import numpy.typing as npt
from drosophila import preset, rs
from drosophila.literal import ConditionName

from .literature import PATH
from .measure import Run, graph_file, repository, table

type Floats = npt.NDArray[np.float64]

FLIES = 12
SECONDS = 0.5
REWIRINGS = 3


@dataclass(frozen=True, kw_only=True)
class Pathway:
    name: str
    sensors: dict[str, float]
    """Sensor values by name (`loom_expansion.left`)."""
    readout: dict[str, list[str]]
    """The selector of the neurons read, without a side."""
    sided: bool
    """Whether the stimulus is on one side, so that crossing means something."""


PATHWAYS = [
    Pathway(
        name="sugar to MN9",
        sensors={"taste_labellum.sugar": 1.0},
        readout={"type": ["MN9"]},
        sided=False,
    ),
    Pathway(
        name="looming to the Giant Fiber",
        sensors={"loom_expansion.left": 1.5, "loom_size.left": 1.0},
        readout={"type": ["DNp01"]},
        sided=True,
    ),
    Pathway(
        name="image motion to DNa02",
        sensors={"flow_yaw.left": 5.0},
        readout={"type": ["DNa02"]},
        sided=True,
    ),
    Pathway(
        name="leg touch to front leg motor neurons",
        sensors={"leg_contact.LF": 1.0},
        readout={"superclass": ["vnc_motor"], "subclass": ["fl"]},
        sided=True,
    ),
]


@dataclass(frozen=True, kw_only=True)
class Response:
    """What the readout did in each fly: spikes per second per neuron."""

    left: Floats
    right: Floats

    @property
    def both(self) -> Floats:
        return (self.left + self.right) / 2

    @property
    def asymmetry(self) -> Floats:
        return self.left - self.right


def apart(a: Floats, b: Floats) -> tuple[float, bool]:
    """The difference of two means in standard errors, and whether it exceeds 3."""
    error = float(np.sqrt(a.var(ddof=1) / len(a) + b.var(ddof=1) / len(b)))
    difference = float(a.mean() - b.mean())
    if error < 1e-12:
        # Flies driven by a held current alone are identical: there is no spread.
        return (0.0, False) if abs(difference) < 1e-12 else (float("inf"), True)
    return difference / error, abs(difference / error) > 3.0


def measure(
    file: rs.GraphFile,
    harness: str,
    model: dict[str, float],
    pathway: Pathway,
    condition: ConditionName,
) -> Response:
    names, _ = rs.channel_values()
    sensors = [0.0] * len(names)
    for name, value in pathway.sensors.items():
        sensors[names.index(name)] = value
    side = file.neuron_text("side")
    rows = file.select(pathway.readout)
    left = [row for row in rows if side[row] == "L"]
    right = [row for row in rows if side[row] == "R"]

    lefts: list[Floats] = []
    rights: list[Floats] = []
    # One graph for the conditions that keep the wiring; a few rewirings otherwise,
    # the flies shared out among them.
    seeds = list(range(1, REWIRINGS + 1)) if condition == "rewired" else [0]
    for index, graph_seed in enumerate(seeds):
        graph = rs.control_graph(file.graph(), condition, graph_seed)
        flies = FLIES // len(seeds)
        run = Run(graph, flies, seed=index * flies, model=model)
        for fly in range(flies):
            rig = rs.Rig(harness, file, condition=condition)
            rig.attach(run.flies, fly)
            rig.apply(run.flies, fly, sensors)
        run.flies.count_neurons(True)
        counts = run.advance(SECONDS)
        lefts.append(counts.rate(left))
        rights.append(counts.rate(right))
    return Response(left=np.concatenate(lefts), right=np.concatenate(rights))


def spread(values: Floats) -> str:
    return f"{values.mean():.1f} ± {values.std():.1f}"


def run() -> None:
    harness = (repository() / PATH).read_text()
    verdicts: list[list[object]] = []
    for model in (preset.SETTLED, preset.SHIU):
        file = graph_file("malecns-v1.0", model.policy())
        print(
            f"\nModel `{model.name}`, graph file id {file.id[:16]}, harness {rs.harness_id(harness)[:16]}."
        )
        print(f"{FLIES} flies per condition, {SECONDS} s of stimulus. Hz per neuron.\n")
        body: list[list[object]] = []
        for pathway in PATHWAYS:
            intact = measure(file, harness, model.model, pathway, "intact")
            blank = measure(file, harness, model.model, pathway, "blank_input")
            crossed = measure(file, harness, model.model, pathway, "sides_crossed")
            rewired = measure(file, harness, model.model, pathway, "rewired")

            z_blank, beats_blank = apart(intact.both, blank.both)
            z_rewired, beats_rewired = apart(intact.both, rewired.both)
            if pathway.sided:
                z_crossed, beats_crossed = apart(intact.asymmetry, crossed.asymmetry)
                crossed_text = f"{spread(crossed.asymmetry)} ({z_crossed:+.1f})"
            else:
                beats_crossed = True
                crossed_text = "no side to cross"
            body.append([
                pathway.name,
                spread(intact.left),
                spread(intact.right),
                f"{spread(blank.both)} ({z_blank:+.1f})",
                f"{spread(intact.asymmetry)}",
                crossed_text,
                f"{spread(rewired.both)} ({z_rewired:+.1f})",
            ])
            wins = [beats_blank and z_blank > 0, beats_crossed, beats_rewired and z_rewired > 0]
            verdicts.append([
                model.name,
                pathway.name,
                "yes" if wins[0] else "no",
                ("yes" if wins[1] else "no") if pathway.sided else "not applicable",
                "yes" if wins[2] else "no",
                "yes" if all(wins) else "no",
            ])
            print(table(HEADER, [body[-1]]).splitlines()[-1], flush=True)
        print()
        print(table(HEADER, body))
    print(
        "\nDoes the pathway beat the control (more than 3 standard errors, in the right direction)?\n"
    )
    print(
        table(
            ["Model", "Pathway", "Blank input", "Crossed sides", "Rewired graph", "All that apply"],
            verdicts,
        )
    )


HEADER = [
    "Pathway",
    "Readout, left",
    "Readout, right",
    "Blank input, both sides (standard errors from intact)",
    "Left minus right, intact",
    "Left minus right, crossed (standard errors from intact)",
    "Rewired graph, both sides (standard errors from intact)",
]
