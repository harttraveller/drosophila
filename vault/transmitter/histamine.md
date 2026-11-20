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

*2026-11-20, from 5 sources.*

- **Nothing here measures what a histamine synapse does to a cell's voltage.** No claim is a recording. The sign claims rest on the receptor being a chloride channel, or on models.
- **What was measured in the fly.** Tm5c expresses the histamine-gated chloride channel Ort ([[Karuppudurai 2014#^c17]]). A GRASP signal is found at R8 terminals on Tm5c and none at R7 terminals ([[Karuppudurai 2014#^c18]]). Restoring Ort in Tm5c in ort mutants strengthens the preference for green light ([[Karuppudurai 2014#^c19]]). This is behaviour and anatomy, not electrophysiology.
- **What authors conclude from it.** Tm5c is said to receive inhibitory histamine input from R8, and both the direct R8 path and the R7, Dm8, Tm5c path are said to give sign-inverting signals ([[Karuppudurai 2014#^c20]]). Dm8 is said to receive inhibitory histamine input from about 16 R7 cells ([[Karuppudurai 2014#^c21]]). The sign is taken from the receptor being a chloride channel; it was not recorded.
- **Sleep, in whole flies.** Flies with less histamine (hypomorphic hdc) slept about 200 min more by day ([[Oh 2013#^c01]]), moved as much when awake ([[Oh 2013#^c02]]), and still slept more in constant darkness ([[Oh 2013#^c05]]). Flies lacking HisCl1 slept about 150 min more by day ([[Oh 2013#^c07]]); flies lacking Ort slept like controls ([[Oh 2013#^c10]]). Pan-neuronal knockdown of hdc or hisCl1 raised sleep and of ort did not ([[Oh 2013#^c12]]). Knockdown of hisCl1 in PDF clock neurons alone raised sleep ([[Oh 2013#^c13]]), and putting hisCl1 back in clock neurons restored daytime sleep ([[Oh 2013#^c14]]). Histamine staining overlaps in part with PDF neurons ([[Oh 2013#^c15]]).
- **Fed histamine.** 250 mM histamine cut day and night sleep by 150 to 200 min; 100 mM cut daytime sleep by an amount not significant ([[Oh 2013#^c16]], [[Oh 2013#^c18]]). It did so in ort mutants but not in hisCl1 mutants or with pan-neuronal hisCl1 knockdown ([[Oh 2013#^c19]]), and not when PDF neurons were ablated or silenced ([[Oh 2013#^c21]]). It restored wild-type sleep in hdc mutants for the day of feeding only ([[Oh 2013#^c20]]). Sleep here is over 5 min of inactivity in beam-crossing monitors, from mostly 4 to 6 day old females at 25 °C.
- **A chloride channel that may excite.** The HisCl1 receptor is a chloride channel, which would be expected to inhibit; since it is needed in PDF neurons to promote wake, the authors suggest it may excite them ([[Oh 2013#^c22]]). That was not tested, and the note says the references for chloride excitation are on GABA in development. Oh 2013 also says the fly's histamine receptors are chloride channels, and that a metabotropic receptor is being sought ([[Oh 2013#^c23]]).
- **What models assume.** Lappalainen 2024 (a non-spiking optic-lobe model) makes histaminergic output hyperpolarizing ([[Lappalainen 2024#^c12]]). It treats R8 as releasing both acetylcholine and histamine, and makes R8 output depolarizing or hyperpolarizing by whether the target is known to express ort ([[Lappalainen 2024#^c15]]). Minnick 2026 (a whole-brain integrate-and-fire model) gives histamine sign -1, with GABA and glutamate ([[Minnick 2026#^c11]]). These are rules, not measurements.
- **The predictor cannot say histamine.** Histamine is not among the six transmitters the network predicts; 114 photoreceptor neurons that may express histamine are predicted octopamine in FlyWire ([[Eckstein 2024#^c09]]). The claim says 114, not all.
- **Not settled by these:** the sign of histamine at any synapse by recording; whether it differs by target cell (Lappalainen 2024 chooses by ort, which Karuppudurai 2014 supports only for Tm5c); whether HisCl1 excites PDF neurons.

**For the model's assumption that histamine inhibits:** the receptors named are chloride channels ([[Oh 2013#^c23]]), and Karuppudurai 2014 reads the sign as inhibitory in Tm5c and Dm8 ([[Karuppudurai 2014#^c20]], [[Karuppudurai 2014#^c21]]); both are inference. **Against it, or at least not uniform:** Lappalainen 2024 makes R8 output depolarizing where the target lacks ort ([[Lappalainen 2024#^c15]]), and Oh 2013 raises the possibility of excitation in PDF neurons ([[Oh 2013#^c22]]). The strength of the evidence is low: no recording. This bears on Q031 only by analogy; no claim here is about glutamate.

## In the project

- Excitatory under `shiu`, the published rule applied as written: [policy.rs:204](../../crates/drosophila-core/src/data/policy.rs#L204) `histamine: Effect::Excitatory,`
- Inhibitory under `cautious`: [policy.rs:219](../../crates/drosophila-core/src/data/policy.rs#L219) `histamine: Effect::Inhibitory,`
- The code's comment says it is inhibitory in the fly; the source for that is not recorded there or here.
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c02|c02]] *definition*. A neuron is called aminergic only if it co-expresses the vesicular monoamine transporter Vmat and the markers of one monoamine: Tdc2 present and Tbh absent for tyramine, Tdc2 and Tbh for octopamine, Ddc and ple for dopamine, Trh and Ddc for serotonin, Hdc for histamine.
- [[Cachero 2026#^c05|c05]] *observation*. Aminergic transmission in the nerve cord belongs to a small number of primary neurons.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c06|c06]] *observation*. Optic lobe cell types that receive input from the R7 and R8 photoreceptors are identified by expression of the histamine receptor gene *ort*.
- [[Davie 2018#^c07|c07]] *observation*. Two clusters express both *VGlut* and *ort*; they could be linked to Tm5c and Dm8 but not told apart.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c14|c14]] *definition*. Transmitters are assigned from four marker genes: Hdc for histamine, Gad1 for GABA, VAChT for acetylcholine and VGlut for glutamate.
- [[Davis 2020#^c23|c23]] *observation*. Both R8 drivers express cholinergic and histaminergic markers; the cholinergic marker VAChT was found as tagged protein in R8 medulla terminals and not in R7.
- [[Davis 2020#^c24|c24]] *observation*. All seven R8 targets that are in the dataset and identified by electron microscopy (Dm9, Mi1, Mi4, Mi15, R7, L1, Tm20) express one or more nicotinic subunits.
- [[Davis 2020#^c25|c25]] *observation*. Histamine-gated chloride channel genes are selective among R8's targets. L1, Tm20 and Dm9 express ort. HisCl1 transcripts were found in the R7 and R8 driver lines. No evidence of ort or HisCl1 was found in Mi4, Mi1 and Mi15.
- [[Davis 2020#^c26|c26]] *anatomy*. At one reconstructed R8 cell's presynaptic sites, cell types with and without histamine receptor expression are often next to the same presynapse; for a reconstructed R7 cell this is not so, and all of R7's targets express a histamine receptor.
- [[Davis 2020#^c27|c27]] *interpretation*. From the transcripts and the targets' receptors, the authors conclude that R8 cells have a dual histaminergic and cholinergic phenotype; the spatial pattern fits either co-release or separately regulated release from different vesicles at the same sites.
- [[Davis 2020#^c36|c36]] *interpretation*. Dm9 is predicted to lack GluClα, so that glutamatergic input to Dm9 from Dm8 may be excitatory; Dm9 and Lai are both glutamatergic and express the histamine receptor ort.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c09|c09]] *observation*. 114 photoreceptor neurons R1-8, which may express histamine and possibly acetylcholine, are predicted octopamine in FlyWire.

### [[Karuppudurai 2014]]

Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.

- [[Karuppudurai 2014#^c17|c17]] *observation*. Tm5c expresses the histamine-gated chloride channel Ort.
- [[Karuppudurai 2014#^c18|c18]] *observation*. A GRASP signal is found at R8 terminals on Tm5c, and none at R7 terminals.
- [[Karuppudurai 2014#^c19|c19]] *observation*. Restoring Ort in Tm5c in ort mutant flies strengthens their preference for green light.
- [[Karuppudurai 2014#^c20|c20]] *interpretation*. Tm5c is said to receive inhibitory histamine input directly from R8, and both the direct R8 path and the indirect R7, Dm8, Tm5c path are said to give sign-inverting signals to Tm5c.
- [[Karuppudurai 2014#^c21|c21]] *interpretation*. Dm8 receives inhibitory histamine input from about 16 R7 photoreceptors and gives excitatory glutamate input to one Tm5c neuron, or at most a few.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c12|c12]] *model*. The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing.
- [[Lappalainen 2024#^c15|c15]] *model*. R8 photoreceptors are predicted to release both acetylcholine and histamine; their output is made depolarizing or hyperpolarizing according to whether the target cell type is known to express the histamine receptor gene ort, which encodes a histamine-gated chloride channel.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.

### [[Oh 2013]]

Adult D. melanogaster, mostly 4 to 6 day old females (males in a supplementary figure), 25 °C, 12 h light and 12 h dark or constant darkness; one fly to a glass tube with 4% sucrose and 2% agar; sleep from beam crossings in Drosophila Activity Monitors, with sleep defined as over 5 min of inactivity. Mutants, RNAi, Gal4 drivers and fed histamine. No electrophysiology.

- [[Oh 2013#^c01|c01]] *measurement*. Flies with a hypomorphic histidine decarboxylase gene (hdc), which make less histamine, slept about 200 min more in the daytime than wild type; sleep at night rose less.
- [[Oh 2013#^c02|c02]] *observation*. The hdc mutants moved as much as wild type while awake, so the longer sleep was not from general inactivity.
- [[Oh 2013#^c05|c05]] *observation*. The hdc mutants still slept more than wild type in constant darkness, so the longer sleep does not come from the loss of vision.
- [[Oh 2013#^c07|c07]] *measurement*. Flies lacking the histamine-gated chloride channel subunit HisCl1 (two deletion mutants) slept about 150 min more in the daytime than wild type, and more at night to a lesser degree.
- [[Oh 2013#^c10|c10]] *observation*. Flies lacking the other histamine receptor, Ort, slept like their controls by day and by night.
- [[Oh 2013#^c12|c12]] *observation*. Pan-neuronal knockdown of hdc or hisCl1 by RNAi raised sleep, and knockdown of ort did not.
- [[Oh 2013#^c13|c13]] *observation*. Knockdown of hisCl1 in the PDF clock neurons alone raised day and night sleep, while knockdown in ort-expressing neurons did not.
- [[Oh 2013#^c14|c14]] *observation*. Putting hisCl1 back in the clock neurons (tim-Gal4 or pdf-Gal4) of hisCl1 mutants brought daytime sleep back to wild-type level; putting it back in dilp2-Gal4 neurons, or ort in PDF neurons, did not.
- [[Oh 2013#^c15|c15]] *anatomy*. Histamine staining overlaps in part with the PDF neurons.
- [[Oh 2013#^c16|c16]] *measurement*. Feeding wild-type flies 250 mM histamine cut day and night sleep; 100 mM cut daytime sleep by an amount that was not significant.
- [[Oh 2013#^c18|c18]] *measurement*. Fed histamine (250 mM) lowered sleep by 150 to 200 min in both day and night. After the histamine food was removed, wild-type flies slept more the next day, then like unfed flies.
- [[Oh 2013#^c19|c19]] *observation*. Histamine feeding cut sleep in ort mutants but not in hisCl1 mutants, and not in flies with pan-neuronal hisCl1 knockdown.
- [[Oh 2013#^c20|c20]] *observation*. Fed histamine restored a wild-type sleep pattern in hdc mutants for the day of feeding; by the second day after, their sleep was long again.
- [[Oh 2013#^c21|c21]] *observation*. Fed histamine did not cut sleep in flies whose PDF neurons were ablated (hid, rpr) or silenced (shibire ts at 29 °C), while it did in controls and in ort-neuron-ablated flies.
- [[Oh 2013#^c22|c22]] *interpretation*. The HisCl1 receptor is a chloride channel, which would be expected to inhibit a neuron. Yet it is needed in PDF neurons to promote wake, so the authors suggest it may excite them, as chloride channels have been said to do elsewhere.
- [[Oh 2013#^c23|c23]] *interpretation*. The fly's histamine receptors are histamine-gated chloride channels, unlike the G-protein-coupled receptors of mammals; the authors say a metabotropic histamine receptor is being sought in the fly.
