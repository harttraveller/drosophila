---
kind: subject
type: quantity
aliases: [synaptic decay time]
---
How long the current or the voltage change of one synaptic event lasts.

## What the sources say

*2026-11-20, from 14 sources.*

- **Every measurement of the time course of a synaptic event in these sources is either from a reduced preparation or is a model's input.** No source here measured the decay of a synaptic current in an intact fly neuron and reported it as a number. What was measured is listed below, apart from what models assume.
- **What was measured in the fly.**
    - Olfactory projection neuron to lateral horn neuron (ex vivo brain explant, current clamp): each unitary EPSP has a fast rise and a slow decay ([[Liu 2022#^c51]]). The time to peak was 11.9 ± 1.7 ms for VL2a onto local5, 7.1 ± 0.2 ms for VA6 onto local5 and 7.9 ± 0.3 ms for VL2a onto V2 ([[Liu 2022#^c13]]). That is a voltage at the soma, shaped by the cell's cable; the authors read the slow case as filtering and not as slower release.
    - The model of the same synapse is said to overestimate the EPSP time courses modestly, and its waveform was not tuned ([[Liu 2022#^c28]]).
    - A motoneuron spike gives the flight muscle fibre a depolarisation decaying with about 1.7 ms and about 14 ms (3 animals; [[Hurkey 2023#^c37]]). This is a neuromuscular junction on a muscle fibre, not a synapse between neurons.
- **Measured in an expression system, not a fly neuron.** The kainate receptor DKaiR1D of Drosophila, in HEK cell patches, opens with a 10-90% rise of 217 ± 6 µs and deactivates with a rate constant of 2523 ± 218 s<sup>-1</sup> after 1 ms of glutamate ([[Li 2016#^c02]]); our arithmetic: 1/2523 s<sup>-1</sup> is about 0.4 ms. The AMPA-type receptor DGluR1A activates very slowly with Drosophila stargazin and faster with Apis stargazin ([[Li 2016#^c15]]). In oocytes, wild-type GluClα gives fast activating, rapidly inactivating currents, and the S278T mutant's are less inactivating ([[Molina-Obando 2019#^c26]], [[Molina-Obando 2019#^c27]]). The authors relate the peak of a visual response to GluClα desensitising fast and the plateau to GABA receptors that stay open while transmitter is present ([[Molina-Obando 2019#^c44]]); that is their reading of calcium imaging, not a synaptic current.
- **What models assume.** The brain-scale models of the connectome give every synapse one value, 5 ms, whatever the transmitter. Small-circuit models use other values.

| Source | Value | Of | Claim |
|---|---|---|---|
| [[Shiu 2024]] | 5 ms decay of the conductance g, exponential | LIF, FlyWire whole brain | [[Shiu 2024#^c13]], [[Shiu 2024#^c03]] |
| [[An 2026]] | 5 ms, alpha-shaped current | LIF, FlyWire | [[An 2026#^c04]], [[An 2026#^c01]] |
| [[Minnick 2026]] | 5 ms, every neuron | LIF, BANC | [[Minnick 2026#^c04]] |
| [[FPGAFly 2026]] | 5 ms, every neuron | LIF, MaleCNS | [[FPGAFly 2026#^c04]] |
| [[Kakaria 2017]] | decay half-life 5 ms, rise 2 ms (text says "2 s") | LIF, 60 central complex neurons | [[Kakaria 2017#^c07]], [[Kakaria 2017#^c08]] |
| [[Gouwens 2009]] | rise 0.2 ms, decay 1.1 ms (25 sites); rise 0.01 ms, decay 0.6 ms (one site) | passive model of an antennal lobe projection neuron | [[Gouwens 2009#^c31]], [[Gouwens 2009#^c32]] |
| [[Tobin 2017]] | rise 0.2 ms, decay 1.1 ms, adapted from an earlier study | passive model, projection neurons of DM6 | [[Tobin 2017#^c34]] |
| [[Liu 2022]] | rise 0.2 ms, decay 1.1 ms, not fitted | passive model, lateral horn neurons | [[Liu 2022#^c28]] |
| [[Schuecker 2017]] | 0.5 ms postsynaptic current | LIF, macaque visual cortex, not a fly | [[Schuecker 2017#^c05]] |
| [[Higuchi 2022]] | double exponential, value not in the claim | Hodgkin-Huxley, 18,728 neurons | [[Higuchi 2022#^c01]] |
| [[Lappalainen 2024]] | none: release is instantaneous | non-spiking optic lobe model | [[Lappalainen 2024#^c07]] |

- **The 5 ms of the brain models is a model's value, and the claims here do not trace it to a fly measurement.** [[An 2026]], [[Minnick 2026]] and [[FPGAFly 2026]] repeat the 5 ms of [[Shiu 2024]] (Minnick says it takes Shiu's parameters). The claims do not say where Shiu's 5 ms comes from.
- **The values differ by a factor of about five between the two fly traditions.** The whole-brain models use 5 ms; the three models of olfactory synapses use a decay of 1.1 ms (and one 0.6 ms), taken in two of them from an earlier study ([[Tobin 2017#^c34]], [[Liu 2022#^c28]]). Kakaria's 5 ms is a half-life, not a time constant; our arithmetic: 5 ms / ln 2 is about 7.2 ms as an exponential time constant. The models also differ in shape: single exponential on a conductance, alpha-shaped current, double exponential, templated current.
- **The models are not for the same quantity.** The 5 ms of the whole-brain models sits on a point neuron that has no cable; the 1.1 ms sits on a compartment model where the cable also shapes the EPSP. [[Gouwens 2009#^c33]] gives a rise of about 1 ms for a miniature EPSC at the soma in its 25-site model, a result of the model that the authors say matches measured miniature EPSCs.
- **Not settled by these:** what the decay of a synaptic current is at an identified synapse in the fly, and whether it differs by transmitter or cell type. No claim here gives it.

**Against the model's assumption** (one 5 ms for every connection, whatever the sender): no claim here measures a fly synapse at 5 ms. The fly-specific values that are used in other models are shorter (1.1 ms, [[Liu 2022#^c28]], [[Tobin 2017#^c34]], [[Gouwens 2009#^c31]]), and the one comparison of such a model with recordings says its EPSPs run modestly too long ([[Liu 2022#^c28]]). The receptor measurements in expression systems show that glutamate-gated channels differ in speed ([[Li 2016#^c15]], [[Molina-Obando 2019#^c26]]), which bears on one value for every transmitter.

**For it:** none of the claims shows that a single value is wrong for the fly; no source measured the decay in intact fly neurons in enough detail to say, and the 5 ms is shared across models of three connectomes ([[Minnick 2026#^c04]], [[FPGAFly 2026#^c04]], [[An 2026#^c04]]).

## In the project

- One value for every connection, in milliseconds: [model.rs:72](../../crates/drosophila-core/src/kernel/model.rs#L72) `tau_synapse: 5.0,`
- [[limitations#^B4|limitation B4]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c01|c01]] *model*. The neurons of the model are single-compartment leaky integrate-and-fire units with alpha-shaped synaptic currents.
- [[An 2026#^c04|c04]] *model*. The synaptic time constant is 5 ms.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c23|c23]] *observation*. The slope of the rising phase of the PSP grew with the rate of extension.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c33|c33]] *interpretation*. The receptors found, GluClα, Rdl and Dα7, are ionotropic and fast and are presumed to add no temporal delay at the synapse; the slow, sustained signals of the two outer arms of the detector are said to be intrinsic to the input neurons.
- [[Fendl 2020#^c34|c34]] *interpretation*. Slow metabotropic receptors for acetylcholine or GABA (for example Gaba-br2) are present in T4/T5 by RNA sequencing and could add a delay at the synapse; this cannot be excluded.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c02|c02]] *model*. A non-refractory neuron is updated each step by u' = u + R(1307(I-u) + 2588g) and g' = g + R(-5191g), where R is a rounding and I is the input drive.
- [[FPGAFly 2026#^c04|c04]] *model*. Every neuron has the same synaptic time constant, 5 ms.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c31|c31]] *model*. The simulated EPSPs for the 25-site model used a reversal potential of −10 mV, a rise time constant of 0.2 ms, a decay time constant of 1.1 ms and a maximum conductance of 2.7×10<sup>−4</sup> S for each of the 25 branches.
- [[Gouwens 2009#^c32|c32]] *model*. The one-site model used a rise time constant of 0.01 ms, a decay time constant of 0.6 ms and a maximum conductance of 0.1 nS.
- [[Gouwens 2009#^c33|c33]] *model*. From the 25-site model, a single quantal conductance should give a miniature EPSC at the soma (held at −65 mV) of about 1.5 pA with a rise time of about 1 ms, which the authors say matches measured miniature EPSCs in TTX.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c17|c17]] *model*. In the single-compartment model the small capacitive currents and their short time constants, compared with the steady-state amplitudes and the synaptic currents, made a differential equation for the voltage unnecessary, so the voltage was computed as the conductance-weighted mean of the reversal potentials.

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c28|c28]] *model*. Each synapse's conductance is a pulse of the stimulus passed through a rise stage and then a decay stage, each a first-order low-pass filter, times a Gaussian weight along the dendrite's preferred-null axis.
- [[Gruntman 2018#^c29|c29]] *model*. In the first fitted solution the excitatory conductance has a rise time of 1.3 ms and a decay time of 6.2 ms, and the inhibitory one a rise of 1 ms and a decay of 307 ms.
- [[Gruntman 2018#^c30|c30]] *model*. In the second fitted solution the excitatory conductance has a rise time of 1 ms and a decay time of 87 ms, and the inhibitory one a rise of 152 ms and a decay of 154 ms.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c01|c01]] *model*. The neurons are multi-compartment Hodgkin-Huxley models and each chemical synapse is a double exponential decay synapse.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c37|c37]] *measurement*. A single motoneuron spike gives the muscle fibre a fast depolarization that decays with a fast time constant of about 1.7 ms and a slow one of about 14 ms.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c56|c56]] *measurement*. In blowflies, the fitted time constant of the elementary events of the synapse's intrinsic noise decreases from about 8 ms to about 0.1 ms as the background goes from 160 to 16,000 photons/s.
- [[Juusola 1995a#^c67|c67]] *interpretation*. In the same model, changes in transmitter release are slower at low backgrounds, where the mean photoreceptor potential is low and the photoresponses are slow, and the modulation of release at high presynaptic potentials is fast.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c07|c07]] *model*. A spike adds to the sending neuron's output current a templated postsynaptic current with an amplitude of 5 nA and a decay half-life of 5 ms.
- [[Kakaria 2017#^c08|c08]] *model*. The rise of the postsynaptic current is given as lasting 2 ms in the equation, and the text calls it "2 s of rise time".

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c26|c26]] *model*. In the model of the ORN-to-PN synapse the size of each current is B(N,p) times q times A(t): release sites drawn from a binomial, times the quantal size, times a depression factor that falls to a fraction α of its value at each ORN spike and recovers with time constant τ.
- [[Kazama 2009#^c28|c28]] *model*. The model's depression parameters are α = 0.72 (the fraction left after each spike) and τ = 2.4 s (the recovery time constant), from a least-squares fit to stimulation at the ORNs' mean spontaneous rate.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c07|c07]] *model*. Synaptic release is instantaneous: the model has no synaptic time course and no synaptic delay.

### [[Li 2016]]

Two Drosophila central-nervous-system ionotropic glutamate receptors (the kainate receptor DKaiR1D and the AMPA receptor DGluR1A) made in HEK293 cells and Xenopus oocytes; outside-out patches and two-electrode voltage clamp at -60 mV, temperature not stated; no fly neuron was recorded.

- [[Li 2016#^c02|c02]] *measurement*. Glutamate applied for 1 ms to DKaiR1D in outside-out patches from HEK cells opened the channel with a 10-90% rise time of 217 ± 6 μs (n = 9) and the response deactivated with a rate constant of 2523 ± 218 s<sup>-1</sup> (n = 9).
- [[Li 2016#^c15|c15]] *observation*. DGluR1A responses to glutamate activate very slowly with Drosophila stargazin and faster with Apis stargazin.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c13|c13]] *measurement*. The VL2a to local5 uEPSP had a slower time to peak (11.9 ± 1.7 ms) than the VA6 to local5 uEPSP (7.1 ± 0.2 ms) and than VL2a onto a different LHN, V2 (7.9 ± 0.3 ms).
- [[Liu 2022#^c28|c28]] *model*. The PN to LHN synaptic conductance is a sum of two exponentials, rise time constant 0.2 ms and decay time constant 1.1 ms, taken from a model of the ORN-PN synapse and not fitted.
- [[Liu 2022#^c51|c51]] *observation*. Each uEPSP has an asymmetric waveform with a fast rise and a slow decay.

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c44|c44]] *model*. In the model, slower quantal release from the photoreceptors makes the LMC response more low-pass and photoreceptor-like.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c04|c04]] *model*. The time constant of the synaptic variable of every neuron is 5 ms.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c20|c20]] *observation*. With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present.
- [[Molina-Obando 2019#^c26|c26]] *measurement*. In oocytes, wild-type GluClα gives fast activating, rapidly inactivating glutamate-induced currents that are sensitive to picrotoxin.
- [[Molina-Obando 2019#^c27|c27]] *measurement*. The GluClα S278T mutant gives glutamate-induced currents in oocytes that are less inactivating than wild type and not sensitive to picrotoxin.
- [[Molina-Obando 2019#^c44|c44]] *interpretation*. GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present.
- [[Molina-Obando 2019#^c45|c45]] *interpretation*. Both GluClα and Rdl are ionotropic ligand-gated chloride channels, and the authors argue ionotropic inhibition suits fast processing in insects.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c14|c14]] *model*. In the linear estimator tests the interaction between neurons is taken to take a fixed 1 ms.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c05|c05]] *model*. The postsynaptic current has a time constant of 0.5 ms.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c03|c03]] *model*. The conductance variable g decays exponentially with the time scale tau.
- [[Shiu 2024#^c05|c05]] *model*. A change in g changes the potential that the neuron decays towards; once g has decayed back to 0 the membrane potential decays back to rest.
- [[Shiu 2024#^c13|c13]] *model*. The synaptic decay time scale is set to 5 ms.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c34|c34]] *model*. Model synaptic conductance: a sum of two exponentials with a rise time constant of 0.2 ms and a decay time constant of 1.1 ms, adapted from an earlier study.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c70|c70]] *interpretation*. Inhibition seems to be recruited more slowly than lateral excitation.
