# Search notes for the literature review

The first step of the literature campaign ([[backlog|../backlog.md]], "Resolving the open questions"): finding the sources. Done on 2026-11-16 by eight search agents, one to a topic, each given the same brief: find primary measurements, experiments that could be encoded as a test, models, datasets and code, recent reviews, and timings; take every detail of an entry from a tool's result and never from memory; say how far each source was read.

| File | Topic | Entries |
|---|---|---|
| [[1 connectomes\|1-connectomes.md]] | Connectomes, annotations and data resources | 84 |
| `vault/source/whole-brain.md` | Whole-brain models, the resting brain, and how such models are validated | 83 |
| [[3 neurons and synapses\|3-neurons-and-synapses.md]] | Biophysics, transmitters and receptors, modulation, timing | 91 |
| [[4 sight\|4-sight.md]] | From the optics of the eye to visually guided behaviour | 118 |
| [[5 legs and body\|5-legs-and-body.md]] | Legs, walking, the nerve cord's motor circuits, the body | 110 |
| [[6 flight\|6-flight.md]] | Flight, take-off and escape, landing, wings and halteres | 98 |
| [[7 chemical senses and touch\|7-chemical-senses-and-touch.md]] | Taste and feeding, smell, the antenna, touch, grooming | 102 |
| [[8 behaviour\|8-behaviour.md]] | Behaviour left alone, states, learning, data to score against | 105 |

**The second topic's file is not in this folder.** Its search here was stopped by the model's safety filter before it wrote anything, and the note that came with the stop said not to do that agent's work in the same session. The user ran it in a separate session on the same brief ([[literature search brief|brief.md]]), which wrote `vault/source/whole-brain.md`; that file is the user's and stays where it is. It was merged into the index the same day.

## What these files are and are not

- They are what the searches wrote, kept whole: full author lists, what each abstract said, what each source is wanted for and which tickets and limitations it bears on, then "Not found" and "Notes for the reviewer".
- **Nothing in them has been reviewed.** A statement of the form "the abstract says" was read by a search agent in an abstract, often only its opening and closing parts, or in a page fetched through a summarising tool. It is a lead. It becomes a claim of the project only when the source has been read and entered in [[references|../references.md]], as the research directive says.
- Several agents fetched PubMed records through NCBI's E-utilities instead of the PubMed connector, which was rate limited. It is the same database.

## What was checked afterwards

- All 791 entries (708 from the seven files here, 83 from the second topic's) were parsed and every DOI (744 of them) was looked up at Crossref, or at DataCite for datasets and software. Each resolves, and to the title and first author its entry gives. Links without a DOI answered when fetched.
- 600 distinct sources remain after merging the ones found under more than one topic or under two links. They are in `vault/source/index.md`, which is the list the user fetches from: one line a source, its link, its kind, whether a free text was seen, a priority and the tickets it bears on.
- Read by the main session itself, on PubMed, 2026-11-16: the records of Berg et al. (the MaleCNS article) and of [[von Reyn 2014|von Reyn et al. 2014]]. Both are now in [[references|../references.md]].

## Leads that bear on open questions

Each open ticket in `vault/question/` has a line dated 2026-11-16 under "Tried" with what the searches suggest. No ticket was closed on a lead.
