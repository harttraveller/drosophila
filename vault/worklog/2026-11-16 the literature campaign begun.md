2026-11-16. The user asked for the literature review to start: search with every tool, ask for datasets and code as well as articles, and put the links in `meta/research/review/index.md`, from which the user will fetch and organise them (PDFs transcribed with docling).

## Done

- **Eight search agents, one to a topic**, with one brief ([[literature search brief|meta/agent/docs/literature-sources/brief.md]]): connectomes and data; whole-brain models and the resting brain; neurons and synapses; sight; legs and the body; flight; taste, smell and touch; behaviour and data to score against. Seven wrote a list. **The second (whole-brain models) was stopped by the model's safety filter before it wrote anything**, and was not redone in this session, as the stop's note asked. The user was told, with the message.
- **Checked**: 708 entries parsed; each of the 674 DOIs looked up at Crossref or DataCite; all resolve to the title and first author given. One source had come in twice under two links and was merged.
- **`meta/research/review/index.md`**: 569 sources, each once, with a link, a kind, whether a free text was seen, a priority, a folder name and the tickets it bears on; a "Start here" list of 35; and a last section of what could not be found.
- **`meta/agent/docs/literature-sources/`**: the seven lists as the searches wrote them, with a header on each saying nothing in them is reviewed, a `README.md`, and the brief.
- **Read by this session on PubMed**: the records of the MaleCNS article and of [[von Reyn 2014|von Reyn et al. 2014]]. Both are in [[references|references.md]]. The key "Berg et al. 2025" is kept (it is the preprint's year, and generated files carry it); its entry now gives the preprint and the article in *Cell*, 2026.
- **A correction**: [[limitations|limitations.md]], [[limitations#^F6|F6]], said the order of the two escape paths is the reverse of the fly's. The abstract of [[von Reyn 2014|von Reyn et al. 2014]] does not support that. [[limitations#^F6|F6]] was rewritten, [[findings|findings.md]] entry [[findings#29. The take-off neurons beat the Giant Fiber, and the escape is a half-millimetre hop|29]] has a dated note, [[Q008 escape direction|Q008]]'s text was changed, and [[backlog|backlog.md]] has "A jump commanded during a take-off".
- **Tickets**: a line dated today under "Tried" in 27 tickets with what the searches suggest, each marked as a lead from abstracts a search agent read. No ticket was closed. The ones that look nearest an answer: [[Q029 which animal is the body|Q029]] (the body is a female's; the connectome's animal has no body images), [[Q023 photoreceptor columns|Q023]] step 1 (a published eye map), [[Q004 high salt cells drive feeding|Q004]] (the high-salt label is probably right), [[Q008 escape direction|Q008]] (which neurons give which direction), [[Q024 wing power|Q024]] (the power muscles' rate).
- [[backlog|backlog.md]]: the campaign's state and what is left of step 1.
- Earlier the same day: finding 33's notes on what the user saw under `shiu` (sugar at the legs drives the proboscis there and not under `settled`).

## Searched and changed for the correction

Searched `meta/agent/docs`, `meta/agent/questions`, the core's sources and experiments, `tools` and `python/drosophila` for "reverse of the fly", "is the faster" and "Giant Fiber's is". Changed: [[limitations|limitations.md]] ([[limitations#^F6|F6]]), [[findings|findings.md]] (29, a note), [[Q008 escape direction|Q008]]. No code or harness text carried the claim.

## Not done, and what remains unverified

- The eighth topic's search.
- Nothing on the list has been read beyond the two records above. Every lead in the tickets is unverified.
- About 250 sources the searches found and left off their lists are named at the end of each file of notes.
- No code changed, so `uv run check` was not run.
- The index is not to be regenerated: the user ticks boxes in it. Later sources are added by hand.

## Later the same day: the eighth topic

The user had a separate session search the topic that was stopped here (whole-brain models, the resting brain, validation), on the same brief; it wrote `meta/research/review/whole-brain.md` (83 entries) and met no restriction. The user asked for it to be put into the index.

- Parsed and checked with the rest: 791 entries, 744 DOIs, all resolving to the title and first author given.
- The index was made again (no box had been ticked): **600 sources**, section 2 with 63 of its own (the other 20 were already listed under another section), seven of them added to "Start here", and its unfound items added to the last section. Three sources that had come in under two links were merged.
- A line under "Tried" in [[Q014 cause of runaway|Q014]], [[Q015 currents in step|Q015]], [[Q016 resting state|Q016]], [[Q018 giant fiber 130 hz|Q018]] and [[Q030 the tick|Q030]] with that search's leads, marked as leads.
- `literature-sources/README.md`, [[backlog|backlog.md]] and [[references|references.md]] no longer say the topic is missing.
- `whole-brain.md` is the user's file and was not added to a commit; neither was the folder `Claude outputs/` that the other session left at the repository's root.
