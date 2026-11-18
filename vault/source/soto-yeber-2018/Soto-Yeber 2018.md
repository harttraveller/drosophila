## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pone.0209917
- By Europe PMC's record: The behavior of adult Drosophila in the wild. *PloS one*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6312304.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6312304.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `journal.pone.0209917-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/plosone/article/file?id=10.1371/journal.pone.0209917&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 35 files, 2.3 MB. 32 are images (the article's figures among them).
- The other files: `pone.0209917.s001.doc`, `pone.0209917.s002.docx`, `pone.0209917.s003.docx`.

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityAll relevant data are within the manuscript and its Supporting Information files. Data Availability StatementAll relevant data are within the manuscript and its Supporting Information files."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/pone.0209917.s001.doc` → `pone.0209917.s001.md` beside it: 1,208 characters.
- `data/supplementary/pone.0209917.s002.docx` → `pone.0209917.s002.md` beside it: 11,322 characters.
- `data/supplementary/pone.0209917.s003.docx` → `pone.0209917.s003.md` beside it: 4,528 characters.
