---
id: Q022
title: Which leg taste cells carry sugar, and which carry each other taste?
status: answered
opened: 2026-11-14
kind: literature
raised-by: agent
---
## Answer

2026-11-14. The user supplied the article. Sugar: [[LgLG3]] and [[LgLG4]], which end in the nerve cord, and [[LgAG2]], which ascends. Bitter: [[LgAG1]]. Pheromones: [[LgLG1a]], [[LgLG1b]], [[LgLG2]], [[LgLG5]] to [[LgLG8]], and [[LgAG1]] again. Each is the authors' proposal from matching a type to labelled receptor lines (Tastekin et al. 2026, text read); [[references]] has the detail. No leg type was assigned to water.

The literature harness now has `taste_leg` entries for sugar and bitter on each leg. Connecting them did not make the fly feed: that is [[Q026 leg sugar goes nowhere|Q026]].

MaleCNS types the taste cells of the legs by shape and wiring ([[LgLG1a]], [[LgLG1b]], [[LgLG2]] to [[LgLG8]], [[LgAG1]] to [[LgAG9]]) and does not say what each tastes. The harness connects taste at the proboscis only, so a walking fly cannot taste the food it stands on.

## Why it matters

A fly finds food with its legs. The legs touch it first, sugar on the legs stops the walk and brings the proboscis out, and only then does the proboscis taste anything. In the simulated world the body reports taste on each leg (`taste_leg`), nothing in the harness reads it, and the fly walks over food without stopping ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]). Connecting the leg channels to cells chosen by guess would be an engineered behaviour (`AGENTS.md`, "Fidelity before expected behaviour").

## What is known

- MaleCNS, from its annotation table (counted 2026-11-14): leg taste cells of class `gustatory`, subclass `leg bristle`, entering by the three leg nerves. The `LgLG` types are the largest ([[LgLG1a]] 136, [[LgLG1b]] 134, [[LgLG2]] 129, [[LgLG3]] 162, [[LgLG4]] 42, [[LgLG5]] to [[LgLG8]] in the front legs only). The `LgAG` types are small (3 to 25). The table's column `receptorType` marks 752 cells in all as putative ppk23, ppk25 or IR52b, which are pheromone receptors (from memory); which types those cells are was not counted. No cell is marked as a sugar cell.
- Fly: sweet taste cells of the legs are needed for an immediate choice of sugar. There are two classes. One ends in the nerve cord and suppresses walking on sugar; the other runs to the brain and starts feeding (Thoma et al. 2016, abstract).
- Fly: leg sweet cells that express Gr5a and Gr61a end in the nerve cord only; some that express Gr61a without Gr5a ascend to the brain (Kohatsu et al. 2022, abstract).
- A complete map of the male fly's taste cells, with a mapping of molecular identity onto connectome types, is published (Tastekin et al. 2026, abstract). The abstract does not give the mapping. It is very likely the answer to this question.
- By the names alone, `LgLG` would be the cells that stay in the nerve cord and `LgAG` those that ascend. That is a reading of the names, not a source.

## Tried

- 2026-11-14: PubMed, one search on leg taste cells and the nerve cord connectome. No results.
- 2026-11-14: Consensus, one search. Found Tastekin et al. 2026, Thoma et al. 2016 and Kohatsu et al. 2022.
- 2026-11-14: Tastekin et al. 2026 has no free full text in PubMed Central. Its preprint (bioRxiv, [doi:10.1101/2025.08.25.671814](https://doi.org/10.1101/2025.08.25.671814)) refused two automated requests (HTTP 429). Not read beyond the abstract.
- 2026-11-14: searched the reference projects for the type names. Several list them; none says what they taste.
- 2026-11-14: the `feed` scenario, 24 runs. The fly crosses the sugar and does not feed ([[fidelity|fidelity.md]], section [[fidelity#17. Phase 5: the fly in a world|17]]).

## Next step

- Read the full text and the supplementary tables of Tastekin et al. 2026 for the type-to-taste mapping of leg, labellar and pharyngeal cells. The user may have access to the article.
- With the mapping: add `taste_leg` entries to the literature harness for sugar, bitter, water and pheromone, re-run the feeding scenario, and check [[Q004 high salt cells drive feeding|Q004]] and [[Q017 water does nothing|Q017]] against the same table.

## When answered, update

- `tools/validate/drosophila_validate/literature.py`: the taste entries, then regenerate the harness
- [[plan]], phase 5: the table of senses, the row on leg taste
- [[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]: re-run the feeding scenario
- [[findings]], entry [[findings#20. A walking fly does not stop for food|20]]
- [[references]]: the Tastekin entry, with how far it was read
- [[Q004 high salt cells drive feeding|Q004]] and [[Q017 water does nothing|Q017]], which ask what the typed labellar cells are
