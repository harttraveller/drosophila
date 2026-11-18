## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nn.3895
- By Europe PMC's record: Synaptic and circuit mechanisms promoting broadband transmission of olfactory stimulus dynamics. *Nature neuroscience*, 2015. Open access: yes.
- Directory: paper/
    - `PMC4289142.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4289142.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 5, of which displayed: 5
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC4289142.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 9 files, 2.1 MB: `NIHMS642753-supplement-1.doc`, `NIHMS642753-supplement-2.pdf`, `nihms642753f1.jpg`, `nihms642753f2.jpg`, `nihms642753f3.jpg`, `nihms642753f4.jpg`, `nihms642753f5.jpg`, `nihms642753f6.jpg`, `nihms642753f8.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS642753-supplement-1.doc` → `NIHMS642753-supplement-1.md` beside it: 12,216 characters.
- `data/pmc/NIHMS642753-supplement-2.pdf` → `NIHMS642753-supplement-2.md` beside it: 27,672 characters from 10 pages. Compared with the pages: 2026-11-18. All 10 pages, by a helper: the document is the journal's reporting checklist. Nothing to correct; both tables of statistics right. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
