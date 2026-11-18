## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature09011
- By Europe PMC's record: The molecular basis for water taste in Drosophila. *Nature*, 2010. Open access: yes.
- Directory: paper/
    - `PMC2865571.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC2865571.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC2865571.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 10 files, 41.1 MB: `NIHMS188477-supplement-1.pdf`, `NIHMS188477-supplement-2.doc`, `NIHMS188477-supplement-4.pdf`, `NIHMS188477-supplement-5.pdf`, `NIHMS188477-supplement-6.pdf`, `NIHMS188477-supplement-7.tif`, `nihms-188477-f0001.jpg`, `nihms-188477-f0002.jpg`, `nihms-188477-f0003.jpg`, `nihms-188477-f0004.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 0 are images (the article's figures among them).
- The other files: `NIHMS188477-supplement-3.doc`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS188477-supplement-1.pdf` → `NIHMS188477-supplement-1.md` beside it: 11,971 characters from 7 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 3, 5, 6 and 7 of 7, by a helper. Four rows of Table S1 whose two cells the converter had run together are split; the 32 rows of the table are right. Three dilutions and one range were right as they stood.
- `data/pmc/NIHMS188477-supplement-2.doc` → `NIHMS188477-supplement-2.md` beside it: 212 characters.
- `data/pmc/NIHMS188477-supplement-4.pdf` → `NIHMS188477-supplement-4.md` beside it: 126 characters from 1 pages; pages with almost no text: 1.
- `data/pmc/NIHMS188477-supplement-5.pdf` → `NIHMS188477-supplement-5.md` beside it: 254 characters from 1 pages; pages with almost no text: 1.
- `data/pmc/NIHMS188477-supplement-6.pdf` → `NIHMS188477-supplement-6.md` beside it: 254 characters from 1 pages; pages with almost no text: 1.
- `data/supplementary/NIHMS188477-supplement-3.doc`: not transcribed (the transcription failed).
