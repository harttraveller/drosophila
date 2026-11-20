---
kind: subject
type: quantity
aliases: [specific membrane capacitance]
---
The charge a neuron's membrane holds for each volt, for the whole cell or for each unit of area.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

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

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c41|c41]] *model*. The membrane capacitance of a model motoneuron is 0.13 nF.
- [[Hurkey 2023#^c56|c56]] *model*. In the model, gap junctions act as an effective extra leak and capacitance, so they change the firing rates of the coupled cells.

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

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c33|c33]] *model*. Model membrane: uniform, passive, with specific membrane resistance 20.8 kΩ cm², specific capacitance 0.8 µF/cm² and axial resistivity 266.1 Ω cm, all taken from whole-cell recordings of DM1 PNs in another study.
- [[Tobin 2017#^c41|c41]] *model*. The conclusions of the models held when the constants of two other recorded PNs from the earlier study were used, apart from a small left to right difference in unitary EPSP with one of them.
