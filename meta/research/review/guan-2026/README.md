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
- **Inline maths in the transcription is as the PDF's text gives it**, with subscripts and superscripts on the line and brackets lost ("ν ∗ i" for ν_i^*). For any formula, read `source/unpacked/main.tex`.
- The tables were not compared with the pages; `source/unpacked/generated/si_tables.tex` has them as the authors wrote them.

### Data and code

- None is out yet. The paper says the extracted subnetworks, the rewired networks, the simulation outputs, the analysis tables, the pre-registration documents and the code "will be deposited in a public repository upon publication".
