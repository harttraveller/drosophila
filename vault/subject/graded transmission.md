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

*Added 2026-11-24, from the 21 sources read for the eye.*

- **Measured in the fly: the photoreceptor and lamina cells are graded.** R1-R6 give a graded depolarisation to a brief light pulse (in vivo sharp electrode, [[Dau 2016#^c05]]). Large monopolar cells of the lamina answer with a graded, transient hyperpolarisation ([[Zheng 2006#^c05]]). Voltage imaging (ASAP2f, not millivolts) in the terminals of L1 and L2 varies largely linearly with contrast ([[Yang 2016#^c37]]), and calcium in them does too ([[Clark 2011#^c13]], [[Clark 2011#^c14]]). A review reports that light opens TRP channels and that L1 to L3 hyperpolarise to a light increment ([[Currier 2023#^c14]], [[Currier 2023#^c42]]).
- **Which way, by cell type (recordings).** Mi1 and Tm3 depolarise at light onset and dip below the prestep level at offset; Tm1 and Tm2 do the opposite ([[Behnia 2014#^c01]], [[Behnia 2014#^c05]]). Between L1 and Mi1 and Tm3 the voltage sign is inverted; between L2 and Tm1 and Tm2 it is not ([[Yang 2016#^c21]]). Mi1 voltage is ON ([[Matulis 2020#^c20]]). A review reports that T4 and T5 depolarise strongly to motion in the preferred direction ([[Currier 2023#^c89]]).
- **Release and sign.** What the sources show of release is indirect. Glutamate was released onto Mi1 dendrites during contrast decrements (iGluSnFR, [[Matulis 2020#^c34]]). Authors read a depolarisation of L1 or L2 as more release and a hyperpolarisation as less ([[Pang 2024#^c24]]); that is a reading. They take Mi9 to inhibit T4 through glutamate in darkness ([[Fendl 2020#^c29]]), and the fall of L1 glutamate to depolarise Mi1 ([[Davis 2020#^c59]]). Flies lacking both histamine-gated channels keep very weak phototaxis, which the authors take as possible remaining transmission ([[Gao 2008#^c08]]).
- **Rest.** R1-R6 are more depolarised at rest with lamina feedback than without, and the feedback is excitatory and stronger in darkness (interpretation and model, [[Dau 2016#^c28]], [[Dau 2016#^c31]], [[Zheng 2006#^c21]], [[Zheng 2006#^c22]]). This agrees with Mi9 activity in darkness ([[Groschner 2022#^c08]]).
- **Speed and filtering.** Passive membrane filtering in R1-R6 is low-pass ([[Juusola 2001#^c48]]); injected current gave Gaussian signals, so voltage-gated channels do not skew the response ([[Juusola 2001#^c09]]). Postsynaptic voltages begin shortly after the presynaptic ones and develop more slowly, as if integrating ([[Yang 2016#^c25]]); Mi1 and Tm3 are larger and slower than L1 ([[Yang 2016#^c22]]). Matulis models Mi1 voltage with filter constants of 30 ms and 50 ms ([[Matulis 2020#^c38]]).
- **Gain and threshold.** Mi1 voltage shows no saturation ([[Matulis 2020#^c23]]). Rectification comes after voltage: Tm3 and Mi1 calcium is half-wave rectified though voltage follows both signs ([[Yang 2016#^c39]], [[Yang 2016#^c40]]); a review reports the same for medulla cells ([[Currier 2023#^c65]]). Model thresholds differ: -50 mV ([[Borst 2025#^c09]]), -55 mV with a 2 mV slope ([[Vieira 2026#^c23]], [[Vieira 2026#^c22]]), and per-cell fits to T4 inputs ([[Groschner 2022#^c21]]). These are choices or fits to T4 voltages, not measured release thresholds.
- **Where the sources differ.** Lateral inhibition between photoreceptors is read from wiring ([[Kind 2021#^c40]]); no interaction between R7 and R8 was found in the ERG at the soma ([[Sharkey 2020#^c39]]), and that signal is a whole-eye field potential.
- **Not settled by these.** No source gives millivolts of release per millivolt for any cell. Recordings are at cell bodies ([[Behnia 2014#^c35]]).

**Against the model's assumption** (spikes silence cells; light reaches nothing)

- Cells from R1-R6 to Mi1 carry graded light signals ([[Dau 2016#^c05]], [[Zheng 2006#^c05]], [[Behnia 2014#^c01]]); T4 and T5 are thought graded ([[Vieira 2026#^c01]]).

**For it**

- A connectome network model also gives every neuron a stateless unit that acts as if it fired and reset each step ([[Correig 2026#^c14]]); this is a model choice, not a measurement.

*Added later on 2026-11-24, from the six sources read for the eye's first synapse* ([[Juusola 1995a]], [[Zheng 2009]], [[Nikolaev 2009]], [[Freifeld 2013]], [[Mansour 2026]], [[Weckstrom 2010]]; three are of larger flies). What they say together on where a graded cell rests is kept in [[Q032 where a graded cell rests|Q032]]; in short:

- **The first synapse has no one gain and no fixed curve.** In the blowfly its gain for slow signals runs from about 13 in the dimmest light to about 1 in the brightest ([[Juusola 1995a#^c45]], [[Juusola 1995a#^c46]]). In *Drosophila* the relation between the two voltages is not a single curve and goes on changing for seconds after a light level is set ([[Zheng 2009#^c13]], [[Zheng 2009#^c15]], [[Zheng 2009#^c18]]); that needs the histamine receptor's full sensitivity and the feedback from L2 ([[Nikolaev 2009#^c10]], [[Nikolaev 2009#^c23]]).
- **In the blowfly the terminal releases by its voltage against the space around it, and that space has a potential of its own.** It is 27.6 mV below the retina's in the dark ([[Weckstrom 2010#^c05]]), which puts the terminal's membrane near −30 mV and is the article's account of release in the dark ([[Weckstrom 2010#^c15]], [[Weckstrom 2010#^c41]], the second an interpretation). Light raises it by up to about 20 mV, slowly and over about 45° of the eye ([[Weckstrom 2010#^c23]], [[Weckstrom 2010#^c24]], [[Weckstrom 2010#^c32]]), so that of a depolarisation of more than 20 mV about 1.5 mV is left across the terminal's membrane ([[Weckstrom 2010#^c34]], [[Weckstrom 2010#^c35]], an estimate). The article describes it as feedback without a synapse ([[Weckstrom 2010#^c53]]).
- **Release in the dark is still inferred, not measured**: from the lamina cell's noise ([[Juusola 1995a#^c54]]) and from where the terminal's voltage sits ([[Weckstrom 2010#^c41]]).
- **Still not given by any source read:** release against voltage, where release stops, the reversal potential of the lamina cell's response. An article that is said to give the curve (Laughlin 1987) cannot be had; what [[Weckstrom 2010]] reports of it is under that note's leads.

## In the project

- In every preset the model has none: a neuron has no effect on another until it crosses threshold, and then its full effect.
- Since 2026-11-24 a run can mark neurons graded ([graded.rs:105](../../crates/drosophila-core/src/kernel/graded.rs#L105) `pub struct Release {`; [[graded neurons]]): they never fire and release by their voltage, by one rule with four constants that these claims do not give ([[deviations]], section [[deviations#10. Neurons that do not spike|10]]). The first run: [[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]; what it left open: [[Q032 where a graded cell rests|Q032]]. A graded cell's voltage is against one ground; the fly's terminal releases against the space around it ([[limitations#^B13|B13]]).
- [[limitations#^B2|limitation B2]]; hypothesis H4 of [[saturation]]; [[findings#36. The model's taste result needs glutamate to inhibit in the central brain, and does not care what it does elsewhere|finding 36]] for what it means for the eye ([[Q023 photoreceptor columns|Q023]]). No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c17|c17]] *observation*. Single-trial time series were good enough to show graded potentials (optic lobe components, with light onset and offset) and spike-like signals possibly of several action potentials (antennal lobe, mushroom body, lateral horn; spontaneous activity and odour responses).

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c01|c01]] *measurement*. Mi1 and Tm3 depolarise strongly and transiently at the onset of a 1 s light step, and then hyperpolarise briefly to below the level before the step at light offset.
- [[Behnia 2014#^c05|c05]] *measurement*. Tm1 and Tm2 hyperpolarise at light onset and depolarise strongly at light offset: the opposite of Mi1 and Tm3.
- [[Behnia 2014#^c29|c29]] *measurement*. From the nonlinearities fitted to the noise responses, Mi1 and Tm3 respond more strongly to brightness increments than to decrements.
- [[Behnia 2014#^c30|c30]] *measurement*. From the nonlinearities fitted to the noise responses, Tm1 and Tm2 are less hyperpolarised by brightness increments and more depolarised by brightness decrements than the linear prediction.
- [[Behnia 2014#^c35|c35]] *interpretation*. The authors point out that the recordings are at the cell body and the synapses onto T4 and T5 may add delay, so the true delays between the channels may be longer.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c29|c29]] *interpretation*. Systems that rely on spike synchrony, on compartmentalised interactions or on specific ion channels are said to be out of reach of a rate model.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c01|c01]] *model*. Each model neuron is an electrically compact, single-compartment, conductance-based graded element, with no spikes.
- [[Borst 2025#^c09|c09]] *model*. A neuron's output is rectified with respect to a constant threshold of -50 mV: the voltage above it, and nothing below it, drives its synapses.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c23|c23]] *observation*. Odour responses of local neurons are diverse and vary more across cells than across odours within one cell; some cells of one Gal4 line respond alike (Line7 and Line8 are fairly stereotyped), others differ greatly (Line5 and Line9).
- [[Chou 2010#^c25|c25]] *observation*. Two Line9 local neurons responded in opposite ways: one that innervated 52 of 54 glomeruli was mainly inhibited by all odours, and one that innervated a smaller subset was excited by all odours.
- [[Chou 2010#^c27|c27]] *measurement*. The number of glomeruli a local neuron innervates is weakly anticorrelated with the average strength of its odour responses (Pearson r = -0.2, p < 0.05): cells that innervate many glomeruli have lower odour-evoked rates.
- [[Chou 2010#^c29|c29]] *observation*. In an odour, spontaneous spiking in many pan-glomerular local neurons shut down completely, sometimes after a brief burst at odour onset, while others modestly increased their firing.
- [[Chou 2010#^c30|c30]] *observation*. Local neurons that avoid the pheromone glomerulus VA1d and often DL3 and enter all others (about 15 percent of the cells of Lines 1 to 7 in the collection; 9 of 93 cells recorded) have a transient burst of excitation at odour onset and fire a higher share of their spikes in the first 100 ms of the response than other local neurons (p < 0.01, t-test).
- [[Chou 2010#^c31|c31]] *observation*. Some Line6 local neurons showed a transient burst at the onset of almost every odour, followed by inhibition; others showed sustained excitation, off-excitation and more odour-specific tuning.

### [[Clark 2011]]

Drosophila melanogaster, sex and age not stated. Tethered flies walking on an air-suspended ball (turning), at 34 °C; two-photon imaging of the calcium indicator TN-XXL in L1 and L2 axon terminals in the medulla, with stimuli at 575 nm. Genetic silencing of L1 or L2 with shibire-ts. Plus a numerical model of an array of Hassenstein-Reichardt correlators.

- [[Clark 2011#^c13|c13]] *measurement*. Calcium in the L1 terminals (M1 and M5) varies linearly with contrast presented 100 ms earlier: a straight line accounts for 97 percent (M1) and 89 percent (M5) of the variance of the mean response, and a quadratic term adds under 1 percent in each.
- [[Clark 2011#^c14|c14]] *measurement*. Calcium in the L2 terminal varies linearly with contrast presented 100 ms earlier: a straight line accounts for 99.6 percent of the variance, and a quadratic term adds under 0.1 percent.
- [[Clark 2011#^c15|c15]] *observation*. A linear-nonlinear model fitted to the calcium responses of L1 and L2 as a function of contrast history predicts them well, and predicted against actual responses is highly linear.
- [[Clark 2011#^c18|c18]] *interpretation*. The authors take the persistence of calcium responses in L1 and L2 terminals over seconds to reflect adaptation at the synapse, not slow signalling that matters for motion detection.
- [[Clark 2011#^c19|c19]] *observation*. Under long dark periods followed by light flashes the calcium signal in the L2 terminal is asymmetric, responding to darkening more than to brightening; under continuous dynamic illumination it varies nearly linearly with contrast.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c14|c14]] *model*. Neurons keep no state between steps: each step computes a new activation only from the incoming synaptic input, as if the neuron fired and reset before the next step.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c14|c14]] *observation*. Light opens two cation channels, TRP and TRP-like, which carry mainly Ca2+ and depolarise the photoreceptor, resulting in synaptic transmission.
- [[Currier 2023#^c21|c21]] *observation*. Light-evoked potentials in every photoreceptor type trigger the release of histamine.
- [[Currier 2023#^c42|c42]] *observation*. L1 to L3 receive inhibitory histaminergic input from R1 to R6 and respond with graded potentials: they hyperpolarise to a light increment and depolarise to a light decrement.
- [[Currier 2023#^c65|c65]] *observation*. Many medulla cells depolarise or hyperpolarise to ON stimuli only and respond much more weakly to OFF stimuli, or the reverse, unlike L1 and L2, which respond to both; the extreme is called half-wave rectification.
- [[Currier 2023#^c66|c66]] *interpretation*. ON and OFF selectivity can arise in the membrane potential or in intracellular calcium, so that medulla circuits can rectify by more than one mechanism.
- [[Currier 2023#^c75|c75]] *observation*. Tm2, Tm9 and CT1 depolarise to OFF and hyperpolarise to ON stimuli, keeping ON information; Tm1 and Tm4 do not respond to ON stimuli under comparable conditions.
- [[Currier 2023#^c89|c89]] *observation*. T4 and T5 have small receptive fields and depolarise strongly to motion in a preferred direction; each subtype at a point prefers a different direction and projects to one of four lobula plate layers.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c05|c05]] *observation*. A wild-type R1-R6 photoreceptor responds to a brief (10 ms) light pulse with a graded depolarisation whose rise time is similar over most intensities tested.
- [[Dau 2016#^c21|c21]] *interpretation*. A photoreceptor's voltage response is the joint outcome of three components: the light-induced currents, light-insensitive membrane conductances, and synaptic feedback from interneurons.
- [[Dau 2016#^c28|c28]] *interpretation*. Interneuron feedback is an excitatory input to R1-R6 photoreceptors that is stronger in darkness, because the lamina cells receive less histamine and so are more depolarised than in light; hence a photoreceptor's resting potential is more depolarised with feedback than without.
- [[Dau 2016#^c31|c31]] *interpretation*. The major interneuron feedback to photoreceptors cannot be inhibitory: missing inhibitory feedback would increase modulation in the mutant's output, but the opposite is seen.
- [[Dau 2016#^c37|c37]] *measurement*. In wild-type R1-R6 photoreceptors, the response to naturalistic stimulation at Mid and Bright carries extra, band-pass modulation that is lacking in the mutant, with a peak in power near 10 Hz, over 2 to 44 Hz.
- [[Dau 2016#^c38|c38]] *interpretation*. The extra modulation in wild-type photoreceptor output is concluded to come from interneuron feedback, because histamine rescue restores it.
- [[Dau 2016#^c44|c44]] *model*. The photoreceptor's response to light is concluded to be formed of two components in vivo, the phototransduction response and the excitatory feedback response from interneurons.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c58|c58]] *interpretation*. L1 cells are taken to hyperpolarise to an increase in luminance, because histamine from the photoreceptors opens ort chloride channels.
- [[Davis 2020#^c59|c59]] *interpretation*. The reduced glutamate secretion that follows is thought to depolarise L1 targets such as Mi1, through closing of GluClα channels.
- [[Davis 2020#^c60|c60]] *interpretation*. One speculative scenario: C2 cells, like Mi1, depolarise to light, and the GABA-gated cation channels (Grd and Lcch3) in L1 let C2 feed back negatively onto L1, returning its membrane potential nearer rest and speeding its response to later luminance changes.
- [[Davis 2020#^c61|c61]] *interpretation*. If the GABA-A receptors in L1 were instead ordinary chloride channels, GABA would resemble the light response of L1 and give positive feedback, which the article finds less consistent with the transient response of L1 and L2 to light.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c29|c29]] *interpretation*. In darkness Mi9 is expected to inhibit T4 through glutamate and GluClα, and the inhibition is released when an ON edge moves into the receptive field.

### [[Freifeld 2013]]

Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.

- [[Freifeld 2013#^c02|c02]] *observation*. L2 axon terminals show a fall in calcium to light increments and a rise to light decrements.
- [[Freifeld 2013#^c25|c25]] *interpretation*. GABA input to the photoreceptors, the presynaptic partner of L2, shapes L2's surround.
- [[Freifeld 2013#^c33|c33]] *observation*. With GABA receptor antagonists, L2's response to the darkening phase of a sinusoidal contrast change no longer followed the stimulus and saturated, while the hyperpolarising response to brightening became larger.
- [[Freifeld 2013#^c34|c34]] *interpretation*. L2 is intrinsically non-linear in favour of hyperpolarisation to ON over depolarisation to OFF, and GABAergic regulation is what makes its calcium response near linear.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c08|c08]] *interpretation*. Flies lacking both known histamine-gated channels, Ort and HisCl1, were not entirely blind and still showed very weak fast phototaxis, which the authors take to mean that some transmission from photoreceptors to the first-order cells may remain.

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

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c02|c02]] *observation*. Recordings from T4 only occasionally show very weak, fast transients of about 1 to 2 mV that could not be verified as spikes; the responses analysed are graded, sub-threshold changes of the membrane potential.
- [[Gruntman 2018#^c22|c22]] *interpretation*. The authors suggest that the missing selectivity comes from inhibition acting as a shunt, where a small inhibitory current can remove a much larger excitatory one, which a sum of potentials undercounts.
- [[Gruntman 2018#^c25|c25]] *model*. The model T4 is a passive, conductance-based cell on an EM reconstruction, with 99 excitatory and 55 inhibitory graded synapses (154 in all) spread along the dendrite in 11 intervals, 9 excitatory and 5 inhibitory per interval.
- [[Gruntman 2018#^c39|c39]] *model*. The single-compartment model is C dV/dt = −g_L (V − V_L) − g_E (V − V_E) − g_I (V − V_I), with the time constant C/g_L.
- [[Gruntman 2018#^c47|c47]] *model*. With negligible membrane time constant, the relative membrane potential change is (E − αI)/(1 + E + I), with α = (V_L − V_I)/(V_E − V_L), E = g_E/g_L, I = g_I/g_L; this is the expression used in the summary schematic.
- [[Gruntman 2018#^c48|c48]] *model*. A response to two sets of conductances can be larger than the sum of the responses to each, when one is hyperpolarising and the other depolarising, under a condition on the conductances.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c29|c29]] *measurement*. The afterhyperpolarization of a motoneuron spike crosses the electrical synapse better (coupling coefficient 0.042 ± 0.04) than the brief spike overshoot (0.01 ± 0.004).

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c05|c05]] *observation*. In blowflies, a dark-adapted LMC (L3) responds to light with transient on and off polarisations that are inverted relative to the photoreceptor's: it hyperpolarises when the photoreceptor depolarises.
- [[Juusola 1995a#^c06|c06]] *measurement*. In blowflies, dark-adapted LMC on-transients saturated with 2-ms light steps of 200 photons/s, hyperpolarising the LMC 40 to 58 mV below its dark resting potential.
- [[Juusola 1995a#^c07|c07]] *observation*. In blowflies, dark-adapted LMC responses saturate at much lower light intensities than photoreceptor responses do.
- [[Juusola 1995a#^c17|c17]] *observation*. In blowflies, the size of an LMC's on-transient increased only negligibly as the contrast step was lengthened from 2 to 300 ms.
- [[Juusola 1995a#^c18|c18]] *measurement*. In blowflies, with 300-ms contrast steps the LMC's peak response comes 5 ms before the photoreceptor's at contrast +1 and 15 ms before at contrast -1, so that the presynaptic peak cannot itself set the postsynaptic peak.
- [[Juusola 1995a#^c19|c19]] *interpretation*. In blowflies, the size of the LMC's on-transient appears related to the fastest changes in the photoreceptor response rather than to its amplitude.
- [[Juusola 1995a#^c20|c20]] *measurement*. In blowflies, for 1 to 2 ms contrast steps the photoreceptor's peak leads the LMC's peak by 0.5 to 3.5 ms under the same illumination; LMCs with larger peaks are generally slower.
- [[Juusola 1995a#^c21|c21]] *measurement*. In blowflies, the gain of the photoreceptor-to-LMC synapse worked out from 1 to 2 ms contrast steps varies between cells from 1.5 to 4.5 at a background of 500,000 photons/s, mainly through the size of the LMC's response.
- [[Juusola 1995a#^c26|c26]] *observation*. In blowflies, with a pseudorandom stimulus the photoreceptor signals are much smaller than the LMC signals, because the photoreceptors need about 15 to 30 ms to reach their maximum after a change in light.
- [[Juusola 1995a#^c27|c27]] *observation*. In blowflies, LMC peak responses to the pseudorandom stimulus are about as large as those to long contrast steps; small transient changes in the presynaptic signal are enough to give a maximum postsynaptic response.
- [[Juusola 1995a#^c29|c29]] *observation*. In blowflies, the LMC signal, though inverted, mainly follows the photoreceptor signal with an amplification ratio.
- [[Juusola 1995a#^c30|c30]] *observation*. In blowflies, the LMC's depolarising responses (to light decrements) are often amplified more than its hyperpolarising ones; the authors suggest voltage-dependent mechanisms in the LMC or other synaptic inputs.
- [[Juusola 1995a#^c34|c34]] *interpretation*. In blowflies, cutting off the tonic transmitter release can depolarise the LMC by less than 10 mV; the off transient, which is larger and comes with a conductance increase, therefore cannot be explained by the closing of transmitter-gated channels alone.
- [[Juusola 1995a#^c35|c35]] *observation*. In blowflies, at the two lowest backgrounds the shapes of the photoreceptor and LMC gains are alike, but the LMC's overall gain is much higher.
- [[Juusola 1995a#^c36|c36]] *observation*. In blowflies, at the lowest background tested the slow LMC response follows the presynaptic signal at a phase of about 180°, so the signal is simply inverted with no further delay; at higher backgrounds the postsynaptic phase is reduced.
- [[Juusola 1995a#^c37|c37]] *definition*. In blowflies, synaptic amplification is defined as the LMC's maximum amplitude divided by the photoreceptor's maximum amplitude in their first-order Wiener kernels (linear impulse responses).
- [[Juusola 1995a#^c38|c38]] *measurement*. In blowflies, raising the background by 3.5 log units reduces the synaptic amplification about 2.5-fold, from about 10 to about 4.
- [[Juusola 1995a#^c42|c42]] *definition*. In blowflies, the synaptic transfer function is the LMC's frequency response divided by the photoreceptor's, recorded at the same background with the same contrast modulation.
- [[Juusola 1995a#^c43|c43]] *observation*. In blowflies, the synapse behaves quite linearly with pseudorandom stimuli: pre- and postsynaptic signals are approximately linear (coherence above 0.9) from 0.5 to 150 Hz and from 5 to 150 Hz respectively at backgrounds above 5,000 photons/s.
    - qualified by [[Juusola 1995a#^c44]]
- [[Juusola 1995a#^c44|c44]] *observation*. In blowflies, the synapse appears to function very nonlinearly with step-like stimuli, though fairly linearly with a noise stimulus resembling natural conditions.
    - qualifies [[Juusola 1995a#^c43]]
- [[Juusola 1995a#^c45|c45]] *measurement*. In blowflies, the synaptic gain at the lowest background (about 160 photons/s) is about 13-fold for low frequencies and rolls off to fourfold at 60 Hz.
- [[Juusola 1995a#^c46|c46]] *measurement*. In blowflies, at the highest background (about 500,000 photons/s) the synaptic gain at 1 Hz is approximately unity and increases steadily up to about 150 Hz.
- [[Juusola 1995a#^c47|c47]] *observation*. In blowflies, as the background rises the synaptic amplification is reduced continuously from 1 to 150 Hz (coherence 0.60 to 0.98), more at low frequencies.
- [[Juusola 1995a#^c48|c48]] *observation*. In blowflies, increased light adaptation gradually changes the synaptic signal transfer from low-pass to band-pass filtering, with decreased synaptic delay and increased contrast gain, while the overall synaptic gain and the intrinsic noise are reduced.
- [[Juusola 1995a#^c50|c50]] *interpretation*. In blowflies, the apparently inverse time lag seen in step recordings from the dark-adapted eye (the LMC peaking before the photoreceptor) is a manifestation of nonlinearities that white-noise stimulation bypasses, which reveals the true synaptic lag.
- [[Juusola 1995a#^c54|c54]] *interpretation*. In blowflies, the power spectra and variance of the LMC noise indicate that there is tonic transmitter release affecting the LMCs even in darkness.
- [[Juusola 1995a#^c55|c55]] *measurement*. In blowflies, the intrinsic noise of the synapse (LMC noise less the transmitted photoreceptor noise, estimated by subtraction) makes up about 30% of the total power in the LMC noise spectrum and is much greater than a single photoreceptor's noise.
- [[Juusola 1995a#^c56|c56]] *measurement*. In blowflies, the fitted time constant of the elementary events of the synapse's intrinsic noise decreases from about 8 ms to about 0.1 ms as the background goes from 160 to 16,000 photons/s.
- [[Juusola 1995a#^c57|c57]] *interpretation*. In blowflies, the light-adaptational shift of the intrinsic noise to higher frequencies suggests that the functional transmitter packets get smaller, not necessarily equal to physical vesicles; the amount of transmitter released tonically seems fairly constant but its effective quantal size is reduced.
- [[Juusola 1995a#^c60|c60]] *observation*. In blowflies, at 200 to 500 Hz the coherence of the signals is near zero although the signal-to-noise ratio is high, which indicates that the system is nonlinear at those frequencies.
- [[Juusola 1995a#^c61|c61]] *observation*. In blowflies, recordings from photoreceptor axon terminals show a fast depolarising transient on the rising phase of the photoresponse, and the axon's transfer function has a corner frequency as high as the LMC's.
- [[Juusola 1995a#^c62|c62]] *measurement*. In blowflies, the peak-to-peak responses of the photoreceptor axon terminal during contrast modulation are only about ±8 mV, much smaller than the LMC's and a little larger than a typical photoreceptor soma's.
- [[Juusola 1995a#^c63|c63]] *interpretation*. In blowflies, the authors presume that the spike-like fast depolarising transients of the photoreceptor axon originate from voltage-dependent calcium or sodium channels.
- [[Juusola 1995a#^c64|c64]] *interpretation*. In blowflies, the fast depolarising transient is also functional when the photoreceptor is light adapted, and its channels must be tuned to respond to even small changes from the mean photoreceptor potential.
- [[Juusola 1995a#^c65|c65]] *model*. In a descriptive model for the blowfly synapse, the kinetics of the tonic release of histamine from the photoreceptor axon terminals change with the mean photoreceptor depolarisation.
- [[Juusola 1995a#^c66|c66]] *model*. In the same model, presynaptic amplification is the sum of the enhanced contrast response (a fast depolarising transient superimposed on the photoreceptor response) and the tonic rate of transmitter release.
- [[Juusola 1995a#^c67|c67]] *interpretation*. In the same model, changes in transmitter release are slower at low backgrounds, where the mean photoreceptor potential is low and the photoresponses are slow, and the modulation of release at high presynaptic potentials is fast.
- [[Juusola 1995a#^c68|c68]] *interpretation*. In blowflies, the authors conclude that most information processing takes place on the presynaptic side, before the chloride channels are activated.
- [[Juusola 1995a#^c69|c69]] *observation*. In blowflies, light adaptation increases the overall contrast gain of both the pre- and postsynaptic signals but decreases both the synaptic gain and the transfer delay.
- [[Juusola 1995a#^c70|c70]] *interpretation*. In blowflies, the reduction of synaptic gain with background seems a direct result of the reduction of low frequencies; the authors name low-passed field potentials in the extracellular space inside the synaptic cartridge as the only mechanism they know that could subtract them.
- [[Juusola 1995a#^c71|c71]] *interpretation*. In blowflies, voltage-dependent potassium channels in the photoreceptor may compress large depolarisations and broaden the range for presynaptic contrast responses; the compression should affect the on responses preferentially.
- [[Juusola 1995a#^c72|c72]] *observation*. In blowflies, the adaptational change of the synaptic gain is associated with increased skewness of the pre- and postsynaptic response histograms.
- [[Juusola 1995a#^c73|c73]] *interpretation*. In blowflies, because histamine binding needs several sites on one channel to be filled and the sites are always partially filled under tonic release, a small change in release opens or closes a large number of chloride channels, which amplifies the presynaptic signal.
- [[Juusola 1995a#^c74|c74]] *interpretation*. In blowflies, the photoreceptor-to-LMC synapse is described as the transfer of graded potentials in which, when responses are skewed by a Gaussian light stimulus, positive contrasts are compressed and amplification of negative contrasts is increased.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c09|c09]] *observation*. Injected current gave purely Gaussian voltage signals at all backgrounds (n = 15), so the skew of the light response does not come from the voltage-gated channels of the membrane.
- [[Juusola 2001#^c48|c48]] *observation*. The membrane acts as a low-pass filter for the transduction signal and so removes high-frequency noise in the light current; its band matches that noise at every background.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c30|c30]] *measurement*. Dark-adapted histamine-free hdc JK910 photoreceptors had narrower receptive fields (8.44 ± 0.32°, 18 cells) than wild type, by 10.9% (p = 0.0397); light-adapted cells did not differ significantly.
- [[Juusola 2017#^c31|c31]] *interpretation*. The authors take the wider dark-adapted receptive field of wild type to come from excitatory lateral feedback from lamina cells, pooling signals from neighbouring cartridges, which is lost when photoreceptors release no histamine.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c32|c32]] *model*. A non-spiking graded-potential version of the circuit can also keep a bump with no input, but without the quick bump formation, precision or strong choice between competitors of the spiking version.

### [[Kind 2021]]

Adult female Drosophila melanogaster, right optic lobe, FAFB serial-section electron microscopy volume (Zheng et al. 2018), manual reconstruction of seven seed columns (four central, three dorsal rim); light microscopy of split-GAL4 and rhodopsin-reporter lines for confirmation. Wiring only: no physiology, no voltages, no time courses.

- [[Kind 2021#^c40|c40]] *interpretation*. In central and dorsal rim columns the connection pattern between the inner photoreceptors of one ommatidium and with Dm9 is the same, which the authors read as lateral inhibition between the photoreceptors and gain modulation by Dm9 serving both colour and polarization.
- [[Kind 2021#^c41|c41]] *interpretation*. The synapses between inner photoreceptors outside the medulla likely contribute to the colour-opponent responses seen in central R7 and R8 terminals and to the polarization-opponent signals of DRA photoreceptors.

### [[Langen 2015]]

Drosophila melanogaster pupae, 20 to 40 h after puparium formation, imaged live through the eye by two-photon microscopy (sex, temperature not stated in the main text); fixed pupal brains for cartridge spacing; a computational model of growth cone sorting. The adult wiring facts are background statements, not measured here.

- [[Langen 2015#^c18|c18]] *interpretation*. The lamina is brought between the eye and the medulla in development, which is said to align eye and lamina with the shortest axons for transmitting graded potentials.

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

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c12|c12]] *observation*. To the same light the LMC gives sharp, ultrafast transients aligned to the rising and falling phases of the photoreceptor voltage, a string of biphasic events, inverted in sign with respect to the photoreceptor.
- [[Mansour 2026#^c13|c13]] *measurement*. In one example the reliable bandwidth (signal-to-noise ratio above 1) of the LMC response reached about 920 Hz, against about 230 Hz for the photoreceptor and about 600 Hz for the light stimulus.
- [[Mansour 2026#^c14|c14]] *measurement*. With the fastest high-contrast bursty stimuli, the photoreceptor's reliable bandwidth rose to about 440 Hz, and the LMC's to about 1000 Hz.
- [[Mansour 2026#^c15|c15]] *measurement*. With low-contrast Gaussian white noise the photoreceptor's reliable bandwidth was about 210 Hz and the LMC's only slightly wider, about 255 Hz.
- [[Mansour 2026#^c16|c16]] *observation*. The extension of the LMC's bandwidth depended on the light's intensity, contrast and cut-off frequency; it was largest, about 920 to 1000 Hz, for 50 to 200 Hz high-contrast bursts at daylight intensities.
- [[Mansour 2026#^c17|c17]] *observation*. For the LMC shown, every high-contrast bursty stimulus except the slowest (20 Hz) produced the jump to high frequency, and low-contrast Gaussian white noise never did.
- [[Mansour 2026#^c20|c20]] *measurement*. The LMC's information rate was 2 to 3 times the photoreceptor's, about 2500 to 4100 bits per second.
- [[Mansour 2026#^c26|c26]] *observation*. In both species the photoreceptor and the LMC begin to change at the same time after the stimulus, about 3.5 ms in Musca and about 6.5 ms in Drosophila, so no synaptic delay is seen.
- [[Mansour 2026#^c27|c27]] *measurement*. The LMC response peaks earlier than the photoreceptor's, by about 4 ms in Musca and about 13 ms in Drosophila.
- [[Mansour 2026#^c28|c28]] *interpretation*. In the housefly, high-contrast light drives the photoreceptors over a range wider than the range over which the histaminergic synapse works: their large voltage responses can leave "the operational range of the histaminergic output synapse".
- [[Mansour 2026#^c29|c29]] *model*. When photoreceptors hyperpolarise below the working range of the synapse, feedback depolarises them phasically; when their voltage rises above it, the feedback is reduced or switched off.
- [[Mansour 2026#^c30|c30]] *model*. The feedback from the lamina to the photoreceptor is excitatory (depolarising) and, in the model, keeps the photoreceptors in a state of tonic readiness and balances the synaptic load.
- [[Mansour 2026#^c31|c31]] *model*. In the model, removing the excitatory feedback from lamina interneurons to the photoreceptor terminals degrades the fidelity of both photoreceptor and LMC signals, but the jump to high frequency persists with altered adaptive properties.
- [[Mansour 2026#^c32|c32]] *interpretation*. Under daylight the feedback acts as an additional high-pass mechanism, widening the synapse's bandwidth.
- [[Mansour 2026#^c33|c33]] *model*. The photoreceptors release histamine in the model with a probability that follows their voltage and is tonic, that is, present all the time; the histamine opens chloride channels of the LMC and so hyperpolarises it.
- [[Mansour 2026#^c34|c34]] *interpretation*. The LMC's transients arise from the parallel, tonic, quantal release of histamine from six photoreceptors into one LMC.
- [[Mansour 2026#^c35|c35]] *interpretation*. Photoreceptor-LMC synapses operate tonically, that is, they are continuously active, in the authors' reading.
- [[Mansour 2026#^c36|c36]] *interpretation*. Four sources of noise in the photoreceptor recordings are named: quantum bump noise, microsaccade noise, noise from the synaptic feedback from LMCs and amacrine cells, and instrumental noise.
- [[Mansour 2026#^c37|c37]] *observation*. The information rates are Shannon estimates from the signal-to-noise ratio; they may be about 12% too high where the voltage is not Gaussian, and they were too low by 5 to 23% for LMCs at 1 kHz sampling, which were corrected.
- [[Mansour 2026#^c42|c42]] *model*. The model's six photoreceptors drive the LMC through a synapse whose output is limited; pooling six photoreceptors makes the synapse clip the extremes of the near-noise-free bursts, and the clipping adds components above 500 Hz and extends the LMC bandwidth to nearly 1000 Hz.
- [[Mansour 2026#^c43|c43]] *model*. In the model a single photoreceptor driving an LMC cannot transmit more information than the photoreceptor itself, and with tonic quantal release alone in one connection the background noise lowers the LMC's signal-to-noise ratio and prevents the jump to high frequency.
- [[Mansour 2026#^c44|c44]] *model*. In the model, slower quantal release from the photoreceptors makes the LMC response more low-pass and photoreceptor-like.
- [[Mansour 2026#^c45|c45]] *model*. A model with static (non-moving) photoreceptors still shows the jump to high frequency if the synaptic feedback is kept; in it the LMC transmits on average 3481 bits per second, against 3142 with microsaccadic sampling, for 100 Hz high-contrast bursts.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c22|c22]] *anatomy*. Lai, thought to mediate lateral inhibition in the lamina, has Lawf2 as a strong input and L3, T1, R1 to R6 and L2 as targets of cluster 8 (Lai and Lawf1); pathways R1-6 to Lai to R1-6 and R1-6 to Lai to L3 are named.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c18|c18]] *observation*. In whole-cell recordings of Mi1 the membrane voltage trace showed no visible sign of where the contrast changed, as if the gain compensated for the change of contrast at once.
- [[Matulis 2020#^c20|c20]] *observation*. The voltage of Mi1 depolarizes after positive contrast stimuli, that is, the cell is ON in its membrane potential.
- [[Matulis 2020#^c23|c23]] *observation*. Mi1 voltage showed no saturation: against a single linear prediction there was no sigmoidal shape, so the gain difference between contrasts is not membrane voltage saturation.
- [[Matulis 2020#^c34|c34]] *observation*. Glutamate was released onto the Mi1 dendrites (layers M1 and M5) during contrast decrements, measured with iGluSnFR expressed in Mi1.
- [[Matulis 2020#^c36|c36]] *interpretation*. Synaptic depletion of glutamatergic input is not the origin of Mi1 contrast adaptation; it arises downstream of L1 calcium signals.
    - supports [[Matulis 2020#^c35]]
- [[Matulis 2020#^c38|c38]] *model*. A linear-nonlinear-linear model of Mi1 voltage: the stimulus is filtered by a high-pass filter L1(t) = (1 - t/τ1) exp(-t/τ1) with τ1 = 30 ms, passed through tanh with a scale γ = 0.01, and filtered by a low-pass filter L2(t) = (t/τ2) exp(-t/τ2) with τ2 = 50 ms.
- [[Matulis 2020#^c41|c41]] *interpretation*. Saturation at the glutamate transduction step, filtered in time to give the membrane voltage, is one possible place for the LNL model's saturation.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c04|c04]] *interpretation*. The glutamate input to Mi1 and Tm3 carries both ON and OFF information, which the authors take to fit a graded signal from L1.

### [[Nikolaev 2009]]

Drosophila melanogaster, females 4 days after eclosion, Oregon-R, Canton-S, ort6 and L2-shi(TS1) lines with controls; in vivo intracellular recordings from photoreceptors (R1 to R6) and large monopolar cells (LMCs, L1 to L3 not told apart) with the fly held in a brass holder, head at 19, 25 or 30 °C; naturalistic light series from a LED, 5 degrees across, at three mean levels.

- [[Nikolaev 2009#^c01|c01]] *observation*. In recordings from intact Oregon-R flies at 25 °C, a photoreceptor depolarises to light pulses.
- [[Nikolaev 2009#^c04|c04]] *observation*. An LMC's voltage response to the dim pulse is larger than its response to the bright pulse, the reverse of the photoreceptor's output.
- [[Nikolaev 2009#^c07|c07]] *observation*. The histamine-receptor mutant ort6 has photoreceptor voltage responses that are larger and faster than those of wild type.
- [[Nikolaev 2009#^c08|c08]] *observation*. The ort6 mutant has LMC voltage responses that are always smaller than wild type for similar stimulation.
- [[Nikolaev 2009#^c10|c10]] *observation*. At the ort6 synapse the most probable gain between photoreceptor and LMC voltage changes little with light intensity.
- [[Nikolaev 2009#^c11|c11]] *observation*. At the ort6 synapse the gain does not change over the 20 seconds of repeated stimulation.
- [[Nikolaev 2009#^c16|c16]] *observation*. The ort6 photoreceptor output follows higher stimulus frequencies than wild type, up to 60 to 70 Hz.
- [[Nikolaev 2009#^c17|c17]] *observation*. The ort6 LMC output represents low frequencies particularly weakly.
- [[Nikolaev 2009#^c18|c18]] *observation*. The ort6 synaptic gain (LMC spectrum over photoreceptor spectrum) is low compared with wild type, and is highest with bright stimulation.
- [[Nikolaev 2009#^c19|c19]] *interpretation*. A slow desensitisation of the postsynaptic histamine receptor is proposed to explain the ort6 result: reduced histamine sensitivity leaves the receptor less able to remove desensitisation.
- [[Nikolaev 2009#^c20|c20]] *interpretation*. Two mechanisms are put forward for the rise of the LMC's input conductance over repeated stimulation: more open histamine receptors on the LMC, or more histamine released from the photoreceptor.
- [[Nikolaev 2009#^c21|c21]] *interpretation*. The results for ort6 and L2-shi are taken to mean that photoreceptor histamine release rises and falls with the voltage at the terminal, and that the adaptation of the LMC is coupled to the rate of release.
- [[Nikolaev 2009#^c22|c22]] *observation*. In L2-shi flies at 19 °C (the permissive temperature) adaptation is the same as in wild type: the spread of photoreceptor voltage narrows, the spread of LMC voltage widens, and the most probable gain increases with time.
- [[Nikolaev 2009#^c23|c23]] *observation*. At 30 °C (the restrictive temperature, L2 feedback reduced) the most probable gain stays practically unchanged over the stimulation, and the spread of photoreceptor and LMC voltages stays the same or narrows slightly.
- [[Nikolaev 2009#^c24|c24]] *measurement*. With L2 feedback reduced (30 °C), the mean voltage of L2-shi photoreceptors, measured in the soma over 1 to 20 s, is 3.0 mV more hyperpolarised than wild type (mean ± SD 0.8 mV, 6 cells).
- [[Nikolaev 2009#^c25|c25]] *measurement*. With L2 feedback reduced (30 °C), L2-shi LMCs are 11.0 mV more depolarised than wild-type LMCs over 1 to 20 s (mean ± SD 0.5 mV, 5 cells).
- [[Nikolaev 2009#^c26|c26]] *interpretation*. The photoreceptor's drop in mean voltage when L2 feedback is reduced is read as showing that L2 feedback onto photoreceptors is excitatory; the LMC's rise is read as less histamine reaching it, since histamine hyperpolarises LMCs.
- [[Nikolaev 2009#^c27|c27]] *interpretation*. With L2 feedback reduced, the mean voltage at the photoreceptor terminal is expected to fall, histamine release to slow, and the high-frequency content of the LMC output to fall, as in dark adaptation.
- [[Nikolaev 2009#^c33|c33]] *definition*. Gain between photoreceptor and LMC is taken as the ratio of the LMC's mean frequency spectrum to the photoreceptor's, for each stimulus presentation or each light level; in the time domain it is read from the slope of the joint probability density of the two voltages.
- [[Nikolaev 2009#^c41|c41]] *interpretation*. Reducing L2 feedback is read as acting on the outputs of both the L1 pathway and the L2 pathway.
- [[Nikolaev 2009#^c42|c42]] *measurement*. The L2 feedback onto photoreceptors boosts the photoreceptor and LMC outputs of wild-type flies by about 15% and about 40% over the first 20 s of naturalistic stimulation.
- [[Nikolaev 2009#^c45|c45]] *interpretation*. A dynamic balance between the light-driven histamine-gated chloride conductance and feedback-mediated synaptic conductances may set the coding strategy of the lamina to the ambient light.
- [[Nikolaev 2009#^c46|c46]] *interpretation*. Weakening the feedforward synapse (ort6) mimics extreme light adaptation, and weakening the L2 feedback (L2-shi at 30 °C) mimics dark adaptation, in the speed of the LMC output.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c04|c04]] *model*. A neuron's release is its voltage rectified at zero, f(x) = max(0, x): a graded output, with no spike.

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c23|c23]] *anatomy*. L1 and L2 are described as non-spiking neurons that receive inhibitory input from the R1 to R6 photoreceptors.
- [[Pang 2024#^c24|c24]] *interpretation*. The authors take a positive response of L1 or L2 (depolarization) to mean increased release of neurotransmitter and a negative response (hyperpolarization) to mean decreased release.
- [[Pang 2024#^c29|c29]] *model*. The model has an effective voltage variable v for L1 or L2 and a feedback variable y: the time constant tau_v times the rate of change of v equals minus v, minus w times y, plus the input; the feedback is a slower, sign-inverted version of the cell's output.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c15|c15]] *observation*. In Krasavietz class 1 and class 2 LNs the firing frequency rose linearly with the injected current and adapted moderately during the pulse.
- [[Seki 2010#^c27|c27]] *interpretation*. The authors suggest that, because every glomerulus is about equally far from the primary neurite, action potentials started there might reach all innervated glomeruli with nearly equal strength.
- [[Seki 2010#^c30|c30]] *interpretation*. The authors suggest that local circuits of tightly connected glomeruli could contribute to lateral inhibition and input integration by subthreshold activity.
- [[Seki 2010#^c31|c31]] *interpretation*. The authors suggest that NP1227 class 1 bursting LNs may enhance input timing and coordinate projection neuron activity, as external tufted cells with periglomerular cells do in the vertebrate olfactory bulb.

### [[Sharkey 2020]]

Drosophila melanogaster, sex not stated, 4 to 12 days after eclosion, flies reared at 22 °C; whole-eye electroretinogram (ERG) near the equator of the eye, wide-field light, flies with only chosen photoreceptor types able to respond (norpA rescue), dark adapted 30 min then 15 min; n = 6 flies per genotype (4 in one).

- [[Sharkey 2020#^c35|c35]] *interpretation*. The sum of the mean responses of all single rescues matches the wild-type ERG response, and the authors conclude that the voltage output of the photoreceptors sums linearly at the level of the retina.
- [[Sharkey 2020#^c39|c39]] *interpretation*. The authors find at the photoreceptor soma no detectable interaction between inner R7 and R8 receptor pairs, no direct enhancement or inhibition, and put the spectral opponency of the first synapse downstream of the soma.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c23|c23]] *model*. Every neuron is treated identically as a spiking neuron; morphology and the dynamics of different receptors are ignored.
- [[Shiu 2024#^c42|c42]] *model*. The model does not include gap junctions, non-spiking neurons, internal state or long-range neuropeptides.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c01|c01]] *interpretation*. T4 and T5 neurons are thought, from whole-cell recordings made at their somata, to transmit by graded potentials and not by spike trains.
- [[Vieira 2026#^c13|c13]] *model*. The window current of Para gives a sustained supralinearity: the voltage deflection of the model T5 neuron to depolarising current exceeds the passive, linear expectation.
- [[Vieira 2026#^c22|c22]] *model*. In the circuit model a presynaptic cell's synaptic conductance is a sigmoid of its membrane potential, g = 1 / (1 + exp(-(Vm - Vt)/k)).
- [[Vieira 2026#^c23|c23]] *model*. The graded synapse of the circuit model has a threshold voltage of -55 mV and a slope of 2 mV.
- [[Vieira 2026#^c35|c35]] *interpretation*. The model T5 neuron does not produce action potentials but uses the window current of axonal Para channels to compute the direction of visual motion.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c01|c01]] *definition*. The presynaptic membrane potential at the photoreceptor synapse is defined as the intracellular potential of the photoreceptor axon, relative to a reference, minus the extracellular potential (the field potential, FP) next to the synapse, relative to the same reference; the same holds for the membrane potential of the postsynaptic LMC.
- [[Weckstrom 2010#^c05|c05]] *measurement*. In the dark the extracellular space of a lamina cartridge is 27.6 mV (SD 3.5, n = 21) hyperpolarized relative to the extracellular space of the retina.
- [[Weckstrom 2010#^c07|c07]] *measurement*. In the dark the potential of the extracellular space is about -30 mV relative to the body cavity.
- [[Weckstrom 2010#^c08|c08]] *measurement*. Light depolarizes the extracellular space of the cartridge, by up to 20 mV.
- [[Weckstrom 2010#^c09|c09]] *measurement*. The FP of a cartridge depolarizes in a graded way with light intensity, to about 20 mV at the highest intensities available; the response contains less noise than recordings from photoreceptors.
- [[Weckstrom 2010#^c10|c10]] *measurement*. The variance of the voltage response over 100 ms at 10^5 photons/s was about 0.1 mV² in recordings from photoreceptor axons and about 0.02 mV² in the FP (n = 4).
- [[Weckstrom 2010#^c11|c11]] *observation*. At high light levels the FP has small rounded transients at the onset of the stimulus.
- [[Weckstrom 2010#^c15|c15]] *measurement*. Subtracting the mean extracellular dark potential of -27.6 mV gives dark transmembrane potentials of -33 mV in the photoreceptor axon terminals, -14 mV in L1 and L2 and -31 mV in L3.
- [[Weckstrom 2010#^c18|c18]] *observation*. The FPs recorded from permeabilized photoreceptor axon terminals, L1, L2 and L3 were essentially identical.
- [[Weckstrom 2010#^c19|c19]] *measurement*. In a bright steady light (background of 10^6 photons/s) the steady-state depolarization of the FP is 10 to 15 mV, and negative contrast steps give larger responses than positive ones.
- [[Weckstrom 2010#^c20|c20]] *observation*. At a low background (10^3 photons/s) the responses of the FP to increments and decrements vary approximately linearly with stimulus contrast.
- [[Weckstrom 2010#^c21|c21]] *measurement*. Against a background of 10^6 photons/s, a 2 ms pulse of contrast -1.0 gives an FP response of -1.7 mV (SD 2.0) and a 2 ms pulse of contrast +1.0 gives +0.70 mV (SD 0.84).
- [[Weckstrom 2010#^c22|c22]] *measurement*. Against a background of 10^6 photons/s, 300 ms contrast steps of -1.0 and +1.0 give FP responses of -13 mV (SD 1.0) and +4.7 mV (SD 0.84).
- [[Weckstrom 2010#^c23|c23]] *measurement*. In the dark-adapted blowfly the maximum FP response to a brief flash is 15 mV (SD 4.1, n = 10) and to a 300 ms pulse 23 mV (SD 3.8, n = 21).
- [[Weckstrom 2010#^c24|c24]] *measurement*. The FP has a characteristically slow rise: its step response to small-intensity pulses rises as a first-order exponential with a time constant of 30 ms (SD 20.1, n = 7); with higher intensity pulses the response is faster and its shape more complicated.
- [[Weckstrom 2010#^c26|c26]] *measurement*. The input resistance of the extracellular space within a lamina cartridge, to the indifferent electrode, is 6.0 ± 0.45 MΩ (n = 10) in the dark-adapted blowfly.
- [[Weckstrom 2010#^c32|c32]] *measurement*. The receptive field of the lamina FP in the dark-adapted eye is about 45 degrees vertically and more than 45 degrees horizontally, while R1-6 photoreceptors have about 1.5 degrees.
- [[Weckstrom 2010#^c34|c34]] *measurement*. A 300 ms light pulse delivered to the dark-adapted photoreceptor depolarizes the presynaptic terminal by more than 20 mV, before the FP is subtracted.
- [[Weckstrom 2010#^c35|c35]] *model*. Subtracting the FP cuts the presynaptic depolarization from the more than 20 mV of the axon record back to about 1.5 mV, which the article calls well within the synapse's previously measured operating range.
- [[Weckstrom 2010#^c36|c36]] *observation*. The FP is slower than the photoreceptor's presynaptic signal and so produces transients when subtracted: the estimated presynaptic transient is not as sharp in the first few milliseconds as the response recorded from an LMC, in the dark-adapted and in the light-adapted cases, at the onsets and offsets of increments and decrements.
- [[Weckstrom 2010#^c37|c37]] *observation*. The photoreceptor axon to LMC synapses are sign inverting: a depolarization of the photoreceptor terminal hyperpolarizes the LMC.
- [[Weckstrom 2010#^c38|c38]] *observation*. The frequency response of the FP is a low-passed version of the frequency response of the photoreceptor soma.
- [[Weckstrom 2010#^c39|c39]] *model*. Subtracting the FP's frequency response from that of the photoreceptor soma gives a predicted presynaptic frequency response with the same high-pass character as the synaptic transfer function under light adaptation, and the high-frequency ends differ.
- [[Weckstrom 2010#^c40|c40]] *interpretation*. Light-adapted, the extracellular potential contributes to whitening at frequencies below about 40 Hz.
- [[Weckstrom 2010#^c41|c41]] *interpretation*. The hyperpolarization of the extracellular space in the dark depolarizes the presynaptic membrane to -30 mV, into the operating range of the L-type Ca²⁺ channels thought to sustain transmitter release, and so promotes tonic synaptic activity.
- [[Weckstrom 2010#^c42|c42]] *interpretation*. Polarization of the extracellular space is said to contribute to the tonic synaptic activity that promotes the high gain, to synaptic range shifting, to spatial and temporal high-pass filtering, and to the intensity-dependent adaptation of high-pass filtering.
- [[Weckstrom 2010#^c43|c43]] *interpretation*. At least 20 mV of the shift of the synaptic characteristic curve by bright background light can be accounted for by the field potential, and the authors think this probably underestimates the contribution.
- [[Weckstrom 2010#^c44|c44]] *observation*. The later decay of the postsynaptic LMC response closely follows the shape of the extracellular potential, though the extracellular potential is not fast enough to form the first few milliseconds of the transients.
- [[Weckstrom 2010#^c45|c45]] *interpretation*. The authors take the close correspondence between the LMC's decay and the extracellular potential as strong evidence that changes in the extracellular potential shape the postsynaptic response by controlling transmitter release.
- [[Weckstrom 2010#^c46|c46]] *interpretation*. The faster mechanisms that form the first few milliseconds of the transients are not identified; candidates are presynaptic and postsynaptic voltage-gated channels, feedback from the amacrine cells, and rapid desensitization of the postsynaptic histamine-gated chloride channels.
- [[Weckstrom 2010#^c47|c47]] *observation*. The time course of the current needed to create the light response of the FP, taken as the first time derivative of the FP, is strikingly similar to that of the synaptic currents recorded from LMCs by single-electrode voltage clamp at the dark resting potential, with some differences.
- [[Weckstrom 2010#^c48|c48]] *interpretation*. The article takes the similarity to indicate that the synaptic chloride conductance of the LMCs, or fast mechanisms tightly coupled to it, makes a significant contribution to the FP.
- [[Weckstrom 2010#^c49|c49]] *interpretation*. The processes that hyperpolarize the lamina extracellular space in the dark are not identified; currents that maintain ionic gradients across glial membranes and electrogenic ion pumps in LMCs could contribute.
- [[Weckstrom 2010#^c51|c51]] *model*. With the measured extracellular resistance of 8 MΩ, about 2.5 nA is needed to generate a 20 mV FP in the light-adapted steady state.
- [[Weckstrom 2010#^c52|c52]] *interpretation*. The current source of the FP is placed in the synaptic zone of the cartridge, inside the crown of photoreceptor axon terminals, and the extracellular potential there is taken to vary little and to represent the presynaptic membrane potential at the site of vesicle release.
- [[Weckstrom 2010#^c53|c53]] *interpretation*. The FP can reset the synaptic operating range, produce response transients, and subtract redundant low frequencies, forming an electrical feedback loop that modifies presynaptic signals without feedback synapses.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c14|c14]] *observation*. All the odours in a chemically diverse test panel evoked similar eLN responses, whatever their structure or the total ORN activity they produced.
- [[Yaksi 2010#^c15|c15]] *observation*. Every eLN recorded was broadly tuned to odours and sensitive to weak ORN input.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c08|c08]] *measurement*. In Mi1, the voltage response to a light flash gets smaller away from medulla layer M1, where most input arrives, but its time course is largely the same in the cell body and in layers M1, M5 and M10.
- [[Yang 2016#^c11|c11]] *model*. The NEURON model of Mi1 has only passive membrane properties, and synaptic input is simulated as current injected into the arbor in layer M1.
- [[Yang 2016#^c14|c14]] *interpretation*. Membrane potential changes spread passively through Mi1, say the authors, who do not exclude a role for active conductances.
- [[Yang 2016#^c16|c16]] *measurement*. The voltage response is larger in the dendrites of Tm1 and Tm2 than in the axon terminals of L2, their presynaptic partner.
- [[Yang 2016#^c17|c17]] *measurement*. The voltage responses of Tm1 and Tm2 peak later and last longer than those of L2.
- [[Yang 2016#^c21|c21]] *measurement*. Between L1 and its postsynaptic cells Mi1 and Tm3 the sign of the voltage response is inverted, so that Mi1 and Tm3 depolarize to light; between L2 and Tm1 and Tm2 it is not.
- [[Yang 2016#^c22|c22]] *measurement*. The voltage responses of Mi1 and Tm3 are larger and slower than those of their presynaptic partner L1.
- [[Yang 2016#^c25|c25]] *interpretation*. Across four synapses (L2 to Tm1 and Tm2, L1 to Mi1 and Tm3), the postsynaptic voltage begins a short time after the presynaptic signal but develops more slowly, as if integrating it.
- [[Yang 2016#^c27|c27]] *interpretation*. The larger voltage signal in the postsynaptic dendrite may carry weak input on to the postsynaptic cell's axon terminal and may matter for low-contrast input, given the poor quantum efficiency of the fly's compound eye.
- [[Yang 2016#^c28|c28]] *interpretation*. Tm1 and Tm2 are thought to be non-spiking; Tm3 and Mi1 are stated not to be spiking neurons, and the voltage in them has the same waveform and kinetics throughout the cell.
- [[Yang 2016#^c29|c29]] *observation*. In Tm3, Mi1 and Tm1 the voltage waveform is similar along the whole cell while the amplitude falls away from the main site of input (layer M1 for Tm3 and Mi1, layer M2 for Tm1), which the authors read as passive spread.
- [[Yang 2016#^c30|c30]] *observation*. In Tm3, calcium responses to a 25 ms light flash in the cell body and layer M5 are much smaller than in layers M1 and M10, though the voltage amplitudes do not predict this.
- [[Yang 2016#^c31|c31]] *observation*. Calcium in any compartment of Tm3, Mi1 and Tm1 could not be predicted from the voltage in that compartment nor from the calcium in other parts of the same cell.
- [[Yang 2016#^c32|c32]] *observation*. In Mi1, the calcium response in layer M10 is biphasic and relatively fast, while in layers M1 and M5 it is monophasic and slower to peak. In Tm3 and Mi1 calcium is slowest in the cell body.
- [[Yang 2016#^c33|c33]] *observation*. In Tm1, calcium responses in all arbors are similar in amplitude and kinetics, like the voltage responses, though cell body responses are slow and small.
- [[Yang 2016#^c34|c34]] *interpretation*. Because calcium is needed for release and all these regions hold presynaptic active zones, the authors suggest that Tm3 and Mi1 could send different signals from different arbors.
- [[Yang 2016#^c37|c37]] *observation*. In L1 and L2, the amplitude of calcium and voltage responses varies largely linearly with contrast.
- [[Yang 2016#^c39|c39]] *measurement*. Tm3 calcium is half-wave rectified: depolarization gives large calcium increases and hyperpolarization minimal decreases, so Tm3 calcium is selective for light.
- [[Yang 2016#^c40|c40]] *observation*. Mi1 shows results similar to Tm3: voltage responds to both and calcium is selective for light.
- [[Yang 2016#^c41|c41]] *measurement*. Tm1 voltage responds strongly to both light and dark, while its calcium responses to decrements are much stronger than to increments.
- [[Yang 2016#^c42|c42]] *observation*. Tm2 shows results similar to Tm1.
- [[Yang 2016#^c43|c43]] *observation*. Controls with another voltage indicator (ASAP1 I67T Q397R), another calcium indicator (GCaMP6m) and a calcium chelator show the rectification is not caused by the indicators; GCaMP6f decreases much more with chelator than with visual stimuli.
- [[Yang 2016#^c44|c44]] *interpretation*. Contrast selectivity arises where voltage becomes calcium in the third-order cells (Mi1, Tm3, Tm1, Tm2), not in the voltage.
- [[Yang 2016#^c47|c47]] *interpretation*. To make both ON and OFF cells depolarize, one pathway needs a sign inversion after the rectifying voltage to calcium step; here it is between L1 and its targets, and the L1 pathway becomes ON selective, the L2 pathway OFF selective.
- [[Yang 2016#^c48|c48]] *interpretation*. The authors suggest that thresholding by voltage-gated calcium channels underlies the half-wave rectification.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c05|c05]] *observation*. LMCs of wild-type flies respond to photoreceptor depolarisation with a graded and phasic (transient) hyperpolarisation.
- [[Zheng 2006#^c09|c09]] *observation*. The size of the wild-type LMC response to light pulses is relatively constant across the intensities tested, while that of ort P306 LMCs grows with brightness and stays smaller.
- [[Zheng 2006#^c20|c20]] *observation*. The difference between wild-type and shibire TS1 photoreceptor responses at 28 °C, taken as the waveform of the feedback, shows very little delay and resembles an inverted LMC response, adding to the rising and decaying phases of the photoreceptor's response.
- [[Zheng 2006#^c21|c21]] *interpretation*. The photoreceptor's more depolarised resting potential and faster voltage responses in wild type than in shibire TS1 at 28 °C are attributed at least partly to excitatory feedback from the lamina's interneurons, active in the dark as well as in light.
- [[Zheng 2006#^c22|c22]] *model*. The model assumes that the feedback from the lamina's interneurons to photoreceptor terminals is fast, depends on voltage and has a maintained, tonic component.
- [[Zheng 2006#^c24|c24]] *model*. The model's sign rule: light depolarises the photoreceptor, the LMCs hyperpolarise because the first (histaminergic) synapses invert the sign, their release falls, and so the excitatory feedback to the photoreceptor terminal falls.
- [[Zheng 2006#^c25|c25]] *model*. The more depolarised the interneurons are, the more transmitter they are taken to release onto the photoreceptor terminals, raising the excitatory conductance there.
- [[Zheng 2006#^c28|c28]] *observation*. The photoreceptor's noise variance follows the LMC potential, peaking when LMCs hyperpolarise the most.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c03|c03]] *observation*. LMCs answer the photoreceptors' depolarisation with graded, phasic hyperpolarisations, which the article puts down to histamine-gated chloride channels.
- [[Zheng 2009#^c13|c13]] *observation*. The synaptic gain from photoreceptor to LMC, read from pairs of simultaneous voltages, is not a single curve: one photoreceptor voltage goes with a range of LMC voltages and one LMC voltage with a range of photoreceptor voltages.
- [[Zheng 2009#^c14|c14]] *observation*. The synaptic gain from photoreceptor to LMC changes with the mean light level, steepest in dim light and lowest in bright light.
- [[Zheng 2009#^c15|c15]] *observation*. The synaptic gain also changes over the seconds after a light level is set: it was estimated as changing continuously over repeated stimulus presentations.
- [[Zheng 2009#^c17|c17]] *observation*. Over repeated presentations the amplitude range of the LMCs' voltage responses increases significantly while the photoreceptors' falls.
- [[Zheng 2009#^c28|c28]] *observation*. With brighter light the LMC output becomes more transient, peaking before the photoreceptor voltage peaks.
- [[Zheng 2009#^c29|c29]] *observation*. The photoreceptor-to-LMC transfer acts as a low-pass filter at the dim level and shifts toward band-pass as the stimulus brightens, by passing higher frequencies.
- [[Zheng 2009#^c41|c41]] *interpretation*. The increase in LMC output is thought to come from a gradual increase in the conductance of the histamine-gated chloride channels of the LMC.
- [[Zheng 2009#^c42|c42]] *interpretation*. Two ways to raise that conductance are named: more open histamine receptors, or a higher probability of histamine release; both are thought to be adjusted by the balance of light-driven and feedback-driven conductances as the photoreceptor voltage moves.
- [[Zheng 2009#^c45|c45]] *interpretation*. Phototransduction compresses the light intensity logarithmically while the photoreceptor-LMC interaction works toward constant contrast response.
- [[Zheng 2009#^c47|c47]] *observation*. The delay at the photoreceptor-to-LMC synapse is under 1 ms, and has no effect on the joint voltage maps.
- [[Zheng 2009#^c48|c48]] *observation*. The Drosophila photoreceptor has a short axon and a somatic membrane of high resistance, so that a recording from the cell body shows echoes of activity at the synaptic terminal.
- [[Zheng 2009#^c50|c50]] *interpretation*. The six photoreceptors R1-R6 and the LMCs sample the same small area of space and form a loop in which information goes forward and back.
