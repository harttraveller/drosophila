---
kind: source
key: garner-2024
title: "Connectomic reconstruction predicts visual features used for navigation"
authors: Garner D, Kind E, Lai JYH, Nern A, Zhao A, Houghton L, Sancer G, Wolff T, Rubin GM, Wernet MF, Kim SS
year: 2024
journal: Nature
doi: 10.1038/s41586-024-07967-z
stage: partial
text: paper/PMC11446847.md
conditions: Adult female D. melanogaster brain, FAFB electron-microscopy volume (FlyWire v783), both optic lobes (the left lamina is partly detached); calcium imaging of ER neurons in 7 to 9 day old females, blue 450 nm stimuli, 2-photon, head-fixed; no recording from a photoreceptor or an optic-lobe cell.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (Main, Methods, figure legends of the main and extended data figures), from the publisher's XML. The supplementary files transcribed beside it were searched for photoreceptor, ommatidium, lamina and equator and say nothing on them.
---
A reconstruction of the anterior visual pathway of the fly (MeTu, TuBu and ER neurons, from the medulla to the central complex) from an electron-microscopy volume, with a count of every cell and a prediction of what visual feature each ER cell receives. It is a paper about the central brain. For the eye it gives a few anatomical facts: how medulla columns were taken to be ommatidia and where the equator is, what the medulla cells Dm2 and Mi15 take from which photoreceptors, and which photoreceptors reach MeTu cells. No voltage, time course or synaptic transfer of any photoreceptor or optic-lobe cell is measured or modelled.

## Conditions

- Animal: adult female *D. melanogaster*, the FAFB electron-microscopy volume, with FlyWire proofreading, material version 783. Strain and age of the imaged animal: not stated here.
- Both optic lobes were used; some analyses are restricted to the right hemisphere because the left had a partially detached lamina and some image misalignment.
- Medulla columns are identified by the Mi1 neuron, one to a column, and mapped to ommatidia by a microCT eye map of the fly (the source's reference 53, which by its title is Zhao et al., "Eye structure shapes neuron function in Drosophila motion vision", a preprint). The equator is found by counting photoreceptors in the lamina. The mapping rule is [[Garner 2024#^c05]].
- Connectivity: automatic synapse detection, cleft score of at least 50, autapses excluded; neurotransmitters are predictions from another study (Eckstein 2024), not measured.
- Calcium imaging: ER4d and ER2 neurons in the bulb, 11 flies, square stimuli of 18° by 18°, 1 s on and 1 s off, blue (peak 450 nm), screen at the fly's left. This tells nothing of the eye's cells, and no claim is taken from it.
- Percentages of "input" in the text are shares of a cell's input synapses in the medulla, as the figure legends say; the text prints no method for the 81% and 67%, which come from the cited study of photoreceptor targets (Kind 2021).

## Claims

- Every medulla column holds one Mi1 neuron, which runs through the whole depth of the medulla from layer M1 to layer M10. ^c01
    - kind:: anatomy
    - where:: Methods, "Medulla columns and layers"
    - quote:: "Mi1 neurons are present in each medulla column and span the entire distal–proximal axis of the medulla from layer M1 to layer M10"
    - about:: [[retinotopic map]]
    - note:: The authors use Mi1 as a stand-in for the column, so the number of Mi1 cells is their number of columns.
- The medulla has 782 Mi1 neurons on the left and 792 on the right in this brain. ^c02
    - kind:: anatomy
    - where:: Results, "Reconstruction of the AVP"
    - quote:: "all medulla-intrinsic Mi1 neurons in the medulla (782 on the left and 792 on the right"
    - about:: [[retinotopic map]], [[synapse count]]
    - note:: The legend of Extended Data Fig. 1 gives n = 796 for the right optic lobe ([[Garner 2024#^c03]]); the text does not say why the two differ.
- A render of all Mi1 neurons of the right optic lobe is given as n = 796. ^c03
    - kind:: anatomy
    - where:: Extended Data Fig. 1e, legend
    - quote:: "render of all Mi1 neurons of the right optic lobe (n = 796)"
    - about:: [[retinotopic map]], [[synapse count]]
    - note:: Differs from the 792 of the text for the same lobe ([[Garner 2024#^c02]]). The source does not explain it.
    - qualifies:: [[Garner 2024#^c02]]
- Medulla layers are marked on a column's distal-to-proximal axis by the synapses of Mi1, Mi4, L1, L2, L3, L5, Dm8 and T4 neurons in three example columns, with the column's ends at the 0.03 and 0.97 percentiles of Mi1 synapses; layer M1 runs from -3.9% to 5.5% of the column and layer M10 from 92.4% to 102.2%. ^c04
    - kind:: measurement
    - where:: Methods, "Medulla columns and layers"
    - quote:: "Medulla layers are based on the average synapse distribution of Mi1, Mi4, L1, L2, L3, L5, Dm8 and T4 neurons along the distal–proximal axis in three exemplar columns."
    - quote:: "The upper and lower boundary of each column is defined as the 0.03 and 0.97 percentile of synapses on the distal–proximal axis."
    - quote:: "Layer M1: [−3.9–5.5%]; layer M2: [5.5–17.1%]; layer M3: [17.1–30.8%]; layer M4: [30.8–34.0%]; layer M5: [34.0–43.2%]; layer M6: [43.2–50.1%]; layer M7: [50.1–63.1%]; layer M8: [63.1–75.4%]; layer M9: [75.4–92.4%]; layer M10: [92.4–102.2%]"
    - about:: [[retinotopic map]], [[visual interneuron responses]]
    - note:: Gives the depth of layers in a column, used here only to say which layer a synapse lies in. The source lists the layers of three cell types (L1, L2, L3, L5, Mi4, Mi1 and others) as the markers but gives no depth for each cell's synapses in the text.
- A medulla column was given a viewing direction by laying ommatidia (from a microCT eye map) and medulla columns on two separate hexagonal grids and aligning the grids on the equator so that the fewest points are left unmatched. ^c05
    - kind:: definition
    - where:: Methods, "Mapping medulla columns to ommatidia coordinates"
    - quote:: "We then mapped ommatidia and medulla columns to separate hexagonal grids. Finally, using the equator as a reference, we aligned these hexagonal grids by minimizing unmatched points, hence assigning each medulla column a viewing (or sampling) direction in the visual field."
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: This is a fit of one grid to the other, not a measurement of which ommatidium a column belongs to. The directions of the ommatidia come from the microCT study the source cites, and no number from it is given in this text.
- The equator of the eye is found in the lamina by counting photoreceptors per cartridge: equatorial columns have seven or eight, the others six. ^c06
    - kind:: anatomy
    - where:: Methods, "Mapping medulla columns to ommatidia coordinates"
    - quote:: "we counted the numbers of R1–R6 photoreceptors in the lamina to identify the equatorial medulla columns, which have seven or eight photoreceptors compared to six in non-equatorial columns (data not shown)"
    - about:: [[photoreceptor types]], [[retinotopic map]], [[ommatidial optics]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: "Data not shown" in the source. The sentence counts R1 to R6 and yet gives seven or eight; the source does not say which photoreceptor makes the seventh or eighth.
- The posterior-medial part of the medulla represents the frontal central visual field, because the connections from the lamina to the medulla cross over along the anterior-posterior axis. ^c07
    - kind:: anatomy
    - where:: Results, "MeTu4 subtypes transmit widefield inputs"
    - quote:: "mostly in the posterior–medial part of the medulla that represents the frontal central visual field (because of the crossover connections from the lamina to the medulla along the anterior–posterior axis"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Stated as a fact in a sentence about MeTu4b; no figure or measurement of the crossover is given. The crossover is the neural superposition pattern, taken from the cited literature.
- In the medulla, MeTu2 neurons lie in the dorsal half and their dendrites mainly tile the dorsal rim area (DRA), the part of the eye that processes skylight polarization. ^c08
    - kind:: anatomy
    - where:: Results, "MeTu2 subtypes process polarized light"
    - quote:: "They are clustered in the dorsal half of the medulla, with dendrites mainly tiling the dorsal rim area (DRA)"
    - about:: [[photoreceptor types]], [[retinotopic map]]
- MeTu2a neurons are postsynaptic to polarization-sensitive R7 photoreceptors only in the DRA, and to the local interneurons DmDRA1. ^c09
    - kind:: anatomy
    - where:: Results, "MeTu2 subtypes process polarized light"
    - quote:: "MeTu2a neurons are postsynaptic to polarization-sensitive R7 neurons only in the DRA and local interneurons DmDRA1"
    - about:: [[photoreceptor types]], [[visual interneuron responses]]
    - note:: The text adds that both are "potentially sensitive to light polarization as well", citing Kind 2021, not shown here.
- MeTu3b neurons receive direct inhibitory input from ultraviolet-sensitive R7 photoreceptors and indirect input from blue/green-sensitive R8 cells through Mi15. ^c10
    - kind:: anatomy
    - where:: Results, "MeTu3 neurons comprise three subtypes"; Extended Data Figs. 6 and 7
    - quote:: "They receive direct inhibitory input from ultraviolet (UV)-sensitive R7 photoreceptors and indirect input from blue/green-sensitive R8 cells"
    - quote:: "through Mi15"
    - about:: [[photoreceptor types]], [[sign of transmission]], [[histamine]]
    - note:: "Inhibitory" is the source's word; the sentence gives no evidence for the sign (no recording, and it names no receptor), though the transmitter of R7 and R8 is histamine. Read the reference given (Kind 2021) for the basis.
- MeTu3c neurons, whose dendrites lie in the ventral medulla over the equator, innervate the same layers (5, 6 and 7) as MeTu3b and receive the same direct and indirect photoreceptor inputs. ^c11
    - kind:: anatomy
    - where:: Results, "MeTu3 neurons comprise three subtypes"
    - quote:: "Dendritic processes innervate the same layers (5, 6 and 7) as MeTu3b and receive the same direct and indirect photoreceptor inputs"
    - about:: [[photoreceptor types]], [[retinotopic map]]
- Dm2, the main upstream input of MeTu1, receives its input predominantly from UV-sensitive pale photoreceptors, 81% of it. ^c12
    - kind:: anatomy
    - where:: Results, "Putative receptive fields of ER neurons"
    - quote:: "Dm2, the main upstream input of MeTu1, receives inputs predominantly from UV-sensitive pale photoreceptors"
    - quote:: "(81%)"
    - about:: [[photoreceptor types]], [[visual interneuron responses]]
    - note:: What the 81% is a share of (synapses or cells) is not said here; the figure is from the cited study. The authors use it to suggest that ER4d neurons could process UV stimuli, an inference not tested.
- Mi15, the main upstream input of MeTu3c, receives its input from green-sensitive yellow R8 photoreceptors, 67% of it. ^c13
    - kind:: anatomy
    - where:: Results, "Putative receptive fields of ER neurons"
    - quote:: "Mi15, the main upstream input of MeTu3c, receives input from green-sensitive yellow R8 photoreceptors"
    - quote:: "(67%)"
    - about:: [[photoreceptor types]], [[visual interneuron responses]]
    - note:: As [[Garner 2024#^c12]]: the base of the percentage is not said. This sits beside [[Garner 2024#^c10]], which has Mi15 carrying the blue/green R8 input to MeTu3b.
- MeTu1 neurons receive their strongest input from Dm2 neurons that cover the whole visual field; on average 36 Dm2 neurons make 311 synapses onto one MeTu1 neuron. ^c14
    - kind:: anatomy
    - where:: Results, "MeTu1 neurons form a homogeneous group"; Figure 2e,m,n
    - quote:: "MeTu1 neurons receive the strongest input from Dm2 neurons covering the entire visual field"
    - quote:: "on average, 36 Dm2 neurons make 311 synapses per MeTu1 neuron"
    - about:: [[synapse count]], [[visual interneuron responses]]
    - note:: A count of contacts of the kind a model turns into weights; the sign of the Dm2 contact is not given in the text.
- MeTu4a neurons, though they lie in the dorsal medulla, make no synapses with polarization-sensitive photoreceptors or with DRA neurons. ^c15
    - kind:: anatomy
    - where:: Results, "MeTu4 subtypes transmit widefield inputs"
    - quote:: "Despite their dorsal location, they form no synaptic connections with polarized light-sensitive photoreceptors or DRA neurons."
    - about:: [[photoreceptor types]], [[retinotopic map]]
- MeTu4 neurons take virtually no input from a columnar medulla cell type; their input is mostly from large interneurons that span many medulla columns (Sm neurons) and from cells that may carry motor information from the superior posterior slope to the medulla. ^c16
    - kind:: anatomy
    - where:: Results, "MeTu4 subtypes transmit widefield inputs"
    - quote:: "with virtually no input from a columnar medulla cell type. Instead, they receive input mostly from large interneurons that span many medulla columns (Sm neurons) and from others that potentially convey motor information from a neuropil called the superior posterior slope (SPS) to the medulla"
    - about:: [[visual interneuron responses]], [[retinotopic map]]
    - note:: The motor-information route is the authors' reading of the cells' origin ("potentially").
- The authors state that the lack of functional data for most optic-lobe cell types, including Sm neurons, limits what they can predict, so their predictions rest on MeTu dendritic fields and the known properties of the presynaptic cells. ^c17
    - kind:: interpretation
    - where:: Results, "Putative receptive fields of ER neurons"
    - quote:: "the lack of functional data for most optic lobe cell types, including Sm neurons, hinders extensive functional predictions"
    - about:: [[visual interneuron responses]]
    - note:: Evidence that the responses of the cells between the photoreceptors and MeTu are unmeasured, as the source sees it. Not a measurement of the fly.

## Leads

- Kind 2021, "Synaptic targets of photoreceptors specialized to detect color and skylight polarization in Drosophila", eLife 10:e71858: the source of the photoreceptor-to-Dm2, Mi15, DmDRA1 and MeTu inputs and of the 81% and 67% shares. Read it there for the sign and the evidence.
- Zhao et al., "Eye structure shapes neuron function in Drosophila motion vision", bioRxiv 10.1101/2022.12.14.520178 (2022): by its title the microCT eye map (the source's reference 53) used to give each column a direction. Not confirmed from the text; read it for the number of ommatidia, the interommatidial angles and where each looks.
- Takemura 2013, "A visual motion detection circuit suggested by Drosophila connectomics", Nature 500:175-181: cited for the medulla's layers and cells (Mi1, Mi4, L1, L2, L3, L5, T4).
- Matsliah et al. 2024, "Neuronal parts list and wiring diagram for a visual system", Nature; and Nern et al., "Connectome-driven neural inventory of a complete visual system", bioRxiv 10.1101/2024.04.16.589741 (2024): the optic lobe's cell types and their names in FlyWire and in the male optic lobe.
- Eckstein 2024, "Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster", Cell 187:2574-2594: the transmitter predictions used for signs in this paper.
- Weir et al. 2016, J Neurosci 36:5397-5404; Wernet et al. 2012, Curr Biol 22:12-20; Wernet et al. 2003, Cell 115:267-279: the dorsal rim area and polarization-sensitive R7 and R8.
- Supplementary Data 4 (the eye map, a csv file of every Mi1 neuron with its coordinates and its point in layer M6) is among the spreadsheet and csv files in `data/supplementary/` (`41586_2024_7967_MOESM5_ESM.csv`, `41586_2024_7967_MOESM6_ESM.xlsx`, `41586_2024_7967_MOESM11_ESM.xlsx`, not told apart); none was read. It may hold the column-to-direction table.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07967-z
- By Europe PMC's record: Connectomic reconstruction predicts visual features used for navigation. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11446847.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11446847.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-024-07967-z.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07967-z.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 47 files, 176.2 MB. 36 are images (the article's figures among them).
- The other files: `41586_2024_7967_MOESM10_ESM.mp4`, `41586_2024_7967_MOESM11_ESM.xlsx`, `41586_2024_7967_MOESM1_ESM.pdf`, `41586_2024_7967_MOESM2_ESM.pdf`, `41586_2024_7967_MOESM3_ESM.pdf`, `41586_2024_7967_MOESM4_ESM.pdf`, `41586_2024_7967_MOESM5_ESM.csv`, `41586_2024_7967_MOESM6_ESM.xlsx`, `41586_2024_7967_MOESM7_ESM.pdf`, `41586_2024_7967_MOESM8_ESM.mp4`, `41586_2024_7967_MOESM9_ESM.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll raw data (FAFB) are available at FlyWire.ai (v.783) or Codex: FlyWire. Supplementary Data 2 and 3 provide neuron IDs. Supplementary Data 4 provides a microCT-based eye map. Because of the data size, the raw two-photon calcium imaging data will be available upon request. Source data for Fig. 5 are provided with this paper. Code availabilityAnalysis code can be downloaded from 10.5281/zenodo.13228138 (ref. 73)."
- 10.5281/zenodo.13228138: Zenodo record 13228138: fetched into `data/zenodo-13228138/`: 1 files, 63 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7967_MOESM1_ESM.pdf` → `41586_2024_7967_MOESM1_ESM.md` beside it: 6,268 characters from 3 pages.
- `data/supplementary/41586_2024_7967_MOESM2_ESM.pdf` → `41586_2024_7967_MOESM2_ESM.md` beside it: 7,654 characters from 3 pages.
- `data/supplementary/41586_2024_7967_MOESM3_ESM.pdf` → `41586_2024_7967_MOESM3_ESM.md` beside it: 296,780 characters from 441 pages; pages with almost no text: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 1.
- `data/supplementary/41586_2024_7967_MOESM4_ESM.pdf` → `41586_2024_7967_MOESM4_ESM.md` beside it: 15,836 characters from 15 pages.
- `data/supplementary/41586_2024_7967_MOESM7_ESM.pdf` → `41586_2024_7967_MOESM7_ESM.md` beside it: 22,977 characters from 2 pages.
