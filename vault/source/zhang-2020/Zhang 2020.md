## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2020.01.045
- By Europe PMC's record: Spatial Comparisons of Mechanosensory Information Govern the Grooming Sequence in Drosophila. *Current biology : CB*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7184881.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC7184881.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 4, of which displayed: 4
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 1
        -     <mmultiscripts>
        - maths that does not parse as LaTeX: 0
    - `PMC7184881.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 6 files, 12.1 MB: `NIHMS1569186-supplement-2.pdf`, `nihms-1569186-f0001.jpg`, `nihms-1569186-f0002.jpg`, `nihms-1569186-f0003.jpg`, `nihms-1569186-f0004.jpg`, `nihms-1569186-f0006.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

### Data and code

- The article's own statement, as the file has it: "LEAD CONTACT AND MATERIALS AVAILABILITYFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Julie H. Simpson (jhsimpson@ucsb.edu). This study did not generate new unique reagents. DATA AND CODE AVAILABILITYEthogram data, modeling code and an example video for fly-on-a-ball experiment are available at https://data.mendeley.com/datasets/fxz8dgywcd/1."
- https://data.mendeley.com/datasets/fxz8dgywcd/1: not fetched: Mendeley Data hands files out to a browser only

### Still wanted

- https://data.mendeley.com/datasets/fxz8dgywcd/1: not fetched: Mendeley Data hands files out to a browser only

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS1569186-supplement-2.pdf` → `NIHMS1569186-supplement-2.md` beside it: 8,347 characters from 9 pages; pages with almost no text: 1.
