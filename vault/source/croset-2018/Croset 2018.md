## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.34550
- By Europe PMC's record: Cellular diversity in the <i>Drosophila</i> midbrain revealed by single-cell transcriptomics. *eLife*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5927767.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5927767.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 6
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `elife-34550-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/34550/elife-34550-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 36 files, 23.2 MB. 32 are images (the article's figures among them).
- The other files: `elife-34550-fig1-data1.zip`, `elife-34550-fig1-data2.csv`, `elife-34550-fig2-data1.xlsx`, `elife-34550-transrepform.docx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilitySequencing data have been deposited in SRA under accession code SRP128516. Digital Expression Matrix is provided as supplementary file.The following dataset was generated:Croset VTreiber CDWaddell S2018Data from: Cellular diversity in the Drosophila midbrain revealed by single-cell transcriptomicshttps://www.ncbi.nlm.nih.gov/sra/SRP128516Publicly available at the NCBI Sequence Read Archive (accession no: SRP128516)"
- https://www.ncbi.nlm.nih.gov/sra/SRP128516: named in the statement; not fetched.
- https://www.ncbi.nlm.nih.gov/sra/SRP128516Publicly: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-34550-transrepform.docx` → `elife-34550-transrepform.md` beside it: 5,101 characters.
