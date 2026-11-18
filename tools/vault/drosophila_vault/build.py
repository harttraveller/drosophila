"""Write what is written by program: each subject's claims, and the line of each link into a file."""

from pathlib import Path

from drosophila_vault.notes import (
    ABOUT_KINDS,
    RELATIONS,
    Claim,
    Note,
    file_links_in,
    line_of,
    section,
)

HEAD = "<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->"
_BACK = {"supports": "supported by", "contradicts": "contradicted by", "qualifies": "qualified by"}


def names(notes: list[Note]) -> dict[str, Note]:
    """Every name and alias a link can use, to its note. The first note to claim one keeps it."""
    known: dict[str, Note] = {}
    for note in notes:
        if note.kind != "page":
            known.setdefault(note.name, note)
    for note in notes:
        if note.kind != "page":
            for alias in note.listed("aliases"):
                known.setdefault(alias, note)
    return known


def claims_about(notes: list[Note]) -> dict[str, list[Claim]]:
    """The name of each note that claims are about, to those claims, in the order of the sources."""
    known = names(notes)
    about: dict[str, list[Claim]] = {}
    for note in notes:
        for claim in note.claims:
            for link in claim.links("about"):
                target = known.get(link.target)
                if target is not None and claim not in about.setdefault(target.name, []):
                    about[target.name].append(claim)
    return about


def _relations(notes: list[Note]) -> dict[str, list[str]]:
    """For each claim, the lines that say how other claims stand to it, both ways round."""
    lines: dict[str, list[str]] = {}
    for note in notes:
        for claim in note.claims:
            for relation in RELATIONS:
                for link in claim.links(relation):
                    other = f"{link.target}#{link.anchor}"
                    lines.setdefault(claim.ref, []).append(f"{relation} [[{other}]]")
                    lines.setdefault(other, []).append(f"{_BACK[relation]} [[{claim.ref}]]")
    return lines


def claims_section(note: Note, claims: list[Claim], notes: list[Note]) -> str:
    relations = _relations(notes)
    by_name = {n.name: n for n in notes}
    out = ["## Claims", "", HEAD, ""]
    if not claims:
        out += ["No claim yet.", ""]
    sources: list[str] = []
    for claim in claims:
        if claim.source not in sources:
            sources.append(claim.source)
    for source in sources:
        out += [f"### [[{source}]]", ""]
        conditions = by_name[source].meta.get("conditions", "")
        if conditions:
            out += [conditions, ""]
        for claim in claims:
            if claim.source != source:
                continue
            kind = "; ".join(claim.fields.get("kind", []))
            out.append(f"- [[{claim.ref}|{claim.id}]] *{kind}*. {claim.statement}")
            out += [f"    - {line}" for line in relations.get(claim.ref, [])]
        out.append("")
    return "\n".join(out)


def with_lines(text: str, note: Path) -> str:
    r"""The text with each link to a place in a file given that place's present line.

    `[body.rs](../../crates/x/body.rs) \`swing: 0.03,\`` becomes
    `[body.rs:353](../../crates/x/body.rs#L353) \`swing: 0.03,\``. A link whose file or text
    is gone is left as it is, for the check to report.
    """
    out: list[str] = []
    fenced = False
    for line in text.split("\n"):
        if line.lstrip().startswith("```"):
            fenced = not fenced
        elif not fenced:
            for link in file_links_in(line):
                file = note.parent / link.target
                at = line_of(link.text, file) if link.text and file.is_file() else 0
                if at:
                    fresh = f"[{file.name}:{at}]({link.target}#L{at}) `{link.text}`"
                    line = line.replace(link.written, fresh)
        out.append(line)
    return "\n".join(out)


def render(notes: list[Note]) -> dict[Path, str]:
    """The whole text each note should have, for the notes that would change."""
    about = claims_about(notes)
    changed: dict[Path, str] = {}
    for note in notes:
        text = note.path.read_text(encoding="utf-8")
        new_text = text
        if note.kind in ABOUT_KINDS:
            front = text[: len(text) - len(note.body)]
            new_section = claims_section(note, about.get(note.name, []), notes)
            lines = note.body.rstrip("\n").split("\n")
            span = section(note.body.rstrip("\n"), "Claims")
            if span is None:
                body = "\n".join([*lines, "", new_section])
            else:
                body = "\n".join([*lines[: span[0]], new_section, *lines[span[1] :]])
            new_text = front + body.rstrip("\n") + "\n"
        new_text = with_lines(new_text, note.path)
        if new_text != text:
            changed[note.path] = new_text
    return changed


def missing_rows(decision: Note, notes: list[Note]) -> list[Claim]:
    """The claims on a decision's subjects that its table does not have, in the sources' order."""
    known = names(notes)
    about = claims_about(notes)
    missing: list[Claim] = []
    for subject in decision.listed("subjects"):
        target = known.get(subject)
        for claim in about.get(target.name, []) if target is not None else []:
            if f"[[{claim.ref}]]" not in decision.body and claim not in missing:
                missing.append(claim)
    return sorted(missing, key=lambda claim: (claim.source, claim.id))


def with_rows(decision: Note, claims: list[Claim]) -> str:
    """The decision's whole text with a row, marked `open`, for each of these claims."""
    text = decision.path.read_text(encoding="utf-8")
    front = text[: len(text) - len(decision.body)]
    lines = decision.body.rstrip("\n").split("\n")
    span = section(decision.body.rstrip("\n"), "Claims")
    rows = [f"| [[{claim.ref}]] | open | |" for claim in claims]
    if span is None:
        lines += ["", "## Claims", "", "| Claim | | Why |", "|---|---|---|", *rows]
    else:
        last = max((i for i in range(span[0], span[1]) if lines[i].startswith("|")), default=None)
        head = [] if last is not None else ["", "| Claim | | Why |", "|---|---|---|"]
        at = (last + 1) if last is not None else span[0] + 1
        lines[at:at] = [*head, *rows]
    return front + "\n".join(lines) + "\n"
