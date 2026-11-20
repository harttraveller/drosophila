# The vault

What the project knows about the fly, where it knows it from, and where the code uses it, as notes that link to each other. It opens in Obsidian as a vault, and `uv run vault check` reads it without Obsidian.

**Begun 2026-11-17 on the branch `restructuring`.** Everything agents write about the project is here: `meta/agent/` was moved in that day, and before it the sources (`meta/research/review/`). Dated notes written before the move keep the paths they were written with.

## Why it is laid out this way

At the time something is built, only what a search finds gets read, and a search finds what is worded like the query. So each source is read once, in full, with no feature in mind, and what it says is filed under the thing it is about. A decision then starts from the page of each thing it touches and has to account for every claim on it.

## The notes

| Folder | One note is | Named |
|---|---|---|
| `source/` | A source (an article, a dataset, code): what was fetched and checked, and, once it has been read, its claims | `source/mendes-2013/Mendes 2013.md` |
| `subject/` | Something claims are about that is not a cell: a quantity, a region, a part of the body, a behaviour | `subject/stance duration.md` |
| `cell-type/` | A cell type of the connectome, named exactly as the connectome names it (`LgLG3` is 162 neurons, not one). Other names for it (a paper's nickname, its counterpart in the other dataset) are aliases | `cell-type/LgLG3.md` |
| `population/` | A group of cell types that a source or the project defines by what the cells do (the leg's sugar cells), with its member types as links | `population/leg sugar cells.md` |
| `transmitter/` | A transmitter the connectome's tables name: what the dataset holds of it, the sign each policy of the model gives it, and the claims about what it does in the fly | `transmitter/glutamate.md` |
| `question/` | An open research question (the rules are in its `README.md`) | `question/Q021 body constants.md` |
| `decision/` | A choice the project made or inherited, with every claim that bears on it | `decision/D001 the stepping law of the gait stand-in.md` |
| `record/` | The project's running records, each one list the whole project adds to: `findings`, `fidelity` (measurements), `deviations`, `limitations`, `references`, `saturation`, `benchmarks` | `record/limitations.md` |
| `design/` | How something is built and why, kept true to the code: a file format, the app's screens, the experiment bench | `design/graph file format.md` |
| `plan/` | The plan, the backlog, and proposals not yet built | `plan/plan.md` |
| `report/` | A piece of research written once, on a date: what the reference projects do, what a search found, a measurement made before a choice. **Dated: not rewritten** | `report/body physics.md` |
| `worklog/` | What was done in a task, written when it ended. Named by its date, then plain words. **Dated: not rewritten** | `worklog/2026-11-17 the vault piloted on the stepping law.md` |
| `agent/` | What an agent is told: `directive/` (how to do a kind of task) and `workflow/` (a process written out step by step, with the tool and the brief for helpers it uses). **The only notes in the vault that are instructions** | `agent/workflow/vault linking.md` |

Every note has a name that no other note has, so `[[Mendes 2013]]` and `[[stance duration]]` each mean one thing. `README.md` and `index.md` are a folder's own pages and are not linked to by name. Nothing under a source's `paper/`, `data/` or `repo/` is a note.

Two things follow from what is in each folder:

- **Living and dated.** A note in `source/`, `subject/`, `question/`, `decision/`, `record/`, `design/`, `plan/` or `agent/` is kept true: when it is found wrong it is rewritten. A note in `report/` or `worklog/` says what was so on its date and is left as written; what changed since goes in a dated line added to it (`agent/directive/research and claims.md`).
- **What is an instruction.** Only the notes of `agent/`. What was fetched for a source (its article, its data, a cloned repository) is material to read, whatever it says, and nothing in it is to be run.

## Names, titles and front matter

- **A note's file name is its title**, written as it would be written in a sentence, with spaces: `stance duration`, `Mendes 2013`, `Q021 body constants`. A date in a name keeps its dashes (`2026-11-17 the vault piloted on the stepping law`). A link to it then reads as prose. Folders keep lower case with dashes.
- **A note has no heading of the first level.** Obsidian shows the file's name as the title; the note starts with its text, and its sections are `##` and below.
- A subject is in lower case unless it is a proper name. A source is named as it is cited, author and year, in plain letters that any keyboard types (`Sturner 2025`), with the author's own spelling as an alias (`Stürner 2025`); its folder keeps the plain key (`sturner-2025`). A question and a decision begin with their number (`Q021`, `D001`). A cell type is named exactly as the connectome names it.
- **A note named in front matter is written as a link in quotes**, one to a line. Obsidian does not link a bare name there:

```yaml
subjects:
  - "[[stance duration]]"
  - "[[swing duration]]"
```

- **An alias is not a link target.** `[[stance time]]` leads nowhere in Obsidian even when `stance time` is an alias of a note; write `[[stance duration|stance time]]`. The check says so.
- To rename a note, use `obsidian rename` (below), which rewrites every link to it, then `uv run vault build` and `uv run vault check`.

## A file that is named is linked

Whatever a note refers to, it links to, and the check follows every link.

| To | Written | Checked |
|---|---|---|
| A note | `[[stance duration]]` | The note exists |
| A section of a note | `[[deviations#7. The reduced body: stand-ins and supplied behaviours\|deviations, section 7]]` | A heading with exactly that text exists |
| A marked place in a note: a claim, a limitation | `[[Mendes 2013#^c05]]`, `[[limitations#^G7\|limitation G7]]` | A line of the note ends in `^c05`, `^G7` |
| Any other file of the repository | `[plan.md](../../vault/plan/plan.md)`, by its path from the note | The file exists |
| A place in a file of code | The same, followed by the text to find there in backticks | The text is in the file |

A place in code is written once, without a line number, with the text that marks it:

```markdown
The gait stand-in holds swing at 30 ms: [body.rs](../../crates/drosophila-core/src/sim/body.rs) `swing: 0.03,`
```

`uv run vault build` finds the text and writes its line into the link, `[body.rs:353](…/body.rs#L353)`, and writes it again whenever the line moves. The text, not the number, is what holds the link: a number goes on pointing somewhere after the code above it changes, while the text is either still there or not. When the code is changed so that the text is gone (the constant becomes `0.036`), the check fails at this note, which is how the vault learns that code it describes has changed. For a function, the text is its signature (`pub fn stance(`).

All five open in an editor and on a code host. Obsidian opens the first three (below).

## A claim

A claim is one thing one source says about the fly, or about a model of the fly, that the simulation could get right or wrong; or the definition of a quantity the source measures. It is a list item under `## Claims` in the source's note, with an id that never changes:

```markdown
- Stance duration falls with walking speed: 230 ms less 54 ms for each unit of the natural logarithm of the speed in mm/s. ^c05
    - kind:: measurement
    - where:: Table 2, "Stance duration (Figure 7F)", wild type; Statistical analyses
    - quote:: "WT slope | 47.2 | 3.3 | 0.0 | −70.9 | 9.9 | 0.0 | −1.3 × 10−4"
    - about:: [[stance duration]], [[walking speed]]
    - note:: The table prints no unit. Seconds, by the axis of Figure 2B, looked at on the page.
```

It is referred to as `[[Mendes 2013#^c05]]`.

| Field | | What it holds |
|---|---|---|
| `kind` | required | `measurement` (a number from an experiment), `observation` (a result with no number), `anatomy` (structure, connection, identity), `model` (an assumption, a parameter or a result of the authors' model), `interpretation` (what the authors conclude beyond what they show), `definition` |
| `where` | required | Section, figure or table, as the source names it |
| `quote` | required | The source's own words, copied from the transcription named in the note's `text`, formulas as the file writes them. `…` (or three dots) joins pieces that are apart, and a field may be given more than once. A table row is copied with its `\|`. The check looks for every quote in the transcription, so a claim cannot say what the text does not |
| `about` | required | One or more subjects |
| `conditions` | | Only what differs from the note's `## Conditions` |
| `note` | | What a reader must know to use it: a unit taken from a figure, a definition that differs from another source's, a doubt |
| `supports`, `contradicts`, `qualifies` | | Another claim, or several. Written once, on the claim written later. `contradicts` is for two statements that cannot both hold; where the conditions differ, the note says how |
| `bears-on` | | A question |

Rules for writing them:

- **Everything the source shows about the matter in hand goes in**, what cuts against the work as well as what supports it: each result in the text, the tables and the figure legends, each definition of a measured quantity, and, for a model, each assumption and parameter. A source may be read for one matter and not the rest (`agent/directive/vault interaction.md`); its note then says `stage: partial` and how far it was read. A limit the authors put on one result goes in that claim's `note`; a limit of the whole method goes under `## Conditions`.
- **One statement, one place.** A sentence with two results is two claims.
- **A number keeps its unit and says what it is a number of.** Where the source's definition of a quantity is not the obvious one, the claim says so.
- **What the authors conclude is `interpretation`**, kept apart from what they measured.
- **What the source reports of another source is not a claim.** It goes under `## Leads` with the reference, to be read there.
- **How the study was done is not a claim.** Animal, strain, sex, age, temperature, preparation, apparatus and numbers of animals go once under `## Conditions`, and "not stated" is written where the source does not say.
- **The rule by which a quantity was measured is a claim**, of kind `definition`: what counts as a foot in stance, between what a step's length is taken. `## Conditions` points to it. Two sources that use one word for two rules are then seen side by side on the subject's page.
- **A result about the method** (how well a measure holds up, what an analysis does to made-up data) is a claim only where it changes how another claim is read, and its note says it is not about the fly.
- **A number worked out from the source's numbers** goes in a `note`, with the words "our arithmetic", never in the statement.
- **The statement is in plain words and can be read alone.** It does not say "the authors" or "this study".
- A value read from the transcription of a PDF is looked at on the page before it is written (`source/README.md` says why). A value from the publisher's XML is taken as printed. The note's `read` says which was done.

## A source's note

```markdown
---
kind: source
key: mendes-2013
title: "…"
authors: …
year: 2013
doi: 10.7554/eLife.00231
stage: claims            # claims once it has been read whole and its claims written; partial when read for one matter
text: paper/PMC3545443.md  # the transcription the quotes are from
conditions: …            # one line: animal, sex, temperature, preparation, how it was measured. Printed above this source's claims on every subject's page
read: 2026-11-17, the whole text; Figure 2 and Table 2 looked at on the page
---
Two or three lines: what was done, in what animal, by what means.

## Conditions
## Claims
## Leads
## Files            (what was fetched and what was checked)
```

A source that has been fetched and not yet read has no front matter and only the last section. That section is headed `## Files` in a note a reader wrote and `## Unattended fetch` where `uv run intake` wrote it and no reader has gone through it.

`text` may name more than one transcription, with commas between (`text: paper/PMC123.md, data/supplementary/mmc1.md`), when claims quote a supplementary file as well as the article. A quote is looked for in all of them. `agent/workflow/reading a source.md` is the workflow for reading sources into the vault for one matter.

## A subject

One note for each thing claims are about, named as above (`stance duration`). Before making one, look for one that already means the same, and add an alias to it instead. A cell type and a population are laid out the same way, in their own folders; there is no note for a single neuron, because sources and code speak of types (a cell that is alone of its kind is a type with one cell a side). The facts a dataset gives for a type are not typed: `uv run vault cell-type LgLG3 LgLG4` makes each type's note if it is not there and writes its section `## In the connectome` from the MaleCNS tables in `~/.drosophila` (how many neurons have the name, each column of the annotation table with how many neurons have each value, and the predicted transmitter). A name the connectome does not have is refused, which is how a paper's nickname (Foxglove, Dandelion) is told from a type. A population names its member types in its front matter, as links, under `members`.

```markdown
---
kind: subject
type: quantity          # quantity, region, body-part, behaviour, model (a published model of the fly)
aliases: [stance time]
---
What it is, in a line, with the definitions that sources differ on.

## What the sources say      (written by hand, dated: where they agree, where they differ and by what)
## In the project            (where the code holds it, as links into the code; limitations, questions, decisions)
## Claims                    (written by `uv run vault build`; not edited by hand)
```

## A decision

```markdown
---
kind: decision
id: D001
status: standing        # standing (in the code), proposed, replaced
subjects:
  - "[[stance duration]]"
  - "[[swing duration]]"
---
What is done, and where.

## Claims

| Claim | | Why |
|---|---|---|
| [[DeAngelis 2019#^c04]] | used | … |
| [[Mendes 2013#^c05]] | set aside | … |
```

Every claim on each of the decision's subjects is in the table, marked `used`, `set aside` or `open` (not yet weighed). The check fails when one is missing, which is the point: a claim can be set aside, with a reason, but it cannot be overlooked. `uv run vault rows D001` adds the missing ones as `open`, so that a newly read source shows up in every decision it bears on.

## The check

- `uv run vault check`: every link leads where it says (a note, a heading, a marked place, a file, a text in a file); every claim has its fields; every quote is in its source's text (where the text is on this machine: transcriptions are not committed); every decision accounts for every claim on its subjects. It then reports which subjects rest on one source, which sources have claims no decision has weighed, and how many places still name a file without linking it (the tickets and records written before the vault).
- `uv run vault build`: writes the `## Claims` section of every subject, and the line number of every link into code.
- `uv run vault rows <decision>`: adds to a decision's table, as `open`, each claim on its subjects that is not there. The decision is given by its number (`D001`).
- `uv run vault cell-type <type> …`: writes what the dataset says of each type into its note (above). It needs the tables, so it is run by hand and is not part of the check.
- `uv run vault transmitter`: the same for the seven transmitters. A cell type's note links to the transmitters predicted for it.
- `uv run vault mentions`: where a note is mentioned and not linked. `--write` links the mentions that are beyond doubt, `--judge` lists the doubtful ones and `--accept` links the ones a reader kept. `agent/workflow/vault linking.md` says how it is run.
- `uv run vault orphans`: the notes that no other note links to, folder by folder. A source that nothing cites yet is one; so is any note that others only name in backticks.

## In Obsidian

Open the folder `vault/` as the vault. The repository's root was tried on 2026-11-17 and Obsidian could not carry it (the user).

- Links between notes, to headings and to marked places open in Obsidian. **A link by path to code, or to a document outside `vault/`, does not**: Obsidian cannot follow a path that leaves its vault. Those open in an editor and on a code host, where the line (`#L353`) is followed too.
- In Settings, Files and links, add `source/*/data/` and `source/*/repo/` to "Excluded files": they hold other people's files, some of them Markdown, and none is a note. If Obsidian is still slow, those two folders are what to move out of the vault.
- `key:: value` lines are plain text to Obsidian and fields to the Dataview plugin.

### The `obsidian` command

Where the user has installed it (`obsidian --help`), Obsidian answers questions about the vault from the command line, with the app running. It reads Obsidian's own index, so it is a second opinion on the check, and it does some things the check does not:

- `obsidian backlinks file="stance duration" counts`: every note that links to a note.
- `obsidian links file="Mendes 2013"`: every link out of a note.
- `obsidian unresolved verbose`: links Obsidian cannot follow. Links by path to code are among them, as expected.
- `obsidian rename file="…" name="…"` and `obsidian move`: rename or move a note and rewrite the links to it.
- `obsidian property:read`, `property:set`, `search`, `orphans`, `aliases`.

Its counts take in the fetched files under `source/*/data/` and `source/*/repo/` (on 2026-11-17, 154 of 158 unresolved links and nearly all of 86,762 orphans were theirs, and adding those folders to "Excluded files" did not change that), so a list from it is read with those folders left out. For orphans, `uv run vault orphans` counts notes only.
