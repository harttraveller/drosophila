## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.3389/fnbeh.2014.00254
- By Europe PMC's record: Hygienic grooming is induced by contact chemicals in Drosophila melanogaster. *Frontiers in behavioral neuroscience*, 2014. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC4107972.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4107972.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `fnbeh.2014.00254.pdf`: the journal's PDF, from https://www.frontiersin.org/articles/10.3389/fnbeh.2014.00254/pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 15 files, 32.9 MB. 12 are images (the article's figures among them).
- The other files: `DataSheet1.DOCX`, `Video1.AVI`, `Video2.AVI`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/DataSheet1.DOCX` → `DataSheet1.md` beside it: 11,528 characters.
