---
kind: subject
type: quantity
---
How much a neuron's voltage changes for a given steady current.

## What the sources say

*2026-11-20, from 11 sources.*

- **What was measured in the fly.** Five whole-cell, in vivo recordings give an input resistance at the soma, all in adult females. They span about 150 MΩ to about 5 GΩ, a factor of about 35 (our arithmetic). The table lists them.
- **Different cell types differ widely, and so do cells of one kind.** The three tibia flexor motor neurons span 150 to 700 MΩ ([[Azevedo 2020#^c06]]). The authors conclude a systematic link between anatomy, input resistance, resting potential and spontaneous rate ([[Azevedo 2020#^c32]]); that is their conclusion from a few cells. Among octopaminergic descending neurons, those with smaller cell bodies typically had 1 to 1.5 GΩ and the others lower ([[Babski 2024#^c21]]).
- **Methods differ.** Azevedo used a −5 pA step ([[Azevedo 2020#^c06]]). Groschner used 1 s steps of hyperpolarising current from −10 pA in 2 pA steps, with linear fits ([[Groschner 2022#^c12]]). Gouwens measured with the antennae removed ([[Gouwens 2009#^c01]]). Babski's range is an inclusion criterion (400 MΩ to 1.5 GΩ), so it is chosen and gives no mean ([[Babski 2024#^c21]]).

| Cell type | Input resistance | Preparation | Claim |
|---|---|---|---|
| Tibia flexor motor neuron, fast | 150 MΩ | in vivo, front-leg nerve cord, not moving | [[Azevedo 2020#^c06]] |
| Tibia flexor motor neuron, intermediate | 300 MΩ | same | [[Azevedo 2020#^c06]] |
| Tibia flexor motor neuron, slow | 700 MΩ | same | [[Azevedo 2020#^c06]] |
| One other flexor motor neuron (one cell) | 486 MΩ | same | [[Azevedo 2020#^c29]] |
| Antennal lobe projection neurons (mostly DM1) | 598.0 ± 69.3 MΩ (mean ± s.e.m., n = 14) | in vivo, antennae removed | [[Gouwens 2009#^c01]] |
| Octopaminergic descending neurons | 400 MΩ to 1.5 GΩ (accepted range) | in vivo, head-fixed | [[Babski 2024#^c21]] |
| T4 neuron, wild type, dark | 5.28 ± 0.12 GΩ (mean ± s.e.m.) | in vivo, 21 to 23 °C | [[Groschner 2022#^c05]] |
| T4 neuron, GluClα silenced, dark | 6.70 ± 0.16 GΩ | same | [[Groschner 2022#^c05]] |

- **Input resistance is not fixed in one cell.** In T4 a glutamate puff on the dendrites lowered it by 25.27%, fully reversible, and repeated puffs switched the cell between high and low ([[Groschner 2022#^c02]]). With GluClα silenced the baseline already equalled the peaks of wild-type cells ([[Groschner 2022#^c28]]). Before a preferred-direction ON edge it rose to about 147% of its initial value, and under all other conditions tested it showed, if anything, a dip ([[Groschner 2022#^c27]]). Over a whole recording it changed little (0.28 ± 0.56 GΩ, 30 cells; [[Groschner 2022#^c06]]). In Azevedo's slow motor neurons, the authors suppose, large synaptic conductances during prolonged flexion lowered it ([[Azevedo 2020#^c21]]); this is a supposition, not a measurement.
- **Recording artefacts bear on it.** In small neurons the seal conductance of a whole-cell recording can depolarise the cell, so a hyperpolarising current was often injected ([[Liu 2015#^c05]]). An equivalent-circuit model predicts a depolarisation of several millivolts that depends on input resistance, seal resistance and ongoing synaptic current ([[Gouwens 2009#^c19]]). Seal resistance was 10.1 ± 1.6 GΩ in that study (n = 13; [[Gouwens 2009#^c02]]).
- **What models assume.** The models set membrane resistance in different ways.
  - Specific (per area) membrane resistance, fitted: 20.8 kΩ cm² for one projection neuron, 8.3 and 20.4 for two others ([[Gouwens 2009#^c03]], [[Gouwens 2009#^c04]]); it rose with a larger model tuft, 19.2 to 26.4 ([[Gouwens 2009#^c06]]). Tobin reused 20.8 for all neurons of a glomerulus ([[Tobin 2017#^c33]]) and found the result held with two other recorded cells' constants ([[Tobin 2017#^c41]]). Liu 2022 fitted 17.2 kΩ cm², one value for every lateral horn neuron ([[Liu 2022#^c24]], [[Liu 2022#^c27]]). Groschner assumed 28 kΩ cm² for T4 ([[Groschner 2022#^c14]]), and varying it over a plausible range had negligible effect ([[Groschner 2022#^c16]]).
  - With one specific resistance everywhere, whole-cell input resistance comes from size and shape alone ([[Liu 2022#^c19]], [[Liu 2022#^c27]]). An arbor's local input gain was almost completely predicted by its membrane resistance (r² = 0.87; [[Liu 2022#^c34]]). In Tobin's models right projection neurons had a lower dendritic input resistance than left ([[Tobin 2017#^c25]]).
  - Whole-cell values in network models: 10 MΩ for every neuron in the central complex model ([[Kakaria 2017#^c04]]); "1" (units not given here) in Pospisil's toy conductance model ([[Pospisil 2024#^c16]]). Shiu set 10 kΩ cm², a specific resistance ([[Shiu 2024#^c09]]). Hurkey's single motoneuron model has a leak conductance of 0.008624 µS ([[Hurkey 2023#^c42]]), about 116 MΩ (our arithmetic).
  - Hurkey's model says gap junctions act as an extra leak ([[Hurkey 2023#^c56]]).
- **Not settled by these.** No source measured input resistance for most cell types, and none in the central brain beyond projection neurons and the descending neurons above. Tobin's cells were not recorded ([[Tobin 2017#^c25]]). Liu 2022 gives arbor values only by figure axes. The sources do not say whether one input resistance per cell type is enough, given the swings in T4. Several recordings give no temperature (Azevedo, Babski, Gouwens).

**Against the model's assumption of identical constants.** Measured input resistances differ by about a factor of 35 between cell types ([[Azevedo 2020#^c06]], [[Groschner 2022#^c05]]), and 4.7-fold among three motor neurons of one muscle (our arithmetic from [[Azevedo 2020#^c06]]). A fixed 20 ms time constant with one weight for all cells does not follow from these; the sources that fit models use one specific membrane resistance and let size set the rest ([[Liu 2022#^c27]]).

**Against a fixed, ongoing-activity-free neuron.** T4 input resistance changes with stimulus and with glutamate ([[Groschner 2022#^c02]], [[Groschner 2022#^c27]]). This bears on Q031: glutamate acting through GluClα lowers T4 input resistance, which is a shunt, an inhibitory effect ([[Groschner 2022#^c02]], [[Groschner 2022#^c05]]), in one cell type.

**For it.** The same specific membrane resistance (about 17 to 21 kΩ cm²) was fitted by two studies in different cell types ([[Gouwens 2009#^c03]], [[Liu 2022#^c24]]), and one value per neuron gave good fits in lateral horn neurons ([[Liu 2022#^c23]]). That supports uniform constants in a passive model, not in a spiking one.

## In the project

- The model has none: a neuron is a point with a voltage and a time constant, and a contact moves the voltage by a fixed amount whatever the cell's size ([model.rs:75](../../crates/drosophila-core/src/kernel/model.rs#L75) `weight: 0.275,`).
- [[limitations#^B1|limitation B1]], [[limitations#^B3|limitation B3]], [[limitations#^B4|limitation B4]]; hypothesis H6 of [[saturation]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c02|c02]] *definition*. The intrinsic properties of the three motor neurons (resting potential, spontaneous firing rate, input resistance) were calculated from periods when the fly was not moving.
- [[Azevedo 2020#^c06|c06]] *measurement*. Input resistance, from the response to a small hyperpolarising current of −5 pA before each trial, is 150 MΩ for the fast, 300 MΩ for the intermediate and 700 MΩ for the slow tibia flexor motor neuron.
- [[Azevedo 2020#^c08|c08]] *interpretation*. The authors attribute the failure of current to fire the fast and intermediate neurons to intrinsic features that electrically isolate the cell body from the spike initiation zone.
- [[Azevedo 2020#^c21|c21]] *interpretation*. Prolonged self-generated flexion could depolarise slow motor neurons enough to make spikes hard to detect, which the authors suppose is from large synaptic conductances that lowered input resistance.
- [[Azevedo 2020#^c29|c29]] *measurement*. Other flexor motor neurons, one example each, rested at −55 mV and did not spike at rest; at about −53 mV with a spontaneous rate of 12 Hz; at about −51 mV with 28 Hz and an input resistance of 486 MΩ.
- [[Azevedo 2020#^c30|c30]] *observation*. The other tibia flexor neurons recorded had no more extreme properties than the fast and the slow neurons shown, and showed the same relation of morphology, intrinsic properties and force.
- [[Azevedo 2020#^c32|c32]] *interpretation*. The authors conclude that a systematic relationship holds between a motor neuron's anatomy, input resistance, resting potential and spontaneous firing rate.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c21|c21]] *measurement*. Cells were accepted only if their input resistance was between 400 MΩ and 1.5 GΩ; octopaminergic descending neurons with smaller cell bodies typically had 1 to 1.5 GΩ, the others lower.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c16|c16]] *definition*. The membrane input resistance of a dark-adapted R1-R6 photoreceptor is taken from the most hyperpolarised voltage evoked by a -0.04 nA current step, as voltage over current.
- [[Dau 2016#^c17|c17]] *measurement*. Input resistance of wild-type dark-adapted R1-R6 photoreceptors is 159 ± 17.8 MΩ (4 cells), in vivo; the mutant's is 170.5 ± 40.4 MΩ.
- [[Dau 2016#^c20|c20]] *observation*. Voltage responses of dark-adapted photoreceptors to injected current steps (±0.04 to ±0.3 nA) were indistinguishable between wild type and the mutant, and the voltage-gated potassium currents were similar.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c30|c30]] *interpretation*. Closing the chloride channels when Mi9's inhibition is released raises T4's input resistance and so is said to amplify a following excitatory input from Mi1 and Tm3, a mechanism a modelling study (Borst 2018) found able to account for preferred direction enhancement in T4.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c01|c01]] *measurement*. Antennal lobe projection neurons have an input resistance of 598.0 ± 69.3 MΩ (mean ± s.e.m., n = 14 cells, whole-cell, antennae removed).
- [[Gouwens 2009#^c02|c02]] *measurement*. The resistance of the seal between pipette and membrane was 10.1 ± 1.6 GΩ (n = 13 cells).
- [[Gouwens 2009#^c03|c03]] *model*. A model projection neuron fitted to one cell (Cell 3) has a specific membrane resistance of 20.8 kΩ cm², a specific membrane capacitance of 0.8 μF cm⁻² and an intracellular resistivity of 266.1 Ω cm.
- [[Gouwens 2009#^c04|c04]] *model*. Two other cells fitted with the same morphology gave a specific membrane resistance of 8.3 and 20.4 kΩ cm², a specific membrane capacitance of 2.6 and 1.5 μF cm⁻², and an intracellular resistivity of 163.9 and 102.5 Ω cm (Cells 1 and 2).
- [[Gouwens 2009#^c06|c06]] *model*. Enlarging the model's dendritic tuft (511, 1,023 or 2,047 branches) raised the fitted specific membrane resistance (19.2, 20.8, 26.4 kΩ cm²), lowered the capacitance (0.80, 0.79, 0.61 μF cm⁻²) and raised the intracellular resistivity (224, 266, 311 Ω cm), with little effect on the overall electrotonic structure.
- [[Gouwens 2009#^c19|c19]] *model*. An equivalent-circuit model predicts that going from cell-attached to whole-cell recording depolarizes a projection neuron by several millivolts through the seal conductance, by an amount that depends on the input resistance, the seal resistance and the ongoing synaptic current.
- [[Gouwens 2009#^c28|c28]] *model*. In the model, a voltage step at the soma falls to about 40 to 70% of its size at the predicted spike initiation zone, and the dendritic tuft sees 50 to 80% of it.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c02|c02]] *measurement*. The same glutamate puff lowered the input resistance of T4 by 25.27%, fully reversible, and repeated puffs switched the cell between high and low resistance.
- [[Groschner 2022#^c05|c05]] *measurement*. In the dark, silencing GluClα in T4 raised the input resistance from 5.28 ± 0.12 GΩ to 6.70 ± 0.16 GΩ (mean ± s.e.m.).
    - supports [[Groschner 2022#^c04]]
    - supported by [[Groschner 2022#^c28]]
- [[Groschner 2022#^c06|c06]] *measurement*. The input resistance of T4 changes little over a recording: between the start and the end of a session it differed by 0.28 ± 0.56 GΩ (mean ± s.e.m., 30 cells, P = 0.6143).
- [[Groschner 2022#^c12|c12]] *definition*. Input resistance was calculated from linear fits to the steady-state voltage change caused by 1 s steps of hyperpolarising current, in 2 pA steps starting at −10 pA.
- [[Groschner 2022#^c13|c13]] *model*. The compartmental model of one T4 neuron, built on an electron-microscopy reconstruction with 2,012 compartments, assumed an axial resistivity of 150 Ω cm.
- [[Groschner 2022#^c14|c14]] *model*. The same model assumed a membrane resistance of 28 kΩ cm².
- [[Groschner 2022#^c16|c16]] *model*. Varying the axial resistivity and the membrane resistance over a biophysically plausible range had negligible effects on the output of the compartmental model.
- [[Groschner 2022#^c27|c27]] *measurement*. In T4 the input resistance reached a distinct peak, about 147% of the initial resistance, shortly before the depolarisation caused by an ON edge moving in the preferred direction; under all other conditions tested it showed, if anything, a dip.
    - supports [[Groschner 2022#^c07]]
- [[Groschner 2022#^c28|c28]] *measurement*. With GluClα silenced, the baseline input resistance of T4 was already equal to the peak values reached by wild-type cells.
    - supports [[Groschner 2022#^c05]]

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c42|c42]] *model*. The leak conductance of a model motoneuron is 0.008624 µS, and its leak reversal potential is -60 mV.
- [[Hurkey 2023#^c50|c50]] *model*. In the model the coupling coefficient of a pair at hyperpolarized voltage is g_gap / (g_gap + g_L); in the simulated measurement it is the voltage change of the coupled cell over that of the uncoupled one.
- [[Hurkey 2023#^c56|c56]] *model*. In the model, gap junctions act as an effective extra leak and capacitance, so they change the firing rates of the coupled cells.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c39|c39]] *measurement*. The input resistance of the photoreceptor is 700 ± 540 MΩ in the dark (n = 9) and 320 ± 100 MΩ when fully light-adapted (n = 4), depolarised 25 to 40 mV; between cells in the dark it ranges from 300 to 1,200 MΩ.
- [[Juusola 2001#^c43|c43]] *observation*. The membrane has strong time-dependent outward rectification starting near the resting potential: depolarising current pulses give square-wave-like responses that peak and fall back to a lower plateau, while hyperpolarising pulses give slower, nearly passive RC responses.
- [[Juusola 2001#^c44|c44]] *observation*. As the mean light rises, the membrane impedance falls, extends to higher frequencies and lags the stimulus less, owing to more open light- and voltage-sensitive channels; the same current thus gives a smaller voltage.
- [[Juusola 2001#^c45|c45]] *measurement*. The membrane turns injected Gaussian current into voltage linearly: coherence is between 0.84 and 0.9999, lowest below 5 Hz.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c04|c04]] *model*. Every model neuron has a membrane resistance of 10 MΩ.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c05|c05]] *observation*. In small neurons the seal conductance of a whole-cell recording can depolarise the cell a little, so a constant hyperpolarising current was often injected to bring the cell back to its native resting potential.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c19|c19]] *model*. The size of the receiving cell enters the prediction: a uEPSP is taken as the product of conductance, driving force and membrane resistance, driving force is taken as constant, and surface area as inversely proportional to membrane resistance.
- [[Liu 2022#^c23|c23]] *interpretation*. Differences in uEPSP amplitude between connections onto different arbors can be explained by passive filtering from morphology, needing neither active conductances nor cell-type specific passive properties.
- [[Liu 2022#^c24|c24]] *model*. The fitted specific membrane resistance of the model LHNs is 17.2 kΩ cm², one value for every neuron.
- [[Liu 2022#^c26|c26]] *model*. The fitted specific axial resistivity of the multi-compartment models is 350 Ω cm, one value for every neuron.
- [[Liu 2022#^c27|c27]] *model*. The biophysical constants are assumed uniform within and between neurons; whole-cell properties vary only through size and shape.
- [[Liu 2022#^c34|c34]] *model*. Local input gain of an arbor (mean mEPSP amplitude at its first branch point) is larger in axon arbors than in dendrite arbors, and almost completely predicted by the arbor's membrane resistance (r² = 0.87).

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c16|c16]] *model*. A toy conductance model with fixed membrane time constant 10 ms and membrane resistance 1 was used to say what the linear estimate converges to.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c08|c08]] *definition*. Threshold, input resistance and the other spike measures were defined as follows: threshold is the mean potential of the trace in which a spike is first induced, and input resistance is the slope of the linear part of the current-voltage plot around -50 mV.
- [[Seki 2010#^c13|c13]] *measurement*. Input resistance of the four classes is 0.74 to 1.24 GΩ (means), without a difference between classes.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c09|c09]] *model*. The membrane resistance is set to 10 kOhm cm2.

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c26|c26]] *observation*. The membrane's voltage responses to current pulses in the dark are simulated by the Hodgkin-Huxley model and compared with in vivo intracellular recordings.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c25|c25]] *model*. Right PNs (two a side) had longer dendrites, a lower dendritic input resistance and larger attenuation of a miniature EPSP from synapse to cell body than left PNs (three a side).
- [[Tobin 2017#^c26|c26]] *model*. In the models a miniature EPSP at the soma was much smaller for the right PNs than for the left, but the unitary EPSP was almost the same on both sides, because the right PNs had more synapses a connection.
- [[Tobin 2017#^c33|c33]] *model*. Model membrane: uniform, passive, with specific membrane resistance 20.8 kΩ cm², specific capacitance 0.8 µF/cm² and axial resistivity 266.1 Ω cm, all taken from whole-cell recordings of DM1 PNs in another study.
- [[Tobin 2017#^c41|c41]] *model*. The conclusions of the models held when the constants of two other recorded PNs from the earlier study were used, apart from a small left to right difference in unitary EPSP with one of them.
- [[Tobin 2017#^c42|c42]] *interpretation*. The current-voltage relationships of PNs are said to be fairly linear in the earlier study, so a passive model is taken as a first approximation; whether PN dendrites have voltage-gated conductances is not known.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c37|c37]] *model*. The model's passive membrane is a specific membrane resistance of 20 kΩ·cm², an axial resistivity of 250 Ω·cm and a specific capacitance of 1 µF/cm², taken as standard for invertebrate neurons and consistent with input resistance measured in T4 neurons.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c16|c16]] *measurement*. Permeabilizing a photoreceptor soma in the retina depolarizes it from an initial resting potential of about -55 mV to zero relative to the reference in the retinal extracellular space, and its input resistance falls from over 25 MΩ to 1 to 2 MΩ.
- [[Weckstrom 2010#^c25|c25]] *measurement*. In the extracellular space of the retina the input resistance to an indifferent electrode in the hemolymph is 1.5 MΩ (SD 0.79, n = 5) regardless of the mean illumination.
- [[Weckstrom 2010#^c26|c26]] *measurement*. The input resistance of the extracellular space within a lamina cartridge, to the indifferent electrode, is 6.0 ± 0.45 MΩ (n = 10) in the dark-adapted blowfly.
- [[Weckstrom 2010#^c27|c27]] *measurement*. The input resistance of the extracellular space within a lamina cartridge, to the indifferent electrode, is 7.8 ± 0.78 MΩ (n = 6) in the light-adapted blowfly (10^6 photons/s), more than in the dark.
- [[Weckstrom 2010#^c50|c50]] *interpretation*. The increase of the cartridge's electrical isolation with light, together with the fall of its apparent capacitance from 0.7 to 0.5 nF, is taken to mean that the barrier membrane loses conductance and effective area; the barrier is thought to be the glial cells, since photoreceptor and LMC axons lower their resistance in light.
- [[Weckstrom 2010#^c51|c51]] *model*. With the measured extracellular resistance of 8 MΩ, about 2.5 nA is needed to generate a 20 mV FP in the light-adapted steady state.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c71|c71]] *measurement*. The shakB2 mutation significantly raised PN input resistance in PNs that normally receive relatively strong lateral excitation (VC1 and VC2) and not in DA1 and DM1.
- [[Yaksi 2010#^c72|c72]] *observation*. The shakB2 mutation did not increase the spiking responses of VC1 PNs to their direct ORN input, although PN input resistance rose.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c07|c07]] *anatomy*. Mi1 is about 50 μm long, its main neurite 200 to 300 nm across and its arbors made of many processes of 200 nm or less.
- [[Yang 2016#^c12|c12]] *model*. The Mi1 model uses a specific membrane capacitance of 1 μF/cm2, and sweeps the axial resistance from 40 to 420 Ω cm and the specific membrane resistance from 1 to 21 kΩ cm2.
- [[Yang 2016#^c13|c13]] *model*. In the Mi1 model, a range of axial and membrane resistances predicts the measured decay of amplitude from layer M1 to layers M5 and M10 at once.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c13|c13]] *observation*. In vivo, dark-adapted wild-type and ort P306 photoreceptors have similar resting potentials and similar membrane impedances, the impedance being read from the voltage to a -0.01 nA step.
- [[Zheng 2006#^c14|c14]] *measurement*. The peak membrane impedance of photoreceptors is typically over 100 MΩ at 20 °C, and warming to 30 °C more than halves it.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c43|c43]] *interpretation*. A voltage-dependent change in the LMC membrane impedance is thought an unlikely explanation of the adaptation.
- [[Zheng 2009#^c48|c48]] *observation*. The Drosophila photoreceptor has a short axon and a somatic membrane of high resistance, so that a recording from the cell body shows echoes of activity at the synaptic terminal.
