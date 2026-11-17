"""Dashes a converter drops where a line of the PDF ends on one.

A converter that reads a PDF's text takes a dash at a line end for a hyphenation and joins the
two halves: "20–30 Hz" becomes "2030 Hz", "forward-directed" becomes "forwarddirected". The PDF's
text layer marks every such line end, so the joins can be found and undone where the dash is
certain to be real.
"""

import re
from dataclasses import dataclass

# What pdfium writes for a hyphen at a line end, besides the hyphen and the en dash themselves.
_BREAKS = "\ufffe\u0002\u00ad"
# A number keeps its decimal point or its comma: "0.59–" before "1.24" is 0.59 to 1.24.
_TOKEN = r"(?:\d+(?:[.,]\d+)*|[A-Za-z0-9α-ω]+)"
_PAIR = re.compile(f"({_TOKEN})(\u2013\n|-\n|[{_BREAKS}]\n?)({_TOKEN})")


@dataclass(frozen=True)
class Restored:
    joined: str
    restored: str
    times: int


def _whole(token: str) -> re.Pattern[str]:
    return re.compile(rf"(?<![A-Za-z0-9_]){re.escape(token)}(?![A-Za-z0-9_])")


def _is_text(line: str) -> bool:
    return "_artifacts/" not in line


def restore(text: str, markdown: str) -> tuple[str, list[Restored]]:
    """Put back the dashes that are certain, and say which.

    Certain means: the dash was an en dash (never a hyphenation); or a digit or a capital stands
    beside it; or the hyphenated form occurs elsewhere in the PDF and the joined form nowhere.
    Every dash is written as a hyphen, which is how the converter writes the ones it keeps.
    """
    flat = re.sub(r"[ \r]*\n", "\n", text)
    spaced = re.sub(r"\s+", " ", text)
    done: list[Restored] = []
    seen: set[str] = set()
    for match in _PAIR.finditer(flat):
        left, separator, right = match.group(1), match.group(2).strip("\n") or "-", match.group(3)
        if right.isdigit() and left[-1].isdigit() and not left.isdigit():
            # A citation number set against a word ("sensitivity53–55"), unless the whole
            # token is in the Markdown, as in a DOI.
            digits = re.search(r"\d+$", left)
            assert digits is not None
            if _whole(digits.group(0) + right).search(markdown):
                left = digits.group(0)
        joined = left + right
        if joined in seen:
            continue
        seen.add(joined)
        pattern = _whole(joined)
        times = sum(len(pattern.findall(line)) for line in markdown.split("\n") if _is_text(line))
        if times == 0 or pattern.search(spaced):
            continue
        hyphenated = re.search(
            rf"(?<![A-Za-z0-9]){re.escape(left)}[-\u2013]{re.escape(right)}(?![A-Za-z0-9])", spaced
        )
        certain = (
            separator == "\u2013"
            or left[-1].isdigit()
            or right[0].isdigit()
            or right[0].isupper()
            or hyphenated is not None
        )
        if not certain:
            continue
        restored = f"{left}-{right}"
        markdown = "\n".join(
            pattern.sub(restored, line) if _is_text(line) else line for line in markdown.split("\n")
        )
        done.append(Restored(joined, restored, times))
    return markdown, done
