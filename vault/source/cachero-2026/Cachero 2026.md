---
kind: source
key: cachero-2026
title: "A global molecular code for birth order and neuronal identity in Drosophila"
authors: Cachero S, Mitletton M, Beckett IR, Marin EC, Serratosa Capdevila L, Gkantia M, Soffers JHM, Lacin H, Jefferis GSXE, Donà E
year: 2026
journal: Nature
doi: 10.1038/s41586-026-10797-w
stage: partial
text: paper/PMC13538039.md, data/supplementary/41586_2026_10797_MOESM1_ESM.md, data/supplementary/41586_2026_10797_MOESM4_ESM.md
conditions: Drosophila melanogaster ventral nerve cord (VNC, not the brain), both sexes, 6, 24, 36 and 48 h after puparium formation, raised at 25 °C, 92 animals of several genotypes; dissociated cells, 10x Chromium single-cell RNA sequencing; transmitter calls are by transcripts of marker genes, not by receptors.
read: 2026-11-20, for which cells carry which receptors; the Main text, Methods ("Neurotransmitter identity", "Hemilineage"), the figure legends, Supplementary Information 1 (Supplementary Fig. 2 and its text) and the reviewers' exchange in Supplementary Information 4, read for transmitter matters; from the publisher's XML (the supplementary files from PDF transcriptions, not looked at on the page).
---
A single-cell RNA-sequencing atlas of the developing fly ventral nerve cord, matched to the male nerve cord connectome (MANC) by hemilineage, segment and sex. For the matter of receptors it holds nothing: no receptor gene is reported by cell type. It says what the atlas gives for which transmitter a cell makes (the vesicular transporters and synthetic enzymes), how that was decided, and that transmitter follows the hemilineage and not the Notch status.

## Conditions

- Animal: *Drosophila melanogaster*, nerve cords (VNC) of pupae of both sexes; genotypes (5 to 11 per stage-sex condition) listed in Supplementary Table 2 (not read), including DGRP lines used for demultiplexing by SNPs.
- Stages: 6, 24, 36 and 48 h after puparium formation; larvae developed at 25 °C. The adult is not sampled: transmitter calls are those of the pupal nerve cord.
- 92 animals; 459,091 cells after quality control, 302,765 of them neurons; 5 to 18 biological replicates per stage-sex condition.
- Measure: transcripts (10x Chromium Next GEM 3′ HT v3.1, NovaSeq6000, CellRanger 8.0.0). A neuron's fast transmitter is the one of three marker genes with the highest expression: [[Cachero 2026#^c01]].
- No receptor is measured or reported by cell type. The nerve cord is not the brain, and its cell types are named by hemilineage and segment, matched to the electron-microscopy types of MANC by group (hemilineage by segment), not one to one.

## Claims

- A neuron's fast transmitter is called by whichever of three genes is expressed highest in it: the vesicular acetylcholine transporter VAChT (cholinergic), Gad1 (GABAergic) or VGlut (glutamatergic). ^c01
    - kind:: definition
    - where:: Methods, "Neurotransmitter identity"
    - quote:: "Each neuron in the atlas was assigned a fast neurotransmitter identity based on the highest expression level among the markers *VAChT* (cholinergic), *Gad1* (GABAergic) and *VGlut* (glutamatergic)."
    - about:: [[acetylcholine]], [[GABA]], [[glutamate]]
    - note:: No threshold is given, only the highest of the three; a neuron with several of them is given one. Neither cotransmission nor a neuron with none of the three is mentioned in the text read. The call is of the transmitter made, not of the sign at the receiving cell.
- A neuron is called aminergic only if it co-expresses the vesicular monoamine transporter Vmat and the markers of one monoamine: Tdc2 present and Tbh absent for tyramine, Tdc2 and Tbh for octopamine, Ddc and ple for dopamine, Trh and Ddc for serotonin, Hdc for histamine. ^c02
    - kind:: definition
    - where:: Methods, "Neurotransmitter identity"
    - quote:: "Neurons were assigned a monoamine class (tyraminergic, octopaminergic, dopaminergic, serotonergic and histaminergic) if they co-expressed the vesicular monoamine transporter (*Vmat*) and monoamine-specific markers (tyramine: *Tdc2*<sup>+</sup>, *Tbh*<sup>−</sup>; octopamine: *Tdc2*, *Tbh*; dopamine: *Ddc*, *ple*; serotonin: *Trh*, *Ddc*; histamine: *Hdc*)."
    - about:: [[dopamine]], [[serotonin]], [[octopamine]], [[histamine]]
- Within a trajectory of the atlas (a hemilineage), cells expressed mainly one fast transmitter. ^c03
    - kind:: observation
    - where:: Results, "Hemilineages link the atlas to the connectome"; Fig. 2b; Supplementary Fig. 2
    - quote:: "We found that cells in each trajectory expressed primarily just one fast-acting neurotransmitter"
    - about:: [[acetylcholine]], [[GABA]], [[glutamate]], [[cotransmission]]
    - note:: "Primarily" is not quantified in the text; the fraction of each fast transmitter by hemilineage is the bottom panel of Supplementary Fig. 2b, a picture in the supplementary file. Pupal nerve cord, not adult.
- Across all neurons of the nerve cord, acetylcholine is the commonest fast transmitter, then GABA, then glutamate; this agrees with the transmitters predicted for the connectome. ^c04
    - kind:: observation
    - where:: Supplementary Information, "Aminergic modulation"
    - quote:: "our atlas confirms the connectome predictions that, across all neurons, excitatory acetylcholine is the most common, followed by GABA and glutamate"
    - about:: [[acetylcholine]], [[GABA]], [[glutamate]], [[sign of transmission]]
    - note:: The word "excitatory" is the authors' own for acetylcholine and is not tested here. The connectome prediction is that of Eckstein 2024, reached by another method, so this is agreement between two predictions of the transmitter, not a test of sign. Fractions are in Supplementary Fig. 2b (picture).
- Aminergic transmission in the nerve cord belongs to a small number of primary neurons. ^c05
    - kind:: observation
    - where:: Supplementary Information, "Aminergic modulation"; Supplementary Fig. 2d
    - quote:: "aminergic modulatory neurotransmission is restricted to a small number of primary neurons"
    - about:: [[dopamine]], [[serotonin]], [[octopamine]], [[histamine]]
- Two hemilineages of the suboesophageal region, 27X and 03A of the labium, are glutamatergic, which their homologues in the nerve cord are not. ^c06
    - kind:: observation
    - where:: Methods, "Hemilineage"
    - quote:: "Suboesophageal zone specific hemilineage 27X and 03A in the labium (glutamatergic in contrast to VNC homologues)"
    - about:: [[glutamate]]
    - note:: Said in passing in the Methods, as a reason for the way these two were assigned; no figure or number is given for it. It is a case where a lineage's transmitter differs from its homologue's in another segment.
- Transmitter identity is not tied to Notch status across the nerve cord: Notch-ON hemilineages can be inhibitory and Notch-OFF ones excitatory, it depends on the lineage, and in lineage 06 both hemilineages are GABAergic. ^c07
    - kind:: interpretation
    - where:: Supplementary Information 4 (reviewers' exchange), response to point 3.9; Extended Data Fig. 3b
    - quote:: "in the VNC neurotransmitter identity is not globally bound to Notch status, as it can be appreciated in Extended Data Fig. 3b"
    - quote:: "-ON neurons can also be inhibitory, as well as -OFF neurons can be excitatory in the CNS. It is completely lineage-dependent. In the VNC there is also an example of both hemilineages being gabaergic (lineage 06)."
    - about:: [[GABA]], [[acetylcholine]], [[sign of transmission]]
    - note:: Written in the authors' reply to a reviewer, with no number. "Inhibitory" and "excitatory" here are the transmitters GABA and acetylcholine (or glutamate), not a measured effect at the receiving cell.
- A set of hemilineages of the atlas was matched to the connectome and the sizes of the hemilineages agree between the two. ^c08
    - kind:: measurement
    - where:: Results, "Hemilineages link the atlas to the connectome"; Fig. 2d
    - quote:: "a very strong correlation between the observed sizes of hemilineages in the atlas and the connectome"
    - quote:: "(*R*<sup>2</sup> = 0.9; Fig. 2d)"
    - about:: [[whole-brain model]]
    - note:: The match is of groups of neurons (on average 153 neurons and 60 types per hemilineage), not of single cell types, so a transmitter call by hemilineage is a call for all of them. No subject for cell-type matching exists; [[whole-brain model]] is the nearest.
- Hemilineage identity was given to over 95% of secondary neurons and 44% of primary neurons of the atlas, each hemilineage linked to groups of on average 153 neurons and 60 types of the connectome. ^c09
    - kind:: measurement
    - where:: Results, "Hemilineages link the atlas to the connectome"
    - quote:: "annotate hemilineage identity for over 95% of secondary and 44% of primary neurons, linking them to groups of, on average, 153 neurons and 60 neuronal types in the connectome"
    - about:: [[whole-brain model]]
    - note:: Primary neurons, which carry most of the neurons of single identity, are the least often matched.
- The markers of a hemilineage shown in Extended Data Fig. 3b are the top three genes with log2 fold change above 0.5, in more than 70% of the hemilineage's cells and fewer than 20% of the other cells of the dataset. ^c10
    - kind:: definition
    - where:: Extended Data Fig. 3b legend
    - quote:: "Top 3 positive markers expressed with a log2FC &gt; 0.5, in more than 70% of cells in the hemilineage and less than 20% of cells in the rest of the dataset."
    - about:: [[whole-brain model]]
    - note:: The only expression threshold of the text read. It is for markers that tell hemilineages apart (88% were transcription factors), not for a transmitter or receptor, and a gene below it is not shown absent.

## Leads

- Neurons of one hemilineage share their transmitter: Lacin 2019 (Neurotransmitter identity is acquired in a lineage-restricted manner in the CNS. eLife 8:e43701), and the MANC annotation, refs 2, 33 and 34 of the article, to be read there.
- The transmitter of each neuron of the connectome, predicted from electron microscopy images: Eckstein 2024 (Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. Cell 187:2574-2594), cited for the connectome's prediction in [[Cachero 2026#^c04]].
- Receptor subtypes mapped to the connectome: Sanfilippo 2024 (Mapping of multiple neurotransmitter receptor subtypes and distinct protein complexes to the connectome. Neuron 112:942-958), listed in the article's references; where it is cited was not looked for.
- The article's data: single-cell counts at GEO GSE304221; annotated loom files at Zenodo (records 17183028, 17184089, 17185432; fetched into `data/`); the browser SCope (https://scope.aertslab.org/#/HundredDrills/*/welcome) and https://flyem.mrc-lmb.cam.ac.uk/VNCatlas, which "integrates transcriptomic and connectome metadata". Any receptor gene's expression by hemilineage and segment would be had from these, not from the text; the pupal stage and the nerve cord limit what it says of the adult brain.
- Fraction of each fast transmitter by hemilineage: Supplementary Fig. 2b (bottom panel), in the supplementary file MOESM1, a picture; the evidence table for the hemilineage calls is Supplementary Table 4 and the markers table Extended Data Fig. 3b. Neither table was given.
- The adult nerve cord atlas used to transfer hemilineage labels: the article's ref. 26 (an Allen et al. atlas; which reference entry it is was not checked), to be read there.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-026-10797-w
- By Europe PMC's record: A global molecular code for birth order and neuronal identity in Drosophila. *Nature*, 2026. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC13538039.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13538039.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-026-10797-w.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-026-10797-w.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 34 files, 29.9 MB. 15 are images (the article's figures among them).
- The other files: `41586_2026_10797_Fig10_ESM.webp`, `41586_2026_10797_Fig11_ESM.webp`, `41586_2026_10797_Fig12_ESM.webp`, `41586_2026_10797_Fig13_ESM.webp`, `41586_2026_10797_Fig14_ESM.webp`, `41586_2026_10797_Fig15_ESM.webp`, `41586_2026_10797_Fig1_HTML.webp`, `41586_2026_10797_Fig2_HTML.webp`, `41586_2026_10797_Fig3_HTML.webp`, `41586_2026_10797_Fig4_HTML.webp`, `41586_2026_10797_Fig5_HTML.webp`, `41586_2026_10797_Fig6_ESM.webp`, `41586_2026_10797_Fig7_ESM.webp`, `41586_2026_10797_Fig8_ESM.webp`, `41586_2026_10797_Fig9_ESM.webp`, `41586_2026_10797_MOESM1_ESM.pdf`, `41586_2026_10797_MOESM2_ESM.pdf`, `41586_2026_10797_MOESM3_ESM.xlsx`, `41586_2026_10797_MOESM4_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data availability10x scRNA-seq data collected in this study (FASTQ files, CellRanger outputs and processed and annotated Seurat objects) are available at the Gene Expression Omnibus (GEO) under accession number GSE304221, and at BioProject under accession number PRJNA1297747. Annotated loom files are also accessible at Zenodo (full dataset115: https://zenodo.org/records/17183028; neurons116: https://zenodo.org/records/17184089; glia117: https://zenodo.org/records/17185432) and at SCope (https://scope.aertslab.org/#/HundredDrills/*/welcome), an interactive web platform for exploring single-cell datasets. The SCope interface allows rapid inspection of marker genes and cell-level information, making it straightforward to interact with the data. Data presented here, including links between the atlas and the connectome, can also be browsed on a dedicated webpage (https://flyem.mrc-lmb.cam.ac.uk/VNCatlas). Previously published 10x scRNA-seq data used in this study26 are available at GEO under accession number GSE141807. Additional imaging data are available on request. Code availabilityCode with instructions to download and inspect data from GEO and SCope is available at GitHub (https://github.com/FlyNeuroAtlas/DevSeqVNC). Additional code is available on request."
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE304221: named in the statement; not fetched.
- https://www.ncbi.nlm.nih.gov/bioproject/?term=PRJNA1297747: named in the statement; not fetched.
- https://zenodo.org/records/17183028: Zenodo record 17183029: fetched into `data/zenodo-17183029/`: 1 files, 3,325 MB, each with the record's md5
- https://zenodo.org/records/17184089: Zenodo record 19051788: fetched into `data/zenodo-19051788/`: 1 files, 2,758 MB, each with the record's md5
- https://zenodo.org/records/17185432: Zenodo record 17185432: fetched into `data/zenodo-17185432/`: 1 files, 532 MB, each with the record's md5
- https://scope.aertslab.org/#/HundredDrills/*/welcome: named in the statement; not fetched.
- https://flyem.mrc-lmb.cam.ac.uk/VNCatlas: named in the statement; not fetched.
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE141807: named in the statement; not fetched.
- https://github.com/FlyNeuroAtlas/DevSeqVNC: cloned into `repo/DevSeqVNC/` at bed37b484f2ef27fa52bec22e947f5770b4e3a38 (2026-07-20), 159 MB, no licence file. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2026_10797_MOESM1_ESM.pdf` → `41586_2026_10797_MOESM1_ESM.md` beside it: 12,632 characters from 10 pages.
- `data/supplementary/41586_2026_10797_MOESM2_ESM.pdf` → `41586_2026_10797_MOESM2_ESM.md` beside it: 1 characters from 4 pages; pages with almost no text: 1, 2, 3, 4.
- `data/supplementary/41586_2026_10797_MOESM4_ESM.pdf` → `41586_2026_10797_MOESM4_ESM.md` beside it: 93,417 characters from 29 pages; pages with almost no text: 26.
