---
kind: transmitter
---
A modulator: its effect in the fly is slow and depends on the receptor (from memory). The model has no slow effects.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 396 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 55.
- The types with most such neurons: `PAM08` (50), `PAM01` (44), `PAM04` (32), `PAM06` (28), `PAM12` (22), `PAM05` (20), `PAM14` (18), `PAM02` (17), `PAM13` (16), `PAM10` (15).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Excitatory under `shiu`, the published rule applied as written, which treats every neuron that is not [[GABA]] or [[glutamate]] as fast excitation: [policy.rs:205](../../crates/drosophila-core/src/data/policy.rs#L205) `dopamine: Effect::Excitatory,`
- Under `cautious` its connections are kept as modulatory edges with no fast effect: [policy.rs:220](../../crates/drosophila-core/src/data/policy.rs#L220) `dopamine: Effect::Modulatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- The model has nothing slow, so no modulation at all: [[limitations#^B6|limitation B6]]. [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c53|c53]] *model*. Dopamine-gated depression of the Kenyon-cell to MBON synapses of the aversive compartments takes their mean weight from 0.513 to 0.138 mV after six paired episodes.
