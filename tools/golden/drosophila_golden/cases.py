"""The networks the golden files are made from. Nothing here uses Brian2."""

from collections.abc import Sequence
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from drosophila import rs

STEP_MS = 0.1
"""The step every golden file is run at, in milliseconds."""


@dataclass(frozen=True, kw_only=True)
class Release:
    """The constants graded neurons release by, as the kernel's `Release` has them."""

    rest: float = 20.0
    span: float = 40.0
    rate: float = 10.0
    step: float = 0.25
    adapt: float = 0.0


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
    graded: Sequence[int] = ()
    """Neurons that do not spike and release by their voltage, which the published
    model does not have. A silenced one releases nothing."""
    rectified: Sequence[int] = ()
    """Subset of `graded` whose release is half-wave rectified (zero at rest/baseline)."""
    tau_membrane: Sequence[tuple[int, float]] = ()
    """Per-neuron membrane time constants as (neuron, ms), overriding model.tau_membrane."""
    release_adapt: Sequence[tuple[int, float]] = ()
    """Per-neuron graded release adaptation time constants as (neuron, ms), overriding release.adapt (0.0 = sustained)."""
    conductance: Sequence[tuple[int, float, float]] = ()
    """Conductance-based neurons as (neuron, e_exc_mv, e_inh_mv) relative to v_rest."""
    v_leak: Sequence[tuple[int, float]] = ()
    """Per-neuron leak reversal potential offsets as (neuron, mv) relative to v_rest."""
    release: Release = Release()
    """The constants the graded neurons release by."""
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


def graded_cases() -> list[Case]:
    """Networks with neurons that do not spike, each aimed at one rule.

    With the proposed constants one contact from a graded neuron at rest (80 steps
    of release) holds its target 0.275 mV up, so 25 contacts hold a spiking neuron
    just under its threshold of 7 mV and 26 just over.
    """
    return [
        Case(
            name="graded-holds-its-targets",
            description=(
                "Graded neuron 0 releases at rest. Its release reaches its targets 18 steps "
                "after the first step and holds them at a level: neuron 1, with 30 contacts, "
                "8.25 mV up, over the threshold, so it fires for as long as it is held; "
                "neuron 2, with 20 contacts, 5.5 mV up and silent. Neuron 3 is graded, holds "
                "a current of 30 mV, is given two input events, and never fires."
            ),
            neurons=4,
            edges=[(0, 1, 30), (0, 2, 20), (3, 2, -3)],
            steps=3000,
            events=train(3, [700, 701]),
            currents=[(3, 30.0)],
            graded=[0, 3],
            trace=True,
            min_spikes=5,
        ),
        Case(
            name="graded-chain-passes-a-rise",
            description=(
                "Graded neuron 0 inhibits graded neuron 1, which inhibits graded neuron 2, "
                "which excites spiking neuron 3 with 30 contacts. At rest neuron 1 is held "
                "11 mV down and still releases, so neuron 2 is held down and neuron 3 stays "
                "under its threshold. Input events to neuron 0 raise it; neuron 1 falls to "
                "where its release stops; neuron 2 comes back up, and neuron 3 fires. A rise "
                "has passed two inhibitory connections as a rise, which it can only do "
                "because neuron 1 was releasing at rest."
            ),
            neurons=4,
            edges=[(0, 1, -40), (1, 2, -40), (2, 3, 30)],
            steps=6000,
            events=train(0, [2000, 2400, 2800]),
            graded=[0, 1, 2],
            trace=True,
            min_spikes=3,
        ),
        Case(
            name="spikes-into-a-graded-neuron",
            description=(
                "Spiking neuron 0 fires onto graded neuron 1 with 100 contacts, often enough "
                "to carry it more than 7 mV above rest, where a spiking neuron would fire. "
                "It does not: its release rises, and spiking neuron 2, which it holds just "
                "under threshold with 25 contacts, fires while the release is up."
            ),
            neurons=3,
            edges=[(0, 1, 100), (1, 2, 25)],
            steps=5000,
            events=train(0, range(1500, 2100, 40)),
            exempt=[0],
            graded=[1],
            trace=True,
            min_spikes=18,
        ),
        Case(
            name="graded-release-has-a-floor-and-a-ceiling",
            description=(
                "Three graded neurons onto spiking neuron 3. Neuron 0 holds a current of "
                "-35 mV, below where release stops: it releases nothing, and its 400 "
                "inhibitory contacts do nothing. Neuron 1 holds +35 mV, past the span: it "
                "releases at the ceiling of 160 steps, and its 13 contacts hold neuron 3 "
                "7.15 mV up, so it fires. Neuron 2 would hold neuron 3 far over threshold "
                "with its 100 contacts, and is silenced: it releases nothing."
            ),
            neurons=4,
            edges=[(0, 3, -400), (1, 3, 13), (2, 3, 100)],
            steps=4000,
            currents=[(0, -35.0), (1, 35.0)],
            silenced=[2],
            graded=[0, 1, 2],
            trace=True,
            min_spikes=3,
        ),
        Case(
            name="graded-adapt-chain",
            description=(
                "Adaptive graded release (release_adapt = 50 ms). Graded neuron 0 strongly "
                "inhibits graded neuron 1 with -120 contacts, holding neuron 1 at -33 mV "
                "(below the -20 mV fixed floor). Because release adapts to the steady voltage, "
                "neuron 1 recovers tonic release onto graded neuron 2 (-40 contacts); when "
                "input events raise neuron 0, neuron 1 hyperpolarises below its adapted "
                "baseline and withdraws release, depolarising neuron 2 and firing spiking "
                "neuron 3."
            ),
            neurons=4,
            edges=[(0, 1, -120), (1, 2, -40), (2, 3, 25)],
            steps=6000,
            events=train(0, [3000, 3100, 3200]),
            graded=[0, 1, 2],
            release=Release(adapt=50.0),
            trace=True,
            min_spikes=1,
        ),
        Case(
            name="graded-adapt-events",
            description=(
                "Adaptive graded release (release_adapt = 30 ms) with spikes, held currents "
                "and silencing: spiking neuron 0 fires onto adapting graded neuron 1, which "
                "excites spiking neuron 2; graded neuron 3 holds a current of +25 mV and "
                "adapts back towards tonic release; silenced graded neuron 4 releases nothing."
            ),
            neurons=5,
            edges=[(0, 1, 100), (1, 2, 25), (3, 2, 10), (4, 2, 100)],
            steps=4000,
            events=train(0, range(1000, 1600, 40)),
            currents=[(3, 25.0)],
            exempt=[0],
            silenced=[4],
            graded=[1, 3, 4],
            release=Release(adapt=30.0),
            trace=True,
            min_spikes=15,
        ),
        Case(
            name="graded-rectified-adapt",
            description=(
                "Mixed tonic and half-wave rectified adaptive graded release (release_adapt = "
                "50 ms): tonic neuron 0 inhibits tonic neuron 1 (-120 contacts), which feeds "
                "rectified ON neuron 2 (-60 contacts) and rectified OFF neuron 3 (+60 contacts); "
                "both rectified neurons excite spiking neuron 4 (+80 contacts each). In dark "
                "settling neuron 4 stays silent because rectified neurons release nothing at "
                "or below their adapted baseline; input events to neuron 0 at steps 3000-3200 "
                "hyperpolarise neuron 1, disinhibiting neuron 2 above its baseline to fire "
                "neuron 4 while neuron 3 stays rectified at zero."
            ),
            neurons=5,
            edges=[(0, 1, -120), (1, 2, -60), (1, 3, 60), (2, 4, 80), (3, 4, 80)],
            steps=6000,
            events=train(0, [3000, 3100, 3200]),
            graded=[0, 1, 2, 3],
            rectified=[2, 3],
            release=Release(adapt=50.0),
            trace=True,
            min_spikes=1,
        ),
        Case(
            name="graded-tau-membrane",
            description=(
                "Per-neuron membrane time constants (8 ms, 12 ms, 20 ms, 100 ms) across spiking "
                "and adapting graded neurons. Fast spiking neuron 0 (8 ms) drives default neuron 1 "
                "(20 ms) and slow neuron 2 (100 ms); slow adapting graded neuron 3 (100 ms) holds "
                "a +15 mV current and excites fast spiking neuron 4 (12 ms)."
            ),
            neurons=5,
            edges=[(0, 1, 400), (0, 2, 400), (3, 4, 30)],
            steps=4000,
            events=train(0, [200, 600, 1000, 1400]),
            currents=[(3, 15.0)],
            graded=[3],
            tau_membrane=[(0, 8.0), (2, 100.0), (3, 100.0), (4, 12.0)],
            release=Release(adapt=50.0),
            trace=True,
            min_spikes=8,
        ),
        Case(
            name="graded-conductance-shunting",
            description=(
                "Conductance-based shunting inhibition (Groschner 2022 reversal potentials "
                "e_exc = +44 mV, e_inh = -6 mV on neuron 3; +44 mV / -20 mV on others) with "
                "slow flanking kinetics (100 ms on neurons 0 and 2). Tonic inhibitory neuron 0, "
                "rectified excitatory neuron 1, and slow rectified inhibitory neuron 2 converge "
                "onto conductance-based graded neuron 3, which excites conductance-based spiking "
                "neuron 4; spiking neuron 5 also delivers coincident excitatory and inhibitory "
                "spikes to neuron 4 to test spike-driven shunting."
            ),
            neurons=6,
            edges=[
                (0, 3, -40),
                (1, 3, 120),
                (2, 3, -60),
                (3, 4, 100),
                (5, 4, 300),
                (5, 3, -150),
            ],
            steps=4000,
            events=merged(
                train(1, [1000, 1100, 1200, 2400, 2500, 2600]),
                train(2, [2300, 2400, 2500]),
                train(5, [1500, 2500]),
            ),
            currents=[(0, -10.0)],
            graded=[0, 1, 2, 3],
            rectified=[1, 2, 3],
            tau_membrane=[(0, 100.0), (2, 100.0)],
            conductance=[
                (0, 44.0, -20.0),
                (1, 44.0, -20.0),
                (2, 44.0, -20.0),
                (3, 44.0, -6.0),
                (4, 44.0, -20.0),
                (5, 44.0, -20.0),
            ],
            release=Release(adapt=0.0),
            trace=True,
            min_spikes=5,
        ),
        Case(
            name="graded-per-neuron-adapt",
            description=(
                "Per-neuron release adaptation (global release_adapt = 100 ms) combined with "
                "per-neuron membrane time constants. Sustained tonic neuron 0 (release_adapt = 0 ms, "
                "held +15 mV) drives slow sustained rectified neuron 1 (tau_m = 60 ms, "
                "release_adapt = 0 ms), fast transient rectified neuron 2 (tau_m = 20 ms, "
                "release_adapt = 100 ms), and custom adapting rectified neuron 3 (tau_m = 40 ms, "
                "release_adapt = 50 ms); neurons 1, 2 and 3 converge onto spiking neuron 4."
            ),
            neurons=5,
            edges=[
                (0, 1, 50),
                (0, 2, 50),
                (0, 3, 50),
                (1, 4, 45),
                (2, 4, 45),
                (3, 4, 45),
            ],
            steps=4000,
            currents=[(0, 15.0)],
            events=train(2, [1500, 1600, 1700]),
            graded=[0, 1, 2, 3],
            rectified=[1, 2, 3],
            tau_membrane=[(1, 60.0), (3, 40.0)],
            release_adapt=[(0, 0.0), (1, 0.0), (3, 50.0)],
            release=Release(adapt=100.0),
            trace=True,
            min_spikes=10,
        ),
        Case(
            name="graded-v-leak",
            description=(
                "Per-neuron leak reversal potential offset (Borst 2025: v_leak = +30 mV on "
                "lamina-like neuron 1) combined with conductance-based shunting and slow membrane "
                "kinetics. Tonic photoreceptor-like neuron 0 inhibits neuron 1 (-60 contacts); "
                "neuron 1 (v_leak = +30 mV, rectified) inhibits neuron 2 (-80 contacts, v_leak = "
                "+12 mV, tau_m = 60 ms) and excites neuron 3 (+40 contacts, T4-like e_inh = -6 mV); "
                "neurons 2 and 3 excite spiking readout neuron 4. Light-like events on neuron 0 "
                "hyperpolarise neuron 1 across its elevated leak-to-chloride driving force and "
                "disinhibit neuron 2."
            ),
            neurons=5,
            edges=[
                (0, 1, -60),
                (1, 2, -80),
                (1, 3, 40),
                (2, 3, 50),
                (2, 4, 80),
                (3, 4, 80),
            ],
            steps=4000,
            events=train(0, [1000, 1100, 1200, 1300, 1400, 1500]),
            graded=[0, 1, 2, 3],
            rectified=[1, 2, 3],
            tau_membrane=[(2, 60.0)],
            conductance=[
                (0, 44.0, -20.0),
                (1, 44.0, -20.0),
                (2, 44.0, -20.0),
                (3, 44.0, -6.0),
                (4, 44.0, -20.0),
            ],
            v_leak=[(1, 30.0), (2, 12.0)],
            release=Release(adapt=0.0),
            trace=True,
            min_spikes=5,
        ),
        random_graded_case(1),
    ]


def random_graded_case(seed: int) -> Case:
    """Twenty neurons, thirteen of them graded, with random edges and input."""
    rng = np.random.default_rng(1000 + seed)
    neurons, edge_count, steps = 20, 70, 4000
    graded = [neuron for neuron in range(neurons) if neuron % 3 != 0]
    pairs: set[tuple[int, int]] = set()
    while len(pairs) < edge_count:
        source, target = (int(value) for value in rng.integers(0, neurons, 2))
        pairs.add((source, target))
    edges: list[tuple[int, int, int]] = []
    for source, target in sorted(pairs):
        # A graded neuron's contacts act all the time, so it gets fewer: between
        # 3 and 30, against 100 to 600 for a spiking neuron's.
        low, high = (3, 31) if source in graded else (100, 601)
        contacts = int(rng.integers(low, high))
        edges.append((source, target, -contacts if rng.random() < 0.4 else contacts))
    kicks = rng.random((steps, 8)) < 0.008
    events = [(int(step), int(neuron)) for step, neuron in np.argwhere(kicks)]
    return Case(
        name=f"random-graded-20-seed-{seed}",
        description=(
            "Twenty neurons, thirteen of them graded, seventy random edges (40% inhibitory; "
            "3 to 30 contacts from a graded neuron, 100 to 600 from a spiking one), and input "
            "events to the first eight neurons at 0.8% per step."
        ),
        neurons=neurons,
        edges=edges,
        steps=steps,
        events=events,
        graded=graded,
        provenance=f"numpy.random.default_rng({1000 + seed})",
        min_spikes=100,
    )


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
