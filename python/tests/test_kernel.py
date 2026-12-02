"""The kernel from Python: the NumPy oracle against Brian2's golden files, the Rust
kernels against the oracle, and the bindings.

Three levels, each resting on the one before:

1. The oracle (`drosophila.oracle`) gives Brian2's spikes on every golden file.
2. The dense 64-bit Rust kernel gives the oracle's state bit for bit, on the golden
   files and on random networks.
3. The other Rust kernels (lazy, 32-bit) give the same spikes per neuron.

The properties that do not need the oracle (threads, split calls, checkpoints,
weight changes, gains) are tested in Rust, in `crates/drosophila-core/tests/kernel.rs`.
"""

import json
from dataclasses import dataclass, field
from pathlib import Path
from typing import cast

import numpy as np
import numpy.typing as npt
import pytest
from drosophila import connectome, rs
from drosophila.literal import KernelName, Precision
from drosophila.oracle import Model, Oracle

GOLDEN = Path(__file__).parents[2] / "crates" / "drosophila-core" / "tests" / "golden"
EVERY_FILE = sorted(path.stem for path in GOLDEN.glob("*.json"))
# The files with neurons that do not spike are replayed by the core's own tests
# (`crates/drosophila-core/tests/golden.rs`). The Python package and its oracle do
# not have such neurons yet (`vault/plan/backlog.md`, "Graded neurons: what is left").
GRADED = [name for name in EVERY_FILE if "graded" in name]
FILES = [name for name in EVERY_FILE if name not in GRADED]
VARIANTS: list[tuple[KernelName, Precision]] = [
    ("dense", "f64"),
    ("dense", "f32"),
    ("lazy", "f64"),
    ("lazy", "f32"),
]

type Ints = npt.NDArray[np.int64]
type Floats = npt.NDArray[np.float64]
type Spikes = list[tuple[int, int]]


@dataclass(frozen=True, kw_only=True)
class Case:
    """A network, its input, and (for a golden file) what Brian2 made of it."""

    neurons: int
    steps: int
    sources: list[int]
    targets: list[int]
    counts: list[int]
    event_steps: list[int]
    event_neurons: list[int]
    every_step: list[int]
    exempt: list[int]
    silenced: list[int]
    currents: dict[int, float] = field(default_factory=dict[int, float])
    """Held current per neuron, in millivolts."""

    def graph(self) -> rs.Graph:
        return rs.Graph.from_edges(self.neurons, self.sources, self.targets, self.counts)

    def oracle(self) -> Oracle:
        offsets, targets, counts = arrays(self.graph())
        oracle = Oracle(
            offsets,
            targets,
            counts,
            exempt=self.exempt,
            silenced=self.silenced,
            currents=self.currents,
        )
        oracle.add_events(self.event_steps, self.event_neurons)
        for neuron in self.every_step:
            oracle.add_events(range(self.steps), [neuron] * self.steps)
        return oracle

    def population(self, kernel: KernelName, precision: Precision) -> rs.Population:
        """One fly set up with this case, logging every spike."""
        flies = rs.Population(self.graph(), [0], kernel=kernel, precision=precision)
        flies.set_exempt(0, self.exempt)
        flies.set_silenced(0, self.silenced)
        for neuron, millivolts in self.currents.items():
            flies.set_current(0, [neuron], millivolts)
        flies.add_events(0, self.event_steps, self.event_neurons)
        # One event per step is the highest rate there is, so nothing is random.
        flies.drive(0, self.every_step, 10_000.0, exempt=False)
        flies.log_spikes(0, 10**9)
        return flies


def arrays(graph: rs.Graph) -> tuple[Ints, Ints, Ints]:
    """A graph's row offsets, targets and signed counts."""
    offsets, targets, counts = graph.arrays()
    return (
        np.frombuffer(offsets, dtype="<u4").astype(np.int64),
        np.frombuffer(targets, dtype="<u4").astype(np.int64),
        np.frombuffer(counts, dtype="<i2").astype(np.int64),
    )


def spikes_of(flies: rs.Population, fly: int = 0) -> Spikes:
    """Takes a fly's logged spikes as (step, neuron) pairs."""
    steps, neurons = flies.take_spikes(fly)
    return list(
        zip(
            np.frombuffer(steps, dtype="<u4").tolist(),
            np.frombuffer(neurons, dtype="<u4").tolist(),
            strict=True,
        )
    )


def states_of(flies: rs.Population, fly: int = 0) -> tuple[Floats, Floats]:
    """A fly's voltage above rest and synaptic variable, per neuron."""
    u, g = flies.states(fly)
    return np.frombuffer(u, dtype="<f8"), np.frombuffer(g, dtype="<f8")


def per_neuron(spikes: Spikes, neurons: int) -> list[int]:
    return np.bincount([neuron for _, neuron in spikes], minlength=neurons).tolist()


def load(name: str) -> tuple[Case, dict[str, list[int]], dict[str, list[list[float]]]]:
    """A golden file as a case, Brian2's spikes and final state, and its traces."""
    raw = json.loads((GOLDEN / f"{name}.json").read_text())
    case = Case(
        neurons=raw["neurons"],
        steps=raw["steps"],
        sources=raw["sources"],
        targets=raw["targets"],
        counts=raw["counts"],
        event_steps=raw["event_steps"],
        event_neurons=raw["event_neurons"],
        every_step=raw["every_step"],
        exempt=raw["exempt"],
        silenced=raw["silenced"],
        currents=dict(zip(raw.get("current_neurons", []), raw.get("current_mv", []), strict=True)),
    )
    assert raw["model"] == rs.shiu_model(), "the file was made with the published constants"
    result = {key: raw[key] for key in ("spike_steps", "spike_neurons", "v", "g")}
    traces = {key: raw[key] for key in ("v_trace", "g_trace") if key in raw}
    return case, result, traces


def random_case(seed: int) -> Case:
    """A random network of 2 to 40 neurons with random input, exemptions and silence."""
    rng = np.random.default_rng(seed)
    neurons = int(rng.integers(2, 41))
    wanted = int(rng.integers(1, min(neurons * neurons, 6 * neurons) + 1))
    pairs: set[tuple[int, int]] = set()
    while len(pairs) < wanted:
        source, target = (int(value) for value in rng.integers(0, neurons, 2))
        pairs.add((source, target))
    edges = sorted(pairs)
    # From single contacts to counts that fire a neuron alone; a third inhibitory.
    sizes = rng.integers(1, 700, len(edges))
    signs = np.where(rng.random(len(edges)) < 0.3, -1, 1)
    steps = int(rng.integers(200, 1500))
    driven = int(rng.integers(1, neurons + 1))
    kicks = np.argwhere(rng.random((steps, driven)) < float(rng.uniform(0.002, 0.05)))
    pick = lambda share: np.flatnonzero(rng.random(neurons) < share).tolist()
    return Case(
        neurons=neurons,
        steps=steps,
        sources=[edge[0] for edge in edges],
        targets=[edge[1] for edge in edges],
        counts=(sizes * signs).tolist(),
        event_steps=kicks[:, 0].tolist(),
        event_neurons=kicks[:, 1].tolist(),
        every_step=[],
        exempt=pick(0.2),
        silenced=pick(0.1),
        # Held currents on some neurons, from inhibiting to strongly driving.
        currents={neuron: float(rng.uniform(-15.0, 30.0)) for neuron in pick(0.15)},
    )


# --------------------------------------------------------------------------
# The oracle against Brian2
# --------------------------------------------------------------------------


def test_the_golden_files_are_all_here() -> None:
    assert len(FILES) == 12
    assert "real-piece-sugar" in FILES
    # Each file left out says it has graded neurons, and no other file does.
    assert len(GRADED) == 10
    for name in EVERY_FILE:
        document = json.loads((GOLDEN / f"{name}.json").read_text())
        assert ("graded" in document) == (name in GRADED), name


def test_the_oracle_uses_the_published_constants() -> None:
    model = Model()
    assert {
        "dt": model.dt,
        "v_rest": model.v_rest,
        "v_reset": model.v_reset,
        "v_threshold": model.v_threshold,
        "tau_membrane": model.tau_membrane,
        "tau_synapse": model.tau_synapse,
        "refractory": model.refractory,
        "delay": model.delay,
        "weight": model.weight,
        "input_weight": model.input_weight,
    } == rs.shiu_model()
    assert (model.delay_steps, model.refractory_steps) == (18, 22)
    flies = rs.Population(rs.Graph.from_edges(1, [], [], []), [0])
    assert (flies.delay_steps, flies.refractory_steps) == (18, 22)


@pytest.mark.parametrize("name", FILES)
def test_oracle_equals_brian2_spike_for_spike(name: str) -> None:
    case, brian, traces = load(name)
    oracle = case.oracle()
    spikes: Spikes = []
    if traces:
        # Voltages at the end of every step, to a billionth of a millivolt.
        for v, g in zip(traces["v_trace"], traces["g_trace"], strict=True):
            spikes += oracle.advance(1)
            assert np.abs(oracle.v - np.asarray(v)).max() < 1e-9, oracle.step
            assert np.abs(oracle.g - np.asarray(g)).max() < 1e-9, oracle.step
        assert oracle.step == case.steps
    else:
        spikes = oracle.advance(case.steps)
    assert spikes == list(zip(brian["spike_steps"], brian["spike_neurons"], strict=True))
    assert np.abs(oracle.v - np.asarray(brian["v"])).max() < 1e-9
    assert np.abs(oracle.g - np.asarray(brian["g"])).max() < 1e-9


# --------------------------------------------------------------------------
# The Rust kernels against the oracle
# --------------------------------------------------------------------------


def assert_matches_oracle(case: Case, label: str) -> int:
    """Runs a case through the oracle and all four Rust kernels. Returns the number
    of spikes, so the caller can check the case was not silent."""
    oracle = case.oracle()
    expected = oracle.advance(case.steps)
    for kernel, precision in VARIANTS:
        flies = case.population(kernel, precision)
        flies.advance(case.steps)
        spikes = spikes_of(flies)
        u, g = states_of(flies)
        where = f"{label}, {kernel} {precision}"
        if (kernel, precision) == ("dense", "f64"):
            # The same arithmetic in the same order: not close, identical.
            assert spikes == expected, where
            assert np.array_equal(u, oracle.u), where
            assert np.array_equal(g, oracle.g), where
        elif precision == "f64":
            assert spikes == expected, where
            assert np.abs(u - oracle.u).max() < 1e-9, where
        else:
            assert per_neuron(spikes, case.neurons) == per_neuron(expected, case.neurons), where
        assert flies.spike_count(0) == len(spikes)
    return len(expected)


@pytest.mark.parametrize("name", FILES)
def test_rust_kernels_equal_the_oracle_on_the_golden_files(name: str) -> None:
    case, _, _ = load(name)
    assert_matches_oracle(case, name)


def test_rust_kernels_equal_the_oracle_on_random_networks() -> None:
    total = 0
    quiet = 0
    for seed in range(60):
        spikes = assert_matches_oracle(random_case(seed), f"seed {seed}")
        total += spikes
        quiet += spikes == 0
    # The cases must exercise the kernels: plenty of spikes, few silent networks.
    assert total > 15_000, total
    assert quiet < 6, quiet


def test_a_rate_is_the_events_the_generator_names() -> None:
    """Random input is a function of (seed, neuron, step), so it can be written out
    as a list of events and given to the oracle."""
    case = random_case(7)
    graph = case.graph()
    driven = [0, 1, case.neurons - 1]
    seed, hz, steps = 99, 400.0, 3000
    events = sorted(
        (step, neuron) for neuron in driven for step in rs.input_events(seed, neuron, hz, 0, steps)
    )
    # 400 events per second for 0.3 s is 120 per neuron, give or take.
    assert 250 < len(events) < 470
    for kernel, precision in VARIANTS:
        flies = rs.Population(graph, [seed, seed], kernel=kernel, precision=precision)
        flies.drive(0, driven, hz)
        flies.set_exempt(1, driven)
        flies.add_events(1, [event[0] for event in events], [event[1] for event in events])
        for fly in (0, 1):
            flies.log_spikes(fly, 10**9)
        flies.advance(steps)
        assert spikes_of(flies, 0) == spikes_of(flies, 1), (kernel, precision)

    offsets, targets, counts = arrays(graph)
    oracle = Oracle(offsets, targets, counts, exempt=driven)
    oracle.add_events([event[0] for event in events], [event[1] for event in events])
    flies = rs.Population(graph, [seed], kernel="dense", precision="f64")
    flies.drive(0, driven, hz)
    flies.log_spikes(0, 10**9)
    flies.advance(steps)
    assert spikes_of(flies) == oracle.advance(steps)
    u, _ = states_of(flies)
    assert np.array_equal(u, oracle.u)


# --------------------------------------------------------------------------
# The bindings
# --------------------------------------------------------------------------


def chain() -> rs.Graph:
    """0 drives 1 hard, 1 drives 2 hard, and 2 inhibits 0."""
    return rs.Graph.from_edges(3, [0, 1, 2], [1, 2, 0], [1000, 1000, -400])


def test_a_graph_is_built_from_edges_in_any_order() -> None:
    graph = rs.Graph.from_edges(4, [2, 0, 0], [3, 3, 1], [-7, 5, 2])
    assert (graph.neuron_count, graph.edge_count, graph.contact_count) == (4, 3, 14)
    assert graph.out_edges(0) == ([1, 3], [2, 5])
    assert graph.out_edges(1) == ([], [])
    offsets, targets, counts = arrays(graph)
    assert offsets.tolist() == [0, 2, 2, 3, 3]
    assert (targets.tolist(), counts.tolist()) == ([1, 3, 3], [2, 5, -7])

    with pytest.raises(ValueError, match="not strictly ascending"):
        rs.Graph.from_edges(2, [0, 0], [1, 1], [1, 2])
    with pytest.raises(ValueError, match="contact count of zero"):
        rs.Graph.from_edges(2, [0], [1], [0])
    with pytest.raises(ValueError, match="does not exist"):
        rs.Graph.from_edges(2, [0], [2], [1])
    with pytest.raises(IndexError):
        rs.Graph.from_edges(2, [2], [0], [1])
    with pytest.raises(ValueError, match="differ in length"):
        rs.Graph.from_edges(2, [0], [1], [])
    with pytest.raises(IndexError):
        graph.out_edges(4)


def test_a_population_reports_what_it_is() -> None:
    flies = rs.Population(chain(), [1, 2, 3])
    assert (flies.fly_count, flies.neuron_count) == (3, 3)
    assert (flies.kernel, flies.precision) == ("lazy", "f32")
    assert flies.model == rs.shiu_model()
    assert [flies.seed(fly) for fly in range(3)] == [1, 2, 3]
    assert flies.add(9) == 3
    assert flies.fly_count == 4
    assert flies.memory(0) > 0

    slow = rs.Population(chain(), [1], kernel="dense", precision="f64", model={"dt": 0.5})
    assert (slow.kernel, slow.precision, slow.model["dt"]) == ("dense", "f64", 0.5)
    assert (slow.delay_steps, slow.refractory_steps) == (4, 4)

    with pytest.raises(ValueError, match="unknown kernel"):
        rs.Population(chain(), [1], kernel=cast("KernelName", "fast"))
    with pytest.raises(ValueError, match="unknown precision"):
        rs.Population(chain(), [1], precision=cast("Precision", "f16"))
    with pytest.raises(ValueError, match="unknown model constant 'tau'"):
        rs.Population(chain(), [1], model={"tau": 5.0})
    with pytest.raises(ValueError, match="invalid model"):
        rs.Population(chain(), [1], model={"dt": 0.0})


def test_errors_arrive_as_the_fitting_python_exception() -> None:
    flies = rs.Population(chain(), [1])
    with pytest.raises(IndexError, match="fly 1 is out of range for 1 flies"):
        flies.step(1)
    with pytest.raises(IndexError, match="neuron 3 is out of range"):
        flies.drive(0, [3], 100.0)
    with pytest.raises(ValueError, match="not between 0 and 10000 Hz"):
        flies.drive(0, [0], 20_000.0)
    with pytest.raises(ValueError, match="gain"):
        flies.set_gain(0, [0], -1.0)
    with pytest.raises(ValueError, match="differ in length"):
        flies.add_events(0, [1, 2], [0])
    with pytest.raises(ValueError, match="out of order"):
        flies.add_events(0, [5, 4], [0, 0])
    with pytest.raises(ValueError, match="invalid checkpoint"):
        flies.restore(0, b"not a checkpoint")
    with pytest.raises(ValueError, match="per-neuron counting is off"):
        flies.neuron_counts(0)
    with pytest.raises(IndexError):
        flies.set_groups([[5]])
    with pytest.raises(ValueError, match="one event per step"):
        rs.input_events(1, 0, 20_000.0, 0, 10)


def test_groups_neurons_and_the_spike_log_count_the_same_spikes() -> None:
    flies = rs.Population(chain(), [1, 2])
    flies.set_groups([[0], [1, 2], [0, 1, 2], []])
    flies.count_neurons(True)
    flies.log_spikes(0, 10**6)
    flies.add_events(0, [0, 300, 600], [0, 0, 0])
    flies.advance(1000)

    spikes = spikes_of(flies)
    counts = np.frombuffer(flies.neuron_counts(0), dtype="<u4").tolist()
    assert counts == [3, 3, 3]
    assert per_neuron(spikes, 3) == counts
    assert flies.group_counts(0) == [3, 6, 9, 0]
    assert flies.spike_count(0) == 9
    assert spikes == sorted(spikes)
    # The fly without input did nothing, and reading changed neither.
    assert (flies.spike_count(1), flies.group_counts(1)) == (0, [0, 0, 0, 0])
    assert (flies.step(0), flies.step(1)) == (1000, 1000)

    flies.clear_counts(0)
    assert (flies.spike_count(0), flies.group_counts(0)) == (0, [0, 0, 0, 0])
    work = flies.work(0)
    assert work["delivered"] == 9
    assert work["inhibited"] == 3
    assert set(work) == {"updates", "delivered", "inhibited", "dropped", "woken"}


def test_a_full_spike_log_raises_and_loses_nothing() -> None:
    graph = chain()
    every = list(range(0, 3000, 50))
    whole = rs.Population(graph, [1])
    whole.add_events(0, every, [0] * len(every))
    whole.log_spikes(0, 10**6)
    whole.advance(3000)
    expected = spikes_of(whole)
    assert len(expected) == 180

    flies = rs.Population(graph, [1])
    flies.add_events(0, every, [0] * len(every))
    flies.log_spikes(0, 25)
    collected: Spikes = []
    stops = 0
    while flies.step(0) < 3000:
        try:
            flies.advance(3000 - flies.step(0))
        except rs.SpikeLogFull as error:
            stops += 1
            assert "raised by fly 0" in getattr(error, "__notes__", [])
        collected += spikes_of(flies)
    assert stops >= 6
    assert collected == expected
    assert flies.state_hash(0) == whole.state_hash(0)


def test_checkpoints_copies_and_per_fly_changes_cross_the_boundary() -> None:
    case = random_case(11)
    flies = rs.Population(case.graph(), [5, 6, 5])
    driven = list(range(min(4, case.neurons)))
    flies.drive(0, driven, 2000.0)
    flies.advance_fly(0, 500)
    assert [flies.step(fly) for fly in range(3)] == [500, 0, 0]
    assert flies.rate(0, 0) == pytest.approx(2000.0)

    saved = flies.checkpoint(0)
    hash_at_save = flies.state_hash(0)
    flies.copy_state(0, [1, 2])
    assert flies.state_hash(2) == hash_at_save, "same seed: the same fly"
    assert flies.state_hash(1) != hash_at_save, "its own seed is kept"
    assert (flies.seed(1), flies.step(1)) == (6, 500)

    # Weight changes and gains are per fly and leave the shared graph alone.
    source, target = case.sources[0], case.targets[0]
    flies.set_weight(1, source, target, 123)
    flies.set_gain(1, [target], 0.25)
    flies.set_silenced(1, [source])
    assert (flies.weight(1, source, target), flies.weight(0, source, target)) == (
        123,
        case.counts[0],
    )
    assert (flies.gain(1, target), flies.gain(0, target)) == (0.25, 1.0)

    flies.advance(700, threads=3)
    assert flies.state_hash(0) == flies.state_hash(2)
    flies.restore(0, saved)
    assert flies.state_hash(0) == hash_at_save
    flies.advance_fly(0, 700)
    assert flies.state_hash(0) == flies.state_hash(2)

    flies.set_seed(0, 77)
    flies.clear_rates(0)
    flies.reset(0)
    assert (flies.step(0), flies.seed(0), flies.rate(0, 0)) == (0, 77, 0.0)
    u, g = states_of(flies, 0)
    assert not u.any() and not g.any()


# --------------------------------------------------------------------------
# With the real data
# --------------------------------------------------------------------------


@pytest.fixture(scope="session")
def malecns(tmp_path_factory: pytest.TempPathFactory) -> rs.GraphFile:
    """The default MaleCNS graph, built once per session from the downloaded tables."""
    item = connectome.malecns
    if not item.downloaded:
        pytest.skip(f"{item.name}: source datasets not downloaded")
    path = tmp_path_factory.mktemp("kernel") / "malecns.graph"
    item.build(output=path)
    return rs.GraphFile.open(path)


def test_the_real_brain_runs_and_answers_sugar(malecns: rs.GraphFile) -> None:
    graph = malecns.graph()
    assert (graph.neuron_count, graph.edge_count) == (malecns.neuron_count, malecns.edge_count)
    assert malecns.modulatory_graph().edge_count == 0
    sugar = malecns.select({"subclass": ["labellar bristle"], "type": ["LB3b", "LB3c"]}, count=34)
    mn9 = malecns.select({"type": ["MN9"]}, count=2)

    flies = rs.Population(graph, [1, 2, 1, 3])
    flies.set_groups([sugar, mn9])
    for fly in (0, 1, 2):
        flies.drive(fly, sugar, 150.0)
    # 40 ms: long enough for the sugar neurons' spikes to reach the motor neuron.
    flies.advance(400)

    driven, quiet = flies.group_counts(0), flies.group_counts(3)
    # 34 neurons at 150 events per second for 40 ms is about 200 spikes.
    assert 120 < driven[0] < 300
    assert quiet == [0, 0] and flies.spike_count(3) == 0
    assert flies.awake_count(3) == 0, "an undriven brain is entirely asleep"
    assert flies.spike_count(0) > driven[0], "activity spread beyond the driven neurons"
    # Equal seeds give equal flies; another seed gives another.
    assert flies.state_hash(0) == flies.state_hash(2)
    assert flies.state_hash(0) != flies.state_hash(1)
    # A fly holds a few megabytes beside the shared graph.
    assert flies.memory(0) < 6 * 1024 * 1024

    # The same fly alone, on one thread, in uneven calls.
    alone = rs.Population(graph, [1])
    alone.drive(0, sugar, 150.0)
    for steps in (1, 150, 249):
        alone.advance(steps, threads=1)
    assert alone.state_hash(0) == flies.state_hash(0)
