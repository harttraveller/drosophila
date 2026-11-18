---
id: Q025
title: Why does the fly pump at a twentieth of the full rate when it drinks?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---
With sugar at its proboscis the simulated fly puts the proboscis out fully and takes in about 5% of what the body's pump could.

## Why it matters

Whether the fly "feeds" is scored by what it takes in. If the weak pump is the model's, it says something about the path from sugar to the pump motor neurons. If it is the decoder's scale, the score is wrong.

## What is known

- 0.026 ± 0.018 microlitres in 5 s from a drop of 0.2, which the pump at full rate would empty in 2 s ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]).
- The `ingest` action reads the motor neurons of muscles 11 and 12 (Manzo et al. 2012). Its full scale is hand-set.
- The body's intake at full rate (0.1 microlitres per second) and the crop's size (1 microlitre) are hand-set too ([[Q021 body constants|Q021]]).
- The pump's motor neurons are [[MN11D]] and [[MN11V]]; `MN12V` has no anatomical match in MaleCNS (Tastekin et al. 2026, text read). In the bare brain, sugar at the proboscis drives [[MN11D]] at 15.8 ± 33.7 Hz: some flies' pumps fire and some do not ([[fidelity]], section [[fidelity#18. Sugar on the legs|18]]).

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[7 chemical senses and touch|docs/literature-sources/7-chemical-senses-and-touch.md]], "Notes for the reviewer"): no abstract gives a wild-type pumping frequency or a volume per pump. Itskov 2014, Yapici 2016 and Sui 2026 are the ones to read; from memory, Manzo et al. 2012, already held, measures the frequency in its text.

## Next step

- Read the firing rate of each pump motor neuron type during `drink`, against the decoder's full scale.
- Literature: how fast a fly drinks, and how fast its pump motor neurons fire.

## When answered, update

- the `ingest` entry in `tools/validate/drosophila_validate/literature.py`
- `crates/drosophila-core/src/sim/world.rs`: `INTAKE` and `CROP`
- [[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]], and [[findings]], entry [[findings#21. The fly drinks, slowly|21]]
