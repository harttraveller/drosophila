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
"""

import hashlib
import re
import zipfile
from pathlib import Path
from xml.etree import ElementTree

from .measure import repository

SOURCE = ".local/reference/2025malecns/supplemental_data/optic-column-type-assignments-v1.0.xlsx"
OUTPUT = "crates/drosophila-core/annotations/eye-columns-malecns-v1.0.csv"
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
