"""LaTeX from Presentation MathML, for the formulas of a JATS article."""

import re
from xml.etree.ElementTree import Element

MATHML = "{http://www.w3.org/1998/Math/MathML}"

_GREEK = dict(
    zip(
        "αβγδϵεζηθϑικλμνξπρστυϕφχψωΓΔΘΛΞΠΣΦΨΩ",
        [
            r"\alpha",
            r"\beta",
            r"\gamma",
            r"\delta",
            r"\epsilon",
            r"\varepsilon",
            r"\zeta",
            r"\eta",
            r"\theta",
            r"\vartheta",
            r"\iota",
            r"\kappa",
            r"\lambda",
            r"\mu",
            r"\nu",
            r"\xi",
            r"\pi",
            r"\rho",
            r"\sigma",
            r"\tau",
            r"\upsilon",
            r"\phi",
            r"\varphi",
            r"\chi",
            r"\psi",
            r"\omega",
            r"\Gamma",
            r"\Delta",
            r"\Theta",
            r"\Lambda",
            r"\Xi",
            r"\Pi",
            r"\Sigma",
            r"\Phi",
            r"\Psi",
            r"\Omega",
        ],
        strict=True,
    )
)
_SYMBOL = {
    "−": "-", "·": r"\cdot ", "⋅": r"\cdot ", "×": r"\times ", "∈": r"\in ", "∉": r"\notin ",
    "∑": r"\sum", "∏": r"\prod", "∫": r"\int", "∼": r"\sim ", "~": r"\sim ", "→": r"\to ",
    "←": r"\leftarrow ", "≥": r"\geq ", "≤": r"\leq ", "≠": r"\neq ", "≪": r"\ll ", "≫": r"\gg ",
    "≈": r"\approx ", "≡": r"\equiv ", "∝": r"\propto ", "¬": r"\neg ", "′": "'", "…": r"\dots ",
    "⋯": r"\cdots ", "{": r"\{", "}": r"\}", "%": r"\%", "∞": r"\infty ", "∂": r"\partial ",
    "∇": r"\nabla ", "ℓ": r"\ell ", "±": r"\pm ", "∪": r"\cup ", "∩": r"\cap ", "⊂": r"\subset ",
    "⊆": r"\subseteq ", "∀": r"\forall ", "∃": r"\exists ", "∘": r"\circ ", "∗": "*", "∣": "|",
    "‖": r"\|", "∥": r"\|", "⟨": r"\langle ", "⟩": r"\rangle ", "√": r"\surd ", "⁡": "",
    "⁢": "", "⁣": "", "\u200b": "", "&": r"\&", "#": r"\#", "_": r"\_", "°": r"^\circ ",
    "ℝ": r"\mathbb{R}", "ℕ": r"\mathbb{N}", "ℤ": r"\mathbb{Z}", "⊤": r"\top ", "⊙": r"\odot ",
    "⊗": r"\otimes ", "⊕": r"\oplus ", "∖": r"\setminus ", "⌈": r"\lceil ", "⌉": r"\rceil ",
    "⌊": r"\lfloor ", "⌋": r"\rfloor ", "∧": r"\wedge ", "∨": r"\vee ", "↦": r"\mapsto ",
    "⇒": r"\Rightarrow ", "⇔": r"\Leftrightarrow ", "∅": r"\emptyset ", "ℏ": r"\hbar ",
    "†": r"\dagger ", "∙": r"\bullet ",
    "∆": r"\Delta ", "∓": r"\mp ", "⊥": r"\perp ", "∠": r"\angle ", "≃": r"\simeq ",
    "≅": r"\cong ", "⊇": r"\supseteq ", "⊃": r"\supset ", "↔": r"\leftrightarrow ",
    "⟶": r"\longrightarrow ", "≜": r"\triangleq ", "≔": ":=", "★": r"\star ",
    "⋆": r"\star ", "⟂": r"\perp ",
}  # fmt: skip
_ACCENT = {
    "ˆ": r"\hat", "^": r"\hat", "˜": r"\tilde", "~": r"\tilde", "¯": r"\bar", "‾": r"\bar",
    "→": r"\vec", "˙": r"\dot", "¨": r"\ddot", "ˇ": r"\check", "⏞": r"\overbrace",
}  # fmt: skip
_UNDER = {"_": r"\underline", "̲": r"\underline", "⏟": r"\underbrace"}
_FUNCTIONS = frozenset([
    "exp",
    "log",
    "ln",
    "sin",
    "cos",
    "tan",
    "max",
    "min",
    "arg",
    "det",
    "lim",
    "sup",
    "inf",
    "tanh",
    "sinh",
    "cosh",
    "Pr",
])
_VARIANT = {
    "bold": r"\mathbf", "double-struck": r"\mathbb", "bold-italic": r"\boldsymbol",
    "normal": r"\mathrm", "script": r"\mathcal", "fraktur": r"\mathfrak",
    "sans-serif": r"\mathsf", "monospace": r"\mathtt",
}  # fmt: skip
_BIG = (r"\sum", r"\prod", r"\int", r"\max", r"\min", r"\lim", r"\arg", r"\sup", r"\inf")


class Converter:
    """Converts formulas and keeps what it could not write: `unknown` should end empty."""

    def __init__(self) -> None:
        self.unknown: set[str] = set()

    def latex(self, math: Element) -> str:
        s = re.sub(r"\s+", " ", self._tex(math)).strip()
        s = re.sub(r" ([_^}),.;])", r"\1", s)
        return re.sub(r"([({]) ", r"\1", s)

    def _chars(self, s: str | None) -> str:
        out: list[str] = []
        for ch in s or "":
            if ch in _GREEK:
                out.append(_GREEK[ch] + " ")
            elif ch in _SYMBOL:
                out.append(_SYMBOL[ch])
            else:
                if ord(ch) > 126:
                    self.unknown.add(ch)
                out.append(ch)
        return "".join(out)

    def _arg(self, e: Element) -> str:
        s = self._tex(e).strip()
        if re.fullmatch(r"\\[A-Za-z]+", s):
            return s + " "
        return s if re.fullmatch(r"[A-Za-z0-9]", s) else "{" + s + "}"

    def _all(self, elements: list[Element]) -> str:
        return "".join(self._tex(c) for c in elements)

    def _tex(self, e: Element) -> str:
        tag = e.tag.replace(MATHML, "")
        k = list(e)
        text = (e.text or "").strip()
        if tag in {"math", "mrow", "mstyle", "mtd", "mpadded", "semantics", "mphantom"}:
            return self._all(k)
        if tag == "mi":
            if text in _FUNCTIONS:
                return "\\" + text + " "
            body = self._chars(text).strip()
            variant = e.attrib.get("mathvariant", "")
            if variant in _VARIANT:
                return _VARIANT[variant] + "{" + body + "}"
            if len(text) > 1 and text.isascii() and text.isalpha():
                return r"\mathrm{" + text + "}"
            return body + (" " if body.startswith("\\") else "")
        if tag == "mn":
            return text
        if tag == "mtext":
            return r"\text{" + re.sub(r"([_%&#])", r"\\\1", e.text or "") + "}"
        if tag == "mo":
            return self._chars(text)
        if tag == "mspace":
            return r"\;"
        if tag == "msub":
            return self._arg(k[0]) + "_" + self._arg(k[1])
        if tag == "msup":
            return self._arg(k[0]) + "^" + self._arg(k[1])
        if tag == "msubsup":
            return self._arg(k[0]) + "_" + self._arg(k[1]) + "^" + self._arg(k[2])
        if tag == "mfrac":
            return r"\frac{" + self._tex(k[0]) + "}{" + self._tex(k[1]) + "}"
        if tag == "msqrt":
            return r"\sqrt{" + self._all(k) + "}"
        if tag == "mroot":
            return r"\sqrt[" + self._tex(k[1]) + "]{" + self._tex(k[0]) + "}"
        if tag in {"munder", "mover", "munderover"}:
            return self._script(tag, k)
        if tag == "mfenced":
            opening = self._chars(e.attrib.get("open", "(")) or "."
            closing = self._chars(e.attrib.get("close", ")")) or "."
            separator = e.attrib.get("separators", ",")[:1]
            inner = separator.join(self._tex(c) for c in k)
            return r"\left" + opening + inner + r"\right" + closing
        if tag == "mtable":
            rows = [" & ".join(self._tex(c) for c in row) for row in k]
            columns = max((len(row) for row in k), default=1)
            return r"\begin{array}{" + "l" * columns + "}" + r" \\ ".join(rows) + r"\end{array}"
        if tag in {"annotation", "annotation-xml", "none", "mprescripts"}:
            return ""
        self.unknown.add(f"<{tag}>")
        return self._all(k)

    def _script(self, tag: str, k: list[Element]) -> str:
        base = self._tex(k[0]).strip()
        big = base in _BIG or base.startswith((r"\mathrm{arg", r"\mathrm{max", r"\mathrm{min"))
        if tag == "munderover":
            if big:
                return base + "_{" + self._tex(k[1]) + "}^{" + self._tex(k[2]) + "}"
            under = r"\underset{" + self._tex(k[1]) + "}{" + base + "}"
            return r"\overset{" + self._tex(k[2]) + "}{" + under + "}"
        accent = k[1]
        while accent.tag == MATHML + "mrow" and len(accent) == 1:
            accent = accent[0]  # the mark is often wrapped in a row of its own
        # Some files give the mark as an identifier (<mi>ˆ</mi>), not as an operator.
        is_mark = accent.tag in {MATHML + "mo", MATHML + "mi"} and not len(accent)
        mark = (accent.text or "").strip() if is_mark else ""
        marks = _UNDER if tag == "munder" else _ACCENT
        if mark in marks:
            return marks[mark] + "{" + base + "}"
        script = self._tex(k[1])
        if tag == "munder":
            return base + "_{" + script + "}" if big else r"\underset{" + script + "}{" + base + "}"
        return base + "^{" + script + "}" if big else r"\overset{" + script + "}{" + base + "}"
