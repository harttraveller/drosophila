## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature14446
- By Europe PMC's record: Neural dynamics for landmark orientation and angular path integration. *Nature*, 2015. Open access: yes.
- Directory: paper/
    - `PMC4704792.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4704792.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 37 files, 97.6 MB. 28 are images (the article's figures among them).
- The other files: `NIHMS680093-supplement-1.docx`, `NIHMS680093-supplement-12.mp4`, `NIHMS680093-supplement-13.mp4`, `NIHMS680093-supplement-14.mp4`, `NIHMS680093-supplement-15.mp4`, `NIHMS680093-supplement-16.mp4`, `NIHMS680093-supplement-17.mp4`, `NIHMS680093-supplement-18.mp4`, `NIHMS680093-supplement-19.mp4`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS680093-supplement-1.docx` → `NIHMS680093-supplement-1.md` beside it: 6,577 characters.
