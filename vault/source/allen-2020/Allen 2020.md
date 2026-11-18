## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.54074
- By Europe PMC's record: A single-cell transcriptomic atlas of the adult <i>Drosophila</i> ventral nerve cord. *eLife*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7173974.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7173974.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 24
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `elife-54074-v1.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/54074/elife-54074-v1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 82 files, 22.9 MB. 66 are images (the article's figures among them).
- The other files: `elife-54074-fig1-data1.xlsx`, `elife-54074-fig1-data2.xlsx`, `elife-54074-fig2-figsupp1-data1.xlsx`, `elife-54074-fig2-figsupp1-data2.xlsx`, `elife-54074-fig4-data1.xlsx`, `elife-54074-fig5-data1.xlsx`, `elife-54074-fig7-data1.xlsx`, `elife-54074-fig8-data1.xlsx`, `elife-54074-fig9-data1.xlsx`, `elife-54074-transrepform.docx`, `elife-54074-video1-pmcvs_normal.mp4`, `elife-54074-video1.mp4`, `elife-54074-video2-pmcvs_normal.mp4`, `elife-54074-video2.mp4`, `elife-54074-video3-pmcvs_normal.mp4`, `elife-54074-video3.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data and code availabilityRaw sequencing files (fastq) and digital expression matrices from each replicate are available from the Gene Expression Omnibus (GSE141807). Code used in this analysis is available from GitHub (https://github.com/aaron-allen/VNC_scRNAseq; Allen, 2020; copy archived at https://github.com/elifesciences-publications/VNC_scRNAseq). Data availabilitySequencing data have been deposited in GEO under accession code GSE141807.The following dataset was generated:AllenAMNevilleMCBirtlesSCrosetVTreiberCWaddellSGoodwinSF2019A single-cell transcriptomic atlas of the adult Drosophila ventral nerve cordNCBI Gene Expression OmnibusGSE14180710.7554/eLife.54074PMC717397432314735The following previously published datasets were used:LeaderDPKrauseSAPanditADaviesSADowJAT2018FlyAtlas 2: a new version of the Drosophila melanogaster expression atlas with RNA-Seq, miRNA-Seq and sex-specific dataOmnics DIPRJEB2220510.1093/nar/gkx976PMC575334929069479"
- https://github.com/aaron-allen/VNC_scRNAseq: cloned into `repo/VNC_scRNAseq/` at a69a3d75f348854f53b24dcbf9eb1b2b723f7f8c (2021-02-14), 0 MB, licence file `LICENSE`. Not run.
- https://github.com/elifesciences-publications/VNC_scRNAseq: cloned into `repo/VNC_scRNAseq/` at a69a3d75f348854f53b24dcbf9eb1b2b723f7f8c (2021-02-14), 0 MB, licence file `LICENSE`. Not run.
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE141807: named in the statement; not fetched.
- https://www.omicsdi.org/dataset/omics_ena_project/PRJEB22205: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-54074-transrepform.docx` → `elife-54074-transrepform.md` beside it: 5,104 characters.
