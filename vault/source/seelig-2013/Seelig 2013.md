## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature12601
- By Europe PMC's record: Feature detection and orientation tuning in the Drosophila central complex. *Nature*, 2013. Open access: yes.
- Directory: paper/
    - `PMC3830704.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC3830704.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 7, of which displayed: 7
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 19 files, 19.1 MB. 18 are images (the article's figures among them).
- The other files: `NIHMS518347-supplement-1.docx`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS518347-supplement-1.docx` → `NIHMS518347-supplement-1.md` beside it: 1,799 characters.
