---
kind: source
key: langen-2015
title: "The Developmental Rules of Neural Superposition in Drosophila"
authors: Langen M, Agi E, Altschuler DJ, Wu LF, Altschuler SJ, Hiesinger PR
year: 2015
journal: Cell
doi: 10.1016/j.cell.2015.05.055
stage: partial
text: paper/PMC4646663.md
conditions: Drosophila melanogaster pupae, 20 to 40 h after puparium formation, imaged live through the eye by two-photon microscopy (sex, temperature not stated in the main text); fixed pupal brains for cartridge spacing; a computational model of growth cone sorting. The adult wiring facts are background statements, not measured here.
read: 2026-11-20, for the eye, from light to the motion detectors; Introduction, Results, Discussion, figure legends and Experimental Procedures read; the Supplemental Experimental Procedures and supplementary figures not given; from the publisher's XML.
---
A developmental study of how the six outer photoreceptors (R1 to R6) of each ommatidium find the lamina cartridge that sees the same point in space. It images growth cones live in pupae and builds a model of three rules (scaffold, extension, stop). Almost all of it is development and is left out; what bears on the eye is the description of the adult wiring (neural superposition, cartridges, the equator) that the text sets out, and one distance.

## Conditions

- Animal: *Drosophila melanogaster* pupae, 20 to 40 h after puparium formation (APF). Sex, temperature and numbers of animals: not stated in the main text (58 growth cones were measured).
- Method: multiphoton time-lapse imaging through the eye of intact pupae; sparse labelling of photoreceptors with membrane-tagged CD4-tdGFP; fixed pupal brains with Chaoptin antibody for cartridge distances. The details are in the Supplemental Experimental Procedures, which were not given.
- Nothing about the voltage, release or response of any cell is measured. The claims below about adult wiring are statements the text makes as background, with citations to older anatomy, and are marked so in their notes.
- The model is of growth cone sorting, not of the eye's signals.

## Claims

- The compound eye of *Drosophila* has about 800 ommatidia. ^c01
    - kind:: anatomy
    - where:: Introduction
    - quote:: "which contains ~800 ommatidia"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - note:: Stated as background, not counted here. Elsewhere the text writes "800 cartridges".
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- Each ommatidium sends a bundle of eight photoreceptor axons into the brain. ^c02
    - kind:: anatomy
    - where:: Introduction
    - quote:: "Each ommatidium projects a bundle of eight photoreceptor (retinula or R cell) axons into the brain."
    - about:: [[photoreceptor types]]
    - note:: Stated as background.
- Six of the eight, R1 to R6, form the primary visual map in the lamina, the first optic neuropil. ^c03
    - kind:: anatomy
    - where:: Introduction
    - quote:: "Six of these photoreceptors, R1–R6 (the focus of our current study) form the primary visual map in the lamina (first optic neuropil) of the fly brain"
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - note:: Stated as background. R7 and R8 are named only as deeper projections ("the deeper projections of R7/8 axons"), their targets are not described.
- Each point in visual space is captured by several photoreceptors, each in a different ommatidium, and their axons converge on one lamina cartridge. ^c04
    - kind:: anatomy
    - where:: Introduction; Figure 1B
    - quote:: "each point in visual space is captured by multiple photoreceptors, each in a different ommatidium, that converge upon the same synaptic unit (cartridge) in the brain"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - note:: Stated as background, with citations to Braitenberg 1967, Kirschfeld 1967 and Vigier 1907.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- Different photoreceptors of one ommatidium look at different points in space and project to neighbouring cartridges. ^c05
    - kind:: anatomy
    - where:: Introduction; Figure 1A
    - quote:: "different photoreceptors within the same ommatidium view different points in visual space and project to neighboring cartridges"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - note:: Stated as background. No angles or distances in degrees are given.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The six photoreceptors that end in one cartridge come from six different ommatidia and look at the same point in visual space. ^c06
    - kind:: anatomy
    - where:: Figure 1 legend, (B)
    - quote:: "The six R1–R6 photoreceptors from six different ommatidia that receive input from the same point in visual space connect to the same cartridge, in a pattern that is the reciprocal of that in (A)."
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- Which of an ommatidium's R1 to R6 goes to which of six cartridges is set out by the labels A to F, the six points in space that the axons of one bundle receive input from. ^c07
    - kind:: definition
    - where:: Introduction; Figure 1A to C
    - quote:: "The R1–R6 axons from one bundle that receive input from six different points in visual space are denoted A–F"
    - about:: [[retinotopic map]]
    - note:: The text gives no table of which subtype goes to which cartridge; it is in Figure 1, which is an image.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The pooling of terminals that view the same point into one cartridge is said to raise sensitivity without losing spatial resolution, compared with simpler, ancestral eye types. ^c08
    - kind:: interpretation
    - where:: Introduction
    - quote:: "increases sensitivity without loss of spatial resolution compared with simpler, ancestral eye types"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - note:: No number is given. Cited to Agi 2014, Braitenberg 1967, Kirschfeld 1967, Nilsson 1989.
- The six terminals in a cartridge carry the same input information and synapse with the same postsynaptic cells. ^c09
    - kind:: anatomy
    - where:: Introduction; Discussion, "Wiring Specificity as a Product of the Developmental Algorithm"
    - quote:: "the six axon terminals in a cartridge carry the same input information and synapse with the same postsynaptic target cells"
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - note:: Background, cited to Braitenberg 1967 and Trujillo-Cenóz 1965; not shown here. It is the basis for treating the six photoreceptors of a cartridge as one input.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The lamina neurons, the L-cells, are the prospective synaptic targets of R1 to R6. ^c10
    - kind:: anatomy
    - where:: Results, "The Stop Rule - Part 1"
    - quote:: "The main cells in the putative target region are the lamina neurons, or L-cells, which also are R1–R6’s prospective synaptic targets"
    - about:: [[visual interneuron responses]], [[photoreceptor types]]
    - note:: Which L cells (L1 to L5) are not stated.
- Within a cartridge the six terminals sit in a fixed order round the circumference, R1 next to R2, which is next to R3, and so on. ^c11
    - kind:: anatomy
    - where:: Introduction; Figure 1B, C
    - quote:: "R1 neighbors R2, which neighbors R3, etc., referred to as “rotational stereotypy”"
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - note:: Background. The text says this order is not needed for neural superposition, since the six carry the same information.
- The neural superposition wiring has six R-cell axon terminals in each ordinary ("canonical") cartridge, and about 800 cartridges, so 4800 terminals. ^c12
    - kind:: anatomy
    - where:: Introduction
    - quote:: "from 800 cartridges to 4800 (800 × 6 R1–R6) precise terminal positions"
    - quote:: "a “canonical” pattern of six R-cell axon terminals per cartridge"
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - note:: Background; a count of axon terminals, not of synapses.
- An equator, running from anterior to posterior, divides the compound eye and the wiring pattern in the lamina into dorsal and ventral halves. ^c13
    - kind:: anatomy
    - where:: Introduction; Figure 1C
    - quote:: "An equator from anterior to posterior divides the compound eye as well as the wiring pattern in the lamina into dorsal and ventral halves."
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The wiring patterns of the dorsal and ventral halves of the lamina are mirror images of each other about the equator axis. ^c14
    - kind:: anatomy
    - where:: Introduction; Figure 1C
    - quote:: "The wiring patterns in each half of the lamina are mirror-symmetric to one another with respect to the equator axis"
    - about:: [[retinotopic map]]
    - note:: A consequence for a map of which photoreceptor goes where: the rule differs by side of the equator. Not given as a table in the text.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- Six rows of cartridges at the equator are not ordinary: they hold seven or eight R1 to R6 terminals each, in set compositions. ^c15
    - kind:: anatomy
    - where:: Introduction; Figure 1C
    - quote:: "six rows of “non-canonical” cartridges exist at the equator that contain stereotypic compositions of seven or eight R1–R6-cell axon terminals"
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The three kinds of equator cartridge differ from the ordinary one by an extra R3 (7R), an extra R3 and R4 (8R type 1), and extra R2, R3, R4 and R5 with R1 and R6 missing (8R type 2). ^c16
    - kind:: anatomy
    - where:: Results, "Validation at the Equator"; Figure 7A
    - quote:: "an extra R3 (wiring-type ‘7R’; Fig. 7A), an extra R3 and an extra R4 (‘8R type 1’; Fig. 7A) and extra R2, R3, R4 and R5 with missing R1 and R6 cells (wiring-type ‘8R type 2’; Fig. 7A)"
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - note:: Each of the three rows is in the "three rows near the equator" on each side, six in all. How many photoreceptors of one ommatidium then go to which cartridge is not stated in the text.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The distance between the centres of adjacent target areas (cartridges) in the lamina plexus of the pupa is taken as 5.5 μm. ^c17
    - kind:: definition
    - where:: Results, "The Stop Rule - Part 1"; Figure 5C
    - quote:: "We defined the distance between centers of adjacent target areas as D=1 (5.5 μm; Fig. 5C; Fig. S3)."
    - about:: [[retinotopic map]]
    - note:: Of the developing lamina at 20 to 40 h APF, not the adult; it is the unit of the model's lengths.
- The lamina is brought between the eye and the medulla in development, which is said to align eye and lamina with the shortest axons for transmitting graded potentials. ^c18
    - kind:: interpretation
    - where:: Results, "Intravital imaging reveals the morphogenesis of the lamina"
    - quote:: "This developmental process ensures a perfect alignment of eye and lamina with minimal axon length for the transmission of graded potentials."
    - about:: [[graded transmission]], [[retinotopic map]]
    - note:: The only mention of graded potentials; no cell or voltage is named. It says the photoreceptor axons to the lamina carry graded potentials, without evidence.

## Leads

- Calliphora single-axon tracing: of about 1200 traced axons none ended in a wrong cartridge in the main lamina, and 17 errors were found at the equator. Horridge GA, Meinertzhagen IA (1970) Proc R Soc B 175:69-82; Meinertzhagen IA (1972) Brain Res 41:39-49. Blowfly, not Drosophila.
- Which photoreceptor goes to which cartridge, in the geometry of the optics: Kirschfeld K (1967) Exp Brain Res 3:248-270; Braitenberg V (1967) Exp Brain Res 3:271-298.
- Same input and same targets of the six terminals: Trujillo-Cenóz O (1965) J Ultrastruct Res 13:1-33.
- The three kinds of equator cartridge and their rotational patterns: Horridge and Meinertzhagen (1970), above.
- Review of the evolution and development of neural superposition: Agi E, Langen M, Altschuler S, Wu L, Zimmermann T, Hiesinger PR (2014) J Neurogenet 1-44.
- The Supplemental Experimental Procedures, supplementary figures (S1 to S6) and movies were not given; Figure S1 holds cartridge distances in fixed preparations.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cell.2015.05.055
- By Europe PMC's record: The Developmental Rules of Neural Superposition in Drosophila. *Cell*, 2015. Open access: no.
- Directory: paper/
    - `PMC4646663.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC4646663.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 9 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Still wanted

- the supplementary files (16 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2015.05.055): the text is in
