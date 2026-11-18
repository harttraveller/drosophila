---
kind: transmitter
aliases:
  - gaba
---
A fast transmitter. The sign a neuron's connections get in the model follows from the transmitter predicted for it.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 22,186 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 2,767.
- The types with most such neurons: `C3` (1,779), `Mi4` (1,772), `C2` (1,745), `Dm10` (626), `Cm3` (323), `Pm1` (246), `Li22` (232), `Pm2a` (219), `Cm5` (214), `Cm6` (211).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Inhibitory for every target, in both built-in policies: [policy.rs:202](../../crates/drosophila-core/src/data/policy.rs#L202) `gaba: Effect::Inhibitory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- One sign for every target is a simplification ([[limitations#^B5|limitation B5]]), and the transmitter is a prediction ([[limitations#^A3|limitation A3]]).
- Two predicted GABA cells agree with published identities, [[APL]] and DNg60: [[findings#18. What the literature check changed|finding 18]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
