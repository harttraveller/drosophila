How an agent reads the vault and adds to it while doing the project's work. The layout and the forms are in the vault's `README.md`; this is when and what.

## The vault grows with the work, not ahead of it

Sources are fetched ahead (the index, `source/index.md`). They are **read into the vault when a piece of work needs them**, and what goes in is what that work found useful, so that what the graph holds was worth holding. Nothing is read in bulk to fill it.

That leaves one risk, which is the reason the vault exists: reading only what a search happens to find. It is met by where the reading starts, not by reading everything first.

## Before deciding how something is built or what something means

1. **Name what the work touches**: the questions (Q021), the limitations (G7), the subjects, cell types and transmitters.
2. **Read their notes.** Each lists the claims already made about it and the decisions that weighed them. `obsidian backlinks file="…"` and `uv run vault orphans` show what else points there.
3. **Find every source the index lists for those questions and limitations.** Each source in the index says what it is for ("For: Q021, G7"). Those are the sources to read, all of them, and not only the ones a search for a phrase turns up. A search of the transcriptions is a second way in, never the only one.
4. **Read each of those sources that has not been read**, in its transcription, and write what it says about the matter in hand as claims in its note (below). A source that is listed and cannot be read (not fetched, or not to be had) is named in the decision as not read.
5. **Write the decision** with every claim on its subjects in its table, used or set aside with the reason (`uv run vault rows`).

## What goes in when a source is read

- **Claims about the matter in hand, and all of them**: what supports the way the work is going and what cuts against it. A claim that is left out because it is inconvenient is the failure this vault is for.
- **Not the whole article.** What it says about other things waits until work needs it. The note's front matter says how far it was read (`stage: partial`, and `read:` with the sections and the subject), so that the next reader knows the rest is unread.
- The definitions the claims rest on (what the source counts as stance, as a step) and the conditions (animal, sex, temperature, preparation), always.
- A subject, a cell type or a population gets a note when a claim needs it. A source gets its note when it is fetched. No empty note is made so that a link has somewhere to go.
- What the work itself finds goes where it always went: an observation in [[findings]], a measurement in [[fidelity]], a limit in [[limitations]], something not known in a ticket.

## After adding

- `uv run vault build`, then `uv run vault check`: every quote is in its source, every link leads somewhere.
- After many notes, the workflow [[vault linking]].
- A worklog says which sources were read, how far, and which were listed and left unread.

## Helpers

Reading sources is given to helper agents on a small model (the user's instruction, 2026-11-17). A helper gets the conventions, one finished note as an example, the source's transcription, and the matter in hand. Its quotes are checked by the program; a sample of its statements is read against the text before its claims are relied on.
