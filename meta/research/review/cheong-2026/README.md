## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.7554/eLife.96084
- Directory: paper/
    - `PMC13384506.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC13384506.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. No formulas. 46 figures' legends, of which 24 are figure supplements, and 3 tables; no pictures. It also holds the eLife assessment, the public reviews and the authors' response, which the XML carries after the article.
    - `elife-96084-v2.pdf`: the journal's PDF, version 2 (82 pages), from https://cdn.elifesciences.org/articles/96084/elife-96084-v2.pdf. For the figures.
- The first conversion lacked the 24 figure supplements: in eLife's files they stand inside their parent figure, and the converter passes over a figure inside a figure. `transcribe jats` now sets each after its parent and looks for every caption in the result; none is missing.
- Not compared with the PDF.

### Data

#### Supplementary files (the journal's)

- From https://cdn.elifesciences.org/articles/96084/ (version 2 of each), named as the article names them:
    - `data/elife-96084-supp1-v2.csv`: Supplementary file 1, descending neuron typing, tracts and light-level matching in MANC.
    - `data/elife-96084-supp2-v2.xlsx`: Supplementary file 2, descending neuron neurotransmitter FISH.
    - `data/elife-96084-supp3-v2.csv`: Supplementary file 3, motor neuron and efferent light-level matching in MANC. **The motor neurons with their body IDs, types and exit nerves.**
    - `data/elife-96084-supp4-v2.csv`: Supplementary file 4, Infomap community assignments for intrinsic premotor neurons.
    - `data/elife-96084-supp5-v2.xlsx`: Supplementary file 5, putative electrical neuron groups.
    - `data/elife-96084-supp6-v2.csv`, `…-supp7-v2.csv`, `…-supp8-v2.csv`: Supplementary files 6 to 8, the serial leg motor neuron groups, the standard leg groups and the leg coordination groups.
- The files were not opened beyond their first line. Not fetched: the MDAR checklist.

### Repo

- Link: https://github.com/gmcard/Cheong_et_al_2024_eLife
- Commit: 56723c657797601fe692d8e6c89610ecc2c97cf5 (2026-07-03), the revision the article's Software Heritage reference names
- Directory: repo/Cheong_et_al_2024_eLife/ (440 kB)
- Licence: CC-BY-4.0. Not run.

### Named and not fetched

- https://doi.org/10.5281/zenodo.20532929: the archive of the repository above.
- https://zenodo.org/records/8191725: the navis library, version 1.5.0 (software, not data).
- The MANC connectome in neuPrint, https://neuprint.janelia.org.
