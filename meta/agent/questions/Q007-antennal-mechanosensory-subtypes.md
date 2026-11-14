---
id: Q007
title: What does each kind of antennal wind and gravity cell do in the model?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---

# Q007: What does each kind of antennal wind and gravity cell do in the model?

The harness drives all 475 cells annotated "wind and gravity" alike, and gets grooming, backing up and a landing event, and nothing that would correct a tilt.

## Why it matters

Tilt, wind and antennal touch are different signals to a fly. The body needs to know which cells to drive for each.

## What is known

- Driven together: antennal and head grooming switch on, the landing neurons fire, the walking command goes to -0.15 (`fidelity.md`, sections 15 and 16).
- The published model reports that different mechanosensory subtypes give different responses of the antennal grooming circuit (Shiu et al. 2024, abstract).

## Tried

- Nothing yet.

## Next step

- List the subtypes in the neuron table's `synonyms` and `type` columns for these cells, and drive each alone.
- Compare with what the published model reports for each subtype.

## When answered, update

- `findings.md`, entry 5
- the `antenna_deflection` entries in `tools/validate/drosophila_validate/literature.py`
