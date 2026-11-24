---
kind: transmitter
aliases:
  - gaba
---
A fast transmitter. The sign a neuron's connections get in the model follows from the transmitter predicted for it.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 22,186 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 2,767.
- The types with most such neurons: `C3` (1,779), `Mi4` (1,772), `C2` (1,745), `Dm10` (626), `Cm3` (323), `Pm1` (246), `Li22` (232), `Pm2a` (219), `Cm5` (214), `Cm6` (211).

## What the sources say

*2026-11-20, from 27 sources.*

- **They agree on the sign GABA is given.** Nine models and analyses take GABA as inhibitory (or hyperpolarizing) for every target: [[Shiu 2024#^c27]], [[An 2026#^c09]], [[Braun 2024#^c11]], [[Dallmann 2026#^c13]], [[Lappalainen 2024#^c12]], [[Lin 2024#^c08]], [[Minnick 2026#^c11]], [[Ozdil 2026#^c09]], [[Pospisil 2024#^c03]]. These are assumptions of models. Most of them (Shiu, An, Minnick, Pospisil, Ozdil, Braun, Dallmann, Lin) work from the same kind of predicted transmitter per neuron, so they are not independent checks.
- **Measured in the fly: GABA inhibits, in the few cells tested.**
    - In explanted large ventrolateral clock neurons (lLNv), bath-applied 1 mM GABA blocked action potentials in 5 of 5 cells without changing membrane potential ([[McCarthy 2011#^c27]]). The GABA-evoked current reversed at -48 ± 0.6 mV, equal to the calculated chloride equilibrium potential of -48.1 mV ([[McCarthy 2011#^c30]]). The current is chloride-carried in that cell.
    - Picrotoxin (100 µM), a GABA-A blocker, raised lLNv firing to 5.94 ± 1.09 Hz ([[McCarthy 2011#^c28]], [[McCarthy 2011#^c29]]). So GABA input in that preparation modulates firing; the authors conclude it is not needed for synchrony ([[McCarthy 2011#^c40]]).
    - Knocking down GABA-A receptors or the glutamate-gated chloride channel in flight motoneurons raised their firing rates ([[Hurkey 2023#^c21]]); this is a receptor knockdown, so it bears on GABA and glutamate together.
    - In the optic lobe, GABA-A (Rdl) is strongly expressed in the medulla interneurons examined ([[Molina-Obando 2019#^c19]]). A picrotoxin-insensitive Rdl partly rescues Mi1 and Tm3 ON responses ([[Molina-Obando 2019#^c20]], [[Molina-Obando 2019#^c21]]), and the authors take GABAergic inhibition through Rdl, with glutamatergic inhibition through GluClα, to mediate ON responses ([[Molina-Obando 2019#^c32]]). Picrotoxin also blocks GluClα at low concentrations, so no concentration blocks Rdl alone ([[Molina-Obando 2019#^c30]]); the rescue is partial ([[Molina-Obando 2019#^c22]]). These are calcium and glutamate imaging, not voltage.
    - GABA-A block with picrotoxin left the correlation between two projection neurons of one glomerulus largely unchanged ([[Kazama 2009#^c18]], [[Kazama 2009#^c35]]).
- **Where they differ: the reversal potential.** The model of T4 used -68 mV for GABA, -71 mV for glutamate and -21 mV for acetylcholine, with a leak reversal at -65 mV ([[Groschner 2022#^c19]]). That is a model value. The measured lLNv value is -48 mV ([[McCarthy 2011#^c30]]). They are different cell types and different preparations (T4 in vivo model; lLNv explant). T4 GABA currents also showed inward rectification, which the authors suggest may be GABA-B receptors ([[Groschner 2022#^c30]], an interpretation).
- **What the predicted GABA share is, by population.** These are predictions from images or an antibody count, and the populations differ.

| Population | GABA share | Kind | Claim |
|---|---|---|---|
| Whole FlyWire brain | 14% of neurons | predicted | [[Shiu 2024#^c30]] |
| 613 neurons that respond in taste experiments | 25.9% | predicted | [[Shiu 2024#^c31]] |
| Intrinsic, highly reciprocal, within-neuropil neurons (1,863) | 54% (glutamate another 10%) | predicted | [[Lin 2024#^c25]] |
| Antennal-lobe local neurons, all (our arithmetic: 146 of 429) | 34% | predicted, BANC | [[Minnick 2026#^c30]] |
| Antennal-lobe local neurons of hemilineage ALl1 dorsal (our arithmetic: 143 of 255) | 56% | predicted, FlyWire | [[Eckstein 2024#^c18]] |
| R5 ring neurons | about 30% (6.8 of 22.8 per brain) | antibody, ex vivo brain | [[Ho 2022#^c09]] |

- **The prediction is good for known types and not perfect.** Known GABAergic and other cell types were predicted correctly in 85% to 100% of cases ([[Eckstein 2024#^c03]]). Glutamate and GABA are the most common confusion, and the HemiBrain network more often calls glutamate GABA ([[Eckstein 2024#^c06]]). A type need not have one transmitter ([[Eckstein 2024#^c18]]). Two APL neurons are predicted cholinergic in BANC though annotated GABA ([[Minnick 2026#^c31]]); signing them GABAergic lowers the share of Kenyon cells active from 68% to 42% in that model ([[Minnick 2026#^c32]]). In the antennal lobe, 50.83 GABA-positive lateral-cluster cells per fly were labelled by a mAChR-A driver, and 20.2 antennal-lobe cells stained for ChAT were also labelled ([[Rozenfeld 2019#^c06]]); these are counts of labelled cells, not co-release.
- **Individual cells.** DSOG1 (four neurons) are GABAergic by RNAi and immunostaining ([[Pool 2014#^c01]]). Usnea and Phantom are predicted GABAergic in a cholinergic circuit ([[Shiu 2022#^c06]]). Tonically active cool local neurons were found among GABAergic and glutamatergic neurons ([[Liu 2015#^c16]]). About 30% of R5 neurons label for GABA, and GABA and ChAT signal are both on R5 axons ([[Ho 2022#^c09]], [[Ho 2022#^c12]]). The vPN1 type is predicted GABAergic and proposed to act by disinhibition ([[Berg 2026#^c37]], an interpretation). No GABAergic axons were found in the fly leg ([[Azevedo 2020#^c33]]). Every downstream type of the taste-peg neurons examined was predicted to release acetylcholine, glutamate or GABA ([[Tastekin 2025#^c01]]).
- **Structure of the GABAergic neurons (anatomy, predicted).** They have more input neurons and downstream targets, are smaller and more local ([[Eckstein 2024#^c29]]); their connections have higher synaptic counts ([[Eckstein 2024#^c30]]). Neurons of high degree and rich-club neurons are mostly GABAergic ([[Lin 2024#^c23]], [[Lin 2024#^c24]], [[Lin 2024#^c28]]); reciprocal connections contain more GABAergic edges ([[Lin 2024#^c22]]); acetylcholine-with-GABA is the commonest reciprocal pairing ([[Lin 2024#^c18]]); internal connections within a neuropil are more often inhibitory ([[Lin 2024#^c27]]); feedback between superclasses is more inhibitory ([[Berg 2026#^c36]]). Central-brain neurons are mostly cholinergic ([[Eckstein 2024#^c21]]). The authors suggest GABA is used for local divisive inhibition and that GABAergic neurons gate cholinergic output on the strength of mitochondrial density ([[Eckstein 2024#^c24]], [[Eckstein 2024#^c31]], interpretations).
- **Activity at the whole-brain level.** In the female fly, lines for GABAergic and cholinergic neurons both show a rise in global calcium activity during walk, and the maps are alike (cosine similarity 0.98 to 0.99) ([[Aimon 2023#^c11]], [[Aimon 2023#^c13]]); the authors take this to be inconsistent with global disinhibition ([[Aimon 2023#^c14]]). Drug-induced deep sleep (Gaboxadol, a GABA-A agonist) made flies quiescent and lowered local field potential power at all frequencies ([[Yap 2017#^c22]], [[Yap 2017#^c23]], [[Yap 2017#^c25]]); the field potential does not say which cells fire. The authors suggest a GABA-driven mechanism holds the brain quiet ([[Tainton-Heap 2020#^c19]], an interpretation).
- **Models that bear on a runaway.** In a rate network fitted to one fly's neuropil calcium, silencing the top 5% of inhibitory neurons by summed outgoing weight drives the loss unbounded, and so does silencing single inhibitory types (MBON06, LPi15, ILN2F_b); silencing the excitatory partner leaves it at baseline, silencing both returns it ([[Li 2026#^c32]], [[Li 2026#^c35]]). In a spiking model, 40% of connections are inhibitory by sign rule, and the median share of inhibition in a neuron's input is 0.44 to 0.46 ([[An 2026#^c29]]). A set of mutually inhibiting GABAergic R4d ring neurons leaves only one neuron active under uniform drive in a simulation ([[Pospisil 2024#^c28]]).
- **Not settled by these:** the sign of GABA at other cell types than lLNv (the one measured reversal potential); whether GABA is always fast and chloride-mediated (GABA-B is only suggested); how often the predicted transmitter is wrong for a given type; and whether a transmitter is one per neuron ([[Eckstein 2024#^c18]] against [[Shiu 2024#^c27]]).

**For the model's assumption that GABA inhibits.** Measured: lLNv ([[McCarthy 2011#^c27]], [[McCarthy 2011#^c30]]), medulla neurons ([[Molina-Obando 2019#^c32]]), flight motoneurons ([[Hurkey 2023#^c21]]). Assumed by models: the nine above.

**Against, or limiting it.** The reversal potential varies by source (-68 mV modelled in T4; -48 mV measured in lLNv; [[Groschner 2022#^c19]], [[McCarthy 2011#^c30]]). Possible GABA-B rectification ([[Groschner 2022#^c30]]). Transmitter predictions are imperfect and mixed in some types ([[Eckstein 2024#^c03]], [[Eckstein 2024#^c06]], [[Eckstein 2024#^c18]]), and a wrong sign on the APL changes Kenyon-cell activity in a model ([[Minnick 2026#^c32]]). One sign per neuron is assumed, not shown ([[Shiu 2024#^c27]]).

**For a resting brain (Q016).** Picrotoxin made lLNv fire more ([[McCarthy 2011#^c28]]) and GABA-A strengthening quiets flies ([[Yap 2017#^c22]]); these point to GABA as a brake in those cells and in the whole brain, but neither is a recording of a resting brain's firing.

## In the project

- Inhibitory for every target, in both built-in policies: [policy.rs:202](../../crates/drosophila-core/src/data/policy.rs#L202) `gaba: Effect::Inhibitory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- One sign for every target is a simplification ([[limitations#^B5|limitation B5]]), and the transmitter is a prediction ([[limitations#^A3|limitation A3]]).
- Two predicted GABA cells agree with published identities, [[APL]] and DNg60: [[findings#18. What the literature check changed|finding 18]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c11|c11]] *observation*. Lines for excitatory (cholinergic) and inhibitory (GABAergic) neurons both show an increase in global activity during walk.
- [[Aimon 2023#^c13|c13]] *measurement*. The maps of walk-related activity of cholinergic, glutamatergic and GABAergic neurons are very alike (cosine similarity 0.98 to 0.99).
- [[Aimon 2023#^c14|c14]] *interpretation*. That inhibitory neurons are also broadly active during walk is, in the authors' words, inconsistent with a global disinhibition as the cause of the broad rise in activity.

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c09|c09]] *model*. A connection's weight is the number of synapses from one neuron to the other, multiplied by -1 if the sending neuron is predicted GABAergic or glutamatergic.
- [[An 2026#^c29|c29]] *model*. Of the model's connections 40% are inhibitory by the sign rule, and the median share of inhibition in a neuron's input is 0.44 to 0.46.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c33|c33]] *observation*. The authors find no GABAergic axons in the fly leg: a Gad1-Gal4 line for GABAergic neurons does not label any axons there, so the motor neurons do not inhibit the leg muscles directly.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c36|c36]] *observation*. Feedforward connections between superclasses have predominantly excitatory transmitter compositions, while feedback connections (for example central brain to optic lobes) are more inhibitory.
- [[Berg 2026#^c37|c37]] *interpretation*. The cell type vPN1 is strongly predicted to be GABAergic, which is taken to mean it cannot directly excite pC1, though it is reported to appear to excite them; a disinhibitory route (vPN1 inhibits a male-specific mAL, which inhibits pC1) is proposed.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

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
- [[Chou 2010#^c12|c12]] *observation*. Most krasavietz-Gal4 (Line9) local neurons are GABA-positive, in disagreement with an earlier report of 39 percent, and the same counts were got in two laboratories.
- [[Chou 2010#^c33|c33]] *interpretation*. The authors read the high spontaneous firing of pan-glomerular local neurons as a sign that they broadcast tonic inhibition across the lobe, and the inhibition of these cells by odours, because they are mainly GABAergic, as a disinhibition of the whole lobe in an odour.
- [[Chou 2010#^c34|c34]] *interpretation*. The authors suggest that local neurons that avoid pheromone glomeruli and fire an early burst may inhibit the first 100 ms of projection neuron responses, when projection neuron firing peaks, and that selected pheromone glomeruli are left out of that inhibition.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c58|c58]] *observation*. Amacrine cells provide GABAergic lateral inhibition to monopolar cells and feedback inhibition to photoreceptors; changing transmission in Lai alters the recovery time of photoreceptors and L2.
- [[Currier 2023#^c71|c71]] *observation*. Table 2 lists, for the ON-pathway medulla cells, the temporal class, selectivity, transmitter and where the output lands on T4: Mi1 ACh, centre; Mi4 GABA, trailing edge; Mi9 glutamate, leading edge; Tm3 ACh, centre; CT1 (medulla) GABA, trailing edge.
- [[Currier 2023#^c72|c72]] *observation*. Table 2 lists, for the OFF-pathway medulla cells: Tm1 ACh, centre; Tm2 ACh, centre; Tm4 ACh, centre; Tm9 ACh, leading edge; CT1 (lobula) GABA, trailing edge, all feeding T5.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c13|c13]] *model*. In that analysis GABAergic and glutamatergic neurons were given negative weights, on the ground that they are frequently inhibitory in Drosophila, and neurons whose transmitter prediction was unreliable were given weight zero.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c01|c01]] *measurement*. Of the 56,902 cells kept, 24,802 (43.6%) are called cholinergic by *VAChT*, 13,296 (23.4%) glutamatergic by *VGlut* and 6,177 (10.8%) GABAergic by *Gad1*.
- [[Davie 2018#^c02|c02]] *definition*. A cluster is given a transmitter by comparing the markers found for it with published marker genes of known cell types; the figure legend names *VAChT* for cholinergic, *VGlut* for glutamatergic and *Gad1* for GABAergic cells.
- [[Davie 2018#^c08|c08]] *observation*. Pm1, Pm2 and Pm3 neurons of the optic lobe are called GABAergic, and are told apart by *Lim3* (all three), *Vsx1* (Pm3 only) and *svp* (Pm1 and Pm2).
- [[Davie 2018#^c10|c10]] *observation*. Large unannotated clusters at the centre of the plot express cholinergic, GABAergic and glutamatergic markers and have no marked gene signature.
- [[Davie 2018#^c12|c12]] *model*. When cells are clustered by regulatory networks (SCENIC), they group along one axis by transmitter type, with *acj6* and *ap* predicted for cholinergic, *fkh* and *svp* for glutamatergic, and *croc* and *Lim3* for GABAergic neurons.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c13|c13]] *interpretation*. The Gad1 call in Mi9 (mean 276 TPM) is far lower than in Mi4 (2165 TPM) and in the predicted GABAergic cells (mean 1870 TPM); the authors judge the Mi9 Gad1 signal to come from contaminating Mi4 and other GABAergic cells, and say that FISH and antibody experiments did not detect Gad1 in Mi9.
- [[Davis 2020#^c14|c14]] *definition*. Transmitters are assigned from four marker genes: Hdc for histamine, Gad1 for GABA, VAChT for acetylcholine and VGlut for glutamate.
- [[Davis 2020#^c20|c20]] *observation*. Neuron type T1 expressed none of the markers VGlut, VAChT, Vmat and Gad1. It does not express bruchpilot, and electron microscopy has found few T1 presynaptic sites.
- [[Davis 2020#^c21|c21]] *interpretation*. Where the article's transmitter assignments differ from earlier ones made with reporter transgenes, the authors attribute the difference to unfaithful transgene expression and judge their own assignments more reliable.
- [[Davis 2020#^c22|c22]] *observation*. Lim3 is expressed in the GABAergic Dm10 and not in the other Dm cell types profiled; the legend says Lim3 was not expressed in cholinergic Dm12, and also that all other Dms in the group are glutamatergic.
- [[Davis 2020#^c38|c38]] *observation*. The inputs to T5 (Tm1, Tm2, Tm4, Tm9) are all cholinergic, whereas the inputs to T4 are a mixture of GABAergic (C3, Mi4), cholinergic (Mi1, Tm3) and glutamatergic (Mi9) cell types, which the authors take to suggest different input signs.
- [[Davis 2020#^c39|c39]] *observation*. The GABA-A subunits Rdl and Lcch3 were expressed in nearly all neurons of the dataset, whereas Grd and the predicted subunit CG8916 were expressed in a minority of cell types.
- [[Davis 2020#^c40|c40]] *observation*. Photoreceptor neurons expressed none of the four GABA-A transcripts (Rdl, Lcch3, Grd, CG8916); lamina monopolar cells L1 and L2 were the only other neurons without significant Rdl, and both express Grd, Lcch3 and CG8916.
- [[Davis 2020#^c41|c41]] *observation*. In some other neurons, for example Dm8 and Mi4, Rdl and Grd were detected together.
- [[Davis 2020#^c42|c42]] *interpretation*. The authors suggest that some or all GABA-A receptors in L1 and L2 may be cation channels and not chloride channels, so that GABA could depolarise them; this rests on in vitro subunit findings of other studies and is not tested.
- [[Davis 2020#^c43|c43]] *anatomy*. The main GABAergic inputs to L1 and L2 are the neurons C2 and C3, by synapse counts and the article's transmitter calls.
- [[Davis 2020#^c44|c44]] *anatomy*. At single synapses of the reconstructed C2 cell in the medulla, postsynaptic cells with different GABA-A subunit profiles (Rdl and Grd) are found at the same synapse.
- [[Davis 2020#^c60|c60]] *interpretation*. One speculative scenario: C2 cells, like Mi1, depolarise to light, and the GABA-gated cation channels (Grd and Lcch3) in L1 let C2 feed back negatively onto L1, returning its membrane potential nearer rest and speeding its response to later luminance changes.
- [[Davis 2020#^c61|c61]] *interpretation*. If the GABA-A receptors in L1 were instead ordinary chloride channels, GABA would resemble the light response of L1 and give positive feedback, which the article finds less consistent with the transient response of L1 and L2 to light.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c03|c03]] *measurement*. Known cholinergic, glutamatergic, GABAergic, dopaminergic and octopaminergic cell types were predicted correctly in 85% to 100% of cases, in both FlyWire and HemiBrain.
- [[Eckstein 2024#^c06|c06]] *observation*. Glutamate and GABA are the classifier's most common confusion, and the HemiBrain network is more likely than the FAFB one to call glutamate GABA.
- [[Eckstein 2024#^c18|c18]] *observation*. Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type.
- [[Eckstein 2024#^c21|c21]] *observation*. Most neurons in the central brain were predicted cholinergic, with smaller fractions glutamatergic and GABAergic; putative excitatory neurons predominate.
- [[Eckstein 2024#^c24|c24]] *interpretation*. Glutamate may be used for specific long-range feedforward inhibition and GABA for local divisive inhibition.
- [[Eckstein 2024#^c25|c25]] *interpretation*. In the early olfactory system a greater share of neurons is GABAergic, with glutamatergic neurons rising later, so neurons in deeper layers are likely to be inhibited by glutamate.
- [[Eckstein 2024#^c29|c29]] *observation*. GABAergic neurons have more input neurons and more downstream targets than cholinergic ones, are smaller by cable length, more local and less polarized.
- [[Eckstein 2024#^c30|c30]] *observation*. GABAergic connections show a greater synaptic count than cholinergic ones, and sit slightly closer to the target neuron's primary branch point.
- [[Eckstein 2024#^c31|c31]] *interpretation*. GABAergic neurons contain more mitochondria per volume than cholinergic or glutamatergic ones, and the authors take this as a possible sign of higher energy use and activity; they suggest that GABAergic neurons are more active and inhibit a wider array of targets, gating the output of cholinergic axons.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c12|c12]] *observation*. The GABA-A receptor subunit Rdl is found in the dendrites of both T4 and T5, and not in their axon terminals, when a tagged copy is expressed in T4/T5.
- [[Fendl 2020#^c13|c13]] *observation*. On single T4 and T5 dendrites Rdl is at the proximal base, mostly in strong clusters, and less in the central area and toward the tips.
- [[Fendl 2020#^c14|c14]] *measurement*. A T4 dendrite carries on average 40.4 Rdl puncta (SD 12.17, n = 18) and a T5 dendrite 42.2 (SD 8.88, n = 10), against 40.5 (SD 7.67) and 37.0 (SD 8.05) GABAergic input synapses per T4 and T5 cell in electron microscopy (n = 20 each); neither pair differs (t-test, p = 0.99 and p = 0.13).
- [[Fendl 2020#^c15|c15]] *observation*. Overexpressed Rdl is not detectable in the dendrites of the lamina neuron L1, a cell said by RNA sequencing not to express Rdl; the protein stays in the cell body.
- [[Fendl 2020#^c16|c16]] *interpretation*. T4 and T5 are concluded to receive GABAergic inhibition through Rdl on their dendrites.
- [[Fendl 2020#^c24|c24]] *observation*. The GABA-B receptor subunit Gaba-b-r1, tagged in the gene (FlpTag), is not seen in T4/T5 dendrites or axons, although it is seen across the optic lobe.
    - contradicted by [[Fendl 2020#^c25]]
- [[Fendl 2020#^c25|c25]] *observation*. Gaba-b-r1 transcripts were reported in T4/T5 by RNA sequencing, and the protein could not be confirmed there.
    - contradicts [[Fendl 2020#^c24]]
- [[Fendl 2020#^c31|c31]] *interpretation*. Rdl on the proximal base of T4 and T5 dendrites, on the null side, is said to be the synaptic basis of null direction suppression.

### [[Freifeld 2013]]

Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.

- [[Freifeld 2013#^c22|c22]] *observation*. Knocking down both GABA receptor types in L2 alone left the spatial receptive field unchanged.
- [[Freifeld 2013#^c23|c23]] *observation*. Knocking down both GABA receptor types in R1-R6 photoreceptors and L2 together enlarged the effective centre of L2's receptive field and weakened its surround responses.
- [[Freifeld 2013#^c24|c24]] *observation*. Knocking down GABA<sub>A</sub> receptors alone or GABA<sub>B</sub> receptors alone did not change L2's receptive-field shape, so both are redundantly needed for the surround.
- [[Freifeld 2013#^c25|c25]] *interpretation*. GABA input to the photoreceptors, the presynaptic partner of L2, shapes L2's surround.
- [[Freifeld 2013#^c26|c26]] *observation*. Picrotoxin and CGP54626 applied together reduced the strength of L2's surround responses relative to its centre responses.
- [[Freifeld 2013#^c27|c27]] *observation*. The GABA<sub>A</sub> receptor antagonist picrotoxin alone suppressed the surround as strongly as both antagonists together, and the GABA<sub>B</sub> receptor antagonist alone had no effect on the receptive-field shape.
- [[Freifeld 2013#^c28|c28]] *observation*. Surround responses were not eliminated even by blocking all GABAergic receptors, which the authors take to point to ephaptic or other synaptic mechanisms as well.
- [[Freifeld 2013#^c29|c29]] *observation*. GABA receptor antagonists enhanced L2's hyperpolarising responses to light increments and suppressed its depolarising responses to light decrements, for both a moving bright bar and a static dark bar.
- [[Freifeld 2013#^c30|c30]] *observation*. With GABA receptor antagonists present, the hyperpolarising response to a static dark bar's removal was no longer sustained.
- [[Freifeld 2013#^c31|c31]] *observation*. Without GABAergic circuit input, L2's depolarising responses to decrements are nearly eliminated.
- [[Freifeld 2013#^c32|c32]] *interpretation*. The GABAergic circuits are inferred to take a part in the OFF response of L2 beyond the histamine-gated chloride channel that carries the photoreceptor's output, by mediating responses to decrements and inhibiting those to increments.
- [[Freifeld 2013#^c33|c33]] *observation*. With GABA receptor antagonists, L2's response to the darkening phase of a sinusoidal contrast change no longer followed the stimulus and saturated, while the hyperpolarising response to brightening became larger.
- [[Freifeld 2013#^c34|c34]] *interpretation*. L2 is intrinsically non-linear in favour of hyperpolarisation to ON over depolarisation to OFF, and GABAergic regulation is what makes its calcium response near linear.
- [[Freifeld 2013#^c35|c35]] *interpretation*. GABAergic inputs may allow the pooling of space by L2 to change with the ambient light level, a suggestion the article does not test.
- [[Freifeld 2013#^c36|c36]] *interpretation*. The centrifugal cell C3 is proposed as a possible source of the surround input to photoreceptors, being the only cell both presynaptic to photoreceptors and GABAergic; the GABAergic centrifugal cell C2, presynaptic to L2, could also give these inputs.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c27|c27]] *observation*. Among the Ort-expressing neurons of the medulla, many were cholinergic or glutamatergic, few GABAergic, and none serotonergic or dopaminergic.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.
- [[Groschner 2022#^c30|c30]] *interpretation*. Currents evoked in T4 by GABA showed inward rectification, which the authors suggest could be due to GABA-B receptors coupled to inwardly rectifying potassium channels.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c09|c09]] *measurement*. About 30% of R5 neurons were labelled by an antibody to GABA: 6.8 of 22.8 R5 neurons per brain.
- [[Ho 2022#^c12|c12]] *observation*. GABA and ChAT signal were both found on R5 axons in the ellipsoid body ring.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c21|c21]] *observation*. Knocking down GABA-A receptors or the glutamate-gated chloride channel in the motoneurons raises their firing rates and leaves the phase relationships similar.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c18|c18]] *observation*. The correlation between spikes of two projection neurons of one glomerulus is largely unaffected by 5 µM picrotoxin, a blocker of GABA-A receptors.
- [[Kazama 2009#^c35|c35]] *observation*. No odour-evoked oscillations were seen in the antennal lobe in these recordings, and the correlations found are non-oscillatory and not GABA-A dependent.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c12|c12]] *model*. The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c32|c32]] *model*. Silencing the top 5% of inhibitory neurons ranked by the size of their summed outgoing weight drives the loss to effectively unbounded values; no other 5% to 100% bin does.
- [[Li 2026#^c35|c35]] *model*. Silencing the inhibitory cell types MBON06, LPi15 or ILN2F_b alone (two to four cells each) drives the loss to unbounded values; silencing the excitatory partner alone leaves it at baseline, and silencing both returns it to baseline.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c08|c08]] *interpretation*. The authors state that in the fly acetylcholine is excitatory and GABA is inhibitory, and take glutamate as inhibitory in their motif analysis; they write that glutamate "can be either excitatory or inhibitory".
- [[Lin 2024#^c18|c18]] *anatomy*. The most common reciprocal pairing of transmitters is acetylcholine with GABA and the second is acetylcholine with glutamate; both pair an excitatory with an inhibitory neuron, and both occur more often than chance.
- [[Lin 2024#^c22|c22]] *anatomy*. Most unidirectional connections are predicted cholinergic, while reciprocal connections contain fewer cholinergic and more GABAergic edges.
- [[Lin 2024#^c23|c23]] *anatomy*. Neurons with a reciprocal degree above 100 are mostly GABAergic, and neurons of high total degree are mostly GABAergic; for many of these, over half their connections are reciprocal.
- [[Lin 2024#^c24|c24]] *anatomy*. The neurons with the very highest degree (above about 100) are not preferentially connected to each other, and most of them are GABAergic.
- [[Lin 2024#^c25|c25]] *anatomy*. 1,863 neurons are intrinsic, highly reciprocal and make most of their connections inside one neuropil; 54 percent of them are GABAergic and another 10 percent glutamatergic. The authors name the mushroom body APL neurons, the lobula CT1 neurons and the antennal lobe local neurons as known examples that give feedback inhibition.
- [[Lin 2024#^c27|c27]] *anatomy*. Internal connections within a neuropil are more likely than external ones to be inhibitory (GABAergic or glutamatergic); neurotransmitter composition differs between regions.
- [[Lin 2024#^c28|c28]] *anatomy*. Rich-club neurons (total degree above 37, 30 percent of neurons) are less likely to be cholinergic and more likely to be GABAergic than the whole brain; integrators are 49 percent cholinergic and broadcasters 75 percent.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c16|c16]] *observation*. Tonically active cool local neurons were found among both GABAergic and glutamatergic neurons.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c18|c18]] *anatomy*. Connections are predicted to be excitatory or inhibitory from the neurotransmitter predicted for the sending cell; most Dm types are predicted glutamatergic or GABAergic, all 14 Pm types GABAergic, and the existing Tm types generally cholinergic except three glutamatergic Tm5 types.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c27|c27]] *observation*. Bath-applied 1 mM GABA rapidly blocked lLNv action potentials (n = 5) without significantly changing membrane potential, and removed the oscillation in resting potential; reversible.
- [[McCarthy 2011#^c28|c28]] *measurement*. Picrotoxin (100 μM), a GABA-A receptor blocker, raised the lLNv firing rate to 5.94 ± 1.09 Hz and the burst rate to 0.9 ± 0.057 Hz, reversibly.
- [[McCarthy 2011#^c29|c29]] *observation*. Picrotoxin made the trough of the rhythmic membrane activity more depolarised and added action potentials to each burst, with no significant change in mean resting potential.
- [[McCarthy 2011#^c30|c30]] *measurement*. The GABA-evoked current in lLNv reversed at -48 ± 0.6 mV (n = 5), against a calculated chloride equilibrium potential of -48.1 mV.
- [[McCarthy 2011#^c39|c39]] *observation*. Picrotoxin did not remove the synchrony of lLNv pairs (n = 5), and two tonically firing pairs began to burst and became more synchronous.
- [[McCarthy 2011#^c40|c40]] *interpretation*. Endogenous cholinergic input is concluded to be needed for lLNv synchrony, GABAergic input not to be needed but to modulate firing.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c31|c31]] *model*. Both APL neurons are predicted cholinergic, so in the model they excite the Kenyon cells, while the connectome's own annotation lists GABA as verified for the APL.
- [[Minnick 2026#^c32|c32]] *model*. Silencing the labelled APL lowers the share of Kenyon cells active from 68% to 61%; signing both APL cells GABAergic lowers it from 68% to 42%, as does applying every verified sign.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c08|c08]] *observation*. Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1.
- [[Molina-Obando 2019#^c09|c09]] *observation*. In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations.
- [[Molina-Obando 2019#^c12|c12]] *observation*. In T4/T5 axon terminals, 2.5 µM picrotoxin turns a nearly absent response to full-field flashes into an increase in calcium to both light ON and OFF.
- [[Molina-Obando 2019#^c19|c19]] *anatomy*. Of the three GABA-A receptor genes, Rdl is strongly expressed in all major ON and OFF medulla interneurons, Lcch3 only weakly, and Grd is not detectable.
- [[Molina-Obando 2019#^c20|c20]] *observation*. With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present.
- [[Molina-Obando 2019#^c21|c21]] *observation*. The same picrotoxin-insensitive Rdl allele partially rescues Tm3 ON responses at 2.5 µM picrotoxin, most strongly in layer M1.
- [[Molina-Obando 2019#^c22|c22]] *interpretation*. The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl.
- [[Molina-Obando 2019#^c23|c23]] *anatomy*. L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive.
    - supported by [[Molina-Obando 2019#^c24]]
- [[Molina-Obando 2019#^c24|c24]] *interpretation*. There is no evidence that L1 releases GABA together with glutamate.
    - supports [[Molina-Obando 2019#^c23]]
- [[Molina-Obando 2019#^c25|c25]] *interpretation*. The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3.
- [[Molina-Obando 2019#^c30|c30]] *interpretation*. In vivo, GluClα is blocked by picrotoxin at lower concentrations than previously thought, so that no concentration blocks Rdl alone.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
- [[Molina-Obando 2019#^c41|c41]] *interpretation*. The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly.
- [[Molina-Obando 2019#^c44|c44]] *interpretation*. GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c39|c39]] *measurement*. Neurons predicted to release GABA take part in about 13 per cent fewer connections per presynapse than glutamatergic or cholinergic ones.
- [[Nern 2025#^c40|c40]] *interpretation*. The fewer connections per presynapse of GABA neurons may mean a more targeted inhibition or a stronger GABA synapse.
- [[Nern 2025#^c42|c42]] *interpretation*. About half of the cell types of the optic lobe are cholinergic, taken as probably excitatory, and half express GABA or glutamate, taken as probably inhibitory.
- [[Nern 2025#^c47|c47]] *measurement*. Comparing the transmitter predicted for matched cell types in this volume and in FlyWire, 503 of 544 agreed (92.5 per cent), and 26 of the 33 mismatches not about histamine were glutamate here and GABA in FlyWire, with none the other way.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.

### [[Pool 2014]]

Adult female D. melanogaster, 3 to 5 days old for recording, live fly with the brain exposed at the suboesophageal zone; loose-patch (cell-attached) extracellular recording of DSOG1 neurons identified by GFP, temperature of the recording not stated. Behaviour by silencing (Kir2.1, TNT, shibire-ts) and activating (dTRPA1) the neurons.

- [[Pool 2014#^c01|c01]] *anatomy*. Four neurons called DSOG1, in the suboesophageal zone, are GABAergic: RNAi against glutamate decarboxylase 1 or the vesicular GABA transporter in them dramatically increased consumption, and immunostaining against GABA confirmed their identity.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c03|c03]] *model*. Neurons with GABA, serotonin, glutamate or octopamine as transmitter are given negative weights on their downstream neurons.
- [[Pospisil 2024#^c28|c28]] *model*. Eigenvector 45 is the mutually inhibiting set of GABAergic R4d ring neurons of the ellipsoid body (99% of its synapses there), with complete mutual inhibition; with uniform drive and one neuron given more, only that neuron stays active in the simulation.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c06|c06]] *anatomy*. An average of 50.83 cells (STD 23.9, n = 6 flies) of the GABA-positive neurons in the lateral cluster of the antennal lobe were labelled by the mAChR-A driver; 20.2 antennal-lobe cells (STD 8.16, n = 5) that stained for choline acetyltransferase, and only 3.4 (STD 1.14, n = 5) that stained for the vesicular glutamate transporter, were also labelled.
- [[Rozenfeld 2019#^c11|c11]] *interpretation*. The authors conclude that the iLNs act on ePNs through the ORNs rather than directly: iLNs most likely inhibit ORNs.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c01|c01]] *observation*. About 95% of the neurons of each of GAL4-NP1227 and GAL4-NP2426 showed GABA immunoreactivity.
- [[Seki 2010#^c02|c02]] *measurement*. Of the cells marked by GAL4-Krasavietz with GFP immunostaining, 76.6 ± 6.0% (n = 8) were GABA-positive and 6.9 ± 10.1% (n = 5) were ChAT-positive.
    - qualified by [[Seki 2010#^c04]]
- [[Seki 2010#^c03|c03]] *measurement*. Of the Krasavietz cells marked with GCaMP, 94.5 ± 11.4% (n = 9) were GABA-positive and 0.8 ± 1.6% (n = 9) were ChAT-positive.
- [[Seki 2010#^c05|c05]] *interpretation*. The Krasavietz class 1 and class 2 LNs that were recorded are, by the authors' reading, most probably GABAergic.
- [[Seki 2010#^c06|c06]] *observation*. Whether another transmitter or a neuropeptide is present with GABA in the Krasavietz LNs was not examined.
- [[Seki 2010#^c07|c07]] *interpretation*. The four classes of LNs are, by the authors' conclusion, very likely all GABAergic, and form complex inhibitory networks.
- [[Seki 2010#^c29|c29]] *interpretation*. The authors suggest that Krasavietz class 1 and class 2 LNs, which code the input tonically in proportion to its strength and duration, might serve gain control of the receptor neurons' input, with the receptor neuron axon terminals as the proposed target of GABAergic inhibition.
- [[Seki 2010#^c31|c31]] *interpretation*. The authors suggest that NP1227 class 1 bursting LNs may enhance input timing and coordinate projection neuron activity, as external tufted cells with periglomerular cells do in the vertebrate olfactory bulb.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c06|c06]] *anatomy*. The neurons of the feeding initiation circuit are predicted by a machine-learning classifier on the EM images to be cholinergic, except Usnea and Phantom, which are predicted to be GABAergic.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c27|c27]] *model*. GABAergic and glutamatergic neurons are assumed inhibitory and each neuron is assumed exclusively inhibitory or exclusively excitatory.
- [[Shiu 2024#^c28|c28]] *model*. A neuron is called inhibitory if more than half of its presynaptic sites have GABA or glutamate as the top prediction (cleft score cutoff 50).
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.

### [[Tainton-Heap 2020]]

Female D. melanogaster, 3 to 5 days old, reared at 25 °C; pan-neuronal nuclear GCaMP6f (nlsGCaMP6f), two-photon imaging of 18 slices of the central brain at 3.3 Hz in tethered flies on an air-supported ball, brain bathed in extracellular fluid at room temperature; spontaneous sleep after 24 h of sleep deprivation (n=7 flies), and optogenetic activation of R23E10 (dorsal fan-shaped body) neurons; a neuron is "active" by a calcium-signal criterion, not by spikes.

- [[Tainton-Heap 2020#^c19|c19]] *interpretation*. Drug-induced deep sleep in flies shows decreased neural activity, which the authors take to suggest a GABA-driven mechanism holding the brain quiet.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c01|c01]] *anatomy*. Every downstream cell type of the taste-peg gustatory neurons that was examined was predicted to release acetylcholine, glutamate or GABA, except one that was predicted to release serotonin.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c02|c02]] *observation*. Optogenetic stimulation of krasavietz LNs evoked both excitation and inhibition in PNs.
- [[Yaksi 2010#^c05|c05]] *anatomy*. GABA-negative krasavietz LN somata lie just ventrolateral to the antennal lobe neuropil.
- [[Yaksi 2010#^c06|c06]] *anatomy*. Most GABA-positive krasavietz LN somata lie dorsolateral to the antennal lobe, with fewer ventral.
- [[Yaksi 2010#^c09|c09]] *observation*. Hyperpolarisation of a PN by a krasavietz LN was generally seen when the LN was dorsal.
- [[Yaksi 2010#^c10|c10]] *observation*. The LNs that depolarise PNs (eLNs) are always barraged by spontaneous inhibitory postsynaptic potentials.
- [[Yaksi 2010#^c42|c42]] *observation*. In other pairs, depolarising the iLN strongly hyperpolarised the eLN, which the authors take as GABA release onto eLNs.
- [[Yaksi 2010#^c43|c43]] *observation*. Neither Cd2+ nor the shakB2 mutation had a significant effect on iLN-to-eLN synapses in the group data.
- [[Yaksi 2010#^c44|c44]] *definition*. iLNs are recognised in dual recordings by large-amplitude action potentials and the absence of IPSPs.
- [[Yaksi 2010#^c45|c45]] *observation*. Cells identified as iLNs never formed excitatory chemical connections onto other cells, and sometimes formed inhibitory chemical connections that GABA receptor antagonists blocked.
- [[Yaksi 2010#^c46|c46]] *observation*. iLN-PN connections are normal in the shakB2 mutant.
- [[Yaksi 2010#^c53|c53]] *observation*. A small amount of odour-evoked lateral inhibition remained in shakB2 PNs.
- [[Yaksi 2010#^c66|c66]] *observation*. Most responses of control VC2 PNs are disinhibited by GABA receptor antagonists (5 μM picrotoxin and 20 μM CGP54626).
- [[Yaksi 2010#^c65|c65]] *measurement*. The increase in VC2 PN odour responses by GABA antagonists was significantly smaller in shakB2 than in control flies.
    - supports [[Yaksi 2010#^c67]]
- [[Yaksi 2010#^c67|c67]] *interpretation*. eLNs are involved in recruiting GABAergic inhibition, presumably through their excitatory synapses onto iLNs.
    - supported by [[Yaksi 2010#^c65]]
- [[Yaksi 2010#^c70|c70]] *interpretation*. Inhibition seems to be recruited more slowly than lateral excitation.
- [[Yaksi 2010#^c76|c76]] *interpretation*. A major function of eLNs is to recruit GABAergic inhibition.
- [[Yaksi 2010#^c78|c78]] *interpretation*. The combined excitatory drive from eLNs and PNs onto iLNs may be what makes GABAergic inhibition grow with rising ORN activity.
- [[Yaksi 2010#^c79|c79]] *interpretation*. Increasing inhibition helps keep PN activity from saturating.
- [[Yaksi 2010#^c80|c80]] *interpretation*. Cd2+ may slightly increase eLN excitability, probably by blocking the spontaneous IPSPs that eLNs receive.

### [[Yap 2017]]

Adult female D. melanogaster under 7 days old (Canton-S for the overnight recordings); tethered on an air-supported ball; local field potentials with glass electrodes (two-channel overnight, 16-channel probe, or exposed-brain single electrode); 22 to 24 °C for overnight recordings, 22 to 23 °C bath for thermogenetic runs; no single-neuron recording.

- [[Yap 2017#^c22|c22]] *measurement*. Perfusing the exposed brain with Gaboxadol (0.05, 0.1 or 0.2 mg/ml) made flies quiescent, and at 0.2 mg/ml the LFP power over 0 to 100 Hz fell significantly.
- [[Yap 2017#^c23|c23]] *measurement*. On Gaboxadol the LFP was not increased on average; it decreased significantly at all frequencies, including 7 to 10 Hz.
- [[Yap 2017#^c24|c24]] *observation*. About 8 Hz LFP activity was seen in two of 17 Gaboxadol experiments.
- [[Yap 2017#^c25|c25]] *measurement*. In flies already asleep on Gaboxadol, optogenetic activation of the dorsal fan-shaped body neurons no longer changed LFP power in any band, whereas before the drug it raised 2 to 6 Hz power in the same flies.
- [[Yap 2017#^c26|c26]] *interpretation*. Inducing sleep by strengthening GABA-A circuits in the fly brain overrides the LFP oscillations associated with dFB-induced sleep.
