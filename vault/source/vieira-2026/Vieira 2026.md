## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1073/pnas.2610600123
- By Europe PMC's record: Distribution and voltage dependence of ion channels shape single-neuron computations. *Proceedings of the National Academy of Sciences of the United States of America*, 2026. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC13643278.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13643278.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 11 files, 11.1 MB. 5 are images (the article's figures among them).
- The other files: `pnas.2610600123.sapp.pdf`, `pnas.2610600123fig01.webp`, `pnas.2610600123fig02.webp`, `pnas.2610600123fig03.webp`, `pnas.2610600123fig04.webp`, `pnas.2610600123fig05.webp`.

### Data and code

- The article's own statement, as the file has it: "Data, Materials, and Software Availability.tiff, .pkl, .npy, .py, .ipynb, .csv, and .txt data have been deposited in Zenodo (https://doi.org/10.5281/zenodo.20752905). Previously published data were used for this work (21, 22)."
- https://doi.org/10.5281/zenodo.20752905: Zenodo record 20752905: fetched into `data/zenodo-20752905/`: 7 files, 2,895 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/pnas.2610600123.sapp.pdf` → `pnas.2610600123.sapp.md` beside it: 36,264 characters from 14 pages; 14 places to settle against the page. Compared with the pages: 2026-11-18. All 14 pages, by a helper: two formulas written in (pages 2 and 3); cm², the symbols of the model's parameters and the subscripts of the salts written as printed; the two fit functions of page 6 written as the page has them, their exponents without a fraction bar. Tables S1 and S2 right in every cell. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
