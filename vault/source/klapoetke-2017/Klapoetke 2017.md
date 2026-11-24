---
kind: source
key: klapoetke-2017
title: "Ultra-selective looming detection from radial motion opponency"
authors: Klapoetke NC, Nern A, Peek MY, Rogers EM, Breads P, Rubin GM, Reiser MB, Card GM
year: 2017
journal: Nature 551(7679)
doi: 10.1038/nature24626
stage: partial
text: paper/PMC7457385.md
conditions: Drosophila melanogaster, females; calcium imaging 2 to 5 days after eclosion at 21.8 °C, whole-cell recording 3 to 5 days at 25 °C; in vivo, tethered; two-photon GCaMP imaging of LPLC2 axons and LPi4-3 boutons, optogenetic activation (Chrimson) of T4/T5 or LPi4-3, whole-cell recording of the giant fibre. Light stimuli at 532 nm, 50% grey background, right eye only. Calcium signals, not voltages.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (abstract, results, methods, extended data legends); the supplementary tables not quoted (genotypes, anatomy and behaviour statistics); from the publisher's XML.
---
A study of the looming detector LPLC2, whose four dendritic arms lie in the four lobula plate layers where T4 and T5 end. What bears on the eye is how it reads T4/T5 (motion detectors for bright and dark edges) and the lobula plate intrinsic cell LPi4-3, measured through calcium imaging of LPLC2 and LPi4-3, with optogenetic activation of T4/T5 and LPi4-3. Nothing here measures photoreceptors, lamina or medulla cells; no T4/T5 recording is made.

## Conditions

- Animal: *Drosophila melanogaster*, females. Calcium imaging 2 to 5 days after eclosion, 21.8 °C, 55% humidity, 16 h light/8 h dark. Whole-cell recording 3 to 5 days, 25 °C, 50% humidity. Flies for optogenetics raised on 0.2 mM retinal food.
- Preparation: tethered, in vivo; legs cut or glued; head fixed so that the eye's equator was 55° ± 5° below the horizontal; cuticle removed over the optic lobe.
- Measure: GCaMP calcium fluorescence (ΔF/F), mostly of LPLC2 axons (population or single axons) and LPi4-3 boutons; not membrane voltage and not T4/T5 themselves. Whole-cell current clamp only of the giant fibre.
- Visual stimulus: cylindrical screen, 532 nm laser, right eye only, 180 Hz, 90° in azimuth and elevation; background held at 50% intensity (measured about 1.4, 212 and 378 nW/mm² at 0%, 50% and 100%). Edge speeds of 10 or 20°/s; LPi4-3: 1 Hz square-wave grating, 20° spatial period, inside a 50° square aperture, and edges at 20°/s.
- Optogenetics: 660 nm red LED through the objective, 3.85 or 8.77 μW over a 150 μm spot (only 3.85 μW for LPi4-3).
- Numbers: LPLC2 population N = 8 flies; single LPLC2 axons n = 10 neurons, N = 7 flies; LPi4-3 N = 7 flies (Extended Data N = 6); T4/T5 activation N = 6 flies; anatomy 110 LPLC2 cells from 20 brains.
- Limit of the method: calcium imaging does not measure inhibition directly; the authors say so.

## Claims

- T4 and T5 each come in four subtypes, each selective for motion in one of four cardinal directions, and each subtype ends in one of four distinct layers of the lobula plate. ^c01
    - kind:: anatomy
    - where:: Results, second paragraph
    - quote:: "directionally selective in one of four cardinal directions"
    - quote:: "correspondingly project axon terminals to one of four distinct layers in the lobula plate"
    - about:: [[motion detection]], [[retinotopic map]]
    - note:: Stated as known, with references; kept because the rest of the study rests on it.
- T4 cells encode the motion of bright edges and T5 cells the motion of dark edges. ^c02
    - kind:: anatomy
    - where:: Results, second paragraph
    - quote:: "directionally selective neurons encode the motion of bright (T4) and dark edges (T5)"
    - about:: [[motion detection]]
    - note:: Stated with references, not measured here.
- T4 and T5 terminals form a retinotopic map in the lobula plate in which each of four layers responds to a different cardinal direction of motion. ^c03
    - kind:: anatomy
    - where:: Abstract
    - quote:: "they each terminate in one of four retinotopic layers, such that each layer responds to motion in a different cardinal direction"
    - about:: [[motion detection]], [[retinotopic map]]
- In the lobula plate, lateral corresponds to frontal in the visual field and dorsal to upwards. ^c04
    - kind:: anatomy
    - where:: Figure 1 legend
    - quote:: "Lateral (L) in the LP corresponds to frontal in the visual field, dorsal (D) to upwards."
    - about:: [[retinotopic map]]
- The presynaptic terminals of T4 and T5 in the lobula plate lie mainly in four strata rich in the active-zone protein Brp. ^c05
    - kind:: anatomy
    - where:: Extended Data Figure 1 legend
    - quote:: "The presynaptic terminals of T4/T5 in the LP are mainly located in one of four Brp-rich strata."
    - about:: [[motion detection]]
- Red-light activation of T4/T5 cells expressing a light-gated channel produced an immediate calcium response in LPLC2 axons; control flies showed none. ^c06
    - kind:: observation
    - where:: Results; Extended Data Figure 2
    - quote:: "Red illumination elicited an immediate calcium response in LPLC2 axons, whereas control flies exhibited no red light calcium response"
    - about:: [[motion detection]]
    - note:: N = 6 flies. A calcium response in LPLC2 axons, not a recording of the synapse.
- T4/T5 are concluded to be directly upstream of LPLC2. ^c07
    - kind:: interpretation
    - where:: Results
    - quote:: "suggesting that T4/T5 are directly upstream of LPLC2"
    - about:: [[motion detection]]
- Each LPLC2 neuron has four dendritic fields, each in a different lobula plate layer, and the direction in which a field spreads furthest is the direction preferred by the T4 and T5 cells ending in that layer. ^c08
    - kind:: anatomy
    - where:: Results; Figure 1d to f
    - quote:: "the dendritic arbors of each LPLC2 neuron form four distinct fields, each of which occupies a different lobula plate layer"
    - quote:: "The direction of maximum outward dendritic spread in each layer is aligned with the directional preference of the T4 and T5 cells terminating in that layer"
    - about:: [[motion detection]], [[retinotopic map]]
    - note:: 110 cells from 20 brains; details of branching vary between cells.
- The four cardinal axes of the lobula plate, found by rotating a bar in 15° steps, lie at 45° to the horizontal. ^c09
    - kind:: measurement
    - where:: Methods, Directional tuning
    - quote:: "The measured cardinal axis directions (consistently at 45° offset from the horizontal)"
    - about:: [[motion detection]], [[retinotopic map]]
    - note:: Measured through LPLC2 single-axon calcium responses, not T4/T5 directly.
- LPLC2 did not respond to wide-field motion stimuli that drive the T4/T5 cells upstream of it. ^c10
    - kind:: observation
    - where:: Results; Figure 2f,g
    - quote:: "Surprisingly, LPLC2 did not respond to wide-field motion stimuli that drive the upstream T4/T5 neurons"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: LPLC2 population axon calcium, N = 8 flies. That T4/T5 are driven by these stimuli is taken from other work.
- LPLC2 responded more strongly to dark-edge than to bright-edge looming, from which T5 is concluded to be the main excitatory input. ^c11
    - kind:: interpretation
    - where:: Results, last paragraph before Methods
    - quote:: "LPLC2 respond more strongly to dark-edge looming as opposed to bright-edge looming"
    - quote:: "indicating that T5 cells are likely the major excitatory input"
    - about:: [[motion detection]]
- Expansion along two arms of the cross produced a response greater than the sum of the responses to the single arms. ^c12
    - kind:: observation
    - where:: Results; Figure 4c,d
    - quote:: "produced responses greater than the summed responses to motion along two individual arms"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: LPLC2 single-axon calcium, n = 10 neurons; the authors take it to mean nonlinear integration of dendritic inputs from different layers.
- Inward motion on the orthogonal axis reduced LPLC2's response to outward motion, and darkening did not. ^c13
    - kind:: observation
    - where:: Results; Figure 4c,d
    - quote:: "Inward motion, but not darkening, reduced LPLC2 responses when compared to outward motion alone"
    - about:: [[motion detection]], [[visual interneuron responses]]
- The reduction by inward motion is concluded to be direct inhibition of LPLC2 driven by non-preferred motion, not interference with the columnar excitatory input. ^c14
    - kind:: interpretation
    - where:: Results
    - quote:: "this reduction is unlikely to result from interference with the presynaptic columnar excitatory input, and rather demonstrates direct inhibition of LPLC2 driven by non-preferred motion"
    - about:: [[motion detection]], [[visual interneuron responses]]
- LPi4-3 responses were highly directionally selective for moving gratings; its preferred direction was 315° and its null direction 135°. ^c15
    - kind:: measurement
    - where:: Results; Methods, Directional tuning; Figure 5c
    - quote:: "LPi4-3 responses were highly directionally selective in response to moving gratings"
    - quote:: "along the measured preferred (315°) and null (135°) directions"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: Calcium in all visible boutons, N = 7 flies. Layers 3 and 4 could not be told apart in the imaging, so the signal may come from either.
- LPi4-3 responded to both dark and bright edge motion. ^c16
    - kind:: observation
    - where:: Results; Figure 5d
    - quote:: "LPi4-3 responded to both dark and bright edge motion"
    - about:: [[motion detection]], [[visual interneuron responses]]
- LPi4-3 direction selectivity is concluded to be inherited from both T4 and T5 cells in layer 4. ^c17
    - kind:: interpretation
    - where:: Results
    - quote:: "indicating that LPi4-3 direction selectivity is inherited from both T4 and T5 cells in layer 4"
    - about:: [[motion detection]]
- Different LPi4-3 boutons respond to front-to-back and to top-to-bottom edge motion. ^c18
    - kind:: observation
    - where:: Extended Data Figure 6 legend
    - quote:: "different LPi4-3 boutons respond to front-to-back (e) versus top-to-bottom (i) edge motion, indicating a difference in directional preference"
    - about:: [[motion detection]], [[visual interneuron responses]]
- Depolarising LPi4-3 with red light did not change LPLC2 looming responses but reduced its responses to weaker stimuli such as the expansion of a 10° one-direction bar. ^c19
    - kind:: observation
    - where:: Results; Figure 5f to i
    - quote:: "Neither red light alone nor LPi4-3 depolarization significantly altered LPLC2 looming responses"
    - quote:: "LPi4-3 depolarization significantly reduced responses to weaker visual stimuli such as expansion of a 10° unidirectional bar"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: n = 10 neurons, N = 7 flies; lowest light power (3.85 μW).
- LPi4-3 is concluded to give directionally selective inhibition onto LPLC2. ^c20
    - kind:: interpretation
    - where:: Results
    - quote:: "we conclude that LPi4-3, and presumably other LPi types, provides directionally selective inhibition onto LPLC2 to sharpen looming selectivity"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: The inhibition is inferred from the fall in LPLC2 calcium; no transmitter or receptor is shown here.
- LPi cells spread over the lobula plate much more widely than T4/T5 cells. ^c21
    - kind:: anatomy
    - where:: Extended Data Figure 9 legend
    - quote:: "Note the much larger spread of LPi cells compared to T4/T5 cells."
    - about:: [[motion detection]], [[retinotopic map]]
    - note:: From images of single labelled cells; no size is given in the legend.
- The receptive field of a single LPLC2 neuron is at most 60° across, and neighbouring LPLC2 neurons' fields tile visual space with overlap. ^c22
    - kind:: measurement
    - where:: Results; Figure 3c; Extended Data Figure 4g,h
    - quote:: "determined 60° as the upper bound for an individual LPLC2’s receptive field size"
    - quote:: "LPLC2 responses also tile visual space with overlap"
    - about:: [[retinotopic map]], [[visual interneuron responses]]
    - note:: Mapped on a 5° grid with expanding disks; a property of LPLC2, the cell after T4/T5, not of a motion detector.

## Leads

- Directionally selective T4/T5, preferred directions spread over a broad (about 90°) range: ref. 11 of the article (not given in full in the transcription's list here; read there).
- LPi cells integrate T4/T5 input in one lobula plate layer and give inhibitory output to the adjacent layer, which encodes the opposite direction: ref. 21 (as numbered in the article).
- Wide-field motion drives T4/T5: refs 11 and 20 (as numbered in the article).
- T4 and T5 are essential for looming behavioural responses: ref. 17.
- Supplementary tables 1 to 3 (genotypes, anatomy specimens, behaviour statistics) were not quoted; nothing on photoreceptors, lamina or medulla cells is in this source.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature24626
- By Europe PMC's record: Ultra-selective looming detection from radial motion opponency. *Nature*, 2017. Open access: yes.
- Directory: paper/
    - `PMC7457385.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7457385.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 11, of which displayed: 4
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 36 files, 10.3 MB. 30 are images (the article's figures among them).
- The other files: `NIHMS912463-supplement-1.pdf`, `NIHMS912463-supplement-2.docx`, `NIHMS912463-supplement-912463_SuppTable1.pdf`, `NIHMS912463-supplement-912463_SuppTable2.pdf`, `NIHMS912463-supplement-912463_SuppTable3.pdf`, `NIHMS912463-supplement-912463_SuppVideo1.mov`.

### Data and code

- The article's own statement, as the file has it: "Data and code availabilityAll imaging data and analysis code are available upon reasonable request from the authors. Representative image stacks used for anatomical analyses are available from http://splitgal4.janelia.org/cgi-bin/splitgal4.cgi Data Availability StatementAll imaging data and analysis code are available upon reasonable request from the authors. Representative image stacks used for anatomical analyses are available from http://splitgal4.janelia.org/cgi-bin/splitgal4.cgi"
- http://splitgal4.janelia.org/cgi-bin/splitgal4.cgi: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS912463-supplement-1.pdf` → `NIHMS912463-supplement-1.md` beside it: 6,966 characters from 2 pages; 6 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 2 of 2, by a helper. The journal's reporting form. Six dilutions: all right as they stood; nothing changed.
- `data/supplementary/NIHMS912463-supplement-2.docx` → `NIHMS912463-supplement-2.md` beside it: 741 characters.
- `data/supplementary/NIHMS912463-supplement-912463_SuppTable1.pdf` → `NIHMS912463-supplement-912463_SuppTable1.md` beside it: 2,506 characters from 1 pages. Compared with the pages: 2026-11-18. The one page, by a helper: the table of genotypes rewritten, 12 rows, the PDF's text having given hyphens as 1 and spaces as 8. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/NIHMS912463-supplement-912463_SuppTable2.pdf` → `NIHMS912463-supplement-912463_SuppTable2.md` beside it: 37,895 characters from 1 pages.
- `data/supplementary/NIHMS912463-supplement-912463_SuppTable3.pdf` → `NIHMS912463-supplement-912463_SuppTable3.md` beside it: 17,845 characters from 1 pages.
