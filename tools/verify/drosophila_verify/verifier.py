"""Every check on one graph file, in order.

The stored file is read once. Everything it claims is then re-derived from the
source tables by `malecns` or `flywire` and compared with what is stored.
"""

import hashlib
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

import numpy as np
from numpy.typing import NDArray

from drosophila_verify import arrow_io, container, flywire, jsonshape, malecns, units
from drosophila_verify.arrowstream import stream_problems
from drosophila_verify.columns import (
    TEXT,
    Frame,
    NumberColumn,
    TextColumn,
    frame_problems,
    select,
)
from drosophila_verify.edges import Edges, EdgeSet
from drosophila_verify.jsonshape import Json
from drosophila_verify.kinds import (
    EDGE_RULES,
    EFFECTS,
    MAX_CONTACTS,
    SIGN_OF_EFFECT,
    EdgeRule,
    Refused,
)
from drosophila_verify.manifest import (
    GraphTotals,
    Manifest,
    expected_identity,
    manifest_problems,
    parse_manifest,
)
from drosophila_verify.report import RECOVERABLE, Report, describe, some

HEADER = "container: header"
LAYOUT = "container: layout"
HASHES = "container: section hashes"
SECTIONS = "container: section set"
GRAPH_RULES = "container: graph rules"
TABLES = "container: tables"
EFFECT_RULES = "container: effects"
MANIFEST = "container: manifest"
SOURCES = "sources"
IDENTITY = "identity"
KEPT = "neurons: kept set"
CARRIED = "neurons: source columns"
ADDED = "neurons: added columns"
SOURCE_RULES = "graph: source rules"
ROW_PTR = "graph: row_ptr"
TARGETS = "graph: targets"
COUNTS = "graph: counts"
MOD_ROW_PTR = "graph: mod_row_ptr"
MOD_TARGETS = "graph: mod_targets"
MOD_COUNTS = "graph: mod_counts"
NEURON_ACCOUNT = "accounts: neurons"
EDGE_ACCOUNT = "accounts: edges"
SIGN_GROUPS = "accounts: sign groups"
ROLE_ACCOUNTS = "accounts: roles"
UNIT_TABLE = "units: table"
SELECTORS = "units: selectors"

# Every check, in the order it is printed.
CHECKS = (
    HEADER,
    LAYOUT,
    HASHES,
    SECTIONS,
    GRAPH_RULES,
    TABLES,
    EFFECT_RULES,
    MANIFEST,
    SOURCES,
    IDENTITY,
    KEPT,
    CARRIED,
    ADDED,
    SOURCE_RULES,
    ROW_PTR,
    TARGETS,
    COUNTS,
    MOD_ROW_PTR,
    MOD_TARGETS,
    MOD_COUNTS,
    NEURON_ACCOUNT,
    EDGE_ACCOUNT,
    SIGN_GROUPS,
    ROLE_ACCOUNTS,
    UNIT_TABLE,
    SELECTORS,
)
NEURON_CHECKS = (KEPT, CARRIED, ADDED)
# The checks that compare each stored edge set with the one the sources give.
FAST_CHECKS = (ROW_PTR, TARGETS, COUNTS)
MODULATORY_CHECKS = (MOD_ROW_PTR, MOD_TARGETS, MOD_COUNTS)
GRAPH_CHECKS = (SOURCE_RULES, *FAST_CHECKS, *MODULATORY_CHECKS)


@dataclass(frozen=True)
class Failure:
    """Why something every later check needs could not be produced."""

    reason: str


@dataclass(frozen=True)
class StoredGraph:
    fast: EdgeSet[np.int16]
    modulatory: EdgeSet[np.uint16]
    body_ids: NDArray[np.uint64]


@dataclass(frozen=True)
class Stored:
    """What the graph file holds, as far as it could be read."""

    graph: StoredGraph
    neurons: Frame | Failure
    units: Frame | Failure


def verify(graph_file: Path, sources: Path) -> Report:
    """Run every check. Each check gets exactly one outcome in the report."""
    report = Report()
    _verify(report, graph_file, sources)
    done = {outcome.name for outcome in report.outcomes}
    report.skip([name for name in CHECKS if name not in done], "an earlier check stopped the run")
    report.outcomes.sort(key=lambda outcome: CHECKS.index(outcome.name))
    return report


def _verify(report: Report, graph_file: Path, sources: Path) -> None:
    box = container.read_container(graph_file.read_bytes())
    if isinstance(box, str):
        report.add(HEADER, [box])
        return
    report.add(HEADER, container.header_problems(box))
    report.add(LAYOUT, container.layout_problems(box))
    report.add(HASHES, container.hash_problems(box))
    report.add(SECTIONS, container.section_problems(box))

    parts = {tag: box.section(tag) for tag in container.SECTION_TAGS}
    absent = [tag for tag, part in parts.items() if part is None]
    if absent:
        rest = [name for name in CHECKS if name not in {HEADER, LAYOUT, HASHES, SECTIONS}]
        report.skip(rest, f"sections absent, repeated or outside the file: {some(absent)}")
        return
    sections = {tag: part for tag, part in parts.items() if part is not None}

    graph = StoredGraph(
        fast=EdgeSet(
            row_ptr=_whole(sections["row_ptr"], 4).view("<u4").astype(np.uint32, copy=False),
            targets=_whole(sections["targets"], 4).view("<u4").astype(np.uint32, copy=False),
            counts=_whole(sections["counts"], 2).view("<i2").astype(np.int16, copy=False),
        ),
        modulatory=EdgeSet(
            row_ptr=_whole(sections["mod_row_ptr"], 4).view("<u4").astype(np.uint32, copy=False),
            targets=_whole(sections["mod_targets"], 4).view("<u4").astype(np.uint32, copy=False),
            counts=_whole(sections["mod_counts"], 2).view("<u2").astype(np.uint16, copy=False),
        ),
        body_ids=_whole(sections["body_ids"], 8).view("<u8").astype(np.uint64, copy=False),
    )
    stored = Stored(
        graph=graph,
        neurons=_attempt(lambda: arrow_io.read_stream(sections["neurons"])),
        units=_attempt(lambda: arrow_io.read_stream(sections["units"])),
    )
    report.run(GRAPH_RULES, lambda: _graph_rule_problems(graph, box))
    report.run(TABLES, lambda: _table_problems(stored, sections, box.neurons))
    report.run(EFFECT_RULES, lambda: _effect_problems(stored))

    manifest = _attempt(lambda: parse_manifest(sections["manifest"]))
    if isinstance(manifest, Failure):
        report.add(MANIFEST, [manifest.reason])
        return
    totals = GraphTotals(
        neurons=box.neurons,
        edges=box.edges,
        contacts=_contacts(graph.fast.counts),
        modulatory_edges=box.modulatory,
        modulatory_contacts=int(graph.modulatory.counts.sum(dtype=np.int64)),
    )
    report.run(MANIFEST, lambda: manifest_problems(sections["manifest"], manifest, totals))
    # Section 9: the file name is a convenience, so a different one is only remarked on.
    usual = f"{manifest.dataset}.{manifest.policy.label()}.graph"
    if graph_file.name != usual:
        report.notes.append(f"the builder would name this file {usual}")
    report.run(SOURCES, lambda: _source_problems(manifest, sources))
    report.run(IDENTITY, lambda: _identity_problems(manifest))

    if manifest.kind == "malecns":
        _malecns(report, manifest, sources, stored)
    else:
        _flywire(report, manifest, sources, stored)

    report.run(UNIT_TABLE, lambda: _unit_table_problems(stored))
    report.run(SELECTORS, lambda: _selector_problems(stored))


def _malecns(report: Report, manifest: Manifest, sources: Path, stored: Stored) -> None:
    policy = manifest.policy
    weights, annotations, transmitters = (
        sources / manifest.source(role).name for role in ("weights", "annotations", "transmitters")
    )
    neurons = _attempt(lambda: malecns.derive_neurons(policy, annotations, transmitters))
    if isinstance(neurons, Failure):
        names = (*NEURON_CHECKS, *GRAPH_CHECKS, NEURON_ACCOUNT, EDGE_ACCOUNT, SIGN_GROUPS)
        report.skip([*names, ROLE_ACCOUNTS], f"the neurons could not be derived: {neurons.reason}")
        return
    expected = malecns.expected_table(neurons)
    kept = len(neurons.body_ids)
    removed: list[Json] = [{"rule": neurons.removal, "neurons": neurons.source_rows - kept}]
    _neuron_checks(report, stored, neurons.body_ids, expected, malecns.ADDED_COLUMNS)
    _account(
        report,
        NEURON_ACCOUNT,
        manifest,
        "neurons",
        _neuron_account(neurons.source_rows, removed, kept),
    )
    _account(report, ROLE_ACCOUNTS, manifest, "roles", malecns.role_accounts(neurons))

    edges = _attempt(lambda: malecns.derive_edges(policy, weights, neurons))
    if isinstance(edges, Failure):
        _without_edges(report, edges, (EDGE_ACCOUNT, SIGN_GROUPS))
        return
    _graph_checks(report, stored.graph, edges, neurons.body_ids)
    _account(report, EDGE_ACCOUNT, manifest, "edges", _edge_account(edges, EDGE_RULES))
    _account(report, SIGN_GROUPS, manifest, "sign_groups", malecns.sign_groups(neurons, edges))


def _flywire(report: Report, manifest: Manifest, sources: Path, stored: Stored) -> None:
    policy = manifest.policy
    neuron_list, connectivity = (
        sources / manifest.source(role).name for role in ("neurons", "connectivity")
    )
    listed = _attempt(lambda: flywire.read_list(policy, neuron_list))
    if isinstance(listed, Failure):
        names = (*NEURON_CHECKS, *GRAPH_CHECKS, NEURON_ACCOUNT, EDGE_ACCOUNT, SIGN_GROUPS)
        report.skip(names, f"the neurons could not be derived: {listed.reason}")
        _account(report, ROLE_ACCOUNTS, manifest, "roles", [])
        return
    count = len(listed.ids)
    _account(report, NEURON_ACCOUNT, manifest, "neurons", _neuron_account(count, [], count))
    _account(report, ROLE_ACCOUNTS, manifest, "roles", [])

    derived = _attempt(lambda: flywire.derive_edges(policy, connectivity, listed))
    if isinstance(derived, Failure):
        # A FlyWire neuron's sign comes from its edges, so the neuron table needs them too.
        report.run(KEPT, lambda: _kept_problems(stored.graph.body_ids, listed.body_ids))
        _without_edges(report, derived, (CARRIED, ADDED, EDGE_ACCOUNT, SIGN_GROUPS))
        return
    edges, sign = derived
    expected = flywire.expected_table(listed, sign)
    _neuron_checks(report, stored, listed.body_ids, expected, flywire.ADDED_COLUMNS)
    _graph_checks(report, stored.graph, edges, listed.body_ids)
    _account(report, EDGE_ACCOUNT, manifest, "edges", _edge_account(edges, EDGE_RULES[1:]))
    _account(report, SIGN_GROUPS, manifest, "sign_groups", flywire.sign_groups(sign, edges))


def _without_edges(report: Report, failure: Failure, others: tuple[str, ...]) -> None:
    """Fail every check that needs the edges re-derived from the sources."""
    report.add(SOURCE_RULES, [f"the edges cannot be derived: {failure.reason}"])
    report.skip((*FAST_CHECKS, *MODULATORY_CHECKS, *others), "the edges cannot be derived")


def _attempt[T](work: Callable[[], T]) -> T | Failure:
    """Produce something later checks need, or the reason it cannot be produced.

    Damaged input must fail the checks that depend on it, not end the run.
    """
    try:
        return work()
    except Refused as refusal:
        return Failure(f"the builder must refuse these sources: {'; '.join(refusal.reasons)}")
    except RECOVERABLE as error:
        return Failure(describe(error))


def _contacts(counts: NDArray[np.int16], sign: int = 0) -> int:
    """The contacts of the edges with the given sign, or of all edges for 0."""
    positive = int(counts.sum(dtype=np.int64, where=counts > 0))
    negative = -int(counts.sum(dtype=np.int64, where=counts < 0))
    return {1: positive, -1: negative, 0: positive + negative}[sign]


def _whole(data: bytes, width: int) -> NDArray[np.uint8]:
    """The bytes of an array section, cut to a whole number of items."""
    return np.frombuffer(data, dtype=np.uint8, count=len(data) - len(data) % width)


def _graph_rule_problems(graph: StoredGraph, box: container.Container) -> list[str]:
    """The graph rules of section 2 for both edge sets, and that every target is below N."""
    problems: list[str] = []
    ids = graph.body_ids
    if len(ids) > 1 and not bool((ids[1:] > ids[:-1]).all()):
        row = int(np.flatnonzero(ids[1:] <= ids[:-1])[0]) + 1
        problems.append(f"body_ids is not strictly ascending at row {row}")
    problems += _edge_set_problems(graph.fast, "", box.neurons, f"E = {box.edges}", box.edges)
    problems += _edge_set_problems(
        graph.modulatory, "mod_", box.neurons, f"M = {box.modulatory}", box.modulatory
    )
    large = int((graph.modulatory.counts > MAX_CONTACTS).sum())
    if large:
        problems.append(f"{large} mod_counts are above {MAX_CONTACTS}")
    return problems


def _edge_set_problems[Count: (np.int16, np.uint16)](
    edge_set: EdgeSet[Count], prefix: str, neurons: int, total_name: str, total: int
) -> list[str]:
    """The graph rules of section 2 for one edge set. `prefix` names its sections."""
    problems: list[str] = []
    row_ptr = edge_set.row_ptr.astype(np.int64)
    targets = edge_set.targets
    zeros = int((edge_set.counts == 0).sum())
    if zeros:
        problems.append(f"{zeros} {prefix}counts are zero")
    high = int((targets >= neurons).sum())
    if high:
        problems.append(f"{high} {prefix}targets are not below N = {neurons}")
    if len(row_ptr) == 0 or int(row_ptr[0]) != 0 or int(row_ptr[-1]) != total:
        problems.append(f"{prefix}row_ptr does not run from 0 to {total_name}")
    if not bool((row_ptr[1:] >= row_ptr[:-1]).all()):
        problems.append(f"{prefix}row_ptr decreases")
    elif len(row_ptr) and int(row_ptr[-1]) <= len(targets):
        # A target may be at or below the one before it only where a new row starts.
        starts = np.zeros(len(targets) + 1, dtype=np.bool_)
        starts[row_ptr] = True
        falls = np.flatnonzero(targets[1:] <= targets[:-1]) + 1
        unordered = falls[~starts[falls]]
        if len(unordered):
            problems.append(
                f"{prefix}targets are not strictly ascending within a neuron "
                f"at {len(unordered)} edges, first at edge {int(unordered[0])}"
            )
    return problems


def _table_problems(stored: Stored, sections: dict[str, bytes], neurons: int) -> list[str]:
    """The form of the two tables, and that the neuron table lines up with `body_ids`."""
    problems = stream_problems(sections["neurons"], "neuron")
    problems += stream_problems(sections["units"], "unit")
    if isinstance(stored.units, Failure):
        problems.append(f"the unit table cannot be read: {stored.units.reason}")
    table = stored.neurons
    if isinstance(table, Failure):
        return [*problems, f"the neuron table cannot be read: {table.reason}"]
    if table.rows != neurons:
        problems.append(f"the neuron table has {table.rows} rows, the header says N = {neurons}")
    ids = table.get("bodyId")
    if not isinstance(ids, NumberColumn) or ids.storage != "int64":
        problems.append("the neuron table has no int64 column bodyId")
    elif not ids.valid.all():
        problems.append("the neuron table's bodyId has missing values")
    elif not np.array_equal(ids.values.astype(np.int64), stored.graph.body_ids.astype(np.int64)):
        problems.append("the neuron table's bodyId does not equal body_ids")
    elif int((ids.values.astype(np.int64) < 0).sum()):
        problems.append("the neuron table's bodyId is negative where body_ids is not")
    sign = table.get("sign")
    if not isinstance(sign, NumberColumn) or sign.storage != "int8":
        problems.append("the neuron table has no int8 column sign")
    elif not sign.valid.all():
        problems.append("the neuron table's sign has missing values")
    effect = table.get("effect")
    if not isinstance(effect, TextColumn) or effect.storage != TEXT:
        problems.append("the neuron table has no text column effect")
    elif not effect.valid.all():
        problems.append("the neuron table's effect has missing values")
    return problems


def _effect_problems(stored: Stored) -> list[str]:
    """Check 7 of section 3: each neuron's `effect`, its `sign`, and the edges it has."""
    table = stored.neurons
    if isinstance(table, Failure):
        return [f"the neuron table cannot be read: {table.reason}"]
    sign_column = table.get("sign")
    effect_column = table.get("effect")
    if not isinstance(sign_column, NumberColumn) or sign_column.storage != "int8":
        return ["the neuron table has no int8 column sign"]
    if not isinstance(effect_column, TextColumn):
        return ["the neuron table has no text column effect"]
    ids = stored.graph.body_ids

    def name(row: int) -> str:
        return f"neuron {int(ids[row])}" if row < len(ids) else f"neuron row {row}"

    problems: list[str] = []
    sign = sign_column.values.astype(np.int64)
    effect = effect_column.strings()
    known = {text: code for code, text in enumerate(EFFECTS)}
    # The number of each neuron's effect in `EFFECTS`, or -1 if it is not one of the four.
    code = np.array([known.get(text, -1) if text is not None else -1 for text in effect], np.int64)
    unknown = np.flatnonzero(code < 0).tolist()
    if unknown:
        shown = [f"{name(row)} has {_quoted(effect[row])}" for row in unknown[:3]]
        problems.append(f"effect is not one of {list(EFFECTS)}: {some(shown, len(unknown))}")
    sign_of = np.array([SIGN_OF_EFFECT[text] for text in EFFECTS], dtype=np.int64)
    disagree = np.flatnonzero((code >= 0) & (sign_of[np.maximum(code, 0)] != sign)).tolist()
    if disagree:
        shown = [f"{name(row)} is {effect[row]} with sign {int(sign[row])}" for row in disagree[:3]]
        problems.append(f"effect disagrees with sign: {some(shown, len(disagree))}")

    fast = _sources(stored.graph.fast, table.rows)
    if fast is None:
        problems.append("row_ptr does not divide the fast edges among the neurons of the table")
    else:
        counts = stored.graph.fast.counts
        wrong = np.flatnonzero(np.sign(counts.astype(np.int64)) != sign[fast])
        if len(wrong):
            shown = [
                f"{name(int(fast[edge]))} has sign {int(sign[fast[edge]])} "
                f"and a fast edge with the count {int(counts[edge])}"
                for edge in wrong[:3].tolist()
            ]
            problems.append(
                f"fast edges do not have the sign of their neuron: {some(shown, len(wrong))}"
            )
    modulatory = _sources(stored.graph.modulatory, table.rows)
    if modulatory is None:
        problems.append(
            "mod_row_ptr does not divide the modulatory edges among the neurons of the table"
        )
    else:
        wrong = np.unique(modulatory[code[modulatory] != known["modulatory"]])
        if len(wrong):
            shown = [f"{name(row)} is {_quoted(effect[row])}" for row in wrong[:3].tolist()]
            problems.append(
                "neurons whose effect is not modulatory have modulatory edges: "
                f"{some(shown, len(wrong))}"
            )
    return problems


def _quoted(text: str | None) -> str:
    return "missing" if text is None else repr(text)


def _sources[Count: (np.int16, np.uint16)](
    edge_set: EdgeSet[Count], neurons: int
) -> NDArray[np.int64] | None:
    """The source neuron of each edge of a set, or `None` if its rows are broken."""
    bounds = edge_set.row_ptr.astype(np.int64)
    edges = len(edge_set.targets)
    if len(bounds) != neurons + 1 or len(edge_set.counts) != edges:
        return None
    if int(bounds[0]) != 0 or int(bounds[-1]) != edges:
        return None
    degree = np.diff(bounds)
    if int((degree < 0).sum()):
        return None
    return np.repeat(np.arange(neurons, dtype=np.int64), degree)


def _source_problems(manifest: Manifest, sources: Path) -> list[str]:
    """Each source file is found by name and has the recorded size and SHA-256."""
    problems: list[str] = []
    for source in manifest.sources:
        if Path(source.name).name != source.name:
            problems.append(f"the {source.role} source name {source.name!r} is not a file name")
            continue
        path = sources / source.name
        if not path.is_file():
            problems.append(f"the {source.role} source {source.name} is not in {sources}")
            continue
        size = path.stat().st_size
        if size != source.size:
            problems.append(f"{source.name} has {size} bytes, the manifest records {source.size}")
        with path.open("rb") as file:
            digest = hashlib.file_digest(file, "sha256").hexdigest()
        if digest != source.sha256:
            problems.append(
                f"{source.name} has the SHA-256 {digest}, the manifest records {source.sha256}"
            )
    return problems


def _identity_problems(manifest: Manifest) -> list[str]:
    expected = expected_identity(manifest)
    if manifest.identity == expected:
        return []
    return [f"the manifest's identity is {manifest.identity}, its fields give {expected}"]


def _kept_problems(stored: NDArray[np.uint64], expected: NDArray[np.int64]) -> list[str]:
    """The stored identifiers are the kept neurons, in ascending order."""
    have = stored.astype(np.int64)
    if np.array_equal(have, expected):
        return []
    problems: list[str] = []
    absent = np.setdiff1d(expected, have)
    extra = np.setdiff1d(have, expected)
    if len(absent):
        names = [str(body) for body in absent[:3].tolist()]
        problems.append(f"neurons the sources keep are not stored: {some(names, len(absent))}")
    if len(extra):
        names = [str(body) for body in extra[:3].tolist()]
        problems.append(f"stored neurons are not kept by the sources: {some(names, len(extra))}")
    if not problems:
        problems.append(f"body_ids holds the kept neurons in another order or number ({len(have)})")
    return problems


def _neuron_checks(
    report: Report,
    stored: Stored,
    body_ids: NDArray[np.int64],
    expected: Frame,
    added: tuple[str, ...],
) -> None:
    report.run(KEPT, lambda: _kept_problems(stored.graph.body_ids, body_ids))
    table = stored.neurons
    if isinstance(table, Failure):
        report.skip((CARRIED, ADDED), f"the neuron table cannot be read: {table.reason}")
        return
    carried = tuple(name for name in expected.names if name not in added)

    def carried_problems() -> list[str]:
        problems: list[str] = []
        if table.names != expected.names:
            problems.append(
                f"the neuron table's columns are {list(table.names)}, "
                f"expected {list(expected.names)}"
            )
        want, have = select(expected, carried), select(table, carried)
        return problems + frame_problems(want, have, "neuron table's source part", table, "bodyId")

    def added_problems() -> list[str]:
        want, have = select(expected, added), select(table, added)
        return frame_problems(want, have, "neuron table's added part", table, "bodyId")

    report.run(CARRIED, carried_problems)
    report.run(ADDED, added_problems)


def _graph_checks(
    report: Report, graph: StoredGraph, edges: Edges, body_ids: NDArray[np.int64]
) -> None:
    report.add(
        SOURCE_RULES, [f"the builder must refuse these: {text}" for text in edges.violations]
    )
    _edge_set_checks(report, FAST_CHECKS, "", graph.fast, edges.fast, body_ids)
    _edge_set_checks(
        report, MODULATORY_CHECKS, "mod_", graph.modulatory, edges.modulatory, body_ids
    )


def _edge_set_checks[Count: (np.int16, np.uint16)](
    report: Report,
    names: tuple[str, str, str],
    prefix: str,
    stored: EdgeSet[Count],
    expected: EdgeSet[Count],
    body_ids: NDArray[np.int64],
) -> None:
    """Compare the three arrays of one stored edge set with those the sources give."""
    row_ptr, targets, counts = names
    report.run(row_ptr, lambda: _row_ptr_problems(prefix, stored, expected))
    differences = _attempt(lambda: _edge_problems(prefix, stored, expected, body_ids))
    if isinstance(differences, Failure):
        report.skip((targets, counts), differences.reason)
        return
    report.add(targets, differences[0])
    report.add(counts, differences[1])


def _row_ptr_problems[Count: (np.int16, np.uint16)](
    prefix: str, stored: EdgeSet[Count], expected: EdgeSet[Count]
) -> list[str]:
    have, want = stored.row_ptr, expected.row_ptr
    if np.array_equal(have, want):
        return []
    if len(have) != len(want):
        return [f"{prefix}row_ptr has {len(have)} entries, expected {len(want)}"]
    rows = np.flatnonzero(have != want)
    shown = [
        f"{prefix}row_ptr[{row}] is {int(have[row])}, expected {int(want[row])}"
        for row in rows[:3].tolist()
    ]
    return [f"{len(rows)} entries differ: {'; '.join(shown)}"]


def _edge_keys(
    row_ptr: NDArray[np.uint32], targets: NDArray[np.uint32]
) -> NDArray[np.int64] | None:
    """One number per edge that names its source and target, or `None` if rows are broken."""
    neurons = len(row_ptr) - 1
    bounds = row_ptr.astype(np.int64)
    if neurons < 0 or int(bounds[0]) != 0 or int(bounds[-1]) != len(targets):
        return None
    degree = np.diff(bounds)
    if int((degree < 0).sum()):
        return None
    sources = np.repeat(np.arange(neurons, dtype=np.int64), degree)
    return sources * max(neurons, 1) + targets


def _edge_problems[Count: (np.int16, np.uint16)](
    prefix: str, stored: EdgeSet[Count], expected: EdgeSet[Count], body_ids: NDArray[np.int64]
) -> tuple[list[str], list[str]]:
    """Compare the targets and counts of one edge set, edge by edge where possible."""
    same_targets = np.array_equal(stored.targets, expected.targets)
    same_counts = np.array_equal(stored.counts, expected.counts)
    if same_targets and same_counts:
        return [], []
    have = _edge_keys(stored.row_ptr, stored.targets)
    want = _edge_keys(expected.row_ptr, expected.targets)
    comparable = len(stored.row_ptr) == len(expected.row_ptr) and len(stored.counts) == len(
        stored.targets
    )
    if have is None or want is None or not comparable:
        by_position = (
            f"{prefix}targets has {len(stored.targets)} entries "
            f"and {prefix}counts {len(stored.counts)}, expected {len(expected.targets)}; "
            "rows are too broken to compare edge by edge"
        )
        return [by_position], [by_position]

    neurons = max(len(body_ids), 1)

    def name(key: int) -> str:
        return f"{int(body_ids[key // neurons])}->{int(body_ids[key % neurons])}"

    # `want` is strictly ascending. `place` is where each stored edge would sit in it.
    place = np.minimum(np.searchsorted(want, have), max(len(want) - 1, 0))
    expected_too = want[place] == have if len(want) else np.zeros(len(have), dtype=np.bool_)
    stored_too = np.zeros(len(want), dtype=np.bool_)
    stored_too[place[expected_too]] = True
    absent = want[~stored_too]
    extra = have[~expected_too]

    target_problems: list[str] = []
    if len(absent):
        names = [name(key) for key in absent[:3].tolist()]
        target_problems.append(f"edges the sources give are not stored: {some(names, len(absent))}")
    if len(extra):
        names = [name(key) for key in extra[:3].tolist()]
        target_problems.append(
            f"stored edges are not given by the sources: {some(names, len(extra))}"
        )
    if not same_targets and not target_problems:
        target_problems.append(
            f"{prefix}targets holds the expected edges in another order or number"
        )

    count_problems: list[str] = []
    in_have = np.flatnonzero(expected_too)
    in_want = place[in_have]
    differs = np.flatnonzero(expected.counts[in_want] != stored.counts[in_have])
    shown = [
        f"{name(int(have[in_have[index]]))} stored {int(stored.counts[in_have[index]])}, "
        f"expected {int(expected.counts[in_want[index]])}"
        for index in differs[:3].tolist()
    ]
    if shown:
        count_problems.append(f"{len(differs)} edges have another count: {'; '.join(shown)}")
    if not same_counts and not count_problems:
        count_problems.append(
            f"{prefix}counts differs only by the edges that are absent or not expected"
        )
    return target_problems, count_problems


def _neuron_account(source_rows: int, removed: list[Json], kept: int) -> Json:
    return {"source_rows": source_rows, "removed": removed, "kept": kept}


def _edge_account(edges: Edges, rules: tuple[EdgeRule, ...]) -> Json:
    """The edge account of section 8."""
    counts = edges.fast.counts
    slow = edges.modulatory.counts
    removed: list[Json] = [
        {"rule": rule, "edges": edges.removed[rule].edges, "contacts": edges.removed[rule].contacts}
        for rule in rules
    ]
    largest = max(int(counts.max()), -int(counts.min())) if len(counts) else 0
    return {
        "source": {"edges": edges.source.edges, "contacts": edges.source.contacts},
        "removed": removed,
        "kept": {"edges": len(counts), "contacts": _contacts(counts)},
        "excitatory": {"edges": int((counts > 0).sum()), "contacts": _contacts(counts, 1)},
        "inhibitory": {"edges": int((counts < 0).sum()), "contacts": _contacts(counts, -1)},
        "max_contacts": largest,
        "modulatory": {"edges": len(slow), "contacts": int(slow.sum(dtype=np.int64))},
    }


def _account(report: Report, name: str, manifest: Manifest, field: str, expected: Json) -> None:
    """Compare one recomputed part of the manifest with the stored one."""
    report.run(name, lambda: jsonshape.differences(expected, manifest.raw[field], field))


def _unit_table_problems(stored: Stored) -> list[str]:
    """The stored unit table equals the one the stored neuron table implies."""
    if isinstance(stored.neurons, Failure):
        return [f"the neuron table cannot be read: {stored.neurons.reason}"]
    if isinstance(stored.units, Failure):
        return [f"the unit table cannot be read: {stored.units.reason}"]
    expected = units.expected_units(stored.neurons)
    problems = frame_problems(expected, stored.units, "unit table", stored.units, "name")
    names = stored.units.text("name")
    if len(set(names)) != len(names):
        problems.append("unit names are not unique")
    return problems


def _selector_problems(stored: Stored) -> list[str]:
    if isinstance(stored.neurons, Failure):
        return [f"the neuron table cannot be read: {stored.neurons.reason}"]
    if isinstance(stored.units, Failure):
        return [f"the unit table cannot be read: {stored.units.reason}"]
    return units.selector_problems(stored.units, stored.neurons)
