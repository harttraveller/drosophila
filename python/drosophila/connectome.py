"""Building graph files: from the downloaded source tables to the one file the
simulation loads.

The work is done in Rust (`drosophila.rs`). This module knows which source files
make up each connectome and where the graph files go. The file format and the build
rules are specified in `meta/agent/docs/graph-file-format.md`.
"""

from abc import ABC, abstractmethod
from dataclasses import dataclass
from pathlib import Path
from typing import ClassVar, override

from drosophila import data, rs, user
from drosophila.literal import ConnectomeName, DatasetGroup, SignPolicyName

graphs_directory = user.cache / "graphs"
"""Where `drosophila data build` writes graph files."""


class MissingSourceError(Exception):
    """Raised when a connectome is built before its source files are downloaded."""

    def __init__(self, name: ConnectomeName, missing: list[str]) -> None:
        flag = " --flywire" if name.startswith("flywire") else ""
        super().__init__(
            f"{name}: source files not downloaded: {', '.join(missing)}. "
            f"Run `drosophila data download{flag}`."
        )


@dataclass(frozen=True, kw_only=True)
class Connectome(ABC):
    """A dataset a graph file can be built from."""

    group: ClassVar[DatasetGroup]
    name: ConnectomeName

    @property
    @abstractmethod
    def sources(self) -> tuple[data.Dataset, ...]:
        """The source files the build reads."""

    @abstractmethod
    def policy(
        self, sign: SignPolicyName = "shiu", min_contacts: int = 1, self_connections: bool = True
    ) -> str:
        """
        A build policy for this connectome, as JSON.

        Args:
            sign (SignPolicyName): The rule for connection signs. Ignored by
                connectomes whose source already gives a sign for every connection.
            min_contacts (int): Connections with fewer synaptic contacts are left
                out. 1 keeps every connection.
            self_connections (bool): Whether a neuron's connection to itself is kept.
        """

    @abstractmethod
    def _build(self, policy: str, output: Path) -> str: ...

    @property
    def downloaded(self) -> bool:
        return all(source.downloaded for source in self.sources)

    def graph_path(self, policy: str | None = None) -> Path:
        """Where the graph file for a policy is kept. The default policy if none is given."""
        label = rs.policy_label(self.policy() if policy is None else policy)
        return graphs_directory / f"{self.name}.{label}.graph"

    def build(self, policy: str | None = None, output: Path | None = None) -> str:
        """
        Build the graph file and return its manifest as JSON.

        The same sources and policy always give the same bytes.

        Args:
            policy (str | None): A build policy as JSON. The default policy if None.
            output (Path | None): Where to write the file. `graph_path(policy)` if None.

        Raises:
            MissingSourceError: Raised if a source file has not been downloaded.
            rs.DataError: Raised if a source table is not what the build expects.
            ValueError: Raised if the policy is not valid for this connectome.
        """
        missing = [source.name for source in self.sources if not source.downloaded]
        if missing:
            raise MissingSourceError(self.name, missing)
        policy = self.policy() if policy is None else policy
        return self._build(policy, self.graph_path(policy) if output is None else output)


@dataclass(frozen=True, kw_only=True)
class MaleCNS(Connectome):
    """A release of the male central nervous system connectome."""

    group: ClassVar[DatasetGroup] = "malecns"
    weights: data.Feather
    annotations: data.Feather
    transmitters: data.Feather

    @property
    @override
    def sources(self) -> tuple[data.Dataset, ...]:
        return (self.weights, self.annotations, self.transmitters)

    @override
    def policy(
        self, sign: SignPolicyName = "shiu", min_contacts: int = 1, self_connections: bool = True
    ) -> str:
        return rs.malecns_policy(sign, min_contacts=min_contacts, self_connections=self_connections)

    @override
    def _build(self, policy: str, output: Path) -> str:
        return rs.build_malecns(
            self.name,
            self.weights.path,
            self.annotations.path,
            self.transmitters.path,
            output,
            policy,
        )


@dataclass(frozen=True, kw_only=True)
class FlyWire(Connectome):
    """A FlyWire release in the form Shiu et al. published it, for validation."""

    group: ClassVar[DatasetGroup] = "flywire"
    neurons: data.CSV
    connectivity: data.Parquet

    @property
    @override
    def sources(self) -> tuple[data.Dataset, ...]:
        return (self.neurons, self.connectivity)

    @override
    def policy(
        self, sign: SignPolicyName = "shiu", min_contacts: int = 1, self_connections: bool = True
    ) -> str:
        # The published table carries a sign for every connection, so `sign` has no say.
        return rs.flywire_policy(min_contacts=min_contacts, self_connections=self_connections)

    @override
    def _build(self, policy: str, output: Path) -> str:
        return rs.build_flywire(
            self.name, self.neurons.path, self.connectivity.path, output, policy
        )


malecns = MaleCNS(
    name="malecns-v1.0",
    weights=data.connectome_weights,
    annotations=data.body_annotations,
    transmitters=data.body_neurotransmitters,
)

flywire_783 = FlyWire(
    name="flywire-v783",
    neurons=data.completeness_783,
    connectivity=data.connectivity_783,
)

flywire_630 = FlyWire(
    name="flywire-v630",
    neurons=data.completeness_630,
    connectivity=data.connectivity_630,
)

connectomes: dict[ConnectomeName, Connectome] = {
    connectome.name: connectome for connectome in (malecns, flywire_783, flywire_630)
}
