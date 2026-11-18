## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature10131
- By Europe PMC's record: Visual place learning in Drosophila melanogaster. *Nature*, 2011. Open access: yes.
- Directory: paper/
    - `PMC3169673.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC3169673.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 15 files, 15.8 MB. 8 are images (the article's figures among them).
- The other files: `NIHMS313094-supplement-01.pdf`, `NIHMS313094-supplement-1.doc`, `NIHMS313094-supplement-2.pdf`, `NIHMS313094-supplement-3.pdf`, `NIHMS313094-supplement-4.avi`, `NIHMS313094-supplement-5.avi`, `NIHMS313094-supplement-6.avi`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS313094-supplement-01.pdf` → `NIHMS313094-supplement-01.md` beside it: 15,162 characters from 8 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1, 6, 7 and 8 of 8, by a helper. Four units: all right as they stood; nothing changed. The PDF's text has six lines of a figure legend on page 1 that the page does not show; they are not in the Markdown.
- `data/supplementary/NIHMS313094-supplement-1.doc` → `NIHMS313094-supplement-1.md` beside it: 978 characters.
- `data/supplementary/NIHMS313094-supplement-2.pdf` → `NIHMS313094-supplement-2.md` beside it: 12,048 characters from 10 pages; 2 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 7 of 10, by a helper. Two units: all right as they stood; nothing changed.
- `data/supplementary/NIHMS313094-supplement-3.pdf` → `NIHMS313094-supplement-3.md` beside it: 126 characters from 1 pages; pages with almost no text: 1.
