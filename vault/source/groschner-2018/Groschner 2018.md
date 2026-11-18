## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cell.2018.03.075
- By Europe PMC's record: Dendritic Integration of Sensory Evidence in Perceptual Decision-Making. *Cell*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5947940.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5947940.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 5, of which displayed: 4
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 31 files, 4.9 MB. 30 are images (the article's figures among them).
- The other files: `mmc1.pdf`.

### Data and code

- The article's own statement, as the file has it: "Contact for Reagent and Resource SharingRequests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Gero Miesenböck (gero.miesenboeck@cncb.ox.ac.uk)."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 24,888 characters from 6 pages.
