---
kind: source
key: hoeller-2026
title: "The organization of visual pathways in the Drosophila brain"
authors: Hoeller J, Zhao A, Nern A, Rogers EM, Romani S, Reiser MB
year: 2026
journal: Cell 189:5552-5570
doi: 10.1016/j.cell.2026.08.014
stage: partial
text: paper/the-organization-of-visual-pathways-in-the-drosophila-brain.md, data/supplemental-figures/supplemental-figures.md
conditions: Connectome analysis, no recording. Male CNS connectome (male-cns:v1.0), right optic lobe, with the FlyWire female brain (v783b, left optic lobe) for one repeat. Eight visual-input cell types seeded a network model of information flow; its predictions were compared with published recordings (Table S2, not opened).
read: 2026-11-20, for the eye, from light to the motion detectors; the main text, the STAR Methods and the legends of the supplemental figures; the supplementary tables and the galleries not opened. From a PDF, numbers looked at on the page (the ON/OFF count, the correlations 0.96 and 0.84, and the five inputs per column).
---
A connectome study, not a physiological one. Signals are propagated from the visual inputs (L1, L2, L3, R7, R8, R7d, R8d, HB eyelet) through the male fly's synaptic graph with a one-parameter model, to give each cell type a layer, a mixture of visual-input channels, a predicted ON or OFF preference and an anatomical receptive field. It says almost nothing about voltages, time courses or graded release; what bears on the eye is the map of columns, the synapse counts, the sign rule and how well a connectome-only model predicted known ON/OFF preferences and receptive-field sizes.

## Conditions

- Animal: *Drosophila melanogaster*, male (male CNS, one fly; neuPrint male-cns:v1.0). A second repeat on the FlyWire female brain (flywire-fafb:v783b), left optic lobe. Strain, age, temperature: not stated in the parts read.
- Data: the cell-typed graph only (neuPrint `type=NotNull`), with no synapse-count threshold but with lamina synapses excluded; R1-R6 excluded.
- Inputs of the model: L1, L2, L3, R7, R8, R7d, R8d and the HB eyelet, each active at step 0.
- Weights: input-normalised synapse counts; neurotransmitters from the consensus predictions in neuPrint.
- Missing R7 and R8 cells were filled in with synthetic cells and connections (see the claims).
- Checked against: published recordings of ON/OFF selectivity (54 cell types) and receptive-field size, compiled in Table S2 (not opened).
- No animals were recorded; the numbers of animals: not applicable.

## Claims

- All visual inputs of the right optic lobe except the HB eyelet are assigned to one of 892 medulla columns, typically five to a column: L1, L2, L3, R7 and R8. ^c01
    - kind:: anatomy
    - where:: Figure 1B legend
    - quote:: "All visual inputs except HB eyelet are assigned to one of 892 columns, typically five per column (L1, L2, L3, R7, and R8)."
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The count is of medulla columns in the right optic lobe of one male. The lamina is not used (see c07).
- In the dorsal rim columns the inner photoreceptors are R7d and R8d in place of R7 and R8. ^c02
    - kind:: anatomy
    - where:: Figure 1B legend
    - quote:: "Dorsal rim columns (black outline) contain R7d and R8d instead of R7 and R8."
    - about:: [[photoreceptor types]], [[retinotopic map]]
- The facets of the compound eye form an approximate hexagonal grid, which is taken to map with near one-to-one precision onto columnar regions of the medulla. ^c03
    - kind:: model
    - where:: STAR Methods, "Columns and hexagonal coordinates"
    - quote:: "the facets on the compound eye form an approximate hexagonal grid, which has been mapped with near one-to-one precision to columnar ROIs in the medulla"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Stated as the basis of the coordinates, with references to earlier work (11, 27 in the article), not shown here. No angles between facets and no visual-field extent are given.
- L3, R7 and R8 neurons were given hexagonal coordinates by the medulla column that holds the largest number of their synapses. ^c04
    - kind:: model
    - where:: STAR Methods, "Columns and hexagonal coordinates"
    - quote:: "we assigned L3, R7 and R8 neurons to hexagonal coordinates (hex1\_id, hex2\_id) based on the medulla column ROI containing the largest number of synapses"
    - about:: [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Columnar types assigned earlier were L1, L2, L5, Mi1, Mi4, Mi9, Tm1, Tm2, Tm9, Tm20, C3, T1 and T4.
- Columnar neurons make more synapses near the equator of the eye, but the input-normalised counts are more even across columns. ^c05
    - kind:: observation
    - where:: STAR Methods, "Converting the fly connectome into a network"
    - quote:: "more synapses are formed near the equator. However, the input-normalized synapse counts are more consistent across columns."
    - about:: [[synapse count]], [[retinotopic map]]
    - note:: The reason the authors give for normalising weights by a cell's total postsynapses. No numbers are given.
- Because of neural superposition the columnar sampling of visual space is assembled at the level of the lamina monopolar cells and not at the photoreceptors. ^c06
    - kind:: interpretation
    - where:: STAR Methods, "Information flow algorithm"
    - quote:: "meaning that the columnar sampling of visual space is assembled at the level of the lamina monopolar cells, not the photoreceptors"
    - about:: [[retinotopic map]], [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The authors' reason for seeding from L1 to L3 and not from R1-R6; the convergence itself is taken from earlier work (see Leads).
- Large parts of both laminae, and with them many R1-R6 photoreceptors, are missing in the electron-microscopy dataset, and all lamina connectivity was left out of the analysis as less reliable. ^c07
    - kind:: observation
    - where:: STAR Methods, "Information flow algorithm"
    - quote:: "large parts of both laminae, and as a result many R1-6 photoreceptors, are missing in the EM dataset"
    - quote:: "we exclude all lamina connectivity data from our analysis as it is less reliable"
    - about:: [[photoreceptor types]], [[synapse count]]
    - note:: The connectome therefore gives no R1-R6 synapse counts to L1-L3 here.
- Some R7 and R8 cells are missing or incompletely reconstructed; synthetic cells were added for 130 R7 and 113 R8 cells in the right optic lobe. ^c08
    - kind:: observation
    - where:: STAR Methods, "Filling in R7, R8 cells and their connectivity"
    - quote:: "we added synthetic fill-in cells for 130 R7 cells in the right optic lobe and 197 in the left optic lobe, and for 113 R8 cells in the right optic lobe and 180 in the left optic lobe"
    - about:: [[photoreceptor types]], [[synapse count]]
    - note:: Against 892 columns (c01). Our arithmetic: 130 of 892 is about 15% for R7 and 113 of 892 about 13% for R8, counting columns with the dorsal rim included.
- Where an R7 or R8 cell was filled in, its connections between R7 and R8 were set to fixed synapse counts: 12 for R7 to R8 and 32 for R8 to R7. ^c09
    - kind:: model
    - where:: STAR Methods, "Filling in R7, R8 cells and their connectivity"
    - quote:: "we used fixed values: 12 for R7-&gt;R8 and 32 for R8-&gt;R7, based on the distri­ bution"
    - about:: [[synapse count]], [[photoreceptor types]]
    - note:: Rounded medians over columns where both cells were reconstructed in the right optic lobe, as the text gives it. The quote is cut at a soft hyphen in the file.
- The other connections of a filled-in R7 or R8 were predicted by lasso regression from the synapse counts of the target cells in the column, with R-squared between 0.5 and 0.9 on held-out columns. ^c10
    - kind:: model
    - where:: STAR Methods, "Filling in R7, R8 cells and their connectivity"
    - quote:: "$R^2$ values between 0.5 and 0.9, depending on target/input cell type"
    - about:: [[synapse count]]
    - note:: About 500 reference columns, 80% for fitting and 20% for validation, `alpha=0.1`.
- Each connection's weight is its synapse count divided by the total postsynapses of the target cell. ^c11
    - kind:: model
    - where:: STAR Methods, "Converting the fly connectome into a network"
    - quote:: "we used input-normalized number of synaptic connections"
    - quote:: "divided by the total number of postsynapses"
    - about:: [[synapse count]], [[visual system model]]
- Activation passes along a connection with a probability that rises linearly with its weight and saturates at a weight of 0.1, chosen by testing on T4 neurons. ^c12
    - kind:: model
    - where:: STAR Methods, "Information flow algorithm"
    - quote:: "The value of 0.1 corresponds to the saturation of a simple threshold-linear function at 10% active total weighted input, which we chose by testing the algorithm on T4 neurons."
    - about:: [[visual system model]], [[motion detection]]
    - note:: The only free parameter. Not a membrane or release curve; no voltage is modelled.
- Across a broad range of thresholds the model puts T4 neurons in layer 2, that is two synaptic steps from the visual inputs. ^c13
    - kind:: model
    - where:: Results, "Establishing hierarchical structure in the optic lobe network"
    - quote:: "Across a broad range of thresholds, T4 neurons were assigned to layer 2"
    - about:: [[motion detection]], [[visual system model]]
    - note:: Used to calibrate the threshold, so it is not an independent check.
- Mi1 receives on average 20% of its input from L1, and stays in layer 1 for thresholds up to 0.2. ^c14
    - kind:: anatomy
    - where:: STAR Methods, "Information flow algorithm"
    - quote:: "Mi1 receives on average 20% of inputs from L1 and therefore remains pinned at layer 1 for threshold up to 0.2"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: Input-normalised, so 20% of Mi1's input synapses.
- Mi4 receives only weak direct visual input from R8, under 5% of its input on average. ^c15
    - kind:: anatomy
    - where:: STAR Methods, "Information flow algorithm"
    - quote:: "Mi4 only receives weak direct visual input from R8 (&lt;5%)"
    - about:: [[motion detection]], [[visual interneuron responses]]
- Individual Mi4 neurons have R8 input weights from 0.001 to 0.177, which place them in layer 2 or layer 1. ^c16
    - kind:: anatomy
    - where:: STAR Methods, "Information flow algorithm"
    - quote:: "Mi4 neurons have R8 input-normalized weights ranging from 0.001, yielding layer 2 assignments, to 0.177, yielding layer 1 assignments."
    - about:: [[visual interneuron responses]], [[synapse count]]
- In the layer-difference classification Mi4 is mostly lateral and feedback, unlike Mi1 and Mi9, although the three share similar shapes. ^c17
    - kind:: model
    - where:: Results, "Establishing hierarchical structure in the optic lobe network"
    - quote:: "Mi1, Mi4, and Mi9 share similar morphologies"
    - quote:: "Mi4 is mostly lateral and feedback"
    - about:: [[visual interneuron responses]], [[motion detection]]
    - note:: Mi1 and Mi9 are given as over 80% feedforward in the same sentence. Directedness is by layer difference in the model, not a measured signal direction.
- Mi9 is among the cell types predicted to be inhibitory, and it is almost purely feedforward. ^c18
    - kind:: model
    - where:: Results, "Establishing hierarchical structure in the optic lobe network"
    - quote:: "some inhibitory types (e.g., Mi9, Dm4, Tm5c, and LoVP91) are almost purely feedforward"
    - about:: [[visual interneuron responses]], [[sign of transmission]]
    - note:: The inhibitory label is the predicted transmitter's sign (GABA or glutamate), not a recorded effect.
- The analysis confirms the feedback role proposed for C2 neurons from their shape. ^c19
    - kind:: model
    - where:: Results, "Establishing hierarchical structure in the optic lobe network"
    - quote:: "our analysis confirms several morphology-based predictions (e.g., the feedback role of C2 neurons"
    - about:: [[visual interneuron responses]]
- There are about 7,000 T4 and T5 cells, described as excitatory motion-sensitive columnar neurons. ^c20
    - kind:: anatomy
    - where:: Results, "Establishing hierarchical structure in the optic lobe network"
    - quote:: "the large population of excitatory motion-sensitive columnar neurons (∼7k T4/T5 cells)"
    - about:: [[motion detection]]
    - note:: Both optic lobes or one is not said in this sentence.
- T4a neurons feed mainly the two pathway classes oc8 and oc9, which are the classes dominated by L1 and L2 input. ^c21
    - kind:: model
    - where:: Figure S5A legend; Results, "Linking visual inputs to optic lobe outputs"
    - quote:: "Example (right): T4a neurons participate mainly in oc8 and oc9."
    - about:: [[motion detection]], [[visual system model]]
    - note:: Quote from the supplemental figure legends (second text). The L1-L2 dominance of oc8-oc9 is in the main text: "oc8-9 (L1-L2) for contrast-associated inputs".
- Nearly all large and small lobula plate motion-sensitive neurons (LPTs, LPCs, LLPCs) fall in pathway class oc9. ^c22
    - kind:: model
    - where:: Results, "Linking visual inputs to optic lobe outputs"
    - quote:: "reside in oc9"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: Shows which cells receive from T4 and T5 only through the propagation, not a recorded connection.
- Taking the weights from L1 (ON) and L2 (OFF) alone, the model gives the right contrast preference for 45 of 54 cell types. ^c23
    - kind:: model
    - where:: Results, "Linking visual inputs to optic lobe outputs"; Figure 3D
    - quote:: "we correctly predict the contrast selectivity of 45 of 54 cell types"
    - quote:: "one-sided Fisher's exact test, $p = 3.9 \times 10^{-6}$"
    - about:: [[visual interneuron responses]], [[visual system model]]
    - note:: Checked against recordings listed in Table S2 (not opened). The prediction takes the larger of L1 and L2 effective weight; it uses no signs and no time course.
- Many of the nine mismatches involve L5, whose contribution to visual processing is called underexplored. ^c24
    - kind:: observation
    - where:: Results, "Linking visual inputs to optic lobe outputs"
    - quote:: "Many of the mismatches involve L5"
    - about:: [[visual interneuron responses]]
- Adding a negative sign for inhibitory neurons did not make the ON/OFF predictions more accurate than the unsigned ones. ^c25
    - kind:: model
    - where:: STAR Methods, "Visual input contribution and relative effective weight"
    - quote:: "The ON/OFF predictions from signed connectivity were about as accurate as those from the unsigned version."
    - about:: [[sign of transmission]], [[visual system model]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Evidence against a plain transmitter-sign rule (GABA and glutamate negative, acetylcholine positive) as a predictor of ON or OFF at this level; the authors also say nonlinearities may not carry inhibition like excitation.
- In the signed propagation L1 was given a positive sign although its predicted transmitter is glutamate, because L1 is treated as the ON input. ^c26
    - kind:: model
    - where:: STAR Methods, "Visual input contribution and relative effective weight"
    - quote:: "with the lamina monopolar cell L1 set to +1 even though its neurotransmitter is glutamate"
    - quote:: "only its direct downstream partners are ON-responsive because of the sign flip"
    - about:: [[sign of transmission]], [[glutamate]], [[visual interneuron responses]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The same sentence says L1 itself is OFF-responsive; the authors' account is that the sign of the glutamatergic L1 synapse inverts the response at its targets. Not measured here.
- The sign rule used in the signed version is GABA and glutamate minus one, acetylcholine plus one, any other or unknown transmitter plus one. ^c27
    - kind:: model
    - where:: STAR Methods, "Visual input contribution and relative effective weight"
    - quote:: "(GABA or glutamate: - 1; acetylcholine: +1; any other or unknown transmitter: +1)"
    - about:: [[sign of transmission]], [[histamine]]
    - note:: Histamine, the photoreceptor's transmitter, falls under "any other" here; no photoreceptor sign is discussed.
- Propagation is equivalent to the steady state of a linear model, but on a trimmed graph that keeps only edges from earlier to later layers, so it is not a linear model of the whole network. ^c28
    - kind:: model
    - where:: STAR Methods, "Effective weight"
    - quote:: "Propagation is formally equivalent to the steady state in a linear model"
    - about:: [[visual system model]]
    - note:: The authors suggest it emphasises the direct, possibly fast, feedforward part of processing. No timing is modelled.
- Of all synaptic connections starting from optic lobe neurons, 45% are feedforward, 43% lateral and 12% feedback; visual inputs make 97% feedforward connections. ^c29
    - kind:: model
    - where:: Results, "Establishing hierarchical structure in the optic lobe network"
    - quote:: "Across all synaptic connections starting from optic lobe neurons, 45% are feedforward, 43% lateral, and 12% feedback."
    - quote:: "visual inputs make connections that are 97% feedforward"
    - about:: [[visual system model]]
    - note:: By the layer difference of the model, with 0.5 layers as the cut.
- An anatomical receptive field is the column-by-column summed effective weight from the columnar visual inputs, fitted by a 2D Gaussian; its size is the area of the one-standard-deviation ellipse in units of hexagonal column areas. ^c30
    - kind:: model
    - where:: STAR Methods, "Anatomical receptive fields and ellipse size"
    - quote:: "The ARF size was computed as $\pi a b \sqrt{3}/2$, expressed in units of the hexagonal column area"
    - about:: [[retinotopic map]], [[visual system model]]
    - note:: Column units, not degrees: no conversion to visual angle is given in the parts read.
- Propagated receptive-field sizes correlate with measured sizes better (Pearson 0.96) than sizes from the direct synaptic inputs (0.84). ^c31
    - kind:: model
    - where:: Results, "Predicting ARFs in the optic lobe"; Figure 4E
    - quote:: "Propagated ARF sizes correlated more strongly with measured RF sizes than direct ARF sizes (Pearson correlation: 0.96 versus 0.84)."
    - about:: [[retinotopic map]], [[visual interneuron responses]]
    - note:: Centre-like measurements from published recordings (Table S2, not opened); the connectome-based fields omit lateral and feedback circuits and so centre-surround structure.
- The propagated fields only partly capture the measured receptive-field shape. ^c32
    - kind:: observation
    - where:: Results, "Predicting ARFs in the optic lobe"
    - quote:: "The propagated ARFs only partially captured the measured RF shape"
    - about:: [[visual interneuron responses]], [[retinotopic map]]
    - note:: Aspect ratio correlates less well than size (0.41 in the text).
- A recent large-scale optic lobe receptive-field dataset showed lower correspondence with the predicted sizes and a compressed range of measured sizes, which the authors attribute to differences in stimulus, method and receptive-field definition. ^c33
    - kind:: observation
    - where:: Results, "Predicting ARFs in the optic lobe"
    - quote:: "showed lower correspondence with ARF size and a compressed range of measured sizes"
    - about:: [[visual interneuron responses]]
    - note:: The agreement of c31 is for the other studies; this dataset was set apart.
- In early layers of the optic lobe most anatomical receptive fields span fewer than ten columns. ^c34
    - kind:: model
    - where:: Results, "Predicting ARFs in the optic lobe"
    - quote:: "In early hierarchical layers, most ARFs typically spanned fewer than ten columns."
    - about:: [[retinotopic map]], [[visual interneuron responses]]
- Anatomical receptive-field size correlates best, in absolute value, with the number of neurons of the cell type, with more neurons meaning smaller fields. ^c35
    - kind:: model
    - where:: Results, "Predicting ARFs in the optic lobe"
    - quote:: "ARF size correlated best, in absolute value, with the number of neurons per cell type"
    - about:: [[retinotopic map]]
- In the medulla the visual field is covered nearly uniformly, about 20% per sector, in a five-sector division. ^c36
    - kind:: model
    - where:: Results, central-brain visual space; Figure 6B
    - quote:: "In the medulla, coverage is nearly uniform (∼20% per sector)."
    - about:: [[retinotopic map]]
    - note:: Sectors are dorsal, ventral, anterior, posterior and central.
- Layer assignments hold when the threshold is changed or weak connections are dropped. ^c37
    - kind:: model
    - where:: Results, "Linking visual inputs to optic lobe outputs"
    - quote:: "Starting instead from synthetic R1-R6 photoreceptors in place of L1-L3 shifted many neurons by approximately one layer"
    - about:: [[visual system model]]
    - note:: Spearman correlations with the baseline were 0.99, 0.97 and 0.98 for the threshold and synapse-cut changes and 0.94 for the R1-R6 start, in the text.
- On the FlyWire female brain the ON/OFF prediction was right for 45 of 53 cell types, where the male gave 45 of 54. ^c38
    - kind:: model
    - where:: Figure S14A legend
    - quote:: "Prediction accuracy of male CNS: 45/54 and of FlyWire: 45/53 (Mi15 has 0 effective weight from L1 and L2)."
    - about:: [[visual interneuron responses]], [[visual system model]]
    - note:: Quote from the supplemental figure legends (second text).
- The optic lobe dataset has about 53% average connection completion, with about 97% of presynaptic outputs and about 55% of postsynaptic inputs assigned to named neurons. ^c39
    - kind:: observation
    - where:: STAR Methods, "Connectomic data selection"
    - quote:: "the optic lobe visual-system dataset has ∼53% average connection completion, with ∼97% of presynaptic outputs and ∼55% of postsyn­ aptic inputs assigned to named neurons"
    - about:: [[synapse count]], [[visual system model]]
    - note:: Reported for the optic lobe study the authors build on; it bounds how complete the synapse counts are.

## Leads

- Reference 13 in the article, Currier, Pang and Clandinin 2023, Genetics 224:iyad064, "Visual processing in the fly, from photoreceptors to behavior": a review; neural superposition (13, 28, 29 in the article).
- References 30 to 36, among them Tuthill et al. 2013, Neuron 79:128-140: L1 and L2 as the ON and OFF contrast pathways. Reference 37: L3 and luminance level. References 38 to 40 (Salcedo et al. 1999; Sharkey et al. 2020, Sci Rep 10:18242): spectral properties of R7 and R8. References 41, 42: R7d and R8d and polarised UV.
- References 46 and 45: T4 two synapses downstream of L1 and L3.
- References 59 (Gruntman, Romani and Reiser 2019, eLife 8:e50706) and 72 (Gruntman, Romani and Reiser 2018, Nat Neurosci 21:250-257): OFF-pathway directional selectivity by fast excitation and delayed inhibition; also used as measured receptive-field data.
- Reference 27 (Zhao et al. 2025, Nature 646:135-142), "Eye structure shapes neuron function in Drosophila motion vision": the map of eye to medulla columns; likely the place for angles between facets.
- References 74 (Kind et al. 2021, eLife) and 114 (Meinertzhagen and O'Neil 1991, J Comp Neurol 305:232-263): photoreceptor targets and the lamina's synaptic organisation.
- Reference 58: the large-scale optic lobe receptive-field dataset set apart in c33.
- Reference 23 (Lappalainen et al. 2024, Nature 634): a connectome-constrained network predicting activity in the fly visual system; a model of the same matter.
- Not opened: Table S2 (the recordings the predictions were tested against, `data/table-s2.xlsx`), Table S1 (per-type layers and directedness, including Mi1, Mi4, Mi9, Tm and Dm types), Data S1 (a page per visual projection neuron, with its anatomical receptive field), and Figures S3, S5 to S7 as pictures.

## Files

Fetched: 2026-11-16

### Paper

- Link: https://doi.org/10.1016/j.cell.2026.08.014
- Directory: paper/
- The transcription was made with the standard pipeline (the PDF has a text layer). Where a line of the PDF ended on a dash, the converter dropped the dash ("20–30 Hz" came out as "2030 Hz"); 25 of these were put back from the PDF's own text (as a hyphen, which is how the converter writes every dash): eight number ranges, three DOIs, one range of figure panels and thirteen hyphenated terms. Seven joined words that could not be settled were left ("nearinteger", "fieldpotential", "colorblind", "visualpathway", "neuronrendering", "Singlecell", "ofmass").
- Corrected on 2026-11-17 from pictures of the pages: the maths. The text this journal's PDFs carry gives the maths font wrongly (a point as a colon, a comma as a semicolon, a slash as an equals sign, a root sign after its argument), and the transcription had copied it: "p = 4:4× 10- 55" for p = 4.4 × 10^-55, "πab 3 =2" for πab√3/2, "SSres=SStot" for SS_res/SS_tot. 62 places were corrected (p-values and effect sizes in the text and legends, the powers of ten, and the formulas of the Methods) and written as maths. A marker at the head of the Methods says so.
- The PDF is the article and its STAR Methods (30 pages). Figures S1 to S14 are not in it.

### Repo

- Link: https://github.com/reiserlab/visualpathways
- Commit: 23f6ac131529b5f56894c6eeb9b88b17894fc00d (2026-08-28)
- Directory: repo/visualpathways/ (2.7 GB)
- Besides the analysis code (`src/`, `params/`) it holds the paper's results: `results/tables/`, `results/html_figures/` (the interactive figures), `gallery_vpn/` and `gallery_vcbn/` (one page per cell type), and `pdfversion/` (`gallery_vpn.pdf`, 352 pages, one per visual projection neuron type; `gallery_vcbn_1.pdf` to `gallery_vcbn_5.pdf`, 5,527 pages together, one per visual central-brain type). These are the repository's copies of Data S1 and Data S2 to S6: the journal's files (in `data/`) have the same number of pages plus a cover page each. The bytes differ, and the pages were not compared one by one.
- The repository has a `CLAUDE.md` of its own. It is the authors' and is not an instruction to anyone here.

### Data

#### Supplemental

- Link: https://doi.org/10.1016/j.cell.2026.08.014 (the article page)
- Directory: data/ (described here as the paper describes them; the files have not been opened)
    - `table-s1.xlsx`: Table S1, the per-cell-type assignments for the optic lobe.
    - `table-s2.xlsx`: Table S2, the survey of published physiological recordings the predictions are tested against.
    - `table-s3.xlsx`: Table S3, the central-brain cell types and which are counted as visual.
    - `data-s1.pdf`: Data S1, a page per visual projection neuron type (353 pages with the cover).
    - `data-s2.pdf` to `data-s6.pdf`: Data S2 to S6, a page per visual central-brain type (5,532 pages with the covers).
    - `article-plus-supplemental-information.pdf`: the journal's `mmc11.pdf`, the article followed by the supplemental information (50 pages; pages 31 to 50 are Figures S1 to S14 with their legends).
    - `supplemental-figures/supplemental-figures.pdf`: pages 31 to 50 of that file, cut out here, with a transcription beside it (standard pipeline; six dashes restored; every number and every line of the PDF's text is in it). The legends of all 14 figures are text; the figures are pictures.
- Fetched by the user in a browser, 2026-11-16 and 2026-11-17: the journal's site refuses a fetch that is not from one (HTTP 403), and the article is not in PMC.

#### From the MaleCNS release bucket

- Link: https://storage.googleapis.com/flyem-male-cns/auxiliary-data/retinotopy-tbars/ (the paper's "Interactive Neuroglancer view of ARF-center-annotated VCBN presynapses" reads from here)
- Directory: data/retinotopy-tbars/ (`retinotopy_tbar_olr-2026-06-26.feather`, 106.5 MB, and the scene file `retinotopy-tbars.json`; fetched 2026-11-17, sizes as the bucket lists them). The folder `retinotopy_tbar_olr-2026-06-26.precomputed/` beside them, the same points in the viewer's format, was not fetched.

#### Preprint

- Link: https://doi.org/10.64898/2025.12.22.696097 (bioRxiv, two versions, 2025-12-25 and 2025-12-26, CC BY)
- Not fetched: it is the text before the journal's revision, and bioRxiv also refuses a fetch that is not from a browser (HTTP 429).

#### Existing datasets the paper used

- Male CNS connectome (neuPrint, male-cns:v1.0, v0.9 where indicated): https://neuprint.janelia.org/
- FlyWire female brain connectome (flywire-fafb:v783b): https://codex.flywire.ai/?dataset=fafb
- Physiological receptive-field data and analysis code of Currier and Clandinin (a source of its own in the index, Currier 2025): https://doi.org/10.5061/dryad.pg4f4qs1j

#### Online only

- Interactive figures: https://reiserlab.github.io/visualpathways/results/html_figures/
- Visual projection neuron gallery: https://reiserlab.github.io/visualpathways/gallery_vpn/
- Visual central brain neuron gallery: https://reiserlab.github.io/visualpathways/gallery_vcbn/
- Neuroglancer view of the presynapses with receptive-field centres: `gs://flyem-male-cns/auxiliary-data/retinotopy-tbars/retinotopy-tbars.json`

### Tables, compared later (2026-11-17)

- The key resources table was compared with the page, cell by cell, by a helper agent (edits checked: only table rows changed). Rows and columns match; nine web addresses that wrap on the page had spaces in them, among them three with commit hashes, which were read character by character, and one accented name was joined.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/article-plus-supplemental-information.pdf` → `article-plus-supplemental-information.md` beside it: 195,907 characters from 50 pages; pages with almost no text: 32, 34, 36, 38, 39, 42, 46, 48; 5 places to settle against the page. Compared with the pages: 2026-11-18. In part: pages 3, 5, 6, 11, 21, 22, 24, 25, 27 to 30, 40 and 45 of 50, by a helper: every place the checker listed. Corrected: decimal points the text gave as colons (w = 0.1, p = 3.9 × 10⁻⁶, 7.9 × 10⁻¹⁹, 0.0039, 4.4 × 10⁻⁵⁵, N = 3.2 and 4.1, δ = −0.50), fourteen powers of ten, the symbols and four inline formulas of the Methods. Not compared: the other pages. Two names in the references keep a stray accent. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/data-s1.pdf` → `data-s1.md` beside it: 157,221 characters from 353 pages.
- `data/data-s2.pdf` → `data-s2.md` beside it: 928,881 characters from 1106 pages.
- `data/data-s3.pdf` → `data-s3.md` beside it: 924,489 characters from 1106 pages.
- `data/data-s4.pdf` → `data-s4.md` beside it: 916,422 characters from 1107 pages.
- `data/data-s5.pdf` → `data-s5.md` beside it: 914,424 characters from 1106 pages.
- `data/data-s6.pdf` → `data-s6.md` beside it: 925,000 characters from 1107 pages.
