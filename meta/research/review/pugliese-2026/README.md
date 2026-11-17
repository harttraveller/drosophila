## Sources

Fetched: 2026-11-17

### Paper, the journal's version

- Link: https://doi.org/10.1038/s41586-026-11195-y
- Directory: paper/
- **Not fetched yet: it needs the user.** The journal gives the PDF to subscribers only (a plain fetch of its address returns the article's web page, which offers "Buy or subscribe"). Wanted: the article's PDF.

### Paper, the preprint

- Link: https://doi.org/10.1101/2025.09.12.675944 (bioRxiv; in PMC as PMC13142387, CC BY-NC-ND). The index says it has the same content as the journal's version; that was not checked, and cannot be until the journal's version is here.
- Directory: paper/
    - `PMC13142387.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13142387.md`: **the transcription to read until the journal's version is in**, made from that XML with `uv run transcribe jats`: 205 formulas (one displayed), one table, the legends of 15 figures; no pictures.
- In this file the five main figures stand apart from the text (in a `floats-group`), and the converter passes that part over: the first conversion lacked their five legends and the 18 formulas in them. `transcribe jats` now moves such figures to the end of the text, under the heading "Figures and tables (set apart from the text in the source file)", **which is not the paper's**, and looks for every caption in the result; none is missing. The file also gives its accents as identifiers, which the tool now reads as accents.
- No PDF of the preprint: bioRxiv refuses a plain fetch.

### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-026-11195-y (the files themselves are served to a plain fetch)
- Directory: data/supplementary/
    - `41586_2026_11195_MOESM1_ESM.pdf`: Supplementary Information (11 pages; by the article page, "Supplementary Discussion and Tables 1–11"), with a transcription beside it (`uv run transcribe pdf`; one dash restored; every number in it is in the PDF's text; the tool lists nothing to settle). Its tables were not compared with the pages.
    - `41586_2026_11195_MOESM2_ESM.pdf`: the Reporting Summary (3 pages). Not transcribed.
    - `41586_2026_11195_MOESM3_ESM.pdf`: the Peer Review File (61 pages). Not transcribed.
- Not fetched: Supplementary Videos 1 and 2 (`MOESM4`, `MOESM5`).

### Repo

- Link: https://github.com/smpuglie/Pugliese_cpg_2025, the address the paper gives. It now leads to https://github.com/smpuglie/Pugliese_2026 (the repository was renamed).
- Commit: 10e7661bf414ba7b4c2edf795cd36d0f878c17c0 (2026-09-15)
- Directory: repo/Pugliese_cpg_2025/ (409 MB)
- No licence stated. By the paper, it holds the code of the connectome simulations, the results of the computational experiments and the scripts of the analyses. Not run.
