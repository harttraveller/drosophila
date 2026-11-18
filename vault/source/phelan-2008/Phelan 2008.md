## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2008.10.067
- By Europe PMC's record: Molecular mechanism of rectification at identified electrical synapses in the Drosophila giant fiber system. *Current biology : CB*, 2008. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC2663713.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC2663713.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 9 files, 2.0 MB. 8 are images (the article's figures among them).
- The other files: `mmc1.pdf`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 31,416 characters from 10 pages; 9 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1, 2 and 5 to 8 of 10, by a helper. Nine dilutions and Tables S1 to S3, cell by cell: all right as they stood; nothing changed.
