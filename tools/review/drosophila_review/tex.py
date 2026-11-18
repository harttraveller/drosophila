r"""Markdown from an article's LaTeX source (as arXiv serves it), by way of pandoc.

The source has the authors' own maths and tables, which a PDF's text layer gives flattened or
scrambled. pandoc reads LaTeX as text and runs nothing of it. Three things pandoc does not do are
done here, before and after it:

- citations are written as the numbers of the bibliography, in the order of its file (`.bbl`, or
  a `thebibliography` in the source), with a prefix for a second bibliography ("S3");
- figures, tables and equations are numbered as LaTeX would number them, following a counter set
  back to zero, a prefix (`\renewcommand{\thefigure}{S\arabic{figure}}`) and a name
  (`\\captionsetup[figure]{name=Supplementary Fig.}`), and the numbers are written into the
  references and the captions: pandoc counts floats straight through a supplement;
- wrappers that hide a table from pandoc (`\resizebox`) are taken off.

A caption with no number (`\\caption*`) keeps the number its authors wrote into it.
"""

import re
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path

_KIND = {
    "figure": "figure", "figure*": "figure", "table": "table", "table*": "table",
    "longtable": "table", "equation": "equation", "align": "equation", "gather": "equation",
    "multline": "equation", "eqnarray": "equation",
}  # fmt: skip
_WORD = {"figure": "Figure", "table": "Table", "equation": "Equation"}
_TOKEN = re.compile(
    r"\\begin\{([a-z]+\*?)\}|\\end\{([a-z]+\*?)\}|\\setcounter\{(figure|table|equation)\}\{(\d+)\}"
    r"|\\renewcommand\{\\the(figure|table|equation)\}\{([^\\{}]*)\\arabic\{\5\}\}"
    r"|\\label\{([^}]+)\}|\\captionsetup\[(figure|table)\]\{[^}]*?name=([^,}]*)"
)
_CITE = re.compile(
    r"[ \t~]*\\(?:cite(?!namefont)[a-zA-Z]*|autocite|parencite|textcite)\*?(?:\[[^\]]*\])*\{([^}]*)\}"
)
_DISPLAY = re.compile(
    r"\\begin\{(equation\*?|align\*?|gather\*?|multline\*?|eqnarray\*?)\}(.*?)\\end\{\1\}",
    re.DOTALL,
)


@dataclass
class Numbering:
    """What LaTeX would print for each label, and for each float and equation in order."""

    labels: dict[str, tuple[str, str]] = field(default_factory=dict[str, tuple[str, str]])
    """Label to (kind, number): `"fig:x"` to `("figure", "S2")`."""
    equations: list[str] = field(default_factory=list[str])
    figures: list[str] = field(default_factory=list[str])
    """`"Fig. 2"`, or `""` for a caption with no number."""
    tables: list[str] = field(default_factory=list[str])


@dataclass(frozen=True)
class Converted:
    markdown: str
    citations: int
    keys_missing: list[str]
    """Citation keys that no bibliography given has."""
    references: int
    """References to floats and equations written as numbers."""
    numbering: Numbering


def expand(main: Path, depth: int = 0) -> str:
    r"""The source with comments taken out and every `\input` and `\include` put in place."""
    # A line that is only a comment goes with its line end, as LaTeX reads it: left as an empty
    # line it would be a paragraph break, which pandoc refuses inside an argument.
    text = re.sub(r"(?m)^[ \t]*%.*\n", "", main.read_text(encoding="utf-8", errors="replace"))
    text = re.sub(r"(?<!\\)%.*", "", text)

    def included(m: re.Match[str]) -> str:
        name = m.group(1).strip()
        for candidate in (main.parent / name, main.parent / f"{name}.tex"):
            if candidate.is_file() and depth < 6:
                return expand(candidate, depth + 1)
        return m.group(0)

    return re.sub(r"\\(?:input|include)\{([^}]+)\}", included, text)


def bibliography_numbers(sources: list[tuple[str, str]]) -> dict[str, str]:
    r"""Citation key to number, from the `\bibitem`s of each text, in order; (text, prefix)."""
    numbers: dict[str, str] = {}
    for text, prefix in sources:
        for n, key in enumerate(re.findall(r"\\bibitem(?:\[[^\]]*\])?\{([^}]+)\}", text), 1):
            numbers.setdefault(key, f"{prefix}{n}")
    return numbers


def number_floats(tex: str) -> Numbering:
    numbering = Numbering()
    counter = {"figure": 0, "table": 0, "equation": 0}
    prefix = {"figure": "", "table": "", "equation": ""}
    name = {"figure": "Figure", "table": "Table"}
    stack: list[tuple[str, str]] = []
    for m in _TOKEN.finditer(tex):
        begin, end, set_kind, set_to, prefix_kind, new_prefix, label, name_kind, new_name = (
            m.groups()
        )
        if begin in _KIND:
            kind = _KIND[begin]
            close = tex.find(f"\\end{{{begin}}}", m.end())
            body = tex[m.end() : close if close > 0 else m.end()]
            unnumbered = (
                kind != "equation"
                and "\\caption*" in body
                and not re.search(r"\\caption[\[{]", body)
            )
            if unnumbered:
                stack.append((kind, ""))
                (numbering.figures if kind == "figure" else numbering.tables).append("")
                continue
            counter[kind] += 1
            number = prefix[kind] + str(counter[kind])
            stack.append((kind, number))
            if kind == "equation":
                numbering.equations.append(number)
            elif kind == "figure":
                numbering.figures.append(f"{name[kind]} {number}")
            else:
                numbering.tables.append(f"{name[kind]} {number}")
        elif end in _KIND and stack:
            stack.pop()
        elif set_kind:
            counter[set_kind] = int(set_to)
        elif prefix_kind:
            prefix[prefix_kind] = new_prefix
        elif name_kind:
            name[name_kind] = new_name.strip()
        elif label and stack:
            numbering.labels[label] = stack[-1]
    return numbering


def prepare(
    tex: str, numbers: dict[str, str], numbering: Numbering
) -> tuple[str, int, list[str], int]:
    """The source ready for pandoc; citations rewritten, keys missing, references rewritten."""
    tex = re.sub(r"\\resizebox\{[^\n]*?\}\{!\}\{%?[ \t]*\n?", "", tex)
    # pandoc keeps an abstract as metadata, which a fragment of Markdown does not show
    tex = re.sub(
        r"\\begin\{abstract\}(.*?)\\end\{abstract\}",
        r"\\section*{Abstract}\1",
        tex,
        flags=re.DOTALL,
    )
    tex = re.sub(r"(\\end\{tabular\})\}", r"\1", tex)
    tex = re.sub(r"\\shortstack\{([^{}]*)\}", lambda m: m.group(1).replace("\\\\", " "), tex)

    def reference(m: re.Match[str]) -> str:
        command, label = m.group(1), m.group(2)
        if label not in numbering.labels or not numbering.labels[label][1]:
            return m.group(0)
        kind, number = numbering.labels[label]
        if command in {"autoref", "cref", "Cref"}:
            return f"{_WORD[kind]} {number}"
        return f"({number})" if command == "eqref" else number

    tex, references = re.subn(r"\\(autoref|cref|Cref|eqref|ref)\{([^}]+)\}", reference, tex)
    missing: set[str] = set()

    def citation(m: re.Match[str]) -> str:
        keys = [k.strip() for k in m.group(1).split(",") if k.strip()]
        missing.update(k for k in keys if k not in numbers)
        return " [" + ", ".join(numbers.get(k, f"?{k}") for k in keys) + "]"

    tex, citations = _CITE.subn(citation, tex)
    return tex, citations, sorted(missing), references


def _inline_html(text: str) -> str:
    text = re.sub(r"</?strong>", "**", text)
    text = re.sub(r"</?em>", "*", text)
    return re.sub(r"\s+", " ", text).strip()


def finish(markdown: str, numbering: Numbering) -> str:
    """pandoc's Markdown with the numbers put in and its HTML wrappers taken off."""
    md = re.sub(r'<a href="#[^"]*"[^>]*>(.*?)</a>', r"\1", markdown, flags=re.DOTALL)
    equations = iter(numbering.equations)

    def display(m: re.Match[str]) -> str:
        body = re.sub(r"\\label\{[^}]*\}", "", m.group(2))
        body = re.sub(r"\s+", " ", body).strip()
        if m.group(1).rstrip("*") in {"align", "eqnarray"}:
            body = rf"\begin{{aligned}}{body}\end{{aligned}}"
        tag = "" if m.group(1).endswith("*") else rf" \tag{{{next(equations, '?')}}}"
        return f"$${body}{tag}$$"

    md = _DISPLAY.sub(display, md)
    # pandoc escapes the brackets of a citation written as text
    md = re.sub(r"\\\[([S\d?][^\]\n]*?)\\\]", r"[\1]", md)
    md = re.sub(r"</?div[^>]*>\n?", "", md)
    md = re.sub(r"<span[^>]*>(.*?)</span>", r"\1", md, flags=re.DOTALL)
    md = re.sub(r"\$`([^`\n]+)`\$", r"$\1$", md)
    figures = iter(numbering.figures)

    def figure(m: re.Match[str]) -> str:
        images = re.findall(r'<img src="([^"]*)"', m.group(0))
        caption = re.search(r"<figcaption>(.*?)</figcaption>", m.group(0), re.DOTALL)
        if caption is None:
            return "\n".join(f"![]({src})" for src in images)
        number = next(figures, "")
        label = f"{number}: " if number else ""
        pictures = "\n".join(f"![{number}]({src})" for src in images)
        return f"{pictures}\n\n{label}{_inline_html(caption.group(1))}"

    md = re.sub(r"<figure\b.*?</figure>", figure, md, flags=re.DOTALL)
    tables = iter(numbering.tables)
    lines = md.split("\n")
    out: list[str] = []
    captioned = False
    for i, line in enumerate(lines):
        after_table = i >= 2 and lines[i - 1] == ""
        if line.startswith("<table"):
            captioned = False
        if line.startswith("<caption>"):
            number = next(tables, "")
            captioned = True
            line = line.replace("<caption>", f"<caption>{number}: " if number else "<caption>", 1)
        elif after_table and lines[i - 2].strip() == "</table>" and captioned:
            pass
        elif (
            after_table
            and line.strip()
            and (lines[i - 2].startswith("|") or lines[i - 2].strip() == "</table>")
            and not line.startswith(("|", "#", "!", "$$", "<"))
        ):
            number = next(tables, "")
            line = f"{number}: {line}" if number else line
        out.append(line)
    return re.sub(r"\n{3,}", "\n\n", "\n".join(out))


def convert(
    main: Path, bibliographies: list[tuple[Path, str]], to_markdown: Callable[[str], str]
) -> Converted:
    """`to_markdown` converts LaTeX text to GitHub-flavoured Markdown (pandoc)."""
    tex = expand(main)
    sources = [
        (path.read_text(encoding="utf-8", errors="replace"), prefix)
        for path, prefix in bibliographies
    ]
    numbers = bibliography_numbers([*sources, (tex, "")])
    numbering = number_floats(tex)
    prepared, citations, missing, references = prepare(tex, numbers, numbering)
    markdown = finish(to_markdown(prepared), numbering)
    title = re.search(r"\\title(?:\[[^\]]*\])?\{((?:[^{}]|\{[^{}]*\})*)\}", tex)
    if title:
        heading = re.sub(r"\\[a-zA-Z]+\*?|[{}]|\\\\", " ", title.group(1))
        markdown = f"# {re.sub(r'\s+', ' ', heading).strip()}\n\n{markdown}"
    return Converted(
        markdown=markdown,
        citations=citations,
        keys_missing=missing,
        references=references,
        numbering=numbering,
    )
