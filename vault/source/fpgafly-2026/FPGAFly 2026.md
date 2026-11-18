## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://arxiv.org/abs/2610.38118
- By Europe PMC's record: Reply to Letter to the Editor: "Critical Appraisal of Caval Valve Implantation Procedure in 7 Cases of Torrential Tricuspid Regurgitation". *Anatolian journal of cardiology*, 2025. Open access: no.
- Directory: paper/
    - `2610.38118.pdf`: arXiv's PDF, from https://arxiv.org/pdf/2610.38118
    - `2610.38118.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **Not compared with the pages**: a PDF's text can give signs, tables and formulas wrongly.
    - `source/2610.38118.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2610.38118, unpacked in `source/unpacked/` (5 files). Nothing in it was run.
    - `2610.38118.source.md`: **the transcription to read for maths and tables**, made from the authors' LaTeX (`main.tex`) with `uv run transcribe tex`. Its maths and tables are the authors' own text, not read from the page. What the tool reported:
        - citations written as numbers: 33
        - citation keys that no bibliography has: 0
        - references to figures, tables and equations written as numbers: 12
        - figures: 3; tables: 2; numbered equations: 2
        - HTML left in the Markdown (tables with spanning cells): 2
        - maths that does not parse as LaTeX: 0
