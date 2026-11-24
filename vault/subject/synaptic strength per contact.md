---
kind: subject
type: quantity
aliases: [weight per synapse, unitary synaptic potential, weight per contact]
---
How much one anatomical synaptic contact changes the receiving neuron's voltage or current, and how the strength of a connection grows with the number of contacts.

## What the sources say

*2026-11-20, from 21 sources.*

- **What was measured in the fly is little, and from a few cell types.** Three fly cell classes have unitary potentials set beside synapse counts: olfactory receptor neurons (ORN) onto antennal lobe projection neurons (PN), PN onto lateral horn neurons (LHN), and R5 ring neurons onto EPG neurons. No source measures one contact alone. Where a measurement exists it is of a whole connection (all its contacts at once), in a few animals, in the brain of a female.
- **For a rise with contact number in the fly (measured):** in an ex vivo brain explant, the mean unitary EPSP of 135 PN-LHN type pairs is predicted by synapse density (contacts divided by the receiving cell's surface), r² = 0.77 ([[Liu 2022#^c09]]), r² = 0.84 with the one axo-axonic connection left out ([[Liu 2022#^c10]]). It stays positive with fewer points, down to r² = 0.42 ([[Liu 2022#^c11]]). The ex vivo ORN-PN and the published PN-Kenyon-cell recordings fit the same relation, the first only once short-term depression is allowed for ([[Liu 2022#^c43]], [[Liu 2022#^c44]], [[Liu 2022#^c45]], [[Liu 2022#^c46]]).
- **Not just count:** the relation is to density, so cell size enters ([[Liu 2022#^c19]]). One connection (VL2a onto local5) is smaller than its density predicts, while VA6 onto the same cells with similar density is large ([[Liu 2022#^c12]]). Location on the arbor matters but not as a simple function of distance ([[Liu 2022#^c17]], [[Liu 2022#^c18]]). Of the 135 pairs, 106 showed no response and were counted as 0 mV; recording noise hides unitary EPSPs below about 0.2 mV ([[Liu 2022#^c02]], [[Liu 2022#^c14]]). The authors read the points on the axes as measurement limits, not silent synapses ([[Liu 2022#^c16]]).
- **Models fitted to those recordings give one conductance per synapse.** In Liu's passive models the same peak conductance for every synapse fits best ([[Liu 2022#^c29]]); with it, multi-compartment models predict the amplitudes with an error of 0.68 mV ([[Liu 2022#^c22]]), single-compartment ones 0.95 mV ([[Liu 2022#^c21]]). Tobin's passive models of ORN-PN connections give a unitary EPSP that rises with synapse number (r from 0.993 to 0.999 for each PN) ([[Tobin 2017#^c21]]). Both are models; Tobin's equal conductance is a convenience ([[Tobin 2017#^c32]]).

| Source | Value | Of | Preparation | Claim |
|---|---|---|---|---|
| Liu 2022 | mean unitary EPSP 0.4 to 6.6 mV | PN-LHN connection types | fly, ex vivo brain, whole-cell | [[Liu 2022#^c01]] |
| Liu 2022 | 0.055 nS per synapse, best fit | PN-LHN | model | [[Liu 2022#^c29]] |
| Tobin 2017 | 0.1 nS per synapse, chosen to give about 5 mV | ORN-PN | model | [[Tobin 2017#^c35]] |
| Tobin 2017 | unitary EPSP 1.6 to 10 mV | ORN onto one PN | model | [[Tobin 2017#^c22]] |
| Gouwens 2009 | 25 sites, each 2.7×10⁻⁴ S as printed (the unit looks doubtful) | one ORN-PN connection | model fitted to in vivo recording | [[Gouwens 2009#^c31]] |
| Kazama 2009 | quantal size 1.05 pA, 51 release sites, release probability 0.79 | one ORN axon onto a DM4 PN | model, values from an earlier study | [[Kazama 2009#^c27]] |
| Shiu 2024 | 0.275 mV per synapse | whole brain | model | [[Shiu 2024#^c15]] |
| Kakaria 2017 | 5 nA, decay half-life 5 ms, times 20 per class pair | central complex | model | [[Kakaria 2017#^c07]], [[Kakaria 2017#^c13]] |
| Schuecker 2017 | 87.8 pA (spread 8.8 pA) | macaque cortex | model, not the fly | [[Schuecker 2017#^c10]] |

- **The single unit is not alike across the cells measured.** Tobin's earlier-study value was 0.27 nS and his own 0.1 nS ([[Tobin 2017#^c35]]); Liu's is 0.055 nS ([[Liu 2022#^c29]]). By our arithmetic that is a factor of about five between the largest and the smallest. These are fits to different preparations with different models, so they do not show a difference in the fly.
- **Contact size varies between single synapses but little between connections (ORN-PN, one animal).** Single synapses vary a good deal, but a connection's mean T-bar volume and contact area do not correlate with its synapse number and vary far less ([[Tobin 2017#^c30]], [[Tobin 2017#^c31]]). In the same models the mean miniature EPSP and the summation efficacy (near 0.9) are alike across connections ([[Tobin 2017#^c23]]). A T-bar usually faces more than one postsynaptic profile ([[Tobin 2017#^c07]]). Synapse count is taken as a stand-in for contact area ([[Minnick 2026#^c10]]).
- **What is not the count:** the filtering by the receiving dendrite and the cell's size change what one contact does. Right and left PNs of one glomerulus differ in dendrite size, and a miniature EPSP at the soma is much smaller on the right, yet the unitary EPSP is nearly equal because the right side has more synapses a connection ([[Tobin 2017#^c25]], [[Tobin 2017#^c26]], [[Tobin 2017#^c27]]). Tobin lists conductance, number and filtering as the three determinants ([[Tobin 2017#^c28]]). In Gouwens's model a dendritic potential decays to 10% at the soma ([[Gouwens 2009#^c29]]) and 25 branch sites are needed to match one ORN-PN unitary EPSP ([[Gouwens 2009#^c30]]); it assumes no active amplification and cannot rule it out ([[Gouwens 2009#^c40]]).
- **Strength changes with state and with recent activity.** The ORN-PN synapse depresses at 4 Hz (3 cells) ([[Kazama 2009#^c24]]), and spontaneous current size shrinks after a recent spike ([[Kazama 2009#^c23]]). Unitary ORN-PN EPSPs measured after long quiet are much larger than PN-LHN ones at the same density ([[Liu 2022#^c43]]). After sleep deprivation, R5 spike-triggered EPSPs in EPG neurons are larger, in the average and as unitary events ([[Ho 2022#^c16]]), and spontaneous EPSPs are more frequent and larger ([[Ho 2022#^c05]], [[Ho 2022#^c06]]); the authors conclude the R5-EPG synapses are strengthened, mainly on the presynaptic side ([[Ho 2022#^c23]]). That is an ex vivo recording of one pair of cell types. Liu's own preparation was quiet and minimally driven, a regime the authors say favours passive behaviour ([[Liu 2022#^c48]]).
- **Models built on the connectome give strength by count, in different ways.** One weight times the count, with the sign from the transmitter: [[Shiu 2024#^c18]], [[Minnick 2026#^c08]], [[An 2026#^c07]], [[FPGAFly 2026#^c09]] (the last three run the Shiu model on other data). The count alone as a proxy: [[Lin 2024#^c01]], [[Tastekin 2025#^c13]] (a definition at a cleft threshold of 50). Count times a scale factor per cell-type pair, trained: [[Lappalainen 2024#^c08]], [[Lappalainen 2024#^c09]], [[Lappalainen 2024#^c10]]. Count taken as a logarithm times a trained strength: [[Ozdil 2026#^c07]]. Every connection free, count not used: [[Li 2026#^c05]]. A count with a prior of uncertain width: [[Pospisil 2024#^c07]]. Percent of input of the receiving neuron: [[Beiran 2025#^c09]] (larval premotor-motor teacher), [[Dallmann 2026#^c12]] (input fractions).
- **The 0.275 mV was fitted, not measured.** It is the one free parameter of the Shiu model, set so that sugar-neuron drive at 100 Hz gives about 80% of maximal MN9 firing ([[Shiu 2024#^c15]], [[Shiu 2024#^c16]], [[Minnick 2026#^c09]]). Shiu notes that scaling it is the same as scaling the distance between rest and threshold ([[Shiu 2024#^c52]]).
- **How far the model's outputs depend on it (model against model):** moving it by 30% in either direction (with the sensory input changed to compensate) left 90.2% (down) and 95% (up) of the 164 predictions the same ([[Shiu 2024#^c49]], [[Shiu 2024#^c50]]). Moving the inhibitory to excitatory ratio by 50% changed little ([[Shiu 2024#^c51]]). Shuffling the weights while keeping their distribution abolished MN9 activation, 1 of 100 runs against 100 of 100 ([[Shiu 2024#^c56]]). In An's run the sugar output goes from 35.7 Hz at gain 0.8 to 81.0 Hz at 1.2 against 68.3 Hz ([[An 2026#^c31]]), and the place where removing weak edges breaks the output moves with the gain ([[An 2026#^c32]]).
- **Weak edges in the model:** removing single-synapse edges (half of the edges, 14% of synapses) leaves sugar output unchanged ([[An 2026#^c26]]); up to 5 synapses leaves 0.95 of it, up to 10 leaves 0.79, up to 20 leaves 0.11 ([[An 2026#^c27]]). Placing the same strong edges at random, or giving typical magnitudes to kept positions, loses the output; the author concludes placement and strength are both needed ([[An 2026#^c34]]). About 160 synapses from a neuron onto itself fire it alone in Minnick's model ([[Minnick 2026#^c19]]); in the same model pathways supplying at least 2% of an identified neuron's input conduct at some drive and ones giving 0.03% or less do not ([[Minnick 2026#^c38]]).
- **Not settled by these:** that a contact's effect is the same across cell-type pairs. Lappalainen gives it one scale factor per type pair and says counts give relative strengths within a pair, not absolute ones ([[Lappalainen 2024#^c09]], [[Lappalainen 2024#^c40]]). Its synthetic networks reach correlation above 0.9 with the true one only when a noisy estimate of strength is also known; with connectivity alone it falls from 0.85 to 0.38 ([[Lappalainen 2024#^c39]]). Pospisil's simulations find that the effect of a connection is close to proportional to its conductance (r² = 0.87) only when the voltages of neurons are alike, and the dependence on state breaks the proportion otherwise ([[Pospisil 2024#^c19]], [[Pospisil 2024#^c20]], [[Pospisil 2024#^c22]]); the parameters needed to say so for the fly are not available ([[Pospisil 2024#^c21]]). Li fits 1.5 × 10^7 free magnitudes to calcium of one resting fly; they follow a lognormal (mu = -4.97, sigma = 1.83) spread over orders of magnitude ([[Li 2026#^c14]], [[Li 2026#^c15]]), but individual ones are not identified and only relative values are interpretable ([[Li 2026#^c17]]). In resting calcium imaging, synapse count does no better than cell count at predicting region-to-region correlation ([[Turner 2021#^c06]], [[Turner 2021#^c18]]); that is calcium at the level of regions, not strength of one connection.

**Against the model's assumption** (strength = count times one weight)

- Measured connections give a rise with count only with cell size and filtering allowed for ([[Liu 2022#^c09]], [[Liu 2022#^c19]], [[Tobin 2017#^c28]]), with outliers ([[Liu 2022#^c12]]), and strength changes with history and state ([[Kazama 2009#^c24]], [[Ho 2022#^c16]]). Models that fit data free the scale per cell-type pair ([[Lappalainen 2024#^c09]]) or per connection ([[Li 2026#^c05]]).
- Another model run on the same connectome gives GABA synapses a greater count than acetylcholine ones ([[Eckstein 2024#^c30]]); that is an anatomical count, not a strength. The model's equal weight for excitatory and inhibitory synapses is an assumption of the model, not a measurement ([[Shiu 2024#^c19]]); its effect of a 50% change was small in the model ([[Shiu 2024#^c51]]).

**For it**

- In the fly, the unitary EPSP rose with the count in the cells measured ([[Liu 2022#^c09]], [[Tobin 2017#^c21]]), and the contact size varies little between connections ([[Tobin 2017#^c31]]). The model's predictions are not much moved by 30% in the weight ([[Shiu 2024#^c49]], [[Shiu 2024#^c50]]), and one weight per synapse fits Liu's data to a fair error ([[Liu 2022#^c22]]). No source measured a whole-brain test of the count rule in the fly.

## In the project

- One weight for every contact of the nervous system, in millivolts: [model.rs:75](../../crates/drosophila-core/src/kernel/model.rs#L75) `weight: 0.275,`
- The `settled` preset uses 0.2 mV (`crates/drosophila-core/presets/settled.json`).
- Measured with the weight scaled by the ratios the sources give between datasets: [[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings#34. Correcting the weight for the dataset's higher synapse counts does not end the runaway; at the project's own ratio the network sits on its edge|finding 34]].
- [[limitations#^B4|limitation B4]]; hypotheses H2 and H6 of [[saturation]]; [[Q014 cause of runaway|Q014]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c07|c07]] *model*. A presynaptic spike raises the synaptic variable of the receiving neuron by the connection's weight times 0.275 mV.
- [[An 2026#^c26|c26]] *model*. Half of the model's connections are single synapses, and they hold 14% of the synapse count; removing them leaves the sugar output unchanged.
- [[An 2026#^c27|c27]] *model*. Sugar output holds at 0.95 and 0.79 of the full model with edges of up to 5 and up to 10 synapses removed (14% and 6% of edges kept), then falls to 0.11, 0.09 and 0 at up to 20, 31 and 50.
- [[An 2026#^c31|c31]] *model*. A model neuron's response to its drive moves with the synaptic gain: the sugar output of the full model is 65.0 Hz on connectome version 783 and 68.3 Hz on 630, and 35.7 and 81.0 Hz with the gain scaled by 0.8 and 1.2.
- [[An 2026#^c32|c32]] *model*. The place of the cliff in the model's sugar output depends on the gain and so on the model's operating point: edges of up to about 13 synapses can be removed at gain 1.2, fewer than 5 at gain 0.8.
- [[An 2026#^c34|c34]] *interpretation*. Randomly placing the same strong edges, or giving the retained positions typical magnitudes (median 23), loses the sugar output; the author concludes that placement and strength are both needed.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c21|c21]] *interpretation*. Prolonged self-generated flexion could depolarise slow motor neurons enough to make spikes hard to detect, which the authors suppose is from large synaptic conductances that lowered input resistance.
- [[Azevedo 2020#^c22|c22]] *observation*. Passive extension of the tibia caused excitatory postsynaptic potentials in all three flexor motor neurons, largest in slow and smallest in fast motor neurons.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c04|c04]] *model*. The element of the weight matrix is a signed synaptic strength from one neuron to another.
- [[Beiran 2025#^c06|c06]] *model*. In the same teacher, the strength of each connection is proportional to its number of synapses.
- [[Beiran 2025#^c08|c08]] *model*. The overall scale of the central-complex weight matrix was set so that the largest eigenvalue has real part 0.8, and only then were gains and biases trained.
- [[Beiran 2025#^c09|c09]] *model*. In the larval fly premotor-motor teacher, weights come from existing synapses, signed by transmitter identity where it is known, and normalised by the percent of input received by the receiving neuron.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c06|c06]] *model*. The connectivity matrix was split into an excitatory and an inhibitory matrix with non-negative entries, and a neuron's total excitatory and inhibitory conductance is the sum over its inputs weighted by synaptic strength.
- [[Borst 2025#^c08|c08]] *model*. Each cell type has an input gain, applied to all its input synapses, and an output gain, applied to all its output synapses, so the relative strengths set by synapse counts are kept.
- [[Borst 2025#^c34|c34]] *model*. Parameters of different runs were highly correlated within each condition, but differed between models with and without an H-current: input and output gains were in general smaller without it.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c15|c15]] *model*. The input a neuron receives from a presynaptic neuron is taken to be proportional to the presynaptic activity and to the number of anatomical synapses between the two.
- [[Correig 2026#^c17|c17]] *model*. Each synaptic gain is the hyperbolic tangent of a learned parameter, so the effective weight lies between minus one and one times the synapse count, and a synapse can become excitatory or inhibitory during learning.
- [[Correig 2026#^c19|c19]] *model*. The experiments of the main text train only one gain for each connection (edges-only), with neuronal thresholds fixed and a linear decision layer trained as well.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c12|c12]] *model*. The net excitation of a descending neuron from RRN was computed by normalising all synapse weights to input fractions, so that the inputs to each cell sum to 1, then multiplying the matrix by itself and adding it to the original matrix, giving a 2-hop effective connectivity.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c30|c30]] *observation*. GABAergic connections show a greater synaptic count than cholinergic ones, and sit slightly closer to the target neuron's primary branch point.
- [[Eckstein 2024#^c43|c43]] *interpretation*. Beyond the fast transmitters, the synaptic budget spent on axo-axonic connections and the skew of excitation to inhibition on axons suggest different circuit logic around axons and dendrites.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c09|c09]] *model*. A delivered event adds the connection's weight w to the target's synaptic state g, so a connection's effect is one fixed amount for each presynaptic spike.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c14|c14]] *observation*. Unitary synaptic potentials from olfactory receptor neurons and action potentials have roughly comparable amplitudes in somatic recordings of projection neurons.
- [[Gouwens 2009#^c29|c29]] *model*. In the model, a unitary synaptic potential from a conductance at one dendritic branch decays to 10% of its size at the soma, and even a dendritic potential at the reversal potential gives a somatic potential only half the recorded unitary one.
- [[Gouwens 2009#^c30|c30]] *model*. A unitary connection from one olfactory receptor neuron to a projection neuron is best matched in the model by 25 equal conductances spread over 25 terminal dendritic branches, and the authors conclude a single axon spreads its release sites over many branches.
- [[Gouwens 2009#^c31|c31]] *model*. The simulated EPSPs for the 25-site model used a reversal potential of −10 mV, a rise time constant of 0.2 ms, a decay time constant of 1.1 ms and a maximum conductance of 2.7×10<sup>−4</sup> S for each of the 25 branches.
- [[Gouwens 2009#^c33|c33]] *model*. From the 25-site model, a single quantal conductance should give a miniature EPSC at the soma (held at −65 mV) of about 1.5 pA with a rise time of about 1 ms, which the authors say matches measured miniature EPSCs in TTX.
- [[Gouwens 2009#^c34|c34]] *interpretation*. With 25 dendritic events of about 15 mV each making a unitary EPSP, the model gives about 6 mV at the spike initiation zone; with rest at about −60 mV and a threshold at the zone near −40 mV (assumed), three nearly synchronous receptor neuron spikes would drive a projection neuron spike if unitary EPSPs summed linearly.
- [[Gouwens 2009#^c40|c40]] *model*. The model assumes synaptic potentials are not amplified by voltage-gated conductances on the way to the soma and the spike initiation zone, and the authors say they cannot rule out active amplification.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c20|c20]] *model*. Measured voltages of the input cells were turned into conductances by a rectilinear function with two free parameters per cell type: a threshold below which the conductance is zero, and a gain.
- [[Groschner 2022#^c21|c21]] *model*. The fitted values for the single-compartment T4 model were gains of 0.92 (Mi9), 0.35 (Tm3), 0.65 (Mi1), 1.10 (Mi4) and 1.49 (C3), thresholds of 0.20, 0.35, 0.88, 0.44 and 0.70 in the same order, and a relative leak conductance of 0.50.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c06|c06]] *model*. The model's synapse file gives each postsynaptic site a neurotransmitter type and a synaptic strength, and the strength field is not used.
- [[Higuchi 2022#^c15|c15]] *interpretation*. Many biophysical parameters of the model are not known: the spatial distribution and kinetics of ion channels, and the synaptic weights of each synapse, were determined heuristically, and the authors expect error in them.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c05|c05]] *measurement*. The frequency of spontaneous excitatory postsynaptic potentials in EPG neurons is greater after sleep deprivation.
- [[Ho 2022#^c06|c06]] *measurement*. The amplitude of spontaneous EPSPs in EPG neurons is greater after sleep deprivation.
- [[Ho 2022#^c15|c15]] *measurement*. In paired recordings R5 spikes gave a response in the EPG neuron in a minority of control pairs (4 of 30) and in more after sleep deprivation (8 of 25).
- [[Ho 2022#^c16|c16]] *measurement*. The amplitude of R5 spike-triggered EPSPs in EPG neurons is greater after sleep deprivation, both in the averaged response and for unitary EPSPs.
- [[Ho 2022#^c20|c20]] *definition*. EPSP-spike coupling is the time from a presynaptic R5 spike to the following EPG EPSP; a unitary EPSP is counted when a clear depolarization, typically over 0.2 mV, rises monotonically and is phase-locked to an R5 spike.
- [[Ho 2022#^c23|c23]] *interpretation*. The authors conclude that sleep loss strengthens the R5 to EPG synapses, mainly by a change on the R5 (presynaptic) side.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c27|c27]] *measurement*. The coupling coefficient between flight motoneurons is 0.023 ± 0.003 for the pairs MN1-MN2 and MN3-MN4 and 0.01 ± 0.0027 for the other pairs among MN1-4, twice as strong in the first group.
- [[Hurkey 2023#^c49|c49]] *model*. The model's gap-junction conductance is 43.5 pS for every pair in the homogeneous case, 86.59 pS for MN1-MN2 and MN3-MN4 in the heterogeneous case, and 3 nS for strong coupling.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c21|c21]] *measurement*. In blowflies, the gain of the photoreceptor-to-LMC synapse worked out from 1 to 2 ms contrast steps varies between cells from 1.5 to 4.5 at a background of 500,000 photons/s, mainly through the size of the LMC's response.
- [[Juusola 1995a#^c37|c37]] *definition*. In blowflies, synaptic amplification is defined as the LMC's maximum amplitude divided by the photoreceptor's maximum amplitude in their first-order Wiener kernels (linear impulse responses).
- [[Juusola 1995a#^c38|c38]] *measurement*. In blowflies, raising the background by 3.5 log units reduces the synaptic amplification about 2.5-fold, from about 10 to about 4.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c07|c07]] *model*. A spike adds to the sending neuron's output current a templated postsynaptic current with an amplitude of 5 nA and a decay half-life of 5 ms.
- [[Kakaria 2017#^c10|c10]] *model*. The strength of a connection is a number of postsynaptic-current equivalents per spike.
- [[Kakaria 2017#^c11|c11]] *model*. All synapses between two classes of neurons are assumed to have the same strength, and the strengths and signs of these class-to-class connections are the free parameters of the model.
- [[Kakaria 2017#^c13|c13]] *model*. In the starting configuration every class-to-class connection has a strength of 20 postsynaptic currents, chosen "rather arbitrarily", except the Pintr connections onto P-EN and P-EG, which have 15.
- [[Kakaria 2017#^c28|c28]] *model*. Raising or lowering a class's synapse strength by up to 50% seldom changed the circuit's mode of activity.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c23|c23]] *observation*. Each spontaneous ORN spike gives an excitatory current in the projection neuron whose size shrinks when the ORN has spiked a moment before: the synapse depresses when ORNs spike rapidly.
- [[Kazama 2009#^c24|c24]] *measurement*. The unitary current of a single ORN axon onto a DM4 projection neuron depressed smoothly and rapidly during 4 Hz stimulation (3 cells).
- [[Kazama 2009#^c25|c25]] *observation*. The amplitudes of synchronous spontaneous currents in two projection neurons of one glomerulus are correlated (Pearson's r = 0.64 in the example pair).
- [[Kazama 2009#^c26|c26]] *model*. In the model of the ORN-to-PN synapse the size of each current is B(N,p) times q times A(t): release sites drawn from a binomial, times the quantal size, times a depression factor that falls to a fraction α of its value at each ORN spike and recovers with time constant τ.
- [[Kazama 2009#^c27|c27]] *model*. The model's release parameters are N = 51 release sites per ORN axon, release probability p = 0.79 and quantal size q = 1.05 pA, taken from an earlier study.
- [[Kazama 2009#^c28|c28]] *model*. The model's depression parameters are α = 0.72 (the fraction left after each spike) and τ = 2.4 s (the recovery time constant), from a least-squares fit to stimulation at the ORNs' mean spontaneous rate.
- [[Kazama 2009#^c29|c29]] *model*. In the model the number of release sites differs from ORN axon to ORN axon (Gaussian, mean 51, standard deviation 11), and 22 ORN fibres were given to each projection neuron, the result not depending on that number.
- [[Kazama 2009#^c30|c30]] *model*. The model, fed with recorded spontaneous ORN spike trains, gives a degree of correlation between simultaneous synaptic current sizes similar to that recorded, and the correlation goes if depression is switched off or if the spike trains are made perfectly regular.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c08|c08]] *model*. A connection's weight is proportional to its number of synapses, times a scale factor that stands for the strength of one synapse.
- [[Lappalainen 2024#^c09|c09]] *model*. The scale factor and the sign are the same for every pair of neurons with the same presynaptic and postsynaptic cell types, so the strength of one synapse varies between cell-type pairs but not within one.
- [[Lappalainen 2024#^c10|c10]] *model*. Five synapses from an Mi1 neuron to a T4 neuron are assumed to be exactly half as strong as ten synapses between another pair of the same two types.
- [[Lappalainen 2024#^c16|c16]] *model*. Synapse counts and signs were held fixed during training; the scale factor was trained and kept non-negative.
- [[Lappalainen 2024#^c17|c17]] *model*. The scale factor of each cell-type pair starts at 0.01 divided by the average synapse count of that pair's filter.
- [[Lappalainen 2024#^c22|c22]] *model*. Only two constants per cell type and one scale factor per type-to-type connection are free, which reduces 45,669 neurons and 1,513,231 connections to 734 free parameters.
- [[Lappalainen 2024#^c35|c35]] *model*. Direction selectivity (not the preferred direction) was predicted from cell connectivity alone, without synapse counts.
- [[Lappalainen 2024#^c39|c39]] *model*. In synthetic networks, when only which neurons connect is known, the median correlation with the true network falls from 0.85 at 10% connectivity to 0.38 at 80%; when a noisy estimate of connection strength is also known, it is above 0.9 at all connectivities.
- [[Lappalainen 2024#^c40|c40]] *interpretation*. Synapse counts give relative strengths between pairs of neurons of the same cell-type pair but not absolute strengths, so the fly model falls between the two synthetic cases.

### [[Li 2016]]

Two Drosophila central-nervous-system ionotropic glutamate receptors (the kainate receptor DKaiR1D and the AMPA receptor DGluR1A) made in HEK293 cells and Xenopus oocytes; outside-out patches and two-electrode voltage clamp at -60 mV, temperature not stated; no fly neuron was recorded.

- [[Li 2016#^c09|c09]] *measurement*. Glutamate is a very low affinity agonist of DKaiR1D, with an EC50 of 10.7 ± 0.5 mM (n = 8).

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c05|c05]] *model*. Every connection has its own learned strength: about 1.5 x 10^7 magnitudes, one for each synapse pair, are free parameters beside each neuron's time constant. Strength is not the number of contacts times one weight.
- [[Li 2026#^c14|c14]] *model*. After training the weight magnitudes follow a lognormal distribution, with fitted mu = -4.97 and sigma = 1.83 (KS = 0.06), over about 1.5 x 10^7 synapses per model.
- [[Li 2026#^c15|c15]] *model*. Weights start in a narrow peak and the fit spreads them over several orders of magnitude on both the excitatory and the inhibitory side.
- [[Li 2026#^c16|c16]] *model*. Three different initial weight priors converge to neuropil-level weights within 5% of one another.
- [[Li 2026#^c17|c17]] *interpretation*. Individual synapse magnitudes are not separately identified by the fit; only relative weights are interpretable, and all fits come from one fly.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c01|c01]] *model*. The strength of a connection is taken to be the number of synapses from one neuron to the other; the authors call it a proxy.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c01|c01]] *measurement*. Mean uEPSP amplitudes of the PN-LHN connection types spanned about a tenfold range, 0.4 mV to 6.6 mV, in the ex vivo preparation.
- [[Liu 2022#^c02|c02]] *measurement*. Of 135 PN-LHN type pairs with reliable physiology, 29 had uEPSPs reliably detected over multiple recordings and 106 showed no synaptic response and were counted as 0 mV.
- [[Liu 2022#^c03|c03]] *measurement*. The size of single uEPSPs within one recording varied with a coefficient of variation of 0.35 ± 0.09, a value consistent across connections.
- [[Liu 2022#^c04|c04]] *measurement*. Variability between the mean uEPSP amplitudes of different connection types was greater than between repeated recordings (different flies) of the same type (ANOVA, F = 8.8, p = 3.3 × 10^-13).
- [[Liu 2022#^c05|c05]] *interpretation*. Occasional differences between recordings of the same connection type in different flies may reflect fly-to-fly variability in synapse counts, long-term plasticity or neuromodulatory state.
- [[Liu 2022#^c09|c09]] *measurement*. Synapse density (synapse count divided by the surface area of the receiving LHN) predicts the average uEPSP amplitude of a connection across 135 PN-LHN pairs, r² = 0.77, p = 1.0 × 10^-43.
- [[Liu 2022#^c10|c10]] *measurement*. Excluding the axo-axonic VL2a to local5 connection, so that only dendritic connections are fitted, the correlation between synapse density and uEPSP amplitude rises to r² = 0.84.
- [[Liu 2022#^c11|c11]] *measurement*. The correlation between synapse density and uEPSP amplitude persists with fewer points: without the 5 strongest connections r² = 0.55, without the pairs of zero density and zero amplitude r² = 0.72, and without both sets r² = 0.42.
- [[Liu 2022#^c12|c12]] *observation*. One connection, VL2a PN onto local5 LHNs, had a smaller uEPSP than its high synapse density predicts, while VA6 PN onto the same local5 LHNs, with similar density, had a large one.
- [[Liu 2022#^c14|c14]] *measurement*. Uncertainty in detection: baseline recording noise prevented reliable identification of uEPSPs smaller than about 0.2 mV, so very small connections can read as 0 mV and the means of small connections can be biased upward.
- [[Liu 2022#^c16|c16]] *interpretation*. The authors take the points on the axes to be due to measurement limits and not to silent synapses or indirect connections.
- [[Liu 2022#^c17|c17]] *observation*. The residual in uEPSP amplitude after synapse density is regressed out showed no obvious relation to the mean distance of the synapses from the soma, except for VL2a to local5.
- [[Liu 2022#^c18|c18]] *interpretation*. Synapse density and location both matter for the somatic uEPSP amplitude, but the role of location is not a simple linear function of distance.
- [[Liu 2022#^c19|c19]] *model*. The size of the receiving cell enters the prediction: a uEPSP is taken as the product of conductance, driving force and membrane resistance, driving force is taken as constant, and surface area as inversely proportional to membrane resistance.
- [[Liu 2022#^c20|c20]] *model*. The synaptic reversal potential of the PN to LHN synapse is estimated to be about 45 mV above rest, so the uEPSPs (0.4 to 6.6 mV) are small beside the driving force.
- [[Liu 2022#^c21|c21]] *model*. Single-compartment models fitted to all uEPSP amplitudes with one set of constants gave a root-mean-square error of 0.95 mV, underpredicting dendritic and overpredicting axonal uEPSPs.
- [[Liu 2022#^c22|c22]] *model*. Multi-compartment models built from the hemibrain morphology and synapse locations, with the same constants for every LHN, predicted the uEPSP amplitudes with a root-mean-square error of 0.68 mV.
- [[Liu 2022#^c23|c23]] *interpretation*. Differences in uEPSP amplitude between connections onto different arbors can be explained by passive filtering from morphology, needing neither active conductances nor cell-type specific passive properties.
- [[Liu 2022#^c29|c29]] *model*. The peak synaptic conductance per synapse that best fits is 0.055 nS, the same for every synapse.
- [[Liu 2022#^c32|c32]] *model*. A uEPSP in the model is made by opening the conductance at every synapse of the presynaptic PN at once, and single-synapse potentials (mEPSPs) by opening one.
- [[Liu 2022#^c33|c33]] *model*. The arbors of local LHNs give similar mEPSPs at the spike initiation zone for synapses on the same arbor but different ones for synapses on different arbors, even though the local mEPSPs at the synapses vary widely within each arbor.
- [[Liu 2022#^c34|c34]] *model*. Local input gain of an arbor (mean mEPSP amplitude at its first branch point) is larger in axon arbors than in dendrite arbors, and almost completely predicted by the arbor's membrane resistance (r² = 0.87).
- [[Liu 2022#^c35|c35]] *definition*. A hemibrain synapse annotation is one contact site; a connection is all the synapses between two neurons; connections consist of multiple contacts of fairly similar physical size.
- [[Liu 2022#^c42|c42]] *interpretation*. Consistent variability of single uEPSPs across connections suggests that short-term plasticity or stochastic release are similar across connections.
- [[Liu 2022#^c43|c43]] *observation*. ORN to PN uEPSPs, measured after long quiescence, are much larger than PN-LHN uEPSPs of the same synapse density; the authors link this to profound short-term depression at ORN-PN synapses.
- [[Liu 2022#^c44|c44]] *model*. With a short-term depression model fitted to ORN-PN synapses, running each ORN at 10 Hz or 50 Hz brings the ORN-PN uEPSP amplitudes closer to those predicted from the PN-LHN relation.
- [[Liu 2022#^c45|c45]] *observation*. PN to Kenyon cell uEPSPs, from published recordings, were highly consistent with the PN-LHN relation between synapse density and amplitude, though modestly lower than predicted.
- [[Liu 2022#^c46|c46]] *interpretation*. The relationship between synapse density and uEPSP amplitude is broadly similar across cell classes (PN-LHN, ORN-PN, PN-KC), but short-term plasticity matters to it.
- [[Liu 2022#^c48|c48]] *interpretation*. The preparation was quiescent and the stimulation minimal (single spikes in single neurons), conditions that the authors say favour a passive regime; many network operations occur in highly active states in vivo.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c17|c17]] *model*. The bias of each neuron was allowed to range from -10 to 10, and each connection weight from -20 to 20.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c14|c14]] *measurement*. In voltage clamp at -80 mV, lLNv showed rhythmic large inward currents of about 100 pA, taken to be action-potential-dependent excitatory synaptic input.
- [[McCarthy 2011#^c15|c15]] *measurement*. Between bursts, at -80 mV, lLNv showed small inward currents of 2 to 10 pA.
- [[McCarthy 2011#^c16|c16]] *observation*. With TTX present, small transient depolarisations remained in current clamp and small inward currents in voltage clamp, taken to be miniature postsynaptic currents from spontaneous vesicle release.
- [[McCarthy 2011#^c17|c17]] *observation*. Injecting negative or positive current into one lLNv of a pair changed that cell's membrane potential and did not change the other's, in all 9 pairs (5 ipsilateral, 4 contralateral).
- [[McCarthy 2011#^c18|c18]] *observation*. Action potentials fired by one lLNv were not followed by a postsynaptic response in the other lLNv of the pair.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c08|c08]] *model*. The size of a synaptic step is the number of synapses of the connection times a sign times 0.275 mV, the same weight for every synapse.
- [[Minnick 2026#^c09|c09]] *model*. The one parameter of the original brain model that was fitted is the synaptic weight, set so that sugar input drives the proboscis motor neuron.
- [[Minnick 2026#^c10|c10]] *model*. Synapse counts are used as the strength of a connection on the assumption that they approximate synaptic contact area.
- [[Minnick 2026#^c19|c19]] *model*. About 160 synapses from a neuron onto itself would fire a neuron on its own in the model.
- [[Minnick 2026#^c27|c27]] *model*. Scaling the output of the cholinergic local neurons to 0.15 of its value brings the Kenyon-cell activity into the range measured in the fly.
- [[Minnick 2026#^c33|c33]] *model*. Taste: sugar receptor neurons supply 7.6% of the proboscis motor neuron MN9's input synapses, and driving them fires MN9 at 1.9 Hz at 200 Hz drive and not at 100 Hz or below.
- [[Minnick 2026#^c36|c36]] *model*. Adding one connection by hand, standing for the electrical part, makes the motor neuron follow the giant fibre from 104 synapse equivalents (7.9% of its input, 19 Hz) and one for one from 208.
- [[Minnick 2026#^c38|c38]] *model*. Every pathway tested onto an identified neuron conducts at some drive if it supplies at least 2% of that neuron's input, and the seven supplying 0.03% or less do not.
- [[Minnick 2026#^c39|c39]] *model*. LC4 alone, supplying 2.2% of the giant fibre's input, is silent at 40 Hz drive and conducts from 80 Hz; LPLC2, supplying 6.5%, drives it at 44.7 Hz.
- [[Minnick 2026#^c53|c53]] *model*. Dopamine-gated depression of the Kenyon-cell to MBON synapses of the aversive compartments takes their mean weight from 0.513 to 0.138 mV after six paired episodes.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c38|c38]] *measurement*. In the optic lobe the ratio of presynapses to postsynapses is about 1 to 6, kept across most layers.
- [[Nern 2025#^c40|c40]] *interpretation*. The fewer connections per presynapse of GABA neurons may mean a more targeted inhibition or a stronger GABA synapse.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c07|c07]] *model*. The weight of a connection is the sign of the sending neuron's transmitter, times a trained non-negative strength, times the natural logarithm of the average synapse count between the two cell types.
- [[Ozdil 2026#^c08|c08]] *model*. The strength starts at 0.1 divided by the log synapse count, so that each connection's weight starts at 0.1 times its sign, whatever its count.
- [[Ozdil 2026#^c12|c12]] *model*. The 827 neurons are grouped by the similarity of their connections into 104 clusters, and the neurons of a cluster share every neuron parameter and every synaptic strength.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c01|c01]] *model*. The connectome matrix has, for each pair of neurons, the number of synapses from the sending to the receiving neuron times a sign, and any connection of fewer than five synapses is set to zero.
- [[Pospisil 2024#^c05|c05]] *model*. In the simulation that tests the estimator, the weights between neurons are set proportional to the synapse count, positive for excitatory and negative for inhibitory synapses.
- [[Pospisil 2024#^c07|c07]] *model*. The prior on each weight is a Gaussian with mean proportional to the signed synapse count and variance equal to the absolute value of the mean plus a small constant, so that weights of neurons with no known synapse are held near zero and the weights of connected neurons are only weakly held to the scaled count.
- [[Pospisil 2024#^c08|c08]] *interpretation*. The linear estimate of a connection's effect "may have a weak relationship with the connectome" and "will probably depend on the state of the nervous system".
- [[Pospisil 2024#^c11|c11]] *model*. For the two simulated circuits the matrix was scaled to a maximum eigenvalue of 1, and the scale from synapse number to linear effect is said to be unknown; zero scaling would give no computation and too large a scale would make the dynamics unstable.
- [[Pospisil 2024#^c17|c17]] *model*. In the toy conductance model the firing rate is a sigmoidal function of membrane voltage, the reversal potential of all synapses is 0 mV so that all are excitatory, and the conductances between neurons are drawn from a uniform distribution of 0.01 to 0.02.
- [[Pospisil 2024#^c18|c18]] *model*. In the conductance-based model, the strength of a connection is a matrix of postsynaptic conductances, simplified as the product of probability of release, the number of release sites of the sender and the peak conductance per vesicle, and the sign is set by the reversal potential of the receptor, which makes a synapse inhibitory, excitatory or shunting.
- [[Pospisil 2024#^c19|c19]] *model*. In the toy conductance model, when the average voltages of neurons are similar the linear effect between neurons is close to proportional to the conductance (r² = 0.87); when the average voltages differ widely the two are not proportional.
- [[Pospisil 2024#^c20|c20]] *interpretation*. The best linear account of the nonlinear dynamics is proportional to the connectome only in a narrow set of situations; differences in voltage, reversal potential, conductance and membrane time constant between neurons can all break the proportionality.
- [[Pospisil 2024#^c21|c21]] *interpretation*. The parameters needed to evaluate the fly's dynamics, including average voltage, membrane time constants and postsynaptic currents of the synapse types, are not available.
- [[Pospisil 2024#^c22|c22]] *model*. In the conductance model the effect of a perturbation varies with the state of the network.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c26|c26]] *model*. Model: ORN firing rates are passed through the depression function of Nagel 2015, summed over 20 simulated ORNs into one input, and fed into a leaky integrate-and-fire neuron; the same depression rule is used for ePNs and iLNs, which differ only in their input.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c10|c10]] *model*. Excitatory synaptic strength is 87.8 pA with a spread of 8.8 pA.
- [[Schuecker 2017#^c11|c11]] *model*. Inhibitory synaptic strength is given relative to the excitatory one, as a factor g of -16 in the original model and -11 after the connectivity was modified.
- [[Schuecker 2017#^c15|c15]] *model*. The inflow to a population is the sum over sources of indegree times synaptic efficacy times rate, so a connection's strength is its count of connections times one efficacy.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c13|c13]] *observation*. The second-order neurons Usnea and Phantom responded to water taste (Usnea only to water; Phantom equally to water and sugar), although they are connected to candidate sugar GRNs.
- [[Shiu 2022#^c17|c17]] *observation*. Activation of the second-order neurons G2N-1 and Clavicle increased proboscis extension in food-deprived flies relative to fed flies; activation of all other neural classes of the circuit did not.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c04|c04]] *model*. When neuron j fires, g of each postsynaptic neuron i is increased by the connection weight w(j,i).
- [[Shiu 2024#^c15|c15]] *model*. The synaptic weight W_syn, the change in the receiving neuron's potential from one synapse, is 0.275 mV, and is the single free parameter of the model.
- [[Shiu 2024#^c16|c16]] *model*. W_syn was chosen so that activation of sugar-sensing neurons at 100 Hz gave roughly 80 percent of maximal MN9 firing.
- [[Shiu 2024#^c18|c18]] *model*. A connection's weight is the FlyWire synaptic connectivity weight, times +1 if the sending neuron is excitatory or -1 if inhibitory, times W_syn. So strength is proportional to the count of synapses.
- [[Shiu 2024#^c19|c19]] *model*. Excitatory and inhibitory synapses are given the same magnitude.
- [[Shiu 2024#^c49|c49]] *observation*. W_syn was changed by 30 percent in each direction, the sensory input being changed to compensate; with a 30 percent decrease the predictions agreed with 90.2 percent of the default predictions.
- [[Shiu 2024#^c50|c50]] *observation*. With W_syn raised by 30 percent the predictions agreed with the default model on 95 percent of the 164 predictions and were 88 percent accurate.
- [[Shiu 2024#^c51|c51]] *observation*. Changing the inhibitory to excitatory weight ratio by 50 percent made little difference: decreasing inhibition gave 95 percent agreement with the default and accuracy 88 percent (from 91); increasing it gave 96 percent agreement and 89 percent accuracy.
- [[Shiu 2024#^c52|c52]] *interpretation*. The robustness to resting potential and threshold was not tested, because scaling W_syn is the same as scaling the distance between rest and threshold.
- [[Shiu 2024#^c56|c56]] *observation*. Shuffling the connectivity weights, keeping their distribution, abolished MN9 activation: the true connectome activated MN9 in 100 percent of simulations with sugar neurons at 100 Hz, shuffled ones in 1 of 100.

### [[Sustar 2026]]

Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.

- [[Sustar 2026#^c19|c19]] *observation*. No recording from an adult neuromuscular junction was made; the functional result of the receptor patterns, and the transmission properties of these junctions, are not tested.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c13|c13]] *definition*. A neuron's synaptic weight is the number of synapses between a pair in FlyWire v783 as counted with a cleft threshold of 50; partners with fewer than two synapses were left out of the analysis.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c07|c07]] *anatomy*. One presynaptic T-bar of an ORN usually faces more than one postsynaptic profile, often one PN profile and one or two profiles of other cells; the size of a T-bar goes with the number of profiles it faces.
- [[Tobin 2017#^c21|c21]] *model*. In a model with the same conductance at every synapse, the voltage at the PN's cell body for a spike in one ORN (the unitary EPSP) rose in step with the number of synapses of the connection: Pearson's r from 0.993 to 0.999 for each PN.
    - supported by [[Tobin 2017#^c24]]
- [[Tobin 2017#^c22|c22]] *model*. In the models, the unitary EPSPs of different ORNs onto the same PN ranged from 1.6 to 10 mV, so that the strongest ORNs outweigh the weakest by almost ten times.
- [[Tobin 2017#^c23|c23]] *model*. In the models the mean mEPSP of the synapses of a connection, and the efficacy with which the miniature events add, are alike across connections: summation efficacy near 0.9, weakly less than linear.
- [[Tobin 2017#^c24|c24]] *interpretation*. Where the synapses of a connection lie on the dendritic tree is close to random, so the average effect of dendritic filtering is similar for every ORN to PN connection of one PN.
    - supports [[Tobin 2017#^c21]]
- [[Tobin 2017#^c25|c25]] *model*. Right PNs (two a side) had longer dendrites, a lower dendritic input resistance and larger attenuation of a miniature EPSP from synapse to cell body than left PNs (three a side).
- [[Tobin 2017#^c26|c26]] *model*. In the models a miniature EPSP at the soma was much smaller for the right PNs than for the left, but the unitary EPSP was almost the same on both sides, because the right PNs had more synapses a connection.
- [[Tobin 2017#^c27|c27]] *interpretation*. The differences in synapse number between the two sides are said to balance the differences in dendrite size, so that the response to one ORN spike is the same; whether this is homeostasis or a fixed allocation of synapses is not known.
- [[Tobin 2017#^c28|c28]] *interpretation*. The strength of a connection is said to depend on three things: the conductance of each synapse, the number of synapses, and the filtering by the dendrite. The text concludes that the number of synapses is the dominant one for the difference between ipsilateral and contralateral connections.
- [[Tobin 2017#^c29|c29]] *model*. In the models, ipsilateral unitary EPSPs were 27% stronger on average than contralateral ones, and there was no ipsilateral to contralateral difference in the miniature EPSP at the soma.
- [[Tobin 2017#^c30|c30]] *measurement*. The mean T-bar volume and the mean postsynaptic contact area of a connection were not correlated with the number of synapses of that connection; averaged over a connection, they vary far less than over single synapses.
- [[Tobin 2017#^c31|c31]] *interpretation*. Synapse sizes vary a good deal from one synapse to the next, but little across connections, because the many synapses of a connection average out.
- [[Tobin 2017#^c32|c32]] *model*. The model gives every synapse the same conductance event, as if a presynaptic spike always opened a fixed number of receptors; this is a simplification chosen for convenience.
- [[Tobin 2017#^c35|c35]] *model*. Model peak conductance of one ORN to PN synapse: 0.1 nS, chosen because it gave unitary EPSPs of about 5 mV; the earlier study had used 0.27 nS.
- [[Tobin 2017#^c36|c36]] *observation*. Ipsilateral ORN to PN connections are 30 to 40% stronger than contralateral ones by earlier recordings (Gaudry 2013), and a spike of an ORN typically depolarises a PN by about 5 mV (Kazama 2008); the text uses both as its reference.
- [[Tobin 2017#^c37|c37]] *interpretation*. A spike of an ORN is said to cause a quantal count of release that the average number of synapses (23) matches in earlier quantal analysis.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c06|c06]] *measurement*. Connectivity metrics that include the number of synapses (T-bar count, weighted synapse count) predict the correlation of resting activity between regions no better than the cell count alone.
- [[Turner 2021#^c18|c18]] *interpretation*. The authors conclude that synapse-level connectivity does not much constrain functional connectivity at the mesoscale, though synapse count matters for smaller, functionally defined circuits.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c54|c54]] *observation*. Wild-type DM1 PNs consistently showed smaller lateral excitation than VC1 and VC2 PNs.
- [[Yaksi 2010#^c55|c55]] *interpretation*. The difference in lateral excitation between glomeruli probably reflects stronger electrical coupling to the eLN network in some glomeruli and weaker in others.
- [[Yaksi 2010#^c75|c75]] *observation*. eLN synapses onto iLNs are stronger than their synapses onto PNs.
