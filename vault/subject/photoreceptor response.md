---
kind: subject
type: behaviour
aliases: [phototransduction, light response of photoreceptors]
---
How a photoreceptor's voltage follows light: its level in the dark, its gain, its time course, its adaptation to the light level, and what it releases onto its targets.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c14|c14]] *model*. The stimulus is a depolarizing current step injected into photoreceptors R1 to R8 of the central column, taken as a local light pulse.
- [[Borst 2025#^c40|c40]] *interpretation*. If photoreceptors release a rather constant amount of transmitter during light, the transient hyperpolarization of L1 and L2 could arise from inactivation of the histamine receptor or from a later depolarizing current, from other neurons or from an intrinsic current such as the H-current.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c13|c13]] *observation*. All fly photoreceptors depolarise in response to light.
- [[Currier 2023#^c14|c14]] *observation*. Light opens two cation channels, TRP and TRP-like, which carry mainly Ca2+ and depolarise the photoreceptor, resulting in synaptic transmission.
- [[Currier 2023#^c15|c15]] *observation*. A photon absorbed by one rhodopsin molecule in dim light gives a small, discrete depolarisation, a quantum bump.
- [[Currier 2023#^c16|c16]] *observation*. Under dim light the photoreceptor's response is the linear sum of many quantum bumps, so it scales linearly with light intensity.
- [[Currier 2023#^c17|c17]] *observation*. At higher luminance the photoreceptor's responses become proportionally smaller, faster and less noisy, and its dynamic range shifts to match the statistics of the stimulus.
- [[Currier 2023#^c18|c18]] *observation*. Photoreceptor adaptation has several causes: Ca2+-dependent regulation of the phototransduction cascade, inactivation of microvillar compartments, and feedback from downstream neurons.
- [[Currier 2023#^c19|c19]] *observation*. Cleavage of PIP2 moves the rhabdomere membranes, which shifts the photoreceptor's viewing angle a little and quickly (a "microsaccade").
- [[Currier 2023#^c21|c21]] *observation*. Light-evoked potentials in every photoreceptor type trigger the release of histamine.
- [[Currier 2023#^c25|c25]] *observation*. Table 1 lists R1 to R6 as depolarised by ON stimuli and hyperpolarised by OFF stimuli, with a fast monophasic time course, histamine as transmitter, and a role in both ON and OFF motion.
- [[Currier 2023#^c39|c39]] *anatomy*. In the lamina L1, L3 and L5 are only postsynaptic; L2 and L4 are also presynaptic, so that L2 signals back to R1 to R6, L1, L4 and L5, and L4 to R1 to R6, L2, L5 and other L4 cells.
- [[Currier 2023#^c58|c58]] *observation*. Amacrine cells provide GABAergic lateral inhibition to monopolar cells and feedback inhibition to photoreceptors; changing transmission in Lai alters the recovery time of photoreceptors and L2.

### [[Dau 2016]]

Drosophila, wild-type Canton-S and the histamine-less null mutant hdc JK910, 3 to 7 days old females (in vivo), 19 ± 1 °C; sharp-electrode intracellular recordings from R1-R6 somata in the intact fly in current clamp, with a 525 nm LED; whole-cell patch clamp of dissociated ommatidia at 20 ± 1 °C; ERG; electron micrographs.

- [[Dau 2016#^c01|c01]] *measurement*. In darkness the resting potential of wild-type (Canton-S) R1-R6 photoreceptors recorded in vivo was below -50 mV, and the response to a saturating bright pulse was above 40 mV.
- [[Dau 2016#^c02|c02]] *measurement*. Dark-adapted wild-type R1-R6 photoreceptors rest at -61.8 ± 1.74 mV (mean ± SEM, 5 cells), in vivo.
- [[Dau 2016#^c04|c04]] *definition*. The light levels used are about 6,000 photons/s (Dim, log -3), about 6 × 10^5 photons/s (Mid, log -1) and about 6 × 10^6 photons/s (Bright, log 0), extrapolated from earlier single-photon response calibrations.
- [[Dau 2016#^c05|c05]] *observation*. A wild-type R1-R6 photoreceptor responds to a brief (10 ms) light pulse with a graded depolarisation whose rise time is similar over most intensities tested.
- [[Dau 2016#^c06|c06]] *measurement*. Wild-type R1-R6 photoreceptors given a 1 s pulse peak at 18.62 ± 4.28 mV (Dim), 48.60 ± 4.14 mV (Mid) and 51.35 ± 3.64 mV (Bright), measured from the resting level (mean ± SEM, 5 cells).
- [[Dau 2016#^c07|c07]] *measurement*. Wild-type R1-R6 photoreceptors settle to a plateau during a 1 s pulse of 12.51 ± 3.29 mV (Dim), 27.28 ± 3.86 mV (Mid) and 22.36 ± 2.23 mV (Bright) (mean ± SEM, 5 cells); the plateau is lower at Bright than at Mid.
- [[Dau 2016#^c08|c08]] *observation*. A fly photoreceptor's response to a long pulse has an initial peak and a plateau; the peak is large for Mid and Bright pulses and not for Dim ones.
- [[Dau 2016#^c09|c09]] *interpretation*. The initial peak is explained by a dark-adapted photoreceptor having most of about 30,000 microvilli (sampling units) available to give quantum bumps, whose summation makes the peak; afterwards many are refractory for 50 to 300 ms, so the plateau is lower than the peak.
- [[Dau 2016#^c10|c10]] *interpretation*. Quantum bumps shrink under brighter stimulation, because of calcium-dependent feedback and the reduced driving force as the cell depolarises, which adds to the lower plateau at Bright than at Mid.
- [[Dau 2016#^c11|c11]] *measurement*. In dissociated wild-type ommatidia, whole-cell recordings give a single-photon response (quantum bump) of 16.2 ± 1.4 pA (5 cells), of similar size and time course to the mutant's 13.9 ± 0.8 pA (8 cells).
- [[Dau 2016#^c12|c12]] *measurement*. Quantum efficiency of wild-type photoreceptors, counting bumps per absorbed photon, is 0.64 ± 0.02 (5 cells); the mutant's is 0.62 ± 0.04.
- [[Dau 2016#^c13|c13]] *measurement*. The light-induced current of a wild-type photoreceptor to a 1 ms flash takes 46.1 ± 8.1 ms to peak (8 cells), in dissociated ommatidia without the synaptic network; the mutant's takes 60.4 ± 9.7 ms.
- [[Dau 2016#^c14|c14]] *observation*. The mutant's macroscopic light-induced current rises and decays more slowly than wild type's in dissociated ommatidia, the decay much more so, yet in the intact fly the voltage responses to brief pulses rise at the same speed in both.
- [[Dau 2016#^c15|c15]] *observation*. In the intact fly, the mutant photoreceptors' response to brighter brief pulses returns to rest more slowly than wild type's (time to fall to 80% of the maximum).
- [[Dau 2016#^c20|c20]] *observation*. Voltage responses of dark-adapted photoreceptors to injected current steps (±0.04 to ±0.3 nA) were indistinguishable between wild type and the mutant, and the voltage-gated potassium currents were similar.
- [[Dau 2016#^c21|c21]] *interpretation*. A photoreceptor's voltage response is the joint outcome of three components: the light-induced currents, light-insensitive membrane conductances, and synaptic feedback from interneurons.
- [[Dau 2016#^c22|c22]] *interpretation*. Without the depolarising feedback conductances, a photoreceptor's resting potential in darkness settles to low values, hyperpolarised by its strong intrinsic potassium conductances.
- [[Dau 2016#^c23|c23]] *observation*. During repeated naturalistic stimulation at Mid and Bright, the mean response of R1-R6 photoreceptors relaxes to a less depolarised steady level in about 15 to 20 s; at Dim it stays relatively unchanged.
- [[Dau 2016#^c24|c24]] *measurement*. The size of the response modulation (standard deviation of each 1 s response to Mid naturalistic stimulation) decays exponentially over repetitions with a time constant of 2.83 ± 0.06 s in wild-type photoreceptors; the mutant's is 2.49 ± 0.07 s.
- [[Dau 2016#^c26|c26]] *measurement*. Wild-type R1-R6 photoreceptors have larger output modulation at brighter naturalistic stimulation: standard deviation 6.85 ± 0.37 mV (Bright), 5.93 ± 0.40 mV (Mid) and 2.16 ± 0.27 mV (Dim) (mean ± SEM, 7 cells, 19 °C).
- [[Dau 2016#^c27|c27]] *measurement*. From Mid to Bright (a 1 log unit rise) the operational range of wild-type photoreceptors widens by about 15%, with signal power up at 8 to 22 Hz and noise power unchanged.
- [[Dau 2016#^c32|c32]] *measurement*. In the mutant, the ERG has no on- and off-transients, which the wild type has, and its slow photoreceptor component is smaller (-7.5 ± 1.3 mV against -14.6 ± 0.8 mV in wild type, to a 1 s very bright 640 nm pulse).
- [[Dau 2016#^c33|c33]] *interpretation*. The ERG's slow component comes from the photoreceptors and has the inverse waveform of their intracellular voltage; the on- and off-transients come from the postsynaptic lamina cells.
- [[Dau 2016#^c34|c34]] *interpretation*. The mutant is effectively blind because neurotransmission from its photoreceptors to the lamina interneurons is missing, though its photoreceptors may sample light normally; no other transmitter or gap-junction route was found in the ERG or the flight test.
- [[Dau 2016#^c37|c37]] *measurement*. In wild-type R1-R6 photoreceptors, the response to naturalistic stimulation at Mid and Bright carries extra, band-pass modulation that is lacking in the mutant, with a peak in power near 10 Hz, over 2 to 44 Hz.
- [[Dau 2016#^c38|c38]] *interpretation*. The extra modulation in wild-type photoreceptor output is concluded to come from interneuron feedback, because histamine rescue restores it.
- [[Dau 2016#^c40|c40]] *measurement*. The wild-type R1-R6 photoreceptor carries information about naturalistic stimulation at 54.73 ± 3.67 bits/s (Dim), 220.44 ± 10.75 bits/s (Mid) and 240.40 ± 14.62 bits/s (Bright), by the triple-extrapolation method, at 19 °C (7 cells).
- [[Dau 2016#^c41|c41]] *measurement*. The wild-type photoreceptors' information rate rises about 10% from Mid to Bright by triple extrapolation (about 25% by Shannon's method), whereas the mutant's falls about 5%.
- [[Dau 2016#^c42|c42]] *measurement*. Between photoreceptors the signal, noise and signal-to-noise power of the response to Bright naturalistic stimulation vary much: relative variations (SD/mean) in wild type were 32%, 45% and 70% (frequencies up to 40 Hz).
- [[Dau 2016#^c43|c43]] *interpretation*. The noise power spectrum of a photoreceptor's response largely represents the frequency makeup of its average quantum bump; wild-type and mutant bumps adapted to a similar size, and the larger wild-type responses at Bright comprise more bumps.
- [[Dau 2016#^c44|c44]] *model*. The photoreceptor's response to light is concluded to be formed of two components in vivo, the phototransduction response and the excitatory feedback response from interneurons.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c53|c53]] *interpretation*. Photoreceptors specifically express CG8468, an orphan transporter of the SLC16 family, and CG45782 (lovit), an SLC45 family member recently reported as a putative histamine transporter; the article names CG8468 as a candidate vesicular or plasma membrane transporter of histamine, which is unidentified in any species.
- [[Davis 2020#^c63|c63]] *interpretation*. A proposed depolarising feedback from photoreceptor targets lets photoreceptors operate over a very wide range of light levels, from moonlight to bright sunlight; the article suggests that Lai cells, which express ort and so are thought to hyperpolarise in light, release more glutamate and give this feedback through EKAR in the photoreceptors.

### [[Fenk 2022]]

Female Drosophila melanogaster (and D. suzukii for one figure), reared at 25 °C; 36 to 60 hours old for patch clamp, 2 to 5 days old for flight and walking; head fixed to the thorax and tethered; whole-cell current clamp from LC14, HS and VS cells with the bath at 25 to 26 °C; retina position followed by tracking the deep pseudopupil under infrared light.

- [[Fenk 2022#^c16|c16]] *interpretation*. The optokinetic response is bidirectional, which the authors say requires a post-photoreceptor calculation of the direction of visual motion, and so cannot be photoreceptor photocontraction.
    - supports [[Fenk 2022#^c13]]
- [[Fenk 2022#^c32|c32]] *interpretation*. The authors speculate that spontaneous retinal saccades could refresh the visual image in the face of receptor adaptation.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c01|c01]] *observation*. Expressing Ort, the histamine-gated chloride channel, in ort mutants with an ort-promoter driver restored the on and off transients of the electroretinogram, which report transmission in the lamina, at least qualitatively.
- [[Gao 2008#^c37|c37]] *measurement*. Wild-type flies were about ten times more sensitive in phototaxis to UV than to green light, and light adaptation lowered sensitivity to both by about two orders of magnitude relative to dark adaptation.
- [[Gao 2008#^c40|c40]] *observation*. The wild-type phototactic response to UV rose with intensity along a sigmoidal curve, but the response to green light was not monotonic and fell at high green intensities.

### [[Juusola 2001]]

Wild-type red-eyed Drosophila melanogaster, 1 to 7 days old, sex not stated, intact fly in vivo at 25°C; intracellular sharp-electrode recordings (current clamp) from green-sensitive R1-6 photoreceptors through a hole in the dorsal cornea; green LED point source of about 2°, five adapting backgrounds in about 1-log-unit steps (about 300 to 3 × 10^6 effective photons/s), Gaussian contrast stimuli and injected current.

- [[Juusola 2001#^c01|c01]] *measurement*. In the dark the resting potential of the photoreceptor is between −60 and −75 mV, and a bright 1-ms flash depolarises it, to a maximum of about 75 mV in some cells, before it returns towards rest.
- [[Juusola 2001#^c02|c02]] *definition*. A flash of relative intensity 1 is about 10,000 effectively absorbed photons, and is about 3.3 times the brightest adapting background in rate.
- [[Juusola 2001#^c03|c03]] *observation*. The latency of the photoreceptor's voltage response shortens as the flash gets brighter, and the early rising phase often has a fast spike-like notch.
- [[Juusola 2001#^c04|c04]] *observation*. In dim light the photoreceptor shows a noisy depolarisation of a few millivolts, the sum of single-photon responses (bumps) that arrive at irregular times.
- [[Juusola 2001#^c05|c05]] *measurement*. Under steady bright light the photoreceptor's mean potential levels off at 25 to 40 mV above the dark resting potential, and its voltage noise variance is much reduced.
- [[Juusola 2001#^c06|c06]] *measurement*. The steady depolarisation at the brightest background (about 3 × 10^6 photons/s) is on average 39 ± 9% (n = 14) of the cell's largest impulse response in the dark.
- [[Juusola 2001#^c07|c07]] *measurement*. Over a 10^4-fold rise in mean light the voltage signal to a given contrast grows in variance by (5 ± 1)^2 times, and then levels off like the mean potential.
- [[Juusola 2001#^c08|c08]] *observation*. The contrast response is Gaussian in distribution in dim light and slightly skewed to hyperpolarising values at the brighter backgrounds BG-1 and BG0.
- [[Juusola 2001#^c09|c09]] *observation*. Injected current gave purely Gaussian voltage signals at all backgrounds (n = 15), so the skew of the light response does not come from the voltage-gated channels of the membrane.
- [[Juusola 2001#^c10|c10]] *interpretation*. The skew of the light response is suggested to reflect an asymmetry early in the transduction cascade between light increments and decrements.
- [[Juusola 2001#^c11|c11]] *observation*. Voltage noise rises with mean light up to about BG-3 or BG-2, at first exceeding the signal, and then falls quickly at BG-1 and BG0.
- [[Juusola 2001#^c12|c12]] *measurement*. The signal-to-noise ratio of the voltage response improves 30 to 90 times with light adaptation, roughly as the square root of intensity (as expected of photon noise), and flattens at the highest intensities.
- [[Juusola 2001#^c13|c13]] *observation*. In dim light the signal power of the photoreceptor lies at low frequencies; brighter backgrounds move power to high frequencies and cut it at the low-frequency end.
- [[Juusola 2001#^c14|c14]] *measurement*. The 3-dB cut-off of the contrast-to-voltage gain rises with mean light and reaches about 25 Hz on average at the brightest background.
- [[Juusola 2001#^c15|c15]] *observation*. At the brightest background the coherence between contrast and voltage response is close to unity, so the response is approximately linear; at low backgrounds coherence is low and falls to near zero at low frequencies.
- [[Juusola 2001#^c16|c16]] *interpretation*. The drop in low-frequency coherence with light adaptation is put down to low-frequency noise and to the speed of adaptation, a dynamic nonlinearity that lowers the gain of slow voltage responses as the mean light rises.
- [[Juusola 2001#^c17|c17]] *measurement*. The photoreceptor's voltage response has a pure time delay (dead-time) that is largest, about 25 ms, at the dimmest background and falls roughly exponentially to about 10 ms at BG0.
- [[Juusola 2001#^c18|c18]] *measurement*. The time to peak of the linear impulse response is halved, from about 40 ms at the lowest mean light to about 20 ms at the brightest.
- [[Juusola 2001#^c19|c19]] *observation*. The amplitude of the linear impulse response grows with mean light and saturates above BG-2, while its latency and total duration shorten; the rise time also shortens.
- [[Juusola 2001#^c20|c20]] *model*. The normalised impulse response is well fitted by a log-normal function with a time to peak and a width factor.
- [[Juusola 2001#^c21|c21]] *measurement*. Information capacity of the photoreceptor rises from about 30 bits/s at BG-4 to about 200 bits/s at BG0.
- [[Juusola 2001#^c22|c22]] *measurement*. At BG0 the mean information capacity is 216 ± 61 bits/s (n = 14), and it begins to saturate between 200 and 300 bits/s as the rate of transduction reactions nears its maximum.
- [[Juusola 2001#^c23|c23]] *observation*. The photoreceptor is not truly saturated at the brightest background: a contrast of 0.32 around it is still turned into an unattenuated contrast response.
- [[Juusola 2001#^c24|c24]] *interpretation*. The photoreceptor's information capacity at the brightest background is about 0.2 times that measured in the blowfly Calliphora under similar light, taken to mean that Drosophila processes visual information more slowly.
- [[Juusola 2001#^c25|c25]] *measurement*. The efficiency with which the photoreceptor codes light information rises from 5% in dim light to 17% in bright light.
- [[Juusola 2001#^c26|c26]] *definition*. Light contrast is the change in light intensity divided by the mean light background; for the random stimulus the change is the standard deviation of the modulation.
- [[Juusola 2001#^c27|c27]] *definition*. The lowest adapting background, BG-4, is about 300 effective photons/s, and the light source subtends about 2°.
- [[Juusola 2001#^c28|c28]] *interpretation*. The voltage noise of the dark-adapted photoreceptor is mostly the cell's own; its sources are suggested to be stochastic channel openings, noise from feedback synapses in the lamina, or spontaneous photoisomerisations.
- [[Juusola 2001#^c30|c30]] *measurement*. The average quantum bump gets shorter with light adaptation, from an effective duration of about 50 ms at BG-4 to about 10 ms at BG0.
- [[Juusola 2001#^c31|c31]] *measurement*. The mean bump amplitude falls about 50 to 100 times over the measured range of light levels; about 3 times of this is ohmic (lower resistance, smaller driving force) and about 15 to 30 times is a smaller light current.
- [[Juusola 2001#^c32|c32]] *measurement*. The bump rate estimated from the noise spectrum at BG-4 is 265 bumps/s against 300 bumps/s expected from counting bumps in dim light, and it rises linearly with light up to about BG-2 or BG-1.
- [[Juusola 2001#^c33|c33]] *observation*. At BG0 the estimated bump rate falls short of the rate expected from the light; the photoreceptors could detect only a tenth of the photons, possibly because of an intracellular pupil that limits the light flux.
- [[Juusola 2001#^c34|c34]] *measurement*. The delay and spread of bump arrival times (the bump latency distribution) stays about the same across backgrounds: the first bump appears about 10 ms after a flash and the distribution peaks about 8 ms later, with at most a 5 ms shift of the peak and 10 ms in the absolute latency.
- [[Juusola 2001#^c35|c35]] *interpretation*. The bump latency distribution, not the bump shape, is the main determinant of the shape of the light-adapted impulse response, and so of the speed of the voltage signal.
- [[Juusola 2001#^c36|c36]] *interpretation*. Adaptation in the photoreceptor is a change of bump size and duration with a nearly fixed bump timing, so that gain falls and speed rises with light while the delay does not.
- [[Juusola 2001#^c37|c37]] *model*. Each rhabdomere is estimated to have about 30,000 microvilli, each taken as one transduction unit that cannot register a second photon within the dead-time.
- [[Juusola 2001#^c38|c38]] *model*. With a dead-time of 10 ms the bump rate is limited to about 100 events/s per microvillus, so that the cascade would saturate at about 3 × 10^6 absorbed photons/s; the measured saturation of the photon absorption is 0.1 to 0.2 of that, at 3 to 5 × 10^5 photons/s.
- [[Juusola 2001#^c39|c39]] *measurement*. The input resistance of the photoreceptor is 700 ± 540 MΩ in the dark (n = 9) and 320 ± 100 MΩ when fully light-adapted (n = 4), depolarised 25 to 40 mV; between cells in the dark it ranges from 300 to 1,200 MΩ.
- [[Juusola 2001#^c40|c40]] *measurement*. The mean membrane capacitance of the photoreceptor is 52 ± 18 pF (n = 4), from the dark input resistance and time constant.
- [[Juusola 2001#^c41|c41]] *measurement*. In the dark the membrane charges with a single time constant of about 20 ms; when depolarised by bright light the time constant falls to between 1 and 3 ms, and is often better fitted by two exponentials.
- [[Juusola 2001#^c42|c42]] *measurement*. The membrane's 3-dB cut-off frequency for injected current is 45 ± 36 Hz (n = 5) in darkness and 145 ± 32 Hz (n = 6) at 3 × 10^6 photons/s.
- [[Juusola 2001#^c43|c43]] *observation*. The membrane has strong time-dependent outward rectification starting near the resting potential: depolarising current pulses give square-wave-like responses that peak and fall back to a lower plateau, while hyperpolarising pulses give slower, nearly passive RC responses.
- [[Juusola 2001#^c45|c45]] *measurement*. The membrane turns injected Gaussian current into voltage linearly: coherence is between 0.84 and 0.9999, lowest below 5 Hz.
- [[Juusola 2001#^c46|c46]] *measurement*. The cut-off frequency of the membrane's impedance is always above that of the light response of the same cell: 3.1, 1.9, 3.2, 5.1 and 4.2 times higher from BG-4 to BG0 in the example cell.
- [[Juusola 2001#^c47|c47]] *observation*. The membrane does not limit the speed of the phototransduction cascade: its cut-off is far above that of the light current at every background, and only at the dimmest background does it noticeably limit the voltage response.
- [[Juusola 2001#^c48|c48]] *observation*. The membrane acts as a low-pass filter for the transduction signal and so removes high-frequency noise in the light current; its band matches that noise at every background.
- [[Juusola 2001#^c49|c49]] *interpretation*. The voltage noise spectrum of a photoreceptor is nearly the same whether the cell sees only a steady background, a contrast on it, or injected current, so the noise is taken to be dominated by bump noise.
- [[Juusola 2001#^c50|c50]] *interpretation*. The photoreceptor's signal-to-noise ratio is limited by photon shot noise at low light; at high light the Poisson light gives a good contrast signal and the limit is the speed of transduction, not the membrane.

### [[Juusola 2017]]

Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.

- [[Juusola 2017#^c01|c01]] *measurement*. Cells that were kept for study typically rested below -60 mV in darkness and gave responses above 45 mV to saturating light pulses.
- [[Juusola 2017#^c02|c02]] *model*. A photoreceptor's output is limited to a voltage range of about 60 mV and a bandwidth of about 200 Hz, while it follows light that changes by about a million-fold.
- [[Juusola 2017#^c03|c03]] *measurement*. The largest peak-to-peak responses, to the slowest high-contrast bursts (20 Hz bandwidth), were 43.4 ± 5.6 mV (mean ± SD, 16 cells).
- [[Juusola 2017#^c04|c04]] *measurement*. The smallest responses, to the fastest low-contrast Gaussian white noise (500 Hz bandwidth, on the brightest background), were 3.7 ± 1.1 mV (4 cells).
- [[Juusola 2017#^c05|c05]] *observation*. For every bandwidth the response grew with contrast, and for every contrast it shrank as the bandwidth rose.
- [[Juusola 2017#^c06|c06]] *observation*. The largest responses were evoked at the dimmest background (darkness) and the smallest at the brightest, although all the stimuli were very bright: responses are not larger on a brighter background.
- [[Juusola 2017#^c07|c07]] *observation*. The response of a photoreceptor to a repeated stimulus adapts within about 2 seconds.
- [[Juusola 2017#^c08|c08]] *measurement*. To a 10 ms flash after brief dark adaptation the voltage response of R1-R6 peaked 25 to 30 ms after the light came on, and the cell had nearly returned to its dark resting level by the time the rhabdomeres had moved furthest.
- [[Juusola 2017#^c09|c09]] *measurement*. In a blowfly (Calliphora) R1-R6, the voltage response to a repeated light flash peaked 15 ms after the flash.
- [[Juusola 2017#^c10|c10]] *observation*. Responses to moving dots rose and decayed faster for dots moving back to front than front to back.
- [[Juusola 2017#^c11|c11]] *model*. A microvillus that has produced a quantum bump is refractory for about 50 to 300 ms, so that photons that hit it are lost; each microvillus is one photon-sampling unit and an R1-R6 has about 30,000.
- [[Juusola 2017#^c12|c12]] *interpretation*. By the authors' model, as the light brightens the rate of quantum bumps saturates because fewer microvilli are available, and this acts as a fast automatic adaptation that lowers sensitivity in proportion to the background.
- [[Juusola 2017#^c13|c13]] *interpretation*. In bright light a photoreceptor's receptive field could receive 10^6 to 10^9 photons a second, yet it could count only about 80,000 to 800,000 quantum bumps a second, because of the pupil and the refractory microvilli.
- [[Juusola 2017#^c14|c14]] *interpretation*. In bright light the quantum bumps had adapted to a similar size, close to their minimum, so a larger response contained more bumps rather than larger ones.
- [[Juusola 2017#^c15|c15]] *model*. In the model the mean light level was set between 8 x 10^4 photons/s on the brightest background and 8 x 10^5 photons/s on the darkest, as the level that gave the most information.
- [[Juusola 2017#^c16|c16]] *model*. The model of one photoreceptor (30,000 microvilli, bump and Hodgkin-Huxley membrane, "no free parameters") gave responses that closely resembled the recordings in waveform, noise, adaptation and information; a model without refractoriness, or a Volterra black-box model, failed to predict them.
- [[Juusola 2017#^c17|c17]] *model*. The simulated photoreceptor transferred 633 ± 20 bits/s to 100 Hz bursts, about 200 bits/s less than the best recordings (up to 850 bits/s), and the mean of the recordings was 73 bits/s higher than the simulation.
- [[Juusola 2017#^c18|c18]] *measurement*. Recordings reached 610 to 850 bits/s to bursts, against 200 to 350 bits/s to Gaussian white noise.
- [[Juusola 2017#^c19|c19]] *interpretation*. The model photoreceptor lacks the pupil, any structural adaptation and the network; the authors attribute the extra information in some real cells to superposition and feedback from neighbours, and the cells that did worse than the model to recording noise and retinal movements.
- [[Juusola 2017#^c20|c20]] *interpretation*. The pupil (screening-pigment migration, 1 to 10 s) and the photomechanical rhabdomere contractions (0.01 to 1 s) regulate the light the photoreceptor receives, before refractory sampling.
- [[Juusola 2017#^c21|c21]] *measurement*. Within 8 to 20 ms of a flash the rhabdomeres of the ommatidia facing the light moved towards the front of the eye, reached their largest displacement (0.2 to 1.2 µm, depending on intensity) in 70 to 200 ms, and returned more slowly; movement was larger and faster for brighter flashes.
- [[Juusola 2017#^c22|c22]] *measurement*. A bright flash shifts a photoreceptor's receptive field by 0.5 to 4.0°, away from pointing at the light; the first movement is the largest and about 30% contraction remains after 10 s of 1 s flashes.
- [[Juusola 2017#^c27|c27]] *measurement*. Dark-adapted wild-type R1-R6 had a mean acceptance angle of 9.47 ± 0.36° (SEM, 19 cells; range 7.00 to 11.65°).
- [[Juusola 2017#^c28|c28]] *measurement*. Moderately light-adapted wild-type R1-R6 had a mean acceptance angle of 7.70 ± 0.52° (SEM, 6 cells), 18.44 ± 3.5% narrower than the same cells dark-adapted.
- [[Juusola 2017#^c32|c32]] *observation*. Histamine-free hdc JK910 photoreceptors cannot pass information to their targets, the lamina monopolar cells and the amacrine cells, and so cannot receive their light-driven feedback; such photoreceptors resolved two moving dots at least as well as wild type.
- [[Juusola 2017#^c33|c33]] *observation*. Each R1-R6 has its own output: for the same stimulus the waveform and frequency range differ from cell to cell, even for neighbouring cells recorded in one eye by one electrode, far more than a single cell differs from trial to trial.
- [[Juusola 2017#^c36|c36]] *observation*. Two bright dots 6.8° apart, crossing one photoreceptor's receptive field at 205 or 409 degrees a second, gave two response peaks separated by a trough in the recordings, whereas the model that convolves the receptive field with the cell's impulse response did not resolve them at 409 degrees a second.
- [[Juusola 2017#^c38|c38]] *observation*. Single photoreceptors resolved dots 1.7 to 6.8° apart moving at 102 degrees a second; the authors take this to be finer than the 4.5° angle between ommatidia, at speeds between about 5 and 100 degrees a second.
- [[Juusola 2017#^c41|c41]] *interpretation*. The authors give R1-R6 a faster output than R7 and R8 because each integrates twice as many bumps (about 30,000 microvilli against about 15,000) and has, they think, a smaller membrane time constant.

### [[Kind 2021]]

Adult female Drosophila melanogaster, right optic lobe, FAFB serial-section electron microscopy volume (Zheng et al. 2018), manual reconstruction of seven seed columns (four central, three dorsal rim); light microscopy of split-GAL4 and rhodopsin-reporter lines for confirmation. Wiring only: no physiology, no voltages, no time courses.

- [[Kind 2021#^c41|c41]] *interpretation*. The synapses between inner photoreceptors outside the medulla likely contribute to the colour-opponent responses seen in central R7 and R8 terminals and to the polarization-opponent signals of DRA photoreceptors.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c43|c43]] *model*. The light a model photoreceptor receives is the plain mean of the greyscale pixels in the 13 by 13 pixel square around it.
- [[Lappalainen 2024#^c47|c47]] *interpretation*. Photoreceptors R1 to R8 and the lamina cells L1 and L2 can respond to both light increments and light decrements.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c28|c28]] *observation*. R7 prefers ultraviolet light and R8 blue or green, and their responses are more narrowly tuned to wavelength than those of R1 to R6.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c01|c01]] *measurement*. Photoreceptors R1 to R6 in the lamina were close to linear in their calcium response to a change of contrast between 0.2 and 0.9, with a gain ratio of about 1.
    - supported by [[Matulis 2020#^c02]]
- [[Matulis 2020#^c02|c02]] *interpretation*. Photoreceptors do not adapt to contrast.
    - supports [[Matulis 2020#^c01]]

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c34|c34]] *model*. The model's input is delayed by d = 16.7 ms, chosen from a sweep because it best explained the data; the authors say this approximates phototransduction delays, which the model does not include.
- [[Pang 2024#^c41|c41]] *model*. For input from natural images the model blurs the image with a Gaussian for the eye's optics and with an exponential for a photoreceptor integration time of 10 ms, at image speeds of 150, 300 and 600 degrees per second.

### [[Sharkey 2020]]

Drosophila melanogaster, sex not stated, 4 to 12 days after eclosion, flies reared at 22 °C; whole-eye electroretinogram (ERG) near the equator of the eye, wide-field light, flies with only chosen photoreceptor types able to respond (norpA rescue), dark adapted 30 min then 15 min; n = 6 flies per genotype (4 in one).

- [[Sharkey 2020#^c04|c04]] *anatomy*. All outer receptors express Rh1, a broadband blue-green pigment with peak sensitivity of 478 nm and a further UV peak given by a carotenoid sensitising pigment.
- [[Sharkey 2020#^c07|c07]] *anatomy*. The soma of the photoreceptors contains mobile pigment granules that form the fly pupil.
- [[Sharkey 2020#^c08|c08]] *observation*. Rh1 rescue flies (R1 to R6 only) give on and off transients at the start and end of a 200 ms light pulse in the ERG; Rh3 to Rh6 rescue flies (inner receptors only) do not.
- [[Sharkey 2020#^c09|c09]] *interpretation*. The on and off transients are called the postsynaptic potentials of the second-order neurons, and the outer receptors are named as their origin.
- [[Sharkey 2020#^c10|c10]] *measurement*. The example ERG traces of Figure 2 were taken at a flux the article calls photoreceptor saturation, 3.60 × 10<sup>16</sup> photons cm<sup>−2</sup> s<sup>−1</sup>, in a 200 ms pulse.
- [[Sharkey 2020#^c11|c11]] *measurement*. Rh3 and Rh4 rescue flies peaked in sensitivity at 330 and 355 nm in the intact eye, shorter than the 334 and 375 nm from ectopic expression in outer receptors of white-eye flies, and matching the 331 and 355 nm from pigment extracts.
- [[Sharkey 2020#^c12|c12]] *measurement*. Rh5 rescue flies (R8p) peaked at 435 nm, and the response had much higher sensitivity in the ultraviolet than the pigment alone.
- [[Sharkey 2020#^c13|c13]] *observation*. The Rh1 rescue spectrum has three fluctuations around the pigment's peak, the triple-peaked UV profile of the sensitising pigment and a visual pigment curve peaking at 490 nm.
- [[Sharkey 2020#^c14|c14]] *observation*. The spectral curves of the four receptor types measured (Rh1, Rh3, Rh4, Rh5) were broader than a visual pigment template predicts.
- [[Sharkey 2020#^c15|c15]] *measurement*. Reducing the screening pigment (orange eyes) did not change the spectral sensitivity of Rh3 and Rh4 rescue flies.
- [[Sharkey 2020#^c16|c16]] *measurement*. Reducing the screening pigment narrowed the Rh5 rescue response and moved its peak by 20 nm to longer wavelength, from 435 to 455 nm.
- [[Sharkey 2020#^c17|c17]] *observation*. Reducing the screening pigment raised the Rh1 rescue sensitivity at the pigment's peak relative to the UV.
- [[Sharkey 2020#^c18|c18]] *interpretation*. The overall sensitivity of the reduced-screening (orange-eye) flies fell in the stimulus-response curve; the authors put this down to adaptation of the outer receptors to the deep red background light given to those flies.
- [[Sharkey 2020#^c19|c19]] *observation*. Long-wavelength light assisted the recovery of the response in Rh1 and Rh5 rescue flies after bright light.
- [[Sharkey 2020#^c20|c20]] *measurement*. Dietary carotenoid deprivation for one generation effectively removed the UV peak of the sensitising pigment in the Rh1 rescue response; a second generation changed nothing further.
- [[Sharkey 2020#^c21|c21]] *measurement*. Carotenoid deprivation did not change the spectrum of Rh3 rescue flies and broadened that of Rh4 rescue flies above 400 nm.
- [[Sharkey 2020#^c22|c22]] *observation*. Carotenoid deprivation reduced the size of the Rh5 rescue response but not the shape of its sensitivity curve.
- [[Sharkey 2020#^c23|c23]] *measurement*. The Rh6 rescue flies (R8y), with normal screening pigment, had a far broader spectrum than expected and their peak sensitivity lay at 600 nm, not the 508 nm of the pigment.
- [[Sharkey 2020#^c24|c24]] *measurement*. Reducing the screening pigment moved the Rh6 rescue peak back by 45 nm to 555 nm.
- [[Sharkey 2020#^c25|c25]] *measurement*. With no screening pigment and Rh6 made in the outer receptors, the sensitivity peaked at 510 nm, close to the pigment's 508 nm.
- [[Sharkey 2020#^c26|c26]] *interpretation*. The 92 nm shift of R8y is put down in part to red screening pigment: light of wavelength above 520 nm leaks through the secondary pigment cells and stimulates the long-wave tail of Rh6.
- [[Sharkey 2020#^c27|c27]] *interpretation*. With point-source illumination the R8y sensitivity is expected to match the pigment's 508 nm; with wide-field light a clear effect of light leakage shifts it towards the red.
- [[Sharkey 2020#^c28|c28]] *observation*. With dietary carotenoids removed, Rh6 rescue flies show two peaks, at 508 nm and near 600 nm, so that the blue-absorbing carotenoid filter is taken to extend R8y sensitivity towards the red.
- [[Sharkey 2020#^c29|c29]] *measurement*. Testing a normal-diet Rh6 rescue fly across 1.05 log units of light (0.45 below and 0.6 above the half-maximum intensity) changed its spectral curve only slightly, broadening at the higher and narrowing at the lower intensity.
- [[Sharkey 2020#^c30|c30]] *interpretation*. Rh6 rescue flies raised without carotenoids could not be made to look like normal-diet flies by changing the test intensity, so the change is due to the carotenoids.
- [[Sharkey 2020#^c31|c31]] *observation*. The spectra of flies with two inner photoreceptor types active were about the sum of the single types, whether the two were in the same ommatidium (R7p with R8p) or in different ones (R7y with R8p), with the exception of the Rh3 plus Rh6 pair.
    - qualified by [[Sharkey 2020#^c32]]
- [[Sharkey 2020#^c32|c32]] *observation*. The difference between the Rh3 plus Rh6 double rescue and the sum of the singles is no longer present in the non-normalized data.
    - qualifies [[Sharkey 2020#^c31]]
- [[Sharkey 2020#^c33|c33]] *observation*. Double rescues of an inner type together with the outer receptors differ from the sum of the singles for Rh4, Rh5 and Rh6: the response in the UV is lower than the sum predicts.
    - qualified by [[Sharkey 2020#^c40]]
- [[Sharkey 2020#^c34|c34]] *interpretation*. Broadened spectra, compared with intracellular recordings, are due in part to wide-field stimulation and ERG recording; as the light grows more photoreceptors are recruited, so saturation is harder to reach and the cells are tested at higher intensity.
- [[Sharkey 2020#^c35|c35]] *interpretation*. The sum of the mean responses of all single rescues matches the wild-type ERG response, and the authors conclude that the voltage output of the photoreceptors sums linearly at the level of the retina.
- [[Sharkey 2020#^c36|c36]] *definition*. Photoreceptor response is defined as the change in voltage from a zero baseline (the mean of the 100 ms before the stimulus) to the lowest voltage in the last 10 ms of the flash for spectral tests, and in the last 20 ms for V-log(I) tests.
- [[Sharkey 2020#^c37|c37]] *model*. The stimulus-response function (response against the logarithm of light) was fitted by the Naka-Rushton function, with K the intensity giving half the maximum response and n the slope.
- [[Sharkey 2020#^c38|c38]] *definition*. Spectral tests were set at the intensity of half the maximum response (K), to lie in the linear part of the V-log(I) curve.
- [[Sharkey 2020#^c39|c39]] *interpretation*. The authors find at the photoreceptor soma no detectable interaction between inner R7 and R8 receptor pairs, no direct enhancement or inhibition, and put the spectral opponency of the first synapse downstream of the soma.
- [[Sharkey 2020#^c40|c40]] *interpretation*. Between outer and inner receptors, the authors suggest a feedback pathway in the lamina may explain the small differences seen, but draw no strong conclusion.
    - qualifies [[Sharkey 2020#^c33]]

### [[Song 2012]]

Drosophila melanogaster R1-R6 outer photoreceptors. Whole-cell voltage clamp of dissociated ommatidia from newly eclosed w1118 flies at room temperature (20 ± 1 °C), and intracellular voltage recordings in vivo with sharp electrodes from wild-type red-eye flies at 25 °C (19 °C for the species comparison). A stochastic model of 30,000 microvilli with a Hodgkin-Huxley cell body, compared with those recordings.

- [[Song 2012#^c02|c02]] *anatomy*. The light-sensitive rhabdomere of an outer photoreceptor (R1 to R6) is made of about 30,000 microvilli.
- [[Song 2012#^c03|c03]] *model*. A microvillus can produce only one quantum bump at a time, and the cell sums the bumps of its microvilli into a continuous response.
- [[Song 2012#^c04|c04]] *model*. After a delay following the photon, 5 to 15 TRP channels open in a microvillus to make one bump, in the model's single-microvillus simulation.
- [[Song 2012#^c05|c05]] *measurement*. The latencies of real and simulated quantum bumps, including about 10 ms of dead time, are broadly distributed and agree.
- [[Song 2012#^c06|c06]] *model*. After each bump a microvillus is refractory for about 100 to 200 ms, which lowers the quantum efficiency as light grows brighter.
- [[Song 2012#^c07|c07]] *model*. The most frequent refractory period of the simulated bright-light bumps is 121 ms.
- [[Song 2012#^c08|c08]] *model*. The refractory period distribution is wider at 19 °C than at 25 °C.
- [[Song 2012#^c09|c09]] *observation*. In dissociated R1 to R6 cells under voltage clamp, a dim step (3,000 photons/s) makes a smaller, slower and noisier light-induced current than a bright step (3 × 10<sup>5</sup> photons/s).
- [[Song 2012#^c10|c10]] *observation*. The current to a bright step reaches a transient peak that decays fast and rebounds, then settles to a steady plateau.
- [[Song 2012#^c12|c12]] *interpretation*. The early transient depends directly on the number of microvilli that can take part, which the light and the random length of the refractory period set between them.
- [[Song 2012#^c14|c14]] *model*. The width of the early transient is shaped largely by the spread of bump latencies, and a narrower latency distribution (as after light adaptation) narrows the transient.
- [[Song 2012#^c15|c15]] *observation*. A cell dark-adapted for longer makes a voltage transient of a wider width to a bright pulse than a less dark-adapted cell.
- [[Song 2012#^c16|c16]] *model*. Bumps get smaller and briefer with brighter backgrounds, which makes the plateau of the current to bright light much smaller than the count of activated microvilli predicts.
- [[Song 2012#^c17|c17]] *measurement*. In recordings in vivo the average bumps are larger and slower at dim intensities and smaller and faster at brighter ones.
- [[Song 2012#^c18|c18]] *measurement*. In recordings in vivo the bump latency distribution in even a weakly light-adapted cell is narrower than after prolonged dark adaptation, and changes little with brighter backgrounds.
- [[Song 2012#^c19|c19]] *model*. In bright naturalistic light the bump current is reduced to under 1 pA in the model.
- [[Song 2012#^c20|c20]] *model*. The model's TRP channels are open or closed, each with a conductance of 8 pS when open, and the average current through one open channel is given as 0.68 pA.
- [[Song 2012#^c21|c21]] *model*. The reversal potential of the light-sensitive channels is set to 0 mV, so each microvillus's current falls as the membrane depolarises.
- [[Song 2012#^c22|c22]] *model*. The model's membrane voltage is initialised at the resting potential of -70 mV.
- [[Song 2012#^c23|c23]] *model*. The conductance of the chloride leak sets the resting potential of the model cell, and the light-dependent conductance is not a separate part of the cell body, since the cascade stands for it.
- [[Song 2012#^c24|c24]] *model*. The cell body is a Hodgkin-Huxley model with fast-inactivating Shaker and slow delayed-rectifier (Shab) potassium conductances and potassium and chloride leaks.
- [[Song 2012#^c26|c26]] *observation*. The membrane's voltage responses to current pulses in the dark are simulated by the Hodgkin-Huxley model and compared with in vivo intracellular recordings.
- [[Song 2012#^c27|c27]] *measurement*. Cells chosen for the recordings had a dark-adapted resting potential below -60 mV and responses above 50 mV to saturating light impulses.
- [[Song 2012#^c28|c28]] *interpretation*. The depolarisation of the cell lowers the driving force of the light-sensitive channels and the membrane resistance, so it shrinks the bumps in every active microvillus, and so compresses the voltage response.
- [[Song 2012#^c29|c29]] *model*. Voltage acts as a global gain control that makes every microvillus depend on the others' activity, the more so the brighter the light.
- [[Song 2012#^c30|c30]] *model*. Slow adaptation comes mainly from the bump becoming smaller, by a calcium-like global feedback that rises exponentially with time and faster in brighter light.
- [[Song 2012#^c31|c31]] *interpretation*. The membrane of fly photoreceptors has a much wider bandwidth than the cascade, so it acts as an adjustable scale and does not limit the information transmitted.
- [[Song 2012#^c32|c32]] *measurement*. In vivo voltage responses of Drosophila R1 to R6 to naturalistic light encode logarithmically: the response to the dim series is about one third of that to a series 100 times brighter.
- [[Song 2012#^c33|c33]] *interpretation*. The gain control that keeps the voltage in range as light brightens is put down to passive and active membrane properties together with the smaller bump current.
- [[Song 2012#^c34|c34]] *model*. The model's temperature in Table S1 is 293 K (20 °C), while its in vivo comparisons were made at 25 °C.
- [[Song 2012#^c35|c35]] *model*. With dim naturalistic light under 2% of microvilli are used, and with bright light at most about 62% (mean 48%) in the model.
- [[Song 2012#^c36|c36]] *model*. Quantum efficiency falls steeply as the light brightens but the information rate does not fall with it.
- [[Song 2012#^c37|c37]] *interpretation*. At dim light the quantum efficiency of Drosophila photoreceptors is probably close to 100%.
- [[Song 2012#^c38|c38]] *observation*. The voltage and signal-to-noise ratio the model predicts resemble those recorded in vivo at each light level, with two departures: the model has more low-frequency information in bright light, and the recordings have extra high-frequency information.
- [[Song 2012#^c39|c39]] *interpretation*. The extra high-frequency information in the recordings is attributed to input from other cells of the network, which the model leaves out.
- [[Song 2012#^c40|c40]] *interpretation*. The model lacks an intracellular pupil and slow adaptation by translocation of cascade components, and the differences at low frequencies in bright light are put down to that.
- [[Song 2012#^c41|c41]] *model*. A cell with 300 microvilli saturates early to dim light that one with 3,000 follows, in the model.
- [[Song 2012#^c42|c42]] *model*. Even in intense light the current does not fall wholly to zero in the model, because of microvilli that remain available.
- [[Song 2012#^c43|c43]] *model*. The information rate reaches its greatest when about half of the microvilli are in continuous use.
- [[Song 2012#^c44|c44]] *model*. A very bright pulse of 10<sup>6</sup> photons/s activates about 99% of microvilli at its start.
- [[Song 2012#^c45|c45]] *model*. Drosophila R1 to R6 in the model at 19 °C passes about 350 bits/s at daylight intensities above 10<sup>5</sup> photons/s.
- [[Song 2012#^c46|c46]] *observation*. Normalised voltage responses to the same naturalistic contrast at dim and at bright light are highly similar in time course, although the absolute contrast gain rises with light.
- [[Song 2012#^c47|c47]] *model*. The model predicts that the first response to a bright step has a higher signal-to-noise ratio than later ones, and the first negative response to a dim step is enhanced.
- [[Song 2012#^c48|c48]] *interpretation*. Photoreceptor output is mostly a function of the bump production rate and the bump waveform.

### [[Song 2017]]

A review of the authors' own computational model of one Drosophila R1-R6 photoreceptor (30,000 microvilli, stochastic quantum bumps, Hodgkin-Huxley membrane), tested against intracellular recordings reported in earlier papers; fly strain, sex, age and temperature not stated here.

- [[Song 2017#^c01|c01]] *model*. The model of the R1 to R6 photoreceptor holds 30,000 microvilli, each with its own signalling pathway, which act as separate units that take up photons and turn them into quantum bumps.
- [[Song 2017#^c02|c02]] *model*. The model has four parts in sequence: photon absorption in the microvilli, a stochastic quantum bump model, a sum of the bumps into a light-induced current, and a Hodgkin-Huxley model of the cell membrane that gives the voltage.
- [[Song 2017#^c03|c03]] *model*. Incoming photons are shared among the 30,000 microvilli by chance, following Poisson statistics.
- [[Song 2017#^c04|c04]] *model*. Each microvillus is taken to turn its photons into quantum bumps independently of the others, and the bumps from all microvilli add up to the graded light-induced current.
- [[Song 2017#^c05|c05]] *model*. A microvillus can produce only one quantum bump at a time, and after a bump it is refractory: it gives no bump to a new photon for a while.
- [[Song 2017#^c06|c06]] *model*. The refractory period of a microvillus is not set as a value: it arises in the model from the balance of positive and negative calcium feedbacks in the microvillus after a bump.
- [[Song 2017#^c07|c07]] *model*. A fixed refractory period of 121 ms was used in the model as a comparison with the stochastic one; with it the output oscillates more.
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
- [[Song 2017#^c18|c18]] *model*. The global voltage feedback is said to have little influence on the temporal resolution of the photoreceptor's output.
- [[Song 2017#^c19|c19]] *model*. The model's responses to different light series, among them Gaussian white noise and naturalistic series, match intracellular recordings in waveform, signal-to-noise ratio and information rate, with no parameter refitted when the statistics of the light changed.
- [[Song 2017#^c20|c20]] *model*. Variable bumps from the many microvilli sum to a response waveform that varies little, at different mean light levels, for the same naturalistic contrast series.
- [[Song 2017#^c21|c21]] *model*. A Drosophila R1 to R6 photoreceptor is said to have a very high signal-to-noise ratio in its response as long as it counts 5 x 10^4 to 5 x 10^5 quantum bumps a second.
- [[Song 2017#^c22|c22]] *observation*. A single R1 to R6 photoreceptor can respond to the whole range of light intensities, from single photons to billions of photons, and in the figure encodes 9 log units of intensity in an output range of 60 mV without clipping.
- [[Song 2017#^c23|c23]] *anatomy*. A typical R1 to R6 photoreceptor of Drosophila has 30,000 microvilli, and that of the blowfly Calliphora 90,000.
- [[Song 2017#^c24|c24]] *model*. The model treats only fast adaptation, from milliseconds to about a second; longer-term adaptation is left out.

### [[Wernet 2011]]

Drosophila melanogaster (Oregon R for the electron microscopy; GAL4 and UAS lines for behaviour); mated females 1 to 3 days old for behaviour at 34 °C; fixed eyes, electron microscopy of rhabdomere cross-sections; behaviour of walking populations under polarized light.

- [[Wernet 2011#^c02|c02]] *anatomy*. The outer photoreceptors R1 to R6 contain the blue/green-sensitive rhodopsin Rh1, associated with a UV-sensitizing pigment that gives them a response to UV light.
- [[Wernet 2011#^c07|c07]] *interpretation*. Rhabdomeric photoreceptors are inherently polarization-sensitive, because rhodopsin molecules are aligned in the microvillar membrane so that light is absorbed most when the e-vector is parallel to the microvilli; sensitivity is maximal when the microvilli are well aligned along the rhabdomere.
- [[Wernet 2011#^c08|c08]] *measurement*. The rhabdomeres of R7 and R8 in dorsal rim ommatidia twist little, and the polarization sensitivity estimated from the twist is 8.1 (R7, n=8) and 7.9 (R8, n=7).
- [[Wernet 2011#^c10|c10]] *measurement*. R7 and R8 next to the dorsal rim area twist considerably and have lower estimated polarization sensitivity (R7 3.6 ± 1.2, n=7; R8 2.2 ± 0.5, n=8).

### [[Zheng 2006]]

Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.

- [[Zheng 2006#^c01|c01]] *measurement*. In the dark, the resting potential of a Drosophila photoreceptor recorded in the retina typically lies between -60 and -77 mV.
- [[Zheng 2006#^c02|c02]] *measurement*. Bright light pulses make a photoreceptor in the retina depolarise fast, by more than 40 mV.
- [[Zheng 2006#^c03|c03]] *measurement*. The resting potential of a photoreceptor axon in the lamina varies from -65 to -80 mV, and a bright pulse gives a rapid pre-spike or an enhanced rise followed by a depolarisation of 10 to 40 mV.
- [[Zheng 2006#^c04|c04]] *measurement*. A photoreceptor begins to depolarise 9 ms after the onset of a bright 10 ms pulse (18,500 photons); the large monopolar cell then starts a transient hyperpolarisation.
- [[Zheng 2006#^c08|c08]] *observation*. As the light grows brighter, a photoreceptor's response becomes faster and larger, and the LMC's output becomes more transient and peaks before the photoreceptor's voltage does.
- [[Zheng 2006#^c10|c10]] *measurement*. Whole-cell voltage-clamp recordings of dissociated wild-type photoreceptors, at 20 °C, give a light-impulse response with time to peak 43.9 ± 3.0 ms and amplitude 390 ± 88 pA.
- [[Zheng 2006#^c11|c11]] *measurement*. A quantum bump (the response to one photon) of a dissociated wild-type photoreceptor, at 20 °C, is 9.7 ± 1.2 pA in amplitude and has a life time of 19.5 ± 3.2 ms.
- [[Zheng 2006#^c12|c12]] *observation*. Whole-cell recordings of dissociated ort P306 photoreceptors show a phototransduction machinery and membrane conductances indistinguishable from wild type.
- [[Zheng 2006#^c14|c14]] *measurement*. The peak membrane impedance of photoreceptors is typically over 100 MΩ at 20 °C, and warming to 30 °C more than halves it.
- [[Zheng 2006#^c15|c15]] *observation*. A light-evoked response of ebony photoreceptors is virtually identical to that of ort P306 photoreceptors and 40% faster than that of wild type.
- [[Zheng 2006#^c16|c16]] *observation*. Photoreceptors of ort P306 produce faster and larger responses than wild type at every luminance except the brightest, where the maximum amplitude saturates.
- [[Zheng 2006#^c17|c17]] *measurement*. Warming shibire TS1 flies above 27 °C hyperpolarises their photoreceptors 10 to 15 mV below the resting potential of wild-type photoreceptors.
- [[Zheng 2006#^c19|c19]] *observation*. At 18 °C the responses of wild-type and shibire TS1 photoreceptors to a saturating pulse are virtually identical; at 28 °C the shibire TS1 responses have marginally slower rising phases and end significantly sooner.
- [[Zheng 2006#^c20|c20]] *observation*. The difference between wild-type and shibire TS1 photoreceptor responses at 28 °C, taken as the waveform of the feedback, shows very little delay and resembles an inverted LMC response, adding to the rising and decaying phases of the photoreceptor's response.
- [[Zheng 2006#^c21|c21]] *interpretation*. The photoreceptor's more depolarised resting potential and faster voltage responses in wild type than in shibire TS1 at 28 °C are attributed at least partly to excitatory feedback from the lamina's interneurons, active in the dark as well as in light.
- [[Zheng 2006#^c28|c28]] *observation*. The photoreceptor's noise variance follows the LMC potential, peaking when LMCs hyperpolarise the most.
- [[Zheng 2006#^c29|c29]] *observation*. In a bright pulse, the rate of LMC hyperpolarisation is fastest when the rate of photoreceptor depolarisation is at a local minimum, and the photoreceptor depolarises fastest soon after the LMC begins to depolarise.
- [[Zheng 2006#^c30|c30]] *measurement*. A WT LMC conveys six times more information than a photoreceptor at dim naturalistic stimulation and only two times at bright stimulation, as the channel capacity nears its limit.
- [[Zheng 2006#^c31|c31]] *observation*. Information transfer rates of photoreceptors and LMCs rise with brightening of the stimulus.
- [[Zheng 2006#^c33|c33]] *model*. In a schematic account with no feedback, phototransduction alone gives a 45 mV response from a resting potential of -85 mV (peaking near -40 mV); with feedback, the wild-type resting potential is -75 mV and the response peaks at -25 mV.
- [[Zheng 2006#^c34|c34]] *interpretation*. Feedback conductances at the photoreceptor terminal shorten the photoreceptor's membrane time constant and so make its response faster; without them the time constant is large and the rise slow.
- [[Zheng 2006#^c35|c35]] *observation*. The naturalistic light pattern used the response ranges of the cells fully: 30 to 60 mV in amplitude and 2 to 200 Hz in frequency.
- [[Zheng 2006#^c36|c36]] *observation*. A stimulus of 1° gave the same photoreceptor response as one of 5°, so that lateral interactions were minimal during stimulation at the centre of the receptive field.
- [[Zheng 2006#^c37|c37]] *observation*. The ERG of a wild-type fly to a bright pulse shows prominent on- and off-transients on a slower background signal. The transients disappear in shibire TS1 flies warmed to 28 °C or above.
