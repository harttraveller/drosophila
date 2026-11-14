"""Tiny synthetic source tables, shaped like the published ones.

The MaleCNS set has, among others: a neuron without superclass, edges to and
from dropped neurons, a self-connection, a neuron with no transmitter row, a
transmitter row with a missing value, an `unclear` transmitter, sides taken
from `somaSide` and from `rootSide`, a typed sensory unit of two neurons and an
untyped sensory neuron, and two dopamine neurons of different cell types, so
that a `by_type` entry can give one transmitter two effects. Neuron 70 has an
edge for each of the first three edge rules to remove. Neither set is stored
in identifier order.
"""

import hashlib
from dataclasses import dataclass, field
from pathlib import Path

from .arrow_out import ArrowKind, Cell, Col, write_feather, write_parquet

type Row = dict[str, Cell]

# The annotation columns, in file order. `statusLabel` is stored with a dictionary
# and `instance` with 64-bit offsets; a graph file stores both as plain text.
ANNOTATION_COLUMNS: tuple[tuple[str, ArrowKind], ...] = (
    ("group", "double"),
    ("bodyId", "int64"),
    ("type", "string"),
    ("instance", "large_string"),
    ("superclass", "string"),
    ("class", "string"),
    ("subclass", "string"),
    ("somaSide", "string"),
    ("rootSide", "string"),
    ("statusLabel", "dictionary"),
    ("somaLocation", "list<int64>"),
    ("entryNerve", "string"),
    ("exitNerve", "string"),
    ("flywireType", "string"),
    ("mancType", "string"),
    ("dimorphism", "string"),
    ("fruDsx", "string"),
    ("status", "string"),
)

CONNECTIVITY_COLUMNS = (
    "Presynaptic_ID",
    "Postsynaptic_ID",
    "Presynaptic_Index",
    "Postsynaptic_Index",
    "Connectivity",
    "Excitatory",
    "Excitatory x Connectivity",
    "__index_level_0__",
)


def _annotation(body: int, **values: Cell) -> Row:
    row: Row = {name: None for name, _ in ANNOTATION_COLUMNS}
    row["bodyId"] = body
    row["instance"] = f"n{body}"
    row["status"] = "Traced"
    row["statusLabel"] = "Roughly traced"
    row.update(values)
    return row


def _annotations() -> list[Row]:
    return [
        _annotation(41, superclass="ol_intrinsic", somaSide="L", group=41.0),
        _annotation(
            10,
            type="DNa02",
            superclass="descending_neuron",
            somaSide="R",
            flywireType="DNa02",
            somaLocation=[1, 2, 3],
            group=10.0,
        ),
        _annotation(
            11,
            type="DNa02",
            superclass="descending_neuron",
            somaSide="L",
            rootSide="R",
            flywireType="DNa02",
            dimorphism="sexually dimorphic",
            somaLocation=[],
        ),
        # A typed sensory unit of two neurons, with its side from rootSide.
        _annotation(
            20,
            type="LB3c",
            superclass="cb_sensory",
            rootSide="L",
            entryNerve="LabN",
            subclass="gustatory",
            **{"class": "taste"},
        ),
        _annotation(
            21,
            type="LB3c",
            superclass="cb_sensory",
            rootSide="L",
            entryNerve="PhN",
            subclass="gustatory",
            statusLabel="Sensory Anchor",
            status="Anchor",
        ),
        # An untyped sensory neuron: it has a role but belongs to no unit.
        _annotation(22, superclass="vnc_sensory", rootSide="unknown", entryNerve="LabN"),
        _annotation(
            30, type="MN1", superclass="vnc_motor", somaSide="M", exitNerve="ProLN", mancType="MN1"
        ),
        _annotation(31, type="AN1", superclass="ascending_neuron", fruDsx="fru"),
        _annotation(40, type="KC", superclass="cb_intrinsic", somaSide="R", status="Unimportant"),
        _annotation(60, type="OA1", superclass="cb_intrinsic", somaSide="L", statusLabel=None),
        _annotation(70, type="PPL1", superclass="cb_intrinsic", somaSide="R"),
        # Neurons without superclass.
        _annotation(50, type="X1", somaSide="R"),
        _annotation(51, status=None, statusLabel=None),
    ]


def _transmitters() -> list[tuple[int, str | None]]:
    """One row per body. Body 21 has no row, body 41 has a row without a value."""
    return [
        (999, "unclear"),
        (10, "acetylcholine"),
        (11, "acetylcholine"),
        (20, "unclear"),
        (22, "histamine"),
        (30, "glutamate"),
        (31, "gaba"),
        (40, "dopamine"),
        (41, None),
        (50, "serotonin"),
        (60, "octopamine"),
        (70, "dopamine"),
        (7, "gaba"),
    ]


def _weights() -> list[tuple[int, int, int]]:
    return [
        (31, 40, 9),
        (10, 11, 5),
        (11, 10, 3),
        (10, 10, 2),  # A self-connection.
        (20, 30, 4),
        (21, 30, 1),
        (22, 30, 7),
        (30, 31, 2),
        (40, 41, 1),
        (41, 10, 6),
        (10, 50, 8),  # To a neuron without superclass.
        (50, 10, 2),
        (50, 51, 3),
        (999, 10, 1),  # From a body the annotations do not list.
        (60, 20, 2),
        (20, 60, 1),
        (30, 10, 1),
        (10, 30, 300),
        (40, 70, 6),
        (70, 10, 4),
        (70, 70, 2),  # A self-connection.
        (70, 50, 3),  # To a neuron without superclass.
        (70, 30, 1),
    ]


@dataclass
class MaleData:
    columns: tuple[tuple[str, ArrowKind], ...] = ANNOTATION_COLUMNS
    annotations: list[Row] = field(default_factory=_annotations)
    transmitters: list[tuple[int, str | None]] = field(default_factory=_transmitters)
    weights: list[tuple[int, int, int]] = field(default_factory=_weights)
    missing: set[int] = field(default_factory=set[int])
    """Rows of the weights whose `weight` is written as a missing value."""


def _listed() -> list[tuple[int, bool]]:
    return [(300, True), (100, True), (200, False), (400, True), (500, True)]


def _connectivity() -> list[tuple[int, int, int, int]]:
    """Rows of (presynaptic index, postsynaptic index, contacts, sign).

    Index 0 (300) and 1 (100) excite, index 2 (200) inhibits, index 3 (400) has
    no outputs, and index 4 (500) has only a self-connection.
    """
    return [
        (1, 0, 4, 1),
        (2, 1, 7, -1),
        (0, 2, 1, 1),
        (1, 3, 2, 1),
        (4, 4, 3, -1),
        (2, 0, 1, -1),
        (0, 0, 5, 1),
        (1, 2, 40, 1),
    ]


@dataclass
class FlyData:
    listed: list[tuple[int, bool]] = field(default_factory=_listed)
    connectivity: list[tuple[int, int, int, int]] = field(default_factory=_connectivity)
    missing: set[int] = field(default_factory=set[int])
    """Rows whose `Connectivity` is written as a missing value."""
    products: dict[int, int] = field(default_factory=dict[int, int])
    """Rows whose `Excitatory x Connectivity` is written as this instead of the product."""


@dataclass(frozen=True)
class SourceFile:
    role: str
    path: Path

    @property
    def size(self) -> int:
        return self.path.stat().st_size

    @property
    def sha256(self) -> str:
        return hashlib.sha256(self.path.read_bytes()).hexdigest()


def write_malecns(data: MaleData, directory: Path) -> list[SourceFile]:
    """Write the three MaleCNS source files. Returned in the manifest's order."""
    weights = directory / "connectome-weights-test.feather"
    annotations = directory / "body-annotations-test.feather"
    transmitters = directory / "body-neurotransmitters-test.feather"
    write_feather(
        weights,
        [
            Col("body_pre", "int64", [row[0] for row in data.weights]),
            Col("body_post", "int64", [row[1] for row in data.weights]),
            Col(
                "weight",
                "int64",
                [
                    None if index in data.missing else row[2]
                    for index, row in enumerate(data.weights)
                ],
            ),
        ],
    )
    write_feather(
        annotations,
        [Col(name, kind, [row[name] for row in data.annotations]) for name, kind in data.columns],
    )
    write_feather(
        transmitters,
        [
            Col("body", "int64", [row[0] for row in data.transmitters]),
            Col("cell_type", "string", [None for _ in data.transmitters]),
            Col("consensus_nt", "string", [row[1] for row in data.transmitters]),
        ],
    )
    return [
        SourceFile("weights", weights),
        SourceFile("annotations", annotations),
        SourceFile("transmitters", transmitters),
    ]


def write_flywire(data: FlyData, directory: Path) -> list[SourceFile]:
    """Write the two FlyWire source files. Returned in the manifest's order."""
    neurons = directory / "Completeness_test.csv"
    connectivity = directory / "Connectivity_test.parquet"
    lines = [",Completed", *(f"{body},{completed}" for body, completed in data.listed)]
    neurons.write_text("\n".join(lines) + "\n", encoding="utf-8")
    ids = [body for body, _ in data.listed]
    rows = data.connectivity
    columns: list[list[int | None]] = [
        [ids[pre] for pre, _, _, _ in rows],
        [ids[post] for _, post, _, _ in rows],
        [pre for pre, _, _, _ in rows],
        [post for _, post, _, _ in rows],
        [
            None if index in data.missing else contacts
            for index, (_, _, contacts, _) in enumerate(rows)
        ],
        [sign for _, _, _, sign in rows],
        [
            data.products.get(index, contacts * sign)
            for index, (_, _, contacts, sign) in enumerate(rows)
        ],
        list(range(len(rows))),
    ]
    write_parquet(
        connectivity,
        [Col(name, "int64", values) for name, values in zip(CONNECTIVITY_COLUMNS, columns)],
    )
    return [SourceFile("neurons", neurons), SourceFile("connectivity", connectivity)]
