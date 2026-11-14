"""The brain as a general-purpose graph, for questions the simulation does not ask.

`to_rustworkx` gives the connectome as a `rustworkx.PyDiGraph`: path, reachability
and centrality queries work on it directly. The kernel keeps its own layout; this
is a copy for looking at, and for editing. `from_rustworkx` turns an edited copy
back into a graph the kernel runs.

    import rustworkx as rx
    from drosophila import research

    graph = research.to_rustworkx(file, min_contacts=5)
    paths = rx.dijkstra_shortest_paths(graph, source_row, target_row)
    graph.remove_edge(a, b)
    edited = research.from_rustworkx(graph)        # an `rs.Graph`
    research.graph_id(edited)                      # what tells it from the original

Node `i` of the exported graph is row `i` of the graph file, so every annotation is
`file.neuron_text(column)[i]`; the node's own payload is the neuron's body ID. An
edge's payload is its signed contact count.
"""

import hashlib

import numpy as np
import rustworkx as rx

from drosophila import rs

CHUNK = 1_000_000
"""Edges handed to rustworkx at a time, to bound the memory of the hand-over."""


def to_rustworkx(file: rs.GraphFile, *, min_contacts: int = 1) -> "rx.PyDiGraph[int, int]":
    """
    The graph file's fast edges as a directed graph.

    Args:
        file (rs.GraphFile): The graph file.
        min_contacts (int): Leave out edges with fewer contacts. The full MaleCNS
            graph has 25 million edges and takes several gigabytes as a
            general-purpose graph; 5 keeps a quarter of them.
    """
    offsets, targets, counts = file.graph().arrays()
    row_ptr = np.frombuffer(offsets, dtype="<u4").astype(np.int64)
    target = np.frombuffer(targets, dtype="<u4")
    count = np.frombuffer(counts, dtype="<i2")
    source = np.repeat(np.arange(len(row_ptr) - 1, dtype=np.uint32), np.diff(row_ptr))
    keep = np.abs(count) >= min_contacts

    graph: rx.PyDiGraph[int, int] = rx.PyDiGraph(multigraph=False)
    graph.add_nodes_from(file.body_ids())
    kept = np.flatnonzero(keep)
    for start in range(0, len(kept), CHUNK):
        part = kept[start : start + CHUNK]
        graph.add_edges_from(
            list(
                zip(source[part].tolist(), target[part].tolist(), count[part].tolist(), strict=True)
            )
        )
    return graph


def from_rustworkx(graph: "rx.PyDiGraph[int, int]") -> rs.Graph:
    """
    A graph the kernel runs, from a directed graph whose edge payloads are signed
    contact counts. Node `i` becomes neuron `i`.

    Raises:
        ValueError: Raised if an edge has a count of zero or one that does not fit
            16 bits, or if two edges join the same pair in the same direction.
    """
    edges = graph.weighted_edge_list()
    sources = [edge[0] for edge in edges]
    targets = [edge[1] for edge in edges]
    counts = [edge[2] for edge in edges]
    if any(not -32767 <= count <= 32767 for count in counts):
        raise ValueError("a contact count does not fit 16 bits")
    return rs.Graph.from_edges(graph.num_nodes(), sources, targets, counts)


def graph_id(graph: rs.Graph) -> str:
    """A hash of a graph's edges: the same for two graphs exactly when they have the
    same neurons, connections and contact counts. It identifies a graph derived by
    editing, which has no graph file and so no file id."""
    digest = hashlib.sha256()
    for part in graph.arrays():
        digest.update(len(part).to_bytes(8, "little"))
        digest.update(part)
    return digest.hexdigest()
