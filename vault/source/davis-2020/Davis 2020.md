## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.50901
- By Europe PMC's record: A genetic, genomic, and computational resource for exploring neural circuit function. *eLife*, 2020. Open access: yes, licence cc0.
- Directory: paper/
    - `PMC7034979.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7034979.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 31, of which displayed: 13
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 12
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 2
        -     ℒ
        -     𝒩
        - maths that does not parse as LaTeX: 0
    - `PMC7034979.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `elife-50901-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/50901/elife-50901-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 45 files, 4.9 MB. 42 are images (the article's figures among them).
- The other files: `elife-50901-supp1.xlsx`, `elife-50901-supp2.docx`, `elife-50901-transrepform.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data and software availabilityAll raw and processed transcriptome data is available from NCBI GEO (accession GSE116969). The shell scripts used to process the raw RNA-seq data, and the R and Stan programs that implement the mixture model as well as generate all figures and tables in this paper are available at github (http://github.com/fredpdavis/opticlobe). The cell type-level expression table can be explored interactively at http://www.opticlobe.com. Data availabilityAll raw and processed transcriptome data is available from NCBI GEO (accession GSE116969).The following dataset was generated:Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. 2019. A genetic, genomic, and computational resource for exploring neural circuit function. NCBI Gene Expression Omnibus. GSE116969The following previously published datasets were used:Konstantinides N, Kapuralin K, Desplan C. 2018. RNA sequencing of Drosophila melanogaster optic lobe cell types. NCBI Gene Expression Omnibus. GSE103772Konstantinides N, Kapuralin K, Desplan C. 2018. Single-cell RNA sequencing of Drosophila melanogaster optic lobe cells. NCBI Gene Expression Omnibus. GSE103771Davie K, Janssens J, Koldere D, Aerts S. 2018. A single-cell transcriptome atlas of the ageing Drosophila brain. NCBI Gene Expression Omnibus. GSE107451 Data Availability StatementAll raw and processed transcriptome data is available from NCBI GEO (accession GSE116969). The shell scripts used to process the raw RNA-seq data, and the R and Stan programs that implement the mixture model as well as generate all figures and tables in this paper are available at github (http://github.com/fredpdavis/opticlobe). The cell type-level expression table can be explored interactively at http://www.opticlobe.com.All raw and processed transcriptome data is available from NCBI GEO (accession GSE116969).The following dataset was generated:Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. 2019. A genetic, genomic, and computational resource for exploring neural circuit function. NCBI Gene Expression Omnibus. GSE116969The following previously published datasets were used:Konstantinides N, Kapuralin K, Desplan C. 2018. RNA sequencing of Drosophila melanogaster optic lobe cell types. NCBI Gene Expression Omnibus. GSE103772Konstantinides N, Kapuralin K, Desplan C. 2018. Single-cell RNA sequencing of Drosophila melanogaster optic lobe cells. NCBI Gene Expression Omnibus. GSE103771Davie K, Janssens J, Koldere D, Aerts S. 2018. A single-cell transcriptome atlas of the ageing Drosophila brain. NCBI Gene Expression Omnibus. GSE107451"
- http://www.opticlobe.com: not a kind of address the program fetches.
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE116969: named in the statement; not fetched.
- http://github.com/fredpdavis/opticlobe: cloned into `repo/opticlobe/` at 3d35f04736a3747d74e2999439aeed71835f4974 (2020-02-14), 17 MB, licence file `LICENSE`. Not run.

### Still wanted

- http://www.opticlobe.com: to be looked at by hand

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-50901-supp2.docx` → `elife-50901-supp2.md` beside it: 113,003 characters.
- `data/supplementary/elife-50901-transrepform.pdf` → `elife-50901-transrepform.md` beside it: 5,323 characters from 2 pages.
