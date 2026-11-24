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

*2026-11-20, from 9 sources.*

- **No source here measured what serotonin does to a neuron.** There is no recording of a serotonergic synapse, receptor or postsynaptic effect among these claims. What they hold is calcium imaging of serotonergic neurons (fluorescence, not spikes), predictions of which neurons use serotonin from electron microscopy, and what models assume about its sign.

- **What was measured in the fly (calcium imaging, adult, head-fixed, walking on a ball).** The line is Trh-Gal4 for serotonergic neurons in [[Aimon 2023]] (adult females, whole-brain light field imaging of neuropil, regressed on walk); fluorescence is not a firing rate.
  - Serotonergic neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic ones ([[Aimon 2023#^c15]]).
  - The maps for the aminergic lines are distinctly patterned, unlike the pan-neuronal, GABA, glutamate and acetylcholine lines ([[Aimon 2023#^c16]]).
  - The strongest walk correlation is negative and lies in the AVLP: these neurons are inhibited during walk ([[Aimon 2023#^c17]]). An AVLP component found mostly with Trh-Gal4 falls clearly as soon as the fly starts to walk, while the anterior and medial AVLP components rise ([[Aimon 2023#^c21]], [[Aimon 2023#^c22]]).
  - Some serotonergic neurons are activated during walk, so the class is not uniform ([[Aimon 2023#^c18]]).
- **A second imaging study used a mixed driver.** TH-Gal4 with DDC-Gal4 labels dopamine and serotonin neurons together. With it the walking-locked rise was also seen, with more background activity unrelated to behaviour ([[Aimon 2019#^c08]]), and spike-like signals were particularly clear ([[Aimon 2019#^c18]]). Because the driver covers both transmitters, these two claims do not separate serotonin from dopamine.

- **How reliable the serotonin label is.** This is a prediction from synapse images, not a measurement of activity.

| Source | What it says | Preparation | Claim |
|---|---|---|---|
| [[Eckstein 2024]] | Serotonin is the least reliable prediction: 33% of known cell types correct in FlyWire, 38% in HemiBrain | EM, network trained on cell types with a literature transmitter; female brain, partial brain | [[Eckstein 2024#^c04]] |
| [[Eckstein 2024]] | About 20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic | same | [[Eckstein 2024#^c08]] |
| [[Berg 2026]] | All octopamine and serotonin results are set to unclear in the recommended transmitter property, for want of validation data | male CNS, one animal, EM | [[Berg 2026#^c34]] |

- **Shares of serotonergic neurons (predicted, female FlyWire).** Neurons predicted dopaminergic, octopaminergic or serotonergic together are about 7 percent across the volume ([[Shiu 2024#^c30]]). Serotonergic ones are 2.9 percent of 613 neurons that respond in the taste experiments ([[Shiu 2024#^c31]]). Given the Eckstein accuracy figures, these counts include an unknown number of wrong labels.
- **One downstream cell type of the taste-peg gustatory neurons is predicted serotonergic**; all others examined were predicted to release acetylcholine, glutamate or GABA ([[Tastekin 2025#^c01]]). This is a prediction; no recording backs it.

- **What models assume for its sign.** The sources do not agree.

| Source | Sign given to serotonin | Basis | Claim |
|---|---|---|---|
| [[Shiu 2024]] | excitatory (with dopamine and octopamine) | model of adult female FlyWire brain | [[Shiu 2024#^c29]] |
| [[Minnick 2026]] | +1 (with acetylcholine, dopamine, octopamine, tyramine) | model of BANC, parameters of Shiu et al. | [[Minnick 2026#^c11]] |
| [[Pospisil 2024]] | negative (with GABA, glutamate, octopamine) | rate and linear models on FlyWire v783 | [[Pospisil 2024#^c03]] |
| [[Braun 2024]] | left out; neuromodulators not counted, for simplicity | cluster analysis, FlyWire snapshot 630 | [[Braun 2024#^c13]] |

  These are choices made in models, not findings about the fly. Shiu and Pospisil pick opposite signs for the same neurons, and no source here tests either.
- **Shiu's own caution:** dopaminergic and serotonergic neurons will be modelled less well by an excitatory or inhibitory spiking neuron than GABAergic and cholinergic ones ([[Shiu 2024#^c45]]). This is an interpretation, not a test.

- **Not settled by these:** the sign or time course of serotonin's effect on any named cell type; whether the serotonin prediction is right for any given neuron (Berg 2026 withholds it); whether the AVLP inhibition seen with walking is a change in serotonin release or in the cells' activity; what serotonergic neurons do in a resting fly.

- **Against the model's assumption** that a neuron not GABA or glutamate is fast and excitatory (serotonin counted as excitatory in [[Shiu 2024#^c29]], [[Minnick 2026#^c11]]): Pospisil gives it a negative sign ([[Pospisil 2024#^c03]]); Braun leaves it out ([[Braun 2024#^c13]]); Shiu says a spiking excitatory or inhibitory unit fits it less well ([[Shiu 2024#^c45]]); and the label itself is the least reliable of the six predictions ([[Eckstein 2024#^c04]]) and is withheld in the male CNS ([[Berg 2026#^c34]]).
- **Against the model's assumption of silence without drive:** the imaging shows serotonergic neurons changing with walk in both directions ([[Aimon 2023#^c17]], [[Aimon 2023#^c18]]), so some are active in a behaving fly. This is calcium signal in a walking fly, not a resting brain, and bears on Q016 only as far as it goes.
- **For it:** nothing here supports serotonin as a fast excitatory transmitter, other than that two models chose it ([[Shiu 2024#^c29]], [[Minnick 2026#^c11]]).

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

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c02|c02]] *definition*. A neuron is called aminergic only if it co-expresses the vesicular monoamine transporter Vmat and the markers of one monoamine: Tdc2 present and Tbh absent for tyramine, Tdc2 and Tbh for octopamine, Ddc and ple for dopamine, Trh and Ddc for serotonin, Hdc for histamine.
- [[Cachero 2026#^c05|c05]] *observation*. Aminergic transmission in the nerve cord belongs to a small number of primary neurons.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c07|c07]] *observation*. No overlap with vGLUT staining was seen for Lines 3, 4 and 6, and some Line1 neurons in the ventral cluster are vGLUT-positive but are not local neurons; no serotonin-positive local neurons were found. All three are "data not shown".

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c03|c03]] *observation*. Monoaminergic neurons all express *Vmat* and are divided into serotonergic (*SerT*), octopaminergic/tyraminergic (*Tdc2*) and dopaminergic (*ple*) neurons.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c30|c30]] *observation*. Receptors for serotonin, dopamine, octopamine and neuropeptides were widespread; octopamine receptors were expressed in broad but gene- and cell-type specific patterns, and Oamb protein was found in specific lamina neurons and glia, including Lawf2.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c04|c04]] *measurement*. Serotonin was the least reliable prediction: 33% of known cell types correct in FlyWire and 38% in HemiBrain.
- [[Eckstein 2024#^c08|c08]] *observation*. About 20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c46|c46]] *observation*. Predictions of octopamine, dopamine or serotonin are less reliable, for these were scarce in the training data and far exceed the number of types expected to use them.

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
