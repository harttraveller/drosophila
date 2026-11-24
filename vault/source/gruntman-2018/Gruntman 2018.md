---
kind: source
key: gruntman-2018
title: "Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila"
authors: Gruntman E, Romani S, Reiser MB
year: 2018
journal: Nature Neuroscience (2018)
doi: 10.1038/s41593-017-0046-4
stage: partial
text: paper/PMC5967973.md, data/supplementary/NIHMS919456-supplement-2.md
conditions: Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (Results, Discussion, Methods, figure legends) and the supplementary table of model parameters (supplement 2); the supplementary figure legends in the main text; the Word supplement (supplement 1) not read beyond its figure legends. From the publisher's XML.
---
Whole-cell recordings of the membrane potential of T4 cells (the first direction-selective cell of the ON pathway) to flashed and moving bright bars, in the living fly. The responses to single bar positions are mapped, and the response to motion is predicted from them, first by summing and then by a passive conductance-based model of a reconstructed T4 cell with fast excitation on the leading side and slower inhibition on the trailing side.

## Conditions

- Animal: 1 to 2 day old female *Drosophila melanogaster*, reared under constant light at 24 °C (some flies had periods of darkness, including overnight, before dissection). Genotype: GFP (pJFRC28-10XUAS-IVS-GFP-p10 in attP2) crossed to the split-GAL4 line SS02344 for T4. Temperature during the recording: not stated.
- Preparation: head tilted down, posterior cuticle removed, perineural sheath peeled, muscle 16 removed; saline bubbled with 95% O2 / 5% CO2, pH 7.3, 275 mOsm.
- Recording: current clamp, from labelled T4 cell bodies, left side of the brain; low-pass 10 kHz, sampled at 20 kHz. Electrodes 9.5 to 10.5 MΩ. The membrane potential was held near −65 mV by a small constant current (see [[Gruntman 2018#^c03]]).
- Stimuli: an LED arena of 216° azimuth and about 72° elevation, each pixel about 2.25°; green LEDs (565 nm); bright bars about 72 cd/m², on a background of about 31 cd/m². Moving bar 1 × 9 pixels, in 8 directions, at 4 step durations; single position flashes of 20, 40, 80 and 160 ms. Receptive-field centre found to within about 2°.
- Numbers: 17 cells in the main analyses; 16 cells (31 trajectories) for the summed-response comparison; 3 cells for the two-step apparent motion in the figure legend.
- Model: T4 morphology from an EM reconstruction (female head, FIB-SEM, 8 nm voxels), 344 sections, 235 of them dendrite; passive cable in NEURON 7.4; parameters fitted by least squares to the 44 mean single position flash responses (11 positions, 4 durations); then used without change on the moving bar. Its parameter table is in supplement 2.
- How the measures were defined: [[Gruntman 2018#^c40]] (the index), [[Gruntman 2018#^c41]] (onset and decay).
- A limit the article states: excitatory and inhibitory currents were not measured directly, only the membrane potential.

## Claims

- T4 cells were identified among the GFP-labelled cells by a depolarisation to a small ON flash. ^c01
    - kind:: observation
    - where:: Results, first paragraph
    - quote:: "We confirmed the identity of GFP-labeled T4 neurons by measuring reliable depolarizations in response to small ON flashes"
    - about:: [[visual interneuron responses]]
- Recordings from T4 only occasionally show very weak, fast transients of about 1 to 2 mV that could not be verified as spikes; the responses analysed are graded, sub-threshold changes of the membrane potential. ^c02
    - kind:: observation
    - where:: Methods, Analysis
    - quote:: "we find that T4 recordings only occasionally feature very weak, fast transients (~1-2 mV in size) that could not be verified as spikes"
    - about:: [[graded transmission]], [[visual interneuron responses]]
    - note:: The text says the cells "are expected to signal using graded synapses"; the expectation is stated, not tested here. The recordings are at the cell body.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The membrane potential of recorded T4 cells was set to about −65 mV (not corrected for the liquid junction potential), which needed a constant hyperpolarising current of 0 to 3 pA. ^c03
    - kind:: measurement
    - where:: Methods, Electrophysiology
    - quote:: "The membrane potential of recorded cells was set around −65mV (uncorrected for liquid junction potential), which required injecting a small, hyperpolarizing current (0-3 pA)"
    - about:: [[resting membrane potential]]
    - note:: A level the experimenters chose by current injection, so not the cell's own resting level. It is also the model's resting potential ([[Gruntman 2018#^c26]]). The same sentence says the current was kept constant for the whole recording.
- The baseline membrane potential of T4 was typically stable before the stimulus. ^c04
    - kind:: observation
    - where:: Methods, Analysis
    - quote:: "Since the T4 baseline was typically stable"
    - about:: [[resting membrane potential]], [[visual interneuron responses]]
    - note:: Trials were kept when the pre-stimulus mean differed from the group mean by no more than 10 mV (15 or 25 mV across the trial); the text gives no value of the baseline fluctuation.
- A bright bar moving through the receptive field centre gives small depolarisations to several directions of motion and large ones to motion within about 90° around the preferred direction. ^c05
    - kind:: observation
    - where:: Results, first paragraph; Figure 1b
    - quote:: "The T4 membrane potential showed small depolarizations in response to several directions of motion (Fig. 1b), but large responses to movement in a ~90° range, centered around the preferred direction"
    - about:: [[motion detection]], [[visual interneuron responses]]
- T4's directional selectivity index was significantly above zero at all four bar speeds. ^c06
    - kind:: observation
    - where:: Results, first paragraph; Figure 1d
    - quote:: "saw significant tuning at all stimulus speeds"
    - about:: [[motion detection]]
    - note:: One-sided unpaired t-test, p < 0.05, 17 cells. The index is defined in [[Gruntman 2018#^c40]]; the speeds are set by how long the bar stays at each position (the legend of Figure 3 gives 14°/s for one of them and Figure 4 28°/s for another).
- Directional selectivity was stronger at the two slower of the four speeds than at the two faster. ^c07
    - kind:: observation
    - where:: Results, first paragraph; Figure 1d
    - quote:: "with stronger directional selectivity at the two slower speeds"
    - about:: [[motion detection]]
- At slow speeds T4 showed a prominent hyperpolarisation after the response to preferred-direction motion and before the depolarisation to null-direction motion. ^c08
    - kind:: observation
    - where:: Results, first paragraph; Figure 1c
    - quote:: "At slow speeds, the membrane potential exhibited prominent hyperpolarizing responses, both following the response to PD motion, and preceding the depolarizing response to ND motion"
    - about:: [[visual interneuron responses]], [[motion detection]]
- Along the preferred-null axis, the centre and the leading side of the T4 receptive field respond to a flashed bar with depolarisation, larger and longer for longer flashes. ^c09
    - kind:: observation
    - where:: Results, "Mapping the T4 receptive field"; Figure 2a
    - quote:: "The center and leading side of the T4 RF exhibit excitatory responses. These responses are larger and last longer for longer flash stimuli"
    - about:: [[visual interneuron responses]], [[retinotopic map]]
- Longer flashes on the leading side of the receptive field give depolarising responses that short flashes do not. ^c10
    - kind:: observation
    - where:: Results, "Mapping the T4 receptive field"; Figure 2a
    - quote:: "longer flashes presented on the leading side of the RF reveal depolarizing responses that are not observed for short flashes"
    - about:: [[visual interneuron responses]]
- Hyperpolarising inputs appear only on the trailing side of the receptive field, most clearly for the longer flashes. ^c11
    - kind:: observation
    - where:: Results, "Mapping the T4 receptive field"; Figure 2a,c
    - quote:: "hyperpolarizing inputs only appear on the trailing side of the RF (most clearly seen for the longer duration flash"
    - about:: [[visual interneuron responses]], [[sign of transmission]]
- Responses on the trailing side of the receptive field decay faster than responses at equivalent positions on the leading side. ^c12
    - kind:: observation
    - where:: Results, "Mapping the T4 receptive field"; Figure 2b,d
    - quote:: "Responses on the trailing side decay faster than responses at equivalent positions on the leading side."
    - about:: [[visual interneuron responses]]
- The distance along the visual field between the peak of the depolarising and the peak of the hyperpolarising input of T4 is about 6°. ^c13
    - kind:: measurement
    - where:: Results, "Mapping the T4 receptive field"; Supplementary Figure 3b
    - quote:: "the offset between the peaks of excitatory and inhibitory inputs (~6° of visual angle; Supplementary Fig. 3b)"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - note:: Peaks of the depolarising and hyperpolarising membrane responses, not of currents.
- The authors set the 6° offset beside the angular separation of adjacent ommatidia, as the structure predicted for the inputs of a motion detector. ^c14
    - kind:: interpretation
    - where:: Results, "Mapping the T4 receptive field"
    - quote:: "corresponds to the approximate angular separation between adjacent ommatidia on the fly eye"
    - about:: [[ommatidial optics]], [[motion detection]]
    - note:: No value for the interommatidial angle is given for the eye of the flies used.
- The onset time of T4's response to a flash is constant across the receptive field, while the decay time depends significantly on position. ^c15
    - kind:: observation
    - where:: Results, "Mapping the T4 receptive field"; Figure 2d,e
    - quote:: "the onset time of the flash response is constant across the RF (Fig. 2d,e)"
    - quote:: "a significant position effect is seen in the decay time"
    - about:: [[visual interneuron responses]], [[motion detection]]
    - note:: Onset threshold 0.5 times the baseline S.D. (not above 0.5 mV): [[Gruntman 2018#^c41]]. The text does not give the onset times in ms.
- The temporal differences between the responses at different positions are explained by fast excitatory input on the leading side and slower inhibitory input on the trailing side, not by a delay between offset inputs. ^c16
    - kind:: interpretation
    - where:: Results, "Mapping the T4 receptive field"
    - quote:: "Rather than a relative time delay between offset inputs, we find that the temporal differences in the SPFRs can be explained by fast excitatory inputs on the leading side combined with slower inhibitory inputs on the trailing side of the RF."
    - about:: [[motion detection]], [[visual interneuron responses]]
- Two bright flashes in sequence (160 ms each) give no enhanced second response when the second is towards the preferred direction, and a reduced second response when it is towards the null direction. ^c17
    - kind:: observation
    - where:: Results, "Directional selectivity results from ND suppression"; Figure 3b
    - quote:: "no enhanced response to the second bar appearing towards the PD (left column), but a reduction in the second bar response when it appears towards the ND"
    - about:: [[motion detection]]
    - note:: Compared with the time-aligned sum of the two single-flash responses; 3 cells in Figure 3, 17 in Supplementary Figure 4.
- Flashes about 10° apart do not interact: neither enhancement nor suppression. ^c18
    - kind:: observation
    - where:: Results, "Directional selectivity results from ND suppression"; Figure 3b
    - quote:: "Flashes separated by ~10° (bottom row) do not appear to interact, showing neither enhancement nor suppression."
    - about:: [[motion detection]], [[retinotopic map]]
- The leading side of the receptive field, the mainly excitatory part, is blind to motion; strong directional selectivity arises only for flash pairs that include the trailing side, and only by suppression of the null-direction response. ^c19
    - kind:: observation
    - where:: Results, "Directional selectivity results from ND suppression"; Figure 3c
    - quote:: "the leading side of the RF—corresponding to the primarily excitatory domain of the SPFRs (Fig. 2)—is motion blind"
    - quote:: "Strong directional selectivity is only seen for the bar pairs that include the trailing side of the RF, and is only produced by ND suppression."
    - about:: [[motion detection]]
- The time-aligned sum of the single position flash responses, with no nonlinear step, approximates the measured response to a moving bar and shows significant directional selectivity at all four speeds. ^c20
    - kind:: observation
    - where:: Results, "The superposition of stationary responses"; Figure 4
    - quote:: "The summed responses approximated the measured responses without any nonlinear integration"
    - quote:: "shows significant directional selectivity at all four speeds"
    - about:: [[motion detection]]
    - note:: 16 cells, 31 trajectories. The sum is of baseline-subtracted responses, so hyperpolarisations subtract.
- The sum of aligned single position responses accounts for only about half of the measured directional selectivity index, because it overestimates the null-direction response. ^c21
    - kind:: observation
    - where:: Results, "The superposition of stationary responses"; Figure 4e,f
    - quote:: "the summation of aligned SPFRs only accounts for approximately half of the measured T4 DSI"
    - quote:: "most prominently seen in the overestimated ND responses"
    - about:: [[motion detection]]
- The authors suggest that the missing selectivity comes from inhibition acting as a shunt, where a small inhibitory current can remove a much larger excitatory one, which a sum of potentials undercounts. ^c22
    - kind:: interpretation
    - where:: Results, "The superposition of stationary responses"
    - quote:: "in shunting inhibition a small inhibitory current can eliminate a much larger excitatory current"
    - about:: [[motion detection]], [[graded transmission]]
- Removing features of the single position responses removes directional selectivity from the sum: the response rebuilt from scaled copies of the central response, which lack the sharpening of the trailing-side depolarisation, shows none. ^c23
    - kind:: observation
    - where:: Supplementary Figure 5 legend
    - quote:: "The response reconstructed from amplitude-scaled versions of the SPFR at the central position (which lack the temporal sharpening of the depolarized component of trailing-edge SPFRs) do not show directional selectivity"
    - about:: [[motion detection]]
- Hyperpolarisation of T4 was hard to detect for brief flashes. ^c24
    - kind:: observation
    - where:: Methods, "Depolarization (Hyperpolarization) normalization"
    - quote:: "since hyperpolarization was hard to detect for brief flashes"
    - about:: [[visual interneuron responses]]
    - note:: The hyperpolarising map therefore uses only the two slowest flash durations.
- The model T4 is a passive, conductance-based cell on an EM reconstruction, with 99 excitatory and 55 inhibitory graded synapses (154 in all) spread along the dendrite in 11 intervals, 9 excitatory and 5 inhibitory per interval. ^c25
    - kind:: model
    - where:: Results, "A conductance-based simulation"; Methods, Conductance model, Model manipulations
    - quote:: "(99 excitatory and 55 inhibitory synapses)"
    - quote:: "Within an interval, we randomly selected a fixed number of dendritic sections Ne = 9 (Ni = 5)"
    - about:: [[visual system model]], [[graded transmission]], [[synapse count]]
    - note:: The placement is random; the synapse numbers are chosen by the authors, not counted from the reconstruction.
- In the model the excitatory reversal potential is 0 mV, the inhibitory −70 mV and the resting potential −65 mV. ^c26
    - kind:: model
    - where:: Methods, Conductance model; Supplementary Table 1
    - quote:: "The reversal potential for excitatory synapses was set to 0 mV and to −70 mV for inhibitory synapses. The resting membrane potential was set to −65 mV."
    - about:: [[visual system model]], [[resting membrane potential]], [[sign of transmission]]
- The model's membrane capacitance is fixed at 1 μF/cm². ^c27
    - kind:: model
    - where:: Methods, Conductance model
    - quote:: "For all simulations, C<sub>m</sub> was fixed at C<sub>m</sub> = 1 μF/cm<sup>2</sup>."
    - about:: [[visual system model]], [[membrane capacitance]]
- Each synapse's conductance is a pulse of the stimulus passed through a rise stage and then a decay stage, each a first-order low-pass filter, times a Gaussian weight along the dendrite's preferred-null axis. ^c28
    - kind:: model
    - where:: Methods, Conductance model
    - quote:: "\tau_{C,\mathrm{decay}}\frac{df_C(t,x^{*})}{dt}=-f_C(t,x^{*})+h_C(t,x^{*})"
    - quote:: "g_C(t,x^{*})=f_C(t,x^{*})a_C(x^{*})"
    - about:: [[visual system model]], [[synaptic time constant]]
    - note:: The input I_c is a unit pulse of the flash duration (20, 40, 80 or 160 ms), the same for all synapses in one of the intervals. The text says the optics and the cells upstream of T4 are not modelled but are implicitly in the fitted conductances ([[Gruntman 2018#^c37]]).
- In the first fitted solution the excitatory conductance has a rise time of 1.3 ms and a decay time of 6.2 ms, and the inhibitory one a rise of 1 ms and a decay of 307 ms. ^c29
    - kind:: model
    - where:: Supplementary Table 1, column S1
    - quote:: "Rise time of E conductance               |        1.3 |          1 | ms"
    - quote:: "Decay time of E conductance              |        6.2 |         87 | ms"
    - quote:: "Rise time of I conductance               |          1 |        152 | ms"
    - quote:: "Decay time of I conductance              |        307 |        154 | ms"
    - about:: [[visual system model]], [[synaptic time constant]]
    - note:: Fit bounds 1 to 600 ms for each, so the 1 ms values sit on the lower bound. Figure 5 is based on this solution.
- In the second fitted solution the excitatory conductance has a rise time of 1 ms and a decay time of 87 ms, and the inhibitory one a rise of 152 ms and a decay of 154 ms. ^c30
    - kind:: model
    - where:: Supplementary Table 1, column S2
    - quote:: "Rise time of E conductance               |        1.3 |          1 | ms"
    - quote:: "Decay time of E conductance              |        6.2 |         87 | ms"
    - quote:: "Rise time of I conductance               |          1 |        152 | ms"
    - quote:: "Decay time of I conductance              |        307 |        154 | ms"
    - about:: [[visual system model]], [[synaptic time constant]]
    - note:: The same table rows as the previous claim, read in the second value column. This solution also reproduces the measured flash responses and the moving bar responses (Supplementary Figure 6d,e,f).
- In both fitted solutions the excitatory conductance's spatial profile is broader (width 0.156 and 0.153 of the dendritic axis) and centred nearer the leading end (0.589 and 0.595) than the inhibitory one (width 0.103 and 0.1, centre 0.779 and 0.77). ^c31
    - kind:: model
    - where:: Supplementary Table 1
    - quote:: "Center location along dendrite (E)       |      0.589 |      0.595 | unitless"
    - quote:: "Width of conductance spatial profile (E) |      0.156 |      0.153 | unitless"
    - quote:: "Center location along dendrite (I)       |      0.779 |       0.77 | unitless"
    - quote:: "Width of conductance spatial profile (I) |      0.103 |        0.1 | unitless"
    - about:: [[visual system model]], [[retinotopic map]]
    - note:: Position is a fraction of the dendrite's length along its preferred-null axis, not a visual angle; 0 marks the leading end.
- The fitted membrane resistivity is printed as 10e4 Ω cm² in the first solution and 10e3 Ω cm² in the second; the axial resistivity is 100 Ω cm in both. ^c32
    - kind:: model
    - where:: Supplementary Table 1
    - quote:: "Membrane resistivity                     |       10e4 |       10e3 | Ωcm 2"
    - quote:: "Axial resistivity                        |        100 |        100 | Ωcm"
    - about:: [[visual system model]], [[membrane time constant]]
    - note:: The notation is ambiguous (10e4 can be 10^4 or 10^5; the bounds are 100 to 100K). With the capacitance of 1 μF/cm² the membrane time constant is, in our arithmetic, 10 ms if 10e4 means 10^4 and 100 ms if it means 10^5; the second solution gives 10 ms if 10e3 means 10^4 and 1 ms if it means 10^3.
- The fits fell into clusters: either fast (under 10 ms) excitatory time constants with a slow membrane time constant, or slower excitatory time constants with a negligible membrane time constant. ^c33
    - kind:: model
    - where:: Methods, Single compartment conductance model
    - quote:: "The solutions either had fast (&lt; 10 ms) time constants for E and slow membrane time constant (solution cluster 1), or slower E time constants and negligible membrane time constant (solution cluster 2)."
    - about:: [[visual system model]], [[membrane time constant]]
    - note:: Stated for the single-compartment model; the multi-compartment fit, per Supplementary Figure 6, also had distinct clusters. A third cluster did not account for trailing-side hyperpolarisation and was dropped.
- The model was fitted to responses to flashes at single positions and then, with no change of parameters, predicted the moving bar responses, which were not used in the fit. ^c34
    - kind:: model
    - where:: Results, "A conductance-based simulation"
    - quote:: "we fit our model’s parameters using responses to stationary stimuli (the SPFRs), but used the model to predict the responses to an independent motion stimulus (the moving bar responses)"
    - about:: [[visual system model]], [[motion detection]]
- The model reproduces the dynamics of the T4 moving bar responses qualitatively and the size of the directionally selective responses quantitatively at all tested speeds, and does so better than the sum of single position responses. ^c35
    - kind:: model
    - where:: Results, "A conductance-based simulation"; Figure 5b-d
    - quote:: "the simulated responses more accurately reproduced the measured responses to both PD and ND motion"
    - quote:: "quantitatively reproduced the magnitude of the directionally selective responses"
    - about:: [[visual system model]], [[motion detection]]
    - note:: No error value is given in the text; the comparison is in Figure 5 and Supplementary Figure 6, not read on the page.
- With all inhibitory conductance changes set to zero, the model's directional selectivity index is abolished at all speeds. ^c36
    - kind:: model
    - where:: Results, "A conductance-based simulation"; Figure 5d
    - quote:: "the DSI of the simulated T4 is abolished at all speeds"
    - about:: [[visual system model]], [[motion detection]], [[sign of transmission]]
- The model does not represent the optics or the cells upstream of T4; they are taken to be implicit in the fitted conductance time courses. ^c37
    - kind:: model
    - where:: Methods, Conductance model
    - quote:: "while we are not explicitly modelling the optical and neuronal pre-filtering that is upstream of T4, these details are implicitly incorporated into the model"
    - about:: [[visual system model]]
- Putting all 154 synapses at the base of the dendrite, or using a single-compartment cell, gives results almost indistinguishable from the full model; the authors conclude the dendrite's role is to collect inputs over a small region of the eye. ^c38
    - kind:: model
    - where:: Results, "A conductance-based simulation"; Figure 5d
    - quote:: "we found that these simulation results were almost indistinguishable from the unmodified simulation"
    - quote:: "this simpler model reproduces the moving bar responses of T4 with only negligible differences to the multi-compartment simulation results"
    - about:: [[visual system model]], [[motion detection]]
    - note:: The conclusion is the authors' interpretation ("the critical role of T4's elaborate and directional dendrite is limited to collecting different input signals across a small region of the fly's eye").
- The single-compartment model is C dV/dt = −g_L (V − V_L) − g_E (V − V_E) − g_I (V − V_I), with the time constant C/g_L. ^c39
    - kind:: model
    - where:: Methods, Single compartment conductance model
    - quote:: "C_M\frac{dV(t)}{dt}=-g_L(V(t)-V_L)-g_E(t)(V(t)-V_E)-g_I(t)(V(t)-V_I)"
    - quote:: "resulting in the integration time constant of the neuron $\tau_V=C_M/g_L)$"
    - about:: [[visual system model]], [[membrane time constant]], [[graded transmission]]
- The directional selectivity index is (R(PD) − R(ND)) / R(PD), each response taken as the 0.995 quantile of the trace in the stimulus window. ^c40
    - kind:: definition
    - where:: Methods, "DSI calculation"
    - quote:: "Direction selectivity index was defined as $R(PD)-R(ND)/R(PD)$, with each response defined as the 0.995 quantile (a robust estimate of the max) within the stimulus presentation window."
    - about:: [[motion detection]]
    - note:: Printed without brackets; read as the difference over R(PD), as is usual.
- Onset time of a flash response is the time from stimulus presentation (corrected for a small display latency) at which the response crosses 0.5 times the baseline standard deviation, a threshold that did not exceed 0.5 mV; decay time is the time from 80% to 20% of the maximal response. ^c41
    - kind:: definition
    - where:: Methods, "Onset time calculation", "Decay time calculation"
    - quote:: "Onset time was defined as the time from stimulus presentation (after it was corrected for a small display latency) in which the response crossed 0.5 × baseline S.D. This threshold value did not exceed 0.5mV."
    - quote:: "The decay time (from 80% to 20% of maximal response)"
    - about:: [[visual interneuron responses]]
- A receptive field of T4 about 20° wide was measured, which the authors set beside an arbor of 3 to 4 columns of about 5° each. ^c42
    - kind:: measurement
    - where:: Discussion, "Anatomical studies"; Figure 2
    - quote:: "which given the ~5° visual angle per column, corresponds well to our measured RF width of ~20° (Fig. 2)"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - note:: The "~5° visual angle per column" is stated without a measurement here; the 3 to 4 columns is cited from another study (see Leads).
- The arrangement of cholinergic and GABAergic inputs on the T4 dendrite, as the authors read it from earlier anatomy, agrees with leading-side excitation and trailing-side inhibition measured here. ^c43
    - kind:: interpretation
    - where:: Discussion, "Anatomical studies"
    - quote:: "This anatomical arrangement agrees remarkably well with the functional organization of our measured T4 receptive field, with leading-side excitation and trailing-side inhibition."
    - about:: [[motion detection]], [[sign of transmission]]
    - note:: Cell types in the text: Mi1 and Tm3 (cholinergic) and Mi4, C3, CT1 (GABAergic); the anatomy is from other studies (Leads).
- The authors found no evidence for the three signatures of a Hassenstein-Reichardt detector in T4: excitatory input across the receptive field, a delayed leading side, and enhanced preferred-direction response. ^c44
    - kind:: interpretation
    - where:: Discussion, "Synthesis"
    - quote:: "We did not find evidence for any of these properties"
    - about:: [[motion detection]]
- In T4 directional selectivity is already present in the superposition of responses to stationary stimuli, unlike in the Barlow-Levick model, which needs a strong nonlinearity. ^c45
    - kind:: interpretation
    - where:: Discussion, "Synthesis"
    - quote:: "our T4 results show that directional selectivity is already present in the superposition of the stationary stimulus responses"
    - about:: [[motion detection]]
- The T4 nonlinearity is a suppressing one, approximated by a passive biophysical model, where the Adelson-Bergen model has a static amplifying one. ^c46
    - kind:: interpretation
    - where:: Discussion, "Synthesis"
    - quote:: "we measure a suppressing nonlinearity, which is well approximated with a simplified passive, biophysical model"
    - about:: [[motion detection]], [[visual system model]]
- With negligible membrane time constant, the relative membrane potential change is (E − αI)/(1 + E + I), with α = (V_L − V_I)/(V_E − V_L), E = g_E/g_L, I = g_I/g_L; this is the expression used in the summary schematic. ^c47
    - kind:: model
    - where:: Methods, Single compartment conductance model; Figure 6d
    - quote:: "\mathrm{\Delta}V(t)\equiv \frac{V(t)-V_L}{V_E-V_L}\cong \frac{E(t)-\alpha I(t)}{1+E(t)+I(t)}"
    - about:: [[visual system model]], [[graded transmission]], [[motion detection]]
    - note:: With the values of [[Gruntman 2018#^c26]], α = (−65 + 70)/(0 + 65) = 5/65, about 0.077 (our arithmetic).
- A response to two sets of conductances can be larger than the sum of the responses to each, when one is hyperpolarising and the other depolarising, under a condition on the conductances. ^c48
    - kind:: model
    - where:: Methods, Single compartment conductance model
    - quote:: "under some conditions it is possible to obtain a supralinear response to the superposition of the two sets of conductances"
    - about:: [[visual system model]], [[graded transmission]]
- Calcium imaging may show an enhancement of the preferred-direction response that the underlying voltage does not have, because the transformation from potential to calcium signal is likely superlinear. ^c49
    - kind:: interpretation
    - where:: Discussion; Supplementary Figure 7
    - quote:: "measured calcium responses may appear enhanced when compared to their summed components, even though the underlying voltage response does not show this enhancement"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: Shown by squaring the voltage responses (3 cells); the authors say the difference from other studies is most likely stimulus design.
- T5 cells, the OFF direction-selective cells, may compute directional selectivity by the same simple mechanism as T4. ^c50
    - kind:: interpretation
    - where:: Discussion, "Spatiotemporal receptive fields of T4 cells"
    - quote:: "it is possible that T5 neurons compute directional selectivity using the same simple mechanism that we have established here for T4 neurons"
    - about:: [[motion detection]]
    - note:: No T5 was recorded.

## Leads

- Anatomy of the inputs of T4: Takemura 2017 (eLife 6, doi 10.7554/eLife.24394) and Takemura 2013 (Nature 500:175) for the spatially offset inputs from distinct columnar cell types; the text says Mi1 and Tm3 (cholinergic) synapse onto T4 in the central to distal part of the arbor and Mi4, C3 and CT1 (GABAergic) onto the base, citing Strother 2017 (Neuron 94:168), Takemura 2017, Pankova and Borst 2017 (J Exp Biol 220:1405) and Long 2017 (Nat Methods 14:703). TmY15 is named as another candidate inhibitory input.
- Arbor of T4 spans 3 to 4 columns: Fischbach and Dittrich 1989 (Cell Tissue Res 258:441).
- T4 to T4 connections, only between cells of the same tuning and in the direction of motion: Takemura 2017.
- Silencing Mi4 does not reduce directional selectivity, and blocking T4 synaptic transmission does not much reduce T4's directional selectivity: Strother 2017; Haag, Arenz, Serbe, Gabbiani, Borst 2016 (eLife 5, doi 10.7554/eLife.17421); Haag, Mishra, Borst 2017 (eLife 6:e29044).
- Calcium imaging of T4 with preferred-direction enhancement or both enhancement and null-direction suppression: Fisher 2015 (Neuron 88:390), Salazar-Gatzimas 2016 (Neuron 92:227), Leong 2016 (J Neurosci 36:8078), Haag 2016, Haag 2017.
- T5 receptive fields and its inputs: Serbe 2016 (Neuron 89:829), Shinomiya 2014 (Curr Biol 24:1062); no small-field inhibitory inputs to T5 are named by the text.
- Four T4 subtypes tuned to four cardinal directions: Takemura 2013, Maisak 2013 (Nature 500:212), Fischbach and Dittrich 1989.
- Contribution of several cell types (at least Mi1 and Tm3) to ON excitation: Takemura 2017 and the functional studies Behnia 2014, Strother 2017, Ammer 2015, Serbe 2016, Arenz 2017 and Mauss 2015.
- Supplementary file 1 (the Word document, `data/supplementary/NIHMS919456-supplement-1.docx`) holds the supplementary figures and legends; the legends are in the main text and were read there, the figures' images were not looked at.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41593-017-0046-4
- By Europe PMC's record: Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila. *Nature neuroscience*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5967973.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5967973.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 44, of which displayed: 11
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41593-017-0046-4.pdf`: the journal's PDF, from https://www.nature.com/articles/s41593-017-0046-4.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 14 files, 12.7 MB. 12 are images (the article's figures among them).
- The other files: `NIHMS919456-supplement-1.docx`, `NIHMS919456-supplement-2.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityThe data used to generate the primary results of this study are available here: https://doi.org/10.25378/janelia.5576101The split-GAL4 driver used to target T4 cells (SS02344: VT015785-p65ADZp (attP40); R42F06-ZpGdbd (attP2)) generously provided by Aljoscha Nern in Gerry Rubin’s lab (line details with expression data available from http://splitgal4.janelia.org/).A Life Science Reporting Summary is included. Code AvailabilityThe essential code used to generate the primary results and conduct the simulations for this study are available here: https://figshare.com/projects/Gruntman_et_al_2017_Data/26347"
- https://doi.org/10.25378/janelia.5576101: figshare record 5576101: fetched into `data/figshare-5576101/`: 1 files, 2,708 MB, each with the record's md5
- http://splitgal4.janelia.org/: named in the statement; not fetched.
- https://doi.org/10.25378/janelia.5576101The: figshare record 5576101: fetched into `data/figshare-5576101/`: 1 files, 2,708 MB, each with the record's md5
- https://figshare.com/projects/Gruntman_et_al_2017_Data/26347: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS919456-supplement-1.docx` → `NIHMS919456-supplement-1.md` beside it: 69,398 characters.
- `data/supplementary/NIHMS919456-supplement-2.pdf` → `NIHMS919456-supplement-2.md` beside it: 2,571 characters from 1 pages.
