---
kind: subject
type: model
aliases: [connectome-constrained model, whole-nervous-system model]
---
A published simulation of all or most of the adult fly's brain or nerve cord built on a connectome: its neuron model, its constants, how it turns synapse counts into weights and signs, what it was driven with, and what it was checked against. One subject for all of them, so that their choices stand side by side.

## What the sources say

*2026-11-20, from 20 sources.*

These are models, not fly measurements. Nearly every claim below is about what a model assumes or gives. Where a claim is about a fly it says so. Models differ in kind: leaky integrate-and-fire (LIF) on a connectome, rate networks fitted to data, multi-compartment Hodgkin-Huxley, and non-spiking linear networks.

- **The LIF whole-brain models agree on their constants.** All use one neuron model for every neuron, with the same constants ([[Shiu 2024#^c01]], [[Shiu 2024#^c23]], [[Minnick 2026#^c01]], [[FPGAFly 2026#^c01]]). [[An 2026#^c08]] takes all parameters from Shiu 2024 and tunes none. [[Shiu 2024#^c17]] says its other parameters come from earlier modelling or electrophysiology; only the synaptic weight is free ([[Shiu 2024#^c15]]).

| Source | Rest, reset | Threshold | Membrane τ | Synaptic τ | Refractory | Delay | Connection strength | Claims |
|---|---|---|---|---|---|---|---|---|
| Minnick 2026 (BANC, female) | −52 mV | −45 mV | 20 ms | 5 ms | 2.2 ms, input discarded | 1.8 ms | synapses × sign × 0.275 mV | [[Minnick 2026#^c02]], [[Minnick 2026#^c03]], [[Minnick 2026#^c04]], [[Minnick 2026#^c05]], [[Minnick 2026#^c06]], [[Minnick 2026#^c07]], [[Minnick 2026#^c08]] |
| FPGAFly 2026 (MaleCNS, fixed point) | reset to 0 in its own units | 896 in its own units | 20 ms | 5 ms | 2.2 ms, no input taken | 1.8 ms | one signed 18-bit weight per connection | [[FPGAFly 2026#^c03]], [[FPGAFly 2026#^c04]], [[FPGAFly 2026#^c05]], [[FPGAFly 2026#^c06]], [[FPGAFly 2026#^c07]], [[FPGAFly 2026#^c08]], [[FPGAFly 2026#^c10]] |
| Shiu 2024 (FlyWire v630, female) | not in these claims | not in these claims | not in these claims | not in these claims | not in these claims | not in these claims | W_syn 0.275 mV, the one free parameter | [[Shiu 2024#^c15]] |

- **How the one weight was set.** [[Shiu 2024#^c16]]: W_syn was chosen so that sugar-neuron drive at 100 Hz gave roughly 80 percent of maximal MN9 firing. [[Minnick 2026#^c09]] says the same of the original model. The weight is therefore fitted to one behaviour, not measured.
- **Sign comes from the predicted transmitter of the sender in four models** ([[Minnick 2026#^c08]], [[Li 2026#^c03]], [[Ozdil 2026#^c07]], [[Pospisil 2024#^c01]]). In [[Minnick 2026#^c14]] 42.5% of synapses come out inhibitory. None of the claims here treats glutamate on its own.
- **Strength differs between models.** Count times one weight: [[Minnick 2026#^c08]], [[Pospisil 2024#^c05]]. A free strength for each connection, about 1.5 × 10^7 of them: [[Li 2026#^c05]], which says plainly that this is not count times one weight. A trained strength times the log of the mean count between cell types, shared across a cluster: [[Ozdil 2026#^c07]], [[Ozdil 2026#^c12]]. Constants per cell type and one scale per type pair: [[Lappalainen 2024#^c22]].
- **Wrong signs are named as a cause of failures.** [[Shiu 2024#^c62]] lists wrong transmitter predictions among possible causes; [[Shiu 2024#^c78]] says the model failed for neurons predicted inhibitory (Tentacular, Phantom). [[Eckstein 2024#^c41]] says receptor expression could make brain models more accurate.

### Silence and drive

| Model | Drive | Spontaneous activity | Claims |
|---|---|---|---|
| Shiu 2024, FlyWire LIF | Poisson input to chosen neurons, 10 to 260 Hz | baseline 0 Hz | [[Shiu 2024#^c24]], [[Shiu 2024#^c36]], [[Shiu 2024#^c37]] |
| An 2026, same model | Poisson, 100 Hz, weight 250 times the gain; also with added noise | none assumed | [[An 2026#^c10]], [[An 2026#^c11]] |
| Minnick 2026, BANC LIF | Poisson to sensory neurons; also 2 to 10 Hz to every neuron | none | [[Minnick 2026#^c20]], [[Minnick 2026#^c43]] |
| FPGAFly 2026 | constant drive to lamina; pulse code | none stated | [[FPGAFly 2026#^c11]] |
| Higuchi 2022, Hodgkin-Huxley, 18,728 neurons | Gaussian white-noise current into one compartment per cell | 3.2 Hz mean, spread 8.6 Hz | [[Higuchi 2022#^c08]], [[Higuchi 2022#^c09]], [[Higuchi 2022#^c10]] |
| Li 2026, rate network | independent noise per neuron plus a shared offset | rectified rates, fitted to a resting fly | [[Li 2026#^c08]], [[Li 2026#^c02]] |
| Ozdil 2026, 827-neuron rate network | noise on each neuron; external input only to Johnston's organ neurons | not stated | [[Ozdil 2026#^c02]], [[Ozdil 2026#^c03]] |

- **For silence at rest (a model assumption, not a fly measurement).** Shiu 2024 and An 2026 build it in ([[Shiu 2024#^c24]], [[An 2026#^c11]]). [[Minnick 2026#^c22]]: the as-read network fires none of its Kenyon cells from silence.
- **Where silence fails, by the authors' own account.** [[Shiu 2024#^c46]] expects poor simulation of circuits with extensive basal inhibition, because basal firing is zero. [[Shiu 2024#^c60]]: the model cannot reproduce Phantom, which probably inhibits an inhibitory neuron, with zero basal firing. [[Minnick 2026#^c43]]: with 2 to 10 Hz Poisson input to every neuron, the steering neurons act by suppression, which a silent network could not do.
- **Against silence, in models.** Higuchi 2022 gets resting activity with injected noise and judges its mean rate to match reported resting rates, 4 ± 0.7 Hz for antennal lobe projection neurons and 4.0 to 16.8 Hz for local interneurons ([[Higuchi 2022#^c10]], [[Higuchi 2022#^c11]]). That comparison is the authors' own reading; the model is multi-compartment and is not the LIF model. [[Pospisil 2024#^c31]] suggests a resting state with each neuron firing stochastically at a similar rate. [[Li 2026#^c18]] fits a noise-driven rate network to neuropil calcium from one fly at rest, reaching a correlation of about 0.8 on the half it was trained on; [[Li 2026#^c19]] on the held-out half, r = 0.423 against 0.473 between the recording's own halves. A calcium trace is not a firing rate, and neuropil traces do not say which neurons fire.
- **Silence is not stable in every case.** [[Minnick 2026#^c23]]: after a warm-up with no receptor input the as-read network still fires 67% of its Kenyon cells, and 5 Hz of input switches the activity on so that it stays on once the input is removed. [[Minnick 2026#^c24]]: 68% of Kenyon cells fire to either odour, against a fly range the model matched only after the cholinergic local neurons' output was scaled to 0.15 ([[Minnick 2026#^c27]], [[Minnick 2026#^c28]]).
- **A macaque model shows the same trouble.** [[Schuecker 2017#^c18]]: with the original drive, some excitatory populations were almost or wholly silent, unlike empirical data. This is another animal and another model; it bears on the method, not on the fly.

### Runaway and stability

- **Several models report stability as something they had to arrange.** [[Pospisil 2024#^c24]]: tuned to be stable, and a stronger stimulus would push it into chaos. [[Lappalainen 2024#^c25]]: resting potentials trained with a penalty to avoid zero or exploding activity. [[Ozdil 2026#^c31]]: parameters started in plausible ranges to keep any group from dominating. [[Li 2026#^c28]]: with source cluster S1 ablated the rates leave the bounded regime; [[Li 2026#^c29]]: it has no clipping, and losses above 10^16 are numerical divergence after perturbations that break excitation-inhibition balance.
- **The LIF output depends on the operating point.** [[An 2026#^c31]]: sugar output is 65.0 Hz on v783 and 68.3 Hz on v630, and 35.7 and 81.0 Hz with gain scaled by 0.8 and 1.2. [[An 2026#^c32]]: the place where the output collapses as edges are removed moves with the gain. [[An 2026#^c33]]: v783 has a lower plateau. These are model results, not tests against the fly.
- **Activity spreads widely.** [[Shiu 2024#^c54]]: 45 of 127,400 neurons respond at 10 Hz sugar drive and 455 at 200 Hz. [[An 2026#^c13]]: 361 respond in the full model. [[Minnick 2026#^c47]]: in the body loop 77% of the mushroom body is active per step. [[Minnick 2026#^c49]]: the model fly moves 97.2% of the time or more in every condition, but the body is driven by hand-written rules ([[Minnick 2026#^c50]], [[Minnick 2026#^c51]]).
- **Not settled by these:** the claims do not say why one connectome runs away and another does not (Q014). They show only that stability depends on gain, drive and which edges are kept.

### What was checked against the fly

- **Shiu 2024 is the only LIF model with a broad test.** [[Shiu 2024#^c77]]: 91 percent of 164 predictions agreed, 84 percent without the optogenetic screen. [[Shiu 2024#^c63]]: 10 of 11 predicted activators of MN9 produced rostrum extension. [[Shiu 2024#^c64]]: 4 of 95 predicted non-activators did, and five more at 200 Hz. [[Shiu 2024#^c65]] states above 90 percent; that is the authors' summary. The tests are for the proboscis and antennal grooming circuits only; [[An 2026#^c36]] says visual and navigational functions were not tested.
- **Failures.** [[Shiu 2024#^c60]], [[Shiu 2024#^c61]], [[Shiu 2024#^c72]], [[Shiu 2024#^c78]]. [[Shiu 2024#^c40]]: absolute firing rates are unlikely to be accurate; differences between conditions are read instead.
- **Minnick 2026.** [[Minnick 2026#^c40]]: of 15 pathways of known role, seven conduct, die under the shuffle and carry the sign measured in the animal; four fail.
- **Overstated or untested.** [[An 2026#^c37]] calls the model the only validated one. [[Kakaria 2017#^c34]] checks a small LIF model only qualitatively against calcium imaging. [[FPGAFly 2026#^c15]] checks against its own uncompressed version. [[Pospisil 2024#^c25]]: mechanisms "remain untested".

### Other assumptions

- **Same constants for every neuron.** Assumed in [[Kakaria 2017#^c20]] (with a note that dynamics can differ widely with channel expression), [[Liu 2022#^c27]] and [[Schuecker 2017#^c02]]. Against, in models: [[Lappalainen 2024#^c36]] (merging cell types into three, with shared constants, predicted as poorly as random parameters); [[Li 2026#^c06]] gives each neuron its own time constant.
- **One compartment.** [[Liu 2022#^c21]]: single-compartment fits to lateral horn uEPSPs in an explant had an RMS error of 0.95 mV, underpredicting dendritic and overpredicting axonal inputs; [[Liu 2022#^c22]]: multi-compartment, 0.68 mV. [[Gouwens 2009#^c07]] uses one uniform passive value per cell. [[Tobin 2017#^c32]]: every synapse gets the same conductance event, for convenience.
- **Non-spiking neurons.** [[Lappalainen 2024#^c01]] uses non-spiking cells because many early visual neurons do not spike; the claim gives no measurement. [[Shiu 2024#^c42]], [[Li 2026#^c09]] and [[Minnick 2026#^c20]] leave out non-spiking neurons, gap junctions or graded transmission. [[Lappalainen 2024#^c41]] cannot account for electrical synapses.
- **Plasticity and neuromodulation.** [[An 2026#^c11]] and [[Minnick 2026#^c20]] omit them; [[Minnick 2026#^c21]] says each omission matters. [[Higuchi 2022#^c14]] implements spike-timing dependent plasticity in the mushroom body lobes.
- **The connectome alone.** [[Lin 2022#^c01]], [[Lin 2024#^c31]], [[Berg 2026#^c40]], [[Pospisil 2024#^c21]] and [[Beiran 2025#^c19]] say the wiring does not fix activity: gains, biases and state are needed ([[Beiran 2025#^c32]]).

### Against the model's assumptions, and for them

- **Against silence at rest (Q016).** Models with noise give resting activity ([[Higuchi 2022#^c10]], [[Li 2026#^c18]]), and silence cannot lower a rate or run inhibition-driven circuits ([[Shiu 2024#^c46]], [[Minnick 2026#^c43]]). No claim here measures a resting fly's firing.
- **For identical constants and signed counts.** The LIF models work for the proboscis and grooming circuits ([[Shiu 2024#^c77]]) with no tuning but one weight ([[An 2026#^c08]]). Against: [[Lappalainen 2024#^c36]], [[Liu 2022#^c21]], [[Li 2026#^c05]].
- **Glutamate (Q031).** Nothing here bears on it.

## In the project

- The kernel is the published model of Shiu et al. 2024, constant for constant: [model.rs:65](../../crates/drosophila-core/src/kernel/model.rs#L65) `pub fn shiu() -> Self {`
- It is checked against Brian2 spike for spike and against the published results on FlyWire ([[fidelity]], sections [[fidelity#2. The kernel against Brian2|2]] and [[fidelity#3. The published results on FlyWire|3]]).
- Where it departs from the published model: [[deviations]]. Where it is known not to be the fly: [[limitations]], section B. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c01|c01]] *model*. The neurons of the model are single-compartment leaky integrate-and-fire units with alpha-shaped synaptic currents.
- [[An 2026#^c08|c08]] *model*. All parameters were taken from Shiu et al. and none was tuned.
- [[An 2026#^c10|c10]] *model*. Sensory neurons are driven by independent Poisson input of weight 250 times the synaptic gain, at 100 Hz in the protocols used.
- [[An 2026#^c11|c11]] *model*. The model omits neuromodulation, electrical synapses, plasticity and morphology, and assumes no firing at rest.
- [[An 2026#^c13|c13]] *model*. Without added noise, the sugar stimulus makes 361 neurons fire, falling to 322 after removal of edges of one synapse and 269 after removal of edges of up to 10 synapses; the full model's MN9 rate is 68.3 ± 3.6 Hz.
- [[An 2026#^c27|c27]] *model*. Sugar output holds at 0.95 and 0.79 of the full model with edges of up to 5 and up to 10 synapses removed (14% and 6% of edges kept), then falls to 0.11, 0.09 and 0 at up to 20, 31 and 50.
- [[An 2026#^c31|c31]] *model*. A model neuron's response to its drive moves with the synaptic gain: the sugar output of the full model is 65.0 Hz on connectome version 783 and 68.3 Hz on 630, and 35.7 and 81.0 Hz with the gain scaled by 0.8 and 1.2.
- [[An 2026#^c32|c32]] *model*. The place of the cliff in the model's sugar output depends on the gain and so on the model's operating point: edges of up to about 13 synapses can be removed at gain 1.2, fewer than 5 at gain 0.8.
- [[An 2026#^c33|c33]] *model*. The sugar-evoked output on connectome version 783 has a lower plateau than on 630 (0.71 and 0.70 at up to 5 and 10 synapses removed, against 0.95 and 0.79) and falls at the same budget.
- [[An 2026#^c35|c35]] *interpretation*. The sugar circuit survives removal of most weak edges because 21 sensory neurons converge on it and it has 286 intermediates.
- [[An 2026#^c36|c36]] *model*. Which validated circuits the model was tested against: sugar-evoked proboscis extension and its bitter suppression, and grooming pathway specificity; visual and navigational functions were not tested.
- [[An 2026#^c37|c37]] *interpretation*. The model is called the only whole-brain model whose function has been validated experimentally.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c01|c01]] *model*. All neurons of the networks share one time constant, which is set to one so that other times are in units of it.
- [[Beiran 2025#^c02|c02]] *model*. A neuron's input follows a leaky first-order equation with the weighted rates of the other neurons, an external input and, optionally, private white noise; the rate is a function of the input.
- [[Beiran 2025#^c03|c03]] *model*. Firing rates are a non-negative smooth function of the input current, and the unknown single-neuron parameters are a gain and a bias for each neuron.
- [[Beiran 2025#^c10|c10]] *model*. In that teacher a different tonic input is given for each kind of motion, and the time constant of premotor and motor neurons is 0.2 (in the units of the study).
- [[Beiran 2025#^c11|c11]] *model*. Gains were bounded to lie between 0.5 and 5 when the larval teacher was trained.
- [[Beiran 2025#^c14|c14]] *model*. The step of the simulation was 0.1 of the single-neuron time constant, and noise of standard deviation 0.002 was injected at each step.
- [[Beiran 2025#^c19|c19]] *model*. Students for the central complex, with the right weights but gains and biases that did not come from the teacher, did not behave as ring attractors: the connectivity alone does not give a stable attractor.
- [[Beiran 2025#^c20|c20]] *model*. Recording a handful of neurons was enough to put the central-complex student in the right dynamical regime and to predict the unrecorded neurons.
- [[Beiran 2025#^c21|c21]] *model*. With the same weights but unknown gains and biases, a student trained on the teacher's task readout alone does not reproduce the teacher's single-neuron activity.
- [[Beiran 2025#^c22|c22]] *model*. In the synthetic network of 300 neurons the error for unrecorded neurons falls to the level of recorded ones when more than 30 neurons are recorded.
- [[Beiran 2025#^c23|c23]] *model*. In the larval premotor teacher the error for unrecorded neurons falls when about 10 neurons are recorded.
- [[Beiran 2025#^c24|c24]] *model*. Even when the activity of unrecorded neurons is well predicted, the gains and biases are not recovered.
- [[Beiran 2025#^c25|c25]] *model*. The predictive result held when Gaussian noise was added to the weights and spurious connections were added, the error rising smoothly with the noise.
- [[Beiran 2025#^c26|c26]] *model*. A mismatch in the shape of the activation function raises the error, strongest when the student's function has hardly any rectification.
- [[Beiran 2025#^c28|c28]] *interpretation*. Systems driven largely by neuropeptides or gap-junction coupling may be too far from the model for it to work.
- [[Beiran 2025#^c29|c29]] *interpretation*. Systems that rely on spike synchrony, on compartmentalised interactions or on specific ion channels are said to be out of reach of a rate model.
- [[Beiran 2025#^c30|c30]] *interpretation*. All results assume that the time-varying external input and the initial state are known; connectomes are not expected to constrain strongly input-driven activity when the input is not controlled.
- [[Beiran 2025#^c31|c31]] *interpretation*. The gains and biases are said not to stand for one biophysical process but for the combined effect of several.
- [[Beiran 2025#^c32|c32]] *interpretation*. Because gains and biases may reflect state-dependent modulation, parameters inferred in one state may not hold in another behavioural state.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c24|c24]] *model*. A probabilistic graph traversal from the sensory neurons treats a neuron as certain to be reached when its upstream neuron makes up 30% or more of its inputs, with a linear rise in probability below that.
- [[Berg 2026#^c40|c40]] *interpretation*. A connectome is a structural wiring diagram: functional analysis is needed to confirm what it predicts about information flow and behaviour, and it is a snapshot of the lifetime of one animal.
- [[Berg 2026#^c41|c41]] *interpretation*. The authors name brain-scale simulation studies as the recent success to build on, and expect in silico manipulation of connectivity and activity to help understand dimorphic elements.

### [[Cachero 2026]]

Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.

- [[Cachero 2026#^c08|c08]] *measurement*. A set of hemilineages of the atlas was matched to the connectome and the sizes of the hemilineages agree between the two.
- [[Cachero 2026#^c09|c09]] *measurement*. Hemilineage identity was given to over 95% of secondary neurons and 44% of primary neurons of the atlas, each hemilineage linked to groups of on average 153 neurons and 60 types of the connectome.
- [[Cachero 2026#^c10|c10]] *definition*. The markers of a hemilineage shown in Extended Data Fig. 3b are the top three genes with log2 fold change above 0.5, in more than 70% of the hemilineage's cells and fewer than 20% of the other cells of the dataset.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c01|c01]] *definition*. Local neurons are defined as neurons whose cell bodies are near the antennal lobe and whose processes are restricted to the antennal lobes.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c21|c21]] *model*. With the weights set from measured synapse counts alone and no training, the biological connectome classified a blue or a yellow circle with 92% accuracy.

### [[Davie 2018]]

Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.

- [[Davie 2018#^c13|c13]] *definition*. Cell clusters are connected to known cell types in two ways: by comparing each cluster's markers with published marker genes, and by regressing the clusters on published bulk transcriptomes of fly brain subpopulations.
- [[Davie 2018#^c14|c14]] *definition*. A cluster's marker genes were found by differential expression with Seurat's *bimod* model at default parameters; genes with an average count below 0.001 were removed before clustering.
- [[Davie 2018#^c15|c15]] *measurement*. Genes seen in bulk brain RNA-seq are seen in the single-cell data (r² = 0.918 between the two); the genes not detected in single cells are low in bulk.
- [[Davie 2018#^c16|c16]] *measurement*. The median number of genes detected per cell is 1,308 at 0 days and 810 at 50 days.
- [[Davie 2018#^c17|c17]] *measurement*. The numbers of UMIs and of genes expressed per cell fall exponentially with age in both strains, in all neuronal and glial cell types.
- [[Davie 2018#^c18|c18]] *observation*. All clusters but one (cluster 23) are reproducible between male and female brains, between the two strains, across ages and between technical replicates.
- [[Davie 2018#^c19|c19]] *observation*. Annotation gave 37 directly named cell types out of 87 clusters; most neuronal types with known markers map to a cluster.
- [[Davie 2018#^c20|c20]] *measurement*. A cluster can hold several cell types: cluster 61 has 232 cells, while about 18 neurons are labelled by R23E10-Gal4; subclustering it gave seven subclusters, one matching 66% of the labelled single cells.
- [[Davie 2018#^c21|c21]] *observation*. Kenyon cells of one mushroom body lobe could not be divided into subtypes, because they separate by age and sex, not by cell type.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c41|c41]] *interpretation*. Simulating connectomes at whole-nervous-system scale may be possible with these predictions, but adding postsynaptic receptor expression can make brain models more accurate.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c26|c26]] *interpretation*. RNA sequencing is judged not to settle which receptors a cell uses at which input: transcript and protein levels are not tied, and transcripts carry no place in the cell.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c01|c01]] *model*. The neuron is a frozen fixed-point leaky integrate-and-fire model with a membrane state u and a synaptic state g, built on the MaleCNS v1.0 connectome.
- [[FPGAFly 2026#^c02|c02]] *model*. A non-refractory neuron is updated each step by u' = u + R(1307(I-u) + 2588g) and g' = g + R(-5191g), where R is a rounding and I is the input drive.
- [[FPGAFly 2026#^c03|c03]] *model*. Every neuron has the same membrane time constant, 20 ms.
- [[FPGAFly 2026#^c04|c04]] *model*. Every neuron has the same synaptic time constant, 5 ms.
- [[FPGAFly 2026#^c05|c05]] *model*. A neuron spikes when its membrane state u' exceeds 896 (a fixed-point number with seven fractional bits), and is then reset to u = g = 0.
- [[FPGAFly 2026#^c06|c06]] *model*. After a spike a neuron is refractory for 22 steps, 2.2 ms at a step of 0.1 ms.
- [[FPGAFly 2026#^c07|c07]] *model*. A refractory neuron holds u = g = 0 and does not take up a delivered event.
- [[FPGAFly 2026#^c08|c08]] *model*. All synapses share one delay of 18 steps, 1.8 ms.
- [[FPGAFly 2026#^c09|c09]] *model*. A delivered event adds the connection's weight w to the target's synaptic state g, so a connection's effect is one fixed amount for each presynaptic spike.
- [[FPGAFly 2026#^c10|c10]] *model*. The connections are stored as 25.6M neuron-pair connections, each with a signed 18-bit weight.
- [[FPGAFly 2026#^c11|c11]] *model*. Neurons receive input only from spikes through weights and, for the lamina, a constant background drive I; a pulse encoder drives 3335 visual input neurons from an image.
- [[FPGAFly 2026#^c12|c12]] *model*. The model saturates and quantizes each neuron's states on every delivered event, so that the order in which events arrive changes the trajectories.
- [[FPGAFly 2026#^c13|c13]] *model*. The range of u and g treated as normal is u from -4096 to 896 and g from -1024 to 1023; states outside it can occur and are clipped or quantized.
- [[FPGAFly 2026#^c15|c15]] *model*. Compressing each neuron's state to a shared 24-bit code keeps the compressed model close to the uncompressed one: population correlation in 5 ms bins 0.9904 to 0.9995 and firing-rate mean absolute error over active neurons 0.0709 to 0.231 Hz, with an exact spike match of 42.17%.
- [[FPGAFly 2026#^c16|c16]] *model*. A model in which independent fixed-point fields of 24 bits hold the states suppresses 62.6% of spikes and loses its population dynamics (correlation as low as -0.0017).
- [[FPGAFly 2026#^c17|c17]] *model*. The model, run on the readout task, classifies 16x16 MNIST images at 86.91% accuracy from 554 selected neurons by a linear readout.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c07|c07]] *model*. The model gives the whole cell one value each of specific membrane resistance, capacitance and intracellular resistivity, passive and uniform, fitted to the cell's responses.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c01|c01]] *model*. The neurons are multi-compartment Hodgkin-Huxley models and each chemical synapse is a double exponential decay synapse.
- [[Higuchi 2022#^c02|c02]] *model*. The model has 18,728 neurons and 344,861 synapses, an average of 36.8 synapses per neuron, with a fat-tailed distribution of synapses over neurons.
- [[Higuchi 2022#^c03|c03]] *model*. The number of output synapses of each neuron was set to about 10 to 100: each neuron's number of synapses was normalized into that range.
- [[Higuchi 2022#^c04|c04]] *model*. The existence and number of synapses between two neurons come from Peter's rule: more synapses where the output (axon) and input (dendrite) regions of two neurons are closer.
- [[Higuchi 2022#^c08|c08]] *model*. The "Resting State" is defined as no external input such as sensory input, and was produced by injecting Gaussian white noise current into every cell.
- [[Higuchi 2022#^c09|c09]] *model*. The noise current was injected into one compartment per cell: the centre of a local interneuron, or the end of a dendrite for other neuron types.
- [[Higuchi 2022#^c10|c10]] *model*. In the Resting State simulation the average spike firing rate was 3.2 Hz with a spread of 8.6 Hz.
    - supported by [[Higuchi 2022#^c11]]
- [[Higuchi 2022#^c11|c11]] *interpretation*. The model's resting rate is judged to reproduce the overall behaviour of resting neurons in the fly brain, by comparison with a reported mean rate of 4 ± 0.7 Hz for antennal lobe projection neurons and 4.0 to 16.8 Hz for antennal lobe local interneurons.
    - supports [[Higuchi 2022#^c10]]
- [[Higuchi 2022#^c12|c12]] *model*. The projection neurons and local interneurons of the antennal lobe were given their physiological properties by adjusting maximal conductances of Na+, K+, Ca2+ and AHP channels heuristically; the other neurons were built as the rest of the model.
- [[Higuchi 2022#^c13|c13]] *model*. Olfactory receptor neurons were built as rods and driven by Poisson processes to reproduce time courses reported for coeloconic sensilla.
- [[Higuchi 2022#^c14|c14]] *model*. A standard spike-timing dependent plasticity rule was implemented in the mushroom body lobes, and the synaptic weights between Kenyon cells and MBON6 rose during training with a reward signal on dopamine neurons.
- [[Higuchi 2022#^c15|c15]] *interpretation*. Many biophysical parameters of the model are not known: the spatial distribution and kinetics of ion channels, and the synaptic weights of each synapse, were determined heuristically, and the authors expect error in them.
- [[Higuchi 2022#^c16|c16]] *model*. A time step of 0.25 ms in place of 0.025 ms let the model run 1 s of activity in 0.97 s on Fugaku.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c40|c40]] *model*. Each motoneuron is modelled as a single compartment with sodium and potassium currents and a leak, fitted to the channels measured in these cells.
- [[Hurkey 2023#^c58|c58]] *model*. The model's parameters come from a published motoneuron model, corrected from its authors' code, and were then checked against current-clamp and voltage-clamp recordings made in the authors' laboratory.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c01|c01]] *model*. The model neurons are leaky integrate-and-fire units, integrated by Euler's method with a step of 0.1 ms.
- [[Kakaria 2017#^c17|c17]] *model*. Each spike upstream of an E-PG gives it the current of one postsynaptic current, and a cue is represented by Poisson spikes at rates peaking at 120 Hz in some E-PG inputs.
- [[Kakaria 2017#^c20|c20]] *model*. Every neuron is assumed to have the same integration and firing dynamics, though the authors note that dynamics can differ widely with ion channel expression.
- [[Kakaria 2017#^c21|c21]] *model*. The constants were chosen to match a generic spiking neuron, and the authors say they agree with various Drosophila measurements or with measurements of PB neurons in other species.
- [[Kakaria 2017#^c34|c34]] *model*. The model was checked only against the published calcium recordings of the E-PG neurons, qualitatively, by the likeness of its bump behaviours.
- [[Kakaria 2017#^c35|c35]] *interpretation*. The authors name three assumptions of the model that may not hold: the direction of information flow, that overlap means connection, and that a contact is a functional synapse.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c01|c01]] *model*. Every neuron is a passive, leaky, linear, non-spiking cell; the choice is made because many neurons in the early visual system do not spike.
- [[Lappalainen 2024#^c02|c02]] *model*. A neuron is one electrical compartment, on the ground that a single compartment was found a good approximation for the small neurons of the optic lobe.
- [[Lappalainen 2024#^c04|c04]] *model*. Each neuron's voltage follows a first-order equation: the time constant times the rate of change of voltage equals minus the voltage plus the summed synaptic input, plus a resting potential, plus an external input. The authors call it mathematically equivalent to common firing-rate models.
- [[Lappalainen 2024#^c21|c21]] *model*. Voltages and currents of the model are in arbitrary units.
- [[Lappalainen 2024#^c22|c22]] *model*. Only two constants per cell type and one scale factor per type-to-type connection are free, which reduces 45,669 neurons and 1,513,231 connections to 734 free parameters.
- [[Lappalainen 2024#^c25|c25]] *model*. Resting potentials were additionally trained, for 150,000 iterations, with a penalty on the time-averaged response of the central cell of every type, so as to give configurations with activity that is neither zero nor exploding in any neuron.
- [[Lappalainen 2024#^c27|c27]] *model*. At the start of each training epoch the network is set to a steady state after 500 ms of grey screen, and flash and edge tests also begin from a steady state after grey.
- [[Lappalainen 2024#^c28|c28]] *model*. The voltage handed to the decoder is rectified, so that the network does not use negative values to carry information.
- [[Lappalainen 2024#^c29|c29]] *model*. No integration step smaller than 20 ms gave better task performance or more realistic tuning.
- [[Lappalainen 2024#^c30|c30]] *model*. The median ensemble predicts the correct ON or OFF preference for all 32 cell types whose preference is known, and the best-performing single model gets 30 of the 32.
- [[Lappalainen 2024#^c31|c31]] *model*. The ensemble predicts that T4 cells are ON-motion selective and T5 cells OFF-motion selective, and no motion tuning in the inputs to T4 and T5.
- [[Lappalainen 2024#^c32|c32]] *model*. The model gets the response of one cell type wrong: Tm4 is predicted to depolarize in the single-ommatidium flash test, which the authors call incorrect; the temporal response of every other tested cell type was correct.
- [[Lappalainen 2024#^c33|c33]] *model*. Models with random cell and synapse parameters but the full connectome predict preferred contrast well and direction selectivity poorly.
- [[Lappalainen 2024#^c36|c36]] *model*. Merging all 37 excitatory, 22 inhibitory and 4 mixed cell types into three types, with shared time constants, resting potentials and unitary synapse strengths, gave predictions as poor as those of random parameters.
- [[Lappalainen 2024#^c37|c37]] *model*. Models with a lower task error predict direction selectivity better.
- [[Lappalainen 2024#^c38|c38]] *model*. The ensemble of 50 trained models found a variety of parameter configurations, and for many cell types their predicted responses fall into clusters (for T4c, three: two direction-selective with opposite preferences and one not tuned).
- [[Lappalainen 2024#^c41|c41]] *interpretation*. The model cannot account for electrical synapses, nonlinear chemical synapses or neuromodulation.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c01|c01]] *model*. Each model neuron is a first-order rate unit driven by the rates of its connectome inputs and by its own independent noise.
- [[Li 2026#^c02|c02]] *model*. The activation is a rectifier, so a neuron's rate cannot be negative and is zero when its summed input is zero or below.
- [[Li 2026#^c03|c03]] *model*. The sign of a connection is the sign of the sending neuron, frozen from the predicted neurotransmitter, and only its magnitude is learned.
- [[Li 2026#^c05|c05]] *model*. Every connection has its own learned strength: about 1.5 x 10^7 magnitudes, one for each synapse pair, are free parameters beside each neuron's time constant. Strength is not the number of contacts times one weight.
- [[Li 2026#^c06|c06]] *model*. Each neuron has its own time constant, a free parameter initialised from independent uniform draws and refined during training.
- [[Li 2026#^c07|c07]] *model*. The model is integrated with an exponential Euler step of 1/1.2 s, the imaging interval.
- [[Li 2026#^c08|c08]] *model*. The drive is a scalar noise scale and a scalar offset, shared by all neurons, plus independent standard Gaussian noise for each neuron at each step.
- [[Li 2026#^c09|c09]] *model*. The model leaves out gap junctions, graded transmission and neuropeptide signalling, which FlyWire v783 does not give, and has no variable for neuromodulatory state, which is folded into the fixed effective weights.
- [[Li 2026#^c10|c10]] *interpretation*. The authors name the omissions of gap junctions, graded transmission and neuromodulation as shaping whole-brain computation, and say the mechanisms found are hypotheses for in vivo testing.
- [[Li 2026#^c11|c11]] *model*. The target the model is fitted to is a deconvolution of neuropil calcium traces, with a GCaMP6s decay time constant of 1.5 s taken as a pure decay.
- [[Li 2026#^c12|c12]] *model*. The deconvolved target is rescaled so that its mean over all neuropils and times is 1 Hz; the unit of the model's rates is therefore set by convention, not measured.
- [[Li 2026#^c18|c18]] *model*. With every part of the connectome kept, the fitted model reaches a loss of about 0.25 and a correlation of about 0.8 with the recorded neuropil traces on the half of the recording it was trained on and then run against.
- [[Li 2026#^c19|c19]] *model*. On the held-out half of the recording the model's functional connectivity correlates with the recorded one at r = 0.423, against r = 0.473 between the recording's own two halves.
- [[Li 2026#^c24|c24]] *model*. Avalanche durations in the model's neuropil rates follow a power law with exponent 1.67 (KS = 0.09), close to the recording; in single neurons of the model the exponent is steeper, 2.79 (KS = 0.01).
- [[Li 2026#^c28|c28]] *model*. In the model, the outgoing synapses of the 14 neuropils of source cluster S1 (medulla, lobula, lobula plate, ventrolateral neuropils, fan-shaped body, among others) are needed for bounded activity: with S2, S3 or both kept and S1 ablated, rates leave the bounded regime.
- [[Li 2026#^c29|c29]] *model*. The model has no clipping or saturation at any stage; losses above 10^16 are numerical divergence of the rates after perturbations that break excitation-inhibition balance.

### [[Lin 2022]]

A review of whole-brain imaging in C. elegans, adult and larval Drosophila and larval zebrafish. No data of its own; every result on the fly is reported from other studies, by calcium imaging.

- [[Lin 2022#^c01|c01]] *interpretation*. The same connectome can give rise to functional correlations between neurons and between brain regions that change dramatically with environmental context and behavioural state; the wiring diagram alone does not fix them.
- [[Lin 2022#^c02|c02]] *interpretation*. The computational properties of the brain are held to lie in synaptic and in non-synaptic pathways of communication, across spatial scales from micro-circuits to the whole nervous system and temporal scales from seconds to a lifetime.
- [[Lin 2022#^c03|c03]] *interpretation*. Connectomes combined with whole-brain activity at the cellular and synaptic level are held to be essential for modelling brain activity.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c15|c15]] *anatomy*. Of 127,978 neurons, 77,607, about two in three, take part in at least one reciprocal connection, and the probability that a connection has a returning connection is 0.138.
- [[Lin 2024#^c16|c16]] *anatomy*. The brain is highly recurrent: 93.3 percent of neurons are in one strongly connected component, in which the average shortest directed path is 4.42 hops and every neuron is reachable within 13.
- [[Lin 2024#^c29|c29]] *model*. The information-flow model used to rank neurons by distance from sensory inputs ignores the sign of connections and takes the chance of a neuron joining the traversed set as rising linearly with the fraction of its synapses coming from neurons already in it.
- [[Lin 2024#^c31|c31]] *interpretation*. The authors write that the synaptic connectome is not a complete picture of information flow, and that the direction of information flow in a given circuit must be settled by experiment.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c21|c21]] *model*. Single-compartment models fitted to all uEPSP amplitudes with one set of constants gave a root-mean-square error of 0.95 mV, underpredicting dendritic and overpredicting axonal uEPSPs.
- [[Liu 2022#^c22|c22]] *model*. Multi-compartment models built from the hemibrain morphology and synapse locations, with the same constants for every LHN, predicted the uEPSP amplitudes with a root-mean-square error of 0.68 mV.
- [[Liu 2022#^c27|c27]] *model*. The biophysical constants are assumed uniform within and between neurons; whole-cell properties vary only through size and shape.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c13|c13]] *model*. The networks are not intended to correspond to the anatomy of the fly's action-selection circuits; they are meant as predictions about emergent dynamics.
- [[Maesani 2015#^c25|c25]] *model*. The fit was scored by a normalised cost that is 0 for a perfect match and 1 for a virtual fly that is always walking or always stationary.
- [[Maesani 2015#^c37|c37]] *interpretation*. The authors state that the anatomy and physiology of the fly's action-selection circuits are not yet well enough known to build detailed models, and that relying on one type of network model is a limit.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c01|c01]] *model*. The neuron is a leaky integrate-and-fire unit whose voltage and synaptic variable obey two first-order equations, with the synaptic variable added to the voltage and no other current.
- [[Minnick 2026#^c02|c02]] *model*. The resting potential of every neuron is −52 mV.
- [[Minnick 2026#^c03|c03]] *model*. The membrane time constant of every neuron is 20 ms.
- [[Minnick 2026#^c04|c04]] *model*. The time constant of the synaptic variable of every neuron is 5 ms.
- [[Minnick 2026#^c05|c05]] *model*. A neuron spikes when its voltage exceeds −45 mV, and is then reset to −52 mV with its synaptic variable set to zero.
- [[Minnick 2026#^c06|c06]] *model*. After a spike a neuron is refractory for 2.2 ms, and synaptic input in that time is discarded.
- [[Minnick 2026#^c07|c07]] *model*. A presynaptic spike reaches the postsynaptic neuron 1.8 ms later, for every connection.
- [[Minnick 2026#^c08|c08]] *model*. The size of a synaptic step is the number of synapses of the connection times a sign times 0.275 mV, the same weight for every synapse.
- [[Minnick 2026#^c09|c09]] *model*. The one parameter of the original brain model that was fitted is the synaptic weight, set so that sugar input drives the proboscis motor neuron.
- [[Minnick 2026#^c14|c14]] *model*. 42.5% of all synapses of the network carry an inhibitory sign under this rule.
- [[Minnick 2026#^c15|c15]] *anatomy*. The network has 172,433 neurons, 11.75 million connections and 35.7 million synapses.
- [[Minnick 2026#^c17|c17]] *model*. Sensory and visual-projection neurons are driven spike for spike with no refractory period, and each Poisson event raises a driven neuron by 68.75 mV, so that it fires at every event outside its refractory period.
- [[Minnick 2026#^c18|c18]] *model*. With the refractory period, a drive of rate r gives r/(1 + 0.0022 r) spikes per second, 259 spikes per second at 600 Hz.
- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.
- [[Minnick 2026#^c21|c21]] *interpretation*. Each of these omissions is known to matter, by the authors' account.
- [[Minnick 2026#^c22|c22]] *model*. The network with no input is silent: the as-read network fires none of its Kenyon cells when started from silence.
- [[Minnick 2026#^c23|c23]] *model*. With no receptor input, after a warm-up, the as-read network still fires 67% of its Kenyon cells, and 5 Hz of receptor input switches the activity on so that it stays on once the input is removed.
- [[Minnick 2026#^c24|c24]] *model*. The as-read network fires 68% of its Kenyon cells to either of two odours of five glomeruli each, and 74% of the projection neurons.
- [[Minnick 2026#^c27|c27]] *model*. Scaling the output of the cholinergic local neurons to 0.15 of its value brings the Kenyon-cell activity into the range measured in the fly.
- [[Minnick 2026#^c28|c28]] *model*. Scaled by gains 1, 0.5, 0.25, 0.15, 0.1, 0.075, 0.05 and 0, the share of Kenyon cells active falls from 43% to 1.8%, and below the gain of 1 the matched code follows its input (4.2% at 0 Hz, 8.3% at 5 Hz, 43% at 40 Hz, 68% at 120 Hz).
- [[Minnick 2026#^c33|c33]] *model*. Taste: sugar receptor neurons supply 7.6% of the proboscis motor neuron MN9's input synapses, and driving them fires MN9 at 1.9 Hz at 200 Hz drive and not at 100 Hz or below.
- [[Minnick 2026#^c38|c38]] *model*. Every pathway tested onto an identified neuron conducts at some drive if it supplies at least 2% of that neuron's input, and the seven supplying 0.03% or less do not.
- [[Minnick 2026#^c40|c40]] *model*. Of the 15 pathways of known behavioural role, seven conduct, die under the shuffle and carry the sign measured in the animal; four fail.
- [[Minnick 2026#^c43|c43]] *model*. Adding independent Poisson input of 2 to 10 Hz to every neuron keeps LPLC2 driving the giant fibre (24.5, 14.2 and 5.2 Hz above control at 2, 5 and 10 Hz) and lets the steering neurons act by suppression.
- [[Minnick 2026#^c45|c45]] *model*. Spikes cross the silent network from the receptor neurons to the leg motor pools within 24 ms of a 60 ms odour pulse (lateral horn and descending neurons within 12 ms, mushroom body within 18 ms).
- [[Minnick 2026#^c46|c46]] *model*. Driving each region alone at 40 Hz makes 139 of the 552 region pairs respond at 0.1 Hz per neuron or more, a sparser map than the 358 pairs joined by synapses.
- [[Minnick 2026#^c47|c47]] *model*. In the body, the intact network's mushroom body fires 1.93 spikes per neuron per 50 ms step with 77% of its neurons active, and the lateral horn 1.30, while the receptor neurons are driven at about 5.9 spikes per step.
- [[Minnick 2026#^c48|c48]] *model*. With the rewired network the mushroom body is silent under the same receptor drive (0.006 spikes per neuron, 2% active).
- [[Minnick 2026#^c49|c49]] *model*. The model fly keeps walking in all conditions: 97.2%, 99.6% and 99.2% of time moving (intact, rewired, lesioned), at median speeds of 8.9, 12.8 and 11.8 mm/s.
- [[Minnick 2026#^c50|c50]] *model*. The body is driven through hand-written rules: receptor rate 120 ± 80a Hz with a the left-right odour asymmetry, looming input 250 times the dark fraction capped at 150 Hz, and a loop of 50 ms.
- [[Minnick 2026#^c51|c51]] *model*. The body is coupled to the network by two hand-written rules with fixed constants, so that the embodied claims test only what the connectome supplies to them.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c01|c01]] *model*. Each neuron of the network is a leaky integrator whose voltage is driven by its resting potential, by the weighted rectified voltages of its presynaptic neurons, by an external input and by noise.
- [[Ozdil 2026#^c02|c02]] *model*. The only neurons that receive an external input are the Johnston's organ neurons JO-C, JO-E and JO-F (the optogenetic stimulus and fictive sensory feedback); every other neuron has none, so nothing drives it but the network and noise.
- [[Ozdil 2026#^c03|c03]] *model*. Each neuron has intrinsic noise drawn from a normal distribution with mean 0 and the second parameter 0.01 (as the source writes it, N(0,0.01)).
- [[Ozdil 2026#^c05|c05]] *model*. Resting potentials are first drawn from a normal distribution with mean 40 mV and standard deviation 5 mV, with a floor of 0 mV, and are then trained; neurons of the same cluster share one.
- [[Ozdil 2026#^c06|c06]] *model*. The membrane time constant is set to 30 ms for every neuron at the start of training, is trained, and is kept between 0 and 150 ms.
- [[Ozdil 2026#^c07|c07]] *model*. The weight of a connection is the sign of the sending neuron's transmitter, times a trained non-negative strength, times the natural logarithm of the average synapse count between the two cell types.
- [[Ozdil 2026#^c11|c11]] *model*. Neurons of a cluster are all excitatory or all inhibitory; the clustering was chosen so that this holds.
- [[Ozdil 2026#^c12|c12]] *model*. The 827 neurons are grouped by the similarity of their connections into 104 clusters, and the neurons of a cluster share every neuron parameter and every synaptic strength.
- [[Ozdil 2026#^c13|c13]] *model*. The trained model has 208 parameters for neuron dynamics (a resting potential and a time constant for each of 104 clusters) and 624 for weights, 832 in all; it is trained by backpropagation through time with AMSGrad, learning rate 10⁻⁴, batch size 16, 5000 iterations, at a 1 ms time step.
- [[Ozdil 2026#^c14|c14]] *model*. The model is trained so that the movement read from motor-neuron voltages matches measured head and antennal pitch; the measured data are from flies being stimulated, and the loss counts only the stimulus periods.
- [[Ozdil 2026#^c15|c15]] *model*. The model was checked against measured head and antennal movement on held-out trials; training converged to small loss values in all 30 seeds.
- [[Ozdil 2026#^c16|c16]] *model*. Networks with the connection counts symmetrised to the larger of each left-right pair, or shuffled in their targets, had the smallest test errors; the network with the smaller count of each pair did worst; the unsymmetrised connectome was in between.
- [[Ozdil 2026#^c18|c18]] *anatomy*. The antennal grooming network has 827 neurons and 2195 connected pairs, a sparsity of 0.3%.
- [[Ozdil 2026#^c21|c21]] *model*. In 6 of the 30 trained models (10, 11, 13, 16, 22, 23) the motor neuron aMN4 responded on the side opposite to the more strongly stimulated antenna; the other models were not used for the screen.
- [[Ozdil 2026#^c22|c22]] *model*. In the three models studied further (11, 16 and 22), a slight asymmetry of the left and right JO-F input gave a fully unilateral aMN4 response, and equal input gave no aMN4 activity.
- [[Ozdil 2026#^c23|c23]] *model*. The input to JO-F in the screens is a pair of current values (left, right), for instance (1.5, 1.5) for symmetric input, (3, 5) for the silencing screen, and (10, 0) added to one neuron in the activation screen, for 2 s.
- [[Ozdil 2026#^c24|c24]] *model*. A neuron is silenced in the model by setting all its postsynaptic connections to zero.
- [[Ozdil 2026#^c27|c27]] *model*. Some neurons or clusters of the model (the inhibitory DN52 and c62, and the neck premotor cluster c64) are inactive in the intact network during JO-F stimulation, and others were not effective when silenced, which the authors put down to redundancy or to inactivity.
- [[Ozdil 2026#^c31|c31]] *model*. The authors designed the free parameters so that they start in plausible ranges, to keep any group of neurons from dominating the network by abnormally high activity at the start.

### [[Ozel 2021]]

Female Canton-S, dissected within 3 days of eclosion (adult) or at set pupal stages (P15 to P70), 25 °C; optic lobes only; single-cell RNA sequencing (10x Chromium), 109,743 adult cells; clusters matched to cell types by correlation with bulk transcriptomes of sorted types and by marker stainings.

- [[Ozel 2021#^c01|c01]] *measurement*. The adult optic lobe clusters were matched to named cell types by the Pearson correlation between a cluster's average gene expression and published bulk transcriptomes of purified types; 53 of the 54 types with a bulk transcriptome found a cluster, and LPi3-4 did not.
- [[Ozel 2021#^c02|c02]] *measurement*. A cluster was taken as the match of a bulk-sequenced type when the best correlation exceeded the second best by at least 0.05; LC16 matched with a gap of only 0.03, which is put down to the likeness of the LC types' transcriptomes.
- [[Ozel 2021#^c03|c03]] *measurement*. Eight further types (LC12, LC14, LC17, Pm1, T2a, TmY4, TmY8, TmY14) were assigned to clusters from the binarized expression of combinations of protein markers seen by antibody or reporter line, not by correlation with a transcriptome.
- [[Ozel 2021#^c04|c04]] *measurement*. 61 of the 172 adult neuronal clusters were identified with a named cell type; the others carry no type name.
- [[Ozel 2021#^c05|c05]] *observation*. Rare types were resolved: Dm4 and Dm1, about 40 cells each in an optic lobe, each had its own cluster.
- [[Ozel 2021#^c06|c06]] *interpretation*. A gene's transcript count is not read as protein: the transcript level matching a given amount of protein can differ up to 50 fold from one gene to another, so a binarized ON or OFF call is used to say whether a gene is expressed in a cluster.
- [[Ozel 2021#^c07|c07]] *definition*. Mixture modelling calls a gene ON or OFF in each cluster by the probability that its level belongs to the ON state, found by comparing many cell types; for a gene with a single state across types, ON or OFF is decided against the distribution of levels in confidently two-state genes.
- [[Ozel 2021#^c08|c08]] *definition*. For binarization each cluster was split into two pseudo-replicates, each the averaged non-normalized expression of half the libraries; the ambient-RNA cluster 192 and, at P15, neuroblasts, ganglion mother cells and immature neurons were left out.
- [[Ozel 2021#^c09|c09]] *observation*. Binarization can be wrong: a gene with three or more levels of expression can have an intermediate level called ON or OFF wrongly, and a gene not expressed in the optic lobe can be called ON in a cluster where a few cells carry a stray UMI of it; unimodal genes, which are the ones that can be falsely ON, are 6.4% of the genes of the adult dataset.
- [[Ozel 2021#^c10|c10]] *definition*. For a two-state gene, the share of cells with at least one UMI of the gene in the clusters where it is ON (freq_cell_ON) is the measure of how far an ON call can be trusted: the higher, the more sure.
- [[Ozel 2021#^c11|c11]] *observation*. Ambient RNA released by glia broken in dissociation shows up in the data: one cluster (192) is mostly low-quality transcriptomes from such RNA, and 4 of the 172 neuronal clusters (38, 85, 102, 120) probably hold much low-quality material.
- [[Ozel 2021#^c12|c12]] *observation*. The transcriptomes of the LC types are very similar, so that their clusters are separated with small correlation gaps.
- [[Ozel 2021#^c13|c13]] *observation*. T4 and T5 neurons (eight subtypes) matched one cluster in the adult, and Dm3 and Tm9 were split in two only at P50 and earlier; classifiers trained on the P50 subgroups of Dm3 and Tm9 did not carry back onto adult clusters (out-of-bag error above 20%).
- [[Ozel 2021#^c14|c14]] *interpretation*. Cell-type identification from adult transcriptomes alone can miss types that differ in morphology and connectivity but converge to one transcriptome in the adult.
- [[Ozel 2021#^c15|c15]] *observation*. Dorsal and ventral subtypes of Tm9, Tm4 and one unnamed cluster (62) differ in only a few genes (Wnt4, Wnt10, mamo, frizzled and a few others out of thousands) and do not form separate clusters in the adult.
- [[Ozel 2021#^c16|c16]] *observation*. Two transient neuron populations, absent from the adult, express the vesicular transporter portabella (prt) with Follistatin and dimmed.
- [[Ozel 2021#^c17|c17]] *observation*. Genes for synapse formation and for membrane potential are upregulated in neurons around P50 to P70, and adult markers are dominated by energy metabolism terms.
- [[Ozel 2021#^c18|c18]] *definition*. Summary tables of average expression, binarized expression and differentially expressed genes are given for all clusters at all stages, besides the annotated objects with raw data.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c01|c01]] *model*. The connectome matrix has, for each pair of neurons, the number of synapses from the sending to the receiving neuron times a sign, and any connection of fewer than five synapses is set to zero.
- [[Pospisil 2024#^c05|c05]] *model*. In the simulation that tests the estimator, the weights between neurons are set proportional to the synapse count, positive for excitatory and negative for inhibitory synapses.
- [[Pospisil 2024#^c06|c06]] *model*. The whole-brain estimator test used 121,327 connected neurons.
- [[Pospisil 2024#^c09|c09]] *model*. In the whole-brain dynamics analysis the weight matrix is the scaled, signed synaptic count matrix, and activity follows a linear recurrent rule, each step the matrix times the last.
- [[Pospisil 2024#^c10|c10]] *model*. The matrix of signed counts is "scaled for stability" before use as the prior mean and in the eigendecomposition.
- [[Pospisil 2024#^c13|c13]] *model*. The eigencircuit simulations use a discrete step of 10 ms and a sampling period of 1 ms, with a rectifying nonlinearity on the activity plus input.
- [[Pospisil 2024#^c15|c15]] *model*. The circuit simulations are driven by a step input to chosen neurons, of a hand-tuned size and lasting 150 ms: a maximum of 0.01 in the opponent motion circuit, and 0.01 to the winner and 0.006 to the others in the ellipsoid body circuit.
- [[Pospisil 2024#^c17|c17]] *model*. In the toy conductance model the firing rate is a sigmoidal function of membrane voltage, the reversal potential of all synapses is 0 mV so that all are excitatory, and the conductances between neurons are drawn from a uniform distribution of 0.01 to 0.02.
- [[Pospisil 2024#^c19|c19]] *model*. In the toy conductance model, when the average voltages of neurons are similar the linear effect between neurons is close to proportional to the conductance (r² = 0.87); when the average voltages differ widely the two are not proportional.
- [[Pospisil 2024#^c21|c21]] *interpretation*. The parameters needed to evaluate the fly's dynamics, including average voltage, membrane time constants and postsynaptic currents of the synapse types, are not available.
- [[Pospisil 2024#^c22|c22]] *model*. In the conductance model the effect of a perturbation varies with the state of the network.
- [[Pospisil 2024#^c24|c24]] *model*. A hand-tuned conductance simulation is kept stable by choice: the authors state that they tuned it so that dynamics are stable, and that a stronger stimulation would push it into chaotic regimes.
- [[Pospisil 2024#^c25|c25]] *interpretation*. The two circuits are checked against earlier accounts only qualitatively and by simulation; the authors say the dynamical mechanisms "remain untested" and that the recovery of known sub-circuits is "a mild confirmation" of an untested assumption.
- [[Pospisil 2024#^c26|c26]] *model*. The eigenvalues of the signed-count matrix decay slowly: the 1,000th has about a tenth of the magnitude of the largest.
- [[Pospisil 2024#^c29|c29]] *model*. In the opponent motion circuit, simulated drive of VCH and DCH from one side kept them active, and the same drive to both sides suppressed them.
- [[Pospisil 2024#^c30|c30]] *interpretation*. Identifying biophysically realistic models of neural dynamics from the connectome and measured activity is stated to be outside what was done.
- [[Pospisil 2024#^c31|c31]] *interpretation*. The analysis that gives the high dimension of the dynamics assumes private white-noise input to each neuron, which the authors say may correspond to a resting state with each neuron firing stochastically at a similar rate.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c01|c01]] *model*. Every neuron is a leaky integrate-and-fire neuron whose synaptic currents decay exponentially.
- [[Schuecker 2017#^c02|c02]] *model*. All neurons in one population are given identical parameters.
- [[Schuecker 2017#^c17|c17]] *model*. Inputs not in the model (from subcortical and non-visual cortical areas) are replaced by Poisson spike trains whose rate is one free, global parameter.
- [[Schuecker 2017#^c18|c18]] *observation*. With the original external drive, excitatory populations 5E and 6E in most areas are almost or wholly silent, unlike empirical data, while layers 2/3 and 4 reach realistic activity.
- [[Schuecker 2017#^c27|c27]] *interpretation*. The method needs only two weak constraints on activity, that no population is silent and that the network is globally stable, and these suffice to obtain realistic layer- and area-specific rates.
- [[Schuecker 2017#^c32|c32]] *measurement*. After the connectivity was changed, the model could be driven at 1.125 times the original drive with inhibition reduced to g = -11; population 5E then fires at 3.0 spikes/s on average and 6E at 0.4 spikes/s.
- [[Schuecker 2017#^c33|c33]] *measurement*. All populations of the modified model fire between 0.05 and 30 spikes/s, where in the original model a considerable fraction of excitatory neurons were silent.
- [[Schuecker 2017#^c34|c34]] *observation*. The mean-field prediction of population rates agrees closely with the full spiking simulation, apart from small differences attributed to the Poisson-statistics assumption.
- [[Schuecker 2017#^c35|c35]] *model*. The mean-field theory requires high indegrees and small synaptic efficacies, which the multi-area model satisfies.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c18|c18]] *interpretation*. Inhibiting single second-order neurons reduced proboscis extension to sucrose but inhibiting single third-order or premotor neurons did not, and every neuron of the circuit elicits extension on activation; the authors conclude that several routes lead from sugar GRNs to MN9.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c01|c01]] *model*. The model is a leaky integrate-and-fire network with alpha-synapse dynamics: three equations, one for the membrane potential, one for a conductance variable that decays, and a jump of that variable at each presynaptic spike.
- [[Shiu 2024#^c02|c02]] *model*. The membrane potential v of neuron i relaxes towards the resting potential plus the conductance variable g, with the membrane time scale T_mbr.
- [[Shiu 2024#^c03|c03]] *model*. The conductance variable g decays exponentially with the time scale tau.
- [[Shiu 2024#^c04|c04]] *model*. When neuron j fires, g of each postsynaptic neuron i is increased by the connection weight w(j,i).
- [[Shiu 2024#^c05|c05]] *model*. A change in g changes the potential that the neuron decays towards; once g has decayed back to 0 the membrane potential decays back to rest.
- [[Shiu 2024#^c15|c15]] *model*. The synaptic weight W_syn, the change in the receiving neuron's potential from one synapse, is 0.275 mV, and is the single free parameter of the model.
- [[Shiu 2024#^c16|c16]] *model*. W_syn was chosen so that activation of sugar-sensing neurons at 100 Hz gave roughly 80 percent of maximal MN9 firing.
- [[Shiu 2024#^c17|c17]] *model*. All other parameters are taken from earlier modelling or electrophysiology, the synapse counts from FlyWire and the transmitters from predictions.
- [[Shiu 2024#^c22|c22]] *model*. The conductance variable g starts at 0 mV when the network is initialised and after the neuron fires.
- [[Shiu 2024#^c23|c23]] *model*. Every neuron is treated identically as a spiking neuron; morphology and the dynamics of different receptors are ignored.
- [[Shiu 2024#^c24|c24]] *model*. The baseline firing of each neuron in the model is 0 Hz.
- [[Shiu 2024#^c36|c36]] *model*. Experimenter-driven neurons are given Poisson-distributed input, in 30 simulations of 1,000 ms for each experiment.
- [[Shiu 2024#^c37|c37]] *model*. Sugar-sensing neurons were driven at 10 to 200 Hz and water-sensing neurons at 20 to 260 Hz, on the left side only.
- [[Shiu 2024#^c38|c38]] *model*. 147 Johnston's organ neurons were driven at 20 to 220 Hz to model the antennal grooming circuit.
- [[Shiu 2024#^c39|c39]] *definition*. A neuron counts as activated if it fires at more than 0 Hz.
- [[Shiu 2024#^c40|c40]] *interpretation*. Absolute firing rates of the model are unlikely to be accurate; the authors read differences between conditions across a range of input rates instead.
- [[Shiu 2024#^c41|c41]] *definition*. Computational silencing of a neuron is done by removing all its output.
- [[Shiu 2024#^c42|c42]] *model*. The model does not include gap junctions, non-spiking neurons, internal state or long-range neuropeptides.
- [[Shiu 2024#^c44|c44]] *model*. The model does not account for neuropeptides or neuromodulation.
- [[Shiu 2024#^c46|c46]] *interpretation*. The model is expected to simulate poorly circuits with extensive basal inhibition (because basal firing is zero) and circuits with extensive neuromodulation or extrasynaptic signalling.
- [[Shiu 2024#^c47|c47]] *interpretation*. Precise dynamics may be poorly simulated by the model.
- [[Shiu 2024#^c54|c54]] *model*. Of the 127,400 neurons modelled, 45 respond to 10 Hz sugar-neuron activation and 455 to 200 Hz.
- [[Shiu 2024#^c55|c55]] *observation*. Silencing single neurons changed MN9 firing most when the sugar neurons were driven at low rates, which the authors read as more redundancy at stronger stimulation.
- [[Shiu 2024#^c57|c57]] *observation*. Unilateral sugar-neuron activation drives the MN9 on the opposite side more strongly than the MN9 on the same side, as in fly behaviour.
- [[Shiu 2024#^c58|c58]] *observation*. The model predicts that all ten cell classes shown in a fly to respond to sugar respond; eight of the ten are correctly predicted sufficient to activate MN9.
- [[Shiu 2024#^c59|c59]] *observation*. Of five cell types required for sugar feeding initiation in the fly, the model predicts a decrease of more than 20 percent in MN9 firing on silencing for three, and a smaller significant decrease for a fourth.
- [[Shiu 2024#^c60|c60]] *observation*. The model fails to predict that the Phantom cell type activates MN9; Phantom is predicted inhibitory, and the authors suspect it acts by inhibiting an inhibitory neuron (Scapula), which cannot work in the model with zero basal firing.
- [[Shiu 2024#^c61|c61]] *observation*. The model does not predict the strong activation and silencing phenotype of the Usnea cell type; knockdown of a neuropeptide-processing gene copied its silencing phenotype, so Usnea may be neuropeptidergic.
- [[Shiu 2024#^c62|c62]] *interpretation*. Neuromodulation, wrong transmitter predictions and other assumptions are named as possible causes of the wrong predictions.
- [[Shiu 2024#^c63|c63]] *observation*. In a screen of 106 identified cell types driven at 50 Hz, 11 were predicted to activate MN9 and 10 of those 11 produced rostrum extension when activated in the fly.
- [[Shiu 2024#^c64|c64]] *observation*. Of 95 cell types predicted not to elicit extension at 50 Hz, 4 had non-zero rostrum extension; at 200 Hz five more false positives appear.
- [[Shiu 2024#^c65|c65]] *interpretation*. The accuracy of the model for this unbiased sample of cell types is stated as above 90 percent.
- [[Shiu 2024#^c66|c66]] *observation*. Bitter-neuron activity added to sugar-neuron activity inhibits MN6 and MN9 in the model, as bitter does to proboscis extension.
- [[Shiu 2024#^c67|c67]] *observation*. The model predicts that Ir94e taste neurons inhibit MN9, and optogenetic activation of Ir94e neurons inhibited proboscis extension to 50 mM sucrose, as for bitter neurons.
- [[Shiu 2024#^c68|c68]] *observation*. Strong bitter activation is predicted to abolish MN9 firing to strong sugar and strong Ir94e activation is not; in the fly, bitter activation abolished consumption of 1 M sucrose and Ir94e activation did not.
- [[Shiu 2024#^c69|c69]] *model*. At a rate where each pathway gives 40 Hz MN9 firing, the sugar pathway activates 377 neurons and the water pathway 391, 250 shared.
- [[Shiu 2024#^c70|c70]] *model*. Only two neurons were common between the sugar and bitter responses and 30 between sugar and Ir94e, at the minimal activation that reduces 40 Hz MN9 firing to 1 Hz.
- [[Shiu 2024#^c71|c71]] *observation*. Of six neurons predicted to have a water silencing phenotype, five decreased proboscis extension to water when silenced; of five predicted not to, four did not.
- [[Shiu 2024#^c72|c72]] *observation*. Bract and Roundup are predicted to respond to water and sugar and are required for water consumption in the fly, but earlier calcium imaging did not show water responses in them; and the model wrongly predicts that Usnea responds to sugar.
- [[Shiu 2024#^c73|c73]] *observation*. The model predicts that sugar and water activation work synergistically on MN9, and silencing sugar neurons reduced the fraction of flies that extend the proboscis to water.
- [[Shiu 2024#^c74|c74]] *observation*. Driving 147 Johnston's organ neurons makes the model's antennal grooming neurons aBN1, aBN2, aDN1 and aDN2 respond.
- [[Shiu 2024#^c75|c75]] *observation*. Only a few neurons besides aDN1 were found that elicit aDN1 activity (aBN1, aDN2 and two others at under 2 Hz) or reduce it by more than 20 percent when silenced (aBN1, a descending BN2-class neuron and aDN2).
- [[Shiu 2024#^c76|c76]] *observation*. The model predicts that JO-CE neurons drive aBN1 and JO-F neurons do not, despite 78 synapses onto it; calcium imaging in the fly agreed.
- [[Shiu 2024#^c77|c77]] *observation*. Across 164 predictions tested, 91 percent agreed with the experiments; 84 percent excluding the optogenetic screen.
- [[Shiu 2024#^c78|c78]] *observation*. The model failed to predict behaviour for neurons predicted inhibitory (Tentacular, Phantom) or neuromodulatory (Usnea).
- [[Shiu 2024#^c79|c79]] *interpretation*. The model is described as a tool for perturbations that are easily interpreted, and further versions might add more complete transmitter or receptor information and neuron morphology.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c17|c17]] *definition*. Effective connectivity, the measure used to predict which motor neurons a neuron reaches, counts monosynaptic and polysynaptic connections normalised by the total flux through the neurons, over at most 8 layers; the set of neurons downstream of the tpGRNs stops growing after 6 to 9 hops at a synapse threshold of 5.
- [[Tastekin 2025#^c18|c18]] *observation*. The effective-connectivity prediction was borne out in a known case: it gave the neuron Rattle (CB0499) a high connectivity with MN9 and MN2D, which are involved in rostrum movement for proboscis extension, as earlier work found.
- [[Tastekin 2025#^c19|c19]] *interpretation*. The circuit analysis predicted the swallowing hub, not the proboscis-extension hub, to control the length of yeast feeding bursts, contrary to the authors' expectation, and silencing experiments agreed.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c32|c32]] *model*. The model gives every synapse the same conductance event, as if a presynaptic spike always opened a fixed number of receptors; this is a simplification chosen for convenience.
- [[Tobin 2017#^c40|c40]] *model*. In the simulations a classifier on the time-averaged PN voltage detected an increase of one spike over 12 in 200 ms poorly, and did markedly better when synapses were reassigned so that every ORN had equal counts.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c13|c13]] *measurement*. The mesoscale structural network has a clustering coefficient 23% higher than random graphs of matched connection probability and a path length 3% longer, as in a small-world network.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c38|c38]] *model*. The T5 and T4 skeletons are divided into compartments by the d-lambda rule with d-lambda 0.1, giving 430 and 320 compartments, and a soma of 2.6 µm diameter is added to each.
