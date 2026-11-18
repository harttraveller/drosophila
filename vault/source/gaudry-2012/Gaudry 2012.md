## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nature11747
- By Europe PMC's record: Asymmetric neurotransmitter release enables rapid odour lateralization in Drosophila. *Nature*, 2013. Open access: yes.
- Directory: paper/
    - `PMC3590906.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC3590906.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC3590906.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 5 files, 2.1 MB: `NIHMS420147-supplement.pdf`, `nihms-420147-f0001.jpg`, `nihms-420147-f0002.jpg`, `nihms-420147-f0003.jpg`, `nihms-420147-f0004.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS420147-supplement.pdf` → `NIHMS420147-supplement.md` beside it: 33,939 characters from 11 pages; 11 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 2 to 5, 9 and 10 of 11, by a helper. Three powers of ten written as printed (10⁻², 10⁻³). Four dilutions and seven units right as they stood.
