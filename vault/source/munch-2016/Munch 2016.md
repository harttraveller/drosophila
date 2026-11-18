## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/srep21841
- By Europe PMC's record: DoOR 2.0--Comprehensive Mapping of Drosophila melanogaster Odorant Responses. *Scientific reports*, 2016. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC4766438.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4766438.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 5 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC4766438.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `srep21841.pdf`: the journal's PDF, from https://www.nature.com/articles/srep21841.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 14 files, 1.1 MB. 13 are images (the article's figures among them).
- The other files: `srep21841-s1.pdf`.

### Data and code

- No statement on data or code was found in the text.
- http://neuro.uni.kn/DoOR: not a kind of address the program fetches.
- https://github.com/ropensci/DoOR.data: cloned into `repo/DoOR.data/` at db323a496577c4b4a72b5c2fcd1859e07521ffb5 (2026-07-17), 7 MB, no licence file. Not run.

### Still wanted

- http://neuro.uni.kn/DoOR: to be looked at by hand

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/srep21841-s1.pdf` → `srep21841-s1.md` beside it: 141,761 characters from 9 pages.
