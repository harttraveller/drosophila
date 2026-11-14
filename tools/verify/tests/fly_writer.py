"""A test-only writer of graph files, following the format specification in plain Python.

It builds a graph from the synthetic sources of `fly_sources` with dictionaries
and loops, and shares no code with the verifier. A `Built` keeps every part of
the file as Python values, so that a test can change one of them and write a
file whose hashes are right and whose content is wrong.
"""

import hashlib
import json
import struct
from collections.abc import Sequence
from dataclasses import dataclass

from .arrow_out import ArrowKind, Cell, Col, Compression, stream_bytes
from .fly_sources import FlyData, MaleData, SourceFile

type J = bool | int | float | str | list[J] | dict[str, J] | None

MAGIC = b"DROSGRPH"
TAGS = ("row_ptr", "targets", "counts", "body_ids", "neurons", "units", "manifest")

TRANSMITTERS = (
    "acetylcholine",
    "gaba",
    "glutamate",
    "histamine",
    "dopamine",
    "serotonin",
    "octopamine",
)
SHIU = (1, -1, -1, 1, 1, 1, 1, 1)
CAUTIOUS = (1, -1, -1, -1, 0, 0, 0, 0)

ROLES = {
    "cb_sensory": "sensory",
    "ol_sensory": "sensory",
    "vnc_sensory": "sensory",
    "sensory_ascending": "sensory",
    "sensory_descending": "sensory",
    "cb_sensory_tbc": "sensory",
    "vnc_sensory_tbc": "sensory",
    "sensory_ascending_tbc": "sensory",
    "cb_motor": "motor",
    "vnc_motor": "motor",
    "descending_neuron": "descending",
    "descending_neuron_tbc": "descending",
    "ascending_neuron": "ascending",
}
# Arrow types that hold text. A graph file stores all of them as plain text.
TEXT_KINDS = ("string", "large_string", "dictionary")

UNIT_ANNOTATIONS = (
    "superclass",
    "class",
    "subclass",
    "entryNerve",
    "exitNerve",
    "flywireType",
    "mancType",
    "dimorphism",
    "fruDsx",
    "transmitter",
)


@dataclass(frozen=True)
class Policy:
    neurons: str = "superclass"
    min_contacts: int = 1
    self_connections: bool = True
    sign_name: str = "shiu"
    """`published`, or the name of a transmitter sign policy."""
    signs: tuple[int, ...] = SHIU
    """Signs of the seven transmitters and of `unknown`."""
    by_type: tuple[tuple[str, int], ...] = ()

    def json(self) -> dict[str, J]:
        sign: J = "published"
        if self.sign_name != "published":
            transmitter: dict[str, J] = {"name": self.sign_name}
            transmitter.update(zip((*TRANSMITTERS, "unknown"), self.signs, strict=True))
            # The format stores `by_type` sorted by cell type, whatever order it was given in.
            transmitter["by_type"] = dict(sorted(self.by_type))
            sign = {"transmitter": transmitter}
        return {
            "neurons": self.neurons,
            "min_contacts": self.min_contacts,
            "self_connections": self.self_connections,
            "sign": sign,
        }

    def sign_of(self, cell_type: str | None, transmitter: str) -> int:
        for name, sign in self.by_type:
            if name == cell_type:
                return sign
        if transmitter in {"unclear", "absent"}:
            return self.signs[7]
        return self.signs[TRANSMITTERS.index(transmitter)]


@dataclass
class Built:
    """Every part of a graph file, as Python values."""

    row_ptr: list[int]
    targets: list[int]
    counts: list[int]
    body_ids: list[int]
    neuron_table: list[Col]
    unit_table: list[Col]
    manifest: dict[str, J]
    compression: Compression | None = None
    """Compress the neuron table, which the format does not allow."""
    neuron_batches: int = 1

    def sections(self) -> list[tuple[str, bytes]]:
        return [
            ("row_ptr", struct.pack(f"<{len(self.row_ptr)}I", *self.row_ptr)),
            ("targets", struct.pack(f"<{len(self.targets)}I", *self.targets)),
            ("counts", struct.pack(f"<{len(self.counts)}h", *self.counts)),
            ("body_ids", struct.pack(f"<{len(self.body_ids)}Q", *self.body_ids)),
            ("neurons", stream_bytes(self.neuron_table, self.compression, self.neuron_batches)),
            ("units", stream_bytes(self.unit_table)),
            ("manifest", manifest_bytes(self.manifest)),
        ]

    def to_bytes(self) -> bytes:
        return assemble(self.sections(), len(self.body_ids), len(self.targets))

    def column(self, table: str, name: str) -> list[Cell]:
        """A column of the neuron or unit table as a list that the caller may change."""
        columns = self.neuron_table if table == "neurons" else self.unit_table
        for index, column in enumerate(columns):
            if column.name == name:
                values = list(column.values)
                columns[index] = Col(column.name, column.kind, values)
                return values
        raise KeyError(name)

    def seal(self) -> None:
        """Recompute the identity after the sources or the policy in the manifest changed."""
        self.manifest["identity"] = identity(self.manifest)


def assemble(sections: list[tuple[str, bytes]], neurons: int, edges: int) -> bytes:
    """Lay out a container: header, section table, header hash, aligned sections."""
    table_end = 64 + 64 * len(sections)
    position = table_end + 32
    table = b""
    body = b""
    for tag, content in sections:
        start = -(-position // 64) * 64
        body += b"\0" * (start - position) + content
        table += tag.encode("ascii").ljust(16, b"\0")
        table += struct.pack("<QQ", start, len(content)) + hashlib.sha256(content).digest()
        position = start + len(content)
    header = MAGIC + struct.pack("<IIQQQ", 1, len(sections), neurons, edges, position)
    header += b"\0" * 24 + table
    return header + hashlib.sha256(header).digest() + body


def manifest_bytes(manifest: dict[str, J], ascii_only: bool = False) -> bytes:
    """The manifest as stored. `ascii_only` escapes text outside ASCII, which the format forbids."""
    text = json.dumps(manifest, indent=2, ensure_ascii=ascii_only)
    return (text + "\n").encode("utf-8")


def rehash_header(data: bytes) -> bytes:
    """Recompute the header hash of a file whose header or section table was changed."""
    (count,) = struct.unpack_from("<I", data, 12)
    end = 64 + 64 * count
    return data[:end] + hashlib.sha256(data[:end]).digest() + data[end + 32 :]


def identity(manifest: dict[str, J], ascii_only: bool = False) -> str:
    sources = manifest["sources"]
    assert isinstance(sources, list)
    pairs: list[J] = [[entry["role"], entry["sha256"]] for entry in map(node, sources)]
    described: dict[str, J] = {
        "format_version": 1,
        "dataset": manifest["dataset"],
        "sources": pairs,
        "policy": manifest["policy"],
    }
    text = json.dumps(described, separators=(",", ":"), ensure_ascii=ascii_only)
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def node(value: J, *path: str | int) -> dict[str, J]:
    """The object at a path inside a JSON value, for a test to change."""
    for step in path:
        if isinstance(step, int):
            assert isinstance(value, list)
            value = value[step]
        else:
            assert isinstance(value, dict)
            value = value[step]
    assert isinstance(value, dict)
    return value


def bump(entry: dict[str, J], key: str, by: int = 1) -> None:
    """Add to an integer field of a JSON object."""
    value = entry[key]
    assert isinstance(value, int)
    entry[key] = value + by


def _manifest(
    dataset: str,
    files: list[SourceFile],
    policy: Policy,
    neurons: dict[str, J],
    edges: dict[str, J],
    sign_groups: list[J],
    roles: list[J],
) -> dict[str, J]:
    sources: list[J] = [
        {"role": file.role, "name": file.path.name, "bytes": file.size, "sha256": file.sha256}
        for file in files
    ]
    manifest: dict[str, J] = {
        "format_version": 1,
        "dataset": dataset,
        "builder": "test writer 0",
        "identity": "",
        "sources": sources,
        "policy": policy.json(),
        "neurons": neurons,
        "edges": edges,
        "sign_groups": sign_groups,
        "roles": roles,
    }
    manifest["identity"] = identity(manifest)
    return manifest


@dataclass
class _Tally:
    edges: int = 0
    contacts: int = 0

    def add(self, contacts: int) -> None:
        self.edges += 1
        self.contacts += contacts

    def json(self) -> dict[str, J]:
        return {"edges": self.edges, "contacts": self.contacts}


@dataclass
class _EdgeResult:
    row_ptr: list[int]
    targets: list[int]
    counts: list[int]
    account: dict[str, J]
    passing: list[_Tally]
    """Per neuron: the edges leaving it that pass every rule except `zero_sign`."""


def _apply_edge_rules(
    rows: Sequence[tuple[int | None, int | None, int, int]],
    neurons: int,
    policy: Policy,
    rules: tuple[str, ...],
    strict: bool,
) -> _EdgeResult:
    """Run rows of (source row, target row, contacts, sign) through the edge rules in order."""
    source = _Tally()
    removed = {rule: _Tally() for rule in rules}
    passing = [_Tally() for _ in range(neurons)]
    kept: dict[tuple[int, int], int] = {}
    for start, end, contacts, sign in rows:
        assert not strict or contacts >= 1, "a row has fewer than 1 contact"
        source.add(contacts)
        if start is None or end is None:
            removed["endpoint_not_kept"].add(contacts)
        elif start == end and not policy.self_connections:
            removed["self_connection"].add(contacts)
        elif contacts < policy.min_contacts:
            removed["below_min_contacts"].add(contacts)
        else:
            assert not strict or contacts <= 32767, "too many contacts"
            passing[start].add(contacts)
            if sign == 0:
                removed["zero_sign"].add(contacts)
            else:
                assert not strict or (start, end) not in kept, "an ordered pair is listed twice"
                kept[start, end] = sign * contacts
    pairs = sorted(kept)
    row_ptr = [0] * (neurons + 1)
    for start, _ in pairs:
        row_ptr[start + 1] += 1
    for index in range(neurons):
        row_ptr[index + 1] += row_ptr[index]
    counts = [kept[pair] for pair in pairs]
    positive = [count for count in counts if count > 0]
    negative = [-count for count in counts if count < 0]
    listed: list[J] = [{"rule": rule, **removed[rule].json()} for rule in rules]
    account: dict[str, J] = {
        "source": source.json(),
        "removed": listed,
        "kept": {"edges": len(counts), "contacts": sum(positive) + sum(negative)},
        "excitatory": {"edges": len(positive), "contacts": sum(positive)},
        "inhibitory": {"edges": len(negative), "contacts": sum(negative)},
        "max_contacts": max([*positive, *negative], default=0),
    }
    return _EdgeResult(row_ptr, [end for _, end in pairs], counts, account, passing)


def _side(soma: Cell, root: Cell) -> str:
    value = root if soma is None else soma
    return value if isinstance(value, str) and value in {"L", "R", "M"} else "U"


def _joined(values: list[Cell]) -> str | None:
    present = sorted({value.encode("utf-8") for value in values if isinstance(value, str)})
    return "|".join(value.decode("utf-8") for value in present) if present else None


def build_malecns(
    data: MaleData, policy: Policy, files: list[SourceFile], strict: bool = True
) -> Built:
    """Section 5 of the specification."""
    column, removal = {
        "superclass": ("superclass", "no_superclass"),
        "traced": ("status", "status_not_traced"),
        "typed": ("type", "no_type"),
    }[policy.neurons]
    kept = [
        row
        for row in data.annotations
        if (row[column] == "Traced" if policy.neurons == "traced" else row[column] is not None)
    ]
    kept.sort(key=lambda row: row["bodyId"] if isinstance(row["bodyId"], int) else 0)
    ids = [body for row in kept if isinstance(body := row["bodyId"], int)]
    row_of = {body: index for index, body in enumerate(ids)}

    listed = dict(data.transmitters)
    transmitter = [listed.get(body) or "absent" for body in ids]
    types = [name if isinstance(name := row["type"], str) else None for row in kept]
    sign = [policy.sign_of(name, nt) for name, nt in zip(types, transmitter, strict=True)]
    side = [_side(row["somaSide"], row["rootSide"]) for row in kept]
    role = [ROLES.get(name) if isinstance(name := row["superclass"], str) else None for row in kept]

    rows = [
        (row_of.get(pre), row_of.get(post), contacts, sign[row_of[pre]] if pre in row_of else 0)
        for pre, post, contacts in data.weights
    ]
    rules = ("endpoint_not_kept", "self_connection", "below_min_contacts", "zero_sign")
    edges = _apply_edge_rules(rows, len(ids), policy, rules, strict)

    # The annotation columns unchanged, except that all text becomes plain text.
    neuron_table = [
        Col(name, "string" if kind in TEXT_KINDS else kind, [row[name] for row in kept])
        for name, kind in data.columns
    ]
    neuron_table += [
        Col("side", "string", side),
        Col("role", "string", role),
        Col("transmitter", "string", transmitter),
        Col("sign", "int8", sign),
    ]

    members: dict[tuple[bytes, bytes, bytes], list[int]] = {}
    for index, (unit_role, name) in enumerate(zip(role, types, strict=True)):
        if unit_role is not None and name is not None:
            key = (unit_role.encode(), name.encode(), side[index].encode())
            members.setdefault(key, []).append(index)
    keys = sorted(members)
    unit_columns: dict[str, list[Cell]] = {
        "name": [f"{name.decode()}@{where.decode()}" for _, name, where in keys],
        "role": [unit_role.decode() for unit_role, _, _ in keys],
        "type": [name.decode() for _, name, _ in keys],
        "side": [where.decode() for _, _, where in keys],
        "count": [len(members[key]) for key in keys],
        "selector": [
            json.dumps(
                {"role": [unit_role.decode()], "side": [where.decode()], "type": [name.decode()]},
                separators=(",", ":"),
                ensure_ascii=False,
            )
            for unit_role, name, where in keys
        ],
    }
    # A unit column exists only for a neuron column that holds text.
    text_columns = {name for name, kind in data.columns if kind in TEXT_KINDS} | {"transmitter"}
    for name in UNIT_ANNOTATIONS:
        if name not in text_columns:
            continue
        values: list[Cell] = (
            list(transmitter) if name == "transmitter" else [row[name] for row in kept]
        )
        unit_columns[name] = [_joined([values[index] for index in members[key]]) for key in keys]
    kinds: dict[str, ArrowKind] = {"count": "uint32"}
    unit_table = [
        Col(name, kinds.get(name, "string"), values) for name, values in unit_columns.items()
    ]

    sign_groups: list[J] = []
    for label in (*TRANSMITTERS, "unclear", "absent"):
        for value in (-1, 0, 1):
            group = [
                index
                for index in range(len(ids))
                if transmitter[index] == label and sign[index] == value
            ]
            if group:
                sign_groups.append({
                    "label": label,
                    "sign": value,
                    "neurons": len(group),
                    "edges": sum(edges.passing[index].edges for index in group),
                    "contacts": sum(edges.passing[index].contacts for index in group),
                })
    roles: list[J] = []
    for name in ("ascending", "descending", "motor", "sensory"):
        with_role = [index for index in range(len(ids)) if role[index] == name]
        if not with_role:
            continue
        roles.append({
            "role": name,
            "neurons": len(with_role),
            "units": sum(1 for key in keys if key[0].decode() == name),
            "neurons_without_unit": sum(1 for index in with_role if types[index] is None),
        })

    for cell_type, _ in policy.by_type:
        assert not strict or cell_type in types, "by_type names a type no kept neuron has"
    neurons: dict[str, J] = {
        "source_rows": len(data.annotations),
        "removed": [{"rule": removal, "neurons": len(data.annotations) - len(ids)}],
        "kept": len(ids),
    }
    manifest = _manifest("malecns-test", files, policy, neurons, edges.account, sign_groups, roles)
    return Built(
        edges.row_ptr, edges.targets, edges.counts, ids, neuron_table, unit_table, manifest
    )


def build_flywire(
    data: FlyData, policy: Policy, files: list[SourceFile], strict: bool = True
) -> Built:
    """Section 6 of the specification."""
    assert policy.neurons == "listed" and policy.sign_name == "published"
    ids = sorted(body for body, _ in data.listed)
    row_of_index = [ids.index(body) for body, _ in data.listed]
    completed = dict(data.listed)

    outgoing: dict[int, set[int]] = {}
    for pre, _, _, sign in data.connectivity:
        outgoing.setdefault(row_of_index[pre], set()).add(sign)
    assert not strict or all(len(signs) == 1 for signs in outgoing.values())
    sign = [sum(outgoing.get(row, set())) for row in range(len(ids))]

    rows = [
        (row_of_index[pre], row_of_index[post], contacts, edge_sign)
        for pre, post, contacts, edge_sign in data.connectivity
    ]
    rules = ("self_connection", "below_min_contacts", "zero_sign")
    edges = _apply_edge_rules(rows, len(ids), policy, rules, strict)

    neuron_table = [
        Col("bodyId", "int64", ids),
        Col("Completed", "bool", [completed[body] for body in ids]),
        Col("sign", "int8", sign),
    ]
    unit_table = [
        Col(name, "uint32" if name == "count" else "string", [])
        for name in ("name", "role", "type", "side", "count", "selector")
    ]
    sign_groups: list[J] = []
    for label, value in (("inhibitory", -1), ("no_outputs", 0), ("excitatory", 1)):
        group = [row for row in range(len(ids)) if sign[row] == value]
        sign_groups.append({
            "label": label,
            "sign": value,
            "neurons": len(group),
            "edges": sum(edges.passing[row].edges for row in group),
            "contacts": sum(edges.passing[row].contacts for row in group),
        })
    neurons: dict[str, J] = {"source_rows": len(ids), "removed": [], "kept": len(ids)}
    manifest = _manifest("flywire-test", files, policy, neurons, edges.account, sign_groups, [])
    return Built(
        edges.row_ptr, edges.targets, edges.counts, ids, neuron_table, unit_table, manifest
    )
