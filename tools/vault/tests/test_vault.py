"""The vault's reader, check and build, on small made-up vaults."""

from pathlib import Path

import pyarrow as pa
from drosophila_vault import build, celltype, check, mentions, notes
from pyarrow import feather

SOURCE = """---
kind: source
key: {key}
stage: claims
text: paper/text.md
conditions: Flies on glass at room temperature.
---
# {key}

## Claims

{claims}
## Files

- paper/text.md
"""

SUBJECT = """---
kind: subject
type: quantity
aliases: [stance time]
---
# Stance duration

## What the sources say

Nothing yet.
"""


def vault(tmp_path: Path, sources: dict[str, tuple[str, str]], extra: dict[str, str]) -> Path:
    """A repository at `tmp_path` whose vault has these sources (claims, text) and files."""
    (tmp_path / "Cargo.toml").write_text("")
    for key, (claims, text) in sources.items():
        folder = tmp_path / "vault" / "source" / key
        (folder / "paper").mkdir(parents=True)
        (folder / f"{key}.md").write_text(SOURCE.format(key=key, claims=claims))
        (folder / "paper" / "text.md").write_text(text)
    for path, text in extra.items():
        file = tmp_path / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(text)
    return tmp_path


def problems(repository: Path) -> list[str]:
    report = check.check(repository, notes.read(repository / "vault"))
    return [found.text for found in report.problems]


CLAIM = """- Stance lasts 46 ms at 30 mm/s. ^c01
    - kind:: measurement
    - where:: Table 2
    - quote:: "WT slope | 47.2 | −5.4 × 10−2"
    - about:: [[stance-duration]]
"""
TEXT = "| WT slope | *47.2*   | −5.4 × 10<sup>−2</sup> |\nfast flies (&gt;34 mm/s) and slow (&lt;20 mm/s)\n"


def test_a_claim_is_read_with_its_fields(tmp_path: Path) -> None:
    repository = vault(tmp_path, {"a-2013": (CLAIM, TEXT)}, {})
    (note,) = notes.read(repository / "vault")
    (claim,) = note.claims
    assert (claim.id, claim.ref, claim.line) == ("c01", "a-2013#^c01", 12)
    assert claim.statement == "Stance lasts 46 ms at 30 mm/s."
    assert claim.fields["kind"] == ["measurement"]
    assert [link.target for link in claim.links("about")] == ["stance-duration"]


def test_a_quote_is_found_through_emphasis_table_bars_and_tags() -> None:
    text = notes.plain(TEXT)
    assert notes.quote_found('"WT slope | 47.2 | −5.4 × 10−2"', text)
    assert notes.quote_found('"fast flies (>34 mm/s) and slow (<20 mm/s)"', text)
    assert notes.quote_found('"WT slope … slow (<20 mm/s)"', text)
    assert not notes.quote_found('"slow (<20 mm/s) … WT slope"', text)
    assert not notes.quote_found('"WT slope | 47.3"', text)


def test_a_sound_vault_has_no_problem_once_built(tmp_path: Path) -> None:
    repository = vault(
        tmp_path, {"a-2013": (CLAIM, TEXT)}, {"vault/subject/stance-duration.md": SUBJECT}
    )
    assert problems(repository) == [
        "out of date (its claims, or the line of a link): `uv run vault build`"
    ]
    read = notes.read(repository / "vault")
    for path, text in build.render(read).items():
        path.write_text(text)
    assert problems(repository) == []
    assert build.render(notes.read(repository / "vault")) == {}
    written = (repository / "vault/subject/stance-duration.md").read_text()
    assert "### [[a-2013]]\n\nFlies on glass at room temperature.\n" in written
    assert "- [[a-2013#^c01|c01]] *measurement*. Stance lasts 46 ms at 30 mm/s." in written
    assert written.index("## What the sources say") < written.index("## Claims")


def test_what_the_check_finds(tmp_path: Path) -> None:
    bad = """- A quote that is not there. ^c01
    - kind:: measurement
    - where:: Table 2
    - quote:: "WT slope | 99.9"
    - about:: [[stance time]], [[nowhere]]
- No fields but a kind that is not one. ^c02
    - kind:: guess
- No id at all.
"""
    repository = vault(
        tmp_path,
        {"a-2013": (bad, TEXT)},
        {
            "vault/subject/stance-duration.md": SUBJECT
            + "\n- [body.rs](../../src/body.rs) `fn stance`\n- [gone](../../src/gone.rs)\n- [[a-2013#Nothing]] [[a-2013#^c09]]\n"
            + "\n| in a table |\n|---|\n| [[a-2013\\|the source]] [[gone\\|x]] |\n",
            "src/body.rs": "fn swing() {}\n",
        },
    )
    found = "\n".join(problems(repository))
    assert "^c01: not in paper/text.md" in found
    assert "a link to no note: [[nowhere]]" in found
    assert "[[stance time]] is an alias: [[stance-duration|stance time]]" in found
    assert "^c02 has no `quote`" in found
    assert "`guess` is not a kind of claim" in found
    assert "a claim with no id" in found
    assert "`fn stance` is no longer in body.rs" in found
    assert "a link to no file: ../../src/gone.rs" in found
    assert "no such heading: [[a-2013#Nothing]]" in found
    assert "a link to no such place: [[a-2013#^c09]]" in found
    assert "a link to no note: [[gone]]" in found, "a bar escaped in a table ends the name"
    assert "[[a-2013\\" not in found


def test_a_decision_must_list_every_claim_on_its_subjects(tmp_path: Path) -> None:
    second = CLAIM.replace("^c01", "^c02").replace("46 ms", "29 ms")
    second += "    - contradicts:: [[a-2013#^c01]]\n"
    decision = """---
kind: decision
id: D001
status: standing
subjects:
  - "[[stance-duration]]"
---
# D001: the stance law

## Claims

| Claim | | Why |
|---|---|---|
| [[a-2013#^c01]] | used | It is the one in the code. |
"""
    repository = vault(
        tmp_path,
        {"a-2013": (CLAIM, TEXT), "b-2019": (second, TEXT)},
        {"vault/subject/stance-duration.md": SUBJECT, "vault/decision/D001-stance.md": decision},
    )
    for path, text in build.render(notes.read(repository / "vault")).items():
        path.write_text(text)
    assert problems(repository) == [
        "1 claims about stance-duration are not in its table: b-2019#^c02"
    ]
    written = (repository / "vault/subject/stance-duration.md").read_text()
    assert "    - contradicted by [[b-2019#^c02]]" in written
    assert "    - contradicts [[a-2013#^c01]]" in written
    file = repository / "vault/decision/D001-stance.md"
    file.write_text(decision + "| [[b-2019#^c02]] | set aside | Another temperature. |\n")
    assert problems(repository) == []


def test_what_was_fetched_is_not_a_note(tmp_path: Path) -> None:
    repository = vault(
        tmp_path,
        {"a-2013": (CLAIM, TEXT)},
        {
            "vault/subject/stance-duration.md": SUBJECT,
            "vault/source/a-2013/repo/code/README.md": "[[nothing]]",
            "vault/source/a-2013/data/notes.md": "[[nothing]]",
            "vault/README.md": "An example in code is not a link: `[[nothing]]`.\n",
        },
    )
    names = [note.name for note in notes.read(repository / "vault")]
    assert names == ["README", "a-2013", "stance-duration"]
    assert not any("nothing" in found for found in problems(repository))


def test_a_link_into_a_file_is_given_the_line_its_text_is_on(tmp_path: Path) -> None:
    subject = (
        SUBJECT
        + "\n- Swing: [body.rs](../../src/body.rs) `swing: 0.03,` and [the text](../README.md).\n"
    )
    repository = vault(
        tmp_path,
        {"a-2013": (CLAIM, TEXT)},
        {
            "vault/subject/stance-duration.md": subject,
            "vault/README.md": "Shown, not meant: `[gone](../src/gone.rs)`. In a fence nothing is rewritten:\n\n```\n[body.rs](../src/body.rs) `swing: 0.03,`\n```\n",
            "src/body.rs": "struct Shape {\n    swing: 0.03,\n}\n",
        },
    )
    changed = build.render(notes.read(repository / "vault"))
    assert list(changed) == [repository / "vault/subject/stance-duration.md"]
    for path, text in changed.items():
        path.write_text(text)
    written = (repository / "vault/subject/stance-duration.md").read_text()
    assert (
        "- Swing: [body.rs:2](../../src/body.rs#L2) `swing: 0.03,` and [the text](../README.md)."
        in written
    )
    assert problems(repository) == []
    (repository / "src/body.rs").write_text(
        "// a new first line\nstruct Shape {\n    swing: 0.03,\n}\n"
    )
    assert problems(repository) == [
        "out of date (its claims, or the line of a link): `uv run vault build`"
    ]
    (repository / "src/body.rs").write_text("struct Shape {\n    swing: 0.036,\n}\n")
    assert problems(repository) == ["`swing: 0.03,` is no longer in body.rs"]


def test_a_note_named_in_front_matter_is_a_link_and_is_checked(tmp_path: Path) -> None:
    decision = """---
kind: decision
id: D002
subjects:
  - "[[stance-duration]]"
  - "[[no such subject]]"
---
Nothing is decided.
"""
    repository = vault(
        tmp_path,
        {"Özdil 2025": (CLAIM, TEXT)},
        {
            "vault/subject/stance-duration.md": SUBJECT,
            "vault/decision/D002 a name with spaces.md": decision,
        },
    )
    read = notes.read(repository / "vault")
    for path, text in build.render(read).items():
        path.write_text(text)
    (found,) = [note for note in read if note.kind == "decision"]
    assert found.listed("subjects") == ["stance-duration", "no such subject"]
    assert found.name == "D002 a name with spaces"
    text = "\n".join(problems(repository))
    assert "a link to no note: [[no such subject]]" in text
    assert "1 claims about stance-duration are not in its table: Özdil 2025#^c01" in text
    assert "`no such subject` in `subjects` is not a subject" in text


def test_a_note_nothing_links_to_is_an_orphan(tmp_path: Path) -> None:
    repository = vault(
        tmp_path,
        {"a-2013": (CLAIM, TEXT)},
        {
            "vault/subject/stance-duration.md": SUBJECT,
            "vault/subject/alone.md": "It links to itself, [[alone]], and that does not count.\n",
            "vault/question/README.md": "| [[Q001 a question\\|Q001]] |\n",
            "vault/question/Q001 a question.md": "Asked.\n",
        },
    )
    read = notes.read(repository / "vault")
    assert [note.name for note in check.orphans(read)] == ["a-2013", "alone"]


def test_a_cell_types_facts_are_counted_from_the_tables(tmp_path: Path) -> None:
    annotations = pa.table({
        "bodyId": [1, 2, 3, 4],
        "type": ["LgLG4", "LgLG4", "LgLG4", "DNa02"],
        "class": ["gustatory", "gustatory", None, None],
        "rootSide": ["L", "R", "L", None],
        "exitNerve": [None, None, None, None],
    })
    transmitters = pa.table({
        "body": [1, 2, 3, 9],
        "celltype_predicted_nt": ["acetylcholine"] * 4,
        "predicted_nt": ["acetylcholine", "glutamate", "acetylcholine", "gaba"],
        "consensus_nt": ["acetylcholine"] * 4,
    })
    feather.write_feather(annotations, tmp_path / celltype.ANNOTATIONS)
    feather.write_feather(transmitters, tmp_path / celltype.TRANSMITTERS)
    found = celltype.facts(tmp_path, ["LgLG4", "no such type"])
    assert list(found) == ["LgLG4"]
    assert found["LgLG4"][1:] == [
        "- Neurons of this type: 3.",
        "- `class`: gustatory (2), none (1).",
        "- `rootSide`: L (2), R (1).",
        "- Transmitter predicted for the type (`celltype_predicted_nt`): [[acetylcholine]] (3).",
        "- Transmitter predicted neuron by neuron (`predicted_nt`): [[acetylcholine]] (2), [[glutamate]] (1).",
        "- Transmitter the table settles on (`consensus_nt`): [[acetylcholine]] (3).",
    ]
    folder = tmp_path / "vault" / "cell-type"
    path = celltype.write(folder, "LgLG4", found["LgLG4"])
    text = path.read_text()
    assert text.startswith("---\nkind: cell-type\n---\n## In the connectome\n")
    path.write_text(text.replace("Not yet written.", "Written by hand.", 1))
    celltype.write(folder, "LgLG4", ["- Neurons of this type: 4."])
    again = path.read_text()
    assert "- Neurons of this type: 4.\n\n## What the sources say\n\nWritten by hand." in again
    assert "- Neurons of this type: 3." not in again
    by_transmitter = celltype.transmitter_facts(tmp_path)
    assert by_transmitter["acetylcholine"][1:] == [
        (
            "- Neurons the table settles on it (`consensus_nt`): 3 of the 3 that have a row; "
            "4 neurons are annotated."
        ),
        "- Cell types predicted to use it (`celltype_predicted_nt`): 1.",
        "- The types with most such neurons: `LgLG4` (3).",
    ]
    assert by_transmitter["GABA"][1].startswith(
        "- Neurons the table settles on it (`consensus_nt`): 0"
    )
    made = celltype.write(tmp_path / "vault" / "transmitter", "GABA", [], "transmitter", ("gaba",))
    assert made.read_text().startswith("---\nkind: transmitter\naliases:\n  - gaba\n---\n")


def mention_vault(tmp_path: Path, text: str, dated: str = "") -> Path:
    files = {
        "vault/subject/stance-duration.md": SUBJECT,
        "vault/subject/stance duration.md": SUBJECT.replace("aliases: [stance time]\n", ""),
        "vault/record/fidelity.md": "## 18. Sugar on the legs\n\nMeasured.\n",
        "vault/record/limitations.md": "- **G7. The gait.** As in G8. ^G7\n- **G8. More.** ^G8\n- **M2. On an Apple M2 Max, Table G8 aside.** ^M2\n",
        "vault/question/Q021 body constants.md": "Asked. It is Q021 itself.\n",
        "vault/cell-type/LgLG3.md": "---\nkind: cell-type\n---\nA type.\n",
        "vault/plan/plan.md": text,
        "vault/worklog/2026-11-14 a day.md": dated,
    }
    del files["vault/subject/stance-duration.md"]
    claim = CLAIM.replace("stance-duration", "stance duration")
    return vault(tmp_path, {"Mendes 2013": (claim, TEXT)}, files)


def test_mentions_beyond_doubt_are_written_as_links(tmp_path: Path) -> None:
    text = """See `fidelity.md`, section 18, and `meta/agent/docs/fidelity.md` (Q021; `Q021`).
By Mendes et al. 2013 and Mendes 2013, `LgLG3` and LgLG3 fire (`limitations.md`, G7 and G8).
| A table | names fidelity.md and limitation G8 |
The stance duration is long, as plan.md says of H1 and of G7.
Beside a link, [[limitations#^G8|G8]], a bare G7 is still for a reader.

## A heading about Q021 and fidelity.md

```
`fidelity.md` in a fence, Q021
```
Linked already: [[fidelity]], [Q021](plan.md), `[[Mendes 2013]]`, and `a longer fidelity.md span`.
"""
    repository = mention_vault(tmp_path, text, "On the day, `fidelity.md` and Q021 and LgLG3.\n")
    read = notes.read(repository / "vault")
    found = mentions.find(read)
    sure = [m for m in found.mentions if m.sure]
    judged = [(m.text, m.target) for m in found.mentions if not m.sure]
    assert judged == [
        ("stance duration", "stance duration"),
        ("G7", "limitations"),
        ("G7", "limitations"),
    ]
    mentions.write(sure)
    written = (repository / "vault/plan/plan.md").read_text().split("\n")
    assert written[0] == (
        "See [[fidelity]], section [[fidelity#18. Sugar on the legs|18]], and [[fidelity]] "
        "([[Q021 body constants|Q021]]; [[Q021 body constants|Q021]])."
    )
    assert written[1] == (
        "By [[Mendes 2013|Mendes et al. 2013]] and [[Mendes 2013]], [[LgLG3]] and [[LgLG3]] fire "
        "([[limitations]], [[limitations#^G7|G7]] and [[limitations#^G8|G8]])."
    )
    assert written[2] == "| A table | names [[fidelity]] and limitation [[limitations#^G8\\|G8]] |"
    assert written[3] == "The stance duration is long, as plan.md says of H1 and of G7."
    assert written[4:11] == text.split("\n")[4:11], "a heading and a fence are left as they are"
    day = (repository / "vault/worklog/2026-11-14 a day.md").read_text()
    assert day == (
        "On the day, [[fidelity|fidelity.md]] and [[Q021 body constants|Q021]] and [[LgLG3]].\n"
    )
    assert (repository / "vault/question/Q021 body constants.md").read_text().count("[[") == 0
    limits = (repository / "vault/record/limitations.md").read_text()
    assert limits.startswith("- **G7. The gait.** As in [[limitations#^G8|G8]]. ^G7")
    assert "On an Apple M2 Max, Table G8 aside." in limits, "a computer and a table are not marks"
    for path, new in build.render(notes.read(repository / "vault")).items():
        path.write_text(new)
    assert problems(repository) == []
    assert not [m for m in mentions.find(notes.read(repository / "vault")).mentions if m.sure]


def test_what_is_cited_or_named_and_has_no_note_is_counted(tmp_path: Path) -> None:
    text = "By Thoma et al. 2016 and Thoma et al. 2016 (`saturation.md`), `DNa02` and `f64`.\n"
    repository = mention_vault(tmp_path, text)
    found = mentions.find(notes.read(repository / "vault"))
    assert found.cited == {"Thoma 2016": 2}
    assert found.files == {"saturation.md": 1}
    assert found.tokens == {"DNa02": 1, "f64": 1}


def test_a_mention_turned_down_is_not_listed_again(tmp_path: Path) -> None:
    text = "The stance duration is long (Q021).\nNo fly's stance duration is this.\n"
    repository = mention_vault(tmp_path, text)
    root = repository / "vault"
    found = mentions.find(notes.read(root), root)
    doubtful = [m for m in found.mentions if not m.sure]
    assert [m.line for m in doubtful] == [1, 2]
    assert mentions.dismiss(doubtful[1:], root) == 1
    assert (repository / "tmp" / "vault linking dismissed.tsv").is_file()
    mentions.write([m for m in found.mentions if m.sure])
    again = mentions.find(notes.read(root), root)
    assert [(m.line, m.text) for m in again.mentions] == [(1, "stance duration")]


def test_a_transmitter_is_linked_by_its_name_in_any_case(tmp_path: Path) -> None:
    text = "Glutamate and gaba inhibit; a GABAergic, glutamate-gated cell is neither named.\n"
    repository = mention_vault(tmp_path, text)
    for name, front in (("glutamate", ""), ("GABA", "aliases:\n  - gaba\n")):
        note = repository / "vault" / "transmitter" / f"{name}.md"
        note.parent.mkdir(exist_ok=True)
        note.write_text(f"---\nkind: transmitter\n{front}---\nA transmitter.\n")
    found = mentions.find(notes.read(repository / "vault"))
    named = [(m.text, m.link) for m in found.mentions if m.kind == "transmitter"]
    assert named == [
        ("Glutamate", "[[glutamate|Glutamate]]"),
        ("gaba", "[[GABA|gaba]]"),
    ]


def test_a_quote_may_be_in_any_of_the_texts_a_note_names(tmp_path: Path) -> None:
    claim = CLAIM.replace(
        "    - about::", '    - quote:: "the time constant was 20 ms"\n    - about::', 1
    )
    repository = vault(
        tmp_path, {"a-2013": (claim, TEXT)}, {"vault/subject/stance-duration.md": SUBJECT}
    )
    note = repository / "vault" / "source" / "a-2013" / "a-2013.md"
    assert any("20 ms" in found for found in problems(repository))
    supplement = repository / "vault" / "source" / "a-2013" / "data" / "methods.md"
    supplement.parent.mkdir(parents=True)
    supplement.write_text("In the model the time constant was 20 ms.\n")
    note.write_text(
        note.read_text().replace("text: paper/text.md", "text: paper/text.md, data/methods.md")
    )
    assert not any("20 ms" in found for found in problems(repository))


def test_a_ticket_is_a_question_whatever_kind_of_question_it_says_it_is(tmp_path: Path) -> None:
    claim = CLAIM.replace("    - about::", "    - bears-on:: [[Q001 the stance]]\n    - about::", 1)
    repository = vault(
        tmp_path,
        {"a-2013": (claim, TEXT)},
        {
            "vault/subject/stance-duration.md": SUBJECT,
            "vault/question/Q001 the stance.md": "---\nid: Q001\nkind: both\n---\nWhat is it?\n",
        },
    )
    assert not any("not a question" in found for found in problems(repository))
