The user's worry: with hundreds of papers, an agent building something reads what a search finds and fixes on a few. Their proposal: one place of linked notes for claims, sources, data and code. Piloted the same day on the branch `restructuring`, on one question ([[Q021 body constants|Q021]], the reduced body's constants) and the two articles behind its stepping law.

## What was built

- **`vault/`** (the user made the folder; it is what Obsidian opens. The repository's root was tried, so that code would be inside the vault, and Obsidian could not carry it). `vault/README.md` is the convention. Moved in, with paths rewritten in living text and dated notes where dated records keep the old path:
    - `meta/research/review/` is `vault/source/`, and each source's `README.md` is a note named for its key. The uncommitted `paper/`, `data/` and `repo/` folders (364 GB) moved on disk with it, so they are at the new place on every branch.
    - `meta/agent/questions/` is `vault/question/`.
    - [[findings|findings.md]], [[fidelity|fidelity.md]], [[deviations|deviations.md]] and [[limitations|limitations.md]] are in `vault/record/`. Each of the 105 limitations ends in a mark (`^G7`) so that it can be linked. This move reached two comments in the core, the `settled` preset's description, and three Python files.
- **`tools/vault`** (`uv run vault check | build | rows`), a step of `uv run check`. Seven tests.
    - `check`: every link leads where it says (a note, a heading, a marked place, a file, a text in a file of code); every claim has its fields; **every quote of every claim is in the source's transcription**; every decision lists every claim on its subjects.
    - `build`: writes each subject's list of claims, and the line number of each link into code.
    - `rows`: adds to a decision, as `open`, the claims it has not listed.
- **Two sources read in full**: [[Mendes 2013]] (37 claims, by the main agent) and [[DeAngelis 2019]] (94 claims, by a helper agent given only the conventions and the first note as an example). 13 subjects, one population, one decision ([[D001 the stepping law of the gait stand-in|D001]]).
- The research directive has the steps for reading a source into the vault.

## What the user decided along the way

- Cell types and populations get folders of their own (`cell-type/`, `population/`); no note for a single neuron. In the conventions; one population so far.
- **Whatever a note refers to, it links to.** A place in code is a link by path with the text to find there; the build writes the line number and keeps it current. The first form (`code::` lines) is gone.
- Obsidian opens `vault/`, so links by path to code open in an editor and not in Obsidian.

## What the pilot showed about the method

- **The quote check earns its place.** On its first run it found nine quotes the main agent had miscopied from the transcription (emphasis marks, rows of a table read across the wrong columns).
- **The conventions were enough for a helper.** All 94 of its claims passed the check as written. It asked for nothing and listed eleven places where it had to decide for itself; the ones that matter are now in the conventions (the rule by which a quantity was measured is a claim; a number worked out by us goes in a note; a result about the method).
- **A second source shows up where it should.** With [[DeAngelis 2019]] in, the check failed on [[D001 the stepping law of the gait stand-in|D001]] until its 73 new claims on [[D001 the stepping law of the gait stand-in|D001]]'s subjects were in the table.
- **It does not catch arithmetic.** The main agent wrote in five places that one stance law is "longer at every speed"; the two laws meet at about 7 mm/s. Found by recomputing, not by the check. Numbers of ours are marked "our arithmetic" so that they can be told from the source's.
- **Cost.** One article is 40 to 90 claims. The helper used about 250,000 tokens and 17 minutes for an article of 26,000 words. At that rate the 590 sources of the index are of the order of 150 million tokens, so which sources are read in full, and in what order, needs deciding.
- 518 places in the older tickets and records still name a file in backticks without linking it. The check counts them and does not fail on them.

## What reading the two articles showed (Q021)

Set out in `vault/decision/D001-the-stepping-law.md`; the code was not changed.

- The stance law in the code is at its source, number for number ([[DeAngelis 2019]]: 932.8 ms, -1.025, R² 0.59). It is from females at 34 °C, and "stance" there is a leg moving slower than 20 mm/s, not a foot on the ground.
- The 30 ms swing is in neither article. [[Mendes 2013]], to which it was traced, fits 36 ms less 0.13 ms for each mm/s. The two articles disagree on which way swing changes with speed.
- [[Mendes 2013]] has a stance law of its own, from feet seen on glass at room temperature: equal to the code's at about 7 mm/s and longer above (46 ms against 29 ms at 30 mm/s, our arithmetic).
- Both articles: no separate gaits; left and right legs half a cycle apart at every speed; the legs of one side at a tripod's timing only in fast walking. The stand-in is two exact tripods at every speed.

## Places searched and changed for those facts

Searched the repository for "Mendes", "DeAngelis", "0.9328", "1.025" and "swing".

- [[Q021 body constants|vault/question/Q021-body-constants.md]]: a dated line under "Tried". The ticket stays open: mass, turning rates, jump and flight are still unread.
- [[limitations|vault/record/limitations.md]]: [[limitations#^G4|G4]] and [[limitations#^G7|G7]] rewritten ([[limitations#^G7|G7]]'s "from memory" replaced by [[Mendes 2013]]'s figures), [[limitations#^G1|G1]] points to the new [[limitations#^G8|G8]].
- `crates/drosophila-core/src/sim/body.rs`: two comments now say where the numbers are from. No behaviour changed.
- [[references|meta/agent/docs/references.md]]: both articles, with how far each was read.
- [[R2 body world|meta/agent/docs/plan-research/R2-body-world.md]]: a dated note beside the two quoted lines.
- [[backlog|meta/agent/docs/backlog.md]]: "The gait stand-in after its sources were read".
- [[plan|meta/agent/docs/plan.md]], phase 5, "On the ground": the cycle law now says where each number is from.
- Left as they are: [[B bodies and frameworks|meta/agent/docs/reference-review/B-bodies-and-frameworks.md]], which reports what a reference project does.

## Left unverified, and not done

- [[DeAngelis 2019]]'s figures were not looked at; its swing durations, step lengths and turning rates are in them.
- What [[DeAngelis 2019]] means by [[step length]], and which way its model's coupling runs where its prose and equations disagree: to be settled in the authors' code (in the folder, not read).
- Which cells *VT-050660-Gal4* labels (Bidaye et al. 2014, not read).
- The source index (`vault/source/index.md`) and the other 42 fetched sources have no front matter and no claims yet.
- The remaining documents of `meta/agent/docs/` are outside the vault and are linked by path.
- No cell-type note exists yet; the facts a dataset gives for a type are to be written by the build, which does not do it yet.
- `.obsidian/` at the repository's root, left from the trial of the root as the vault, is the user's to remove.

## Later the same day: names as titles, links in front matter, the `obsidian` command

The user, after reading [[D001 the stepping law of the gait stand-in|D001]] in Obsidian:

- **A note's file name is its title**, written with spaces ([[stance duration|stance duration.md]], [[Mendes 2013|Mendes 2013.md]], [[Q021 body constants|Q021 body constants.md]]); folders keep dashes; a note has no heading of the first level. 87 notes renamed, 546 links rewritten, 50 top headings removed. A source's note is named as the source is cited, so the citation in a sentence is the link.
- **A note named in front matter is a link in quotes**, one to a line, or Obsidian does not link it. The check now reads such lists and follows their links. Both rules are in `vault/README.md` ("Names, titles and front matter") and in `AGENTS.md`.
- **An alias is not a link target in Obsidian**, and the check had been treating it as one. It now reports `[[an alias]]` and says what to write.
- **The `obsidian` command is installed** and answers from Obsidian's own index. Its list of unresolved links agreed with the check on every note: the only links it cannot follow from a note are the links by path to code and to documents outside the vault, as expected. The other 154 of its 158 come from fetched files under `data/` and `repo/`, and so do nearly all of its 86,762 orphans, so its lists need those folders left out.
- Obsidian opens `vault/` only. Source-reading agents are to run on a smaller model (the user is on a personal account).

`uv run check` passes.
