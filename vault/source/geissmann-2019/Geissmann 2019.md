## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1126/sciadv.aau9253
- By Europe PMC's record: Most sleep does not serve a vital function: Evidence from <i>Drosophila melanogaster</i>. *Science advances*, 2019. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6382397.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6382397.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 11, of which displayed: 10
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 16 files, 33.1 MB. 12 are images (the article's figures among them).
- The other files: `aau9253_Figure_S1.pdf`, `aau9253_Movie_S1.mov`, `aau9253_SM.pdf`, `supp_5_2_eaau9253__index.html`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/aau9253_Figure_S1.pdf` → `aau9253_Figure_S1.md` beside it: 14,936 characters from 89 pages.
- `data/supplementary/aau9253_SM.pdf` → `aau9253_SM.md` beside it: 4,451 characters from 7 pages.
