## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-018-0732-8
- By Europe PMC's record: Distinct activity-gated pathways mediate attraction and aversion to CO<sub>2</sub> in Drosophila. *Nature*, 2018. Open access: yes.
- Directory: paper/
    - `PMC6314688.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6314688.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 9, of which displayed: 5
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC6314688.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 19 files, 22.1 MB: `NIHMS1509551-supplement-1.docx`, `NIHMS1509551-supplement-Reporting_summary.pdf`, `NIHMS1509551-supplement-Statistics_and_Reproducibility.docx`, `NIHMS1509551-supplement-video_2.mov`, `NIHMS1509551-supplement-video_3.mov`, `nihms-1509551-f0001.jpg`, `nihms-1509551-f0002.jpg`, `nihms-1509551-f0003.jpg`, `nihms-1509551-f0004.jpg`, `nihms-1509551-f0005.jpg`, `nihms-1509551-f0006.jpg`, `nihms-1509551-f0007.jpg`, `nihms-1509551-f0008.jpg`, `nihms-1509551-f0009.jpg`, `nihms-1509551-f0010.jpg`, `nihms-1509551-f0011.jpg`, `nihms-1509551-f0012.jpg`, `nihms-1509551-f0013.jpg`, `nihms-1509551-f0014.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 0 are images (the article's figures among them).
- The other files: `NIHMS1509551-supplement-video_1.mov`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS1509551-supplement-1.docx` → `NIHMS1509551-supplement-1.md` beside it: 4,258 characters.
- `data/pmc/NIHMS1509551-supplement-Reporting_summary.pdf` → `NIHMS1509551-supplement-Reporting_summary.md` beside it: 6,360 characters from 2 pages.
- `data/pmc/NIHMS1509551-supplement-Statistics_and_Reproducibility.docx` → `NIHMS1509551-supplement-Statistics_and_Reproducibility.md` beside it: 42,435 characters.
