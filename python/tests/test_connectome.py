"""Graph files: the bindings, the `connectome` module and, where the source datasets
have been downloaded, builds from the real data checked against known figures.

Tests that need the real data are skipped with a reason when it is absent, so the
suite passes on a fresh checkout. Run `drosophila data download --flywire` to enable
all of them.
"""

import hashlib
from collections.abc import Iterable, Mapping
from dataclasses import dataclass
from pathlib import Path
from typing import ClassVar

import pytest
from drosophila import connectome, data, rs
from drosophila.cli import drosophila as commands
from drosophila.literal import ConnectomeName, Side
from drosophila.prototype import core, registration
from drosophila.prototype.core import Population

# Neurons, edges and synaptic contacts of each default graph. MaleCNS: reference
# review section 3.4. FlyWire: counted from the published tables with numpy.
TOTALS: dict[ConnectomeName, tuple[int, int, int]] = {
    "malecns-v1.0": (166_700, 25_582_938, 124_177_617),
    "flywire-v783": (138_639, 15_091_983, 54_492_922),
    "flywire-v630": (127_400, 14_687_178, 52_793_639),
}
NAMES: tuple[ConnectomeName, ...] = ("malecns-v1.0", "flywire-v783", "flywire-v630")

type Row = dict[str, str | int | None]


# --------------------------------------------------------------------------
# Without any data
# --------------------------------------------------------------------------


def test_policies_are_json_with_a_label() -> None:
    assert rs.sign_policies() == ["shiu", "cautious"]
    assert rs.policy_label(rs.malecns_policy()) == "superclass-shiu-min1"
    assert rs.policy_label(rs.malecns_policy("cautious", min_contacts=5)) == (
        "superclass-cautious-min5"
    )
    assert rs.policy_label(rs.flywire_policy(self_connections=False)) == (
        "listed-published-min1-noself"
    )
    assert rs.flywire_policy() == (
        '{"neurons":"listed","min_contacts":1,"self_connections":true,"sign":"published"}'
    )
    assert '"histamine":-1' in rs.malecns_policy("cautious")
    assert '"histamine":1' in rs.malecns_policy("shiu")


def test_invalid_policies_raise_value_error(tmp_path: Path) -> None:
    with pytest.raises(ValueError, match="unknown sign policy 'nope'"):
        rs.malecns_policy("nope")
    with pytest.raises(ValueError, match="invalid build policy"):
        rs.policy_label("{}")
    with pytest.raises(ValueError, match="invalid manifest"):
        rs.manifest_summary("{}")
    # The policy is checked before any file is opened, so missing files do not matter.
    missing = tmp_path / "missing"
    with pytest.raises(ValueError, match="FlyWire is built from its published"):
        rs.build_flywire("x", missing, missing, tmp_path / "out.graph", rs.malecns_policy())
    with pytest.raises(ValueError, match="min_contacts is 0"):
        rs.build_flywire(
            "x", missing, missing, tmp_path / "out.graph", rs.flywire_policy(min_contacts=0)
        )


def test_missing_and_damaged_files_raise_distinct_errors(tmp_path: Path) -> None:
    with pytest.raises(OSError, match=r"missing\.graph"):
        rs.GraphFile.open(tmp_path / "missing.graph")
    garbage = tmp_path / "garbage.graph"
    garbage.write_bytes(b"this is not a graph file" * 10)
    with pytest.raises(rs.DataError, match="magic"):
        rs.GraphFile.open(garbage)
    with pytest.raises(OSError, match="missing"):
        rs.build_flywire(
            "x", tmp_path / "missing", tmp_path / "missing", tmp_path / "o", rs.flywire_policy()
        )
    assert not (tmp_path / "o").exists()


def test_graph_paths_name_the_connectome_and_the_policy() -> None:
    malecns = connectome.malecns
    assert malecns.graph_path().parent == connectome.graphs_directory
    assert malecns.graph_path().name == "malecns-v1.0.superclass-shiu-min1.graph"
    cautious = malecns.policy("cautious", min_contacts=3)
    assert malecns.graph_path(cautious).name == "malecns-v1.0.superclass-cautious-min3.graph"
    assert connectome.flywire_630.graph_path().name == "flywire-v630.listed-published-min1.graph"
    # FlyWire's signs come with its data, so the sign argument changes nothing.
    assert connectome.flywire_783.policy("cautious") == connectome.flywire_783.policy("shiu")
    assert tuple(connectome.connectomes) == NAMES


def test_every_source_belongs_to_its_connectomes_group() -> None:
    for item in connectome.connectomes.values():
        assert {source.group for source in item.sources} == {item.group}
    listed = {id(source) for item in connectome.connectomes.values() for source in item.sources}
    assert listed == {id(source) for source in data.sets}


def test_building_without_sources_says_what_to_download(tmp_path: Path) -> None:
    @dataclass
    class Absent(data.CSV):
        directory: ClassVar[Path] = tmp_path

    @dataclass
    class AbsentTable(data.Parquet):
        directory: ClassVar[Path] = tmp_path

    flywire = connectome.FlyWire(
        name="flywire-v630",
        neurons=Absent(url="https://example.invalid/list.csv", group="flywire"),
        connectivity=AbsentTable(url="https://example.invalid/edges.parquet", group="flywire"),
    )
    assert not flywire.downloaded
    with pytest.raises(connectome.MissingSourceError, match=r"list\.csv, edges\.parquet") as info:
        flywire.build(output=tmp_path / "out.graph")
    assert "drosophila data download --flywire" in str(info.value)


def test_flywire_files_are_downloaded_only_on_request(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[str] = []

    @dataclass
    class Recorded(data.Dataset):
        directory: ClassVar[Path] = tmp_path

        def download(self, overwrite: bool = False, show_progress: bool = False) -> None:
            calls.append(self.name)

    fakes: list[data.Dataset] = [
        Recorded(url="https://example.invalid/brain.feather", group="malecns"),
        Recorded(url="https://example.invalid/validation.parquet", group="flywire"),
    ]
    monkeypatch.setattr(data, "sets", fakes)

    data.download()
    assert calls == ["brain.feather"]
    calls.clear()
    data.download(flywire=True)
    assert calls == ["brain.feather", "validation.parquet"]


# --------------------------------------------------------------------------
# With the real data
# --------------------------------------------------------------------------


class Built:
    """Builds each connectome's default graph once per test session, on demand."""

    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.manifests: dict[ConnectomeName, str] = {}
        self.graphs: dict[ConnectomeName, rs.GraphFile] = {}

    def path(self, name: ConnectomeName) -> Path:
        return self.directory / f"{name}.graph"

    def manifest(self, name: ConnectomeName) -> str:
        item = connectome.connectomes[name]
        if not item.downloaded:
            pytest.skip(f"{name}: source datasets not downloaded")
        if name not in self.manifests:
            self.manifests[name] = item.build(output=self.path(name))
        return self.manifests[name]

    def graph(self, name: ConnectomeName) -> rs.GraphFile:
        self.manifest(name)
        if name not in self.graphs:
            self.graphs[name] = rs.GraphFile.open(self.path(name))
        return self.graphs[name]


@pytest.fixture(scope="session")
def built(tmp_path_factory: pytest.TempPathFactory) -> Built:
    return Built(tmp_path_factory.mktemp("graphs"))


def sha256(path: Path) -> str:
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


@pytest.mark.parametrize("name", NAMES)
def test_totals_match_the_known_figures(built: Built, name: ConnectomeName) -> None:
    graph = built.graph(name)
    assert (graph.neuron_count, graph.edge_count, graph.contact_count) == TOTALS[name]
    assert len(graph.body_ids()) == graph.neuron_count
    assert graph.body_ids() == sorted(set(graph.body_ids()))
    assert graph.manifest == built.manifest(name)
    assert f'"dataset": "{name}"' in graph.manifest
    assert len(graph.id) == 64


@pytest.mark.parametrize("name", NAMES)
def test_the_build_is_byte_identical_when_repeated(
    built: Built, name: ConnectomeName, tmp_path: Path
) -> None:
    built.manifest(name)
    again = tmp_path / "again.graph"
    assert connectome.connectomes[name].build(output=again) == built.manifest(name)
    assert sha256(again) == sha256(built.path(name))
    assert rs.GraphFile.open(again).id == built.graph(name).id


def test_a_corrupted_file_is_refused(built: Built, tmp_path: Path) -> None:
    good = built.path("flywire-v630")
    built.manifest("flywire-v630")
    contents = bytearray(good.read_bytes())
    # One bit in the header, in each section's first byte region, and in the last byte.
    for position in (9, 70, 600, len(contents) // 3, len(contents) // 2, len(contents) - 1):
        damaged = bytearray(contents)
        damaged[position] ^= 0x04
        path = tmp_path / "damaged.graph"
        path.write_bytes(damaged)
        with pytest.raises(rs.DataError):
            rs.GraphFile.open(path)
    truncated = tmp_path / "truncated.graph"
    truncated.write_bytes(contents[: len(contents) - 100])
    with pytest.raises(rs.DataError, match="bytes"):
        rs.GraphFile.open(truncated)


def test_a_different_policy_is_a_different_graph(built: Built, tmp_path: Path) -> None:
    item = connectome.connectomes["flywire-v630"]
    default = built.graph("flywire-v630")
    policy = item.policy(min_contacts=5)
    manifest = item.build(policy, output=tmp_path / "min5.graph")
    strong = rs.GraphFile.open(tmp_path / "min5.graph")
    assert strong.neuron_count == default.neuron_count
    assert strong.edge_count < default.edge_count
    assert strong.id != default.id
    assert '"rule": "below_min_contacts"' in manifest
    removed = default.edge_count - strong.edge_count
    assert f"removed {removed:,} edges" in rs.manifest_summary(manifest)
    # Every edge that is left has at least five contacts.
    for neuron in range(0, strong.neuron_count, 997):
        assert all(abs(count) >= 5 for count in strong.out_edges(neuron)[1])


def test_flywire_rows_follow_the_published_index(built: Built) -> None:
    graph = built.graph("flywire-v783")
    assert graph.neuron_columns() == ["bodyId", "Completed", "sign", "effect"]
    assert graph.modulatory_edge_count == 0
    assert graph.unit_count == 0
    # The published neuron list is in identifier order, so graph row i is Shiu's index i.
    lines = data.completeness_783.path.read_text().splitlines()[1:]
    assert graph.body_ids() == [int(line.split(",")[0]) for line in lines]
    with pytest.raises(IndexError):
        graph.out_edges(graph.neuron_count)


def neuron_rows(graph: rs.GraphFile) -> list[Row]:
    """The neuron table as the rows the prototype's selectors read."""
    columns = ("type", "superclass", "class", "subclass", "entryNerve", "somaSide", "rootSide")
    values = {column: graph.neuron_text(column) for column in columns}
    rows: list[Row] = []
    for index, body in enumerate(graph.body_ids()):
        row: Row = {"bodyId": body}
        row.update({column: values[column][index] for column in columns})
        rows.append(row)
    return rows


def prototype_populations() -> list[Population]:
    """Every population the prototype defines at module level, in a constant, a
    dictionary or a list."""
    found: dict[str, Population] = {}
    for module in (core, registration):
        for value in vars(module).values():
            item: object = value
            members: Iterable[object]
            if isinstance(item, Mapping):
                members = item.values()
            elif isinstance(item, (list, tuple)):
                members = item
            else:
                members = (item,)
            for member in members:
                if isinstance(member, Population):
                    found[member.name] = member
    return list(found.values())


def test_the_prototype_defines_the_populations_we_expect() -> None:
    populations = {population.name: population for population in prototype_populations()}
    assert len(populations) >= 38
    for name in ("LC4", "sugar GRN", "motor neurons", "T4a/T5a", "front leg", "DNg60"):
        assert name in populations
    assert populations["LLPC1"].count == 285


def test_every_prototype_population_resolves_to_its_recorded_count(built: Built) -> None:
    graph = built.graph("malecns-v1.0")
    rows = neuron_rows(graph)
    body_ids = graph.body_ids()
    sides: tuple[Side, Side] = ("left", "right")

    for population in prototype_populations():
        # `resolve` raises if nothing matches or if the count has drifted.
        resolved = population.resolve(rows)
        assert len(set(resolved)) == len(resolved), population.name
        if population.count is not None:
            assert len(resolved) == population.count, population.name
        if population.sides is not None:
            found = tuple(len(population.resolve(rows, side=side)) for side in sides)
            assert found == population.sides, population.name

        # The Rust selector agrees with the prototype's own matching.
        where = {
            column: [accepted] if isinstance(accepted, str) else list(accepted)
            for column, accepted in population.where.items()
        }
        if any(value.startswith("~") for values in where.values() for value in values):
            continue
        selected = graph.select(where, count=len(resolved))
        assert [body_ids[row] for row in selected] == sorted(resolved), population.name


def test_units_cover_the_typed_input_and_output_neurons(built: Built) -> None:
    graph = built.graph("malecns-v1.0")
    roles = graph.unit_text("role")
    counts = {role: roles.count(role) for role in ("sensory", "motor", "descending", "ascending")}
    # Motor and descending match the earlier survey (plan-research/R4, section 7).
    assert counts == {"sensory": 751, "motor": 367, "descending": 951, "ascending": 1093}
    assert graph.unit_count == sum(counts.values())

    names = graph.unit_text("name")
    assert len(set(names)) == len(names)
    for name in ("DNa02@L", "DNa02@R", "MN9@L", "MN9@R", "LB3c@L", "DNp01@R"):
        assert name in names
    assert graph.select({"type": ["DNa02"], "side": ["L"], "role": ["descending"]}, count=1)

    # Every neuron with a role and a type is in exactly one unit.
    neuron_roles = graph.neuron_text("role")
    neuron_types = graph.neuron_text("type")
    in_units = sum(
        role is not None and kind is not None
        for role, kind in zip(neuron_roles, neuron_types, strict=True)
    )
    summary = rs.manifest_summary(graph.manifest)
    assert "sensory     751 units over 17,000 neurons; 937 more have no type" in summary
    assert in_units == 1_841 + 1_310 + 805 + 17_000


def test_signs_follow_the_transmitter_under_the_default_policy(built: Built) -> None:
    graph = built.graph("malecns-v1.0")
    transmitters = graph.neuron_text("transmitter")
    assert transmitters.count("acetylcholine") == 103_720
    assert transmitters.count("unclear") + transmitters.count("absent") == 3_177
    # The edges leaving a neuron all carry the sign its transmitter gives it.
    expected = {"acetylcholine": 1, "gaba": -1, "glutamate": -1, "histamine": 1}
    checked = 0
    for neuron in range(0, graph.neuron_count, 499):
        sign = expected.get(transmitters[neuron] or "")
        targets, counts = graph.out_edges(neuron)
        if sign is None or not counts:
            continue
        assert all(count * sign > 0 for count in counts)
        assert targets == sorted(set(targets))
        checked += 1
    assert checked > 200


def test_cautious_keeps_modulatory_connections_apart(built: Built, tmp_path: Path) -> None:
    item = connectome.connectomes["malecns-v1.0"]
    default = built.graph("malecns-v1.0")
    assert default.modulatory_edge_count == 0
    assert set(default.neuron_text("effect")) == {"excitatory", "inhibitory"}

    item.build(item.policy("cautious"), output=tmp_path / "cautious.graph")
    graph = rs.GraphFile.open(tmp_path / "cautious.graph")
    effects = graph.neuron_text("effect")
    # Dopamine, serotonin and octopamine neurons, and those without a prediction.
    assert effects.count("modulatory") == 392 + 48 + 101
    assert effects.count("none") == 3_177
    assert graph.modulatory_edge_count == 241_694 + 45_328 + 148_519
    assert default.edge_count - graph.edge_count == graph.modulatory_edge_count + 588_262
    assert graph.select({"effect": ["modulatory"]}, count=541)

    # A modulatory neuron has the connections it has under `shiu`, without a sign,
    # and none of them is in the graph the model runs on.
    checked = 0
    for neuron in graph.select({"effect": ["modulatory"]})[::20]:
        targets, counts = graph.modulatory_out_edges(neuron)
        assert (targets, counts) == default.out_edges(neuron)
        assert graph.out_edges(neuron) == ([], [])
        checked += len(targets)
    assert checked > 10_000
    assert graph.modulatory_contact_count > graph.modulatory_edge_count


def test_the_build_command_writes_and_reports(
    built: Built,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    built.manifest("flywire-v630")
    monkeypatch.setattr(connectome, "graphs_directory", tmp_path / "graphs")
    commands.data.build("flywire-v630")
    output = capsys.readouterr().out
    written = tmp_path / "graphs" / "flywire-v630.listed-published-min1.graph"
    assert written.is_file()
    assert sha256(written) == sha256(built.path("flywire-v630"))
    assert "flywire-v630 (listed-published-min1)" in output
    assert "14,687,178 kept of 14,687,178" in output
    assert f"file id   {built.graph('flywire-v630').id}" in output
