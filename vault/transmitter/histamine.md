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

*Added 2026-11-24, from the 12 sources read for the eye.*

- **There are now recordings in the fly, but of what is lost, not of the synapse.** In the histamine-less mutant hdc JK910 (females, in vivo, intracellular recordings from R1-R6 somata), photoreceptors rest about 6 mV more depolarised in darkness than wild type ([[Dau 2016#^c03]]). Feeding the mutant histamine brings the resting potential back to wild type ([[Dau 2016#^c36]]). The ERG of the mutant has no on- and off-transients, and its slow component is -7.5 ± 1.3 mV against -14.6 ± 0.8 mV in wild type ([[Dau 2016#^c32]]). No light-evoked voltage was found in its lamina monopolar cells ([[Dau 2016#^c35]]). This sets the first point of the section above against a finer grain: the loss of histamine changes voltages, but a histamine synapse's effect on a target's voltage is still not recorded.
- **The same is shown in L2 by a voltage indicator.** In ort-null flies L2 terminals do not respond to light ([[Pang 2024#^c12]]), and restoring ort in L2 alone brings back the photoreceptor-driven first phase and a biphasic response to light and dark flashes ([[Pang 2024#^c13]]). This is ASAP2f fluorescence, not millivolts. Gao 2008 reaches the same through the ERG and optomotor behaviour: Ort in L1 and L2 alone rescued both, at least qualitatively ([[Gao 2008#^c02]]); that paper records from no cell.
- **The sign is still inferred, but from more places.** Clark 2011 finds that a rise in contrast lowers calcium in L1 and L2 terminals, and calls this consistent with a sign-inverting histamine-gated chloride channel ([[Clark 2011#^c17]]); a calcium signal, with the sign read from it by interpretation. Dau 2016 takes histamine feedforward to be sign-inverting and hyperpolarising for the lamina cell it reaches ([[Dau 2016#^c30]]). Its reading of the 6 mV shift is that missing inhibitory input depolarises lamina monopolar and amacrine cells tonically, in darkness and in light ([[Dau 2016#^c29]]). Davis 2020 takes L1 to hyperpolarise to increased luminance through ort ([[Davis 2020#^c58]]) and Dm9 to be hyperpolarised by R7 and R8 ([[Davis 2020#^c56]]); both are interpretation from transcripts. Where no primary source on the page shows it, a review reports that L1 to L3 hyperpolarise to a light increment and depolarise to a decrement ([[Currier 2023#^c42]]).
- **Release at rest.** Dau 2016 reads its data as lamina cells receiving less histamine in light than in darkness ([[Dau 2016#^c28]]), which would mean release in the dark. That is an interpretation. Borst 2025 (a model fitted to calcium step responses) suggests that if photoreceptors release a rather constant amount during light, L1 and L2's transient hyperpolarisation could come from receptor inactivation or a later depolarising current ([[Borst 2025#^c40]]); that is a suggestion, not a result.
- **Where the receptor is.** Gao 2008 finds the ort driver in L1 to L3 ([[Gao 2008#^c03]]), in Tm2, Tm5, Tm9 and Tm20 ([[Gao 2008#^c04]]), less often in C2, T2 and Dm8 ([[Gao 2008#^c05]]), and not in Mi1 ([[Gao 2008#^c06]]); HisCl1 strongly in lamina epithelial glia ([[Gao 2008#^c07]]). Davis 2020 (transcripts) finds ort in L1, Tm20 and Dm9, and no ort or HisCl1 evidence in Mi4, Mi1 and Mi15 ([[Davis 2020#^c25]]); the two agree on Mi1 and Tm20. That backs Lappalainen 2024's choice of target by ort ([[Lappalainen 2024#^c15]]) for those cells.
- **R8 and a second transmitter.** Davis 2020 finds cholinergic and histaminergic markers in R8 and concludes a dual phenotype ([[Davis 2020#^c23]], [[Davis 2020#^c27]]). Nern 2025's network predicted R8 as histamine ([[Nern 2025#^c44]]), where Eckstein 2024's predicted octopamine for 114 photoreceptor neurons ([[Eckstein 2024#^c09]]). Garner 2024 reads R7 input to MeTu3b as inhibitory, from anatomy ([[Garner 2024#^c10]]).
- **Dependence on histamine.** Dau 2016 calls the mutant effectively blind and finds no other transmitter or gap-junction route in the ERG or flight test ([[Dau 2016#^c34]]). Gao 2008 finds flies lacking both Ort and HisCl1 not entirely blind, with very weak fast phototaxis ([[Gao 2008#^c08]]). The assays differ; these are not shown to contradict.
- **What histamine does to a receptive field.** Dark-adapted hdc JK910 photoreceptors had receptive fields narrower by 10.9% (8.44 ± 0.32°, 18 cells); light-adapted ones did not differ ([[Juusola 2017#^c30]]). The reading is excitatory lateral feedback from lamina cells ([[Juusola 2017#^c31]]), lost when no histamine is released. Such photoreceptors resolved two moving dots at least as well as wild type ([[Juusola 2017#^c32]]). This is relevant to Q023 only in that the receptive field depends on a histamine-dependent loop.
- **Sign rules in models.** Hoeller 2026 gives GABA and glutamate minus one, acetylcholine plus one, and any other transmitter plus one ([[Hoeller 2026#^c27]]); histamine is not named, so by the rule as written it gets plus one (our reading). Zheng 2006's model has the first histaminergic synapses invert the sign ([[Zheng 2006#^c24]]).
- **Not settled by these:** a direct recording of a target cell's response to histamine; the size or time course of the effect; whether release occurs at rest. A review reports Ort in most photoreceptor targets and HisCl1 only in lamina glia and R7/R8 ([[Currier 2023#^c24]]); no primary claim here covers all targets.

**For inhibition:** [[Dau 2016#^c29]], [[Dau 2016#^c30]], [[Clark 2011#^c17]], [[Pang 2024#^c12]]. All rest on loss-of-function or calcium or indicator signals with the sign inferred. **Against it:** no new claim shows excitation; the new sources are silent on the cases raised earlier (Lappalainen 2024's R8 targets without ort, Oh 2013's PDF neurons), though Davis 2020 finds R8 targets without ort or HisCl1 ([[Davis 2020#^c25]]). Hoeller 2026's rule, as written, gives histamine plus one ([[Hoeller 2026#^c27]]).

## In the project

- Excitatory under `shiu`, the published rule applied as written: [policy.rs:204](../../crates/drosophila-core/src/data/policy.rs#L204) `histamine: Effect::Excitatory,`
- Inhibitory under `cautious`: [policy.rs:219](../../crates/drosophila-core/src/data/policy.rs#L219) `histamine: Effect::Inhibitory,`
- The code's comment says it is inhibitory in the fly; the source for that is not recorded there or here.
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c40|c40]] *interpretation*. If photoreceptors release a rather constant amount of transmitter during light, the transient hyperpolarization of L1 and L2 could arise from inactivation of the histamine receptor or from a later depolarizing current, from other neurons or from an intrinsic current such as the H-current.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c02|c02]] *definition*. A neuron is called aminergic only if it co-expresses the vesicular monoamine transporter Vmat and the markers of one monoamine: Tdc2 present and Tbh absent for tyramine, Tdc2 and Tbh for octopamine, Ddc and ple for dopamine, Trh and Ddc for serotonin, Hdc for histamine.
- [[Cachero 2026#^c05|c05]] *observation*. Aminergic transmission in the nerve cord belongs to a small number of primary neurons.

### [[Clark 2011]]

Drosophila melanogaster, sex and age not stated. Tethered flies walking on an air-suspended ball (turning), at 34 °C; two-photon imaging of the calcium indicator TN-XXL in L1 and L2 axon terminals in the medulla, with stimuli at 575 nm. Genetic silencing of L1 or L2 with shibire-ts. Plus a numerical model of an array of Hassenstein-Reichardt correlators.

- [[Clark 2011#^c17|c17]] *interpretation*. Increases in contrast lowering calcium in both L1 terminals and the L2 terminal is consistent with a sign-inverting, histamine-gated chloride channel at the photoreceptor synapse onto L1 and L2.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c21|c21]] *observation*. Light-evoked potentials in every photoreceptor type trigger the release of histamine.
- [[Currier 2023#^c22|c22]] *observation*. Histamine is made in photoreceptors by histidine decarboxylase; mutants of its gene have normal light-evoked photoreceptor activity but lack downstream responses.
- [[Currier 2023#^c23|c23]] *observation*. Histamine is an inhibitory transmitter: it opens histamine-gated chloride channels encoded by ort or hisCl1.
- [[Currier 2023#^c24|c24]] *anatomy*. Ort is found in most postsynaptic targets of photoreceptors; HisCl1 only in lamina glia and R7/R8.
- [[Currier 2023#^c25|c25]] *observation*. Table 1 lists R1 to R6 as depolarised by ON stimuli and hyperpolarised by OFF stimuli, with a fast monophasic time course, histamine as transmitter, and a role in both ON and OFF motion.
- [[Currier 2023#^c42|c42]] *observation*. L1 to L3 receive inhibitory histaminergic input from R1 to R6 and respond with graded potentials: they hyperpolarise to a light increment and depolarise to a light decrement.
- [[Currier 2023#^c56|c56]] *interpretation*. Rescuing ort in only L1, L2 or L3 of ort mutants restores motion processing under some conditions, which suggests partial redundancy.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c03|c03]] *observation*. Photoreceptors of the histamine-less mutant hdc JK910 rest about 6 mV more depolarised than wild type in darkness, in vivo.
- [[Dau 2016#^c28|c28]] *interpretation*. Interneuron feedback is an excitatory input to R1-R6 photoreceptors that is stronger in darkness, because the lamina cells receive less histamine and so are more depolarised than in light; hence a photoreceptor's resting potential is more depolarised with feedback than without.
- [[Dau 2016#^c29|c29]] *interpretation*. The 6 mV higher resting potential in the mutant is explained by lack of inhibitory histaminergic input to lamina monopolar cells and amacrine cells, which depolarises these cells tonically, in darkness and in light, and so raises the excitatory load on R1-R6.
- [[Dau 2016#^c30|c30]] *interpretation*. Histamine feedforward from the photoreceptor is sign-inverting and hyperpolarising for the lamina cell it reaches.
- [[Dau 2016#^c32|c32]] *measurement*. In the mutant, the ERG has no on- and off-transients, which the wild type has, and its slow photoreceptor component is smaller (-7.5 ± 1.3 mV against -14.6 ± 0.8 mV in wild type, to a 1 s very bright 640 nm pulse).
- [[Dau 2016#^c34|c34]] *interpretation*. The mutant is effectively blind because neurotransmission from its photoreceptors to the lamina interneurons is missing, though its photoreceptors may sample light normally; no other transmitter or gap-junction route was found in the ERG or the flight test.
- [[Dau 2016#^c35|c35]] *observation*. No light-evoked voltage response was found in intracellular penetrations of the mutant's lamina monopolar cells (LMCs).
- [[Dau 2016#^c36|c36]] *observation*. Feeding histamine to the mutant restores on- and off-transients in the ERG, and lowers the photoreceptors' resting potentials to the wild-type level (the rescued cells differ from the mutant's, p = 0.021, but not from wild type, p = 0.384).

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
- [[Davis 2020#^c51|c51]] *observation*. Among the cell types profiled, histaminergic output is represented only by the photoreceptor neurons.
- [[Davis 2020#^c53|c53]] *interpretation*. Photoreceptors specifically express CG8468, an orphan transporter of the SLC16 family, and CG45782 (lovit), an SLC45 family member recently reported as a putative histamine transporter; the article names CG8468 as a candidate vesicular or plasma membrane transporter of histamine, which is unidentified in any species.
- [[Davis 2020#^c56|c56]] *interpretation*. Dm9 is predicted to receive hyperpolarising input from R7 and R8 through the histamine receptor ort, and excitatory input from L3 and Dm8.
- [[Davis 2020#^c58|c58]] *interpretation*. L1 cells are taken to hyperpolarise to an increase in luminance, because histamine from the photoreceptors opens ort chloride channels.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c09|c09]] *observation*. 114 photoreceptor neurons R1-8, which may express histamine and possibly acetylcholine, are predicted octopamine in FlyWire.

### [[Freifeld 2013]]

Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.

- [[Freifeld 2013#^c32|c32]] *interpretation*. The GABAergic circuits are inferred to take a part in the OFF response of L2 beyond the histamine-gated chloride channel that carries the photoreceptor's output, by mediating responses to decrements and inhibiting those to increments.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c01|c01]] *observation*. Expressing Ort, the histamine-gated chloride channel, in ort mutants with an ort-promoter driver restored the on and off transients of the electroretinogram, which report transmission in the lamina, at least qualitatively.
- [[Gao 2008#^c02|c02]] *observation*. Expressing Ort only in lamina neurons L1 and L2 rescued the electroretinogram, at least qualitatively, and the optomotor defects of ort mutants.
- [[Gao 2008#^c03|c03]] *anatomy*. The ort-promoter driver reported expression in lamina neurons L1 to L3.
- [[Gao 2008#^c04|c04]] *anatomy*. The ort-promoter driver labelled four types of transmedulla neurons, Tm2, Tm5, Tm9 and Tm20, in single-cell clones.
- [[Gao 2008#^c05|c05]] *anatomy*. The ort-promoter driver also labelled, at a lower frequency, the centrifugal neuron C2, T2, and the medulla cells Dm8, other amacrine-like cells and glia-like cells.
- [[Gao 2008#^c06|c06]] *observation*. Mi1 did not express Ort although a part of the ort promoter drove expression in it.
- [[Gao 2008#^c07|c07]] *anatomy*. A HisCl1 promoter driver expressed strongly in the epithelial glia of the lamina and in poorly characterised medulla cells.
- [[Gao 2008#^c08|c08]] *interpretation*. Flies lacking both known histamine-gated channels, Ort and HisCl1, were not entirely blind and still showed very weak fast phototaxis, which the authors take to mean that some transmission from photoreceptors to the first-order cells may remain.

### [[Garner 2024]]

Adult female D. melanogaster brain, FAFB electron-microscopy volume (FlyWire v783), both optic lobes (the left lamina is partly detached); calcium imaging of ER neurons in 7 to 9 day old females, blue 450 nm stimuli, 2-photon, head-fixed; no recording from a photoreceptor or an optic-lobe cell.

- [[Garner 2024#^c10|c10]] *anatomy*. MeTu3b neurons receive direct inhibitory input from ultraviolet-sensitive R7 photoreceptors and indirect input from blue/green-sensitive R8 cells through Mi15.

### [[Hoeller 2026]]

Connectome analysis, no recording. Male CNS connectome (male-cns:v1.0), right optic lobe, with the FlyWire female brain (v783b, left optic lobe) for one repeat. Eight visual-input cell types seeded a network model of information flow; its predictions were compared with published recordings (Table S2, not opened).

- [[Hoeller 2026#^c27|c27]] *model*. The sign rule used in the signed version is GABA and glutamate minus one, acetylcholine plus one, any other or unknown transmitter plus one.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c34|c34]] *interpretation*. In blowflies, cutting off the tonic transmitter release can depolarise the LMC by less than 10 mV; the off transient, which is larger and comes with a conductance increase, therefore cannot be explained by the closing of transmitter-gated channels alone.
- [[Juusola 1995a#^c54|c54]] *interpretation*. In blowflies, the power spectra and variance of the LMC noise indicate that there is tonic transmitter release affecting the LMCs even in darkness.
- [[Juusola 1995a#^c57|c57]] *interpretation*. In blowflies, the light-adaptational shift of the intrinsic noise to higher frequencies suggests that the functional transmitter packets get smaller, not necessarily equal to physical vesicles; the amount of transmitter released tonically seems fairly constant but its effective quantal size is reduced.
- [[Juusola 1995a#^c65|c65]] *model*. In a descriptive model for the blowfly synapse, the kinetics of the tonic release of histamine from the photoreceptor axon terminals change with the mean photoreceptor depolarisation.
- [[Juusola 1995a#^c66|c66]] *model*. In the same model, presynaptic amplification is the sum of the enhanced contrast response (a fast depolarising transient superimposed on the photoreceptor response) and the tonic rate of transmitter release.
- [[Juusola 1995a#^c68|c68]] *interpretation*. In blowflies, the authors conclude that most information processing takes place on the presynaptic side, before the chloride channels are activated.
- [[Juusola 1995a#^c73|c73]] *interpretation*. In blowflies, because histamine binding needs several sites on one channel to be filled and the sites are always partially filled under tonic release, a small change in release opens or closes a large number of chloride channels, which amplifies the presynaptic signal.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c30|c30]] *measurement*. Dark-adapted histamine-free hdc JK910 photoreceptors had narrower receptive fields (8.44 ± 0.32°, 18 cells) than wild type, by 10.9% (p = 0.0397); light-adapted cells did not differ significantly.
- [[Juusola 2017#^c31|c31]] *interpretation*. The authors take the wider dark-adapted receptive field of wild type to come from excitatory lateral feedback from lamina cells, pooling signals from neighbouring cartridges, which is lost when photoreceptors release no histamine.
- [[Juusola 2017#^c32|c32]] *observation*. Histamine-free hdc JK910 photoreceptors cannot pass information to their targets, the lamina monopolar cells and the amacrine cells, and so cannot receive their light-driven feedback; such photoreceptors resolved two moving dots at least as well as wild type.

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

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c33|c33]] *model*. The photoreceptors release histamine in the model with a probability that follows their voltage and is tonic, that is, present all the time; the histamine opens chloride channels of the LMC and so hyperpolarises it.
- [[Mansour 2026#^c34|c34]] *interpretation*. The LMC's transients arise from the parallel, tonic, quantal release of histamine from six photoreceptors into one LMC.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c44|c44]] *model*. A network trained on the transmitters of 59 cell types predicted R8 as histamine; the same network predicted acetylcholine for Mi15, with limited predictions for other transmitters.

### [[Nikolaev 2009]]

Drosophila melanogaster, females 4 days after eclosion, Oregon-R, Canton-S, ort6 and L2-shi(TS1) lines with controls; in vivo intracellular recordings from photoreceptors (R1 to R6) and large monopolar cells (LMCs, L1 to L3 not told apart) with the fly held in a brass holder, head at 19, 25 or 30 °C; naturalistic light series from a LED, 5 degrees across, at three mean levels.

- [[Nikolaev 2009#^c08|c08]] *observation*. The ort6 mutant has LMC voltage responses that are always smaller than wild type for similar stimulation.
- [[Nikolaev 2009#^c19|c19]] *interpretation*. A slow desensitisation of the postsynaptic histamine receptor is proposed to explain the ort6 result: reduced histamine sensitivity leaves the receptor less able to remove desensitisation.
- [[Nikolaev 2009#^c20|c20]] *interpretation*. Two mechanisms are put forward for the rise of the LMC's input conductance over repeated stimulation: more open histamine receptors on the LMC, or more histamine released from the photoreceptor.
- [[Nikolaev 2009#^c21|c21]] *interpretation*. The results for ort6 and L2-shi are taken to mean that photoreceptor histamine release rises and falls with the voltage at the terminal, and that the adaptation of the LMC is coupled to the rate of release.
- [[Nikolaev 2009#^c26|c26]] *interpretation*. The photoreceptor's drop in mean voltage when L2 feedback is reduced is read as showing that L2 feedback onto photoreceptors is excitatory; the LMC's rise is read as less histamine reaching it, since histamine hyperpolarises LMCs.
- [[Nikolaev 2009#^c27|c27]] *interpretation*. With L2 feedback reduced, the mean voltage at the photoreceptor terminal is expected to fall, histamine release to slow, and the high-frequency content of the LMC output to fall, as in dark adaptation.
- [[Nikolaev 2009#^c44|c44]] *interpretation*. Amacrine cells share the LMC's histamine receptors and are expected to hyperpolarise to light increments and to take part in sensitivity control of the photoreceptor-to-LMC synapse.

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

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c12|c12]] *observation*. In flies null for the histamine-gated chloride channel ort, L2 does not respond to light.
- [[Pang 2024#^c13|c13]] *observation*. Restoring ort in L2 alone in an ort-null fly brings back the photoreceptor-driven first phase and a biphasic response to both light and dark flashes.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c37|c37]] *observation*. The photoreceptor axon to LMC synapses are sign inverting: a depolarization of the photoreceptor terminal hyperpolarizes the LMC.
- [[Weckstrom 2010#^c41|c41]] *interpretation*. The hyperpolarization of the extracellular space in the dark depolarizes the presynaptic membrane to -30 mV, into the operating range of the L-type Ca²⁺ channels thought to sustain transmitter release, and so promotes tonic synaptic activity.
- [[Weckstrom 2010#^c46|c46]] *interpretation*. The faster mechanisms that form the first few milliseconds of the transients are not identified; candidates are presynaptic and postsynaptic voltage-gated channels, feedback from the amacrine cells, and rapid desensitization of the postsynaptic histamine-gated chloride channels.
- [[Weckstrom 2010#^c48|c48]] *interpretation*. The article takes the similarity to indicate that the synaptic chloride conductance of the LMCs, or fast mechanisms tightly coupled to it, makes a significant contribution to the FP.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c24|c24]] *model*. The model's sign rule: light depolarises the photoreceptor, the LMCs hyperpolarise because the first (histaminergic) synapses invert the sign, their release falls, and so the excitatory feedback to the photoreceptor terminal falls.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c03|c03]] *observation*. LMCs answer the photoreceptors' depolarisation with graded, phasic hyperpolarisations, which the article puts down to histamine-gated chloride channels.
- [[Zheng 2009#^c41|c41]] *interpretation*. The increase in LMC output is thought to come from a gradual increase in the conductance of the histamine-gated chloride channels of the LMC.
- [[Zheng 2009#^c42|c42]] *interpretation*. Two ways to raise that conductance are named: more open histamine receptors, or a higher probability of histamine release; both are thought to be adjusted by the balance of light-driven and feedback-driven conductances as the photoreceptor voltage moves.
