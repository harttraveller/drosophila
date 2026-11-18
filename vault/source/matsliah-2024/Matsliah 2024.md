## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07981-1
- By Europe PMC's record: Neuronal parts list and wiring diagram for a visual system. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11446827.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11446827.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 8, of which displayed: 8
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-024-07981-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07981-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 63 files, 1,284.5 MB. 54 are images (the article's figures among them).
- The other files: `41586_2024_7981_MOESM1_ESM.docx`, `41586_2024_7981_MOESM2_ESM.pdf`, `41586_2024_7981_MOESM3_ESM.pdf`, `41586_2024_7981_MOESM4_ESM.xlsx`, `41586_2024_7981_MOESM5_ESM.zip`, `41586_2024_7981_MOESM6_ESM.zip`, `41586_2024_7981_MOESM7_ESM.zip`, `41586_2024_7981_MOESM8_ESM.zip`, `41586_2024_7981_MOESM9_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe present work is based on version 783 of the FlyWire connectome, which incorporates proofreading up to 30 September 2023 (stats are shown in Extended Data Table 3). A static snapshot of the data used in this work is available in a dedicated repository at GitHub (https://github.com/murthylab/visual-system-parts-list). This repository contains the proofread cell IDs, their types, connectivity (broken up by regions), as well as aggregate information such as type summary table, type connectivity table and raw data used to make the figures, including CSV files for each of the wiring diagrams. Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai). Codex will also provide access to future releases of the FlyWire connectome, incorporating updated proofreading and annotations. Pre-release annotations can be downloaded directly from the Codex download portal (https://codex.flywire.ai/api/download). Pre-release proofread cells are available through CAVEclient24,91. Code availabilityCode for making the figures along with additional data analysis tools are also included/linked in GitHub repositories (https://github.com/murthylab/visual-system-parts-list and https://github.com/hsseung/OpticLobe.jl). Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai). Data Availability StatementThe present work is based on version 783 of the FlyWire connectome, which incorporates proofreading up to 30 September 2023 (stats are shown in Extended Data Table 3). A static snapshot of the data used in this work is available in a dedicated repository at GitHub (https://github.com/murthylab/visual-system-parts-list). This repository contains the proofread cell IDs, their types, connectivity (broken up by regions), as well as aggregate information such as type summary table, type connectivity table and raw data used to make the figures, including CSV files for each of the wiring diagrams. Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai). Codex will also provide access to future releases of the FlyWire connectome, incorporating updated proofreading and annotations. Pre-release annotations can be downloaded directly from the Codex download portal (https://codex.flywire.ai/api/download). Pre-release proofread cells are available through CAVEclient24,91.Code for making the figures along with additional data analysis tools are also included/linked in GitHub repositories (https://github.com/murthylab/visual-system-parts-list and https://github.com/hsseung/OpticLobe.jl). Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai)."
- https://github.com/murthylab/visual-system-parts-list: cloned into `repo/visual-system-parts-list/` at 0d8574d46627ce7fadd968a3c5d602e837325373 (2025-03-30), 200 MB, licence file `LICENSE`. Not run.
- https://codex.flywire.ai: named in the statement; not fetched.
- https://codex.flywire.ai/api/download: named in the statement; not fetched.
- https://github.com/hsseung/OpticLobe.jl: cloned into `repo/OpticLobe.jl/` at 3352e97c37b0f96ab08f27b70b4420f3d4ac2726 (2025-10-22), 1 MB, licence file `LICENSE`. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7981_MOESM1_ESM.docx` → `41586_2024_7981_MOESM1_ESM.md` beside it: 403 characters.
- `data/supplementary/41586_2024_7981_MOESM2_ESM.pdf` → `41586_2024_7981_MOESM2_ESM.md` beside it: 5,450 characters from 3 pages.
- `data/supplementary/41586_2024_7981_MOESM3_ESM.pdf` → `41586_2024_7981_MOESM3_ESM.md` beside it: 104,920 characters from 41 pages. Compared with the pages: 2026-11-18. In part: page 17 of 41, by a helper. The document is the correspondence with the reviewers and has no formula or table. Nothing changed: the nine numbers the checker listed are inside the address of one link, which the Markdown repeats five times. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
