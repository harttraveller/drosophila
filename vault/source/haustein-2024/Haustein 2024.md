## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.3389/fbioe.2024.1357598
- By Europe PMC's record: A leg model based on anatomical landmarks to study 3D joint kinematics of walking in &lt;i&gt;Drosophila melanogaster&lt;/i&gt;. *Frontiers in bioengineering and biotechnology*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11233710.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11233710.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 8, of which displayed: 8
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC11233710.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `fbioe.2024.1357598.pdf`: the journal's PDF, from https://www.frontiersin.org/articles/10.3389/fbioe.2024.1357598/pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 18 files, 99.1 MB. 12 are images (the article's figures among them).
- The other files: `DataSheet1.docx`, `Video1.MP4`, `Video2.MP4`, `Video3.MP4`, `Video4.MP4`, `Video5.MP4`.

### Data and code

- The article's own statement, as the file has it: "Data availability statementThe datasets presented in this study can be found in online repositories. The names of the repository/repositories and accession number(s) can be found below: The original contributions presented in this study are publicly available at Harvard Dataverse, V1. The μCT scan dataset of the female adult fly used to extract joint condyle locations is available at https://doi.org/10.7910/DVN/XWREDA, and the tracking dataset including 3D-reconstructed leg postures is available at https://doi.org/10.7910/DVN/BBNPYX. Data Availability StatementThe datasets presented in this study can be found in online repositories. The names of the repository/repositories and accession number(s) can be found below: The original contributions presented in this study are publicly available at Harvard Dataverse, V1. The μCT scan dataset of the female adult fly used to extract joint condyle locations is available at https://doi.org/10.7910/DVN/XWREDA, and the tracking dataset including 3D-reconstructed leg postures is available at https://doi.org/10.7910/DVN/BBNPYX."
- https://doi.org/10.7910/DVN/XWREDA: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-xwreda/`: 44 files, 215 MB, sizes as recorded
- https://doi.org/10.7910/DVN/BBNPYX: Dataverse (dataverse.harvard.edu): 258 of 259 files in `data/dataverse-bbnpyx/`; failed: 201217_bolt-Chr_Fly03_M_T002cam-1.mp4

### Still wanted

- https://doi.org/10.7910/DVN/BBNPYX: Dataverse (dataverse.harvard.edu): 258 of 259 files in `data/dataverse-bbnpyx/`; failed: 201217_bolt-Chr_Fly03_M_T002cam-1.mp4

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/DataSheet1.docx` → `DataSheet1.md` beside it: 5,180 characters.
