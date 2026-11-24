"""Writes the table of eye columns that the core carries for MaleCNS.

The source is a supplementary table of the MaleCNS release (Berg et al. 2025,
`optic-column-type-assignments-v1.0.xlsx` in the repository
`flyconnectome/2025malecns`): for each column of each medulla, the neurons the
authors assigned to it. A column of the medulla takes its input from one
ommatidium of the eye, so this is which photoreceptor sits behind which facet.

The output keeps one row per column: its side, its two hex coordinates, the
authors' label for the column, and the body IDs of its L1, R7 and R8 neurons
(empty where the authors found none). The core reads it in two ways: as the
lattice of the simulated eye, and as a column `eye_column` added to the neuron
table of a MaleCNS graph file when it is opened.

The spreadsheet is read with the standard library only, so that this needs no
dependency.

A second table says which column each neuron belongs to, for every neuron that
can be given one, from three sources of different standing:

- `dataset`: the two hex coordinates the dataset's own annotation table gives
  the neuron (`assignedOlHex1`, `assignedOlHex2`): the neurons of fifteen cell
  types of the lamina and medulla.
- `spreadsheet`: the R7 and R8 neurons of the supplementary table above.
- `contacts`: an outer photoreceptor (`R1-R6`), which neither source places.
  It is given the column that most of its contacts onto L1, L2, L3 and T1 go
  to, counted in the published graph file. This is the project's inference
  (`vault/design/outer photoreceptors.md`), not the dataset's statement.
"""

import hashlib
import math
import re
import zipfile
from collections import Counter
from pathlib import Path
from xml.etree import ElementTree

import numpy as np
import numpy.typing as npt
from pyarrow import feather

from .measure import graph_file, repository

type Ints = npt.NDArray[np.int64]
type Column = tuple[str, int, int]

SOURCE = ".local/reference/2025malecns/supplemental_data/optic-column-type-assignments-v1.0.xlsx"
OUTPUT = "crates/drosophila-core/annotations/eye-columns-malecns-v1.0.csv"
BY_NEURON = "crates/drosophila-core/annotations/optic-columns-malecns-v1.0.csv"
ANNOTATIONS = Path.home() / ".drosophila" / "body-annotations-male-cns-v1.0-minconf-0.5.feather"
ANCHORS = ("L1", "L2", "L3", "T1")
"""The cell types of the lamina that the dataset assigns to a column and that the
outer photoreceptors contact: a photoreceptor's column is read from them."""
SHEETS = {"Right OL": "R", "Left OL": "L"}
SPACE = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
RELATION = "{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id"
PACKAGE = "{http://schemas.openxmlformats.org/package/2006/relationships}Relationship"


def sheets(path: Path) -> dict[str, list[list[str]]]:
    """Every sheet of a spreadsheet as rows of cell text, by sheet name."""
    with zipfile.ZipFile(path) as book:

        def xml(name: str) -> ElementTree.Element:
            return ElementTree.fromstring(book.read(name))

        shared = [
            "".join(text.text or "" for text in item.iter(f"{{{SPACE['m']}}}t"))
            for item in xml("xl/sharedStrings.xml").findall("m:si", SPACE)
        ]
        targets = {
            relation.get("Id", ""): relation.get("Target", "")
            for relation in xml("xl/_rels/workbook.xml.rels").iter(PACKAGE)
        }
        out: dict[str, list[list[str]]] = {}
        for sheet in xml("xl/workbook.xml").findall("m:sheets/m:sheet", SPACE):
            rows: list[list[str]] = []
            target = targets[sheet.get(RELATION, "")]
            for row in xml(f"xl/{target}").findall("m:sheetData/m:row", SPACE):
                cells: dict[int, str] = {}
                for cell in row.findall("m:c", SPACE):
                    letters = re.match(r"[A-Z]+", cell.get("r", "A"))
                    index = 0
                    for letter in letters.group() if letters else "A":
                        index = index * 26 + ord(letter) - ord("A") + 1
                    value = cell.find("m:v", SPACE)
                    text = "" if value is None or value.text is None else value.text
                    if cell.get("t") == "s":
                        text = shared[int(text)]
                    cells[index - 1] = text
                rows.append([cells.get(index, "") for index in range(max(cells, default=-1) + 1)])
            out[sheet.get("name", "")] = rows
    return out


def body(text: str) -> str:
    """A body ID as the table gives it, or nothing where it gives -99."""
    number = int(float(text)) if text.strip() else -99
    return "" if number < 0 else str(number)


def run() -> None:
    source = repository() / SOURCE
    if not source.exists():
        raise SystemExit(
            f"{SOURCE} is not there: clone flyconnectome/2025malecns into .local/reference"
        )
    digest = hashlib.sha256(source.read_bytes()).hexdigest()
    lines = [
        "# The columns of the two medullas of the MaleCNS animal, and the L1, R7 and R8",
        "# neurons assigned to each. From Berg et al. 2025, supplementary table",
        f"# {source.name} (sha256 {digest}).",
        "# Written by `uv run validate columns`; do not edit by hand.",
        "side,hex1,hex2,column_type,L1,R7,R8",
    ]
    counts: dict[str, list[int]] = {}
    for name, side in SHEETS.items():
        rows = sheets(source)[name]
        header = rows[0]
        at = {title: header.index(title) for title in ("column", "L1", "R7", "R8", "column_type")}
        found = [0, 0, 0, 0]
        entries: list[tuple[int, int, str]] = []
        for row in rows[1:]:
            if not row or not row[at["column"]]:
                continue
            match = re.fullmatch(rf"ME_{side}_col_(\d+)_(\d+)", row[at["column"]])
            if match is None:
                raise SystemExit(f"{name}: a column called {row[at['column']]}")
            cells = [body(row[at[kind]]) for kind in ("L1", "R7", "R8")]
            found[0] += 1
            for index, cell in enumerate(cells):
                found[index + 1] += bool(cell)
            hex1, hex2 = int(match.group(1)), int(match.group(2))
            kind = row[at["column_type"]].strip()
            entries.append((hex1, hex2, f"{side},{hex1},{hex2},{kind},{','.join(cells)}"))
        lines.extend(line for _, _, line in sorted(entries))
        counts[side] = found
    output = repository() / OUTPUT
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join(lines) + "\n")
    for side, (columns, l1, r7, r8) in counts.items():
        print(f"{side}: {columns} columns; L1 in {l1}, R7 in {r7}, R8 in {r8}")
    print(f"{OUTPUT}: written from {SOURCE} (sha256 {digest[:16]})")
    by_neuron(source)


def by_neuron(spreadsheet: Path) -> None:
    """Writes the column of every neuron that can be given one."""
    if not ANNOTATIONS.exists():
        raise SystemExit(f"{ANNOTATIONS} is not there: it is part of the MaleCNS release")
    file = graph_file("malecns-v1.0")
    kinds = [value or "" for value in file.neuron_text("type")]
    sides = [value or "" for value in file.neuron_text("side")]
    row_of = {int(body): row for row, body in enumerate(file.body_ids())}
    column: dict[int, Column] = {}
    how: dict[int, str] = {}

    table = feather.read_table(
        ANNOTATIONS, columns=["bodyId", "assignedOlHex1", "assignedOlHex2"]
    ).to_pydict()
    for identity, hex1, hex2 in zip(
        table["bodyId"], table["assignedOlHex1"], table["assignedOlHex2"], strict=True
    ):
        row = row_of.get(int(identity))
        # A float that is not a number is the table's way of saying none.
        if row is None or hex1 is None or hex2 is None or math.isnan(hex1) or math.isnan(hex2):
            continue
        column[row] = (sides[row], int(hex1), int(hex2))
        how[row] = "dataset"

    differ = 0
    book = sheets(spreadsheet)
    for name, side in SHEETS.items():
        rows = book[name]
        at = {title: rows[0].index(title) for title in ("column", "L1", "R7", "R8")}
        for cells in rows[1:]:
            if not cells or not cells[at["column"]]:
                continue
            match = re.fullmatch(rf"ME_{side}_col_(\d+)_(\d+)", cells[at["column"]])
            if match is None:
                raise SystemExit(f"{name}: a column called {cells[at['column']]}")
            here = (side, int(match.group(1)), int(match.group(2)))
            for kind in ("L1", "R7", "R8"):
                text = body(cells[at[kind]])
                row = row_of.get(int(text)) if text else None
                if row is None:
                    continue
                if row in column:
                    differ += column[row] != here
                else:
                    column[row] = here
                    how[row] = "spreadsheet"
    print(f"neurons the two sources place differently: {differ}")

    stored = file.graph().arrays()
    offsets: Ints = np.frombuffer(stored[0], dtype="<u4").astype(np.int64)
    targets: Ints = np.frombuffer(stored[1], dtype="<u4").astype(np.int64)
    contacts: Ints = np.abs(np.frombuffer(stored[2], dtype="<i2").astype(np.int64))
    unplaced = 0
    for row, kind in enumerate(kinds):
        if kind != "R1-R6":
            continue
        votes: Counter[Column] = Counter()
        for edge in range(int(offsets[row]), int(offsets[row + 1])):
            target = int(targets[edge])
            if kinds[target] in ANCHORS and how.get(target) == "dataset":
                votes[column[target]] += int(contacts[edge])
        # The most contacts; of two columns with as many, the one that sorts first.
        best = min(votes.items(), key=lambda item: (-item[1], item[0]), default=None)
        if best is None or best[0][0] != sides[row]:
            unplaced += 1
            continue
        column[row] = best[0]
        how[row] = "contacts"

    digest = hashlib.sha256(ANNOTATIONS.read_bytes()).hexdigest()
    sheet = hashlib.sha256(spreadsheet.read_bytes()).hexdigest()
    lines = [
        "# The column of the medulla, and so of the lamina and of the eye, that a neuron of",
        "# the MaleCNS animal belongs to, for every neuron that can be given one. `how` says",
        "# on what ground: `dataset`, the hex coordinates of the dataset's annotation table",
        f"# ({ANNOTATIONS.name}, sha256 {digest});",
        f"# `spreadsheet`, the R7 and R8 of {spreadsheet.name}",
        f"# (sha256 {sheet}); `contacts`, an outer photoreceptor placed by",
        "# this project where most of its contacts onto L1, L2, L3 and T1 go, in the graph",
        f"# file {file.id}.",
        "# Written by `uv run validate columns`; do not edit by hand.",
        "body,side,hex1,hex2,how",
    ]
    bodies = file.body_ids()
    for row in sorted(column):
        side, hex1, hex2 = column[row]
        lines.append(f"{int(bodies[row])},{side},{hex1},{hex2},{how[row]}")
    output = repository() / BY_NEURON
    output.write_text("\n".join(lines) + "\n")
    grounds = Counter(how.values())
    print(
        f"{BY_NEURON}: {len(column)} neurons ("
        + ", ".join(f"{ground} {count}" for ground, count in sorted(grounds.items()))
        + f"); outer photoreceptors that could not be placed: {unplaced}"
    )
