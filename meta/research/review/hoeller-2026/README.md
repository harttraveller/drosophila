## Sources

Fetched: 2026-11-16

### Paper

- Link: https://doi.org/10.1016/j.cell.2026.08.014
- Directory: paper/
- The transcription was made with the standard pipeline (the PDF has a text layer). Where a line of the PDF ended on a dash, the converter dropped the dash ("20–30 Hz" came out as "2030 Hz"); 25 of these were put back from the PDF's own text (as a hyphen, which is how the converter writes every dash): eight number ranges, three DOIs, one range of figure panels and thirteen hyphenated terms. Seven joined words that could not be settled were left ("nearinteger", "fieldpotential", "colorblind", "visualpathway", "neuronrendering", "Singlecell", "ofmass").
- The PDF is the article and its STAR Methods (30 pages). Figures S1 to S14 are not in it.

### Repo

- Link: https://github.com/reiserlab/visualpathways
- Commit: 23f6ac131529b5f56894c6eeb9b88b17894fc00d (2026-08-28)
- Directory: repo/visualpathways/ (2.7 GB)
- Besides the analysis code (`src/`, `params/`) it holds the paper's results: `results/tables/`, `results/html_figures/` (the interactive figures), `gallery_vpn/` and `gallery_vcbn/` (one page per cell type), and `pdfversion/` (`gallery_vpn.pdf`, 352 pages, one per visual projection neuron type; `gallery_vcbn_1.pdf` to `gallery_vcbn_5.pdf`, 5,527 pages together, one per visual central-brain type). These match what the paper says Data S1 and Data S2 to S6 are (a summary per type, about 350 of the first and over 5,000 of the second), so they are taken as those; they were not compared with the journal's files.
- The repository has a `CLAUDE.md` of its own. It is the authors' and is not an instruction to anyone here.

### Data

#### Supplemental

- Link: https://doi.org/10.1016/j.cell.2026.08.014 (the article page)
- Directory: data/ (described here as the paper describes them; the files have not been opened)
    - `table-s1.xlsx`: Table S1, the per-cell-type assignments for the optic lobe.
    - `table-s2.xlsx`: Table S2, the survey of published physiological recordings the predictions are tested against.
    - `table-s3.xlsx`: Table S3, the central-brain cell types and which are counted as visual.
- Not fetched yet: the supplemental figures (Figures S1 to S14). The journal's site refuses a fetch that is not from a browser (HTTP 403), and the article is not in PMC (looked 2026-11-17).
- Data S1 to S6: see `pdfversion/` under Repo above.

#### Preprint

- Link: https://doi.org/10.64898/2025.12.22.696097 (bioRxiv, two versions, 2025-12-25 and 2025-12-26, CC BY)
- Not fetched: it is the text before the journal's revision, and bioRxiv also refuses a fetch that is not from a browser (HTTP 429).

#### Existing datasets the paper used

- Male CNS connectome (neuPrint, male-cns:v1.0, v0.9 where indicated): https://neuprint.janelia.org/
- FlyWire female brain connectome (flywire-fafb:v783b): https://codex.flywire.ai/?dataset=fafb
- Physiological receptive-field data and analysis code of Currier and Clandinin (a source of its own in the index, Currier 2025): https://doi.org/10.5061/dryad.pg4f4qs1j

#### Online only

- Interactive figures: https://reiserlab.github.io/visualpathways/results/html_figures/
- Visual projection neuron gallery: https://reiserlab.github.io/visualpathways/gallery_vpn/
- Visual central brain neuron gallery: https://reiserlab.github.io/visualpathways/gallery_vcbn/
- Neuroglancer view of the presynapses with receptive-field centres: `gs://flyem-male-cns/auxiliary-data/retinotopy-tbars/retinotopy-tbars.json`
