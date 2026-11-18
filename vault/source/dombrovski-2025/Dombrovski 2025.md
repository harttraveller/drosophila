## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-025-09037-4
- By Europe PMC's record: Molecular gradients shape synaptic specificity of a visuomotor transformation. *Nature*, 2025. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC12350164.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC12350164.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 5, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC12350164.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41586-025-09037-4.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-025-09037-4.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 41 files, 10.6 MB. 37 are images (the article's figures among them).
- The other files: `41586_2025_9037_MOESM1_ESM.xlsx`, `41586_2025_9037_MOESM2_ESM.pdf`, `41586_2025_9037_MOESM3_ESM.pdf`, `41586_2025_9037_MOESM4_ESM.zip`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe raw scRNA-seq data and the processed dataset are available at NCBI Gene Expression Omnibus: GSE291561. Raw calcium imaging data are available at: 10.17605/OSF.IO/Z7XFK. Confocal stacks79,80 (10.5281/zenodo.14968994 and 10.5281/zenodo.14969126), light-sheet stacks81 (10.5281/zenodo.14969478) and raw electrophysiological data82 (10.5281/zenodo.14983850) are available on Zenodo. All other datasets generated and analysed during the current study (including FlyPEZ videos) are available from the corresponding authors on request. For further information regarding any resources and reagents, please contact S.L.Z. (lzipursky@mednet.ucla.edu) and G.M.C. (gc3017@columbia.edu). Source data are provided with this paper. Code availabilityThe code for scRNA-seq analysis is available on GitHub (https://github.com/kurmangaliyev-lab). The code for the analysis of FlyWire and hemibrain connectome reconstructions is available on GitHub (https://github.com/avaccari/DrosophilaCon and https://github.com/avaccari/DrosophilaVPNWiring, respectively). The code used to analyse HCR-FISH data is available on GitHub (https://github.com/avaccari/DrosophilaFISH). The code related to calcium imaging experiments is available on the Open Science Framework (https://osf.io/z7xfk/). Data Availability StatementThe raw scRNA-seq data and the processed dataset are available at NCBI Gene Expression Omnibus: GSE291561. Raw calcium imaging data are available at: 10.17605/OSF.IO/Z7XFK. Confocal stacks79,80 (10.5281/zenodo.14968994 and 10.5281/zenodo.14969126), light-sheet stacks81 (10.5281/zenodo.14969478) and raw electrophysiological data82 (10.5281/zenodo.14983850) are available on Zenodo. All other datasets generated and analysed during the current study (including FlyPEZ videos) are available from the corresponding authors on request. For further information regarding any resources and reagents, please contact S.L.Z. (lzipursky@mednet.ucla.edu) and G.M.C. (gc3017@columbia.edu). Source data are provided with this paper.The code for scRNA-seq analysis is available on GitHub (https://github.com/kurmangaliyev-lab). The code for the analysis of FlyWire and hemibrain connectome reconstructions is available on GitHub (https://github.com/avaccari/DrosophilaCon and https://github.com/avaccari/DrosophilaVPNWiring, respectively). The code used to analyse HCR-FISH data is available on GitHub (https://github.com/avaccari/DrosophilaFISH). The code related to calcium imaging experiments is available on the Open Science Framework (https://osf.io/z7xfk/)."
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE291561: named in the statement; not fetched.
- 10.17605/OSF.IO/Z7XFK: OSF project z7xfk: fetched into `data/osf-z7xfk/`: 2 files, 34 MB, each with the record's md5
- 10.5281/zenodo.14968994: Zenodo record 14968994: not fetched: 95 files, 15.1 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.14969126: Zenodo record 14969126: not fetched: 70 files, 24.1 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.14969478: Zenodo record 14969478: not fetched: 36 files, 45.4 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.14983850: Zenodo record 14983850: fetched into `data/zenodo-14983850/`: 46 files, 31 MB, each with the record's md5
- https://github.com/kurmangaliyev-lab: named in the statement; not fetched.
- https://github.com/avaccari/DrosophilaCon: cloned into `repo/DrosophilaCon/` at 8c5047107ca9d3a5f4eac2fbe2e160bf2c69f8a2 (2024-08-22), 0 MB, licence file `LICENSE`. Not run.
- https://github.com/avaccari/DrosophilaVPNWiring: cloned into `repo/DrosophilaVPNWiring/` at 9cb4a31fef0b2e64b62858564f365d8970ddd1f4 (2023-02-17), 0 MB, licence file `LICENSE`. Not run.
- https://github.com/avaccari/DrosophilaFISH: cloned into `repo/DrosophilaFISH/` at b30fef43af35094f48e976975a32d79740ee0105 (2026-06-08), 0 MB, licence file `LICENSE`. Not run.
- https://osf.io/z7xfk/: OSF project z7xfk: fetched into `data/osf-z7xfk/`: 2 files, 34 MB, each with the record's md5

### Still wanted

- 10.5281/zenodo.14968994: Zenodo record 14968994: not fetched: 95 files, 15.1 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.14969126: Zenodo record 14969126: not fetched: 70 files, 24.1 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.14969478: Zenodo record 14969478: not fetched: 36 files, 45.4 GB, over the limit of 15 GB for one deposit

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2025_9037_MOESM2_ESM.pdf` → `41586_2025_9037_MOESM2_ESM.md` beside it: 2,598 characters from 4 pages; pages with almost no text: 1, 2, 3, 4.
- `data/supplementary/41586_2025_9037_MOESM3_ESM.pdf` → `41586_2025_9037_MOESM3_ESM.md` beside it: 36,638 characters from 11 pages.
