## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature07843
- By Europe PMC's record: Distinct sensory representations of wind and near-field sound in the Drosophila brain. *Nature*, 2009. Open access: yes.
- Directory: paper/
    - `PMC2755041.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC2755041.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 5 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC2755041.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 5 files, 3.5 MB: `NIHMS103026-supplement-1.pdf`, `nihms103026f1.jpg`, `nihms103026f2.jpg`, `nihms103026f3.jpg`, `nihms103026f4.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS103026-supplement-1.pdf` → `NIHMS103026-supplement-1.md` beside it: 24,305 characters from 21 pages; 4 places to settle against the page.
