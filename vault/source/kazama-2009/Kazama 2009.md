## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nn.2376
- By Europe PMC's record: Origins of correlated activity in an olfactory circuit. *Nature neuroscience*, 2009. Open access: yes.
- Directory: paper/
    - `PMC2751859.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC2751859.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 6, of which displayed: 5
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC2751859.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 9 files, 3.3 MB: `NIHMS131153-supplement-1.pdf`, `nihms131153f1.jpg`, `nihms131153f2.jpg`, `nihms131153f3.jpg`, `nihms131153f4.jpg`, `nihms131153f5.jpg`, `nihms131153f6.jpg`, `nihms131153f7.jpg`, `nihms131153f8.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS131153-supplement-1.pdf` → `NIHMS131153-supplement-1.md` beside it: 11,154 characters from 7 pages; 5 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 5 and 6 of 7, by a helper. Two dilutions, one range and two units: all right as they stood; nothing changed.
