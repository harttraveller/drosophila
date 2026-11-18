"""Write what a dataset says of a cell type into the type's note: `uv run vault cell-type`.

The facts come from the MaleCNS tables the project builds its graph from (`~/.drosophila`), read
here and not typed by hand: how many neurons carry the type's name, and the values the annotation
table gives them, column by column, with how many neurons have each. A type's note is made if it
is not there. Only the section `## In the connectome` is written; the rest of the note is left.
"""

from collections import Counter
from pathlib import Path
from typing import Protocol

from pyarrow import feather

from drosophila_vault.notes import section

DATASET = "MaleCNS v1.0"
ANNOTATIONS = "body-annotations-male-cns-v1.0-minconf-0.5.feather"
TRANSMITTERS = "body-neurotransmitters-male-cns-v1.0.feather"
# The annotation table's columns that say something of a type, in the order they are written.
COLUMNS = [
    "superclass", "class", "subclass", "somaSide", "rootSide", "somaNeuromere", "entryNerve",
    "exitNerve", "receptorType", "dimorphism", "fruDsx", "synonyms", "flywireType",
    "hemibrainType", "mancType",
]  # fmt: skip
TITLE = "In the connectome"
HEAD = "<!-- Written by `uv run vault cell-type` from the dataset's tables. Not edited by hand. -->"
REST = """
## What the sources say

Not yet written.

## In the project

Not yet written.
"""


class _Column(Protocol):
    def to_pylist(self) -> list[object]: ...


class _Table(Protocol):
    @property
    def column_names(self) -> list[str]: ...
    def column(self, name: str) -> _Column: ...


def read(path: Path, columns: list[str]) -> dict[str, list[object]]:
    """The named columns of a Feather file that it has, as plain lists."""
    table: _Table = feather.read_table(path, memory_map=True)
    wanted = [name for name in columns if name in table.column_names]
    return {name: table.column(name).to_pylist() for name in wanted}


def _counted(values: list[object]) -> str:
    counts = Counter("none" if value is None else str(value) for value in values)
    ordered = sorted(counts.items(), key=lambda item: (item[0] == "none", -item[1], item[0]))
    return ", ".join(f"{value} ({count})" for value, count in ordered)


def facts(sources: Path, names: list[str]) -> dict[str, list[str]]:
    """For each type that the table has, the lines of its section."""
    annotations = read(sources / ANNOTATIONS, ["bodyId", "type", *COLUMNS])
    rows: dict[str, list[int]] = {name: [] for name in names}
    for row, name in enumerate(annotations["type"]):
        if isinstance(name, str) and name in rows:
            rows[name].append(row)
    bodies = {annotations["bodyId"][row]: name for name, found in rows.items() for row in found}
    transmitters = read(
        sources / TRANSMITTERS, ["body", "celltype_predicted_nt", "predicted_nt", "consensus_nt"]
    )
    predicted: dict[str, dict[str, list[object]]] = {name: {} for name in names}
    for row, body in enumerate(transmitters.get("body", [])):
        name = bodies.get(body)
        if name is not None:
            for column in ("celltype_predicted_nt", "predicted_nt", "consensus_nt"):
                predicted[name].setdefault(column, []).append(transmitters[column][row])
    out: dict[str, list[str]] = {}
    for name, found in rows.items():
        if not found:
            continue
        lines = [
            f"- Dataset: {DATASET} (`{ANNOTATIONS}`).",
            f"- Neurons of this type: {len(found)}.",
        ]
        for column in COLUMNS:
            values = [annotations[column][row] for row in found] if column in annotations else []
            if any(value is not None for value in values):
                lines.append(f"- `{column}`: {_counted(values)}.")
        said = {
            "celltype_predicted_nt": "Transmitter predicted for the type",
            "predicted_nt": "Transmitter predicted neuron by neuron",
            "consensus_nt": "Transmitter the table settles on",
        }
        for column, words in said.items():
            values = predicted[name].get(column, [])
            if values:
                lines.append(f"- {words} (`{column}`): {_counted(values)}.")
        out[name] = lines
    return out


def write(folder: Path, name: str, lines: list[str]) -> Path:
    """Put the section into the type's note, making the note if it is not there."""
    path = folder / f"{name}.md"
    text = "\n".join([f"## {TITLE}", "", HEAD, "", *lines])
    if not path.is_file():
        folder.mkdir(parents=True, exist_ok=True)
        path.write_text(f"---\nkind: cell-type\n---\n{text}\n{REST}", encoding="utf-8")
        return path
    old = path.read_text(encoding="utf-8").rstrip("\n")
    span = section(old, TITLE)
    rows = old.split("\n")
    if span is None:
        new = "\n".join([*rows, "", text])
    else:
        new = "\n".join([*rows[: span[0]], text, "", *rows[span[1] :]])
    path.write_text(new.rstrip("\n") + "\n", encoding="utf-8")
    return path


def type_names(sources: Path) -> set[str]:
    """Every type the dataset's annotation table names."""
    return {name for name in read(sources / ANNOTATIONS, ["type"])["type"] if isinstance(name, str)}
