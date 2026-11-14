"""The manifest of section 8 of the specification."""

import hashlib
import json
from dataclasses import dataclass

from drosophila_verify import jsonshape
from drosophila_verify.jsonshape import Json, Malformed
from drosophila_verify.kinds import DatasetKind
from drosophila_verify.policy import Policy, built_in_problems, order_problems, parse_policy

FORMAT_VERSION = 2

# The fields of the manifest, in order.
FIELDS = (
    "format_version",
    "dataset",
    "builder",
    "identity",
    "sources",
    "policy",
    "neurons",
    "edges",
    "sign_groups",
    "roles",
)

# The fields of one entry of `sources`, in order.
SOURCE_FIELDS = ("role", "name", "bytes", "sha256")

# The role of each source file, in the order the manifest lists them.
SOURCE_ROLES: dict[DatasetKind, tuple[str, ...]] = {
    "malecns": ("weights", "annotations", "transmitters"),
    "flywire": ("neurons", "connectivity"),
}


@dataclass(frozen=True)
class Source:
    role: str
    name: str
    size: int
    sha256: str


@dataclass(frozen=True)
class Manifest:
    raw: dict[str, Json]
    dataset: str
    kind: DatasetKind
    identity: str
    sources: tuple[Source, ...]
    policy: Policy

    def source(self, role: str) -> Source:
        for source in self.sources:
            if source.role == role:
                return source
        raise Malformed(f"the manifest has no source with the role {role}")


def parse_manifest(data: bytes) -> Manifest:
    """Read the parts of the manifest that every later check depends on."""
    try:
        value = jsonshape.parse(data.decode("utf-8"))
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise Malformed(f"the manifest is not UTF-8 JSON: {error}") from error
    raw = jsonshape.obj(value, "the manifest")
    jsonshape.require_keys(raw, FIELDS, "the manifest")
    dataset = jsonshape.text(raw["dataset"], "dataset")
    kind = _kind(dataset)
    sources = tuple(
        _source(entry, f"sources[{index}]")
        for index, entry in enumerate(jsonshape.items(raw["sources"], "sources"))
    )
    roles = tuple(source.role for source in sources)
    if roles != SOURCE_ROLES[kind]:
        raise Malformed(f"the source roles are {list(roles)}, expected {list(SOURCE_ROLES[kind])}")
    return Manifest(
        raw=raw,
        dataset=dataset,
        kind=kind,
        identity=jsonshape.text(raw["identity"], "identity"),
        sources=sources,
        policy=parse_policy(raw["policy"]),
    )


def expected_identity(manifest: Manifest) -> str:
    """The identity as section 8 defines it, from the manifest's own fields."""
    sources: list[Json] = [[source.role, source.sha256] for source in manifest.sources]
    described: dict[str, Json] = {
        "format_version": FORMAT_VERSION,
        "dataset": manifest.dataset,
        "sources": sources,
        "policy": manifest.raw["policy"],
    }
    return hashlib.sha256(jsonshape.compact(described).encode("utf-8")).hexdigest()


@dataclass(frozen=True)
class GraphTotals:
    """What the stored graph holds, for the manifest to be checked against."""

    neurons: int
    edges: int
    """The number of fast edges."""
    contacts: int
    modulatory_edges: int
    modulatory_contacts: int


def manifest_problems(data: bytes, manifest: Manifest, graph: GraphTotals) -> list[str]:
    """The form of the manifest, and the checks a loader makes on it (section 3, item 9)."""
    raw = manifest.raw
    problems: list[str] = []
    if tuple(raw) != FIELDS:
        problems.append(f"the fields are in the order {list(raw)}, expected {list(FIELDS)}")
    if raw["format_version"] != FORMAT_VERSION or isinstance(raw["format_version"], bool):
        problems.append(
            f"format_version is {jsonshape.compact(raw['format_version'])}, "
            f"expected {FORMAT_VERSION}"
        )
    if not isinstance(raw["builder"], str):
        problems.append("builder is not text")
    if jsonshape.indented(raw).encode("utf-8") != data:
        problems.append(
            "the manifest is not stored as section 8 says: indented by two spaces, "
            "a final newline, and no escapes beyond those JSON requires"
        )
    for index, entry in enumerate(jsonshape.items(raw["sources"], "sources")):
        fields = jsonshape.obj(entry, f"sources[{index}]")
        if tuple(fields) != SOURCE_FIELDS:
            problems.append(f"sources[{index}] has its fields in the order {list(fields)}")
    problems += order_problems(raw["policy"])
    problems += built_in_problems(manifest.policy)

    kept_neurons = _number(raw["neurons"], ("kept",), "neurons")
    if kept_neurons != graph.neurons:
        problems.append(f"neurons.kept is {kept_neurons}, the graph has {graph.neurons} neurons")
    account = jsonshape.obj(raw["edges"], "edges")
    totals = (
        ("edges", graph.edges, graph.modulatory_edges),
        ("contacts", graph.contacts, graph.modulatory_contacts),
    )
    for field, fast_total, modulatory_total in totals:
        kept = _number(account, ("kept", field), "edges")
        if kept != fast_total:
            problems.append(f"edges.kept.{field} is {kept}, the fast edges have {fast_total}")
        modulatory = _number(account, ("modulatory", field), "edges")
        if modulatory != modulatory_total:
            problems.append(
                f"edges.modulatory.{field} is {modulatory}, "
                f"the modulatory edges have {modulatory_total}"
            )
        source = _number(account, ("source", field), "edges")
        removed = sum(
            _number(entry, (field,), f"edges.removed[{index}]")
            for index, entry in enumerate(
                jsonshape.items(jsonshape.member(account, "removed", "edges"), "edges.removed")
            )
        )
        if source != kept + modulatory + removed:
            problems.append(
                f"the edge account does not balance in {field}: source {source}, "
                f"kept {kept} plus modulatory {modulatory} plus removed {removed}"
            )
    return problems


def _kind(dataset: str) -> DatasetKind:
    if dataset.startswith("malecns-"):
        return "malecns"
    if dataset.startswith("flywire-"):
        return "flywire"
    raise Malformed(f"the dataset {dataset!r} is neither a MaleCNS nor a FlyWire dataset")


def _source(value: Json, where: str) -> Source:
    fields = jsonshape.obj(value, where)
    jsonshape.require_keys(fields, SOURCE_FIELDS, where)
    return Source(
        role=jsonshape.text(fields["role"], f"{where}.role"),
        name=jsonshape.text(fields["name"], f"{where}.name"),
        size=jsonshape.integer(fields["bytes"], f"{where}.bytes"),
        sha256=jsonshape.text(fields["sha256"], f"{where}.sha256"),
    )


def _number(value: Json, path: tuple[str, ...], where: str) -> int:
    """An integer at a path of object fields."""
    for key in path:
        value = jsonshape.member(jsonshape.obj(value, where), key, where)
        where = f"{where}.{key}"
    return jsonshape.integer(value, where)
