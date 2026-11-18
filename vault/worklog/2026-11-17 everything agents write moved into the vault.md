The user, after the pilot: move everything under `meta/agent/` into the vault, since the vault is the agent's to write and will be published; map each document to a folder that fits, and keep the worklog as a folder. Done on the branch `restructuring`.

## Where each thing went

| From `meta/agent/` | To `vault/` | Why there |
|---|---|---|
| `directives/` | `agent/` | How an agent is to do a kind of task. The only notes that are instructions |
| `worklog/` (61 notes) | `worklog/` | Dated |
| [[app design\|docs/app-design.md]] and its folder of mocks, [[graph file format\|graph-file-format.md]], [[bench\|bench.md]], [[sign policy explained\|sign-policy-explained.md]] | `design/` | How something is built, kept true to the code |
| [[plan\|docs/plan.md]], [[backlog\|backlog.md]], [[dsl proposal\|dsl-proposal.md]] | `plan/` | What is to be done, and a proposal not built |
| [[references\|docs/references.md]], [[saturation\|saturation.md]], [[benchmarks\|benchmarks.md]] | `record/` | Running records, beside the four already there |
| [[research and design\|docs/research-and-design.md]], [[reference review\|reference-review.md]] and its eight parts, [[body physics\|body-physics.md]], [[body engine review\|body-engine-review.md]], `plan-research/`, `literature-sources/` | `report/` | Research written once, on a date |

The user had suggested `agents/` and a single `docs/`. The folders of the vault are all in the singular, so it is `agent/`; and three folders took the place of one `docs/` because whether a note is living or dated decides how it is kept (the research directive), and the folder now says which.

- 110 files moved and named as titles; 96 top headings removed. A worklog keeps the dashes of its date, at the user's word.
- Paths rewritten in `AGENTS.md`, in the files of code and tools that name a document in a comment, and in living notes. Dated notes (`report/`, `worklog/`) keep the paths they were written with.
- `AGENTS.md` now says the vault is the project's brain, where each kind of write-up goes, and that only `vault/agent/` holds instructions.
- `uv run check` passed after the move.

## Orphans, without Obsidian

The user's "Excluded files" did not change what the `obsidian` command counts (158 unresolved links, 86,762 orphans, almost all from fetched files). `uv run vault orphans` now lists the notes that no other note links to: 135. Nearly all are there because the older documents name each other in backticks and do not link (1,579 places, counted by the check).

## Cell types

The user asked where the cell-type folder had gone: it was in the conventions and empty.

- `uv run vault cell-type <type> …` writes a type's section "In the connectome" from the MaleCNS tables (`tools/vault/drosophila_vault/celltype.py`, one test).
- Nine types written, the ones [[Q022 leg taste cells|Q022]] and [[Q026 leg sugar goes nowhere|Q026]] are about: [[LgLG3]], [[LgLG4]], [[LgAG2]], [[LgAG1]], [[AN01B004]], [[AN05B106]], [[DNg103]], [[MN9]], [[MN11D]]; and the population `leg sugar cells`. The two tickets link to them.
- What the hand-written parts say is taken from the two tickets and the record, and says so. Tastekin 2026 has not been read into the vault, so these types have no claims yet.
- Seen while generating: [[LgLG4]] is 43 neurons by name and 42 by class and subclass (one has the subclass `taste bristle` and no class); [[Q022 leg taste cells|Q022]]'s 42 was the second count, and the harness drives all 43. [[MN9]]'s FlyWire name is `CB0701`. "Dandelion" is not a type of the connectome.
- `uv run check python` passes.

## Not done

- The 1,579 places that name a note in backticks are not turned into links.
- [[references|references.md]] still lists each article in one file; an article gets a note of its own in `source/` when it is read.
- The cheaper-model comparison for reading sources, and Tastekin 2026.
