---
kind: subject
type: model
---
A published model of the fly's eye or early visual system: what it assumes, its parameters, what it was built on and checked against.

## What the sources say

*2026-11-24, from 19 sources.*

- **Almost everything here is a model, not a measurement.** Of the 19 sources, [[Borst 2025]], [[Lappalainen 2024]], [[Correig 2026]], [[Hoeller 2026]], [[Vieira 2026]], [[Clark 2011]], [[Song 2012]], [[Song 2017]] and the model parts of [[Pang 2024]], [[Gruntman 2018]], [[Yang 2016]], [[Matulis 2020]], [[Behnia 2014]], [[Zheng 2006]] and [[Juusola 2017]] give numbers that a model chose or fitted. Fitted values below say to what they were fitted.
- **They agree that the unit is a graded one, with a threshold and a sign from the transmitter.** The two whole-circuit models use cells with no spikes ([[Borst 2025#^c01]], [[Lappalainen 2024]] in its header). Connection strength is the synapse count and the sign is the sending cell's transmitter ([[Borst 2025#^c05]]). A cell's output is rectified about a fixed voltage ([[Borst 2025#^c09]]); the circuit model of T5 puts a sigmoid of membrane voltage on each synapse ([[Vieira 2026#^c22]]). [[Zheng 2006#^c24]] assumes, for the fly's first synapse, that more depolarised cells release more.
- **They differ in how far down the circuit they go.** [[Correig 2026#^c20]] has no cell-type dynamics at all: one tanh unit, no memory between steps ([[Correig 2026#^c14]]). [[Hoeller 2026#^c12]] passes activation along a connection with a probability, and takes no time. [[Borst 2025]] and [[Lappalainen 2024]] have time constants and resting levels per cell.

| Quantity | Value | Cell | Source and what the value is |
|---|---|---|---|
| Leak reversal (rest with no input) | -50 mV; -20 mV for L1 to L3 | all cells; L1 to L3 | model's choice, [[Borst 2025#^c10]] |
| Output threshold | -50 mV, only voltage above it drives synapses | all cells | model's choice, [[Borst 2025#^c09]] |
| Membrane time constant | 40 ms, cut off from input | all cells | model's choice, [[Borst 2025#^c11]] |
| Synaptic gate | threshold -55 mV, slope 2 mV, sigmoid | T5's three input cells | model's choice, no evidence given, [[Vieira 2026#^c23]] |
| Reversal potentials | 0 mV excitatory, -60 mV inhibitory | T5 inputs | model's choice, [[Vieira 2026#^c24]] |
| Rest, reversals | -65 mV; 0 and -70 mV | T4 | model's choice, [[Gruntman 2018#^c26]] |
| Excitatory conductance rise/decay | 1.3 / 6.2 ms, or 1 / 87 ms | T4 | fitted to 17 T4 whole-cell recordings, two solutions, [[Gruntman 2018#^c29]], [[Gruntman 2018#^c30]] |
| Inhibitory conductance rise/decay | 1 / 307 ms, or 152 / 154 ms | T4 | same fits, [[Gruntman 2018#^c29]], [[Gruntman 2018#^c30]] |
| Membrane resistivity | printed 10e4 or 10e3 Ω cm² | T4 | fitted, notation ambiguous, [[Gruntman 2018#^c32]] |
| Passive membrane | 20 kΩ·cm², 250 Ω·cm, 1 µF/cm² | T4, T5 | model's choice, "standard", [[Vieira 2026#^c37]] |
| Fast time constant tau_v | 12.7 ms (L1), 13.1 ms (L2) | L1, L2 terminals | fitted to ASAP2f voltage-indicator flash responses, [[Pang 2024#^c32]], [[Pang 2024#^c33]] |
| Feedback time constant tau_y | 165 ms (L1), 561 ms (L2) | L1, L2 terminals | same fit, [[Pang 2024#^c32]], [[Pang 2024#^c33]] |
| Input delay | 16.7 ms | L1, L2 | chosen from a sweep, [[Pang 2024#^c34]] |
| Mi1 filter | high-pass 30 ms, tanh, low-pass 50 ms | Mi1 | chosen by eye, not fitted, [[Matulis 2020#^c38]], [[Matulis 2020#^c39]] |
| Time constants | 40 and 55 ms, low-pass | Tm2, Tm1 | roughly match the peak times of measured filters, [[Behnia 2014#^c45]] |
| Photoreceptor, no feedback | rest -85 mV, response 45 mV, peak near -40 mV | R1-R6 | a schematic, [[Zheng 2006#^c33]] |
| Photoreceptor, with feedback | rest -75 mV, peak -25 mV | R1-R6 | same schematic, [[Zheng 2006#^c33]] |

- **Photoreceptor and lamina.** The one measured account is [[Zheng 2006]]'s feedback model: the lamina cells hyperpolarise to light because the first synapse inverts the sign ([[Zheng 2006#^c24]]), and their release then falls, so a tonic excitatory feedback to the photoreceptor terminal falls ([[Zheng 2006#^c22]], [[Zheng 2006#^c23]]). Its voltages are a schematic ([[Zheng 2006#^c33]]). [[Song 2012]] and [[Song 2017]] model one R1 to R6 photoreceptor (30,000 microvilli, bumps, Hodgkin-Huxley membrane) and match intracellular recordings in waveform, signal-to-noise ratio and information rate ([[Song 2017#^c19]], [[Song 2012#^c38]]). [[Juusola 2017#^c17]] reports 633 bits/s for the model against up to 850 in recordings. It leaves out the pupil, structural adaptation and the network ([[Juusola 2017#^c19]]).
- **L1 and L2.** [[Pang 2024]] fits a feedback loop to voltage-indicator fluorescence (not millivolts) in the terminals, r² 0.92 to 0.95 on flashes ([[Pang 2024#^c36]]). Feedback is driven mostly by dark for L1 (g = 0.0277) and less so for L2 (g = 0.169) ([[Pang 2024#^c30]], [[Pang 2024#^c32]], [[Pang 2024#^c33]]). With feedback removed the naturalistic fit drops from 0.90 to 0.56 ([[Pang 2024#^c38]]). [[Borst 2025#^c19]] adds a constant 40% of peak to L1 and L2 step responses because recordings show a sustained part. [[Clark 2011#^c44]] has no measured L1 or L2 filter and puts in a high-pass one from blowfly reports.
- **Mi1.** [[Yang 2016#^c11]] to [[Yang 2016#^c13]]: a passive NEURON model with swept resistances predicts the measured decay of ASAP2f signal from layer M1 to M5 and M10. The values are in a figure only. [[Matulis 2020#^c38]] is the only Mi1 temporal model; it was not fitted ([[Matulis 2020#^c39]]).
- **T4 and T5.** In [[Gruntman 2018]] a passive conductance model fitted to flashes predicts moving-bar responses it was not fitted to ([[Gruntman 2018#^c34]], [[Gruntman 2018#^c35]]). Setting the inhibitory conductance to zero abolishes directional selectivity ([[Gruntman 2018#^c36]]). A single compartment does almost as well ([[Gruntman 2018#^c38]]), with the form in [[Gruntman 2018#^c39]]. [[Vieira 2026#^c30]] gets direction selectivity in T5 with no multiplicative stage. The fits fell in two clusters, fast excitation with a slow membrane or slower excitation with a negligible one ([[Gruntman 2018#^c33]]). [[Fendl 2020#^c30]] (the authors' interpretation, no recording behind it on this page) says that closing chloride channels raises T4's input resistance and amplifies later excitation.
- **Optics and sampling.** Models blur with a Gaussian of 5.7 degrees full width at half maximum ([[Behnia 2014#^c50]], [[Matulis 2020#^c53]]); the Behnia note says the value is from earlier work, not measured there. [[Pang 2024#^c41]] blurs and adds a 10 ms integration. Models differ in sampling. [[Lappalainen 2024#^c43]] takes the mean of a 13 by 13 pixel square; [[Correig 2026#^c05]] averages pixels in a Voronoi cell about each R7; both give all of a column's photoreceptors the same input ([[Lappalainen 2024#^c45]], [[Correig 2026#^c06]]). [[Juusola 2017#^c36]] measured in R1-R6 that two dots 6.8 degrees apart were resolved, which a model that convolves the receptive field with the impulse response did not do at 409 degrees a second; [[Juusola 2017#^c25]] gives a narrowing acceptance angle (8.1 to 4.0 degrees) as the model's account.
- **How the whole-circuit fits were done.** [[Borst 2025]] fits input and output gains for 65 types (130 free parameters, [[Borst 2025#^c13]]) to calcium step responses of 13 types. The data hold no information about voltage and their maximum was set to 20 mV ([[Borst 2025#^c18]]); model voltages were low-pass filtered at 50 ms before comparison ([[Borst 2025#^c17]]). With one leak and capacitance everywhere the cost was about 7% ([[Borst 2025#^c22]]); with an H-current in lamina cells about 3% ([[Borst 2025#^c28]]). Without it L5 stayed sustained though it is transient ([[Borst 2025#^c25]]) and many responses rang ([[Borst 2025#^c27]]). No fly HCN isoform has been characterised ([[Borst 2025#^c37]]). [[Lappalainen 2024]] trained time constants, resting potentials and one scale per connection on optic flow, not on recordings of these cells.
- **What the models share by omission.** Neither [[Lappalainen 2024#^c60]] (Dm and Pm cells left out) nor [[Borst 2025#^c07]] (L4 branches isolated) models every cell. [[Lappalainen 2024#^c57]] takes the lamina and ommatidia from a hand-made model, not a connectome. Only 13 of 65 types have data ([[Borst 2025#^c46]]); a review reports detailed physiology for only a fraction of the over 100 types ([[Currier 2023#^c98]]).
- **Contrast preference from the wiring alone.** [[Hoeller 2026#^c23]]: weights from L1 (ON) and L2 (OFF) give the right preference for 45 of 54 cell types; adding a negative sign for inhibitory neurons did not improve it ([[Hoeller 2026#^c25]]). That is a graph propagation, not a voltage.
- **Where the photoreceptors look.** The models take it from the lattice, not from measurement: the hexagonal columns ([[Matsliah 2024#^c34]]) or the 3D positions of the R1 to R8 terminals projected to a plane ([[Correig 2026#^c02]]). [[Wernet 2011#^c19]]: the connections of R7p and R8p to the cells after them are not known by subtype.
- **Not settled by these.** The resting voltage of any lamina or medulla cell in millivolts, other than [[Zheng 2006#^c33]]'s schematic and the model's choices above. How much a cell releases at rest. Which time constant a graded unit should have (Gruntman's fits give both a slow and a negligible membrane). Whether the model's 40 ms is near any measured cell.

**Against the model's assumption**

- That light reaches nothing after the photoreceptor because the cells are silent: every circuit model here uses cells with no spikes and gets responses downstream ([[Borst 2025#^c01]], [[Borst 2025#^c23]], [[Lappalainen 2024#^c79]]).
- That one resting level and one time constant fit all: [[Borst 2025#^c45]] finds identical membrane time constants never fit as well as an H-current in the lamina; L1 to L3 have a different leak reversal ([[Borst 2025#^c10]]); [[Pang 2024]] finds different L1 and L2 time constants.
- That the sign is the transmitter's alone: [[Zheng 2006#^c24]] has the sign flip at the first synapse; [[Hoeller 2026#^c25]] found signing did not help its contrast predictions.
- That each column's photoreceptors look at their column's point: both [[Lappalainen 2024#^c45]] and [[Correig 2026#^c06]] do this by assumption, and [[Juusola 2017#^c37]] says a photoreceptor's acceptance angle would have to be 3.70 degrees or less to match one measurement. The question of where each looks is not answered by a measurement here.

**For it**

- A threshold-linear or rectified graded unit with connection strength from synapse counts and sign from transmitter reproduces many responses: [[Borst 2025#^c23]], [[Hoeller 2026#^c23]]. Weights from measured synapse counts alone, with no training, classify a coloured circle at 92% ([[Correig 2026#^c21]], a tanh model).

## In the project

- The project has no model of the visual system apart from the whole network. Its graded neuron ([[graded neurons]]) is nearest to the models here that use cells without spikes, and differs from each in having one rule of release for every cell where they fit a gain, a threshold or a resting level for each cell type.
- What that costs is the first run's result: the cells are out of their working range in the dark ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]; [[Q032 where a graded cell rests|Q032]]).

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c40|c40]] *model*. A correlator model whose two inputs are the measured Mi1 and Tm3 filters and nonlinearities has its peak response at about 1 Hz when driven by moving sine waves of 20% contrast; so does one built from Tm1 and Tm2.
- [[Behnia 2014#^c41|c41]] *interpretation*. The authors say this temporal-frequency optimum compares favourably with those measured in blowflies and Drosophila.
- [[Behnia 2014#^c42|c42]] *model*. In the model, the Tm1/Tm2 correlator is highly selective for dark edges over a range of speeds, and the Mi1/Tm3 correlator is only mildly selective for light edges.
- [[Behnia 2014#^c43|c43]] *model*. In the classical correlator one input is unfiltered and the other is low-pass filtered with time constant tau, and the maximum response is at a frequency of 1/(2 pi tau), 1 Hz when tau is about 150 ms.
- [[Behnia 2014#^c44|c44]] *model*. In the model, a timing difference of about 15 ms between two band-pass input channels can give a temporal-frequency optimum of 1 Hz.
- [[Behnia 2014#^c45|c45]] *model*. In the toy model with two first-order low-pass filters, time constants 40 and 55 ms, which roughly match the peak times found in Tm2 and Tm1, the optimum is about 2 Hz.
- [[Behnia 2014#^c46|c46]] *model*. Many pairs of low-pass time constants give an optimum in the range 1 to 3 Hz.
- [[Behnia 2014#^c47|c47]] *model*. Much of the fall of the model response at high frequencies comes from the low-pass character of the filters rather than from the phase term.
- [[Behnia 2014#^c48|c48]] *model*. The phase term of the model is 0.1 to 0.4 for the two measured filter pairs around 1 Hz.
- [[Behnia 2014#^c49|c49]] *model*. The detailed model takes two inputs, called photoreceptors, with Gaussian angular acceptance functions 5.1 degrees apart.
- [[Behnia 2014#^c50|c50]] *model*. The width of the Gaussian acceptance function of each model input was chosen to match a full width at half maximum of 5.7 degrees.
- [[Behnia 2014#^c51|c51]] *model*. Each model input signal is passed through the measured temporal filter of the cell and then through its measured static nonlinearity; the pair is Tm2 with Tm1, or Tm3 with Mi1.
- [[Behnia 2014#^c52|c52]] *model*. The model output combines the four filtered signals in the antisymmetric way of the correlator: the product of the second filter at one input and the first at the other, less the mirror product.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c01|c01]] *model*. Each model neuron is an electrically compact, single-compartment, conductance-based graded element, with no spikes.
- [[Borst 2025#^c02|c02]] *model*. The network is five adjacent columns in a line, each with 65 cell types, 325 neurons in all; every column has the same properties.
- [[Borst 2025#^c04|c04]] *model*. Five columns were enough because no columnar neuron's receptive field is taken to exceed 30 degrees, which is five times the receptive field of the photoreceptors feeding one column.
- [[Borst 2025#^c05|c05]] *model*. Connection strength is the number of synapses and its sign is that of the presynaptic cell's transmitter and the postsynaptic receptor; the same rule gives the connections between neighbouring columns.
- [[Borst 2025#^c06|c06]] *model*. The connectivity matrix was split into an excitatory and an inhibitory matrix with non-negative entries, and a neuron's total excitatory and inhibitory conductance is the sum over its inputs weighted by synaptic strength.
- [[Borst 2025#^c07|c07]] *model*. The branches of L4 cells in neighbouring columns were assumed to be electrically isolated from one another.
- [[Borst 2025#^c08|c08]] *model*. Each cell type has an input gain, applied to all its input synapses, and an output gain, applied to all its output synapses, so the relative strengths set by synapse counts are kept.
- [[Borst 2025#^c09|c09]] *model*. A neuron's output is rectified with respect to a constant threshold of -50 mV: the voltage above it, and nothing below it, drives its synapses.
- [[Borst 2025#^c10|c10]] *model*. The leak reversal potential is -50 mV for every neuron, except L1 to L3, where it is -20 mV.
- [[Borst 2025#^c11|c11]] *model*. All neurons have the same membrane capacitance and leak conductance, giving a membrane time constant of 40 ms for a cell cut off from all synaptic input.
- [[Borst 2025#^c12|c12]] *model*. In some runs an H-current was put into all five lamina cells, in others not. It is described by a logistic steady-state activation and a voltage-dependent time constant, and integrated at 10 ms steps.
- [[Borst 2025#^c13|c13]] *model*. There are 130 free parameters (an input and an output gain for each of 65 cell types); the H-current adds 8 (5 maximum conductances and 3 shape parameters shared by the lamina cells), making 138.
- [[Borst 2025#^c14|c14]] *model*. The stimulus is a depolarizing current step injected into photoreceptors R1 to R8 of the central column, taken as a local light pulse.
- [[Borst 2025#^c15|c15]] *model*. The spatial receptive field of each cell is read from how a step in one column spreads into the neighbouring columns, at five positions.
- [[Borst 2025#^c16|c16]] *model*. Each response is followed for 2 s at 10 ms steps (200 steps), measured against the membrane potential at stimulus onset at 0.5 s.
- [[Borst 2025#^c17|c17]] *model*. Because the data are calcium signals, model voltages were passed through a first-order low-pass filter with a 50 ms time constant before comparison.
- [[Borst 2025#^c18|c18]] *model*. The data are normalized impulse responses from calcium imaging, integrated to step responses; they hold no information about membrane voltage, and their maximum was set to 20 mV arbitrarily.
- [[Borst 2025#^c19|c19]] *model*. A constant level of 40% of the peak was added to the step responses of L1 and L2, so that they have a sustained part as electrophysiological recordings show.
- [[Borst 2025#^c20|c20]] *definition*. The cost is the deviation of the model from the data as a fraction of the data power, over 13 cell types, 5 positions and 200 time points.
- [[Borst 2025#^c21|c21]] *model*. The parameters were fitted by the Adam optimiser in three rounds of 10,000 steps with learning rate 0.1, 0.01 and 0.001, from a random start, 20 times with and 20 times without an H-current.
- [[Borst 2025#^c22|c22]] *model*. With the same leak and capacitance in every cell and no H-current, the model matched the data with a final cost of about 7%.
- [[Borst 2025#^c23|c23]] *model*. Without an H-current the model reproduced the transient responses of L1, L2, L4, Mi1, Tm3, Tm1, Tm2 and Tm4 and the sustained responses of L3, Mi4, Mi9 and Tm9.
- [[Borst 2025#^c25|c25]] *model*. Without an H-current, L5 responded in a sustained way in the model although the real cell is transient.
- [[Borst 2025#^c26|c26]] *model*. Without an H-current, the response amplitudes of L5 and Tm4 fell short of the measured ones.
- [[Borst 2025#^c27|c27]] *model*. Without an H-current, many model responses rang, which the author takes to be instability in feedback loops.
- [[Borst 2025#^c28|c28]] *model*. With an H-current in the lamina cells the final cost fell to about 3%, and the fits were in most cases almost indistinguishable from the data.
- [[Borst 2025#^c29|c29]] *model*. With the H-current, Tm3 and Tm4 were the only cells whose model response was clearly smaller than the real one.
- [[Borst 2025#^c30|c30]] *model*. With the H-current, ringing was almost absent and the division into transient and sustained cells was as clear as in the data.
- [[Borst 2025#^c32|c32]] *model*. Switching the H-current off after fitting with it raised the cost to more than 100%, and every model neuron then responded in a sustained way.
- [[Borst 2025#^c33|c33]] *model*. Across 20 runs, the 10 best models without an H-current had costs of 7% to about 11%, and the 10 best with it all below 4%, a cost reduction of about 50%.
- [[Borst 2025#^c34|c34]] *model*. Parameters of different runs were highly correlated within each condition, but differed between models with and without an H-current: input and output gains were in general smaller without it.
- [[Borst 2025#^c35|c35]] *model*. When every lamina cell was given an H-current, fitting consistently gave a large maximum conductance in L1 and L2, a small one in L4 and L5 and zero in L3.
- [[Borst 2025#^c37|c37]] *interpretation*. None of the HCN channel isoforms has been characterised electrophysiologically, so the H-current's properties in the fly are open to adjustment in the model.
- [[Borst 2025#^c45|c45]] *interpretation*. With identical membrane time constants in all neurons, the sustained and transient response dynamics can in principle be reproduced, all differences being due to connectivity; yet the fit never reaches the quality of a model with an H-current in the lamina cells, which the author takes to point to a principal limit of such a model.
- [[Borst 2025#^c46|c46]] *interpretation*. Data exist for only 13 of the 65 simulated cell types, and the vast majority have unknown response properties, so the model is highly under-constrained.
- [[Borst 2025#^c47|c47]] *anatomy*. On average the 13 fitted cell types receive 67% of their synaptic input from cells within the group, photoreceptors included, and 33% from other optic-lobe neurons.

### [[Clark 2011]]

Drosophila melanogaster, sex and age not stated. Tethered flies walking on an air-suspended ball (turning), at 34 °C; two-photon imaging of the calcium indicator TN-XXL in L1 and L2 axon terminals in the medulla, with stimuli at 575 nm. Genetic silencing of L1 or L2 with shibire-ts. Plus a numerical model of an array of Hassenstein-Reichardt correlators.

- [[Clark 2011#^c41|c41]] *model*. The model is an array of correlators whose four multiplications of filtered input are weighted differently in the L1 and L2 pathways, using the measured weights of the unit computations; the two pathways differ in nothing else.
- [[Clark 2011#^c42|c42]] *model*. The model includes only L1 and L2 as inputs, on the ground that they are thought sufficient for motion detection.
- [[Clark 2011#^c43|c43]] *model*. The model uses the delay filter and the behavioural response filter measured in wild-type flies.
- [[Clark 2011#^c44|c44]] *model*. The model has no measured physiological filter for L1 or L2; a high-pass filter is put in because blowfly lamina cells are reported to be high-pass or band-pass, suppressing absolute contrast over times longer than about 50 to 100 ms.
- [[Clark 2011#^c45|c45]] *model*. The high-pass filter is placed on the undelayed arm of the correlator so that the signal there falls to zero over a short time; without it, the two pathways would be expected to turn the fly toward static spatial gradients.
- [[Clark 2011#^c46|c46]] *definition*. Edge selectivity is defined as the integrated light-edge response minus the integrated dark-edge response, divided by their sum.
- [[Clark 2011#^c47|c47]] *model*. The model was checked against the sequential-bar responses of the silenced flies by construction, and a version with both pathways, given random contrast bar pairs, gave filters resembling the measured ones.
- [[Clark 2011#^c48|c48]] *model*. The modelled edge selectivity of the L1 and L2 pathways is close to the measured, with L1 slightly more selective than observed and L2 slightly less.
- [[Clark 2011#^c49|c49]] *model*. The model's edge selectivity is relatively insensitive to its other parameters as long as the high-pass filters act over short times (under 100 ms), and weighting the phi stimuli equally while weighting the reverse phi differently is enough to produce it.
- [[Clark 2011#^c50|c50]] *interpretation*. The authors conclude that an array of correlators weighted asymmetrically between the two pathways is sufficient to produce the edge-selective responses of the L1 and L2 pathways.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c01|c01]] *model*. The eye model supplies input to about 8,000 retinal photoreceptors, the number present in the connectome (FlyWire v783).
- [[Correig 2026#^c02|c02]] *model*. The layout of ommatidia is inferred from the connectome: the 3D coordinates of the photoreceptor terminals (R1 to R8) are projected onto a plane by principal component analysis.
- [[Correig 2026#^c03|c03]] *model*. The positions of the R7 photoreceptors are taken as the seeds of a Voronoi tessellation that defines the ommatidial catchment regions across the visual field.
- [[Correig 2026#^c05|c05]] *model*. A single visual signal per ommatidium is made by averaging the pixel intensities within its Voronoi cell.
- [[Correig 2026#^c06|c06]] *model*. The one signal of an ommatidium is delivered to all of its photoreceptors, which receive the same spatial input and differ only in spectral weighting.
- [[Correig 2026#^c07|c07]] *model*. Photoreceptor spectral sensitivities were assigned from experimental measurements, with the response of every receptor shifted by 200 nm so that the UV-to-visible range falls on the RGB channels of the input images.
- [[Correig 2026#^c10|c10]] *model*. Each ommatidium is represented by eight photoreceptors, R1 to R8, each a separate node of the connectome graph.
- [[Correig 2026#^c11|c11]] *model*. A yellow stimulus activates the green and red receptors (R8p and R8y) of the Voronoi cells it covers, and a blue stimulus activates only the blue receptors (R7).
- [[Correig 2026#^c12|c12]] *model*. At the start of a run the retinal neurons are set to the photoreceptor activations the eye model produces, and every other neuron starts at zero activity.
- [[Correig 2026#^c13|c13]] *model*. The connectome is run as a message-passing network for a fixed number of discrete steps, three by default and two to six in robustness checks, each step standing for one round of synaptic transmission.
- [[Correig 2026#^c14|c14]] *model*. Neurons keep no state between steps: each step computes a new activation only from the incoming synaptic input, as if the neuron fired and reset before the next step.
- [[Correig 2026#^c16|c16]] *model*. The activation function of every neuron in the main experiments is tanh, applied to the weighted sum of inputs less a threshold.
- [[Correig 2026#^c19|c19]] *model*. The experiments of the main text train only one gain for each connection (edges-only), with neuronal thresholds fixed and a linear decision layer trained as well.
- [[Correig 2026#^c20|c20]] *interpretation*. The model has no cell-type-specific dynamics: the same unit and the same rule are used for photoreceptors, lamina, medulla and every other neuron, and a decision is read from the Kenyon cells.
- [[Correig 2026#^c21|c21]] *model*. With the weights set from measured synapse counts alone and no training, the biological connectome classified a blue or a yellow circle with 92% accuracy.
- [[Correig 2026#^c22|c22]] *model*. After training, all five connectome models reach 100% accuracy on colour discrimination.
- [[Correig 2026#^c23|c23]] *model*. Shape classification (circle against star) is substantially harder: the biological connectome reaches 64% accuracy, and 70% in the unconstrained random ensemble.
- [[Correig 2026#^c24|c24]] *model*. Accuracy at choosing the colour with more dots rises with the ratio of the two numbers, for the biological connectome from 64% at a ratio of 1.5 to 85% at a ratio of 5.0.
- [[Correig 2026#^c25|c25]] *model*. In the biological connectome, activity spreads from the eye to the rest of the brain gradually over the propagation steps, though a large share of neurons (about 80%) is reached in very few steps.
- [[Correig 2026#^c26|c26]] *model*. The input images for the tasks are 512 by 512 pixels, rendered according to the eye's retinotopic sampling.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c98|c98]] *observation*. In the optic lobe, detailed physiological characterisation exists for only a fraction of the more than 100 anatomically identifiable cell types.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c30|c30]] *interpretation*. Closing the chloride channels when Mi9's inhibition is released raises T4's input resistance and so is said to amplify a following excitatory input from Mi1 and Tm3, a mechanism a modelling study (Borst 2018) found able to account for preferred direction enhancement in T4.

### [[Freifeld 2013]]

Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.

- [[Freifeld 2013#^c15|c15]] *interpretation*. L2's decay rate rises with surround stimulation, so its spatial and temporal response cannot be written as a spatial filter times a temporal filter.
- [[Freifeld 2013#^c16|c16]] *model*. The authors' model of L2 sums two inputs of opposite sign: a primary input with a fast rising exponential and an antagonistic input with a slowly decaying exponential.
- [[Freifeld 2013#^c17|c17]] *model*. In the model each input has a circularly symmetric Gaussian profile over space, so responses to circles and annuli follow from a difference of Gaussians.
- [[Freifeld 2013#^c18|c18]] *model*. The model, fitted to six circle and four annulus responses, explained 98% of the variance.
- [[Freifeld 2013#^c19|c19]] *model*. In the fitted model the primary input behind responses to annuli was stronger and had a shorter time constant than the antagonistic input that suppressed responses to centre stimulation.

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c25|c25]] *model*. The model T4 is a passive, conductance-based cell on an EM reconstruction, with 99 excitatory and 55 inhibitory graded synapses (154 in all) spread along the dendrite in 11 intervals, 9 excitatory and 5 inhibitory per interval.
- [[Gruntman 2018#^c26|c26]] *model*. In the model the excitatory reversal potential is 0 mV, the inhibitory −70 mV and the resting potential −65 mV.
- [[Gruntman 2018#^c27|c27]] *model*. The model's membrane capacitance is fixed at 1 μF/cm².
- [[Gruntman 2018#^c28|c28]] *model*. Each synapse's conductance is a pulse of the stimulus passed through a rise stage and then a decay stage, each a first-order low-pass filter, times a Gaussian weight along the dendrite's preferred-null axis.
- [[Gruntman 2018#^c29|c29]] *model*. In the first fitted solution the excitatory conductance has a rise time of 1.3 ms and a decay time of 6.2 ms, and the inhibitory one a rise of 1 ms and a decay of 307 ms.
- [[Gruntman 2018#^c30|c30]] *model*. In the second fitted solution the excitatory conductance has a rise time of 1 ms and a decay time of 87 ms, and the inhibitory one a rise of 152 ms and a decay of 154 ms.
- [[Gruntman 2018#^c31|c31]] *model*. In both fitted solutions the excitatory conductance's spatial profile is broader (width 0.156 and 0.153 of the dendritic axis) and centred nearer the leading end (0.589 and 0.595) than the inhibitory one (width 0.103 and 0.1, centre 0.779 and 0.77).
- [[Gruntman 2018#^c32|c32]] *model*. The fitted membrane resistivity is printed as 10e4 Ω cm² in the first solution and 10e3 Ω cm² in the second; the axial resistivity is 100 Ω cm in both.
- [[Gruntman 2018#^c33|c33]] *model*. The fits fell into clusters: either fast (under 10 ms) excitatory time constants with a slow membrane time constant, or slower excitatory time constants with a negligible membrane time constant.
- [[Gruntman 2018#^c34|c34]] *model*. The model was fitted to responses to flashes at single positions and then, with no change of parameters, predicted the moving bar responses, which were not used in the fit.
- [[Gruntman 2018#^c35|c35]] *model*. The model reproduces the dynamics of the T4 moving bar responses qualitatively and the size of the directionally selective responses quantitatively at all tested speeds, and does so better than the sum of single position responses.
- [[Gruntman 2018#^c36|c36]] *model*. With all inhibitory conductance changes set to zero, the model's directional selectivity index is abolished at all speeds.
- [[Gruntman 2018#^c37|c37]] *model*. The model does not represent the optics or the cells upstream of T4; they are taken to be implicit in the fitted conductance time courses.
- [[Gruntman 2018#^c38|c38]] *model*. Putting all 154 synapses at the base of the dendrite, or using a single-compartment cell, gives results almost indistinguishable from the full model; the authors conclude the dendrite's role is to collect inputs over a small region of the eye.
- [[Gruntman 2018#^c39|c39]] *model*. The single-compartment model is C dV/dt = −g_L (V − V_L) − g_E (V − V_E) − g_I (V − V_I), with the time constant C/g_L.
- [[Gruntman 2018#^c46|c46]] *interpretation*. The T4 nonlinearity is a suppressing one, approximated by a passive biophysical model, where the Adelson-Bergen model has a static amplifying one.
- [[Gruntman 2018#^c47|c47]] *model*. With negligible membrane time constant, the relative membrane potential change is (E − αI)/(1 + E + I), with α = (V_L − V_I)/(V_E − V_L), E = g_E/g_L, I = g_I/g_L; this is the expression used in the summary schematic.
- [[Gruntman 2018#^c48|c48]] *model*. A response to two sets of conductances can be larger than the sum of the responses to each, when one is hyperpolarising and the other depolarising, under a condition on the conductances.

### [[Henning 2022]]

Female Drosophila, genotype w+; R59E08-LexA, lexAop-GCaMP6f, 3 to 5 days after eclosion, at room temperature (20 °C). In vivo two-photon calcium imaging (GCaMP6f) of T4/T5 axon terminals in the lobula plate, 14 flies, 3537 units; edges of full contrast at 20°/s through a 482/18 nm band-pass and ND1.0 filter. Tuning is of calcium signal, not membrane voltage.

- [[Henning 2022#^c24|c24]] *model*. Each T4/T5 tuning pattern was fitted by an optic flow model of translation and rotation about three axes each at a fixed distance; the model with both outperformed a null model of one uniform vector field, with larger gain in layers A.I, B.II, C and D (10-fold cross-validation, Wilcoxon signed-rank, Bonferroni correction P < 0.05/3).
- [[Henning 2022#^c25|c25]] *model*. The translational parts of the fitted flow fields show points of convergence or expansion that generally lie off the horizon and off the vertical axis straight ahead, in keeping with the diagonal tuning.

### [[Hoeller 2026]]

Connectome analysis, no recording. Male CNS connectome (male-cns:v1.0), right optic lobe, with the FlyWire female brain (v783b, left optic lobe) for one repeat. Eight visual-input cell types seeded a network model of information flow; its predictions were compared with published recordings (Table S2, not opened).

- [[Hoeller 2026#^c11|c11]] *model*. Each connection's weight is its synapse count divided by the total postsynapses of the target cell.
- [[Hoeller 2026#^c12|c12]] *model*. Activation passes along a connection with a probability that rises linearly with its weight and saturates at a weight of 0.1, chosen by testing on T4 neurons.
- [[Hoeller 2026#^c13|c13]] *model*. Across a broad range of thresholds the model puts T4 neurons in layer 2, that is two synaptic steps from the visual inputs.
- [[Hoeller 2026#^c21|c21]] *model*. T4a neurons feed mainly the two pathway classes oc8 and oc9, which are the classes dominated by L1 and L2 input.
- [[Hoeller 2026#^c23|c23]] *model*. Taking the weights from L1 (ON) and L2 (OFF) alone, the model gives the right contrast preference for 45 of 54 cell types.
- [[Hoeller 2026#^c25|c25]] *model*. Adding a negative sign for inhibitory neurons did not make the ON/OFF predictions more accurate than the unsigned ones.
- [[Hoeller 2026#^c28|c28]] *model*. Propagation is equivalent to the steady state of a linear model, but on a trimmed graph that keeps only edges from earlier to later layers, so it is not a linear model of the whole network.
- [[Hoeller 2026#^c29|c29]] *model*. Of all synaptic connections starting from optic lobe neurons, 45% are feedforward, 43% lateral and 12% feedback; visual inputs make 97% feedforward connections.
- [[Hoeller 2026#^c30|c30]] *model*. An anatomical receptive field is the column-by-column summed effective weight from the columnar visual inputs, fitted by a 2D Gaussian; its size is the area of the one-standard-deviation ellipse in units of hexagonal column areas.
- [[Hoeller 2026#^c37|c37]] *model*. Layer assignments hold when the threshold is changed or weak connections are dropped.
- [[Hoeller 2026#^c38|c38]] *model*. On the FlyWire female brain the ON/OFF prediction was right for 45 of 53 cell types, where the male gave 45 of 54.
- [[Hoeller 2026#^c39|c39]] *observation*. The optic lobe dataset has about 53% average connection completion, with about 97% of presynaptic outputs and about 55% of postsynaptic inputs assigned to named neurons.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c65|c65]] *model*. In a descriptive model for the blowfly synapse, the kinetics of the tonic release of histamine from the photoreceptor axon terminals change with the mean photoreceptor depolarisation.
- [[Juusola 1995a#^c66|c66]] *model*. In the same model, presynaptic amplification is the sum of the enhanced contrast response (a fast depolarising transient superimposed on the photoreceptor response) and the tonic rate of transmitter release.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c15|c15]] *model*. In the model the mean light level was set between 8 x 10^4 photons/s on the brightest background and 8 x 10^5 photons/s on the darkest, as the level that gave the most information.
- [[Juusola 2017#^c16|c16]] *model*. The model of one photoreceptor (30,000 microvilli, bump and Hodgkin-Huxley membrane, "no free parameters") gave responses that closely resembled the recordings in waveform, noise, adaptation and information; a model without refractoriness, or a Volterra black-box model, failed to predict them.
- [[Juusola 2017#^c17|c17]] *model*. The simulated photoreceptor transferred 633 ± 20 bits/s to 100 Hz bursts, about 200 bits/s less than the best recordings (up to 850 bits/s), and the mean of the recordings was 73 bits/s higher than the simulation.
- [[Juusola 2017#^c19|c19]] *interpretation*. The model photoreceptor lacks the pupil, any structural adaptation and the network; the authors attribute the extra information in some real cells to superposition and feedback from neighbours, and the cells that did worse than the model to recording noise and retinal movements.
- [[Juusola 2017#^c25|c25]] *model*. In the model a photoreceptor's acceptance angle narrows from 8.1° to 4.0° as a dot crosses it, and with that and refractory sampling the model's output resembled the response to two moving dots.
- [[Juusola 2017#^c36|c36]] *observation*. Two bright dots 6.8° apart, crossing one photoreceptor's receptive field at 205 or 409 degrees a second, gave two response peaks separated by a trough in the recordings, whereas the model that convolves the receptive field with the cell's impulse response did not resolve them at 409 degrees a second.
- [[Juusola 2017#^c37|c37]] *model*. To resolve the dots as well as the cell does, the classic model's acceptance angle would have to be 3.70° or less, against the measured 5.73° of the narrowest cell.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c42|c42]] *model*. In the model the photoreceptors sit on a hexagonal lattice 31 columns across, 721 columns in all, spaced 13 pixels apart in the image they are shown.
- [[Lappalainen 2024#^c43|c43]] *model*. The light a model photoreceptor receives is the plain mean of the greyscale pixels in the 13 by 13 pixel square around it.
- [[Lappalainen 2024#^c44|c44]] *model*. The 721-column model stands for the central visual field of the right eye only.
- [[Lappalainen 2024#^c45|c45]] *model*. The model ignores neural superposition: the photoreceptors are one hexagonal array, and R1 to R8 of a column all take the same input.
- [[Lappalainen 2024#^c57|c57]] *model*. The lamina, which the electron-microscopy sets do not hold, and the ommatidia were not taken from a connectome but from the authors' earlier hand-made model.
- [[Lappalainen 2024#^c58|c58]] *model*. The lamina wide-field cells Lawf1 and Lawf2 are placed at a stride, 123 cells of each type in the model instead of one per column.
- [[Lappalainen 2024#^c59|c59]] *model*. The Tm9 input to T5 had its asymmetry replaced by a Gaussian at the reported offset column, scaled to the reported number of input synapses, because the reconstruction did not capture it.
- [[Lappalainen 2024#^c60|c60]] *model*. Neurons with large tangential branches, among them the Dm and Pm cells, were not modelled, as they span many columns and are insufficiently segmented in the electron-microscopy sets.
- [[Lappalainen 2024#^c79|c79]] *model*. The decoder of the model attends mainly to the ON-motion-selective T4 cell types.

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c45|c45]] *model*. A model with static (non-moving) photoreceptors still shows the jump to high frequency if the synaptic feedback is kept; in it the LMC transmits on average 3481 bits per second, against 3142 with microsaccadic sampling, for 100 Hz high-contrast bursts.
- [[Mansour 2026#^c46|c46]] *model*. The model is built from the experimental findings, generates the photoreceptor responses from quantal photon absorptions, joins them through feedforward and feedback synapses, and is said to replicate the recordings without adjustable parameters.
- [[Mansour 2026#^c47|c47]] *model*. In the model, the L1 and L2 subtypes of LMC receive the same histaminergic input from R1-R6 and their ON and OFF polarities arise downstream in the medulla.
- [[Mansour 2026#^c48|c48]] *model*. In the model, the photoreceptors' responses are larger and faster, with stronger off-responses, in the anteriofrontal eye region, where the retina is thicker and the microvilli more numerous.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c01|c01]] *anatomy*. The right optic lobe holds about 38,500 intrinsic neurons, which the authors reduce to 227 types.
- [[Matsliah 2024#^c26|c26]] *observation*. The motion-related types do not have high perplexity: the most connected hub is TmY5a, and types in the lamina and distal medulla are the least hub-like.
- [[Matsliah 2024#^c27|c27]] *observation*. Early types (R7, R8, L3, L5, many Dm and Pm types) have output perplexity above input perplexity (divergent connectivity), and many Sm types the reverse.
- [[Matsliah 2024#^c34|c34]] *interpretation*. The columns of the optic lobe form a hexagonal lattice, and the connections of a type are the same at each column, like a feature map of a convolutional net; the FlyWire Codex maps a number of types to locations in the hexagonal lattice of columns and ommatidia.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c38|c38]] *model*. A linear-nonlinear-linear model of Mi1 voltage: the stimulus is filtered by a high-pass filter L1(t) = (1 - t/τ1) exp(-t/τ1) with τ1 = 30 ms, passed through tanh with a scale γ = 0.01, and filtered by a low-pass filter L2(t) = (t/τ2) exp(-t/τ2) with τ2 = 50 ms.
- [[Matulis 2020#^c39|c39]] *model*. The parameters of the LNL model were chosen by eye to give the right phenomenology and not fitted to data.
- [[Matulis 2020#^c40|c40]] *model*. The LNL model with fixed parameters reproduces the fast gain changes in Mi1 voltage and the dependence of the extracted filter on contrast; fitted by LN models its nonlinearity shows no saturation, because the second filter hides it.
- [[Matulis 2020#^c51|c51]] *model*. A Hassenstein-Reichardt correlator with a delay line f and a non-delay line g, where f(t) = t/τ^2 exp(-t/τ) and g is the time derivative of f, with τ = 200 ms, gives the output of two points s1 and s2 as [s1*f][s2*g] - [s2*f][s1*g].
- [[Matulis 2020#^c52|c52]] *model*. Neither the classical HRC nor a more realistic biophysical T4 model (with 3 spatially separated inputs as conductances), neither of which has upstream contrast adaptation, changed its response to a sinusoid when flicker was added.
- [[Matulis 2020#^c53|c53]] *model*. The natural-scene input of the motion detector model was blurred by a Gaussian of 5.7 degrees full width at half maximum, to stand for the blurring of each ommatidium, and local contrast was taken over a Gaussian of 25 degrees.
- [[Matulis 2020#^c54|c54]] *model*. The model's scene velocities were Gaussian with zero mean and a standard deviation of 100 degrees per second, to match the turning of walking flies.
- [[Matulis 2020#^c55|c55]] *model*. Perfect contrast adaptation, modelled by rescaling each scene to unit variance, raised the fraction of response variance explained by the velocity, in an HRC on natural scenes, from about 20% to over 50% (one arm adapted) and to more than 80% (both arms).
- [[Matulis 2020#^c56|c56]] *model*. With inputs rectified to ON only or OFF only, the ON HRC performed poorly against the OFF HRC without adaptation, and adding contrast adaptation helped the ON channel substantially more.

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c25|c25]] *interpretation*. A linear filter with a second phase much larger than the first would be low-pass in the frequency domain and would predict responses to contrast steps inconsistent with physiological measurements.
- [[Pang 2024#^c29|c29]] *model*. The model has an effective voltage variable v for L1 or L2 and a feedback variable y: the time constant tau_v times the rate of change of v equals minus v, minus w times y, plus the input; the feedback is a slower, sign-inverted version of the cell's output.
- [[Pang 2024#^c30|c30]] *model*. In the fitted model the feedback is driven asymmetrically: the drive is (1 − g) times v when v is positive and g times v when v is negative, so that g = 1 means only light drives feedback, g = 0 only dark, and g = 0.5 both equally.
- [[Pang 2024#^c31|c31]] *model*. The model's input is weighted by one constant for light and another for dark (c1 for s > 0, c2 for s < 0), to account for the asymmetry of the first phase; an affine transformation maps the output to ΔF/F.
- [[Pang 2024#^c32|c32]] *model*. The fitted L1 parameters are tau_v = 0.0127 s, tau_y = 0.165 s, w = 8.00 and g = 0.0277.
- [[Pang 2024#^c33|c33]] *model*. The fitted L2 parameters are tau_v = 0.0131 s, tau_y = 0.561 s, w = 12.7 and g = 0.169.
- [[Pang 2024#^c34|c34]] *model*. The model's input is delayed by d = 16.7 ms, chosen from a sweep because it best explained the data; the authors say this approximates phototransduction delays, which the model does not include.
- [[Pang 2024#^c35|c35]] *model*. The model was fitted by gradient descent (Adam) to minimize the mean squared error against the light and dark flash responses and simulated by the Euler method at the sampling rate of the data.
- [[Pang 2024#^c36|c36]] *model*. The fitted model reproduces the L1 and L2 flash responses with r² of 0.95 (L1) and 0.94 (L2) for light, and 0.93 (L1) and 0.92 (L2) for dark.
- [[Pang 2024#^c37|c37]] *model*. Without changing the L2 parameters except for the final affine map, the model predicts the L2 response to the naturalistic stimulus with r² = 0.72; with the feedback removed, or as a convolution with the measured impulse responses, r² is 0.39.
- [[Pang 2024#^c38|c38]] *model*. Fitting the model directly to the naturalistic response gives r² = 0.90 with tau_v = 0.0043 s, tau_y = 0.417 s, w = 12.5 and g = 0.275; without feedback the fit is r² = 0.56.
- [[Pang 2024#^c39|c39]] *model*. Under the octopamine agonist the fitted feedback weight rises to w = 10.40 for L1 and w = 23.63 for L2, with every other parameter held.
- [[Pang 2024#^c40|c40]] *model*. In the model, raising the feedback weight makes the response to an instantaneous edge, delayed and blurred by the input, faster and sharper, moving the zero crossing and the time to peak earlier.
- [[Pang 2024#^c41|c41]] *model*. For input from natural images the model blurs the image with a Gaussian for the eye's optics and with an exponential for a photoreceptor integration time of 10 ms, at image speeds of 150, 300 and 600 degrees per second.
- [[Pang 2024#^c42|c42]] *model*. The model with feedback tuned to the L2 impulse responses reduces the temporal offset between an image and its model output, below that of a model with no feedback and of a model with matched first and second phases; the model's gain depends on the image's contrast and holds only for high-contrast images.
- [[Pang 2024#^c43|c43]] *interpretation*. The sharpening arises over a timescale of the order of 100 ms.

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c38|c38]] *observation*. The voltage and signal-to-noise ratio the model predicts resemble those recorded in vivo at each light level, with two departures: the model has more low-frequency information in bright light, and the recordings have extra high-frequency information.

### [[Song 2017]]

A review of the authors' own computational model of one Drosophila R1-R6 photoreceptor (30,000 microvilli, stochastic quantum bumps, Hodgkin-Huxley membrane), tested against intracellular recordings reported in earlier papers; fly strain, sex, age and temperature not stated here.

- [[Song 2017#^c01|c01]] *model*. The model of the R1 to R6 photoreceptor holds 30,000 microvilli, each with its own signalling pathway, which act as separate units that take up photons and turn them into quantum bumps.
- [[Song 2017#^c02|c02]] *model*. The model has four parts in sequence: photon absorption in the microvilli, a stochastic quantum bump model, a sum of the bumps into a light-induced current, and a Hodgkin-Huxley model of the cell membrane that gives the voltage.
- [[Song 2017#^c19|c19]] *model*. The model's responses to different light series, among them Gaussian white noise and naturalistic series, match intracellular recordings in waveform, signal-to-noise ratio and information rate, with no parameter refitted when the statistics of the light changed.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c20|c20]] *model*. The T5 circuit model has two excitatory dendritic inputs from two points in visual space and an inhibitory input from a third; the first excitatory signal and the inhibitory signal are delayed relative to the second excitatory signal, and the inhibitory signal is also low-pass filtered.
- [[Vieira 2026#^c21|c21]] *model*. The model's three presynaptic cells are the three main presynaptic partners of T5, with synapses placed to mimic their spatial arrangement, temporal properties and reversal potentials.
- [[Vieira 2026#^c22|c22]] *model*. In the circuit model a presynaptic cell's synaptic conductance is a sigmoid of its membrane potential, g = 1 / (1 + exp(-(Vm - Vt)/k)).
- [[Vieira 2026#^c23|c23]] *model*. The graded synapse of the circuit model has a threshold voltage of -55 mV and a slope of 2 mV.
- [[Vieira 2026#^c24|c24]] *model*. In the circuit model the reversal potential is 0 mV at the excitatory synapses and -60 mV at the inhibitory synapse.
- [[Vieira 2026#^c25|c25]] *model*. A moving dark bar is simulated by Gaussian current pulses injected into the presynaptic neurons in sequence, at a speed of 25°/s, and the delay between inputs is the inter-ommatidial angle times the cosine of the motion angle, divided by the speed.
- [[Vieira 2026#^c26|c26]] *model*. A delay of 200 ms is added to the first and third input arms to make the three-arm detector.
- [[Vieira 2026#^c27|c27]] *model*. The inhibitory presynaptic neuron's signal is low-pass filtered by raising its membrane capacitance.
- [[Vieira 2026#^c30|c30]] *model*. The constrained T5 model gives highly direction-selective responses from the interplay of biophysical properties alone, with no artificial multiplicative or divisive nonlinearity.
- [[Vieira 2026#^c32|c32]] *model*. The total Para conductance in the model T5 neuron, for both the axonal and the global distribution, was 246 pS per cell.
- [[Vieira 2026#^c37|c37]] *model*. The model's passive membrane is a specific membrane resistance of 20 kΩ·cm², an axial resistivity of 250 Ω·cm and a specific capacitance of 1 µF/cm², taken as standard for invertebrate neurons and consistent with input resistance measured in T4 neurons.
- [[Vieira 2026#^c38|c38]] *model*. The T5 and T4 skeletons are divided into compartments by the d-lambda rule with d-lambda 0.1, giving 430 and 320 compartments, and a soma of 2.6 µm diameter is added to each.

### [[Wernet 2011]]

Drosophila melanogaster (Oregon R for the electron microscopy; GAL4 and UAS lines for behaviour); mated females 1 to 3 days old for behaviour at 34 °C; fixed eyes, electron microscopy of rhabdomere cross-sections; behaviour of walking populations under polarized light.

- [[Wernet 2011#^c19|c19]] *observation*. The connections of R7p and R8p to the cells after them are not known by subtype.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c11|c11]] *model*. The NEURON model of Mi1 has only passive membrane properties, and synaptic input is simulated as current injected into the arbor in layer M1.
- [[Yang 2016#^c12|c12]] *model*. The Mi1 model uses a specific membrane capacitance of 1 μF/cm2, and sweeps the axial resistance from 40 to 420 Ω cm and the specific membrane resistance from 1 to 21 kΩ cm2.
- [[Yang 2016#^c13|c13]] *model*. In the Mi1 model, a range of axial and membrane resistances predicts the measured decay of amplitude from layer M1 to layers M5 and M10 at once.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c22|c22]] *model*. The model assumes that the feedback from the lamina's interneurons to photoreceptor terminals is fast, depends on voltage and has a maintained, tonic component.
- [[Zheng 2006#^c23|c23]] *model*. The model assumes that the feedback uses a transmitter that opens depolarising conductances on the photoreceptor terminals, possibly glutamate and/or acetylcholine.
- [[Zheng 2006#^c24|c24]] *model*. The model's sign rule: light depolarises the photoreceptor, the LMCs hyperpolarise because the first (histaminergic) synapses invert the sign, their release falls, and so the excitatory feedback to the photoreceptor terminal falls.
- [[Zheng 2006#^c33|c33]] *model*. In a schematic account with no feedback, phototransduction alone gives a 45 mV response from a resting potential of -85 mV (peaking near -40 mV); with feedback, the wild-type resting potential is -75 mV and the response peaks at -25 mV.
