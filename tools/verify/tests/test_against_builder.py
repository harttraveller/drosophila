"""The builder and the verifier, written separately from one specification, agree.

On the synthetic sources, under every policy the other tests use:

- a graph file built by the Rust builder passes every check of the verifier;
- a graph file written by the tests' own Python writer is accepted by the Rust loader;
- the two files hold byte-identical graph arrays and equal manifests.

This is the only place the two implementations meet, and neither reads the other.
"""

import json
from pathlib import Path

import pytest
from drosophila import rs
from drosophila_verify import verifier as v
from drosophila_verify.container import Container, read_container

from .fly_sources import FlyData, MaleData, SourceFile
from .fly_writer import Built, J, Policy, build_flywire, build_malecns
from .test_verify_graph import FLY_POLICIES, MALE_POLICIES, fly_case, male_case

ARRAYS = (
    "row_ptr",
    "targets",
    "counts",
    "mod_row_ptr",
    "mod_targets",
    "mod_counts",
    "body_ids",
)


def policy_json(policy: Policy) -> str:
    return json.dumps(policy.json(), ensure_ascii=False, separators=(",", ":"))


def path_of(files: list[SourceFile], role: str) -> Path:
    return next(file.path for file in files if file.role == role)


def dataset_of(built: Built) -> str:
    dataset = built.manifest["dataset"]
    assert isinstance(dataset, str)
    return dataset


def container(data: bytes) -> Container:
    box = read_container(data)
    assert isinstance(box, Container), box
    return box


def manifest_without_builder(text: str) -> dict[str, J]:
    """A manifest as a JSON value, without the one field that names its writer."""
    manifest: dict[str, J] = json.loads(text)
    del manifest["builder"]
    return manifest


def assert_same_graph(from_rust: Path, from_python: Built) -> None:
    rust = container(from_rust.read_bytes())
    python = dict(from_python.sections())
    for tag in ARRAYS:
        assert rust.section(tag) == python[tag], tag
    stored = rust.section("manifest")
    assert stored is not None
    assert manifest_without_builder(stored.decode("utf-8")) == manifest_without_builder(
        python["manifest"].decode("utf-8")
    )


@pytest.mark.parametrize("policy", MALE_POLICIES, ids=lambda policy: policy.sign_name)
def test_malecns_builder_and_verifier_agree(tmp_path: Path, policy: Policy) -> None:
    data = MaleData()
    case = male_case(tmp_path, data)
    written = build_malecns(data, policy, case.files)

    built = tmp_path / "built.graph"
    rs.build_malecns(
        dataset_of(written),
        path_of(case.files, "weights"),
        path_of(case.files, "annotations"),
        path_of(case.files, "transmitters"),
        built,
        policy_json(policy),
    )
    report = v.verify(built, case.sources)
    assert report.failed() == [], report.lines()
    assert_same_graph(built, written)

    case.graph.write_bytes(written.to_bytes())
    loaded = rs.GraphFile.open(case.graph)
    assert loaded.body_ids() == written.body_ids
    assert loaded.edge_count == len(written.targets)
    assert loaded.unit_text("name") == written.column("units", "name")
    assert loaded.neuron_text("side") == written.column("neurons", "side")
    assert loaded.neuron_text("transmitter") == written.column("neurons", "transmitter")
    assert loaded.neuron_text("effect") == written.column("neurons", "effect")
    assert loaded.modulatory_edge_count == len(written.mod_targets)


@pytest.mark.parametrize("policy", FLY_POLICIES, ids=lambda policy: f"min{policy.min_contacts}")
def test_flywire_builder_and_verifier_agree(tmp_path: Path, policy: Policy) -> None:
    data = FlyData()
    case = fly_case(tmp_path, data)
    written = build_flywire(data, policy, case.files)

    built = tmp_path / "built.graph"
    rs.build_flywire(
        dataset_of(written),
        path_of(case.files, "neurons"),
        path_of(case.files, "connectivity"),
        built,
        policy_json(policy),
    )
    report = v.verify(built, case.sources)
    assert report.failed() == [], report.lines()
    assert_same_graph(built, written)

    case.graph.write_bytes(written.to_bytes())
    loaded = rs.GraphFile.open(case.graph)
    assert loaded.body_ids() == written.body_ids
    assert loaded.edge_count == len(written.targets)
    assert loaded.unit_count == 0
    assert loaded.modulatory_edge_count == 0


def test_a_cell_type_outside_ascii_survives_both_implementations(tmp_path: Path) -> None:
    """Quotes, a backslash and an accent in a type name: the selector and identity
    are JSON, so both sides must escape, and not escape, the same characters."""
    name = 'MNé"1\\'
    data = MaleData()
    for row in data.annotations:
        if row["type"] == "DNa02":
            row["type"] = name
    policy = Policy(sign_name="odd", by_type=((name, "modulatory"),))
    case = male_case(tmp_path, data)
    written = build_malecns(data, policy, case.files)

    built = tmp_path / "built.graph"
    rs.build_malecns(
        dataset_of(written),
        path_of(case.files, "weights"),
        path_of(case.files, "annotations"),
        path_of(case.files, "transmitters"),
        built,
        policy_json(policy),
    )
    report = v.verify(built, case.sources)
    assert report.failed() == [], report.lines()
    assert_same_graph(built, written)
    loaded = rs.GraphFile.open(built)
    assert f"{name}@L" in loaded.unit_text("name")
    rows = loaded.select({"type": [name]}, count=2)
    assert loaded.select({"effect": ["modulatory"]}) == rows
    assert loaded.modulatory_edge_count == len(written.mod_targets) > 0
