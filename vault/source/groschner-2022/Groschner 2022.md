## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-022-04428-3
- By Europe PMC's record: A biophysical account of multiplication by a single neuron. *Nature*, 2022. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC8891015.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8891015.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 3
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-022-04428-3.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-022-04428-3.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 49 files, 16.9 MB. 33 are images (the article's figures among them).
- The other files: `41586_2022_4428_MOESM10_ESM.xlsx`, `41586_2022_4428_MOESM11_ESM.xlsx`, `41586_2022_4428_MOESM12_ESM.xlsx`, `41586_2022_4428_MOESM13_ESM.xlsx`, `41586_2022_4428_MOESM14_ESM.xlsx`, `41586_2022_4428_MOESM15_ESM.xlsx`, `41586_2022_4428_MOESM16_ESM.xlsx`, `41586_2022_4428_MOESM1_ESM.pdf`, `41586_2022_4428_MOESM2_ESM.pdf`, `41586_2022_4428_MOESM3_ESM.xlsx`, `41586_2022_4428_MOESM4_ESM.xlsx`, `41586_2022_4428_MOESM5_ESM.xlsx`, `41586_2022_4428_MOESM6_ESM.xlsx`, `41586_2022_4428_MOESM7_ESM.xlsx`, `41586_2022_4428_MOESM8_ESM.xlsx`, `41586_2022_4428_MOESM9_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at the Edmond Open Research Data Repository of the Max Planck Society (10.17617/3.8g). Source data are provided with this paper. Code availabilityCustom-written code is available at the Edmond Open Research Data Repository of the Max Planck Society (10.17617/3.8g)."
- 10.17617/3.8g: Dataverse (edmond.mpg.de): fetched into `data/dataverse-3.8g/`: 74 files, 5,640 MB, sizes as recorded

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2022_4428_MOESM1_ESM.pdf` → `41586_2022_4428_MOESM1_ESM.md` beside it: 16,316 characters from 6 pages; 159 places to settle against the page.
- `data/supplementary/41586_2022_4428_MOESM2_ESM.pdf` → `41586_2022_4428_MOESM2_ESM.md` beside it: 3 characters from 3 pages; pages with almost no text: 1, 2, 3.
