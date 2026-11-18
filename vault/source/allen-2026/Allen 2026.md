## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.xgen.2025.101103
- By Europe PMC's record: A high-resolution atlas of the brain predicts lineage and birth order underlying neuronal identity. *Cell genomics*, 2026. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7618732.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7618732.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC7618732.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 25 files, 84.5 MB. 16 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc2.xlsx`, `mmc3.csv`, `mmc4.csv`, `mmc5.xlsx`, `mmc6.csv`, `mmc7.xlsx`, `mmc8.pdf`, `mmc9.pdf`.

### Data and code

- The article's own statement, as the file has it: "Resource availabilityLead contactRequests for further information, resources, and reagents should be directed to and will be fulfilled by the lead contact, Stephen F. Goodwin (stephen.goodwin@cncb.ox.ac.uk).Materials availabilityAll unique/stable reagents generated in this study are available from the lead contact without restriction.Data and code availabilityDatasets described here can be visualized at https://www.flycns.com/. Sequencing files, digital expression matrices, and Seurat RDS files are available from the Gene Expression Omnibus (GEO; https://www.ncbi.nlm.nih.gov/geo/), accession number GSE296540. The code used in this analysis is available from GitHub (https://github.com/aaron-allen/Dmel-adult-central-brain-atlas) and Zenodo (https://doi.org/10.5281/zenodo.17513514). Light microscopy images are available at Virtual Fly Brain (https://v2.virtualflybrain.org). Previously published data used in this study are listed in the key resources table. Re-processing of publicly available scRNA-seq dataFastq files were downloaded from NCBI's Sequence Read Archive (SRA) and EMBL-EBI's European Nucleotide Archive (ENA) for the following datasets17,18,19,20,21,22,23,24,25,26,27. These datasets were all 10x Chromium 3' scRNA-seq chemistries but varied in which version (v2 and v3), as well as in tissue type (dissected whole brain, dissected central brain, dissected optic lobe, dissected retina, and whole head), and cellular preparation type (whole cell and nuclei). Although our primary focus was to achieve a central brain neuronal atlas, we included datasets of dissected and enriched optic lobe and retina samples to aid in the identification of these cell types in the central brain dissected and whole head preparations. Both Ozel et al. (2021)22 and Kurmangaliyev et al. (2020)23 included dissected tissue throughout pupal development; however, we only used the pharate adult and adult time points here. All datasets were reprocessed as above to ensure consistency with our dataset and facilitate integration (Figure S2A)."
- https://www.flycns.com/: named in the statement; not fetched.
- https://www.ncbi.nlm.nih.gov/geo/: named in the statement; not fetched.
- https://github.com/aaron-allen/Dmel-adult-central-brain-atlas: cloned into `repo/Dmel-adult-central-brain-atlas/` at 31d3be7c4ed35539505fc742c8363dd9579ee70d (2025-05-15), 3 MB, no licence file. Not run.
- https://doi.org/10.5281/zenodo.17513514: Zenodo record 17513514: fetched into `data/zenodo-17513514/`: 1 files, 1 MB, each with the record's md5
- https://v2.virtualflybrain.org/: named in the statement; not fetched.

### Still wanted

- supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: GSE296540

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 26,094 characters from 36 pages.
- `data/supplementary/mmc8.pdf` → `mmc8.md` beside it: 30,775 characters from 10 pages.
- `data/supplementary/mmc9.pdf` → `mmc9.md` beside it: 174,736 characters from 64 pages; 16 places to settle against the page. Compared with the pages: 2026-11-18. In part: pages 3, 4, 15 to 17, 23, 24 and 28 of 64 (the key resources table, methods and references of a Cell Press article), by a helper. Corrected: five degree signs, one minus sign, the accents of seven names in the references. Right as they stood: seven ratios and nine 'mL'. '200 mL pipette tips' is what the page prints (seen a second time). Not compared: the other pages; the cells of the key resources table on pages 21 and 22. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
