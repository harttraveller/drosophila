---
kind: source
key: giraldo-2018
title: "Sun Navigation Requires Compass Neurons in Drosophila"
authors: Giraldo YM, Leitch KJ, Ros IG, Warren TL, Weir PT, Dickinson MH
year: 2018
journal: Current Biology
doi: 10.1016/j.cub.2018.07.002
stage: partial
text: paper/PMC7301569.md
conditions: Female Drosophila melanogaster, 2 to 4 days old, tethered; flight simulator of green LEDs (525 nm) for behaviour, 21 °C two-photon imaging of E-PG terminals with blue-shifted LEDs (450 nm); stimulus contrast measured with a power sensor behind a 5° tube.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text read, the Methods "Flight arenas and stimulus presentation" in particular; from the publisher's XML. The article is about the central complex and the sun compass, and has almost nothing on the eye.
---
Tethered flying flies were shown a small bright spot as a simulated sun, and held it at arbitrary headings; calcium imaging of E-PG neurons and silencing of them with Kir2.1 followed. Almost none of it bears on the eye. Only the geometry and contrast of the stimulus, set against the size of an ommatidium, are written down.

## Conditions

- Animal: 2 to 4 day old female *Drosophila melanogaster*; behaviour in a wild-caught strain ("top banana", Seattle), imaging in flies heterozygous for UAS-tdTomato, UAS-GCaMP6f and SS00096.
- Reared at 25 °C on a 12 hour light, 12 hour dark cycle. Imaging saline held at 21 °C; the behavioural experiments' temperature is not stated.
- Behaviour: tethered, head glued to thorax, in a circular LED arena (Betlux LEDs, 525 nm); each pixel 2.8° with a 0.93° gap. Fly body angle 60°.
- Imaging: 216° of azimuth, about 2.25° a pixel, LEDs filtered from 470 nm to 450 nm peak.
- Contrast: a power sensor behind a tube of about 5° (to approximate an ommatidium) at the arena's centre; the stimulus was moved 45° in azimuth for the background.
- Numbers of animals: see the figure legends; not needed here.

## Claims

- The single lit pixel used as the sun in the behavioural experiments subtended at most about 2.4° at the fly's retina (2.8° at the plane of the pixel, the fly sitting about 30° below that plane), more than the sun's 0.5° and less than the interommatidial acceptance angle of about 5°. ^c01
    - kind:: observation
    - where:: STAR Methods, "Flight arenas and stimulus presentation"
    - quote:: "the simulated sun subtended a maximum angle of ~2.4° at the fly’s retina, which is larger than the sun’s angular diameter (~0.5°), but smaller than the interommatidial acceptance angle of ~5°"
    - about:: [[ommatidial optics]]
    - note:: The 2.4° is the stimulus geometry of the experiment, not a measurement of the eye. The acceptance angle of about 5° is taken from another source (see Leads), not measured here. Flies still held this sub-acceptance-angle spot at chosen headings in closed loop (behaviour, not a claim here).
- The Michelson contrast of the single-pixel sun stimulus, measured through a tube of about 5° to approximate an ommatidium's acceptance angle, was 0.99. ^c02
    - kind:: measurement
    - where:: STAR Methods, "Flight arenas and stimulus presentation"
    - quote:: "The Michelson contrast for all sun stimulus experiments was 0.99"
    - quote:: "to reduce reflections and approximate the acceptance angle of an ommatidium (~5°)"
    - about:: [[ommatidial optics]]
    - note:: A property of the display for the behavioural experiments, not of the fly. The second quote is from "We placed a small metal tube covered in black electrical tape over a power sensor (Thorlabs S170C, PM100D) to reduce reflections and approximate the acceptance angle of an ommatidium (~5°)".
- The dark vertical stripe used in the behavioural experiments had a Michelson contrast of 0.75 (Figure 1 data) and 0.74 (Figure 3 data). ^c03
    - kind:: measurement
    - where:: STAR Methods, "Flight arenas and stimulus presentation"
    - quote:: "stripe contrast was 0.75 and 0.74 for the data presented in Figure 1 and Figure 3 respectively"
    - about:: [[ommatidial optics]]
    - note:: A property of the display, not of the fly.
- In the imaging experiments the sun stimulus was a 3.6° by 3.6° spot (2 by 2 pixels) with a Michelson contrast of 0.92, shown at an inclination of 30°. ^c04
    - kind:: measurement
    - where:: STAR Methods, "Flight arenas and stimulus presentation"
    - quote:: "using a 3.6° x 3.6° spot (2 × 2 pixels) as our sun stimulus, with a Michelson contrast of 0.92"
    - quote:: "the sun stimulus was presented to the flies at an inclination of 30°"
    - about:: [[ommatidial optics]]
    - note:: A property of the display, not of the fly. The 3.6° spot is smaller than the acceptance angle of about 5° the article gives for an ommatidium.

## Leads

- The interommatidial acceptance angle of about 5°: Heisenberg M, Wolf R (1984). Vision in *Drosophila*: Genetics of Microbehavior (Springer-Verlag), cited as reference 51 for the figure. To be read there.
- Behaviour only, not on the matter: Fenk, Poehlmann and Straw (2014) on asymmetric visual motion processing, and Maimon, Straw and Dickinson (2010) on the gain of visual motion processing in flight (both named in the reference list), the latter perhaps bearing on motion detection and its gain.
- Supplementary: two videos (E-PG imaging), not given and not about the eye.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2018.07.002
- By Europe PMC's record: Sun Navigation Requires Compass Neurons in Drosophila. *Current biology : CB*, 2018. Open access: no.
- Directory: paper/
    - `PMC7301569.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC7301569.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 5 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "CONTACT FOR REAGENT AND RESOURCE SHARINGFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Michael Dickinson (flyman@caltech.edu)."

### Still wanted

- the supplementary files (3 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2018.07.002): the text is in
