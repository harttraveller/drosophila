## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1186/1741-7007-11-11
- By Europe PMC's record: Multi-channel acoustic recording and automated analysis of Drosophila courtship songs. *BMC biology*, 2013. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC3599446.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC3599446.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `1741-7007-11-11.pdf`: the journal's PDF, from https://link.springer.com/content/pdf/10.1186/1741-7007-11-11.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 18 files, 5.5 MB. 12 are images (the article's figures among them).
- The other files: `1741-7007-11-11-S1.pdf`, `1741-7007-11-11-S2.pdf`, `1741-7007-11-11-S3.pdf`, `1741-7007-11-11-S4.ZIP`, `1741-7007-11-11-S5.ZIP`, `1741-7007-11-11-S6.ZIP`.

### Data and code

- The article's own statement, as the file has it: "Data and software availabilityThe raw data from all recordings analyzed in the paper are available as .wav files [43] and the open-source MatLab software suite FlySongSegmenter is freely available [44]."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/1741-7007-11-11-S1.pdf` → `1741-7007-11-11-S1.md` beside it: 13,419 characters from 11 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1, 3 and 4 of 11, by a helper. A parts list and assembly instructions. One unit and both parts tables: all right as they stood; nothing changed.
- `data/supplementary/1741-7007-11-11-S2.pdf` → `1741-7007-11-11-S2.md` beside it: 9,258 characters from 5 pages.
- `data/supplementary/1741-7007-11-11-S3.pdf` → `1741-7007-11-11-S3.md` beside it: 22,777 characters from 13 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 4 and 8 of 13, by a helper. Four units (mm) and Table S1: all right as they stood; nothing changed.
