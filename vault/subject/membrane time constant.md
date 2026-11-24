---
kind: subject
type: quantity
---
How fast a neuron's membrane voltage relaxes after a small input: its resistance times its capacitance.

## What the sources say

*2026-11-20, from 17 sources.*

No source in this set measured a membrane time constant in a fly neuron and printed it. The only fly measurement is one study of antennal lobe projection neurons, and it gives resistance and capacitance per area, not a time constant. Everything else is a model's setting.

- **Measured in the fly (one cell type, one study).** In adult female antennal lobe projection neurons (mostly glomerulus DM1), in vivo whole-cell recording, a passive compartmental model was fitted to each cell's responses to small current pulses. It gave one uniform specific membrane resistance and capacitance per cell ([[Gouwens 2009#^c03]], [[Gouwens 2009#^c04]], [[Gouwens 2009#^c07]]). The paper prints no time constant. Resistance times capacitance gives 16.6, 21.6 and 30.6 ms for the three cells (our arithmetic). That is a spread of about two-fold among cells of one type ([[Gouwens 2009#^c05]]).
- **The raw values trade off.** The three fitted values can trade against each other and give the same time constant, so the time constant and electrotonic distances are better determined than the raw values ([[Gouwens 2009#^c09]]). Enlarging the model's synthetic dendritic tuft moved resistance and capacitance in opposite ways and left the electrotonic structure little changed ([[Gouwens 2009#^c06]]). The model assumes no voltage-gated amplification on the way to the soma, and the authors say they cannot rule it out ([[Gouwens 2009#^c40]]).
- **Other fly values are assumptions inside models.** A T4 model assumed a membrane resistance of 28 kΩ cm² ([[Groschner 2022#^c14]]). The model of the DM6 projection neurons reused the DM1 values from the study above ([[Tobin 2017#^c33]]). A lateral horn neuron model used 0.6 μF/cm² ([[Liu 2022#^c25]]). A flight motoneuron model gave a leak conductance of 0.008624 µS and a leak reversal of -60 mV ([[Hurkey 2023#^c42]]). A central complex model gave every neuron 10 MΩ membrane resistance ([[Kakaria 2017#^c04]]). None of these claims states a time constant.
- **Where the time constant is neglected.** For T4 neurons, which are electrically compact, the single-compartment model dropped capacitance and computed voltage as a conductance-weighted mean of reversal potentials, because capacitive currents and their time constants were short compared with the steady-state and synaptic currents ([[Groschner 2022#^c11]], [[Groschner 2022#^c17]]). Varying axial and membrane resistance over a plausible range changed the compartmental model's output little ([[Groschner 2022#^c16]]).

### Values set in network models

| Source | Value | Of what | Kind of model | Claim |
|---|---|---|---|---|
| An 2026 | 20 ms | every neuron, FlyWire female brain | leaky integrate-and-fire | [[An 2026#^c03]] |
| FPGAFly 2026 | 20 ms | every neuron, MaleCNS | fixed-point leaky integrate-and-fire | [[FPGAFly 2026#^c03]] |
| Minnick 2026 | 20 ms | every neuron, BANC | leaky integrate-and-fire, Shiu parameters | [[Minnick 2026#^c03]] |
| Schuecker 2017 | 10 ms | every neuron, macaque visual cortex (not the fly) | leaky integrate-and-fire | [[Schuecker 2017#^c03]] |
| Pospisil 2024 | 0.5 ms | simulated circuits, tuned by hand | rate model | [[Pospisil 2024#^c12]] |
| Pospisil 2024 | 10 ms | toy conductance model | conductance model | [[Pospisil 2024#^c16]] |
| Ozdil 2026 | 30 ms start, kept 0 to 150 ms | each neuron, trained | leaky integrator | [[Ozdil 2026#^c06]] |
| Lappalainen 2024 | 50 ms start, trained | each cell type, optic lobe | non-spiking, threshold-linear | [[Lappalainen 2024#^c19]] |
| Maesani 2015 | allowed 0.05 to 50 (unit not given on the page) | each neuron, 1 to 5 neurons | rate network fitted to walking bouts | [[Maesani 2015#^c16]] |
| Beiran 2025 | 1 (unit of time); 0.2 for premotor and motor neurons in one teacher | all neurons | firing-rate network | [[Beiran 2025#^c01]], [[Beiran 2025#^c10]] |

- **The whole-brain spiking models share one constant.** Three whole-brain models of different connectomes use 20 ms for every neuron ([[An 2026#^c03]], [[FPGAFly 2026#^c03]], [[Minnick 2026#^c03]]). Minnick 2026 says it uses the parameters of Shiu et al. The origin model defines the constant as membrane capacitance times membrane resistance ([[Shiu 2024#^c12]]). It relaxes the voltage towards rest plus the conductance variable ([[Shiu 2024#^c02]]).
- **Models that fit the time constant give different values from the same start.** Per-neuron or per-type constants were trained in four models ([[Li 2026#^c06]], [[Lappalainen 2024#^c05]], [[Ozdil 2026#^c06]], [[Maesani 2015#^c16]]). In the whole-brain rate model fitted to one fly's neuropil calcium signals, training shortened the constants of lamina cell L1, which made up about 28% of the shortened tail ([[Li 2026#^c37]]). The authors say this matches the neurons with the shortest documented temporal kernels ([[Li 2026#^c38]]). This rests on calcium signals of one resting fly, not on recordings of single neurons.
- **Shared constants did worse in the optic lobe model.** Merging 63 cell types into three types with shared time constants, resting potentials and synapse strengths gave predictions as poor as random parameters ([[Lappalainen 2024#^c36]]). No integration step smaller than 20 ms improved task performance ([[Lappalainen 2024#^c29]]). This is a non-spiking model of the optic lobe, not a measurement.
- **Not settled by these.** The values in the table range from 0.5 ms to 50 ms, with different units and model types, and are not a measurement. No source gives a membrane time constant for any cell type other than antennal lobe projection neurons. Another study says the parameters needed to evaluate the fly's dynamics, including membrane time constants, are not available ([[Pospisil 2024#^c21]]). It adds that differences in membrane time constant between neurons can break the proportionality of the dynamics to the connectome ([[Pospisil 2024#^c20]]).

### Against the model's assumption / For it

- **For 20 ms as an order of magnitude.** The three cells' products of 16.6 to 30.6 ms (our arithmetic) bracket 20 ms ([[Gouwens 2009#^c03]], [[Gouwens 2009#^c04]]). This is one cell type, in the antennal lobe, in vivo.
- **Against one value for every neuron.** The three cells of one type differ about two-fold ([[Gouwens 2009#^c05]]). Where constants were fitted, they moved by cell type and by neuron ([[Li 2026#^c37]], [[Lappalainen 2024#^c36]]). A rate-model study says neuron-to-neuron differences can break the link between connectome and dynamics ([[Pospisil 2024#^c20]]).
- **Robustness not tested.** The origin model did not test sensitivity to the time constant, on the argument that it only changes overall firing rates ([[Shiu 2024#^c53]]). That is an argument and not a test.
- **Questions Q014, Q016, Q031.** No claim here bears on them directly.

*Added 2026-11-24, from the 9 sources read for the eye.*

The earlier section said no source printed a membrane time constant measured in a fly neuron. One now does, for a photoreceptor.

- **Measured in the fly: the photoreceptor (R1-R6), the only direct numbers.** In the intact fly, in vivo, by sharp electrode in green-sensitive R1-6 at 25 °C, the dark membrane charges with a single time constant of about 20 ms. When bright light depolarises the cell, the constant falls to 1 to 3 ms and is often better fitted by two exponentials ([[Juusola 2001#^c41]]). The 3-dB cut-off for injected current rises from 45 ± 36 Hz (n = 5) in darkness to 145 ± 32 Hz (n = 6) at 3 × 10^6 photons/s ([[Juusola 2001#^c42]]). The cause is more open light- and voltage-sensitive channels: impedance falls, so the same current gives a smaller voltage ([[Juusola 2001#^c44]]). One cell type, one study.
- **The constant is a state of the cell, not a fixed property.** In the dark it is about 20 ms; in bright light it is about a tenth of that ([[Juusola 2001#^c41]]). A single constant for a cell cannot hold both. Dau 2016 defines the constant as input resistance times capacitance ([[Dau 2016#^c19]]); the photoreceptor's resistance is what moves with light ([[Juusola 2001#^c44]]).
- **Agrees with the earlier section.** The dark photoreceptor value of about 20 ms equals the 20 ms the whole-brain models use ([[An 2026#^c03]]) and falls inside the 16.6 to 30.6 ms of the projection neurons (our arithmetic, [[Gouwens 2009#^c03]]). This is a coincidence of magnitude in two cell types, not one result. The lit value, 1 to 3 ms, is far below any value in the earlier table except the 0.5 ms set by hand in a rate model ([[Pospisil 2024#^c12]]).
- **The membrane is faster than the light response.** The cut-off of the membrane's impedance is 1.9 to 5.1 times above that of the light response of the same cell at every background in the example cell ([[Juusola 2001#^c46]]). The membrane does not limit the speed of phototransduction; only at the dimmest background does it noticeably limit the voltage response ([[Juusola 2001#^c47]]). The authors conclude (from a stochastic model compared with recordings in R1-R6) that the membrane has much wider bandwidth than the cascade, so it acts as an adjustable scale and does not limit information ([[Song 2012#^c31]]). The Song 2012 cell body is a Hodgkin-Huxley model with Shaker and Shab potassium conductances and potassium and chloride leaks ([[Song 2012#^c24]]); that is a model, fitted to and compared with recordings.
- **Inferred, not measured: faster R1-R6 than R7 and R8, and feedback at the terminal.** One paper says R1-R6 "likely" have a smaller membrane time constant than R7 and R8; no value is given ([[Juusola 2017#^c41]]). Feedback conductances at the photoreceptor terminal shorten the constant and so speed the response; without them it is large and the rise slow ([[Zheng 2006#^c34]]). Both are the authors' interpretation.
- **T4: fitted values, with an ambiguous print.** A passive conductance model of T4, fitted to whole-cell recordings of 17 cells, has a membrane resistivity printed as 10e4 and 10e3 Ω cm² in two solutions, axial resistivity 100 Ω cm ([[Gruntman 2018#^c32]]). The source's note says the notation can mean 10^4 or 10^5 (and 10^3 or 10^4); with 1 μF/cm² that gives 10 or 100 ms, and 10 or 1 ms (our arithmetic, from the source's note). The fits fell into two clusters: fast (under 10 ms) excitatory time constants with a slow membrane constant, or slower excitatory constants with a negligible membrane constant ([[Gruntman 2018#^c33]]). The single-compartment model uses the constant C/g_L ([[Gruntman 2018#^c39]]). So the data do not fix the T4 membrane constant; they allow either of two trade-offs with synaptic kinetics. This sits beside the earlier section's neglect of capacitance in a T4 model ([[Groschner 2022#^c11]]).
- **Model settings in the optic lobe.** Borst 2025 gives all cells one membrane capacitance and leak, so a time constant of 40 ms for a cell cut off from synaptic input ([[Borst 2025#^c11]]). Its single-compartment units were fitted to calcium-imaging step responses of 13 cell types, so the 40 ms is a chosen value and the fit is to calcium, not voltage. With identical constants the sustained and transient dynamics can in principle be reproduced from connectivity, but the fit never matches a model with an H-current in the lamina cells ([[Borst 2025#^c45]]). This is a model's account. Vieira 2026 passive membrane (20 kΩ cm², 1 μF/cm², taken as standard for invertebrate neurons) gives 20 ms (our arithmetic; [[Vieira 2026#^c37]]); it makes an inhibitory input slower by raising capacitance ([[Vieira 2026#^c27]]). Both are choices.
- **Mi1 voltage filter does not change with contrast.** In whole-cell recordings from 3 Mi1 cells the shape and kinetics of the voltage filter did not differ strongly between two contrast conditions ([[Matulis 2020#^c22]]). The calcium filter of Mi1 dendrites did change ([[Matulis 2020#^c15]]). That is a filter of the response, not a membrane constant, and a calcium signal is not a voltage.
- **Against the model's assumption of one fixed 20 ms.** For the photoreceptor the constant falls to 1 to 3 ms in bright light ([[Juusola 2001#^c41]], [[Juusola 2001#^c42]]). T4 fits allow a negligible membrane constant ([[Gruntman 2018#^c33]]), and the optic lobe model gives 40 ms ([[Borst 2025#^c11]]). For it, in the dark photoreceptor only, about 20 ms ([[Juusola 2001#^c41]]).
- **Not settled by these.** No time constant is measured for lamina, medulla or T4/T5 cells. The temperature of the T4 fits is not part of the claims.

## In the project

- One value for every neuron, in milliseconds: [model.rs:71](../../crates/drosophila-core/src/kernel/model.rs#L71) `tau_membrane: 20.0,`
- [[limitations#^B1|limitation B1]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c03|c03]] *model*. The membrane time constant is 20 ms.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c01|c01]] *model*. All neurons of the networks share one time constant, which is set to one so that other times are in units of it.
- [[Beiran 2025#^c10|c10]] *model*. In that teacher a different tonic input is given for each kind of motion, and the time constant of premotor and motor neurons is 0.2 (in the units of the study).

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c11|c11]] *model*. All neurons have the same membrane capacitance and leak conductance, giving a membrane time constant of 40 ms for a cell cut off from all synaptic input.
- [[Borst 2025#^c45|c45]] *interpretation*. With identical membrane time constants in all neurons, the sustained and transient response dynamics can in principle be reproduced, all differences being due to connectivity; yet the fit never reaches the quality of a model with an H-current in the lamina cells, which the author takes to point to a principal limit of such a model.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c19|c19]] *definition*. The membrane time constant is taken as the input resistance times the capacitance.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c02|c02]] *model*. A non-refractory neuron is updated each step by u' = u + R(1307(I-u) + 2588g) and g' = g + R(-5191g), where R is a rounding and I is the input drive.
- [[FPGAFly 2026#^c03|c03]] *model*. Every neuron has the same membrane time constant, 20 ms.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c03|c03]] *model*. A model projection neuron fitted to one cell (Cell 3) has a specific membrane resistance of 20.8 kΩ cm², a specific membrane capacitance of 0.8 μF cm⁻² and an intracellular resistivity of 266.1 Ω cm.
- [[Gouwens 2009#^c04|c04]] *model*. Two other cells fitted with the same morphology gave a specific membrane resistance of 8.3 and 20.4 kΩ cm², a specific membrane capacitance of 2.6 and 1.5 μF cm⁻², and an intracellular resistivity of 163.9 and 102.5 Ω cm (Cells 1 and 2).
- [[Gouwens 2009#^c05|c05]] *observation*. The fits to three cells of one type converged to somewhat different values and gave somewhat different electrotonic structures, though all fitted parameters were in a physiologically realistic range.
- [[Gouwens 2009#^c06|c06]] *model*. Enlarging the model's dendritic tuft (511, 1,023 or 2,047 branches) raised the fitted specific membrane resistance (19.2, 20.8, 26.4 kΩ cm²), lowered the capacitance (0.80, 0.79, 0.61 μF cm⁻²) and raised the intracellular resistivity (224, 266, 311 Ω cm), with little effect on the overall electrotonic structure.
- [[Gouwens 2009#^c07|c07]] *model*. The model gives the whole cell one value each of specific membrane resistance, capacitance and intracellular resistivity, passive and uniform, fitted to the cell's responses.
- [[Gouwens 2009#^c08|c08]] *model*. Fitted to responses to small current pulses, the same models also predicted the responses to white-noise current injection.
- [[Gouwens 2009#^c09|c09]] *interpretation*. Values of specific membrane resistance, capacitance and intracellular resistivity can trade off against each other to give the same time constant and electrotonic distances, which are therefore better determined than the three raw values.
- [[Gouwens 2009#^c40|c40]] *model*. The model assumes synaptic potentials are not amplified by voltage-gated conductances on the way to the soma and the spike initiation zone, and the authors say they cannot rule out active amplification.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c11|c11]] *model*. The T4 neuron's electrically compact shape led the authors to neglect its membrane capacitance in the single-compartment model.
- [[Groschner 2022#^c14|c14]] *model*. The same model assumed a membrane resistance of 28 kΩ cm².
- [[Groschner 2022#^c16|c16]] *model*. Varying the axial resistivity and the membrane resistance over a biophysically plausible range had negligible effects on the output of the compartmental model.
- [[Groschner 2022#^c17|c17]] *model*. In the single-compartment model the small capacitive currents and their short time constants, compared with the steady-state amplitudes and the synaptic currents, made a differential equation for the voltage unnecessary, so the voltage was computed as the conductance-weighted mean of the reversal potentials.

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c32|c32]] *model*. The fitted membrane resistivity is printed as 10e4 Ω cm² in the first solution and 10e3 Ω cm² in the second; the axial resistivity is 100 Ω cm in both.
- [[Gruntman 2018#^c33|c33]] *model*. The fits fell into clusters: either fast (under 10 ms) excitatory time constants with a slow membrane time constant, or slower excitatory time constants with a negligible membrane time constant.
- [[Gruntman 2018#^c39|c39]] *model*. The single-compartment model is C dV/dt = −g_L (V − V_L) − g_E (V − V_E) − g_I (V − V_I), with the time constant C/g_L.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c42|c42]] *model*. The leak conductance of a model motoneuron is 0.008624 µS, and its leak reversal potential is -60 mV.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c33|c33]] *measurement*. In blowflies, the LMC's 3-dB cut-off frequency reaches 80 Hz at a background of about 500,000 photons/s (for the one example in Figure 7), and 109.3 ± 28.9 Hz (mean ± SD, n = 12) across cells at the highest background.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c41|c41]] *measurement*. In the dark the membrane charges with a single time constant of about 20 ms; when depolarised by bright light the time constant falls to between 1 and 3 ms, and is often better fitted by two exponentials.
- [[Juusola 2001#^c42|c42]] *measurement*. The membrane's 3-dB cut-off frequency for injected current is 45 ± 36 Hz (n = 5) in darkness and 145 ± 32 Hz (n = 6) at 3 × 10^6 photons/s.
- [[Juusola 2001#^c44|c44]] *observation*. As the mean light rises, the membrane impedance falls, extends to higher frequencies and lags the stimulus less, owing to more open light- and voltage-sensitive channels; the same current thus gives a smaller voltage.
- [[Juusola 2001#^c46|c46]] *measurement*. The cut-off frequency of the membrane's impedance is always above that of the light response of the same cell: 3.1, 1.9, 3.2, 5.1 and 4.2 times higher from BG-4 to BG0 in the example cell.
- [[Juusola 2001#^c47|c47]] *observation*. The membrane does not limit the speed of the phototransduction cascade: its cut-off is far above that of the light current at every background, and only at the dimmest background does it noticeably limit the voltage response.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c41|c41]] *interpretation*. The authors give R1-R6 a faster output than R7 and R8 because each integrates twice as many bumps (about 30,000 microvilli against about 15,000) and has, they think, a smaller membrane time constant.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c04|c04]] *model*. Every model neuron has a membrane resistance of 10 MΩ.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c04|c04]] *model*. Each neuron's voltage follows a first-order equation: the time constant times the rate of change of voltage equals minus the voltage plus the summed synaptic input, plus a resting potential, plus an external input. The authors call it mathematically equivalent to common firing-rate models.
- [[Lappalainen 2024#^c05|c05]] *model*. All neurons of one cell type share one time constant and one resting potential.
- [[Lappalainen 2024#^c19|c19]] *model*. Time constants start at 50 ms, and all 50 models start from the same parameter values.
- [[Lappalainen 2024#^c20|c20]] *model*. During training a time constant is kept at or above the integration step, so that the Euler integration stays valid.
- [[Lappalainen 2024#^c29|c29]] *model*. No integration step smaller than 20 ms gave better task performance or more realistic tuning.
- [[Lappalainen 2024#^c36|c36]] *model*. Merging all 37 excitatory, 22 inhibitory and 4 mixed cell types into three types, with shared time constants, resting potentials and unitary synapse strengths, gave predictions as poor as those of random parameters.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c06|c06]] *model*. Each neuron has its own time constant, a free parameter initialised from independent uniform draws and refined during training.
- [[Li 2026#^c37|c37]] *model*. Training shortened the time constants of lamina cell L1 so that L1 made up about 28% of the shortened tail, roughly two-thirds of all L1 cells.
- [[Li 2026#^c38|c38]] *interpretation*. The authors say the fitted time constant converged onto the neurons with the shortest documented temporal kernels, though it was a free parameter.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c25|c25]] *model*. The fitted specific membrane capacitance of the model LHNs is 0.6 μF/cm², one value for every neuron.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c16|c16]] *model*. The time constant tau of each neuron was allowed to range from 0.05 to 50.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c22|c22]] *observation*. The shape and kinetics of the Mi1 voltage filter did not differ strongly between the two contrast conditions.
    - qualifies [[Matulis 2020#^c15]]

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c03|c03]] *model*. The membrane time constant of every neuron is 20 ms.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c01|c01]] *model*. Each neuron of the network is a leaky integrator whose voltage is driven by its resting potential, by the weighted rectified voltages of its presynaptic neurons, by an external input and by noise.
- [[Ozdil 2026#^c06|c06]] *model*. The membrane time constant is set to 30 ms for every neuron at the start of training, is trained, and is kept between 0 and 150 ms.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c12|c12]] *model*. The membrane time constant of the simulated circuits was set by hand to 0.5 ms so as to reproduce the qualitative findings of earlier work.
- [[Pospisil 2024#^c13|c13]] *model*. The eigencircuit simulations use a discrete step of 10 ms and a sampling period of 1 ms, with a rectifying nonlinearity on the activity plus input.
- [[Pospisil 2024#^c16|c16]] *model*. A toy conductance model with fixed membrane time constant 10 ms and membrane resistance 1 was used to say what the linear estimate converges to.
- [[Pospisil 2024#^c20|c20]] *interpretation*. The best linear account of the nonlinear dynamics is proportional to the connectome only in a narrow set of situations; differences in voltage, reversal potential, conductance and membrane time constant between neurons can all break the proportionality.
- [[Pospisil 2024#^c21|c21]] *interpretation*. The parameters needed to evaluate the fly's dynamics, including average voltage, membrane time constants and postsynaptic currents of the synapse types, are not available.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c03|c03]] *model*. The membrane time constant is 10 ms, the same for every neuron.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c02|c02]] *model*. The membrane potential v of neuron i relaxes towards the resting potential plus the conductance variable g, with the membrane time scale T_mbr.
- [[Shiu 2024#^c12|c12]] *definition*. The membrane time scale is the product of the membrane capacitance and the membrane resistance.
- [[Shiu 2024#^c53|c53]] *interpretation*. Robustness to the membrane time constant, the delay and the refractory period was not tested, on the argument that they only change overall firing rates.

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c24|c24]] *model*. The cell body is a Hodgkin-Huxley model with fast-inactivating Shaker and slow delayed-rectifier (Shab) potassium conductances and potassium and chloride leaks.
- [[Song 2012#^c31|c31]] *interpretation*. The membrane of fly photoreceptors has a much wider bandwidth than the cascade, so it acts as an adjustable scale and does not limit the information transmitted.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c33|c33]] *model*. Model membrane: uniform, passive, with specific membrane resistance 20.8 kΩ cm², specific capacitance 0.8 µF/cm² and axial resistivity 266.1 Ω cm, all taken from whole-cell recordings of DM1 PNs in another study.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c27|c27]] *model*. The inhibitory presynaptic neuron's signal is low-pass filtered by raising its membrane capacitance.
- [[Vieira 2026#^c37|c37]] *model*. The model's passive membrane is a specific membrane resistance of 20 kΩ·cm², an axial resistivity of 250 Ω·cm and a specific capacitance of 1 µF/cm², taken as standard for invertebrate neurons and consistent with input resistance measured in T4 neurons.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c24|c24]] *measurement*. The FP has a characteristically slow rise: its step response to small-intensity pulses rises as a first-order exponential with a time constant of 30 ms (SD 20.1, n = 7); with higher intensity pulses the response is faster and its shape more complicated.
- [[Weckstrom 2010#^c28|c28]] *measurement*. The charging curves of the cartridge's extracellular space follow first-order kinetics only roughly; the first-order time constants fitted to them are 4.2 ms in the dark-adapted and 4.0 ms in the light-adapted blowfly.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c34|c34]] *interpretation*. Feedback conductances at the photoreceptor terminal shorten the photoreceptor's membrane time constant and so make its response faster; without them the time constant is large and the rise slow.
