---
id: Q017
title: Why does water on the proboscis do nothing?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---

# Q017: Why does water on the proboscis do nothing?

Water changes no action in the model, walking or standing. The published model reports a response to water-sensing neurons.

## Why it matters

Either the cells typed as water are not the ones, or the response needs a thirst state the model lacks.

## What is known

- No action changes; a few thousand spikes per second are added (`fidelity.md`, section 16).
- The published model's water-sensing neurons predict the neurons needed to start feeding (Shiu et al. 2024, abstract).
- The harness drives LB3a as water, a label taken from FlyWire's annotation by cell type.
- `LB3a` is matched to the ppk28 cells, proposed to sense water (Tastekin et al. 2026, text read). So the cells are probably the right ones.

## Tried

- Nothing yet.

## Next step

- The atlas row for LB3a.
- On FlyWire, drive the published water neuron list and read MN9.

## When answered, update

- `findings.md`, entry 17
- the water entry in `tools/validate/drosophila_validate/literature.py`
