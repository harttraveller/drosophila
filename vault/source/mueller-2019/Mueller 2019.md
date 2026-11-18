## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pcbi.1007105
- By Europe PMC's record: Drosophila melanogaster grooming possesses syntax with distinct rules at different temporal scales. *PLoS computational biology*, 2019. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6594582.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6594582.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 11, of which displayed: 6
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC6594582.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `journal.pcbi.1007105-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/ploscompbiol/article/file?id=10.1371/journal.pcbi.1007105&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 41 files, 4.6 MB. 41 are images (the article's figures among them).

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityAll MATLAB data files, including ethograms and transition probability matrices, used in this manuscript are available from The Open Science Framework in the project "Syntax structure in Drosophila melanogaster grooming depends on action order and duration" (https://osf.io/h2uzb/)."
- https://osf.io/h2uzb/: OSF project h2uzb: fetched into `data/osf-h2uzb/`: 10 files, 1 MB, each with the record's md5
