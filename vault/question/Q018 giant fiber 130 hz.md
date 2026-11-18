---
id: Q018
title: Is 130 Hz the published Giant Fiber rate for the LC4 experiment on FlyWire?
status: open
opened: 2026-11-14
kind: literature
raised-by: agent
---
The kernel gives 133 Hz in the Giant Fiber with the 104 [[LC4]] neurons driven at 200 Hz on FlyWire v783. The comparison figure, about 130 Hz, comes from a reference project's description and not from the authors.

## Why it matters

It is quoted in the fidelity record as agreement, and it is second-hand.

## What is known

- 133.2 ± 1.8 Hz, 12 flies ([[fidelity]], section [[fidelity#3. The published results on FlyWire|3]]).

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[4 sight|docs/literature-sources/4-sight.md]], "Notes for the reviewer"): the source of 130 Hz was not found in the fly literature. The abstract of [[von Reyn 2014|von Reyn et al. 2014]], read by the project on PubMed today, describes the Giant Fiber by the timing of its spike against parallel circuits and gives no rate; Ache 2019 is said to do the same. So a rate may have nothing in the animal to be compared with.
- 2026-11-16, later: the topic of whole-brain models was searched in a separate session (`meta/research/review/whole-brain.md`, "Notes for the reviewer"). Leads from abstracts as that search read them, none yet read by the project: no article, repository page or search result states the figure. What remains is the authors' notebook and their archived raw output (the model's code is on the list; the archive's address was not seen).

## Next step

- Find the figure in the authors' code or article, or run their code.

## When answered, update

- [[fidelity]], section [[fidelity#3. The published results on FlyWire|3]]
- the comment in `tools/validate/drosophila_validate/flywire.py`
