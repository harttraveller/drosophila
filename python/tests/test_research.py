"""The brain as a `rustworkx` graph, and back."""

import pytest
import rustworkx as rx
from drosophila import connectome, research, rs


def test_an_edited_graph_goes_back_to_the_kernel() -> None:
    graph: rx.PyDiGraph[int, int] = rx.PyDiGraph(multigraph=False)
    graph.add_nodes_from([101, 102, 103, 104])
    graph.add_edges_from([(0, 1, 900), (1, 2, 900), (2, 3, -40)])
    kernel = research.from_rustworkx(graph)
    assert (kernel.neuron_count, kernel.edge_count, kernel.contact_count) == (4, 3, 1840)
    assert kernel.out_edges(2) == ([3], [-40])
    first = research.graph_id(kernel)
    assert len(first) == 64 and research.graph_id(research.from_rustworkx(graph)) == first

    # Cut the chain and add a way round: another graph, with another id, that runs.
    graph.remove_edge(1, 2)
    graph.add_edge(0, 2, 900)
    edited = research.from_rustworkx(graph)
    assert research.graph_id(edited) != first
    flies = rs.Population(edited, [0])
    flies.count_neurons(True)
    flies.add_events(0, [0], [0])
    flies.advance(1000)
    assert list(flies.neuron_counts(0)[::4]) == [1, 1, 1, 0]

    graph.add_edge(3, 0, 40_000)
    with pytest.raises(ValueError, match="does not fit 16 bits"):
        research.from_rustworkx(graph)


def test_the_real_brain_exports_with_its_counts_and_identifiers() -> None:
    if not connectome.malecns.downloaded:
        pytest.skip("malecns-v1.0: source datasets not downloaded")
    path = connectome.malecns.graph_path()
    if not path.is_file():
        pytest.skip("the default MaleCNS graph file is not built")
    file = rs.GraphFile.open(path)
    graph = research.to_rustworkx(file, min_contacts=20)
    assert graph.num_nodes() == file.neuron_count
    assert 0 < graph.num_edges() < file.edge_count // 10
    assert all(abs(count) >= 20 for count in graph.edges())
    ids = file.body_ids()
    assert graph[0] == ids[0] and graph[len(ids) - 1] == ids[-1]
    # An edge of the export is an edge of the file, with the same signed count.
    source, target, count = graph.weighted_edge_list()[1000]
    targets, counts = file.out_edges(source)
    assert counts[targets.index(target)] == count

    # A question the simulation does not ask: how many connections from a sweet
    # taste neuron to the motor neuron that extends the proboscis?
    sweet = file.select({"type": ["LB3c"], "side": ["R"]})[0]
    motor = file.select({"type": ["MN9"], "side": ["L"]})[0]
    hops = rx.dijkstra_shortest_path_lengths(graph, sweet, lambda _: 1.0, goal=motor)
    assert 2 <= hops[motor] <= 4

    back = research.from_rustworkx(graph)
    assert (back.neuron_count, back.edge_count) == (file.neuron_count, graph.num_edges())
