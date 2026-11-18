---
id: Q006
title: Is the left bias of the steering neurons in the animal or in the reconstruction?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
The same input to both eyes gives 100 Hz in the left [[DNa02]] and 82 Hz in the right.

## Why it matters

The turn decoder carries a slow baseline only to remove this bias. The baseline absorbs any held turn inside full scale over 8 s and leaves a rebound of the same size ([[findings]], entry [[findings#14. The turn command rebounds after a long turn|14]]); if the bias is not real, the baseline can go.

## What is known

- The driven cells are equal in number or slightly more numerous on the right, so the bias is in the wiring as reconstructed ([[fidelity]], section [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]]).

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[1 connectomes|docs/literature-sources/1-connectomes.md]], "Notes for the reviewer"): the MaleCNS authors' repository is said to hold a table comparing MaleCNS and FlyWire connection weights with the two sides as separate observations (`mcns_fw_edge_comp.feather`). A second brain-and-cord connectome is published (Bates 2026), which is another animal to look for the bias in.

## Next step

- The same measurement on FlyWire v783, a different animal.
- Compare the two [[DNa02]] neurons' input contacts by type.

## When answered, update

- [[findings]], entries [[findings#4. The steering neurons are biased to the left|4]] and [[findings#14. The turn command rebounds after a long turn|14]]
- the `walk_turn` entry in `tools/validate/drosophila_validate/literature.py` (its `recenter`)
