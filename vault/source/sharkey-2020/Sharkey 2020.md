## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41598-020-74742-1
- By Europe PMC's record: The spectral sensitivity of Drosophila photoreceptors. *Scientific reports*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7588446.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7588446.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41598-020-74742-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41598-020-74742-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 20 files, 3.6 MB. 17 are images (the article's figures among them).
- The other files: `41598_2020_74742_MOESM1_ESM.pdf`, `41598_2020_74742_MOESM2_ESM.xlsx`, `41598_2020_74742_MOESM3_ESM.xlsx`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41598_2020_74742_MOESM1_ESM.pdf` → `41598_2020_74742_MOESM1_ESM.md` beside it: 12,160 characters from 12 pages.
