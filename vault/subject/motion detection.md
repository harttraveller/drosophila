---
kind: subject
type: behaviour
aliases: [T4 and T5, elementary motion detector]
---
How the direction of image motion is computed in T4 and T5 from their inputs, and what the motion-sensitive cells after them do.

## What the sources say

*2026-11-24, from 17 sources.*

**Where they agree**

- **T4 is the ON (bright-edge) detector and T5 the OFF (dark-edge) detector** ([[Zhao 2025#^c31]], [[Matsliah 2024#^c14]], [[Klapoetke 2017#^c02]]). Each comes in four subtypes that prefer four directions and end in four lobula plate layers ([[Klapoetke 2017#^c01]], [[Klapoetke 2017#^c03]], [[Zhao 2025#^c35]], [[Nern 2025#^c11]]). This is wiring and labelling, not a voltage.
- **The cells before T4 and T5 are not direction selective.** Mi1, Tm3, Tm1 and Tm2 gave the same response amplitude to a bar in every direction, in whole-cell recordings at the cell body of a fly, 2 to 3 cells each ([[Behnia 2014#^c10]]). A review reports that direction selectivity first arises in the T4 and T5 dendrites ([[Currier 2023#^c90]]).
- **T4 itself is direction selective in voltage.** In whole-cell recordings from 17 T4 cells a bright bar gave small depolarisations to most directions and large ones within about 90 degrees of the preferred ([[Gruntman 2018#^c05]]); the selectivity index was above zero at all four bar speeds and was stronger at the two slower ones ([[Gruntman 2018#^c06]], [[Gruntman 2018#^c07]]).
- **A T4 dendrite reads several columns.** It spans about six medulla columns ([[Nern 2025#^c10]], [[Zhao 2025#^c38]]). Its inputs sit at different places along the dendrite ([[Zhao 2025#^c43]]). A review reports leading-edge, centre and trailing-edge inputs: Mi9, Mi1 and Tm3, and Mi4, CT1 and C3 for T4; Tm9, Tm1, Tm2 and Tm4, and CT1 for T5 ([[Currier 2023#^c88]]).
- **Every detector needs two spatially separated inputs with different timing**, as a model statement ([[Currier 2023#^c92]]), and the fly data are read in that frame by [[Behnia 2014#^c35]], [[Clark 2011#^c29]] and [[Gruntman 2018#^c14]].

**What was measured in the fly, and the numbers a graded unit could be built from**

Time to peak of the filter fitted to each cell's voltage response to full-field noise (50% contrast, correlation time 10 ms), whole-cell at the cell body, awake fly ([[Behnia 2014#^c15]] to [[Behnia 2014#^c18]]):

| Cell | Pathway | Filter peak after contrast change | Claim |
|---|---|---|---|
| Mi1 | ON | 71 ms (SEM 3.8) | [[Behnia 2014#^c15]] |
| Tm3 | ON | 53 ms (SEM 5.2) | [[Behnia 2014#^c16]] |
| Tm1 | OFF | 56 ms (SEM 3.8) | [[Behnia 2014#^c17]] |
| Tm2 | OFF | 43 ms (SEM 2.7) | [[Behnia 2014#^c18]] |

- Mi1 peaks 18 ms after Tm3 and Tm1 13 ms after Tm2 ([[Behnia 2014#^c19]], [[Behnia 2014#^c20]]). The recordings are at the cell body, so the delay at the synapses onto T4 and T5 may be longer ([[Behnia 2014#^c35]]).
- The same four cells respond with partial half-wave rectification: different gains for increments and decrements, less in Mi1 and Tm3 than in Tm1 and Tm2 ([[Behnia 2014#^c31]], [[Behnia 2014#^c32]]). The authors read their filters as band-pass ([[Behnia 2014#^c33]]). A review reports Mi1, Tm3, Tm1, Tm2 and Tm4 as fast and biphasic and Mi4, Mi9 and Tm9 as slow and monophasic ([[Currier 2023#^c70]], [[Currier 2023#^c77]]).
- **No claim on this page gives a resting voltage, a membrane time constant, or whether any of these cells release transmitter at rest.** Every claim above is for the response to a stimulus.
- **Behaviour gives a delay, not a cell's property.** Turning behaviour fitted by a correlator gave a delay filter peaking near 25 ms ([[Clark 2011#^c30]]), responses to the joint contrast of two bars at delays of 20 to 30 ms ([[Clark 2011#^c29]]), and a delay arm that carries contrast for at least one second ([[Clark 2011#^c35]]).
- **In a T4 cell**, the onset time of a flash response is constant across the receptive field while the decay time depends on position ([[Gruntman 2018#^c15]]). Fast excitation on the leading side and slower inhibition on the trailing side explain this, not a delay between offset inputs ([[Gruntman 2018#^c16]], an interpretation). The leading side alone is blind to motion; selectivity needs the trailing side and arises by suppression of the null-direction response ([[Gruntman 2018#^c19]]).
- **Adaptation** (calcium imaging, not voltage, except 3 whole-cell Mi1 cells): L5, Mi1 and Mi4 adapt most, all in the ON pathway ([[Matulis 2020#^c06]]); Tm2 adapted somewhat and Tm1, Tm4 and Tm9 less ([[Matulis 2020#^c07]]). With flicker added, the 1 Hz response fell in Mi1 and was nearly constant in Tm3 ([[Matulis 2020#^c46]]), and T5 adapted less than T4 ([[Matulis 2020#^c47]]). Mi1 did not change its kinetics with its gain ([[Matulis 2020#^c50]]). That T4's fall follows from Mi1's loss of gain is not proved ([[Matulis 2020#^c48]]).
- **Rectification sits at calcium.** In voltage and calcium imaging with indicators, Tm3 calcium is half-wave rectified (depolarisation gives large rises, hyperpolarisation small falls) ([[Yang 2016#^c39]]). The authors say selectivity arises where voltage becomes calcium and is stronger in calcium than in voltage ([[Yang 2016#^c44]], [[Yang 2016#^c46]]). A calcium signal is not release.
- **Population tuning** (calcium, T4/T5 terminals, 14 flies, 3537 units): tuning is not uniform around the circle ([[Henning 2022#^c05]]), and cells fall into six classes tuned to the diagonals of the eye's hexagonal array ([[Henning 2022#^c12]], [[Henning 2022#^c31]]). Near the eye's centre the four T4 types match four cardinal directions, but over a spherical eye they cannot stay orthogonal ([[Zhao 2025#^c36]], [[Zhao 2025#^c37]]). The lobula plate's axes lie at 45 degrees to the horizontal ([[Klapoetke 2017#^c09]]).
- **Downstream cells** (recordings in the fly): HS cells depolarise to front-to-back and hyperpolarise to back-to-front motion, to retinal movements under 1 degree ([[Fenk 2022#^c26]], [[Fenk 2022#^c27]]). H2 is a spiking wide-field cell fed by T4b and T5b, and its subthreshold responses give the same preferred direction as its spikes ([[Zhao 2025#^c44]], [[Zhao 2025#^c49]]). LPi4-3 is directionally selective and is concluded to inhibit LPLC2 ([[Klapoetke 2017#^c15]], [[Klapoetke 2017#^c20]]; calcium and optogenetics). The LPi family is proposed to give opponency, and some Y and Tlp types are predicted glutamatergic ([[Matsliah 2024#^c25]]).

**Where they differ**

- **How T4 turns timing into direction.**
  - Voltage in T4 shows no sign of a Hassenstein-Reichardt detector: no excitation across the field, no delayed leading side, no preferred-direction enhancement ([[Gruntman 2018#^c44]]). Setting all inhibitory conductances to zero in a model fitted to these cells abolishes the index at every speed ([[Gruntman 2018#^c36]]). The summed single-position responses give about half the measured index ([[Gruntman 2018#^c21]]); the rest is suggested to be shunting ([[Gruntman 2018#^c22]]).
  - A correlator built from the measured Mi1 and Tm3 (or Tm1 and Tm2) filters peaks near 1 Hz ([[Behnia 2014#^c40]], a model), and the authors suggest Mi1 and Tm3 could meet T4 with opposite signs ([[Behnia 2014#^c39]]).
  - A trained network of non-spiking threshold-linear units reaches fast excitation plus offset delayed inhibition on its own ([[Lappalainen 2024#^c61]]), and shows null suppression and no preferred-direction enhancement ([[Lappalainen 2024#^c71]]). That is a model's result, not a fit to T4 voltage.
  - Models with preferred-direction enhancement: release of Mi9's glutamate inhibition raises T4's input resistance and so amplifies Mi1 and Tm3 ([[Fendl 2020#^c30]]); multiplicative disinhibition drives it in T4 ([[Vieira 2026#^c17]]). Both are interpretations. Gruntman says calcium may show an enhancement the voltage lacks ([[Gruntman 2018#^c49]]). A review reports evidence for enhancement or suppression, by method and stimulus ([[Currier 2023#^c94]]).
  - A model T5 gets direction from the window current of axonal Para channels, with no imposed multiplication ([[Vieira 2026#^c13]], [[Vieira 2026#^c30]], [[Vieira 2026#^c35]]); the enhancement in T5 is called of elusive mechanism ([[Vieira 2026#^c16]]).
- **Whether L1 is ON and L2 OFF.** Behaviour with each lamina cell silenced finds no ON/OFF split: L1 and L2 each carry both signs, the difference being in reverse-phi responses ([[Clark 2011#^c16]], [[Clark 2011#^c36]], [[Clark 2011#^c39]]). Voltage imaging reads an inversion from L1 to Mi1 and Tm3 and none from L2 to Tm1 and Tm2 ([[Yang 2016#^c24]], [[Yang 2016#^c47]]). The authors of [[Behnia 2014#^c38]] say the asymmetric responses support separate ON and OFF channels. These rest on different methods (walking, imaging, patch).
- **How short the delays are.** The measured 13 to 18 ms differences are about ten times smaller than in idealised models ([[Behnia 2014#^c34]]), and the classical correlator's 1 Hz optimum needs a time constant near 150 ms ([[Behnia 2014#^c43]]). A model with two low-pass filters of 40 and 55 ms gives about 2 Hz ([[Behnia 2014#^c45]]). Models choose their own values: 200 ms ([[Matulis 2020#^c51]]), 200 ms arms at 25 degrees per second ([[Vieira 2026#^c26]], [[Vieira 2026#^c25]]).
- **Spatial sampling.** Gruntman sets the T4 receptive-field offset (6 degrees) beside the angle between ommatidia ([[Gruntman 2018#^c14]]). Walking and eye-movement responses invert at 5 to 10 degrees and show no consistent response finer than twice that angle ([[Fenk 2022#^c17]], [[Fenk 2022#^c21]]; spatial aliasing is predicted by [[Fenk 2022#^c18]]). In a flight simulator every tested fly followed bars down to about 1 degree with no sign of aliasing ([[Juusola 2017#^c39]]). These two do not agree for the same angles; the behaviours differ.

**What models assume or give, apart from measurements**

- A trained model gives Mi1, Tm3 and Mi4 a brief depolarisation to an ON flash, Mi9 a hyperpolarisation, and Tm1, Tm2, Tm9 and CT1(Lo1) a brief hyperpolarisation ([[Lappalainen 2024#^c50]], [[Lappalainen 2024#^c52]], [[Lappalainen 2024#^c53]]). Mi1 and Tm3 excite T4 whichever way the stimulus moves ([[Lappalainen 2024#^c64]]), and the null-direction suppression comes mainly from when Mi4 inhibition arrives ([[Lappalainen 2024#^c62]]). Its Tm9 input to T5 was replaced by a Gaussian, because the reconstruction did not capture the asymmetry ([[Lappalainen 2024#^c59]]).
- A conductance model of the optic lobe finds that high-pass filtering in the lamina matters most for the later dynamics, and that the H-current in L1 and L2 decides whether the medulla cells feeding T4 and T5 are transient or sustained ([[Borst 2025#^c42]], [[Borst 2025#^c43]]). Its HCN-knockdown prediction is not tested here ([[Borst 2025#^c48]]).
- Perfect contrast adaptation, modelled by rescaling, improves a correlator's reading of velocity on natural scenes ([[Matulis 2020#^c55]]).

**Not settled by these**

- Whether T4 and T5 fire spikes is left open: the sodium channel Para lies in their axonal fibres ([[Fendl 2020#^c37]]). Their transmission by graded potentials is inferred from recordings at the cell body ([[Vieira 2026#^c01]]).
- Whether Mi1 and Tm3 are delayed relative to each other enough, and in which direction, at the synapse onto T4 ([[Behnia 2014#^c35]]).
- Whether the preferred-direction enhancement exists in voltage ([[Gruntman 2018#^c49]], [[Currier 2023#^c94]]).
- Whether metabotropic receptors add a synaptic delay ([[Fendl 2020#^c34]]), against the fast ionotropic receptors found ([[Fendl 2020#^c33]]).
- Whether T5 works as T4 does ([[Gruntman 2018#^c50]]: suggested, not shown). No claim here is a T5 voltage recording.

**Against the model's assumption** (one spiking unit, one time constant, one sign per transmitter)

- A fixed 20 ms low-pass unit cannot give the biphasic, band-pass filters measured in Mi1, Tm3, Tm1 and Tm2 ([[Behnia 2014#^c33]]), nor the hyperpolarisations a model gives to an ON flash ([[Lappalainen 2024#^c53]]).
- A connection's sign is not set by the sender's transmitter alone: the lamina-to-medulla step inverts the voltage in one pathway and preserves it in the other ([[Yang 2016#^c24]], an interpretation).
- Direction in T4 rests on inhibition arriving later and from the trailing side ([[Gruntman 2018#^c16]], [[Gruntman 2018#^c36]]). A spiking, rectified unit would lose the shunting that carries about half of the selectivity ([[Gruntman 2018#^c21]], [[Gruntman 2018#^c22]]).

**For it**

- Acetylcholine excites and GABA inhibits in the cells that make T4's centre and trailing inputs, as a review reports ([[Currier 2023#^c71]], [[Currier 2023#^c72]]). Receptor expression read in fixed brains is consistent: cholinergic Dα7 at the centre of the dendrites, Rdl on the null side ([[Fendl 2020#^c31]], [[Fendl 2020#^c32]]).
- **Glutamate inhibits on T4**, by an interpretation from the presence of GluClα, not from a recording ([[Fendl 2020#^c29]]). This is one cell type's result and bears on the question whether glutamate excites or inhibits elsewhere.
- A non-spiking T4 and T5 is the reading of [[Vieira 2026#^c01]] and [[Vieira 2026#^c35]] (a model), and a graded unit is what [[Gruntman 2018#^c47]] and [[Gruntman 2018#^c34]] fitted to T4 voltage.

## In the project

- The simulation does not compute motion. The harness works it out from the geometry of the scene and puts it on T4, T5 and other cells ([[limitations#^E1|limitation E1]]; [[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]).
- With the cells of the optic lobes marked graded, a step of light over the whole eye moves T4 and T5 by under 0.5 mV ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]). No moving stimulus has been put on graded cells: that needs light on every column ([[Q023 photoreceptor columns|Q023]], step 4).

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c10|c10]] *observation*. The amplitude of the response of Mi1, Tm3, Tm1 and Tm2 to a moving bar does not depend on the direction of motion: they are not direction selective.
- [[Behnia 2014#^c15|c15]] *measurement*. The Mi1 filter peaks on average 71 ms (SEM 3.8 ms) after a contrast change.
- [[Behnia 2014#^c16|c16]] *measurement*. The Tm3 filter peaks on average 53 ms (SEM 5.2 ms) after a contrast change.
- [[Behnia 2014#^c17|c17]] *measurement*. The Tm1 filter peaks on average 56 ms (SEM 3.8 ms) after a contrast change.
- [[Behnia 2014#^c18|c18]] *measurement*. The Tm2 filter peaks on average 43 ms (SEM 2.7 ms) after a contrast change.
- [[Behnia 2014#^c19|c19]] *measurement*. The Mi1 filter peaks 18 ms later than the Tm3 filter.
- [[Behnia 2014#^c20|c20]] *measurement*. The Tm1 filter peaks 13 ms later than the Tm2 filter.
- [[Behnia 2014#^c31|c31]] *interpretation*. The authors call the different gains for increments and decrements partial half-wave rectification.
- [[Behnia 2014#^c32|c32]] *interpretation*. The authors take the more linear responses of Mi1 and Tm3, compared with Tm1 and Tm2, to be why the light-edge model is less selective.
- [[Behnia 2014#^c33|c33]] *interpretation*. The filters of Mi1 and Tm3, and of Tm1 and Tm2, act as band-pass filters: they suppress high-frequency input.
- [[Behnia 2014#^c34|c34]] *interpretation*. The delay between Mi1 and Tm3 (and Tm1 and Tm2) is roughly ten times smaller than the delay of the idealised motion detector models that fit many experiments.
- [[Behnia 2014#^c35|c35]] *interpretation*. The authors point out that the recordings are at the cell body and the synapses onto T4 and T5 may add delay, so the true delays between the channels may be longer.
- [[Behnia 2014#^c37|c37]] *interpretation*. Mi1 and Tm3 together with L1 are placed in the light-edge pathway and Tm1 and Tm2 with L2 in the dark-edge pathway, the authors' scheme.
- [[Behnia 2014#^c38|c38]] *interpretation*. The authors say the asymmetric responses to increments and decrements support separate ON and OFF channels.
- [[Behnia 2014#^c39|c39]] *interpretation*. If Mi1 is delayed relative to Tm3, direction selectivity in T4 could arise by combining the two with opposite signs onto T4, one inhibitory and one excitatory.
- [[Behnia 2014#^c40|c40]] *model*. A correlator model whose two inputs are the measured Mi1 and Tm3 filters and nonlinearities has its peak response at about 1 Hz when driven by moving sine waves of 20% contrast; so does one built from Tm1 and Tm2.
- [[Behnia 2014#^c41|c41]] *interpretation*. The authors say this temporal-frequency optimum compares favourably with those measured in blowflies and Drosophila.
- [[Behnia 2014#^c42|c42]] *model*. In the model, the Tm1/Tm2 correlator is highly selective for dark edges over a range of speeds, and the Mi1/Tm3 correlator is only mildly selective for light edges.
- [[Behnia 2014#^c43|c43]] *model*. In the classical correlator one input is unfiltered and the other is low-pass filtered with time constant tau, and the maximum response is at a frequency of 1/(2 pi tau), 1 Hz when tau is about 150 ms.
- [[Behnia 2014#^c44|c44]] *model*. In the model, a timing difference of about 15 ms between two band-pass input channels can give a temporal-frequency optimum of 1 Hz.
- [[Behnia 2014#^c45|c45]] *model*. In the toy model with two first-order low-pass filters, time constants 40 and 55 ms, which roughly match the peak times found in Tm2 and Tm1, the optimum is about 2 Hz.
- [[Behnia 2014#^c46|c46]] *model*. Many pairs of low-pass time constants give an optimum in the range 1 to 3 Hz.
- [[Behnia 2014#^c47|c47]] *model*. Much of the fall of the model response at high frequencies comes from the low-pass character of the filters rather than from the phase term.
- [[Behnia 2014#^c48|c48]] *model*. The phase term of the model is 0.1 to 0.4 for the two measured filter pairs around 1 Hz.
- [[Behnia 2014#^c52|c52]] *model*. The model output combines the four filtered signals in the antisymmetric way of the correlator: the product of the second filter at one input and the first at the other, less the mirror product.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c42|c42]] *interpretation*. High-pass filtering within the lamina seems to be the most critical for the dynamics of the medulla and lobula neurons after it.
- [[Borst 2025#^c43|c43]] *interpretation*. Differences in the intrinsic membrane properties of L1 to L3 are most critical for the dynamics of all later medulla neurons; the H-current in L1 and L2 but not L3 decides whether the medulla neurons feeding T4 (ON) and T5 (OFF) are transient or sustained.
- [[Borst 2025#^c48|c48]] *interpretation*. The model predicts that knocking down the HCN channel by RNAi should alter the response dynamics of columnar medulla neurons and strongly impair direction selectivity in T4 and T5.

### [[Clark 2011]]

Drosophila melanogaster, sex and age not stated. Tethered flies walking on an air-suspended ball (turning), at 34 °C; two-photon imaging of the calcium indicator TN-XXL in L1 and L2 axon terminals in the medulla, with stimuli at 575 nm. Genetic silencing of L1 or L2 with shibire-ts. Plus a numerical model of an array of Hassenstein-Reichardt correlators.

- [[Clark 2011#^c16|c16]] *interpretation*. The authors find no evidence that edge selectivity arises from L1 passing contrast increases and L2 passing contrast decreases.
- [[Clark 2011#^c20|c20]] *interpretation*. The authors conclude that the fly's visual system is not organised into ON and OFF pathways in which L1 and L2 carry only increases and decreases of contrast respectively.
- [[Clark 2011#^c21|c21]] *interpretation*. The authors conclude that the rectification the correlator needs is not in L1 or L2 and so must be in the circuitry after them.
- [[Clark 2011#^c22|c22]] *observation*. Silencing synaptic output of L1 and L2 together with shibire-ts strongly suppresses turning to wide-field motion.
- [[Clark 2011#^c23|c23]] *observation*. Silencing only L2 slightly reduces turning to dark edges and leaves turning to light edges and to a square-wave cylinder largely intact.
- [[Clark 2011#^c24|c24]] *observation*. Silencing only L1 almost eliminates turning to light edges and leaves turning to dark edges and to a cylinder intact.
- [[Clark 2011#^c25|c25]] *observation*. With light and dark edges moving in opposite directions at equal speed (no net luminance change), control flies turned only slightly, in the direction of the light edge.
- [[Clark 2011#^c26|c26]] *observation*. With that stimulus flies with only L1 active turned with the light edges and flies with only L2 active turned with the dark edges.
- [[Clark 2011#^c27|c27]] *observation*. The edge preference of the L1 and L2 pathways is about the same when luminance is lowered tenfold.
- [[Clark 2011#^c28|c28]] *interpretation*. The authors conclude that L1 and L2 are preferentially required for the motion of light and dark edges respectively.
- [[Clark 2011#^c29|c29]] *measurement*. Flies given bar pairs whose two bars change contrast independently respond to the joint contrast of the two bars, correlated at delays of 20 to 30 ms, and do not respond to either bar alone.
- [[Clark 2011#^c30|c30]] *measurement*. The delay filter of the correlator fitted to turning behaviour peaks near 25 ms.
- [[Clark 2011#^c31|c31]] *observation*. The turning response is linearly related to the response predicted from the correlator's kernel, consistent with a response to the product of contrasts.
- [[Clark 2011#^c32|c32]] *observation*. Turning to a rotating grating rises with temporal contrast frequency and falls off at high frequencies, at both spatial frequencies tried (60 and 20 degree period square waves).
- [[Clark 2011#^c33|c33]] *observation*. Flies turn in the direction predicted for sequential brightening of two neighbouring bars or sequential darkening ("phi"), and in the opposite direction for one bar brightening then the other darkening ("reverse phi").
- [[Clark 2011#^c34|c34]] *measurement*. The size of the turn to these four bar sequences stays the same when the delay between the first bar and the second is one second.
- [[Clark 2011#^c35|c35]] *interpretation*. The authors conclude that the delay arm of the correlator can carry contrast information for at least one second.
- [[Clark 2011#^c36|c36]] *observation*. Flies with only L1 or only L2 functional respond strongly to both sequential bright-bright and sequential dark-dark bar pairs.
- [[Clark 2011#^c37|c37]] *observation*. Flies with only L1 functional lose the response to the bright-then-dark reverse-phi stimulus but keep the response to dark-then-bright.
- [[Clark 2011#^c38|c38]] *observation*. Flies with only L2 functional respond strongly to the bright-then-dark reverse-phi stimulus and only weakly to dark-then-bright.
- [[Clark 2011#^c39|c39]] *interpretation*. The authors conclude that both L1 and L2 convey information on both positive and negative contrast changes to motion detection, the difference between them lying in the reverse-phi responses.
- [[Clark 2011#^c40|c40]] *interpretation*. A moving light edge or dark edge produces in two neighbouring points both a phi correlation and a reverse-phi correlation in the opposite direction; the reverse phi is specific to the edge type (dark-bright for a light edge, bright-dark for a dark edge).
- [[Clark 2011#^c41|c41]] *model*. The model is an array of correlators whose four multiplications of filtered input are weighted differently in the L1 and L2 pathways, using the measured weights of the unit computations; the two pathways differ in nothing else.
- [[Clark 2011#^c43|c43]] *model*. The model uses the delay filter and the behavioural response filter measured in wild-type flies.
- [[Clark 2011#^c45|c45]] *model*. The high-pass filter is placed on the undelayed arm of the correlator so that the signal there falls to zero over a short time; without it, the two pathways would be expected to turn the fly toward static spatial gradients.
- [[Clark 2011#^c46|c46]] *definition*. Edge selectivity is defined as the integrated light-edge response minus the integrated dark-edge response, divided by their sum.
- [[Clark 2011#^c48|c48]] *model*. The modelled edge selectivity of the L1 and L2 pathways is close to the measured, with L1 slightly more selective than observed and L2 slightly less.
- [[Clark 2011#^c49|c49]] *model*. The model's edge selectivity is relatively insensitive to its other parameters as long as the high-pass filters act over short times (under 100 ms), and weighting the phi stimuli equally while weighting the reverse phi differently is enough to produce it.
- [[Clark 2011#^c50|c50]] *interpretation*. The authors conclude that an array of correlators weighted asymmetrically between the two pathways is sufficient to produce the edge-selective responses of the L1 and L2 pathways.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c55|c55]] *interpretation*. L1, L2 and L3 each carry information needed for both the ON and the OFF motion pathways, L3 especially in dim light.
- [[Currier 2023#^c56|c56]] *interpretation*. Rescuing ort in only L1, L2 or L3 of ort mutants restores motion processing under some conditions, which suggests partial redundancy.
- [[Currier 2023#^c57|c57]] *observation*. Silencing L4 gave no effect on ON or OFF responses in some conditions and modest impairment of OFF motion detection in others; L5 has not been found to play a role in ON or OFF motion detection.
- [[Currier 2023#^c63|c63]] *anatomy*. Mi1, Mi4, Mi9 and Tm3 are the main presynaptic partners of T4 (the "ON motion pathway"); Tm1, Tm2, Tm4 and Tm9 those of T5 (the "OFF motion pathway").
- [[Currier 2023#^c64|c64]] *anatomy*. T4 and T5 also receive from cell types that get L1 and L3 information only indirectly, such as Mi4, CT1 and TmY15.
- [[Currier 2023#^c68|c68]] *observation*. Mi9's response to ON stimuli is negative, unlike the other inputs of the ON motion pathway.
    - supports [[Currier 2023#^c67]]
- [[Currier 2023#^c70|c70]] *observation*. Mi1 and Tm3 have faster, biphasic filters (band-pass, emphasising rapid change); Mi4 and Mi9 slower, monophasic ones (low-pass, integrative); Tm3 is slightly faster than Mi1 in both voltage and calcium.
- [[Currier 2023#^c71|c71]] *observation*. Table 2 lists, for the ON-pathway medulla cells, the temporal class, selectivity, transmitter and where the output lands on T4: Mi1 ACh, centre; Mi4 GABA, trailing edge; Mi9 glutamate, leading edge; Tm3 ACh, centre; CT1 (medulla) GABA, trailing edge.
- [[Currier 2023#^c72|c72]] *observation*. Table 2 lists, for the OFF-pathway medulla cells: Tm1 ACh, centre; Tm2 ACh, centre; Tm4 ACh, centre; Tm9 ACh, leading edge; CT1 (lobula) GABA, trailing edge, all feeding T5.
- [[Currier 2023#^c77|c77]] *observation*. Tm1, Tm2 and Tm4 are fast, biphasic, band-pass, Tm1 being slightly slower than Tm2; Tm9 is slow, monophasic and low-pass.
- [[Currier 2023#^c78|c78]] *anatomy*. A single CT1 cell in each optic lobe puts a neurite into every medulla and lobula column, giving input to every T4 and T5 cell; each neurite works as an independent unit with a small receptive field and a biphasic filter.
- [[Currier 2023#^c80|c80]] *observation*. Octopamine, a signal of the animal's locomotor state, can speed up and sharpen the biphasic filters of specific medulla neurons, tuning them to faster motion.
- [[Currier 2023#^c81|c81]] *observation*. Silencing Mi1 reduced T4, T5 and lobula plate tangential cell responses to ON edges and optomotor turning, while silencing Tm3 reduced mainly responses to fast ON motion; silencing Mi4 or Mi9 had little effect on T4.
- [[Currier 2023#^c82|c82]] *observation*. Activating Mi1 and Tm3 together excited T4 more than the sum of their separate effects, so the two inputs are combined nonlinearly.
- [[Currier 2023#^c83|c83]] *interpretation*. Silencing Mi4 or Mi9 raised behavioural responses to ON motion in some conditions, which suggests that they give inhibitory input.
- [[Currier 2023#^c84|c84]] *observation*. Silencing Tm2 and Tm9 cut responses to OFF motion most, Tm1 and Tm4 less; silencing Tm9 together with L1 or L2 eliminated the behavioural response to OFF motion.
- [[Currier 2023#^c85|c85]] *interpretation*. Tm9 is taken to be the essential bridge between L3 and T5.
- [[Currier 2023#^c86|c86]] *anatomy*. T4 receives its inputs in the proximal medulla and T5 in the lobula; their axon terminals lie in four lobula plate layers, each with its own direction selectivity, and keep the retinotopic arrangement.
- [[Currier 2023#^c87|c87]] *anatomy*. The inputs of T4 and T5 have receptive fields offset in visual space along the direction of motion each detects, so a moving stimulus crosses them one after the other.
- [[Currier 2023#^c88|c88]] *anatomy*. T4 receives on its leading edge from Mi9, in its centre from Mi1 and Tm3, and on its trailing edge from Mi4, CT1 and C3; T5 on its leading edge from Tm9, in its centre from Tm1, Tm2 and Tm4, and on its trailing edge from CT1.
- [[Currier 2023#^c89|c89]] *observation*. T4 and T5 have small receptive fields and depolarise strongly to motion in a preferred direction; each subtype at a point prefers a different direction and projects to one of four lobula plate layers.
- [[Currier 2023#^c90|c90]] *interpretation*. The dendrites of T4 and T5 are direction selective but the upstream medulla neurons are not, so direction selectivity first arises in the T4 and T5 dendrites.
- [[Currier 2023#^c91|c91]] *observation*. T4 and T5 are also orientation selective and prefer static bars orthogonal to their preferred direction.
- [[Currier 2023#^c92|c92]] *model*. Any direction-selective circuit must combine at least two spatially separated inputs with different temporal filters, one slower and more monophasic, so that one signal is delayed against the other.
- [[Currier 2023#^c93|c93]] *model*. The classical models differ in how the two signals are combined (added, subtracted, multiplied or divided), giving enhancement in the preferred direction, suppression in the null direction, or both.
- [[Currier 2023#^c94|c94]] *observation*. Studies have found evidence for preferred-direction enhancement or null-direction suppression in both T4 and T5, depending on method and stimulus, so the circuit may be more complex or flexible than the classical models.
- [[Currier 2023#^c95|c95]] *observation*. How T4 and T5 become direction selective is still under investigation.
- [[Currier 2023#^c96|c96]] *observation*. Blocking synaptic transmission in T4 and T5 reduces both the excitatory preferred-direction and the inhibitory null-direction responses of lobula plate tangential cells, with ON or OFF specificity according to whether T4 or T5 was blocked.
- [[Currier 2023#^c97|c97]] *anatomy*. Lobula plate tangential cells pool inputs from hundreds of T4 and T5 cells, and also receive inhibition from Lpi cells, which take input from T4 and T5 of the opposite preferred direction, giving motion opponency.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c65|c65]] *anatomy*. T4 and T5 cells each divide into four subtypes that prefer motion in one of four cardinal directions and differ in anatomy, among other things the lobula plate layer to which they project.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c28|c28]] *interpretation*. Mi9 is said to turn an OFF signal into an ON signal in T4 by an inhibitory glutamatergic synapse: Mi9, with an OFF-center receptive field, inverts the polarity from Mi9-OFF to T4-ON.
- [[Fendl 2020#^c29|c29]] *interpretation*. In darkness Mi9 is expected to inhibit T4 through glutamate and GluClα, and the inhibition is released when an ON edge moves into the receptive field.
- [[Fendl 2020#^c30|c30]] *interpretation*. Closing the chloride channels when Mi9's inhibition is released raises T4's input resistance and so is said to amplify a following excitatory input from Mi1 and Tm3, a mechanism a modelling study (Borst 2018) found able to account for preferred direction enhancement in T4.
- [[Fendl 2020#^c31|c31]] *interpretation*. Rdl on the proximal base of T4 and T5 dendrites, on the null side, is said to be the synaptic basis of null direction suppression.
- [[Fendl 2020#^c32|c32]] *interpretation*. The Dα7 sites in the centre of T4 and T5 dendrites are taken to be the cholinergic input of the central, fast, excitatory arm of the motion detector model: from Mi1 and Tm3 for T4, and from Tm1, Tm2 and Tm4 for T5.
- [[Fendl 2020#^c33|c33]] *interpretation*. The receptors found, GluClα, Rdl and Dα7, are ionotropic and fast and are presumed to add no temporal delay at the synapse; the slow, sustained signals of the two outer arms of the detector are said to be intrinsic to the input neurons.
- [[Fendl 2020#^c34|c34]] *interpretation*. Slow metabotropic receptors for acetylcholine or GABA (for example Gaba-br2) are present in T4/T5 by RNA sequencing and could add a delay at the synapse; this cannot be excluded.
- [[Fendl 2020#^c37|c37]] *interpretation*. Whether T4 and T5 fire action potentials is left open: para, needed for sodium action potentials, lies in their axonal fibres, and functional studies are called for.

### [[Fenk 2022]]

Female Drosophila melanogaster (and D. suzukii for one figure), reared at 25 °C; 36 to 60 hours old for patch clamp, 2 to 5 days old for flight and walking; head fixed to the thorax and tethered; whole-cell current clamp from LC14, HS and VS cells with the bath at 25 to 26 °C; retina position followed by tracking the deep pseudopupil under infrared light.

- [[Fenk 2022#^c13|c13]] *observation*. Silencing the synaptic output of the lamina cells L1 to L4 with tetanus toxin abolished the retina's optokinetic response to moving gratings entirely; control flies with an inactive toxin moved the retina robustly.
    - supported by [[Fenk 2022#^c16]]
- [[Fenk 2022#^c16|c16]] *interpretation*. The optokinetic response is bidirectional, which the authors say requires a post-photoreceptor calculation of the direction of visual motion, and so cannot be photoreceptor photocontraction.
    - supports [[Fenk 2022#^c13]]
- [[Fenk 2022#^c17|c17]] *measurement*. For gratings of 4 Hz temporal frequency, both the retinal optokinetic response and the walking optomotor response changed sign at grating wavelengths of 5 to 10 degrees.
- [[Fenk 2022#^c18|c18]] *model*. Below a cut-off wavelength of twice the inter-ommatidial angle, direction-selective motion responses are predicted to invert through spatial aliasing.
    - supported by [[Fenk 2022#^c20]]
- [[Fenk 2022#^c21|c21]] *observation*. At wavelengths finer than the inversion limit, flies showed no consistent optomotor responses.
- [[Fenk 2022#^c26|c26]] *observation*. HS cells of the lobula plate depolarise to ipsilateral front-to-back motion and hyperpolarise to ipsilateral back-to-front motion.
- [[Fenk 2022#^c27|c27]] *observation*. HS and VS cells respond with direction-selective depolarisations and hyperpolarisations to retinal movements as small as under 1 degree.
- [[Fenk 2022#^c29|c29]] *measurement*. About 100 ms after a retinal saccade in the presence of a stationary grating, the voltage change of HS and VS cells had the sign expected of a direction-selective response to the motion the saccade generates.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c02|c02]] *observation*. Expressing Ort only in lamina neurons L1 and L2 rescued the electroretinogram, at least qualitatively, and the optomotor defects of ort mutants.

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c05|c05]] *observation*. A bright bar moving through the receptive field centre gives small depolarisations to several directions of motion and large ones to motion within about 90° around the preferred direction.
- [[Gruntman 2018#^c06|c06]] *observation*. T4's directional selectivity index was significantly above zero at all four bar speeds.
- [[Gruntman 2018#^c07|c07]] *observation*. Directional selectivity was stronger at the two slower of the four speeds than at the two faster.
- [[Gruntman 2018#^c08|c08]] *observation*. At slow speeds T4 showed a prominent hyperpolarisation after the response to preferred-direction motion and before the depolarisation to null-direction motion.
- [[Gruntman 2018#^c14|c14]] *interpretation*. The authors set the 6° offset beside the angular separation of adjacent ommatidia, as the structure predicted for the inputs of a motion detector.
- [[Gruntman 2018#^c15|c15]] *observation*. The onset time of T4's response to a flash is constant across the receptive field, while the decay time depends significantly on position.
- [[Gruntman 2018#^c16|c16]] *interpretation*. The temporal differences between the responses at different positions are explained by fast excitatory input on the leading side and slower inhibitory input on the trailing side, not by a delay between offset inputs.
- [[Gruntman 2018#^c17|c17]] *observation*. Two bright flashes in sequence (160 ms each) give no enhanced second response when the second is towards the preferred direction, and a reduced second response when it is towards the null direction.
- [[Gruntman 2018#^c18|c18]] *observation*. Flashes about 10° apart do not interact: neither enhancement nor suppression.
- [[Gruntman 2018#^c19|c19]] *observation*. The leading side of the receptive field, the mainly excitatory part, is blind to motion; strong directional selectivity arises only for flash pairs that include the trailing side, and only by suppression of the null-direction response.
- [[Gruntman 2018#^c20|c20]] *observation*. The time-aligned sum of the single position flash responses, with no nonlinear step, approximates the measured response to a moving bar and shows significant directional selectivity at all four speeds.
- [[Gruntman 2018#^c21|c21]] *observation*. The sum of aligned single position responses accounts for only about half of the measured directional selectivity index, because it overestimates the null-direction response.
- [[Gruntman 2018#^c22|c22]] *interpretation*. The authors suggest that the missing selectivity comes from inhibition acting as a shunt, where a small inhibitory current can remove a much larger excitatory one, which a sum of potentials undercounts.
- [[Gruntman 2018#^c23|c23]] *observation*. Removing features of the single position responses removes directional selectivity from the sum: the response rebuilt from scaled copies of the central response, which lack the sharpening of the trailing-side depolarisation, shows none.
- [[Gruntman 2018#^c34|c34]] *model*. The model was fitted to responses to flashes at single positions and then, with no change of parameters, predicted the moving bar responses, which were not used in the fit.
- [[Gruntman 2018#^c35|c35]] *model*. The model reproduces the dynamics of the T4 moving bar responses qualitatively and the size of the directionally selective responses quantitatively at all tested speeds, and does so better than the sum of single position responses.
- [[Gruntman 2018#^c36|c36]] *model*. With all inhibitory conductance changes set to zero, the model's directional selectivity index is abolished at all speeds.
- [[Gruntman 2018#^c38|c38]] *model*. Putting all 154 synapses at the base of the dendrite, or using a single-compartment cell, gives results almost indistinguishable from the full model; the authors conclude the dendrite's role is to collect inputs over a small region of the eye.
- [[Gruntman 2018#^c40|c40]] *definition*. The directional selectivity index is (R(PD) − R(ND)) / R(PD), each response taken as the 0.995 quantile of the trace in the stimulus window.
- [[Gruntman 2018#^c43|c43]] *interpretation*. The arrangement of cholinergic and GABAergic inputs on the T4 dendrite, as the authors read it from earlier anatomy, agrees with leading-side excitation and trailing-side inhibition measured here.
- [[Gruntman 2018#^c44|c44]] *interpretation*. The authors found no evidence for the three signatures of a Hassenstein-Reichardt detector in T4: excitatory input across the receptive field, a delayed leading side, and enhanced preferred-direction response.
- [[Gruntman 2018#^c45|c45]] *interpretation*. In T4 directional selectivity is already present in the superposition of responses to stationary stimuli, unlike in the Barlow-Levick model, which needs a strong nonlinearity.
- [[Gruntman 2018#^c46|c46]] *interpretation*. The T4 nonlinearity is a suppressing one, approximated by a passive biophysical model, where the Adelson-Bergen model has a static amplifying one.
- [[Gruntman 2018#^c47|c47]] *model*. With negligible membrane time constant, the relative membrane potential change is (E − αI)/(1 + E + I), with α = (V_L − V_I)/(V_E − V_L), E = g_E/g_L, I = g_I/g_L; this is the expression used in the summary schematic.
- [[Gruntman 2018#^c49|c49]] *interpretation*. Calcium imaging may show an enhancement of the preferred-direction response that the underlying voltage does not have, because the transformation from potential to calcium signal is likely superlinear.
- [[Gruntman 2018#^c50|c50]] *interpretation*. T5 cells, the OFF direction-selective cells, may compute directional selectivity by the same simple mechanism as T4.

### [[Henning 2022]]

Female Drosophila, genotype w+; R59E08-LexA, lexAop-GCaMP6f, 3 to 5 days after eclosion, at room temperature (20 °C). In vivo two-photon calcium imaging (GCaMP6f) of T4/T5 axon terminals in the lobula plate, 14 flies, 3537 units; edges of full contrast at 20°/s through a 482/18 nm band-pass and ND1.0 filter. Tuning is of calcium signal, not membrane voltage.

- [[Henning 2022#^c01|c01]] *measurement*. Across 14 flies, 3537 T4 and T5 units were recorded (1376 T4, 2161 T5), and their directional tuning taken together spanned all 360° of motion directions.
- [[Henning 2022#^c02|c02]] *measurement*. Individual layer A T4/T5 cells were not all tuned to front-to-back motion: their preferred directions ranged over 300°, from 60° to −60°.
- [[Henning 2022#^c03|c03]] *measurement*. Cells of layers A and B together covered more than 120° of tuning direction, and cells of layers C and D about 60°, so layers A and B covered twice the range of C and D within the recorded volume.
- [[Henning 2022#^c04|c04]] *observation*. In layers A and B the dorsoventral position of a cell in the lobula plate affects its tuning: dorsal layer A cells preferred 300° to 360° and ventral ones 0° to 60°; dorsal layer B cells preferred 120° to 180° and ventral ones 180° to 240°.
- [[Henning 2022#^c05|c05]] *measurement*. The preferred directions of the T4/T5 population are not uniform over the circle (circular Rayleigh test, P < 0.0001).
- [[Henning 2022#^c06|c06]] *observation*. Most layer A and layer B cells were tuned to diagonal directions of motion, not to the front-to-back (0°, layer A) or back-to-front (180°, layer B) axis that their layer average gives.
- [[Henning 2022#^c07|c07]] *measurement*. Layers C and D each had one peak in their tuning distribution, upward for C and downward for D, fit by one Gaussian (R² = 0.96 for each).
- [[Henning 2022#^c08|c08]] *measurement*. Layers A and B were fit worse by one Gaussian (R² = 0.86 and 0.76) than by a sum of two (R² = 0.99 each).
- [[Henning 2022#^c09|c09]] *observation*. An unsupervised mixture model (SNOB) found two main Gaussian classes, with sharp peaks (spread about 0.5π), in each of layers A and B, and one in layer D; in layer C two highly overlapping classes with peaks less than about 0.1π apart were predicted.
    - qualified by [[Henning 2022#^c10]]
- [[Henning 2022#^c10|c10]] *observation*. Analysed separately for T4 and for T5, only one main class was found (data not shown).
    - qualifies [[Henning 2022#^c09]]
- [[Henning 2022#^c11|c11]] *measurement*. In layer A the average of class A.I was tuned to diagonal upward motion (about 30°) and of class A.II to diagonal downward motion (about 330°), 60° apart; the two layer B classes covered the two opposite axes.
- [[Henning 2022#^c12|c12]] *interpretation*. Averaged within classes, T4/T5 are sensitive to six directions, the number of diagonals of the hexagonal arrangement of the eye: two classes in layer A, two in layer B, one each in C and D.
- [[Henning 2022#^c13|c13]] *observation*. Within one fly, neurons of both layer A classes and both layer B classes occurred, and each class spanned about 60° of tuning.
- [[Henning 2022#^c14|c14]] *observation*. The six classes responded to largely overlapping regions of visual space; layer A cells with similar receptive fields but in different classes were tuned differently, while nearby cells of one class were tuned alike.
- [[Henning 2022#^c15|c15]] *observation*. In layers C and D neurons with neighbouring receptive fields were always similarly tuned, to upward (C) or downward (D) motion, across visual space.
- [[Henning 2022#^c16|c16]] *observation*. A lobula plate layer recorded in one plane along the dorsoventral axis mostly held one of the two layer A subtypes and one of the two layer B subtypes; ventral planes held A.I, B.I, C and D more often, dorsal planes A.II and B.II and hardly any layer C or D responses.
- [[Henning 2022#^c17|c17]] *interpretation*. Layer A and B subtypes are separated along the dorsoventral axis at the level of T4/T5 axon terminals, seen across all 14 flies.
- [[Henning 2022#^c18|c18]] *observation*. The preferred direction of neighbouring T4/T5 terminals is similar and changes gradually along the distal-to-proximal axis of a lobula plate layer.
- [[Henning 2022#^c19|c19]] *observation*. In a ventral plane of layer A (subtype A.I), tuning ran from diagonally upward at the proximal end to front-to-back motion at the distal end of the lobula plate.
- [[Henning 2022#^c20|c20]] *observation*. Along the dorsoventral axis, tuning of neighbouring cells within one subtype changed more subtly, and abruptly at the boundary between subtypes; the gradual distribution existed for T4 and T5 separately.
- [[Henning 2022#^c22|c22]] *observation*. Within one subtype the preferred direction of T4 and of T5 changes gradually across visual space, not uniform; the maps are similar between flies, and within a small region of visual space neurons from different flies share the same tuning.
- [[Henning 2022#^c23|c23]] *observation*. Layer C and D neurons appear to encode optic flow from downward or upward movement of the fly, and layer A and B neurons diagonally upward or downward motion; the two flow fields of layer A (or B) are vertically flipped versions of each other.
- [[Henning 2022#^c24|c24]] *model*. Each T4/T5 tuning pattern was fitted by an optic flow model of translation and rotation about three axes each at a fixed distance; the model with both outperformed a null model of one uniform vector field, with larger gain in layers A.I, B.II, C and D (10-fold cross-validation, Wilcoxon signed-rank, Bonferroni correction P < 0.05/3).
- [[Henning 2022#^c25|c25]] *model*. The translational parts of the fitted flow fields show points of convergence or expansion that generally lie off the horizon and off the vertical axis straight ahead, in keeping with the diagonal tuning.
- [[Henning 2022#^c26|c26]] *definition*. Direction and contrast selectivity indices of a pixel are defined from the maximal responses in the preferred direction (PD) and null direction (ND) and in the preferred contrast (PC) and the opposite contrast (NC), and pixels with a contrast selectivity index not above 0.2 were excluded.
- [[Henning 2022#^c27|c27]] *definition*. A cell's tuning is the angle of the vector sum of its peak responses to the eight directions, and its selectivity is the length of that vector normalised by the summed responses, which relates to circular variance.
- [[Henning 2022#^c31|c31]] *interpretation*. The tuning of the T4/T5 population to diagonal directions is read as meaning that motion is mainly computed along the internal organisation of the eye's hexagonal array, with no transformation to a cardinal coordinate system.
- [[Henning 2022#^c33|c33]] *interpretation*. The receptive field of Drosophila HSN, which has dendrites only in layer A of the lobula plate, resembles the global motion pattern of subtype A.I.

### [[Hoeller 2026]]

Connectome analysis, no recording. Male CNS connectome (male-cns:v1.0), right optic lobe, with the FlyWire female brain (v783b, left optic lobe) for one repeat. Eight visual-input cell types seeded a network model of information flow; its predictions were compared with published recordings (Table S2, not opened).

- [[Hoeller 2026#^c12|c12]] *model*. Activation passes along a connection with a probability that rises linearly with its weight and saturates at a weight of 0.1, chosen by testing on T4 neurons.
- [[Hoeller 2026#^c13|c13]] *model*. Across a broad range of thresholds the model puts T4 neurons in layer 2, that is two synaptic steps from the visual inputs.
- [[Hoeller 2026#^c14|c14]] *anatomy*. Mi1 receives on average 20% of its input from L1, and stays in layer 1 for thresholds up to 0.2.
- [[Hoeller 2026#^c15|c15]] *anatomy*. Mi4 receives only weak direct visual input from R8, under 5% of its input on average.
- [[Hoeller 2026#^c17|c17]] *model*. In the layer-difference classification Mi4 is mostly lateral and feedback, unlike Mi1 and Mi9, although the three share similar shapes.
- [[Hoeller 2026#^c20|c20]] *anatomy*. There are about 7,000 T4 and T5 cells, described as excitatory motion-sensitive columnar neurons.
- [[Hoeller 2026#^c21|c21]] *model*. T4a neurons feed mainly the two pathway classes oc8 and oc9, which are the classes dominated by L1 and L2 input.
- [[Hoeller 2026#^c22|c22]] *model*. Nearly all large and small lobula plate motion-sensitive neurons (LPTs, LPCs, LLPCs) fall in pathway class oc9.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c39|c39]] *observation*. In a flight simulator every tested fly followed rotating bar patterns down to about 1° wavelength, finer than the angle between ommatidia, with smaller responses for finer bars and no sign of aliasing.

### [[Kind 2021]]

Adult female Drosophila melanogaster, right optic lobe, FAFB serial-section electron microscopy volume (Zheng et al. 2018), manual reconstruction of seven seed columns (four central, three dorsal rim); light microscopy of split-GAL4 and rhodopsin-reporter lines for confirmation. Wiring only: no physiology, no voltages, no time courses.

- [[Kind 2021#^c18|c18]] *anatomy*. The cell types Mi1, Mi4 and Mi9, columnar cells with a role in the ON motion pathway, receive significant input from R7 and R8.
- [[Kind 2021#^c19|c19]] *anatomy*. Over the four central seed columns Mi4 cells received 116 synapses, all from R8 (58 from pale and 58 from yellow R8), Mi1 cells 59, all from R8, and Mi9 cells 39.
- [[Kind 2021#^c20|c20]] *anatomy*. Mi9 cells have strong pale and yellow biases in their photoreceptor input: R7 input 3 pale to 9 yellow, R8 input 26 pale to 1 yellow; 68% of Mi9's input was from pale R8.
- [[Kind 2021#^c21|c21]] *anatomy*. In the dorsal rim, Mi1 and Mi9 receive markedly fewer synapses from R8-DRA than central Mi1 and Mi9 from R8, and Mi4 receives none (Mi1 3 per column on average, Mi9 4).
- [[Kind 2021#^c42|c42]] *interpretation*. Because L1 and L3 receive inner photoreceptor input, chromatic comparisons from R7 and R8 may feed into the motion pathway, a site for interplay between colour and motion channels.
- [[Kind 2021#^c43|c43]] *interpretation*. Mi9's pale and yellow bias is read as another level of crosstalk between chromatic and motion-sensitive channels; and the weaker links of the dorsal rim to Mi1, Mi4 and Mi9 as a stricter separation of motion and polarization than of motion and colour.

### [[Klapoetke 2017]]

Drosophila melanogaster, females; calcium imaging 2 to 5 days after eclosion at 21.8 °C, whole-cell recording 3 to 5 days at 25 °C; in vivo, tethered; two-photon GCaMP imaging of LPLC2 axons and LPi4-3 boutons, optogenetic activation (Chrimson) of T4/T5 or LPi4-3, whole-cell recording of the giant fibre. Light stimuli at 532 nm, 50% grey background, right eye only. Calcium signals, not voltages.

- [[Klapoetke 2017#^c01|c01]] *anatomy*. T4 and T5 each come in four subtypes, each selective for motion in one of four cardinal directions, and each subtype ends in one of four distinct layers of the lobula plate.
- [[Klapoetke 2017#^c02|c02]] *anatomy*. T4 cells encode the motion of bright edges and T5 cells the motion of dark edges.
- [[Klapoetke 2017#^c03|c03]] *anatomy*. T4 and T5 terminals form a retinotopic map in the lobula plate in which each of four layers responds to a different cardinal direction of motion.
- [[Klapoetke 2017#^c05|c05]] *anatomy*. The presynaptic terminals of T4 and T5 in the lobula plate lie mainly in four strata rich in the active-zone protein Brp.
- [[Klapoetke 2017#^c06|c06]] *observation*. Red-light activation of T4/T5 cells expressing a light-gated channel produced an immediate calcium response in LPLC2 axons; control flies showed none.
- [[Klapoetke 2017#^c07|c07]] *interpretation*. T4/T5 are concluded to be directly upstream of LPLC2.
- [[Klapoetke 2017#^c08|c08]] *anatomy*. Each LPLC2 neuron has four dendritic fields, each in a different lobula plate layer, and the direction in which a field spreads furthest is the direction preferred by the T4 and T5 cells ending in that layer.
- [[Klapoetke 2017#^c09|c09]] *measurement*. The four cardinal axes of the lobula plate, found by rotating a bar in 15° steps, lie at 45° to the horizontal.
- [[Klapoetke 2017#^c10|c10]] *observation*. LPLC2 did not respond to wide-field motion stimuli that drive the T4/T5 cells upstream of it.
- [[Klapoetke 2017#^c11|c11]] *interpretation*. LPLC2 responded more strongly to dark-edge than to bright-edge looming, from which T5 is concluded to be the main excitatory input.
- [[Klapoetke 2017#^c12|c12]] *observation*. Expansion along two arms of the cross produced a response greater than the sum of the responses to the single arms.
- [[Klapoetke 2017#^c13|c13]] *observation*. Inward motion on the orthogonal axis reduced LPLC2's response to outward motion, and darkening did not.
- [[Klapoetke 2017#^c14|c14]] *interpretation*. The reduction by inward motion is concluded to be direct inhibition of LPLC2 driven by non-preferred motion, not interference with the columnar excitatory input.
- [[Klapoetke 2017#^c15|c15]] *measurement*. LPi4-3 responses were highly directionally selective for moving gratings; its preferred direction was 315° and its null direction 135°.
- [[Klapoetke 2017#^c16|c16]] *observation*. LPi4-3 responded to both dark and bright edge motion.
- [[Klapoetke 2017#^c17|c17]] *interpretation*. LPi4-3 direction selectivity is concluded to be inherited from both T4 and T5 cells in layer 4.
- [[Klapoetke 2017#^c18|c18]] *observation*. Different LPi4-3 boutons respond to front-to-back and to top-to-bottom edge motion.
- [[Klapoetke 2017#^c19|c19]] *observation*. Depolarising LPi4-3 with red light did not change LPLC2 looming responses but reduced its responses to weaker stimuli such as the expansion of a 10° one-direction bar.
- [[Klapoetke 2017#^c20|c20]] *interpretation*. LPi4-3 is concluded to give directionally selective inhibition onto LPLC2.
- [[Klapoetke 2017#^c21|c21]] *anatomy*. LPi cells spread over the lobula plate much more widely than T4/T5 cells.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c50|c50]] *model*. In the model Mi1, Tm3 and Mi4 respond to an ON flash on one ommatidium with a brief depolarization.
- [[Lappalainen 2024#^c51|c51]] *model*. In the model CT1(M10) responds to an ON flash with a longer, sustained depolarization.
- [[Lappalainen 2024#^c52|c52]] *model*. In the model Mi9 hyperpolarizes to an ON flash.
- [[Lappalainen 2024#^c53|c53]] *model*. In the model Tm1, Tm2, Tm9 and CT1(Lo1) respond to an ON flash with a brief hyperpolarization.
- [[Lappalainen 2024#^c59|c59]] *model*. The Tm9 input to T5 had its asymmetry replaced by a Gaussian at the reported offset column, scaled to the reported number of input synapses, because the reconstruction did not capture it.
- [[Lappalainen 2024#^c61|c61]] *model*. In the model T4 is made direction selective by fast excitatory input together with inhibitory input that is offset in space and delayed in time.
- [[Lappalainen 2024#^c62|c62]] *model*. In the model the difference between a T4 neuron's response to motion in its preferred and in its null direction arises mainly from when the Mi4 inhibition arrives.
- [[Lappalainen 2024#^c63|c63]] *model*. In the model, for motion in the null direction, Mi4 cells cancel the excitation from Mi1 with matching inhibition from the trailing side of the receptive field.
- [[Lappalainen 2024#^c64|c64]] *model*. In the model Mi1 and Tm3 excite T4 whichever way the stimulus moves.
- [[Lappalainen 2024#^c65|c65]] *model*. In the model the preferred-direction ON-motion response of T4 is driven by Mi1 over about a two-column radius.
- [[Lappalainen 2024#^c66|c66]] *model*. In the model T4 neurons of one preferred direction excite each other, which raises the response to motion that is coherent across the visual field.
- [[Lappalainen 2024#^c67|c67]] *model*. In the model CT1 adds a weaker inhibition of T4 from the same place as Mi4's; Mi9 and TmY15 are said to contribute through different inhibitory mechanisms for the two directions.
- [[Lappalainen 2024#^c68|c68]] *model*. In the model the T5 response to its preferred direction is driven by excitation from Tm1 and Tm9; Tm1 contributes from a centred two-column radius and Tm9 from cells one column towards the leading side.
- [[Lappalainen 2024#^c69|c69]] *model*. In the model the Tm9 excitation of T5 arrives late for motion in the null direction.
- [[Lappalainen 2024#^c70|c70]] *model*. In the model, for motion in the null direction, CT1(Lo1) cancels the excitation of T5 with strong inhibition from the trailing side of the receptive field; for the preferred direction its inhibition is delayed, so T5 depolarizes strongly.
- [[Lappalainen 2024#^c71|c71]] *model*. The model's T4 and T5 responses show suppression for motion in the null direction but no enhancement for the preferred direction.
- [[Lappalainen 2024#^c72|c72]] *model*. In the model's T4c, an ON flash on the leading side of the receptive field gives a fast depolarization and an ON flash on the trailing side a delayed hyperpolarization.
- [[Lappalainen 2024#^c73|c73]] *model*. In the model the T5c response to an OFF impulse is the inverse of the T4c response to an ON impulse, resembling its space-time receptive field.
- [[Lappalainen 2024#^c74|c74]] *model*. The space-time receptive fields of motion-selective cells such as T4 and T5 cannot be split into a spatial and a temporal part.
- [[Lappalainen 2024#^c75|c75]] *model*. Direction selectivity in the two tuned clusters of the model goes with opposite preferred contrasts of Mi4 and Mi9, which give T4 its flanking inhibition; the right T4 direction goes with the right contrasts of Mi4 and Mi9.
- [[Lappalainen 2024#^c76|c76]] *model*. In the model's best cluster T4c receives central depolarizing input from Mi1 and Tm3 and dorsal hyperpolarizing input from Mi4 and CT1(M10) for ON motion.
- [[Lappalainen 2024#^c77|c77]] *model*. In the model, the offset of excitatory or inhibitory inputs in space does not by itself predict which cell types are direction selective: 19 cell types have asymmetric multicolumnar inputs and 12 are predicted to be motion selective.
- [[Lappalainen 2024#^c78|c78]] *interpretation*. The model's TmY3 is not driven by any known motion-selective cell and is suggested to be a motion detector independent of T4 and T5.
- [[Lappalainen 2024#^c79|c79]] *model*. The decoder of the model attends mainly to the ON-motion-selective T4 cell types.
- [[Lappalainen 2024#^c80|c80]] *model*. Moving edges used to test direction selectivity moved over -13.5 to 13.5 degrees at six speeds from 13.92 to 145 degrees per second.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c08|c08]] *anatomy*. Some types in the reconstruction exceed 800 cells (T2a, Tm3, T4c and T3), which is more than one cell a column; T4 is unusual in that T4c is above 800 and the other T4 types are below.
- [[Matsliah 2024#^c14|c14]] *anatomy*. The ON motion pathway, directly upstream of T4, is taken to include Mi1, Mi4, Mi9 and Tm3, and the OFF motion pathway, directly upstream of T5, to include Tm1, Tm2, Tm4 and Tm9; T4 and T5 compute the direction of moving ON and OFF stimuli.
- [[Matsliah 2024#^c15|c15]] *observation*. The types of the ON and OFF motion pathways have strong targets besides T4 and T5, so they do not appear to be solely or chiefly dedicated to motion.
- [[Matsliah 2024#^c16|c16]] *anatomy*. Mi4 has T4 cells only as weak outputs; its strongest output is Mi9, and it has strong partners in the colour and object subsystems.
- [[Matsliah 2024#^c17|c17]] *anatomy*. 80% of the output synapses of Tm9 are onto CT1 or T5, so Tm9 is regarded as dedicated to the motion subsystem rather than to a general OFF channel.
- [[Matsliah 2024#^c23|c23]] *anatomy*. All LPi types receive input from T4/T5 cells with a single preferred direction, but LPi07, which receives T4/T5 of two preferred directions (c and d).
- [[Matsliah 2024#^c24|c24]] *anatomy*. LPi types synapse onto other LPi types and onto visual projection neurons; T4 and T5 synapse onto visual projection neurons that leave the optic lobe.
- [[Matsliah 2024#^c25|c25]] *anatomy*. Three Y types and all Tlp types are predicted glutamatergic and reciprocally connected with T4/T5 of particular preferred directions; the LPi family is proposed to mediate opponent interactions between cells activated by different directions of motion.
- [[Matsliah 2024#^c26|c26]] *observation*. The motion-related types do not have high perplexity: the most connected hub is TmY5a, and types in the lamina and distal medulla are the least hub-like.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c06|c06]] *observation*. The most strongly adapting cells (L5, Mi1 and Mi4) are all in the ON-motion pathway.
- [[Matulis 2020#^c07|c07]] *observation*. In the OFF-motion pathway one cell type, Tm2, showed some contrast adaptation; the other OFF-pathway cells recorded (Tm1, Tm4, Tm9) showed less.
    - supported by [[Matulis 2020#^c43]]
- [[Matulis 2020#^c42|c42]] *observation*. With a 1 Hz drifting sine grating of 30 degree wavelength, Mi1 calcium responded strongly with a 1 Hz oscillation, Tm3 more weakly but with clear 1 Hz oscillations, and T4 strongly when the grating moved in its preferred direction.
- [[Matulis 2020#^c43|c43]] *interpretation*. The OFF-pathway cells Tm1, Tm2, Tm4 and Tm9 showed less contrast adaptation than the ON-pathway ones, which is read as a reduced adaptation in T5 compared with T4.
    - supports [[Matulis 2020#^c07]]
- [[Matulis 2020#^c44|c44]] *observation*. Adding 0.6-contrast flicker to the grating lowered the amplitude of the Mi1 oscillations but did not attenuate the Tm3 responses to the grating, and it strongly suppressed T4.
- [[Matulis 2020#^c46|c46]] *measurement*. The amplitude of the 1 Hz component fell in Mi1 as flicker contrast grew, and was nearly constant in Tm3; the mean T4 response fell similarly to that of Mi1.
    - supported by [[Matulis 2020#^c49]]
- [[Matulis 2020#^c47|c47]] *measurement*. T5 had slightly smaller mean responses with added flicker and adapted less than T4 to the two highest flicker contrasts (p = 0.02, two-tailed Wilcoxon signed-rank test).
- [[Matulis 2020#^c48|c48]] *interpretation*. The drop in T4 response with added flicker is consistent with, but not proved to follow from, the loss of Mi1 gain: other inputs to T4, including Mi4, could also change gain.
- [[Matulis 2020#^c49|c49]] *interpretation*. Mi1 reports contrast with adaptation and so discards the absolute contrast, while Tm3 reports input contrast faithfully over a broad range.
    - supports [[Matulis 2020#^c46]]
- [[Matulis 2020#^c50|c50]] *interpretation*. Mi1 did not change its kinetics with its gain, unlike many retinal cells; this may keep the velocity tuning of downstream motion detectors unchanged.
- [[Matulis 2020#^c51|c51]] *model*. A Hassenstein-Reichardt correlator with a delay line f and a non-delay line g, where f(t) = t/τ^2 exp(-t/τ) and g is the time derivative of f, with τ = 200 ms, gives the output of two points s1 and s2 as [s1*f][s2*g] - [s2*f][s1*g].
- [[Matulis 2020#^c52|c52]] *model*. Neither the classical HRC nor a more realistic biophysical T4 model (with 3 spatially separated inputs as conductances), neither of which has upstream contrast adaptation, changed its response to a sinusoid when flicker was added.
- [[Matulis 2020#^c54|c54]] *model*. The model's scene velocities were Gaussian with zero mean and a standard deviation of 100 degrees per second, to match the turning of walking flies.
- [[Matulis 2020#^c55|c55]] *model*. Perfect contrast adaptation, modelled by rescaling each scene to unit variance, raised the fraction of response variance explained by the velocity, in an HRC on natural scenes, from about 20% to over 50% (one arm adapted) and to more than 80% (both arms).
- [[Matulis 2020#^c56|c56]] *model*. With inputs rectified to ON only or OFF only, the ON HRC performed poorly against the OFF HRC without adaptation, and adding contrast adaptation helped the ON channel substantially more.
- [[Matulis 2020#^c57|c57]] *interpretation*. The contrast-adaptation improvement of the motion detector does not depend on limits of signal range, since the HRC has none, but on less variable encoding of motion across scenes.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c09|c09]] *anatomy*. The medulla has 849 T4a, 846 T4b, 883 T4c and 860 T4d cells, and 887 Mi1 cells.
- [[Nern 2025#^c10|c10]] *anatomy*. A T4 dendrite is not confined to one column: it innervates about six medulla columns.
- [[Nern 2025#^c11|c11]] *anatomy*. The axons of each T4 type end in one of the four layers of the lobula plate.
- [[Nern 2025#^c12|c12]] *anatomy*. T4 dendrites receive strong input from Mi1.
- [[Nern 2025#^c13|c13]] *measurement*. A T4 and an Mi1 were matched only if the mean position of the Mi1's synapses onto T4 was within about 8 µm of the mean position of the T4's postsynapses, a gap in the distribution that is about the distance between columns in medulla layer M9.
- [[Nern 2025#^c14|c14]] *anatomy*. In 712 medulla columns all four T4 types could be matched to one Mi1, and in 75 only three could.
- [[Nern 2025#^c15|c15]] *anatomy*. Each T4 axon terminal in the lobula plate was given the column of the Mi1 its dendrite was matched to, which links medulla columns to lobula plate columns.
- [[Nern 2025#^c50|c50]] *observation*. The directionally selective motion pathway neurons L1, L2, L3, L5, Mi1, Mi4, Mi9, Tm1, Tm2, Tm3, Tm4, Tm9 and all eight T4 and T5 types are among the 160 cell types with the largest part of the connectivity.
- [[Nern 2025#^c51|c51]] *interpretation*. The need for fast, high-resolution motion signals may be why the motion pathway has so many cells and synapses.
- [[Nern 2025#^c52|c52]] *interpretation*. Cells downstream of T4 and T5 almost certainly receive directionally selective input; those downstream of L3 probably use absolute luminance information; those downstream of R7 are candidates for ultraviolet responses.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c01|c01]] *interpretation*. T4 and T5 neurons are thought, from whole-cell recordings made at their somata, to transmit by graded potentials and not by spike trains.
- [[Vieira 2026#^c13|c13]] *model*. The window current of Para gives a sustained supralinearity: the voltage deflection of the model T5 neuron to depolarising current exceeds the passive, linear expectation.
- [[Vieira 2026#^c14|c14]] *model*. Shifting the Para steady-state inactivation curve by -15 mV flattens the supralinearity almost to the level of the passive membrane.
- [[Vieira 2026#^c16|c16]] *interpretation*. Preferred-direction enhancement in OFF-selective T5 neurons is stated to be of elusive mechanism, and unlikely to involve disinhibition because T5 neurons lack the appropriate presynaptic partners.
- [[Vieira 2026#^c17|c17]] *interpretation*. In ON-selective T4 neurons the enhancement of coincident inputs during preferred-direction motion is stated to be driven by multiplicative disinhibition.
- [[Vieira 2026#^c18|c18]] *interpretation*. During motion in the antipreferred direction, shunting inhibition is stated to cancel coincident inputs to T4 and T5 neurons.
- [[Vieira 2026#^c19|c19]] *interpretation*. Presynaptic interneurons are stated to delay the signals from adjacent points in visual space differentially, so that T4 and T5 neurons read the temporal sequence of photoreceptor activation by detecting the coincidence of two inputs.
- [[Vieira 2026#^c20|c20]] *model*. The T5 circuit model has two excitatory dendritic inputs from two points in visual space and an inhibitory input from a third; the first excitatory signal and the inhibitory signal are delayed relative to the second excitatory signal, and the inhibitory signal is also low-pass filtered.
- [[Vieira 2026#^c21|c21]] *model*. The model's three presynaptic cells are the three main presynaptic partners of T5, with synapses placed to mimic their spatial arrangement, temporal properties and reversal potentials.
- [[Vieira 2026#^c25|c25]] *model*. A moving dark bar is simulated by Gaussian current pulses injected into the presynaptic neurons in sequence, at a speed of 25°/s, and the delay between inputs is the inter-ommatidial angle times the cosine of the motion angle, divided by the speed.
- [[Vieira 2026#^c26|c26]] *model*. A delay of 200 ms is added to the first and third input arms to make the three-arm detector.
- [[Vieira 2026#^c28|c28]] *definition*. Directional tuning of the model is the mean membrane potential deflection at the T5 axon terminal relative to rest, over 16 motion directions 22.5° apart, normalised to the maximum response of the model with axonal Para.
- [[Vieira 2026#^c29|c29]] *definition*. The direction selectivity L_dir is the length of the normalised circular variance vector of the responses, with each response the time-averaged membrane potential relative to baseline, normalised to the maximum across directions.
- [[Vieira 2026#^c30|c30]] *model*. The constrained T5 model gives highly direction-selective responses from the interplay of biophysical properties alone, with no artificial multiplicative or divisive nonlinearity.
- [[Vieira 2026#^c31|c31]] *model*. Closing the Para window by a -15 mV shift in half-maximal inactivation worsens the tuning curve and leaves the responses to preferred-direction motion unamplified; spreading Para over the whole cell has a similar but smaller effect.
- [[Vieira 2026#^c33|c33]] *model*. In a sweep of 1,000 random combinations of conductance densities between 0.1 and 2 mS/cm², L_dir was independent of the Sh, Shab and Shal densities.
- [[Vieira 2026#^c34|c34]] *model*. In the same sweep, L_dir above 0.5, commonly seen in direction-selective cells, was not obtained with an Eag density above 1.5 mS/cm² or a Para density below 1.5 mS/cm².
- [[Vieira 2026#^c35|c35]] *interpretation*. The model T5 neuron does not produce action potentials but uses the window current of axonal Para channels to compute the direction of visual motion.
- [[Vieira 2026#^c36|c36]] *interpretation*. Direct experimental evidence that channel gating and localisation dictate the computation can only come from targeted genetic interventions that change native gating and channel distribution.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c18|c18]] *interpretation*. Tm1 and Tm2 integrate the L2 voltage signal, which tunes the circuit to slower changes in light intensity.
- [[Yang 2016#^c24|c24]] *interpretation*. The synapse from L2 to Tm1 and Tm2 preserves the sign of the voltage response; the one from L1 to Mi1 and Tm3 inverts it. Both, in the authors' view, pass the signal on with larger amplitude and slower kinetics, as parallel ON and OFF channels.
- [[Yang 2016#^c26|c26]] *interpretation*. The temporal transformations across these synapses, say the authors, tune the speed sensitivity of the motion detectors that these cells feed.
- [[Yang 2016#^c39|c39]] *measurement*. Tm3 calcium is half-wave rectified: depolarization gives large calcium increases and hyperpolarization minimal decreases, so Tm3 calcium is selective for light.
- [[Yang 2016#^c44|c44]] *interpretation*. Contrast selectivity arises where voltage becomes calcium in the third-order cells (Mi1, Tm3, Tm1, Tm2), not in the voltage.
- [[Yang 2016#^c46|c46]] *interpretation*. The calcium rectification is stronger than that of the voltage and is enough to account for the strong ON and OFF selectivity reported in T4 and T5.
- [[Yang 2016#^c47|c47]] *interpretation*. To make both ON and OFF cells depolarize, one pathway needs a sign inversion after the rectifying voltage to calcium step; here it is between L1 and its targets, and the L1 pathway becomes ON selective, the L2 pathway OFF selective.

### [[Zhao 2025]]

Female Drosophila melanogaster. Anatomy from a serial-section EM volume of one female brain (FAFB, right optic lobe) and from micro-computed-tomography (µCT) scans of whole female heads (6 to 7 days old); H2 recordings by whole-cell current clamp in 2 to 3 day old females reared at 24 °C, with moving edges on an LED arena; recording temperature not stated.

- [[Zhao 2025#^c30|c30]] *anatomy*. T4 cells receive their input in medulla layer M10 and send their axons to one of the lobula plate layers LOP1 to LOP4, by type.
- [[Zhao 2025#^c31|c31]] *observation*. T4 cells are the local ON direction-selective cells, sensitive to bright edges, and T5 cells the OFF ones.
- [[Zhao 2025#^c32|c32]] *anatomy*. Mi1 is a major input to T4, and Mi1 cells synapse on T4 dendrites in M10.
- [[Zhao 2025#^c33|c33]] *observation*. In a male optic-lobe EM dataset, the centres of mass of the Mi4 to T4 and Mi9 to T4 synapses of T4b and T4d cells give preferred directions consistent with those from the dendrites.
- [[Zhao 2025#^c34|c34]] *definition*. The anatomical preferred direction of a T4 cell is the vector sum of all its dendritic branches of Strahler number 2 and 3, and it opposes the cell's primary dendritic orientation in the legend of Fig. 1 but corresponds to it in the main text.
- [[Zhao 2025#^c35|c35]] *anatomy*. There are four types of T4, each with its own dendritic orientation and its axon in one of four lobula plate layers.
- [[Zhao 2025#^c36|c36]] *observation*. The preferred directions of the four T4 types are known to match four cardinal directions near the centre of the eye.
- [[Zhao 2025#^c37|c37]] *interpretation*. Because of the spherical shape of the eye, T4 preferred directions cannot all be along the cardinal directions and at the same time orthogonal between types.
- [[Zhao 2025#^c38|c38]] *measurement*. The dendrites of T4 cells are alike in shape in the frame of the medulla columns: every centre of mass lies in a home column, the head and tail of the preferred direction vary by less than half the distance between columns, and a dendrite spans about one unit hexagon of the home column and its six nearest columns.
- [[Zhao 2025#^c39|c39]] *measurement*. Measured in the span from edge to edge, a T4b dendrite covers three horizontal columns and a T4d dendrite five vertical columns, and after scaling by these the two types have overlapping PD lengths.
- [[Zhao 2025#^c40|c40]] *measurement*. The T4b preferred direction points along the +h axis of the medulla grid and the T4d one along the −v axis; the T4b ones have a broader spread and a downward bias, mostly from the posterior-ventral part of the eye.
- [[Zhao 2025#^c41|c41]] *observation*. T4a and T4b preferred directions are about opposite, and so are T4c and T4d, at the four places where all types were reconstructed.
- [[Zhao 2025#^c42|c42]] *observation*. The anatomy gives no sign of subtypes of T4 within the four.
- [[Zhao 2025#^c43|c43]] *interpretation*. Each major presynaptic cell type of T4 and T5 connects at its own place along the dendrite, and the direction selectivity depends on this asymmetrical wiring.
- [[Zhao 2025#^c44|c44]] *anatomy*. H2, a wide-field lobula plate neuron that spikes, receives about 85% of its optic-lobe inputs from T4b and T5b cells, and about 90% of the T4b and T5b cells connect to it.
- [[Zhao 2025#^c45|c45]] *anatomy*. Tangential cells of the lobula plate take their T4 and T5 input over large parts of single layers, so each inherits the layer's direction map.
- [[Zhao 2025#^c46|c46]] *measurement*. Near the eye's equator the preferred direction of H2 is back to front; at places higher up and further forward it has a downward component, in all flies and for both bright and dark edges.
- [[Zhao 2025#^c47|c47]] *measurement*. H2's responses to bright and dark moving edges do not differ significantly, and its local preferred direction differs significantly by place but not by stimulus type.
- [[Zhao 2025#^c48|c48]] *observation*. H2's local preferred directions do not follow a purely rotational or a purely translational flow field.
- [[Zhao 2025#^c49|c49]] *observation*. H2's subthreshold responses give the same local preferred direction as its spikes.
- [[Zhao 2025#^c50|c50]] *interpretation*. The edge speed of 31° per second was chosen because T4 and T5 are said to have broad speed tuning there.
- [[Zhao 2025#^c51|c51]] *measurement*. The T4b preferred directions, mapped to visual space from the anatomy, agree with the H2 preferred directions at all but one of the six places tested, and the H2 directions also follow the local +h axis of the ommatidial grid at all but one.
- [[Zhao 2025#^c52|c52]] *interpretation*. The non-uniform sampling by the eye is the main reason for H2's direction tuning, and the downward component of the dorso-frontal preferred directions can arise only from it, in the authors' anatomical analysis.
- [[Zhao 2025#^c53|c53]] *measurement*. The T4b preferred direction vectors subtend 10° to 15° of visual angle in most cases, with almost a factor of two across the eye: larger toward the back and smaller near the front.
- [[Zhao 2025#^c54|c54]] *observation*. The anatomical T4b preferred directions agree with the measured ones of one of the two proposed T4b subtypes of an earlier study and not with the other, and the article needs no subdivision.
- [[Zhao 2025#^c55|c55]] *observation*. T4b preferred directions are best aligned with the eye's +h axis, with yaw rotation and with reverse thrust, and are widely spread against side-slip flow.
- [[Zhao 2025#^c56|c56]] *observation*. The rotation axis that best fits the T4b field is close to the yaw axis, and the translation axis is between reverse thrust and side-slip, near the back edge of the eye's field of view.
- [[Zhao 2025#^c57|c57]] *model*. The ideal optic-flow fields are computed for objects all at the same distance from the fly, which matters only for translation.
- [[Zhao 2025#^c58|c58]] *observation*. The best translation axes for the left and right T4a cells lie near the equator and about 30° each side of the midline.
