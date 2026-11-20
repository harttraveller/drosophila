---
kind: transmitter
---
A modulator: its effect in the fly is slow and depends on the receptor (from memory). The model has no slow effects.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 48 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 88.
- The types with most such neurons: `SNpp23` (16), `DNg28` (4), `FB4Y` (4), `aDT4` (4), `5-HTPMPV03` (2), `DNg30` (2), `CSD` (2), `5-HTPMPV01` (2), `GNG540` (2), `5-HTPMPD01` (2).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Excitatory under `shiu`, the published rule applied as written, which treats every neuron that is not [[GABA]] or [[glutamate]] as fast excitation: [policy.rs:206](../../crates/drosophila-core/src/data/policy.rs#L206) `serotonin: Effect::Excitatory,`
- Under `cautious` its connections are kept as modulatory edges with no fast effect: [policy.rs:221](../../crates/drosophila-core/src/data/policy.rs#L221) `serotonin: Effect::Modulatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- The model has nothing slow, so no modulation at all: [[limitations#^B6|limitation B6]]. [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c08|c08]] *observation*. With a driver for both dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4) the walking-locked rise was also seen, along with more background activity unrelated to behaviour.
- [[Aimon 2019#^c18|c18]] *observation*. Spike-like signals were particularly clear with the more restricted driver for dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4).

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c15|c15]] *observation*. Serotonergic (Trh-Gal4) neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic neurons.
- [[Aimon 2023#^c16|c16]] *measurement*. Maps of walk-related activity of the aminergic lines are distinctly patterned, unlike the pan-neuronal and the GABA, glutamate and acetylcholine lines.
- [[Aimon 2023#^c17|c17]] *observation*. The strongest correlation of serotonergic neurons with walk is negative and lies in the anterior ventrolateral protocerebrum (AVLP): these neurons are inhibited during walk.
- [[Aimon 2023#^c18|c18]] *observation*. Some serotonergic neurons are activated during walk, so serotonin neurons are not uniform in how they respond.
- [[Aimon 2023#^c21|c21]] *observation*. A component in the AVLP, named AVLPshell and found mostly with Trh-Gal4, is negatively correlated with walk.
- [[Aimon 2023#^c22|c22]] *observation*. The AVLPshell component falls clearly in activity as soon as the fly starts to walk, while the anterior and medial AVLP components rise.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c34|c34]] *model*. The recommended transmitter property (consensusNt) is the cell-type prediction, overridden by experimental ground truth for the cell type where it exists, and with all octopamine and serotonin results set to unclear for want of validation data.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c13|c13]] *model*. In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c04|c04]] *measurement*. Serotonin was the least reliable prediction: 33% of known cell types correct in FlyWire and 38% in HemiBrain.
- [[Eckstein 2024#^c08|c08]] *observation*. About 20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c03|c03]] *model*. Neurons with GABA, serotonin, glutamate or octopamine as transmitter are given negative weights on their downstream neurons.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c29|c29]] *model*. Neurons predicted dopaminergic, octopaminergic or serotonergic are counted as excitatory.
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.
- [[Shiu 2024#^c45|c45]] *interpretation*. Dopaminergic and serotonergic neurons will be modelled less well by an excitatory or inhibitory spiking neuron than GABAergic and cholinergic ones.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c01|c01]] *anatomy*. Every downstream cell type of the taste-peg gustatory neurons that was examined was predicted to release acetylcholine, glutamate or GABA, except one that was predicted to release serotonin.
