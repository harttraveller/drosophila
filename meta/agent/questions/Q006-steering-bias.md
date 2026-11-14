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

The turn decoder carries a slow baseline only to remove this bias, and that baseline causes a 25 s rebound after a long turn (`findings.md`, entry 14).

## What is known

- The driven cells are equal in number or slightly more numerous on the right, so the bias is in the wiring as reconstructed (`fidelity.md`, section 15).

## Tried

- Nothing yet.

## Next step

- The same measurement on FlyWire v783, a different animal.
- Compare the two DNa02 neurons' input contacts by type.

## When answered, update

- `findings.md`, entries 4 and 14
- `backlog.md`, the turn decoder bullet under "Harness"
