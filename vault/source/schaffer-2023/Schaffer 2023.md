## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-023-41261-2
- By Europe PMC's record: The spatial and temporal structure of neural activity across the fly brain. *Nature communications*, 2023. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC10495430.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC10495430.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 26, of which displayed: 8
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 1
        -     ⊛
        - maths that does not parse as LaTeX: 0
    - `s41467-023-41261-2.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-023-41261-2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 43 files, 8.9 MB. 40 are images (the article's figures among them).
- The other files: `41467_2023_41261_MOESM1_ESM.pdf`, `41467_2023_41261_MOESM2_ESM.pdf`, `41467_2023_41261_MOESM3_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data availabilitySource data are provided with this paper. The datasets generated during the current study are publicly available in NWB format in a Figshare database at 10.6084/m9.figshare.23749074. An accompanying source data file is named “datasets_for_each_figure.xlsx”. Code availabilityData was collected using custom Matlab software (https://github.com/schafferEvan/VIP) interfacing with Andor acquisition system (andor.oxinst.com). Analyses were performed using custom Python and Matlab code that can be found in the following Github repositiories (package versions are specified in the respective requirements.txt files in each repository): Behavioral data processing: https://github.com/themattinthehatt/daart (DOI: 10.5281/zenodo.8277452), Neural data processing: https://github.com/schafferEvan/VIP (ref. 73, DOI: 10.5281/zenodo.8263548), Analysis: https://github.com/schafferEvan/flygenvectors (ref. 74, DOI: 10.5281/zenodo.8263524)."
- 10.6084/m9.figshare.23749074: figshare record 23749074: fetched into `data/figshare-23749074/`: 48 files, 3,916 MB, each with the record's md5
- https://github.com/schafferEvan/VIP: cloned into `repo/VIP/` at 931991acb2acec2f44c7719ea1095170edaddddb (2023-09-13), 28 MB, no licence file. Not run.
- https://github.com/themattinthehatt/daart: cloned into `repo/daart/` at 314f3abef292c6f3fc53521b57207ee486daf629 (2025-09-18), 29 MB, licence file `LICENSE`. Not run.
- https://github.com/schafferEvan/flygenvectors: cloned into `repo/flygenvectors/` at e5a0480e87c5c2703c0e3280e83fcb3c70100146 (2023-08-17), 291 MB, no licence file. Not run.
- 10.5281/zenodo.8277452: Zenodo record 8277452: fetched into `data/zenodo-8277452/`: 1 files, 7 MB, each with the record's md5
- 10.5281/zenodo.8263548: Zenodo record 8263548: fetched into `data/zenodo-8263548/`: 1 files, 15 MB, each with the record's md5
- 10.5281/zenodo.8263524: Zenodo record 8263524: fetched into `data/zenodo-8263524/`: 1 files, 142 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2023_41261_MOESM1_ESM.pdf` → `41467_2023_41261_MOESM1_ESM.md` beside it: 10,782 characters from 7 pages.
- `data/supplementary/41467_2023_41261_MOESM2_ESM.pdf` → `41467_2023_41261_MOESM2_ESM.md` beside it: 53,271 characters from 20 pages.
- `data/supplementary/41467_2023_41261_MOESM3_ESM.pdf` → `41467_2023_41261_MOESM3_ESM.md` beside it: 0 characters.
