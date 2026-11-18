## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1103/PhysRevLett.104.148101
- By Europe PMC's record: Fruit flies modulate passive wing pitching to generate in-flight turns. *Physical review letters*, 2010. Open access: no.
- Directory: paper/
    - `0910.0671.pdf`: a PDF from http://arxiv.org/pdf/0910.0671, a copy Europe PMC's record lists as free. It may be the accepted manuscript or a preprint and not the journal's pages.
    - `0910.0671.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **Not compared with the pages**: a PDF's text can give signs, tables and formulas wrongly.
    - `source/0910.0671.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/0910.0671, unpacked in `source/unpacked/` (5 files). Nothing in it was run.
    - `0910.0671.source.md`: **the transcription to read for maths and tables**, made from the authors' LaTeX (`bergoureport.tex`) with `uv run transcribe tex`. Its maths and tables are the authors' own text, not read from the page. What the tool reported:
        - citations written as numbers: 18
        - citation keys that no bibliography has: 0
        - references to figures, tables and equations written as numbers: 24
        - figures: 4; tables: 0; numbered equations: 4
        - HTML left in the Markdown (tables with spanning cells): 0
        - maths that does not parse as LaTeX: 0
