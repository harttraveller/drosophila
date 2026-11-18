## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.celrep.2019.10.125
- By Europe PMC's record: Muscarinic Modulation of Antennal Lobe GABAergic Local Neurons Shapes Odor Coding and Behavior. *Cell reports*, 2019. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC6900217.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6900217.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 20 files, 27.8 MB. 16 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc2.xlsx`, `mmc3.mp4`, `mmc4.pdf`.

### Data and code

- The article's own statement, as the file has it: "Lead Contact and Materials AvailabilityFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Moshe Parnas (mparnas@tauex.tau.ac.il). Flies generated for this paper will be available upon request. Data and Code AvailabilityThe data and code used to generate Figures 1, 2, 3, 4, 5, and 6 are available from the Lead Contact on request.The code used to generate the computational model and the details regarding the generation of the mAChR-A-MiMIC-GAL4 driver line is available on GitHub (https://github.com/Eyal-ro)."
- https://github.com/Eyal-ro: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 20,723 characters from 13 pages; 1 places to settle against the page.
- `data/supplementary/mmc4.pdf` → `mmc4.md` beside it: 115,150 characters from 31 pages; 28 places to settle against the page.
