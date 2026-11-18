## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-026-72437-1
- By Europe PMC's record: High-speed whole-brain imaging in Drosophila. *Nature communications*, 2026. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC13328740.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13328740.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC13328740.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41467-026-72437-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-026-72437-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 14 files, 30.1 MB. 8 are images (the article's figures among them).
- The other files: `41467_2026_72437_MOESM1_ESM.pdf`, `41467_2026_72437_MOESM2_ESM.pdf`, `41467_2026_72437_MOESM3_ESM.pdf`, `41467_2026_72437_MOESM4_ESM.xlsx`, `41467_2026_72437_MOESM5_ESM.pdf`, `41467_2026_72437_MOESM6_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe raw data for a representative trial generated in this study have been deposited in the following repository 10.5281/zenodo.17613016 and the preprocessed data for all trials can be found at 10.5281/zenodo.17618684. Both can also be found at 10.34770/s5hx-1x75. The code and preprocessed data to generate Figs. 3, 4, and Supplementary Figs. 6–8, 10 were made available. The Source data for Supplementary Figs. 2 and 11 are also provided with this paper. Source data are provided in this paper. Code availabilityThe auditory stimulus was presented using the FlyVR software package, available on GitHub: https://github.com/murthylab/fly-vr. Image analysis, signal extraction, and neural data processing were performed using custom Python code available at https://github.com/murthylab/lightbead-analysis. Data Availability StatementThe raw data for a representative trial generated in this study have been deposited in the following repository 10.5281/zenodo.17613016 and the preprocessed data for all trials can be found at 10.5281/zenodo.17618684. Both can also be found at 10.34770/s5hx-1x75. The code and preprocessed data to generate Figs. 3, 4, and Supplementary Figs. 6–8, 10 were made available. The Source data for Supplementary Figs. 2 and 11 are also provided with this paper. Source data are provided in this paper.The auditory stimulus was presented using the FlyVR software package, available on GitHub: https://github.com/murthylab/fly-vr. Image analysis, signal extraction, and neural data processing were performed using custom Python code available at https://github.com/murthylab/lightbead-analysis."
- 10.5281/zenodo.17613016: Zenodo record 17613016: not fetched: 3 files, 34.5 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.17618684: Zenodo record 17618684: not fetched: 1 files, 45.4 GB, over the limit of 15 GB for one deposit
- https://github.com/murthylab/fly-vr: cloned into `repo/fly-vr/` at 1a8705e9d9dd9b94d25addee484f2d966ccefa69 (2024-02-12), 172 MB, no licence file. Not run.
- https://github.com/murthylab/lightbead-analysis: cloned into `repo/lightbead-analysis/` at 55570f4ad028bfd19ab63d5b9b13430803cb277c (2026-04-06), 16 MB, no licence file. Not run.

### Still wanted

- 10.5281/zenodo.17613016: Zenodo record 17613016: not fetched: 3 files, 34.5 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.17618684: Zenodo record 17618684: not fetched: 1 files, 45.4 GB, over the limit of 15 GB for one deposit

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2026_72437_MOESM1_ESM.pdf` → `41467_2026_72437_MOESM1_ESM.md` beside it: 184 characters from 1 pages.
- `data/supplementary/41467_2026_72437_MOESM2_ESM.pdf` → `41467_2026_72437_MOESM2_ESM.md` beside it: 19,282 characters from 15 pages; 9 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1 to 3 of 15, by a helper. Supplementary methods on the microscope. Nine places: all right as they stood; nothing changed. Page 1 prints f-ϑ where the Markdown has f-θ.
- `data/supplementary/41467_2026_72437_MOESM3_ESM.pdf` → `41467_2026_72437_MOESM3_ESM.md` beside it: 8,276 characters from 3 pages.
- `data/supplementary/41467_2026_72437_MOESM5_ESM.pdf` → `41467_2026_72437_MOESM5_ESM.md` beside it: 99,073 characters from 37 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. In part: pages 25 and 34 of 37, by a helper. The document is the correspondence with the reviewers. One formula written in (page 34). Not compared: the other pages. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
