---
kind: subject
type: behaviour
aliases: [non-spiking neurons, graded potentials]
---
Neurons that signal with a continuously varying voltage and release, with no action potentials or with few.

## What the sources say

*2026-11-20, from 11 sources.*

- **Measured in the fly: graded signals exist in the optic lobe.** Light field imaging of fluorescence (not voltage in mV, not spikes) in a fly on a ball showed graded-potential-like components in the optic lobe, with light onset and offset ([[Aimon 2019#^c17]]). Whole-cell recordings in the optic lobe (T4 inputs, 21 to 23 °C, young females) found the membrane potentials of Tm3, Mi1, Mi4 and C3 following luminance and Mi9 opposing it ([[Groschner 2022#^c09]]). Mi9 was continuously active in darkness and went quiet when light fell on the centre of its receptive field; the authors give this as their reading ([[Groschner 2022#^c08]]).
- **Measured in the fly: one cell type that needs spikes.** In antennal lobe projection neurons (mostly DM1, in vivo patch clamp, a fitted passive model), synaptic potentials at the dendrites do not change the voltage at the axon terminals much, so spikes carry the output ([[Gouwens 2009#^c35]]). This is a model result for that cell type, not a general rule.
- **A fitted model of graded input.** In a passive conductance model of T4, the measured voltages of the input cells were turned into conductances by a threshold and a gain per cell type ([[Groschner 2022#^c20]]). The single-compartment model reproduced the T4 voltage responses to all four edge stimuli ([[Groschner 2022#^c24]]). This shows the inputs can be treated as graded; it does not show that they release transmitter without spikes.
- **Authors' readings, not measurements.** The glutamate input to Mi1 and Tm3 carries both ON and OFF information, which the authors take to fit a graded signal from L1 ([[Molina-Obando 2019#^c04]]; calcium and glutamate imaging, not voltage). They suggest that release from cool-sensing local neurons may depend on both membrane potential and firing rate ([[Liu 2015#^c27]]). In a fitted passive model of a lateral horn neuron, input to the axon arbor alone strongly depolarises the axon but cannot bring the spike initiation zone to threshold ([[Liu 2022#^c38]]).
- **What models assume.** The optic-lobe motion model has every neuron passive, leaky, linear and non-spiking, because many early visual neurons do not spike ([[Lappalainen 2024#^c01]]). Release is a threshold-linear function of presynaptic voltage ([[Lappalainen 2024#^c06]]), and the output voltage is rectified ([[Lappalainen 2024#^c28]]). A leaky-integrator head and antennal movement model also releases the rectified voltage, max(0, x), with no spike ([[Ozdil 2026#^c04]]). These are choices; no claim here tests them against recordings of release.
- **What a model gives.** In a 60-neuron model of the protocerebral bridge and ellipsoid body, a non-spiking version kept a bump with no input, but without the quick bump formation, precision or strong choice between competitors of the spiking version ([[Kakaria 2017#^c32]]). It was checked only against published calcium imaging.
- **Omitted by whole-brain models.** The leaky integrate-and-fire whole-brain model treats every neuron as spiking and has no non-spiking neurons ([[Shiu 2024#^c23]], [[Shiu 2024#^c42]]). The rate model fitted to one fly's neuropil calcium signals leaves out graded transmission, because FlyWire v783 does not give it ([[Li 2026#^c09]]). Its authors name that omission as shaping whole-brain computation and call their mechanisms hypotheses ([[Li 2026#^c10]]).
- **Not settled by these.** Which neurons are non-spiking is not listed: the measurements cover a few optic lobe cell types and one antennal lobe type. Nothing here says how many neurons outside the visual system signal gradedly, or how much transmitter a graded cell releases at a given voltage.

**Against the model's assumption** (no graded neurons)

- Optic lobe neurons show graded, luminance-following potentials in vivo ([[Groschner 2022#^c09]], [[Aimon 2019#^c17]]), and other models of that region choose non-spiking cells for that reason ([[Lappalainen 2024#^c01]]). The evidence is for the visual system only.
- Two whole-brain models say that graded transmission is missing from them ([[Shiu 2024#^c42]], [[Li 2026#^c10]]).

**For it**

- In the one cell type tested for it, antennal lobe projection neurons, output needs spikes ([[Gouwens 2009#^c35]]). The non-spiking circuit model performed worse than the spiking one ([[Kakaria 2017#^c32]]), but that is a model result for one circuit.

## In the project

- The model has none: a neuron has no effect on another until it crosses threshold, and then its full effect.
- [[limitations#^B2|limitation B2]]; hypothesis H4 of [[saturation]]; [[findings#36. The model's taste result needs glutamate to inhibit in the central brain, and does not care what it does elsewhere|finding 36]] for what it means for the eye ([[Q023 photoreceptor columns|Q023]]). No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c17|c17]] *observation*. Single-trial time series were good enough to show graded potentials (optic lobe components, with light onset and offset) and spike-like signals possibly of several action potentials (antennal lobe, mushroom body, lateral horn; spontaneous activity and odour responses).

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c29|c29]] *interpretation*. Systems that rely on spike synchrony, on compartmentalised interactions or on specific ion channels are said to be out of reach of a rate model.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c23|c23]] *observation*. Odour responses of local neurons are diverse and vary more across cells than across odours within one cell; some cells of one Gal4 line respond alike (Line7 and Line8 are fairly stereotyped), others differ greatly (Line5 and Line9).
- [[Chou 2010#^c25|c25]] *observation*. Two Line9 local neurons responded in opposite ways: one that innervated 52 of 54 glomeruli was mainly inhibited by all odours, and one that innervated a smaller subset was excited by all odours.
- [[Chou 2010#^c27|c27]] *measurement*. The number of glomeruli a local neuron innervates is weakly anticorrelated with the average strength of its odour responses (Pearson r = -0.2, p < 0.05): cells that innervate many glomeruli have lower odour-evoked rates.
- [[Chou 2010#^c29|c29]] *observation*. In an odour, spontaneous spiking in many pan-glomerular local neurons shut down completely, sometimes after a brief burst at odour onset, while others modestly increased their firing.
- [[Chou 2010#^c30|c30]] *observation*. Local neurons that avoid the pheromone glomerulus VA1d and often DL3 and enter all others (about 15 percent of the cells of Lines 1 to 7 in the collection; 9 of 93 cells recorded) have a transient burst of excitation at odour onset and fire a higher share of their spikes in the first 100 ms of the response than other local neurons (p < 0.01, t-test).
- [[Chou 2010#^c31|c31]] *observation*. Some Line6 local neurons showed a transient burst at the onset of almost every odour, followed by inhibition; others showed sustained excitation, off-excitation and more odour-specific tuning.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c35|c35]] *model*. Synaptic potentials arriving at the dendrites do not change the voltage at the axon terminals substantially, so action potentials are needed for output, and spikes are called a good measure of projection neuron output.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c08|c08]] *interpretation*. Mi9 neurons kept a degree of continuous activity in darkness that stops abruptly when light falls on the centre of the receptive field.
- [[Groschner 2022#^c09|c09]] *observation*. The membrane potentials of Tm3, Mi1, Mi4 and C3 neurons were positively correlated with luminance and those of Mi9 neurons were anticorrelated; the Mi9 correlation was due to a fast hyperpolarisation after luminance increments, not a depolarisation after decrements.
- [[Groschner 2022#^c18|c18]] *model*. The T4 membrane potential in the model is the sum over inputs of conductance times reversal potential, plus the leak, divided by the total conductance, with one reversal potential per transmitter (Glu, ACh, GABA).
- [[Groschner 2022#^c20|c20]] *model*. Measured voltages of the input cells were turned into conductances by a rectilinear function with two free parameters per cell type: a threshold below which the conductance is zero, and a gain.
- [[Groschner 2022#^c21|c21]] *model*. The fitted values for the single-compartment T4 model were gains of 0.92 (Mi9), 0.35 (Tm3), 0.65 (Mi1), 1.10 (Mi4) and 1.49 (C3), thresholds of 0.20, 0.35, 0.88, 0.44 and 0.70 in the same order, and a relative leak conductance of 0.50.
- [[Groschner 2022#^c22|c22]] *model*. The authors checked the fitted parameters with simulation-based inference on 20,000 simulations: the chosen values fell within regions of high conditional probability among all parameter sets compatible with the measured voltages.
- [[Groschner 2022#^c24|c24]] *model*. The passive single-compartment model reproduced the T4 voltage responses to all four edge stimuli (ON and OFF, two directions), and the authors found it did so rather faithfully.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c29|c29]] *measurement*. The afterhyperpolarization of a motoneuron spike crosses the electrical synapse better (coupling coefficient 0.042 ± 0.04) than the brief spike overshoot (0.01 ± 0.004).

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c32|c32]] *model*. A non-spiking graded-potential version of the circuit can also keep a bump with no input, but without the quick bump formation, precision or strong choice between competitors of the spiking version.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c01|c01]] *model*. Every neuron is a passive, leaky, linear, non-spiking cell; the choice is made because many neurons in the early visual system do not spike.
- [[Lappalainen 2024#^c06|c06]] *model*. Synaptic release is graded, a threshold-linear function of the presynaptic voltage, standing for voltage-gated transmitter release between non-spiking neurons.
- [[Lappalainen 2024#^c28|c28]] *model*. The voltage handed to the decoder is rectified, so that the network does not use negative values to carry information.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c09|c09]] *model*. The model leaves out gap junctions, graded transmission and neuropeptide signalling, which FlyWire v783 does not give, and has no variable for neuromodulatory state, which is folded into the fixed effective weights.
- [[Li 2026#^c10|c10]] *interpretation*. The authors name the omissions of gap junctions, graded transmission and neuromodulation as shaping whole-brain computation, and say the mechanisms found are hypotheses for in vivo testing.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c27|c27]] *interpretation*. The authors suggest that transmitter release from the cool local neurons may depend on both membrane potential and firing rate.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c38|c38]] *model*. Input only to the axon arbor of the model LHN, even all PN inputs at high rates, cannot depolarize the spike initiation zone to threshold but strongly depolarizes the axon.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c04|c04]] *interpretation*. The glutamate input to Mi1 and Tm3 carries both ON and OFF information, which the authors take to fit a graded signal from L1.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c04|c04]] *model*. A neuron's release is its voltage rectified at zero, f(x) = max(0, x): a graded output, with no spike.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c15|c15]] *observation*. In Krasavietz class 1 and class 2 LNs the firing frequency rose linearly with the injected current and adapted moderately during the pulse.
- [[Seki 2010#^c27|c27]] *interpretation*. The authors suggest that, because every glomerulus is about equally far from the primary neurite, action potentials started there might reach all innervated glomeruli with nearly equal strength.
- [[Seki 2010#^c30|c30]] *interpretation*. The authors suggest that local circuits of tightly connected glomeruli could contribute to lateral inhibition and input integration by subthreshold activity.
- [[Seki 2010#^c31|c31]] *interpretation*. The authors suggest that NP1227 class 1 bursting LNs may enhance input timing and coordinate projection neuron activity, as external tufted cells with periglomerular cells do in the vertebrate olfactory bulb.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c23|c23]] *model*. Every neuron is treated identically as a spiking neuron; morphology and the dynamics of different receptors are ignored.
- [[Shiu 2024#^c42|c42]] *model*. The model does not include gap junctions, non-spiking neurons, internal state or long-range neuropeptides.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c14|c14]] *observation*. All the odours in a chemically diverse test panel evoked similar eLN responses, whatever their structure or the total ORN activity they produced.
- [[Yaksi 2010#^c15|c15]] *observation*. Every eLN recorded was broadly tuned to odours and sensitive to weak ORN input.
