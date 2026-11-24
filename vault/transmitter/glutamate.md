---
kind: transmitter
---
A fast transmitter whose effect in the fly depends on the receptor of the cell that receives it (from memory; see below). The model gives it one sign.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 29,443 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 2,375.
- The types with most such neurons: `L1` (1,776), `Mi9` (1,775), `TmY5a` (1,364), `Dm3a` (1,204), `Dm3b` (1,137), `Mi2` (986), `Mi13` (910), `Dm3c` (787), `Tm5c` (750), `Dm8a` (572).

## What the sources say

*2026-11-20, from 21 sources.*

**Where they agree: in direct tests in the fly, glutamate hyperpolarised or silenced the cells tested.** The cells are few, and each result is for one cell type.

| Source | Cell type | Preparation | Result | Claim |
|---|---|---|---|---|
| Groschner 2022 | T4, medulla dendrites | in vivo whole-cell, fly | 100 ms glutamate puff hyperpolarised by 3.72 ± 0.61 mV (mean ± s.e.m.) | [[Groschner 2022#^c01]] |
| McCarthy 2011 | lLNv clock neurons | brain explant, whole-cell | 1 mM glutamate stopped spikes; reversal potential -44.1 ± 0.6 mV (n = 8), near the chloride equilibrium | [[McCarthy 2011#^c31]], [[McCarthy 2011#^c33]] |

- **T4 (fly, in vivo).** Glutamate released in the dark is taken to keep GluClα channels open and hold the membrane near the chloride potential. This is the authors' interpretation ([[Groschner 2022#^c07]]). Their model used a glutamate reversal potential of -71 mV against -21 mV for acetylcholine ([[Groschner 2022#^c19]]).
- **lLNv (explant).** The membrane potential rose from -57.0 ± 2.43 mV to -40.8 ± 1.97 mV while firing stopped ([[McCarthy 2011#^c32]]). The current was inward at -45 mV or below and outward at -40 mV or above ([[McCarthy 2011#^c33]]). Glutamate-gated chloride channels are concluded to be present ([[McCarthy 2011#^c35]]). Glutamate also abolished synchrony between lLNv pairs ([[McCarthy 2011#^c38]]). No specific blocker exists, so the role of endogenous glutamate was not tested ([[McCarthy 2011#^c36]]).
- **Optic lobe, L1 output (fly, imaging).** The glutamate signal on Mi1 and Tm3 dendrites in M1 and M5 has the polarity of the L1 calcium signal and the opposite polarity to the calcium signal in Mi1 and Tm3 ([[Molina-Obando 2019#^c01]], [[Molina-Obando 2019#^c02]]). L1 is a glutamate cell with no sign of GABA ([[Molina-Obando 2019#^c23]], [[Molina-Obando 2019#^c24]]). The authors conclude that GluClα inhibition and Rdl (GABA) inhibition together mediate ON responses, and that GluClα is likely the receptor on all cells postsynaptic to L1 ([[Molina-Obando 2019#^c32]]). In the proximal medulla the glutamate signals are weak and rise to both ON and OFF ([[Molina-Obando 2019#^c03]]), which the authors take to fit a graded signal from L1 ([[Molina-Obando 2019#^c04]]).
- **Dm8 to Tm5c (anatomy, RT-PCR, behaviour; no electrophysiology).** Dm8 and Tm5c carry the vesicular glutamate transporter transcript (about 5,800 and 6,100 copies per cell) ([[Karuppudurai 2014#^c07]], [[Karuppudurai 2014#^c08]]). Tm5c expresses kainate-type receptors but not GluClα or metabotropic receptors, and on that ground is said to receive fast excitatory glutamate input from Dm8 ([[Karuppudurai 2014#^c13]], [[Karuppudurai 2014#^c21]]). This is an inference from receptor expression, not a recording.

**What the sources infer, not measure, about sign.**
- Braun 2024 states that whether glutamate excites or inhibits is unclear, because it depends on the receptor subtype, unknown for most connections ([[Braun 2024#^c12]]). Lin 2024 writes that it "can be either excitatory or inhibitory" ([[Lin 2024#^c08]]). Shiu 2024 says the same and says the sign of a given connection cannot at present be predicted at brainwide scale ([[Shiu 2024#^c32]], [[Shiu 2024#^c33]]). Tastekin 2025 offers this to explain a behavioural result ([[Tastekin 2025#^c06]]).
- Eckstein 2024 reports by its own calculation from single-cell RNA sequencing that about 80% of central brain neurons express RNA for GluClα and for at least one excitatory ionotropic glutamate receptor ([[Eckstein 2024#^c22]]). It suggests the sign may depend on the position and ratio of receptors at the receiving site ([[Eckstein 2024#^c23]]). This is RNA, not channels at the synapse.
- Eckstein 2024 also suspects that in one circuit glutamate excites the descending neuron DNa03 and inhibits the mushroom body output neuron MBON26 ([[Eckstein 2024#^c26]]). It suggests glutamate for long-range feedforward inhibition and GABA for local divisive inhibition ([[Eckstein 2024#^c24]]), and that deeper olfactory layers are likely inhibited by glutamate ([[Eckstein 2024#^c25]]). All three are interpretations.
- Shiu 2022 took Scapula to inhibit Roundup and Rounddown because it is predicted glutamatergic and glutamate is often inhibitory ([[Shiu 2022#^c08]]). Liu 2015 took glutamatergic local neurons to be inhibitory and did not test the sign of their output ([[Liu 2015#^c18]]).

**By region and receiving cell type.**
- The antennal lobe and its local neurons: Eckstein 2024 predicts 133 glutamatergic neurons in hemilineage ALv2 ([[Eckstein 2024#^c19]]); Minnick 2026 counts 161 glutamatergic antennal-lobe local neurons ([[Minnick 2026#^c30]]). Six recorded glutamatergic local neurons were excited by cooling and inhibited by warming ([[Liu 2015#^c17]]); that is their own activity, not the effect of their output.
- Within a neuropil, internal connections are more often inhibitory (GABA or glutamate) than external ones, and the transmitter composition differs by region ([[Lin 2024#^c27]]). Of 1,863 intrinsic, highly reciprocal neurons, 54% are GABAergic and 10% glutamatergic ([[Lin 2024#^c25]]). Feedforward connections between superclasses are mostly excitatory in composition, feedback ones more inhibitory ([[Berg 2026#^c36]]). These count predicted transmitters; they do not measure sign.
- Fan-shaped body: row-wise tangential input is about 84% glutamatergic, and almost all column-wise, intrinsic and output types are predicted cholinergic ([[Eckstein 2024#^c27]]).
- Muscle: glutamate is concluded to be the main transmitter at all adult neuromuscular junctions, from Neto expression in fixed tissue ([[Sustar 2026#^c09]]). The claim gives no sign.
- Walk: glutamatergic neurons also increase in activity, in all regions, in whole-brain calcium imaging, and their map is very like those of cholinergic and GABAergic neurons (cosine similarity 0.98 to 0.99) ([[Aimon 2023#^c12]], [[Aimon 2023#^c13]]). This is neuropil calcium, not the output sign.

**What the transmitter prediction is worth.** Known glutamatergic, cholinergic, GABAergic, dopaminergic and octopaminergic types were predicted correctly in 85% to 100% of cases ([[Eckstein 2024#^c03]]). But of 5,700 optic-lobe neurons from known glutamatergic types, only 61% were predicted glutamate and 30% GABA ([[Eckstein 2024#^c05]]). Glutamate and GABA are the classifier's most common confusion ([[Eckstein 2024#^c06]]). About 24% of FlyWire neurons are predicted glutamatergic ([[Shiu 2024#^c30]]).

**What models assume.** Shiu 2024 assumes glutamate inhibitory by default, with each neuron wholly excitatory or wholly inhibitory ([[Shiu 2024#^c27]], [[Shiu 2024#^c28]], [[Shiu 2024#^c32]]). The same assumption appears in An 2026 ([[An 2026#^c09]]), Pospisil 2024 ([[Pospisil 2024#^c03]]), Ozdil 2026 ([[Ozdil 2026#^c09]]), Minnick 2026 ([[Minnick 2026#^c11]], [[Minnick 2026#^c12]]), Braun 2024 ([[Braun 2024#^c13]]) and Lappalainen 2024 ([[Lappalainen 2024#^c12]]). Dallmann 2026 gives glutamatergic neurons negative weights as frequently inhibitory ([[Dallmann 2026#^c13]]). Kakaria 2017 takes the Pintr neurons as inhibitory because they are glutamatergic and resemble other inhibitory local neurons ([[Kakaria 2017#^c15]]). Minnick 2026 cites the earlier brain model and an antennal-lobe measurement as grounds ([[Minnick 2026#^c12]]). None of these tests the sign.

**Against the model's assumption of one inhibitory sign.**
- Six sources state that glutamate can excite or inhibit ([[Braun 2024#^c12]], [[Eckstein 2024#^c23]], [[Lin 2024#^c08]], [[Shiu 2024#^c32]], [[Shiu 2024#^c33]], [[Tastekin 2025#^c06]]); none of them measures a case of excitation.
- Receptor expression: Tm5c shows kainate-type receptors and no GluClα ([[Karuppudurai 2014#^c13]]); about 80% of central brain neurons carry RNA for both GluClα and an excitatory ionotropic receptor ([[Eckstein 2024#^c22]]). Expression says what a cell could do, not what it does.
- Eckstein 2024 suspects excitation in one circuit ([[Eckstein 2024#^c26]]).
- Sign matters to results: with glutamate made excitatory, the bitter and Ir94e taste neurons are no longer inhibitory in the model, and the false positive rate of the activation screen rises from 1% to 16% ([[Shiu 2024#^c34]], [[Shiu 2024#^c35]]). In Dallmann 2026 the descending neurons predicted to receive most net excitation did not change when glutamatergic intermediate neurons were taken as excitatory ([[Dallmann 2026#^c14]]).
- Classifier confusion with GABA ([[Eckstein 2024#^c05]], [[Eckstein 2024#^c06]]) means a neuron's glutamate label may itself be wrong.

**For it.** The two direct measurements in the fly or explant are inhibitory ([[Groschner 2022#^c01]], [[McCarthy 2011#^c31]]), with a chloride-like reversal ([[McCarthy 2011#^c33]]). L1 output is concluded to inhibit through GluClα ([[Molina-Obando 2019#^c32]]). Making glutamate excitatory degraded the model's activation screen ([[Shiu 2024#^c35]]). Lin 2024 finds acetylcholine-glutamate reciprocal pairs, the second most common, and calls them excitatory-inhibitory ([[Lin 2024#^c18]]).

**Not settled by these.**
- Where glutamate excites. No claim here measures an excitatory glutamate effect in the fly. Excitation rests on receptor expression and inference.
- Only two cell types (T4, lLNv) were directly tested, and one of them in an explant. Nothing tests the brain regions or central-brain targets that the classifier lists.
- Nothing here says how many glutamatergic connections excite.
- The user, 2026-11-17: glutamate appears to be excitatory in some brain regions and inhibitory in others. Not checked at a source then. The claims above support "inhibitory in some regions" by direct test only for T4 and lLNv, and support "excitatory in some" only by inference (Karuppudurai 2014, Eckstein 2024, Tastekin 2025). By region, the sources give transmitter composition (Lin 2024, Berg 2026, Eckstein 2024), not sign. By receiving cell type, Tm5c is the one proposed excitatory target and T4, lLNv and the L1 targets the inhibitory ones.
- Where it excites, where it inhibits, and what one sign costs the model: [[Q031 where glutamate excites|Q031]].

## In the project

- **Inhibitory for every target**, in both built-in policies: [policy.rs:203](../../crates/drosophila-core/src/data/policy.rs#L203) `glutamate: Effect::Inhibitory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- [[limitations#^B5|limitation B5]]; [[limitations#^A3|limitation A3]].
- **What the one sign carries in the model, measured 2026-11-20** ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings#36. The model's taste result needs glutamate to inhibit in the central brain, and does not care what it does elsewhere|finding 36]]): made excitatory in the central brain alone, the network runs away and bitter no longer stops the answer to sugar; made excitatory in the optic lobes, the nerve cord, the ascending and descending neurons or the motor neurons, that result stands. The experiment is `crates/drosophila-core/experiments/what-one-sign-of-glutamate-costs.json`.
- A sign for a group of glutamate neurons can already be stated without new code: a sign rule on `transmitter` and any other column of the neuron table, in a variant ([[bench]]), or an entry of `by_type` in a sign policy.
- The cell types with most glutamate neurons are columnar cells of the visual system (above). A reference project traced the failure of vision from the photoreceptors to this: [[L1]] is predicted glutamatergic, so under the sign rule it can only inhibit, and a silent cell cannot be inhibited further ([[reference review]]). By what was read on 2026-11-20 the sign is the fly's ([[Molina-Obando 2019#^c32]]) and the second half is the cause: [[L1]]'s targets are excited by a fall in its release, which needs a resting level to fall from.
- One predicted glutamate cell agrees with a published inhibitory identity, DNb01: [[findings#18. What the literature check changed|finding 18]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c12|c12]] *observation*. Glutamatergic (Vglut-Gal4) neurons also increase in activity during walk, in all regions.
- [[Aimon 2023#^c13|c13]] *measurement*. The maps of walk-related activity of cholinergic, glutamatergic and GABAergic neurons are very alike (cosine similarity 0.98 to 0.99).

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c09|c09]] *model*. A connection's weight is the number of synapses from one neuron to the other, multiplied by -1 if the sending neuron is predicted GABAergic or glutamatergic.
- [[An 2026#^c29|c29]] *model*. Of the model's connections 40% are inhibitory by the sign rule, and the median share of inhibition in a neuron's input is 0.44 to 0.46.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c36|c36]] *observation*. Feedforward connections between superclasses have predominantly excitatory transmitter compositions, while feedback connections (for example central brain to optic lobes) are more inhibitory.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c12|c12]] *interpretation*. Whether glutamate excites or inhibits is unclear, because it depends on the receptor subtype, which is unknown for most connections.
- [[Braun 2024#^c13|c13]] *model*. In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c01|c01]] *definition*. A neuron's fast transmitter is called by whichever of three genes is expressed highest in it: the vesicular acetylcholine transporter VAChT (cholinergic), Gad1 (GABAergic) or VGlut (glutamatergic).
- [[Cachero 2026#^c03|c03]] *observation*. Within a trajectory of the atlas (a hemilineage), cells expressed mainly one fast transmitter.
- [[Cachero 2026#^c04|c04]] *observation*. Across all neurons of the nerve cord, acetylcholine is the commonest fast transmitter, then GABA, then glutamate; this agrees with the transmitters predicted for the connectome.
- [[Cachero 2026#^c06|c06]] *observation*. Two hemilineages of the suboesophageal region, 27X and 03A of the labium, are glutamatergic, which their homologues in the nerve cord are not.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c05|c05]] *anatomy*. Some local neurons are dopaminergic and a large number, mostly ventral, are glutamatergic, by staining for tyrosine hydroxylase and for the vesicular glutamate transporter.
- [[Chou 2010#^c07|c07]] *observation*. No overlap with vGLUT staining was seen for Lines 3, 4 and 6, and some Line1 neurons in the ventral cluster are vGLUT-positive but are not local neurons; no serotonin-positive local neurons were found. All three are "data not shown".

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c13|c13]] *model*. In that analysis GABAergic and glutamatergic neurons were given negative weights, on the ground that they are frequently inhibitory in Drosophila, and neurons whose transmitter prediction was unreliable were given weight zero.
- [[Dallmann 2026#^c14|c14]] *observation*. The descending neurons predicted to receive the most net excitation were the same whether glutamatergic intermediate neurons were taken as inhibitory or as excitatory.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c01|c01]] *measurement*. Of the 56,902 cells kept, 24,802 (43.6%) are called cholinergic by *VAChT*, 13,296 (23.4%) glutamatergic by *VGlut* and 6,177 (10.8%) GABAergic by *Gad1*.
- [[Davie 2018#^c02|c02]] *definition*. A cluster is given a transmitter by comparing the markers found for it with published marker genes of known cell types; the figure legend names *VAChT* for cholinergic, *VGlut* for glutamatergic and *Gad1* for GABAergic cells.
- [[Davie 2018#^c07|c07]] *observation*. Two clusters express both *VGlut* and *ort*; they could be linked to Tm5c and Dm8 but not told apart.
- [[Davie 2018#^c09|c09]] *observation*. Lamina monopolar cell L1 is identified by *VGlut* and L4/L5 by *bsh*.
- [[Davie 2018#^c10|c10]] *observation*. Large unannotated clusters at the centre of the plot express cholinergic, GABAergic and glutamatergic markers and have no marked gene signature.
- [[Davie 2018#^c12|c12]] *model*. When cells are clustered by regulatory networks (SCENIC), they group along one axis by transmitter type, with *acj6* and *ap* predicted for cholinergic, *fkh* and *svp* for glutamatergic, and *croc* and *Lim3* for GABAergic neurons.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c13|c13]] *interpretation*. The Gad1 call in Mi9 (mean 276 TPM) is far lower than in Mi4 (2165 TPM) and in the predicted GABAergic cells (mean 1870 TPM); the authors judge the Mi9 Gad1 signal to come from contaminating Mi4 and other GABAergic cells, and say that FISH and antibody experiments did not detect Gad1 in Mi9.
- [[Davis 2020#^c14|c14]] *definition*. Transmitters are assigned from four marker genes: Hdc for histamine, Gad1 for GABA, VAChT for acetylcholine and VGlut for glutamate.
- [[Davis 2020#^c20|c20]] *observation*. Neuron type T1 expressed none of the markers VGlut, VAChT, Vmat and Gad1. It does not express bruchpilot, and electron microscopy has found few T1 presynaptic sites.
- [[Davis 2020#^c21|c21]] *interpretation*. Where the article's transmitter assignments differ from earlier ones made with reporter transgenes, the authors attribute the difference to unfaithful transgene expression and judge their own assignments more reliable.
- [[Davis 2020#^c22|c22]] *observation*. Lim3 is expressed in the GABAergic Dm10 and not in the other Dm cell types profiled; the legend says Lim3 was not expressed in cholinergic Dm12, and also that all other Dms in the group are glutamatergic.
- [[Davis 2020#^c31|c31]] *observation*. The glutamate-gated chloride channel GluClα, thought to be the main mediator of inhibitory glutamatergic transmission in flies, is expressed in most but not all of the cell types profiled.
- [[Davis 2020#^c35|c35]] *observation*. The kainate-type subunit CG3822 was strongly enriched in the lamina interneurons Lai, the only known source of vesicular glutamate release in the lamina.
- [[Davis 2020#^c36|c36]] *interpretation*. Dm9 is predicted to lack GluClα, so that glutamatergic input to Dm9 from Dm8 may be excitatory; Dm9 and Lai are both glutamatergic and express the histamine receptor ort.
- [[Davis 2020#^c37|c37]] *interpretation*. The same glutamate released by Lai is predicted to have very different effects on different targets, because of the receptors they carry; glutamate may be inhibitory or excitatory depending on them.
- [[Davis 2020#^c38|c38]] *observation*. The inputs to T5 (Tm1, Tm2, Tm4, Tm9) are all cholinergic, whereas the inputs to T4 are a mixture of GABAergic (C3, Mi4), cholinergic (Mi1, Tm3) and glutamatergic (Mi9) cell types, which the authors take to suggest different input signs.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c03|c03]] *measurement*. Known cholinergic, glutamatergic, GABAergic, dopaminergic and octopaminergic cell types were predicted correctly in 85% to 100% of cases, in both FlyWire and HemiBrain.
- [[Eckstein 2024#^c05|c05]] *observation*. Of 5,700 optic-lobe neurons from known glutamatergic types (L1, Dm1, Dm3, Dm4, Dm11, Dm12), only 61% were predicted glutamate and 30% GABA, though all were put in a putative inhibitory class; only 3% of Dm9 neurons were predicted glutamate.
- [[Eckstein 2024#^c06|c06]] *observation*. Glutamate and GABA are the classifier's most common confusion, and the HemiBrain network is more likely than the FAFB one to call glutamate GABA.
- [[Eckstein 2024#^c19|c19]] *observation*. The hemilineage ALv2 of antennal lobe local neurons was predicted to contain 133 glutamatergic neurons and 28 potentially cholinergic ones, and one GABAergic neuron on each side.
- [[Eckstein 2024#^c21|c21]] *observation*. Most neurons in the central brain were predicted cholinergic, with smaller fractions glutamatergic and GABAergic; putative excitatory neurons predominate.
- [[Eckstein 2024#^c22|c22]] *measurement*. About 80% of central brain neurons express RNA for GluClAlpha and for at least one excitatory ionotropic glutamate receptor, by the authors' calculation from single-cell RNA sequencing.
- [[Eckstein 2024#^c23|c23]] *interpretation*. In the fly glutamate can excite or inhibit, whereas acetylcholine excites and GABA inhibits; the sign of a glutamatergic connection may depend on the position and ratio of receptors at the receiving site.
- [[Eckstein 2024#^c24|c24]] *interpretation*. Glutamate may be used for specific long-range feedforward inhibition and GABA for local divisive inhibition.
- [[Eckstein 2024#^c25|c25]] *interpretation*. In the early olfactory system a greater share of neurons is GABAergic, with glutamatergic neurons rising later, so neurons in deeper layers are likely to be inhibited by glutamate.
- [[Eckstein 2024#^c26|c26]] *interpretation*. In a circuit from the mushroom body output neuron MBON26 to the descending neuron DNa03 through the predicted glutamatergic LAL051, the authors suspect that glutamate excites DNa03 and inhibits MBON26, so that glutamate both excites and inhibits in one circuit.
- [[Eckstein 2024#^c27|c27]] *observation*. In the fan-shaped body, row-wise tangential input is about 84% glutamatergic, and almost all column-wise input, intrinsic and output types are predicted cholinergic (about 87%, 88% and 96%); the authors report no inhibitory local neurons in the structure.
- [[Eckstein 2024#^c33|c33]] *definition*. Excitation-inhibition balance is defined as the proportion of excitatory (acetylcholine) input minus the proportion of inhibitory (GABA, glutamate) input.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c10|c10]] *interpretation*. T4 is concluded to receive an inhibitory glutamatergic input from Mi9, through GluClα.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c01|c01]] *measurement*. Puffing glutamate on T4 dendrites hyperpolarised the cell by 3.72 ± 0.61 mV (mean ± s.e.m.), in a 100 ms pulse, in a living fly.
- [[Groschner 2022#^c07|c07]] *interpretation*. Glutamate is released persistently in the dark onto T4, which keeps GluClα channels open and holds the cell's membrane potential near the chloride equilibrium potential, so that excitation is curtailed unless the glutamatergic Mi9 neurons are switched off first.
    - supports [[Groschner 2022#^c04]]
    - supported by [[Groschner 2022#^c27]]
- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c11|c11]] *observation*. No R5 neuron carried a reporter for the vesicular glutamate transporter, and no vGluT signal was seen in the ellipsoid body ring.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c15|c15]] *model*. The Pintr neurons are taken as inhibitory because they are glutamatergic and their connectivity resembles that of other inhibitory local neurons.

### [[Karuppudurai 2014]]

Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.

- [[Karuppudurai 2014#^c07|c07]] *observation*. Of all the diagnostic genes for known transmitters, only the vesicular glutamate transporter transcript was detected in isolated Dm8 and Tm5c cells.
- [[Karuppudurai 2014#^c08|c08]] *measurement*. Dm8 and Tm5c cells carry about 5,800 and 6,100 copies of VGlut transcript per cell, close to the level of a ribosomal protein gene.
- [[Karuppudurai 2014#^c10|c10]] *interpretation*. Dm8 and Tm5c are concluded to be glutamatergic, and Tm5a and Tm5b cholinergic, from the presence of the transporter or the synthetic enzyme.
- [[Karuppudurai 2014#^c11|c11]] *observation*. Knocking down VGlut in Dm8 reduces the UV preference of flies, and knocking it down in Tm5c reduces it but does not abolish it.
- [[Karuppudurai 2014#^c13|c13]] *interpretation*. Tm5c was found to express kainate-type receptors but not the glutamate-gated chloride channel GluClα or metabotropic receptors, and on that ground Tm5c is said to receive fast excitatory glutamate input from Dm8.
- [[Karuppudurai 2014#^c21|c21]] *interpretation*. Dm8 receives inhibitory histamine input from about 16 R7 photoreceptors and gives excitatory glutamate input to one Tm5c neuron, or at most a few.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c12|c12]] *model*. The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c35|c35]] *model*. Silencing the inhibitory cell types MBON06, LPi15 or ILN2F_b alone (two to four cells each) drives the loss to unbounded values; silencing the excitatory partner alone leaves it at baseline, and silencing both returns it to baseline.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c08|c08]] *interpretation*. The authors state that in the fly acetylcholine is excitatory and GABA is inhibitory, and take glutamate as inhibitory in their motif analysis; they write that glutamate "can be either excitatory or inhibitory".
- [[Lin 2024#^c18|c18]] *anatomy*. The most common reciprocal pairing of transmitters is acetylcholine with GABA and the second is acetylcholine with glutamate; both pair an excitatory with an inhibitory neuron, and both occur more often than chance.
- [[Lin 2024#^c25|c25]] *anatomy*. 1,863 neurons are intrinsic, highly reciprocal and make most of their connections inside one neuropil; 54 percent of them are GABAergic and another 10 percent glutamatergic. The authors name the mushroom body APL neurons, the lobula CT1 neurons and the antennal lobe local neurons as known examples that give feedback inhibition.
- [[Lin 2024#^c27|c27]] *anatomy*. Internal connections within a neuropil are more likely than external ones to be inhibitory (GABAergic or glutamatergic); neurotransmitter composition differs between regions.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c16|c16]] *observation*. Tonically active cool local neurons were found among both GABAergic and glutamatergic neurons.
- [[Liu 2015#^c17|c17]] *observation*. All six glutamatergic local neurons recorded were excited by cooling and inhibited by warming, like the cool local neurons.
- [[Liu 2015#^c18|c18]] *interpretation*. The glutamatergic local neurons were taken to be inhibitory, with GABA and glutamate named as the two main inhibitory transmitters of the brain; the authors did not test the sign of the glutamatergic neurons' output in this paper.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c31|c31]] *observation*. Bath-applied 1 mM glutamate blocked lLNv action potentials at once and held the membrane potential at around -40 mV; reversible (n = 5).
- [[McCarthy 2011#^c32|c32]] *measurement*. Glutamate raised the lLNv membrane potential from -57.0 ± 2.43 mV to -40.8 ± 1.97 mV (p = 0.0008) while it stopped firing.
- [[McCarthy 2011#^c33|c33]] *measurement*. In TTX, glutamate evoked an inward current at -45 mV or below and an outward one at -40 mV or above, with a reversal potential of -44.1 ± 0.6 mV (n = 8), close to the chloride equilibrium potential.
- [[McCarthy 2011#^c35|c35]] *interpretation*. Glutamate-gated chloride channels are concluded to be present in lLNv and to contribute to their synaptic inhibition.
- [[McCarthy 2011#^c36|c36]] *observation*. No specific blocker of glutamate-gated chloride channels is available, so whether endogenous glutamate input matters for lLNv synchrony was not tested.
- [[McCarthy 2011#^c38|c38]] *observation*. Glutamate abolished the synchronous membrane activity of lLNv pairs (n = 5); in 4 of 5 pairs synchronised bursting returned on washout.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c12|c12]] *model*. Glutamate is signed as inhibitory, on the grounds of the earlier brain model and a measurement in the fly's antennal lobe.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c01|c01]] *observation*. In the medulla layers M1 and M5, the dendrites of Mi1 and Tm3 see glutamate rise when the light goes off and fall when it comes on.
- [[Molina-Obando 2019#^c02|c02]] *observation*. The glutamate signal on Mi1 and Tm3 dendrites in M1 and M5 has the same polarity as the calcium signal in the L1 axon terminals and the opposite polarity to the calcium signal in Mi1 and Tm3 in the same layers.
- [[Molina-Obando 2019#^c03|c03]] *observation*. In the proximal medulla (layer M9/10) the glutamate signals on Mi1 and Tm3 are weak and rise to both light ON and OFF.
- [[Molina-Obando 2019#^c04|c04]] *interpretation*. The glutamate input to Mi1 and Tm3 carries both ON and OFF information, which the authors take to fit a graded signal from L1.
- [[Molina-Obando 2019#^c11|c11]] *observation*. L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished.
- [[Molina-Obando 2019#^c23|c23]] *anatomy*. L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive.
    - supported by [[Molina-Obando 2019#^c24]]
- [[Molina-Obando 2019#^c24|c24]] *interpretation*. There is no evidence that L1 releases GABA together with glutamate.
    - supports [[Molina-Obando 2019#^c23]]
- [[Molina-Obando 2019#^c25|c25]] *interpretation*. The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c03|c03]] *model*. Neurons with GABA, serotonin, glutamate or octopamine as transmitter are given negative weights on their downstream neurons.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c06|c06]] *anatomy*. An average of 50.83 cells (STD 23.9, n = 6 flies) of the GABA-positive neurons in the lateral cluster of the antennal lobe were labelled by the mAChR-A driver; 20.2 antennal-lobe cells (STD 8.16, n = 5) that stained for choline acetyltransferase, and only 3.4 (STD 1.14, n = 5) that stained for the vesicular glutamate transporter, were also labelled.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c08|c08]] *interpretation*. Scapula is predicted (by the same classifier) to release glutamate, and the authors take this to mean it inhibits Roundup and Rounddown, since glutamate is often inhibitory in the fly.
- [[Shiu 2022#^c09|c09]] *observation*. In food-deprived flies, the calcium response of the premotor neuron Roundup to optogenetic activation of sugar GRNs was dramatically smaller when bitter GRNs were activated with them; bitter GRNs alone gave no response.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c27|c27]] *model*. GABAergic and glutamatergic neurons are assumed inhibitory and each neuron is assumed exclusively inhibitory or exclusively excitatory.
- [[Shiu 2024#^c28|c28]] *model*. A neuron is called inhibitory if more than half of its presynaptic sites have GABA or glutamate as the top prediction (cleft score cutoff 50).
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.
- [[Shiu 2024#^c32|c32]] *model*. Glutamate is assumed inhibitory by default, though glutamate can be excitatory or inhibitory in the fly.
- [[Shiu 2024#^c33|c33]] *interpretation*. Whether a particular glutamatergic connection excites or inhibits cannot at present be predicted at brainwide scale.
- [[Shiu 2024#^c34|c34]] *observation*. With glutamate made excitatory instead, many predictions stay the same, but the model's result that bitter and Ir94e taste neurons are inhibitory is lost.
- [[Shiu 2024#^c35|c35]] *observation*. With glutamate made excitatory, the false positive rate of the optogenetic activation screen rises from 1 percent to 16 percent.

### [[Sustar 2026]]

Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.

- [[Sustar 2026#^c09|c09]] *interpretation*. From Neto at every adult neuromuscular junction, glutamate is concluded to be the main transmitter at all adult NMJs, with some adult muscles perhaps using a receptor composition not yet characterised.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c01|c01]] *anatomy*. Every downstream cell type of the taste-peg gustatory neurons that was examined was predicted to release acetylcholine, glutamate or GABA, except one that was predicted to release serotonin.
- [[Tastekin 2025#^c03|c03]] *anatomy*. The neuron type CB0041 is a putative glutamatergic neuron, one cell per hemisphere.
- [[Tastekin 2025#^c05|c05]] *observation*. Silencing the putatively glutamatergic neuron CB0041 slightly lengthened yeast feeding bursts in yeast-deprived flies (p = 0.06, not significant) and significantly lengthened them in fully fed flies, with no change in sucrose burst length.
- [[Tastekin 2025#^c06|c06]] *interpretation*. The authors say a glutamatergic neuron may act as an inhibitory or an excitatory one depending on the glutamate receptors of its targets, so silencing it could have complex consequences; they offer this to explain why silencing CB0041 lengthens bursts although its dorsal taste-peg inputs are excitatory and silencing those inputs shortens them.
