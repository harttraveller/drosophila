"""Type stubs for the compiled module built from `python/src/lib.rs`."""

from collections.abc import Mapping, Sequence
from os import PathLike
from typing import final

type _Path = str | PathLike[str]

class DataError(Exception):
    """A source table or a graph file is not what it should be."""

def core_version() -> str:
    """The version of the `drosophila-core` crate this module was built against."""

def sign_policies() -> list[str]:
    """The names of the built-in sign policies."""

def malecns_policy(
    sign: str = "shiu", *, min_contacts: int = 1, self_connections: bool = True
) -> str:
    """A MaleCNS build policy with a built-in sign policy, as JSON."""

def flywire_policy(*, min_contacts: int = 1, self_connections: bool = True) -> str:
    """A FlyWire build policy, as JSON. The defaults give the graph as published."""

def policy_label(policy: str) -> str:
    """The short name of a policy given as JSON, used in graph file names."""

def manifest_summary(manifest: str) -> str:
    """A report of a build for people, from a manifest given as JSON."""

def build_malecns(
    dataset: str,
    weights: _Path,
    annotations: _Path,
    transmitters: _Path,
    output: _Path,
    policy: str,
) -> str:
    """Builds a MaleCNS graph file and returns its manifest as JSON."""

def build_flywire(
    dataset: str,
    neurons: _Path,
    connectivity: _Path,
    output: _Path,
    policy: str,
) -> str:
    """Builds a FlyWire graph file and returns its manifest as JSON."""

@final
class GraphFile:
    """A graph file loaded into memory with every check passed."""

    @staticmethod
    def open(path: _Path) -> GraphFile:
        """Reads and verifies a graph file. Raises `DataError` if it is damaged."""

    @property
    def id(self) -> str:
        """The file's content hash as 64 hexadecimal digits."""

    @property
    def neuron_count(self) -> int: ...
    @property
    def edge_count(self) -> int: ...
    @property
    def contact_count(self) -> int:
        """The number of synaptic contacts over all edges."""

    @property
    def modulatory_edge_count(self) -> int:
        """The number of modulatory edges: the connections of neurons whose effect
        is slow, which the file keeps apart from the graph."""

    @property
    def modulatory_contact_count(self) -> int:
        """The number of synaptic contacts over all modulatory edges."""

    @property
    def manifest(self) -> str:
        """The manifest as JSON, exactly as stored in the file."""

    @property
    def unit_count(self) -> int:
        """The number of units."""

    def body_ids(self) -> list[int]:
        """The dataset's identifier of each neuron, in graph order."""

    def neuron_columns(self) -> list[str]:
        """The column names of the neuron table."""

    def neuron_text(self, column: str) -> list[str | None]:
        """A text column of the neuron table, one value per neuron."""

    def unit_columns(self) -> list[str]:
        """The column names of the unit table."""

    def unit_text(self, column: str) -> list[str | None]:
        """A text column of the unit table, one value per unit."""

    def select(self, where: Mapping[str, Sequence[str]], count: int | None = None) -> list[int]:
        """The rows of the neurons a selector matches, ascending. With `count`, the
        selector must match exactly that many neurons."""

    def out_edges(self, neuron: int) -> tuple[list[int], list[int]]:
        """The targets and signed contact counts of the edges leaving a neuron."""

    def modulatory_out_edges(self, neuron: int) -> tuple[list[int], list[int]]:
        """The targets and contact counts of the modulatory edges leaving a neuron.
        The counts have no sign."""
