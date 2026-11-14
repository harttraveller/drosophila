"""What the experiments share: opening graphs and turning spikes into rates."""

import json
from collections.abc import Mapping, Sequence
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import numpy.typing as npt
from drosophila import connectome, rs
from drosophila.literal import ConnectomeName, KernelName, Precision

type Ints = npt.NDArray[np.int64]
type Floats = npt.NDArray[np.float64]


def graph_file(name: ConnectomeName, policy: str | None = None) -> rs.GraphFile:
    """A connectome's graph file under a build policy, built first if it is not there."""
    source = connectome.connectomes[name]
    policy = source.policy() if policy is None else policy
    path = source.graph_path(policy)
    if not path.is_file():
        source.build(policy)
    return rs.GraphFile.open(path)


def malecns_policy(
    name: str,
    *,
    min_contacts: int = 1,
    **effects: int | str,
) -> str:
    """A MaleCNS build policy: the published signs with some transmitters' effects
    replaced. `name` goes into the graph file's name, so each variant has its own."""
    policy = json.loads(connectome.malecns.policy("shiu", min_contacts=min_contacts))
    signs = policy["sign"]["transmitter"]
    signs["name"] = name
    for transmitter, effect in effects.items():
        if transmitter not in signs:
            raise KeyError(transmitter)
        signs[transmitter] = effect
    return json.dumps(policy)


def remove_graph(name: ConnectomeName, policy: str) -> None:
    """Deletes the graph file of a policy that only an experiment needed."""
    connectome.connectomes[name].graph_path(policy).unlink(missing_ok=True)


@dataclass(frozen=True, kw_only=True)
class Counts:
    """Spikes per neuron of several flies over one window of time."""

    per_fly: Ints
    """One row per fly, one column per neuron."""
    seconds: float

    def rate(self, rows: Sequence[int]) -> Floats:
        """Per fly: the mean firing rate of these neurons, in spikes per second each."""
        return self.per_fly[:, list(rows)].mean(axis=1) / self.seconds

    def total(self) -> Floats:
        """Per fly: spikes per second over the whole network."""
        return self.per_fly.sum(axis=1) / self.seconds

    def active(self) -> Ints:
        """Per fly: the number of neurons that fired at least once."""
        return (self.per_fly > 0).sum(axis=1)


class Run:
    """Several flies on one graph, advanced together and counted window by window.

    Fly `k` has seed `seed + k`.
    """

    def __init__(
        self,
        graph: rs.Graph,
        flies: int,
        *,
        seed: int = 0,
        model: Mapping[str, float] | None = None,
        kernel: KernelName = "lazy",
        precision: Precision = "f32",
    ) -> None:
        self.flies = rs.Population(
            graph,
            [seed + fly for fly in range(flies)],
            kernel=kernel,
            precision=precision,
            model=model,
        )
        self.flies.count_neurons(True)
        self.count = flies
        self.dt = self.flies.model["dt"]

    def drive(self, rows: Sequence[int], hz: float, *, exempt: bool = True) -> None:
        """Gives these neurons random input at `hz` in every fly. 0 stops it."""
        for fly in range(self.count):
            self.flies.drive(fly, list(rows), hz, exempt=exempt)

    def release(self, rows: Sequence[int]) -> None:
        """Stops the input to these neurons and gives them their refractory period back."""
        for fly in range(self.count):
            self.flies.drive(fly, list(rows), 0.0, exempt=False)
            self.flies.set_exempt(fly, list(rows), False)

    def silence(self, rows: Sequence[int]) -> None:
        for fly in range(self.count):
            self.flies.set_silenced(fly, list(rows))

    def advance(self, seconds: float) -> Counts:
        """Advances every fly and returns the spikes of exactly this stretch."""
        for fly in range(self.count):
            self.flies.clear_counts(fly)
        self.flies.advance(round(seconds * 1000.0 / self.dt))
        per_fly = np.stack([
            np.frombuffer(self.flies.neuron_counts(fly), dtype="<u4").astype(np.int64)
            for fly in range(self.count)
        ])
        return Counts(per_fly=per_fly, seconds=seconds)


def spread(values: Floats) -> str:
    """A mean and standard deviation over flies, as text."""
    return f"{values.mean():.1f} ± {values.std():.1f}"


def table(header: Sequence[str], rows: Sequence[Sequence[object]]) -> str:
    """A Markdown table."""
    lines = ["| " + " | ".join(header) + " |", "|" + "---|" * len(header)]
    lines += ["| " + " | ".join(str(cell) for cell in row) + " |" for row in rows]
    return "\n".join(lines)


def repository() -> Path:
    """The repository root: the nearest parent holding the Cargo workspace and `meta/`."""
    for path in (Path.cwd(), *Path.cwd().parents):
        if (path / "Cargo.toml").is_file() and (path / "meta").is_dir():
            return path
    raise SystemExit("validate: run this from inside the drosophila repository")
