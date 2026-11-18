## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature24626
- By Europe PMC's record: Ultra-selective looming detection from radial motion opponency. *Nature*, 2017. Open access: yes.
- Directory: paper/
    - `PMC7457385.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7457385.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 11, of which displayed: 4
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 36 files, 10.3 MB. 30 are images (the article's figures among them).
- The other files: `NIHMS912463-supplement-1.pdf`, `NIHMS912463-supplement-2.docx`, `NIHMS912463-supplement-912463_SuppTable1.pdf`, `NIHMS912463-supplement-912463_SuppTable2.pdf`, `NIHMS912463-supplement-912463_SuppTable3.pdf`, `NIHMS912463-supplement-912463_SuppVideo1.mov`.

### Data and code

- The article's own statement, as the file has it: "Data and code availabilityAll imaging data and analysis code are available upon reasonable request from the authors. Representative image stacks used for anatomical analyses are available from http://splitgal4.janelia.org/cgi-bin/splitgal4.cgi Data Availability StatementAll imaging data and analysis code are available upon reasonable request from the authors. Representative image stacks used for anatomical analyses are available from http://splitgal4.janelia.org/cgi-bin/splitgal4.cgi"
- http://splitgal4.janelia.org/cgi-bin/splitgal4.cgi: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHMS912463-supplement-1.pdf` → `NIHMS912463-supplement-1.md` beside it: 6,966 characters from 2 pages; 6 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 2 of 2, by a helper. The journal's reporting form. Six dilutions: all right as they stood; nothing changed.
- `data/supplementary/NIHMS912463-supplement-2.docx` → `NIHMS912463-supplement-2.md` beside it: 741 characters.
- `data/supplementary/NIHMS912463-supplement-912463_SuppTable1.pdf` → `NIHMS912463-supplement-912463_SuppTable1.md` beside it: 2,506 characters from 1 pages. Compared with the pages: 2026-11-18. The one page, by a helper: the table of genotypes rewritten, 12 rows, the PDF's text having given hyphens as 1 and spaces as 8. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/NIHMS912463-supplement-912463_SuppTable2.pdf` → `NIHMS912463-supplement-912463_SuppTable2.md` beside it: 37,895 characters from 1 pages.
- `data/supplementary/NIHMS912463-supplement-912463_SuppTable3.pdf` → `NIHMS912463-supplement-912463_SuppTable3.md` beside it: 17,845 characters from 1 pages.
