## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.isci.2022.103792
- By Europe PMC's record: A pair of commissural command neurons induces <i>Drosophila</i> wing grooming. *iScience*, 2022. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC8859526.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8859526.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC8859526.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 11 files, 2.7 MB. 10 are images (the article's figures among them).
- The other files: `mmc1.pdf`.

### Data and code

- The article's own statement, as the file has it: "Resource availabilityLead contactFurther information and requests for resources should be directed to and will be fulfilled by the Lead Contact, Julie H. Simpson (jhsimpson@ucsb.edu).Materials availabilityAll reagents used in this study will be made available on request to the Lead Contact. Data and code availability •Ethogram data and one example video are deposited to Mendeley Data with https://doi.org/10.17632/87ngcrv7xw.1•ABRS code is available on GitHub (https://github.com/AutomaticBehaviorRecognitionSystem/ABRS).•Any additional information is available from the lead contact upon request. Data Availability Statement •Ethogram data and one example video are deposited to Mendeley Data with https://doi.org/10.17632/87ngcrv7xw.1•ABRS code is available on GitHub (https://github.com/AutomaticBehaviorRecognitionSystem/ABRS).•Any additional information is available from the lead contact upon request."
- http://mailto:jhsimpson@ucsb.edu: named in the statement; not fetched.
- https://doi.org/10.17632/87ngcrv7xw.1: not fetched: Mendeley Data hands files out to a browser only
- https://github.com/AutomaticBehaviorRecognitionSystem/ABRS: cloned into `repo/ABRS/` at 6c4f7b371dfc2add533f0696c220ad218c7d85b3 (2022-11-29), 33 MB, licence file `license.txt`. Not run.

### Still wanted

- https://doi.org/10.17632/87ngcrv7xw.1: not fetched: Mendeley Data hands files out to a browser only

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 3,716 characters from 6 pages.
