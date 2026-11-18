"""Read the vault: its notes, their front matter, their links, and the claims of each source."""

import html
import re
from dataclasses import dataclass, field
from pathlib import Path

KINDS = {"measurement", "observation", "anatomy", "model", "interpretation", "definition"}
REQUIRED = ("kind", "where", "quote", "about")
RELATIONS = ("supports", "contradicts", "qualifies")
ABOUT_KINDS = {"subject", "cell-type", "population"}
FOLDER_KIND = {
    "source": "source",
    "subject": "subject",
    "cell-type": "cell-type",
    "population": "population",
    "question": "question",
    "decision": "decision",
}
# Inside a source's folder these hold what was fetched, other people's Markdown among it.
NOT_NOTES = {"paper", "data", "repo"}
# A folder's own pages: read for their links, never linked to by name.
FOLDER_PAGES = {"README", "index"}

_LINK = re.compile(r"\[\[([^\]|#]+)(?:#([^\]|]+))?(?:\\?\|([^\]]*))?\]\]")
_CLAIM = re.compile(r"^- (.+?) \^(c\d+)\s*$")
_FIELD = re.compile(r"^\s{2,}- ([a-z-]+):: ?(.*)$")
_CODE = re.compile(r"^\s*- code:: (\S+) :: (.+?)\s*$", re.MULTILINE)
_TAG = re.compile(r"</?[A-Za-z][A-Za-z0-9]*(?:\s[^<>]*)?>")


@dataclass(frozen=True)
class Link:
    target: str
    anchor: str
    """`^c05` for a claim, a heading's text, or empty."""
    line: int


@dataclass(frozen=True)
class Claim:
    source: str
    id: str
    statement: str
    fields: dict[str, list[str]]
    line: int

    @property
    def ref(self) -> str:
        return f"{self.source}#^{self.id}"

    def links(self, name: str) -> list[Link]:
        return [link for value in self.fields.get(name, []) for link in links(value, self.line)]


@dataclass
class Note:
    path: Path
    name: str
    kind: str
    meta: dict[str, str]
    body: str
    """The text after the front matter."""
    first_line: int
    """The line of the file the body starts on."""
    claims: list[Claim] = field(default_factory=list[Claim])
    problems: list[tuple[int, str]] = field(default_factory=list[tuple[int, str]])

    def listed(self, key: str) -> list[str]:
        """A front matter value written `[a, b]`, or one value, as a list."""
        value = self.meta.get(key, "").strip()
        if value.startswith("[") and value.endswith("]"):
            value = value[1:-1]
        return [item.strip().strip("\"'") for item in value.split(",") if item.strip()]


def links(text: str, line: int = 0) -> list[Link]:
    return [
        Link(m.group(1).strip(), (m.group(2) or "").strip(), line) for m in _LINK.finditer(text)
    ]


def without_code(text: str, inline: bool = True) -> str:
    """The text with fenced blocks (and inline code) blanked, line for line."""
    out: list[str] = []
    fenced = False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            fenced = not fenced
            out.append("")
        elif fenced:
            out.append("")
        else:
            out.append(re.sub(r"`[^`\n]*`", "", line) if inline else line)
    return "\n".join(out)


def plain(text: str) -> str:
    """Text as it is compared: no tags, no emphasis, no table bars, no citation brackets."""
    text = html.unescape(_TAG.sub("", text))
    text = re.sub(r"[|\[\]]", " ", text.replace("*", ""))
    return re.sub(r"\s+", " ", text).strip()


def quote_pieces(value: str) -> list[str]:
    value = value.strip()
    if len(value) >= 2 and value[0] in '"“' and value[-1] in '"”':
        value = value[1:-1]
    return [piece for piece in (plain(p) for p in re.split(r"…|\.\.\.", value)) if piece]


def quote_found(value: str, text: str) -> bool:
    """Whether every piece of a quote is in `text` (already made plain), in order."""
    at = 0
    pieces = quote_pieces(value)
    for piece in pieces:
        at = text.find(piece, at)
        if at < 0:
            return False
        at += len(piece)
    return bool(pieces)


def section(body: str, title: str) -> tuple[int, int] | None:
    """The lines of a `## title` section, heading included, as (start, end) indices."""
    lines = body.split("\n")
    start = next((i for i, line in enumerate(lines) if line.strip() == f"## {title}"), None)
    if start is None:
        return None
    end = next((i for i in range(start + 1, len(lines)) if lines[i].startswith("## ")), len(lines))
    return start, end


def _front_matter(text: str) -> tuple[dict[str, str], str, int]:
    if not text.startswith("---\n"):
        return {}, text, 1
    close = text.find("\n---\n", 4)
    if close < 0:
        return {}, text, 1
    meta: dict[str, str] = {}
    for line in text[4:close].split("\n"):
        key, colon, value = line.partition(":")
        if colon and re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]*", key):
            value = re.sub(r"\s+#\s.*$", "", value.strip())
            meta[key] = value.strip("\"'") if not value.startswith("[") else value
    return meta, text[close + 5 :], text[: close + 5].count("\n") + 1


def _claims(note: Note) -> None:
    span = section(note.body, "Claims")
    if span is None:
        return
    lines = note.body.split("\n")
    current: tuple[str, str, dict[str, list[str]], int] | None = None

    def close() -> None:
        if current is not None:
            identifier, statement, fields, line = current
            note.claims.append(Claim(note.name, identifier, statement, fields, line))

    for i in range(span[0] + 1, span[1]):
        line, number = lines[i], note.first_line + i
        claim, a_field = _CLAIM.match(line), _FIELD.match(line)
        if claim:
            close()
            current = (claim.group(2), claim.group(1).strip(), {}, number)
        elif a_field and current is not None:
            current[2].setdefault(a_field.group(1), []).append(a_field.group(2).strip())
        elif line.startswith("- "):
            close()
            current = None
            note.problems.append((number, "a claim with no id (`^c01` at the end of its line)"))
        elif line.strip() and not line.startswith("<!--"):
            note.problems.append((
                number,
                "a line under Claims that is neither a claim nor a field",
            ))
    close()


def read(root: Path) -> list[Note]:
    """Every note of the vault at `root`, in the order of their paths."""
    found: list[Note] = []
    for path in sorted(root.rglob("*.md")):
        parts = path.relative_to(root).parts
        if any(part.startswith(".") for part in parts):
            continue
        if parts[0] == "source" and len(parts) > 3 and parts[2] in NOT_NOTES:
            continue
        meta, body, first_line = _front_matter(path.read_text(encoding="utf-8"))
        kind = meta.get("kind") or (FOLDER_KIND.get(parts[0], "") if len(parts) > 1 else "")
        if path.stem in FOLDER_PAGES:
            kind = "page"
        note = Note(path, path.stem, kind, meta, body, first_line)
        if kind == "source":
            _claims(note)
        found.append(note)
    return found


def code_anchors(note: Note) -> list[tuple[int, str, str]]:
    """The `- code:: path :: text` lines of a note: (line, path, text)."""
    body = without_code(note.body, inline=False)
    return [
        (note.first_line + body[: m.start()].count("\n"), m.group(1), m.group(2).strip("`"))
        for m in _CODE.finditer(body)
    ]
