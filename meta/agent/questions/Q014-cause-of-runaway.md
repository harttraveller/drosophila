---
id: Q014
title: What makes MaleCNS run away under the published model?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---

# Q014: What makes MaleCNS run away under the published model?

On MaleCNS the published model goes from silence to a million spikes per second on any input and stays there. Which causes account for it, and in what shares?

## Why it matters

It decides what the default model can be used for, how fast the kernel runs, and what a faithful fix would be. `saturation.md` is the page for this question and holds its full context.

## What is known

- Three measured contributions and seven hypotheses with their status are in `saturation.md`, sections 3 and 4.
- Four driven neurons are enough to start it (`findings.md`, entry 11).
- An independent group simulated MaleCNS with the Shiu model under the published sign rule at 0.275 mV per contact, every proofread neuron, taste cells at 200 Hz, and reports robust `MN9` firing (Tastekin et al. 2026, text read). It reports no other neuron, so it does not say whether the rest of the brain ran away.

## Tried

- See `saturation.md`, section 3.

## Next step

- The tests of `saturation.md`, section 6, cheapest first: silence the ascending neurons and repeat `onset` (H5); count the share of connections from unclassified and modulatory neurons on FlyWire v630 (H1).

## When answered, update

- `saturation.md`
- `fidelity.md`, sections 5 to 8 and 11 (dated notes)
- `python/drosophila/preset.py`
- `plan.md`, section 1 and decision 3
- Q012
