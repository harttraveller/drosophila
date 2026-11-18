---
kind: transmitter
---
A fast transmitter. The sign a neuron's connections get in the model follows from the transmitter predicted for it.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 104,173 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 5,970.
- The types with most such neurons: `Tm3` (2,054), `T3` (1,940), `T2a` (1,871), `L5` (1,787), `L2` (1,779), `T4c` (1,778), `Tm1` (1,777), `Mi1` (1,773), `L3` (1,772), `Tm9` (1,771).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Excitatory for every target, in both built-in policies: [policy.rs:201](../../crates/drosophila-core/src/data/policy.rs#L201) `acetylcholine: Effect::Excitatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- One sign for every target is a simplification ([[limitations#^B5|limitation B5]]), and the transmitter is a prediction ([[limitations#^A3|limitation A3]]).
- [[lLN1_bc]] is predicted to use it and is made inhibitory by the `settled` preset: [[Q012 lln1 bc sign|Q012]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
