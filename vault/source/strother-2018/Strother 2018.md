## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1073/pnas.1703090115
- By Europe PMC's record: Behavioral state modulates the ON visual motion pathway of <i>Drosophila</i>. *Proceedings of the National Academy of Sciences of the United States of America*, 2018. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC5776785.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5776785.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 16 files, 14.4 MB. 14 are images (the article's figures among them).
- The other files: `pnas.1703090115.sm01.mp4`, `pnas.201703090SI.pdf`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/pnas.201703090SI.pdf` → `pnas.201703090SI.md` beside it: 41,144 characters from 10 pages; 19 places to settle against the page. Compared with the pages: 2026-11-18. All 10 pages, by a helper: two formulas written in; 'females 16 d' corrected to '1-6 d'; W/m² and mW/mm²; the subscripts of the salts and the symbols of pages 3 and 4; Table S1 (15 rows) rebuilt, its cells having been shifted between rows. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
