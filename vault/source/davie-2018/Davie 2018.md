## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cell.2018.05.057
- By Europe PMC's record: A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain. *Cell*, 2018. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC6086935.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6086935.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 36 files, 40.8 MB. 30 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc2.xlsx`, `mmc3.xlsx`, `mmc4.xlsx`, `mmc5.xlsx`, `mmc6.pdf`.

### Data and code

- The article's own statement, as the file has it: "Contact for Reagent and Resource SharingFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Stein Aerts (stein.aerts@kuleuven.vib.be). Data and Software AvailabilitySCope is available online at http://scope.aertslab.org, and the code is released as open source code on Github. The scRNA-seq data has been deposited in GEO under accession code GEO: GSE107451. SCENIC for Drosophila is available at http://scenic.aertslab.org."
- http://mailto:stein.aerts@kuleuven.vib.be: named in the statement; not fetched.
- http://scope.aertslab.org: named in the statement; not fetched.
- http://ncbi-geo:GSE107451: named in the statement; not fetched.
- http://scenic.aertslab.org: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 20,554 characters from 3 pages.
- `data/supplementary/mmc6.pdf` → `mmc6.md` beside it: 9,772 characters from 88 pages; pages with almost no text: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 1. Compared with the pages: 2026-11-18. Pages 1, 3, 36, 42, 72 and 88 of 88, by a helper: the document is 87 plots, one for each cluster, with no text but their titles. Nothing to correct; the 20 signs the PDF's text lost are the minus signs of axis labels, which are not in the Markdown. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
