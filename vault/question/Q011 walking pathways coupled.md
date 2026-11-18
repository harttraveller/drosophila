---
id: Q011
title: Are the two walking pathways coupled in the model, and what is dMS9 doing?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
Under the same current [[DNg100]] fires at its own rate and [[DNg97]] at about half of it; on a rewired graph both fire fully. The song neuron dMS9 fires whenever the walking neurons do.

## Why it matters

The walking drive treats the two types alike. If one inhibits the other through the nerve cord, the drive should not.

## What is known

- [[DNg100]] 22 Hz and [[DNg97]] 12 to 14 Hz at 8 mV; dMS9 12 to 30 Hz ([[findings]], entry [[findings#10. The wiring holds one pair of walking neurons back|10]]).
- Fly: BDN2 ([[DNg100]]) is much the stronger, only silencing it slows a walking fly, and oDN1 ([[DNg97]]) may be redundant or used in particular contexts (Sapkal et al. 2024, full text).

## Tried

- Nothing yet.

## Next step

- Drive each pair alone and read the other.
- Trace the inhibitory path from [[DNg100]] to [[DNg97]] in the graph.
- Look at dMS9's inputs.

## When answered, update

- [[findings]], entry [[findings#10. The wiring holds one pair of walking neurons back|10]]
- the `walk_drive` and `song` entries in `tools/validate/drosophila_validate/literature.py`
- [[backlog]], the walking drive bullet under "Harness"
