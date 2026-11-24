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

*2026-11-20, from 22 sources.*

**Measured in the fly: acetylcholine excites, through nicotinic receptors, in the cells tested.**
- Large ventrolateral clock neurons (lLNv, brain explant): bath acetylcholine depolarised them and drove a burst of spikes lasting tens of seconds (4 cells) ([[McCarthy 2011#^c20]]). Nicotine depolarised them to a plateau of about -11 mV ([[McCarthy 2011#^c21]]). Curare and alpha-bungarotoxin stopped their spikes ([[McCarthy 2011#^c22]], [[McCarthy 2011#^c23]]). The authors conclude the lLNv carry nicotinic receptors that mediate excitatory input ([[McCarthy 2011#^c26]]).
- Ring neuron R5 to compass neuron EPG (ex vivo, paired recordings): R5 spikes evoked small depolarizations in EPG, nearly abolished by mecamylamine, a nicotinic blocker ([[Ho 2022#^c13]]). The authors conclude R5 excites EPG by cholinergic signalling ([[Ho 2022#^c14]]). About 30% of R5 neurons carry a ChAT reporter ([[Ho 2022#^c10]]).
- Flight motoneurons: constant optogenetic activation of the cholinergic neurons upstream raised their firing rates ([[Hurkey 2023#^c17]]). Cholinergic input to their dendrites was shown by GRASP and earlier physiology ([[Hurkey 2023#^c18]]).
- Slow tibia flexor motor neurons (in vivo, front-leg segment): the nicotinic antagonist MLA lowered their spontaneous firing and the resting force ([[Azevedo 2020#^c11]]). The authors conclude the firing is set by excitatory synaptic input ([[Azevedo 2020#^c12]]).
- Muscarinic receptors do not simply excite. Muscarine lowered baseline and odour responses of antennal-lobe projection neurons (bath, 30 min), but a local puff did nothing ([[Rozenfeld 2019#^c02]]). It raised excitability of GABAergic local neurons (iLNs) ([[Rozenfeld 2019#^c22]], [[Rozenfeld 2019#^c24]]). The authors note the same receptor was inhibitory in Kenyon cells ([[Rozenfeld 2019#^c10]]). Those results are calcium signals and, for iLNs, patch recordings; they are not about nicotinic transmission.

**The reversal potential of acetylcholine.** Three sources give one, from different things.

| Source | Value | What it is | Preparation | Claim |
|---|---|---|---|---|
| McCarthy 2011 | -8.9 ± 1.4 mV (ACh); -14.9 ± 1.4 mV (nicotine) | measured current reversal, lLNv, in TTX | brain explant, voltage clamp | [[McCarthy 2011#^c25]] |
| Liu 2022 | -10 mV | set in a passive model of lateral horn neurons | model fitted to explant recordings | [[Liu 2022#^c31]] |
| Groschner 2022 | -21 mV | used in a T4 model, from voltage clamp, corrected for dendritic site | in vivo T4 recordings and model | [[Groschner 2022#^c19]] |

The same T4 model uses -71 mV for glutamate and -68 mV for GABA, with a fitted leak reversal of -65 mV ([[Groschner 2022#^c19]]). The somatic and dendritic reversal for acetylcholine currents differed in the compartmental model; those for glutamate and GABA did not ([[Groschner 2022#^c31]]). McCarthy 2011 take their value as near that of a non-selective monovalent cation channel ([[McCarthy 2011#^c25]]). Liu 2022 expect the result to apply to other cholinergic connections and expect other transmitters to meet other driving forces ([[Liu 2022#^c47]]).

**Walking raises activity in cholinergic neurons, as in other transmitter classes.** Calcium imaging (not spikes) of cholinergic neurons showed a global rise with walking, R² 0.49 ([[Aimon 2019#^c05]]). Cholinergic and GABAergic lines both rose ([[Aimon 2023#^c11]]). The maps of walk-related activity of cholinergic, glutamatergic and GABAergic neurons were alike (cosine similarity 0.98 to 0.99) ([[Aimon 2023#^c13]]). This says the signal does not separate the classes; it does not say which cells fire.

**How often the transmitter is predicted, and how reliable that is (a prediction, not a measurement).**
- About 55% of neurons in the FlyWire volume are predicted cholinergic, 24% glutamatergic, 14% GABAergic ([[Shiu 2024#^c30]]). Most central brain neurons are predicted cholinergic ([[Eckstein 2024#^c21]]). Among 613 neurons responding in taste experiments, 52% ([[Shiu 2024#^c31]]).
- Known cholinergic cell types were predicted correctly 91% of the time in both FlyWire and HemiBrain ([[Eckstein 2024#^c03]]); known cell types of five classes were 85% to 100% correct.
- Known errors: Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases ([[Eckstein 2024#^c07]]). About 20% (HemiBrain) and 25% (FlyWire) of olfactory sensory neurons are likely mispredicted serotonergic instead of cholinergic ([[Eckstein 2024#^c08]]). Glycinergic neurons were mostly predicted acetylcholine ([[Eckstein 2024#^c10]]).
- Mixed types: antennal lobe local neurons of hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48) and three other classes ([[Eckstein 2024#^c18]]); ALv2 had 133 glutamatergic and 28 potentially cholinergic neurons ([[Eckstein 2024#^c19]]). The authors take 18% to 27% of antennal lobe local neurons to be cholinergic and lateral excitation there to be more prominent than thought ([[Eckstein 2024#^c20]]). In the fan-shaped body, 83% to 96% of column-wise input, intrinsic and output types are predicted cholinergic ([[Eckstein 2024#^c27]]); hDelta and vDelta predictions differ between HemiBrain and FlyWire ([[Eckstein 2024#^c28]]).
- Two cell types where the prediction is set against another record: both APL neurons are predicted cholinergic, while the connectome's own annotation lists GABA as verified ([[Minnick 2026#^c31]]); the antennal-lobe local neurons number 105 cholinergic among 161 glutamatergic and 146 GABAergic ([[Minnick 2026#^c30]]). Lin 2024 replaced the predictor's output with acetylcholine for about 1,600 Kenyon cells because it was often wrong for them ([[Lin 2024#^c14]]). Karuppudurai 2014 found Tm5a and Tm5b stain for choline acetyltransferase and not VGlut ([[Karuppudurai 2014#^c09]]).
- Network structure (anatomy): GABAergic neurons have more inputs and targets and form larger synaptic counts than cholinergic ones ([[Eckstein 2024#^c29]], [[Eckstein 2024#^c30]]). Most unidirectional connections are cholinergic; reciprocal ones hold fewer ([[Lin 2024#^c22]]). Acetylcholine with GABA is the commonest reciprocal pairing ([[Lin 2024#^c18]]). Rich-club neurons are less often cholinergic ([[Lin 2024#^c28]]). Feedforward connections between superclasses are mostly excitatory in composition, feedback more inhibitory ([[Berg 2026#^c36]]). Predicted cholinergic circuits: feeding initiation ([[Shiu 2022#^c06]]), taste-peg targets ([[Tastekin 2025#^c01]], [[Tastekin 2025#^c02]]).

**What models assume.** Acetylcholine excites, GABA inhibits; glutamate is treated as inhibitory in most: [[Braun 2024#^c11]], [[Ozdil 2026#^c09]], [[Pospisil 2024#^c02]], [[Lappalainen 2024#^c12]] (depolarizing for cholinergic output), [[Minnick 2026#^c11]]. Lin 2024 write that glutamate "can be either excitatory or inhibitory" ([[Lin 2024#^c08]]). Dallmann 2026 give GABA and glutamate negative weights and weight zero to unreliable predictions ([[Dallmann 2026#^c13]]). Several authors take a predicted cholinergic neuron to excite its targets without testing it: [[Braun 2024#^c10]], [[Dallmann 2026#^c08]]. Lappalainen 2024 make R8 output depolarizing or hyperpolarizing by whether the target expresses the histamine receptor, since R8 is predicted to release both acetylcholine and histamine ([[Lappalainen 2024#^c15]]). Minnick 2026 note the model has no electrical synapses and reads every chemical synapse of cholinergic local neurons as full-strength excitation ([[Minnick 2026#^c26]]).

**Not settled by these.** No source here measures the sign of a connection from a neuron predicted cholinergic across the brain. The measured cases are a handful of cell types. Whether the muscarinic effects (excitatory in iLNs, inhibitory elsewhere) matter for a network sign is not tested.

**For the model's assumption that acetylcholine excites.** Measured excitation by nicotinic receptors in lLNv, EPG, flight motoneurons and slow leg motor neurons ([[McCarthy 2011#^c26]], [[Ho 2022#^c14]], [[Hurkey 2023#^c17]], [[Azevedo 2020#^c11]]). Reversal potentials of -9 to -21 mV (table above) are the values the sources measured or used; Liu 2022 set -10 mV with a rest of -55 mV, 45 mV above it ([[Liu 2022#^c31]]).

**Against the model's assumptions.**
- One sign for every target: muscarinic receptors act with either sign ([[Rozenfeld 2019#^c10]]). Acetylcholine receptors were measured only in few cell types.
- Prediction of the sending neuron's transmitter: wrong or mixed for Kenyon cells, olfactory sensory neurons, APL and antennal lobe local neurons ([[Eckstein 2024#^c07]], [[Eckstein 2024#^c08]], [[Minnick 2026#^c31]], [[Eckstein 2024#^c18]]). A wrong cholinergic or non-cholinergic call flips a sign in the model; this bears on Q014.
- No ongoing activity (Q016): in vivo motor neuron firing at rest depends on nicotinic input ([[Azevedo 2020#^c11]]), and the lLNv oscillation in the explant depended on nicotinic receptors ([[McCarthy 2011#^c12]]). Both are single cell types.
- Glutamate (Q031): the sources here do not measure it; they show it is assumed inhibitory and called either way by Lin 2024 ([[Lin 2024#^c08]]).

## In the project

- Excitatory for every target, in both built-in policies: [policy.rs:201](../../crates/drosophila-core/src/data/policy.rs#L201) `acetylcholine: Effect::Excitatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- One sign for every target is a simplification ([[limitations#^B5|limitation B5]]), and the transmitter is a prediction ([[limitations#^A3|limitation A3]]).
- [[lLN1_bc]] is predicted to use it and is made inhibitory by the `settled` preset: [[Q012 lln1 bc sign|Q012]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c05|c05]] *measurement*. GCaMP6f in cholinergic neurons (Cha-Gal4) also showed a global rise with walking, with R² of 0.49 for average ΔF/F against walking.

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c11|c11]] *observation*. Lines for excitatory (cholinergic) and inhibitory (GABAergic) neurons both show an increase in global activity during walk.
- [[Aimon 2023#^c13|c13]] *measurement*. The maps of walk-related activity of cholinergic, glutamatergic and GABAergic neurons are very alike (cosine similarity 0.98 to 0.99).

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c11|c11]] *measurement*. Bath-applied 1 μM MLA, an antagonist of nicotinic acetylcholine receptors, lowered the spontaneous firing rate of slow motor neurons and reduced the resting force on the probe by about 1.5 μN, about 15% of the fly's weight.
- [[Azevedo 2020#^c12|c12]] *interpretation*. The authors conclude that the spontaneous firing of slow motor neurons is set by excitatory synaptic input.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c36|c36]] *observation*. Feedforward connections between superclasses have predominantly excitatory transmitter compositions, while feedback connections (for example central brain to optic lobes) are more inhibitory.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c10|c10]] *interpretation*. The three command-like neurons are predicted cholinergic from electron microscopy, and the authors take them therefore probably to excite their downstream descending neurons.
- [[Braun 2024#^c11|c11]] *model*. The sign of a connection in the authors' network analysis is excitatory for the transmitter acetylcholine and inhibitory for GABA.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c01|c01]] *definition*. A neuron's fast transmitter is called by whichever of three genes is expressed highest in it: the vesicular acetylcholine transporter VAChT (cholinergic), Gad1 (GABAergic) or VGlut (glutamatergic).
- [[Cachero 2026#^c03|c03]] *observation*. Within a trajectory of the atlas (a hemilineage), cells expressed mainly one fast transmitter.
- [[Cachero 2026#^c04|c04]] *observation*. Across all neurons of the nerve cord, acetylcholine is the commonest fast transmitter, then GABA, then glutamate; this agrees with the transmitters predicted for the connectome.
- [[Cachero 2026#^c07|c07]] *interpretation*. Transmitter identity is not tied to Notch status across the nerve cord: Notch-ON hemilineages can be inhibitory and Notch-OFF ones excitatory, it depends on the lineage, and in lineage 06 both hemilineages are GABAergic.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c04|c04]] *anatomy*. The large majority of local neurons are GABAergic; a few are cholinergic, and a larger minority are neither GABAergic nor cholinergic by anti-GABA and anti-ChAT staining.
- [[Chou 2010#^c08|c08]] *measurement*. Line5 (about 56 local neurons) has per antennal lobe 42 ± 10 GABA-positive cells, 2 ± 3 GABA-negative and Cha-positive cells, and 14 ± 9 negative for both (10 lobes).
- [[Chou 2010#^c09|c09]] *measurement*. Line10 (about 103 mostly bilateral local neurons) has per antennal lobe 54 ± 13 GABA-positive cells, 1 ± 1 GABA-negative and Cha-positive, and 33 ± 6 negative for both (6 lobes).
- [[Chou 2010#^c10|c10]] *measurement*. Line6 (about 7 local neurons per lobe) has 7 ± 1 GABA-positive cells, 0 Cha-positive and 0.4 ± 0.5 negative for both; Line3 and Line4 each have about 1 ± 1 Cha-positive cell among about 30 labelled.
- [[Chou 2010#^c11|c11]] *observation*. The cells that are GABA-negative and Cha-positive among the cells labelled by GH298 (Line4) were excluded from its count of local neurons because they are projection neurons by single-cell clone analysis.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c45|c45]] *observation*. Table 1 gives the sign of the response to ON and OFF stimuli, time course and transmitter of L1 to L5: L1 to L4 hyperpolarise to ON and depolarise to OFF, L5 the reverse; transmitters are glutamate for L1 and acetylcholine for L2 to L5.
- [[Currier 2023#^c71|c71]] *observation*. Table 2 lists, for the ON-pathway medulla cells, the temporal class, selectivity, transmitter and where the output lands on T4: Mi1 ACh, centre; Mi4 GABA, trailing edge; Mi9 glutamate, leading edge; Tm3 ACh, centre; CT1 (medulla) GABA, trailing edge.
- [[Currier 2023#^c72|c72]] *observation*. Table 2 lists, for the OFF-pathway medulla cells: Tm1 ACh, centre; Tm2 ACh, centre; Tm4 ACh, centre; Tm9 ACh, leading edge; CT1 (lobula) GABA, trailing edge, all feeding T5.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c08|c08]] *interpretation*. RRN is predicted from the neurotransmitter classification of the connectome to be cholinergic, which the authors take to mean it excites its targets.
- [[Dallmann 2026#^c13|c13]] *model*. In that analysis GABAergic and glutamatergic neurons were given negative weights, on the ground that they are frequently inhibitory in Drosophila, and neurons whose transmitter prediction was unreliable were given weight zero.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c01|c01]] *measurement*. Of the 56,902 cells kept, 24,802 (43.6%) are called cholinergic by *VAChT*, 13,296 (23.4%) glutamatergic by *VGlut* and 6,177 (10.8%) GABAergic by *Gad1*.
- [[Davie 2018#^c02|c02]] *definition*. A cluster is given a transmitter by comparing the markers found for it with published marker genes of known cell types; the figure legend names *VAChT* for cholinergic, *VGlut* for glutamatergic and *Gad1* for GABAergic cells.
- [[Davie 2018#^c10|c10]] *observation*. Large unannotated clusters at the centre of the plot express cholinergic, GABAergic and glutamatergic markers and have no marked gene signature.
- [[Davie 2018#^c12|c12]] *model*. When cells are clustered by regulatory networks (SCENIC), they group along one axis by transmitter type, with *acj6* and *ap* predicted for cholinergic, *fkh* and *svp* for glutamatergic, and *croc* and *Lim3* for GABAergic neurons.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c14|c14]] *definition*. Transmitters are assigned from four marker genes: Hdc for histamine, Gad1 for GABA, VAChT for acetylcholine and VGlut for glutamate.
- [[Davis 2020#^c16|c16]] *observation*. The cholinergic marker ChAT matched VAChT almost perfectly across cell types. The one exception, ChAT without VAChT in the R7 driver line, is put down to dorsal rim R8 cells labelled by that driver.
- [[Davis 2020#^c19|c19]] *observation*. Both Mi15 drivers express dopaminergic and cholinergic markers.
- [[Davis 2020#^c20|c20]] *observation*. Neuron type T1 expressed none of the markers VGlut, VAChT, Vmat and Gad1. It does not express bruchpilot, and electron microscopy has found few T1 presynaptic sites.
- [[Davis 2020#^c21|c21]] *interpretation*. Where the article's transmitter assignments differ from earlier ones made with reporter transgenes, the authors attribute the difference to unfaithful transgene expression and judge their own assignments more reliable.
- [[Davis 2020#^c22|c22]] *observation*. Lim3 is expressed in the GABAergic Dm10 and not in the other Dm cell types profiled; the legend says Lim3 was not expressed in cholinergic Dm12, and also that all other Dms in the group are glutamatergic.
- [[Davis 2020#^c23|c23]] *observation*. Both R8 drivers express cholinergic and histaminergic markers; the cholinergic marker VAChT was found as tagged protein in R8 medulla terminals and not in R7.
- [[Davis 2020#^c24|c24]] *observation*. All seven R8 targets that are in the dataset and identified by electron microscopy (Dm9, Mi1, Mi4, Mi15, R7, L1, Tm20) express one or more nicotinic subunits.
- [[Davis 2020#^c27|c27]] *interpretation*. From the transcripts and the targets' receptors, the authors conclude that R8 cells have a dual histaminergic and cholinergic phenotype; the spatial pattern fits either co-release or separately regulated release from different vesicles at the same sites.
- [[Davis 2020#^c38|c38]] *observation*. The inputs to T5 (Tm1, Tm2, Tm4, Tm9) are all cholinergic, whereas the inputs to T4 are a mixture of GABAergic (C3, Mi4), cholinergic (Mi1, Tm3) and glutamatergic (Mi9) cell types, which the authors take to suggest different input signs.
- [[Davis 2020#^c54|c54]] *observation*. The inner (colour vision) R8 photoreceptors carry the tagged cholinergic protein VAChT-HA in their medulla terminals, including the dorsal rim R8 cells, which are specialised for polarised light and express rhodopsin Rh3, otherwise expressed in R7 cells.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c03|c03]] *measurement*. Known cholinergic, glutamatergic, GABAergic, dopaminergic and octopaminergic cell types were predicted correctly in 85% to 100% of cases, in both FlyWire and HemiBrain.
- [[Eckstein 2024#^c07|c07]] *observation*. Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence.
- [[Eckstein 2024#^c08|c08]] *observation*. About 20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic.
- [[Eckstein 2024#^c10|c10]] *observation*. Neurons that use a transmitter outside the six are given one of the six: glycinergic neurons were mostly predicted acetylcholine, and several peptidergic classes were mostly predicted GABA, octopamine, acetylcholine, serotonin or glutamate, with mean confidence 0.3 to 0.7.
- [[Eckstein 2024#^c18|c18]] *observation*. Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type.
- [[Eckstein 2024#^c19|c19]] *observation*. The hemilineage ALv2 of antennal lobe local neurons was predicted to contain 133 glutamatergic neurons and 28 potentially cholinergic ones, and one GABAergic neuron on each side.
- [[Eckstein 2024#^c20|c20]] *interpretation*. Between 18% and 27% of antennal lobe local neurons may be cholinergic, which the authors take to mean lateral excitation is more prominent in the antennal lobe than thought.
- [[Eckstein 2024#^c21|c21]] *observation*. Most neurons in the central brain were predicted cholinergic, with smaller fractions glutamatergic and GABAergic; putative excitatory neurons predominate.
- [[Eckstein 2024#^c27|c27]] *observation*. In the fan-shaped body, row-wise tangential input is about 84% glutamatergic, and almost all column-wise input, intrinsic and output types are predicted cholinergic (about 87%, 88% and 96%); the authors report no inhibitory local neurons in the structure.
- [[Eckstein 2024#^c28|c28]] *observation*. In the HemiBrain, 30% of hDelta neurons of the fan-shaped body were predicted cholinergic and 45% dopaminergic, and 40% of vDelta neurons glutamatergic and 35% dopaminergic, while in FlyWire they come out 83% and 85% cholinergic.
- [[Eckstein 2024#^c29|c29]] *observation*. GABAergic neurons have more input neurons and more downstream targets than cholinergic ones, are smaller by cable length, more local and less polarized.
- [[Eckstein 2024#^c30|c30]] *observation*. GABAergic connections show a greater synaptic count than cholinergic ones, and sit slightly closer to the target neuron's primary branch point.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c17|c17]] *observation*. The nicotinic subunit Dα7, expressed from a UAS line in T4/T5, is found in the dendrites of both T4 and T5 and not in their axon terminals.
- [[Fendl 2020#^c18|c18]] *observation*. On single T4 and T5 dendrites Dα7 is along the central area and the distal tips, and absent from the proximal base.
- [[Fendl 2020#^c19|c19]] *measurement*. A T4 dendrite carries on average 92.67 Dα7 puncta (SD 18.67, n = 6) and a T5 dendrite 110.6 (SD 21.53, n = 5), against 86.45 (SD 14.37) and 160.50 (SD 26.93) cholinergic input synapses per T4 and T5 cell in electron microscopy (n = 20 each); the T4 pair does not differ (p = 0.46) and the T5 pair does (p = 2.1e-4, t-test).
- [[Fendl 2020#^c20|c20]] *interpretation*. T5 dendrites have about 60 cholinergic input synapses (from Tm9, at the distal tips) with no matching Dα7 puncta; they are suggested to act through other receptors, such as muscarinic ones.
- [[Fendl 2020#^c21|c21]] *observation*. Dα7 overexpressed in Mi1, a cell said by RNA sequencing not to express Dα7, goes to medulla layers 1 and 5, where Mi1 receives cholinergic input.
- [[Fendl 2020#^c22|c22]] *interpretation*. The tagged Dα7 line marks nicotinic acetylcholine receptors in general and cannot show which subunits a synapse has.
- [[Fendl 2020#^c23|c23]] *observation*. Overexpressed Dα7 is stronger in medulla layer 10 and lobula layer 1 than the endogenous protein, as judged by an antibody and by a Trojan-Gal4 line.
- [[Fendl 2020#^c32|c32]] *interpretation*. The Dα7 sites in the centre of T4 and T5 dendrites are taken to be the cholinergic input of the central, fast, excitatory arm of the motion detector model: from Mi1 and Tm3 for T4, and from Tm1, Tm2 and Tm4 for T5.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c24|c24]] *observation*. L1 is glutamatergic and L2 is cholinergic, though both receive closely matched R1 to R6 input in the lamina.
- [[Gao 2008#^c25|c25]] *observation*. The ort driver intersected with the choline acetyltransferase driver was expressed in cholinergic Ort-expressing cells, which included L2, Tm2, Tm9 and Tm20.
- [[Gao 2008#^c27|c27]] *observation*. Among the Ort-expressing neurons of the medulla, many were cholinergic or glutamatergic, few GABAergic, and none serotonergic or dopaminergic.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.
- [[Groschner 2022#^c31|c31]] *model*. In the compartmental model the somatic reversal potential departed from the dendritic one for acetylcholine currents but not for glutamate or GABA currents.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c10|c10]] *measurement*. About 30% of R5 neurons were labelled by a ChAT reporter: 6.4 of 20.4 R5 neurons per brain.
- [[Ho 2022#^c12|c12]] *observation*. GABA and ChAT signal were both found on R5 axons in the ellipsoid body ring.
- [[Ho 2022#^c13|c13]] *observation*. Spikes in an R5 neuron evoke small depolarizations in a paired EPG neuron, and these were nearly abolished by the nicotinic acetylcholine receptor blocker mecamylamine (50 µM).
- [[Ho 2022#^c14|c14]] *interpretation*. The authors conclude that cholinergic signalling from R5 neurons produces the excitatory response in EPG neurons.
- [[Ho 2022#^c27|c27]] *observation*. Knocking down ChAT in R5 neurons gave a subtle reduction in rebound sleep and no change in baseline sleep.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c17|c17]] *observation*. Constant optogenetic activation of the cholinergic neurons upstream of the motoneurons raises the motoneurons' firing rates and leaves their phase relationships unchanged.
- [[Hurkey 2023#^c18|c18]] *anatomy*. The flight motoneurons receive excitatory cholinergic input to their dendrites, shown by an activity-dependent split-GFP (GRASP) signal and earlier physiology.
- [[Hurkey 2023#^c59|c59]] *interpretation*. The motoneurons are driven into tonic spiking by cholinergic input, which is the reason given for treating them as phase oscillators.

### [[Karuppudurai 2014]]

Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.

- [[Karuppudurai 2014#^c09|c09]] *observation*. Tm5a and Tm5b stain for choline acetyltransferase and not for VGlut.
- [[Karuppudurai 2014#^c10|c10]] *interpretation*. Dm8 and Tm5c are concluded to be glutamatergic, and Tm5a and Tm5b cholinergic, from the presence of the transporter or the synthetic enzyme.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c12|c12]] *model*. The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing.
- [[Lappalainen 2024#^c15|c15]] *model*. R8 photoreceptors are predicted to release both acetylcholine and histamine; their output is made depolarizing or hyperpolarizing according to whether the target cell type is known to express the histamine receptor gene ort, which encodes a histamine-gated chloride channel.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c08|c08]] *interpretation*. The authors state that in the fly acetylcholine is excitatory and GABA is inhibitory, and take glutamate as inhibitory in their motif analysis; they write that glutamate "can be either excitatory or inhibitory".
- [[Lin 2024#^c14|c14]] *model*. About 1,600 Kenyon cells, whose transmitter is known to be acetylcholine, were given acetylcholine in place of the predictor's output, which was often wrong for them.
- [[Lin 2024#^c18|c18]] *anatomy*. The most common reciprocal pairing of transmitters is acetylcholine with GABA and the second is acetylcholine with glutamate; both pair an excitatory with an inhibitory neuron, and both occur more often than chance.
- [[Lin 2024#^c22|c22]] *anatomy*. Most unidirectional connections are predicted cholinergic, while reciprocal connections contain fewer cholinergic and more GABAergic edges.
- [[Lin 2024#^c28|c28]] *anatomy*. Rich-club neurons (total degree above 37, 30 percent of neurons) are less likely to be cholinergic and more likely to be GABAergic than the whole brain; integrators are 49 percent cholinergic and broadcasters 75 percent.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c31|c31]] *model*. The model's cholinergic synaptic reversal potential is set to −10 mV.
- [[Liu 2022#^c47|c47]] *interpretation*. The authors expect their predictions to apply to other cholinergic connections in the fly brain, and that synapses with other transmitters and receptors will meet different driving forces and conductance waveforms.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c18|c18]] *anatomy*. Connections are predicted to be excitatory or inhibitory from the neurotransmitter predicted for the sending cell; most Dm types are predicted glutamatergic or GABAergic, all 14 Pm types GABAergic, and the existing Tm types generally cholinergic except three glutamatergic Tm5 types.
- [[Matsliah 2024#^c19|c19]] *anatomy*. Tm5c is glutamatergic and Tm5a and Tm5b cholinergic, by the molecular and morphological studies the authors correspond with.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c12|c12]] *observation*. Blocking nicotinic ACh receptors (curare, or alpha-bungarotoxin) removed the oscillation in lLNv membrane potential.
- [[McCarthy 2011#^c20|c20]] *observation*. Bath-applied 1 mM acetylcholine depolarised lLNv strongly and drove a burst of action potentials lasting tens of seconds (4 cells, p = 0.004).
- [[McCarthy 2011#^c21|c21]] *measurement*. Nicotine depolarised lLNv to a plateau of -20 to -6 mV (mean -10.97 ± 1.31 mV) lasting 14 to 200 s, n = 8.
- [[McCarthy 2011#^c22|c22]] *observation*. Curare (200 μM) stopped lLNv action potentials almost at once without changing membrane potential, fully reversible in 4 of 6 cells.
- [[McCarthy 2011#^c23|c23]] *observation*. Alpha-bungarotoxin (0.5 μM) stopped action potentials in ten of fourteen lLNv and partly blocked them in the other four, without changing membrane potential, and was not reversible in six of fourteen.
- [[McCarthy 2011#^c24|c24]] *measurement*. Muscarine (10 μM) raised the firing rate of lLNv from 1.925 ± 0.248 Hz to 4.1 ± 0.414 Hz, with no significant change in membrane potential or in the interval between bursts.
- [[McCarthy 2011#^c25|c25]] *measurement*. ACh-evoked current reversed at -8.9 ± 1.4 mV (SEM) and nicotine-evoked current at -14.9 ± 1.4 mV, in TTX, n = 7 cells for ACh; the authors take both as near the reversal of a non-selective monovalent cation channel.
- [[McCarthy 2011#^c26|c26]] *interpretation*. The lLNv carry nicotinic ACh receptors that mediate excitatory input; the authors say the voltage-clamp data confirm this.
- [[McCarthy 2011#^c37|c37]] *observation*. ACh or curare decreased the synchrony of lLNv pairs during treatment in every pair (n = 5 and 6); six of eleven pairs regained synchrony on washout.
- [[McCarthy 2011#^c40|c40]] *interpretation*. Endogenous cholinergic input is concluded to be needed for lLNv synchrony, GABAergic input not to be needed but to modulate firing.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c26|c26]] *model*. The model has no electrical synapses and reads every chemical synapse of the cholinergic local neurons as full-strength excitation.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c31|c31]] *model*. Both APL neurons are predicted cholinergic, so in the model they excite the Kenyon cells, while the connectome's own annotation lists GABA as verified for the APL.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c39|c39]] *measurement*. Neurons predicted to release GABA take part in about 13 per cent fewer connections per presynapse than glutamatergic or cholinergic ones.
- [[Nern 2025#^c42|c42]] *interpretation*. About half of the cell types of the optic lobe are cholinergic, taken as probably excitatory, and half express GABA or glutamate, taken as probably inhibitory.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c02|c02]] *model*. Neurons with acetylcholine or dopamine as transmitter are given positive weights on their downstream neurons.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c01|c01]] *observation*. Local application of the muscarinic antagonist atropine, which blocks mAChR-A, raised the resting (pre-stimulus) calcium signal of ePNs in the whole antennal lobe, in flies left unstimulated.
- [[Rozenfeld 2019#^c02|c02]] *observation*. A 30 minute bath of the mAChR-A agonist muscarine lowered both the baseline activity and the odour responses of ePNs, while a local puff of muscarine had no significant effect on either.
- [[Rozenfeld 2019#^c03|c03]] *observation*. Atropine raised ePN odour responses in the whole antennal lobe, and the change differed between glomeruli and odours: for apple cider vinegar some ePN types (VA2, VA3) rose markedly more than others.
- [[Rozenfeld 2019#^c05|c05]] *anatomy*. The mAChR-A-MiMIC-GAL4 driver labelled neurons throughout the brain, and no expression was seen in ePNs, iPNs or ORNs.
- [[Rozenfeld 2019#^c06|c06]] *anatomy*. An average of 50.83 cells (STD 23.9, n = 6 flies) of the GABA-positive neurons in the lateral cluster of the antennal lobe were labelled by the mAChR-A driver; 20.2 antennal-lobe cells (STD 8.16, n = 5) that stained for choline acetyltransferase, and only 3.4 (STD 1.14, n = 5) that stained for the vesicular glutamate transporter, were also labelled.
- [[Rozenfeld 2019#^c07|c07]] *observation*. With action potentials blocked by tetrodotoxin (1 μM), muscarine raised the baseline calcium signal of two of four local-neuron driver lines tested (GH298-GAL4 and NP3056-GAL4), and of Orco-GAL4, and did not of iPNs (MZ699-GAL4), ePNs (GH146-GAL4) or eLNs (krasavietz-GAL4).
- [[Rozenfeld 2019#^c08|c08]] *observation*. Knock-down of mAChR-A (to about 30% of its level) in GH298-GAL4 local neurons reduced the muscarine-induced calcium rise in those neurons.
- [[Rozenfeld 2019#^c09|c09]] *observation*. Knock-down of mAChR-A in GABAergic local neurons increased ePN odour responses, as atropine did; knock-down in ORNs or in ePNs had no significant effect on their own odour responses.
- [[Rozenfeld 2019#^c10|c10]] *interpretation*. The same receptor, mAChR-A, excites the GABAergic local neurons of the antennal lobe, where in Kenyon cells the authors had found it inhibitory.
- [[Rozenfeld 2019#^c12|c12]] *observation*. Atropine decreased the peak amplitude of both ON and OFF odour responses of iLN cell bodies, though not uniformly across odours.
- [[Rozenfeld 2019#^c13|c13]] *observation*. Knock-down of mAChR-A in iLNs reduced iLN ON responses and had little or no effect on OFF responses, except for one odour (hexyl acetate).
- [[Rozenfeld 2019#^c19|c19]] *observation*. Knock-down of mAChR-A reduced the iLN response to a single antennal-nerve shock at high stimulus intensities and not at a low one.
- [[Rozenfeld 2019#^c21|c21]] *observation*. Muscarine increased the calcium response of iLNs to a single short antennal-nerve stimulation, and did not when mAChR-A was knocked down in iLNs.
- [[Rozenfeld 2019#^c22|c22]] *measurement*. In whole-cell current clamp recordings of iLNs, muscarine raised the baseline firing and the firing in response to injected current; the maximum firing rate was not changed.
- [[Rozenfeld 2019#^c24|c24]] *interpretation*. The authors conclude that muscarinic activation raises iLN excitability, which may counter the depression of the synapse from ORNs, and that the receptor acts in the iLN itself and not through the circuit.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c02|c02]] *measurement*. Of the cells marked by GAL4-Krasavietz with GFP immunostaining, 76.6 ± 6.0% (n = 8) were GABA-positive and 6.9 ± 10.1% (n = 5) were ChAT-positive.
    - qualified by [[Seki 2010#^c04]]
- [[Seki 2010#^c03|c03]] *measurement*. Of the Krasavietz cells marked with GCaMP, 94.5 ± 11.4% (n = 9) were GABA-positive and 0.8 ± 1.6% (n = 9) were ChAT-positive.
- [[Seki 2010#^c04|c04]] *interpretation*. A higher share of the Krasavietz cells showed ChAT immunoreactivity when GFP immunostaining was used than with GCaMP, which the authors put down to the amplification of GFP staining detecting weakly labelled neurons.
    - qualifies [[Seki 2010#^c02]]

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c06|c06]] *anatomy*. The neurons of the feeding initiation circuit are predicted by a machine-learning classifier on the EM images to be cholinergic, except Usnea and Phantom, which are predicted to be GABAergic.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c01|c01]] *anatomy*. Every downstream cell type of the taste-peg gustatory neurons that was examined was predicted to release acetylcholine, glutamate or GABA, except one that was predicted to release serotonin.
- [[Tastekin 2025#^c02|c02]] *interpretation*. Dorsal taste-peg gustatory neurons are putatively cholinergic.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c02|c02]] *observation*. Optogenetic stimulation of krasavietz LNs evoked both excitation and inhibition in PNs.
- [[Yaksi 2010#^c22|c22]] *observation*. Two nicotinic antagonists had no effect on the eLN-to-PN response and a third had weak effects in some experiments.
- [[Yaksi 2010#^c23|c23]] *observation*. α-bungarotoxin slightly inhibited eLN-to-PN coupling.
- [[Yaksi 2010#^c30|c30]] *observation*. In every eLN-PN pair, stimulating the PN depolarised the eLN.
- [[Yaksi 2010#^c32|c32]] *observation*. Cd2+ did not change PN-to-eLN transmission of hyperpolarising steps but significantly reduced transmission of depolarising steps.
- [[Yaksi 2010#^c34|c34]] *interpretation*. PNs excite eLNs through acetylcholine, in addition to coupling to them electrically.
- [[Yaksi 2010#^c35|c35]] *observation*. In many eLN-iLN pairs, depolarising the eLN depolarised the iLN.
- [[Yaksi 2010#^c36|c36]] *observation*. The eLN-to-iLN depolarisation was substantially reduced by Cd2+ and by a nicotinic antagonist.
- [[Yaksi 2010#^c37|c37]] *interpretation*. eLN-to-iLN synapses are largely cholinergic, whereas eLN-to-PN synapses are mainly or purely electrical.
- [[Yaksi 2010#^c47|c47]] *interpretation*. eLNs do not release acetylcholine onto PNs.
- [[Yaksi 2010#^c48|c48]] *observation*. eLN-to-iLN synapses were almost completely blocked by either Cd2+ or mecamylamine.
- [[Yaksi 2010#^c74|c74]] *measurement*. The probability of finding a connection from a randomly chosen PN onto an eLN was 100%.
- [[Yaksi 2010#^c56|c56]] *interpretation*. Figure S1's summary: eLN-to-PN synapses are largely electrical, PN-to-eLN and eLN-to-iLN synapses are largely nicotinic cholinergic with an added electrical component.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c23|c23]] *model*. The model assumes that the feedback uses a transmitter that opens depolarising conductances on the photoreceptor terminals, possibly glutamate and/or acetylcholine.
