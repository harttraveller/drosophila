## Sources

Fetched: 2026-11-17

### Paper

- Link: https://arxiv.org/abs/2609.38665 (version 1, 29 September 2026, by the PDF's stamp)
- Directory: paper/
    - `2609.38665.pdf`: the PDF from https://arxiv.org/pdf/2609.38665 (33 pages).
    - `2609.38665.md`: the transcription, made with `uv run transcribe pdf` (three dashes restored; every number in it is in the PDF's text).
    - `source/2609.38665.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2609.38665, unpacked in `source/unpacked/` (13 files: `main.tex`, two generated `.tex` files of captions and tables, the figures as PDF). Nothing in it was run.
- **The 15 displayed equations of the transcription are from the TeX source, not read from the page.** The converter had left them out (16 placeholders: the six conditions of equation (10) had been set as two). Each has a comment line saying where it is from, and its number as a tag; the numbers (1) to (15) are in the PDF's text in that order. One change of notation: the source's `\mathds{1}` (the indicator) is written `\mathbb{1}`, which Markdown's maths knows.
- Two powers of ten written on the line were corrected from the source ("10-4 to 10-1.5" is 10^-4 to 10^-1.5; "1.1 × 10-16" is 1.1 × 10^-16).
- `2609.38665.source.md`: **the transcription to read for maths and tables**, made on 2026-11-17 from the authors' LaTeX source with `uv run transcribe tex` (pandoc; nothing of the source is run). Its inline maths, displayed equations and tables are the authors' own text, not read from the page. Citations are written as the numbers of the bibliography; figures, tables and equations carry the numbers LaTeX gives them, counted through the supplement's restart (Fig. 1 to 5, Supplementary Fig. 1 to 4, Supplementary Table 1 to 9, equations (1) to (15)), and they agree with the PDF's captions. Checked against the PDF: every number of two or more digits in it is in the PDF's text, and a LaTeX parser reads all 789 maths spans. Two of the nine tables are HTML tables, because they have cells that span columns. The figures are not shown in it (the source draws them through a macro). The transcription from the PDF (`2609.38665.md`) is kept beside it: it has the reference list and the page's own order, and its inline maths is on the line as the PDF's text gives it.
- The nine tables of `2609.38665.md`, the transcription from the PDF, were not compared with the pages: take a table from `2609.38665.source.md`.

### Data and code

- None is out yet. The paper says the extracted subnetworks, the rewired networks, the simulation outputs, the analysis tables, the pre-registration documents and the code "will be deposited in a public repository upon publication".
