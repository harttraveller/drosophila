## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pone.0266064
- By Europe PMC's record: Synaptic counts approximate synaptic contact area in Drosophila. *PloS one*, 2022. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC8979427.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8979427.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `journal.pone.0266064-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/plosone/article/file?id=10.1371/journal.pone.0266064&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 15 files, 2.8 MB. 12 are images (the article's figures among them).
- The other files: `pone.0266064.s001.zip`, `pone.0266064.s002.zip`, `pone.0266064.s003.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityThe supplemental material contains all the data tables and software scripts necessary to reproduce the figures. The raw data (volume electron microscopy of a whole Drosophila larval first instar central nervous system and associated reconstructed neurons) is accessible at the Virtual Fly Brain repository available online via the CATMAID web-based software at https://l1em.catmaid.virtualflybrain.org/?pid=1."
- https://l1em.catmaid.virtualflybrain.org/?pid=1: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/pone.0266064.s003.pdf` → `pone.0266064.s003.md` beside it: 8,609 characters from 4 pages.
