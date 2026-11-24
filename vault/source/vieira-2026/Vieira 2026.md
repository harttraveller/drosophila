---
kind: source
key: vieira-2026
title: "Distribution and voltage dependence of ion channels shape single-neuron computations"
authors: Vieira RM, Deistler M, Guillemet C, Schilling T, Macke JH, Borst A, Groschner LN
year: 2026
journal: Proceedings of the National Academy of Sciences of the United States of America
doi: 10.1073/pnas.2610600123
stage: partial
text: paper/PMC13643278.md, data/supplementary/pnas.2610600123.sapp.md
conditions: Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole main text and the supporting methods (Supporting Methods, figure legends and tables) read; no figure looked at; from the publisher's XML and the supplementary PDF's transcription (compared with its pages on 2026-11-18).
---
Ion channels of T4 and T5 neurons were mapped with conditional protein tags and their steady-state gating measured in cultured fly cells. A compartmental model of a T5 neuron with those channels, driven by two excitatory and one inhibitory presynaptic point neurons, computes the direction of a moving dark bar and does not spike. Little of it is about the eye proper; what bears on the matter is the T5 circuit model, its graded synapse, and what the authors say of T4 and T5 as non-spiking cells.

## Conditions

- Animal: *Drosophila melanogaster*; flies raised at 25 °C and 60% humidity on cornmeal medium, 12 h light and 12 h dark. Strain, sex and age of the flies imaged: not stated in the main text.
- Channel gating: *Drosophila* S2R+ cells transfected with one channel isoform (and a beta subunit where stated), whole-cell voltage clamp at 22 to 23 °C. Not recordings from T4 or T5 neurons. Numbers of cells are in the figure legends.
- Localisation: confocal sections of optic lobes of flies with tagged channels; the T5 and T4 skeletons are cell #703 and cell #1425307353 of the electron-microscopy reconstruction of Shinomiya et al. 2019.
- The model: Jaxley, T5 neuron of 430 compartments (T4: 320), time step 25 µs, a soma of 2.6 µm diameter added because the reconstructions had none. Its channels are Sh, Shab, Shal, Eag and Para, with gating from the S2R+ fits.
- The circuit: two excitatory and one inhibitory presynaptic point neurons on distinct dendritic sites of the T5 neuron, driven by Gaussian current pulses that mimic a dark bar moving at 25°/s.
- Checked against: no recording of T5 is compared with the model's output; the only comparison is the absence of spikes in published recordings and a directional tuning above 0.5 as "commonly seen in direction-selective cells".
- Nothing about photoreceptors, the lamina, optics or maps is measured here.

## Claims

- T4 and T5 neurons are thought, from whole-cell recordings made at their somata, to transmit by graded potentials and not by spike trains. ^c01
    - kind:: interpretation
    - where:: Results, "Localization and Function of Voltage-Gated Potassium Channels in T4 and T5 Neurons"
    - quote:: "Based on whole-cell recordings, they are thought to rely upon graded potentials rather than spike trains to transmit information"
    - about:: [[graded transmission]], [[motion detection]], [[visual interneuron responses]]
    - note:: The authors point out that recordings can only be had at the tiny somata, so spikes at the axon terminals were not excluded by them; the model below is their answer.
- In a model T5 neuron with a conventional sodium channel confined to the axon, action potentials evoked by depolarising dendritic current were readily detectable at the soma, even at extreme axial resistivity and soma diameter. ^c02
    - kind:: model
    - where:: Results, "Para Gating Functions Prevent Spiking in T4 and T5 Neurons"; Fig. 4D
    - quote:: "action potentials evoked by depolarizing dendritic current injection were readily detectable at the soma, even for extreme values of axial resistivity and soma diameter"
    - about:: [[spike threshold]], [[visual interneuron responses]]
    - note:: Simulation, not a measurement of a T5 neuron. Cuts against the reading that a T5 cell cannot spike for want of an axon's channels.
- The presence of somatic spikes in the model with conventional sodium channels is called inconsistent with the reported lack of action potentials in electrophysiological recordings of T4 and T5. ^c03
    - kind:: interpretation
    - where:: Results, "Para Gating Functions Prevent Spiking in T4 and T5 Neurons"
    - quote:: "The presence of somatic spikes across all modeling regimes with conventional sodium channels is inconsistent with the reported lack of action potentials in electrophysiological recordings"
    - about:: [[visual interneuron responses]]
- A model T5 neuron whose axonal sodium conductance matches the measured Para current does not produce repeated action potentials in response to depolarising current injection. ^c04
    - kind:: model
    - where:: Results, "Para Gating Functions Prevent Spiking in T4 and T5 Neurons"
    - quote:: "the T5 neuron failed to generate repeated action potentials in response to depolarizing current injection"
    - about:: [[visual interneuron responses]], [[spike threshold]]
- Spiking in the model T5 neuron was restored only when the Para inactivation curve was shifted leftward by at least 15 mV. ^c05
    - kind:: model
    - where:: Results, "Para Gating Functions Prevent Spiking in T4 and T5 Neurons"; Fig. 4E
    - quote:: "Rescuing spiking activity in silico required a leftward shift of the Para inactivation curve by at least −15 mV"
    - about:: [[spike threshold]]
- The Para sodium channel (isoform BG), coexpressed with tipE in S2R+ cells, has half-maximal activation at -41.1 ± 1.3 mV and half-maximal inactivation at -42.8 ± 2.2 mV, so the two voltages are almost the same. ^c06
    - kind:: measurement
    - where:: Results, "Localization and Function of Para Channels in T4 and T5 Neurons"; Fig. 4C
    - quote:: "half-maximal activation (−41.1 ± 1.3 mV) and inactivation voltages (−42.8 ± 2.2 mV, Fig. 4*C*)"
    - about:: [[spike threshold]]
    - conditions:: S2R+ cell, heterologous expression, 22 to 23 °C; not a T4 or T5 neuron.
    - note:: Activation n = 30 and inactivation n = 25 cells (Fig. 4 legend).
- Para gives a persistent current at membrane potentials between about -60 and -30 mV. ^c07
    - kind:: measurement
    - where:: Results, "Localization and Function of Para Channels in T4 and T5 Neurons"
    - quote:: "This overlap came with a persistent Para current at membrane potentials between approximately −60 and −30 mV."
    - about:: [[spike threshold]], [[visual interneuron responses]]
    - conditions:: S2R+ cell, heterologous expression.
- Half-maximal activation and inactivation voltages of different splice variants of Para differ by 20 mV on average in other work; here the two are almost equal. ^c08
    - kind:: observation
    - where:: Results, "Localization and Function of Para Channels in T4 and T5 Neurons"
    - quote:: "Under most conditions, they are small due to a clear separation of half-maximal activation and inactivation voltages, which amounts to 20 mV on average for different splice variants of Para"
    - about:: [[spike threshold]]
    - note:: The 20 mV figure is from a source the authors cite (their reference 52), so it is a lead to read there, not a result of this work; kept only to say what the 1 mV separation is set against.
- Para marks the axons but not the axon terminals of T4 and T5 neurons. ^c09
    - kind:: anatomy
    - where:: Results, "Localization and Function of Para Channels in T4 and T5 Neurons"; Fig. 4A and B
    - quote:: "clearly marked the axons but not the axon terminals of T4 and T5 neurons"
    - about:: [[visual interneuron responses]]
- Endogenous Shaker protein is highly enriched in the axon terminals and distal axons of T4 and T5 neurons, present at lower levels in the dendrites, and absent from the somata and primary neurites. ^c10
    - kind:: anatomy
    - where:: Results, "Genetic Tools for the Constitutive and Conditional Tagging of Ion Channels"; Fig. 1G
    - quote:: "Endogenous Sh protein was highly enriched in the axon terminals and distal axons, present at lower levels in the dendrites, and entirely absent from the somata and primary neurites"
    - about:: [[visual interneuron responses]]
- Eag decorates the dendrites of T4 and T5 neurons and has slower activation kinetics than the axonal potassium channels Sh, Shal and Shab. ^c11
    - kind:: anatomy
    - where:: Results, "Localization and Function of Voltage-Gated Potassium Channels in T4 and T5 Neurons"; Fig. 3J and K
    - quote:: "Ether-à-go-go (Eag) ([49]), on the other hand, decorated the dendrites and had slower activation kinetics than its axonal counterparts"
    - about:: [[visual interneuron responses]]
    - conditions:: Kinetics from S2R+ cells.
- Sh, Shal and, to a lesser extent, Shab are detectable in the axonal compartments of T4 and T5 neurons and give outward currents of differing voltage dependence and kinetics in S2R+ cells. ^c12
    - kind:: observation
    - where:: Results, "Localization and Function of Voltage-Gated Potassium Channels in T4 and T5 Neurons"; Fig. 3C to I
    - quote:: "Sh, Shal, and—to a lesser extent—Shab were detectable in the axonal compartments and gave rise to outward currents of varying voltage dependencies and gating kinetics"
    - about:: [[visual interneuron responses]]
- The window current of Para gives a sustained supralinearity: the voltage deflection of the model T5 neuron to depolarising current exceeds the passive, linear expectation. ^c13
    - kind:: model
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"; Fig. 4F
    - quote:: "the window current gave rise to a sustained supralinearity, meaning that the voltage deflection in response to depolarizing current injections exceeded the linear, passive membrane-based expectation"
    - about:: [[motion detection]], [[graded transmission]]
- Shifting the Para steady-state inactivation curve by -15 mV flattens the supralinearity almost to the level of the passive membrane. ^c14
    - kind:: model
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"; Fig. 4G
    - quote:: "The customary −15-mV shift of the steady-state inactivation curve flattened the nonlinearity almost to the level of the passive membrane"
    - about:: [[motion detection]]
- Although Para is confined to the axon, the supralinearity is also detectable in the model's axon terminal and, to a similar extent, in the soma. ^c15
    - kind:: model
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"; SI Fig. S5D
    - quote:: "Even though Para was confined to the axonal compartment (Fig. 4*B*), the supralinearity was also detectable in the axon terminal and, to a similar extent, in the soma"
    - about:: [[visual interneuron responses]]
- Preferred-direction enhancement in OFF-selective T5 neurons is stated to be of elusive mechanism, and unlikely to involve disinhibition because T5 neurons lack the appropriate presynaptic partners. ^c16
    - kind:: interpretation
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"
    - quote:: "In OFF-selective T5 neurons, however, the mechanistic basis of preferred direction enhancement ([62]) is elusive. It is unlikely to involve disinhibition, because T5 neurons lack the appropriate presynaptic partners ([6], [21])."
    - about:: [[motion detection]], [[sign of transmission]]
- In ON-selective T4 neurons the enhancement of coincident inputs during preferred-direction motion is stated to be driven by multiplicative disinhibition. ^c17
    - kind:: interpretation
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"
    - quote:: "In ON-selective T4 neurons, this enhancement is driven by multiplicative disinhibition ([44], [61])."
    - about:: [[motion detection]]
    - note:: Stated with citations; the experiments are in the works cited, to be read there.
- During motion in the antipreferred direction, shunting inhibition is stated to cancel coincident inputs to T4 and T5 neurons. ^c18
    - kind:: interpretation
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"
    - quote:: "During motion in a neuron’s antipreferred direction, shunting inhibition cancels coincident inputs ([45], [46], [60])."
    - about:: [[motion detection]], [[sign of transmission]]
- Presynaptic interneurons are stated to delay the signals from adjacent points in visual space differentially, so that T4 and T5 neurons read the temporal sequence of photoreceptor activation by detecting the coincidence of two inputs. ^c19
    - kind:: interpretation
    - where:: Results, "Persistent Sodium Currents Generate a Sustained Supralinearity"
    - quote:: "Presynaptic interneurons differentially delay the signals from adjacent points in visual space ([12], [56][][]–[59]) enabling T4 and T5 neurons to read out the temporal sequence of photoreceptor activation by detecting the coincidence of two inputs."
    - about:: [[motion detection]], [[retinotopic map]]
    - note:: Background stated with citations; not tested here.
- The T5 circuit model has two excitatory dendritic inputs from two points in visual space and an inhibitory input from a third; the first excitatory signal and the inhibitory signal are delayed relative to the second excitatory signal, and the inhibitory signal is also low-pass filtered. ^c20
    - kind:: model
    - where:: Fig. 5A legend
    - quote:: "The three-arm motion detector received excitatory dendritic inputs (E<sub>1</sub> and E<sub>2</sub>) from two points in visual space and inhibitory input (I) from a third. The signals E<sub>1</sub> and I were delayed (Δt) relative to E<sub>2</sub>, and I was low-pass filtered (τ)."
    - about:: [[motion detection]], [[visual system model]]
    - note:: A three-arm detector as in the works the authors cite for it; the model does not derive the arms from connectome data.
- The model's three presynaptic cells are the three main presynaptic partners of T5, with synapses placed to mimic their spatial arrangement, temporal properties and reversal potentials. ^c21
    - kind:: model
    - where:: Results, "Axonal Para Currents Sharpen the Directional Tuning of Motion-Sensitive Neurons"
    - quote:: "The dendrite contained conductance-based synapses mimicking the spatial arrangement, temporal properties, and reversal potentials of those of the three main presynaptic partners of T5 neurons"
    - about:: [[motion detection]], [[visual system model]]
    - note:: The cell types of the three partners are not named in the text read; the values are in claims c22 to c24.
- In the circuit model a presynaptic cell's synaptic conductance is a sigmoid of its membrane potential, g = 1 / (1 + exp(-(Vm - Vt)/k)). ^c22
    - kind:: model
    - where:: Supporting Methods, "Circuit model"
    - quote:: "Synaptic conductance ($\bar{g}_{s}$) was modeled as a function of presynaptic membrane potential ($V_{m}$) using the transfer function"
    - quote:: "\bar{\mathrm{g}}_{s}(V_{m}) = \frac{1}{1 + e^{-\frac{V_{m} - V_{t}}{k}}} ;"
    - about:: [[graded transmission]], [[visual system model]]
    - note:: The conductance is a fraction of its maximum (the function runs from 0 to 1); no maximum value is given in the text read.
- The graded synapse of the circuit model has a threshold voltage of -55 mV and a slope of 2 mV. ^c23
    - kind:: model
    - where:: Supporting Methods, "Circuit model"
    - quote:: "with a threshold voltage ($V_{t}$) of -55 mV and a slope (k) of 2 mV"
    - about:: [[graded transmission]], [[visual system model]]
    - note:: Our arithmetic: with a slope of 2 mV the conductance goes from about 12% to about 88% of its maximum over a 8 mV span about the threshold. Not measured; no evidence for these two values is given in the text read.
- In the circuit model the reversal potential is 0 mV at the excitatory synapses and -60 mV at the inhibitory synapse. ^c24
    - kind:: model
    - where:: Supporting Methods, "Circuit model"
    - quote:: "Reversal potentials were set to 0 mV for excitatory synapses and -60 mV for the inhibitory synapse."
    - about:: [[sign of transmission]], [[visual system model]]
- A moving dark bar is simulated by Gaussian current pulses injected into the presynaptic neurons in sequence, at a speed of 25°/s, and the delay between inputs is the inter-ommatidial angle times the cosine of the motion angle, divided by the speed. ^c25
    - kind:: model
    - where:: Supporting Methods, "Circuit model"
    - quote:: "Moving dark bars were simulated by injecting Gaussian current pulses into presynaptic neurons."
    - quote:: "the delay between inputs was calculated as Δt = θ·cosφ/v assuming an inter-ommatidial angle θ of 5°"
    - about:: [[motion detection]], [[ommatidial optics]], [[visual system model]]
    - note:: The 5° is assumed, not measured here, and the text read gives it as the spacing between the model's input points. Pulse width and amplitude are not given in the text read.
- A delay of 200 ms is added to the first and third input arms to make the three-arm detector. ^c26
    - kind:: model
    - where:: Supporting Methods, "Circuit model"
    - quote:: "To construct a three-arm motion detector (8, 10, 11), a delay of 200 ms was added to the first and third input arms."
    - about:: [[motion detection]], [[synaptic delay]], [[visual system model]]
    - note:: Large against the fly's lamina and medulla time courses as other sources give them; it is the model's choice, with no measurement given for it here.
- The inhibitory presynaptic neuron's signal is low-pass filtered by raising its membrane capacitance. ^c27
    - kind:: model
    - where:: Supporting Methods, "Circuit model"
    - quote:: "Signals of the inhibitory presynaptic neuron were additionally low-pass filtered by increasing the membrane capacitance."
    - about:: [[membrane time constant]], [[visual system model]]
    - note:: The capacitance and the resulting time constant are not given in the text read.
- Directional tuning of the model is the mean membrane potential deflection at the T5 axon terminal relative to rest, over 16 motion directions 22.5° apart, normalised to the maximum response of the model with axonal Para. ^c28
    - kind:: definition
    - where:: Supporting Methods, "Circuit model"
    - quote:: "The network was tested with motion in 16 different directions separated by 22.5° and directional tuning was quantified by calculating the mean membrane potential deflection at the axon terminal relative to the resting membrane potential."
    - about:: [[motion detection]]
- The direction selectivity L_dir is the length of the normalised circular variance vector of the responses, with each response the time-averaged membrane potential relative to baseline, normalised to the maximum across directions. ^c29
    - kind:: definition
    - where:: Supporting Methods, "Circuit model"
    - quote:: "L_{dir} = \left| \frac{\Sigma_{\varphi} \boldsymbol{r}(\varphi)}{\Sigma_{\varphi} |\boldsymbol{r}(\varphi)|} \right|"
    - about:: [[motion detection]]
- The constrained T5 model gives highly direction-selective responses from the interplay of biophysical properties alone, with no artificial multiplicative or divisive nonlinearity. ^c30
    - kind:: model
    - where:: Results, "Axonal Para Currents Sharpen the Directional Tuning of Motion-Sensitive Neurons"; Fig. 5B and C
    - quote:: "The constrained model produced highly direction-selective responses purely by the interplay of biophysical properties, without the need for artificial multiplicative or divisive nonlinearities"
    - about:: [[motion detection]], [[visual system model]]
    - note:: Not compared with a recording of T5; the tuning is normalised to the model's own maximum, so no absolute voltage is given in the text read.
- Closing the Para window by a -15 mV shift in half-maximal inactivation worsens the tuning curve and leaves the responses to preferred-direction motion unamplified; spreading Para over the whole cell has a similar but smaller effect. ^c31
    - kind:: model
    - where:: Results, "Axonal Para Currents Sharpen the Directional Tuning of Motion-Sensitive Neurons"; Fig. 5C
    - quote:: "Closing the window through the customary −15-mV shift in half-maximal inactivation deteriorated the tuning curve and left the responses to preferred-direction motion unamplified. Global redistribution of Para channels across the T5 morphology had a similar, albeit less pronounced, effect"
    - about:: [[motion detection]]
- The total Para conductance in the model T5 neuron, for both the axonal and the global distribution, was 246 pS per cell. ^c32
    - kind:: model
    - where:: Fig. 5C legend
    - quote:: "total ḡ<sub>Para</sub> was 246 pS/cell"
    - about:: [[visual system model]]
- In a sweep of 1,000 random combinations of conductance densities between 0.1 and 2 mS/cm², L_dir was independent of the Sh, Shab and Shal densities. ^c33
    - kind:: model
    - where:: Results, "Axonal Para Currents Sharpen the Directional Tuning of Motion-Sensitive Neurons"; Fig. 5D
    - quote:: "*L*<sub>dir</sub> values were independent of *ḡ*<sub>Sh</sub>, *ḡ*<sub>Shab</sub>, and *ḡ*<sub>Shal</sub> within the sampled range."
    - about:: [[motion detection]]
- In the same sweep, L_dir above 0.5, commonly seen in direction-selective cells, was not obtained with an Eag density above 1.5 mS/cm² or a Para density below 1.5 mS/cm². ^c34
    - kind:: model
    - where:: Results, "Axonal Para Currents Sharpen the Directional Tuning of Motion-Sensitive Neurons"; Fig. 5D
    - quote:: "*L*<sub>dir</sub> values greater than 0.5, commonly seen in direction-selective cells ([44]), were not observed with *ḡ*<sub>Eag</sub> greater than 1.5 mS/cm<sup>2</sup> and with *ḡ*<sub>Para</sub> of less than 1.5 mS/cm<sup>2</sup>."
    - about:: [[motion detection]]
- The model T5 neuron does not produce action potentials but uses the window current of axonal Para channels to compute the direction of visual motion. ^c35
    - kind:: interpretation
    - where:: Discussion
    - quote:: "does not produce action potentials, but uses the window current of axonal Para channels (Fig. 4) to compute the direction of visual motion (Fig. 5)"
    - about:: [[motion detection]], [[graded transmission]]
    - note:: What the model does; that the real T5 cell does so is the authors' hypothesis, which they say needs genetic intervention to test.
- Direct experimental evidence that channel gating and localisation dictate the computation can only come from targeted genetic interventions that change native gating and channel distribution. ^c36
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Direct experimental evidence, however, can only come from targeted genetic interventions that change native gating and hijack the intricate system that distributes channels to their distinct subcellular domains"
    - about:: [[motion detection]]
- The model's passive membrane is a specific membrane resistance of 20 kΩ·cm², an axial resistivity of 250 Ω·cm and a specific capacitance of 1 µF/cm², taken as standard for invertebrate neurons and consistent with input resistance measured in T4 neurons. ^c37
    - kind:: model
    - where:: Supporting Methods, "Multi-compartment models"
    - quote:: "We assumed a specific membrane resistance ($R_{m}$) of 20 kΩ·cm² , an axial resistivity ($R_{a}$) of 250 Ω·cm and a specific membrane capacitance of 1 µF/cm² . These are standard values for invertebrate neurons (5-7) and consistent with input resistance measurements from T4 neurons (8)."
    - about:: [[membrane time constant]], [[input resistance]], [[membrane capacitance]], [[visual system model]]
    - note:: Our arithmetic: R_m times C_m is 20 kΩ·cm² times 1 µF/cm², which is 20 ms. Assumed, not measured here; the T4 input resistance is in the authors' reference 8.
- The T5 and T4 skeletons are divided into compartments by the d-lambda rule with d-lambda 0.1, giving 430 and 320 compartments, and a soma of 2.6 µm diameter is added to each. ^c38
    - kind:: model
    - where:: Supporting Methods, "Multi-compartment models"
    - quote:: "using the dλ rule (3) with dλ = 0.1, which resulted in 320 and 430 compartments, respectively"
    - quote:: "a soma with a diameter of 2.6 µm was added to each of the compartmental model neurons"
    - about:: [[visual system model]], [[whole-brain model]]
    - note:: Somata were absent from the electron-microscopy reconstructions.
- The leak conductance of the Hodgkin-Huxley-type thought experiment is 25 µS/cm² and its axonal sodium conductance 30 mS/cm². ^c39
    - kind:: model
    - where:: Supporting Methods, "Multi-compartment models"; Fig. 1
    - quote:: "$g_{leak}$ = 25 µS/cm² "
    - quote:: "$g_{Na}$ = 30 mS/cm² "
    - about:: [[spike threshold]]
    - note:: For the illustration of Figure 1, not for the T5 circuit model, whose leak is the passive membrane of c37.
- With sodium channels moved from the axon to the whole cell at the same total conductance, the model T5 neuron stays silent for dendritic input that made it spike before, and a refit of the uniform conductance fails to restore the spike pattern. ^c40
    - kind:: model
    - where:: Results, "Subcellular Channel Distribution Dictates Spike Patterns"; Fig. 1A to C
    - quote:: "After the redistribution, the neuron remained silent in response to the dendritic stimulus, even though the total sodium conductance was conserved"
    - about:: [[spike threshold]], [[visual interneuron responses]]
    - note:: A thought experiment with generic Hodgkin-Huxley channels, not the measured T5 channels.

## Leads

- Whole-cell recordings of T4 and T5 showing graded potentials and no spikes: the authors' references 44 to 46 (numbered in the article's list; the list in the text read stops at 36). Read there for the resting level, the response to a bar, and the time course.
- Shunting inhibition in the null direction and multiplicative disinhibition in T4 (their references 44, 45, 46, 60, 61); preferred-direction enhancement in T5 (reference 62). Read there for the signs and strengths.
- The delays of the presynaptic interneurons (references 12, 56 to 59), and Borst 2025, "Differential temporal filtering in the fly optic lobe" (J. Comput. Neurosci. 53, 507-520), cited as reference 12: time constants of the cells before T4 and T5 and a model of them. Read there.
- The three main presynaptic partners of T5 and their synapse properties: the authors' references 21, 59 and 60; Shinomiya et al. 2019 (eLife 8, e40025), the ON and OFF motion pathways, with the T4 and T5 skeletons.
- Three-arm and two-arm elementary motion detectors (references 53, 55, 63), and the mechanisms of Haag et al. 2016 (eLife 5, e17421) and Borst 2018 (PLoS Comput. Biol. 14, e1006240), cited in the supporting methods for the three-arm detector.
- Input resistance of T4 neurons and a biophysical account of multiplication: Groschner et al. 2022 (Nature 603, 119-123).
- Passive membrane properties of fly neurons: Meier and Borst 2019 (Curr. Biol. 29, 1545-1550), Borst and Haag 1996 (J. Comput. Neurosci. 3, 313-336), Gouwens and Wilson 2009 (J. Neurosci. 29, 6239-6249).
- Graded transmission in invertebrate and vertebrate neurons, and mixed analog and digital modes: the authors' references 68 to 74.
- Not given in the text read: the fitted gating parameters of the potassium channels (Fig. S4E), the time constants of Sh and Para as functions of voltage (Fig. S4C), the widths and amplitudes of the Gaussian input pulses, the synaptic maximum conductances and the sites of the synapses on the dendrite. Figures 4 to 5 and S4 to S5 were not looked at; numbers drawn in them are not claims.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1073/pnas.2610600123
- By Europe PMC's record: Distribution and voltage dependence of ion channels shape single-neuron computations. *Proceedings of the National Academy of Sciences of the United States of America*, 2026. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC13643278.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13643278.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 11 files, 11.1 MB. 5 are images (the article's figures among them).
- The other files: `pnas.2610600123.sapp.pdf`, `pnas.2610600123fig01.webp`, `pnas.2610600123fig02.webp`, `pnas.2610600123fig03.webp`, `pnas.2610600123fig04.webp`, `pnas.2610600123fig05.webp`.

### Data and code

- The article's own statement, as the file has it: "Data, Materials, and Software Availability.tiff, .pkl, .npy, .py, .ipynb, .csv, and .txt data have been deposited in Zenodo (https://doi.org/10.5281/zenodo.20752905). Previously published data were used for this work (21, 22)."
- https://doi.org/10.5281/zenodo.20752905: Zenodo record 20752905: fetched into `data/zenodo-20752905/`: 7 files, 2,895 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/pnas.2610600123.sapp.pdf` → `pnas.2610600123.sapp.md` beside it: 36,264 characters from 14 pages; 14 places to settle against the page. Compared with the pages: 2026-11-18. All 14 pages, by a helper: two formulas written in (pages 2 and 3); cm², the symbols of the model's parameters and the subscripts of the salts written as printed; the two fit functions of page 6 written as the page has them, their exponents without a fraction bar. Tables S1 and S2 right in every cell. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
