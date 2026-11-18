"""The text a PDF carries, page by page."""

import itertools
import re
from pathlib import Path

import pypdfium2 as pdfium
from PIL.Image import Image


def page_texts(pdf: Path) -> list[str]:
    """The text layer of each page, in page order. A scanned page gives an empty string."""
    document = pdfium.PdfDocument(pdf)
    try:
        return [document[i].get_textpage().get_text_range() for i in range(len(document))]
    finally:
        document.close()


def page_picture(pdf: Path, number: int, scale: int = 3) -> Image:
    """A picture of page `number` (from 1), large enough to read a subscript."""
    document = pdfium.PdfDocument(pdf)
    try:
        return document[number - 1].render(scale=scale).to_pil()
    finally:
        document.close()


def joined(pages: list[str]) -> str:
    return "\n".join(pages)


_NUMBERED = re.compile(r"^(\d{1,5})(?: |$)")
# Numbers go missing where the PDF's text gives two or three lines as one, so the count may
# step forward by a few.
_GAP = 5


def without_line_numbers(text: str) -> str:
    r"""The text with the numbers of a line-numbered manuscript taken off the front of its lines.

    A preprint is often set with a number before every line, and the PDF's text has them in the
    flow ("held\ufffe27 out", "0.59–\n263 1.24"). They are taken off only if the text is such a
    manuscript: most lines start with a number, and each number is one more than the last or
    starts again at 1.
    """
    lines = text.split("\n")
    hits = [_NUMBERED.match(line) for line in lines]
    numbered = [(i, int(m.group(1))) for i, m in enumerate(hits) if m]
    # A line's number is one if it follows on from the numbered line before it or leads on to
    # the one after. Judged pair by pair, so that a stray number at the start of a line (a tick
    # of an axis, a page number) cannot put the count off for the rest of the paper.
    follows = [1 <= b[1] - a[1] <= _GAP for a, b in itertools.pairwise(numbered)]
    chained = {
        numbered[k][0]
        for k in range(len(numbered))
        if (k > 0 and follows[k - 1]) or (k < len(follows) and follows[k])
    }
    if len(numbered) < 0.5 * len(lines) or len(chained) < 0.8 * len(numbered):
        return text
    out = [
        line[m.end() :] if m and i in chained else line
        for i, (line, m) in enumerate(zip(lines, hits, strict=True))
    ]
    # A hyphenation mark stands before the number of the next line, on the same line.
    return re.sub(r"([\ufffe\u0002])\d{1,5} ", r"\1", "\n".join(out))


def without_number_lines(markdown: str) -> tuple[str, int]:
    """The Markdown without the runs of lines that hold only a line number, and how many went.

    The converter sets the margin numbers of a line-numbered manuscript down as paragraphs of
    their own. A run is five or more such lines, each one more than the last.
    """
    lines = markdown.split("\n")
    drop: set[int] = set()
    run: list[int] = []
    last = -1

    def close() -> None:
        if len(run) >= 5:
            drop.update(run)
        run.clear()

    for i, line in enumerate(lines):
        if not line.strip():
            continue
        if line.strip().isdigit() and (not run or int(line) == last + 1):
            run.append(i)
            last = int(line)
            continue
        close()
        if line.strip().isdigit():
            run.append(i)
            last = int(line)
    close()
    kept = [line for i, line in enumerate(lines) if i not in drop]
    return re.sub(r"\n{3,}", "\n\n", "\n".join(kept)).lstrip("\n"), len(drop)
