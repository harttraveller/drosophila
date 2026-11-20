"""Read the vault: its notes, their front matter, their links, and the claims of each source."""

import html
import re
import unicodedata
from dataclasses import dataclass, field
from pathlib import Path

KINDS = {"measurement", "observation", "anatomy", "model", "interpretation", "definition"}
REQUIRED = ("kind", "where", "quote", "about")
RELATIONS = ("supports", "contradicts", "qualifies")
ABOUT_KINDS = {"subject", "cell-type", "population", "transmitter"}
FOLDER_KIND = {
    "source": "source",
    "subject": "subject",
    "cell-type": "cell-type",
    "population": "population",
    "transmitter": "transmitter",
    "question": "question",
    "decision": "decision",
}
# Inside a source's folder these hold what was fetched, other people's Markdown among it.
NOT_NOTES = {"paper", "data", "repo"}
# A folder's own pages: read for their links, never linked to by name.
FOLDER_PAGES = {"README", "index"}

_LINK = re.compile(r"\[\[([^\]|#\\]+)(?:#([^\]|\\]+))?(?:\\?\|([^\]]*))?\]\]")
_CLAIM = re.compile(r"^- (.+?) \^(c\d+)\s*$")
_FIELD = re.compile(r"^\s{2,}- ([a-z-]+):: ?(.*)$")
_FILE_LINK = re.compile(r"\[([^\]\n]*)\]\(([^)\s]+)\)(?:\s+`([^`\n]+)`)?")
_SCHEME = re.compile(r"[A-Za-z][A-Za-z0-9+.-]*:")
_BLOCK = re.compile(r"\s\^([A-Za-z0-9-]+)\s*$", re.MULTILINE)
_HEADING = re.compile(r"^#{1,6}\s+(.+?)\s*$", re.MULTILINE)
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
    front: str = ""
    """The front matter as written, its `---` lines included."""
    lists: dict[str, list[str]] = field(default_factory=dict[str, list[str]])
    """The front matter values written one to a line (`  - item`)."""
    claims: list[Claim] = field(default_factory=list[Claim])
    problems: list[tuple[int, str]] = field(default_factory=list[tuple[int, str]])

    def listed(self, key: str) -> list[str]:
        """A front matter value as a list, however written; a link gives the note it names.

        `[a, b]` on the key's line, or one item to a line under it. Obsidian links a note
        named in front matter only when it is written `"[[name]]"`, so that is read too.
        """
        if key in self.lists:
            items = self.lists[key]
        else:
            value = self.meta.get(key, "").strip()
            if value.startswith("[") and value.endswith("]") and not value.startswith("[["):
                value = value[1:-1]
            items = value.split(",")
        found: list[str] = []
        for item in items:
            item = item.strip().strip("\"'").strip()
            linked = links(item)
            if linked:
                found.append(linked[0].target)
            elif item:
                found.append(item)
        return found


def name_of(text: str) -> str:
    """A note's name as it is compared: the same letter is the same however it is encoded."""
    return unicodedata.normalize("NFC", text.strip())


def links(text: str, line: int = 0) -> list[Link]:
    return [
        Link(name_of(m.group(1)), (m.group(2) or "").strip(), line) for m in _LINK.finditer(text)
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


def _front_matter(text: str) -> tuple[dict[str, str], dict[str, list[str]], str, str]:
    """The values, the values written as lists, the front matter as written, and the body."""
    if not text.startswith("---\n"):
        return {}, {}, "", text
    close = text.find("\n---\n", 4)
    if close < 0:
        return {}, {}, "", text
    meta: dict[str, str] = {}
    lists: dict[str, list[str]] = {}
    last = ""
    for line in text[4:close].split("\n"):
        item = re.match(r"\s+-\s+(.*)$", line)
        key, colon, value = line.partition(":")
        if item and last:
            lists.setdefault(last, []).append(item.group(1).strip())
        elif colon and re.fullmatch(r"[A-Za-z][A-Za-z0-9_-]*", key):
            value = re.sub(r"\s+#\s.*$", "", value.strip())
            meta[key] = value.strip("\"'") if not value.startswith("[") else value
            last = key
    return meta, lists, text[: close + 5], text[close + 5 :]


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
        meta, lists, front, body = _front_matter(path.read_text(encoding="utf-8"))
        # The folder says what a note is. A ticket's own `kind` says what kind of question it
        # is (literature, experiment, both), which is another thing.
        folder_kind = FOLDER_KIND.get(parts[0], "") if len(parts) > 1 else ""
        kind = folder_kind or meta.get("kind", "")
        if path.stem in FOLDER_PAGES:
            kind = "page"
        first_line = front.count("\n") + 1
        note = Note(path, name_of(path.stem), kind, meta, body, first_line, front, lists)
        if kind == "source":
            _claims(note)
        found.append(note)
    return found


@dataclass(frozen=True)
class FileLink:
    """A Markdown link to a file of the repository, with the text to find in it, if any."""

    line: int
    label: str
    target: str
    """The path as written, relative to the note, without what follows a `#`."""
    fragment: str
    text: str
    """The text in backticks after the link: what the link points at in the file. Or empty."""
    written: str
    """The link as it stands in the note, with its text."""


def file_links_in(line: str, number: int = 0) -> list[FileLink]:
    found: list[FileLink] = []
    quoted = [m.span() for m in re.finditer(r"`[^`\n]*`", line)]
    for m in _FILE_LINK.finditer(line):
        target, _, fragment = m.group(2).partition("#")
        if not target or _SCHEME.match(target):
            continue
        if any(start < m.start() < end for start, end in quoted):
            continue  # a link shown as an example, in code
        found.append(FileLink(number, m.group(1), target, fragment, m.group(3) or "", m.group(0)))
    return found


def file_links(note: Note) -> list[FileLink]:
    """Every link from a note to a file by its path, outside fenced code."""
    lines = without_code(note.body, inline=False).split("\n")
    return [
        link for i, line in enumerate(lines) for link in file_links_in(line, note.first_line + i)
    ]


def line_of(text: str, file: Path) -> int:
    """The first line of `file` that holds `text`, counted from 1, or 0."""
    for number, line in enumerate(
        file.read_text(encoding="utf-8", errors="replace").split("\n"), 1
    ):
        if text in line:
            return number
    return 0


def block_ids(note: Note) -> set[str]:
    return set(_BLOCK.findall(without_code(note.body)))


def headings(note: Note) -> set[str]:
    return set(_HEADING.findall(without_code(note.body, inline=False)))
