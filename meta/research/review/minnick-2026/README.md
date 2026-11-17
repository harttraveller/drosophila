## Sources

Fetched: 2026-11-17

### Paper

- Link: https://arxiv.org/abs/2610.33881 (version 1, 24 October 2026, by the PDF's stamp; the index also gives PMC13738919, which Europe PMC does not serve as XML)
- Directory: paper/
    - `2610.33881.pdf`: the PDF from https://arxiv.org/pdf/2610.33881 (42 pages).
    - `2610.33881.md`: the transcription, made with `uv run transcribe pdf` (one dash restored; every number in it is in the PDF's text).
    - `source/2610.33881.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2610.33881, unpacked in `source/unpacked/` (26 files: the text in `introduction.tex`, `results.tex`, `discussion.tex`, `methods.tex`, `supplementary_body.tex`, `supplementary_tables.tex`, `captions.tex`; the figures). Nothing in it was run.
- **The two displayed equations (the neuron model, and the size of a synaptic step) are from the TeX source, not read from the page.** The converter had left them out. Each has a comment line saying so and its number as a tag; (1) and (2) stand after them in the PDF's text.
- 23 powers of ten written on the line were corrected ("P = 6.8 × 10-8" is 6.8 × 10^-8; "η = 10-5" is 10^-5). The source has the same 23, with the same exponents: thirteen of 10^-8, five of 10^-6, three of 10^-5, two of 10^-4.
- The millimetres of this paper are millimetres (distances and speeds of the walking fly); the tool lists 40 of them as possible micrometres, and none is.
- `2610.33881.source.md`: **the transcription to read for maths and tables**, made on 2026-11-17 from the authors' LaTeX source with `uv run transcribe tex` (pandoc; nothing of the source is run). Its inline maths, displayed equations and tables are the authors' own text, not read from the page. Citations are written as the numbers of the bibliography; figures, tables and equations carry the numbers LaTeX gives them, and the paper writes its figure and table numbers itself ("Supplementary Table 3"). Checked against the PDF: every number of two or more digits in it is in the PDF's text, and a LaTeX parser reads all 236 maths spans. Five of the eight supplementary tables are HTML tables, because they have cells that span rows or columns; all eight are there. It has no reference list (the source keeps it in a file pandoc does not read). The transcription from the PDF (`2610.33881.md`) is kept beside it: it has the reference list and the page's own order, and its inline maths is on the line as the PDF's text gives it.
- The tables of `2610.33881.md`, the transcription from the PDF, were not compared with the pages: take a table from `2610.33881.source.md`.

### Data and code

- The paper has no statement of where its code or data are (searched in the transcription and the TeX source for "availab", "github", "zenodo", "repository").
