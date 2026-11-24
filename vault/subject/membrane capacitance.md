---
kind: subject
type: quantity
aliases: [specific membrane capacitance]
---
The charge a neuron's membrane holds for each volt, for the whole cell or for each unit of area.

## What the sources say

*2026-11-20, from 8 sources.*

- **No source measured membrane capacitance as a number of its own in a fly neuron.** Every value on this page is a model constant. The one source with recordings (Gouwens 2009) fitted a passive model to whole-cell recordings of antennal lobe projection neurons, and the capacitance is a fitted parameter of that model [[Gouwens 2009#^c03]] [[Gouwens 2009#^c04]]. The other fly values are chosen or copied for models [[Groschner 2022#^c15]] [[Liu 2022#^c25]] [[Tobin 2017#^c33]] [[Kakaria 2017#^c02]] [[Shiu 2024#^c11]] [[Hurkey 2023#^c41]].
- **Specific capacitance (per area), as the sources give it:**

| Source | Value | What it is | Cell type, preparation | Claim |
|---|---|---|---|---|
| Gouwens 2009, Cell 3 | 0.8 μF cm⁻² | fitted | projection neuron, in vivo recording, model fitted in NEURON | [[Gouwens 2009#^c03]] |
| Gouwens 2009, Cells 1 and 2 | 2.6 and 1.5 μF cm⁻² | fitted | two other cells, same morphology | [[Gouwens 2009#^c04]] |
| Gouwens 2009, tuft of 511, 1,023, 2,047 branches | 0.80, 0.79, 0.61 μF cm⁻² | fitted | Cell 3 model with a larger tuft | [[Gouwens 2009#^c06]] |
| Tobin 2017 | 0.8 μF/cm² | taken from Gouwens 2009 (DM1 projection neurons) | DM6 projection neurons, models on an EM reconstruction | [[Tobin 2017#^c33]] |
| Liu 2022 | 0.6 μF/cm² | fitted, one value for every neuron | lateral horn neurons, brain explant, models | [[Liu 2022#^c25]] |
| Groschner 2022 | 1 μF cm⁻² | assumed | T4 neuron, passive models | [[Groschner 2022#^c15]] |
| Shiu 2024 | 2 μF cm⁻² | set | whole-brain integrate-and-fire model | [[Shiu 2024#^c11]] |
| Kakaria 2017 | 0.002 μF on 10^-3 cm^2, so 2 μF cm⁻² (our arithmetic) | set | 60-neuron central complex model | [[Kakaria 2017#^c02]] |

- **Whole-cell capacitance** is given by two models: 0.13 nF for a flight motoneuron in a single-compartment model [[Hurkey 2023#^c41]], and 250 pF in a model of macaque cortex, which is not the fly [[Schuecker 2017#^c06]].
- **Where they agree.** The fitted or assumed per-area values lie between 0.6 and 2.6 μF cm⁻², and most cluster near 1 [[Gouwens 2009#^c03]] [[Gouwens 2009#^c04]] [[Liu 2022#^c25]] [[Groschner 2022#^c15]] [[Shiu 2024#^c11]].
- **Where they differ, and by what.** The fits to three cells of one type gave 0.8, 1.5 and 2.6 μF cm⁻², and all were called physiologically realistic [[Gouwens 2009#^c04]] [[Gouwens 2009#^c05]]. Tuft size in the model moved the fitted value from 0.80 to 0.61 μF cm⁻² [[Gouwens 2009#^c06]]. The value also depends on the other two constants: resistance, capacitance and intracellular resistivity can trade off against each other, so the time constant and electrotonic distances are better determined than the three raw values [[Gouwens 2009#^c09]]. The spread between models is therefore partly a spread in fits and not necessarily in membranes.
- **What models assume.** Liu 2022 holds the constants uniform within and between neurons, so cells differ only in size and shape [[Liu 2022#^c27]]. Kakaria 2017 and Shiu 2024 give every neuron one value [[Kakaria 2017#^c02]] [[Shiu 2024#^c11]]. Tobin 2017 reused DM1 values for DM6 neurons, and its conclusions held with the constants of two other recorded cells, apart from a small left to right difference in one unitary EPSP [[Tobin 2017#^c33]] [[Tobin 2017#^c41]].
- **Neglected in one model.** Groschner 2022 left capacitance out of its single-compartment model of T4 because the neuron is electrically compact, and put 1 μF cm⁻² in its compartment model [[Groschner 2022#^c11]] [[Groschner 2022#^c15]].
- **Gap junctions.** In the Hurkey 2023 model, gap junctions act as an effective extra leak and capacitance, so coupling changes firing rates [[Hurkey 2023#^c56]]. This is a model result, not a measurement.
- **Not settled by these.** No source gives the capacitance of one named cell type from a direct measurement, nor any value for a neuron outside the antennal lobe, optic lobe, lateral horn and flight motor circuits. No source tests whether the capacitance differs between cell types.
- **For the model's assumption of one set of constants for every neuron.** Several fly models do the same with one capacitance [[Liu 2022#^c27]] [[Kakaria 2017#^c02]] [[Shiu 2024#^c11]]. These are other models' assumptions and are not evidence that cells are alike.
- **Against it.** Fits to three cells of one type gave different values [[Gouwens 2009#^c04]] [[Gouwens 2009#^c05]], so the constants are not known to be the same even within a type. Because the constants trade off, the time constant is the better-determined quantity [[Gouwens 2009#^c09]].

## In the project

- The model has none of its own: only the product with the resistance appears, as the time constant ([model.rs:71](../../crates/drosophila-core/src/kernel/model.rs#L71) `tau_membrane: 20.0,`).
- [[limitations#^B1|limitation B1]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c11|c11]] *model*. All neurons have the same membrane capacitance and leak conductance, giving a membrane time constant of 40 ms for a cell cut off from all synaptic input.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c18|c18]] *measurement*. Membrane capacitance of wild-type R1-R6 photoreceptors in dissociated ommatidia is 53.5 ± 4.2 pF (8 cells); the mutant's is 46.9 ± 5.5 pF.
- [[Dau 2016#^c45|c45]] *anatomy*. The photoreceptors' R1-R6 rhabdomere cross-section is 2.87 ± 0.13 μm² in wild type (18 cells, 3 flies); the mutant's is 28.6% smaller.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c03|c03]] *model*. A model projection neuron fitted to one cell (Cell 3) has a specific membrane resistance of 20.8 kΩ cm², a specific membrane capacitance of 0.8 μF cm⁻² and an intracellular resistivity of 266.1 Ω cm.
- [[Gouwens 2009#^c04|c04]] *model*. Two other cells fitted with the same morphology gave a specific membrane resistance of 8.3 and 20.4 kΩ cm², a specific membrane capacitance of 2.6 and 1.5 μF cm⁻², and an intracellular resistivity of 163.9 and 102.5 Ω cm (Cells 1 and 2).
- [[Gouwens 2009#^c05|c05]] *observation*. The fits to three cells of one type converged to somewhat different values and gave somewhat different electrotonic structures, though all fitted parameters were in a physiologically realistic range.
- [[Gouwens 2009#^c06|c06]] *model*. Enlarging the model's dendritic tuft (511, 1,023 or 2,047 branches) raised the fitted specific membrane resistance (19.2, 20.8, 26.4 kΩ cm²), lowered the capacitance (0.80, 0.79, 0.61 μF cm⁻²) and raised the intracellular resistivity (224, 266, 311 Ω cm), with little effect on the overall electrotonic structure.
- [[Gouwens 2009#^c09|c09]] *interpretation*. Values of specific membrane resistance, capacitance and intracellular resistivity can trade off against each other to give the same time constant and electrotonic distances, which are therefore better determined than the three raw values.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c11|c11]] *model*. The T4 neuron's electrically compact shape led the authors to neglect its membrane capacitance in the single-compartment model.
- [[Groschner 2022#^c15|c15]] *model*. The same model assumed a specific membrane capacitance of 1 µF cm⁻².

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c27|c27]] *model*. The model's membrane capacitance is fixed at 1 μF/cm².

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c41|c41]] *model*. The membrane capacitance of a model motoneuron is 0.13 nF.
- [[Hurkey 2023#^c56|c56]] *model*. In the model, gap junctions act as an effective extra leak and capacitance, so they change the firing rates of the coupled cells.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c40|c40]] *measurement*. The mean membrane capacitance of the photoreceptor is 52 ± 18 pF (n = 4), from the dark input resistance and time constant.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c02|c02]] *model*. Every model neuron has a membrane capacitance of 0.002 μF, taken from a surface area of 10^-3 cm^2.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c25|c25]] *model*. The fitted specific membrane capacitance of the model LHNs is 0.6 μF/cm², one value for every neuron.
- [[Liu 2022#^c27|c27]] *model*. The biophysical constants are assumed uniform within and between neurons; whole-cell properties vary only through size and shape.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c06|c06]] *model*. The membrane capacity is 250 pF.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c11|c11]] *model*. The membrane capacitance is set to 2 uF per cm2.

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c25|c25]] *model*. The model's overall membrane capacitance, cell body and rhabdomere together, is 62.8 pF.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c33|c33]] *model*. Model membrane: uniform, passive, with specific membrane resistance 20.8 kΩ cm², specific capacitance 0.8 µF/cm² and axial resistivity 266.1 Ω cm, all taken from whole-cell recordings of DM1 PNs in another study.
- [[Tobin 2017#^c41|c41]] *model*. The conclusions of the models held when the constants of two other recorded PNs from the earlier study were used, apart from a small left to right difference in unitary EPSP with one of them.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c37|c37]] *model*. The model's passive membrane is a specific membrane resistance of 20 kΩ·cm², an axial resistivity of 250 Ω·cm and a specific capacitance of 1 µF/cm², taken as standard for invertebrate neurons and consistent with input resistance measured in T4 neurons.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c29|c29]] *measurement*. The apparent capacitance of the extracellular space within a cartridge, found by dividing the time constants by the mean input resistances, is 0.71 nF in the dark-adapted and 0.51 nF in the light-adapted blowfly.
- [[Weckstrom 2010#^c50|c50]] *interpretation*. The increase of the cartridge's electrical isolation with light, together with the fall of its apparent capacitance from 0.7 to 0.5 nF, is taken to mean that the barrier membrane loses conductance and effective area; the barrier is thought to be the glial cells, since photoreceptor and LMC axons lower their resistance in light.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c12|c12]] *model*. The Mi1 model uses a specific membrane capacitance of 1 μF/cm2, and sweeps the axial resistance from 40 to 420 Ω cm and the specific membrane resistance from 1 to 21 kΩ cm2.
