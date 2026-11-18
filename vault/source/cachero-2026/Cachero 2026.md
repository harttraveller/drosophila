## Sources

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
