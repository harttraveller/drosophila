"""Find where a note is mentioned and not linked: `uv run vault mentions`.

A mention is a place in a note's text that names another note without linking to it. Some forms
leave no doubt and are written as links by `--write`: a file's name (`fidelity.md`, an old path
to it), a question's or a decision's number, a source cited as it is named (Mendes et al. 2013),
a cell type by its exact name, a limitation's letter and number beside the word. Others are only
listed, to be judged by a reader: a note's name of several words, or an alias, met in running
text, and a bare letter and number that may or may not be a limitation.

What is never touched: front matter, fenced code, a heading, an existing link, the claims of a
source (their quotes are the source's words), and the sections a program writes.

In a dated note (`report/`, `worklog/`, a line that begins with a date) the words stay as they
were written and become the link's text; elsewhere the link is the note's name.
"""

import re
from collections import Counter
from dataclasses import dataclass
from pathlib import Path

from drosophila_vault.notes import ABOUT_KINDS, Note, name_of

DATED_FOLDERS = {"report", "worklog"}
# Sections written by a program, and the claims of a source.
WRITTEN = {"Claims", "In the connectome"}
# Files that were renamed by more than putting spaces for dashes.
FORMER = {"research": "research and claims", "brief": "literature search brief"}

_FENCE = re.compile(r"^\s*```")
_PROTECTED = re.compile(
    r"\[\[[^\]\n]*\]\]|!?\[[^\]\n]*\]\([^)\n]*\)|https?://\S+|<!--.*?-->|<[^>\n]+>"
)
_CODE = re.compile(r"`([^`\n]+)`")
_FILE = re.compile(r"(?<![\w/.-])((?:[\w.()-]+/)*)([\w()-]+(?: [\w()-]+)*)\.md(?![\w-])")
_BARE_FILE = re.compile(r"(?<![\w/.-])((?:[\w.()-]+/)*)([\w()-]+)\.md(?![\w-])")
_FOLDER = re.compile(r"^(?:[\w.-]+/)*([a-z0-9-]+)/$")
_LOCATOR = re.compile(
    r",? (section|sections|entry|entries) (\d+(?:(?:, | and | to )\d+)*)(?![\w.])"
)
_MARKS = re.compile(r",? ((?:[A-M]\d{1,2})(?:(?:, | and )[A-M]\d{1,2})*)(?!\w)")
_NAMED_MARKS = re.compile(
    r"\blimitations? ((?:[A-M]\d{1,2})(?:(?:, | and | to )[A-M]\d{1,2})*)(?!\w)", re.IGNORECASE
)
_A_COMPUTER = re.compile(r"\bM\d(?= (?:Max|Pro|Ultra|chip|Mac))|(?<=Apple )M\d\b")
_NOT_A_MARK = re.compile(
    r"\b(?:Tables?|Figures?|Figs?\.?|Algorithm|Appendix|Sections?|sections?|Videos?) ([A-M]\d{1,2})\b"
)
_MARK = re.compile(r"(?<![\w#^|*-])([A-M]\d{1,2})(?![\w-])")
_OF_A_QUESTION = re.compile(r"Q\d{3}`? (\([^)\n]*\))")
_TOKEN = re.compile(r"[A-Za-z][A-Za-z0-9_]{1,24}")
_ID = re.compile(r"(?<![\w#^|-])([QD]\d{3})(?![\w-])")
_CITED = re.compile(
    r"(?<![\w-])((?:[Vv]on |[Dd]e |[Vv]an )?[A-Z][\w'-]+)"
    r"(?: et al\.?| and [A-Z][\w'-]+)?,? ((?:19|20)\d\d)(?!\d)"
)
_DATE_LINE = re.compile(r"^\s*-\s+\*{0,2}(?:Note, )?\d{4}-\d{2}-\d{2}")


@dataclass(frozen=True)
class Mention:
    path: Path
    line: int
    start: int
    end: int
    text: str
    """The words as they stand in the note."""
    target: str
    link: str
    """What `--write` puts in their place."""
    kind: str
    """file, id, cite, type, transmitter, mark or name."""
    sure: bool
    context: str = ""
    """A few words either side, links taken off: how a mention is known again after edits."""


@dataclass
class Found:
    mentions: list[Mention]
    cited: Counter[str]
    """Sources cited by author and year that have no note."""
    files: Counter[str]
    """Files named as `x.md` that are no note."""
    tokens: Counter[str]
    """Single words in code that led to no note: a cell type may be among them."""


class _Targets:
    """What a mention can lead to, worked out once from the notes."""

    def __init__(self, notes: list[Note]) -> None:
        self.notes = {note.name: note for note in notes if note.kind != "page"}
        self.files: dict[str, str] = {}
        self.folders: dict[str, str] = {}
        self.ids: dict[str, str] = {}
        self.cites: dict[str, str] = {}
        self.types: list[str] = []
        self.words: dict[str, str] = {}
        self.names: dict[str, str] = {}
        self.headings: dict[str, dict[str, str]] = {}
        self.marks: set[str] = set()
        for name, note in self.notes.items():
            self.files[name.casefold()] = name
            self.files[name.replace(" ", "-").casefold()] = name
            parts = note.path.parts
            folder = parts[parts.index("vault") + 1] if "vault" in parts else ""
            if note.kind == "source" and note.path.parent.name != "source":
                self.folders[note.path.parent.name] = name
                for cited in [name, *note.listed("aliases")]:
                    if re.fullmatch(r".+ (?:19|20)\d\d", cited):
                        self.cites[cited.casefold()] = name
            identifier = re.match(r"([QD]\d{3}) ", name)
            if identifier:
                self.ids[identifier.group(1)] = name
            if note.kind == "cell-type":
                self.types.append(name)
            if note.kind == "transmitter":
                for word in [name, *note.listed("aliases")]:
                    self.words[word.casefold()] = name
            dated = folder in DATED_FOLDERS
            if " " in name and not (dated or identifier or note.kind == "source"):
                self.names[name.casefold()] = name
            if note.kind in ABOUT_KINDS or note.kind == "subject":
                for alias in note.listed("aliases"):
                    if " " in alias:
                        self.names.setdefault(alias.casefold(), name)
            numbered = re.findall(r"^#{2,4} ((\d+)\. [^\n]*?)\s*$", note.body, re.MULTILINE)
            if numbered:
                self.headings[name] = {}
                for heading, number in numbered:
                    if not re.search(r"[|#^\[\]`*_]", heading):
                        self.headings[name].setdefault(number, heading)
        for old, new in FORMER.items():
            if new in self.notes:
                self.files[old] = new
        limitations = self.notes.get("limitations")
        if limitations is not None:
            self.marks = set(re.findall(r" \^([A-M]\d{1,2})\s*$", limitations.body, re.MULTILINE))
        self.types.sort(key=len, reverse=True)

    def file(self, folders: str, stem: str) -> str | None:
        """The note a file's name leads to: `fidelity`, `plan-research/R2-body-world`."""
        key = name_of(stem).casefold()
        if key == "readme" or key == "index":
            parent = folders.rstrip("/").split("/")[-1] if folders else ""
            return self.folders.get(parent)
        return self.files.get(key)


def _written(target: str, anchor: str, shown: str, dated: bool, table: bool) -> str:
    bar = "\\|" if table else "|"
    place = f"{target}#{anchor}" if anchor else target
    if not anchor and shown == target:
        return f"[[{target}]]"
    return f"[[{place}{bar}{shown}]]"


def _bare(text: str) -> str:
    """Text with its links and code marks taken off, so that it reads the same after linking."""
    text = re.sub(r"\[\[(?:[^\]|]*?\\?\|)?([^\]|]*)\]\]", r"\1", text)
    return re.sub(r"\s+", " ", text.replace("`", ""))


def _lines(note: Note) -> list[tuple[int, str]]:
    """The lines of a note that may be given links: (line number, text)."""
    out: list[tuple[int, str]] = []
    fenced = False
    skipping = False
    start = note.first_line
    for offset, line in enumerate(note.body.split("\n")):
        if _FENCE.match(line):
            fenced = not fenced
            continue
        if line.startswith("#"):
            if line.startswith("## "):
                skipping = line[3:].strip() in WRITTEN
            continue
        if fenced or skipping or not line.strip():
            continue
        out.append((start + offset, line))
    return out


def _in_note(note: Note, targets: _Targets, found: Found) -> None:
    parts = note.path.parts
    folder = parts[parts.index("vault") + 1] if "vault" in parts else ""
    everywhere_dated = folder in DATED_FOLDERS
    for number, line in _lines(note):
        dated = everywhere_dated or bool(_DATE_LINE.match(line))
        table = line.lstrip().startswith("|")
        taken: list[tuple[int, int]] = [m.span() for m in _PROTECTED.finditer(line)]
        taken += [m.span(1) for m in _OF_A_QUESTION.finditer(line)]
        taken += [m.span(1) for m in _NOT_A_MARK.finditer(line)]
        taken += [m.span() for m in _A_COMPUTER.finditer(line)]

        def free(start: int, end: int, taken: list[tuple[int, int]] = taken) -> bool:
            return all(end <= a or start >= b for a, b in taken)

        def add(
            start: int,
            end: int,
            target: str,
            anchor: str,
            shown: str,
            kind: str,
            sure: bool,
            *,
            line: str = line,
            number: int = number,
            dated: bool = dated,
            table: bool = table,
            taken: list[tuple[int, int]] = taken,
        ) -> None:
            if (target == note.name and not anchor) or line[max(start - 1, 0) : start] == "[":
                taken.append((start, end))  # itself; or `[x, y]`, where a link would read `[[[x`
                return
            link = _written(target, anchor, shown, dated, table)
            around = f"{_bare(line[:start])[-30:]}|{_bare(line[end:])[:30]}"
            words = line[start:end]
            found.mentions.append(
                Mention(note.path, number, start, end, words, target, link, kind, sure, around)
            )
            taken.append((start, end))

        def after(end: int, target: str, line: str = line) -> None:
            """A section, an entry or a limitation named after a file: `fidelity.md`, section 18."""
            numbered = targets.headings.get(target, {})
            locator = _LOCATOR.match(line, end)
            if locator and numbered:
                for digits in re.finditer(r"\d+", locator.group(2)):
                    heading = numbered.get(digits.group(0))
                    at = locator.start(2) + digits.start(), locator.start(2) + digits.end()
                    if heading and free(*at):
                        add(*at, target, heading, digits.group(0), "file", True)
            marks = _MARKS.match(line, end) if target == "limitations" else None
            if marks:
                for mark in re.finditer(r"[A-M]\d{1,2}", marks.group(1)):
                    at = marks.start(1) + mark.start(), marks.start(1) + mark.end()
                    if mark.group(0) in targets.marks and free(*at):
                        add(*at, "limitations", f"^{mark.group(0)}", mark.group(0), "mark", True)

        # In code: a file, a folder of a source, a number, a cell type, each the whole of the span.
        for code in _CODE.finditer(line):
            inner = code.group(1).strip()
            taken.append(code.span())
            whole = _FILE.fullmatch(inner)
            folder_of = _FOLDER.match(inner)
            target: str | None = None
            kind = "file"
            if "[[" in inner:
                continue
            if whole:
                target = targets.file(whole.group(1), whole.group(2))
                if target is None:
                    found.files[inner] += 1
            elif folder_of and folder_of.group(1) in targets.folders:
                target = targets.folders[folder_of.group(1)]
            elif inner in targets.ids:
                target, kind = targets.ids[inner], "id"
            elif inner in targets.types:
                target, kind = inner, "type"
            if target is None and _TOKEN.fullmatch(inner):
                found.tokens[inner] += 1
            if target is not None:
                taken.remove(code.span())
                shown = inner if kind != "file" or dated else target
                add(code.start(), code.end(), target, "", shown, kind, True)
                after(code.end(), target)

        for file in _BARE_FILE.finditer(line):
            target = targets.file(file.group(1), file.group(2))
            if target is not None and free(*file.span()):
                add(*file.span(), target, "", file.group(0) if dated else target, "file", True)
                after(file.end(), target)

        for identifier in _ID.finditer(line):
            target = targets.ids.get(identifier.group(1))
            if target is not None and free(*identifier.span()):
                add(*identifier.span(), target, "", identifier.group(1), "id", True)

        for cited in _CITED.finditer(line):
            if not free(*cited.span()):
                continue
            key = f"{cited.group(1)} {cited.group(2)}"
            target = targets.cites.get(key.casefold())
            if target is not None:
                add(*cited.span(), target, "", cited.group(0), "cite", True)
            elif "et al" in cited.group(0):
                found.cited[key] += 1

        for name in targets.types:
            if len(name) < 3 or (len(name) == 3 and name.isalpha()):
                continue  # `L1` is also a leg and `KC` an abbreviation: linked only in code
            for typed in re.finditer(rf"(?<![\w-]){re.escape(name)}(?![\w-])", line):
                if free(*typed.span()):
                    add(*typed.span(), name, "", name, "type", True)

        # A transmitter by its name, in any case; `GABAergic` and `glutamate-gated` are not it.
        for word, name in targets.words.items():
            for said in re.finditer(rf"(?<![\w-]){re.escape(word)}(?![\w-])", line, re.IGNORECASE):
                if free(*said.span()):
                    add(*said.span(), name, "", said.group(0), "transmitter", True)

        # A letter and a number is a limitation where it is called one ("limitations H2 and
        # H7"), in a list of what a source is for or bears on, and inside `limitations` itself.
        # Elsewhere a line that speaks of limitations makes it one, but for three letters that
        # are other things as often: H1 is a ticket's hypothesis, L1 a cell of the lamina or a
        # leg, M2 a computer. The rest is left to a reader.
        named = [m.span(1) for m in _NAMED_MARKS.finditer(line)]
        listed = bool(re.match(r"\s*- For:", line)) or "Bears on:" in line
        listed = listed or note.name == "limitations"
        spoken = "limitation" in _bare(line).casefold()  # in the words, not inside a link
        for mark in _MARK.finditer(line):
            if mark.group(1) in targets.marks and free(*mark.span()):
                called = any(a <= mark.start() < b for a, b in named)
                sure = called or listed or (spoken and mark.group(1)[0] not in "HLM")
                add(*mark.span(), "limitations", f"^{mark.group(1)}", mark.group(1), "mark", sure)

        lowered = line.casefold()
        for key, target in targets.names.items():
            at = lowered.find(key)
            while at >= 0:
                end = at + len(key)
                edges = (at == 0 or not lowered[at - 1].isalnum()) and (
                    end == len(lowered) or not lowered[end].isalnum()
                )
                if edges and free(at, end):
                    add(at, end, target, "", line[at:end], "name", False)
                at = lowered.find(key, end)


# In the repository's `tmp/`, not in the vault: it goes stale as notes change and may be deleted.
DISMISSED = Path("tmp") / "vault linking dismissed.tsv"


def dismissal(mention: Mention, root: Path) -> str:
    """How a mention judged not to be one is written down, to be passed over next time."""
    path = mention.path.relative_to(root)
    return f"{path}\t{mention.text}\t{mention.target}\t{mention.context}"


def find(notes: list[Note], root: Path | None = None) -> Found:
    """Every mention in the vault that is not a link, in the order of the notes.

    With the vault's `root`, the doubtful mentions a reader has already turned down (the file
    `DISMISSED`, in the repository the vault is in) are left out.
    """
    targets = _Targets(notes)
    found = Found([], Counter(), Counter(), Counter())
    for note in notes:
        # The vault's own README and the workflows show forms as examples.
        if note.path.parent.name != "vault" and note.kind != "workflow":
            _in_note(note, targets, found)
    found.mentions.sort(key=lambda m: (str(m.path), m.line, m.start))
    record = root.parent / DISMISSED if root is not None else None
    if root is not None and record is not None and record.is_file():
        turned_down = set(record.read_text(encoding="utf-8").split("\n"))
        found.mentions = [
            m for m in found.mentions if m.sure or dismissal(m, root) not in turned_down
        ]
    return found


def dismiss(mentions: list[Mention], root: Path) -> int:
    """Write these doubtful mentions down as turned down. How many are now on record."""
    record = root.parent / DISMISSED
    record.parent.mkdir(exist_ok=True)
    known = set(record.read_text(encoding="utf-8").split("\n")) if record.is_file() else set[str]()
    known |= {dismissal(mention, root) for mention in mentions}
    known.discard("")
    record.write_text("\n".join(sorted(known)) + "\n", encoding="utf-8")
    return len(known)


def key(mention: Mention, root: Path) -> str:
    """How a mention is named in a list given to a reader, and given back."""
    return f"{mention.path.relative_to(root)}\t{mention.line}\t{mention.text}\t{mention.target}"


def write(mentions: list[Mention]) -> int:
    """Put each mention's link in its place. The number of notes changed."""
    by_path: dict[Path, list[Mention]] = {}
    for mention in mentions:
        by_path.setdefault(mention.path, []).append(mention)
    for path, here in by_path.items():
        lines = path.read_text(encoding="utf-8").split("\n")
        for mention in sorted(here, key=lambda m: (m.line, m.start), reverse=True):
            text = lines[mention.line - 1]
            if text[mention.start : mention.end] != mention.text:
                raise ValueError(f"{path}:{mention.line}: the note changed while it was read")
            lines[mention.line - 1] = text[: mention.start] + mention.link + text[mention.end :]
        path.write_text("\n".join(lines), encoding="utf-8")
    return len(by_path)
