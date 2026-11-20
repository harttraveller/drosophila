---
kind: source
key: groschner-2022
title: "A biophysical account of multiplication by a single neuron"
authors: Groschner LN, Malis JG, Zuidinga B, Borst A
year: 2022
journal: Nature
doi: 10.1038/s41586-022-04428-3
stage: partial
text: paper/PMC8891015.md
conditions: Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.
read: 2026-11-20, for the model's footing; the whole text (abstract, main text, Discussion, Methods, Extended Data legends) and the supplementary equations (read, only algebra on passive circuits, no claim taken from it); no figure looked at, so numbers are from the text; from the publisher's XML.
---
Whole-cell recordings in living flies from the direction-selective T4 neurons of the ON motion pathway and from the five kinds of cell that feed them, in the dark and under visual stimulation. Glutamate was puffed on T4 dendrites, and the glutamate-gated chloride channel GluClα was knocked down in T4, to ask what glutamate does to the cell. A passive conductance-based model with a fixed reversal potential for each transmitter was fitted to the recordings. Only what bears on the model's footing is written below; the behavioural results (optomotor response, bar fixation) and the account of multiplication are left out.

## Conditions

- Animal: *Drosophila melanogaster*, females carrying at least one wild-type *white* allele, reared on cornmeal, molasses and yeast medium at 25 °C, 60% humidity, 12 h light and 12 h dark.
- Recordings: flies 2 to 24 h after eclosion, cold-anaesthetised, in a mount with the head window opened over the left dorsal optic lobe; extracellular saline with 1.5 mM CaCl2 and 4 mM MgCl2; pipettes 15 to 20 MΩ with potassium aspartate internal; room temperature 21 to 23 °C; sampled at 10 kHz; data corrected for the liquid junction potential.
- Cells: Mi9, Tm3, Mi1, Mi4, C3 and T4 (T4 genotype labels mostly subtypes T4c and T4d), each recorded in a different animal; the number of cells is given per figure and mostly not in the text.
- Preparation limits: the resting potential is "the most negative membrane potential recorded within 2 min after break-in", and only cells more negative than −25 mV were kept. The flies are head-fixed and the cell is under whole-cell access.
- Stimuli: a green projector screen (mean luminance about 637 cd m−2), white noise, gratings, edges at 30° s−1; in darkness and with no holding current for the resting measurements. Glutamate, acetylcholine and GABA: 1 mM from a 5 µm pipette, 50 kPa, 100 ms pulses (500 ms for resistance measurements).
- Model one: a passive isopotential T4 neuron whose conductances are driven by the recorded voltages of its five input cell types (two free parameters each) and by a leak. Model two: a passive 2,012-compartment model on an electron-microscopy reconstruction of one T4 neuron.
- Not stated: the number of animals for most results in the text; the time of day.

## Claims

- Puffing glutamate on T4 dendrites hyperpolarised the cell by 3.72 ± 0.61 mV (mean ± s.e.m.), in a 100 ms pulse, in a living fly. ^c01
    - kind:: measurement
    - where:: Main text, on Fig. 2b, c
    - quote:: "Pneumatic ejection of glutamate transiently hyperpolarized T4 cells by 3.72 ± 0.61 mV (mean ± s.e.m.; Fig. 2b, c)."
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Applied to the dendrites from a pipette, so it is not a synaptic event. The cell was at its resting potential in the dark, which the text says is already held near the chloride equilibrium by glutamate ([[Groschner 2022#^c07]]), so a small hyperpolarisation is expected.
- The same glutamate puff lowered the input resistance of T4 by 25.27%, fully reversible, and repeated puffs switched the cell between high and low resistance. ^c02
    - kind:: measurement
    - where:: Main text, on Fig. 2d, e
    - quote:: "The mild hyperpolarization was paralleled by a 25.27% decrease in input resistance, which was fully reversible."
    - quote:: "Repeated applications of glutamate enabled us to toggle T4 cells between states of high and low resistance"
    - about:: [[input resistance]], [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- RNAi against the glutamate-gated chloride channel gene GluClα in T4 blocked the glutamate-gated whole-cell currents and abolished the effect of glutamate on membrane potential and input resistance, and left the cell's shape intact at the light-microscope level. ^c03
    - kind:: measurement
    - where:: Main text, on Fig. 2b, c, e, f; Extended Data Fig. 3
    - quote:: "blocked glutamate-gated whole-cell currents (Fig. 2f) and abolished the effects of glutamate on membrane potential and input resistance (Fig. 2b, c, e), while leaving the morphology of T4 cells intact"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Evidence that in T4 the inhibitory action of glutamate runs through GluClα and no other receptor. Extended Data Fig. 3 says no genotype-specific shape difference was detectable.
- In the dark, silencing GluClα in T4 depolarised the resting membrane potential by 11.94 mV on average. ^c04
    - kind:: measurement
    - where:: Main text, on Fig. 2g
    - quote:: "post-transcriptional silencing of *GluClα* caused an average 11.94 mV depolarization of the resting membrane potential (Fig. 2g)"
    - about:: [[resting membrane potential]], [[tonic inhibition]], [[glutamate receptors]]
    - note:: Measured under dark conditions. The text prints no resting potential for the wild-type cell; it is in the figure, which was not looked at.
- In the dark, silencing GluClα in T4 raised the input resistance from 5.28 ± 0.12 GΩ to 6.70 ± 0.16 GΩ (mean ± s.e.m.). ^c05
    - kind:: measurement
    - where:: Main text, on Fig. 2h
    - quote:: "an increase in input resistance from 5.28 ± 0.12 to 6.70 ± 0.16 GΩ (mean ± s.e.m.; Fig. 2h), measured under dark conditions"
    - about:: [[input resistance]], [[tonic inhibition]]
    - note:: The first figure is the T4 neuron's input resistance in the dark with GluClα intact, about 5.3 GΩ, in a young adult female at 21 to 23 °C, by steps of hyperpolarising current ([[Groschner 2022#^c12]]).
    - supports:: [[Groschner 2022#^c04]]
- The input resistance of T4 changes little over a recording: between the start and the end of a session it differed by 0.28 ± 0.56 GΩ (mean ± s.e.m., 30 cells, P = 0.6143). ^c06
    - kind:: measurement
    - where:: Methods, "Visual stimulation in electrophysiological experiments"
    - quote:: "The difference in input resistance between the start and the end of recording sessions averaged at 0.28 ± 0.56 GΩ (mean ± s.e.m., *n* = 30 cells; *P* = 0.6143, two-tailed paired Student’s *t*-test)."
    - about:: [[input resistance]]
- Glutamate is released persistently in the dark onto T4, which keeps GluClα channels open and holds the cell's membrane potential near the chloride equilibrium potential, so that excitation is curtailed unless the glutamatergic Mi9 neurons are switched off first. ^c07
    - kind:: interpretation
    - where:: Main text, after Fig. 2h
    - quote:: "This speaks for a persistent release of glutamate in the dark that keeps GluClα channels open and clamps the membrane potential of T4 neurons close to the equilibrium potential of chloride"
    - about:: [[tonic inhibition]], [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Inferred from [[Groschner 2022#^c04]] and [[Groschner 2022#^c05]]; the release itself was not measured. This is a tonic inhibitory input at rest, the opposite of a silent resting cell.
    - supports:: [[Groschner 2022#^c04]]
- Mi9 neurons kept a degree of continuous activity in darkness that stops abruptly when light falls on the centre of the receptive field. ^c08
    - kind:: interpretation
    - where:: Main text, on Fig. 1d and Extended Data Fig. 2
    - quote:: "Thus, the Mi9 neuron maintains a degree of continuous activity in darkness that ceases abruptly when the centre of its receptive field is stimulated by light."
    - about:: [[ongoing brain activity]], [[tonic inhibition]], [[graded transmission]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The inference is from the voltage: a rapid hyperpolarisation after a luminance increase ([[Groschner 2022#^c09]]). Activity here means graded voltage, the text reports no spikes for these cells.
- The membrane potentials of Tm3, Mi1, Mi4 and C3 neurons were positively correlated with luminance and those of Mi9 neurons were anticorrelated; the Mi9 correlation was due to a fast hyperpolarisation after luminance increments, not a depolarisation after decrements. ^c09
    - kind:: observation
    - where:: Main text, on Fig. 1d and Extended Data Fig. 2
    - quote:: "the membrane potentials of Tm3, Mi1, Mi4 and C3 neurons were positively correlated with luminance, whereas those of Mi9 neurons were anticorrelated"
    - quote:: "The negative correlation was due to a rapid hyperpolarization following increments in luminance, as opposed to a possible depolarization in response to luminance decrements"
    - about:: [[graded transmission]], [[ongoing brain activity]]
    - note:: Whole-cell voltage of the cells, from reverse correlation with a 60 Hz binary white-noise stimulus of 2.8° pixels.
- The resting potential was taken as the most negative membrane potential in the first 2 minutes after break-in, in darkness and with no holding current, and only cells more negative than −25 mV were characterised further. ^c10
    - kind:: definition
    - where:: Methods, "Patch-clamp recordings"
    - quote:: "The most negative membrane potential recorded within 2 min after break-in, in darkness and in the absence of a holding current was taken to represent the resting potential. Only cells with a measured resting potential that was more negative than −25 mV were characterized further."
    - about:: [[resting membrane potential]]
    - note:: Taking the most negative value and discarding cells above −25 mV biases a resting potential toward more negative values and removes cells that were depolarised or leaky.
- The T4 neuron's electrically compact shape led the authors to neglect its membrane capacitance in the single-compartment model. ^c11
    - kind:: model
    - where:: Main text, on Fig. 3
    - quote:: "The T4 neurons’ electrically compact morphology (Extended Data Fig. 4e, f) led us to neglect the membrane capacitance."
    - about:: [[membrane capacitance]], [[membrane time constant]]
    - note:: Extended Data Fig. 4f legend: "soma and dendrite were quasi-isopotential" across a wide range of axial and membrane resistance in the 2,012-compartment model.
- Input resistance was calculated from linear fits to the steady-state voltage change caused by 1 s steps of hyperpolarising current, in 2 pA steps starting at −10 pA. ^c12
    - kind:: definition
    - where:: Methods, "Patch-clamp recordings"
    - quote:: "Input resistances, as plotted in Fig. 2, were calculated on the basis of linear fits to the steady-state voltage changes elicited by 1 s steps of hyperpolarizing currents (2 pA increments, starting at −10 pA)."
    - about:: [[input resistance]]
- The compartmental model of one T4 neuron, built on an electron-microscopy reconstruction with 2,012 compartments, assumed an axial resistivity of 150 Ω cm. ^c13
    - kind:: model
    - where:: Methods, "Multi-compartment model"
    - quote:: "an axial resistivity (*R*<sub>a</sub>) of 150 Ω cm"
    - about:: [[input resistance]]
    - note:: The text says that parameters were "on the same scale as those commonly used to model *Drosophila* neurons" and uniform over the cell; the source cited for that is [51] (see Leads). An assumed value, not measured in this paper.
- The same model assumed a membrane resistance of 28 kΩ cm². ^c14
    - kind:: model
    - where:: Methods, "Multi-compartment model"
    - quote:: "a membrane resistance (*R*<sub>m</sub>) of 28 kΩ cm<sup>2</sup>"
    - about:: [[input resistance]], [[membrane time constant]]
    - note:: The time constant for the product of this and the capacitance in [[Groschner 2022#^c15]] is 28 ms (our arithmetic); the text does not state it. Extended Data Fig. 4g shows the modelled somatic input resistance against this value and axial resistivity, with the measured mean input resistance of wild-type T4 marked.
- The same model assumed a specific membrane capacitance of 1 µF cm⁻². ^c15
    - kind:: model
    - where:: Methods, "Multi-compartment model"
    - quote:: "a specific membrane capacitance (*C*<sub>m</sub>) of 1 µF cm<sup>−2</sup>"
    - about:: [[membrane capacitance]]
- Varying the axial resistivity and the membrane resistance over a biophysically plausible range had negligible effects on the output of the compartmental model. ^c16
    - kind:: model
    - where:: Methods, "Multi-compartment model"; Extended Data Fig. 4f, g
    - quote:: "Varying *R*<sub>a</sub> and *R*<sub>m</sub> over a biophysically plausible range had negligible effects on model output"
    - about:: [[input resistance]], [[membrane time constant]]
- In the single-compartment model the small capacitive currents and their short time constants, compared with the steady-state amplitudes and the synaptic currents, made a differential equation for the voltage unnecessary, so the voltage was computed as the conductance-weighted mean of the reversal potentials. ^c17
    - kind:: model
    - where:: Methods, "Single-compartment model"
    - quote:: "Owing to the compact size of a T4 neuron, the small amplitudes of capacitive currents (in relation to the steady-state amplitudes) and their short time constants (in relation to those of synaptic currents) eliminated the need for a differential equation to calculate *V*<sub>m</sub>."
    - about:: [[membrane time constant]], [[synaptic time constant]]
    - note:: The time constants themselves are not given in the text.
- The T4 membrane potential in the model is the sum over inputs of conductance times reversal potential, plus the leak, divided by the total conductance, with one reversal potential per transmitter (Glu, ACh, GABA). ^c18
    - kind:: model
    - where:: Methods, "Single-compartment model"
    - quote:: "E_{\mathrm{Glu}}\;g_{\mathrm{Mi9}}+E_{\mathrm{ACh}}\;(g_{\mathrm{Tm3}}+g_{\mathrm{Mi1}})+E_{\mathrm{GABA}}\;(g_{\mathrm{Mi4}}+g_{\mathrm{C3}})+\;E_{\mathrm{leak}\;}g_{\mathrm{leak}}"
    - about:: [[sign of transmission]], [[graded transmission]]
    - note:: A conductance-based sum: the sign of an input comes from where its reversal potential sits relative to the membrane potential, not from a fixed plus or minus. The model has no terms for capacitance or spikes.
- The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV. ^c19
    - kind:: model
    - where:: Methods, "Single-compartment model"
    - quote:: "*E*<sub>Glu</sub> = −71 mV, *E*<sub>ACh</sub> = −21 mV and *E*<sub>GABA</sub> = −68 mV as measured/modelled in voltage-clamp experiments"
    - quote:: "*E*<sub>leak</sub> = −65.0 mV"
    - about:: [[sign of transmission]], [[glutamate receptors]], [[glutamate]], [[GABA]], [[acetylcholine]], [[resting membrane potential]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The three values are from voltage-clamp (Extended Data Fig. 4a to d, not looked at), with the acetylcholine value corrected for the dendritic site by the compartmental model. The leak reversal potential is a fitted value with bounds of −80 and −45 mV, not a measured resting potential. Glutamate at −71 mV is 6 mV below the leak reversal and GABA at −68 mV is 3 mV below it (our arithmetic).
- Measured voltages of the input cells were turned into conductances by a rectilinear function with two free parameters per cell type: a threshold below which the conductance is zero, and a gain. ^c20
    - kind:: model
    - where:: Main text, on Fig. 3; Methods, "Single-compartment model"
    - quote:: "Measured membrane voltages of presynaptic neurons were transformed into postsynaptic conductance values using two free parameters per neuron: a gain (that is, synaptic weight) and a threshold below which no transmission occurred."
    - about:: [[graded transmission]], [[synaptic strength per contact]]
    - note:: The inputs were the min-max normalised average voltage of each cell class, so transmission is graded in the voltage and has a threshold, with no spikes. The gain is per cell type, not per synaptic contact.
- The fitted values for the single-compartment T4 model were gains of 0.92 (Mi9), 0.35 (Tm3), 0.65 (Mi1), 1.10 (Mi4) and 1.49 (C3), thresholds of 0.20, 0.35, 0.88, 0.44 and 0.70 in the same order, and a relative leak conductance of 0.50. ^c21
    - kind:: model
    - where:: Methods, "Single-compartment model"
    - quote:: "Mi9<sub>gain</sub> = 0.92, Tm3<sub>gain</sub> = 0.35, Mi1<sub>gain</sub> = 0.65, Mi4<sub>gain</sub> = 1.10, C3<sub>gain</sub> = 1.49, Mi9<sub>thld</sub> = 0.20, Tm3<sub>thld</sub> = 0.35, Mi1<sub>thld</sub> = 0.88, Mi4<sub>thld</sub> = 0.44, C3<sub>thld</sub> = 0.70"
    - quote:: "*g*<sub>leak</sub> = 0.50"
    - about:: [[graded transmission]], [[synaptic strength per contact]]
    - note:: Dimensionless: voltages normalised to 0 to 1, conductances relative to the leak. Bounds for the fit: 0 to 1 for thresholds, 0 to 2 for gains, 0 to 3 for the leak conductance. The cell types differ in gain by a factor of four (Tm3 0.35, C3 1.49), so cells of one kind of transmitter do not share one weight in the fit.
- The authors checked the fitted parameters with simulation-based inference on 20,000 simulations: the chosen values fell within regions of high conditional probability among all parameter sets compatible with the measured voltages. ^c22
    - kind:: model
    - where:: Main text, on Extended Data Fig. 6; Methods, "Single-compartment model"
    - quote:: "Examination of the full range of parameter combinations compatible with our measurements confirmed the estimated values, which fell within regions of high conditional probability"
    - about:: [[graded transmission]]
    - note:: Only a statement in the text; the spread of each parameter is in Extended Data Fig. 6, which was not looked at.
- The input cells' conductances were shifted in time with edge direction: those of Mi9 advanced, and those of Mi4 and C3 delayed, relative to Mi1 and Tm3, by the inter-ommatidial angle (4.8°) times the cosine of the edge angle, divided by the edge velocity (30° s⁻¹). ^c23
    - kind:: model
    - where:: Methods, "Single-compartment model"
    - quote:: "conductances of Mi9 neurons and those of Mi4 and C3 neurons were advanced or delayed in time, respectively, by Δ*t* relative to those of Mi1 and Tm3 neurons"
    - about:: [[synaptic delay]]
    - note:: The delay is set by the position of each input along the dendrite and the edge's speed, a stimulus-geometry delay. It is not a measured synaptic delay. At 30° s⁻¹ and 4.8° it is at most 160 ms (our arithmetic).
- The passive single-compartment model reproduced the T4 voltage responses to all four edge stimuli (ON and OFF, two directions), and the authors found it did so rather faithfully. ^c24
    - kind:: model
    - where:: Main text, on Fig. 3b, c; Discussion
    - quote:: "the voltage responses of T4 neurons to all four stimuli were captured by our passive conductance-based model"
    - quote:: "The voltage responses of T4 neurons were reproduced rather faithfully by our passive conductance-based model"
    - about:: [[graded transmission]], [[sign of transmission]]
    - note:: The model was fitted to the same T4 average voltages that it is compared with (least squares), so this is a fit and not a test on held-out data. How closely it matched is shown only in Fig. 3, which was not looked at.
- The differences between the model and the recordings could be due to selective synaptic delays or to the 15% of dendritic inputs from wide-field TmY15 and CT1 neurons that the model left out. ^c25
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Discrepancies between simulation and reality could be due to selective synaptic delays or the 15% of dendritic inputs from wide-field TmY15 and CT1 neurons"
    - about:: [[synaptic delay]], [[synapse count]]
    - note:: The 15% is taken from other studies (see Leads) and is a share of dendritic inputs, not measured here.
- In a passive membrane two excitatory inputs combine sublinearly, while the coincidence of an excitatory input with the release from an inhibitory one will almost invariably combine supralinearly; the exception needs an excitatory reversal potential closer to the leak reversal than the inhibitory one. ^c26
    - kind:: model
    - where:: Main text, on Extended Data Fig. 5; Supplementary Equations
    - quote:: "While, in a passive membrane, two excitatory inputs are bound to combine sublinearly (Extended Data Fig. 5b), the coincidence of an excitatory input with the release from an inhibitory one will almost invariably yield a supralinear response"
    - about:: [[sign of transmission]], [[tonic inhibition]]
    - note:: A property of conductance-based passive cells that a current-based sum of weighted inputs does not have. Shown by algebra and simulation.
- In T4 the input resistance reached a distinct peak, about 147% of the initial resistance, shortly before the depolarisation caused by an ON edge moving in the preferred direction; under all other conditions tested it showed, if anything, a dip. ^c27
    - kind:: measurement
    - where:: Main text, on Fig. 4
    - quote:: "For ON edges moving in the neuron’s PD, the input resistance revealed a distinct peak that preceded the depolarizing voltage excursion and amounted to approximately 147% of the initial resistance (Fig. 4). Under all other conditions, the T4 cell experienced, if anything, a dip in excitability (Fig. 4)."
    - about:: [[input resistance]], [[tonic inhibition]]
    - note:: Measured with repeated identical stimuli at different holding currents between −5 and 0 pA, input resistance read as the slope of voltage against current at each time point. The rise is attributed to the ending of the glutamate shunt ([[Groschner 2022#^c07]]).
    - supports:: [[Groschner 2022#^c07]]
- With GluClα silenced, the baseline input resistance of T4 was already equal to the peak values reached by wild-type cells. ^c28
    - kind:: measurement
    - where:: Main text, on Fig. 4
    - quote:: "the resistance of GluClα-deficient T4 neurons at the baseline was already equivalent to the peak values reached by wild-type neurons"
    - about:: [[input resistance]], [[tonic inhibition]], [[glutamate receptors]]
    - supports:: [[Groschner 2022#^c05]]
- The peak voltage response of T4 to the ON edge was 18.10 ± 0.77 mV in wild type (53 cells) and 13.63 ± 1.05 mV with GluClα silenced (30 cells, P = 0.0008). ^c29
    - kind:: measurement
    - where:: Main text, on Fig. 4
    - quote:: "depletion of GluClα also reduced the membrane potential response amplitude from 18.10 ± 0.77 mV in wild-type T4 neurons to 13.63 ± 1.05 mV in *GluClα*<sup>RNAi</sup>*-*expressing T4 neurons"
    - about:: [[glutamate receptors]], [[resting membrane potential]]
    - note:: The authors' reason: the resting potential shifts toward the reversal potential of the acetylcholine current, leaving a smaller driving force ([[Groschner 2022#^c04]]).
- Currents evoked in T4 by GABA showed inward rectification, which the authors suggest could be due to GABA-B receptors coupled to inwardly rectifying potassium channels. ^c30
    - kind:: interpretation
    - where:: Extended Data Fig. 4 legend
    - quote:: "The inward rectification of GABA-induced currents could be due to coupling of GABA<sub>B</sub> receptors to inwardly-rectifying potassium channels."
    - about:: [[sign of transmission]], [[GABA]]
    - note:: The model nevertheless uses one fixed reversal potential for GABA ([[Groschner 2022#^c19]]).
- In the compartmental model the somatic reversal potential departed from the dendritic one for acetylcholine currents but not for glutamate or GABA currents. ^c31
    - kind:: model
    - where:: Extended Data Fig. 4 legend
    - quote:: "Note the predicted deviation of E<sub>rev Soma</sub> from E<sub>rev Dend.</sub> for currents induced by acetylcholine, but not for currents induced by glutamate or GABA."
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: The model puts the cholinergic synapses at the centre of the dendrite and the glutamatergic and GABAergic ones at its two ends; a recorded reversal potential at the soma then differs from the true one for acetylcholine.

## Leads

- GluClα as the most highly expressed glutamate receptor gene in T4: refs 25 to 28 in the article (Pankova K, Borst A, PLoS ONE 2016; Davis FP et al., eLife 2020; Hörmann N et al., Development 2020; Özel MN et al., Nature 2021).
- Glutamate as an inhibitory transmitter acting through a chloride channel: Cully DF et al., J. Biol. Chem. 1996 (ref 8); Liu WW, Wilson RI, Proc. Natl Acad. Sci. USA 2013 (ref 9), for the olfactory system.
- Which cells make which transmitter and where on the T4 dendrite they synapse (glutamatergic Mi9 at the distal branches, cholinergic Tm3 and Mi1 at the centre, GABAergic Mi4 and C3 at the proximal part): Takemura SY et al., eLife 2017 (ref 6); Shinomiya K et al., eLife 2019 (ref 7).
- The 15% share of T4 dendritic inputs from TmY15 and CT1: refs 6, 7 and Meier M, Borst A, Curr. Biol. 2019 (ref 39).
- Typical passive parameters for modelling Drosophila neurons: Gouwens NW, Wilson RI, J. Neurosci. 2009 (ref 51).
- Delayed GABAergic inhibition in T4 receptive fields: Gruntman E, Romani S, Reiser MB, Nat. Neurosci. 2018 (ref 24).
- Source data (xlsx files, `MOESM3` to `MOESM16`) and the supplementary tables of statistics (Supplementary Tables 1 and 2): not read. The recorded resting potentials, the number of cells in each figure, and the voltage-clamp currents behind the reversal potentials are in the figures and the source data, not in the text.
- The article also reports behaviour (optomotor responses and bar fixation of flies with GluClα silenced in T4 and T5): left out as not bearing on the matter.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-022-04428-3
- By Europe PMC's record: A biophysical account of multiplication by a single neuron. *Nature*, 2022. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC8891015.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8891015.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 3
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-022-04428-3.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-022-04428-3.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 49 files, 16.9 MB. 33 are images (the article's figures among them).
- The other files: `41586_2022_4428_MOESM10_ESM.xlsx`, `41586_2022_4428_MOESM11_ESM.xlsx`, `41586_2022_4428_MOESM12_ESM.xlsx`, `41586_2022_4428_MOESM13_ESM.xlsx`, `41586_2022_4428_MOESM14_ESM.xlsx`, `41586_2022_4428_MOESM15_ESM.xlsx`, `41586_2022_4428_MOESM16_ESM.xlsx`, `41586_2022_4428_MOESM1_ESM.pdf`, `41586_2022_4428_MOESM2_ESM.pdf`, `41586_2022_4428_MOESM3_ESM.xlsx`, `41586_2022_4428_MOESM4_ESM.xlsx`, `41586_2022_4428_MOESM5_ESM.xlsx`, `41586_2022_4428_MOESM6_ESM.xlsx`, `41586_2022_4428_MOESM7_ESM.xlsx`, `41586_2022_4428_MOESM8_ESM.xlsx`, `41586_2022_4428_MOESM9_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at the Edmond Open Research Data Repository of the Max Planck Society (10.17617/3.8g). Source data are provided with this paper. Code availabilityCustom-written code is available at the Edmond Open Research Data Repository of the Max Planck Society (10.17617/3.8g)."
- 10.17617/3.8g: Dataverse (edmond.mpg.de): fetched into `data/dataverse-3.8g/`: 74 files, 5,640 MB, sizes as recorded

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2022_4428_MOESM1_ESM.pdf` → `41586_2022_4428_MOESM1_ESM.md` beside it: 13,931 characters from 6 pages. Compared with the pages: 2026-11-18. All 6 pages, by a helper, and Supplementary Table 1 a second time by the agent that ran the check (about 40 rows, all right): 22 formulas written in (one placeholder that stood for nothing taken out); every garbled symbol of the running text written as maths; both tables of statistics rebuilt row by row, with their powers of ten. Three short phrases stand after the formula they introduce on the page, as the converter left them. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/41586_2022_4428_MOESM2_ESM.pdf` → `41586_2022_4428_MOESM2_ESM.md` beside it: 3 characters from 3 pages; pages with almost no text: 1, 2, 3.
