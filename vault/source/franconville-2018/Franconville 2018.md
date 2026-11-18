## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.37017
- By Europe PMC's record: Building a functional connectome of the <i>Drosophila</i> central complex. *eLife*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6150698.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6150698.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 96, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 14
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC6150698.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `elife-37017-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/37017/elife-37017-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 40 files, 13.8 MB. 32 are images (the article's figures among them).
- The other files: `elife-37017-fig3-video1-pmcvs_normal.mp4`, `elife-37017-fig3-video1.mp4`, `elife-37017-fig3-video2-pmcvs_normal.mp4`, `elife-37017-fig3-video2.mp4`, `elife-37017-fig3-video3-pmcvs_normal.mp4`, `elife-37017-fig3-video3.mp4`, `elife-37017-supp1.csv`, `elife-37017-transrepform.docx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll the data generated or analyzed during this study are freely available for exploration at: https://romainfr.github.io/CX-Functional-Website/ All code and data are available at: https://osf.io/vsa3z/The following dataset was generated:Franconville R, author. Central complex functional connectivity. 2018 https://osf.io/vsa3z/ Publicly available at the Open Science Framework (DOI 10.17605/OSF.IO/VSA3Z | ARK c7605/osf.io/vsa3z) Data Availability StatementAll the data generated or analyzed during this study are freely available for exploration at: https://romainfr.github.io/CX-Functional-Website/ All code and data are available at: https://osf.io/vsa3z/The following dataset was generated:Franconville R, author. Central complex functional connectivity. 2018 https://osf.io/vsa3z/ Publicly available at the Open Science Framework (DOI 10.17605/OSF.IO/VSA3Z | ARK c7605/osf.io/vsa3z)"
- https://romainfr.github.io/CX-Functional-Website/: not a kind of address the program fetches.
- https://osf.io/vsa3z/: OSF project vsa3z: fetched into `data/osf-vsa3z/`: 12 files, 188 MB, each with the record's md5
- https://osf.io/vsa3z/The: OSF project vsa3z: fetched into `data/osf-vsa3z/`: 12 files, 188 MB, each with the record's md5
- 10.17605/OSF.IO/VSA3Z: OSF project vsa3z: fetched into `data/osf-vsa3z/`: 12 files, 188 MB, each with the record's md5

### Still wanted

- https://romainfr.github.io/CX-Functional-Website/: to be looked at by hand

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-37017-transrepform.docx` → `elife-37017-transrepform.md` beside it: 4,562 characters.
