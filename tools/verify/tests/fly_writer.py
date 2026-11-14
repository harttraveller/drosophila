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
# An effect as a sign policy writes it: 1, -1, 0 or the text `modulatory`.
type EffectValue = int | str

MAGIC = b"DROSGRPH"
VERSION = 2

TRANSMITTERS = (
    "acetylcholine",
    "gaba",
    "glutamate",
    "histamine",
    "dopamine",
    "serotonin",
    "octopamine",
)
SHIU: tuple[EffectValue, ...] = (1, -1, -1, 1, 1, 1, 1, 1)
CAUTIOUS: tuple[EffectValue, ...] = (1, -1, -1, -1, "modulatory", "modulatory", "modulatory", 0)

# The name of each effect, and the sign a neuron with that effect has.
EFFECT_NAMES: dict[EffectValue, str] = {
    1: "excitatory",
    -1: "inhibitory",
    "modulatory": "modulatory",
    0: "none",
}
SIGNS = {"excitatory": 1, "inhibitory": -1, "modulatory": 0, "none": 0}
# The order of the sign groups of one transmitter.
GROUP_EFFECTS = ("inhibitory", "none", "modulatory", "excitatory")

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
    signs: tuple[EffectValue, ...] = SHIU
    """Effects of the seven transmitters and of `unknown`."""
    by_type: tuple[tuple[str, EffectValue], ...] = ()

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

    def effect_of(self, cell_type: str | None, transmitter: str) -> str:
        """The name of the effect of a neuron with this cell type and transmitter."""
        for name, effect in self.by_type:
            if name == cell_type:
                return EFFECT_NAMES[effect]
        if transmitter in {"unclear", "absent"}:
            return EFFECT_NAMES[self.signs[7]]
        return EFFECT_NAMES[self.signs[TRANSMITTERS.index(transmitter)]]


@dataclass
class Built:
    """Every part of a graph file, as Python values."""

    row_ptr: list[int]
    targets: list[int]
    counts: list[int]
    mod_row_ptr: list[int]
    mod_targets: list[int]
    mod_counts: list[int]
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
            ("mod_row_ptr", struct.pack(f"<{len(self.mod_row_ptr)}I", *self.mod_row_ptr)),
            ("mod_targets", struct.pack(f"<{len(self.mod_targets)}I", *self.mod_targets)),
            ("mod_counts", struct.pack(f"<{len(self.mod_counts)}H", *self.mod_counts)),
            ("body_ids", struct.pack(f"<{len(self.body_ids)}Q", *self.body_ids)),
            ("neurons", stream_bytes(self.neuron_table, self.compression, self.neuron_batches)),
            ("units", stream_bytes(self.unit_table)),
            ("manifest", manifest_bytes(self.manifest)),
        ]

    def to_bytes(self) -> bytes:
        return self.pack(self.sections())

    def pack(self, sections: list[tuple[str, bytes]]) -> bytes:
        """A file of the given sections under a header with this graph's `N`, `E` and `M`."""
        return assemble(sections, len(self.body_ids), len(self.targets), len(self.mod_targets))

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


def assemble(
    sections: list[tuple[str, bytes]],
    neurons: int,
    edges: int,
    modulatory: int,
    version: int = VERSION,
) -> bytes:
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
    header = MAGIC + struct.pack("<IIQQQ", version, len(sections), neurons, edges, position)
    header += struct.pack("<Q", modulatory) + b"\0" * 16 + table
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
        "format_version": VERSION,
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
        "format_version": VERSION,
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
class _EdgeSet:
    """The edges of one set by ordered pair, and the arrays the file stores them as."""

    by_pair: dict[tuple[int, int], int]
    neurons: int

    @property
    def pairs(self) -> list[tuple[int, int]]:
        return sorted(self.by_pair)

    @property
    def row_ptr(self) -> list[int]:
        row_ptr = [0] * (self.neurons + 1)
        for start, _ in self.by_pair:
            row_ptr[start + 1] += 1
        for index in range(self.neurons):
            row_ptr[index + 1] += row_ptr[index]
        return row_ptr

    @property
    def targets(self) -> list[int]:
        return [end for _, end in self.pairs]

    @property
    def counts(self) -> list[int]:
        return [self.by_pair[pair] for pair in self.pairs]


@dataclass
class _EdgeResult:
    fast: _EdgeSet
    modulatory: _EdgeSet
    account: dict[str, J]
    passing: list[_Tally]
    """Per neuron: the edges leaving it that pass rules 1 to 3, whatever set they go to."""


def _apply_edge_rules(
    rows: Sequence[tuple[int | None, int | None, int, str]],
    neurons: int,
    policy: Policy,
    rules: tuple[str, ...],
    strict: bool,
) -> _EdgeResult:
    """Run rows of (source row, target row, contacts, effect) through the edge rules in order.

    The effect is that of the row's source neuron. What passes all four rules is
    a fast edge with a signed count, or a modulatory edge with a plain one.
    """
    source = _Tally()
    removed = {rule: _Tally() for rule in rules}
    passing = [_Tally() for _ in range(neurons)]
    fast: dict[tuple[int, int], int] = {}
    slow: dict[tuple[int, int], int] = {}
    for start, end, contacts, effect in rows:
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
            if effect == "none":
                removed["zero_sign"].add(contacts)
                continue
            listed = (start, end) in fast or (start, end) in slow
            assert not strict or not listed, "an ordered pair is listed twice"
            if effect == "modulatory":
                slow[start, end] = contacts
            else:
                fast[start, end] = SIGNS[effect] * contacts
    positive = [count for count in fast.values() if count > 0]
    negative = [-count for count in fast.values() if count < 0]
    listed_rules: list[J] = [{"rule": rule, **removed[rule].json()} for rule in rules]
    account: dict[str, J] = {
        "source": source.json(),
        "removed": listed_rules,
        "kept": {"edges": len(fast), "contacts": sum(positive) + sum(negative)},
        "excitatory": {"edges": len(positive), "contacts": sum(positive)},
        "inhibitory": {"edges": len(negative), "contacts": sum(negative)},
        "max_contacts": max([*positive, *negative], default=0),
        "modulatory": {"edges": len(slow), "contacts": sum(slow.values())},
    }
    return _EdgeResult(_EdgeSet(fast, neurons), _EdgeSet(slow, neurons), account, passing)


def _built(
    edges: _EdgeResult,
    ids: list[int],
    neuron_table: list[Col],
    unit_table: list[Col],
    manifest: dict[str, J],
) -> Built:
    return Built(
        row_ptr=edges.fast.row_ptr,
        targets=edges.fast.targets,
        counts=edges.fast.counts,
        mod_row_ptr=edges.modulatory.row_ptr,
        mod_targets=edges.modulatory.targets,
        mod_counts=edges.modulatory.counts,
        body_ids=ids,
        neuron_table=neuron_table,
        unit_table=unit_table,
        manifest=manifest,
    )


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
    effect = [policy.effect_of(name, nt) for name, nt in zip(types, transmitter, strict=True)]
    sign = [SIGNS[name] for name in effect]
    side = [_side(row["somaSide"], row["rootSide"]) for row in kept]
    role = [ROLES.get(name) if isinstance(name := row["superclass"], str) else None for row in kept]

    rows = [
        (
            row_of.get(pre),
            row_of.get(post),
            contacts,
            effect[row_of[pre]] if pre in row_of else "none",
        )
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
        Col("effect", "string", effect),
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
        for value in GROUP_EFFECTS:
            group = [
                index
                for index in range(len(ids))
                if transmitter[index] == label and effect[index] == value
            ]
            if group:
                sign_groups.append({
                    "label": label,
                    "sign": SIGNS[value],
                    "effect": value,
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
    return _built(edges, ids, neuron_table, unit_table, manifest)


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
        (row_of_index[pre], row_of_index[post], contacts, EFFECT_NAMES[edge_sign])
        for pre, post, contacts, edge_sign in data.connectivity
    ]
    rules = ("self_connection", "below_min_contacts", "zero_sign")
    edges = _apply_edge_rules(rows, len(ids), policy, rules, strict)

    neuron_table = [
        Col("bodyId", "int64", ids),
        Col("Completed", "bool", [completed[body] for body in ids]),
        Col("sign", "int8", sign),
        Col("effect", "string", [EFFECT_NAMES[value] for value in sign]),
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
            "effect": EFFECT_NAMES[value],
            "neurons": len(group),
            "edges": sum(edges.passing[row].edges for row in group),
            "contacts": sum(edges.passing[row].contacts for row in group),
        })
    neurons: dict[str, J] = {"source_rows": len(ids), "removed": [], "kept": len(ids)}
    manifest = _manifest("flywire-test", files, policy, neurons, edges.account, sign_groups, [])
    return _built(edges, ids, neuron_table, unit_table, manifest)
