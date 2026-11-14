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
        signs=(1, -1, "modulatory", 1, 0, 1, "modulatory", -1),
        by_type=(("LB3c", 0), ("KC", 1), ("X1", "modulatory")),
    ),
    Policy(min_contacts=3, self_connections=False),
    Policy(sign_name="cautious", signs=CAUTIOUS),
    # Every one of the first three edge rules removes a modulatory edge.
    Policy(min_contacts=2, self_connections=False, sign_name="cautious", signs=CAUTIOUS),
    # Dopamine, `unclear` and `absent` neurons each end up with two effects.
    Policy(
        sign_name="mixed",
        signs=CAUTIOUS,
        by_type=(("KC", 1), ("LB3c", "modulatory"), ("DNa02", 0), ("AN1", "modulatory")),
    ),
]
# The built-in policy that has modulatory neurons, with every edge kept.
MODULATORY = MALE_POLICIES[4]
MIXED = MALE_POLICIES[6]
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
    v.MOD_ROW_PTR,
    v.MOD_TARGETS,
    v.MOD_COUNTS,
    v.NEURON_ACCOUNT,
    v.EDGE_ACCOUNT,
    v.SIGN_GROUPS,
}
# Every check that compares a stored edge set with the one the sources give.
FAST = {v.ROW_PTR, v.TARGETS, v.COUNTS}
SLOW = {v.MOD_ROW_PTR, v.MOD_TARGETS, v.MOD_COUNTS}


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
    assert built.body_ids == [10, 11, 20, 21, 22, 30, 31, 40, 41, 60, 70]
    assert len(built.targets) == 18
    assert built.mod_row_ptr == [0] * 12
    assert built.mod_targets == []
    assert any(count > 0 for count in built.counts)
    assert any(count < 0 for count in built.counts)
    assert built.column("units", "name") == ["AN1@U", "DNa02@L", "DNa02@R", "MN1@M", "LB3c@L"]
    assert built.column("units", "count") == [1, 1, 1, 1, 2]
    assert built.column("units", "entryNerve")[4] == "LabN|PhN"
    sides = ["R", "L", "L", "L", "U", "M", "U", "R", "L", "L", "R"]
    assert built.column("neurons", "side") == sides
    assert built.column("neurons", "transmitter")[2:4] == ["unclear", "absent"]
    removed = node(built.manifest, "edges", "removed", 0)
    assert removed == {"rule": "endpoint_not_kept", "edges": 5, "contacts": 17}


def test_the_synthetic_graph_has_modulatory_edges(tmp_path: Path) -> None:
    """Under `cautious` the file has what the mutations of the modulatory edges rely on."""
    data = MaleData()
    built = build_malecns(data, MODULATORY, male_case(tmp_path, data).files)
    effects = built.column("neurons", "effect")
    assert effects[:2] == ["excitatory", "excitatory"]
    assert effects[2:7] == ["none", "none", "inhibitory", "inhibitory", "inhibitory"]
    assert effects[7:] == ["modulatory", "none", "modulatory", "modulatory"]
    assert built.column("neurons", "sign") == [1, 1, 0, 0, -1, -1, -1, 0, 0, 0, 0]
    # Neurons 40, 60 and 70, in rows 7, 9 and 10, have all the modulatory edges.
    assert built.mod_row_ptr == [0, 0, 0, 0, 0, 0, 0, 0, 2, 2, 3, 6]
    assert built.mod_targets == [8, 10, 2, 0, 5, 10]
    assert built.mod_counts == [1, 6, 2, 4, 1, 2]
    account = node(built.manifest, "edges")
    assert account["modulatory"] == {"edges": 6, "contacts": 16}
    assert account["removed"] == [
        {"rule": "endpoint_not_kept", "edges": 5, "contacts": 17},
        {"rule": "self_connection", "edges": 0, "contacts": 0},
        {"rule": "below_min_contacts", "edges": 0, "contacts": 0},
        {"rule": "zero_sign", "edges": 4, "contacts": 12},
    ]
    assert list(account) == [
        "source",
        "removed",
        "kept",
        "excitatory",
        "inhibitory",
        "max_contacts",
        "modulatory",
    ]


def test_the_first_three_rules_remove_modulatory_edges(tmp_path: Path) -> None:
    """Of the seven edges leaving modulatory neurons, three are left."""
    data = MaleData()
    built = build_malecns(data, MALE_POLICIES[5], male_case(tmp_path, data).files)
    # 40->70 and 60->20 and 70->10 pass; 70->50, 70->70, 70->30 and 40->41 do not.
    assert built.mod_targets == [10, 2, 0]
    assert built.mod_counts == [6, 2, 4]
    groups = built.manifest["sign_groups"]
    assert isinstance(groups, list)
    slow = [group for group in map(node, groups) if group["effect"] == "modulatory"]
    assert [(group["label"], group["edges"], group["contacts"]) for group in slow] == [
        ("dopamine", 2, 10),
        ("octopamine", 1, 2),
    ]


def test_one_transmitter_with_two_effects(tmp_path: Path) -> None:
    """Sign groups are in the order of the transmitters, then of the effects."""
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, MIXED, case.files)
    groups = built.manifest["sign_groups"]
    assert isinstance(groups, list)
    listed = [(group["label"], group["effect"], group["sign"]) for group in map(node, groups)]
    assert listed == [
        ("acetylcholine", "none", 0),
        ("gaba", "modulatory", 0),
        ("glutamate", "inhibitory", -1),
        ("histamine", "inhibitory", -1),
        ("dopamine", "modulatory", 0),
        ("dopamine", "excitatory", 1),
        ("octopamine", "modulatory", 0),
        ("unclear", "modulatory", 0),
        ("absent", "none", 0),
        ("absent", "modulatory", 0),
    ]
    assert list(node(groups[0])) == ["label", "sign", "effect", "neurons", "edges", "contacts"]
    assert case.failed(built.to_bytes()) == set()

    groups[4], groups[5] = groups[5], groups[4]
    assert case.failed(built.to_bytes()) == {v.SIGN_GROUPS}


def test_an_edge_between_dropped_neurons_may_exceed_the_count_range(tmp_path: Path) -> None:
    data = MaleData()
    data.weights.append((51, 50, 40_000))
    case = male_case(tmp_path, data)
    assert case.failed(build_malecns(data, Policy(), case.files).to_bytes()) == set()


# ------------------------------------------------- mutations inside the sections


def flip_count_sign(built: Built) -> None:
    built.counts[0] = -built.counts[0]


def contacts_moved_between_edges(built: Built) -> None:
    """Both edges keep their sign, and the total is the one the manifest records."""
    assert built.counts[:2] == [2, 5]
    built.counts[:2] = [3, 4]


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


def source_field_order(built: Built) -> None:
    source = node(built.manifest, "sources", 0)
    source["role"] = source.pop("role")


def manifest_other_format_version(built: Built) -> None:
    built.manifest["format_version"] = 1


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
    # A fast edge must have the sign of its neuron, which a loader checks.
    (flip_count_sign, {v.EFFECT_RULES, v.COUNTS}),
    (contacts_moved_between_edges, {v.COUNTS}),
    # The header's E no longer equals the manifest's kept edges, which a loader checks.
    (drop_edge, {v.MANIFEST, v.ROW_PTR, v.TARGETS, v.COUNTS}),
    (zero_count, {v.GRAPH_RULES, v.EFFECT_RULES, v.MANIFEST, v.COUNTS}),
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
    (source_field_order, {v.MANIFEST}),
    (manifest_other_format_version, {v.MANIFEST}),
    (recorded_min_contacts, {*FAST, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (recorded_self_connections, {*FAST, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    # Other neurons are kept, so `mod_row_ptr` has another length; it has no edges either way.
    (
        recorded_neuron_rule,
        {v.KEPT, v.CARRIED, v.ADDED, *FAST, v.MOD_ROW_PTR}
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
    # The neuron's effect and its edges no longer agree with its sign.
    (change("neurons", "sign", 7, -1), {v.EFFECT_RULES, v.ADDED}),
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


def fly_effect_in_table(built: Built) -> None:
    effects = built.column("neurons", "effect")
    assert effects[3] == "none"
    effects[3] = "modulatory"
    effects[0] = "inhibitory"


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
    (flip_count_sign, {v.EFFECT_RULES, v.COUNTS}),
    (drop_edge, {v.MANIFEST, v.ROW_PTR, v.TARGETS, v.COUNTS}),
    (fly_sign_in_table, {v.EFFECT_RULES, v.ADDED}),
    (fly_no_outputs_given_a_sign, {v.EFFECT_RULES, v.ADDED}),
    (fly_effect_in_table, {v.EFFECT_RULES, v.ADDED}),
    (fly_completed, {v.CARRIED}),
    (body_id, {v.KEPT, v.CARRIED}),
    (fly_roles, {v.ROLE_ACCOUNTS}),
    (fly_endpoint_rule_listed, {v.EDGE_ACCOUNT}),
    (fly_group_neurons, {v.SIGN_GROUPS}),
    (sign_group_tally, {v.SIGN_GROUPS}),
    (excitatory_tally, {v.EDGE_ACCOUNT}),
    (wrong_identity, {v.IDENTITY}),
    (source_hash_in_manifest, {v.SOURCES}),
    (recorded_min_contacts, {*FAST, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (recorded_self_connections, {*FAST, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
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


# ------------------------------------------- mutations of what version 2 added


def mod_count_changed(built: Built) -> None:
    built.mod_counts[0] += 1


def mod_contacts_moved_between_edges(built: Built) -> None:
    """The total is the one the manifest records, the counts are not those of the sources."""
    built.mod_counts[0] += 1
    built.mod_counts[1] -= 1


def mod_count_zero(built: Built) -> None:
    built.mod_counts[2] = 0


def mod_count_above_the_limit(built: Built) -> None:
    built.mod_counts[2] = 40_000


def mod_edge_dropped(built: Built) -> None:
    del built.mod_targets[0]
    del built.mod_counts[0]
    built.mod_row_ptr[8:] = [end - 1 for end in built.mod_row_ptr[8:]]


def mod_edges_swapped_in_a_row(built: Built) -> None:
    built.mod_targets[0], built.mod_targets[1] = built.mod_targets[1], built.mod_targets[0]
    built.mod_counts[0], built.mod_counts[1] = built.mod_counts[1], built.mod_counts[0]


def mod_edge_retargeted(built: Built) -> None:
    """60->20 becomes 60->21."""
    assert built.mod_targets[2] == 2
    built.mod_targets[2] = 3


def mod_target_outside_the_graph(built: Built) -> None:
    built.mod_targets[5] = 11


def mod_edge_moved_to_a_neuron_without_effect(built: Built) -> None:
    """40->70 becomes 41->70. Neuron 41 has the effect `none`; the arrays keep their order."""
    assert built.column("neurons", "effect")[8] == "none"
    assert built.mod_row_ptr[8] == 2
    built.mod_row_ptr[8] = 1


def mod_edge_moved_to_a_fast_neuron(built: Built) -> None:
    """40->41 and 40->70 become 31->41 and 31->70. Neuron 31 inhibits."""
    assert built.column("neurons", "effect")[6] == "inhibitory"
    built.mod_row_ptr[7] = 2


def mod_edge_moved_within_modulatory_neurons(built: Built) -> None:
    """60->20 becomes 70->20: both neurons are modulatory, so a loader accepts the file."""
    assert built.mod_row_ptr[10] == 3
    built.mod_row_ptr[10] = 2
    built.mod_targets[2:] = sorted(built.mod_targets[2:])
    assert built.mod_targets == [8, 10, 0, 2, 5, 10]
    built.mod_counts[2:4] = [built.mod_counts[3], built.mod_counts[2]]


def mod_edge_stored_as_a_fast_edge(built: Built) -> None:
    """60->20, the only edge of neuron 60, is moved to the fast edges with a positive count."""
    assert built.row_ptr[9] == built.row_ptr[10]
    built.targets.insert(built.row_ptr[9], 2)
    built.counts.insert(built.row_ptr[9], 2)
    built.row_ptr[10:] = [end + 1 for end in built.row_ptr[10:]]
    del built.mod_targets[2]
    del built.mod_counts[2]
    built.mod_row_ptr[10:] = [end - 1 for end in built.mod_row_ptr[10:]]


def modulatory_tally(built: Built) -> None:
    bump(node(built.manifest, "edges", "modulatory"), "edges")


def modulatory_tally_moved_to_a_rule(built: Built) -> None:
    """The account still balances."""
    bump(node(built.manifest, "edges", "modulatory"), "contacts", -1)
    bump(node(built.manifest, "edges", "removed", 3), "contacts")


def modulatory_tally_left_out(built: Built) -> None:
    del node(built.manifest, "edges")["modulatory"]


def edge_account_field_order(built: Built) -> None:
    account = node(built.manifest, "edges")
    account["max_contacts"] = account.pop("max_contacts")


def sign_group_effect(built: Built) -> None:
    group = node(built.manifest, "sign_groups", 4)
    assert group["effect"] == "modulatory"
    group["effect"] = "none"


def sign_group_without_effect(built: Built) -> None:
    del node(built.manifest, "sign_groups", 4)["effect"]


def sign_group_field_order(built: Built) -> None:
    group = node(built.manifest, "sign_groups", 4)
    group["effect"] = group.pop("effect")


def recorded_cautious_of_version_1(built: Built) -> None:
    """Named `cautious`, but with dopamine as version 1 had it: no effect claimed."""
    node(built.manifest, "policy", "sign", "transmitter")["dopamine"] = 0
    built.seal()


def recorded_modulatory_transmitter(built: Built) -> None:
    """The file was built with glutamate inhibitory, but says it is modulatory."""
    transmitter = node(built.manifest, "policy", "sign", "transmitter")
    transmitter["name"] = "mine"
    transmitter["glutamate"] = "modulatory"
    built.seal()


def policy_field_order(built: Built) -> None:
    policy = node(built.manifest, "policy")
    policy["neurons"] = policy.pop("neurons")
    built.seal()


def effect_column_before_sign(built: Built) -> None:
    table = built.neuron_table
    table[-1], table[-2] = table[-2], table[-1]


def effect_column_left_out(built: Built) -> None:
    del built.neuron_table[-1]


def effect_column_with_wide_offsets(built: Built) -> None:
    column = built.neuron_table[-1]
    built.neuron_table[-1] = Col(column.name, "large_string", column.values)


# Rows of the neuron table under `cautious`: 0 excites, 2 has no effect, 7 is modulatory.
MODULATORY_MUTATIONS: list[tuple[Callable[[Built], None], set[str]]] = [
    # The manifest's modulatory contacts no longer equal those stored, which a loader checks.
    (mod_count_changed, {v.MANIFEST, v.MOD_COUNTS}),
    (mod_contacts_moved_between_edges, {v.MOD_COUNTS}),
    (mod_count_zero, {v.GRAPH_RULES, v.MANIFEST, v.MOD_COUNTS}),
    (mod_count_above_the_limit, {v.GRAPH_RULES, v.MANIFEST, v.MOD_COUNTS}),
    (mod_edge_dropped, {v.MANIFEST, *SLOW}),
    (mod_edges_swapped_in_a_row, {v.GRAPH_RULES, v.MOD_TARGETS, v.MOD_COUNTS}),
    (mod_edge_retargeted, {v.MOD_TARGETS}),
    (mod_target_outside_the_graph, {v.GRAPH_RULES, v.MOD_TARGETS, v.MOD_COUNTS}),
    # `mod_targets` and `mod_counts` are byte for byte what the sources give.
    (mod_edge_moved_to_a_neuron_without_effect, {v.EFFECT_RULES, v.MOD_ROW_PTR}),
    (mod_edge_moved_to_a_fast_neuron, {v.EFFECT_RULES, v.MOD_ROW_PTR}),
    # Only the comparison with the sources finds this one.
    (mod_edge_moved_within_modulatory_neurons, SLOW),
    (mod_edge_stored_as_a_fast_edge, {v.EFFECT_RULES, v.MANIFEST, *FAST, *SLOW}),
    # The fast edges are untouched by all of the above, and stay so under these.
    (flip_count_sign, {v.EFFECT_RULES, v.COUNTS}),
    (modulatory_tally, {v.MANIFEST, v.EDGE_ACCOUNT}),
    (modulatory_tally_moved_to_a_rule, {v.MANIFEST, v.EDGE_ACCOUNT}),
    (modulatory_tally_left_out, {v.MANIFEST, v.EDGE_ACCOUNT}),
    (edge_account_field_order, {v.EDGE_ACCOUNT}),
    (kept_edges_tally, {v.MANIFEST, v.EDGE_ACCOUNT}),
    (sign_group_effect, {v.SIGN_GROUPS}),
    (sign_group_without_effect, {v.SIGN_GROUPS}),
    (sign_group_field_order, {v.SIGN_GROUPS}),
    (recorded_cautious_of_version_1, {v.MANIFEST, v.ADDED, *SLOW, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (
        recorded_modulatory_transmitter,
        {v.ADDED, *FAST, *SLOW, v.EDGE_ACCOUNT, v.SIGN_GROUPS},
    ),
    (recorded_min_contacts, {*FAST, *SLOW, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (recorded_self_connections, {*FAST, *SLOW, v.EDGE_ACCOUNT, v.SIGN_GROUPS}),
    (policy_field_order, {v.MANIFEST}),
    # An effect that disagrees with the neuron's sign.
    (change("neurons", "effect", 0, "inhibitory"), {v.EFFECT_RULES, v.ADDED}),
    (change("neurons", "effect", 0, "modulatory"), {v.EFFECT_RULES, v.ADDED}),
    (change("neurons", "effect", 7, "excitatory"), {v.EFFECT_RULES, v.ADDED}),
    (change("neurons", "sign", 7, 1), {v.EFFECT_RULES, v.ADDED}),
    # An effect that agrees with the sign, but not with the edges the neuron has.
    (change("neurons", "effect", 7, "none"), {v.EFFECT_RULES, v.ADDED}),
    # An effect that agrees with the sign and the edges, but is not what the policy gives.
    (change("neurons", "effect", 2, "modulatory"), {v.ADDED}),
    # Something that is not an effect.
    (change("neurons", "effect", 0, "fast"), {v.EFFECT_RULES, v.ADDED}),
    (change("neurons", "effect", 2, "None"), {v.EFFECT_RULES, v.ADDED}),
    (change("neurons", "effect", 2, None), {v.TABLES, v.EFFECT_RULES, v.ADDED}),
    # The order of the columns is checked with the source columns.
    (effect_column_before_sign, {v.CARRIED}),
    (effect_column_left_out, {v.TABLES, v.EFFECT_RULES, v.CARRIED, v.ADDED}),
    (effect_column_with_wide_offsets, {v.TABLES, v.ADDED}),
]


@pytest.mark.parametrize(
    ("mutate", "expected"), MODULATORY_MUTATIONS, ids=[m[0].__name__ for m in MODULATORY_MUTATIONS]
)
def test_modulatory_mutation_fails_the_expected_checks(
    tmp_path: Path, mutate: Callable[[Built], None], expected: set[str]
) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, MODULATORY, case.files)
    mutate(built)
    assert case.failed(built.to_bytes()) == expected


def test_flywire_file_with_a_modulatory_edge(tmp_path: Path) -> None:
    """Neuron 400 has no outputs. An edge of its own cannot be modulatory: it is not."""
    data = FlyData()
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    row = built.body_ids.index(400)
    assert built.mod_row_ptr == [0] * 6
    built.mod_row_ptr[row + 1 :] = [1] * (5 - row)
    built.mod_targets.append(0)
    built.mod_counts.append(3)
    assert case.failed(built.to_bytes()) == {v.EFFECT_RULES, v.MANIFEST, *SLOW}


@pytest.mark.parametrize("value", ["slow", 2, True, 1.0, None], ids=repr)
def test_policy_with_something_that_is_not_an_effect(
    tmp_path: Path, value: bool | float | str | None
) -> None:
    """The manifest cannot be read, so nothing can be derived from the sources."""
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, MODULATORY, case.files)
    node(built.manifest, "policy", "sign", "transmitter")["serotonin"] = value
    built.seal()
    readable = {
        v.HEADER,
        v.LAYOUT,
        v.HASHES,
        v.SECTIONS,
        v.GRAPH_RULES,
        v.TABLES,
        v.EFFECT_RULES,
    }
    assert case.failed(built.to_bytes()) == set(v.CHECKS) - readable


def test_by_type_is_stored_sorted(tmp_path: Path) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, MIXED, case.files)
    transmitter = node(built.manifest, "policy", "sign", "transmitter")
    by_type = node(transmitter, "by_type")
    assert list(by_type) == ["AN1", "DNa02", "KC", "LB3c"]
    transmitter["by_type"] = {name: by_type[name] for name in ["KC", "AN1", "DNa02", "LB3c"]}
    built.seal()
    assert case.failed(built.to_bytes()) == {v.MANIFEST}


def test_annotations_with_a_column_the_build_adds(tmp_path: Path) -> None:
    """The specification says the build fails; nothing can be derived."""
    data = MaleData()
    data.columns = (*ANNOTATION_COLUMNS, ("effect", "string"))
    for row in data.annotations:
        row["effect"] = None
    case = male_case(tmp_path, data)
    built = build_malecns(data, Policy(), case.files)
    assert case.failed(built.to_bytes()) >= {*NEEDS_NEURONS, v.ROLE_ACCOUNTS}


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
    assert case.failed(damaged) == {v.HASHES, v.EFFECT_RULES, v.COUNTS}


def test_non_zero_padding(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    # Between the header hash, which ends at 736, and the first section at 768.
    assert data[736:768] == b"\0" * 32
    assert case.failed(set_byte(data, 750, 1)) == {v.LAYOUT}
    # Between two sections.
    offset, length = struct.unpack_from("<QQ", data, 64 + 16)
    assert (offset + length) % 64 != 0
    assert case.failed(set_byte(data, offset + length, 0xFF)) == {v.LAYOUT}


def test_reserved_header_bytes(tmp_path: Path) -> None:
    case, _, data = good_file(tmp_path)
    assert case.failed(rehash_header(set_byte(data, 63, 1))) == {v.HEADER}
    assert case.failed(rehash_header(set_byte(data, 48, 1))) == {v.HEADER}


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
    case.graph.write_bytes(data[:8] + struct.pack("<I", 3) + data[12:])
    report = v.verify(case.graph, case.sources)
    assert "unsupported format version 3" in report.outcomes[0].line()


def test_version_1_file_is_unsupported_not_corrupt(tmp_path: Path) -> None:
    """A whole version 1 file: seven sections, zeros where `M` is, hashes that match."""
    case, built, _ = good_file(tmp_path)
    old = [(tag, content) for tag, content in built.sections() if not tag.startswith("mod_")]
    assert len(old) == 7
    data = assemble(old, len(built.body_ids), len(built.targets), 0, version=1)
    assert case.failed(data) == set(v.CHECKS)
    report = v.verify(case.graph, case.sources)
    assert report.outcomes[0].name == v.HEADER
    assert "unsupported format version 1" in report.outcomes[0].line()
    others = [outcome.line() for outcome in report.outcomes[1:]]
    assert all("not run: an earlier check stopped the run" in line for line in others)


def test_version_2_file_without_the_modulatory_sections(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    old = [(tag, content) for tag, content in built.sections() if not tag.startswith("mod_")]
    kept = {v.HEADER, v.LAYOUT, v.HASHES}
    assert case.failed(built.pack(old)) == set(v.CHECKS) - kept


def test_modulatory_edge_count_in_the_header(tmp_path: Path) -> None:
    """`M` says one edge more than the modulatory sections hold."""
    data = MaleData()
    case = male_case(tmp_path, data)
    built = build_malecns(data, MODULATORY, case.files)
    good = built.to_bytes()
    assert struct.unpack_from("<Q", good, 40) == (6,)
    changed = good[:40] + struct.pack("<Q", 7) + good[48:]
    assert case.failed(changed) == {v.HEADER, v.SECTIONS, v.GRAPH_RULES, v.MANIFEST}
    assert case.failed(rehash_header(changed)) == {v.SECTIONS, v.GRAPH_RULES, v.MANIFEST}


def test_section_offset_not_canonical(tmp_path: Path) -> None:
    """Every section moved 64 bytes further: still aligned, hashes right, layout wrong."""
    case, built, _ = good_file(tmp_path)
    sections = built.sections()
    data = built.pack(sections)
    end = 64 + 64 * len(sections) + 32
    moved = bytearray(data[:end] + b"\0" * 64 + data[end:])
    for index in range(len(sections)):
        (offset,) = struct.unpack_from("<Q", moved, 64 + 64 * index + 16)
        struct.pack_into("<Q", moved, 64 + 64 * index + 16, offset + 64)
    struct.pack_into("<Q", moved, 32, len(moved))
    assert case.failed(rehash_header(bytes(moved))) == {v.LAYOUT}


def test_section_set(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    sections = built.sections()
    assert [tag for tag, _ in sections] == [
        "row_ptr",
        "targets",
        "counts",
        "mod_row_ptr",
        "mod_targets",
        "mod_counts",
        "body_ids",
        "neurons",
        "units",
        "manifest",
    ]

    swapped = [sections[1], sections[0], *sections[2:]]
    assert case.failed(built.pack(swapped)) == {v.SECTIONS}

    # The modulatory sections after `body_ids` instead of after `counts`.
    late = [*sections[:3], sections[6], *sections[3:6], *sections[7:]]
    assert case.failed(built.pack(late)) == {v.SECTIONS}

    renamed = [("unitz" if tag == "units" else tag, content) for tag, content in sections]
    failed = case.failed(built.pack(renamed))
    assert v.SECTIONS in failed
    assert not {v.HEADER, v.LAYOUT, v.HASHES} & failed

    bad_tag = [("row ptr" if tag == "row_ptr" else tag, content) for tag, content in sections]
    assert {v.LAYOUT, v.SECTIONS} <= case.failed(built.pack(bad_tag))

    extra = [*sections, ("extra", b"more")]
    assert case.failed(built.pack(extra)) == {v.SECTIONS}

    short = [(tag, content[:-2] if tag == "counts" else content) for tag, content in sections]
    assert v.SECTIONS in case.failed(built.pack(short))

    long = [
        (tag, content + b"\1\0" if tag == "mod_counts" else content) for tag, content in sections
    ]
    assert v.SECTIONS in case.failed(built.pack(long))


def test_manifest_not_indented(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    compact = json.dumps(built.manifest, separators=(",", ":")).encode("utf-8")
    sections = [
        (tag, compact if tag == "manifest" else content) for tag, content in built.sections()
    ]
    data = built.pack(sections)
    assert case.failed(data) == {v.MANIFEST}


def test_manifest_that_is_not_json_stops_the_run(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    sections = [(tag, b"{" if tag == "manifest" else content) for tag, content in built.sections()]
    failed = case.failed(built.pack(sections))
    assert failed == set(v.CHECKS) - {
        v.HEADER,
        v.LAYOUT,
        v.HASHES,
        v.SECTIONS,
        v.GRAPH_RULES,
        v.TABLES,
        v.EFFECT_RULES,
    }


def test_neuron_table_that_is_not_arrow(tmp_path: Path) -> None:
    case, built, _ = good_file(tmp_path)
    sections = [
        (tag, b"not an Arrow stream" if tag == "neurons" else content)
        for tag, content in built.sections()
    ]
    failed = case.failed(built.pack(sections))
    assert failed == {v.TABLES, v.EFFECT_RULES, v.CARRIED, v.ADDED, v.UNIT_TABLE, v.SELECTORS}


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
    data = built.pack(sections)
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
    assert case.failed(built.pack(cut)) == {v.TABLES}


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
    data.weights.append((20, 40, 40_000))
    case = male_case(tmp_path, data)
    built = build_malecns(data, MODULATORY, case.files, strict=False)
    assert built.column("neurons", "effect")[built.body_ids.index(20)] == "none"
    assert case.failed(built.to_bytes()) == {v.SOURCE_RULES}


def test_too_many_contacts_on_a_modulatory_edge(tmp_path: Path) -> None:
    """A modulatory count is unsigned, but it is held to the limit of a fast one."""
    data = MaleData()
    data.weights.append((40, 60, 40_000))
    case = male_case(tmp_path, data)
    built = build_malecns(data, MODULATORY, case.files, strict=False)
    assert built.column("neurons", "effect")[built.body_ids.index(40)] == "modulatory"
    assert 40_000 in built.mod_counts
    assert case.failed(built.to_bytes()) == {v.GRAPH_RULES, v.SOURCE_RULES}


def test_modulatory_pair_listed_twice(tmp_path: Path) -> None:
    data = MaleData()
    data.weights.append((60, 20, 5))
    case = male_case(tmp_path, data)
    built = build_malecns(data, MODULATORY, case.files, strict=False)
    assert v.SOURCE_RULES in case.failed(built.to_bytes())


def test_missing_value_in_the_weights(tmp_path: Path) -> None:
    data = MaleData(missing={3})
    case = male_case(tmp_path, data)
    case.graph.write_bytes(build_malecns(data, Policy(), case.files).to_bytes())
    report = v.verify(case.graph, case.sources)
    needs_edges = {v.SOURCE_RULES, *FAST, *SLOW, v.EDGE_ACCOUNT, v.SIGN_GROUPS}
    assert set(report.failed()) == needs_edges
    line = next(outcome.line() for outcome in report.outcomes if outcome.name == v.SOURCE_RULES)
    assert "column weight has 1 missing values" in line


def test_flywire_missing_value_in_the_connectivity(tmp_path: Path) -> None:
    data = FlyData(missing={2})
    case = fly_case(tmp_path, data)
    built = build_flywire(data, PUBLISHED, case.files)
    needs_edges = {v.SOURCE_RULES, *FAST, *SLOW, v.EDGE_ACCOUNT, v.SIGN_GROUPS}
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

    contacts_moved_between_edges(built)
    case.graph.write_bytes(built.to_bytes())
    code, lines = run_main(case, monkeypatch, capsys)
    assert code == 1
    failing = [line for line in lines if line.startswith("FAIL  ")]
    assert len(failing) == 1
    # The line names the edge by its body identifiers and gives both counts.
    assert failing[0].startswith(f"FAIL  {v.COUNTS}: 2 edges have another count: 10->10 stored 3")
    assert "expected 2" in failing[0]
    assert lines[-1].startswith("FAIL (1 of 26 checks)")
