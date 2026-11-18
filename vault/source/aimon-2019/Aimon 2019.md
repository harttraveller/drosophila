## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pbio.2006732
- By Europe PMC's record: Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior. *PLoS biology*, 2019. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6395010.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6395010.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `journal.pbio.2006732-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/plosbiology/article/file?id=10.1371/journal.pbio.2006732&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 54 files, 332.9 MB. 45 are images (the article's figures among them).
- The other files: `pbio.2006732.s001.avi`, `pbio.2006732.s002.avi`, `pbio.2006732.s003.avi`, `pbio.2006732.s004.avi`, `pbio.2006732.s005.avi`, `pbio.2006732.s006.avi`, `pbio.2006732.s007.avi`, `pbio.2006732.s037.xlsx`, `pbio.2006732.s038.stl`.

### Data and code

- The article's own statement, as the file has it: "Code availabilityThe MATLAB and Python code for preprocessing, PCA/ICA, and sorting of the components is available at https://github.com/sophie63/FlyLFM. Data AvailabilityReconstructed volumes, preprocessed data, and behavioral movies are available from the CRCNS database (accession number http://dx.doi.org/10.6080/K01J97ZN). Data Availability StatementReconstructed volumes, preprocessed data, and behavioral movies are available from the CRCNS database (accession number http://dx.doi.org/10.6080/K01J97ZN)."
- https://github.com/sophie63/FlyLFM: cloned into `repo/FlyLFM/` at bd25fcf49cab49a668227d2619ca4c85d23e4301 (2023-04-26), 2,252 MB, licence file `LICENSE`. Not run.
