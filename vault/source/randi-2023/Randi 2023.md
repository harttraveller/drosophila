## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-023-06683-4
- By Europe PMC's record: Neural signal propagation atlas of Caenorhabditis elegans. *Nature*, 2023. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC10632145.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC10632145.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 25, of which displayed: 5
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC10632145.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41586-023-06683-4.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-023-06683-4.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 73 files, 13.9 MB. 57 are images (the article's figures among them).
- The other files: `41586_2023_6683_MOESM10_ESM.xlsx`, `41586_2023_6683_MOESM11_ESM.xlsx`, `41586_2023_6683_MOESM12_ESM.xlsx`, `41586_2023_6683_MOESM13_ESM.xls`, `41586_2023_6683_MOESM14_ESM.xlsx`, `41586_2023_6683_MOESM15_ESM.xlsx`, `41586_2023_6683_MOESM16_ESM.csv`, `41586_2023_6683_MOESM1_ESM.pdf`, `41586_2023_6683_MOESM2_ESM.pdf`, `41586_2023_6683_MOESM3_ESM.xlsx`, `41586_2023_6683_MOESM4_ESM.mp4`, `41586_2023_6683_MOESM5_ESM.xlsx`, `41586_2023_6683_MOESM6_ESM.xlsx`, `41586_2023_6683_MOESM7_ESM.csv`, `41586_2023_6683_MOESM8_ESM.csv`, `41586_2023_6683_MOESM9_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityMachine-readable datasets containing the measurements from this work are publicly accessible through on Open Science Foundation repository at 10.17605/OSF.IO/E2SYT. Interactive browsable versions of the same data are available online at https://funconn.princeton.edu and http://funsim.princeton.edu. CeNGeN data38 were accessed through http://www.cengen.org/cengenapp/. Source data are provided with this paper. Code availabilityAll analysis code is publicly available at https://github.com/leiferlab/pumpprobe (10.5281/zenodo.8312985), https://github.com/leiferlab/wormdatamodel (10.5281/zenodo.8247252), https://github.com/leiferlab/wormneuronsegmentation-c (10.5281/zenodo.8247242) and https://github.com/leiferlab/wormbrain (10.5281/zenodo.8247254). Hardware acquisition code is available at https://github.com/leiferlab/pump-probe-acquisition (10.5281/zenodo.8247258). Data Availability StatementMachine-readable datasets containing the measurements from this work are publicly accessible through on Open Science Foundation repository at 10.17605/OSF.IO/E2SYT. Interactive browsable versions of the same data are available online at https://funconn.princeton.edu and http://funsim.princeton.edu. CeNGeN data38 were accessed through http://www.cengen.org/cengenapp/. Source data are provided with this paper.All analysis code is publicly available at https://github.com/leiferlab/pumpprobe (10.5281/zenodo.8312985), https://github.com/leiferlab/wormdatamodel (10.5281/zenodo.8247252), https://github.com/leiferlab/wormneuronsegmentation-c (10.5281/zenodo.8247242) and https://github.com/leiferlab/wormbrain (10.5281/zenodo.8247254). Hardware acquisition code is available at https://github.com/leiferlab/pump-probe-acquisition (10.5281/zenodo.8247258)."
- https://funconn.princeton.edu: named in the statement; not fetched.
- http://funsim.princeton.edu: named in the statement; not fetched.
- http://www.cengen.org/cengenapp/: named in the statement; not fetched.
- 10.17605/OSF.IO/E2SYT: OSF project e2syt: fetched into `data/osf-e2syt/`: 686 files, 3,442 MB, each with the record's md5
- https://github.com/leiferlab/pumpprobe: cloned into `repo/pumpprobe/` at 1dbc5e0a2b609d54bc9b1c90c73d4e3bf183d3c7 (2023-09-20), 7 MB, licence file `LICENSE`. Not run.
- https://github.com/leiferlab/wormdatamodel: cloned into `repo/wormdatamodel/` at 2ab956199e3931de41a190d2b9985e961df3810c (2023-08-16), 1 MB, licence file `LICENSE`. Not run.
- https://github.com/leiferlab/wormneuronsegmentation-c: cloned into `repo/wormneuronsegmentation-c/` at 6bb1bc24e7ca3efeb68c6d90c5aa1e355060c2dd (2023-08-14), 1 MB, licence file `LICENCE.md`. Not run.
- https://github.com/leiferlab/wormbrain: cloned into `repo/wormbrain/` at d94f7a1456622f77eebcc181de1d8504618764c4 (2023-08-16), 1 MB, licence file `LICENSE`. Not run.
- https://github.com/leiferlab/pump-probe-acquisition: cloned into `repo/pump-probe-acquisition/` at 87ec931dee39244260513312a69787f2f8bc1964 (2022-07-15), 349 MB, no licence file. Not run.
- 10.5281/zenodo.8312985: Zenodo record 8312985: fetched into `data/zenodo-8312985/`: 1 files, 1 MB, each with the record's md5
- 10.5281/zenodo.8247252: Zenodo record 8247252: fetched into `data/zenodo-8247252/`: 1 files, 0 MB, each with the record's md5
- 10.5281/zenodo.8247242: Zenodo record 8247242: fetched into `data/zenodo-8247242/`: 1 files, 0 MB, each with the record's md5
- 10.5281/zenodo.8247254: Zenodo record 8247254: fetched into `data/zenodo-8247254/`: 1 files, 0 MB, each with the record's md5
- 10.5281/zenodo.8247258: Zenodo record 8247258: fetched into `data/zenodo-8247258/`: 1 files, 80 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2023_6683_MOESM1_ESM.pdf` → `41586_2023_6683_MOESM1_ESM.md` beside it: 20,256 characters from 9 pages.
- `data/supplementary/41586_2023_6683_MOESM2_ESM.pdf` → `41586_2023_6683_MOESM2_ESM.md` beside it: 10,917 characters from 3 pages.
