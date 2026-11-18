## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-018-05875-1
- By Europe PMC's record: Speed dependent descending control of freezing behavior in Drosophila melanogaster. *Nature communications*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6135764.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6135764.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41467-018-05875-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-018-05875-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 19 files, 33.8 MB. 12 are images (the article's figures among them).
- The other files: `41467_2018_5875_MOESM1_ESM.pdf`, `41467_2018_5875_MOESM2_ESM.pdf`, `41467_2018_5875_MOESM3_ESM.pdf`, `41467_2018_5875_MOESM4_ESM.avi`, `41467_2018_5875_MOESM5_ESM.avi`, `41467_2018_5875_MOESM6_ESM.avi`, `41467_2018_5875_MOESM7_ESM.avi`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe data that support the findings of this study and the code used for analysis are available from the corresponding author upon reasonable request. Data Availability StatementThe data that support the findings of this study and the code used for analysis are available from the corresponding author upon reasonable request."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2018_5875_MOESM1_ESM.pdf` → `41467_2018_5875_MOESM1_ESM.md` beside it: 5,898 characters from 7 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 2, 3 and 5 of 7, by a helper. Two powers written as printed (pix s⁻¹, mm s⁻¹); three other places right as they stood.
- `data/supplementary/41467_2018_5875_MOESM2_ESM.pdf` → `41467_2018_5875_MOESM2_ESM.md` beside it: 57,019 characters from 20 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 19 of 20, by a helper. The correspondence with the reviewers. One formula of the running text written as maths ($f(x) = a e^{(bx - c)} + d$); one unit right as it stood.
- `data/supplementary/41467_2018_5875_MOESM3_ESM.pdf` → `41467_2018_5875_MOESM3_ESM.md` beside it: 1,037 characters from 1 pages.
