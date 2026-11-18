"""Markdown from a JATS XML article, with its formulas written as LaTeX.

docling reads JATS and leaves the formulas out. So each formula is first replaced, in a copy of
the XML, by a token; docling converts the copy; and each token is then replaced by LaTeX made
from the formula's MathML. Citation numbers are put in square brackets on the way, and figures
and tables kept apart from the text (`floats-group`, as an author's manuscript in PMC has them)
are moved to its end, and a figure set inside another (a figure supplement, in eLife's files)
is set after it, because docling passes both over. The file is parsed by defusedxml, which
refuses entity declarations and external references.
"""

import re
import xml.etree.ElementTree as ET
from collections.abc import Callable
from dataclasses import dataclass
from pathlib import Path

from defusedxml.ElementTree import fromstring

from drosophila_review.mathml import MATHML, Converter

_SCRIPT = {"sub": ("ZZSUBAZZ", "ZZSUBBZZ"), "sup": ("ZZSUPAZZ", "ZZSUPBZZ")}
_SCRIPT_TAGS = {
    "ZZSUBAZZ": "<sub>",
    "ZZSUBBZZ": "</sub>",
    "ZZSUPAZZ": "<sup>",
    "ZZSUPBZZ": "</sup>",
}

FLOATS_TITLE = "Figures and tables (set apart from the text in the source file)"
"""The heading given to the figures and tables of a `floats-group`. It is not the paper's."""

_DOCTYPE = (
    b'<!DOCTYPE article PUBLIC "-//NLM//DTD JATS (Z39.96) Journal Archiving and Interchange '
    b'DTD v1.4 20241031//EN" "JATS-archivearticle1-4.dtd">\n'
)


@dataclass(frozen=True)
class Converted:
    markdown: str
    formulas: int
    displayed: int
    tokens_lost: list[str]
    """Formulas whose token did not come through the conversion exactly once."""
    unknown: list[str]
    """MathML elements and characters that had no LaTeX."""
    figures_unnested: int
    """Figures that stood inside another figure and were set after it."""
    floats_moved: int
    """Figures and tables that stood in a `floats-group` and were moved to the end of the text."""
    captions_missing: list[str]
    """Figures and tables whose caption did not come through the conversion."""


def _label(text: str | None) -> str:
    return re.sub(r"^[^A-Za-z0-9]+|[^A-Za-z0-9]+$", "", text or "")


def _unnest_figures(root: ET.Element) -> int:
    """Set each figure or table that stands inside a figure after that figure instead."""
    floats = {"fig", "table-wrap"}
    moved = 0
    while True:
        parent = {child: p for p in root.iter() for child in p}
        inner = outer = None
        for e in root.iter():
            if e.tag not in floats:
                continue
            above = parent.get(e)
            while above is not None and above.tag != "fig":
                above = parent.get(above)
            if above is not None and above in parent:
                inner, outer = e, above
                break
        if inner is None or outer is None:
            return moved
        holder = parent[inner]
        i = list(holder).index(inner)
        if inner.tail:
            if i == 0:
                holder.text = (holder.text or "") + inner.tail
            else:
                holder[i - 1].tail = (holder[i - 1].tail or "") + inner.tail
        holder.remove(inner)
        home = parent[outer]
        at = list(home).index(outer) + 1
        # After the figure and after any supplements of it already set there, in order.
        while at < len(home) and home[at].attrib.get("data-unnested") == "1":
            at += 1
        # Text that followed the figure stays after the last thing set there.
        inner.tail = home[at - 1].tail
        home[at - 1].tail = None
        inner.set("data-unnested", "1")
        home.insert(at, inner)
        moved += 1


def _plain(text: str) -> str:
    """Letters and digits only, so that spacing and Markdown's escapes do not count."""
    return re.sub(r"[^0-9A-Za-z]+", "", text)


def _caption_probes(root: ET.Element) -> list[tuple[str, str]]:
    """For each captioned figure and table: its name, and a stretch of its caption to look for."""
    probes: list[tuple[str, str]] = []
    for e in root.iter():
        if e.tag not in {"fig", "table-wrap"}:
            continue
        caption = e.find("caption")
        if caption is None:
            continue
        # The longest stretch between formulas and scripts, which are tokens by now.
        stretches = re.split(r"ZZ[A-Z]+\d*ZZ|\[\d[\d,\u2013-]*\]", "".join(caption.itertext()))
        probe = max((_plain(s)[:40] for s in stretches), key=len, default="")
        if len(probe) >= 12:
            name = _label(e.findtext("label")) or e.attrib.get("id", e.tag)
            probes.append((name, probe))
    return probes


def convert(xml: Path, work: Path, to_markdown: Callable[[Path], str]) -> Converted:
    """`to_markdown` converts a JATS file to Markdown; `work` is a folder for the copy."""
    raw = xml.read_bytes()
    head = raw[: raw.index(b"<article")]
    if b"<!ENTITY" in head or b"[" in head:
        raise ValueError(f"{xml}: the file declares entities or has an internal DTD subset")
    root: ET.Element = fromstring(raw)
    # PubMed Central's files begin with `<processing-meta table-model="xhtml">`, and docling
    # takes a file with "xhtml" in its first thousand characters for XHTML and refuses it.
    for meta in root.findall("processing-meta"):
        root.remove(meta)
    parent = {child: p for p in root.iter() for child in p}
    # A citation is a superscript number in the XML and would come out set against the word
    # or the number before it ("hormones24,25" for hormones [24],[25]).
    for e in root.iter("xref"):
        if e.attrib.get("ref-type") == "bibr":
            number = "".join(e.itertext()).strip()
            for child in list(e):
                e.remove(child)
            e.text = f"[{number}]"
    # docling drops the tags of subscripts and superscripts, which joins "r" and "t", "10" and
    # "−6", "cm" and "2". They are carried through as tokens and written as HTML tags.
    for e in root.iter():
        if e.tag in _SCRIPT and not re.fullmatch(r"[\s,;\u2013-]*", "".join(e.itertext())):
            opening, closing = _SCRIPT[e.tag]
            e.text = opening + (e.text or "")
            if len(e):
                e[-1].tail = (e[-1].tail or "") + closing
            else:
                e.text += closing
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
        if e.tag == "disp-formula" and p.tag != "p":
            # Set between paragraphs, as Nature's files have it: loose text there would be
            # dropped, so the token gets a paragraph of its own.
            holder = ET.Element("p")
            holder.text = token
            holder.tail = e.tail
            p[i] = holder
            parent[holder] = p
            continue
        text = token + (e.tail or "")
        if i == 0:
            p.text = (p.text or "") + text
        else:
            p[i - 1].tail = (p[i - 1].tail or "") + text
        p.remove(e)
    nested = _unnest_figures(root)
    floats = root.find("floats-group")
    body = root.find("body")
    moved = 0
    if floats is not None and body is not None and len(floats):
        section = ET.SubElement(body, "sec")
        ET.SubElement(section, "title").text = FLOATS_TITLE
        for child in list(floats):
            floats.remove(child)
            section.append(child)
            moved += 1
    for e in root.iter():
        e.attrib.pop("data-unnested", None)
    probes = _caption_probes(root)
    ET.register_namespace("xlink", "http://www.w3.org/1999/xlink")
    ET.register_namespace("mml", "http://www.w3.org/1998/Math/MathML")
    copy = work / "article.xml"
    if b"<!DOCTYPE" not in head:
        # Some files (Nature's, from Europe PMC) have none, and docling knows JATS by it.
        head += _DOCTYPE
    copy.write_bytes(head + ET.tostring(root, encoding="utf-8"))
    markdown = to_markdown(copy)
    lost = [token for token, _ in formulas if markdown.count(token) != 1]
    plain = _plain(markdown)
    captions_missing = [name for name, probe in probes if probe not in plain]
    for token, body in formulas:
        markdown = markdown.replace(token, body)
    for token, tag in _SCRIPT_TAGS.items():
        markdown = markdown.replace(token, tag)
    return Converted(
        markdown=re.sub(r"\n{3,}", "\n\n", markdown),
        formulas=len(formulas),
        displayed=sum(token.startswith("ZZDISP") for token, _ in formulas),
        tokens_lost=lost,
        unknown=sorted(converter.unknown),
        figures_unnested=nested,
        floats_moved=moved,
        captions_missing=captions_missing,
    )
