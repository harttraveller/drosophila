## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.3389/fnbeh.2014.00365
- By Europe PMC's record: Saccadic body turns in walking Drosophila. *Frontiers in behavioral neuroscience*, 2014. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC4205811.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4205811.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `fnbeh.2014.00365.pdf`: the journal's PDF, from https://www.frontiersin.org/articles/10.3389/fnbeh.2014.00365/pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 12 files, 1.1 MB. 10 are images (the article's figures among them).
- The other files: `Image1.PDF`, `Image2.PDF`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/Image1.PDF` → `Image1.md` beside it: 670 characters from 1 pages.
- `data/supplementary/Image2.PDF` → `Image2.md` beside it: 304 characters from 1 pages.
