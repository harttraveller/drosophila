---
kind: workflow
---
How to find the places where a note is mentioned and not linked, and link them. A note that is only named is invisible to the graph: nothing leads to it, and it does not show among the notes that bear on a thing.

Run it after many notes have been added or moved, after a source has been read into the vault, and whenever `uv run vault check` reports many notes that nothing links to.

## What counts

| A mention | Example | Who decides |
|---|---|---|
| A note's file, by its name or an old path | `fidelity.md`, `meta/agent/docs/fidelity.md` | the tool |
| A section or an entry named after a file | `fidelity.md`, section 18 | the tool |
| A question's or a decision's number | Q021, D001 | the tool |
| A source cited as it is named | Mendes et al. 2013 | the tool |
| A cell type by its exact name | `LgLG3`, LgLG3 | the tool. A name of one or two letters and a number (`L1` is also a leg) only where it is in code |
| A limitation's letter and number, where the line says it is one | limitation G7; "For: Q021, G7"; "Bears on: A2" | the tool |
| A letter and a number elsewhere | "(H3)" | a reader: tickets and [[saturation]] number their hypotheses the same way |
| A note's name, or an alias, in running text | "the stance duration falls" | a reader: it may be a title of an article, or the words used loosely |
| A thing referred to without its name | "the decision on the stepping law" | a reader, on a reading pass |

Never linked: front matter, a heading, fenced code, the claims of a source (a quote is the source's words), a section a program writes, and the vault's own `README.md`, whose forms are examples.

In a dated note ([[2026-11-17 the vault piloted on the stepping law|a worklog]], a report, a line that begins with a date) the words stay as written and become the link's text. Elsewhere the link is the note's name.

## Steps

1. **Count.** `uv run vault mentions` and `uv run vault orphans`. Note the numbers; the worklog gets them before and after.
2. **Link what is beyond doubt.** `uv run vault mentions --write`, then `uv run vault build` and `uv run vault check`. The check must pass: every link written leads to a note, a heading or a marked place that exists.
3. **Make the notes that are missing.**
    - Cell types: `uv run vault mentions` lists the types of the connectome that the notes name and that have no note. `uv run vault cell-type <names>` makes them from the dataset's tables. Then step 2 again.
    - Sources: it also lists the sources cited by author and year that have no note. A source gets a note when it is fetched (the index, `source/index.md`); one that is cited often and not in the index is added there. Do not make an empty note for a source so that a link has somewhere to go.
4. **Judge the rest.** `uv run vault mentions --judge > list.tsv` writes one line for each doubtful mention: the note, the line, the words, the note they may mean. A reader keeps the lines that are true mentions and gives them back: `uv run vault mentions --accept kept.tsv`. For more than a few dozen, give the list to helper agents on a small model, a few hundred lines each, with the brief below. Then `build` and `check`.
5. **A reading pass, for what no pattern finds.** For the notes that changed most since the last run, a helper reads each note and proposes links for things referred to without their names. It proposes; it does not edit. Proposals are checked against the note before they are written.
6. **Count again**, and write both counts in the worklog with what was left unlinked and why.

## The brief for a helper that judges

> You are given a list of places in a set of notes where some words may refer to another note. For each line of the list, decide whether to keep it. Each line is: the note's path under `vault/`, the line number, the words, and the note they may mean.
>
> Open the note and read the line and what is around it. Keep the line only if the words there refer to the very thing the other note is about.
>
> - A letter and a number (H3, C2) is a limitation only if it means an entry of `record/limitations.md` with that mark. In a ticket (`question/`), in `record/saturation.md` and in a report, H1, H2 and so on are usually that document's own hypotheses, and E1, E2 a list of experiments: drop those. If the line names limitations, or lists marks from several letters beside question numbers, keep it.
> - A subject's name (stance duration, walking speed) is kept where the text speaks of that quantity or behaviour in the fly. Drop it inside the title of an article, inside words quoted from a source, and where it is part of a longer name.
> - If you cannot tell, drop it.
>
> Change no file under `vault/`. Write the lines you keep, unchanged, one to a line, into the file you are told to write, and report how many you kept, how many you dropped, and the three you were least sure of.

## What the tool cannot see

- It reads names, not meanings. "The stepping law" is not linked to D001 unless someone writes it.
- A cited source with no note is counted, not linked.
- Whether a link is worth having. Every mention of a note's file, number or exact name is linked, not the first only, because a link is how the other note learns it was mentioned.
