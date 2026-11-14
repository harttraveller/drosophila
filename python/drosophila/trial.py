"""A trial run of the brain: drive some neurons, watch what the rest do.

This is what `drosophila test` runs. It answers one question: does the downloaded
data run as a brain? It loads a graph file, gives input to sensory neurons, advances
the kernel in short stretches and reports the activity of each stretch, so a display
can follow along. It makes no claim about behaviour.

A trial is fully described by its `Plan`, and the same plan always gives the same
spikes.
"""

import json
import time
from collections.abc import Iterator, Mapping, Sequence
from dataclasses import dataclass, field
from pathlib import Path

import numpy as np
import numpy.typing as npt

from drosophila import rs
from drosophila.literal import KernelName, StimulusName

type Selector = Mapping[str, Sequence[str]]
type Ints = npt.NDArray[np.uint32]
type Floats = npt.NDArray[np.float64]

LABELLAR = "labellar bristle"

STIMULI: dict[StimulusName, Selector] = {
    "sugar": {"subclass": [LABELLAR], "type": ["LB3b", "LB3c"]},
    "bitter": {"subclass": [LABELLAR], "type": ["LB1a", "LB1b", "LB1c", "LB1d"]},
    "water": {"subclass": [LABELLAR], "type": ["LB3a"]},
    "light": {"superclass": ["ol_sensory"]},
    "smell": {"class": ["olfactory"]},
    "loom": {"type": ["LC4", "LPLC2"]},
}
"""The neurons each named stimulus drives, as selectors on the MaleCNS neuron table."""

POPULATIONS: dict[str, Selector] = {
    "sugar neurons": STIMULI["sugar"],
    "bitter neurons": STIMULI["bitter"],
    "photoreceptors": STIMULI["light"],
    "olfactory receptors": STIMULI["smell"],
    "LC4 (loom)": {"type": ["LC4"]},
    "Giant Fiber (escape)": {"type": ["DNp01"]},
    "DNa02 (turning)": {"type": ["DNa02"]},
    "MN9 (proboscis)": {"type": ["MN9"]},
}
"""Populations with a known role, shown by name when the graph has them."""

REGIONS: dict[str, Selector] = {
    "sensory": {"role": ["sensory"]},
    "optic lobe": {"superclass": ["ol_intrinsic"]},
    "visual projection": {"superclass": ["visual_projection", "visual_centrifugal"]},
    "central brain": {"superclass": ["cb_intrinsic"]},
    "nerve cord": {"superclass": ["vnc_intrinsic"]},
    "ascending": {"role": ["ascending"]},
    "descending": {"role": ["descending"]},
    "motor": {"role": ["motor"]},
}
"""Coarse parts of the nervous system, by the MaleCNS `superclass` and the build's `role`."""


class TrialError(Exception):
    """Raised when a trial cannot be set up as asked."""


@dataclass(frozen=True, kw_only=True)
class Grid:
    """A coarse picture of the nervous system: neurons binned by where their cell
    bodies are, seen so that the brain is at the top with an optic lobe on either
    side and the nerve cord runs down below it.

    It is a picture, not a map of function: a fly neuron's cell body sits at the
    surface of the brain, away from where the neuron makes its connections.
    """

    width: int
    height: int
    cells: list[list[int]]
    """The neurons of each cell, row by row from the top left. Most cells of the
    rectangle hold no cell body and are empty."""


def positions(file: rs.GraphFile) -> Floats | None:
    """Where each neuron's cell body is, as one (x, y, z) row per neuron in voxels,
    with NaN for a neuron without a recorded position. None if the graph has none.

    MaleCNS records the cell body in `somaLocation`. For a neuron whose cell body
    was not found it may record, in `tosomaLocation`, a point on the fibre leading
    there, which is used in its place.
    """
    columns = set(file.neuron_columns())
    if "somaLocation" not in columns:
        return None

    def read(column: str) -> Floats:
        return np.frombuffer(file.neuron_points(column), dtype="<f8").reshape(-1, 3)

    points = read("somaLocation")
    if "tosomaLocation" in columns:
        points = np.where(np.isnan(points), read("tosomaLocation"), points)
    return points


def layout(points: Floats, *, width: int = 42, height: int = 18) -> Grid:
    """
    Bin neurons into a grid by position: x across, z down.

    Those are the two axes of the MaleCNS volume in which the brain and the nerve
    cord lie side by side without overlapping. Neurons without a position are in
    no cell.

    Args:
        points (Floats): One (x, y, z) row per neuron, NaN where unknown.
        width (int): Cells across.
        height (int): Cells down.
    """
    cells: list[list[int]] = [[] for _ in range(width * height)]
    known = np.flatnonzero(~np.isnan(points).any(axis=1))
    if len(known) == 0:
        return Grid(width=width, height=height, cells=cells)

    def bins(values: Floats, count: int) -> npt.NDArray[np.int64]:
        low, high = float(values.min()), float(values.max())
        scaled = (values - low) / (high - low) * count if high > low else np.zeros_like(values)
        return np.minimum(scaled.astype(np.int64), count - 1)

    column = bins(points[known, 0], width)
    row = bins(points[known, 2], height)
    for neuron, cell in zip(known.tolist(), (row * width + column).tolist(), strict=True):
        cells[cell].append(neuron)
    return Grid(width=width, height=height, cells=cells)


@dataclass(frozen=True, kw_only=True)
class Plan:
    """Everything that decides a trial's result."""

    graph: rs.Graph
    graph_id: str
    """The graph file's content hash."""
    dataset: str
    stimulus: str
    driven: list[int]
    """The neurons given input."""
    rate: float
    """Input events per second to each driven neuron."""
    seed: int
    kernel: KernelName = "lazy"
    groups: dict[str, list[int]] = field(default_factory=dict[str, list[int]])
    """Named groups of neurons whose firing rate is reported, in display order."""
    recorded: list[int] = field(default_factory=list[int])
    """The neurons whose spikes are kept: the motor and descending neurons."""
    body_ids: list[int] = field(default_factory=list[int])
    """The dataset's identifier of every neuron, for the output file."""
    grid: Grid | None = None
    """Neurons binned by position, for the activity picture. None if the graph has
    no positions."""


def select(file: rs.GraphFile, where: Selector) -> list[int]:
    """The neurons a selector matches, or none if the graph lacks one of its columns."""
    columns = set(file.neuron_columns())
    if not all(column in columns for column in where):
        return []
    return file.select(where)


def plan(
    file: rs.GraphFile,
    *,
    dataset: str,
    stimulus: StimulusName = "random",
    rate: float = 150.0,
    neurons: int = 100,
    seed: int = 0,
    kernel: KernelName = "lazy",
) -> Plan:
    """
    Decide what a trial on a graph file drives and watches.

    Args:
        file (rs.GraphFile): The graph file.
        dataset (str): Its name, for reports.
        stimulus (StimulusName): "random" drives `neurons` sensory neurons picked
            with `seed` (any neurons, if the graph does not say which are sensory).
            Every other name drives the group of that name.
        rate (float): Input events per second to each driven neuron.
        neurons (int): How many neurons "random" drives.
        seed (int): Decides the random choice of neurons and every random input.
        kernel (KernelName): Which kernel runs.

    Raises:
        TrialError: Raised if the graph has no neurons for the stimulus.
    """
    if stimulus == "random":
        candidates = select(file, {"role": ["sensory"]}) or list(range(file.neuron_count))
        picked = np.random.default_rng(seed).choice(
            len(candidates), size=min(neurons, len(candidates)), replace=False
        )
        driven = sorted(candidates[int(index)] for index in picked)
    else:
        driven = select(file, STIMULI[stimulus])
    if not driven:
        raise TrialError(f"{dataset} has no neurons for the stimulus '{stimulus}'")

    groups = {name: select(file, where) for name, where in (REGIONS | POPULATIONS).items()}
    groups = {name: rows for name, rows in groups.items() if rows}
    points = positions(file)
    return Plan(
        graph=file.graph(),
        graph_id=file.id,
        dataset=dataset,
        stimulus=stimulus,
        driven=driven,
        rate=rate,
        seed=seed,
        kernel=kernel,
        groups={"all neurons": list(range(file.neuron_count)), "driven": driven} | groups,
        recorded=sorted(set(select(file, {"role": ["motor", "descending"]}))),
        body_ids=file.body_ids(),
        grid=None if points is None else layout(points),
    )


@dataclass(frozen=True, kw_only=True)
class Frame:
    """The activity of one stretch of a trial."""

    time: float
    """Simulated time at the end of the stretch, in milliseconds."""
    spikes: int
    """Spikes of the whole brain in the stretch."""
    rates: dict[str, float]
    """Mean firing rate of each group over the stretch, in spikes per second per neuron."""
    raster: list[bool]
    """For each sampled neuron, whether it fired in the stretch."""
    awake: int
    """Neurons the kernel was stepping at the end of the stretch."""
    grid: list[float | None] = field(default_factory=list[float | None])
    """Mean firing rate of each cell of the plan's grid over the stretch, row by row
    from the top left, in spikes per second per neuron. None for an empty cell.
    Empty if the plan has no grid."""
    wall: float
    """Seconds of real time the stretch took to compute."""


class Trial:
    """One fly driven and watched as a `Plan` says.

    Attributes:
        plan (Plan): What is run.
        sample (list[int]): The neurons shown in the raster.
        stretch (int): Steps per frame.
    """

    def __init__(self, plan: Plan, *, stretch_ms: float = 10.0, sample: int = 32) -> None:
        self.plan = plan
        self.flies = rs.Population(plan.graph, [plan.seed], kernel=plan.kernel)
        self.dt = self.flies.model["dt"]
        self.stretch = max(1, round(stretch_ms / self.dt))
        self.flies.drive(0, plan.driven, plan.rate)
        self.names = list(plan.groups)
        # The kernel counts spikes per group. The named groups come first, then one
        # group per occupied cell of the grid.
        cells = plan.grid.cells if plan.grid else []
        self._occupied = [index for index, cell in enumerate(cells) if cell]
        self.flies.set_groups(
            [plan.groups[name] for name in self.names] + [cells[index] for index in self._occupied]
        )
        self.flies.log_spikes(0, 50_000_000)

        neurons = self.flies.neuron_count
        watched = plan.recorded or list(range(neurons))
        picked = np.random.default_rng(plan.seed).choice(
            len(watched), size=min(sample, len(watched)), replace=False
        )
        self.sample = sorted(watched[int(index)] for index in picked)
        self._keep = np.zeros(neurons, dtype=np.bool_)
        self._keep[plan.recorded] = True
        self._steps: list[Ints] = []
        self._neurons: list[Ints] = []
        self._counts = [0] * (len(self.names) + len(self._occupied))
        self.spikes = 0
        self.wall = 0.0

    @property
    def time(self) -> float:
        """Simulated time so far, in milliseconds."""
        return self.flies.step(0) * self.dt

    @property
    def speed(self) -> float:
        """Simulated time per real time so far: 1 is real time, below 1 is slower."""
        return self.time / 1000.0 / self.wall if self.wall > 0 else 0.0

    def frames(self, seconds: float) -> Iterator[Frame]:
        """Advance by `seconds` of simulated time, one stretch at a time."""
        remaining = round(seconds * 1000.0 / self.dt)
        while remaining > 0:
            steps = min(self.stretch, remaining)
            started = time.perf_counter()
            self.flies.advance(steps)
            wall = time.perf_counter() - started
            remaining -= steps

            raw_steps, raw_neurons = self.flies.take_spikes(0)
            fired_at: Ints = np.frombuffer(raw_steps, dtype="<u4")
            fired: Ints = np.frombuffer(raw_neurons, dtype="<u4")
            kept = self._keep[fired]
            self._steps.append(fired_at[kept])
            self._neurons.append(fired[kept])

            counts = self.flies.group_counts(0)
            seconds_run = steps * self.dt / 1000.0
            fresh = [count - before for count, before in zip(counts, self._counts, strict=True)]
            self._counts = counts
            rates = {
                name: spikes / (len(self.plan.groups[name]) * seconds_run)
                for name, spikes in zip(self.names, fresh, strict=False)
            }
            grid: list[float | None] = []
            if self.plan.grid:
                cells = self.plan.grid.cells
                grid = [None] * len(cells)
                for index, spikes in zip(self._occupied, fresh[len(self.names) :], strict=True):
                    grid[index] = spikes / (len(cells[index]) * seconds_run)
            self.spikes += len(fired)
            self.wall += wall
            yield Frame(
                time=self.time,
                spikes=len(fired),
                rates=rates,
                raster=np.isin(self.sample, fired).tolist(),
                awake=self.flies.awake_count(0),
                wall=wall,
                grid=grid,
            )

    def mean_rates(self) -> dict[str, float]:
        """The mean firing rate of each named group over the whole trial so far, in
        spikes per second per neuron."""
        seconds = self.time / 1000.0
        if seconds == 0:
            return dict.fromkeys(self.names, 0.0)
        return {
            name: count / (len(self.plan.groups[name]) * seconds)
            for name, count in zip(self.names, self.flies.group_counts(0), strict=False)
        }

    def run(self, seconds: float) -> None:
        """Advance by `seconds` of simulated time without reporting along the way."""
        for _ in self.frames(seconds):
            pass

    def recorded_spikes(self) -> tuple[Ints, Ints]:
        """The spikes of the recorded neurons so far: the step and the neuron of each."""
        if not self._steps:
            empty: Ints = np.zeros(0, dtype=np.uint32)
            return empty, empty
        return np.concatenate(self._steps), np.concatenate(self._neurons)

    def save(self, path: Path) -> None:
        """
        Write the recorded neurons' spikes with everything needed to repeat the run.

        The file is a NumPy `.npz` archive: `step` and `neuron` (the graph row) for
        each spike, `body_id` (the dataset's identifier of that neuron), and `run`, a
        JSON text with the seed, the graph file's id, the stimulus and the model.
        """
        steps, neurons = self.recorded_spikes()
        plan = self.plan
        body_ids = np.asarray(plan.body_ids, dtype=np.uint64)
        run = {
            "dataset": plan.dataset,
            "graph_id": plan.graph_id,
            "stimulus": plan.stimulus,
            "driven": plan.driven,
            "rate": plan.rate,
            "seed": plan.seed,
            "kernel": plan.kernel,
            "precision": self.flies.precision,
            "model": self.flies.model,
            "steps": self.flies.step(0),
            "spikes": self.spikes,
            "state_hash": f"{self.flies.state_hash(0):016x}",
        }
        path.parent.mkdir(parents=True, exist_ok=True)
        np.savez_compressed(
            path,
            step=steps,
            neuron=neurons,
            body_id=body_ids[neurons] if len(body_ids) else neurons.astype(np.uint64),
            run=np.asarray(json.dumps(run)),
        )
