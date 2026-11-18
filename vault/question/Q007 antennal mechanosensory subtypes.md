---
id: Q007
title: What does each kind of antennal wind and gravity cell do in the model?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
The harness drives all 475 cells annotated "wind and gravity" alike, and gets grooming, backing up and a landing event, and nothing that would correct a tilt.

## Why it matters

Tilt, wind and antennal touch are different signals to a fly. The body needs to know which cells to drive for each.

## What is known

- Driven together: antennal and head grooming switch on, the landing neurons fire, the walking command goes to -0.15 ([[fidelity]], sections [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]] and [[fidelity#16. The walking drive and the fly's actions|16]]).
- The published model reports that different mechanosensory subtypes give different responses of the antennal grooming circuit (Shiu et al. 2024, abstract).

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[7 chemical senses and touch|docs/literature-sources/7-chemical-senses-and-touch.md]], "Notes for the reviewer"): [[Hampel 2020]] reports that activating parts of Johnston's organ gives antennal grooming, and for some parts also backward walking or wing flapping; Yorozu 2009 reports that wind suppresses locomotion; Kamikouchi 2006 counts 477 ± 24 neurons in five zones, against 475 here. So [[findings|findings.md]], entry [[findings#5. Wind and tilt give grooming and backing up, not balance|5]], may be less of an anomaly than it was recorded as. Özdil 2026 is a connectome-constrained model of antennal grooming with code and data.

## Next step

- List the subtypes in the neuron table's `synonyms` and `type` columns for these cells, and drive each alone.
- Compare with what the published model reports for each subtype.

## When answered, update

- [[findings]], entry [[findings#5. Wind and tilt give grooming and backing up, not balance|5]]
- the `antenna_deflection` entries in `tools/validate/drosophila_validate/literature.py`
