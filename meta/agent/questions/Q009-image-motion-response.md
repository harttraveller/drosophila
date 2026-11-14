---
id: Q009
title: How much of the response to image motion survives a weaker stimulus and a flight state?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---

# Q009: How much of the response to image motion survives a weaker stimulus and a flight state?

Image motion on one eye turns the fly the right way, but also speeds it up and fires the landing neurons while it stands.

## Why it matters

The turn is one of the four pathways the plan relies on. The rest may be artefacts of injecting current into thousands of cells at once.

## What is known

- Forward command rises from 0.52 to 0.80; one landing event; 340 thousand spikes per second (`fidelity.md`, section 16).
- Fly: the landing neurons' visual responses are strongly reduced when the fly is not flying (Ache et al. 2019). The harness has no flight state.

## Tried

- Nothing yet.

## Next step

- A sweep of injection strength.
- Motion on both eyes at once against one eye.
- Decide how a flight state should gate the landing entry (`wing_state` is the channel).

## When answered, update

- `findings.md`, entries 8 and 18
- the `flow_yaw` and `land` entries in `tools/validate/drosophila_validate/literature.py`
- `backlog.md`, the flight state bullet under "Harness"
