---
id: Q017
title: Why does water on the proboscis do nothing?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
Water changes no action in the model, walking or standing. The published model reports a response to water-sensing neurons.

## Why it matters

Either the cells typed as water are not the ones, or the response needs a thirst state the model lacks.

## What is known

- No action changes; a few thousand spikes per second are added ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).
- The published model's water-sensing neurons predict the neurons needed to start feeding (Shiu et al. 2024, abstract).
- The harness drives [[LB3a]] as water, a label taken from FlyWire's annotation by cell type.
- [[LB3a]] is matched to the ppk28 cells, proposed to sense water (Tastekin et al. 2026, text read). So the cells are probably the right ones.

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[7 chemical senses and touch|docs/literature-sources/7-chemical-senses-and-touch.md]], "Notes for the reviewer"): [[Lin 2014]] says thirst turns water avoidance into water seeking, and Jourjine 2016 that four neurons sensing osmolality gate water intake. So water doing nothing may be a fly that is not thirsty ([[limitations|limitations.md]], [[limitations#^D2|D2]]).

## Next step

- The atlas row for [[LB3a]].
- On FlyWire, drive the published water neuron list and read [[MN9]].

## When answered, update

- [[findings]], entry [[findings#17. Water does nothing|17]]
- the water entry in `tools/validate/drosophila_validate/literature.py`
