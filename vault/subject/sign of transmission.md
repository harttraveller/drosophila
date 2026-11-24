---
kind: subject
type: quantity
aliases: [excitatory or inhibitory, synaptic sign]
---
Whether a connection raises or lowers the receiving neuron's voltage, and what decides it: the transmitter released, the receptors of the receiving cell, or both.

## What the sources say

*2026-11-20, from 29 sources.*

- **Where they agree: acetylcholine excites and GABA inhibits.** In recordings from fly neurons, acetylcholine depolarised and drove firing of the large ventrolateral clock neurons (lLNv) in an explant ([[McCarthy 2011#^c20]], [[McCarthy 2011#^c21]]; reversal near −9 mV, [[McCarthy 2011#^c25]]). R5 spikes evoked small depolarisations in a paired compass neuron (EPG), nearly abolished by mecamylamine ([[Ho 2022#^c13]]). GABA stopped lLNv firing, with a current reversing at −48 mV against a calculated chloride potential of −48.1 mV ([[McCarthy 2011#^c27]], [[McCarthy 2011#^c30]]). Knocking down GABA-A receptors in flight motoneurons raised their firing ([[Hurkey 2023#^c21]]). These are a few cell types.
- **Every whole-brain or circuit model uses that rule as given.** Acetylcholine is positive and GABA negative in [[Shiu 2024#^c20]], [[An 2026#^c09]], [[Braun 2024#^c11]], [[Ozdil 2026#^c09]], [[Minnick 2026#^c11]], [[Pospisil 2024#^c02]], [[Pospisil 2024#^c03]], [[Dallmann 2026#^c13]] and [[Li 2026#^c03]]. The sign is the sending neuron's, from a predicted transmitter, and a neuron is taken to use one transmitter ([[Eckstein 2024#^c15]], [[Lin 2024#^c09]]). Sources that read the receiving cell as well do so only in a minority of cases ([[Lappalainen 2024#^c11]], [[Lappalainen 2024#^c14]]).
- **Where they differ: glutamate.** The whole-brain models call it inhibitory ([[Shiu 2024#^c32]], [[Minnick 2026#^c12]], [[Lin 2024#^c08]], [[Braun 2024#^c13]]). The same sources say it can be either ([[Shiu 2024#^c32]], [[Lin 2024#^c08]], [[Braun 2024#^c12]]), and that the sign depends on the receptor ([[Eckstein 2024#^c23]], [[Tastekin 2025#^c06]]). Nobody here predicts it at brain scale ([[Shiu 2024#^c33]]).
- **Where they differ: the other transmitters.** Dopamine, serotonin and octopamine are excitatory in [[Shiu 2024#^c29]] and [[Minnick 2026#^c11]], but dopamine only in [[Pospisil 2024#^c02]] and [[Ozdil 2026#^c09]], with serotonin and octopamine negative in [[Pospisil 2024#^c03]]. Histamine is inhibitory in [[Minnick 2026#^c11]] and [[Lappalainen 2024#^c12]]. [[Braun 2024#^c13]] leaves neuromodulators out and [[Dallmann 2026#^c13]] gives unreliable predictions weight zero. [[Shiu 2024#^c45]] says an excitatory or inhibitory spiking neuron will model them less well.

| Fly measurement of glutamate | Cell | Result | Claim |
|---|---|---|---|
| Explant, patch clamp, bath 1 mM | lLNv | firing stopped, potential −57.0 to −40.8 mV; current reverses at −44.1 ± 0.6 mV, tracking chloride | [[McCarthy 2011#^c32]], [[McCarthy 2011#^c33]], [[McCarthy 2011#^c34]] |
| In vivo, puff on dendrites | T4 | hyperpolarised 3.72 ± 0.61 mV; gone with GluClα RNAi | [[Groschner 2022#^c01]], [[Groschner 2022#^c03]] |
| In vivo calcium imaging, GluClα null | Mi1, Tm3 | light responses largely absent (a calcium signal, not voltage) | [[Molina-Obando 2019#^c36]] |
| Expression system (not a fly neuron) | two fly glutamate receptors | cation channels opened by glutamate; no chloride channel among the six tried | [[Li 2016#^c22]] |

- **What was measured for glutamate in the fly** all points to inhibition in those cells: lLNv and T4 above, and the GluClα results in the visual system ([[Molina-Obando 2019#^c32]], [[Molina-Obando 2019#^c43]]). In lLNv the cell is inhibited while depolarised ([[McCarthy 2011#^c32]]). Where glutamate excites is inferred, not recorded: from kainate-receptor expression in Tm5c ([[Karuppudurai 2014#^c13]]), from the suspected MBON26 to DNa03 route ([[Eckstein 2024#^c26]]), and from 80% of central-brain neurons expressing both GluClα and an excitatory ionotropic receptor ([[Eckstein 2024#^c22]], by the authors' calculation from RNA sequencing). The authors in [[Liu 2015#^c18]] took glutamatergic local neurons as inhibitory without testing.
- **Muscle and motoneurons:** GluClα sits outside the synapse in adult leg and flight muscle, and is thought unlikely to carry fast inhibition there ([[Sustar 2026#^c14]], [[Sustar 2026#^c16]]).
- **The sign is not always the transmitter's.** The same receptor, mAChR-A, excites antennal-lobe local neurons and inhibited Kenyon cells ([[Rozenfeld 2019#^c10]]). Dopamine's sign is said to depend on the cell ([[Ichinose 2017#^c05]]). A chloride-channel histamine receptor may excite PDF neurons, by the authors' suggestion ([[Oh 2013#^c22]]). A proprioceptive input that usually excites a motor neuron sometimes inhibited it ([[Azevedo 2020#^c27]]). The authors in [[Hurkey 2023#^c36]] conclude that an electrical synapse can reverse the sign of an input. The connectome itself holds no sign ([[Turner 2021#^c01]], [[Tobin 2017#^c19]]).

| Transmitter prediction from images | Accuracy | Claim |
|---|---|---|
| FlyWire, six transmitters | 87% per synapse, 94% per neuron, 91% per known type | [[Eckstein 2024#^c01]] |
| Held-out neurons, MaleCNS | 99.6% acetylcholine, 94.1% GABA, 98.9% glutamate | [[Berg 2026#^c35]] |
| Same, as used by [[Lin 2024]] | 87% per synapse | [[Lin 2024#^c11]] |

- **The predictions fail in known places.** Glutamate and GABA are the commonest confusion ([[Eckstein 2024#^c06]]). Of 5,700 optic-lobe neurons from known glutamatergic types, 61% were called glutamate and 30% GABA ([[Eckstein 2024#^c05]]). Kenyon cells were called dopaminergic in 99.9% of cases ([[Eckstein 2024#^c07]]). Serotonin was right for 33% of known types ([[Eckstein 2024#^c04]]). Where the connectome's verified transmitter is recorded, it disagrees in sign with the prediction for 2,732 of 60,448 neurons, mostly in the optic lobe ([[Minnick 2026#^c16]]). Transmitters outside the six are forced into one of them ([[Eckstein 2024#^c10]]), and one type may carry several ([[Eckstein 2024#^c18]]).
- **What the sign decides, in models.** Signing every antennal-lobe local neuron inhibitory gave 1.4% of Kenyon cells active, below the fly's range ([[Minnick 2026#^c29]]); the two APL neurons, predicted cholinergic, excite in the model although the annotation lists GABA ([[Minnick 2026#^c31]], [[Minnick 2026#^c32]]). Accurate preferred contrast in an optic-lobe model needs the signs and not the counts ([[Lappalainen 2024#^c34]]). A circuit search found nearly every class could be reversed except two ([[Kakaria 2017#^c31]]).
- **Share inhibitory.** 40% of connections ([[An 2026#^c29]]); 42.5% of synapses ([[Minnick 2026#^c14]]); 0.6 of neurons excitatory ([[Li 2026#^c04]]); in one network 77% of neurons but 55% of synapses excitatory ([[Ozdil 2026#^c19]]).
- **Not settled by these:** where glutamate excites in the fly brain; the sign for dopamine, serotonin, octopamine, histamine and unpredicted transmitters; how often one cell type uses more than one transmitter; and which predictions to trust below the confidence levels in [[Eckstein 2024#^c38]].

**Against the model's assumption** (sign from the sending neuron's predicted transmitter, GABA and glutamate inhibit):

- Glutamate in the fly is measured as inhibitory in lLNv and T4, but not as inhibitory everywhere; no source here measured excitation by glutamate in a fly neuron. Excitation is inferred ([[Karuppudurai 2014#^c13]], [[Eckstein 2024#^c26]]) and several sources say it can occur ([[Braun 2024#^c12]], [[Shiu 2024#^c32]]).
- The same receptor, or the same transmitter, can have different signs in different cells ([[Rozenfeld 2019#^c10]], [[Ichinose 2017#^c05]], [[Lappalainen 2024#^c15]]).
- The predictions err in sign for some neurons ([[Minnick 2026#^c16]]).
- A model with no ongoing activity cannot show inhibition: seven regions evoked nothing, three of them because 71 to 100% of their output synapses came from cells signed inhibitory ([[Minnick 2026#^c41]], [[Minnick 2026#^c42]]).
- Removing weak edges turned bitter suppression into enhancement, and disinhibited a silent pathway ([[An 2026#^c22]], [[An 2026#^c25]], [[An 2026#^c28]]). The noiseless version held ([[An 2026#^c23]]). This bears on Q014 as a model result, not a fly one.
- The model failed for neurons predicted inhibitory (Tentacular, Phantom) ([[Shiu 2024#^c78]]).
- No electrical synapses: they are weak but present between flight motoneurons ([[Hurkey 2023#^c25]]), and are listed as outstanding ([[Eckstein 2024#^c42]]).

**For it:**

- Making glutamate excitatory raised the activation screen's false positives from 1% to 16% ([[Shiu 2024#^c35]]), and the bitter and Ir94e inhibition was lost ([[Shiu 2024#^c34]]). That is 106 cell types, not a test of any one synapse.
- The model's calls held where checked: JO-CE but not JO-F drives aBN1 ([[Shiu 2024#^c76]]); activating c23 neurons, inhibitory in the model, suppressed grooming ([[Ozdil 2026#^c29]]).
- Changing the inhibitory to excitatory weight ratio by 50% changed little ([[Shiu 2024#^c51]]), and net excitation to descending neurons was the same with glutamatergic interneurons taken either way ([[Dallmann 2026#^c14]]).

*Added 2026-11-24, from three sources read for the antennal lobe ([[Chou 2010]], [[Seki 2010]], [[Yaksi 2010]]):* a predicted transmitter can be wrong for a whole class. By staining nearly all local neurons of the antennal lobe are GABAergic and one to four in a hundred cholinergic ([[Chou 2010#^c04]], [[Chou 2010#^c08]], [[Seki 2010#^c03]]), where the connectomes predict about a third cholinergic. And a cholinergic neuron's effect on a target need not be through its chemical synapse: the excitatory local neurons depolarise projection neurons through electrical synapses and send their cholinergic output onto inhibitory cells ([[Yaksi 2010#^c27]], [[Yaksi 2010#^c37]]). [[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]].

*Added 2026-11-24, from the 21 sources read for the eye.*

- **The first synapse inverts the sign, and that was measured in the fly.** Lamina monopolar cells of wild-type flies answer photoreceptor depolarisation with a graded, transient hyperpolarisation (sharp-electrode recording, [[Zheng 2006#^c05]]). L1 and L2 terminals hyperpolarise first to a 20 ms flash, by voltage-indicator fluorescence and not millivolts ([[Pang 2024#^c01]]). Calcium in L1 and L2 terminals rises in the dark and falls in the light, a calcium signal ([[Clark 2011#^c02]], [[Clark 2011#^c11]]). The authors read this as a histamine-gated chloride channel ([[Clark 2011#^c17]], [[Dau 2016#^c30]]); L1 and L2 are described as receiving inhibitory input from R1 to R6 ([[Pang 2024#^c23]]). A mutant without histamine is effectively blind, with transmission to the lamina missing ([[Dau 2016#^c34]], [[Dau 2016#^c29]]). A review reports the channel genes (ort, hisCl1) and where they are ([[Currier 2023#^c23]], [[Currier 2023#^c24]]). This agrees with the histamine rule of [[Lappalainen 2024#^c12]]. Zheng's sign rule is a model's ([[Zheng 2006#^c24]]): feedback to the photoreceptor is assumed excitatory ([[Zheng 2006#^c23]]), and the amacrine sign was not measured ([[Zheng 2006#^c26]]). [[Dau 2016#^c31]] argues the feedback is not inhibitory.
- **Histamine is not inhibitory everywhere it is thought to be.** Contrast [[Oh 2013#^c22]] above. For photoreceptor targets, R7 gives direct inhibitory input to MeTu3b ([[Garner 2024#^c10]]), and the wiring between inner photoreceptors is read as lateral inhibition ([[Kind 2021#^c40]]); a review reports reciprocal inhibition between R7 and R8 ([[Currier 2023#^c27]]).
- **L1 inverts again, L2 does not.** L1 to Mi1 and Tm3 inverts the sign of the voltage response, L2 to Tm1 and Tm2 keeps it ([[Yang 2016#^c21]], [[Yang 2016#^c24]], [[Yang 2016#^c15]]; indicator fluorescence); the same holds in layer M5 ([[Yang 2016#^c23]]), and the authors take this to give an ON and an OFF channel ([[Yang 2016#^c47]]). Without L1, Mi1 (patch clamp in 3 cells, the rest calcium) responds to decrements ([[Matulis 2020#^c30]], [[Matulis 2020#^c31]], [[Matulis 2020#^c33]]). Picrotoxin did the same, but it blocks GABA-A receptors and glutamate-gated chloride channels alike ([[Matulis 2020#^c32]]). The authors suggest glutamate through a chloride channel ([[Matulis 2020#^c37]]), as does [[Davis 2020#^c58]] for L1, with reduced release then depolarising Mi1 ([[Davis 2020#^c59]]). This needs release at rest. The transmitter is glutamate for L1 and acetylcholine for L2 ([[Gao 2008#^c24]]; a review reports L3 to L5, [[Currier 2023#^c45]]). Connectome work treats L1 as inhibitory ([[Matsliah 2024#^c12]]), and [[Hoeller 2026#^c26]] signs L1 positive for that reason, by choice.
- **Transmitter is not the whole sign.** Sign depends on the presynaptic transmitter and the receptors of the target ([[Nern 2025#^c41]]); about half the optic-lobe types are cholinergic and half GABA or glutamate ([[Nern 2025#^c42]]). Predictions of octopamine, dopamine and serotonin are weaker ([[Nern 2025#^c46]]), and one cell type uses one dominant transmitter ([[Nern 2025#^c45]]). Of 544 matched types 503 agree with FlyWire, and 26 of 33 non-histamine mismatches are glutamate here, GABA there ([[Nern 2025#^c47]]). Dm3 output is called probably inhibitory ([[Nern 2025#^c43]]). Transmitters by driver lines: Dm8 glutamatergic ([[Gao 2008#^c23]], [[Matsliah 2024#^c19]]), Tm2, Tm9 and Tm20 cholinergic ([[Gao 2008#^c25]]); Ort cells mostly cholinergic or glutamatergic ([[Gao 2008#^c27]]); Dm and Pm types GABA or glutamate ([[Matsliah 2024#^c18]]). Receptor-based signs are interpretation: Dm9 ([[Davis 2020#^c56]]); Tm9 and Tm5 as colour opponent ([[Gao 2008#^c33]]).
- **Motion detectors.** Mi1 and Tm3 filters keep the contrast sign, Tm1 and Tm2 invert it ([[Behnia 2014#^c13]], [[Behnia 2014#^c14]]; patch clamp). Opposite-sign inputs could give T4 its selectivity ([[Behnia 2014#^c39]]). Hyperpolarising input to T4 lies on the trailing side ([[Gruntman 2018#^c11]]); in a model with reversal potentials 0 mV, −70 mV and rest −65 mV ([[Gruntman 2018#^c26]]), zero inhibition abolishes selectivity ([[Gruntman 2018#^c36]]), and the anatomy fits ([[Gruntman 2018#^c43]]). [[Vieira 2026#^c24]] chooses 0 and −60 mV and gives shunting inhibition a role ([[Vieira 2026#^c18]], [[Vieira 2026#^c16]]). The Rdl and Dα7 sites are read as null-side inhibition and centre excitation ([[Fendl 2020#^c31]], [[Fendl 2020#^c32]]), and Mi9 inhibits T4 through glutamate ([[Fendl 2020#^c28]], [[Hoeller 2026#^c18]]). [[Lappalainen 2024#^c76]] gives T4c central depolarising and dorsal hyperpolarising input. LPi is proposed to give opponency ([[Matsliah 2024#^c25]]).
- **Models.** [[Borst 2025#^c05]], [[Borst 2025#^c06]] split the matrix into non-negative excitatory and inhibitory parts. [[Correig 2026#^c17]] learns the sign, and [[Correig 2026#^c18]] uses annotations only in supplementary runs. Signing by transmitter did not improve ON/OFF predictions ([[Hoeller 2026#^c25]], rule [[Hoeller 2026#^c27]]).

**Against the model's assumption:** the photoreceptor's output was measured as sign-inverting, which agrees with the rule, but the target cells hyperpolarise and depolarise about a resting level ([[Zheng 2006#^c05]], [[Clark 2011#^c02]]), so a silent unit does not show it. **For it:** glutamate from L1 is inhibitory in this reading ([[Matulis 2020#^c37]]).

## In the project

- A connection takes its sign from the predicted transmitter of the sending neuron. The published rule: [policy.rs:203](../../crates/drosophila-core/src/data/policy.rs#L203) `glutamate: Effect::Inhibitory,` and [policy.rs:208](../../crates/drosophila-core/src/data/policy.rs#L208) `unknown: Effect::Excitatory,`
- A sign can be given to one cell type ([policy.rs:209](../../crates/drosophila-core/src/data/policy.rs#L209) `by_type: BTreeMap::new(),`) and, in an experiment, to any group of neurons or to the connections from one group to another ([[bench]]). It cannot be read from the receiving cell's receptors: no table of them is in the project.
- [[sign policy explained]]; [[limitations#^A3|limitation A3]], [[limitations#^B5|limitation B5]]; hypotheses H1 and H3 of [[saturation]]; [[Q031 where glutamate excites|Q031]], [[Q012 lln1 bc sign|Q012]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c09|c09]] *model*. A connection's weight is the number of synapses from one neuron to the other, multiplied by -1 if the sending neuron is predicted GABAergic or glutamatergic.
- [[An 2026#^c22|c22]] *model*. In the noisy model the bitter suppression of the sugar response weakens step by step as weak edges are removed: the suppression index goes from 0.83 in the full model to 0.91, 0.72, 0.40 and -0.61 after removing edges of up to 2, 5, 10 and 31 synapses, where bitter then raises the output.
- [[An 2026#^c23|c23]] *model*. Without noise the same suppression index holds at 0.96, 0.87 and 0.93 after removing edges of up to 2, 5 and 10 synapses (0.96 in the full model).
- [[An 2026#^c25|c25]] *model*. Grooming pathway specificity (aBN1 rate for JON-CE minus for JON-F) collapses when weak edges are removed because the JON-F pathway, silent in the full model (0.33 Hz), is disinhibited.
- [[An 2026#^c28|c28]] *anatomy*. The synapses from the intermediates of the JON-F pathway onto aBN1 are 222 excitatory and 671 inhibitory, and the 671 are spread over 78 connections.
- [[An 2026#^c29|c29]] *model*. Of the model's connections 40% are inhibitory by the sign rule, and the median share of inhibition in a neuron's input is 0.44 to 0.46.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c22|c22]] *observation*. Passive extension of the tibia caused excitatory postsynaptic potentials in all three flexor motor neurons, largest in slow and smallest in fast motor neurons.
- [[Azevedo 2020#^c26|c26]] *observation*. Fast and slow motor neurons hyperpolarised slightly at the onset of flexion, while intermediate neurons depolarised once the flexion event ended.
- [[Azevedo 2020#^c27|c27]] *observation*. Occasionally the sign of the proprioceptive PSP reversed: extension, usually exciting, produced an inhibitory PSP, typically when the fly was actively moving as the stimulus came.
- [[Azevedo 2020#^c28|c28]] *measurement*. A recording from a motor neuron in the R81A06-Gal4 line rested at −67 mV; passive flexion hyperpolarised it and extension caused an 8 mV EPSP.
- [[Azevedo 2020#^c33|c33]] *observation*. The authors find no GABAergic axons in the fly leg: a Gad1-Gal4 line for GABAergic neurons does not label any axons there, so the motor neurons do not inhibit the leg muscles directly.

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c13|c13]] *measurement*. The linear temporal filter of Mi1 and Tm3 has a large positive lobe, which keeps the sign of the contrast, and a shallow negative lobe.
- [[Behnia 2014#^c14|c14]] *measurement*. The linear temporal filter of Tm1 and Tm2 has a large negative lobe, which inverts the sign of the contrast, and a shallow positive lobe.
- [[Behnia 2014#^c39|c39]] *interpretation*. If Mi1 is delayed relative to Tm3, direction selectivity in T4 could arise by combining the two with opposite signs onto T4, one inhibitory and one excitatory.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c04|c04]] *model*. The element of the weight matrix is a signed synaptic strength from one neuron to another.
- [[Beiran 2025#^c05|c05]] *model*. In the adult fly central-complex teacher, the sign of each connection is given by the transmitter predicted for the sending neuron in the hemibrain connectome.
- [[Beiran 2025#^c07|c07]] *model*. The central-complex teacher has 153 neurons of four types: E-PG, P-EN and P-EG taken as excitatory ("putatively") and Delta7 taken as inhibitory ("putatively").
- [[Beiran 2025#^c09|c09]] *model*. In the larval fly premotor-motor teacher, weights come from existing synapses, signed by transmitter identity where it is known, and normalised by the percent of input received by the receiving neuron.
- [[Beiran 2025#^c12|c12]] *model*. In the synthetic teacher (300 neurons) 70 percent of neurons are made excitatory and the rest inhibitory, and each neuron's outgoing weights are held to that sign after every training step.
- [[Beiran 2025#^c27|c27]] *interpretation*. A connectome gives the structure, the transmitter identities and a count-based or volume-based strength, but leaves unset the neuromodulatory environment, electrical synapses and the properties of single neurons and synapses.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c25|c25]] *model*. The flow analysis does not consider the sign of interactions: neurotransmitter predictions were not used in it.
- [[Berg 2026#^c26|c26]] *model*. The transmitter ground truth maps cell types to ten transmitters (acetylcholine, dopamine, GABA, glutamate, glycine, histamine, nitric oxide, octopamine, serotonin, tyramine); the classifier was trained for seven of them.
- [[Berg 2026#^c27|c27]] *model*. Cell types with evidence of cotransmission, or with both positive and negative evidence for one transmitter, were removed from the transmitter training data.
- [[Berg 2026#^c28|c28]] *model*. The transmitter classifier outputs a score for each transmitter that sums to 1 and is akin to a probability, and the highest score is the predicted transmitter.
- [[Berg 2026#^c29|c29]] *model*. The transmitter of a presynapse is predicted by an image classifier (a ResNet50) from a region of interest centred on its T-bar.
- [[Berg 2026#^c30|c30]] *model*. The transmitter ground truth was split 80% for training and 20% for validation, by neurons, stratified by class and checked at the level of synapses.
- [[Berg 2026#^c31|c31]] *model*. For a neuron, the transmitter recorded is the most frequent prediction among its presynapses; neurons or fragments with fewer than 50 presynaptic sites, or a confidence below 0.5, are recorded as unclear.
- [[Berg 2026#^c32|c32]] *model*. For a cell type, the transmitter recorded is the most frequent prediction among all its neurons' presynapses; types with fewer than 100 presynapses, or a confidence below 0.5, are recorded as unclear.
- [[Berg 2026#^c33|c33]] *model*. A segment's confidence for its predicted transmitter is the mean of the confusion scores of its presynapses, each taken from the synapse-level confusion matrix.
- [[Berg 2026#^c34|c34]] *model*. The recommended transmitter property (consensusNt) is the cell-type prediction, overridden by experimental ground truth for the cell type where it exists, and with all octopamine and serotonin results set to unclear for want of validation data.
- [[Berg 2026#^c35|c35]] *measurement*. On a held-out set of neurons, the transmitter prediction for a neuron (predictedNt) was right for 99.6% of acetylcholine neurons, 94.1% of GABA neurons, 98.9% of glutamate neurons, 99.5% of histamine neurons and for all of the 19 dopamine, 3 octopamine and 2 serotonin neurons.
- [[Berg 2026#^c36|c36]] *observation*. Feedforward connections between superclasses have predominantly excitatory transmitter compositions, while feedback connections (for example central brain to optic lobes) are more inhibitory.
- [[Berg 2026#^c37|c37]] *interpretation*. The cell type vPN1 is strongly predicted to be GABAergic, which is taken to mean it cannot directly excite pC1, though it is reported to appear to excite them; a disinhibitory route (vPN1 inhibits a male-specific mAL, which inhibits pC1) is proposed.
- [[Berg 2026#^c38|c38]] *interpretation*. Wiring downstream of visual projection neurons includes sign inversion by male-specific inhibitory interneurons, for example VES200m.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c05|c05]] *model*. Connection strength is the number of synapses and its sign is that of the presynaptic cell's transmitter and the postsynaptic receptor; the same rule gives the connections between neighbouring columns.
- [[Borst 2025#^c06|c06]] *model*. The connectivity matrix was split into an excitatory and an inhibitory matrix with non-negative entries, and a neuron's total excitatory and inhibitory conductance is the sum over its inputs weighted by synaptic strength.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c10|c10]] *interpretation*. The three command-like neurons are predicted cholinergic from electron microscopy, and the authors take them therefore probably to excite their downstream descending neurons.
- [[Braun 2024#^c11|c11]] *model*. The sign of a connection in the authors' network analysis is excitatory for the transmitter acetylcholine and inhibitory for GABA.
- [[Braun 2024#^c12|c12]] *interpretation*. Whether glutamate excites or inhibits is unclear, because it depends on the receptor subtype, which is unknown for most connections.
- [[Braun 2024#^c13|c13]] *model*. In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity.
- [[Braun 2024#^c14|c14]] *model*. Between a pair of neurons the synapses of both directions are added, as positive numbers for excitatory and negative for inhibitory, and the number of synapses between two clusters is divided by the number of neurons in the receiving cluster.
- [[Braun 2024#^c16|c16]] *model*. The transmitter of a connection from one neuron to another is the one chosen by a majority vote over the synapses.
- [[Braun 2024#^c17|c17]] *anatomy*. Among the descending neurons downstream of the command-like neurons there is strong recurrent connectivity, including some inhibition.
- [[Braun 2024#^c18|c18]] *anatomy*. Within clusters of descending neurons found by the Louvain method, connections are predominantly excitatory, and between clusters they are dominated by inhibition.
- [[Braun 2024#^c19|c19]] *anatomy*. Four "web" descending neurons of cluster 2 (take-off and landing) inhibit large numbers of descending neurons of cluster 3 (walking): 96, 86, 45 and 41.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c04|c04]] *observation*. Across all neurons of the nerve cord, acetylcholine is the commonest fast transmitter, then GABA, then glutamate; this agrees with the transmitters predicted for the connectome.
- [[Cachero 2026#^c07|c07]] *interpretation*. Transmitter identity is not tied to Notch status across the nerve cord: Notch-ON hemilineages can be inhibitory and Notch-OFF ones excitatory, it depends on the lineage, and in lineage 06 both hemilineages are GABAergic.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c04|c04]] *anatomy*. The large majority of local neurons are GABAergic; a few are cholinergic, and a larger minority are neither GABAergic nor cholinergic by anti-GABA and anti-ChAT staining.
- [[Chou 2010#^c05|c05]] *anatomy*. Some local neurons are dopaminergic and a large number, mostly ventral, are glutamatergic, by staining for tyrosine hydroxylase and for the vesicular glutamate transporter.
- [[Chou 2010#^c08|c08]] *measurement*. Line5 (about 56 local neurons) has per antennal lobe 42 ± 10 GABA-positive cells, 2 ± 3 GABA-negative and Cha-positive cells, and 14 ± 9 negative for both (10 lobes).
- [[Chou 2010#^c09|c09]] *measurement*. Line10 (about 103 mostly bilateral local neurons) has per antennal lobe 54 ± 13 GABA-positive cells, 1 ± 1 GABA-negative and Cha-positive, and 33 ± 6 negative for both (6 lobes).
- [[Chou 2010#^c11|c11]] *observation*. The cells that are GABA-negative and Cha-positive among the cells labelled by GH298 (Line4) were excluded from its count of local neurons because they are projection neurons by single-cell clone analysis.
- [[Chou 2010#^c12|c12]] *observation*. Most krasavietz-Gal4 (Line9) local neurons are GABA-positive, in disagreement with an earlier report of 39 percent, and the same counts were got in two laboratories.
- [[Chou 2010#^c13|c13]] *anatomy*. Ipsilaterally projecting local neurons fall into five broad shapes by how much of the lobe they fill: the whole lobe, all but a few glomeruli, a continuous region, discontinuous or patchy regions, and one to three glomeruli; bilaterally projecting ones have heterogeneous ipsilateral and contralateral patterns.

### [[Clark 2011]]

Drosophila melanogaster, sex and age not stated. Tethered flies walking on an air-suspended ball (turning), at 34 °C; two-photon imaging of the calcium indicator TN-XXL in L1 and L2 axon terminals in the medulla, with stimuli at 575 nm. Genetic silencing of L1 or L2 with shibire-ts. Plus a numerical model of an array of Hassenstein-Reichardt correlators.

- [[Clark 2011#^c02|c02]] *observation*. In the L1 terminal in medulla layer M1, calcium rises in dark periods and falls in light periods of alternating full-field light and dark epochs, the same sign as the L2 terminal.
- [[Clark 2011#^c11|c11]] *observation*. Under a full-field random intensity stimulus (standard deviation 35 percent contrast about a mean, 200 ms correlation time), bright periods lowered calcium and dim periods raised it, in L1 and L2 terminals.
- [[Clark 2011#^c17|c17]] *interpretation*. Increases in contrast lowering calcium in both L1 terminals and the L2 terminal is consistent with a sign-inverting, histamine-gated chloride channel at the photoreceptor synapse onto L1 and L2.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c17|c17]] *model*. Each synaptic gain is the hyperbolic tangent of a learned parameter, so the effective weight lies between minus one and one times the synapse count, and a synapse can become excitatory or inhibitory during learning.
- [[Correig 2026#^c18|c18]] *model*. In an alternative configuration the sign of each connection is taken from the transmitter annotations of FlyWire, with gains kept between 0 and 1; this was explored in supplementary experiments and not used in the main analyses.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c23|c23]] *observation*. Histamine is an inhibitory transmitter: it opens histamine-gated chloride channels encoded by ort or hisCl1.
- [[Currier 2023#^c24|c24]] *anatomy*. Ort is found in most postsynaptic targets of photoreceptors; HisCl1 only in lamina glia and R7/R8.
- [[Currier 2023#^c27|c27]] *observation*. R7 and R8 have reciprocal inhibitory connections within an ommatidium that create colour opponency, and the opponent interactions extend between neighbouring ommatidia through Dm9.
- [[Currier 2023#^c42|c42]] *observation*. L1 to L3 receive inhibitory histaminergic input from R1 to R6 and respond with graded potentials: they hyperpolarise to a light increment and depolarise to a light decrement.
- [[Currier 2023#^c45|c45]] *observation*. Table 1 gives the sign of the response to ON and OFF stimuli, time course and transmitter of L1 to L5: L1 to L4 hyperpolarise to ON and depolarise to OFF, L5 the reverse; transmitters are glutamate for L1 and acetylcholine for L2 to L5.
- [[Currier 2023#^c71|c71]] *observation*. Table 2 lists, for the ON-pathway medulla cells, the temporal class, selectivity, transmitter and where the output lands on T4: Mi1 ACh, centre; Mi4 GABA, trailing edge; Mi9 glutamate, leading edge; Tm3 ACh, centre; CT1 (medulla) GABA, trailing edge.
- [[Currier 2023#^c72|c72]] *observation*. Table 2 lists, for the OFF-pathway medulla cells: Tm1 ACh, centre; Tm2 ACh, centre; Tm4 ACh, centre; Tm9 ACh, leading edge; CT1 (lobula) GABA, trailing edge, all feeding T5.
- [[Currier 2023#^c83|c83]] *interpretation*. Silencing Mi4 or Mi9 raised behavioural responses to ON motion in some conditions, which suggests that they give inhibitory input.
- [[Currier 2023#^c96|c96]] *observation*. Blocking synaptic transmission in T4 and T5 reduces both the excitatory preferred-direction and the inhibitory null-direction responses of lobula plate tangential cells, with ON or OFF specificity according to whether T4 or T5 was blocked.
- [[Currier 2023#^c97|c97]] *anatomy*. Lobula plate tangential cells pool inputs from hundreds of T4 and T5 cells, and also receive inhibition from Lpi cells, which take input from T4 and T5 of the opposite preferred direction, giving motion opponency.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c08|c08]] *interpretation*. RRN is predicted from the neurotransmitter classification of the connectome to be cholinergic, which the authors take to mean it excites its targets.
- [[Dallmann 2026#^c13|c13]] *model*. In that analysis GABAergic and glutamatergic neurons were given negative weights, on the ground that they are frequently inhibitory in Drosophila, and neurons whose transmitter prediction was unreliable were given weight zero.
- [[Dallmann 2026#^c14|c14]] *observation*. The descending neurons predicted to receive the most net excitation were the same whether glutamatergic intermediate neurons were taken as inhibitory or as excitatory.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c29|c29]] *interpretation*. The 6 mV higher resting potential in the mutant is explained by lack of inhibitory histaminergic input to lamina monopolar cells and amacrine cells, which depolarises these cells tonically, in darkness and in light, and so raises the excitatory load on R1-R6.
- [[Dau 2016#^c30|c30]] *interpretation*. Histamine feedforward from the photoreceptor is sign-inverting and hyperpolarising for the lamina cell it reaches.
- [[Dau 2016#^c31|c31]] *interpretation*. The major interneuron feedback to photoreceptors cannot be inhibitory: missing inhibitory feedback would increase modulation in the mutant's output, but the opposite is seen.
- [[Dau 2016#^c34|c34]] *interpretation*. The mutant is effectively blind because neurotransmission from its photoreceptors to the lamina interneurons is missing, though its photoreceptors may sample light normally; no other transmitter or gap-junction route was found in the ERG or the flight test.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c06|c06]] *observation*. Optic lobe cell types that receive input from the R7 and R8 photoreceptors are identified by expression of the histamine receptor gene *ort*.
- [[Davie 2018#^c11|c11]] *interpretation*. The large unannotated clusters may be "generic" neurons that are specialized by transmitter type and not by a further function.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c01|c01]] *observation*. Of 250 libraries, 203 passed the quality bar and are used: at least two replicates for each of 100 drivers, covering 67 cell types (53 visual system, 7 mushroom body, 5 central complex, 2 muscle), 6 broader populations (ChAT, Gad1, VGlut, Kdm2, Crz, NPF) and 2 dissected tissues.
- [[Davis 2020#^c02|c02]] *definition*. Expression of a gene is described as a mixture of two log-normal distributions, an "off" and an "on" state, fitted for each gene over all the profiled cell types; the article calls this a simplifying assumption.
- [[Davis 2020#^c03|c03]] *definition*. A gene is called on where the probability of expression is at least 0.8 and off where it is at most 0.2; between the two the call is ambiguous.
- [[Davis 2020#^c04|c04]] *definition*. Only protein-coding genes with at least 10 TPM in at least one sample were modelled: 12,377 of 13,931 coding genes.
- [[Davis 2020#^c05|c05]] *measurement*. Calls from replicate libraries of the same driver agree: the median concordance is 95%.
- [[Davis 2020#^c06|c06]] *measurement*. Against FlyBase's curated protein expression (197 gene and cell pairs, 193 positive and 4 negative, 22 cells, 69 genes), the calls agreed in 93% of pairs: 183 matched and 14 did not, all 14 from six genes, and none of the negative points disagreed.
- [[Davis 2020#^c07|c07]] *interpretation*. Most of the benchmark's disagreements lie where the transcript level is near the boundary between the off and on components, which the authors say calls for care.
- [[Davis 2020#^c08|c08]] *measurement*. For the transcription factor fkh, called on in 14 cell types over a 35-fold range of abundance (60 to 2,103 TPM), the protein was found in all but one of 28 cell types visualised that the calls expected; the one miss, Tm4, had 60 TPM, while Dm9 at 61 TPM had detectable protein.
- [[Davis 2020#^c09|c09]] *measurement*. For the transcription factor Ets65A, two of 11 cells tested disagreed with the call: protein was not detected in Tm20 (70 TPM) and epithelial glia (161 TPM) and was weakly detected in Dm3 (77 TPM).
- [[Davis 2020#^c10|c10]] *observation*. Transcript carried over from other cells shows up in cells that do not make it: the primary rhodopsin ninaE reached 2,702 TPM in a mushroom body cell type, yet the model called it on only in R1-6 photoreceptors.
- [[Davis 2020#^c11|c11]] *observation*. Imperfections of the driver lines give false positives. Tm20 and Dm1 group together in the expression tree because of shared pigment cell contamination in their drivers, from genes (lz, Pdh, bw) found only in these two lines.
- [[Davis 2020#^c12|c12]] *observation*. Male and female expression profiles were not very different, so flies were not sorted by sex for the libraries.
- [[Davis 2020#^c25|c25]] *observation*. Histamine-gated chloride channel genes are selective among R8's targets. L1, Tm20 and Dm9 express ort. HisCl1 transcripts were found in the R7 and R8 driver lines. No evidence of ort or HisCl1 was found in Mi4, Mi1 and Mi15.
- [[Davis 2020#^c29|c29]] *observation*. Neurotransmitter receptors are in general broadly expressed, so that each cell type can detect several transmitters; nearly all cells expressed receptors for acetylcholine, GABA and glutamate, and with the exception of histamine most cells express receptors or subunits for nearly all transmitters.
- [[Davis 2020#^c31|c31]] *observation*. The glutamate-gated chloride channel GluClα, thought to be the main mediator of inhibitory glutamatergic transmission in flies, is expressed in most but not all of the cell types profiled.
- [[Davis 2020#^c33|c33]] *observation*. The transcripts predict that GluClα is absent from some cell types, including photoreceptors, and strongly expressed in epithelial glia.
- [[Davis 2020#^c36|c36]] *interpretation*. Dm9 is predicted to lack GluClα, so that glutamatergic input to Dm9 from Dm8 may be excitatory; Dm9 and Lai are both glutamatergic and express the histamine receptor ort.
- [[Davis 2020#^c37|c37]] *interpretation*. The same glutamate released by Lai is predicted to have very different effects on different targets, because of the receptors they carry; glutamate may be inhibitory or excitatory depending on them.
- [[Davis 2020#^c38|c38]] *observation*. The inputs to T5 (Tm1, Tm2, Tm4, Tm9) are all cholinergic, whereas the inputs to T4 are a mixture of GABAergic (C3, Mi4), cholinergic (Mi1, Tm3) and glutamatergic (Mi9) cell types, which the authors take to suggest different input signs.
- [[Davis 2020#^c39|c39]] *observation*. The GABA-A subunits Rdl and Lcch3 were expressed in nearly all neurons of the dataset, whereas Grd and the predicted subunit CG8916 were expressed in a minority of cell types.
- [[Davis 2020#^c40|c40]] *observation*. Photoreceptor neurons expressed none of the four GABA-A transcripts (Rdl, Lcch3, Grd, CG8916); lamina monopolar cells L1 and L2 were the only other neurons without significant Rdl, and both express Grd, Lcch3 and CG8916.
- [[Davis 2020#^c41|c41]] *observation*. In some other neurons, for example Dm8 and Mi4, Rdl and Grd were detected together.
- [[Davis 2020#^c42|c42]] *interpretation*. The authors suggest that some or all GABA-A receptors in L1 and L2 may be cation channels and not chloride channels, so that GABA could depolarise them; this rests on in vitro subunit findings of other studies and is not tested.
- [[Davis 2020#^c43|c43]] *anatomy*. The main GABAergic inputs to L1 and L2 are the neurons C2 and C3, by synapse counts and the article's transmitter calls.
- [[Davis 2020#^c44|c44]] *anatomy*. At single synapses of the reconstructed C2 cell in the medulla, postsynaptic cells with different GABA-A subunit profiles (Rdl and Grd) are found at the same synapse.
- [[Davis 2020#^c45|c45]] *definition*. To map receptor expression onto synapses, a receptor gene was called on in a target cell type at p(on) of at least 0.8 and off at anything below that; target cell types not profiled were scored as unknown.
- [[Davis 2020#^c46|c46]] *definition*. Cell types are named by the anatomy of the cells a driver labels, confirmed by layer pattern and single-cell labelling; a driver may label a group of related types, and some of the 67 types are strictly groups.
- [[Davis 2020#^c47|c47]] *observation*. Matched against single cell clusters of the optic lobe and the whole brain, few of the article's cell type profiles have a one-to-one cluster (T1, Tm1, Dm8, Dm9, Pm3); several match one cluster together (R1-6, R7, R8 subtypes in cluster 53; L1 to L5 in cluster 20; Lawf1 and Lawf2; T4 and T5), and others have none (Dm4, Dm11, Mi4, Tm2, Tm20, LPLC1).
- [[Davis 2020#^c56|c56]] *interpretation*. Dm9 is predicted to receive hyperpolarising input from R7 and R8 through the histamine receptor ort, and excitatory input from L3 and Dm8.
- [[Davis 2020#^c58|c58]] *interpretation*. L1 cells are taken to hyperpolarise to an increase in luminance, because histamine from the photoreceptors opens ort chloride channels.
- [[Davis 2020#^c59|c59]] *interpretation*. The reduced glutamate secretion that follows is thought to depolarise L1 targets such as Mi1, through closing of GluClα channels.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c01|c01]] *measurement*. A network trained to predict six transmitters from electron micrographs of presynaptic sites reaches 87% accuracy for individual synapses, 94% for neurons and 91% for known cell types across the FlyWire brain.
- [[Eckstein 2024#^c02|c02]] *measurement*. Per-synapse accuracy on held-out neurons is 87% on FAFB and 78% on HemiBrain; per-neuron accuracy, by majority vote for neurons with over 30 test presynapses, is 94% on FAFB-Catmaid and 91% on HemiBrain.
- [[Eckstein 2024#^c03|c03]] *measurement*. Known cholinergic, glutamatergic, GABAergic, dopaminergic and octopaminergic cell types were predicted correctly in 85% to 100% of cases, in both FlyWire and HemiBrain.
- [[Eckstein 2024#^c04|c04]] *measurement*. Serotonin was the least reliable prediction: 33% of known cell types correct in FlyWire and 38% in HemiBrain.
- [[Eckstein 2024#^c05|c05]] *observation*. Of 5,700 optic-lobe neurons from known glutamatergic types (L1, Dm1, Dm3, Dm4, Dm11, Dm12), only 61% were predicted glutamate and 30% GABA, though all were put in a putative inhibitory class; only 3% of Dm9 neurons were predicted glutamate.
- [[Eckstein 2024#^c06|c06]] *observation*. Glutamate and GABA are the classifier's most common confusion, and the HemiBrain network is more likely than the FAFB one to call glutamate GABA.
- [[Eckstein 2024#^c07|c07]] *observation*. Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence.
- [[Eckstein 2024#^c08|c08]] *observation*. About 20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic.
- [[Eckstein 2024#^c09|c09]] *observation*. 114 photoreceptor neurons R1-8, which may express histamine and possibly acetylcholine, are predicted octopamine in FlyWire.
- [[Eckstein 2024#^c10|c10]] *observation*. Neurons that use a transmitter outside the six are given one of the six: glycinergic neurons were mostly predicted acetylcholine, and several peptidergic classes were mostly predicted GABA, octopamine, acetylcholine, serotonin or glutamate, with mean confidence 0.3 to 0.7.
- [[Eckstein 2024#^c11|c11]] *measurement*. Of 2,626 cell types matched between FAFB-FlyWire and HemiBrain, 95% agree in their neuron-level transmitter prediction.
- [[Eckstein 2024#^c12|c12]] *measurement*. Between matched right and left hemisphere neurons of FAFB-FlyWire, 2.5% (40) of neuron-level predictions disagree; between FAFB-FlyWire and HemiBrain 7.7% (94) disagree.
- [[Eckstein 2024#^c13|c13]] *measurement*. Of cell types with more than one member per hemisphere in HemiBrain, 14% did not have the same prediction for every member.
- [[Eckstein 2024#^c14|c14]] *observation*. Of 183 secondary hemilineages per hemisphere in FlyWire, 163 were predicted to express a single fast transmitter, 19 two and 3 three, and 88% were strongly biased toward one transmitter.
- [[Eckstein 2024#^c15|c15]] *model*. Every neuron is assumed to use a single transmitter (Dale's law) and is labelled with it; a neuron is called uncertain if its top two synapse-level predictions differ by under 10%.
- [[Eckstein 2024#^c16|c16]] *interpretation*. Acetylcholine, glutamate and GABA are taken as mutually exclusive in a neuron, but co-transmission of monoamines and of neuropeptides with them is expected to be common.
- [[Eckstein 2024#^c18|c18]] *observation*. Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type.
- [[Eckstein 2024#^c19|c19]] *observation*. The hemilineage ALv2 of antennal lobe local neurons was predicted to contain 133 glutamatergic neurons and 28 potentially cholinergic ones, and one GABAergic neuron on each side.
- [[Eckstein 2024#^c20|c20]] *interpretation*. Between 18% and 27% of antennal lobe local neurons may be cholinergic, which the authors take to mean lateral excitation is more prominent in the antennal lobe than thought.
- [[Eckstein 2024#^c21|c21]] *observation*. Most neurons in the central brain were predicted cholinergic, with smaller fractions glutamatergic and GABAergic; putative excitatory neurons predominate.
- [[Eckstein 2024#^c22|c22]] *measurement*. About 80% of central brain neurons express RNA for GluClAlpha and for at least one excitatory ionotropic glutamate receptor, by the authors' calculation from single-cell RNA sequencing.
- [[Eckstein 2024#^c23|c23]] *interpretation*. In the fly glutamate can excite or inhibit, whereas acetylcholine excites and GABA inhibits; the sign of a glutamatergic connection may depend on the position and ratio of receptors at the receiving site.
- [[Eckstein 2024#^c24|c24]] *interpretation*. Glutamate may be used for specific long-range feedforward inhibition and GABA for local divisive inhibition.
- [[Eckstein 2024#^c25|c25]] *interpretation*. In the early olfactory system a greater share of neurons is GABAergic, with glutamatergic neurons rising later, so neurons in deeper layers are likely to be inhibited by glutamate.
- [[Eckstein 2024#^c26|c26]] *interpretation*. In a circuit from the mushroom body output neuron MBON26 to the descending neuron DNa03 through the predicted glutamatergic LAL051, the authors suspect that glutamate excites DNa03 and inhibits MBON26, so that glutamate both excites and inhibits in one circuit.
- [[Eckstein 2024#^c27|c27]] *observation*. In the fan-shaped body, row-wise tangential input is about 84% glutamatergic, and almost all column-wise input, intrinsic and output types are predicted cholinergic (about 87%, 88% and 96%); the authors report no inhibitory local neurons in the structure.
- [[Eckstein 2024#^c28|c28]] *observation*. In the HemiBrain, 30% of hDelta neurons of the fan-shaped body were predicted cholinergic and 45% dopaminergic, and 40% of vDelta neurons glutamatergic and 35% dopaminergic, while in FlyWire they come out 83% and 85% cholinergic.
- [[Eckstein 2024#^c32|c32]] *observation*. Cholinergic neurons often have large inhibitory inputs onto their axons (median excitation-inhibition balance of -0.16), while GABAergic neurons receive more excitatory than inhibitory drive onto their dendrites compared with cholinergic neurons.
- [[Eckstein 2024#^c33|c33]] *definition*. Excitation-inhibition balance is defined as the proportion of excitatory (acetylcholine) input minus the proportion of inhibitory (GABA, glutamate) input.
- [[Eckstein 2024#^c35|c35]] *measurement*. Of the synaptic budget, axo-dendritic connections take 55% in FlyWire and 48% in HemiBrain, axo-axonic 22% and 20%, and dendro-dendritic 19% and 21%; putative inhibitory connections are two-thirds of the axo-axonic sub-budget.
- [[Eckstein 2024#^c36|c36]] *model*. All presynapses of a ground-truth neuron were assumed to use the one small-molecule transmitter reported for the cell type in the literature.
- [[Eckstein 2024#^c37|c37]] *model*. A neuron's transmitter was taken as the most common synapse-level prediction among its presynapses; confidence is the mean over presynapses of the confusion-matrix value of the winning transmitter for each presynapse's prediction.
- [[Eckstein 2024#^c38|c38]] *interpretation*. For conservative use, a neuron-level confidence threshold of about 0.62 for FlyWire and 0.53 for HemiBrain is suggested, one standard deviation below the mean among concurring matches.
- [[Eckstein 2024#^c41|c41]] *interpretation*. Simulating connectomes at whole-nervous-system scale may be possible with these predictions, but adding postsynaptic receptor expression can make brain models more accurate.
- [[Eckstein 2024#^c42|c42]] *interpretation*. Before connection signs are accurate, the authors list as outstanding the transmitter mispredictions, other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic co-transmission, postsynaptic receptor expression and gap junctions.
- [[Eckstein 2024#^c43|c43]] *interpretation*. Beyond the fast transmitters, the synaptic budget spent on axo-axonic connections and the skew of excitation to inhibition on axons suggest different circuit logic around axons and dendrites.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c01|c01]] *observation*. GluClα, the glutamate-gated chloride channel subunit, is found in the dendrites of T4 neurons in the medulla, as discrete puncta, when a tagged copy is expressed in T4/T5.
- [[Fendl 2020#^c02|c02]] *observation*. T5 neurons have no GluClα in their dendrites in the lobula.
- [[Fendl 2020#^c03|c03]] *observation*. Both T4 and T5 neurons carry GluClα in their axon terminals in the lobula plate.
- [[Fendl 2020#^c10|c10]] *interpretation*. T4 is concluded to receive an inhibitory glutamatergic input from Mi9, through GluClα.
- [[Fendl 2020#^c11|c11]] *interpretation*. GluClα in T4 and T5 axon terminals is suggested to be a place where lobula plate intrinsic neurons (LPi) inhibit T4 and T5 presynaptically.
- [[Fendl 2020#^c12|c12]] *observation*. The GABA-A receptor subunit Rdl is found in the dendrites of both T4 and T5, and not in their axon terminals, when a tagged copy is expressed in T4/T5.
- [[Fendl 2020#^c13|c13]] *observation*. On single T4 and T5 dendrites Rdl is at the proximal base, mostly in strong clusters, and less in the central area and toward the tips.
- [[Fendl 2020#^c16|c16]] *interpretation*. T4 and T5 are concluded to receive GABAergic inhibition through Rdl on their dendrites.
- [[Fendl 2020#^c17|c17]] *observation*. The nicotinic subunit Dα7, expressed from a UAS line in T4/T5, is found in the dendrites of both T4 and T5 and not in their axon terminals.
- [[Fendl 2020#^c20|c20]] *interpretation*. T5 dendrites have about 60 cholinergic input synapses (from Tm9, at the distal tips) with no matching Dα7 puncta; they are suggested to act through other receptors, such as muscarinic ones.
- [[Fendl 2020#^c26|c26]] *interpretation*. RNA sequencing is judged not to settle which receptors a cell uses at which input: transcript and protein levels are not tied, and transcripts carry no place in the cell.
- [[Fendl 2020#^c27|c27]] *interpretation*. A receptor's place on a cell is said to be able to change which input is excited or inhibited, so that transcripts alone can mislead about the sign of a connection.
- [[Fendl 2020#^c28|c28]] *interpretation*. Mi9 is said to turn an OFF signal into an ON signal in T4 by an inhibitory glutamatergic synapse: Mi9, with an OFF-center receptive field, inverts the polarity from Mi9-OFF to T4-ON.
- [[Fendl 2020#^c31|c31]] *interpretation*. Rdl on the proximal base of T4 and T5 dendrites, on the null side, is said to be the synaptic basis of null direction suppression.
- [[Fendl 2020#^c32|c32]] *interpretation*. The Dα7 sites in the centre of T4 and T5 dendrites are taken to be the cholinergic input of the central, fast, excitatory arm of the motion detector model: from Mi1 and Tm3 for T4, and from Tm1, Tm2 and Tm4 for T5.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c10|c10]] *model*. The connections are stored as 25.6M neuron-pair connections, each with a signed 18-bit weight.

### [[Freifeld 2013]]

Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.

- [[Freifeld 2013#^c29|c29]] *observation*. GABA receptor antagonists enhanced L2's hyperpolarising responses to light increments and suppressed its depolarising responses to light decrements, for both a moving bright bar and a static dark bar.
- [[Freifeld 2013#^c31|c31]] *observation*. Without GABAergic circuit input, L2's depolarising responses to decrements are nearly eliminated.
- [[Freifeld 2013#^c32|c32]] *interpretation*. The GABAergic circuits are inferred to take a part in the OFF response of L2 beyond the histamine-gated chloride channel that carries the photoreceptor's output, by mediating responses to decrements and inhibiting those to increments.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c14|c14]] *definition*. A synapse's direction of transmission is read from the T-bar ribbon in the presynaptic element.
- [[Gao 2008#^c23|c23]] *observation*. Dm8 is likely glutamatergic: the driver combining ort with the vesicular glutamate transporter was expressed in Dm8, Tm5c and L1 neurons, and in glia-like medulla cells.
- [[Gao 2008#^c24|c24]] *observation*. L1 is glutamatergic and L2 is cholinergic, though both receive closely matched R1 to R6 input in the lamina.
- [[Gao 2008#^c25|c25]] *observation*. The ort driver intersected with the choline acetyltransferase driver was expressed in cholinergic Ort-expressing cells, which included L2, Tm2, Tm9 and Tm20.
- [[Gao 2008#^c27|c27]] *observation*. Among the Ort-expressing neurons of the medulla, many were cholinergic or glutamatergic, few GABAergic, and none serotonergic or dopaminergic.
- [[Gao 2008#^c33|c33]] *interpretation*. Tm9 and Tm5 may be colour-opponent cells that subtract the L3 luminance signal from the R7 or R8 chromatic signal.

### [[Garner 2024]]

Adult female D. melanogaster brain, FAFB electron-microscopy volume (FlyWire v783), both optic lobes (the left lamina is partly detached); calcium imaging of ER neurons in 7 to 9 day old females, blue 450 nm stimuli, 2-photon, head-fixed; no recording from a photoreceptor or an optic-lobe cell.

- [[Garner 2024#^c10|c10]] *anatomy*. MeTu3b neurons receive direct inhibitory input from ultraviolet-sensitive R7 photoreceptors and indirect input from blue/green-sensitive R8 cells through Mi15.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c14|c14]] *observation*. Unitary synaptic potentials from olfactory receptor neurons and action potentials have roughly comparable amplitudes in somatic recordings of projection neurons.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c01|c01]] *measurement*. Puffing glutamate on T4 dendrites hyperpolarised the cell by 3.72 ± 0.61 mV (mean ± s.e.m.), in a 100 ms pulse, in a living fly.
- [[Groschner 2022#^c02|c02]] *measurement*. The same glutamate puff lowered the input resistance of T4 by 25.27%, fully reversible, and repeated puffs switched the cell between high and low resistance.
- [[Groschner 2022#^c03|c03]] *measurement*. RNAi against the glutamate-gated chloride channel gene GluClα in T4 blocked the glutamate-gated whole-cell currents and abolished the effect of glutamate on membrane potential and input resistance, and left the cell's shape intact at the light-microscope level.
- [[Groschner 2022#^c07|c07]] *interpretation*. Glutamate is released persistently in the dark onto T4, which keeps GluClα channels open and holds the cell's membrane potential near the chloride equilibrium potential, so that excitation is curtailed unless the glutamatergic Mi9 neurons are switched off first.
    - supports [[Groschner 2022#^c04]]
    - supported by [[Groschner 2022#^c27]]
- [[Groschner 2022#^c18|c18]] *model*. The T4 membrane potential in the model is the sum over inputs of conductance times reversal potential, plus the leak, divided by the total conductance, with one reversal potential per transmitter (Glu, ACh, GABA).
- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.
- [[Groschner 2022#^c24|c24]] *model*. The passive single-compartment model reproduced the T4 voltage responses to all four edge stimuli (ON and OFF, two directions), and the authors found it did so rather faithfully.
- [[Groschner 2022#^c26|c26]] *model*. In a passive membrane two excitatory inputs combine sublinearly, while the coincidence of an excitatory input with the release from an inhibitory one will almost invariably combine supralinearly; the exception needs an excitatory reversal potential closer to the leak reversal than the inhibitory one.
- [[Groschner 2022#^c30|c30]] *interpretation*. Currents evoked in T4 by GABA showed inward rectification, which the authors suggest could be due to GABA-B receptors coupled to inwardly rectifying potassium channels.
- [[Groschner 2022#^c31|c31]] *model*. In the compartmental model the somatic reversal potential departed from the dendritic one for acetylcholine currents but not for glutamate or GABA currents.

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c11|c11]] *observation*. Hyperpolarising inputs appear only on the trailing side of the receptive field, most clearly for the longer flashes.
- [[Gruntman 2018#^c26|c26]] *model*. In the model the excitatory reversal potential is 0 mV, the inhibitory −70 mV and the resting potential −65 mV.
- [[Gruntman 2018#^c36|c36]] *model*. With all inhibitory conductance changes set to zero, the model's directional selectivity index is abolished at all speeds.
- [[Gruntman 2018#^c43|c43]] *interpretation*. The arrangement of cholinergic and GABAergic inputs on the T4 dendrite, as the authors read it from earlier anatomy, agrees with leading-side excitation and trailing-side inhibition measured here.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c06|c06]] *model*. The model's synapse file gives each postsynaptic site a neurotransmitter type and a synaptic strength, and the strength field is not used.
- [[Higuchi 2022#^c07|c07]] *model*. FlyCircuit was chosen as the source of neurons because it covers almost the whole brain and includes the neurotransmitters of the neurons.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c09|c09]] *measurement*. About 30% of R5 neurons were labelled by an antibody to GABA: 6.8 of 22.8 R5 neurons per brain.
- [[Ho 2022#^c10|c10]] *measurement*. About 30% of R5 neurons were labelled by a ChAT reporter: 6.4 of 20.4 R5 neurons per brain.
- [[Ho 2022#^c11|c11]] *observation*. No R5 neuron carried a reporter for the vesicular glutamate transporter, and no vGluT signal was seen in the ellipsoid body ring.
- [[Ho 2022#^c13|c13]] *observation*. Spikes in an R5 neuron evoke small depolarizations in a paired EPG neuron, and these were nearly abolished by the nicotinic acetylcholine receptor blocker mecamylamine (50 µM).
- [[Ho 2022#^c14|c14]] *interpretation*. The authors conclude that cholinergic signalling from R5 neurons produces the excitatory response in EPG neurons.

### [[Hoeller 2026]]

Connectome analysis, no recording. Male CNS connectome (male-cns:v1.0), right optic lobe, with the FlyWire female brain (v783b, left optic lobe) for one repeat. Eight visual-input cell types seeded a network model of information flow; its predictions were compared with published recordings (Table S2, not opened).

- [[Hoeller 2026#^c18|c18]] *model*. Mi9 is among the cell types predicted to be inhibitory, and it is almost purely feedforward.
- [[Hoeller 2026#^c25|c25]] *model*. Adding a negative sign for inhibitory neurons did not make the ON/OFF predictions more accurate than the unsigned ones.
- [[Hoeller 2026#^c26|c26]] *model*. In the signed propagation L1 was given a positive sign although its predicted transmitter is glutamate, because L1 is treated as the ON input.
- [[Hoeller 2026#^c27|c27]] *model*. The sign rule used in the signed version is GABA and glutamate minus one, acetylcholine plus one, any other or unknown transmitter plus one.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c18|c18]] *anatomy*. The flight motoneurons receive excitatory cholinergic input to their dendrites, shown by an activity-dependent split-GFP (GRASP) signal and earlier physiology.
- [[Hurkey 2023#^c21|c21]] *observation*. Knocking down GABA-A receptors or the glutamate-gated chloride channel in the motoneurons raises their firing rates and leaves the phase relationships similar.
- [[Hurkey 2023#^c25|c25]] *observation*. Electrical synapses between the flight motoneurons are weak, work in both directions and do not rectify.
- [[Hurkey 2023#^c35|c35]] *interpretation*. The authors conclude that weak electrical synapses desynchronize firing and stronger ones synchronize it.
- [[Hurkey 2023#^c36|c36]] *interpretation*. The authors conclude that an electrical synapse can reverse the sign of an input and desynchronize an ensemble.

### [[Ichinose 2017]]

A review, no new measurements. It reports mainly work on adult Drosophila dopamine neurons (calcium imaging in head-fixed flies, behaviour, some electrophysiology) and some work in rodents; the conditions are those of the studies it cites and are not given here.

- [[Ichinose 2017#^c05|c05]] *interpretation*. Dopamine's sign at a receiving cell is said to depend on the cell: the receptor DopR2 can be excitatory or inhibitory depending on cell type, probably by engaging different G proteins.
- [[Ichinose 2017#^c06|c06]] *observation*. The affinities of the four fly dopamine receptors have been measured in vitro in different cell lines and never compared directly, so the threshold at which each detects dopamine is not known.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c05|c05]] *observation*. In blowflies, a dark-adapted LMC (L3) responds to light with transient on and off polarisations that are inverted relative to the photoreceptor's: it hyperpolarises when the photoreceptor depolarises.
- [[Juusola 1995a#^c29|c29]] *observation*. In blowflies, the LMC signal, though inverted, mainly follows the photoreceptor signal with an amplification ratio.
- [[Juusola 1995a#^c36|c36]] *observation*. In blowflies, at the lowest background tested the slow LMC response follows the presynaptic signal at a phase of about 180°, so the signal is simply inverted with no further delay; at higher backgrounds the postsynaptic phase is reduced.
- [[Juusola 1995a#^c73|c73]] *interpretation*. In blowflies, because histamine binding needs several sites on one channel to be filled and the sites are always partially filled under tonic release, a small change in release opens or closes a large number of chloride channels, which amplifies the presynaptic signal.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c09|c09]] *model*. An excitatory and an inhibitory postsynaptic current are assumed to have the same magnitude and opposite sign.
- [[Kakaria 2017#^c13|c13]] *model*. In the starting configuration every class-to-class connection has a strength of 20 postsynaptic currents, chosen "rather arbitrarily", except the Pintr connections onto P-EN and P-EG, which have 15.
- [[Kakaria 2017#^c14|c14]] *model*. Every neuron is excitatory unless there is evidence otherwise; excitatory neurons give positive currents and inhibitory neurons negative currents.
- [[Kakaria 2017#^c15|c15]] *model*. The Pintr neurons are taken as inhibitory because they are glutamatergic and their connectivity resembles that of other inhibitory local neurons.
- [[Kakaria 2017#^c31|c31]] *model*. In bump-producing circuits found by random search, almost every connection class could have its sign reversed, except the Pintr onto P-EN and Pintr onto P-EG connections, which could be silenced but not made excitatory.

### [[Karuppudurai 2014]]

Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.

- [[Karuppudurai 2014#^c07|c07]] *observation*. Of all the diagnostic genes for known transmitters, only the vesicular glutamate transporter transcript was detected in isolated Dm8 and Tm5c cells.
- [[Karuppudurai 2014#^c09|c09]] *observation*. Tm5a and Tm5b stain for choline acetyltransferase and not for VGlut.
- [[Karuppudurai 2014#^c10|c10]] *interpretation*. Dm8 and Tm5c are concluded to be glutamatergic, and Tm5a and Tm5b cholinergic, from the presence of the transporter or the synthetic enzyme.
- [[Karuppudurai 2014#^c13|c13]] *interpretation*. Tm5c was found to express kainate-type receptors but not the glutamate-gated chloride channel GluClα or metabotropic receptors, and on that ground Tm5c is said to receive fast excitatory glutamate input from Dm8.
- [[Karuppudurai 2014#^c16|c16]] *interpretation*. Chloride ions are noted as a known modulator of kainate receptors, and the photoreceptor input to Tm5c acts through a chloride channel.
- [[Karuppudurai 2014#^c17|c17]] *observation*. Tm5c expresses the histamine-gated chloride channel Ort.
- [[Karuppudurai 2014#^c19|c19]] *observation*. Restoring Ort in Tm5c in ort mutant flies strengthens their preference for green light.
- [[Karuppudurai 2014#^c20|c20]] *interpretation*. Tm5c is said to receive inhibitory histamine input directly from R8, and both the direct R8 path and the indirect R7, Dm8, Tm5c path are said to give sign-inverting signals to Tm5c.
- [[Karuppudurai 2014#^c21|c21]] *interpretation*. Dm8 receives inhibitory histamine input from about 16 R7 photoreceptors and gives excitatory glutamate input to one Tm5c neuron, or at most a few.

### [[Kind 2021]]

Adult female Drosophila melanogaster, right optic lobe, FAFB serial-section electron microscopy volume (Zheng et al. 2018), manual reconstruction of seven seed columns (four central, three dorsal rim); light microscopy of split-GAL4 and rhodopsin-reporter lines for confirmation. Wiring only: no physiology, no voltages, no time courses.

- [[Kind 2021#^c40|c40]] *interpretation*. In central and dorsal rim columns the connection pattern between the inner photoreceptors of one ommatidium and with Dm9 is the same, which the authors read as lateral inhibition between the photoreceptors and gain modulation by Dm9 serving both colour and polarization.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c11|c11]] *model*. The sign of each cell-type connection was set from the transmitter and the receptors the receiving cell is known to express.
- [[Lappalainen 2024#^c12|c12]] *model*. The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing.
- [[Lappalainen 2024#^c13|c13]] *model*. The signs were mostly predicted from the transmitter markers of the cell types, mainly from cell-type-specific transcriptomic data; for some types, in a minority, no data existed and a plausible transmitter was guessed.
- [[Lappalainen 2024#^c14|c14]] *model*. In a few cases the predicted sign was changed on the basis of known patterns of neurotransmitter receptor expression.
- [[Lappalainen 2024#^c15|c15]] *model*. R8 photoreceptors are predicted to release both acetylcholine and histamine; their output is made depolarizing or hyperpolarizing according to whether the target cell type is known to express the histamine receptor gene ort, which encodes a histamine-gated chloride channel.
- [[Lappalainen 2024#^c16|c16]] *model*. Synapse counts and signs were held fixed during training; the scale factor was trained and kept non-negative.
- [[Lappalainen 2024#^c30|c30]] *model*. The median ensemble predicts the correct ON or OFF preference for all 32 cell types whose preference is known, and the best-performing single model gets 30 of the 32.
- [[Lappalainen 2024#^c32|c32]] *model*. The model gets the response of one cell type wrong: Tm4 is predicted to depolarize in the single-ommatidium flash test, which the authors call incorrect; the temporal response of every other tested cell type was correct.
- [[Lappalainen 2024#^c33|c33]] *model*. Models with random cell and synapse parameters but the full connectome predict preferred contrast well and direction selectivity poorly.
- [[Lappalainen 2024#^c34|c34]] *model*. Accurate preferred contrast needs the connection signs to be known; with the signs given it does not need the synapse counts or strengths to be known.
- [[Lappalainen 2024#^c76|c76]] *model*. In the model's best cluster T4c receives central depolarizing input from Mi1 and Tm3 and dorsal hyperpolarizing input from Mi4 and CT1(M10) for ON motion.

### [[Li 2016]]

Two Drosophila central-nervous-system ionotropic glutamate receptors (the kainate receptor DKaiR1D and the AMPA receptor DGluR1A) made in HEK293 cells and Xenopus oocytes; outside-out patches and two-electrode voltage clamp at -60 mV, temperature not stated; no fly neuron was recorded.

- [[Li 2016#^c22|c22]] *observation*. Every channel formed by the two fly receptors that worked was a cation channel opened by glutamate (inward current at -60 mV); no glutamate-gated chloride channel was among the six tried, and none was tested.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c03|c03]] *model*. The sign of a connection is the sign of the sending neuron, frozen from the predicted neurotransmitter, and only its magnitude is learned.
- [[Li 2026#^c04|c04]] *model*. About 0.6 of the model's neurons are excitatory.
- [[Li 2026#^c15|c15]] *model*. Weights start in a narrow peak and the fit spreads them over several orders of magnitude on both the excitatory and the inhibitory side.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c08|c08]] *interpretation*. The authors state that in the fly acetylcholine is excitatory and GABA is inhibitory, and take glutamate as inhibitory in their motif analysis; they write that glutamate "can be either excitatory or inhibitory".
- [[Lin 2024#^c09|c09]] *model*. Each neuron is assumed to release one transmitter (Dale's law), and the authors say there are known examples of cotransmission in the fly and that it is unclear how widespread it is.
- [[Lin 2024#^c11|c11]] *measurement*. The transmitter of each synapse was predicted from the electron-microscope images by a convolutional neural network with a per-synapse accuracy of 87 percent, among six transmitters: acetylcholine, GABA, glutamate, dopamine, octopamine and serotonin.
- [[Lin 2024#^c12|c12]] *model*. A neuron's transmitter is the most probable one after averaging the per-synapse predictions over all its outgoing synapses; the per-neuron accuracy is 94 percent.
- [[Lin 2024#^c13|c13]] *model*. A neuron's transmitter was called uncertain when the highest probability was below 0.2 and the gap to the second below 0.1.
- [[Lin 2024#^c14|c14]] *model*. About 1,600 Kenyon cells, whose transmitter is known to be acetylcholine, were given acetylcholine in place of the predictor's output, which was often wrong for them.
- [[Lin 2024#^c18|c18]] *anatomy*. The most common reciprocal pairing of transmitters is acetylcholine with GABA and the second is acetylcholine with glutamate; both pair an excitatory with an inhibitory neuron, and both occur more often than chance.
- [[Lin 2024#^c19|c19]] *anatomy*. Excitatory-excitatory (acetylcholine-acetylcholine) and inhibitory-inhibitory (GABA-GABA) reciprocal pairs are under-represented.
- [[Lin 2024#^c20|c20]] *observation*. The strengths (synapse counts) of the two connections in an acetylcholine-GABA or acetylcholine-glutamate reciprocal pair are only weakly correlated; those of acetylcholine-acetylcholine pairs are uncorrelated.
- [[Lin 2024#^c22|c22]] *anatomy*. Most unidirectional connections are predicted cholinergic, while reciprocal connections contain fewer cholinergic and more GABAergic edges.
- [[Lin 2024#^c26|c26]] *anatomy*. Feedforward loops are mostly cholinergic, and the most common composition is three cholinergic neurons; 3-unicycles contain more GABAergic and glutamatergic neurons, and the three most common compositions each have at least one inhibitory neuron.
- [[Lin 2024#^c27|c27]] *anatomy*. Internal connections within a neuropil are more likely than external ones to be inhibitory (GABAergic or glutamatergic); neurotransmitter composition differs between regions.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c18|c18]] *interpretation*. The glutamatergic local neurons were taken to be inhibitory, with GABA and glutamate named as the two main inhibitory transmitters of the brain; the authors did not test the sign of the glutamatergic neurons' output in this paper.
- [[Liu 2015#^c19|c19]] *observation*. Warm projection neurons hyperpolarise on cooling, and cooling also evokes a barrage of excitatory postsynaptic potentials riding on the hyperpolarised potential.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c31|c31]] *model*. The model's cholinergic synaptic reversal potential is set to −10 mV.
- [[Liu 2022#^c47|c47]] *interpretation*. The authors expect their predictions to apply to other cholinergic connections in the fly brain, and that synapses with other transmitters and receptors will meet different driving forces and conductance waveforms.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c17|c17]] *model*. The bias of each neuron was allowed to range from -10 to 10, and each connection weight from -20 to 20.

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c03|c03]] *observation*. The LMCs recorded had similar response properties, including dark resting potential, hyperpolarisation to light increments and response amplitudes, and were pooled.
- [[Mansour 2026#^c30|c30]] *model*. The feedback from the lamina to the photoreceptor is excitatory (depolarising) and, in the model, keeps the photoreceptors in a state of tonic readiness and balances the synaptic load.
- [[Mansour 2026#^c33|c33]] *model*. The photoreceptors release histamine in the model with a probability that follows their voltage and is tonic, that is, present all the time; the histamine opens chloride channels of the LMC and so hyperpolarises it.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c12|c12]] *interpretation*. L1 is placed in the ON channel although it is an OFF cell, because L1 is inhibitory (glutamatergic), so its effect on downstream cells is like that of an excitatory ON cell.
- [[Matsliah 2024#^c18|c18]] *anatomy*. Connections are predicted to be excitatory or inhibitory from the neurotransmitter predicted for the sending cell; most Dm types are predicted glutamatergic or GABAergic, all 14 Pm types GABAergic, and the existing Tm types generally cholinergic except three glutamatergic Tm5 types.
- [[Matsliah 2024#^c19|c19]] *anatomy*. Tm5c is glutamatergic and Tm5a and Tm5b cholinergic, by the molecular and morphological studies the authors correspond with.
- [[Matsliah 2024#^c25|c25]] *anatomy*. Three Y types and all Tlp types are predicted glutamatergic and reciprocally connected with T4/T5 of particular preferred directions; the LPi family is proposed to mediate opponent interactions between cells activated by different directions of motion.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c30|c30]] *observation*. With L1 silenced by tetanus toxin, Mi1 responded to light decrement steps and not only increments; its responses to increments were delayed.
    - supported by [[Matulis 2020#^c33]]
- [[Matulis 2020#^c31|c31]] *observation*. With L1 silenced, the Mi1 filters were small, and almost half of the Mi1 cells responded more strongly to contrast decrements.
- [[Matulis 2020#^c32|c32]] *observation*. Picrotoxin at 100 micromolar, which blocks GABA-A receptors and glutamate-gated chloride channels, greatly reduced the Mi1 filter amplitudes, and most cells became sensitive to contrast decrements.
    - supported by [[Matulis 2020#^c33]]
- [[Matulis 2020#^c33|c33]] *interpretation*. Mi1 becomes a weak OFF cell when its input from L1 is removed.
    - supports [[Matulis 2020#^c30]]
    - supports [[Matulis 2020#^c32]]
- [[Matulis 2020#^c37|c37]] *interpretation*. Mi1 is thought to receive glutamate through a glutamate-gated chloride channel, which would invert the sign of the signal from L1 and make Mi1 ON.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c20|c20]] *observation*. Bath-applied 1 mM acetylcholine depolarised lLNv strongly and drove a burst of action potentials lasting tens of seconds (4 cells, p = 0.004).
- [[McCarthy 2011#^c21|c21]] *measurement*. Nicotine depolarised lLNv to a plateau of -20 to -6 mV (mean -10.97 ± 1.31 mV) lasting 14 to 200 s, n = 8.
- [[McCarthy 2011#^c22|c22]] *observation*. Curare (200 μM) stopped lLNv action potentials almost at once without changing membrane potential, fully reversible in 4 of 6 cells.
- [[McCarthy 2011#^c23|c23]] *observation*. Alpha-bungarotoxin (0.5 μM) stopped action potentials in ten of fourteen lLNv and partly blocked them in the other four, without changing membrane potential, and was not reversible in six of fourteen.
- [[McCarthy 2011#^c24|c24]] *measurement*. Muscarine (10 μM) raised the firing rate of lLNv from 1.925 ± 0.248 Hz to 4.1 ± 0.414 Hz, with no significant change in membrane potential or in the interval between bursts.
- [[McCarthy 2011#^c25|c25]] *measurement*. ACh-evoked current reversed at -8.9 ± 1.4 mV (SEM) and nicotine-evoked current at -14.9 ± 1.4 mV, in TTX, n = 7 cells for ACh; the authors take both as near the reversal of a non-selective monovalent cation channel.
- [[McCarthy 2011#^c26|c26]] *interpretation*. The lLNv carry nicotinic ACh receptors that mediate excitatory input; the authors say the voltage-clamp data confirm this.
- [[McCarthy 2011#^c27|c27]] *observation*. Bath-applied 1 mM GABA rapidly blocked lLNv action potentials (n = 5) without significantly changing membrane potential, and removed the oscillation in resting potential; reversible.
- [[McCarthy 2011#^c30|c30]] *measurement*. The GABA-evoked current in lLNv reversed at -48 ± 0.6 mV (n = 5), against a calculated chloride equilibrium potential of -48.1 mV.
- [[McCarthy 2011#^c31|c31]] *observation*. Bath-applied 1 mM glutamate blocked lLNv action potentials at once and held the membrane potential at around -40 mV; reversible (n = 5).
- [[McCarthy 2011#^c32|c32]] *measurement*. Glutamate raised the lLNv membrane potential from -57.0 ± 2.43 mV to -40.8 ± 1.97 mV (p = 0.0008) while it stopped firing.
- [[McCarthy 2011#^c33|c33]] *measurement*. In TTX, glutamate evoked an inward current at -45 mV or below and an outward one at -40 mV or above, with a reversal potential of -44.1 ± 0.6 mV (n = 8), close to the chloride equilibrium potential.
- [[McCarthy 2011#^c34|c34]] *measurement*. Lowering the chloride concentration of the bath moved the reversal potential of the glutamate-evoked current to more depolarised values, tracking the predicted chloride equilibrium potential (p < 0.001, ANOVA).
- [[McCarthy 2011#^c35|c35]] *interpretation*. Glutamate-gated chloride channels are concluded to be present in lLNv and to contribute to their synaptic inhibition.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c12|c12]] *model*. Glutamate is signed as inhibitory, on the grounds of the earlier brain model and a measurement in the fly's antennal lobe.
- [[Minnick 2026#^c13|c13]] *model*. The 7,213 simulated neurons without a transmitter prediction have their 10,000 connections (29,865 synapses) signed excitatory.
- [[Minnick 2026#^c14|c14]] *model*. 42.5% of all synapses of the network carry an inhibitory sign under this rule.
- [[Minnick 2026#^c16|c16]] *observation*. In the connectome's own annotation the verified transmitter disagrees in sign with the predicted one for 2,732 of the 60,448 neurons with a single verified transmitter, 1.5% of all synapses, most of them in the optic lobe.
- [[Minnick 2026#^c25|c25]] *interpretation*. The dense code and the self-sustained activity come from a loop between the antennal lobe's projection neurons and its cholinergic local neurons.
- [[Minnick 2026#^c26|c26]] *model*. The model has no electrical synapses and reads every chemical synapse of the cholinergic local neurons as full-strength excitation.
- [[Minnick 2026#^c29|c29]] *model*. Signing every antennal-lobe local neuron inhibitory instead gives 1.4% of the Kenyon cells active, below the fly's range.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c31|c31]] *model*. Both APL neurons are predicted cholinergic, so in the model they excite the Kenyon cells, while the connectome's own annotation lists GABA as verified for the APL.
- [[Minnick 2026#^c32|c32]] *model*. Silencing the labelled APL lowers the share of Kenyon cells active from 68% to 61%; signing both APL cells GABAergic lowers it from 68% to 42%, as does applying every verified sign.
- [[Minnick 2026#^c34|c34]] *model*. Bitter receptor drive lowers MN9's response to sugar in the model (0.76 and 0.02 Hz at 100 and 200 Hz), although the bitter path onto MN9 is mostly excitatory at one hop.
- [[Minnick 2026#^c41|c41]] *model*. With no background activity, a neuron cannot lower a rate that is already zero, so inhibitory-signed pathways show nothing: seven regions evoke no response elsewhere, three of them (noduli, protocerebral bridge, rest of the central complex) because 71 to 100% of their output synapses come from cells signed inhibitory.
- [[Minnick 2026#^c42|c42]] *interpretation*. The steering neurons act on a silent network only by excitation of the driven side, and the authors attribute the misses to the absence of ongoing activity.
- [[Minnick 2026#^c44|c44]] *model*. On a 2 Hz background, DNp09 and MDN act by suppression of leg drive, the opposite of the sign measured in the animal for DNp09.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c01|c01]] *observation*. In the medulla layers M1 and M5, the dendrites of Mi1 and Tm3 see glutamate rise when the light goes off and fall when it comes on.
- [[Molina-Obando 2019#^c02|c02]] *observation*. The glutamate signal on Mi1 and Tm3 dendrites in M1 and M5 has the same polarity as the calcium signal in the L1 axon terminals and the opposite polarity to the calcium signal in Mi1 and Tm3 in the same layers.
- [[Molina-Obando 2019#^c05|c05]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not reduce the light responses of Mi1.
- [[Molina-Obando 2019#^c06|c06]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not affect the light responses of Tm3.
- [[Molina-Obando 2019#^c07|c07]] *observation*. Picrotoxin at 100 µM abolishes all visual responses of Mi1.
- [[Molina-Obando 2019#^c08|c08]] *observation*. Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1.
- [[Molina-Obando 2019#^c09|c09]] *observation*. In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations.
- [[Molina-Obando 2019#^c10|c10]] *observation*. At the highest picrotoxin concentrations the dendritic regions of Mi1 and Tm3 show a small fall in calcium in response to light.
- [[Molina-Obando 2019#^c11|c11]] *observation*. L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished.
- [[Molina-Obando 2019#^c12|c12]] *observation*. In T4/T5 axon terminals, 2.5 µM picrotoxin turns a nearly absent response to full-field flashes into an increase in calcium to both light ON and OFF.
- [[Molina-Obando 2019#^c13|c13]] *observation*. In T4/T5, raising picrotoxin from 2.5 to 100 µM in the same fly abolishes all ON responses and leaves the OFF responses unchanged.
- [[Molina-Obando 2019#^c14|c14]] *interpretation*. T4/T5 still show ON responses at 2.5 µM picrotoxin when the responses of their main inputs Mi1 and Tm3 are gone, which the authors take to mean other neurons and a lack of local inhibition contribute to T4 responses.
- [[Molina-Obando 2019#^c17|c17]] *anatomy*. GluClα mRNA is strongly expressed in all the major ON-pathway medulla neurons Mi1, Tm3, Mi4 and Mi9, and also in the OFF-pathway neurons Tm1, Tm2, Tm4 and Tm9, more weakly in Tm9.
- [[Molina-Obando 2019#^c19|c19]] *anatomy*. Of the three GABA-A receptor genes, Rdl is strongly expressed in all major ON and OFF medulla interneurons, Lcch3 only weakly, and Grd is not detectable.
- [[Molina-Obando 2019#^c20|c20]] *observation*. With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present.
- [[Molina-Obando 2019#^c21|c21]] *observation*. The same picrotoxin-insensitive Rdl allele partially rescues Tm3 ON responses at 2.5 µM picrotoxin, most strongly in layer M1.
- [[Molina-Obando 2019#^c22|c22]] *interpretation*. The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl.
- [[Molina-Obando 2019#^c25|c25]] *interpretation*. The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3.
- [[Molina-Obando 2019#^c28|c28]] *observation*. With picrotoxin-insensitive GluClα as the only GluClα, the step response of Mi1 to light ON at 2.5 µM picrotoxin is partially rescued, specifically the step response, in all medulla layers.
- [[Molina-Obando 2019#^c29|c29]] *observation*. With picrotoxin-insensitive GluClα, the ON response of Tm3 is also partially rescued at 2.5 µM picrotoxin.
- [[Molina-Obando 2019#^c31|c31]] *observation*. At 100 µM picrotoxin the picrotoxin-insensitive GluClα does not rescue ON responses of Mi1 or Tm3, but does rescue T4/T5 ON responses to full-field flashes.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
- [[Molina-Obando 2019#^c33|c33]] *observation*. Removing GluClα from Mi1 alone by inverting a FlpStop exon leaves the Mi1 ON response present and not different from controls.
- [[Molina-Obando 2019#^c34|c34]] *observation*. Knocking down GluClα by RNAi in Mi1 or in Tm3 alone leaves the ON responses present and not significantly different from controls.
- [[Molina-Obando 2019#^c36|c36]] *observation*. In a full GluClα null, Mi1 and Tm3 light responses are dramatically affected: no increase in calcium is detectable and responses are largely absent in all layers.
- [[Molina-Obando 2019#^c37|c37]] *interpretation*. In the GluClα null Mi1 shows a small, transient fall in calcium on light ON, which the authors suggest could come from excitatory glutamate receptors or from OFF-pathway inputs.
- [[Molina-Obando 2019#^c39|c39]] *observation*. In the GluClα null all T4/T5 responses to moving ON edges are abolished in every direction, while responses to OFF edges remain, with amplitude and direction selectivity unchanged.
- [[Molina-Obando 2019#^c40|c40]] *observation*. In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF.
- [[Molina-Obando 2019#^c41|c41]] *interpretation*. The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly.
- [[Molina-Obando 2019#^c42|c42]] *interpretation*. ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses.
- [[Molina-Obando 2019#^c43|c43]] *interpretation*. Mi1 and Tm3 ON responses are lost whenever GluClα is disrupted in the whole visual system and kept when it is disrupted in one cell type.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c41|c41]] *interpretation*. The sign of a connection depends mainly on the presynaptic transmitter and on the receptors of the postsynaptic cell.
- [[Nern 2025#^c42|c42]] *interpretation*. About half of the cell types of the optic lobe are cholinergic, taken as probably excitatory, and half express GABA or glutamate, taken as probably inhibitory.
- [[Nern 2025#^c43|c43]] *interpretation*. Glutamatergic Dm3 output is called probably inhibitory, and Tm1 input to Dm3 excitatory.
- [[Nern 2025#^c45|c45]] *interpretation*. Most neurons signal with a single dominant transmitter and release the same at all terminals, but the prediction method cannot see peptide release or co-transmission.
- [[Nern 2025#^c46|c46]] *observation*. Predictions of octopamine, dopamine or serotonin are less reliable, for these were scarce in the training data and far exceed the number of types expected to use them.
- [[Nern 2025#^c47|c47]] *measurement*. Comparing the transmitter predicted for matched cell types in this volume and in FlyWire, 503 of 544 agreed (92.5 per cent), and 26 of the 33 mismatches not about histamine were glutamate here and GABA in FlyWire, with none the other way.

### [[Nikolaev 2009]]

Drosophila melanogaster, females 4 days after eclosion, Oregon-R, Canton-S, ort6 and L2-shi(TS1) lines with controls; in vivo intracellular recordings from photoreceptors (R1 to R6) and large monopolar cells (LMCs, L1 to L3 not told apart) with the fly held in a brass holder, head at 19, 25 or 30 °C; naturalistic light series from a LED, 5 degrees across, at three mean levels.

- [[Nikolaev 2009#^c02|c02]] *observation*. In recordings from intact Oregon-R flies at 25 °C, a large monopolar cell (LMC) hyperpolarises to light pulses.
- [[Nikolaev 2009#^c26|c26]] *interpretation*. The photoreceptor's drop in mean voltage when L2 feedback is reduced is read as showing that L2 feedback onto photoreceptors is excitatory; the LMC's rise is read as less histamine reaching it, since histamine hyperpolarises LMCs.
- [[Nikolaev 2009#^c44|c44]] *interpretation*. Amacrine cells share the LMC's histamine receptors and are expected to hyperpolarise to light increments and to take part in sensitivity control of the photoreceptor-to-LMC synapse.

### [[Oh 2013]]

Adult D. melanogaster, mostly 4 to 6 day old females (males in a supplementary figure), 25 °C, 12 h light and 12 h dark or constant darkness; one fly to a glass tube with 4% sucrose and 2% agar; sleep from beam crossings in Drosophila Activity Monitors, with sleep defined as over 5 min of inactivity. Mutants, RNAi, Gal4 drivers and fed histamine. No electrophysiology.

- [[Oh 2013#^c22|c22]] *interpretation*. The HisCl1 receptor is a chloride channel, which would be expected to inhibit a neuron. Yet it is needed in PDF neurons to promote wake, so the authors suggest it may excite them, as chloride channels have been said to do elsewhere.
- [[Oh 2013#^c23|c23]] *interpretation*. The fly's histamine receptors are histamine-gated chloride channels, unlike the G-protein-coupled receptors of mammals; the authors say a metabotropic histamine receptor is being sought in the fly.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.
- [[Ozdil 2026#^c10|c10]] *model*. The transmitter of a neuron is the one most often predicted for it, and is used for all its connections.
- [[Ozdil 2026#^c11|c11]] *model*. Neurons of a cluster are all excitatory or all inhibitory; the clustering was chosen so that this holds.
- [[Ozdil 2026#^c19|c19]] *anatomy*. By the predicted transmitter, about 77% of the neurons of the network are excitatory but they give about 55% of its synapses, so inhibitory neurons give more synapses each.
- [[Ozdil 2026#^c29|c29]] *measurement*. Activating the c23 neurons (inhibitory in the model) with light for 3 s in flies already grooming made the antenna-foreleg distance rise and held it so, which means that grooming was suppressed, in some cases with a change to other behaviours such as foreleg rubbing.
- [[Ozdil 2026#^c30|c30]] *interpretation*. The authors take c23 ('asteroid') neurons to inhibit one another reciprocally, and to inhibit their ipsilateral excitatory circuit and the targeted antenna's aMN4.

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c01|c01]] *measurement*. In the living fly, L1 and L2 both first hyperpolarize to a 20 ms light flash from gray, and reach their peak at the same time.
- [[Pang 2024#^c23|c23]] *anatomy*. L1 and L2 are described as non-spiking neurons that receive inhibitory input from the R1 to R6 photoreceptors.

### [[Pool 2014]]

Adult female D. melanogaster, 3 to 5 days old for recording, live fly with the brain exposed at the suboesophageal zone; loose-patch (cell-attached) extracellular recording of DSOG1 neurons identified by GFP, temperature of the recording not stated. Behaviour by silencing (Kir2.1, TNT, shibire-ts) and activating (dTRPA1) the neurons.

- [[Pool 2014#^c01|c01]] *anatomy*. Four neurons called DSOG1, in the suboesophageal zone, are GABAergic: RNAi against glutamate decarboxylase 1 or the vesicular GABA transporter in them dramatically increased consumption, and immunostaining against GABA confirmed their identity.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c02|c02]] *model*. Neurons with acetylcholine or dopamine as transmitter are given positive weights on their downstream neurons.
- [[Pospisil 2024#^c03|c03]] *model*. Neurons with GABA, serotonin, glutamate or octopamine as transmitter are given negative weights on their downstream neurons.
- [[Pospisil 2024#^c04|c04]] *anatomy*. The transmitter of each neuron was predicted from electron microscopy images of its synapses by a classifier trained on synapses of known transmitter.
- [[Pospisil 2024#^c05|c05]] *model*. In the simulation that tests the estimator, the weights between neurons are set proportional to the synapse count, positive for excitatory and negative for inhibitory synapses.
- [[Pospisil 2024#^c17|c17]] *model*. In the toy conductance model the firing rate is a sigmoidal function of membrane voltage, the reversal potential of all synapses is 0 mV so that all are excitatory, and the conductances between neurons are drawn from a uniform distribution of 0.01 to 0.02.
- [[Pospisil 2024#^c18|c18]] *model*. In the conductance-based model, the strength of a connection is a matrix of postsynaptic conductances, simplified as the product of probability of release, the number of release sites of the sender and the peak conductance per vesicle, and the sign is set by the reversal potential of the receptor, which makes a synapse inhibitory, excitatory or shunting.
- [[Pospisil 2024#^c32|c32]] *model*. With every connection set to its sign alone (+1, 0 or -1) the dimensionality of the matrix's dynamics was similar to that with the counts.
- [[Pospisil 2024#^c27|c27]] *model*. The first eigenvector of the matrix, the one with the largest eigenvalue, is a set of mutually inhibiting neurons (VCH, DCH, LPi15 and Am1 of the lobula plate) with a negative real eigenvalue: the linear dynamics alternate in sign at each step, and with rectified activity the neurons inactivate rapidly after activation.
- [[Pospisil 2024#^c28|c28]] *model*. Eigenvector 45 is the mutually inhibiting set of GABAergic R4d ring neurons of the ellipsoid body (99% of its synapses there), with complete mutual inhibition; with uniform drive and one neuron given more, only that neuron stays active in the simulation.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c05|c05]] *anatomy*. The mAChR-A-MiMIC-GAL4 driver labelled neurons throughout the brain, and no expression was seen in ePNs, iPNs or ORNs.
- [[Rozenfeld 2019#^c07|c07]] *observation*. With action potentials blocked by tetrodotoxin (1 μM), muscarine raised the baseline calcium signal of two of four local-neuron driver lines tested (GH298-GAL4 and NP3056-GAL4), and of Orco-GAL4, and did not of iPNs (MZ699-GAL4), ePNs (GH146-GAL4) or eLNs (krasavietz-GAL4).
- [[Rozenfeld 2019#^c10|c10]] *interpretation*. The same receptor, mAChR-A, excites the GABAergic local neurons of the antennal lobe, where in Kenyon cells the authors had found it inhibitory.
- [[Rozenfeld 2019#^c11|c11]] *interpretation*. The authors conclude that the iLNs act on ePNs through the ORNs rather than directly: iLNs most likely inhibit ORNs.
- [[Rozenfeld 2019#^c12|c12]] *observation*. Atropine decreased the peak amplitude of both ON and OFF odour responses of iLN cell bodies, though not uniformly across odours.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c11|c11]] *model*. Inhibitory synaptic strength is given relative to the excitatory one, as a factor g of -16 in the original model and -11 after the connectivity was modified.
- [[Schuecker 2017#^c14|c14]] *model*. Inter-area connections are assumed to come only from excitatory populations, and the changes allowed to the connectivity forbid inhibitory cortico-cortical connections because long-range connections are known to be excitatory.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c01|c01]] *observation*. About 95% of the neurons of each of GAL4-NP1227 and GAL4-NP2426 showed GABA immunoreactivity.
- [[Seki 2010#^c02|c02]] *measurement*. Of the cells marked by GAL4-Krasavietz with GFP immunostaining, 76.6 ± 6.0% (n = 8) were GABA-positive and 6.9 ± 10.1% (n = 5) were ChAT-positive.
    - qualified by [[Seki 2010#^c04]]
- [[Seki 2010#^c03|c03]] *measurement*. Of the Krasavietz cells marked with GCaMP, 94.5 ± 11.4% (n = 9) were GABA-positive and 0.8 ± 1.6% (n = 9) were ChAT-positive.
- [[Seki 2010#^c04|c04]] *interpretation*. A higher share of the Krasavietz cells showed ChAT immunoreactivity when GFP immunostaining was used than with GCaMP, which the authors put down to the amplification of GFP staining detecting weakly labelled neurons.
    - qualifies [[Seki 2010#^c02]]
- [[Seki 2010#^c05|c05]] *interpretation*. The Krasavietz class 1 and class 2 LNs that were recorded are, by the authors' reading, most probably GABAergic.
- [[Seki 2010#^c07|c07]] *interpretation*. The four classes of LNs are, by the authors' conclusion, very likely all GABAergic, and form complex inhibitory networks.
- [[Seki 2010#^c21|c21]] *observation*. Ten NP2426 neurons could not be put in a class: seven (group 1) were nearly inactive, with one spike or irregular spikes and a high threshold, and three (group 2) had dense arbors in almost all glomeruli, one firing tonically and two not spiking.
- [[Seki 2010#^c22|c22]] *anatomy*. Krasavietz class 1 LNs innervate essentially all glomeruli of the antennal lobe (99.2 ± 1.1% of identified glomeruli, n = 5).
- [[Seki 2010#^c23|c23]] *anatomy*. Krasavietz class 2 LNs innervate only about 70% of glomeruli (70.0 ± 1.8%, n = 6), lacking some ventral and dorsal ones, and 4 of 6 sent small branches into glomerulus DM1 of the contralateral lobe.
- [[Seki 2010#^c24|c24]] *observation*. The stereotyped set of glomeruli innervated by Krasavietz class 2 LNs does not correlate with the receptors of the olfactory neurons that reach those glomeruli.
- [[Seki 2010#^c25|c25]] *anatomy*. NP1227 class 1 LNs innervate 93.5 ± 3.5% of glomeruli (n = 8) and NP2426 class 1 LNs 97.3 ± 3.0% (n = 6).
- [[Seki 2010#^c26|c26]] *anatomy*. All four classes branch radially, with hierarchical branching; the neural distance from the entry of the primary neurite to each glomerulus is 0.81 ± 0.04 of the farthest (n = 8 reconstructed neurons).
- [[Seki 2010#^c28|c28]] *anatomy*. Dendritic density within glomeruli differs by class: Krasavietz class 1 and class 2 LNs have denser branches than NP1227 class 1 and NP2426 class 1 LNs, and Krasavietz class 2 fills the whole volume of glomerulus DM2 where the other three fill parts of it.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c06|c06]] *anatomy*. The neurons of the feeding initiation circuit are predicted by a machine-learning classifier on the EM images to be cholinergic, except Usnea and Phantom, which are predicted to be GABAergic.
- [[Shiu 2022#^c08|c08]] *interpretation*. Scapula is predicted (by the same classifier) to release glutamate, and the authors take this to mean it inhibits Roundup and Rounddown, since glutamate is often inhibitory in the fly.
- [[Shiu 2022#^c09|c09]] *observation*. In food-deprived flies, the calcium response of the premotor neuron Roundup to optogenetic activation of sugar GRNs was dramatically smaller when bitter GRNs were activated with them; bitter GRNs alone gave no response.
- [[Shiu 2022#^c10|c10]] *observation*. The calcium response of the second-order neuron G2N-1, which lies upstream of Roundup, to co-activation of sugar and bitter GRNs was indistinguishable from its response to sugar GRN activation alone.
- [[Shiu 2022#^c11|c11]] *interpretation*. Phantom, predicted to be inhibitory and synapsing onto Scapula, is speculated to promote premotor activity by relieving the inhibition that Scapula puts on premotor neurons.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c18|c18]] *model*. A connection's weight is the FlyWire synaptic connectivity weight, times +1 if the sending neuron is excitatory or -1 if inhibitory, times W_syn. So strength is proportional to the count of synapses.
- [[Shiu 2024#^c19|c19]] *model*. Excitatory and inhibitory synapses are given the same magnitude.
- [[Shiu 2024#^c20|c20]] *model*. An excitatory sending neuron depolarizes the receiving neuron and an inhibitory one hyperpolarizes it.
- [[Shiu 2024#^c27|c27]] *model*. GABAergic and glutamatergic neurons are assumed inhibitory and each neuron is assumed exclusively inhibitory or exclusively excitatory.
- [[Shiu 2024#^c28|c28]] *model*. A neuron is called inhibitory if more than half of its presynaptic sites have GABA or glutamate as the top prediction (cleft score cutoff 50).
- [[Shiu 2024#^c29|c29]] *model*. Neurons predicted dopaminergic, octopaminergic or serotonergic are counted as excitatory.
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c32|c32]] *model*. Glutamate is assumed inhibitory by default, though glutamate can be excitatory or inhibitory in the fly.
- [[Shiu 2024#^c33|c33]] *interpretation*. Whether a particular glutamatergic connection excites or inhibits cannot at present be predicted at brainwide scale.
- [[Shiu 2024#^c34|c34]] *observation*. With glutamate made excitatory instead, many predictions stay the same, but the model's result that bitter and Ir94e taste neurons are inhibitory is lost.
- [[Shiu 2024#^c35|c35]] *observation*. With glutamate made excitatory, the false positive rate of the optogenetic activation screen rises from 1 percent to 16 percent.
- [[Shiu 2024#^c45|c45]] *interpretation*. Dopaminergic and serotonergic neurons will be modelled less well by an excitatory or inhibitory spiking neuron than GABAergic and cholinergic ones.
- [[Shiu 2024#^c48|c48]] *interpretation*. The accuracy of the model is limited by the accuracy of the synapse detection and the transmitter predictions.
- [[Shiu 2024#^c51|c51]] *observation*. Changing the inhibitory to excitatory weight ratio by 50 percent made little difference: decreasing inhibition gave 95 percent agreement with the default and accuracy 88 percent (from 91); increasing it gave 96 percent agreement and 89 percent accuracy.
- [[Shiu 2024#^c62|c62]] *interpretation*. Neuromodulation, wrong transmitter predictions and other assumptions are named as possible causes of the wrong predictions.
- [[Shiu 2024#^c66|c66]] *observation*. Bitter-neuron activity added to sugar-neuron activity inhibits MN6 and MN9 in the model, as bitter does to proboscis extension.
- [[Shiu 2024#^c67|c67]] *observation*. The model predicts that Ir94e taste neurons inhibit MN9, and optogenetic activation of Ir94e neurons inhibited proboscis extension to 50 mM sucrose, as for bitter neurons.
- [[Shiu 2024#^c76|c76]] *observation*. The model predicts that JO-CE neurons drive aBN1 and JO-F neurons do not, despite 78 synapses onto it; calcium imaging in the fly agreed.
- [[Shiu 2024#^c78|c78]] *observation*. The model failed to predict behaviour for neurons predicted inhibitory (Tentacular, Phantom) or neuromodulatory (Usnea).

### [[Sustar 2026]]

Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.

- [[Sustar 2026#^c09|c09]] *interpretation*. From Neto at every adult neuromuscular junction, glutamate is concluded to be the main transmitter at all adult NMJs, with some adult muscles perhaps using a receptor composition not yet characterised.
- [[Sustar 2026#^c11|c11]] *anatomy*. Motor neurons express GluClα, and a set of kainate, AMPA, NMDA and metabotropic receptors that does not overlap with what muscle expresses.
- [[Sustar 2026#^c12|c12]] *anatomy*. The glutamate-gated chloride channel GluClα is found broadly in adult leg and flight muscles, but not in larval body wall muscle or adult abdominal muscle.
- [[Sustar 2026#^c14|c14]] *anatomy*. GluClα protein in adult leg and indirect flight muscle lies around the edges of the muscle fibres and not at the synaptic active zones.
- [[Sustar 2026#^c15|c15]] *interpretation*. The function of the extrasynaptic GluClα in muscle is unknown; the finding is consistent with older recordings in other invertebrates (locust, beetle, lobster) of hyperpolarising responses to glutamate put on the muscle outside the synapse.
- [[Sustar 2026#^c16|c16]] *interpretation*. GluClα is unlikely to carry fast, target-specific inhibition at the neuromuscular junction, because it is extrasynaptic and not apposed to active zones.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c01|c01]] *anatomy*. Every downstream cell type of the taste-peg gustatory neurons that was examined was predicted to release acetylcholine, glutamate or GABA, except one that was predicted to release serotonin.
- [[Tastekin 2025#^c02|c02]] *interpretation*. Dorsal taste-peg gustatory neurons are putatively cholinergic.
- [[Tastekin 2025#^c03|c03]] *anatomy*. The neuron type CB0041 is a putative glutamatergic neuron, one cell per hemisphere.
- [[Tastekin 2025#^c05|c05]] *observation*. Silencing the putatively glutamatergic neuron CB0041 slightly lengthened yeast feeding bursts in yeast-deprived flies (p = 0.06, not significant) and significantly lengthened them in fully fed flies, with no change in sucrose burst length.
- [[Tastekin 2025#^c06|c06]] *interpretation*. The authors say a glutamatergic neuron may act as an inhibitory or an excitatory one depending on the glutamate receptors of its targets, so silencing it could have complex consequences; they offer this to explain why silencing CB0041 lengthens bursts although its dorsal taste-peg inputs are excitatory and silencing those inputs shortens them.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c19|c19]] *observation*. The sign of what PNs and ORNs do to ORN axon terminals is not known from the anatomy.
- [[Tobin 2017#^c20|c20]] *interpretation*. Most multiglomerular profiles in DM6 are probably inhibitory local neurons, so it is said, because that type is the most numerous of the multiglomerular cells.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c01|c01]] *observation*. The hemibrain connectome holds no information on neuromodulators, the sign of each synapse or electrical synapses.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c16|c16]] *interpretation*. Preferred-direction enhancement in OFF-selective T5 neurons is stated to be of elusive mechanism, and unlikely to involve disinhibition because T5 neurons lack the appropriate presynaptic partners.
- [[Vieira 2026#^c18|c18]] *interpretation*. During motion in the antipreferred direction, shunting inhibition is stated to cancel coincident inputs to T4 and T5 neurons.
- [[Vieira 2026#^c24|c24]] *model*. In the circuit model the reversal potential is 0 mV at the excitatory synapses and -60 mV at the inhibitory synapse.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c37|c37]] *observation*. The photoreceptor axon to LMC synapses are sign inverting: a depolarization of the photoreceptor terminal hyperpolarizes the LMC.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c01|c01]] *anatomy*. krasavietz-Gal4 drives expression in at least three eLNs in each antennal lobe.
- [[Yaksi 2010#^c02|c02]] *observation*. Optogenetic stimulation of krasavietz LNs evoked both excitation and inhibition in PNs.
- [[Yaksi 2010#^c03|c03]] *observation*. With chemical transmission blocked by Cd2+ (100 μM), the excitation that krasavietz LN stimulation produced in PNs was larger and only the inhibition was abolished.
- [[Yaksi 2010#^c04|c04]] *observation*. The part of the PN response to krasavietz LN stimulation that Cd2+ removes is hyperpolarising and slow; the part it leaves is depolarising and fast.
- [[Yaksi 2010#^c07|c07]] *measurement*. Of 74 dual recordings from a PN and a krasavietz LN, 37 showed an excitatory LN-to-PN connection, 17 an inhibitory one, and the rest none.
- [[Yaksi 2010#^c08|c08]] *observation*. Depolarisation of a PN by a krasavietz LN was seen only when the LN was in the ventral region.
- [[Yaksi 2010#^c09|c09]] *observation*. Hyperpolarisation of a PN by a krasavietz LN was generally seen when the LN was dorsal.
- [[Yaksi 2010#^c12|c12]] *observation*. Every krasavietz LN that depolarised the recorded PN had these properties (IPSPs and attenuated spikes), and every LN with them depolarised the PN; LNs that hyperpolarised PNs never had them.
- [[Yaksi 2010#^c19|c19]] *observation*. In PNs whose own ORNs were removed, all the test odours evoked similar lateral excitation.
- [[Yaksi 2010#^c21|c21]] *observation*. Cd2+ did not weaken the PN response to an eLN.
- [[Yaksi 2010#^c27|c27]] *interpretation*. eLNs are electrically coupled to PNs, and this is the main way eLNs depolarise PNs.
- [[Yaksi 2010#^c35|c35]] *observation*. In many eLN-iLN pairs, depolarising the eLN depolarised the iLN.
- [[Yaksi 2010#^c36|c36]] *observation*. The eLN-to-iLN depolarisation was substantially reduced by Cd2+ and by a nicotinic antagonist.
- [[Yaksi 2010#^c37|c37]] *interpretation*. eLN-to-iLN synapses are largely cholinergic, whereas eLN-to-PN synapses are mainly or purely electrical.
- [[Yaksi 2010#^c39|c39]] *measurement*. In shakB2 flies the connections from eLNs onto iLNs were completely gone.
- [[Yaksi 2010#^c42|c42]] *observation*. In other pairs, depolarising the iLN strongly hyperpolarised the eLN, which the authors take as GABA release onto eLNs.
- [[Yaksi 2010#^c45|c45]] *observation*. Cells identified as iLNs never formed excitatory chemical connections onto other cells, and sometimes formed inhibitory chemical connections that GABA receptor antagonists blocked.
- [[Yaksi 2010#^c47|c47]] *interpretation*. eLNs do not release acetylcholine onto PNs.
- [[Yaksi 2010#^c49|c49]] *interpretation*. eLN output synapses depend on the target: onto PNs largely or purely electrical, onto iLNs largely chemical with a smaller electrical component.
- [[Yaksi 2010#^c52|c52]] *measurement*. Odour-evoked lateral excitation was seen in wild-type PNs of VC1, VC2 and DM1 with their own ORNs removed, and in none of the shakB2 PNs.
- [[Yaksi 2010#^c67|c67]] *interpretation*. eLNs are involved in recruiting GABAergic inhibition, presumably through their excitatory synapses onto iLNs.
    - supported by [[Yaksi 2010#^c65]]
- [[Yaksi 2010#^c75|c75]] *observation*. eLN synapses onto iLNs are stronger than their synapses onto PNs.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c15|c15]] *measurement*. The dendrites of Tm1 and Tm2 hyperpolarize to light flashes and depolarize to dark flashes, as the axon terminals of L2 do.
- [[Yang 2016#^c21|c21]] *measurement*. Between L1 and its postsynaptic cells Mi1 and Tm3 the sign of the voltage response is inverted, so that Mi1 and Tm3 depolarize to light; between L2 and Tm1 and Tm2 it is not.
- [[Yang 2016#^c23|c23]] *observation*. In medulla layer M5, L1 to Mi1 and Tm3 shows the same changes of sign, amplitude and kinetics as in layer M1.
- [[Yang 2016#^c24|c24]] *interpretation*. The synapse from L2 to Tm1 and Tm2 preserves the sign of the voltage response; the one from L1 to Mi1 and Tm3 inverts it. Both, in the authors' view, pass the signal on with larger amplitude and slower kinetics, as parallel ON and OFF channels.
- [[Yang 2016#^c47|c47]] *interpretation*. To make both ON and OFF cells depolarize, one pathway needs a sign inversion after the rectifying voltage to calcium step; here it is between L1 and its targets, and the L1 pathway becomes ON selective, the L2 pathway OFF selective.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c05|c05]] *observation*. LMCs of wild-type flies respond to photoreceptor depolarisation with a graded and phasic (transient) hyperpolarisation.
- [[Zheng 2006#^c23|c23]] *model*. The model assumes that the feedback uses a transmitter that opens depolarising conductances on the photoreceptor terminals, possibly glutamate and/or acetylcholine.
- [[Zheng 2006#^c24|c24]] *model*. The model's sign rule: light depolarises the photoreceptor, the LMCs hyperpolarise because the first (histaminergic) synapses invert the sign, their release falls, and so the excitatory feedback to the photoreceptor terminal falls.
- [[Zheng 2006#^c26|c26]] *interpretation*. The assumption that amacrine cells hyperpolarise to light increments (sign-inverting) is held likely to be correct, but it was not measured.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c03|c03]] *observation*. LMCs answer the photoreceptors' depolarisation with graded, phasic hyperpolarisations, which the article puts down to histamine-gated chloride channels.
