"""The networks the golden files are made from. Nothing here uses Brian2."""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from drosophila import rs

STEP_MS = 0.1
"""The step every golden file is run at, in milliseconds."""


@dataclass(frozen=True, kw_only=True)
class Case:
    """One network, its input and how long to run it."""

    name: str
    description: str
    neurons: int
    edges: Sequence[tuple[int, int, int]]
    """(source, target, signed contact count)."""
    steps: int
    events: Sequence[tuple[int, int]] = ()
    """Input events as (step, neuron), ascending."""
    every_step: Sequence[int] = ()
    """Neurons given one input event at every step, through Brian2's `PoissonInput`
    at a rate of one event per step, which leaves nothing to chance."""
    exempt: Sequence[int] = ()
    """Neurons with no refractory period."""
    silenced: Sequence[int] = ()
    """Neurons whose outgoing weights are set to zero, as the published model does."""
    currents: Sequence[tuple[int, float]] = ()
    """Held currents as (neuron, millivolts): a constant term in the neuron's voltage
    equation, which the published model does not have."""
    trace: bool = False
    """Whether to store every neuron's voltage and synaptic variable at every step."""
    provenance: str = ""
    """Where the network came from, if it was not made up."""
    min_spikes: int = 0
    """The case is refused if Brian2 produces fewer spikes: too quiet to test anything."""


def train(neuron: int, steps: Sequence[int]) -> list[tuple[int, int]]:
    return [(step, neuron) for step in steps]


def merged(*trains: Sequence[tuple[int, int]]) -> list[tuple[int, int]]:
    return sorted(event for events in trains for event in events)


def small_cases() -> list[Case]:
    """Six hand-made networks of two or three neurons, each aimed at one rule."""
    return [
        Case(
            name="rest",
            description=(
                "Three connected neurons and no input. Nothing fires and every voltage stays "
                "exactly at rest."
            ),
            neurons=3,
            edges=[(0, 1, 500), (1, 2, -300), (2, 0, 40)],
            steps=200,
            trace=True,
        ),
        Case(
            name="delay-and-refractory",
            description=(
                "Neuron 0 is given input events before, at and after the end of its refractory "
                "period, and its spikes reach neuron 1 both while neuron 1 can receive and while "
                "it is frozen. Fixes the delay (18 steps), the length of the frozen period "
                "(21 steps), and that input to a frozen neuron is dropped, not held."
            ),
            neurons=2,
            edges=[(0, 1, 1000)],
            steps=700,
            # Neuron 0 fires at step 1 and is frozen for steps 2 to 22. Events at 10 and
            # 22 fall inside that; the one at 23 is the first that can count.
            events=train(0, [0, 10, 22, 23, 24, 60, 300, 345, 346]),
            trace=True,
            min_spikes=6,
        ),
        Case(
            name="mixed-sign-convergence",
            description=(
                "Neuron 2 receives excitation from neuron 0 and inhibition from neuron 1: first "
                "each alone, then both in the same step, then one step apart. Fixes that "
                "contacts of both signs arriving together are summed."
            ),
            neurons=3,
            edges=[(0, 2, 600), (1, 2, -400), (2, 0, -50)],
            steps=2400,
            events=merged(
                train(0, [0, 600, 1200, 1800]),
                train(1, [300, 600, 1201, 1799]),
            ),
            trace=True,
            min_spikes=9,
        ),
        Case(
            name="silencing",
            description=(
                "A chain 0 to 1 to 2 with neuron 1 silenced: it fires when neuron 0 does, and "
                "neuron 2 never hears of it."
            ),
            neurons=3,
            edges=[(0, 1, 1000), (1, 2, 1000)],
            steps=600,
            events=train(0, [0, 100, 250]),
            silenced=[1],
            trace=True,
            min_spikes=6,
        ),
        Case(
            name="input-erased-by-reset",
            description=(
                "Input that reaches a neuron in the very step it fires is erased by the reset. "
                "Neuron 1 gets a second input event in its firing step; neuron 2 gets a strong "
                "spike from neuron 0 in its firing step. Neither fires again."
            ),
            neurons=3,
            edges=[(0, 2, 1000)],
            steps=500,
            # Neuron 0 fires at step 1, so its spike arrives at step 19. Neuron 2 is
            # kicked at step 18 and fires at step 19.
            events=merged(train(0, [0]), train(1, [0, 1]), train(2, [18])),
            trace=True,
            min_spikes=3,
        ),
        Case(
            name="input-every-step",
            description=(
                "Brian2's own PoissonInput at one event per step. Neuron 0 has no refractory "
                "period, as every driven neuron of the published model, and fires every second "
                "step. Neuron 1 keeps its refractory period and fires every 23rd. Neuron 2 "
                "integrates neuron 0's spike train."
            ),
            neurons=3,
            edges=[(0, 2, 3), (1, 2, -20)],
            steps=1500,
            every_step=[0, 1],
            exempt=[0],
            trace=True,
            min_spikes=800,
        ),
    ]


def current_case() -> Case:
    """Three neurons under held currents, which the published model does not use."""
    return Case(
        name="held-current",
        description=(
            "Held currents, a term this project adds to the voltage equation. Neuron 0 holds "
            "15 mV and fires every 147 steps: 126 to climb the 7 mV to threshold, 21 frozen. "
            "Neuron 1 holds exactly the threshold's 7 mV and never fires alone, but fires "
            "when neuron 0's spikes arrive. Neuron 2 holds a negative current that neuron 1's "
            "spikes must first overcome."
        ),
        neurons=3,
        edges=[(0, 1, 30), (1, 2, 400)],
        steps=3000,
        events=train(2, [1500]),
        currents=[(0, 15.0), (1, 7.0), (2, -20.0)],
        trace=True,
        min_spikes=25,
    )


def autapse_case() -> Case:
    """Four neurons, seven edges, one of them from a neuron to itself."""
    return Case(
        name="four-neurons-with-self-connection",
        description=(
            "Four neurons with seven edges of mixed sign, including a connection from neuron 0 "
            "to itself, driven by two regular trains with a pause. The tests replay it at two "
            "call lengths."
        ),
        neurons=4,
        edges=[
            (0, 0, 364),
            (0, 1, 127),
            (1, 2, -73),
            (2, 3, 164),
            (3, 0, -55),
            (1, 3, 73),
            (2, 1, -36),
        ],
        steps=900,
        events=merged(
            train(0, range(0, 400, 31)),
            train(2, range(500, 900, 47)),
            train(1, [120, 121, 640]),
        ),
        trace=True,
        min_spikes=30,
    )


def random_case(seed: int) -> Case:
    """Twenty neurons with sixty random edges and random input to ten of them."""
    rng = np.random.default_rng(seed)
    neurons, edge_count, steps = 20, 60, 3000
    pairs: set[tuple[int, int]] = set()
    while len(pairs) < edge_count:
        source, target = (int(value) for value in rng.integers(0, neurons, 2))
        pairs.add((source, target))
    edges: list[tuple[int, int, int]] = []
    for source, target in sorted(pairs):
        # A resting neuron needs about 162 contacts from one spike to fire.
        contacts = int(rng.integers(100, 601))
        edges.append((source, target, -contacts if rng.random() < 0.3 else contacts))
    kicks = rng.random((steps, 10)) < 0.01
    events = [(int(step), int(neuron)) for step, neuron in np.argwhere(kicks)]
    return Case(
        name=f"random-20-seed-{seed}",
        description=(
            "Twenty neurons, sixty random edges of 100 to 600 contacts (30% inhibitory), and "
            "input events to the first ten neurons at 1% per step."
        ),
        neurons=neurons,
        edges=edges,
        steps=steps,
        events=events,
        provenance=f"numpy.random.default_rng({seed})",
        min_spikes=300,
    )


def real_piece(graph_path: Path, *, size: int = 900, steps: int = 2000) -> Case:
    """A connected piece of the real graph around the labellar sugar neurons.

    The piece is the sugar neurons plus the neurons reached from them breadth first,
    taking a neuron's targets in order of decreasing contact count, until `size`
    neurons are in. Every edge of the graph between two neurons of the piece is kept.
    The sugar neurons are driven for the whole run; their input events are drawn
    once here and stored, so the golden file does not depend on any random stream.
    """
    file = rs.GraphFile.open(graph_path)
    sugar = file.select({"subclass": ["labellar bristle"], "type": ["LB3b", "LB3c"]})

    order = list(sugar)
    seen = set(order)
    cursor = 0
    while cursor < len(order) and len(order) < size:
        targets, counts = file.out_edges(order[cursor])
        cursor += 1
        for _, target in sorted(zip((-abs(c) for c in counts), targets, strict=True)):
            if target not in seen and len(order) < size:
                seen.add(target)
                order.append(target)
    order.sort()
    local = {neuron: index for index, neuron in enumerate(order)}

    edges: list[tuple[int, int, int]] = []
    for neuron in order:
        targets, counts = file.out_edges(neuron)
        edges.extend(
            (local[neuron], local[target], count)
            for target, count in zip(targets, counts, strict=True)
            if target in local
        )

    driven = [local[neuron] for neuron in sugar]
    rng = np.random.default_rng(783)
    # 150 events per second each, the published model's default input rate.
    kicks = rng.random((steps, len(driven))) < 150 * STEP_MS / 1000
    events = sorted((int(step), driven[int(column)]) for step, column in np.argwhere(kicks))
    body_ids = file.body_ids()
    return Case(
        name="real-piece-sugar",
        description=(
            f"{len(order)} neurons of MaleCNS: the {len(sugar)} labellar sugar neurons and the "
            "neurons reached from them breadth first, strongest connection first, with every "
            "edge between them. The sugar neurons receive input events at 150 per second and "
            "have no refractory period, as in the published model."
        ),
        neurons=len(order),
        edges=edges,
        steps=steps,
        events=events,
        exempt=driven,
        provenance=(
            f"graph file {file.id}; first and last body id {body_ids[order[0]]}, "
            f"{body_ids[order[-1]]}; numpy.random.default_rng(783)"
        ),
        min_spikes=1500,
    )
