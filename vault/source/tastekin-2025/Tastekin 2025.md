## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1101/2025.08.25.671815
- By Europe PMC's record: Connectomics Reveals a Feed-Forward Swallowing Circuit Driving Protein Appetite **, 2025. Open access: no, licence cc by-nc-nd.
- Directory: paper/
    - `PMC12407811.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC12407811.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 15 files, 5.4 MB. 14 are images (the article's figures among them).
- The other files: `media-1.pdf`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/media-1.pdf` → `media-1.md` beside it: 2,311 characters from 19 pages; pages with almost no text: 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, .
