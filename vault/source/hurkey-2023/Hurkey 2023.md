## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-023-06099-0
- By Europe PMC's record: Gap junctions desynchronize a neural circuit to stabilize insect flight. *Nature*, 2023. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC10232364.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC10232364.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 27, of which displayed: 19
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-023-06099-0.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-023-06099-0.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 61 files, 68.6 MB. 55 are images (the article's figures among them).
- The other files: `41586_2023_6099_MOESM1_ESM.pdf`, `41586_2023_6099_MOESM2_ESM.pdf`, `41586_2023_6099_MOESM3_ESM.avi`, `41586_2023_6099_MOESM4_ESM.avi`, `41586_2023_6099_MOESM5_ESM.avi`, `41586_2023_6099_MOESM6_ESM.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe electrophysiology and imaging data have been deposited at the Zenodo open data repository (10.5281/zenodo.7737730). Computational modelling data and additional computational analyses of in vivo electrophysiological data have been deposited at the Zenodo open data repository (10.5281/zenodo.7740678). Code availabilityCode for implementing the computational model and for electrophysiological data analyses is available at Zenodo (10.5281/zenodo.7740678)."
- https://doi.org/10.5281/zenodo.7740678: Zenodo record 7740678: fetched into `data/zenodo-7740678/`: 1 files, 35 MB, each with the record's md5
- https://doi.org/10.5281/zenodo.7737730: Zenodo record 7737730: fetched into `data/zenodo-7737730/`: 5 files, 3,235 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2023_6099_MOESM1_ESM.pdf` → `41586_2023_6099_MOESM1_ESM.md` beside it: 26,593 characters from 11 pages. Compared with the pages: 2026-11-18. All 11 pages, by a helper: one formula written in (the activation curve and the timescale of a gate); the parameter names of Tables 2 and 4 written with their subscripts; one header line the Markdown lacked put in. Every value of Tables 2, 4 and 5 right. The stacked genotypes of Table 1 are still on one line. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/41586_2023_6099_MOESM2_ESM.pdf` → `41586_2023_6099_MOESM2_ESM.md` beside it: 3 characters from 4 pages; pages with almost no text: 1, 2, 3, 4.
