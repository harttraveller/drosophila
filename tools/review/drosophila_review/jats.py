"""Markdown from a JATS XML article, with its formulas written as LaTeX.

docling reads JATS and leaves the formulas out. So each formula is first replaced, in a copy of
the XML, by a token; docling converts the copy; and each token is then replaced by LaTeX made
from the formula's MathML. Citation numbers are put in square brackets on the way. The file is parsed by defusedxml, which refuses entity declarations
and external references.
"""

import re
import xml.etree.ElementTree as ET
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from defusedxml.ElementTree import fromstring

from drosophila_review.mathml import MATHML, Converter


@dataclass(frozen=True)
class Converted:
    markdown: str
    formulas: int
    displayed: int
    tokens_lost: list[str]
    """Formulas whose token did not come through the conversion exactly once."""
    unknown: list[str]
    """MathML elements and characters that had no LaTeX."""


def _label(text: str | None) -> str:
    return re.sub(r"^[^A-Za-z0-9]+|[^A-Za-z0-9]+$", "", text or "")


def convert(xml: Path, work: Path, to_markdown: Callable[[Path], str]) -> Converted:
    """`to_markdown` converts a JATS file to Markdown; `work` is a folder for the copy."""
    raw = xml.read_bytes()
    head = raw[: raw.index(b"<article")]
    if b"<!ENTITY" in head or b"[" in head:
        raise ValueError(f"{xml}: the file declares entities or has an internal DTD subset")
    root: ET.Element = fromstring(raw)
    parent = {child: p for p in root.iter() for child in p}
    # A citation is a superscript number in the XML and would come out set against the word
    # or the number before it ("hormones24,25" for hormones [24],[25]).
    for e in root.iter("xref"):
        if e.attrib.get("ref-type") == "bibr":
            number = "".join(e.itertext()).strip()
            for child in list(e):
                e.remove(child)
            e.text = f"[{number}]"
    converter = Converter()
    formulas: list[tuple[str, str]] = []
    for e in list(root.iter()):
        if e.tag not in {"inline-formula", "disp-formula"} or e not in parent:
            continue
        math = e.find(f".//{MATHML}math")
        tex = e.find(".//tex-math")
        if math is not None:
            body = converter.latex(math)
        elif tex is not None:
            body = (tex.text or "").strip()
        else:
            continue
        if e.tag == "disp-formula":
            label = _label(e.findtext("label"))
            token = f"ZZDISP{len(formulas):04d}ZZ"
            formulas.append((
                token,
                "\n\n$$" + body + (rf" \tag{{{label}}}" if label else "") + "$$\n\n",
            ))
        else:
            token = f"ZZINL{len(formulas):04d}ZZ"
            formulas.append((token, f"${body}$"))
        p = parent[e]
        i = list(p).index(e)
        text = token + (e.tail or "")
        if i == 0:
            p.text = (p.text or "") + text
        else:
            p[i - 1].tail = (p[i - 1].tail or "") + text
        p.remove(e)
    ET.register_namespace("xlink", "http://www.w3.org/1999/xlink")
    ET.register_namespace("mml", "http://www.w3.org/1998/Math/MathML")
    copy = work / "article.xml"
    copy.write_bytes(head + ET.tostring(root, encoding="utf-8"))
    markdown = to_markdown(copy)
    lost = [token for token, _ in formulas if markdown.count(token) != 1]
    for token, body in formulas:
        markdown = markdown.replace(token, body)
    return Converted(
        markdown=re.sub(r"\n{3,}", "\n\n", markdown),
        formulas=len(formulas),
        displayed=sum(token.startswith("ZZDISP") for token, _ in formulas),
        tokens_lost=lost,
        unknown=sorted(converter.unknown),
    )
