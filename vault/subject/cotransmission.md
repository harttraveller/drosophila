---
kind: subject
type: behaviour
aliases: [co-transmission, co-release]
---
One neuron releasing more than one transmitter, or a transmitter and a peptide.

## What the sources say

*2026-11-20, from 9 sources.*

- **No source measured cotransmission in the fly with a physiology experiment that bears on the model.** Most of what the sources say is about how their own models handle it, or about predictions from electron microscopy. The one direct test in a fly is negative: L1 shows no sign of releasing GABA with glutamate [[Molina-Obando 2019#^c24]].
- **Where they agree: cotransmission is expected but not resolved.** One source expects cotransmission of fast transmitters with neuropeptides and neuromodulators to be common, while examples for single cell types are sparse [[Eckstein 2024#^c17]]. The same source expects monoamines and neuropeptides to be released together with acetylcholine, glutamate or GABA, and takes those three as mutually exclusive in one neuron [[Eckstein 2024#^c16]]. Another says there are known examples in the fly and that it is unclear how widespread it is [[Lin 2024#^c09]]. These are authors' expectations, not measurements.
- **What models assume.** Four connectome-based models give each neuron one transmitter, used for all its connections:
    - one transmitter per neuron (Dale's law), with a neuron called uncertain if its top two synapse-level predictions differ by under 10% [[Eckstein 2024#^c15]] and [[Lin 2024#^c09]];
    - the transmitter of a connection is the majority over its synapses [[Braun 2024#^c16]];
    - the transmitter most often predicted for a neuron is used for all its connections, in a leaky-integrator model of head and antennal movement [[Ozdil 2026#^c10]];
    - each neuron is exclusively inhibitory or exclusively excitatory, and the model leaves out neuropeptides and neuromodulation [[Shiu 2024#^c27]], [[Shiu 2024#^c44]].
- **The predictors are trained so that they cannot report it.** In the male CNS predictor, cell types with evidence of cotransmission, or with both positive and negative evidence for one transmitter, were removed from the training data [[Berg 2026#^c27]]. In the FlyWire predictor, all presynapses of a training neuron were assumed to use the one small-molecule transmitter reported for the cell type [[Eckstein 2024#^c36]]. A one-transmitter output therefore does not test the one-transmitter assumption.
- **What the predictions show (anatomy only, no activity measured).** Of 183 secondary hemilineages per hemisphere in FlyWire, 163 were predicted to express one fast transmitter, 19 two and 3 three, and 88% were strongly biased toward one [[Eckstein 2024#^c14]]. These are predicted labels, so they carry the classifier's error rate; the authors read the exceptions partly as real switches in development and partly as mispredictions. Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type [[Eckstein 2024#^c18]]. The authors think the dopamine and serotonin labels are probably mispredictions, so this is not shown to be cotransmission.
- **Fly measurements, all indirect.**
    - GABA and ChAT signal were both found on R5 axons in the ellipsoid body ring of the female fly brain [[Ho 2022#^c12]]. Two signals on the same axons do not show that one neuron releases both.
    - L1 expresses high levels of genes for glutamate synthesis, has no GABA-synthesis enzymes and no anti-GABA signal in terminals or cell bodies, while C2 and C3 are GABA positive [[Molina-Obando 2019#^c23]]. The authors find no evidence that L1 releases GABA with glutamate [[Molina-Obando 2019#^c24]]. This is one cell type, for GABA with glutamate only.
    - The model does not predict the strong activation and silencing phenotype of the Usnea cell type. Knockdown of a neuropeptide-processing gene copied its silencing phenotype, so Usnea may be neuropeptidergic [[Shiu 2024#^c61]]. This is a suggestion from one phenotype.
- **A model that does assume two transmitters.** The model of the optic lobe motion pathways (non-spiking, not a measurement) predicts that R8 photoreceptors release both acetylcholine and histamine. Their output is made depolarising or hyperpolarising by whether the target cell type is known to express the histamine-gated chloride channel gene ort [[Lappalainen 2024#^c15]]. The prediction is the authors' model choice.
- **Not settled by these.** The sources give no measure of how many fly neurons release two fast transmitters. They name outstanding items before connection signs are accurate: other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic cotransmission, receptor expression and gap junctions [[Eckstein 2024#^c42]]. Whether a neuron's second transmitter changes the sign of any connection is not measured here.

**Against the model's assumption** (one transmitter and one sign per neuron)

- Cotransmission with neuropeptides and neuromodulators is expected to be common [[Eckstein 2024#^c17]], and the model leaves out neuropeptides [[Shiu 2024#^c44]]. The Usnea result is consistent with a missed peptidergic effect [[Shiu 2024#^c61]].
- The predictors cannot report cotransmission, because of how they were trained [[Berg 2026#^c27]], [[Eckstein 2024#^c36]].
- R8 is modelled with two transmitters of opposite effect on different targets [[Lappalainen 2024#^c15]].

**For it**

- Most hemilineages (163 of 183) were predicted to use one fast transmitter [[Eckstein 2024#^c14]], though these are predictions.
- In the one cell type tested directly, L1, there is no sign of GABA with glutamate [[Molina-Obando 2019#^c24]].
- Acetylcholine, glutamate and GABA are taken as mutually exclusive in a neuron [[Eckstein 2024#^c16]], an expectation and not a measurement.

## In the project

- The model gives a neuron one transmitter, the dataset's consensus prediction, and so one sign.
- [[limitations#^A3|limitation A3]], [[limitations#^B5|limitation B5]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c27|c27]] *model*. Cell types with evidence of cotransmission, or with both positive and negative evidence for one transmitter, were removed from the transmitter training data.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c16|c16]] *model*. The transmitter of a connection from one neuron to another is the one chosen by a majority vote over the synapses.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c03|c03]] *observation*. Within a trajectory of the atlas (a hemilineage), cells expressed mainly one fast transmitter.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c07|c07]] *observation*. Two clusters express both *VGlut* and *ort*; they could be linked to Tm5c and Dm8 but not told apart.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c15|c15]] *observation*. For nearly all profiled neurons the markers indicate a single one of the four fast transmitters.
- [[Davis 2020#^c19|c19]] *observation*. Both Mi15 drivers express dopaminergic and cholinergic markers.
- [[Davis 2020#^c23|c23]] *observation*. Both R8 drivers express cholinergic and histaminergic markers; the cholinergic marker VAChT was found as tagged protein in R8 medulla terminals and not in R7.
- [[Davis 2020#^c26|c26]] *anatomy*. At one reconstructed R8 cell's presynaptic sites, cell types with and without histamine receptor expression are often next to the same presynapse; for a reconstructed R7 cell this is not so, and all of R7's targets express a histamine receptor.
- [[Davis 2020#^c27|c27]] *interpretation*. From the transcripts and the targets' receptors, the authors conclude that R8 cells have a dual histaminergic and cholinergic phenotype; the spatial pattern fits either co-release or separately regulated release from different vesicles at the same sites.
- [[Davis 2020#^c28|c28]] *observation*. The nitric oxide synthase Nos is expressed in the lamina cell types C2, C3 and Lawf2 and the medulla cell types Mi4, Pm4, Tm4 and Mi15; Nos protein was confirmed in C3.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c07|c07]] *observation*. Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence.
- [[Eckstein 2024#^c14|c14]] *observation*. Of 183 secondary hemilineages per hemisphere in FlyWire, 163 were predicted to express a single fast transmitter, 19 two and 3 three, and 88% were strongly biased toward one transmitter.
- [[Eckstein 2024#^c15|c15]] *model*. Every neuron is assumed to use a single transmitter (Dale's law) and is labelled with it; a neuron is called uncertain if its top two synapse-level predictions differ by under 10%.
- [[Eckstein 2024#^c16|c16]] *interpretation*. Acetylcholine, glutamate and GABA are taken as mutually exclusive in a neuron, but co-transmission of monoamines and of neuropeptides with them is expected to be common.
- [[Eckstein 2024#^c17|c17]] *interpretation*. Co-transmission of fast transmitters with neuropeptides and other neuromodulators is expected to be common in the brain, though examples at the resolution of individual cell types are sparse.
- [[Eckstein 2024#^c18|c18]] *observation*. Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type.
- [[Eckstein 2024#^c36|c36]] *model*. All presynapses of a ground-truth neuron were assumed to use the one small-molecule transmitter reported for the cell type in the literature.
- [[Eckstein 2024#^c42|c42]] *interpretation*. Before connection signs are accurate, the authors list as outstanding the transmitter mispredictions, other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic co-transmission, postsynaptic receptor expression and gap junctions.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c12|c12]] *observation*. GABA and ChAT signal were both found on R5 axons in the ellipsoid body ring.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c32|c32]] *observation*. Coupling between projection neurons of one glomerulus is stronger for depolarising steps than for hyperpolarising steps, and cadmium (100 µM) lowers but does not abolish the transmission of depolarising steps and does not change that of hyperpolarising steps.
- [[Kazama 2009#^c33|c33]] *interpretation*. The authors conclude that the connections between projection neurons of one glomerulus are mixed electrical and chemical synapses.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c15|c15]] *model*. R8 photoreceptors are predicted to release both acetylcholine and histamine; their output is made depolarizing or hyperpolarizing according to whether the target cell type is known to express the histamine receptor gene ort, which encodes a histamine-gated chloride channel.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c09|c09]] *model*. Each neuron is assumed to release one transmitter (Dale's law), and the authors say there are known examples of cotransmission in the fly and that it is unclear how widespread it is.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c23|c23]] *anatomy*. L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive.
    - supported by [[Molina-Obando 2019#^c24]]
- [[Molina-Obando 2019#^c24|c24]] *interpretation*. There is no evidence that L1 releases GABA together with glutamate.
    - supports [[Molina-Obando 2019#^c23]]

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c44|c44]] *model*. A network trained on the transmitters of 59 cell types predicted R8 as histamine; the same network predicted acetylcholine for Mi15, with limited predictions for other transmitters.
- [[Nern 2025#^c45|c45]] *interpretation*. Most neurons signal with a single dominant transmitter and release the same at all terminals, but the prediction method cannot see peptide release or co-transmission.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c10|c10]] *model*. The transmitter of a neuron is the one most often predicted for it, and is used for all its connections.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c06|c06]] *observation*. Whether another transmitter or a neuropeptide is present with GABA in the Krasavietz LNs was not examined.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c27|c27]] *model*. GABAergic and glutamatergic neurons are assumed inhibitory and each neuron is assumed exclusively inhibitory or exclusively excitatory.
- [[Shiu 2024#^c44|c44]] *model*. The model does not account for neuropeptides or neuromodulation.
- [[Shiu 2024#^c61|c61]] *observation*. The model does not predict the strong activation and silencing phenotype of the Usnea cell type; knockdown of a neuropeptide-processing gene copied its silencing phenotype, so Usnea may be neuropeptidergic.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c34|c34]] *interpretation*. PNs excite eLNs through acetylcholine, in addition to coupling to them electrically.
- [[Yaksi 2010#^c49|c49]] *interpretation*. eLN output synapses depend on the target: onto PNs largely or purely electrical, onto iLNs largely chemical with a smaller electrical component.
- [[Yaksi 2010#^c56|c56]] *interpretation*. Figure S1's summary: eLN-to-PN synapses are largely electrical, PN-to-eLN and eLN-to-iLN synapses are largely nicotinic cholinergic with an added electrical component.
