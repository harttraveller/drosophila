"""Checks of a transcription against the text its PDF carries, and a list of places to look at.

None of these can see an error the PDF's own text has: both sides are then wrong alike. The
places listed by `suspects` are where that is known to happen.
"""

import html
import re
from dataclasses import dataclass, field


def _body(markdown: str) -> str:
    return "\n".join(line for line in markdown.split("\n") if "_artifacts/" not in line)


def numbers_absent(text: str, markdown: str) -> list[str]:
    """Numbers of two or more characters in the transcription that the PDF's text lacks."""
    body = _body(markdown)
    flat = re.sub(r"\s+", "", text)
    seen: set[str] = set()
    out: list[str] = []
    for match in re.finditer(r"\d+(?:[.,]\d+)*", body):
        value = match.group(0)
        if len(value) < 2 or value in seen:
            continue
        seen.add(value)
        if value not in flat:
            out.append(body[max(0, match.start() - 40) : match.end() + 25].replace("\n", " "))
    return out


def _letters(s: str) -> str:
    return re.sub(r"[^a-z0-9α-ω]", "", s.lower())


def lines_missing(text: str, markdown: str) -> list[str]:
    """Lines of the PDF's text, of 25 characters or more, that the transcription lacks."""
    have = _letters(html.unescape(markdown))
    out: list[str] = []
    for line in text.split("\n"):
        letters = _letters(line)
        if len(letters) >= 25 and letters[4:-4] not in have:
            out.append(line.strip())
    return out


@dataclass
class Suspects:
    """Places a reader must settle against a picture of the page."""

    formulas_left_out: int = 0
    colon_between_digits: list[str] = field(default_factory=list)
    overline_or_root: list[str] = field(default_factory=list)
    power_of_ten: list[str] = field(default_factory=list)
    equals_between_letters: list[str] = field(default_factory=list)
    semicolon_in_brackets: list[str] = field(default_factory=list)
    lost_character: list[str] = field(default_factory=list)
    three_for_times: list[str] = field(default_factory=list)
    unit_with_m_or_u: list[str] = field(default_factory=list)
    tex_font_symbol: list[str] = field(default_factory=list)

    def total(self) -> int:
        return (
            self.formulas_left_out
            + len(self.colon_between_digits)
            + len(self.overline_or_root)
            + len(self.power_of_ten)
            + len(self.equals_between_letters)
            + len(self.semicolon_in_brackets)
            + len(self.lost_character)
            + len(self.three_for_times)
            + len(self.unit_with_m_or_u)
            + len(self.tex_font_symbol)
        )


def _contexts(pattern: str, body: str) -> list[str]:
    return [
        body[max(0, m.start() - 35) : m.end() + 20].replace("\n", " ")
        for m in re.finditer(pattern, body)
    ]


def suspects(markdown: str) -> Suspects:
    """Signs of a maths font misread by the PDF's text, and formulas the converter left out.

    Seen in Cell Press PDFs: a decimal point as a colon ("p ≤ 0:1"), a comma as a semicolon
    ("(h0; v0)"), a slash as an equals sign ("SSres=SStot"), a root sign after its argument with
    a run of overlines, and a power of ten on the line ("10- 6"). A PDF made by LaTeX may give it
    with no gap at all ("1.5 × 107" for 1.5 × 10⁷, "10-3" for 10⁻³, "1016" for 10¹⁶): the first
    two are listed, the third cannot be told from a number. A real ratio ("1:200") has a
    real colon, so each place is for a reader to settle, not for a replacement.

    Seen in an older Cell Press PDF (Current Biology, 2022), where a symbol font is misread: a
    minus sign or a tilde as a character with no meaning ("set to \ufffd55mV" for −55 mV), a
    multiplication sign as a 3 ("3.3 3 10"), a mu as an m ("0.6 mF/cm 2" for 0.6 μF/cm²) and an
    omega as a U ("17.2 kU cm 2" for 17.2 kΩ cm²). A millimetre is a real unit too.

    Seen in a PDF made by LaTeX (a supplementary file): the ligature ff as "↵" ("e↵ect"), ffl
    as "✏" ("shu✏ed"), and a multiplication sign as "⇥".
    """
    body = "\n".join(
        line
        for line in _body(markdown).split("\n")
        if not re.match(r"^\d+\. ", line) and not line.startswith("|")
    )
    body = re.sub(r"\$[^$\n]*\$", "", re.sub(r"https?://\S+", "", body))
    return Suspects(
        formulas_left_out=markdown.count("<!-- formula-not-decoded -->"),
        colon_between_digits=_contexts(r"\d:\d", body),
        overline_or_root=_contexts(r"[\u0305\u0303\u0361]+|√", body),
        power_of_ten=_contexts(
            r"10 ?- \d|10 -\d|× ?10[-−]?\d|(?<![\d.,^–-])10[-−]\d+(?![\d.,%]| ?(?:fold|[mμµ]?[VsAm]|Hz|min))",
            body,
        ),
        equals_between_letters=_contexts(r"[A-Za-z)]=[A-Za-z(√]", body),
        semicolon_in_brackets=_contexts(r"\([A-Za-z0-9]{1,4} ?; ?[A-Za-z0-9…]{1,4}[;)]", body),
        lost_character=_contexts(_UNREADABLE, body),
        three_for_times=_contexts(r"\d 3 10(?!\d)", body),
        unit_with_m_or_u=_contexts(
            r"(?<![A-Za-z])m[mFLlgA](?![A-Za-z])|(?<=\d )[kMG]?U(?![A-Za-z.])", body
        ),
        # The last is a ligature whose two bytes were read in the wrong order: "fi" comes out
        # as two Chinese characters ("de昀椀ned"), in a table as well as in the text.
        tex_font_symbol=[
            *_contexts("[↵✏⇥⇡]", body),
            *_contexts("[㐀-鿿가-힯]+(?=[a-z])|(?<=[a-z])[㐀-鿿가-힯]+", markdown),
        ],
    )


# Characters that stand for nothing: the replacement character and the control characters
# other than line ends and tabs.
_UNREADABLE = "[\ufffd\x00-\x08\x0b\x0c\x0e-\x1f]"


def unreadable_in_pdf(text: str) -> list[str]:
    """Places where the PDF's own text has a character that stands for nothing.

    A converter may drop such a character without a trace ("an ∼10-fold range" becomes "an
    10-fold range"), so these are found in the PDF's text, not in the Markdown. pdfium's own
    mark for a hyphen at a line end is not one of them.
    """
    return _contexts(_UNREADABLE, text.replace("\u0002", ""))
