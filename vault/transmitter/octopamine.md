---
kind: transmitter
---
A modulator: its effect in the fly is slow and depends on the receptor (from memory). The model has no slow effects.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 101 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 31.
- The types with most such neurons: `EL` (18), `EN00B026` (8), `OA-AL2i2` (4), `OA-AL2i3` (4), `OA-ASM1` (4), `EN00B013` (4), `EN00B010` (4), `EN00B023` (4), `EN00B016` (3), `EN00B015` (3).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Excitatory under `shiu`, the published rule applied as written, which treats every neuron that is not [[GABA]] or [[glutamate]] as fast excitation: [policy.rs:207](../../crates/drosophila-core/src/data/policy.rs#L207) `octopamine: Effect::Excitatory,`
- Under `cautious` its connections are kept as modulatory edges with no fast effect: [policy.rs:222](../../crates/drosophila-core/src/data/policy.rs#L222) `octopamine: Effect::Modulatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- The model has nothing slow, so no modulation at all: [[limitations#^B6|limitation B6]]. [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
