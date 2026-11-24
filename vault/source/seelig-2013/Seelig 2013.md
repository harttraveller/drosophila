---
kind: source
key: seelig-2013
title: "Feature detection and orientation tuning in the Drosophila central complex"
authors: Seelig JD, Jayaraman V
year: 2013
journal: Nature
doi: 10.1038/nature12601
stage: partial
text: paper/PMC3830704.md
conditions: Drosophila melanogaster, female, ages 2 days to 2 weeks by the line, head-fixed, in a curved LED arena; two-photon calcium imaging (GCaMP3, 5, 6f, 6s) of the dendrites of ring neurons in the lateral triangle; temperature not stated. A calcium signal, not a voltage.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text, the legends of the figures and of the extended data figures; from the publisher's XML. Almost all of it is about the central complex and is not on the matter; the claims are the few places where it gives a retinotopic map or a receptive field.
---
Two-photon calcium imaging of the dendritic knots (microglomeruli) of ring neurons of the central complex in the lateral triangle, while bright bars, dots and white noise are shown on an arena around a head-fixed fly. Receptive fields, retinotopy and orientation tuning are mapped. This is a study of a central-brain cell class, not of the eye or the optic lobe; it bears on the matter only through its map of where those cells look and through what a calcium signal does and does not show.

## Conditions

- Animal: *Drosophila melanogaster*, female; ages chosen by the strength of the reporter (2 to 5 days for pan-neuronal GCaMP6f, 1 to 2 weeks for c232-GAL4 with GCaMP6s). Strain otherwise as the lines named in the text. Temperature: not stated.
- Lines: R57C10-GAL4 (pan-neuronal), c232-GAL4 (R3/R4d ring neurons), EB1-GAL4 (R2 ring neurons).
- Preparation: head-fixed, a window cut in the head, muscle M16 cut; dark adapted 5 to 10 minutes. Front legs or all legs removed for receptive-field mapping.
- Imaging: two-photon, 6.7 Hz frame rate. The signal is the change in calcium indicator fluorescence (ΔF/F), which is slow compared with voltage and is read as a response of a dendritic knot (microglomerulus), not of a cell body.
- Stimulus: a curved LED display, 270° in azimuth and 120° in elevation for receptive fields, covered with a colour filter and a diffuser (low contrast). Bright stimuli on dark gave a better signal than dark on bright. Dots 7.5° by 7.5°, bars 7.5° or 15° wide, white-noise squares 11.25°.
- Numbers: receptive fields from 11 flies (pan-neuronal); R4d 8 flies, 159 receptive fields; R2 12 flies, 219 receptive fields (single-dot maps).

## Claims

- Most receptive fields of the responsive microglomeruli of the lateral triangle are centred in the ipsilateral half of the visual field. ^c01
    - kind:: observation
    - where:: Results, "Do LTr microglomeruli respond to visual input?"; Figure 1g to i
    - quote:: "a majority of RFs are centered in the ipsilateral visual hemifield"
    - about:: [[retinotopic map]], [[visual interneuron responses]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Ring-neuron dendrites in the central brain, not the optic lobe. Calcium imaging, with a bar moving across the display; the number of microglomeruli and the share ipsilateral are not given in the text.
- The positions of microglomeruli in the lateral triangle correlate with the centres of their receptive fields, at a coefficient of 0.27 with a standard deviation of 0.17 (p = 2.3 x 10^-17, 11 flies). ^c02
    - kind:: measurement
    - where:: Figure 1 legend, panel j
    - quote:: "(r = 0.27±0.17, p = 2.3·10<sup>−17</sup>, n = 11 flies)"
    - about:: [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Over 42 focal planes with 20 ± 5 microglomeruli each, against random arrangements. A weak map, not a precise one. Central brain, not the optic lobe.
- A principal-component analysis of the receptive-field centres gives a map whose axes lie almost parallel to the fly's visual field. ^c03
    - kind:: observation
    - where:: Results, "Do LTr microglomeruli respond to visual input?"; Figure 1k
    - quote:: "axes that are almost parallel to the fly’s visual field"
    - about:: [[retinotopic map]]
    - note:: The text says "suggests". Central brain, not the optic lobe.
- The retinotopic correlation of R4d microglomeruli and of R2 microglomeruli, measured with single dots, differs from the control distributions: p = 0.0283 for R4d (8 flies, 159 receptive fields) and p = 0.0069 for R2 (12 flies, 219). ^c04
    - kind:: measurement
    - where:: Extended Data Figure 7c legend
    - quote:: "with p = 0.0283 for R4d (n = 8 flies, 159 RFs), and p = 0.0069 for R2 (n = 12 flies, 219 RFs)"
    - about:: [[retinotopic map]]
    - note:: The coefficients themselves are in a table of the figure that is not in the transcription.
- In one set of 3000 shufflings the correlation between microglomerulus position and receptive-field centre is 0.39 in the data and about 0.0005 after shuffling. ^c05
    - kind:: measurement
    - where:: Extended Data Figure 1 legend
    - quote:: "(r = 0.39, p = 0)"
    - about:: [[retinotopic map]]
    - note:: The legend says "data in d" in the place where it means panel c, and does not say which flies or planes; the shuffled mean given there is (4.6 ± 0.076) x 10^-4. Not the same figure as r = 0.27 in the main text, which is a mean over planes.
- Receptive fields of R2 and R4d microglomeruli cover large parts of the visual field, densest near the midline of the ipsilateral field. ^c06
    - kind:: observation
    - where:: Results, "To understand whether different types of ring neurons…"; Extended Data Figure 3g, h
    - quote:: "RFs for R2 and R4d neurons cover large parts of the visual field, with highest density near the midline of the ipsilateral visual field"
    - about:: [[visual interneuron responses]], [[retinotopic map]]
    - note:: Ring neurons of the central complex; the size of one receptive field in degrees is not given in the text.
- The receptive fields of these ring neurons have both excitatory and inhibitory subfields. ^c07
    - kind:: observation
    - where:: Abstract; Results; Figure 2c
    - quote:: "Ring neuron receptive fields comprise both excitatory and inhibitory subfields"
    - about:: [[visual interneuron responses]]
    - note:: Found by reverse correlation of calcium responses to white noise. The inhibitory subfield is a reduction below the baseline fluorescence. Central brain, not the lamina or medulla.
- A calcium signal does not show inhibition directly: in the model of the responses, the negative part of the receptive field is set to zero. ^c08
    - kind:: model
    - where:: Methods, "Model for fitting responses of visual microglomeruli during behavior"
    - quote:: "Since the inhibitory responses could not be directly observed in our calcium signals, we set all negative values to zero."
    - about:: [[visual interneuron responses]]
    - note:: About the method, not the fly: the measurement is of calcium, which this indicator reports as an increase only.
- The calcium indicator rises faster than it falls, so the start of a response is better defined than its end. ^c09
    - kind:: observation
    - where:: Methods, "RF mapping"
    - quote:: "Due to the faster on-response than off-response of GCaMP the onset of the RF was better defined than the offset."
    - about:: [[visual interneuron responses]]
    - note:: About the indicator, not the fly. Rise and decay times of the indicator are fitted but their values are not given.
- The receptive-field centre is therefore defined from the onset of the calcium response, so that it does not depend on the indicator's kinetics. ^c10
    - kind:: definition
    - where:: Methods, "RF mapping"
    - quote:: "This procedure made the location of computed RF centers invariant to the kinetics of the calcium indicator."
    - about:: [[retinotopic map]]
    - note:: The centre is the weighted centroid of the responses to left and right moving bars, thresholded.
- The calcium signal of a microglomerulus is modelled as a receptive field, a difference of two Gaussians of one width, rectified at zero, convolved with a calcium response function and added to a constant. ^c11
    - kind:: model
    - where:: Methods, "Model for fitting responses of visual microglomeruli during behavior"
    - quote:: "The calcium signal *s* (ΔF/F) was then modeled as the convolution of the receptive field with the calcium response function"
    - quote:: "$$s\sim crf\otimes rf+bg.$$"
    - about:: [[visual interneuron responses]]
    - note:: The calcium response function is (1 - exp(-(t - t0)/t_on)) times exp(-(t - t0)/t_off), with the rise and decay times fitted; the values are not given. A model of a central-brain cell class, not of the eye.
- The fit of this model to the responses of R2 microglomeruli in 8 flies has a mean correlation of 0.72 with a standard deviation of 0.25. ^c12
    - kind:: measurement
    - where:: Extended Data Figure 9c legend
    - quote:: "Correlation coefficient (mean = 0.72 ± 0.25) between model (see Methods) and data for R2 microglomeruli recorded in n = 8 flies"
    - about:: [[visual interneuron responses]]
    - note:: Responses during walking experiments, for microglomeruli with one receptive field on one side. The legend for R4d (14 flies) gives 0.7 ± 0.25.
- Receptive fields reconstructed from white noise predict the responses to new bars of four orientations. ^c13
    - kind:: observation
    - where:: Results, "We next probed the fine structure…"; Figure 2d, e; Extended Data Figure 4a, b
    - quote:: "The predicted responses captured much of the temporal and spatial variation in the data"
    - about:: [[visual interneuron responses]]
    - note:: The prediction is the receptive field times the stimulus, summed over pixels and convolved with the calcium response function: a linear model with no other nonlinearity. No single number in the text.

## Leads

- Freifeld et al. 2013 (*Neuron* 78:1075 to 1089, "GABAergic lateral interactions tune the early stages of visual processing in Drosophila"): cited for how excitatory and inhibitory inputs may produce orientation tuning and direction selectivity; to be read there, for the optic lobe.
- Chiappe et al. 2010, *Curr Biol* 20:1470 to 1475, and Maimon et al. 2010, *Nat Neurosci* 13:393 to 399: that walking and flight change the gain of visual responses in the optic lobe, unlike here.
- Bahl et al. 2013, *Nat Neurosci* 16:730 to 738, "Object tracking in motion-blind flies": a position system independent of motion detection; to be read there.
- The supplementary document (videos 1 to 7) was given and has nothing on the matter.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature12601
- By Europe PMC's record: Feature detection and orientation tuning in the Drosophila central complex. *Nature*, 2013. Open access: yes.
- Directory: paper/
    - `PMC3830704.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC3830704.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 7, of which displayed: 7
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 19 files, 19.1 MB. 18 are images (the article's figures among them).
- The other files: `NIHMS518347-supplement-1.docx`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS518347-supplement-1.docx` → `NIHMS518347-supplement-1.md` beside it: 1,799 characters.
