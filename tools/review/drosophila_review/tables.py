"""Compare the tables of a transcription with the lines of the PDF it was made from.

The converter can run the cells of neighbouring rows together, drop a row, or merge a row into
its neighbour, and a reader of the Markdown cannot see it. A table row is taken as found if every
word of its cells stands, in the PDF's text, on one visual line, or on a few neighbouring lines
for a row whose cells wrap. What is listed is for a reader to settle against the page: a row not
found, and a line of the PDF inside a table's span that no row of the table accounts for.

The comparison reads the PDF's text, so it cannot see what that text itself has wrong (a sign a
font lost), and it lists harmless things too: a header whose cells wrap, the page's running text
beside a table, a name the text gives without its underscore.
"""

import re
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

import pypdfium2 as pdfium

_SPANS = (1, 2, 3, 4, 6)


@dataclass(frozen=True)
class Line:
    page: int
    text: str


@dataclass(frozen=True)
class RowNotFound:
    markdown_line: int
    row: str
    found: float
    """The share of the row's words on the nearest lines of the PDF."""
    page: int
    nearest: str


@dataclass(frozen=True)
class TableReport:
    markdown_line: int
    rows: int
    not_found: list[RowNotFound]
    unaccounted: list[Line]
    """Lines of the PDF inside the table's span that no row accounts for."""


def words(text: str) -> list[str]:
    text = text.replace("\ufffe", "-").replace("\u00ad", "-").replace("−", "-").replace("–", "-")
    text = re.sub(r"\\([_*|<>\[\]])", r"\1", text)
    text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
    return re.findall(r"[0-9A-Za-zα-ωΑ-Ωµμ±×°%]+(?:[.,][0-9]+)*", text)


def visual_lines(pdf: Path) -> list[Line]:
    """The text of each printed line, top to bottom, page by page."""
    document = pdfium.PdfDocument(pdf)
    lines: list[Line] = []
    try:
        for p in range(len(document)):
            textpage = document[p].get_textpage()
            boxes: dict[int, list[float]] = {}
            for i in range(textpage.count_chars()):
                if not textpage.get_text_range(i, 1).strip():
                    continue
                left, bottom, right, top = textpage.get_charbox(i)
                key = round(((bottom + top) / 2) / 3.0)
                box = boxes.setdefault(key, [left, bottom, right, top])
                box[0], box[1] = min(box[0], left), min(box[1], bottom)
                box[2], box[3] = max(box[2], right), max(box[3], top)
            merged: list[tuple[int, list[float]]] = []
            for key in sorted(boxes, reverse=True):
                if merged and abs(key - merged[-1][0]) <= 1:
                    last = merged[-1][1]
                    other = boxes[key]
                    last[0], last[1] = min(last[0], other[0]), min(last[1], other[1])
                    last[2], last[3] = max(last[2], other[2]), max(last[3], other[3])
                    merged[-1] = (key, last)
                else:
                    merged.append((key, list(boxes[key])))
            for _, (left, bottom, right, top) in merged:
                text = textpage.get_text_bounded(
                    left=left - 1, bottom=bottom - 0.5, right=right + 1, top=top + 0.5
                )
                text = re.sub(r"\s+", " ", text.replace("\ufffe", "-")).strip()
                if text:
                    lines.append(Line(p + 1, text))
    finally:
        document.close()
    return lines


def markdown_tables(markdown: str) -> list[list[tuple[int, str]]]:
    """Each pipe table as its rows (line number, text), the rule under the header left out."""
    tables: list[list[tuple[int, str]]] = []
    current: list[tuple[int, str]] = []
    for n, line in enumerate(markdown.split("\n"), 1):
        if line.startswith("|"):
            if not re.fullmatch(r"\|[-:| ]+\|", line):
                current.append((n, line))
        elif current:
            tables.append(current)
            current = []
    if current:
        tables.append(current)
    return tables


def compare(lines: list[Line], markdown: str) -> list[TableReport]:
    tokens = [Counter(words(line.text)) for line in lines]
    reports: list[TableReport] = []
    for table in markdown_tables(markdown):
        not_found: list[RowNotFound] = []
        used: set[int] = set()
        rows = 0
        for number, row in table:
            want = Counter(w for cell in row.strip().strip("|").split("|") for w in words(cell))
            if not want:
                continue
            rows += 1
            need = sum(want.values())
            best = (0.0, 0, -1, 1)
            for span in _SPANS:
                for j in range(len(lines) - span + 1):
                    if lines[j].page != lines[j + span - 1].page:
                        continue
                    have: Counter[str] = Counter()
                    for q in range(span):
                        have.update(tokens[j + q])
                    got = sum(min(count, have[w]) for w, count in want.items())
                    candidate = (got / need, got - sum(have.values()), j, span)
                    if candidate[:2] > best[:2]:
                        best = candidate
                if best[0] >= 1.0:
                    break
            share, _, at, span = best
            if share >= 1.0:
                used.update(range(at, at + span))
            else:
                near = " / ".join(line.text for line in lines[max(at, 0) : max(at, 0) + span])
                page = lines[at].page if at >= 0 else 0
                not_found.append(RowNotFound(number, row, share, page, near))
        unaccounted: list[Line] = []
        if used:
            for j in range(min(used), max(used) + 1):
                if j in used or sum(tokens[j].values()) < 2:
                    continue
                if not re.search(r"Table|continued|Supplementary|Fig", lines[j].text):
                    unaccounted.append(lines[j])
        reports.append(TableReport(table[0][0], rows, not_found, unaccounted))
    return reports
