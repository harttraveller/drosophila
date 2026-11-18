## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/ncomms14494
- By Europe PMC's record: Climbing favours the tripod gait over alternative faster insect gaits. *Nature communications*, 2017. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5321742.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5321742.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `ncomms14494.pdf`: the journal's PDF, from https://www.nature.com/articles/ncomms14494.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 38 files, 44.3 MB. 31 are images (the article's figures among them).
- The other files: `ncomms14494-s1.pdf`, `ncomms14494-s2.mov`, `ncomms14494-s3.mov`, `ncomms14494-s4.mov`, `ncomms14494-s5.mov`, `ncomms14494-s6.mov`, `ncomms14494-s7.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityGait data are provided in Supplementary Data. The remaining Webots, robotics and D. melanogaster data sets and code are available from the corresponding author on reasonable request."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/ncomms14494-s1.pdf` → `ncomms14494-s1.md` beside it: 11,444 characters from 17 pages; pages with almost no text: 17; 8 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1, 9, 10 and 12 to 17 of 17, by a helper. Three powers written as printed (1.236 x 10⁻⁵, 100 rad s⁻¹, 2.1 x 10⁻⁸ Nm). Tables 1 to 5 right in every cell; eight units right as they stood.
