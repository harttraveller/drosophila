## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41593-017-0046-4
- By Europe PMC's record: Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila. *Nature neuroscience*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5967973.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5967973.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 44, of which displayed: 11
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41593-017-0046-4.pdf`: the journal's PDF, from https://www.nature.com/articles/s41593-017-0046-4.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 14 files, 12.7 MB. 12 are images (the article's figures among them).
- The other files: `NIHMS919456-supplement-1.docx`, `NIHMS919456-supplement-2.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityThe data used to generate the primary results of this study are available here: https://doi.org/10.25378/janelia.5576101The split-GAL4 driver used to target T4 cells (SS02344: VT015785-p65ADZp (attP40); R42F06-ZpGdbd (attP2)) generously provided by Aljoscha Nern in Gerry Rubin’s lab (line details with expression data available from http://splitgal4.janelia.org/).A Life Science Reporting Summary is included. Code AvailabilityThe essential code used to generate the primary results and conduct the simulations for this study are available here: https://figshare.com/projects/Gruntman_et_al_2017_Data/26347"
- https://doi.org/10.25378/janelia.5576101: figshare record 5576101: fetched into `data/figshare-5576101/`: 1 files, 2,708 MB, each with the record's md5
- http://splitgal4.janelia.org/: named in the statement; not fetched.
- https://doi.org/10.25378/janelia.5576101The: figshare record 5576101: fetched into `data/figshare-5576101/`: 1 files, 2,708 MB, each with the record's md5
- https://figshare.com/projects/Gruntman_et_al_2017_Data/26347: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS919456-supplement-1.docx` → `NIHMS919456-supplement-1.md` beside it: 69,398 characters.
- `data/supplementary/NIHMS919456-supplement-2.pdf` → `NIHMS919456-supplement-2.md` beside it: 2,571 characters from 1 pages.
