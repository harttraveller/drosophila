## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07967-z
- By Europe PMC's record: Connectomic reconstruction predicts visual features used for navigation. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11446847.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11446847.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-024-07967-z.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07967-z.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 47 files, 176.2 MB. 36 are images (the article's figures among them).
- The other files: `41586_2024_7967_MOESM10_ESM.mp4`, `41586_2024_7967_MOESM11_ESM.xlsx`, `41586_2024_7967_MOESM1_ESM.pdf`, `41586_2024_7967_MOESM2_ESM.pdf`, `41586_2024_7967_MOESM3_ESM.pdf`, `41586_2024_7967_MOESM4_ESM.pdf`, `41586_2024_7967_MOESM5_ESM.csv`, `41586_2024_7967_MOESM6_ESM.xlsx`, `41586_2024_7967_MOESM7_ESM.pdf`, `41586_2024_7967_MOESM8_ESM.mp4`, `41586_2024_7967_MOESM9_ESM.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll raw data (FAFB) are available at FlyWire.ai (v.783) or Codex: FlyWire. Supplementary Data 2 and 3 provide neuron IDs. Supplementary Data 4 provides a microCT-based eye map. Because of the data size, the raw two-photon calcium imaging data will be available upon request. Source data for Fig. 5 are provided with this paper. Code availabilityAnalysis code can be downloaded from 10.5281/zenodo.13228138 (ref. 73)."
- 10.5281/zenodo.13228138: Zenodo record 13228138: fetched into `data/zenodo-13228138/`: 1 files, 63 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7967_MOESM1_ESM.pdf` → `41586_2024_7967_MOESM1_ESM.md` beside it: 6,268 characters from 3 pages.
- `data/supplementary/41586_2024_7967_MOESM2_ESM.pdf` → `41586_2024_7967_MOESM2_ESM.md` beside it: 7,654 characters from 3 pages.
- `data/supplementary/41586_2024_7967_MOESM3_ESM.pdf` → `41586_2024_7967_MOESM3_ESM.md` beside it: 296,780 characters from 441 pages; pages with almost no text: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 1.
- `data/supplementary/41586_2024_7967_MOESM4_ESM.pdf` → `41586_2024_7967_MOESM4_ESM.md` beside it: 15,836 characters from 15 pages.
- `data/supplementary/41586_2024_7967_MOESM7_ESM.pdf` → `41586_2024_7967_MOESM7_ESM.md` beside it: 22,977 characters from 2 pages.
