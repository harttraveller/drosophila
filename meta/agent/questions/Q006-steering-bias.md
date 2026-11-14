---
id: Q006
title: Is the left bias of the steering neurons in the animal or in the reconstruction?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---

# Q006: Is the left bias of the steering neurons in the animal or in the reconstruction?

The same input to both eyes gives 100 Hz in the left DNa02 and 82 Hz in the right.

## Why it matters

The turn decoder carries a slow baseline only to remove this bias. The baseline absorbs any held turn inside full scale over 8 s and leaves a rebound of the same size (`findings.md`, entry 14); if the bias is not real, the baseline can go.

## What is known

- The driven cells are equal in number or slightly more numerous on the right, so the bias is in the wiring as reconstructed (`fidelity.md`, section 15).

## Tried

- Nothing yet.

## Next step

- The same measurement on FlyWire v783, a different animal.
- Compare the two DNa02 neurons' input contacts by type.

## When answered, update

- `findings.md`, entries 4 and 14
- the `walk_turn` entry in `tools/validate/drosophila_validate/literature.py` (its `recenter`)
