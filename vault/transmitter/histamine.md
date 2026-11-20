---
kind: transmitter
---
A fast transmitter, the photoreceptors' among others (from memory). The published model's predictions did not have it.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 8,024 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 17.
- The types with most such neurons: `R1-R6` (3,377), `T1` (1,777), `R7y` (482), `R8y` (481), `R8_unclear` (442), `R7_unclear` (404), `R7p` (332), `R8p` (330), `R7R8_unclear` (85), `R7d` (82).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread. [[limitations#^A3|Limitation A3]] counts the histamine neurons the published rule does not cover.

## In the project

- Excitatory under `shiu`, the published rule applied as written: [policy.rs:204](../../crates/drosophila-core/src/data/policy.rs#L204) `histamine: Effect::Excitatory,`
- Inhibitory under `cautious`: [policy.rs:219](../../crates/drosophila-core/src/data/policy.rs#L219) `histamine: Effect::Inhibitory,`
- The code's comment says it is inhibitory in the fly; the source for that is not recorded there or here.
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
