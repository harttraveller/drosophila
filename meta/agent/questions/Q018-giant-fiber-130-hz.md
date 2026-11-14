---
id: Q018
title: Is 130 Hz the published Giant Fiber rate for the LC4 experiment on FlyWire?
status: open
opened: 2026-11-14
kind: literature
raised-by: agent
---

# Q018: Is 130 Hz the published Giant Fiber rate for the LC4 experiment on FlyWire?

The kernel gives 133 Hz in the Giant Fiber with the 104 LC4 neurons driven at 200 Hz on FlyWire v783. The comparison figure, about 130 Hz, comes from a reference project's description and not from the authors.

## Why it matters

It is quoted in the fidelity record as agreement, and it is second-hand.

## What is known

- 133.2 ± 1.8 Hz, 12 flies (`fidelity.md`, section 3).

## Tried

- Nothing yet.

## Next step

- Find the figure in the authors' code or article, or run their code.

## When answered, update

- `fidelity.md`, section 3
- the comment in `tools/validate/drosophila_validate/flywire.py`
