## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07451-8
- By Europe PMC's record: Mapping model units to visual neurons reveals population code for social behaviour. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11136655.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11136655.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 17, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC11136655.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41586-024-07451-8.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07451-8.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 72 files, 41.8 MB. 51 are images (the article's figures among them).
- The other files: `41586_2024_7451_MOESM10_ESM.csv`, `41586_2024_7451_MOESM11_ESM.csv`, `41586_2024_7451_MOESM12_ESM.csv`, `41586_2024_7451_MOESM13_ESM.csv`, `41586_2024_7451_MOESM14_ESM.csv`, `41586_2024_7451_MOESM15_ESM.csv`, `41586_2024_7451_MOESM16_ESM.csv`, `41586_2024_7451_MOESM17_ESM.csv`, `41586_2024_7451_MOESM18_ESM.csv`, `41586_2024_7451_MOESM19_ESM.csv`, `41586_2024_7451_MOESM1_ESM.pdf`, `41586_2024_7451_MOESM20_ESM.csv`, `41586_2024_7451_MOESM21_ESM.csv`, `41586_2024_7451_MOESM2_ESM.pdf`, `41586_2024_7451_MOESM3_ESM.mp4`, `41586_2024_7451_MOESM4_ESM.mp4`, `41586_2024_7451_MOESM5_ESM.csv`, `41586_2024_7451_MOESM6_ESM.csv`, `41586_2024_7451_MOESM7_ESM.csv`, `41586_2024_7451_MOESM8_ESM.csv`, `41586_2024_7451_MOESM9_ESM.csv`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at https://dandiarchive.org/dandiset/000951/. Source data are provided with this paper. Code availabilityThe code for extracting fly body positions (SLEAP) is available at https://sleap.ai/. Song segmentation was performed with code found at https://github.com/murthylab/MurthyLab_FlySongSegmenter. Model weights, example stimuli and code are available at https://github.com/murthylab/one2one-mapping. The FlyWire connectome is available at https://codex.flywire.ai/. Data Availability StatementData are available at https://dandiarchive.org/dandiset/000951/. Source data are provided with this paper.The code for extracting fly body positions (SLEAP) is available at https://sleap.ai/. Song segmentation was performed with code found at https://github.com/murthylab/MurthyLab_FlySongSegmenter. Model weights, example stimuli and code are available at https://github.com/murthylab/one2one-mapping. The FlyWire connectome is available at https://codex.flywire.ai/."
- https://dandiarchive.org/dandiset/000951/: not fetched: a DANDI set, usually large: to be chosen from by hand
- https://sleap.ai/: named in the statement; not fetched.
- https://github.com/murthylab/MurthyLab_FlySongSegmenter: cloned into `repo/MurthyLab_FlySongSegmenter/` at 914db48ac87c9897650545d6c80e7e803ba46f4f (2020-07-29), 178 MB, no licence file. Not run.
- https://github.com/murthylab/one2one-mapping: cloned into `repo/one2one-mapping/` at 211e49886f74bd954866ded2474cace72187f4a6 (2025-01-10), 57 MB, licence file `LICENSE`. Not run.
- https://codex.flywire.ai/: named in the statement; not fetched.

### Still wanted

- https://dandiarchive.org/dandiset/000951/: not fetched: a DANDI set, usually large: to be chosen from by hand

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7451_MOESM1_ESM.pdf` → `41586_2024_7451_MOESM1_ESM.md` beside it: 4,704 characters from 3 pages.
- `data/supplementary/41586_2024_7451_MOESM2_ESM.pdf` → `41586_2024_7451_MOESM2_ESM.md` beside it: 0 characters.
