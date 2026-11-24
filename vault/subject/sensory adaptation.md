---
kind: subject
type: behaviour
---
How a receptor's or an early sensory cell's response to a held stimulus changes with time, and how its gain follows the level of the stimulus.

## What the sources say

*2026-11-24, from 15 sources.*

**What was measured in the fly, and in which cell.** Nearly all the voltage measurements are of the outer photoreceptors R1-R6, in vivo, with sharp electrodes: [[Juusola 2001]], [[Dau 2016]], [[Zheng 2006]], [[Juusola 2017]]. Beyond them there are whole-cell voltage recordings of Mi1 only ([[Behnia 2014]], [[Matulis 2020]]), and of the lamina monopolar cells (LMCs) in one study ([[Zheng 2006#^c32]]). Everything else is calcium imaging (Clark 2011, Matulis 2020), a whole-eye electroretinogram (Sharkey 2020), phototaxis (Gao 2008) or a model. No source here measures the resting voltage or release of L1, L2, L3 or Mi4 directly, or of T4 and T5.

**Where they agree: a photoreceptor's gain falls and its speed rises as the light brightens.**
- Responses become proportionally smaller and faster at higher luminance ([[Zheng 2006#^c08]]; a review reports the same, [[Currier 2023#^c17]]). The time to peak of the linear impulse response halves, from about 40 ms to about 20 ms, over the five backgrounds ([[Juusola 2001#^c18]]); the delay and the response duration shorten ([[Juusola 2001#^c19]], [[Juusola 2001#^c17]]).
- The cause lies in the shape of the quantum bump. The average bump gets shorter, about 50 ms to about 10 ms ([[Juusola 2001#^c30]]), and its amplitude falls 50 to 100 times, about 3 times of that from the membrane (lower resistance, smaller driving force) and about 15 to 30 times from a smaller light current ([[Juusola 2001#^c31]]). Bump timing stays nearly fixed ([[Juusola 2001#^c34]], [[Juusola 2001#^c36]]). In vivo recordings give the same direction ([[Song 2012#^c17]], [[Song 2012#^c18]]), and in bright light the bumps are close to their smallest, so a larger response holds more bumps, not larger ones ([[Juusola 2017#^c14]]).
- The membrane itself speeds up: its 3-dB cut-off for injected current goes from 45 ± 36 Hz in darkness to 145 ± 32 Hz at the brightest background ([[Juusola 2001#^c42]]), from more open light- and voltage-sensitive channels ([[Juusola 2001#^c44]]).
- The mean voltage compresses. In bright steady light it levels off 25 to 40 mV above the dark resting potential ([[Juusola 2001#^c05]]), and the voltage response to naturalistic light is about one third as large for a series 100 times dimmer ([[Song 2012#^c32]]).

**Numbers a graded photoreceptor could be built from** (R1-R6, in vivo, current clamp, wild type; stimuli differ between rows, so the rows are not on one light scale):

| Quantity | Value | Light | Source |
|---|---|---|---|
| Peak of a 1 s pulse, from rest | 18.62 ± 4.28 / 48.60 ± 4.14 / 51.35 ± 3.64 mV (SEM, 5 cells) | Dim / Mid / Bright, 19 ± 1 °C | [[Dau 2016#^c06]] |
| Plateau of a 1 s pulse | 12.51 ± 3.29 / 27.28 ± 3.86 / 22.36 ± 2.23 mV | same | [[Dau 2016#^c07]] |
| Steady depolarisation | 25 to 40 mV above dark rest; 39 ± 9% (n = 14) of the largest dark impulse response | brightest background, 25 °C | [[Juusola 2001#^c05]], [[Juusola 2001#^c06]] |
| Time constant of decay of response size over repeated naturalistic stimulation | 2.83 ± 0.06 s (7 cells) | Mid | [[Dau 2016#^c24]] |
| Mean response relaxes to a less depolarised level | about 15 to 20 s | Mid and Bright; at Dim it stays unchanged | [[Dau 2016#^c23]] |
| Adaptation of a response to a repeated stimulus | within about 2 s | very bright | [[Juusola 2017#^c07]] |
| 3-dB cut-off of contrast-to-voltage gain | about 25 Hz | brightest background | [[Juusola 2001#^c14]] |
| 3-dB cut-off of the membrane, injected current | 45 ± 36 Hz (n = 5) dark; 145 ± 32 Hz (n = 6) bright | 3 × 10^6 photons/s | [[Juusola 2001#^c42]] |
| Time to peak, linear impulse response | about 40 ms to about 20 ms | dimmest to brightest | [[Juusola 2001#^c18]] |
| Output range | about 60 mV and about 200 Hz, for light changing about a million-fold | a model's account of recordings | [[Juusola 2017#^c02]] |
| Information capacity | about 30 bits/s (BG-4) to 216 ± 61 bits/s (BG0, n = 14) | dim to bright | [[Juusola 2001#^c21]], [[Juusola 2001#^c22]] |

**Where they differ.**
- **Peak against plateau.** A photoreceptor's response to a long pulse has an initial peak and a plateau; the peak is large for Mid and Bright pulses and not for Dim ones ([[Dau 2016#^c08]], [[Song 2017#^c10]]). At Bright the plateau is lower than at Mid ([[Dau 2016#^c07]]), and the largest responses were at the dimmest background, not the brightest ([[Juusola 2017#^c06]]). The mean voltage of Juusola's backgrounds levels off instead ([[Juusola 2001#^c05]]). The two used different stimuli (pulses against steady backgrounds), so this is not a clash of numbers.
- **Where the adaptation comes from.** The refractory microvillus (about 30,000 per cell, each refractory 50 to 300 ms after a bump) gives a fast automatic adaptation by fewer bumps: this is a model ([[Juusola 2017#^c11]], [[Juusola 2017#^c12]], [[Song 2017#^c05]]). In that model the share of photons that give a bump falls from 100% to 1% ([[Song 2017#^c08]]), and light adaptation comes about half from fewer bumps and half from smaller bumps at 10^5 photons/s ([[Song 2017#^c14]]); another run of the model gives about 60% from fewer microvilli ([[Song 2012#^c13]]). Smaller bumps are put down to calcium feedback and to the fall in driving force as the cell depolarises ([[Dau 2016#^c10]], [[Song 2012#^c28]], [[Song 2017#^c16]]). A review adds feedback from downstream neurons, from amacrine cells, and inactivation of microvillar compartments, and reports these without primary data here ([[Currier 2023#^c18]], [[Currier 2023#^c58]]).
- **Pupil and photomechanics, the light the cell receives.** Rhabdomeres move within 8 to 20 ms of a flash, by 0.2 to 1.2 µm ([[Juusola 2017#^c21]]); a bright flash shifts the receptive field by 0.5 to 4.0° ([[Juusola 2017#^c22]]); moderately light-adapted acceptance angle is 7.70 ± 0.52° (6 cells), 18.44 ± 3.5% narrower than dark-adapted ([[Juusola 2017#^c28]]). Photoreceptors may detect only about a tenth of the photons at the brightest background, possibly because of an intracellular pupil ([[Juusola 2001#^c33]]). The models leave out the pupil and slower processes ([[Song 2012#^c40]], [[Song 2017#^c24]]).
- **Contrast adaptation against light adaptation.** In calcium, R1-R6 are close to linear between contrasts 0.2 and 0.9 (gain ratio about 1), read as no adaptation to contrast ([[Matulis 2020#^c01]], [[Matulis 2020#^c02]]); that is a calcium signal, in the lamina, not the voltage of the cells that Juusola and Dau recorded, and it is a test of contrast at a fixed mean, not of mean light.

**Cells after the photoreceptor.**
- Lamina: L1 to L4 show little contrast adaptation in calcium ([[Matulis 2020#^c03]]); L5 adapts strongly, gain ratio near 3.5, where 4.5 is complete ([[Matulis 2020#^c04]], [[Matulis 2020#^c08]]). A review reports that L3 encodes luminance, L2 contrast and L1 both ([[Currier 2023#^c50]]); the connectome analysis proposes L3 as the one sustained L type, a luminance channel ([[Matsliah 2024#^c20]], a clustering of wiring and not a recording). Mean LMC voltage moved less than 5 mV between darkness and naturalistic light, so mean light changed the mean output little ([[Zheng 2006#^c32]]), and the LMC output becomes more transient and peaks before the photoreceptor's ([[Zheng 2006#^c08]]).
- L1 and L2 terminals, by calcium over 4 s of light: L2 adapts back to near baseline ([[Clark 2011#^c09]]); L1 stays low, with a small overshoot at light off ([[Clark 2011#^c10]], [[Clark 2011#^c05]], [[Clark 2011#^c06]]). The authors take this to be adaptation at the synapse ([[Clark 2011#^c18]]); this is their reading. Matulis 2020 finds that the glutamate input to Mi1 follows L1 calcium in gain and that synaptic depletion is not the source of Mi1's adaptation ([[Matulis 2020#^c35]], [[Matulis 2020#^c36]]).
- Mi1: voltage, in whole-cell recordings. Mi1, Tm3, Tm1 and Tm2 all keep a sustained response through 5 s steps ([[Behnia 2014#^c09]]). 65% of Mi1 cells are "tonic": depolarised for as long as the light is on ([[Behnia 2014#^c24]]); they depolarise fully to small increases and then cannot respond strongly to more ([[Behnia 2014#^c25]]). Mi1's voltage gain changes by a factor of about 4 between contrasts 0.2 and 0.9 ([[Matulis 2020#^c21]]), moving within 100 to 200 ms for low to high contrast and 300 to 400 ms the other way ([[Matulis 2020#^c24]], [[Matulis 2020#^c25]]), with no saturation ([[Matulis 2020#^c23]]) and little change of filter shape ([[Matulis 2020#^c22]]). It is not lost when Mi1's own output, L5 or L3 is silenced ([[Matulis 2020#^c26]], [[Matulis 2020#^c28]], [[Matulis 2020#^c29]]). The strongly adapting cells (L5, Mi1, Mi4) are all on the ON side ([[Matulis 2020#^c06]]); Tm2 shows some adaptation and Tm1, Tm4, Tm9 less ([[Matulis 2020#^c07]]); T5 adapts less than T4 ([[Matulis 2020#^c47]]), a calcium result.
- A model of Mi1 voltage from Matulis 2020 is a high-pass filter (τ 30 ms), tanh, and a low-pass filter (τ 50 ms) ([[Matulis 2020#^c38]]). It reproduces the fast gain change with fixed parameters ([[Matulis 2020#^c40]]). Those are the authors' choices fitted to Mi1 voltage, not measured constants. The model of Borst 2025 says a transient hyperpolarisation, sag and rebound may come from two low-pass filters of different time constants or from active membrane currents, and that depression or desensitisation would give L1 and L2 a sag but not a rebound; it does not model them ([[Borst 2025#^c38]], [[Borst 2025#^c41]]). Clark 2011 has no measured filter for L1 and L2 and puts in a high-pass filter after blowfly reports ([[Clark 2011#^c44]]).
- Speculation from gene expression: C2 may feed GABA back onto L1 through cation-gated channels, and Lai cells may give depolarising feedback to photoreceptors ([[Davis 2020#^c60]], [[Davis 2020#^c61]], [[Davis 2020#^c63]]). These are inferences from RNA, not recordings.

**Behaviour and the eye as a whole.** In phototaxis light adaptation lowers sensitivity by about two orders of magnitude to UV and green, and R1 to R6 drive fast phototaxis ([[Gao 2008#^c37]], [[Gao 2008#^c39]]); this is a group behaviour, not a cell's gain. In the electroretinogram a deep red background lowered the sensitivity of reduced-screening flies, read as adaptation ([[Sharkey 2020#^c18]]), and the curve was fitted with a Naka-Rushton function ([[Sharkey 2020#^c37]]).

**Against the model's assumption** (that light makes the photoreceptor fire spikes, and the spikes silence later cells).
- The recorded outer photoreceptor responds with a graded voltage that adapts with light and has a 25 to 40 mV plateau, not a spike train ([[Juusola 2001#^c05]], [[Dau 2016#^c06]], [[Dau 2016#^c07]]). A unit with fixed gain would miss the fall of gain and the speeding up described above.
- The cells after it carry sustained or adapting signals in voltage (Mi1: [[Behnia 2014#^c24]], [[Matulis 2020#^c21]]), which a silencing spike would not.

**For it:** nothing on the page shows photoreceptors firing spikes.

**Not settled by these.**
- Any resting voltage or release rate of L1, L2, L3, Mi4, Tm cells, T4 or T5; the sources give voltage only for R1-R6, LMCs and Mi1, and in calcium for the rest.
- Whether the LMC's compression is its own or inherited. [[Dau 2016#^c25]] sees no flattening of voltage distribution in R1-R6 as is often seen in wild-type LMCs.
- The first-order time constant of a photoreceptor's adaptation at the mean light, which the pages give as 2 to 3 s ([[Juusola 2017#^c07]], [[Dau 2016#^c24]]) and as 15 to 20 s for the mean ([[Dau 2016#^c23]]); these are different measures and the sources do not reconcile them.
- All the adaptation constants of R1-R6 are from the dorsal or somatic recording and one wavelength (green or 525 nm); the other receptor types are not given.

*Added later on 2026-11-24, from the six sources read for the eye's first synapse.* The detail is in [[Q032 where a graded cell rests|Q032]].

- **The first synapse adapts as well as the photoreceptor.** Its gain falls and its filtering goes from low-pass to high-pass as the light brightens, in the blowfly ([[Juusola 1995a#^c45]], [[Juusola 1995a#^c46]]); the lamina cell's mean potential comes back to its dark level in bright light ([[Juusola 1995a#^c12]]). In *Drosophila* the lamina cell's output grows over repeated stimulation with a time constant of 1.4 to 5.4 s, by the light level ([[Zheng 2009#^c18]]), and that needs the receptor's sensitivity and the feedback from L2 ([[Nikolaev 2009#^c10]], [[Nikolaev 2009#^c23]]).
- **One mechanism of it, in the blowfly, is not a synapse.** The potential of the space around the terminals rises with light by up to about 20 mV, with a time constant of 30 ms for dim steps, and is subtracted from the photoreceptor's signal at the terminal ([[Weckstrom 2010#^c23]], [[Weckstrom 2010#^c24]], [[Weckstrom 2010#^c35]]); it holds 10 to 15 mV for as long as a bright background lasts ([[Weckstrom 2010#^c19]]). The article ascribes to it at least 20 mV of the shift of the synapse's curve by bright backgrounds ([[Weckstrom 2010#^c43]], an interpretation; the shift itself is another article's number). The cartridge is also more isolated in light, 7.8 against 6.0 MΩ ([[Weckstrom 2010#^c26]], [[Weckstrom 2010#^c27]]).
- **Three time scales, then, at one synapse**: milliseconds for the first of the transient, which no source read explains ([[Weckstrom 2010#^c46]]); tens of milliseconds for the space's potential; seconds for the gain in *Drosophila*.

## In the project

- The model has none: a held stimulus is a held rate, and a graded neuron's release follows its voltage for as long as it is held ([[limitations#^B10|limitation B10]]).
- Whether a release that forgets a steady level is what keeps the fly's cells in their working range is hypothesis H2 of [[Q032 where a graded cell rests|Q032]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Behnia 2014]]

Drosophila melanogaster, sex not stated, 1 to 2 days after eclosion, awake and immobilised, at room temperature (no number given); in vivo whole-cell current-clamp recording from the cell body of one medulla neuron per fly; light from a projector on a screen in front of the fly; voltage only, no spikes reported either way.

- [[Behnia 2014#^c09|c09]] *observation*. Mi1, Tm3, Tm1 and Tm2 all keep a sustained response through a 5 s brightness increment or decrement from an intermediate grey.
- [[Behnia 2014#^c24|c24]] *observation*. Two classes of Mi1 were found. In the "tonic" class, 65% of the recorded Mi1 cells, the cell depolarised to a brightness increment, stayed depolarised for as long as the light was on and returned to its earlier level only when the light went off.
- [[Behnia 2014#^c25|c25]] *observation*. Tonic Mi1 cells depolarise fully to very small increases in light and, being then depolarised, cannot respond strongly to a further increase.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c38|c38]] *interpretation*. A response with a transient hyperpolarization, a sag and a rebound can arise in two ways: from the difference of two low-pass filters with different time constants, or from intrinsic active membrane properties such as a hyperpolarization-activated current or the deactivation of a K-current.
- [[Borst 2025#^c41|c41]] *interpretation*. Short-term depression of release and desensitisation of the receptor could each give L1 and L2 a sag but not a rebound; neither was modelled.

### [[Clark 2011]]

Drosophila melanogaster, sex and age not stated. Tethered flies walking on an air-suspended ball (turning), at 34 °C; two-photon imaging of the calcium indicator TN-XXL in L1 and L2 axon terminals in the medulla, with stimuli at 575 nm. Genetic silencing of L1 or L2 with shibire-ts. Plus a numerical model of an array of Hassenstein-Reichardt correlators.

- [[Clark 2011#^c05|c05]] *observation*. To a light edge crossing at 80 degrees per second the calcium in the L1 M1 terminal falls and stays low until a dark edge passes, when it rises transiently and returns to baseline.
- [[Clark 2011#^c06|c06]] *observation*. To the same edges the L2 terminal's calcium falls transiently for a light edge and rises transiently for a dark edge.
- [[Clark 2011#^c08|c08]] *observation*. The L1 and L2 terminals differ in how their calcium goes on over long stimuli.
- [[Clark 2011#^c09|c09]] *observation*. Over a four-second light presentation the L2 terminal's calcium adapts back to near baseline.
- [[Clark 2011#^c10|c10]] *observation*. Over a four-second light presentation the L1 M1 terminal's calcium stays low, then returns to baseline with a small overshoot when the light is removed.
- [[Clark 2011#^c18|c18]] *interpretation*. The authors take the persistence of calcium responses in L1 and L2 terminals over seconds to reflect adaptation at the synapse, not slow signalling that matters for motion detection.
- [[Clark 2011#^c27|c27]] *observation*. The edge preference of the L1 and L2 pathways is about the same when luminance is lowered tenfold.
- [[Clark 2011#^c44|c44]] *model*. The model has no measured physiological filter for L1 or L2; a high-pass filter is put in because blowfly lamina cells are reported to be high-pass or band-pass, suppressing absolute contrast over times longer than about 50 to 100 ms.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c17|c17]] *observation*. At higher luminance the photoreceptor's responses become proportionally smaller, faster and less noisy, and its dynamic range shifts to match the statistics of the stimulus.
- [[Currier 2023#^c18|c18]] *observation*. Photoreceptor adaptation has several causes: Ca2+-dependent regulation of the phototransduction cascade, inactivation of microvillar compartments, and feedback from downstream neurons.
- [[Currier 2023#^c36|c36]] *interpretation*. Neural superposition is said to reduce noise and improve sensitivity in low light, by pooling photoreceptors that see the same point.
- [[Currier 2023#^c50|c50]] *observation*. L3 encodes luminance and L2 encodes contrast, the change in luminance; L1 lies between and encodes both.
- [[Currier 2023#^c52|c52]] *observation*. L1 and L2 change their responses to repeated naturalistic contrast sequences, and L5 adapts strongly to the range of stimulus contrasts, adjusting its sensitivity as that range changes.
- [[Currier 2023#^c58|c58]] *observation*. Amacrine cells provide GABAergic lateral inhibition to monopolar cells and feedback inhibition to photoreceptors; changing transmission in Lai alters the recovery time of photoreceptors and L2.
- [[Currier 2023#^c79|c79]] *observation*. Some cells, such as Mi1, rescale their response amplitudes to match the range of stimulus contrasts; membrane potential changes are fairly uniform across a cell's compartments while calcium responses can differ.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c06|c06]] *measurement*. Wild-type R1-R6 photoreceptors given a 1 s pulse peak at 18.62 ± 4.28 mV (Dim), 48.60 ± 4.14 mV (Mid) and 51.35 ± 3.64 mV (Bright), measured from the resting level (mean ± SEM, 5 cells).
- [[Dau 2016#^c07|c07]] *measurement*. Wild-type R1-R6 photoreceptors settle to a plateau during a 1 s pulse of 12.51 ± 3.29 mV (Dim), 27.28 ± 3.86 mV (Mid) and 22.36 ± 2.23 mV (Bright) (mean ± SEM, 5 cells); the plateau is lower at Bright than at Mid.
- [[Dau 2016#^c08|c08]] *observation*. A fly photoreceptor's response to a long pulse has an initial peak and a plateau; the peak is large for Mid and Bright pulses and not for Dim ones.
- [[Dau 2016#^c09|c09]] *interpretation*. The initial peak is explained by a dark-adapted photoreceptor having most of about 30,000 microvilli (sampling units) available to give quantum bumps, whose summation makes the peak; afterwards many are refractory for 50 to 300 ms, so the plateau is lower than the peak.
- [[Dau 2016#^c10|c10]] *interpretation*. Quantum bumps shrink under brighter stimulation, because of calcium-dependent feedback and the reduced driving force as the cell depolarises, which adds to the lower plateau at Bright than at Mid.
- [[Dau 2016#^c23|c23]] *observation*. During repeated naturalistic stimulation at Mid and Bright, the mean response of R1-R6 photoreceptors relaxes to a less depolarised steady level in about 15 to 20 s; at Dim it stays relatively unchanged.
- [[Dau 2016#^c24|c24]] *measurement*. The size of the response modulation (standard deviation of each 1 s response to Mid naturalistic stimulation) decays exponentially over repetitions with a time constant of 2.83 ± 0.06 s in wild-type photoreceptors; the mutant's is 2.49 ± 0.07 s.
- [[Dau 2016#^c25|c25]] *observation*. None of the R1-R6 outputs examined showed a flattening or widening of the distribution of voltages, which is often seen in the output of the wild-type LMCs after them.
- [[Dau 2016#^c26|c26]] *measurement*. Wild-type R1-R6 photoreceptors have larger output modulation at brighter naturalistic stimulation: standard deviation 6.85 ± 0.37 mV (Bright), 5.93 ± 0.40 mV (Mid) and 2.16 ± 0.27 mV (Dim) (mean ± SEM, 7 cells, 19 °C).
- [[Dau 2016#^c27|c27]] *measurement*. From Mid to Bright (a 1 log unit rise) the operational range of wild-type photoreceptors widens by about 15%, with signal power up at 8 to 22 Hz and noise power unchanged.
- [[Dau 2016#^c41|c41]] *measurement*. The wild-type photoreceptors' information rate rises about 10% from Mid to Bright by triple extrapolation (about 25% by Shannon's method), whereas the mutant's falls about 5%.
- [[Dau 2016#^c43|c43]] *interpretation*. The noise power spectrum of a photoreceptor's response largely represents the frequency makeup of its average quantum bump; wild-type and mutant bumps adapted to a similar size, and the larger wild-type responses at Bright comprise more bumps.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c60|c60]] *interpretation*. One speculative scenario: C2 cells, like Mi1, depolarise to light, and the GABA-gated cation channels (Grd and Lcch3) in L1 let C2 feed back negatively onto L1, returning its membrane potential nearer rest and speeding its response to later luminance changes.
- [[Davis 2020#^c61|c61]] *interpretation*. If the GABA-A receptors in L1 were instead ordinary chloride channels, GABA would resemble the light response of L1 and give positive feedback, which the article finds less consistent with the transient response of L1 and L2 to light.
- [[Davis 2020#^c63|c63]] *interpretation*. A proposed depolarising feedback from photoreceptor targets lets photoreceptors operate over a very wide range of light levels, from moonlight to bright sunlight; the article suggests that Lai cells, which express ort and so are thought to hyperpolarise in light, release more glutamate and give this feedback through EKAR in the photoreceptors.

### [[Fenk 2022]]

Female Drosophila melanogaster (and D. suzukii for one figure), reared at 25 °C; 36 to 60 hours old for patch clamp, 2 to 5 days old for flight and walking; head fixed to the thorax and tethered; whole-cell current clamp from LC14, HS and VS cells with the bath at 25 to 26 °C; retina position followed by tracking the deep pseudopupil under infrared light.

- [[Fenk 2022#^c32|c32]] *interpretation*. The authors speculate that spontaneous retinal saccades could refresh the visual image in the face of receptor adaptation.

### [[Freifeld 2013]]

Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.

- [[Freifeld 2013#^c12|c12]] *observation*. With small circles L2's response amplitude changed little during the stimulus; with large circles it fell significantly.
- [[Freifeld 2013#^c13|c13]] *observation*. All hyperpolarising responses of L2 decayed, whereas depolarising responses decayed only with surround stimulation.
- [[Freifeld 2013#^c30|c30]] *observation*. With GABA receptor antagonists present, the hyperpolarising response to a static dark bar's removal was no longer sustained.
- [[Freifeld 2013#^c35|c35]] *interpretation*. GABAergic inputs may allow the pooling of space by L2 to change with the ambient light level, a suggestion the article does not test.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c36|c36]] *interpretation*. The direct R7 to Tm5 pathway and the indirect R7 to Dm8 to Tm5 pathway may work at different UV intensities: Dm8 at low UV against bright visible light, the direct pathway at high UV.
- [[Gao 2008#^c37|c37]] *measurement*. Wild-type flies were about ten times more sensitive in phototaxis to UV than to green light, and light adaptation lowered sensitivity to both by about two orders of magnitude relative to dark adaptation.
- [[Gao 2008#^c38|c38]] *definition*. Light sensitivity in the phototaxis test is the negative logarithm of the least light intensity that attracted 75% of the flies.
- [[Gao 2008#^c39|c39]] *observation*. Fast phototaxis to UV and green light is driven mainly by R1 to R6, with R7 adding to UV but not green phototaxis in the light-adapted state.
- [[Gao 2008#^c40|c40]] *observation*. The wild-type phototactic response to UV rose with intensity along a sigmoidal curve, but the response to green light was not monotonic and fell at high green intensities.

### [[Juusola 1995a]]

Blowfly (Calliphora vicina), both sexes, adults, not Drosophila. Intracellular recordings from R1-6 photoreceptor somata, from large monopolar cells (LMC) of the lamina and (three times) from photoreceptor axon terminals, at room temperature, in the dark and at eight backgrounds of a point-like LED (555 nm) up to about 500,000 photons/s.

- [[Juusola 1995a#^c09|c09]] *observation*. In blowflies, the large dark-adapted photoreceptor responses show a damped oscillation, a dip, about 50 ms after the light steps starts; the dip is smaller the shorter the interval between stimuli and absent at intervals under 200 ms.
- [[Juusola 1995a#^c10|c10]] *measurement*. In blowflies, at a background of 500,000 photons/s the photoreceptor's contrast responses sit on a mean depolarisation of about 20 mV above its dark resting potential.
- [[Juusola 1995a#^c11|c11]] *measurement*. In blowflies, the mean photoreceptor potential rises with the background light and usually saturates 20 to 25 mV above the dark resting potential.
- [[Juusola 1995a#^c12|c12]] *observation*. In blowflies, the mean LMC potential hyperpolarises (in LMCs with large responses) at low backgrounds but, at high backgrounds, returns towards or beyond the dark resting potential.
- [[Juusola 1995a#^c13|c13]] *observation*. In blowflies, an LMC exposed to a change of background (a contrast step) within 300 ms returns its membrane potential towards the dark-adapted value, unlike a photoreceptor.
- [[Juusola 1995a#^c22|c22]] *observation*. In blowflies, LMC responses to 300-ms contrast steps become more transient as the background rises.
- [[Juusola 1995a#^c23|c23]] *observation*. In blowflies, the decay of LMC step responses towards a plateau is faster and larger for hyperpolarising (light-on) responses than for depolarising (off) ones.
- [[Juusola 1995a#^c24|c24]] *observation*. In blowflies, the peak size of LMC on-transients stays fairly constant as the background rises.
- [[Juusola 1995a#^c25|c25]] *observation*. In blowflies, the LMC's off-transients, generally larger than its on-transients, increase with the background intensity.
- [[Juusola 1995a#^c28|c28]] *observation*. In blowflies, both the photoreceptor and the LMC voltage distributions change from Gaussian at low backgrounds to skewed at higher backgrounds.
- [[Juusola 1995a#^c31|c31]] *observation*. In blowflies, with increasing background the photoreceptor's gain (voltage per unit contrast) widens in bandwidth and its 3-dB cut-off frequency moves to higher values.
- [[Juusola 1995a#^c32|c32]] *observation*. In blowflies, with increasing background the LMC's gain shows increased attenuation of low frequencies.
- [[Juusola 1995a#^c33|c33]] *measurement*. In blowflies, the LMC's 3-dB cut-off frequency reaches 80 Hz at a background of about 500,000 photons/s (for the one example in Figure 7), and 109.3 ± 28.9 Hz (mean ± SD, n = 12) across cells at the highest background.
- [[Juusola 1995a#^c38|c38]] *measurement*. In blowflies, raising the background by 3.5 log units reduces the synaptic amplification about 2.5-fold, from about 10 to about 4.
- [[Juusola 1995a#^c39|c39]] *measurement*. In blowflies, the difference between the photoreceptor's and the LMC's time to peak in the linear impulse responses is smallest (2 to 3.5 ms) at the three highest backgrounds and largest at the lowest background.
- [[Juusola 1995a#^c45|c45]] *measurement*. In blowflies, the synaptic gain at the lowest background (about 160 photons/s) is about 13-fold for low frequencies and rolls off to fourfold at 60 Hz.
- [[Juusola 1995a#^c46|c46]] *measurement*. In blowflies, at the highest background (about 500,000 photons/s) the synaptic gain at 1 Hz is approximately unity and increases steadily up to about 150 Hz.
- [[Juusola 1995a#^c47|c47]] *observation*. In blowflies, as the background rises the synaptic amplification is reduced continuously from 1 to 150 Hz (coherence 0.60 to 0.98), more at low frequencies.
- [[Juusola 1995a#^c48|c48]] *observation*. In blowflies, increased light adaptation gradually changes the synaptic signal transfer from low-pass to band-pass filtering, with decreased synaptic delay and increased contrast gain, while the overall synaptic gain and the intrinsic noise are reduced.
- [[Juusola 1995a#^c49|c49]] *measurement*. In blowflies, the group delay of the synapse falls exponentially from 9 ms to 3.3 ms as the background is raised from about 160 to about 500,000 photons/s.
- [[Juusola 1995a#^c51|c51]] *observation*. In blowflies, the LMC's noise is larger in amplitude than the photoreceptor's, and the variance of the noise in both first rises and then falls with background intensity, returning near the values of dark-adapted cells.
- [[Juusola 1995a#^c52|c52]] *observation*. In blowflies, photoreceptor noise power rises to a maximum at an intermediate background and then falls and shifts to higher frequencies at more intense backgrounds.
- [[Juusola 1995a#^c53|c53]] *observation*. In blowflies, the LMC noise power is largest at the lowest background (160 photons/s) and falls towards higher frequencies as the background increases.
- [[Juusola 1995a#^c56|c56]] *measurement*. In blowflies, the fitted time constant of the elementary events of the synapse's intrinsic noise decreases from about 8 ms to about 0.1 ms as the background goes from 160 to 16,000 photons/s.
- [[Juusola 1995a#^c57|c57]] *interpretation*. In blowflies, the light-adaptational shift of the intrinsic noise to higher frequencies suggests that the functional transmitter packets get smaller, not necessarily equal to physical vesicles; the amount of transmitter released tonically seems fairly constant but its effective quantal size is reduced.
- [[Juusola 1995a#^c58|c58]] *observation*. In blowflies, both pre- and postsynaptic signal-to-noise ratio approximately follow SNR = k times the square root of the light intensity I, with k a proportionality constant.
- [[Juusola 1995a#^c65|c65]] *model*. In a descriptive model for the blowfly synapse, the kinetics of the tonic release of histamine from the photoreceptor axon terminals change with the mean photoreceptor depolarisation.
- [[Juusola 1995a#^c67|c67]] *interpretation*. In the same model, changes in transmitter release are slower at low backgrounds, where the mean photoreceptor potential is low and the photoresponses are slow, and the modulation of release at high presynaptic potentials is fast.
- [[Juusola 1995a#^c69|c69]] *observation*. In blowflies, light adaptation increases the overall contrast gain of both the pre- and postsynaptic signals but decreases both the synaptic gain and the transfer delay.
- [[Juusola 1995a#^c70|c70]] *interpretation*. In blowflies, the reduction of synaptic gain with background seems a direct result of the reduction of low frequencies; the authors name low-passed field potentials in the extracellular space inside the synaptic cartridge as the only mechanism they know that could subtract them.
- [[Juusola 1995a#^c71|c71]] *interpretation*. In blowflies, voltage-dependent potassium channels in the photoreceptor may compress large depolarisations and broaden the range for presynaptic contrast responses; the compression should affect the on responses preferentially.
- [[Juusola 1995a#^c72|c72]] *observation*. In blowflies, the adaptational change of the synaptic gain is associated with increased skewness of the pre- and postsynaptic response histograms.
- [[Juusola 1995a#^c74|c74]] *interpretation*. In blowflies, the photoreceptor-to-LMC synapse is described as the transfer of graded potentials in which, when responses are skewed by a Gaussian light stimulus, positive contrasts are compressed and amplification of negative contrasts is increased.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c05|c05]] *measurement*. Under steady bright light the photoreceptor's mean potential levels off at 25 to 40 mV above the dark resting potential, and its voltage noise variance is much reduced.
- [[Juusola 2001#^c06|c06]] *measurement*. The steady depolarisation at the brightest background (about 3 × 10^6 photons/s) is on average 39 ± 9% (n = 14) of the cell's largest impulse response in the dark.
- [[Juusola 2001#^c07|c07]] *measurement*. Over a 10^4-fold rise in mean light the voltage signal to a given contrast grows in variance by (5 ± 1)^2 times, and then levels off like the mean potential.
- [[Juusola 2001#^c11|c11]] *observation*. Voltage noise rises with mean light up to about BG-3 or BG-2, at first exceeding the signal, and then falls quickly at BG-1 and BG0.
- [[Juusola 2001#^c12|c12]] *measurement*. The signal-to-noise ratio of the voltage response improves 30 to 90 times with light adaptation, roughly as the square root of intensity (as expected of photon noise), and flattens at the highest intensities.
- [[Juusola 2001#^c13|c13]] *observation*. In dim light the signal power of the photoreceptor lies at low frequencies; brighter backgrounds move power to high frequencies and cut it at the low-frequency end.
- [[Juusola 2001#^c14|c14]] *measurement*. The 3-dB cut-off of the contrast-to-voltage gain rises with mean light and reaches about 25 Hz on average at the brightest background.
- [[Juusola 2001#^c16|c16]] *interpretation*. The drop in low-frequency coherence with light adaptation is put down to low-frequency noise and to the speed of adaptation, a dynamic nonlinearity that lowers the gain of slow voltage responses as the mean light rises.
- [[Juusola 2001#^c17|c17]] *measurement*. The photoreceptor's voltage response has a pure time delay (dead-time) that is largest, about 25 ms, at the dimmest background and falls roughly exponentially to about 10 ms at BG0.
- [[Juusola 2001#^c18|c18]] *measurement*. The time to peak of the linear impulse response is halved, from about 40 ms at the lowest mean light to about 20 ms at the brightest.
- [[Juusola 2001#^c19|c19]] *observation*. The amplitude of the linear impulse response grows with mean light and saturates above BG-2, while its latency and total duration shorten; the rise time also shortens.
- [[Juusola 2001#^c21|c21]] *measurement*. Information capacity of the photoreceptor rises from about 30 bits/s at BG-4 to about 200 bits/s at BG0.
- [[Juusola 2001#^c22|c22]] *measurement*. At BG0 the mean information capacity is 216 ± 61 bits/s (n = 14), and it begins to saturate between 200 and 300 bits/s as the rate of transduction reactions nears its maximum.
- [[Juusola 2001#^c23|c23]] *observation*. The photoreceptor is not truly saturated at the brightest background: a contrast of 0.32 around it is still turned into an unattenuated contrast response.
- [[Juusola 2001#^c25|c25]] *measurement*. The efficiency with which the photoreceptor codes light information rises from 5% in dim light to 17% in bright light.
- [[Juusola 2001#^c30|c30]] *measurement*. The average quantum bump gets shorter with light adaptation, from an effective duration of about 50 ms at BG-4 to about 10 ms at BG0.
- [[Juusola 2001#^c31|c31]] *measurement*. The mean bump amplitude falls about 50 to 100 times over the measured range of light levels; about 3 times of this is ohmic (lower resistance, smaller driving force) and about 15 to 30 times is a smaller light current.
- [[Juusola 2001#^c33|c33]] *observation*. At BG0 the estimated bump rate falls short of the rate expected from the light; the photoreceptors could detect only a tenth of the photons, possibly because of an intracellular pupil that limits the light flux.
- [[Juusola 2001#^c34|c34]] *measurement*. The delay and spread of bump arrival times (the bump latency distribution) stays about the same across backgrounds: the first bump appears about 10 ms after a flash and the distribution peaks about 8 ms later, with at most a 5 ms shift of the peak and 10 ms in the absolute latency.
- [[Juusola 2001#^c35|c35]] *interpretation*. The bump latency distribution, not the bump shape, is the main determinant of the shape of the light-adapted impulse response, and so of the speed of the voltage signal.
- [[Juusola 2001#^c36|c36]] *interpretation*. Adaptation in the photoreceptor is a change of bump size and duration with a nearly fixed bump timing, so that gain falls and speed rises with light while the delay does not.
- [[Juusola 2001#^c38|c38]] *model*. With a dead-time of 10 ms the bump rate is limited to about 100 events/s per microvillus, so that the cascade would saturate at about 3 × 10^6 absorbed photons/s; the measured saturation of the photon absorption is 0.1 to 0.2 of that, at 3 to 5 × 10^5 photons/s.
- [[Juusola 2001#^c42|c42]] *measurement*. The membrane's 3-dB cut-off frequency for injected current is 45 ± 36 Hz (n = 5) in darkness and 145 ± 32 Hz (n = 6) at 3 × 10^6 photons/s.
- [[Juusola 2001#^c44|c44]] *observation*. As the mean light rises, the membrane impedance falls, extends to higher frequencies and lags the stimulus less, owing to more open light- and voltage-sensitive channels; the same current thus gives a smaller voltage.
- [[Juusola 2001#^c50|c50]] *interpretation*. The photoreceptor's signal-to-noise ratio is limited by photon shot noise at low light; at high light the Poisson light gives a good contrast signal and the limit is the speed of transduction, not the membrane.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c02|c02]] *model*. A photoreceptor's output is limited to a voltage range of about 60 mV and a bandwidth of about 200 Hz, while it follows light that changes by about a million-fold.
- [[Juusola 2017#^c06|c06]] *observation*. The largest responses were evoked at the dimmest background (darkness) and the smallest at the brightest, although all the stimuli were very bright: responses are not larger on a brighter background.
- [[Juusola 2017#^c07|c07]] *observation*. The response of a photoreceptor to a repeated stimulus adapts within about 2 seconds.
- [[Juusola 2017#^c11|c11]] *model*. A microvillus that has produced a quantum bump is refractory for about 50 to 300 ms, so that photons that hit it are lost; each microvillus is one photon-sampling unit and an R1-R6 has about 30,000.
- [[Juusola 2017#^c12|c12]] *interpretation*. By the authors' model, as the light brightens the rate of quantum bumps saturates because fewer microvilli are available, and this acts as a fast automatic adaptation that lowers sensitivity in proportion to the background.
- [[Juusola 2017#^c13|c13]] *interpretation*. In bright light a photoreceptor's receptive field could receive 10^6 to 10^9 photons a second, yet it could count only about 80,000 to 800,000 quantum bumps a second, because of the pupil and the refractory microvilli.
- [[Juusola 2017#^c14|c14]] *interpretation*. In bright light the quantum bumps had adapted to a similar size, close to their minimum, so a larger response contained more bumps rather than larger ones.
- [[Juusola 2017#^c20|c20]] *interpretation*. The pupil (screening-pigment migration, 1 to 10 s) and the photomechanical rhabdomere contractions (0.01 to 1 s) regulate the light the photoreceptor receives, before refractory sampling.
- [[Juusola 2017#^c21|c21]] *measurement*. Within 8 to 20 ms of a flash the rhabdomeres of the ommatidia facing the light moved towards the front of the eye, reached their largest displacement (0.2 to 1.2 µm, depending on intensity) in 70 to 200 ms, and returned more slowly; movement was larger and faster for brighter flashes.
- [[Juusola 2017#^c22|c22]] *measurement*. A bright flash shifts a photoreceptor's receptive field by 0.5 to 4.0°, away from pointing at the light; the first movement is the largest and about 30% contraction remains after 10 s of 1 s flashes.
- [[Juusola 2017#^c28|c28]] *measurement*. Moderately light-adapted wild-type R1-R6 had a mean acceptance angle of 7.70 ± 0.52° (SEM, 6 cells), 18.44 ± 3.5% narrower than the same cells dark-adapted.

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c16|c16]] *observation*. The extension of the LMC's bandwidth depended on the light's intensity, contrast and cut-off frequency; it was largest, about 920 to 1000 Hz, for 50 to 200 Hz high-contrast bursts at daylight intensities.
- [[Mansour 2026#^c23|c23]] *measurement*. Housefly photoreceptors give a signal-to-noise ratio of about 1000 to 8000 for fast contrast changes in bright daylight; each absorbs about 10^5 to 10^6 photons per second through about 54,000 microvilli.
- [[Mansour 2026#^c29|c29]] *model*. When photoreceptors hyperpolarise below the working range of the synapse, feedback depolarises them phasically; when their voltage rises above it, the feedback is reduced or switched off.
- [[Mansour 2026#^c31|c31]] *model*. In the model, removing the excitatory feedback from lamina interneurons to the photoreceptor terminals degrades the fidelity of both photoreceptor and LMC signals, but the jump to high frequency persists with altered adaptive properties.
- [[Mansour 2026#^c32|c32]] *interpretation*. Under daylight the feedback acts as an additional high-pass mechanism, widening the synapse's bandwidth.
- [[Mansour 2026#^c38|c38]] *interpretation*. The responses cannot be measured in a true steady state, because they continually reflect ongoing adaptation and network dynamics.
- [[Mansour 2026#^c39|c39]] *interpretation*. Prolonged exposure to bright backgrounds with Gaussian-noise stimulation raises the refractoriness of the photoreceptor's microvilli, reduces the efficiency with which it counts photons and suppresses the neural responses.
- [[Mansour 2026#^c40|c40]] *interpretation*. In bright light (above 10^7 photons per second) the refractoriness of the microvilli stops most absorbed photons from giving a quantal response, and the photoreceptor thus does not saturate.
- [[Mansour 2026#^c41|c41]] *interpretation*. A microvillus makes a quantum bump only after it has fully recovered from its previous phototransduction event.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c20|c20]] *interpretation*. L3 forms a cluster of its own, with the only sustained response among the L types, and Mi9 is its strongest output and also sustained; cluster 7 with L3 is proposed as a luminance channel.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c01|c01]] *measurement*. Photoreceptors R1 to R6 in the lamina were close to linear in their calcium response to a change of contrast between 0.2 and 0.9, with a gain ratio of about 1.
    - supported by [[Matulis 2020#^c02]]
- [[Matulis 2020#^c02|c02]] *interpretation*. Photoreceptors do not adapt to contrast.
    - supports [[Matulis 2020#^c01]]
- [[Matulis 2020#^c03|c03]] *measurement*. The lamina cells L1 to L4 showed relatively little contrast adaptation in their calcium signals.
- [[Matulis 2020#^c04|c04]] *measurement*. The lamina cell L5 showed strong contrast adaptation in its calcium signal, with a low-to-high contrast gain ratio near 3.5 (4.5 is complete adaptation).
- [[Matulis 2020#^c05|c05]] *observation*. L1, L2 and L3, which receive direct input from photoreceptors, showed relatively linear calcium responses to contrast, while cells further along could adapt strongly (L5) or stay mostly linear (L4).
- [[Matulis 2020#^c06|c06]] *observation*. The most strongly adapting cells (L5, Mi1 and Mi4) are all in the ON-motion pathway.
- [[Matulis 2020#^c07|c07]] *observation*. In the OFF-motion pathway one cell type, Tm2, showed some contrast adaptation; the other OFF-pathway cells recorded (Tm1, Tm4, Tm9) showed less.
    - supported by [[Matulis 2020#^c43]]
- [[Matulis 2020#^c08|c08]] *definition*. The degree of contrast adaptation of a cell is the ratio of the peak of the linear filter fitted in the low-contrast epochs to the peak of the filter fitted in the high-contrast epochs. A ratio of 1 means linear, 4.5 (the ratio of the two contrasts) means complete adaptation, and a ratio below 1 means more gain at high contrast.
- [[Matulis 2020#^c09|c09]] *observation*. In most cell types the calcium signal was higher in the high-contrast epochs (a baseline shift), as some retinal cells depolarize at high contrast.
- [[Matulis 2020#^c11|c11]] *observation*. In both the dendrites and the axon terminals of Mi1 the calcium responses to repeated noise were similar in amplitude in low-contrast and high-contrast epochs, and the filters showed strong gain changes.
- [[Matulis 2020#^c12|c12]] *observation*. Mi1 calcium signals showed no saturation in the high-contrast epochs (the true signal against the prediction of the normalised linear filters), so neither the indicator nor the calcium signal saturated.
- [[Matulis 2020#^c13|c13]] *observation*. The other cell types of the circuit did not show saturation either, by the same measure.
- [[Matulis 2020#^c14|c14]] *observation*. In Mi1 axon terminals the filter kinetics did not change substantially between low-contrast and high-contrast epochs.
    - qualified by [[Matulis 2020#^c15]]
- [[Matulis 2020#^c15|c15]] *measurement*. In Mi1 dendrites the calcium filter in low-contrast epochs was faster, its half-decay time after the peak coming earlier (p = 0.0014, two-tailed Wilcoxon signed-rank test); in the retina high-contrast responses tend to be faster.
    - qualifies [[Matulis 2020#^c14]]
    - qualified by [[Matulis 2020#^c22]]
- [[Matulis 2020#^c16|c16]] *observation*. Changes in filter kinetics like those in Mi1 dendrites were visible in many other cell types.
- [[Matulis 2020#^c17|c17]] *observation*. When the contrast flicker was shown only in a disk 10 degrees across over the receptive fields of Mi1 cells, contrast adaptation remained: the low-contrast gain was slightly reduced against the full-field flicker, and the gain ratio only slightly so, also with a 20 degree disk.
- [[Matulis 2020#^c18|c18]] *observation*. In whole-cell recordings of Mi1 the membrane voltage trace showed no visible sign of where the contrast changed, as if the gain compensated for the change of contrast at once.
- [[Matulis 2020#^c19|c19]] *definition*. The local gain of a cell is the slope of the best-fit line between the prediction of a single filter fitted to the whole response and the true response, in each 100 ms bin; it is normalised to 1 in the high-contrast epoch.
- [[Matulis 2020#^c21|c21]] *measurement*. The linear filter of Mi1 voltage changed in gain by a factor of about 4 between low-contrast and high-contrast epochs, which nearly cancels the change of input contrast from 0.2 to 0.9.
- [[Matulis 2020#^c22|c22]] *observation*. The shape and kinetics of the Mi1 voltage filter did not differ strongly between the two contrast conditions.
    - qualifies [[Matulis 2020#^c15]]
- [[Matulis 2020#^c23|c23]] *observation*. Mi1 voltage showed no saturation: against a single linear prediction there was no sigmoidal shape, so the gain difference between contrasts is not membrane voltage saturation.
- [[Matulis 2020#^c24|c24]] *measurement*. The Mi1 voltage gain moved from about 4 to about 1 within 100 to 200 ms after the contrast went from low to high, the same scale as the Mi1 linear filter.
- [[Matulis 2020#^c25|c25]] *measurement*. The Mi1 voltage gain recovered more slowly when contrast went from high to low, on a timescale of 300 to 400 ms.
- [[Matulis 2020#^c26|c26]] *observation*. Silencing the synaptic output of Mi1 with tetanus toxin left Mi1 contrast adaptation in its calcium signal unaffected.
- [[Matulis 2020#^c28|c28]] *observation*. With L5 silenced, Mi1 responded to light increments as before but showed larger calcium decreases to light decrements; its contrast adaptation was not affected.
- [[Matulis 2020#^c29|c29]] *observation*. With L3 silenced, Mi1 contrast adaptation was unchanged.
- [[Matulis 2020#^c35|c35]] *measurement*. The glutamate input to Mi1 responded more strongly to high-contrast than to low-contrast flicker, with a gain ratio significantly lower than that of Mi1 calcium and similar to that of L1 calcium.
    - supported by [[Matulis 2020#^c36]]
- [[Matulis 2020#^c36|c36]] *interpretation*. Synaptic depletion of glutamatergic input is not the origin of Mi1 contrast adaptation; it arises downstream of L1 calcium signals.
    - supports [[Matulis 2020#^c35]]
- [[Matulis 2020#^c38|c38]] *model*. A linear-nonlinear-linear model of Mi1 voltage: the stimulus is filtered by a high-pass filter L1(t) = (1 - t/τ1) exp(-t/τ1) with τ1 = 30 ms, passed through tanh with a scale γ = 0.01, and filtered by a low-pass filter L2(t) = (t/τ2) exp(-t/τ2) with τ2 = 50 ms.
- [[Matulis 2020#^c40|c40]] *model*. The LNL model with fixed parameters reproduces the fast gain changes in Mi1 voltage and the dependence of the extracted filter on contrast; fitted by LN models its nonlinearity shows no saturation, because the second filter hides it.
- [[Matulis 2020#^c41|c41]] *interpretation*. Saturation at the glutamate transduction step, filtered in time to give the membrane voltage, is one possible place for the LNL model's saturation.
- [[Matulis 2020#^c43|c43]] *interpretation*. The OFF-pathway cells Tm1, Tm2, Tm4 and Tm9 showed less contrast adaptation than the ON-pathway ones, which is read as a reduced adaptation in T5 compared with T4.
    - supports [[Matulis 2020#^c07]]
- [[Matulis 2020#^c44|c44]] *observation*. Adding 0.6-contrast flicker to the grating lowered the amplitude of the Mi1 oscillations but did not attenuate the Tm3 responses to the grating, and it strongly suppressed T4.
- [[Matulis 2020#^c45|c45]] *observation*. With added flicker the baseline calcium of Mi1 and Tm3 rose gradually.
- [[Matulis 2020#^c46|c46]] *measurement*. The amplitude of the 1 Hz component fell in Mi1 as flicker contrast grew, and was nearly constant in Tm3; the mean T4 response fell similarly to that of Mi1.
    - supported by [[Matulis 2020#^c49]]
- [[Matulis 2020#^c47|c47]] *measurement*. T5 had slightly smaller mean responses with added flicker and adapted less than T4 to the two highest flicker contrasts (p = 0.02, two-tailed Wilcoxon signed-rank test).
- [[Matulis 2020#^c55|c55]] *model*. Perfect contrast adaptation, modelled by rescaling each scene to unit variance, raised the fraction of response variance explained by the velocity, in an HRC on natural scenes, from about 20% to over 50% (one arm adapted) and to more than 80% (both arms).
- [[Matulis 2020#^c56|c56]] *model*. With inputs rectified to ON only or OFF only, the ON HRC performed poorly against the OFF HRC without adaptation, and adding contrast adaptation helped the ON channel substantially more.
- [[Matulis 2020#^c57|c57]] *interpretation*. The contrast-adaptation improvement of the motion detector does not depend on limits of signal range, since the HRC has none, but on less variable encoding of motion across scenes.

### [[Nikolaev 2009]]

Drosophila melanogaster, females 4 days after eclosion, Oregon-R, Canton-S, ort6 and L2-shi(TS1) lines with controls; in vivo intracellular recordings from photoreceptors (R1 to R6) and large monopolar cells (LMCs, L1 to L3 not told apart) with the fly held in a brass holder, head at 19, 25 or 30 °C; naturalistic light series from a LED, 5 degrees across, at three mean levels.

- [[Nikolaev 2009#^c04|c04]] *observation*. An LMC's voltage response to the dim pulse is larger than its response to the bright pulse, the reverse of the photoreceptor's output.
- [[Nikolaev 2009#^c09|c09]] *observation*. In ort6 flies the amplitude range of LMC responses grows with light intensity, reaching at bright stimulation about the range of wild-type LMCs at dim stimulation.
- [[Nikolaev 2009#^c10|c10]] *observation*. At the ort6 synapse the most probable gain between photoreceptor and LMC voltage changes little with light intensity.
- [[Nikolaev 2009#^c11|c11]] *observation*. At the ort6 synapse the gain does not change over the 20 seconds of repeated stimulation.
- [[Nikolaev 2009#^c12|c12]] *observation*. Wild-type LMCs differ in their adaptation under dim and bright light; ort6 LMCs show no such difference.
- [[Nikolaev 2009#^c13|c13]] *observation*. The time course of the ort6 LMC response is the same at dim and bright light, as in extreme light adaptation.
- [[Nikolaev 2009#^c14|c14]] *observation*. In ort6 flies the voltage range of photoreceptors compresses gradually during bright stimulation, while the range of LMCs is unchanged after the first second.
- [[Nikolaev 2009#^c15|c15]] *observation*. In ort6 flies the sensitivity of photoreceptors and LMCs stays the same or falls gradually over repeated stimulation, where wild-type LMC sensitivity rises.
- [[Nikolaev 2009#^c18|c18]] *observation*. The ort6 synaptic gain (LMC spectrum over photoreceptor spectrum) is low compared with wild type, and is highest with bright stimulation.
- [[Nikolaev 2009#^c20|c20]] *interpretation*. Two mechanisms are put forward for the rise of the LMC's input conductance over repeated stimulation: more open histamine receptors on the LMC, or more histamine released from the photoreceptor.
- [[Nikolaev 2009#^c21|c21]] *interpretation*. The results for ort6 and L2-shi are taken to mean that photoreceptor histamine release rises and falls with the voltage at the terminal, and that the adaptation of the LMC is coupled to the rate of release.
- [[Nikolaev 2009#^c22|c22]] *observation*. In L2-shi flies at 19 °C (the permissive temperature) adaptation is the same as in wild type: the spread of photoreceptor voltage narrows, the spread of LMC voltage widens, and the most probable gain increases with time.
- [[Nikolaev 2009#^c23|c23]] *observation*. At 30 °C (the restrictive temperature, L2 feedback reduced) the most probable gain stays practically unchanged over the stimulation, and the spread of photoreceptor and LMC voltages stays the same or narrows slightly.
- [[Nikolaev 2009#^c27|c27]] *interpretation*. With L2 feedback reduced, the mean voltage at the photoreceptor terminal is expected to fall, histamine release to slow, and the high-frequency content of the LMC output to fall, as in dark adaptation.
- [[Nikolaev 2009#^c28|c28]] *measurement*. In wild-type Canton-S flies, LMC output grew over the 20 s of repeated stimulation in 33 of 36 recordings (92%) at 19 °C and in 27 of 34 (79%) at 30 °C.
- [[Nikolaev 2009#^c29|c29]] *measurement*. In L2-shi flies LMC output grew in 21 of 27 recordings (78%) at 19 °C but in only 6 of 29 (21%, a small increase) at 30 °C; the control lines (UAS-shi, L2-Gal4) behaved as wild type.
- [[Nikolaev 2009#^c30|c30]] *measurement*. Of 218 recorded wild-type LMC outputs to repeated stimulation at 19 to 25 °C, 180 (about 83%) increased in sensitivity over the repetition.
- [[Nikolaev 2009#^c31|c31]] *measurement*. In a typical UAS-shi fly at 19 °C the LMC output grew by 75% over 20 s of bright repeated stimulation; at 30 °C it grew by 30% in 3 s and then settled to 10%.
- [[Nikolaev 2009#^c32|c32]] *measurement*. At 30 °C 23 of 29 L2-shi LMC recordings were adaptation-deficient, their output flat or falling like that of the photoreceptors; six showed a small increase.
- [[Nikolaev 2009#^c34|c34]] *definition*. Sensitivity of a cell is measured as the standard deviation of its voltage over repeats of one stimulus, taken over the last 8,000 samples of each of the first 20 responses; a wider distribution is read as greater sensitivity.
- [[Nikolaev 2009#^c35|c35]] *measurement*. Without L2 feedback (30 °C) the signal-to-noise ratio of L2-shi LMCs fell to about a third of that of wild type and the other controls, mostly at middle and high frequencies.
- [[Nikolaev 2009#^c36|c36]] *observation*. With L2 feedback reduced, the photoreceptor's signal-to-noise ratio was slightly better than wild type, not worse.
- [[Nikolaev 2009#^c39|c39]] *observation*. At 30 °C the responses of photoreceptors and LMCs are smaller and faster than at 19 °C.
- [[Nikolaev 2009#^c42|c42]] *measurement*. The L2 feedback onto photoreceptors boosts the photoreceptor and LMC outputs of wild-type flies by about 15% and about 40% over the first 20 s of naturalistic stimulation.
- [[Nikolaev 2009#^c43|c43]] *observation*. L2 feedback boosts mostly the high-frequency signals of the LMC output, 50 to 100 Hz, and its effect grows over time.
- [[Nikolaev 2009#^c45|c45]] *interpretation*. A dynamic balance between the light-driven histamine-gated chloride conductance and feedback-mediated synaptic conductances may set the coding strategy of the lamina to the ambient light.
- [[Nikolaev 2009#^c46|c46]] *interpretation*. Weakening the feedforward synapse (ort6) mimics extreme light adaptation, and weakening the L2 feedback (L2-shi at 30 °C) mimics dark adaptation, in the speed of the LMC output.

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c19|c19]] *observation*. Octopamine receptor agonist chlordimeform (20 μM, bath) enlarges the second phase of the L1 and L2 dark responses relative to their first phases and leaves the light responses relatively unchanged.

### [[Sharkey 2020]]

Drosophila melanogaster, sex not stated, 4 to 12 days after eclosion, flies reared at 22 °C; whole-eye electroretinogram (ERG) near the equator of the eye, wide-field light, flies with only chosen photoreceptor types able to respond (norpA rescue), dark adapted 30 min then 15 min; n = 6 flies per genotype (4 in one).

- [[Sharkey 2020#^c07|c07]] *anatomy*. The soma of the photoreceptors contains mobile pigment granules that form the fly pupil.
- [[Sharkey 2020#^c18|c18]] *interpretation*. The overall sensitivity of the reduced-screening (orange-eye) flies fell in the stimulus-response curve; the authors put this down to adaptation of the outer receptors to the deep red background light given to those flies.
- [[Sharkey 2020#^c19|c19]] *observation*. Long-wavelength light assisted the recovery of the response in Rh1 and Rh5 rescue flies after bright light.
- [[Sharkey 2020#^c29|c29]] *measurement*. Testing a normal-diet Rh6 rescue fly across 1.05 log units of light (0.45 below and 0.6 above the half-maximum intensity) changed its spectral curve only slightly, broadening at the higher and narrowing at the lower intensity.
- [[Sharkey 2020#^c34|c34]] *interpretation*. Broadened spectra, compared with intracellular recordings, are due in part to wide-field stimulation and ERG recording; as the light grows more photoreceptors are recruited, so saturation is harder to reach and the cells are tested at higher intensity.
- [[Sharkey 2020#^c37|c37]] *model*. The stimulus-response function (response against the logarithm of light) was fitted by the Naka-Rushton function, with K the intensity giving half the maximum response and n the slope.

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c06|c06]] *model*. After each bump a microvillus is refractory for about 100 to 200 ms, which lowers the quantum efficiency as light grows brighter.
- [[Song 2012#^c10|c10]] *observation*. The current to a bright step reaches a transient peak that decays fast and rebounds, then settles to a steady plateau.
- [[Song 2012#^c11|c11]] *definition*. Fast adaptation is the early transient of the response and slow adaptation is the slower drift to the plateau.
- [[Song 2012#^c12|c12]] *interpretation*. The early transient depends directly on the number of microvilli that can take part, which the light and the random length of the refractory period set between them.
- [[Song 2012#^c13|c13]] *model*. About 60% of fast adaptation in the model comes from fewer microvilli being activated and the rest from smaller bumps.
- [[Song 2012#^c14|c14]] *model*. The width of the early transient is shaped largely by the spread of bump latencies, and a narrower latency distribution (as after light adaptation) narrows the transient.
- [[Song 2012#^c15|c15]] *observation*. A cell dark-adapted for longer makes a voltage transient of a wider width to a bright pulse than a less dark-adapted cell.
- [[Song 2012#^c16|c16]] *model*. Bumps get smaller and briefer with brighter backgrounds, which makes the plateau of the current to bright light much smaller than the count of activated microvilli predicts.
- [[Song 2012#^c17|c17]] *measurement*. In recordings in vivo the average bumps are larger and slower at dim intensities and smaller and faster at brighter ones.
- [[Song 2012#^c18|c18]] *measurement*. In recordings in vivo the bump latency distribution in even a weakly light-adapted cell is narrower than after prolonged dark adaptation, and changes little with brighter backgrounds.
- [[Song 2012#^c19|c19]] *model*. In bright naturalistic light the bump current is reduced to under 1 pA in the model.
- [[Song 2012#^c28|c28]] *interpretation*. The depolarisation of the cell lowers the driving force of the light-sensitive channels and the membrane resistance, so it shrinks the bumps in every active microvillus, and so compresses the voltage response.
- [[Song 2012#^c29|c29]] *model*. Voltage acts as a global gain control that makes every microvillus depend on the others' activity, the more so the brighter the light.
- [[Song 2012#^c30|c30]] *model*. Slow adaptation comes mainly from the bump becoming smaller, by a calcium-like global feedback that rises exponentially with time and faster in brighter light.
- [[Song 2012#^c32|c32]] *measurement*. In vivo voltage responses of Drosophila R1 to R6 to naturalistic light encode logarithmically: the response to the dim series is about one third of that to a series 100 times brighter.
- [[Song 2012#^c33|c33]] *interpretation*. The gain control that keeps the voltage in range as light brightens is put down to passive and active membrane properties together with the smaller bump current.
- [[Song 2012#^c35|c35]] *model*. With dim naturalistic light under 2% of microvilli are used, and with bright light at most about 62% (mean 48%) in the model.
- [[Song 2012#^c36|c36]] *model*. Quantum efficiency falls steeply as the light brightens but the information rate does not fall with it.
- [[Song 2012#^c40|c40]] *interpretation*. The model lacks an intracellular pupil and slow adaptation by translocation of cascade components, and the differences at low frequencies in bright light are put down to that.
- [[Song 2012#^c41|c41]] *model*. A cell with 300 microvilli saturates early to dim light that one with 3,000 follows, in the model.
- [[Song 2012#^c42|c42]] *model*. Even in intense light the current does not fall wholly to zero in the model, because of microvilli that remain available.
- [[Song 2012#^c43|c43]] *model*. The information rate reaches its greatest when about half of the microvilli are in continuous use.
- [[Song 2012#^c44|c44]] *model*. A very bright pulse of 10<sup>6</sup> photons/s activates about 99% of microvilli at its start.
- [[Song 2012#^c46|c46]] *observation*. Normalised voltage responses to the same naturalistic contrast at dim and at bright light are highly similar in time course, although the absolute contrast gain rises with light.
- [[Song 2012#^c47|c47]] *model*. The model predicts that the first response to a bright step has a higher signal-to-noise ratio than later ones, and the first negative response to a dim step is enhanced.

### [[Song 2017]]

A review of the authors' own computational model of one Drosophila R1-R6 photoreceptor (30,000 microvilli, stochastic quantum bumps, Hodgkin-Huxley membrane), tested against intracellular recordings reported in earlier papers; fly strain, sex, age and temperature not stated here.

- [[Song 2017#^c05|c05]] *model*. A microvillus can produce only one quantum bump at a time, and after a bump it is refractory: it gives no bump to a new photon for a while.
- [[Song 2017#^c06|c06]] *model*. The refractory period of a microvillus is not set as a value: it arises in the model from the balance of positive and negative calcium feedbacks in the microvillus after a bump.
- [[Song 2017#^c08|c08]] *model*. In dim light nearly every absorbed photon gives a quantum bump; as light grows the share of photons that give a bump falls from 100% to 1%, which acts as a gain control.
- [[Song 2017#^c09|c09]] *model*. In very bright light the refractory period sets the highest rate at which a microvillus gives bumps, so the response saturates by the limit on the bump rate.
- [[Song 2017#^c10|c10]] *observation*. A bright light step gives a large transient at its onset: the response first falls quickly and then holds a plateau while the light stays the same. A dim light does not give the early transient.
- [[Song 2017#^c11|c11]] *model*. In the model the transient at a bright onset comes from the limited pool of microvilli: most are ready at onset, each gives a bump and becomes refractory, and the count of bumps first peaks, then falls to a steady value where photon arrivals and refractory periods balance.
- [[Song 2017#^c12|c12]] *model*. Quantum bumps get smaller and briefer as the light gets brighter; in the model the mean bump size must fall by up to 50 times from dim to very bright light.
- [[Song 2017#^c13|c13]] *interpretation*. In the model the bump size must also fall with time under a bright step, by stronger calcium feedback, or the current would not peak and then decay toward a lower plateau.
- [[Song 2017#^c14|c14]] *model*. Light adaptation in the model comes about equally from fewer bumps (microvilli refractory) and smaller bumps, each about 50% at normal daylight levels of 10^5 photons per second.
- [[Song 2017#^c15|c15]] *model*. Adding up bumps from photons that fall on one microvillus at once adds little to light adaptation in a fly photoreceptor.
- [[Song 2017#^c16|c16]] *model*. The membrane voltage feeds back on the light-induced current: the brighter the light, the higher the membrane voltage, the lower the driving force on the light-gated channels and the smaller the bumps.
- [[Song 2017#^c17|c17]] *model*. The voltage feedback compresses the signal little in dim light and strongly in bright light, and so brings responses to the same contrast series at different mean light levels closer together.
- [[Song 2017#^c20|c20]] *model*. Variable bumps from the many microvilli sum to a response waveform that varies little, at different mean light levels, for the same naturalistic contrast series.
- [[Song 2017#^c24|c24]] *model*. The model treats only fast adaptation, from milliseconds to about a second; longer-term adaptation is left out.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c08|c08]] *measurement*. Light depolarizes the extracellular space of the cartridge, by up to 20 mV.
- [[Weckstrom 2010#^c11|c11]] *observation*. At high light levels the FP has small rounded transients at the onset of the stimulus.
- [[Weckstrom 2010#^c19|c19]] *measurement*. In a bright steady light (background of 10^6 photons/s) the steady-state depolarization of the FP is 10 to 15 mV, and negative contrast steps give larger responses than positive ones.
- [[Weckstrom 2010#^c20|c20]] *observation*. At a low background (10^3 photons/s) the responses of the FP to increments and decrements vary approximately linearly with stimulus contrast.
- [[Weckstrom 2010#^c21|c21]] *measurement*. Against a background of 10^6 photons/s, a 2 ms pulse of contrast -1.0 gives an FP response of -1.7 mV (SD 2.0) and a 2 ms pulse of contrast +1.0 gives +0.70 mV (SD 0.84).
- [[Weckstrom 2010#^c22|c22]] *measurement*. Against a background of 10^6 photons/s, 300 ms contrast steps of -1.0 and +1.0 give FP responses of -13 mV (SD 1.0) and +4.7 mV (SD 0.84).
- [[Weckstrom 2010#^c27|c27]] *measurement*. The input resistance of the extracellular space within a lamina cartridge, to the indifferent electrode, is 7.8 ± 0.78 MΩ (n = 6) in the light-adapted blowfly (10^6 photons/s), more than in the dark.
- [[Weckstrom 2010#^c28|c28]] *measurement*. The charging curves of the cartridge's extracellular space follow first-order kinetics only roughly; the first-order time constants fitted to them are 4.2 ms in the dark-adapted and 4.0 ms in the light-adapted blowfly.
- [[Weckstrom 2010#^c29|c29]] *measurement*. The apparent capacitance of the extracellular space within a cartridge, found by dividing the time constants by the mean input resistances, is 0.71 nF in the dark-adapted and 0.51 nF in the light-adapted blowfly.
- [[Weckstrom 2010#^c33|c33]] *observation*. Subtracting the FP from the intracellular light responses changes them greatly: axon responses are smaller and more transient, and the LMCs show a larger sustained response after the initial on-transient.
- [[Weckstrom 2010#^c35|c35]] *model*. Subtracting the FP cuts the presynaptic depolarization from the more than 20 mV of the axon record back to about 1.5 mV, which the article calls well within the synapse's previously measured operating range.
- [[Weckstrom 2010#^c36|c36]] *observation*. The FP is slower than the photoreceptor's presynaptic signal and so produces transients when subtracted: the estimated presynaptic transient is not as sharp in the first few milliseconds as the response recorded from an LMC, in the dark-adapted and in the light-adapted cases, at the onsets and offsets of increments and decrements.
- [[Weckstrom 2010#^c39|c39]] *model*. Subtracting the FP's frequency response from that of the photoreceptor soma gives a predicted presynaptic frequency response with the same high-pass character as the synaptic transfer function under light adaptation, and the high-frequency ends differ.
- [[Weckstrom 2010#^c40|c40]] *interpretation*. Light-adapted, the extracellular potential contributes to whitening at frequencies below about 40 Hz.
- [[Weckstrom 2010#^c42|c42]] *interpretation*. Polarization of the extracellular space is said to contribute to the tonic synaptic activity that promotes the high gain, to synaptic range shifting, to spatial and temporal high-pass filtering, and to the intensity-dependent adaptation of high-pass filtering.
- [[Weckstrom 2010#^c43|c43]] *interpretation*. At least 20 mV of the shift of the synaptic characteristic curve by bright background light can be accounted for by the field potential, and the authors think this probably underestimates the contribution.
- [[Weckstrom 2010#^c44|c44]] *observation*. The later decay of the postsynaptic LMC response closely follows the shape of the extracellular potential, though the extracellular potential is not fast enough to form the first few milliseconds of the transients.
- [[Weckstrom 2010#^c45|c45]] *interpretation*. The authors take the close correspondence between the LMC's decay and the extracellular potential as strong evidence that changes in the extracellular potential shape the postsynaptic response by controlling transmitter release.
- [[Weckstrom 2010#^c46|c46]] *interpretation*. The faster mechanisms that form the first few milliseconds of the transients are not identified; candidates are presynaptic and postsynaptic voltage-gated channels, feedback from the amacrine cells, and rapid desensitization of the postsynaptic histamine-gated chloride channels.
- [[Weckstrom 2010#^c50|c50]] *interpretation*. The increase of the cartridge's electrical isolation with light, together with the fall of its apparent capacitance from 0.7 to 0.5 nF, is taken to mean that the barrier membrane loses conductance and effective area; the barrier is thought to be the glial cells, since photoreceptor and LMC axons lower their resistance in light.
- [[Weckstrom 2010#^c53|c53]] *interpretation*. The FP can reset the synaptic operating range, produce response transients, and subtract redundant low frequencies, forming an electrical feedback loop that modifies presynaptic signals without feedback synapses.

### [[Yang 2016]]

Adult female Drosophila, age and temperature not stated. Awake, head fixed, window cut in the cuticle at the back of the head, two-photon imaging (920 nm) of genetically encoded voltage (ASAP2f) and calcium (GCaMP6f) indicators in single cell types, at 38.9 Hz resampled to 120 Hz. Blue (447/60 nm) full-screen flashes on a screen of about 80° by 50°.

- [[Yang 2016#^c45|c45]] *observation*. Earlier electrode recordings of Tm3, Mi1, Tm1 and Tm2 found modest half-wave rectification of voltage; imaging here gives a similar degree in Tm3 and slightly less in the others, which the authors put down to dimmer stimuli with different spectra.

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c08|c08]] *observation*. As the light grows brighter, a photoreceptor's response becomes faster and larger, and the LMC's output becomes more transient and peaks before the photoreceptor's voltage does.
- [[Zheng 2006#^c16|c16]] *observation*. Photoreceptors of ort P306 produce faster and larger responses than wild type at every luminance except the brightest, where the maximum amplitude saturates.
- [[Zheng 2006#^c30|c30]] *measurement*. A WT LMC conveys six times more information than a photoreceptor at dim naturalistic stimulation and only two times at bright stimulation, as the channel capacity nears its limit.
- [[Zheng 2006#^c31|c31]] *observation*. Information transfer rates of photoreceptors and LMCs rise with brightening of the stimulus.
- [[Zheng 2006#^c32|c32]] *observation*. The mean membrane potential of LMCs changed less than 5 mV when stimulation was switched from darkness to naturalistic light of different luminance, so mean light intensity had only a small influence on the mean LMC output.

### [[Zheng 2009]]

Drosophila melanogaster, wild-type Oregon-R (head 25 °C) and Canton-S (head 19 °C), females 4 days after eclosion, in vivo; sharp intracellular microelectrodes in current clamp from R1-R6 photoreceptor somata and from lamina monopolar cells (LMCs, not sorted into L1/L2/L3); green LED light (peak 525 nm) over 4 log units, a repeated naturalistic contrast pattern; the voltage of photoreceptor and LMC were recorded separately and paired by time.

- [[Zheng 2009#^c09|c09]] *measurement*. In the best LMCs the total amplitude range of the voltage response grew only by about 25% (from about 30 mV to about 40 mV) when the stimulus was brightened over the tested range.
- [[Zheng 2009#^c14|c14]] *observation*. The synaptic gain from photoreceptor to LMC changes with the mean light level, steepest in dim light and lowest in bright light.
- [[Zheng 2009#^c15|c15]] *observation*. The synaptic gain also changes over the seconds after a light level is set: it was estimated as changing continuously over repeated stimulus presentations.
- [[Zheng 2009#^c16|c16]] *observation*. In the first second of a repeated bright stimulus adaptation reduces the voltage output of photoreceptors and narrows the range of their responses; this goes on less strongly in the following repetitions.
- [[Zheng 2009#^c17|c17]] *observation*. Over repeated presentations the amplitude range of the LMCs' voltage responses increases significantly while the photoreceptors' falls.
- [[Zheng 2009#^c18|c18]] *measurement*. The rise of the LMC output over repeated presentations has a time constant of 5.42 s at the dim level (1,850 photons/s), 3.74 s at the middle level (60,000 photons/s) and 1.38 s at the bright level (1.85 × 10^6 photons/s).
- [[Zheng 2009#^c19|c19]] *measurement*. Fitted separately, the time constants of the best traces are 1.51 ± 0.19 s (bright, n = 4), 4.41 ± 0.96 s (middle, n = 7) and 6.27 ± 2.94 s (dim, n = 4), mean ± SEM.
- [[Zheng 2009#^c20|c20]] *measurement*. For all traces that allowed fitting, the time constants are 1.91 ± 0.21 s (bright, n = 7), 4.20 ± 0.49 s (middle, n = 19) and 4.26 ± 1.26 s (dim, n = 11); only the bright and middle means differ significantly (p < 0.007).
- [[Zheng 2009#^c21|c21]] *observation*. The time constant of LMC adaptation varied about four-fold with the mean light level, while the amplitude range changed only by about a quarter.
- [[Zheng 2009#^c22|c22]] *observation*. Adaptation of the LMC output goes on faster the brighter the light.
- [[Zheng 2009#^c23|c23]] *observation*. Photoreceptor desensitisation over the first 20 s is fitted by a line (Oregon-R, 25 °C); the photoreceptor's drop in response size at 19 °C and 50 kHz playback (Canton-S) is fitted by two exponentials.
- [[Zheng 2009#^c24|c24]] *observation*. At 19 °C, with a 200 ms pattern, the LMC's rise in response size is fitted with two exponentials, the larger being slightly slower than at 25 °C with a 1-s pattern.
- [[Zheng 2009#^c26|c26]] *observation*. The response of an LMC to repeated stimulation begins to grow about 100 ms after the first light onset.
- [[Zheng 2009#^c27|c27]] *observation*. The fast component of adaptation is nearly instantaneous and is followed by a slower sensitisation to a stimulus of a new mean level; the length of dark adaptation has little effect on the brightness-dependent trends.
- [[Zheng 2009#^c29|c29]] *observation*. The photoreceptor-to-LMC transfer acts as a low-pass filter at the dim level and shifts toward band-pass as the stimulus brightens, by passing higher frequencies.
- [[Zheng 2009#^c31|c31]] *observation*. Over repeated bright presentations the LMC output gains power at low and middle and high frequencies, while the photoreceptor spectrum changes little.
- [[Zheng 2009#^c35|c35]] *observation*. The fastest transients at the start of a bright stimulus are on a time scale of 5 to 20 ms, and the minimum integration time of LMCs is 5 to 50 ms, depending on the mean light level and the temperature.
- [[Zheng 2009#^c36|c36]] *observation*. When the mean light is flipped 1000-fold in less than 1 µs, the LMC output starts to grow within 100 ms of the change, whether the light is brightened or dimmed.
- [[Zheng 2009#^c37|c37]] *observation*. Photoreceptor output is desensitised by brightening and sensitised by dimming; LMC output is sensitised in both directions, with a transient desensitisation under 100 ms, fast at bright and slower at dim levels.
- [[Zheng 2009#^c38|c38]] *observation*. The signal-to-noise ratio of the LMC output is band-pass for bright stimuli and low-pass for dim ones, and it grows over repeated presentations at both levels.
- [[Zheng 2009#^c39|c39]] *measurement*. About 83% of LMCs of Oregon-R at 25 °C (90 of 108 recordings) and about 82% of Canton-S LMCs at 19 °C (90 of 110) showed the rising response to the repeated stimulus.
- [[Zheng 2009#^c41|c41]] *interpretation*. The increase in LMC output is thought to come from a gradual increase in the conductance of the histamine-gated chloride channels of the LMC.
- [[Zheng 2009#^c42|c42]] *interpretation*. Two ways to raise that conductance are named: more open histamine receptors, or a higher probability of histamine release; both are thought to be adjusted by the balance of light-driven and feedback-driven conductances as the photoreceptor voltage moves.
- [[Zheng 2009#^c43|c43]] *interpretation*. A voltage-dependent change in the LMC membrane impedance is thought an unlikely explanation of the adaptation.
- [[Zheng 2009#^c44|c44]] *interpretation*. A simple adaptation such as the intracellular pupil is not enough to return LMCs to their coding range as the variance of the stimulus rises with the mean.
- [[Zheng 2009#^c45|c45]] *interpretation*. Phototransduction compresses the light intensity logarithmically while the photoreceptor-LMC interaction works toward constant contrast response.
- [[Zheng 2009#^c46|c46]] *observation*. The LMC output keeps about the same size over the speeds at which the pattern is played, while the photoreceptor output shrinks more, a constancy of the contrast response.
