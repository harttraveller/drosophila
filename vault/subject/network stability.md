---
kind: subject
type: behaviour
aliases: [runaway activity, balance of excitation and inhibition]
---
Whether activity in a model of the nervous system, or in the nervous system, stays bounded: what makes it run away or fall silent, and what holds it between the two.

## What the sources say

*2026-11-20, from 19 sources.*

Nearly everything here is a model result. The only measurements in a fly are a few single-cell recordings and a connectome count. No source measured runaway activity in a living fly brain.

**Measured in the fly (few, single-cell or anatomy)**

- **Anatomy.** In the FlyWire v630 brain, about two in three neurons (77,607 of 127,978) are in a reciprocal connection, and 93.3 percent are in one strongly connected component [[Lin 2024#^c15]] [[Lin 2024#^c16]]. Recurrent three-neuron motifs are over-represented [[Lin 2024#^c17]]. Among descending neurons downstream of command-like neurons there is strong recurrent connectivity, including some inhibition [[Braun 2024#^c17]].
- **Who is paired with whom.** Reciprocal pairs of acetylcholine with GABA or with glutamate (an excitatory with an inhibitory neuron) are the most common and occur more often than chance [[Lin 2024#^c18]]. Excitatory-excitatory and inhibitory-inhibitory reciprocal pairs are under-represented [[Lin 2024#^c19]]. Neurons of very high degree are mostly GABAergic [[Lin 2024#^c23]] [[Lin 2024#^c24]], and rich-club neurons are more often GABAergic than the whole brain [[Lin 2024#^c28]]. These are counts on predicted transmitters; they are not activity.
- **Oscillation without inhibition.** In warm-cool projection neurons, blocking synaptic inhibition tended to induce membrane-potential oscillations (adult female, whole-cell, one cell class) [[Liu 2015#^c09]]. In large ventrolateral clock neurons in an explant, the authors conclude the oscillation comes from synchronised excitatory and inhibitory synaptic input, not from a cell pacemaker [[McCarthy 2011#^c13]].
- **Depolarisation block.** In flight motoneurons, constant CsChrimson activation gave a few spikes then silence, which the authors think was depolarisation block [[Hurkey 2023#^c23]]. In a slow tibia motor neuron, spikes became very small during large current injection, and the authors do not think it was depolarisation block [[Azevedo 2020#^c20]]. The two are different cells, different drives and different readings of the same sign.
- **Proposed feedback.** GluClα is proposed as a negative-feedback controller in muscle, lowering excitability when glutamate builds up; this is a proposal from expression data, with no electrophysiology [[Sustar 2026#^c18]].

**Where the connectome models run away, or fall silent**

- **Leaky integrate-and-fire on FlyWire (Shiu-type model).** With no noise, the Minnick 2026 BANC version is silent from silence [[Minnick 2026#^c22]]. With receptor input of 5 Hz, activity switches on and stays on after the input is removed [[Minnick 2026#^c23]]. After warm-up with no input, 67 percent of Kenyon cells still fire [[Minnick 2026#^c23]], and 68 percent fire to either of two odours [[Minnick 2026#^c24]]. The authors trace this to a loop between projection neurons and cholinergic local neurons [[Minnick 2026#^c25]] (their interpretation). Scaling that local neurons' output to 0.15 brings Kenyon-cell activity into the range measured in the fly [[Minnick 2026#^c27]], and over gains from 1 down to 0 the share active falls from 43 to 1.8 percent (the claim does not say which gain gives which value) [[Minnick 2026#^c28]]. Signing every antennal-lobe local neuron inhibitory gives 1.4 percent, below the fly's range [[Minnick 2026#^c29]].
- **Noise and weak edges (An 2026, FlyWire v630).** Noise switches the network on where the threshold distance (7 mV) is two to three times the steady-state spread of the voltage [[An 2026#^c17]]. The heavy-tailed spontaneous rates include recurrent amplification, and the author allows part may be a noise artefact [[An 2026#^c18]]. After weak edges are removed, failure is over-excitation and lost inhibition, not lost output [[An 2026#^c20]] [[An 2026#^c21]].

| Edges removed up to (synapses) | Full | 2 | 5 | 10 | 31 |
|---|---|---|---|---|---|
| Suppression of sugar response by bitter (index) [[An 2026#^c22]] | 0.83 | 0.91 | 0.72 | 0.40 | -0.61 |
| MN9 rate, sugar and bitter (Hz) [[An 2026#^c24]] | 5.9 ± 2.9 | 3.5 | 15.1 | 31.0 | 48.1 |

  Both rows: model, noisy (3.5 mV), 10 trials, MN9 output. At k = 31, bitter raises the output. The place of the cliff moves with gain: edges of up to about 13 synapses can go at gain 1.2, fewer than 5 at gain 0.8 [[An 2026#^c32]]. With noise of 3.5 mV the sugar-evoked MN9 rate varies from trial to trial, with a standard deviation 69 percent of the full-model mean [[An 2026#^c19]].
- **Rate model fitted to one resting fly (Li 2026, v783).** The connectome model stays bounded and irregular on held-out data [[Li 2026#^c21]], where a same-size model with no connectome decays toward quiescence or drifts into large excursions [[Li 2026#^c20]]. It has no clipping or saturation; losses above 10^16 are numerical divergence after perturbations that break excitation-inhibition balance [[Li 2026#^c29]]. Silencing the top 5 percent of inhibitory neurons by summed outgoing weight drives the loss to effectively unbounded values; no other bin does [[Li 2026#^c32]]. Silencing single inhibitory cell types (MBON06, LPi15, ILN2F_b) alone does the same, their excitatory partner alone does nothing, and both together return to baseline [[Li 2026#^c35]]. The authors read this as disinhibition [[Li 2026#^c36]]. Blocking excitatory-inhibitory or inhibitory-excitatory synapses inside source cluster S1 (20 to 100 percent) loses boundedness; the same in S2 or S3 does not [[Li 2026#^c33]]. Blocking excitatory-excitatory synapses in S1 raises the loss with rates still bounded [[Li 2026#^c34]]. A freely learned readout destabilised training [[Li 2026#^c22]].
- **Silencing in the 827-neuron trained model (Ozdil 2026).** Silencing inhibitory clusters WED and c6 amplified network activity more widely, in all seeds [[Ozdil 2026#^c26]]. "Activity" there counts only neurons that rose to more than five times their intact value [[Ozdil 2026#^c25]]. The free parameters were set to start in plausible ranges so no group dominates [[Ozdil 2026#^c31]].

**Scaling that keeps a model stable (assumption, not fly data)**

| Source | What was scaled | Value | Model |
|---|---|---|---|
| Beiran 2025 | central-complex weights, largest eigenvalue real part | 0.8 [[Beiran 2025#^c08]] | rate network, hemibrain |
| Pospisil 2024 | signed-count matrix, maximum eigenvalue | 1 [[Pospisil 2024#^c11]] | linear and rate circuits, v783 |
| Kakaria 2017 | bridge-to-E-PG excitation | stronger gives too-stable bumps then seizure [[Kakaria 2017#^c29]] | 60-neuron spiking model |

- Linear networks are stable only if all eigenvalue real parts are below one; this is assumed [[Beiran 2025#^c16]]. Pospisil says the scale from synapse count to effect is unknown; zero gives no computation, too large is unstable [[Pospisil 2024#^c11]]. The conductance simulation was tuned to be stable and a stronger stimulation would push it to chaos [[Pospisil 2024#^c24]]. Pospisil's first eigenvector is a set of mutually inhibiting neurons with a negative eigenvalue, which inactivate quickly after activation [[Pospisil 2024#^c27]]. Pospisil states that identifying realistic dynamics is outside what was done [[Pospisil 2024#^c30]].
- Beiran: diverging student networks were retrained from a new seed [[Beiran 2025#^c17]]; an L2 penalty was added against instabilities [[Beiran 2025#^c18]]; central-complex weights with untrained gains and biases did not give a stable attractor [[Beiran 2025#^c19]].
- Lappalainen kept activity neither zero nor exploding by a penalty on resting potentials [[Lappalainen 2024#^c25]] [[Lappalainen 2024#^c26]], and split the large cell CT1 because the joined model with electrical synapses often oscillated [[Lappalainen 2024#^c03]].

**Other models, other animals (what they show about mechanism only)**

- **Macaque cortex (Schuecker 2017, spiking, not fly).** With the original drive, layer 5 and 6 excitatory populations are almost silent (5E 0.09 spikes/s, 6E 2e-5 spikes/s) [[Schuecker 2017#^c18]] [[Schuecker 2017#^c19]]. Raising drive by a few percent gives unrealistic high rates, because the low-activity basin shrinks [[Schuecker 2017#^c20]] [[Schuecker 2017#^c23]]. Excitatory loops give a low and a high state together [[Schuecker 2017#^c21]], and in the high state neurons fire near the reciprocal of the refractory period [[Schuecker 2017#^c25]]. Changing indegrees by 11.3 percent and removing 35 of 603 connections kept the low state stable up to 1.15 times the drive [[Schuecker 2017#^c28]] [[Schuecker 2017#^c29]]. The authors take this to mean the network is near an instability [[Schuecker 2017#^c30]], and judge that no extra stabilising mechanism is needed [[Schuecker 2017#^c38]]; they also note the model has no short-term plasticity, scaling or adaptation, which may prevent a real network entering the high state [[Schuecker 2017#^c37]].
- **Central-complex spiking model (Kakaria 2017).** A single upstream spike starts a bump that lasts indefinitely [[Kakaria 2017#^c22]], and activity can vanish for tens of ms and return [[Kakaria 2017#^c23]]. Of 24,000 circuits with perturbed strengths, most seized or were silent in some class and about 1.5 percent worked as a ring attractor [[Kakaria 2017#^c27]]. Modest changes of up to 50 percent in one class seldom changed the mode [[Kakaria 2017#^c28]]. Strengthening inhibition onto P-EN or P-EG silenced them [[Kakaria 2017#^c30]].
- **Walking-bout rate models (Maesani 2015).** Without noise, the best model stays at stable points below the walking threshold and never walks [[Maesani 2015#^c29]]. Noise moves it between equilibria [[Maesani 2015#^c28]]. The authors propose the post-odour dip is a changed trajectory in a fixed network [[Maesani 2015#^c34]]. These networks are not meant to match fly anatomy [[Maesani 2015#^c13]].

**Robustness of predictions**

- In the Shiu 2024 model, changing the synaptic weight by 30 percent, with sensory input compensated, kept 90.2 percent (decrease) and 95 percent (increase) agreement with default predictions [[Shiu 2024#^c49]] [[Shiu 2024#^c50]]. Changing the inhibitory to excitatory ratio by 50 percent made little difference [[Shiu 2024#^c51]]. Membrane time constant, delay and refractory period were not tested [[Shiu 2024#^c53]]. These are agreement of predictions, not a test of boundedness without drive. Silencing single neurons changed MN9 most at low drive [[Shiu 2024#^c55]].
- In flies, silencing single proboscis-extension neuron types or MN9 mostly left yeast feeding unchanged [[Tastekin 2025#^c11]] (authors read this as robustness).

**Against the model's assumption** (silent without drive, one weight, fixed sign, no adaptation)

- Where the same constants were used on a connectome, a loop of cholinergic local neurons and projection neurons sustains activity with no receptor input [[Minnick 2026#^c23]], and output depends on gain more than on the connectome version [[An 2026#^c32]]. Both are for LIF models, not flies.
- Excitation-inhibition balance matters in the models that tested it: removing weak edges, silencing a few inhibitory cells, or blocking cross-type synapses in one cluster each give runaway [[An 2026#^c21]] [[Li 2026#^c35]] [[Li 2026#^c33]]. This bears on Q014.
- Schuecker suggests adaptation and plasticity may keep a real network out of the high state [[Schuecker 2017#^c37]]; this is a suggestion in a macaque model.

**For it**

- Shiu 2024 predictions held under 30 percent weight changes and 50 percent changes in inhibitory ratio [[Shiu 2024#^c49]] [[Shiu 2024#^c51]]. Li 2026 got stable, irregular fits with no clipping and no adaptation [[Li 2026#^c21]] [[Li 2026#^c29]].

**Not settled by these**

- Whether any real fly brain network has a runaway state, and what holds it back. No source measured it.
- How much of An 2026's spontaneous firing is noise artefact [[An 2026#^c18]].
- What a resting brain does: Li 2026 fitted one fly at neuropil level, and calcium is not firing rate.
- Where glutamate excites or inhibits: no claim here bears on it beyond the transmitter counts in Lin 2024.

## In the project

- On MaleCNS the published model runs away from any input and does not come back; `settled` is the fewest changes found that stop it ([[saturation]]; `crates/drosophila-core/presets/settled.json`).
- Measured on 2026-11-20 at the weights the sources' ratios give, and with glutamate's sign changed by group: [[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]].
- [[limitations#^B7|limitation B7]], [[limitations#^C1|limitation C1]], [[limitations#^C2|limitation C2]]; [[Q014 cause of runaway|Q014]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c17|c17]] *model*. The noise switches the network on where the threshold distance (7 mV) is two to three times the steady-state spread of the noise-driven voltage, and at 3.5 mV the rate distribution has a heavy tail.
- [[An 2026#^c18|c18]] *interpretation*. The heavy-tailed spontaneous firing includes recurrent amplification in neurons with many inputs, and the author allows that part of the over-excitation may be an artefact of the noise.
- [[An 2026#^c19|c19]] *measurement*. With noise of 3.5 mV the sugar-evoked MN9 rate varies strongly from trial to trial: the standard deviation is 69% of the full-model mean.
- [[An 2026#^c20|c20]] *model*. In the noisy model, after weak edges are removed the sugar output stays at or above the full model's instead of falling silent.
- [[An 2026#^c21|c21]] *observation*. In the noisy model, failure after removal of weak edges is over-excitation and loss of inhibition rather than loss of output.
- [[An 2026#^c22|c22]] *model*. In the noisy model the bitter suppression of the sugar response weakens step by step as weak edges are removed: the suppression index goes from 0.83 in the full model to 0.91, 0.72, 0.40 and -0.61 after removing edges of up to 2, 5, 10 and 31 synapses, where bitter then raises the output.
- [[An 2026#^c24|c24]] *model*. In the noisy model the MN9 rate under sugar and bitter together rises from 5.9 ± 2.9 Hz in the full model to 3.5, 15.1, 31.0 and 48.1 Hz after removing edges of up to 2, 5, 10 and 31 synapses.
- [[An 2026#^c32|c32]] *model*. The place of the cliff in the model's sugar output depends on the gain and so on the model's operating point: edges of up to about 13 synapses can be removed at gain 1.2, fewer than 5 at gain 0.8.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c20|c20]] *observation*. Spikes in the slow motor neuron became very small and hard to identify during large current injections and the depolarisation they caused; the authors do not think the neurons entered depolarisation block.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c08|c08]] *model*. The overall scale of the central-complex weight matrix was set so that the largest eigenvalue has real part 0.8, and only then were gains and biases trained.
- [[Beiran 2025#^c15|c15]] *model*. The noise of the teacher is zero and that of the students is weak, which is said to give the students stability in training.
- [[Beiran 2025#^c16|c16]] *model*. For linear networks the dynamics are stable only if the real parts of all eigenvalues of the weight matrix are below one; this is assumed.
- [[Beiran 2025#^c17|c17]] *model*. Student networks whose activity diverged in training were retrained from a new random seed until they converged; none else was excluded.
- [[Beiran 2025#^c18|c18]] *model*. A small L2 penalty on the loss was added when training the larval students, to reduce instabilities in the solutions.
- [[Beiran 2025#^c19|c19]] *model*. Students for the central complex, with the right weights but gains and biases that did not come from the teacher, did not behave as ring attractors: the connectivity alone does not give a stable attractor.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c27|c27]] *model*. Without an H-current, many model responses rang, which the author takes to be instability in feedback loops.
- [[Borst 2025#^c30|c30]] *model*. With the H-current, ringing was almost absent and the division into transient and sustained cells was as clear as in the data.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c17|c17]] *anatomy*. Among the descending neurons downstream of the command-like neurons there is strong recurrent connectivity, including some inhibition.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c17|c17]] *measurement*. The probability that a glomerulus is innervated by a local neuron is positively correlated with the mean odour-evoked firing rate of the receptor neurons that end in it (r = 0.63, p < 0.005, 23 glomeruli; rates from another study averaged over 110 odours).
    - supported by [[Chou 2010#^c18]]
- [[Chou 2010#^c18|c18]] *interpretation*. The authors read the correlation between the innervation of a glomerulus by local neurons and its receptor neuron drive as consistent with the density of inhibitory innervation being adapted to the average afferent input to each glomerulus, if the odours are representative of natural ones.
    - supports [[Chou 2010#^c17]]
- [[Chou 2010#^c33|c33]] *interpretation*. The authors read the high spontaneous firing of pan-glomerular local neurons as a sign that they broadcast tonic inhibition across the lobe, and the inhibition of these cells by odours, because they are mainly GABAergic, as a disinhibition of the whole lobe in an odour.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c25|c25]] *model*. In the biological connectome, activity spreads from the eye to the rest of the brain gradually over the propagation steps, though a large share of neurons (about 80%) is reached in very few steps.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c12|c12]] *model*. The model saturates and quantizes each neuron's states on every delivered event, so that the order in which events arrive changes the trajectories.
- [[FPGAFly 2026#^c13|c13]] *model*. The range of u and g treated as normal is u from -4096 to 896 and g from -1024 to 1023; states outside it can occur and are clipped or quantized.
- [[FPGAFly 2026#^c15|c15]] *model*. Compressing each neuron's state to a shared 24-bit code keeps the compressed model close to the uncompressed one: population correlation in 5 ms bins 0.9904 to 0.9995 and firing-rate mean absolute error over active neurons 0.0709 to 0.231 Hz, with an exact spike match of 42.17%.
- [[FPGAFly 2026#^c16|c16]] *model*. A model in which independent fixed-point fields of 24 bits hold the states suppresses 62.6% of spikes and loses its population dynamics (correlation as low as -0.0017).

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c15|c15]] *observation*. The order in which the motoneurons fire changes from time to time in flight, but returns to one or two preferred orders, and the same orders are preferred in different animals.
    - supported by [[Hurkey 2023#^c55]]
- [[Hurkey 2023#^c23|c23]] *observation*. Constant red-light activation with CsChrimson in the motoneurons gave a few spikes followed by silence, which the authors think was a depolarization block.
- [[Hurkey 2023#^c33|c33]] *observation*. Strengthening the electrical coupling by over-expressing ShakB in the motoneurons makes them fire together.
- [[Hurkey 2023#^c47|c47]] *model*. The model's noise is a zero-mean white-noise current of strength 0.949 pA ms^1/2; the stochastic runs used the Heun method with a 3 µs step.
- [[Hurkey 2023#^c51|c51]] *model*. In the model, weak coupling (coupling coefficient under 0.05) gives splayed firing, intermediate coupling (0.05 to 0.21) lowers the splay and gives several stable states, and coupling above 0.21 gives synchrony.
- [[Hurkey 2023#^c52|c52]] *model*. In the model, 60 s of simulation gave an MN4-MN5 synchronization index of 0.54 (median) at a coupling coefficient of 0.005 and 1.0 at 0.258.
    - supports [[Hurkey 2023#^c34]]
- [[Hurkey 2023#^c54|c54]] *model*. Increasing the Shab conductance in the model moves spike onset from the homoclinic type through SNIC to Hopf, and the coupled model then synchronizes instead of splaying.
- [[Hurkey 2023#^c57|c57]] *model*. The model has no mechanism that keeps the firing rate steady, and at intermediate coupling it gives firing rates the authors call biologically implausible.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c18|c18]] *model*. Gaussian noise with mean zero and a standard deviation of 3 × 10^-10 V is added to every neuron at every time step, so that the bump can move spontaneously.
- [[Kakaria 2017#^c22|c22]] *model*. In the model a single spike upstream of one E-PG is enough to start a bump of activity that lasts indefinitely with no further input spike.
- [[Kakaria 2017#^c23|c23]] *model*. In the model, activity can vanish for tens of milliseconds, with no neuron of the circuit firing, and return at the same position, which the authors take to mean it is held in subthreshold voltages.
- [[Kakaria 2017#^c26|c26]] *model*. When the synapse strengths of the circuit were varied, the circuit fell into 15 modes of activity; three had neurons with essentially no activity and five had seizing neurons.
- [[Kakaria 2017#^c27|c27]] *model*. Of 24,000 circuits whose synapse strengths were each perturbed with noise of one standard deviation of the baseline value, the vast majority seized or were silent in at least one class, and about 1.5% worked as a ring attractor.
- [[Kakaria 2017#^c28|c28]] *model*. Raising or lowering a class's synapse strength by up to 50% seldom changed the circuit's mode of activity.
- [[Kakaria 2017#^c29|c29]] *model*. Making the excitatory drive from the bridge onto the E-PG neurons stronger led, step by step, to too-stable bumps and then to seizure across the whole circuit.
- [[Kakaria 2017#^c30|c30]] *model*. Strengthening inhibition onto the P-EN or P-EG neurons, by reversing the excitatory input or by raising the inhibitory strength, silenced those neurons, while the opposite changes led to seizure.
- [[Kakaria 2017#^c31|c31]] *model*. In bump-producing circuits found by random search, almost every connection class could have its sign reversed, except the Pintr onto P-EN and Pintr onto P-EG connections, which could be silenced but not made excitatory.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c03|c03]] *model*. The one large cell, CT1, was split into two cell types (CT1(Lo1) and CT1(M10)) because a multi-compartment model joined by bidirectional electrical synapses often oscillated in earlier modelling attempts, and because its terminals act as independent units.
- [[Lappalainen 2024#^c20|c20]] *model*. During training a time constant is kept at or above the integration step, so that the Euler integration stays valid.
- [[Lappalainen 2024#^c25|c25]] *model*. Resting potentials were additionally trained, for 150,000 iterations, with a penalty on the time-averaged response of the central cell of every type, so as to give configurations with activity that is neither zero nor exploding in any neuron.
- [[Lappalainen 2024#^c26|c26]] *model*. The penalty has weight 1 below the target mean activity and 0.01 above it, with overall weight 0.1 and a target of 5 in arbitrary units.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c20|c20]] *model*. A model with the same number of parameters and no connectome (a gated recurrent unit) fits the training half about as well (functional connectivity r = 0.941 against 0.994) but loses the fast fluctuations on the held-out half, some neuropils decaying toward quiescence and others drifting into slow, large excursions.
- [[Li 2026#^c21|c21]] *model*. The connectome model keeps generating stable, irregular activity through the held-out segment.
- [[Li 2026#^c22|c22]] *model*. Replacing the fixed anatomical readout with a freely learned linear one destabilised training, several runs diverging before a usable fit.
- [[Li 2026#^c28|c28]] *model*. In the model, the outgoing synapses of the 14 neuropils of source cluster S1 (medulla, lobula, lobula plate, ventrolateral neuropils, fan-shaped body, among others) are needed for bounded activity: with S2, S3 or both kept and S1 ablated, rates leave the bounded regime.
- [[Li 2026#^c29|c29]] *model*. The model has no clipping or saturation at any stage; losses above 10^16 are numerical divergence of the rates after perturbations that break excitation-inhibition balance.
- [[Li 2026#^c30|c30]] *model*. Silencing the 3% of neurons whose time constants training shortened most does little up to a 2.5% block (loss near 0.1), then raises the loss about a thousandfold at 3%.
- [[Li 2026#^c31|c31]] *model*. Silencing excitatory neurons of the shortened-time-constant group changes the loss by orders of magnitude less than silencing the inhibitory ones, which reproduce the full effect.
- [[Li 2026#^c32|c32]] *model*. Silencing the top 5% of inhibitory neurons ranked by the size of their summed outgoing weight drives the loss to effectively unbounded values; no other 5% to 100% bin does.
- [[Li 2026#^c33|c33]] *model*. Blocking 20% to 100% of the excitatory-to-inhibitory or inhibitory-to-excitatory synapses inside S1 takes the rates out of the bounded regime and the correlation to zero or below; the same blockade inside S2 or S3 leaves both at baseline.
- [[Li 2026#^c34|c34]] *model*. Blocking excitatory-to-excitatory synapses inside S1 raises the loss from about 0.16 to about 0.85 with rates still bounded, and blocking inhibitory-to-inhibitory ones barely moves it.
- [[Li 2026#^c35|c35]] *model*. Silencing the inhibitory cell types MBON06, LPi15 or ILN2F_b alone (two to four cells each) drives the loss to unbounded values; silencing the excitatory partner alone leaves it at baseline, and silencing both returns it to baseline.
- [[Li 2026#^c36|c36]] *interpretation*. The authors conclude that the runaway after silencing an essential inhibitory cell is disinhibition: the inhibition released one excitatory partner into runaway activity.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c15|c15]] *anatomy*. Of 127,978 neurons, 77,607, about two in three, take part in at least one reciprocal connection, and the probability that a connection has a returning connection is 0.138.
- [[Lin 2024#^c16|c16]] *anatomy*. The brain is highly recurrent: 93.3 percent of neurons are in one strongly connected component, in which the average shortest directed path is 4.42 hops and every neuron is reachable within 13.
- [[Lin 2024#^c17|c17]] *anatomy*. Three-neuron feedforward motifs are under-represented and recurrent motifs over-represented, compared with random graphs that keep the same numbers of connections per neuron.
- [[Lin 2024#^c18|c18]] *anatomy*. The most common reciprocal pairing of transmitters is acetylcholine with GABA and the second is acetylcholine with glutamate; both pair an excitatory with an inhibitory neuron, and both occur more often than chance.
- [[Lin 2024#^c19|c19]] *anatomy*. Excitatory-excitatory (acetylcholine-acetylcholine) and inhibitory-inhibitory (GABA-GABA) reciprocal pairs are under-represented.
- [[Lin 2024#^c23|c23]] *anatomy*. Neurons with a reciprocal degree above 100 are mostly GABAergic, and neurons of high total degree are mostly GABAergic; for many of these, over half their connections are reciprocal.
- [[Lin 2024#^c24|c24]] *anatomy*. The neurons with the very highest degree (above about 100) are not preferentially connected to each other, and most of them are GABAergic.
- [[Lin 2024#^c26|c26]] *anatomy*. Feedforward loops are mostly cholinergic, and the most common composition is three cholinergic neurons; 3-unicycles contain more GABAergic and glutamatergic neurons, and the three most common compositions each have at least one inhibitory neuron.
- [[Lin 2024#^c28|c28]] *anatomy*. Rich-club neurons (total degree above 37, 30 percent of neurons) are less likely to be cholinergic and more likely to be GABAergic than the whole brain; integrators are 49 percent cholinergic and broadcasters 75 percent.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c09|c09]] *observation*. In warm-cool projection neurons, blocking synaptic inhibition tended to induce oscillations of the membrane potential.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c12|c12]] *model*. The networks are continuous-time recurrent neural networks, which do not model ionic conductances or action potentials but are said to keep the dynamical character of neural circuits.
- [[Maesani 2015#^c13|c13]] *model*. The networks are not intended to correspond to the anatomy of the fly's action-selection circuits; they are meant as predictions about emergent dynamics.
- [[Maesani 2015#^c14|c14]] *model*. Each neuron's state follows a first-order equation: the state decays with time constant tau, and is driven by the sigmoid outputs of all neurons weighted by w, plus an input I.
- [[Maesani 2015#^c15|c15]] *model*. A neuron's output is the logistic sigmoid of its state plus a constant bias.
- [[Maesani 2015#^c18|c18]] *model*. The networks were fully connected, with recurrent and reciprocal connections, and each neuron had a bias input that constitutively drives its activity.
- [[Maesani 2015#^c19|c19]] *model*. One neuron was chosen in advance as the output neuron; the virtual fly walked when that neuron's output was at or above a threshold between 0 and 1, and was otherwise stationary.
- [[Maesani 2015#^c20|c20]] *model*. Each neuron in a fluctuation-driven model received Gaussian noise whose standard deviation was a fitted parameter of that neuron; the noise stood for ongoing fluctuations from both network dynamics and stochastic neuronal noise.
- [[Maesani 2015#^c22|c22]] *model*. The equations were integrated with a fourth-order Runge-Kutta method at a constant step of 10 ms, and each simulation first ran 5 min of model time that was discarded.
- [[Maesani 2015#^c23|c23]] *model*. Networks of 1 to 5 neurons were generated, 50 for each size, with and without noise, and their parameters (weights, tau, biases, noise strengths, threshold, noise step) were fitted by particle swarm optimisation with 50 solutions and at most 200 iterations.
- [[Maesani 2015#^c28|c28]] *model*. Two-neuron fluctuation-driven models had two stable equilibria, both below the walking threshold; walking happened when fluctuations lifted activity near the upper equilibrium above the threshold.
- [[Maesani 2015#^c29|c29]] *model*. In the best fluctuation-driven model with the noise removed, activity stayed trapped at stable equilibria below the walking threshold, so the model never walked; with noise it moved between equilibria and sometimes crossed the threshold.
- [[Maesani 2015#^c30|c30]] *model*. Two-neuron multistable models fell in three classes by how often activity switched between the two stable points in 30 simulated minutes: Class 1 many times, Class 2 rarely, Class 3 never.
- [[Maesani 2015#^c31|c31]] *model*. The best Class 1 model reproduced the odor-evoked walking of all three DGRP strains with only the odor input strength and the output threshold refitted; the best Class 2 model did not (RMSE above 0.08).
- [[Maesani 2015#^c33|c33]] *model*. In the model, the odor turned the multistable network into one with a single subthreshold stable point; after the odor, activity stayed near that point and returned slowly to the original equilibria, which gave the lowered walking after the odor.
- [[Maesani 2015#^c34|c34]] *interpretation*. The authors propose that the lowered walking after an odor may be explained by the changed trajectories of a fixed network, with no change in synaptic strength and no physiological depression.

### [[Mann 2021]]

Adult female D. melanogaster, 5 days old (whole-brain imaging) or 5 to 10 days old (optogenetics), raised at 25 °C; head-fixed and immobilised, frontal head cuticle removed, imaged at room temperature by two-photon microscopy with calcium (GCaMP6s, jRGECO1a), pyruvate (Pyronic) and ATP (iATPSnFR) sensors in all neurons; leg movement filmed at 20 frames a second.

- [[Mann 2021#^c12|c12]] *interpretation*. The authors conclude from the unchanged structure of the correlation map that intrinsic functional connectivity is stable over short timescales.
    - supports [[Mann 2021#^c11]]

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c13|c13]] *interpretation*. The rhythmic oscillation of lLNv is concluded not to be a pacemaker of the cell but to come from synchronised synaptic input, excitatory and inhibitory.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c22|c22]] *model*. The network with no input is silent: the as-read network fires none of its Kenyon cells when started from silence.
- [[Minnick 2026#^c23|c23]] *model*. With no receptor input, after a warm-up, the as-read network still fires 67% of its Kenyon cells, and 5 Hz of receptor input switches the activity on so that it stays on once the input is removed.
- [[Minnick 2026#^c24|c24]] *model*. The as-read network fires 68% of its Kenyon cells to either of two odours of five glomeruli each, and 74% of the projection neurons.
- [[Minnick 2026#^c25|c25]] *interpretation*. The dense code and the self-sustained activity come from a loop between the antennal lobe's projection neurons and its cholinergic local neurons.
- [[Minnick 2026#^c27|c27]] *model*. Scaling the output of the cholinergic local neurons to 0.15 of its value brings the Kenyon-cell activity into the range measured in the fly.
- [[Minnick 2026#^c28|c28]] *model*. Scaled by gains 1, 0.5, 0.25, 0.15, 0.1, 0.075, 0.05 and 0, the share of Kenyon cells active falls from 43% to 1.8%, and below the gain of 1 the matched code follows its input (4.2% at 0 Hz, 8.3% at 5 Hz, 43% at 40 Hz, 68% at 120 Hz).
- [[Minnick 2026#^c29|c29]] *model*. Signing every antennal-lobe local neuron inhibitory instead gives 1.4% of the Kenyon cells active, below the fly's range.
- [[Minnick 2026#^c32|c32]] *model*. Silencing the labelled APL lowers the share of Kenyon cells active from 68% to 61%; signing both APL cells GABAergic lowers it from 68% to 42%, as does applying every verified sign.
- [[Minnick 2026#^c48|c48]] *model*. With the rewired network the mushroom body is silent under the same receptor drive (0.006 spikes per neuron, 2% active).
- [[Minnick 2026#^c54|c54]] *model*. In the network as read the depression is not associative, because the as-read Kenyon cells fire without the odour (67% at 0 Hz receptor input).

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c22|c22]] *model*. In the three models studied further (11, 16 and 22), a slight asymmetry of the left and right JO-F input gave a fully unilateral aMN4 response, and equal input gave no aMN4 activity.
- [[Ozdil 2026#^c25|c25]] *definition*. Global network activity after a silencing is the number of neurons whose activity during stimulation is more than five times its value in the intact network; neurons that decreased are not counted.
- [[Ozdil 2026#^c26|c26]] *model*. In the model, silencing the inhibitory clusters WED and c6 amplified network activity more widely, in all seeds.
- [[Ozdil 2026#^c31|c31]] *model*. The authors designed the free parameters so that they start in plausible ranges, to keep any group of neurons from dominating the network by abnormally high activity at the start.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c10|c10]] *model*. The matrix of signed counts is "scaled for stability" before use as the prior mean and in the eigendecomposition.
- [[Pospisil 2024#^c11|c11]] *model*. For the two simulated circuits the matrix was scaled to a maximum eigenvalue of 1, and the scale from synapse number to linear effect is said to be unknown; zero scaling would give no computation and too large a scale would make the dynamics unstable.
- [[Pospisil 2024#^c24|c24]] *model*. A hand-tuned conductance simulation is kept stable by choice: the authors state that they tuned it so that dynamics are stable, and that a stronger stimulation would push it into chaotic regimes.
- [[Pospisil 2024#^c26|c26]] *model*. The eigenvalues of the signed-count matrix decay slowly: the 1,000th has about a tenth of the magnitude of the largest.
- [[Pospisil 2024#^c27|c27]] *model*. The first eigenvector of the matrix, the one with the largest eigenvalue, is a set of mutually inhibiting neurons (VCH, DCH, LPi15 and Am1 of the lobula plate) with a negative real eigenvalue: the linear dynamics alternate in sign at each step, and with rectified activity the neurons inactivate rapidly after activation.
- [[Pospisil 2024#^c30|c30]] *interpretation*. Identifying biophysically realistic models of neural dynamics from the connectome and measured activity is stated to be outside what was done.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c18|c18]] *observation*. With the original external drive, excitatory populations 5E and 6E in most areas are almost or wholly silent, unlike empirical data, while layers 2/3 and 4 reach realistic activity.
- [[Schuecker 2017#^c19|c19]] *measurement*. Averaged across areas, population 5E fires at 0.09 spikes/s and 6E at 2e-5 spikes/s in the original model.
- [[Schuecker 2017#^c20|c20]] *observation*. Raising the external drive to those populations by only a few percent drives the model into a state with unrealistically high rates, because the basin of attraction of the low-activity state shrinks.
- [[Schuecker 2017#^c21|c21]] *model*. Excitatory-excitatory loops make the stationary rates multi-stable: a low-activity and a high-activity state exist together.
- [[Schuecker 2017#^c22|c22]] *model*. Bistability needs a point of inflection in the neuron's input-output curve, which a leaky integrate-and-fire neuron has and a perfect integrate-and-fire neuron does not.
- [[Schuecker 2017#^c23|c23]] *model*. In the simple network, raising external drive raises the low-activity rate but shrinks its basin of attraction, and at higher drive the low-activity state loses stability.
- [[Schuecker 2017#^c24|c24]] *model*. The refractory period only matters at very high input, where the neuron's rate saturates at 500 spikes/s for the given parameters.
- [[Schuecker 2017#^c25|c25]] *observation*. In the runaway high-activity state of the model, neurons fire regularly and close to the reciprocal of their refractory period.
- [[Schuecker 2017#^c26|c26]] *model*. The targeted aim was for every population to fire at 0.05 spikes/s or more while avoiding a state of 30 spikes/s or more.
- [[Schuecker 2017#^c27|c27]] *interpretation*. The method needs only two weak constraints on activity, that no population is silent and that the network is globally stable, and these suffice to obtain realistic layer- and area-specific rates.
- [[Schuecker 2017#^c28|c28]] *model*. Four iterations of changing connection counts keep the low-activity state stable for an increase of the external drive to 1.15 times the original.
- [[Schuecker 2017#^c29|c29]] *model*. To do this the average total indegrees were changed by 11.3%, and 35 of 603 inter-area connections were removed.
- [[Schuecker 2017#^c30|c30]] *interpretation*. Only small changes to the structure were needed, which the authors take to show that the network operates close to an instability.
- [[Schuecker 2017#^c31|c31]] *interpretation*. The instability is caused by raised rates in excitatory populations, mostly the layer 5 excitatory population, and a loop between areas 46 and FEF is critical.
- [[Schuecker 2017#^c32|c32]] *measurement*. After the connectivity was changed, the model could be driven at 1.125 times the original drive with inhibition reduced to g = -11; population 5E then fires at 3.0 spikes/s on average and 6E at 0.4 spikes/s.
- [[Schuecker 2017#^c33|c33]] *measurement*. All populations of the modified model fire between 0.05 and 30 spikes/s, where in the original model a considerable fraction of excitatory neurons were silent.
- [[Schuecker 2017#^c37|c37]] *interpretation*. The model has no short-term synaptic plasticity, synaptic scaling or spike-frequency adaptation, and the authors suggest these may prevent a real network entering the high-activity state.
- [[Schuecker 2017#^c38|c38]] *interpretation*. The authors judge that the connectivity changes alone yield globally stable activity, so that additional stabilising mechanisms are not required.
- [[Schuecker 2017#^c39|c39]] *interpretation*. With a conductance-based neuron model the gain falls when excitatory and inhibitory input rise together, which generally makes a system more stable, though the bistability caused by excitatory input is expected to remain.
- [[Schuecker 2017#^c40|c40]] *interpretation*. Layer 5 excitatory cells have a critical role in the model's dynamics; the authors suggest this comes jointly from network structure and from single-neuron pacemaker properties reported in other studies.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c29|c29]] *interpretation*. The authors suggest that Krasavietz class 1 and class 2 LNs, which code the input tonically in proportion to its strength and duration, might serve gain control of the receptor neurons' input, with the receptor neuron axon terminals as the proposed target of GABAergic inhibition.
- [[Seki 2010#^c30|c30]] *interpretation*. The authors suggest that local circuits of tightly connected glomeruli could contribute to lateral inhibition and input integration by subthreshold activity.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c49|c49]] *observation*. W_syn was changed by 30 percent in each direction, the sensory input being changed to compensate; with a 30 percent decrease the predictions agreed with 90.2 percent of the default predictions.
- [[Shiu 2024#^c50|c50]] *observation*. With W_syn raised by 30 percent the predictions agreed with the default model on 95 percent of the 164 predictions and were 88 percent accurate.
- [[Shiu 2024#^c51|c51]] *observation*. Changing the inhibitory to excitatory weight ratio by 50 percent made little difference: decreasing inhibition gave 95 percent agreement with the default and accuracy 88 percent (from 91); increasing it gave 96 percent agreement and 89 percent accuracy.
- [[Shiu 2024#^c53|c53]] *interpretation*. Robustness to the membrane time constant, the delay and the refractory period was not tested, on the argument that they only change overall firing rates.
- [[Shiu 2024#^c55|c55]] *observation*. Silencing single neurons changed MN9 firing most when the sugar neurons were driven at low rates, which the authors read as more redundancy at stronger stimulation.
- [[Shiu 2024#^c64|c64]] *observation*. Of 95 cell types predicted not to elicit extension at 50 Hz, 4 had non-zero rostrum extension; at 200 Hz five more false positives appear.

### [[Sustar 2026]]

Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.

- [[Sustar 2026#^c18|c18]] *interpretation*. GluClα is also proposed as a negative-feedback controller: glutamate built up in intense motor activity would activate it and lower muscle excitability.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c11|c11]] *interpretation*. Silencing single neuron types of the proboscis-extension pathway, or the motor neuron MN9, mostly left yeast feeding unchanged, which is read as the feeding circuit being robust to the loss of single parts.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c15|c15]] *observation*. Mushroom body regions and regions of the lateral horn and antennal lobe have higher functional than structural connectivity than the rest of the brain; the superior, ventromedial and ventrolateral neuropils have lower.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c17|c17]] *observation*. Raising the level of ORN activity does not substantially raise the strength of eLN odour responses.
- [[Yaksi 2010#^c18|c18]] *interpretation*. The saturation of eLN odour responses should help keep lateral excitation from growing too strong for strong odours.
- [[Yaksi 2010#^c60|c60]] *measurement*. VC1 PN spiking responses to all test odours were weaker in shakB2 flies than in controls, significantly so for many.
- [[Yaksi 2010#^c64|c64]] *measurement*. Other VC2 PN odour responses were significantly larger in shakB2 flies.
- [[Yaksi 2010#^c66|c66]] *observation*. Most responses of control VC2 PNs are disinhibited by GABA receptor antagonists (5 μM picrotoxin and 20 μM CGP54626).
- [[Yaksi 2010#^c67|c67]] *interpretation*. eLNs are involved in recruiting GABAergic inhibition, presumably through their excitatory synapses onto iLNs.
    - supported by [[Yaksi 2010#^c65]]
- [[Yaksi 2010#^c76|c76]] *interpretation*. A major function of eLNs is to recruit GABAergic inhibition.
- [[Yaksi 2010#^c77|c77]] *interpretation*. The excitation eLNs pass to PNs is probably most important when odours are weak.
- [[Yaksi 2010#^c78|c78]] *interpretation*. The combined excitatory drive from eLNs and PNs onto iLNs may be what makes GABAergic inhibition grow with rising ORN activity.
- [[Yaksi 2010#^c79|c79]] *interpretation*. Increasing inhibition helps keep PN activity from saturating.
