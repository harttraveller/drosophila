"""The verifier passes a correct graph file and names the check each single error breaks.

The files are written by `fly_writer`, a second implementation of the format
specification that shares no code with the verifier, from the synthetic sources
of `fly_sources`. Every mutation that changes the inside of a section goes
through the writer, so the hashes are right and only the content is wrong.
"""

import json
import struct
import sys
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import numpy as np
import pytest
from drosophila_verify import edges
from drosophila_verify import verifier as v
from drosophila_verify.__main__ import main
from numpy.typing import NDArray

from .arrow_out import Cell, Col
from .fly_sources import (
    ANNOTATION_COLUMNS,
    FlyData,
    MaleData,
    SourceFile,
    write_flywire,
    write_malecns,
)
from .fly_writer import (
    CAUTIOUS,
    Built,
    Policy,
    assemble,
    build_flywire,
    build_malecns,
    bump,
    identity,
    manifest_bytes,
    node,
    rehash_header,
)

PUBLISHED = Policy(neurons="listed", sign_name="published")

MALE_POLICIES = [
    Policy(),
    Policy(
        neurons="traced",
        min_contacts=2,
        self_connections=False,
        sign_name="cautious",
        signs=CAUTIOUS,
        by_type=(("DNa02", -1),),
    ),
    Policy(
        neurons="typed",
        sign_name="mine",
        signs=(1, -1, -1, 1, 0, 1, 1, -1),
        by_type=(("LB3c", 0), ("KC", 1)),
    ),
    Policy(min_contacts=3, self_connections=False),
]
FLY_POLICIES = [
    PUBLISHED,
    Policy(neurons="listed", sign_name="published", min_contacts=2, self_connections=False),
]

# Every check that needs the neurons re-derived from the sources.
NEEDS_NEURONS = {
    v.KEPT,
    v.CARRIED,
    v.ADDED,
    v.SOURCE_RULES,
    v.ROW_PTR,
    v.TARGETS,
    v.COUNTS,
    v.NEURON_ACCOUNT,
    v.EDGE_ACCOUNT,
    v.SIGN_GROUPS,
}


@dataclass(frozen=True)
class Case:
    """Source files in a directory, and where to write the graph file."""

    sources: Path
    files: list[SourceFile]
    graph: Path

    def failed(self, data: bytes) -> set[str]:
        """Write a graph file and return the names of the checks that fail on it."""
        self.graph.write_bytes(data)
        report = v.verify(self.graph, self.sources)
        assert [outcome.name for outcome in report.outcomes] == list(v.CHECKS)
        return set(report.failed())


def male_case(directory: Path, data: MaleData) -> Case:
    sources = directory / "sources"
    sources.mkdir()
    return Case(sources, write_malecns(data, sources), directory / "test.graph")


def fly_case(directory: Path, data: FlyData) -> Case:
    sources = directory / "sources"
    sources.mkdir()
    return Case(sources, write_flywire(data, sources), directory / "test.graph")


# ---------------------------------------------------------------- correct files


@pytest.mark.parametrize("policy", MALE_POLICIES, ids=lambda policy: policy.sign_name)
def test_correct_malecns_file_passes(tmp_path: Path, policy: Policy) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    assert case.failed(build_malecns(data, policy, case.files).to_bytes()) == set()


@pytest.mark.parametrize("policy", FLY_POLICIES, ids=lambda policy: f"min{policy.min_contacts}")
def test_correct_flywire_file_passes(tmp_path: Path, policy: Policy) -> None:
    data = FlyData()
    case = fly_case(tmp_path, data)
    assert case.failed(build_flywire(data, policy, case.files).to_bytes()) == set()


def test_the_synthetic_graph_is_not_trivial(tmp_path: Path) -> None:
    """The default MaleCNS file has what the mutations below rely on."""
    data = MaleData()
    built = build_malecns(data, Policy(), male_case(tmp_path, data).files)
    assert built.body_ids == [10, 11, 20, 21, 22, 30, 31, 40, 41, 60]
    assert len(built.targets) == 14
    assert any(count > 0 for count in built.counts)
    assert any(count < 0 for count in built.counts)
    assert built.column("units", "name") == ["AN1@U", "DNa02@L", "DNa02@R", "MN1@M", "LB3c@L"]
    assert built.column("units", "count") == [1, 1, 1, 1, 2]
    assert built.column("units", "entryNerve")[4] == "LabN|PhN"
    assert built.column("neurons", "side") == ["R", "L", "L", "L", "U", "M", "U", "R", "L", "L"]
    assert built.column("neurons", "transmitter")[2:4] == ["unclear", "absent"]
    removed = node(built.manifest, "edges", "removed", 0)
    assert removed == {"rule": "endpoint_not_kept", "edges": 4, "contacts": 14}


def test_an_edge_between_dropped_neurons_may_exceed_the_count_range(tmp_path: Path) -> None:
    data = MaleData()
    data.weights.append((51, 50, 40_000))
    case = male_case(tmp_path, data)
    assert case.failed(build_malecns(data, Policy(), case.files).to_bytes()) == set()


# ------------------------------------------------- mutations inside the sections


def flip_count_sign(built: Built) -> None:
    built.counts[0] = -built.counts[0]


def drop_edge(built: Built) -> None:
    del built.targets[0]
    del built.counts[0]
    built.row_ptr[1:] = [end - 1 for end in built.row_ptr[1:]]


def zero_count(built: Built) -> None:
    built.counts[3] = 0


def swap_edges_in_a_row(built: Built) -> None:
    assert built.row_ptr[1] >= 2
    built.targets[0], built.targets[1] = built.targets[1], built.targets[0]
    built.counts[0], built.counts[1] = built.counts[1], built.counts[0]


def retarget_edge(built: Built) -> None:
    """Point the last edge of the first neuron at another neuron it has no edge to."""
    last = built.row_ptr[1] - 1
    assert built.targets[last] < 9
    built.targets[last] = 9


def wrong_unit_count(built: Built) -> None:
    counts = built.column("units", "count")
    counts[0] = 7


def swap_unit_rows(built: Built) -> None:
    for column in list(built.unit_table):
        values = built.column("units", column.name)
        values[0], values[1] = values[1], values[0]


def wrong_unit_annotation(built: Built) -> None:
    built.column("units", "entryNerve")[4] = "PhN|LabN"


def selector_with_whitespace(built: Built) -> None:
    selectors = built.column("units", "selector")
    assert isinstance(selectors[0], str)
    selectors[0] = selectors[0].replace(",", ", ")


def selector_on_a_number_column(built: Built) -> None:
    built.column("units", "selector")[0] = '{"sign":["1"]}'


def selector_out_of_order(built: Built) -> None:
    selector = '{"type":["AN1"],"side":["U"],"role":["ascending"]}'
    built.column("units", "selector")[0] = selector


def removed_edges_tally(built: Built) -> None:
    bump(node(built.manifest, "edges", "removed", 0), "edges")
    bump(node(built.manifest, "edges", "source"), "edges")


def removed_contacts_tally(built: Built) -> None:
    bump(node(built.manifest, "edges", "removed", 0), "contacts", -1)
    bump(node(built.manifest, "edges", "removed", 2), "contacts", 1)


def excitatory_tally(built: Built) -> None:
    bump(node(built.manifest, "edges", "excitatory"), "contacts")
    bump(node(built.manifest, "edges", "inhibitory"), "contacts", -1)


def max_contacts_tally(built: Built) -> None:
    bump(node(built.manifest, "edges"), "max_contacts")


def kept_edges_tally(built: Built) -> None:
    bump(node(built.manifest, "edges", "kept"), "edges")


def sign_group_tally(built: Built) -> None:
    bump(node(built.manifest, "sign_groups", 0), "contacts")


def sign_group_dropped(built: Built) -> None:
    groups = built.manifest["sign_groups"]
    assert isinstance(groups, list)
    groups.pop()


def role_tally(built: Built) -> None:
    bump(node(built.manifest, "roles", 3), "neurons_without_unit")


def role_units_tally(built: Built) -> None:
    bump(node(built.manifest, "roles", 1), "units", -1)


def neuron_tally(built: Built) -> None:
    bump(node(built.manifest, "neurons"), "source_rows")
    bump(node(built.manifest, "neurons", "removed", 0), "neurons")


def neuron_removal_rule(built: Built) -> None:
    node(built.manifest, "neurons", "removed", 0)["rule"] = "no_type"


def wrong_identity(built: Built) -> None:
    built.manifest["identity"] = "0" * 64


def source_hash_in_manifest(built: Built) -> None:
    node(built.manifest, "sources", 1)["sha256"] = "0" * 64
    built.seal()


def source_hash_without_new_identity(built: Built) -> None:
    node(built.manifest, "sources", 1)["sha256"] = "0" * 64


def source_size_in_manifest(built: Built) -> None:
    bump(node(built.manifest, "sources", 0), "bytes")


def manifest_field_order(built: Built) -> None:
    built.manifest["builder"] = built.manifest.pop("builder")


def manifest_extra_format_version(built: Built) -> None:
    built.manifest["format_version"] = 2


def recorded_min_contacts(built: Built) -> None:
    """The file was built keeping every edge, but says it dropped those below 2 contacts."""
    node(built.manifest, "policy")["min_contacts"] = 2
    built.seal()


def recorded_self_connections(built: Built) -> None:
    node(built.manifest, "policy")["self_connections"] = False
    built.seal()


def recorded_neuron_rule(built: Built) -> None:
    node(built.manifest, "policy")["neurons"] = "typed"
    built.seal()


def recorded_sign_of_a_built_in(built: Built) -> None:
    """Named `shiu`, but with histamine inhibitory."""
    node(built.manifest, "policy", "sign", "transmitter")["histamine"] = -1
    built.seal()


def change(table: str, column: str, row: int, value: Cell) -> Callable[[Built], None]:
    def mutate(built: Built) -> None:
        values = built.column(table, column)
        assert values[row] != value
        values[row] = value

    return mutate


def body_id(built: Built) -> None:
    built.body_ids[0] = 9
    built.column("neurons", "bodyId")[0] = 9


def body_id_only_in_the_array(built: Built) -> None:
    built.body_ids[0] = 9


def text_with_wide_offsets(built: Built) -> None:
    """Text is stored as Arrow `string`, also where the source has 64-bit offsets."""
    for index, column in enumerate(built.neuron_table):
        if column.name == "instance":
            built.neuron_table[index] = Col(column.name, "large_string", column.values)


def compressed_table(built: Built) -> None:
    built.compression = "lz4"


def two_record_batches(built: Built) -> None:
    built.neuron_batches = 2


MALE_MUTATIONS: list[tuple[Callable[[Built], None], set[str]]] = [
    (flip_count_sign, {v.COUNTS}),
    # The header's E no longer equals the manifest's kept edges, which a loader checks.
    (drop_edge, {v.MANIFEST, v.ROW_PTR, v.TARGETS, v.COUNTS}),
    (zero_count, {v.GRAPH_RULES, v.MANIFEST, v.COUNTS}),
    (swap_edges_in_a_row, {v.GRAPH_RULES, v.TARGETS, v.COUNTS}),
    # The counts array is unchanged, so only the targets differ.
    (retarget_edge, {v.TARGETS}),
    (wrong_unit_count, {v.UNIT_TABLE, v.SELECTORS}),
    (swap_unit_rows, {v.UNIT_TABLE}),
    (wrong_unit_annotation, {v.UNIT_TABLE}),
    (selector_with_whitespace, {v.UNIT_TABLE}),
    (selector_on_a_number_column, {v.UNIT_TABLE, v.SELECTORS}),
    (selector_out_of_order, {v.UNIT_TABLE, v.SELECTORS}),
    (removed_edges_tally, {v.EDGE_ACCOUNT}),
    (removed_contacts_tally, {v.EDGE_ACCOUNT}),
    (excitatory_tally, {v.EDGE_ACCOUNT}),
    (max_contacts_tally, {v.EDGE_ACCOUNT}),
    (kept_edges_tally, {v.MANIFEST, v.EDGE_ACCOUNT}),
    (sign_group_tally, {v.SIGN_GROUPS}),
    (sign_group_dropped, {v.SIGN_GROUPS}),
    (role_tally, {v.ROLE_ACCOUNTS}),
    (role_units_tally, {v.ROLE_ACCOUNTS}),
    (neuron_tally, {v.NEURON_ACCOUNT}),
    (neuron_removal_rule, {v.NEURON_ACCOUNT}),
    (wrong_identity, {v.IDENTITY}),
    (source_hash_in_manifest, {v.SOURCES}),
    (source_hash_without_new_identity, {v.SOURCES, v.IDENTITY}),
    (source_size_in_manifest, {v.SOURCES}),
    (manifest_field_order, {v.MANIFEST}),
    (manifest_extra_format_version, {v.MANIFEST}),
    (recorded_min_contacts, {v.ROW_PTR, v.TARGETS, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (recorded_self_connections, {v.ROW_PTR, v.TARGETS, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (
        recorded_neuron_rule,
        {v.KEPT, v.CARRIED, v.ADDED, v.ROW_PTR, v.TARGETS, v.COUNTS}
        | {v.NEURON_ACCOUNT, v.EDGE_ACCOUNT, v.SIGN_GROUPS, v.ROLE_ACCOUNTS},
    ),
    (
        recorded_sign_of_a_built_in,
        {v.MANIFEST, v.ADDED, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS},
    ),
    # Carried-through annotation columns: text, a missing value, a number, a list.
    (change("neurons", "instance", 0, "changed"), {v.CARRIED}),
    (change("neurons", "instance", 3, None), {v.CARRIED}),
    (change("neurons", "statusLabel", 9, "Reviewed"), {v.CARRIED}),
    (change("neurons", "group", 0, 10.5), {v.CARRIED}),
    (change("neurons", "group", 1, 0.0), {v.CARRIED}),
    (change("neurons", "somaLocation", 0, [1, 2, 4]), {v.CARRIED}),
    (change("neurons", "somaLocation", 1, None), {v.CARRIED}),
    # Added columns of a neuron that is in no unit.
    (change("neurons", "sign", 7, -1), {v.ADDED}),
    (change("neurons", "side", 7, "L"), {v.ADDED}),
    (change("neurons", "transmitter", 8, "gaba"), {v.ADDED}),
    # A role for a typed neuron also makes a unit the stored unit table does not have.
    (change("neurons", "role", 7, "motor"), {v.ADDED, v.UNIT_TABLE}),
    # A neuron of a unit: the stored unit no longer matches the neuron table.
    (change("neurons", "side", 0, "L"), {v.ADDED, v.UNIT_TABLE, v.SELECTORS}),
    (body_id, {v.KEPT, v.CARRIED}),
    (body_id_only_in_the_array, {v.TABLES, v.KEPT}),
    (text_with_wide_offsets, {v.CARRIED}),
    (compressed_table, {v.TABLES}),
    (two_record_batches, {v.TABLES}),
]


@pytest.mark.parametrize(
    ("mutate", "expected"), MALE_MUTATIONS, ids=[m[0].__name__ for m in MALE_MUTATIONS]
)
def test_malecns_mutation_fails_the_expected_checks(
    tmp_path: Path, mutate: Callable[[Built], None], expected: set[str]
) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    mutate(built)
    assert case.failed(built.to_bytes()) == expected


def fly_sign_in_table(built: Built) -> None:
    signs = built.column("neurons", "sign")
    assert signs[0] == 1
    signs[0] = -1


def fly_no_outputs_given_a_sign(built: Built) -> None:
    signs = built.column("neurons", "sign")
    assert signs[3] == 0
    signs[3] = 1


def fly_completed(built: Built) -> None:
    completed = built.column("neurons", "Completed")
    completed[1] = not completed[1]


def fly_roles(built: Built) -> None:
    built.manifest["roles"] = [
        {"role": "motor", "neurons": 1, "units": 1, "neurons_without_unit": 0}
    ]


def fly_endpoint_rule_listed(built: Built) -> None:
    removed = node(built.manifest, "edges")["removed"]
    assert isinstance(removed, list)
    removed.insert(0, {"rule": "endpoint_not_kept", "edges": 0, "contacts": 0})


def fly_group_neurons(built: Built) -> None:
    bump(node(built.manifest, "sign_groups", 1), "neurons")
    bump(node(built.manifest, "sign_groups", 2), "neurons", -1)


def fly_policy_for_another_dataset(built: Built) -> None:
    node(built.manifest, "policy")["neurons"] = "superclass"
    built.seal()


FLY_MUTATIONS: list[tuple[Callable[[Built], None], set[str]]] = [
    (flip_count_sign, {v.COUNTS}),
    (drop_edge, {v.MANIFEST, v.ROW_PTR, v.TARGETS, v.COUNTS}),
    (fly_sign_in_table, {v.ADDED}),
    (fly_no_outputs_given_a_sign, {v.ADDED}),
    (fly_completed, {v.CARRIED}),
    (body_id, {v.KEPT, v.CARRIED}),
    (fly_roles, {v.ROLE_ACCOUNTS}),
    (fly_endpoint_rule_listed, {v.EDGE_ACCOUNT}),
    (fly_group_neurons, {v.SIGN_GROUPS}),
    (sign_group_tally, {v.SIGN_GROUPS}),
    (excitatory_tally, {v.EDGE_ACCOUNT}),
    (wrong_identity, {v.IDENTITY}),
    (source_hash_in_manifest, {v.SOURCES}),
    (recorded_min_contacts, {v.ROW_PTR, v.TARGETS, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (recorded_self_connections, {v.ROW_PTR, v.TARGETS, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (fly_policy_for_another_dataset, NEEDS_NEURONS),
]


@pytest.mark.parametrize(
    ("mutate", "expected"), FLY_MUTATIONS, ids=[m[0].__name__ for m in FLY_MUTATIONS]
)
def test_flywire_mutation_fails_the_expected_checks(
    tmp_path: Path, mutate: Callable[[Built], None], expected: set[str]
) -> None:
    data = FlyData()
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    mutate(built)
    assert case.failed(built.to_bytes()) == expected


def test_a_unit_table_in_a_flywire_file_fails(tmp_path: Path) -> None:
    """A dataset without a `role` column has an empty unit table of six columns."""
    data = FlyData()
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    male = MaleData()
    elsewhere = tmp_path / "malecns"
    elsewhere.mkdir()
    files = male_case(elsewhere, male).files
    built.unit_table = build_malecns(male, Policy(), files).unit_table
    assert case.failed(built.to_bytes()) == {v.UNIT_TABLE, v.SELECTORS}


# ------------------------------------------------------ mutations of the container


def set_byte(data: bytes, position: int, value: int) -> bytes:
    assert data[position] != value
    return data[:position] + bytes([value]) + data[position + 1 :]


def good_file(tmp_path: Path) -> tuple[Case, Built, bytes]:
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    return case, built, built.to_bytes()


def test_bad_section_hash(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    counts_digest = 64 + 64 * 2 + 32
    damaged = set_byte(data, counts_digest, data[counts_digest] ^ 1)
    assert case.failed(damaged) == {v.HEADER, v.HASHES}
    assert case.failed(rehash_header(damaged)) == {v.HASHES}


def test_changed_section_content_without_new_hashes(tmp_path: Path) -> None:
    """A flipped count sign in a file whose hashes were not recomputed."""
    case, _, data = good_file(tmp_path)
    (offset,) = struct.unpack_from("<Q", data, 64 + 64 * 2 + 16)
    count = struct.unpack_from("<h", data, offset)[0]
    damaged = data[:offset] + struct.pack("<h", -count) + data[offset + 2 :]
    assert case.failed(damaged) == {v.HASHES, v.COUNTS}


def test_non_zero_padding(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    # Between the header hash, which ends at 544, and the first section at 576.
    assert data[544:576] == b"\0" * 32
    assert case.failed(set_byte(data, 550, 1)) == {v.LAYOUT}
    # Between two sections.
    offset, length = struct.unpack_from("<QQ", data, 64 + 16)
    assert (offset + length) % 64 != 0
    assert case.failed(set_byte(data, offset + length, 0xFF)) == {v.LAYOUT}


def test_reserved_header_bytes(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    assert case.failed(rehash_header(set_byte(data, 63, 1))) == {v.HEADER}


def test_recorded_file_length(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    longer = data[:32] + struct.pack("<Q", len(data) + 1) + data[40:]
    assert case.failed(rehash_header(longer)) == {v.HEADER}


def test_bytes_after_the_last_section(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    assert case.failed(data + b"\0") == {v.HEADER, v.LAYOUT}


def test_truncated_file(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    failed = case.failed(data[:-10])
    assert {v.HEADER, v.LAYOUT, v.HASHES} <= failed
    assert v.SECTIONS not in failed


def test_wrong_magic_and_unknown_version(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    assert case.failed(b"DROSGRPX" + data[8:]) == set(v.CHECKS)
    case.graph.write_bytes(data[:8] + struct.pack("<I", 2) + data[12:])
    report = v.verify(case.graph, case.sources)
    assert "unsupported format version 2" in report.outcomes[0].line()


def test_section_offset_not_canonical(tmp_path: Path) -> None:
    """Every section moved 64 bytes further: still aligned, hashes right, layout wrong."""
    case, built, _ = good_file(tmp_path)
    sections = built.sections()
    data = assemble(sections, len(built.body_ids), len(built.targets))
    end = 64 + 64 * len(sections) + 32
    moved = bytearray(data[:end] + b"\0" * 64 + data[end:])
    for index in range(len(sections)):
        (offset,) = struct.unpack_from("<Q", moved, 64 + 64 * index + 16)
        struct.pack_into("<Q", moved, 64 + 64 * index + 16, offset + 64)
    struct.pack_into("<Q", moved, 32, len(moved))
    assert case.failed(rehash_header(bytes(moved))) == {v.LAYOUT}


def test_section_set(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    neurons, edges = len(built.body_ids), len(built.targets)
    sections = built.sections()

    swapped = [sections[1], sections[0], *sections[2:]]
    assert case.failed(assemble(swapped, neurons, edges)) == {v.SECTIONS}

    renamed = [("unitz" if tag == "units" else tag, content) for tag, content in sections]
    failed = case.failed(assemble(renamed, neurons, edges))
    assert v.SECTIONS in failed
    assert not {v.HEADER, v.LAYOUT, v.HASHES} & failed

    bad_tag = [("row ptr" if tag == "row_ptr" else tag, content) for tag, content in sections]
    assert {v.LAYOUT, v.SECTIONS} <= case.failed(assemble(bad_tag, neurons, edges))

    extra = [*sections, ("extra", b"more")]
    assert case.failed(assemble(extra, neurons, edges)) == {v.SECTIONS}

    short = [(tag, content[:-2] if tag == "counts" else content) for tag, content in sections]
    assert v.SECTIONS in case.failed(assemble(short, neurons, edges))


def test_manifest_not_indented(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    compact = json.dumps(built.manifest, separators=(",", ":")).encode("utf-8")
    sections = [
        (tag, compact if tag == "manifest" else content) for tag, content in built.sections()
    ]
    data = assemble(sections, len(built.body_ids), len(built.targets))
    assert case.failed(data) == {v.MANIFEST}


def test_manifest_that_is_not_json_stops_the_run(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    sections = [(tag, b"{" if tag == "manifest" else content) for tag, content in built.sections()]
    failed = case.failed(assemble(sections, len(built.body_ids), len(built.targets)))
    assert failed == set(v.CHECKS) - {
        v.HEADER,
        v.LAYOUT,
        v.HASHES,
        v.SECTIONS,
        v.GRAPH_RULES,
        v.TABLES,
    }


def test_neuron_table_that_is_not_arrow(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    sections = [
        (tag, b"not an Arrow stream" if tag == "neurons" else content)
        for tag, content in built.sections()
    ]
    failed = case.failed(assemble(sections, len(built.body_ids), len(built.targets)))
    assert failed == {v.TABLES, v.CARRIED, v.ADDED, v.UNIT_TABLE, v.SELECTORS}


# ------------------------------------------------------------ changed source files


def test_changed_source_file(tmp_path: Path) -> None:
    """A transmitter changes after the build: the hash differs, and so does what derives from it."""
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    data.transmitters[data.transmitters.index((31, "gaba"))] = (31, "acetylcholine")
    write_malecns(data, case.sources)
    expected = {v.SOURCES, v.ADDED, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}
    assert case.failed(built.to_bytes()) == expected


def test_missing_source_file(tmp_path: Path) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    case.files[2].path.unlink()
    assert case.failed(built.to_bytes()) == {v.SOURCES, *NEEDS_NEURONS, v.ROLE_ACCOUNTS}


def test_changed_neuron_list(tmp_path: Path) -> None:
    data = FlyData()
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    data.listed[1] = (100, False)
    write_flywire(data, case.sources)
    assert case.failed(built.to_bytes()) == {v.SOURCES, v.CARRIED}


def test_role_without_neurons_is_left_out(tmp_path: Path) -> None:
    data = MaleData()
    data.annotations = [row for row in data.annotations if row["superclass"] != "ascending_neuron"]
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    roles = built.manifest["roles"]
    assert isinstance(roles, list)
    assert [node(role)["role"] for role in roles] == ["descending", "motor", "sensory"]
    assert case.failed(built.to_bytes()) == set()
    roles.insert(0, {"role": "ascending", "neurons": 0, "units": 0, "neurons_without_unit": 0})
    assert case.failed(built.to_bytes()) == {v.ROLE_ACCOUNTS}


# ------------------------------------------------- text, columns and line endings

# A cell type with a letter outside ASCII, a quote and a backslash.
ODD_TYPE = 'MNé"1\\'


def odd_file(tmp_path: Path) -> tuple[Case, Built]:
    """A file whose manifest, identity, unit table and selectors all hold `ODD_TYPE`."""
    data = MaleData()
    for row in data.annotations:
        if row["type"] == "MN1":
            row["type"] = ODD_TYPE
    case = male_case(tmp_path, data)
    # Glutamate is inhibitory under `shiu`, so this entry changes the neuron's sign.
    policy = Policy(sign_name="mine", by_type=((ODD_TYPE, 1),))
    return case, build_malecns(data, policy, case.files)


def test_text_outside_ascii_is_written_as_itself(tmp_path: Path) -> None:
    case, built = odd_file(tmp_path)
    assert f"{ODD_TYPE}@M" in built.column("units", "name")
    stored = dict(built.sections())["manifest"]
    assert 'MNé\\"1\\\\'.encode() in stored
    assert case.failed(built.to_bytes()) == set()


def test_manifest_with_unicode_escapes(tmp_path: Path) -> None:
    case, built = odd_file(tmp_path)
    escaped = manifest_bytes(built.manifest, ascii_only=True)
    assert b"\\u00e9" in escaped
    sections = [
        (tag, escaped if tag == "manifest" else content) for tag, content in built.sections()
    ]
    data = assemble(sections, len(built.body_ids), len(built.targets))
    assert case.failed(data) == {v.MANIFEST}


def test_identity_hashed_over_unicode_escapes(tmp_path: Path) -> None:
    case, built = odd_file(tmp_path)
    built.manifest["identity"] = identity(built.manifest, ascii_only=True)
    assert case.failed(built.to_bytes()) == {v.IDENTITY}


def test_selector_with_unicode_escapes(tmp_path: Path) -> None:
    """The selector still picks the unit's neurons, but it is not the text the format gives."""
    case, built = odd_file(tmp_path)
    selectors = built.column("units", "selector")
    row = built.column("units", "name").index(f"{ODD_TYPE}@M")
    selector = selectors[row]
    assert isinstance(selector, str)
    selectors[row] = json.dumps(json.loads(selector), separators=(",", ":"))
    assert selectors[row] != selector
    assert case.failed(built.to_bytes()) == {v.UNIT_TABLE}


def test_unit_columns_follow_the_neuron_table(tmp_path: Path) -> None:
    """Without `exitNerve`, and with `fruDsx` as numbers, the unit table has neither column."""
    data = MaleData()
    data.columns = tuple(
        (name, "double" if name == "fruDsx" else kind)
        for name, kind in ANNOTATION_COLUMNS
        if name != "exitNerve"
    )
    for row in data.annotations:
        row["fruDsx"] = None if row["fruDsx"] is None else 1.0
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    names = [column.name for column in built.unit_table]
    assert "entryNerve" in names
    assert "exitNerve" not in names
    assert "fruDsx" not in names
    assert case.failed(built.to_bytes()) == set()

    built.unit_table.append(
        Col("exitNerve", "string", [None for _ in built.column("units", "name")])
    )
    assert case.failed(built.to_bytes()) == {v.UNIT_TABLE}


def test_table_without_end_of_stream_marker(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    sections = built.sections()
    assert dict(sections)["neurons"].endswith(b"\xff\xff\xff\xff\0\0\0\0")
    cut = [(tag, content[:-8] if tag == "neurons" else content) for tag, content in sections]
    assert case.failed(assemble(cut, len(built.body_ids), len(built.targets))) == {v.TABLES}


def test_neuron_list_with_carriage_returns_and_empty_lines(tmp_path: Path) -> None:
    data = FlyData()
    case = fly_case(tmp_path, data)
    path = case.files[0].path
    path.write_bytes(path.read_bytes().replace(b"\n", b"\r\n\r\n") + b"\n")
    assert case.failed(build_flywire(data, PUBLISHED, case.files).to_bytes()) == set()


def test_two_transmitter_rows_for_a_body_that_is_not_kept(tmp_path: Path) -> None:
    data = MaleData()
    data.transmitters += [(999, "gaba"), (50, "unclear")]
    case = male_case(tmp_path, data)
    assert case.failed(build_malecns(data, Policy(), case.files).to_bytes()) == set()


# --------------------------------------- sources the builder should have refused


def test_pair_listed_twice_between_dropped_neurons(tmp_path: Path) -> None:
    """The graph is unaffected, but the specification says the build fails."""
    data = MaleData()
    data.weights.append((50, 51, 3))
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files, strict=False)
    assert case.failed(built.to_bytes()) == {v.SOURCE_RULES}


def test_kept_pair_listed_twice(tmp_path: Path) -> None:
    data = MaleData()
    data.weights.append((10, 11, 5))
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files, strict=False)
    assert v.SOURCE_RULES in case.failed(built.to_bytes())


def test_by_type_entry_that_matches_no_neuron(tmp_path: Path) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    policy = Policy(sign_name="mine", by_type=(("NoSuchType", -1),))
    built = build_malecns(data, policy, case.files, strict=False)
    assert case.failed(built.to_bytes()) == {*NEEDS_NEURONS, v.ROLE_ACCOUNTS}


def test_unknown_transmitter_name(tmp_path: Path) -> None:
    data = MaleData()
    data.transmitters[data.transmitters.index((7, "gaba"))] = (7, "GABA")
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    assert case.failed(built.to_bytes()) == {*NEEDS_NEURONS, v.ROLE_ACCOUNTS}


def test_two_transmitter_rows_for_a_kept_neuron(tmp_path: Path) -> None:
    data = MaleData()
    data.transmitters.append((10, "acetylcholine"))
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    assert case.failed(built.to_bytes()) == {*NEEDS_NEURONS, v.ROLE_ACCOUNTS}


@pytest.mark.parametrize(
    "row", [(21, 31, 0), (51, 50, 0), (22, 31, -2)], ids=["kept", "dropped", "negative"]
)
def test_row_with_fewer_than_one_contact(tmp_path: Path, row: tuple[int, int, int]) -> None:
    """The row is removed by a rule either way, but the specification says the build fails."""
    data = MaleData()
    data.weights.append(row)
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files, strict=False)
    assert case.failed(built.to_bytes()) == {v.SOURCE_RULES}


def test_too_many_contacts_on_an_edge_that_a_zero_sign_removes(tmp_path: Path) -> None:
    """The edge passes rules 1 to 3, which is enough to fail the build."""
    data = MaleData()
    data.weights.append((40, 60, 40_000))
    case = male_case(tmp_path, data)
    policy = Policy(sign_name="cautious", signs=CAUTIOUS)
    built = build_malecns(data, policy, case.files, strict=False)
    assert built.column("neurons", "sign")[built.body_ids.index(40)] == 0
    assert case.failed(built.to_bytes()) == {v.SOURCE_RULES}


def test_missing_value_in_the_weights(tmp_path: Path) -> None:
    data = MaleData(missing={3})
    case = male_case(tmp_path, data)
    case.graph.write_bytes(build_malecns(data, Policy(), case.files).to_bytes())
    report = v.verify(case.graph, case.sources)
    needs_edges = {v.SOURCE_RULES, v.ROW_PTR, v.TARGETS, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}
    assert set(report.failed()) == needs_edges
    line = next(outcome.line() for outcome in report.outcomes if outcome.name == v.SOURCE_RULES)
    assert "column weight has 1 missing values" in line


def test_flywire_missing_value_in_the_connectivity(tmp_path: Path) -> None:
    data = FlyData(missing={2})
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    needs_edges = {v.SOURCE_RULES, v.ROW_PTR, v.TARGETS, v.COUNTS, v.EDGE_ACCOUNT, v.SIGN_GROUPS}
    assert case.failed(built.to_bytes()) == {*needs_edges, v.CARRIED, v.ADDED}


def test_flywire_row_with_no_contact(tmp_path: Path) -> None:
    data = FlyData()
    data.connectivity.append((3, 0, 0, 1))
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files, strict=False)
    # The neuron's sign comes from its rows before any rule, so it is excitatory.
    assert built.column("neurons", "sign")[built.body_ids.index(400)] == 1
    assert case.failed(built.to_bytes()) == {v.SOURCE_RULES}


def test_flywire_product_column_wrong(tmp_path: Path) -> None:
    data = FlyData(products={0: 99})
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    assert case.failed(built.to_bytes()) == {v.SOURCE_RULES}


def test_flywire_neuron_with_both_signs(tmp_path: Path) -> None:
    data = FlyData()
    data.connectivity.append((1, 4, 2, -1))
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files, strict=False)
    assert v.SOURCE_RULES in case.failed(built.to_bytes())


def test_flywire_pair_listed_twice(tmp_path: Path) -> None:
    data = FlyData()
    data.connectivity.append((1, 0, 4, 1))
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files, strict=False)
    assert v.SOURCE_RULES in case.failed(built.to_bytes())


def test_repeated_pairs_are_found_in_every_part(monkeypatch: pytest.MonkeyPatch) -> None:
    """The search for repeated pairs reads a large source in parts; shrink the parts."""
    monkeypatch.setattr(edges, "PART_ROWS", 3)
    wide = 1 << 40
    first = [1, 2, 3, 4, 5, 6, 7, 2, wide, -1, 7, wide, 9, 5]
    second = [1, 2, 3, 4, 5, 6, 7, 2, 8, 3, 7, 8, 9, 6]

    def batches() -> list[list[NDArray[np.int64]]]:
        return [
            [
                np.array(first[start : start + 4], dtype=np.int64),
                np.array(second[start : start + 4], dtype=np.int64),
            ]
            for start in range(0, len(first), 4)
        ]

    assert sorted(edges.repeated_pairs(batches)) == sorted(["2->2", "7->7", f"{wide}->8"])
    monkeypatch.setattr(edges, "PART_ROWS", 1000)
    assert sorted(edges.repeated_pairs(batches)) == sorted(["2->2", "7->7", f"{wide}->8"])


# ------------------------------------------------------------------ command line


def run_main(
    case: Case, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> tuple[int, list[str]]:
    monkeypatch.setattr(
        sys, "argv", ["verify-graph", str(case.graph), "--sources", str(case.sources)]
    )
    with pytest.raises(SystemExit) as stopped:
        main()
    code = stopped.value.code
    assert isinstance(code, int)
    return code, capsys.readouterr().out.splitlines()


def test_command_line(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    case, built, data = good_file(tmp_path)
    case.graph.write_bytes(data)
    code, lines = run_main(case, monkeypatch, capsys)
    assert code == 0
    assert lines[: len(v.CHECKS)] == [f"ok    {name}" for name in v.CHECKS]
    assert (
        lines[-2]
        == "note  the builder would name this file malecns-test.superclass-shiu-min1.graph"
    )
    assert lines[-1].startswith("PASS")

    case = Case(case.sources, case.files, tmp_path / "malecns-test.superclass-shiu-min1.graph")
    case.graph.write_bytes(data)
    code, lines = run_main(case, monkeypatch, capsys)
    assert code == 0
    assert len(lines) == len(v.CHECKS) + 1

    flip_count_sign(built)
    case.graph.write_bytes(built.to_bytes())
    code, lines = run_main(case, monkeypatch, capsys)
    assert code == 1
    failing = [line for line in lines if line.startswith("FAIL  ")]
    assert len(failing) == 1
    # The line names the edge by its body identifiers and gives both counts.
    assert failing[0].startswith(f"FAIL  {v.COUNTS}: 1 edges have another count: 10->10 stored -2")
    assert "expected 2" in failing[0]
    assert lines[-1].startswith("FAIL (1 of 22 checks)")
