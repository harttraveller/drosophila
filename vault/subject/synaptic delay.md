---
kind: subject
type: quantity
aliases: [transmission delay, conduction delay]
---
The time between an action potential in one neuron and the start of its effect in the next, with the time the spike takes to travel where the source counts it.

## What the sources say

*2026-11-20, from 13 sources.*

- **No source measures the delay of one fly synapse as a number the model could take.** Every figure for it in these notes is a model's setting, bar one near measurement of about 1 ms ([[Ho 2022#^c17]]).
- **What was measured in the fly.**
  - In an ex vivo brain (adult female, 4 to 10 days old, recording temperature not stated), the onset of a unitary EPSP in an EPG (compass) neuron after a spike in an R5 ring neuron was about 1 ms. It did not change with sleep need ([[Ho 2022#^c17]]). Onset is counted from the peak of the R5 spike to 10% of the EPSP peak ([[Ho 2022#^c19]]). The source calls this comparable to monosynaptic connections in the antennal lobe; the note on the claim says it is taken as showing a monosynaptic connection. It is one pair of cell types.
  - In vivo, in antennal lobe projection neurons (adult female, room temperature not stated), the arrival of a synaptic current differed by 0.3 ms (s.e.m. 0.10, 3 recordings) between the two sides, with one antenna removed ([[Kazama 2009#^c22]]). This is a difference in axonal conduction time between two sides. It is not the delay of one synapse.
  - The delay from an EPSP to a spike in EPG neurons is shorter after sleep deprivation ([[Ho 2022#^c07]]). It is a different quantity (EPSP to spike in the receiving cell, [[Ho 2022#^c20]]) and not a synaptic delay.
- **Measurements that look like delays and are not.**
  - Time to peak of a unitary EPSP in lateral horn neurons (ex vivo): 11.9 ± 1.7 ms for VL2a onto local5, 7.1 ± 0.2 ms for VA6 onto local5, 7.9 ± 0.3 ms for VL2a onto V2 ([[Liu 2022#^c13]]). This is a rise time that cable filtering shapes, not a latency.
  - A song-pulse-triggered GCaMP8m signal peaked about 9 ms after a pulse ([[Gauthey 2026#^c09]]). This is a calcium indicator's signal rebuilt from 60 volumes a second, in whole-brain imaging. It is not a neural or synaptic latency.
- **What models assume.**

| Source | Value | What it is | Claim |
|---|---|---|---|
| [[Shiu 2024]] | 1.8 ms | spike to change in the receiving neuron's potential; LIF, FlyWire female brain | [[Shiu 2024#^c14]] |
| [[An 2026]] | 1.8 ms | LIF, FlyWire female brain, after Shiu et al. 2024 | [[An 2026#^c06]] |
| [[Minnick 2026]] | 1.8 ms, every connection | LIF, BANC connectome | [[Minnick 2026#^c07]] |
| [[FPGAFly 2026]] | 1.8 ms (18 steps of 0.1 ms), all synapses | frozen fixed-point LIF, MaleCNS | [[FPGAFly 2026#^c08]] |
| [[Pospisil 2024]] | 1 ms, fixed | linear estimator tests, FlyWire | [[Pospisil 2024#^c14]] |
| [[Schuecker 2017]] | 1.5 ms (spread 0.75) excitatory, 0.75 ms (spread 0.375) inhibitory | macaque cortex, not the fly | [[Schuecker 2017#^c12]] |
| [[Lappalainen 2024]] | none: release is instantaneous | non-spiking optic lobe model | [[Lappalainen 2024#^c07]] |

  - The four 1.8 ms models share one value for every connection. Nothing in the notes says where the value came from beyond Shiu et al. 2024. The notes of the other three give it as a setting.
  - In [[Schuecker 2017]] the delay differs by sign of the sending cell, and delays between areas are distance divided by 3.5 m/s ([[Schuecker 2017#^c13]]). That is a macaque model.
  - In a rate model fitted to calcium imaging, the integration step is 1/1.2 s, the imaging interval ([[Li 2026#^c07]]). There is no separate delay.
  - [[Shiu 2024#^c53]]: robustness to the delay (with the membrane time constant and the refractory period) was not tested, on the argument that these only change overall firing rates. This is the authors' argument, not a test.
  - Where a model can say what the delay does, one gives the time for spikes to cross its silent network: within 24 ms of an odour pulse from receptor neurons to leg motor pools, within 12 ms to the lateral horn and descending neurons, within 18 ms to the mushroom body, in 6 ms bins ([[Minnick 2026#^c45]]). It is a result of the model, with its 1.8 ms delay, not a measurement.
- **Where a delay is suggested as an explanation.** In T4 neurons, a passive model with the input cells' conductances shifted in time by edge direction differed from the recordings. The source says the differences could be due to selective synaptic delays or to inputs the model left out ([[Groschner 2022#^c25]], [[Groschner 2022#^c23]]). This is an interpretation, not a measured delay.
- **Not settled by these.**
  - A measured, cell-type-resolved synaptic delay in the fly, and its spread between connections. The one fly figure is about 1 ms for one pair of cell types, at an unstated temperature.
  - Whether 1.8 ms, shared by every connection, is a value of the fly or only the value the first model took.
  - How much of a real delay is axonal conduction. [[Kazama 2009#^c22]] gives only a 0.3 ms side-to-side difference, and the other fly sources do not count conduction.
- **For the model's assumption of one delay of 1.8 ms.** Only that the one fly measurement, about 1 ms ([[Ho 2022#^c17]]), is of the same order, and that three other connectome models use the same value ([[An 2026#^c06]], [[Minnick 2026#^c07]], [[FPGAFly 2026#^c08]]). Agreement among models is not evidence about the fly.
- **Against it.** A single value is a choice no fly measurement here supports: the measured figure is 1 ms against 1.8 ms, in one cell pair, and a delay that differs with the sending cell is used in the macaque model ([[Schuecker 2017#^c12]]), though not shown for the fly.

## In the project

- One value for every connection, in milliseconds, whatever the distance: [model.rs:74](../../crates/drosophila-core/src/kernel/model.rs#L74) `delay: 1.8,`
- [[limitations#^B4|limitation B4]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c06|c06]] *model*. The synaptic delay is 1.8 ms.

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c35|c35]] *interpretation*. The authors point out that the recordings are at the cell body and the synapses onto T4 and T5 may add delay, so the true delays between the channels may be longer.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c13|c13]] *model*. The connectome is run as a message-passing network for a fixed number of discrete steps, three by default and two to six in robustness checks, each step standing for one round of synaptic transmission.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c33|c33]] *interpretation*. The receptors found, GluClα, Rdl and Dα7, are ionotropic and fast and are presumed to add no temporal delay at the synapse; the slow, sustained signals of the two outer arms of the detector are said to be intrinsic to the input neurons.
- [[Fendl 2020#^c34|c34]] *interpretation*. Slow metabotropic receptors for acetylcholine or GABA (for example Gaba-br2) are present in T4/T5 by RNA sequencing and could add a delay at the synapse; this cannot be excluded.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c08|c08]] *model*. All synapses share one delay of 18 steps, 1.8 ms.

### [[Gauthey 2026]]

Female D. melanogaster, 3 to 6 days old, pan-neuronal cytoplasmic GCaMP6f (28 volumes/s, whole brain) or GCaMP8m (60 volumes/s, central brain); head-fixed on an air-supported ball, walking, with courtship-song pulse trains played to one side; two-photon light beads microscopy; temperature not stated.

- [[Gauthey 2026#^c09|c09]] *measurement*. Rebuilt from samples within 18 ms either side of each song pulse, the pulse-triggered average of the selected ROIs' GCaMP8m signal peaked about 9 ms after a pulse, and not when the activity was shuffled.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c23|c23]] *model*. The input cells' conductances were shifted in time with edge direction: those of Mi9 advanced, and those of Mi4 and C3 delayed, relative to Mi1 and Tm3, by the inter-ommatidial angle (4.8°) times the cosine of the edge angle, divided by the edge velocity (30° s⁻¹).
- [[Groschner 2022#^c25|c25]] *interpretation*. The differences between the model and the recordings could be due to selective synaptic delays or to the 15% of dendritic inputs from wide-field TmY15 and CT1 neurons that the model left out.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c07|c07]] *measurement*. The delay from an EPSP to a spike in EPG neurons is shorter after sleep deprivation.
- [[Ho 2022#^c17|c17]] *measurement*. The onset of a unitary EPSP in an EPG neuron after an R5 spike was about 1 ms, and did not change with sleep need.
- [[Ho 2022#^c19|c19]] *definition*. The onset time of a unitary EPSP is the time from the peak of the presynaptic spike to the time the EPSP reaches 10% of its peak.
- [[Ho 2022#^c20|c20]] *definition*. EPSP-spike coupling is the time from a presynaptic R5 spike to the following EPG EPSP; a unitary EPSP is counted when a clear depolarization, typically over 0.2 mV, rises monotonically and is phase-locked to an R5 spike.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c20|c20]] *measurement*. In blowflies, for 1 to 2 ms contrast steps the photoreceptor's peak leads the LMC's peak by 0.5 to 3.5 ms under the same illumination; LMCs with larger peaks are generally slower.
- [[Juusola 1995a#^c36|c36]] *observation*. In blowflies, at the lowest background tested the slow LMC response follows the presynaptic signal at a phase of about 180°, so the signal is simply inverted with no further delay; at higher backgrounds the postsynaptic phase is reduced.
- [[Juusola 1995a#^c39|c39]] *measurement*. In blowflies, the difference between the photoreceptor's and the LMC's time to peak in the linear impulse responses is smallest (2 to 3.5 ms) at the three highest backgrounds and largest at the lowest background.
- [[Juusola 1995a#^c48|c48]] *observation*. In blowflies, increased light adaptation gradually changes the synaptic signal transfer from low-pass to band-pass filtering, with decreased synaptic delay and increased contrast gain, while the overall synaptic gain and the intrinsic noise are reduced.
- [[Juusola 1995a#^c49|c49]] *measurement*. In blowflies, the group delay of the synapse falls exponentially from 9 ms to 3.3 ms as the background is raised from about 160 to about 500,000 photons/s.
- [[Juusola 1995a#^c50|c50]] *interpretation*. In blowflies, the apparently inverse time lag seen in step recordings from the dark-adapted eye (the LMC peaking before the photoreceptor) is a manifestation of nonlinearities that white-noise stimulation bypasses, which reveals the true synaptic lag.
- [[Juusola 1995a#^c69|c69]] *observation*. In blowflies, light adaptation increases the overall contrast gain of both the pre- and postsynaptic signals but decreases both the synaptic gain and the transfer delay.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c22|c22]] *measurement*. A synaptic current in one projection neuron arrives 0.3 ms (s.e.m. 0.10, 3 recordings) before or after its twin in the projection neuron on the other side, measured with one antenna removed.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c07|c07]] *model*. Synaptic release is instantaneous: the model has no synaptic time course and no synaptic delay.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c07|c07]] *model*. The model is integrated with an exponential Euler step of 1/1.2 s, the imaging interval.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c13|c13]] *measurement*. The VL2a to local5 uEPSP had a slower time to peak (11.9 ± 1.7 ms) than the VA6 to local5 uEPSP (7.1 ± 0.2 ms) and than VL2a onto a different LHN, V2 (7.9 ± 0.3 ms).

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c25|c25]] *measurement*. In 10 housefly LMCs the response peaked 6.5 to 9 ms after light onset (mean 7.6 ± 0.8 ms), and in 20 photoreceptors the voltage peaked 9 to 16 ms after light onset (mean 11.6 ± 1.9 ms), 5 to 9.5 ms later than the LMC.
- [[Mansour 2026#^c26|c26]] *observation*. In both species the photoreceptor and the LMC begin to change at the same time after the stimulus, about 3.5 ms in Musca and about 6.5 ms in Drosophila, so no synaptic delay is seen.
- [[Mansour 2026#^c27|c27]] *measurement*. The LMC response peaks earlier than the photoreceptor's, by about 4 ms in Musca and about 13 ms in Drosophila.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c07|c07]] *model*. A presynaptic spike reaches the postsynaptic neuron 1.8 ms later, for every connection.
- [[Minnick 2026#^c45|c45]] *model*. Spikes cross the silent network from the receptor neurons to the leg motor pools within 24 ms of a 60 ms odour pulse (lateral horn and descending neurons within 12 ms, mushroom body within 18 ms).

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c20|c20]] *model*. The fictive sensory feedback to JO-C and JO-E is the antennal movement delayed by 40 ms, to stand for the sensorimotor delay.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c14|c14]] *model*. In the linear estimator tests the interaction between neurons is taken to take a fixed 1 ms.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c12|c12]] *model*. Local excitatory transmission delay is 1.5 ms with a spread of 0.75 ms; local inhibitory delay is 0.75 ms with a spread of 0.375 ms.
- [[Schuecker 2017#^c13|c13]] *model*. Delays between areas are the distance divided by a transmission speed of 3.5 m/s.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c14|c14]] *model*. The delay from a spike to the change in the receiving neuron's potential is set to 1.8 ms.
- [[Shiu 2024#^c53|c53]] *interpretation*. Robustness to the membrane time constant, the delay and the refractory period was not tested, on the argument that they only change overall firing rates.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c26|c26]] *model*. A delay of 200 ms is added to the first and third input arms to make the three-arm detector.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c69|c69]] *observation*. Differences between control and shakB2 PNs were often seen in the earliest epoch of the PN response.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c25|c25]] *interpretation*. Across four synapses (L2 to Tm1 and Tm2, L1 to Mi1 and Tm3), the postsynaptic voltage begins a short time after the presynaptic signal but develops more slowly, as if integrating it.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c47|c47]] *observation*. The delay at the photoreceptor-to-LMC synapse is under 1 ms, and has no effect on the joint voltage maps.
