The user split `vault/agent/` into `directive/` and `workflow/`, and asked for the first workflow: review the vault for missing links (unlinked papers, cell types and so on), with a tool and helper agents as needed, written out and then run.

## What was made

- **The workflow**: [[vault linking]], in `vault/agent/workflow/`. What counts as a mention, who decides each kind, six steps, the brief for a helper.
- **The tool**: `uv run vault mentions` (`tools/vault/drosophila_vault/mentions.py`, three tests). It sorts mentions into those beyond doubt, which `--write` links, and those for a reader, which `--judge` lists, `--accept` links and `--dismiss` records as turned down so that they are not listed again.
- `uv run vault cell-type` already made a type's note from the tables; the tool lists the types that are named and have none.

## The run

| | Before | After |
|---|---|---|
| Links written by the tool as beyond doubt | | 7,054 |
| Links written after judging | | 110 |
| Doubtful mentions turned down and recorded | | 202 |
| Notes nothing links to | 137 | 67 |
| Cell-type notes | 9 | 117 |
| Places that name a file in backticks without a link | 1,579 | 762, all of them files that are not notes |

- Every link written is followed by `uv run vault check`, and Obsidian's own list of unresolved links has nothing from a note but the links by path into code.
- **108 cell types** that the notes named had no note; each was made from the MaleCNS tables and its mentions linked.
- **69 sources are cited by author and year and have no note**, Tastekin 2026 (40 times) and Sapkal 2024 (19) first. No empty notes were made for them.
- Of the 67 notes still unlinked, 56 are worklogs.

## The helper

One helper on the smallest model judged 348 doubtful mentions in about two and a half minutes and 147,000 tokens: 171 kept, 177 dropped.

- On subjects' names it was right in every case sampled: it dropped the titles of articles and kept the text.
- On letters and numbers it was uneven: in one list it kept `H4` and dropped `H8`. Looking at that sample showed two faults of the tool, not of the helper: the tool knew limitations A to H and there are A to M, and it left to judgement the marks in lists of what a source is for, which are never in doubt. Both mended; 323 more links then needed no judging.
- Of its 171, 104 were still doubtful after that and were accepted. Three it had dropped were kept by hand ([[limitations#^C1|C1]] and [[limitations#^C2|C2]] beside [[Q014 cause of runaway|Q014]], [[limitations#^K1|K1]] beside [[Q030 the tick|Q030]]). The 100 doubtful marks that the wider letters brought in were judged by hand: one kept, the rest computers (Apple M2), lamina cells and legs (L1), and rows of tables.

## Faults found by running it, all mended in the tool

- A section link written to a heading that holds code formatting does not resolve (three written, taken back).
- A name straight after an opening bracket made `[[[x]]` (one).
- "Apple M2 Max" linked to limitation [[limitations#^M2|M2]] inside `limitations` itself, and "M2 Pro" in a report (two).
- The workflow's own examples would have been linked; workflows and the vault's README are passed over.

## Not done

- Step 5, the reading pass for things referred to without their names, was not run.
- The 69 cited sources without a note are listed by `uv run vault mentions`; which of them are in the index was not checked.

## One more fault, found when this note was linked

A line that already held a link to a limitation counted as "speaking of limitations", so the next bare letter and number in it looked beyond doubt: in this note, the lamina's L1. The tool now looks for the word in the line's own words and not inside its links. The links already written were gone over for the same fault: one place had been decided that way, [[limitations#^B6|B6]] beside "gap junctions that the connectome does not contain", and it is right.
