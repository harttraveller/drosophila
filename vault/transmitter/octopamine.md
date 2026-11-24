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

*2026-11-20, from 8 sources.*

- **Measured in the fly (octopaminergic neurons, not their synapses).** Three octopaminergic descending-neuron types spike on their own in whole-cell recordings from head-fixed females: VPM1 and VPM2 fire tonically as single spikes ([[Babski 2024#^c01]]), all VUMd neurons recorded spiked spontaneously ([[Babski 2024#^c07]]), and VL1 and VL2 fire rhythmically with a low interspike-interval coefficient of variation ([[Babski 2024#^c17]]). No burst was seen in the first two groups. These are voltage recordings of descending neurons only, not of the other octopaminergic cell types.
- **Whole-brain calcium imaging** (neuropil signal in walking females, not firing rates): octopaminergic neurons are more active globally during spontaneous walk than serotonergic ones ([[Aimon 2023#^c15]]), and the aminergic lines give distinctly patterned walk maps unlike the pan-neuronal, GABA, glutamate and acetylcholine lines ([[Aimon 2023#^c16]]). An octopaminergic neuron, OA-VPM3, is part of the forward-velocity network ([[Brezovec 2024#^c21]], anatomy; calcium signal, not voltage).
- **Anatomy, from predictions.** About 7 percent of neurons in the FlyWire volume are predicted dopaminergic, octopaminergic or serotonergic together ([[Shiu 2024#^c30]]). Among 613 neurons that respond in the taste experiments, 0.2 percent are predicted octopaminergic ([[Shiu 2024#^c31]]).
- **The models do not agree on the sign.** Shiu 2024 counts octopaminergic neurons as excitatory ([[Shiu 2024#^c29]]), and so does Minnick 2026, which gives octopamine +1 with acetylcholine, dopamine, serotonin and tyramine ([[Minnick 2026#^c11]]). Pospisil 2024 gives octopamine a negative weight, with GABA, serotonin and glutamate ([[Pospisil 2024#^c03]]). Braun 2024 leaves neuromodulators out of its cluster analysis for simplicity ([[Braun 2024#^c13]]). These are modelling choices; none rests on a recording of an octopaminergic synapse.
- **The prediction itself.** In the male CNS release, the recommended transmitter is set to unclear for all octopamine and serotonin results, for want of validation data ([[Berg 2026#^c34]]).
- **Not settled by these:** the effect of octopamine on its targets in the fly (no claim here measures it, so the sign is open), whether octopaminergic neurons other than the descending ones fire on their own, and how much of the transmitter prediction for octopamine can be trusted.

**Against the model's assumption** (that octopamine is fast excitation, as the published rule has it):

- The only sources that fix a sign disagree: excitatory in [[Shiu 2024#^c29]] and [[Minnick 2026#^c11]], inhibitory in [[Pospisil 2024#^c03]]. Both are assumptions, with no physiology behind them. The connectome's own prediction is withheld for octopamine for lack of validation ([[Berg 2026#^c34]]).

**Against the model's assumption** (no ongoing activity):

- The octopaminergic descending neurons recorded spiked spontaneously, tonically or rhythmically ([[Babski 2024#^c01]], [[Babski 2024#^c07]], [[Babski 2024#^c17]]). This is for those cell types in head-fixed females; it bears on the question of what a resting brain does (Q016) but does not say what the rest do.

## In the project

- Excitatory under `shiu`, the published rule applied as written, which treats every neuron that is not [[GABA]] or [[glutamate]] as fast excitation: [policy.rs:207](../../crates/drosophila-core/src/data/policy.rs#L207) `octopamine: Effect::Excitatory,`
- Under `cautious` its connections are kept as modulatory edges with no fast effect: [policy.rs:222](../../crates/drosophila-core/src/data/policy.rs#L222) `octopamine: Effect::Modulatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- The model has nothing slow, so no modulation at all: [[limitations#^B6|limitation B6]]. [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c15|c15]] *observation*. Serotonergic (Trh-Gal4) neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic neurons.
- [[Aimon 2023#^c16|c16]] *measurement*. Maps of walk-related activity of the aminergic lines are distinctly patterned, unlike the pan-neuronal and the GABA, glutamate and acetylcholine lines.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c01|c01]] *observation*. Two cell types of octopaminergic descending neurons, VPM1 and VPM2, fire tonically as single spikes with no bursts.
- [[Babski 2024#^c07|c07]] *observation*. All octopaminergic VUMd descending neurons recorded spiked spontaneously, as single spikes with no bursts.
- [[Babski 2024#^c17|c17]] *observation*. The two octopaminergic descending neurons of the VL cluster, VL1 and VL2, fire rhythmically with clock-like regularity, shown by a low interspike-interval coefficient of variation.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c34|c34]] *model*. The recommended transmitter property (consensusNt) is the cell-type prediction, overridden by experimental ground truth for the cell type where it exists, and with all octopamine and serotonin results set to unclear for want of validation data.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c13|c13]] *model*. In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity.

### [[Brezovec 2024]]

Female D. melanogaster, 3-4 days after eclosion, pan-neuronal GCaMP6f, head-fixed on an air-suspended ball in darkness, posterior head cuticle removed, saline at 30 °C, whole-brain two-photon volumes at 1.8 Hz for 30 min, 9 flies; calcium signal, not voltage.

- [[Brezovec 2024#^c21|c21]] *anatomy*. The forward-velocity network included an octopaminergic neuron, OA-VPM3.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c02|c02]] *definition*. A neuron is called aminergic only if it co-expresses the vesicular monoamine transporter Vmat and the markers of one monoamine: Tdc2 present and Tbh absent for tyramine, Tdc2 and Tbh for octopamine, Ddc and ple for dopamine, Trh and Ddc for serotonin, Hdc for histamine.
- [[Cachero 2026#^c05|c05]] *observation*. Aminergic transmission in the nerve cord belongs to a small number of primary neurons.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c53|c53]] *observation*. Lawf2 depolarises and spikes to full-field ON flashes and responds selectively to low-frequency changes in luminance; its tuning is altered by flight and octopamine.
- [[Currier 2023#^c80|c80]] *observation*. Octopamine, a signal of the animal's locomotor state, can speed up and sharpen the biphasic filters of specific medulla neurons, tuning them to faster motion.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c03|c03]] *observation*. Monoaminergic neurons all express *Vmat* and are divided into serotonergic (*SerT*), octopaminergic/tyraminergic (*Tdc2*) and dopaminergic (*ple*) neurons.
- [[Davie 2018#^c04|c04]] *observation*. Cells that express *Tdc2* split into two subclusters: octopaminergic neurons, which are *Tbh* positive, and tyraminergic neurons, which are *Tbh* negative.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c30|c30]] *observation*. Receptors for serotonin, dopamine, octopamine and neuropeptides were widespread; octopamine receptors were expressed in broad but gene- and cell-type specific patterns, and Oamb protein was found in specific lamina neurons and glia, including Lawf2.

### [[Kind 2021]]

Adult female Drosophila melanogaster, right optic lobe, FAFB serial-section electron microscopy volume (Zheng et al. 2018), manual reconstruction of seven seed columns (four central, three dorsal rim); light microscopy of split-GAL4 and rhodopsin-reporter lines for confirmation. Wiring only: no physiology, no voltages, no time courses.

- [[Kind 2021#^c24|c24]] *anatomy*. A cell with processes in the distal medulla and in the chiasm that matches the octopaminergic neuron OA-AL2i3 made 5 synapses onto R7 and R8, in one yellow column only; the text calls it one of the rare cell types that make synapses onto photoreceptors.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c46|c46]] *observation*. Predictions of octopamine, dopamine or serotonin are less reliable, for these were scarce in the training data and far exceed the number of types expected to use them.

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c19|c19]] *observation*. Octopamine receptor agonist chlordimeform (20 μM, bath) enlarges the second phase of the L1 and L2 dark responses relative to their first phases and leaves the light responses relatively unchanged.
- [[Pang 2024#^c39|c39]] *model*. Under the octopamine agonist the fitted feedback weight rises to w = 10.40 for L1 and w = 23.63 for L2, with every other parameter held.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c03|c03]] *model*. Neurons with GABA, serotonin, glutamate or octopamine as transmitter are given negative weights on their downstream neurons.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c29|c29]] *model*. Neurons predicted dopaminergic, octopaminergic or serotonergic are counted as excitatory.
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.
