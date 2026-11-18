## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41593-019-0444-x
- By Europe PMC's record: A neural heading estimate is compared with an internal goal to guide oriented navigation. *Nature neuroscience*, 2019. Open access: yes.
- Directory: paper/
    - `PMC7688015.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7688015.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC7688015.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 14 files, 59.0 MB: `NIHMS1531025-supplement-Suppl_1.pdf`, `NIHMS1531025-supplement-Suppl_2.doc`, `NIHMS1531025-supplement-Video_1.mov`, `NIHMS1531025-supplement-Video_2.mov`, `NIHMS1531025-supplement-Video_3.mov`, `NIHMS1531025-supplement-Video_4.mov`, `nihms-1531025-f0001.jpg`, `nihms-1531025-f0002.jpg`, `nihms-1531025-f0003.jpg`, `nihms-1531025-f0004.jpg`, `nihms-1531025-f0005.jpg`, `nihms-1531025-f0006.jpg`, `nihms-1531025-f0007.jpg`, `nihms-1531025-f0008.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

### Data and code

- The article's own statement, as the file has it: "Code availability.Code is available from the corresponding author upon request. Data availabilityThe data that support the findings of this study are available from the corresponding author upon request."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS1531025-supplement-Suppl_1.pdf` → `NIHMS1531025-supplement-Suppl_1.md` beside it: 23,055 characters from 6 pages.
- `data/pmc/NIHMS1531025-supplement-Suppl_2.doc` → `NIHMS1531025-supplement-Suppl_2.md` beside it: 6,836,957 characters.
