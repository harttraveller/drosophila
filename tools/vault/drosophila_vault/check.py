"""Check that the vault holds together, and say what in it rests on little."""

import re
from dataclasses import dataclass, field
from pathlib import Path

from drosophila_vault import build
from drosophila_vault.notes import (
    ABOUT_KINDS,
    KINDS,
    RELATIONS,
    REQUIRED,
    Note,
    block_ids,
    file_links,
    headings,
    line_of,
    links,
    plain,
    quote_found,
    section,
    without_code,
)

STATUSES = {"used", "set aside", "open"}
_NAMED = re.compile(r"`[^`\s]*[A-Za-z0-9_-]+\.(?:md|rs|py|json|toml)`")


@dataclass(frozen=True)
class Problem:
    path: Path
    line: int
    text: str


@dataclass
class Report:
    problems: list[Problem] = field(default_factory=list[Problem])
    remarks: list[str] = field(default_factory=list[str])
    """What a reader should know and no check fails on."""


def _decision_rows(note: Note) -> list[tuple[int, str, str]]:
    """The rows of a decision's table of claims: (line, claim, status)."""
    rows: list[tuple[int, str, str]] = []
    span = section(note.body, "Claims")
    if span is None:
        return rows
    lines = note.body.split("\n")
    for i in range(span[0] + 1, span[1]):
        if not lines[i].startswith("|"):
            continue
        cells = [cell.strip() for cell in re.split(r"(?<!\\)\|", lines[i].strip().strip("|"))]
        found = links(cells[0]) if cells else []
        if found and len(cells) > 1:
            rows.append((note.first_line + i, f"{found[0].target}#{found[0].anchor}", cells[1]))
    return rows


def check(repository: Path, notes: list[Note]) -> Report:
    report = Report()

    def problem(note: Note, line: int, text: str) -> None:
        report.problems.append(Problem(note.path.relative_to(repository), line, text))

    known = build.names(notes)
    aliases: dict[str, Note] = {}
    by_name: dict[str, Note] = {}
    for note in notes:
        if note.kind == "page":
            continue
        if note.name in by_name:
            other = by_name[note.name].path.relative_to(repository)
            problem(note, 1, f"another note has this name: {other}")
        by_name.setdefault(note.name, note)
        for alias in note.listed("aliases"):
            owner = aliases.setdefault(alias, note)
            if owner is not note or known.get(alias, note) is not note:
                problem(note, 1, f"the alias `{alias}` is another note's name or alias")
    blocks = {note.name: block_ids(note) for note in by_name.values()}
    heads = {note.name: headings(note) for note in by_name.values()}

    for note in notes:
        for line, text in note.problems:
            problem(note, line, text)
        text = note.front + without_code(note.body)
        for number, line in enumerate(text.split("\n")):
            for link in links(line):
                target = known.get(link.target)
                at = number + 1
                if target is None and link.target in aliases:
                    name = aliases[link.target].name
                    problem(note, at, f"[[{link.target}]] is an alias: [[{name}|{link.target}]]")
                elif target is None:
                    problem(note, at, f"a link to no note: [[{link.target}]]")
                elif link.anchor.startswith("^") and link.anchor[1:] not in blocks[target.name]:
                    problem(note, at, f"a link to no such place: [[{link.target}#{link.anchor}]]")
                elif not link.anchor or link.anchor.startswith("^"):
                    continue
                elif link.anchor.split("#")[-1] not in heads[target.name]:
                    problem(note, at, f"no such heading: [[{link.target}#{link.anchor}]]")

    for note in notes:
        if not note.claims:
            continue
        seen: set[str] = set()
        # One transcription, or several with commas between them (the article and the
        # supplementary text its methods are in): a quote may be in any of them.
        text_name = note.meta.get("text", "")
        text_paths = [note.path.parent / name.strip() for name in text_name.split(",")]
        text = (
            plain("\n".join(path.read_text(encoding="utf-8") for path in text_paths))
            if text_name and all(path.is_file() for path in text_paths)
            else None
        )
        if not text_name:
            problem(note, 1, "claims, and no `text` in the front matter to find their quotes in")
        elif text is None:
            quotes = sum(len(claim.fields.get("quote", [])) for claim in note.claims)
            report.remarks.append(
                f"{note.name}: {quotes} quotes not looked for; {text_name} is not on this machine"
            )
        for claim in note.claims:
            if claim.id in seen:
                problem(note, claim.line, f"two claims are ^{claim.id}")
            seen.add(claim.id)
            for name in REQUIRED:
                if not any(value for value in claim.fields.get(name, [])):
                    problem(note, claim.line, f"^{claim.id} has no `{name}`")
            for kind in claim.fields.get("kind", []):
                if kind not in KINDS:
                    problem(note, claim.line, f"^{claim.id}: `{kind}` is not a kind of claim")
            about = claim.links("about")
            if claim.fields.get("about") and not about:
                problem(note, claim.line, f"^{claim.id}: `about` links to nothing")
            for link in about:
                target = known.get(link.target)
                if target is not None and target.kind not in ABOUT_KINDS:
                    problem(
                        note, claim.line, f"^{claim.id} is about [[{link.target}]], a {target.kind}"
                    )
            for relation in RELATIONS:
                for link in claim.links(relation):
                    if not link.anchor.startswith("^"):
                        problem(note, claim.line, f"^{claim.id}: `{relation}` names no claim")
            for link in claim.links("bears-on"):
                target = known.get(link.target)
                if target is not None and target.kind != "question":
                    problem(
                        note, claim.line, f"^{claim.id} bears on [[{link.target}]], not a question"
                    )
            if text is not None:
                for quote in claim.fields.get("quote", []):
                    if not quote_found(quote, text):
                        problem(note, claim.line, f"^{claim.id}: not in {text_name}: {quote}")

    named = 0
    for note in notes:
        for link in file_links(note):
            file = (note.path.parent / link.target).resolve()
            if not file.exists() or repository.resolve() not in file.parents:
                problem(note, link.line, f"a link to no file: {link.target}")
            elif link.text and (not file.is_file() or not line_of(link.text, file)):
                problem(note, link.line, f"`{link.text}` is no longer in {file.name}")
        named += len(_NAMED.findall(without_code(note.body, inline=False)))
    if named:
        report.remarks.append(f"{named} places name a file in backticks and do not link it")

    about = build.claims_about(notes)
    weighed: set[str] = set()
    for note in notes:
        if note.kind != "decision":
            continue
        rows = _decision_rows(note)
        for line, _, status in rows:
            if status not in STATUSES:
                problem(note, line, f"`{status}` is not one of: {', '.join(sorted(STATUSES))}")
        listed = {ref for _, ref, _ in rows}
        weighed |= {ref for _, ref, status in rows if status != "open"}
        subjects = note.listed("subjects")
        if not subjects:
            problem(note, 1, "a decision with no `subjects`")
        for subject in subjects:
            target = known.get(subject)
            if target is None or target.kind not in ABOUT_KINDS:
                problem(note, 1, f"`{subject}` in `subjects` is not a subject")
                continue
            missing = [claim.ref for claim in about.get(target.name, []) if claim.ref not in listed]
            if missing:
                problem(
                    note,
                    1,
                    f"{len(missing)} claims about {subject} are not in its table: "
                    + ", ".join(missing),
                )
        still_open = sum(1 for _, _, status in rows if status == "open")
        if still_open:
            report.remarks.append(f"{note.name}: {still_open} claims not yet weighed (`open`)")

    for path in build.render(notes):
        report.problems.append(
            Problem(
                path.relative_to(repository),
                1,
                "out of date (its claims, or the line of a link): `uv run vault build`",
            )
        )

    for note in notes:
        if note.kind in ABOUT_KINDS:
            sources = {claim.source for claim in about.get(note.name, [])}
            if len(sources) == 1:
                report.remarks.append(f"{note.name}: rests on one source ({next(iter(sources))})")
            elif not sources:
                report.remarks.append(f"{note.name}: no claim")
        if note.claims:
            unweighed = sum(1 for claim in note.claims if claim.ref not in weighed)
            report.remarks.append(
                f"{note.name}: {len(note.claims)} claims, {unweighed} weighed by no decision"
            )
    alone = len(orphans(notes))
    if alone:
        report.remarks.append(f"{alone} notes that nothing links to (`uv run vault orphans`)")
    return report


def orphans(notes: list[Note]) -> list[Note]:
    """The notes that no other note or folder page links to, in the order of their paths."""
    known = build.names(notes)
    linked: set[str] = set()
    for note in notes:
        for link in links(note.front + without_code(note.body)):
            target = known.get(link.target)
            if target is not None and target is not note:
                linked.add(target.name)
    alone = [note for note in notes if note.kind != "page" and note.name not in linked]
    return sorted(alone, key=lambda note: (str(note.path.parent), note.name))
