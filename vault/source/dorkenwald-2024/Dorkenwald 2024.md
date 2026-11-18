## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07558-y
- By Europe PMC's record: Neuronal wiring diagram of an adult brain. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11446842.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11446842.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 1
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-024-07558-y.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07558-y.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 44 files, 48.2 MB. 37 are images (the article's figures among them).
- The other files: `41586_2024_7558_MOESM1_ESM.docx`, `41586_2024_7558_MOESM2_ESM.pdf`, `41586_2024_7558_MOESM3_ESM.pdf`, `41586_2024_7558_MOESM4_ESM.pdf`, `41586_2024_7558_MOESM5_ESM.pdf`, `41586_2024_7558_MOESM6_ESM.mp4`, `41586_2024_7558_MOESM7_ESM.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll data have been made publicly available. Codex (https://codex.flywire.ai/), braincircuits.io and Catmaid spaces (https://fafb-flywire.catmaid.org/) facilitate non-programmatic access. Most of the data can be directly download from codex (https://codex.flywire.ai/api/download). All data, including the volumetric data and meshes, can be programmatically accessed through CAVE and cloudvolume. We provide tutorials for programmatic access at https://github.com/seung-lab/FlyConnectome. Data dumps of the connectivity data (10.5281/zenodo.10676866) and flow calculations (10.5281/zenodo.12588557) are made available on zenodo for download. Code availabilityFlyWire uses CAVE for hosting of its proofreading and analysis platform for which all code is publicly available at https://github.com/CAVEconnectome. The code for Codex is available at https://github.com/murthylab/codex."
- 10.5281/zenodo.10676866: Zenodo record 10676866: fetched into `data/zenodo-10676866/`: 5 files, 10,106 MB, each with the record's md5
- https://codex.flywire.ai/: named in the statement; not fetched.
- https://fafb-flywire.catmaid.org/: named in the statement; not fetched.
- https://codex.flywire.ai/api/download: named in the statement; not fetched.
- https://github.com/seung-lab/FlyConnectome: cloned into `repo/FlyConnectome/` at 9b1790b5553082e1f57921790564c7aae7c9c99a (2024-04-09), 3 MB, no licence file. Not run.
- 10.5281/zenodo.12588557: Zenodo record 12588557: fetched into `data/zenodo-12588557/`: 17 files, 24 MB, each with the record's md5
- https://github.com/CAVEconnectome: named in the statement; not fetched.
- https://github.com/murthylab/codex: cloned into `repo/codex/` at 3477b6cfccaf3bf976e6af0d40513ad221311a36 (2025-06-03), 19 MB, licence file `LICENSE`. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7558_MOESM1_ESM.docx` → `41586_2024_7558_MOESM1_ESM.md` beside it: 75,348 characters.
- `data/supplementary/41586_2024_7558_MOESM2_ESM.pdf` → `41586_2024_7558_MOESM2_ESM.md` beside it: 128 characters from 3 pages; pages with almost no text: 1, 2, 3.
- `data/supplementary/41586_2024_7558_MOESM3_ESM.pdf` → `41586_2024_7558_MOESM3_ESM.md` beside it: 8,856 characters from 3 pages.
- `data/supplementary/41586_2024_7558_MOESM4_ESM.pdf` → `41586_2024_7558_MOESM4_ESM.md` beside it: 563 characters from 1 pages.
- `data/supplementary/41586_2024_7558_MOESM5_ESM.pdf` → `41586_2024_7558_MOESM5_ESM.md` beside it: 98,251 characters from 35 pages; 3 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 8 and 25 of 35, by a helper. The correspondence with the reviewers. Three cubes written as printed (0.0018 mm³, 1,800,000 µm³, m³); a reviewer's 'mm3' is printed flat and stays.
