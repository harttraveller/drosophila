"""Transcribe an article for the literature review and check the result: `uv run transcribe`.

    transcribe pdf PAPER.pdf      write PAPER.md beside the PDF, repair it, and report
    transcribe jats ARTICLE.xml   write ARTICLE.md beside the XML, formulas as LaTeX, and report
    transcribe check PAPER.pdf    report on the PAPER.md that is already there
    transcribe tex MAIN.tex       write MAIN.md beside the LaTeX source (--out for another place)
    transcribe tables PAPER.pdf   compare the tables of PAPER.md with the lines of the PDF
    transcribe doc FILE.docx      write FILE.md beside a Word document (a supplementary file)
    transcribe page PAPER.pdf     write pictures of pages, to read a place on the page itself:
                                  --page N (may be repeated), or --find "some words" for every
                                  page whose text has them; --out DIR (default PAPER_pages/)

A PDF is converted by docling's standard pipeline without OCR, which takes the PDF's own text:
use it only for a PDF that has a text layer. The repair puts back the dashes the converter drops
at a line end. The report then says what a reader still has to settle against the pages:
formulas left out, and the signs of a maths font that the PDF's text gives wrongly. The checks
compare the Markdown with the PDF's text, so they cannot see what that text itself has wrong.

A JATS file (for instance the full text Europe PMC serves for an open-access article) carries
its formulas as MathML, and nothing of the above applies to it.

A LaTeX source (arXiv serves one for most of its papers) carries the authors' own maths and
tables. It is converted by pandoc, which reads it as text and runs nothing of it; give each
bibliography file with --bbl FILE, or --bbl FILE:S for one whose numbers carry a prefix.

`tables` lists, for each table of the Markdown, the rows whose words are not together on a line
of the PDF, and lines of the PDF inside the table that no row accounts for: a list of places to
look at on the page, which includes harmless ones (a cell that wraps, a header).

The exit code is 0 unless the conversion itself failed: what the report lists is for a reader,
not a failed check.
"""

import argparse
import inspect
import os
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

import latex2mathml.exceptions
from latex2mathml.converter import convert as parse_latex

from drosophila_review import checks, dashes, jats, tables, tex, textlayer

# The parser's errors have no common base class of their own.
_PARSE_ERRORS: tuple[type[Exception], ...] = (
    *(
        c
        for _, c in inspect.getmembers(latex2mathml.exceptions, inspect.isclass)
        if issubclass(c, Exception)
    ),
    IndexError,
    KeyError,
    ValueError,
)


def _docling(source: Path, *options: str) -> None:
    """Convert `source` to Markdown beside it.

    docling writes the links to its image files relative to the folder it runs in and to the
    output folder it is given, so it is run in the file's own folder with "." as the output.
    """
    program = shutil.which("docling")
    if program is None:
        raise SystemExit("transcribe: docling is not installed in this environment")
    done = subprocess.run(
        [program, "convert", *options, "--to", "md", source.name, "--output", "."],
        cwd=source.parent,
        capture_output=True,
        text=True,
        check=False,
    )
    if done.returncode != 0 or not source.with_suffix(".md").is_file():
        raise SystemExit(f"transcribe: docling failed on {source}\n{done.stderr[-2000:]}")


def _show(title: str, items: list[str], limit: int = 12) -> None:
    print(f"{title}: {len(items)}")
    for item in items[:limit]:
        print(f"    {item}")
    if len(items) > limit:
        print(f"    … and {len(items) - limit} more")


def _maths_that_does_not_parse(markdown: str) -> list[str]:
    bad: list[str] = []
    for displayed, inline in re.findall(r"\$\$(.+?)\$\$|\$([^$\n]+?)\$", markdown):
        formula = re.sub(r"\\tag\{[^}]*\}", "", displayed or inline)
        try:
            parse_latex(formula)
        except _PARSE_ERRORS:
            bad.append(formula[:120])
    return bad


def report(pdf: Path, markdown: str) -> None:
    pages = textlayer.page_texts(pdf)
    text = textlayer.without_line_numbers(textlayer.joined(pages))
    empty = [str(i + 1) for i, page in enumerate(pages) if len(page.strip()) < 50]
    print(
        f"pages: {len(pages)}; characters of text: {len(text)}; lines of Markdown: {markdown.count(chr(10)) + 1}"
    )
    if empty:
        print(f"pages with almost no text (pictures, or a scan): {', '.join(empty)}")
    _show(
        "numbers in the Markdown that the PDF's text lacks", checks.numbers_absent(text, markdown)
    )
    _show("lines of the PDF's text that the Markdown lacks", checks.lines_missing(text, markdown))
    _show(
        "characters in the PDF's text that stand for nothing (a lost sign)",
        checks.unreadable_in_pdf(text),
    )
    found = checks.suspects(markdown)
    print(f"places to settle against the page: {found.total()}")
    print(f"    formulas left out by the converter: {found.formulas_left_out}")
    _show(
        "    a colon between digits (a decimal point, in a misread maths font)",
        found.colon_between_digits,
    )
    _show("    an overline run or a root sign", found.overline_or_root)
    _show("    a power of ten on the line", found.power_of_ten)
    _show(
        "    an equals sign tight between symbols (a slash, in a misread maths font)",
        found.equals_between_letters,
    )
    _show(
        "    a semicolon inside brackets (a comma, in a misread maths font)",
        found.semicolon_in_brackets,
    )
    _show(
        "    a character that stands for nothing (a minus sign or a tilde, lost)",
        found.lost_character,
    )
    _show(
        "    a 3 between a number and a power of ten (a multiplication sign)", found.three_for_times
    )
    _show(
        "    a unit written with m or U (a mu or an omega, in a misread symbol font)",
        found.unit_with_m_or_u,
    )
    _show(
        "    a ligature or sign of a LaTeX font given as an arrow or a pencil (ff, ffl, ×)",
        found.tex_font_symbol,
    )
    _show("maths that does not parse as LaTeX", _maths_that_does_not_parse(markdown))


def transcribe_pdf(pdf: Path) -> None:
    out = pdf.with_suffix(".md")
    _docling(pdf, "--pipeline", "standard", "--no-ocr", "--image-export-mode", "referenced")
    text = textlayer.without_line_numbers(textlayer.joined(textlayer.page_texts(pdf)))
    markdown, numbers = textlayer.without_number_lines(out.read_text())
    markdown, restored = dashes.restore(text, markdown)
    out.write_text(markdown)
    print(f"wrote {out}")
    if numbers:
        print(f"lines holding only a line number of the manuscript, taken out: {numbers}")
    _show(
        "dashes put back", [f"{r.joined} -> {r.restored} ({r.times})" for r in restored], limit=60
    )
    report(pdf, markdown)


def transcribe_jats(xml: Path) -> None:
    def to_markdown(copy: Path) -> str:
        _docling(copy, "--from", "xml_jats", "--image-export-mode", "placeholder")
        return copy.with_suffix(".md").read_text()

    with tempfile.TemporaryDirectory() as work:
        done = jats.convert(xml, Path(work), to_markdown)
    out = xml.with_suffix(".md")
    out.write_text(done.markdown)
    print(f"wrote {out}")
    print(f"formulas: {done.formulas}, of which displayed: {done.displayed}")
    _show("formulas lost in the conversion", done.tokens_lost)
    if done.figures_unnested:
        print(f"figures set inside another figure, set after it: {done.figures_unnested}")
    if done.floats_moved:
        print(
            f"figures and tables set apart from the text in the file, moved to its end: "
            f'{done.floats_moved} (under the heading "{jats.FLOATS_TITLE}")'
        )
    _show("figures and tables whose caption is not in the Markdown", done.captions_missing)
    _show("MathML with no LaTeX", done.unknown)
    _show("maths that does not parse as LaTeX", _maths_that_does_not_parse(done.markdown))


def transcribe_doc(document: Path) -> None:
    """A Word document has its text as text: there is no page to compare it with."""
    out = document.with_suffix(".md")
    converter = shutil.which("textutil")
    if document.suffix.lower() == ".doc" and converter:
        # The older Word format, which docling does not read: macOS's own converter makes a
        # .docx of it first. It reads the document as data.
        with tempfile.TemporaryDirectory() as work:
            copy = Path(work) / f"{document.stem}.docx"
            subprocess.run(
                [converter, "-convert", "docx", "-output", str(copy), str(document)], check=False
            )
            if not copy.is_file():
                raise SystemExit(f"transcribe: textutil could not read {document}")
            _docling(copy, "--image-export-mode", "placeholder")
            shutil.copyfile(copy.with_suffix(".md"), out)
    else:
        _docling(document, "--image-export-mode", "referenced")
    markdown = out.read_text()
    print(f"wrote {out}")
    print(f"characters of Markdown: {len(markdown)}; tables: {markdown.count(chr(10) + '|--')}")
    _show("maths that does not parse as LaTeX", _maths_that_does_not_parse(markdown))


def write_pages(pdf: Path, numbers: list[int], words: str, out: Path | None) -> None:
    """Pictures of pages, numbered from 1 as a reader counts them."""
    texts = textlayer.page_texts(pdf)
    wanted = set(numbers)
    if words:
        needle = re.sub(r"\W+", "", words).lower()
        wanted |= {
            n for n, text in enumerate(texts, 1) if needle in re.sub(r"\W+", "", text).lower()
        }
        print(f'pages whose text has "{words}": {sorted(wanted - set(numbers)) or "none"}')
    folder = out or pdf.with_name(f"{pdf.stem}_pages")
    folder.mkdir(parents=True, exist_ok=True)
    for n in sorted(wanted):
        if not 1 <= n <= len(texts):
            print(f"no page {n}: the PDF has {len(texts)}")
            continue
        target = folder / f"page-{n:03d}.png"
        textlayer.page_picture(pdf, n).save(target)
        print(f"wrote {target}")


def _pandoc(latex: str) -> str:
    import pypandoc

    return pypandoc.convert_text(
        latex, "gfm+tex_math_dollars", format="latex", extra_args=["--wrap=none"]
    )


def transcribe_tex(main_file: Path, bibliographies: list[str], out: Path | None) -> None:
    pairs: list[tuple[Path, str]] = []
    for spec in bibliographies:
        name, _, prefix = spec.partition(":")
        pairs.append((Path(name), prefix))
    done = tex.convert(main_file, pairs, _pandoc)
    target = out or main_file.with_suffix(".md")
    markdown = done.markdown
    if target.parent.resolve() != main_file.parent.resolve():
        # The source names its pictures relative to itself.
        there = os.path.relpath(main_file.parent.resolve(), target.parent.resolve())
        markdown = re.sub(
            r'(\]\(|<(?:img|embed) src=")(?![a-z]+:|/)', lambda m: f"{m.group(1)}{there}/", markdown
        )
    target.write_text(markdown)
    print(f"wrote {target}")
    print(f"citations written as numbers: {done.citations}")
    _show("citation keys that no bibliography has", done.keys_missing)
    numbering = done.numbering
    print(f"references to figures, tables and equations written as numbers: {done.references}")
    print(
        f"figures: {len(numbering.figures)}; tables: {len(numbering.tables)}; "
        f"numbered equations: {len(numbering.equations)}"
    )
    print(f"HTML left in the Markdown (tables with spanning cells): {markdown.count('<table')}")
    _show("maths that does not parse as LaTeX", _maths_that_does_not_parse(markdown))


def report_tables(pdf: Path, markdown: str) -> None:
    lines = tables.visual_lines(pdf)
    reports = tables.compare(lines, markdown)
    rows = sum(r.rows for r in reports)
    missing = sum(len(r.not_found) for r in reports)
    print(f"tables: {len(reports)}; rows: {rows}; rows not found on a line of the PDF: {missing}")
    for n, r in enumerate(reports, 1):
        if not r.not_found and not r.unaccounted:
            print(f"table {n} (line {r.markdown_line}, {r.rows} rows): every row found")
            continue
        print(
            f"table {n} (line {r.markdown_line}, {r.rows} rows): {len(r.not_found)} rows not "
            f"found, {len(r.unaccounted)} lines of the PDF unaccounted"
        )
        for row in r.not_found[:12]:
            print(f"    line {row.markdown_line} ({row.found:.0%}): {row.row[:150]}")
            print(f"        nearest, page {row.page}: {row.nearest[:150]}")
        for line in r.unaccounted[:8]:
            print(f"    unaccounted, page {line.page}: {line.text[:110]}")


def main() -> None:
    parser = argparse.ArgumentParser(
        prog="transcribe", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("what", choices=["pdf", "jats", "check", "tex", "tables", "doc", "page"])
    parser.add_argument("file", type=Path)
    parser.add_argument("--bbl", action="append", default=[], metavar="FILE[:PREFIX]")
    parser.add_argument("--out", type=Path, default=None)
    parser.add_argument("--page", type=int, action="append", default=[], metavar="N")
    parser.add_argument("--find", default="", metavar="WORDS")
    args = parser.parse_args()
    source: Path = args.file
    if not source.is_file():
        raise SystemExit(f"transcribe: no such file: {source}")
    if args.what == "pdf":
        transcribe_pdf(source)
    elif args.what == "jats":
        transcribe_jats(source)
    elif args.what == "tex":
        transcribe_tex(source, args.bbl, args.out)
    elif args.what == "doc":
        transcribe_doc(source)
    elif args.what == "page":
        write_pages(source, args.page, args.find, args.out)
    else:
        markdown = source.with_suffix(".md")
        if not markdown.is_file():
            raise SystemExit(f"transcribe: no transcription beside it: {markdown}")
        if args.what == "tables":
            report_tables(source, markdown.read_text())
        else:
            report(source, markdown.read_text())


if __name__ == "__main__":
    sys.exit(main())
