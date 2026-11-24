---
kind: source
key: juusola-2017
title: "Microsaccadic sampling of moving image information provides Drosophila hyperacute vision"
authors: Juusola M, Dau A, Song Z, Solanki N, Rien D, Jaciuch D, Dongre SA, Blanchard F, de Polavieja GG, Hardie RC, Takalo J
year: 2017
journal: eLife
doi: 10.7554/eLife.26117
stage: partial
text: paper/PMC5584993.md
conditions: Adult Drosophila melanogaster, wild type (Canton-S and Berlin, red-eyed) and the histamine-free mutant hdc JK910, 2 to 10 days old, sex not stated; in vivo sharp-electrode recordings from R1-R6 photoreceptors at 19 or 25 °C (high-speed video of rhabdomeres at 21 °C), reared at 18 °C; and simulations of the authors' stochastic photoreceptor model.
read: 2026-11-20, for the eye, from light to the motion detectors. The abstract, introduction, Results and Discussion, Materials and methods, Appendix 1 (overview, framework), and parts of Appendixes 2, 4, 5, 6, 7 and 8 read whole; the rest of the appendices searched for resting potential, time constant, acceptance angle, interommatidial, histamine, bump and adaptation, and read around the hits. Appendixes 3, 9 and 10 (stimulus statistics, dark dots, flight simulator) not read beyond what the search found. From the publisher's XML.
---
Intracellular voltage recordings from fly R1-R6 photoreceptors to bursts of light, to Gaussian noise and to pairs of dots moving across the receptive field, set against a stochastic simulation of the photoreceptor (30,000 microvilli, each a photon-counting unit that is refractory for a while after a bump). Receptive fields (acceptance angles) of wild-type and histamine-free flies were scanned with a 25-point array of lights, rhabdomere movements to light were filmed in the living eye, and the authors' account is that these movements and refractory sampling together let one photoreceptor resolve dots closer than the angle between neighbouring ommatidia.

The article is about R1-R6 and a model of them; it says little of the lamina and medulla cells and nothing of T4 and T5. What it gives for the model's eye is the photoreceptor's resting level and response size, its time to peak, its acceptance angle and how that changes with adaptation, the sizes of the rhabdomeres, and how far the receptors differ from each other.

## Conditions

- Animal: Drosophila melanogaster, wild-type Canton-S and Berlin (red-eyed) and the mutant hdc JK910 (no histamine). Age 2 to 10 days. Sex: not stated. Reared at 18 °C in a 12 h light and 12 h dark cycle on standard medium.
- Preparation: fly held in a conical holder with beeswax, a small hole in the dorsal cornea sealed with Vaseline; sharp quartz or borosilicate microelectrodes of 120 to 220 MΩ filled with 3 M KCl, discontinuous clamp at 20 to 40 kHz; a blunt reference electrode in the head capsule. Recorded after 1 to 2 minutes of dark adaptation.
- Temperature: 19 ± 1 or 25 ± 1 °C by a Peltier device, as marked in the figures; the rhabdomere videos were taken at 21 °C.
- Cells kept: only stable, low-noise, sensitive recordings, "sometimes lasting several hours". Such cells "typically had resting potentials" below -60 mV in the dark ([[Juusola 2017#^c01]]). Cells were not identified by type (R1 to R6); the type of the best cells was inferred (see [[Juusola 2017#^c33]]).
- Stimuli: a white LED through a fibre bundle giving a disc of about 3° as the fly sees it, placed at the centre of each cell's receptive field; 20 intensity series (five bandwidths from 20 to 500 Hz on four backgrounds, 2 s each, at least 25 repeats); a 25-point array of lights (each dot 1.7° as the fly sees it) for receptive fields and for moving dots. The first 3 to 10 responses to each repeated stimulus were dropped.
- Numbers of cells: 16 for the largest responses, 15 in the population panel, 19 wild-type and 18 hdc cells for dark-adapted receptive fields, 6 wild-type and 8 hdc for light-adapted. Numbers of animals not stated except for rhabdomere sizes (25 ommatidia of 10 flies).
- Limits the article states: slow retinal movements of 1 to 3.5° in about half of the cells scanned twice, caused probably by eye muscle (Appendix 4); the LED's photon statistics were not tested; the model has no pupil, no photomechanical movements and no network.
- The model: the authors' published biophysical R1-R6 model, four modules (random photon absorption, stochastic bump, summation, Hodgkin-Huxley membrane), "no free parameters", run in Matlab; its mean light level for each stimulus was set to the one that gave the most information.
- Appendix 6 gives some measurements on Calliphora (blowfly) R1-R6; each such claim says so.

## Claims

- Cells that were kept for study typically rested below -60 mV in darkness and gave responses above 45 mV to saturating light pulses. ^c01
    - kind:: measurement
    - where:: Materials and methods, "Electrophysiology"
    - quote:: "Such photoreceptors typically had resting potentials &lt;-60 mV in darkness and &gt;45 mV responses to saturating test light pulses"
    - about:: [[resting membrane potential]], [[photoreceptor response]]
    - note:: A selection criterion as well as a result: only stable, low-noise, sensitive recordings were chosen. Said of the cells chosen, not of every cell recorded. Whether "&lt;-60" means below -60 mV (more negative) is by the sign as printed; the file writes it with the entity.
- A photoreceptor's output is limited to a voltage range of about 60 mV and a bandwidth of about 200 Hz, while it follows light that changes by about a million-fold. ^c02
    - kind:: model
    - where:: Appendix 1, "Stochastic adaptive sampling of information by R1-R6 photoreceptors"
    - quote:: "macroscopic voltage responses of biophysically limited amplitude range (~60 mV) and bandwidth (~200 Hz)"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: Stated as the background of the model and cited to earlier work of the authors, not measured in this article.
- The largest peak-to-peak responses, to the slowest high-contrast bursts (20 Hz bandwidth), were 43.4 ± 5.6 mV (mean ± SD, 16 cells). ^c03
    - kind:: measurement
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"
    - quote:: "evoked the largest peak-to-peak responses (43.4 ± 5.6 mV; mean ± SD, n = 16 cells; Figure 1—figure supplement 1)"
    - about:: [[photoreceptor response]]
    - note:: 25 °C, bright white LED, in the centre of the receptive field.
- The smallest responses, to the fastest low-contrast Gaussian white noise (500 Hz bandwidth, on the brightest background), were 3.7 ± 1.1 mV (4 cells). ^c04
    - kind:: measurement
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"
    - quote:: "evoked the smallest responses (3.7 ± 1.1 mV; n = 4)"
    - about:: [[photoreceptor response]]
- For every bandwidth the response grew with contrast, and for every contrast it shrank as the bandwidth rose. ^c05
    - kind:: observation
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"; Figure 1B
    - quote:: "For all the bandwidths (columns), the responses increased with contrast, while for all the contrasts (rows), the responses decreased with the increasing bandwidth"
    - about:: [[photoreceptor response]]
- The largest responses were evoked at the dimmest background (darkness) and the smallest at the brightest, although all the stimuli were very bright: responses are not larger on a brighter background. ^c06
    - kind:: observation
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"; Figure 1B
    - quote:: "the largest responses (to bursts) were induced at the dimmest background (BG0, darkness) and the smallest responses (to GWN) at the brightest background (BG1.5)"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: The stimuli differ in contrast, bandwidth and mean together; the authors say the design cannot separate them.
- The response of a photoreceptor to a repeated stimulus adapts within about 2 seconds. ^c07
    - kind:: observation
    - where:: Figure 1—figure supplement 1 legend
    - quote:: "Photoreceptor output adapts within ~2 s to the stimulation."
    - about:: [[sensory adaptation]], [[photoreceptor response]]
    - note:: 15 cells, 20 Hz bursts. This is why the first 3 to 10 repeats were left out of the analyses.
- To a 10 ms flash after brief dark adaptation the voltage response of R1-R6 peaked 25 to 30 ms after the light came on, and the cell had nearly returned to its dark resting level by the time the rhabdomeres had moved furthest. ^c08
    - kind:: measurement
    - where:: Appendix 7, "Photomechanical rhabdomere movements vs. R1-R6s’ voltage responses"; Appendix 7—figure 11
    - quote:: "The voltage responses peaked 25–30 ms from the light onset, and the rhabdomere movements 40–120 ms later."
    - quote:: "At this point, the photoreceptors had almost repolarized back to their dark resting potential"
    - about:: [[photoreceptor response]]
    - note:: 19 °C, sub-saturating flash, wild type and hdc. The intensity is given only on a logarithmic scale in the figure.
- In a blowfly (Calliphora) R1-R6, the voltage response to a repeated light flash peaked 15 ms after the flash. ^c09
    - kind:: measurement
    - where:: Appendix 6, "Maximal responses to moving dots lag behind their actual positions"
    - quote:: "The same photoreceptor was also stimulated by repeating a light flash, to which its voltage response peaked 15 ms later."
    - about:: [[photoreceptor response]]
    - note:: One Calliphora cell, not Drosophila. The authors compare it with the lag of 14.62 ms of the response to a moving dot (the same cell).
- Responses to moving dots rose and decayed faster for dots moving back to front than front to back. ^c10
    - kind:: observation
    - where:: Results, "Testing acuity at saccadic velocities"; Figure 7G
    - quote:: "R1-R6 recordings often showed phasic directional selectivity (Figure 7G), with the responses rising and decaying faster to back-to-front than to front-to-back moving dots"
    - about:: [[photoreceptor response]], [[retinotopic map]]
    - note:: The authors attribute it to the direction in which the rhabdomeres move ([[Juusola 2017#^c23]]), not to a direction-selective circuit.
- A microvillus that has produced a quantum bump is refractory for about 50 to 300 ms, so that photons that hit it are lost; each microvillus is one photon-sampling unit and an R1-R6 has about 30,000. ^c11
    - kind:: model
    - where:: Appendix 1, Appendix 1—figure 1 legend
    - quote:: "a microvillus cannot respond to the next photons until its phototransduction reactions have recovered from the previous photon absorption, which takes about 50–300 ms"
    - quote:: "The model has 30,000 microvilli (sampling units)"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: An assumption of the authors' model, from their earlier papers. It is the account of why the response saturates and adapts.
- By the authors' model, as the light brightens the rate of quantum bumps saturates because fewer microvilli are available, and this acts as a fast automatic adaptation that lowers sensitivity in proportion to the background. ^c12
    - kind:: interpretation
    - where:: Results, "Breaking the code by coupling experiments with theory"
    - quote:: "Therefore, with brightening light, a photoreceptor’s sample rate gradually saturates, as fewer microvilli are available to generate bumps."
    - quote:: "it benefits vision by representing a fast automatic adaptation mechanism, reducing sensitivity in proportion to background intensity"
    - about:: [[sensory adaptation]], [[photoreceptor response]]
- In bright light a photoreceptor's receptive field could receive 10^6 to 10^9 photons a second, yet it could count only about 80,000 to 800,000 quantum bumps a second, because of the pupil and the refractory microvilli. ^c13
    - kind:: interpretation
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"
    - quote:: "the photoreceptor could only count up ∼80,000–800,000 quantum bumps/s (Appendix 2)"
    - about:: [[sensory adaptation]], [[photoreceptor response]]
    - note:: From the authors' model with the optimal light level, not counted in the cells.
- In bright light the quantum bumps had adapted to a similar size, close to their minimum, so a larger response contained more bumps rather than larger ones. ^c14
    - kind:: interpretation
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"; Figure 2—figure supplement 2
    - quote:: "the bumps had light-adapted close to their minimum"
    - quote:: "the larger responses simply comprised more bumps"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: Inferred from the noise spectrum, which was nearly the same for every stimulus; individual bumps were not recorded here.
- In the model the mean light level was set between 8 x 10^4 photons/s on the brightest background and 8 x 10^5 photons/s on the darkest, as the level that gave the most information. ^c15
    - kind:: model
    - where:: Materials and methods, "Time series analyses"
    - quote:: "This optimization set the effective mean photon rates from 8 × 10<sup>4</sup> at BG1.5 to 8 × 10<sup>5</sup> photons/s at BG0"
    - about:: [[photoreceptor response]], [[visual system model]]
    - note:: A condition of the simulations, fitted to maximise information; the real eye's light level was not measured at the rhabdomere.
- The model of one photoreceptor (30,000 microvilli, bump and Hodgkin-Huxley membrane, "no free parameters") gave responses that closely resembled the recordings in waveform, noise, adaptation and information; a model without refractoriness, or a Volterra black-box model, failed to predict them. ^c16
    - kind:: model
    - where:: Results, "Breaking the code by coupling experiments with theory"; Materials and methods, "Time series analyses"
    - quote:: "we found a close correspondence between the recordings and simulations (waveforms, noise, adaptation dynamics and information transfer) for all the tested stimuli"
    - quote:: "control models without refractoriness or based on the Volterra black-box method ([Juusola and French, 1997]) failed to predict R1-R6s’ information sampling and adaptation dynamics"
    - about:: [[visual system model]], [[photoreceptor response]]
    - note:: What the model was checked against: the cell's voltage and its information rate, not any lamina cell.
- The simulated photoreceptor transferred 633 ± 20 bits/s to 100 Hz bursts, about 200 bits/s less than the best recordings (up to 850 bits/s), and the mean of the recordings was 73 bits/s higher than the simulation. ^c17
    - kind:: model
    - where:: Results, "Simulations reveal network contribution"; Figure 5E legend
    - quote:: "At its peak, the model transferred 633 ± 20 bits/s (mean ± SD; Figure 4C) for 100 Hz bursts"
    - quote:: "The mean infomax of the recordings was 73 bits/s higher than the simulation infomax."
    - about:: [[visual system model]], [[photoreceptor response]]
    - note:: Information rate by the Shannon formula from the signal-to-noise ratio, 2 to 500 Hz.
- Recordings reached 610 to 850 bits/s to bursts, against 200 to 350 bits/s to Gaussian white noise. ^c18
    - kind:: measurement
    - where:: Results, "High-contrast ‘saccadic’ bursts maximize encoding"
    - quote:: "this performance (610–850 bits/s) was 2-to-4-times of that for GWN (200–350 bits/s)"
    - about:: [[photoreceptor response]]
- The model photoreceptor lacks the pupil, any structural adaptation and the network; the authors attribute the extra information in some real cells to superposition and feedback from neighbours, and the cells that did worse than the model to recording noise and retinal movements. ^c19
    - kind:: interpretation
    - where:: Results, "Simulations reveal network contribution"; Appendix 2, "Each R1-R6 receives different amounts of information from the network"
    - quote:: "Any information surplus (cyan background) presumably comes from the lamina network"
    - quote:: "Yet, markedly, the model lacked the intracellular pupil (or any structural adaptation)"
    - about:: [[photoreceptor response]], [[visual interneuron responses]], [[visual system model]]
    - note:: Not tested by removing the network in wild type; the histamine-free mutant is the nearest test ([[Juusola 2017#^c32]]).
- The pupil (screening-pigment migration, 1 to 10 s) and the photomechanical rhabdomere contractions (0.01 to 1 s) regulate the light the photoreceptor receives, before refractory sampling. ^c20
    - kind:: interpretation
    - where:: Discussion
    - quote:: "slower screening pigment migration (intracellular pupil, 1–10 s) and much faster photomechanical rhabdomere contractions (0.01–1 s)"
    - about:: [[sensory adaptation]], [[photoreceptor response]]
- Within 8 to 20 ms of a flash the rhabdomeres of the ommatidia facing the light moved towards the front of the eye, reached their largest displacement (0.2 to 1.2 µm, depending on intensity) in 70 to 200 ms, and returned more slowly; movement was larger and faster for brighter flashes. ^c21
    - kind:: measurement
    - where:: Results, "Microsaccadic sampling of retinal images"; Figure 8B-D
    - quote:: "shifted rapidly towards the anterior side of their ommatidia"
    - quote:: "reached their intensity-dependent maxima (0.2–1.2 µm; Figure 8D) in 70–200 ms, before returning more slowly to their original positions"
    - about:: [[photoreceptor response]], [[ommatidial optics]], [[sensory adaptation]]
    - note:: In vivo, 21 °C, through a neutralised cornea under far-red light. The movements were about 3 times slower than the voltage response.
- A bright flash shifts a photoreceptor's receptive field by 0.5 to 4.0°, away from pointing at the light; the first movement is the largest and about 30% contraction remains after 10 s of 1 s flashes. ^c22
    - kind:: measurement
    - where:: Results, "Microsaccadic sampling of retinal images"; Figure 8D-E legend
    - quote:: "adapted photoreceptors photomechanically by shifting their receptive fields by 0.5–4.0<sup>o</sup>, away from directly pointing to the light source"
    - quote:: "adapting to ~ 30% contractions in ~ 10 s during 1 s repetitive flashing"
    - about:: [[ommatidial optics]], [[sensory adaptation]], [[photoreceptor response]]
    - note:: The shift in degrees is computed from the movement in µm and the optics of the lens, not measured as a receptive field.
- Rhabdomeres moved back to front along the eye's horizontal (anterior-posterior) axis, with little vertical movement. ^c23
    - kind:: observation
    - where:: Results, "Microsaccadic sampling of retinal images"; Figure 8E
    - quote:: "light-activated rhabdomeres moved in back-to-front direction along the eye’s equatorial (anterior-posterior) plane (Figure 8E, red; Video 3), with little up-down components (black)"
    - about:: [[ommatidial optics]], [[retinotopic map]]
- While the rhabdomeres moved, the ommatidial lens stayed nearly still, and the aperture of cone and pigment cells moved with them but half as far; the rhabdomeres moved about 2 times more than that aperture and about 10 times more than the lens. ^c24
    - kind:: observation
    - where:: Results, "Microsaccadic sampling of retinal images"; Figure 8F legend
    - quote:: "we found that the ommatidium lens stayed nearly still, while specific pigment and cone cells"
    - quote:: "Rhabdomeres moved ~ 2 times more than this aperture, and ~ 10 times more than the lens."
    - about:: [[ommatidial optics]]
- In the model a photoreceptor's acceptance angle narrows from 8.1° to 4.0° as a dot crosses it, and with that and refractory sampling the model's output resembled the response to two moving dots. ^c25
    - kind:: model
    - where:: Figure 8H legend; Results, "Microsaccadic sampling of retinal images"
    - quote:: "(here acceptance angle, ∆ρ, narrows from 8.1<sup>o</sup> to 4.0<sup>o</sup>)"
    - about:: [[ommatidial optics]], [[visual system model]]
    - note:: An assumption of the authors' "microsaccadic sampling" model, not a measured receptive field; the narrowing was inferred.
- The acceptance angle (receptive-field width) of a photoreceptor is taken as the half-maximum width of its receptive field, found from the voltage amplitudes of its responses to flashes at positions in an array. ^c26
    - kind:: definition
    - where:: Appendix 4, "Receptive fields of dark-adapted photoreceptors"
    - quote:: "measured as their receptive fields’ half-maximum width, ∆ρ"
    - quote:: "the obtained ∆ρ metric depended upon the cell’s output/input characteristics and the test flash intensity"
    - about:: [[ommatidial optics]]
    - note:: Because response amplitudes, not angular sensitivities, were used, the value depends on the test intensity; flash amplitudes were mostly within the 20 to 35 mV sub-saturated linear range of the V/log(I) curve.
- Dark-adapted wild-type R1-R6 had a mean acceptance angle of 9.47 ± 0.36° (SEM, 19 cells; range 7.00 to 11.65°). ^c27
    - kind:: measurement
    - where:: Appendix 4, "Receptive fields of dark-adapted photoreceptors"
    - quote:: "was 9.47 ± 0.36° (± SEM, n = 19 cells), ranging from 7.00° to 11.65°"
    - about:: [[ommatidial optics]], [[photoreceptor response]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Main text gives the SD, 1.57°. The earlier value the authors compare with is 8.23 ± 0.54° (11 cells), by another method.
- Moderately light-adapted wild-type R1-R6 had a mean acceptance angle of 7.70 ± 0.52° (SEM, 6 cells), 18.44 ± 3.5% narrower than the same cells dark-adapted. ^c28
    - kind:: measurement
    - where:: Appendix 4, "Receptive fields of light-adapted photoreceptors"
    - quote:: "7.70 ± 0.52° for wild-type photoreceptors"
    - quote:: "wild-type photoreceptors’ receptive fields narrowed down by 18.44 ± 3.5%"
    - about:: [[ommatidial optics]], [[sensory adaptation]], [[photoreceptor response]]
    - note:: The ambient light was a "moderate" level, not given in photons here. Part of the narrowing is by the measure itself (a steeper V/log(I) curve under light adaptation), by the authors' list of reasons.
- The measured acceptance angle in vivo is about twice what waveguide optics predicts from the structure of the ommatidium (3.8 to 5.0°, as the authors cite it). ^c29
    - kind:: observation
    - where:: Appendix 4, "R1-R6 acceptance angles are much broader than the theoretical prediction"
    - quote:: "clearly showed that their acceptance angles *in vivo* are in fact about twice as large"
    - about:: [[ommatidial optics]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The prediction is Stavenga 2003, computed from histology of fixed eyes (see Leads). The authors say recording damage and eye movement cannot be excluded, but that they kept only stable, symmetric receptive fields.
- Dark-adapted histamine-free hdc JK910 photoreceptors had narrower receptive fields (8.44 ± 0.32°, 18 cells) than wild type, by 10.9% (p = 0.0397); light-adapted cells did not differ significantly. ^c30
    - kind:: measurement
    - where:: Appendix 4, "Receptive fields of dark-adapted photoreceptors" and "Receptive fields of light-adapted photoreceptors"
    - quote:: "Their mean, minimum and maximum acceptance angles were 8.44 ± 0.32° (n = 18 cells), 6.18° and 11.50°, respectively."
    - quote:: "Yet, none of these parameters differed significantly between the wild-type and mutant photoreceptors."
    - about:: [[ommatidial optics]], [[histamine]], [[graded transmission]]
    - note:: The difference is small against the cell-to-cell variation within each genotype (maxima 66% and 88% wider than the minima), and was not significant in the smaller set of 6 and 8 cells that was also measured light-adapted.
- The authors take the wider dark-adapted receptive field of wild type to come from excitatory lateral feedback from lamina cells, pooling signals from neighbouring cartridges, which is lost when photoreceptors release no histamine. ^c31
    - kind:: interpretation
    - where:: Appendix 4, Overview and Conclusions
    - quote:: "Such excitatory lateral synaptic modulation, which is missing in the mutant, increases spatial sensitivity, broadening the photoreceptors’ receptive fields."
    - about:: [[visual interneuron responses]], [[graded transmission]], [[histamine]]
    - note:: Rests on the 10.9% difference of [[Juusola 2017#^c30]], and the authors ask for "an additional explanation" for it; a smaller rhabdomere (4.1%) may account for part ([[Juusola 2017#^c35]]).
- Histamine-free hdc JK910 photoreceptors cannot pass information to their targets, the lamina monopolar cells and the amacrine cells, and so cannot receive their light-driven feedback; such photoreceptors resolved two moving dots at least as well as wild type. ^c32
    - kind:: observation
    - where:: Results, "Eyesight beyond the motion blur-limit"
    - quote:: "Because *hdc**<sup>JK910</sup>* R1-R6s cannot transmit information to their post-synaptic targets"
    - quote:: "we found that *hdc**<sup>JK910</sup>* R1-R6s resolved the dots at least equally well as the wild-type"
    - about:: [[histamine]], [[photoreceptor response]], [[visual interneuron responses]]
    - note:: The first statement is cited to Dau 2016; the second is measured here. Together they say that the sharp response to dots is a property of the photoreceptor, not of the network.
- Each R1-R6 has its own output: for the same stimulus the waveform and frequency range differ from cell to cell, even for neighbouring cells recorded in one eye by one electrode, far more than a single cell differs from trial to trial. ^c33
    - kind:: observation
    - where:: Appendix 2, "Each R1-R6 receives different amounts of information from the network"
    - quote:: "in the *Drosophila* retina, R1-R6s show intercellular variability that is far greater than the observed small intracellular variability"
    - about:: [[photoreceptor response]], [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The cell's type (R1 to R6) was not known; the authors infer from the order of information rates that the best cells (about 850 bits/s) were probably R6, which have gap junctions to R7 and R8.
- R1 and R6 rhabdomeres have the largest cross-sections and R4 the smallest; R1 is 1.8433 ± 0.1294 µm across and R4 1.5691 ± 0.0915 µm (about 18% narrower, 25 ommatidia). ^c34
    - kind:: anatomy
    - where:: Appendix 5, Overview and "R1-R6 rhabdomere sizes differ"; Appendix 5—table 1
    - quote:: "R1 and R6 rhabdomere cross-sectional areas are always the largest and R4 rhabdomeres the smallest"
    - quote:: "d<sub>R1</sub> = 1.8433 ± 0.1294 µm, mean ± SD) is about 18% wider than that of R4 (d<sub>R4</sub> = 1.5691 ± 0.0915 µm, n = 25"
    - about:: [[photoreceptor types]], [[ommatidial optics]]
    - note:: Electron micrographs, Canton-S, 25 ommatidia of 10 flies at one retinal depth. The authors expect receptive field size to differ with rhabdomere size.
- The mean R1-R6 rhabdomere diameter of wild type is about 4.1% larger than that of hdc JK910 mutants; wild-type R1-R6 are about 100 µm tall. ^c35
    - kind:: anatomy
    - where:: Appendix 5, Overview; Appendix 7
    - quote:: "only ~4.1% wider than in hdc<sup>JK910</sup> mutant eyes"
    - quote:: "with the average wild-type R1-R6 being ~100 µm tall"
    - about:: [[photoreceptor types]], [[ommatidial optics]]
- Two bright dots 6.8° apart, crossing one photoreceptor's receptive field at 205 or 409 degrees a second, gave two response peaks separated by a trough in the recordings, whereas the model that convolves the receptive field with the cell's impulse response did not resolve them at 409 degrees a second. ^c36
    - kind:: observation
    - where:: Results, "Eyesight beyond the motion blur-limit"; Figure 7B-D
    - quote:: "Remarkably in all these tests, the recordings showed distinctive responses to the two dots (Figure 7B), as two peaks separated by a trough."
    - quote:: "the model predictions failed to resolve the double-fast dots, instead blurring into one broad response in both adapting states"
    - about:: [[photoreceptor response]], [[ommatidial optics]], [[visual system model]]
    - note:: What this says against a simple account: a linear filter of the receptive field and the impulse response (the usual account of a photoreceptor as a low-pass element) is not enough here. 25 °C, dark and lit backgrounds.
- To resolve the dots as well as the cell does, the classic model's acceptance angle would have to be 3.70° or less, against the measured 5.73° of the narrowest cell. ^c37
    - kind:: model
    - where:: Figure 7F legend; Results, "Eyesight beyond the motion blur-limit"
    - quote:: "To resolve the two dots as well as a real R1-R6 does in light-adaptation, the model’s acceptance angle (∆ρ) would need to be ≤3.70<sup>o</sup>"
    - about:: [[ommatidial optics]], [[visual system model]]
- Single photoreceptors resolved dots 1.7 to 6.8° apart moving at 102 degrees a second; the authors take this to be finer than the 4.5° angle between ommatidia, at speeds between about 5 and 100 degrees a second. ^c38
    - kind:: observation
    - where:: Figure 9—figure supplement 1 legend; Results, "From microsaccades to hyperacuity"
    - quote:: "Individual outputs resolved the dots, which were less than the interommatidial angle (Δφ = 4.5<sup>o</sup>) apart (yellow box)"
    - about:: [[ommatidial optics]], [[photoreceptor response]]
    - note:: The model predicts that 3° dots resolve at 5 to 100 degrees a second and that slow movement (2.5 degrees a second or less) fuses them through adaptation; intracellular recordings in a few cells are said to corroborate this (Figure 9C and its supplement).
- In a flight simulator every tested fly followed rotating bar patterns down to about 1° wavelength, finer than the angle between ommatidia, with smaller responses for finer bars and no sign of aliasing. ^c39
    - kind:: observation
    - where:: Results, "Optomotor behavior confirms hyperacute vision"; Figure 10
    - quote:: "every tested fly responded down to ~1<sup>o</sup> panoramic bar resolution"
    - about:: [[ommatidial optics]], [[motion detection]]
    - note:: A behavioural result, kept for its number on acuity. Tethered flying flies, heads fixed; the wavelengths were 1.16°, 2.88° and 14.4°.
- Small retinal movements of 1 to 3.5° in both directions were seen in about half of the photoreceptors whose receptive fields were scanned more than once (8 of 18 wild type, 8 of 16 mutant), in a fly held fixed. ^c40
    - kind:: observation
    - where:: Appendix 4, "Slow Drosophila retina movements"
    - quote:: "displayed similar retinal movements in the range of 1–3.5<sup>o</sup>"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - note:: The authors judge these slower movements (seconds) to be driven by eye muscle and a limit on the accuracy of the receptive field measurement.
- The authors give R1-R6 a faster output than R7 and R8 because each integrates twice as many bumps (about 30,000 microvilli against about 15,000) and has, they think, a smaller membrane time constant. ^c41
    - kind:: interpretation
    - where:: Appendix 5, "Possible dynamics arising from connectivity and variable rhabdomere sizes"
    - quote:: "R1-R6 rhabdomeres integrate twice as many samples (quantum bumps) from the same stimulus and their membranes have likely smaller time constant"
    - about:: [[photoreceptor types]], [[photoreceptor response]], [[membrane time constant]]
    - note:: "likely", cited to Anderson and Laughlin 2000; no time constant is given.

## Leads

- Stochastic photoreceptor model and its parameters (bump waveform, latency and refractory distributions, the Hodgkin-Huxley membrane from Niven 2003 and Vahasoyrinki 2006): Song Z et al. 2012 (Current Biology; the article gives the address http://www.sciencedirect.com/science/article/pii/S0960982212006343), and Song and Juusola 2014; Juusola et al. 2015. The article gives no membrane time constant, resistance or capacitance.
- The resting potential of histamine-free hdc JK910 photoreceptors is about 5 mV above the wild-type dark level, from a tonic excitatory feedback from interneurons: Dau et al. 2016 (the article cites it for this).
- Interommatidial angle: an average of 4.5° (Götz 1964; Land 1997; Gonzalez-Bellido et al. 2011), varying from 3.4° to 9.0° and changing progressively from front to back; about 750 ommatidia in each eye (introduction), each with R1 to R8 "pointing to seven different directions"; R1 to R6 of six neighbouring ommatidia point to the same direction (neural superposition, Vigier 1907; Agi et al. 2014). Gonzalez-Bellido 2011 also measured 8.23 ± 0.54° acceptance angle in 11 cells.
- Acceptance angle from waveguide theory 3.8 to 5.0° (Stavenga 2003, as amended for a lens 16.5 µm across); Goetz 1964's early behavioural estimate of about 3.5° in bright light.
- Lamina wiring (Rivera-Alba et al. 2011; Meinertzhagen and O'Neil 1991): same-cartridge feedback synapses from L2 to R1 and R2 and from L4 to R5; all R1-R6 receive feedback from L4 of neighbouring cartridges; amacrine cell to R1, R2, R4 and R5; R6 alone makes gap junctions with R7 or R8 (Shaw 1984; Shaw et al. 1989). Photoreceptors R1 to R6 feed L1 to L3 and the amacrine cells (Appendix 2 and 5).
- Colour: R1 to R6 express Rh1, R7 express Rh3 or Rh4 (UV), and R6 can pass UV or green signals to and from R7/R8 through gap junctions; Wardill et al. 2012 (the information that R6 gets from R8, about 200 bits/s).
- Signal-to-noise gain of the postsynaptic lamina cell by pooling six R1-R6: a factor of the square root of 6 (de Ruyter van Steveninck and Laughlin 1996; Zheng et al. 2006). Not tested here.
- Pupil mechanism: fully open to fully closed within 15 s (Franceschini and Kirschfeld 1976); depolarising feedback and the histamine mutant in Zheng et al. 2006 and Dau et al. 2016; photomechanical contraction by PIP2 cleavage (Hardie and Franze 2012: up to 275 nm movements of the corneal surface).
- LMC responses to point and wide-field light (Dubs et al. 1981; van Hateren 1992); LMCs "initiate the motion detection pathways" (Joesch et al. 2010). Nothing in the article on T4 or T5 or on LMC voltages.
- The supplementary files, not read: the data files of Figures 1 and 3 (xlsx), the figure supplements, and Appendix 9 and 10 (dark dots, flight simulator).

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.26117
- By Europe PMC's record: Microsaccadic sampling of moving image information provides &lt;i&gt;Drosophila&lt;/i&gt; hyperacute vision. *eLife*, 2017. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5584993.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5584993.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 64, of which displayed: 29
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 12
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 2
        -     ⋮
        -     �
        - maths that does not parse as LaTeX: 0
    - `elife-26117-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/26117/elife-26117-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 162 files, 86.0 MB. 146 are images (the article's figures among them).
- The other files: `elife-26117-fig1-data1.xlsx`, `elife-26117-fig1-data2.xlsx`, `elife-26117-fig1-data3.xlsx`, `elife-26117-fig1-data4.xlsx`, `elife-26117-fig3-data1.xlsx`, `elife-26117-fig3-data2.xlsx`, `elife-26117-fig3-data3.xlsx`, `elife-26117-fig3-data4.xlsx`, `elife-26117-video1-pmcvs_normal.mp4`, `elife-26117-video1.mp4`, `elife-26117-video2-pmcvs_normal.mp4`, `elife-26117-video2.mp4`, `elife-26117-video3-pmcvs_normal.mp4`, `elife-26117-video3.mp4`, `elife-26117-video4-pmcvs_normal.mp4`, `elife-26117-video4.mp4`.
