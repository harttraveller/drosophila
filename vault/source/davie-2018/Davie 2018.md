---
kind: source
key: davie-2018
title: "A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain"
authors: Davie K, Janssens J, Koldere D, De Waegeneer M, Pech U, Kreft Ł, Aibar S, Makhzami S, Christiaens V, Bravo González-Blas C, Poovathingal S, Hulselmans G, Spanier KI, Moerman T, Vanspauwen B, Geurs S, Voet T, Lammertyn J, Thienpont B, Liu S, Konstantinides N, Fiers M, Verstreken P, Aerts S
year: 2018
journal: Cell 174
doi: 10.1016/j.cell.2018.05.057
stage: partial
text: paper/PMC6086935.md
conditions: Adult Drosophila melanogaster brains, strains DGRP-551 and w1118, both sexes pooled (20 females and 20 males per dissociation), ages 0 to 50 days, raised at 25 °C; dissociated whole brains, single-cell RNA sequencing (10x Chromium), 56,902 cells kept after stringent filtering; clusters called from marker genes.
read: 2026-11-20, for which cells carry which receptors; Results (the cell-type annotation, subclustering, SCENIC and ageing sections), the figure legends, Discussion and STAR Methods read; the supplementary files mmc1 and mmc6 looked at for the matter and hold nothing on it; Tables S2 and S3 (spreadsheets) not opened; from the publisher's XML.
---
A single-cell RNA-sequencing atlas of the whole adult fly brain, in 87 clusters, annotated to known cell types from marker genes. It is not a study of receptors: its text names one receptor gene (the histamine receptor *ort*) and uses the vesicular transporters and synthesis genes *VAChT*, *VGlut*, *Gad1*, *Vmat*, *SerT*, *Tdc2*, *Tbh* and *ple* to say which transmitter a cluster makes. The per-cluster gene tables that would hold receptor expression are in Table S3 and in the web tool SCope, not in the text.

## Conditions

- Animal: *Drosophila melanogaster*, two lab strains, DGRP-551 (about 29,000 cells) and w1118 (about 28,000 cells); both sexes, pooled in each dissociation (20 females and 20 males per 40 brains); ages 0, 1, 3, 6, 9, 15, 30 and 50 days, pooled in the atlas.
- Raised at 25 °C on a 12 h/12 h cycle.
- Whole brains dissociated by enzymes (dispase and collagenase I), 10x Genomics Chromium droplets (v2 kit), 26 runs; 56,902 cells kept by stringent filtering (the "57K" dataset) and 157,390 by lenient filtering. The 57K set is the one analysed.
- Median 53,553 reads per cell, saturation 81.5%; 12,436 protein-coding genes detected over all cells.
- A cluster is a group of cells found by Seurat clustering; its identity is given by marker genes and by a regression on published bulk transcriptomes. Cell types are named as in the light-microscopy and driver-line literature (Mi1, T1, Dm8, Kenyon cells); the text gives no match to electron-microscopy names.
- Expression is of mRNA counts per cell (UMIs), not of protein, and nothing was recorded from a living cell.

## Claims

- Of the 56,902 cells kept, 24,802 (43.6%) are called cholinergic by *VAChT*, 13,296 (23.4%) glutamatergic by *VGlut* and 6,177 (10.8%) GABAergic by *Gad1*. ^c01
    - kind:: measurement
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"
    - quote:: "We find 24,802 cells (43.6%) that are cholinergic (*VAChT*), 13,296 (23.4%) glutamatergic (*VGlut*), and 6,177 (10.8%) GABAergic neurons (*Gad1*)."
    - about:: [[acetylcholine]], [[glutamate]], [[GABA]]
    - note:: Fractions of all cells of the 57K set, glia included. The text does not say whether a cell can carry more than one marker, nor how many cells carry none. The fractions are of cells, not of synapses.
- A cluster is given a transmitter by comparing the markers found for it with published marker genes of known cell types; the figure legend names *VAChT* for cholinergic, *VGlut* for glutamatergic and *Gad1* for GABAergic cells. ^c02
    - kind:: definition
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; Figure S1 legend
    - quote:: "In the first approach, we compared the identified markers for each cell cluster with previously published marker genes for known cell types."
    - quote:: "VAChT indicating cholinergic neurons in blue, VGlut indicating glutamatergic neurons in green and Gad1 indicating GABAergic neurons in red"
    - about:: [[acetylcholine]], [[glutamate]], [[GABA]]
    - note:: The transmitter is read from the transporter and synthesis transcripts, with no threshold stated in the text.
- Monoaminergic neurons all express *Vmat* and are divided into serotonergic (*SerT*), octopaminergic/tyraminergic (*Tdc2*) and dopaminergic (*ple*) neurons. ^c03
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; Figure 1B
    - quote:: "A smaller subset of monoaminergic neurons all express the vesicular transporter-encoding gene *Vmat* and can be further subdivided into serotonergic (*SerT*), octopaminergic/tyraminergic (*Tdc2*), and dopaminergic (*ple*) neurons (Figure 1B)."
    - about:: [[dopamine]], [[serotonin]], [[octopamine]]
- Cells that express *Tdc2* split into two subclusters: octopaminergic neurons, which are *Tbh* positive, and tyraminergic neurons, which are *Tbh* negative. ^c04
    - kind:: observation
    - where:: Results, "Identification of Rare Cell Types by Targeted Cell Sorting and Subclustering"; Figure 2J
    - quote:: "a cluster of Tdc2-positive cells could be subclustered into two subclusters, representing the octopaminergic (*Tbh* positive) and tyraminergic (*Tbh* negative) neurons"
    - about:: [[octopamine]]
- Among the dopaminergic neurons, *Fer2* marks a cluster of protocerebral anterior-medial (PAM) cells. ^c05
    - kind:: observation
    - where:: Results, "Identification of Rare Cell Types by Targeted Cell Sorting and Subclustering"; Figure 2I
    - quote:: "Using *Fer2* as a marker, we were able to distinguish a cluster of protocerebral anterior-medial dopaminergic cells"
    - about:: [[dopamine]]
- Optic lobe cell types that receive input from the R7 and R8 photoreceptors are identified by expression of the histamine receptor gene *ort*. ^c06
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"
    - quote:: "by using the histamine receptor *ort*, we identified the optic lobe cell types that receive input from the R7–R8 photoreceptors"
    - about:: [[histamine]], [[sign of transmission]]
    - note:: The text gives no threshold for calling *ort* expressed and no list of the cell types found; the clusters are in Table S3 and SCope. Photoreceptors are histaminergic in the literature; that is not shown here.
- Two clusters express both *VGlut* and *ort*; they could be linked to Tm5c and Dm8 but not told apart. ^c07
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"
    - quote:: "Two clusters co-express *VGlut* and *ort*, which could be linked to Tm5c and Dm8, but a division between the two could not be made"
    - about:: [[glutamate]], [[histamine]], [[cotransmission]]
    - note:: A glutamatergic cell with a histamine receptor: a transmitter marker and a receptor gene in the same cluster, not two transmitters in one cell. Counts per cluster not given.
- Pm1, Pm2 and Pm3 neurons of the optic lobe are called GABAergic, and are told apart by *Lim3* (all three), *Vsx1* (Pm3 only) and *svp* (Pm1 and Pm2). ^c08
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; Figure 1F
    - quote:: "We identified the GABAergic Pm1, Pm2, and Pm3 neurons by a combination of markers."
    - quote:: "All Pm neurons share expression of *Lim3*, while *Vsx1* is only expressed by Pm3, and *svp* is expressed by both Pm1 and Pm2"
    - about:: [[GABA]]
    - note:: The text does not say which marker makes them GABAergic. The identification of the Pm types rests on a cited study.
- Lamina monopolar cell L1 is identified by *VGlut* and L4/L5 by *bsh*. ^c09
    - kind:: observation
    - where:: Results, "Identification of Rare Cell Types by Targeted Cell Sorting and Subclustering"; Figure 2E
    - quote:: "Based on known markers, we identified two lamina monopolar cell types L1 (*VGlut*)"
    - quote:: "L4/L5 (*bsh*)"
    - about:: [[glutamate]]
- Large unannotated clusters at the centre of the plot express cholinergic, GABAergic and glutamatergic markers and have no marked gene signature. ^c10
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; Figure S3A
    - quote:: "These cells express cholinergic, GABAergic, and glutamatergic markers but do not present outspoken gene signatures"
    - about:: [[acetylcholine]], [[GABA]], [[glutamate]]
    - note:: Whether a single cell in these clusters carries markers of more than one transmitter is not said. The two transcription factors that separate the large clusters are *D* and *disco*.
- The large unannotated clusters may be "generic" neurons that are specialized by transmitter type and not by a further function. ^c11
    - kind:: interpretation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"
    - quote:: "One possibility is that these cells represent “generic” neurons that serve as building blocks in circuits, specialized by neurotransmitter type, not necessarily by further sub-functionalization."
    - about:: [[sign of transmission]]
    - note:: Offered as a possibility; if these cells differ only by transmitter, their receptors would not be told apart by this atlas.
- When cells are clustered by regulatory networks (SCENIC), they group along one axis by transmitter type, with *acj6* and *ap* predicted for cholinergic, *fkh* and *svp* for glutamatergic, and *croc* and *Lim3* for GABAergic neurons. ^c12
    - kind:: model
    - where:: Results, "Mapping Cell-Type-Specific Regulatory Networks Using SCENIC"; Figure 3A
    - quote:: "cells are clustered by their neurotransmitter type, each of which has unique combinations of TFs predicted to regulate their identity (e.g., *acj6* and *ap* for cholinergic, *fkh* and *svp* for glutamergic, and *croc* and *Lim3* for GABAergic neurons)"
    - about:: [[acetylcholine]], [[glutamate]], [[GABA]]
    - note:: A prediction from motif enrichment, not tested in the text.
- Cell clusters are connected to known cell types in two ways: by comparing each cluster's markers with published marker genes, and by regressing the clusters on published bulk transcriptomes of fly brain subpopulations. ^c13
    - kind:: definition
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; STAR Methods, "NNLS regression"
    - quote:: "We connected cell clusters to known cell types using two approaches that rely on the markers identified in the single-cell clusters (Table S3)."
    - quote:: "We fitted a regression model on pseudo-bulk data derived from our cluster marker genes, where a high weight in the model shows a high similarity between the cluster and the public data."
    - about:: [[whole-brain model]]
    - note:: About how types are named, not about the fly. No match to electron-microscopy names or to a connectome is made in the text.
- A cluster's marker genes were found by differential expression with Seurat's *bimod* model at default parameters; genes with an average count below 0.001 were removed before clustering. ^c14
    - kind:: definition
    - where:: STAR Methods, "Seurat"; "10x Data Preprocessing"
    - quote:: "We identified markers specific to each cluster and calculated differential expression, using the default parameters and the *bimod* model"
    - quote:: "low-abundance genes, defined as those with an average count below a filter threshold of 0.001 were removed"
    - about:: [[whole-brain model]]
    - note:: The text gives no per-cell or per-cluster threshold for saying that a gene is expressed in a cell type, and no error rate for a call.
- Genes seen in bulk brain RNA-seq are seen in the single-cell data (r² = 0.918 between the two); the genes not detected in single cells are low in bulk. ^c15
    - kind:: measurement
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; Figure S2
    - quote:: "We find a high correlation (r<sup>2</sup> = 0.918) between the expression of genes in both datasets"
    - quote:: "There are several genes not detected in the single-cell data, but these are genes that are also low in abundance in the bulk RNA-seq"
    - about:: [[whole-brain model]]
    - note:: About the method, not the fly. A weakly expressed receptor gene is the kind that can be missed.
- The median number of genes detected per cell is 1,308 at 0 days and 810 at 50 days. ^c16
    - kind:: measurement
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"
    - quote:: "The median number of genes per cell ranges between 1,308 (0 days) and 810 (50 days)."
    - about:: [[whole-brain model]]
    - note:: About the method, not the fly: few genes per cell, so a gene absent from a cell is not shown to be off in it.
- The numbers of UMIs and of genes expressed per cell fall exponentially with age in both strains, in all neuronal and glial cell types. ^c17
    - kind:: measurement
    - where:: Results, "Aging Affects Transcriptional Output, Mitochondrial Turnover, and Cell Size"; Figures 5A, S7A, S7B
    - quote:: "we found an exponential decline in the number of UMIs and the number of genes expressed during aging"
    - quote:: "This effect can be observed in all neuronal and glial cell types"
    - about:: [[whole-brain model]]
    - note:: The atlas pools ages 0 to 50 days, so a gene called in one age group can be missed in another.
- All clusters but one (cluster 23) are reproducible between male and female brains, between the two strains, across ages and between technical replicates. ^c18
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"; Figures S3B to S3F
    - quote:: "all clusters except one (cluster 23) show high reproducibility between male and female brains, between genetic backgrounds, across ages, and between technical replicates"
    - about:: [[whole-brain model]]
    - note:: A figure legend later says cluster 23 is likely an artifact because it occurs in only one replicate of young flies.
- Annotation gave 37 directly named cell types out of 87 clusters; most neuronal types with known markers map to a cluster. ^c19
    - kind:: observation
    - where:: Results, "Single-Cell RNA-Seq of the Adult Brain Identifies Discrete Cell Types"
    - quote:: "These efforts led to the direct annotation of 37 cell types."
    - quote:: "Most neuronal cell types with known marker gene expression could be mapped to defined single-cell clusters with few exceptions"
    - about:: [[whole-brain model]]
    - note:: The number of clusters (87) is from the same section. Most clusters have no name; the large central ones are unannotated (see the claim on them).
- A cluster can hold several cell types: cluster 61 has 232 cells, while about 18 neurons are labelled by R23E10-Gal4; subclustering it gave seven subclusters, one matching 66% of the labelled single cells. ^c20
    - kind:: measurement
    - where:: Results, "Identification of Rare Cell Types by Targeted Cell Sorting and Subclustering"; Figures 2A to 2D
    - quote:: "Immunofluorescence of the R23E10-Gal4-labeled cells identified around 18 neurons (Figure 2A), whereas cluster 61 contains 232 cells."
    - quote:: "we identified seven subclusters, of which one single subcluster specifically matched with the majority (66%) of the R23E10-Gal4-marked single cells"
    - about:: [[whole-brain model]]
    - note:: About the method, not the fly: a receptor profile read from a main cluster is an average over its types.
- Kenyon cells of one mushroom body lobe could not be divided into subtypes, because they separate by age and sex, not by cell type. ^c21
    - kind:: observation
    - where:: Results, "Identification of Rare Cell Types by Targeted Cell Sorting and Subclustering"; Figures S3G to S3I
    - quote:: "the cells separate based on technical factors such as age and sex, and thus potential subtypes of the different lobes could not be found"
    - about:: [[whole-brain model]]
    - note:: The text reads this as the cells in a lobe being transcriptionally very similar.

## Leads

- Where the numbers are: Table S3 lists the marker genes of each cluster (Figure 1E legend: "see Table S3 for the full list"); Table S2 holds the 87 initial clusters. By their order, the spreadsheets `data/supplementary/mmc2.xlsx` to `mmc5.xlsx` are Tables S2 to S5; they were not opened. `mmc6.pdf` (Data S1) is 87 plots, one for each cluster, with no text but titles, and holds no expression by receptor.
- SCope, http://scope.aertslab.org: the clusters, markers and annotations of the 57K and 157K datasets, searchable gene by gene. A receptor's expression by cluster would be read there. The raw data are in GEO as GSE107451. Neither was fetched.
- To be read as sources for the matter: Croset et al. 2018 (midbrain single-cell transcriptomics, eLife 7:e34550); Konstantinides et al. 2018 (optic lobe, Cell 173); Li et al. 2017 (olfactory projection neurons, Cell 171:1206); Kolodziejczyk et al. 2008 (glutamate, GABA and acetylcholine signalling components in the lamina, PLoS ONE 3:e2110); Karuppudurai et al. 2014 (glutamatergic circuit of the UV signals, Neuron 81:603) and Melnattur et al. 2014 (medulla projection neurons, J. Neurogenet. 28:374), cited for Tm5c and Dm8; Erclik et al. 2017 (Nature 541:365), cited for the Pm types.
- Not in the text: any receptor other than *ort* by name, any threshold for calling a gene expressed in a cell type, and any statement about the sign of a connection.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cell.2018.05.057
- By Europe PMC's record: A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain. *Cell*, 2018. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC6086935.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6086935.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 36 files, 40.8 MB. 30 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc2.xlsx`, `mmc3.xlsx`, `mmc4.xlsx`, `mmc5.xlsx`, `mmc6.pdf`.

### Data and code

- The article's own statement, as the file has it: "Contact for Reagent and Resource SharingFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Stein Aerts (stein.aerts@kuleuven.vib.be). Data and Software AvailabilitySCope is available online at http://scope.aertslab.org, and the code is released as open source code on Github. The scRNA-seq data has been deposited in GEO under accession code GEO: GSE107451. SCENIC for Drosophila is available at http://scenic.aertslab.org."
- http://mailto:stein.aerts@kuleuven.vib.be: named in the statement; not fetched.
- http://scope.aertslab.org: named in the statement; not fetched.
- http://ncbi-geo:GSE107451: named in the statement; not fetched.
- http://scenic.aertslab.org: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 20,554 characters from 3 pages.
- `data/supplementary/mmc6.pdf` → `mmc6.md` beside it: 9,772 characters from 88 pages; pages with almost no text: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 1. Compared with the pages: 2026-11-18. Pages 1, 3, 36, 42, 72 and 88 of 88, by a helper: the document is 87 plots, one for each cluster, with no text but their titles. Nothing to correct; the 20 signs the PDF's text lost are the minus signs of axis labels, which are not in the Markdown. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
