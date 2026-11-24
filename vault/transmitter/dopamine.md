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

*2026-11-20, from 9 sources.*

- **What was measured in the fly: dopamine neurons are active mostly in walking.** In head-fixed flies on a ball, whole-brain light field imaging of dopamine neurons (TH-Gal4) shows a strong, brain-wide rise of fluorescence locked to walking ([[Aimon 2019#^c06]]), and little activity at rest or in grooming outside the mushroom body area ([[Aimon 2019#^c07]]). With a driver for dopamine and serotonin neurons together the walking rise stays, with more background activity unrelated to behaviour ([[Aimon 2019#^c08]]). Spike-like signals were clearest with that restricted driver ([[Aimon 2019#^c18]]). These are calcium or voltage-sensor fluorescence signals, not spike rates, and the first three are for a whole line, not for one cell type.
- **A second imaging study agrees.** In adult females, dopaminergic neurons are activated globally during spontaneous walk, more than serotonergic ones ([[Aimon 2023#^c15]]). Some dopaminergic components (WE-DA, M-Omega, mushroom body gamma 1 to 3) rise hundreds of milliseconds before walk onset in some trials ([[Aimon 2023#^c23]], [[Aimon 2023#^c25]]). This is calcium imaging of neuropil regressed on walk, so it shows timing relative to walking and not which cells cause it.
- **Where they differ.** [[Aimon 2019#^c07]] says dopamine neurons were nearly quiet at rest. A review says that the spontaneous activity of the dopamine neurons that drive wakefulness regulates later sleep and wake balance ([[Ichinose 2017#^c02]]) and that spontaneous activity represents motivational state ([[Ichinose 2017#^c04]]). These are claims of a review, about particular dopamine types, and are not the same measurement. The imaging does not say that every type is quiet at rest.
- **Types and states.** Different internal states are said to be carried by different, partly overlapping types of dopamine neuron ([[Ichinose 2017#^c03]]). The aminergic lines show distinctly patterned walk maps, unlike the pan-neuronal, GABA, glutamate and acetylcholine lines ([[Aimon 2023#^c16]]).
- **Sign is not fixed.** A review says dopamine's sign depends on the receiving cell: the receptor DopR2 can excite or inhibit depending on cell type, probably through different G proteins ([[Ichinose 2017#^c05]]). It also says the affinities of the four fly dopamine receptors were measured in vitro in different cell lines and never compared, so the threshold at which each detects dopamine is not known ([[Ichinose 2017#^c06]]). That is a statement by the review about work in cell lines, not a measurement in a fly brain.

**What models assume**

| Source | Rule for dopamine | Claim |
|---|---|---|
| [[Shiu 2024]] (FlyWire female brain, LIF) | counted as excitatory, with octopamine and serotonin | [[Shiu 2024#^c29]] |
| [[Minnick 2026]] (BANC, LIF with the Shiu parameters) | +1, with acetylcholine, serotonin, octopamine, tyramine | [[Minnick 2026#^c11]] |
| [[Ozdil 2026]] (FlyWire, 827-neuron network) | excitatory, with acetylcholine | [[Ozdil 2026#^c09]] |
| [[Pospisil 2024]] (FlyWire v783, linear and rate models) | positive weights, with acetylcholine | [[Pospisil 2024#^c02]] |
| [[Braun 2024]] (FlyWire v630, cluster analysis) | neuromodulators left out, for simplicity | [[Braun 2024#^c13]] |

- **These are choices, not measurements.** Four models give dopamine a positive sign and one leaves it out. None of them cites a measurement in this set. The models that give it a sign take it from the sending neuron's predicted transmitter.
- **The author of the leaky model says it fits poorly.** Dopaminergic and serotonergic neurons will be modelled less well by an excitatory or inhibitory spiking neuron than GABAergic and cholinergic ones ([[Shiu 2024#^c45]]). This is the interpretation of the model's own authors.
- **How many neurons.** In the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic together ([[Shiu 2024#^c30]]). Among 613 neurons responding in taste experiments, 2.0 percent are predicted dopaminergic ([[Shiu 2024#^c31]]). These are predictions, not measured labels.
- **The prediction can be wrong in a known case.** Kenyon cells, which other work shows to carry the machinery for acetylcholine, were predicted dopaminergic in 99.9 percent of cases in both the FAFB and HemiBrain datasets, with high confidence ([[Eckstein 2024#^c07]]). Nothing about activity was measured there. The claim is about the predictor, and bears on every sign taken from a predicted transmitter.
- **Plasticity in a model.** In one connectome model, dopamine-gated depression of Kenyon-cell to output-neuron synapses of the aversive compartments takes their mean weight from 0.513 to 0.138 mV after six paired episodes ([[Minnick 2026#^c53]]). This is what that model gives, not a measurement in a fly.
- **Not settled by these:** the sign of dopamine at any one synapse; its time course; what dopamine neurons do in a resting brain beyond the mushroom body area, since the imaging is of fluorescence in head-fixed flies in fixed conditions; how far a predicted dopamine label can be trusted.

**Against the model's assumption** (that it acts as fast excitation, with no ongoing activity and no plasticity)

- The only measured sign statement here says the sign depends on the receptor and the receiving cell ([[Ichinose 2017#^c05]]). This is a review, not a measurement in a fly brain, and no source here measures a fast excitatory effect of dopamine.
- The authors of the rule themselves expect it to fit dopaminergic neurons poorly ([[Shiu 2024#^c45]]).
- Activity of dopamine neurons is low at rest and large in walking ([[Aimon 2019#^c06]], [[Aimon 2019#^c07]]), which does not contradict a silent resting model for these neurons, except in the mushroom body area. It does say dopamine neurons are among the neurons active with walking, and the model gives a walking brain the same dopamine rule.
- The predicted dopamine label of Kenyon cells ([[Eckstein 2024#^c07]]) would give them a positive sign under the rule, against what other work says they use.

**For it**

- Several models adopt a positive sign for dopamine ([[Shiu 2024#^c29]], [[Minnick 2026#^c11]], [[Ozdil 2026#^c09]], [[Pospisil 2024#^c02]]). This shows the convention is common, not that it is true.

## In the project

- Excitatory under `shiu`, the published rule applied as written, which treats every neuron that is not [[GABA]] or [[glutamate]] as fast excitation: [policy.rs:205](../../crates/drosophila-core/src/data/policy.rs#L205) `dopamine: Effect::Excitatory,`
- Under `cautious` its connections are kept as modulatory edges with no fast effect: [policy.rs:220](../../crates/drosophila-core/src/data/policy.rs#L220) `dopamine: Effect::Modulatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- The model has nothing slow, so no modulation at all: [[limitations#^B6|limitation B6]]. [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c06|c06]] *observation*. In dopamine neurons (TH-Gal4) activity rose strongly over a large part of the brain, tightly locked with walking.
- [[Aimon 2019#^c07|c07]] *observation*. Dopamine neurons showed surprisingly little activity while the fly rested or groomed, apart from the mushroom body area.
- [[Aimon 2019#^c08|c08]] *observation*. With a driver for both dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4) the walking-locked rise was also seen, along with more background activity unrelated to behaviour.
- [[Aimon 2019#^c09|c09]] *interpretation*. The global increase with walking may be mediated by neuromodulators.
- [[Aimon 2019#^c18|c18]] *observation*. Spike-like signals were particularly clear with the more restricted driver for dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4).

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c15|c15]] *observation*. Serotonergic (Trh-Gal4) neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic neurons.
- [[Aimon 2023#^c16|c16]] *measurement*. Maps of walk-related activity of the aminergic lines are distinctly patterned, unlike the pan-neuronal and the GABA, glutamate and acetylcholine lines.
- [[Aimon 2023#^c23|c23]] *observation*. Some components rose significantly before walk onset: regions around the oesophagus (posterior slope IPS-Y and SPS), the dopaminergic M-Omega component and the WED-DA-like component.
- [[Aimon 2023#^c25|c25]] *observation*. Some dopaminergic neurons (WE-DA, the M-Omega pattern, MB gamma 1 to 3) are activated hundreds of milliseconds before walk onset in some trials.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c13|c13]] *model*. In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity.

### [[Brezovec 2024]]

Female D. melanogaster, 3-4 days after eclosion, pan-neuronal GCaMP6f, head-fixed on an air-suspended ball in darkness, posterior head cuticle removed, saline at 30 °C, whole-brain two-photon volumes at 1.8 Hz for 30 min, 9 flies; calcium signal, not voltage.

- [[Brezovec 2024#^c20|c20]] *anatomy*. The network picked out for forward velocity contained thirteen mushroom body output neurons, four dopaminergic neurons, five crepine, five SMP and three lateral horn neurons, and no descending neurons.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c02|c02]] *definition*. A neuron is called aminergic only if it co-expresses the vesicular monoamine transporter Vmat and the markers of one monoamine: Tdc2 present and Tbh absent for tyramine, Tdc2 and Tbh for octopamine, Ddc and ple for dopamine, Trh and Ddc for serotonin, Hdc for histamine.
- [[Cachero 2026#^c05|c05]] *observation*. Aminergic transmission in the nerve cord belongs to a small number of primary neurons.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c05|c05]] *anatomy*. Some local neurons are dopaminergic and a large number, mostly ventral, are glutamatergic, by staining for tyrosine hydroxylase and for the vesicular glutamate transporter.
- [[Chou 2010#^c06|c06]] *measurement*. About 2 ± 1 tyrosine-hydroxylase-positive cells were found in the lateral cluster and about 2 ± 1 in the ventral cluster, among the cells labelled by Lines 3, 4, 5 and 10 together (12 antennal lobes).

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c03|c03]] *observation*. Monoaminergic neurons all express *Vmat* and are divided into serotonergic (*SerT*), octopaminergic/tyraminergic (*Tdc2*) and dopaminergic (*ple*) neurons.
- [[Davie 2018#^c05|c05]] *observation*. Among the dopaminergic neurons, *Fer2* marks a cluster of protocerebral anterior-medial (PAM) cells.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c17|c17]] *observation*. Candidate dopaminergic neurons were those expressing ple (tyrosine hydroxylase), ddc, Vmat and DAT together; only known dopaminergic cell types and one medulla neuron, Mi15, did.
- [[Davis 2020#^c18|c18]] *observation*. Vmat protein was found in Mi15, which the article calls the first identified columnar dopaminergic cell type within the optic lobe.
- [[Davis 2020#^c19|c19]] *observation*. Both Mi15 drivers express dopaminergic and cholinergic markers.
- [[Davis 2020#^c30|c30]] *observation*. Receptors for serotonin, dopamine, octopamine and neuropeptides were widespread; octopamine receptors were expressed in broad but gene- and cell-type specific patterns, and Oamb protein was found in specific lamina neurons and glia, including Lawf2.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c07|c07]] *observation*. Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence.

### [[Ichinose 2017]]

A review, no new measurements. It reports mainly work on adult Drosophila dopamine neurons (calcium imaging in head-fixed flies, behaviour, some electrophysiology) and some work in rodents; the conditions are those of the studies it cites and are not given here.

- [[Ichinose 2017#^c02|c02]] *interpretation*. Spontaneous activity of the dopamine neurons that drive wakefulness is said to regulate present and future sleep/wake balance, depending on the animal's sleep need.
- [[Ichinose 2017#^c03|c03]] *interpretation*. Different internal states (hunger, sleep need, sexual drive) are said to be represented by different but partly overlapping types of dopamine neurons, and the activity pattern of the types together to bias which behaviour is chosen.
- [[Ichinose 2017#^c04|c04]] *interpretation*. One major function of spontaneous dopamine-neuron activity is said to be to represent motivational states and to shape behaviour by changing the excitability of key behaviour-executing neurons, such as P1 (courtship) or the dorsal fan-shaped body (sleep).
- [[Ichinose 2017#^c05|c05]] *interpretation*. Dopamine's sign at a receiving cell is said to depend on the cell: the receptor DopR2 can be excitatory or inhibitory depending on cell type, probably by engaging different G proteins.
- [[Ichinose 2017#^c06|c06]] *observation*. The affinities of the four fly dopamine receptors have been measured in vitro in different cell lines and never compared directly, so the threshold at which each detects dopamine is not known.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c53|c53]] *model*. Dopamine-gated depression of the Kenyon-cell to MBON synapses of the aversive compartments takes their mean weight from 0.513 to 0.138 mV after six paired episodes.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c46|c46]] *observation*. Predictions of octopamine, dopamine or serotonin are less reliable, for these were scarce in the training data and far exceed the number of types expected to use them.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c02|c02]] *model*. Neurons with acetylcholine or dopamine as transmitter are given positive weights on their downstream neurons.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c29|c29]] *model*. Neurons predicted dopaminergic, octopaminergic or serotonergic are counted as excitatory.
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.
- [[Shiu 2024#^c45|c45]] *interpretation*. Dopaminergic and serotonergic neurons will be modelled less well by an excitatory or inhibitory spiking neuron than GABAergic and cholinergic ones.
