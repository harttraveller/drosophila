## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nn.2725
- By Europe PMC's record: Biophysical mechanisms underlying olfactory receptor neuron dynamics. *Nature neuroscience*, 2011. Open access: yes.
- Directory: paper/
    - `PMC3030680.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC3030680.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 4, of which displayed: 4
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 1
        -     ∕
        - maths that does not parse as LaTeX: 0
    - `PMC3030680.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 9 files, 5.0 MB: `NIHMS255183-supplement-1.pdf`, `nihms-255183-f0001.jpg`, `nihms-255183-f0002.jpg`, `nihms-255183-f0003.jpg`, `nihms-255183-f0004.jpg`, `nihms-255183-f0005.jpg`, `nihms-255183-f0006.jpg`, `nihms-255183-f0007.jpg`, `nihms-255183-f0008.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS255183-supplement-1.pdf` → `NIHMS255183-supplement-1.md` beside it: 18,750 characters from 8 pages; 6 places to settle against the page.
