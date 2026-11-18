## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.celrep.2021.109730
- By Europe PMC's record: Anipose: A toolkit for robust markerless 3D pose estimation. *Cell reports*, 2021. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC8498918.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8498918.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 33, of which displayed: 14
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 9 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC8498918.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 12 files, 97.2 MB: `NIHMS1744538-supplement-1.pdf`, `NIHMS1744538-supplement-2.mp4`, `NIHMS1744538-supplement-3.mp4`, `NIHMS1744538-supplement-4.pdf`, `nihms-1744538-f0001.jpg`, `nihms-1744538-f0002.jpg`, `nihms-1744538-f0003.jpg`, `nihms-1744538-f0004.jpg`, `nihms-1744538-f0005.jpg`, `nihms-1744538-f0006.jpg`, `nihms-1744538-f0007.jpg`, `nihms-1744538-f0009.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

### Data and code

- The article's own statement, as the file has it: "RESOURCE AVAILABILITYLead contactFurther information and requests for resources should be directed to and will be fulfilled by the lead contact, John Tuthill (tuthill@uw. edu).Materials availabilityThis study did not generate new unique reagents.Data and code availabilityData has been deposited at https://doi.org/10.5061/dryad.nzs7h44s4 and are publicly available as of the date of publication. DOIs are listed in the key resources table.All original code has been deposited at https://zenodo.org/record/5224213. Documentation for the software is available at anipose.org. DOIs are listed in the key resources table.Any additional information required to reanalyze the data reported in this paper is available from the lead contact upon request."
- https://datadryad.org/dataset/doi:10.5061/dryad.nzs7h44s4: not fetched: Dryad hands files out to a browser only
- https://zenodo.org/record/5224213: Zenodo record 5224213: fetched into `data/zenodo-5224213/`: 1 files, 123 MB, each with the record's md5
- https://anipose.readthedocs.io/en/latest/: named in the statement; not fetched.
- https://doi.org/10.5061/dryad.nzs7h44s4: not fetched: Dryad hands files out to a browser only

### Still wanted

- https://datadryad.org/dataset/doi:10.5061/dryad.nzs7h44s4: not fetched: Dryad hands files out to a browser only
- https://doi.org/10.5061/dryad.nzs7h44s4: not fetched: Dryad hands files out to a browser only

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS1744538-supplement-1.pdf` → `NIHMS1744538-supplement-1.md` beside it: 10,238 characters from 10 pages.
- `data/pmc/NIHMS1744538-supplement-4.pdf` → `NIHMS1744538-supplement-4.md` beside it: 148,633 characters from 37 pages; 100 places to settle against the page.
