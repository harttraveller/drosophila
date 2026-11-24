---
kind: source
key: freifeld-2013
title: "GABAergic lateral interactions tune the early stages of visual processing in Drosophila"
authors: Freifeld L, Clark DA, Schnitzer MJ, Horowitz MA, Clandinin TR
year: 2013
journal: Neuron
doi: 10.1016/j.neuron.2013.04.024
stage: partial
text: paper/PMC3694283.md
conditions: Drosophila melanogaster (sex, age and temperature not stated in the text); in vivo two-photon imaging of the calcium indicator TN-XXL in the axon terminals of L2 cells (a calcium signal, not a voltage), light at 562 nm (40 nm band) shown on a screen in front of one eye; a dorsal and medial region of the eye; GABA receptors knocked down by RNAi or blocked with picrotoxin and CGP54626.
read: 2026-11-24, for the eye's first synapse: what a graded cell releases at rest and how its working point is set; the whole text (Summary, Introduction, Results, Discussion, Experimental Procedures) and the nine figure legends, from the publisher's XML. The figures and the supplementary file were not seen.
---
The calcium signal of L2 axon terminals, one of the lamina cells that receive the photoreceptors' output, was imaged while a flat screen showed circles, annuli, bars, flashes and gratings, with and without GABA-receptor manipulations. Responses are read as the sign of the cell's voltage change. A two-input model was fitted to the time courses.

The article gives no resting potential, no release in the dark, no relation between presynaptic voltage and release and no light-level adaptation in numbers; it is about the spatial and temporal shape of L2's response and where its surround comes from.

## Conditions

- Animal: *Drosophila melanogaster*. Sex, age and temperature: not stated. Strain: not stated beyond the Gal4 and UAS lines. Drivers: `21D-Gal4` (for L2) and `Rh1-Gal4` (for R1-R6) with `UAS-TN-XXL`; RNAi against GABA<sub>A</sub> and GABA<sub>B</sub> receptors.
- Preparation: in vivo, a fly in front of a screen, two-photon imaging (Leica TSC SP5 II), frame rate 10.6 Hz, no more than 2 hours per fly.
- What is measured is the ratio of a FRET calcium indicator in the axon terminals of L2, not membrane voltage. The article reads a fall as a hyperpolarisation and a rise as a depolarisation.
- Light: a digital projector, through a 40 nm band-pass filter centred at 562 nm. Most stimuli were shown on a background of "intermediate illumination"; its level is not given in the text.
- The measurements "focused on a particular dorsal and medial region of the eye".
- Drugs: picrotoxin 125 μM and CGP54626 50 μM. Numbers of cells and flies are in the figures, which were not seen.
- Response strength: the mean response amplitude to increments and decrements, with a negative sign for a cell that hyperpolarised to light (Supplemental Experimental Procedures, not seen): [[Freifeld 2013#^c01]].

## Claims

- Response strength is defined as the mean response amplitude to light increments and decrements, signed negative for a cell that hyperpolarised to light. ^c01
    - kind:: definition
    - where:: Results, "L2 responses to light are shaped by antagonistic lateral inputs"
    - quote:: "we defined a response strength metric as the mean response amplitude to light increments and decrements, and set the sign of this metric, by convention, to be negative for cells that hyperpolarized to light"
    - about:: [[visual interneuron responses]]
    - note:: The measure is of a calcium signal in the axon terminal, not of voltage.
- L2 axon terminals show a fall in calcium to light increments and a rise to light decrements. ^c02
    - kind:: observation
    - where:: Results, "L2 responses to light are shaped by antagonistic lateral inputs"
    - quote:: "L2 axon terminals displayed decreases and increases in intracellular Ca<sup>2+</sup> concentration in response to light increments and decrements, respectively"
    - about:: [[visual interneuron responses]], [[graded transmission]]
    - note:: The sentence cites earlier work for it. The calcium signal is taken as following voltage; no voltage is recorded.
- A bright bar moving across a dark background first hyperpolarised L2 when it reached the centre of the cell's receptive field, and then depolarised it as the bar moved away. ^c03
    - kind:: observation
    - where:: Results, "L2 responses to light are shaped by antagonistic lateral inputs"; Figure 1B
    - quote:: "As expected, L2 cells first hyperpolarized when the bar reached the RF center, causing a local light increment (Figure 1B), and then depolarized as the bar moved away, causing a local light decrement"
    - about:: [[visual interneuron responses]]
- A full-screen flash hyperpolarised L2 cells whose receptive-field centres lay under the stimulus and depolarised those at the edge of the screen, whose centres were not lit. ^c04
    - kind:: observation
    - where:: Results, "L2 responses to light are shaped by antagonistic lateral inputs"; Figures S1B to S1E
    - quote:: "L2 cells with RF centers directly under the stimulus hyperpolarized to light, while cells at the periphery of the screen, whose centers were not directly stimulated by light, depolarized"
    - about:: [[visual interneuron responses]]
    - note:: Individual cells varied in "polarity, shape, and kinetics" with their position.
- With part of the screen flashed, cells with receptive-field centres inside the flashed region hyperpolarised to brightening and depolarised to darkening, and cells with centres outside it responded with the opposite polarity. ^c05
    - kind:: observation
    - where:: Results, "L2 responses to light are shaped by antagonistic lateral inputs"; Figures 1C and 1D
    - quote:: "cells with RF centers inside the flash region hyperpolarized to brightening and depolarized to darkening, while cells with RF centers outside this region responded with opposite polarity"
    - about:: [[visual interneuron responses]]
- To 200 ms partial-field flashes, centre and surround responses of L2 were both biphasic and differed in amplitude more than in kinetics. ^c06
    - kind:: observation
    - where:: Results, "L2 responses to light are shaped by antagonistic lateral inputs"; Figure 1F
    - quote:: "Both response types were biphasic and largely differed in amplitude rather than kinetics"
    - about:: [[visual interneuron responses]]
    - note:: Shown to bear on timescales of motion detection; the contrast-frequency optimum of behaviour is given as 5 to 10 Hz, citing other work.
- Surround effects become stronger than centre effects about 5° from the centre of L2's receptive field and extend to more than 15°. ^c07
    - kind:: measurement
    - where:: Results, "The L2 RF has a narrow center, and an extended surround"; Figure 2
    - quote:: "We infer that surround effects become stronger than center effects approximately 5° away from the RF center, and extend radially to more than 15°"
    - about:: [[visual interneuron responses]], [[retinotopic map]]
    - note:: Inferred from circles and annuli on an intermediate background.
- The centre of L2's receptive field has a radius of 3° to 5°, and its surround peaks about 10° from the centre and persists to 15° or more. ^c08
    - kind:: measurement
    - where:: Discussion, "L2 cells have an antagonistic, anisotropic center-surround receptive field"
    - quote:: "The RF center has a radius of 3°–5°, while the surround peaks approximately 10° away from the center and persists as far as 15° or more away"
    - about:: [[visual interneuron responses]], [[ommatidial optics]]
- For light increments, L2 responses to large circles were about 50% smaller than responses to small circles. ^c09
    - kind:: measurement
    - where:: Results, "The L2 RF has a narrow center, and an extended surround"; Figures 2C and 2D
    - quote:: "For increments, amplitudes of responses to large circles were ~50% smaller than responses to small circles"
    - about:: [[visual interneuron responses]]
- For light decrements, L2 responses to large and small circles did not differ significantly in amplitude. ^c10
    - kind:: observation
    - where:: Results, "The L2 RF has a narrow center, and an extended surround"; Figures 2C and 2D
    - quote:: "while for decrements they were not statistically significantly different"
    - about:: [[visual interneuron responses]]
    - qualifies:: [[Freifeld 2013#^c09]]
- The response of L2 to combined centre and surround stimulation differs from the sum of its responses to each, most for contrast decrements: the receptive field is not linear in space. ^c11
    - kind:: observation
    - where:: Results, "The L2 RF has a narrow center, and an extended surround"; Figures 2G and 2H
    - quote:: "For many such combinations, linearly predicted responses significantly differed from measured responses, particularly for contrast decrements"
    - about:: [[visual interneuron responses]]
- With small circles L2's response amplitude changed little during the stimulus; with large circles it fell significantly. ^c12
    - kind:: observation
    - where:: Results, "Lateral antagonism links spatial structure to response kinetics"; Figures 3A to 3D
    - quote:: "For small circles, response amplitudes changed very little during stimulus presentation, while for large circles, significant decreases in amplitude were observed"
    - about:: [[visual interneuron responses]], [[sensory adaptation]]
    - note:: Stimuli lasted 3 s on an intermediate background. The fall is attributed to surround input, not to a change of the cell's own working point.
- All hyperpolarising responses of L2 decayed, whereas depolarising responses decayed only with surround stimulation. ^c13
    - kind:: observation
    - where:: Results, "Lateral antagonism links spatial structure to response kinetics"
    - quote:: "In contrast, all hyperpolarizing responses decayed."
    - quote:: "Accordingly, only depolarizations require surround inputs for transience."
    - about:: [[visual interneuron responses]], [[sensory adaptation]]
- To dark annuli with inner radii of 4° or 6°, L2 cells were first hyperpolarised and the hyperpolarisation then grew during the response. ^c14
    - kind:: observation
    - where:: Results, "Lateral antagonism links spatial structure to response kinetics"; Figure 3G
    - quote:: "responses to dark annuli with internal radii of 4° or 6° were initially hyperpolarizing"
    - quote:: "the extent of hyperpolarization increased during the response"
    - about:: [[visual interneuron responses]]
- L2's decay rate rises with surround stimulation, so its spatial and temporal response cannot be written as a spatial filter times a temporal filter. ^c15
    - kind:: interpretation
    - where:: Results, "Lateral antagonism links spatial structure to response kinetics"
    - quote:: "as we observed that decay rates increased with surround stimulation, the L2 RF must be spatiotemporally coupled"
    - about:: [[visual interneuron responses]], [[visual system model]]
- The authors' model of L2 sums two inputs of opposite sign: a primary input with a fast rising exponential and an antagonistic input with a slowly decaying exponential. ^c16
    - kind:: model
    - where:: Results, "A simple model captures L2's inseparable spatiotemporal RF"; Figure 4A
    - quote:: "a primary input associated with a fast rising exponential and an antagonistic input associated with a slowly decaying exponential"
    - about:: [[visual system model]], [[visual interneuron responses]]
    - note:: Values of the weights and time constants are in Tables S1 and S2, not seen.
- In the model each input has a circularly symmetric Gaussian profile over space, so responses to circles and annuli follow from a difference of Gaussians. ^c17
    - kind:: model
    - where:: Results, "A simple model captures L2's inseparable spatiotemporal RF"; Figure 4B
    - quote:: "predictions of both responses to circles and annuli were based on a difference of Gaussians spatial model structure"
    - about:: [[visual system model]]
- The model, fitted to six circle and four annulus responses, explained 98% of the variance. ^c18
    - kind:: model
    - where:: Results, "A simple model captures L2's inseparable spatiotemporal RF"; Figures 4D and 4E
    - quote:: "Overall, the fits to the six circles and four annuli responses explained 98% of the variance"
    - about:: [[visual system model]]
    - note:: Annuli with small inner radii (2° and 4°) needed a different weighting of inputs, and circle and annulus responses needed different parameters.
- In the fitted model the primary input behind responses to annuli was stronger and had a shorter time constant than the antagonistic input that suppressed responses to centre stimulation. ^c19
    - kind:: model
    - where:: Results, "A simple model captures L2's inseparable spatiotemporal RF"; Tables S1 and S2
    - quote:: "the primary surround input giving rise to responses to annuli was stronger, and had a shorter time constant, than the antagonistic input that suppressed responses to center stimulation"
    - about:: [[visual system model]]
    - note:: No time constant is given in the text.
- At spatial periods of 10° and 20°, L2 responses to gratings turned about the pitch axis were stronger than to gratings turned about the yaw axis, at a contrast frequency of 0.5 Hz. ^c20
    - kind:: measurement
    - where:: Results, "Lateral antagonism creates anisotropic acuity"; Figures 5B and 5C
    - quote:: "at short spatial periods (10° and 20°), responses to pitch rotations were stronger than responses to yaw rotations"
    - about:: [[visual interneuron responses]], [[ommatidial optics]]
- L2 responses to gratings were weak at a 5° period and strongest for periods around 40°. ^c21
    - kind:: measurement
    - where:: Results, "Lateral antagonism creates anisotropic acuity"; Figure 5C
    - quote:: "At a 5° spatial period, responses were weak, as expected from retinal optics and a RF center of approximately 5°"
    - quote:: "spatial periods around 40° drove the strongest responses"
    - about:: [[visual interneuron responses]], [[ommatidial optics]]
    - note:: The display covered slightly less than 60° in each direction, which may limit the large-period result.
- Knocking down both GABA receptor types in L2 alone left the spatial receptive field unchanged. ^c22
    - kind:: observation
    - where:: Results, "GABAergic inputs to R1-R6 photoreceptors provide surround signals in L2"; Figure S6B
    - quote:: "Knockdown of both GABARs in L2 cells had no effect on the spatial RF shape"
    - about:: [[GABA]], [[visual interneuron responses]]
- Knocking down both GABA receptor types in R1-R6 photoreceptors and L2 together enlarged the effective centre of L2's receptive field and weakened its surround responses. ^c23
    - kind:: observation
    - where:: Results, "GABAergic inputs to R1-R6 photoreceptors provide surround signals in L2"; Figures 6E, S6C, S6D
    - quote:: "knockdown of GABARs simultaneously in both R1–R6 photoreceptors and L2 cells, increased the effective size of the RF center and decreased the strength of surround responses"
    - about:: [[GABA]], [[photoreceptor response]], [[visual interneuron responses]]
    - note:: The knockdown was in both cell types, so the effect cannot be put on the photoreceptors alone; the article says so in its Discussion.
- Knocking down GABA<sub>A</sub> receptors alone or GABA<sub>B</sub> receptors alone did not change L2's receptive-field shape, so both are redundantly needed for the surround. ^c24
    - kind:: observation
    - where:: Results, "GABAergic inputs to R1-R6 photoreceptors provide surround signals in L2"; Figure S6E
    - quote:: "neither knockdown of GABA<sub>A</sub>Rs or GABA<sub>B</sub>Rs alone changed the RF shape"
    - about:: [[GABA]], [[visual interneuron responses]]
    - note:: "Redundantly" is the authors' reading.
- GABA input to the photoreceptors, the presynaptic partner of L2, shapes L2's surround. ^c25
    - kind:: interpretation
    - where:: Results, "GABAergic inputs to R1-R6 photoreceptors provide surround signals in L2"
    - quote:: "GABAergic input onto L2’s pre-synaptic partner, the photoreceptors, shapes the L2 RF surround"
    - about:: [[GABA]], [[photoreceptor response]], [[graded transmission]]
    - note:: Feedback onto the photoreceptor is inferred from the knockdown in photoreceptors and L2 together; no photoreceptor was recorded.
- Picrotoxin and CGP54626 applied together reduced the strength of L2's surround responses relative to its centre responses. ^c26
    - kind:: observation
    - where:: Results, "GABAergic inputs to R1-R6 photoreceptors provide surround signals in L2"; Figure 6F
    - quote:: "the normalized strength of surround responses with respect to center responses significantly decreased"
    - about:: [[GABA]], [[visual interneuron responses]]
    - note:: Picrotoxin 125 μM, CGP54626 50 μM; the effect is stronger than the RNAi knockdown.
- The GABA<sub>A</sub> receptor antagonist picrotoxin alone suppressed the surround as strongly as both antagonists together, and the GABA<sub>B</sub> receptor antagonist alone had no effect on the receptive-field shape. ^c27
    - kind:: observation
    - where:: Results, "GABAergic inputs to R1-R6 photoreceptors provide surround signals in L2"; Figures 6F, S6F
    - quote:: "application of the GABA<sub>A</sub>R antagonist alone was sufficient to suppress the RF surround as strongly as the two antagonists combined"
    - quote:: "application of the GABA<sub>B</sub>R antagonist alone had no effect on the spatial RF shape"
    - about:: [[GABA]], [[visual interneuron responses]]
- Surround responses were not eliminated even by blocking all GABAergic receptors, which the authors take to point to ephaptic or other synaptic mechanisms as well. ^c28
    - kind:: observation
    - where:: Discussion, "Distinct molecular mechanisms give rise to a similar early visual processing strategy in flies and vertebrates"
    - quote:: "even strong blockade of all GABAergic receptor activity did not completely eliminate the surround"
    - about:: [[GABA]], [[visual interneuron responses]]
    - note:: An earlier passage allows that the drugs may have had only partial access to the brain.
- GABA receptor antagonists enhanced L2's hyperpolarising responses to light increments and suppressed its depolarising responses to light decrements, for both a moving bright bar and a static dark bar. ^c29
    - kind:: observation
    - where:: Results, "GABAergic inputs are required for L2 to respond to contrast decrements"; Figure 7A
    - quote:: "Application of GABAR antagonists enhanced the hyperpolarizing responses to increments, and suppressed the depolarizing responses to decrements in both stimuli"
    - about:: [[GABA]], [[visual interneuron responses]], [[sign of transmission]]
    - bears-on:: [[Q032 where a graded cell rests|Q032]]
- With GABA receptor antagonists present, the hyperpolarising response to a static dark bar's removal was no longer sustained. ^c30
    - kind:: observation
    - where:: Results, "GABAergic inputs are required for L2 to respond to contrast decrements"; Figure 7A
    - quote:: "In contrast, the hyperpolarizing response was no longer sustained."
    - about:: [[GABA]], [[visual interneuron responses]], [[sensory adaptation]]
- Without GABAergic circuit input, L2's depolarising responses to decrements are nearly eliminated. ^c31
    - kind:: observation
    - where:: Discussion, "Lateral and feedback GABAergic circuitry tunes the L2 pathway for processing dark object motion"
    - quote:: "in the absence of GABAergic circuit inputs, depolarizing responses to decrements are nearly eliminated"
    - about:: [[GABA]], [[visual interneuron responses]], [[sign of transmission]]
    - bears-on:: [[Q032 where a graded cell rests|Q032]]
    - note:: Drug effect with picrotoxin and CGP54626; picrotoxin also blocks other chloride channels, such as some glutamate-gated ones, as the article notes.
- The GABAergic circuits are inferred to take a part in the OFF response of L2 beyond the histamine-gated chloride channel that carries the photoreceptor's output, by mediating responses to decrements and inhibiting those to increments. ^c32
    - kind:: interpretation
    - where:: Results, "GABAergic inputs are required for L2 to respond to contrast decrements"; Discussion
    - quote:: "GABAergic circuits must play an additional role in shaping L2 cell responses to light inputs, specifically mediating responses to light decrements while inhibiting increment responses"
    - about:: [[GABA]], [[histamine]], [[sign of transmission]], [[visual interneuron responses]]
    - bears-on:: [[Q032 where a graded cell rests|Q032]]
    - note:: The sign of the response to decrements is thus not set by histamine alone, in this account.
- With GABA receptor antagonists, L2's response to the darkening phase of a sinusoidal contrast change no longer followed the stimulus and saturated, while the hyperpolarising response to brightening became larger. ^c33
    - kind:: observation
    - where:: Results, "GABAergic circuits linearize responses to contrast"; Figures 8A to 8C
    - quote:: "the hyperpolarizing response to light increments became significantly larger, while the depolarizing response to decrements failed to track the darkening input and displayed saturation"
    - about:: [[GABA]], [[visual interneuron responses]], [[graded transmission]]
    - bears-on:: [[Q032 where a graded cell rests|Q032]]
- L2 is intrinsically non-linear in favour of hyperpolarisation to ON over depolarisation to OFF, and GABAergic regulation is what makes its calcium response near linear. ^c34
    - kind:: interpretation
    - where:: Discussion, "Lateral and feedback GABAergic circuitry tunes the L2 pathway for processing dark object motion"
    - quote:: "linearity requires regulatory inputs that counteract the otherwise non-linear responses of L2 that would intrinsically favor hyperpolarizing responses to light ON over depolarizing responses to light OFF"
    - about:: [[GABA]], [[visual interneuron responses]], [[graded transmission]]
    - bears-on:: [[Q032 where a graded cell rests|Q032]]
    - note:: Rests on the drug experiments and on the sinusoid linearity test; no resting level or transfer curve is measured.
- GABAergic inputs may allow the pooling of space by L2 to change with the ambient light level, a suggestion the article does not test. ^c35
    - kind:: interpretation
    - where:: Discussion, "Lateral GABAergic circuits give rise to the center-surround organization of the L2 RF"
    - quote:: "we speculate that one role of GABAergic inputs may be to allow dynamic modulation of spatial pooling as a function of the ambient light level"
    - about:: [[sensory adaptation]], [[GABA]], [[visual interneuron responses]]
    - note:: No light level was varied; the supporting statement about low light cites other work.
- The centrifugal cell C3 is proposed as a possible source of the surround input to photoreceptors, being the only cell both presynaptic to photoreceptors and GABAergic; the GABAergic centrifugal cell C2, presynaptic to L2, could also give these inputs. ^c36
    - kind:: interpretation
    - where:: Discussion, "Lateral GABAergic circuits give rise to the center-surround organization of the L2 RF"
    - quote:: "A possible surround input is the centrifugal cell, C3, the only cell that is both pre-synaptic to photoreceptors and GABAergic"
    - quote:: "the GABAergic centrifugal cell C2, which is presynaptic to L2, could provide these inputs"
    - about:: [[GABA]], [[photoreceptor response]], [[visual interneuron responses]]
    - note:: The identity of the cells is not tested; the anatomy is cited to other work.

## Leads

- Light depolarises Drosophila photoreceptors and hyperpolarises lamina monopolar cells through histamine-gated chloride channels: Hardie RC 1987 and Hardie RC 1989, as the article gives them (references in the article's list; titles not read here).
- Under bright light the lamina monopolar cells transiently hyperpolarise to increments, depolarise to decrements and have antagonistic centre-surrounds: Jarvilehto and Zettler 1973; Laughlin and Hardie 1978; Dubs 1982; Laughlin et al. 1987; Laughlin and Osorio 1989; van Hateren 1992, as given in the article.
- GABA-induced depolarisations in lamina monopolar cells: Hardie 1987. Receptors other than histamine-gated chloride channels in the OFF response: Laughlin and Osorio 1989; Weckstrom et al. 1989; Juusola et al. 1995.
- Extracellular potentials in the lamina cartridge as a cause of transient hyperpolarising responses: Weckstrom and Laughlin 2010.
- Calcium signals in L2 terminals reported as mostly to decrements (Reiff et al. 2010) and as responding to both increments and decrements (Clark et al. 2011): the article suggests the difference comes from where in the receptive field a cell was stimulated.
- Anatomy of the lamina, including the cells that feed the photoreceptors and L2: Meinertzhagen and O'Neil 1991; Rivera-Alba et al. 2011.
- Receptive-field widening at low light: Dubs et al. 1981; Dubs 1982.
- The supplementary file (Tables S1 and S2 with the fitted weights and time constants of the model; Figures S1 to S7; Supplemental Experimental Procedures) was not seen.

## Unattended fetch

Fetched: 2026-11-24, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.neuron.2013.04.024
- By Europe PMC's record: GABAergic lateral interactions tune the early stages of visual processing in Drosophila. *Neuron*, 2013. Open access: no.
- Directory: paper/
    - `PMC3694283.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC3694283.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 9 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2013.04.024): the text is in
