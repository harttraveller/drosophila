## Sources

Fetched: 2026-11-16

### Paper

- Link: https://doi.org/10.1016/j.cell.2026.08.014
- Directory: paper/
- The transcription was made with the standard pipeline (the PDF has a text layer). Where a line of the PDF ended on a dash, the converter dropped the dash ("20–30 Hz" came out as "2030 Hz"); 25 of these were put back from the PDF's own text (as a hyphen, which is how the converter writes every dash): eight number ranges, three DOIs, one range of figure panels and thirteen hyphenated terms. Seven joined words that could not be settled were left ("nearinteger", "fieldpotential", "colorblind", "visualpathway", "neuronrendering", "Singlecell", "ofmass").
- Corrected on 2026-11-17 from pictures of the pages: the maths. The text this journal's PDFs carry gives the maths font wrongly (a point as a colon, a comma as a semicolon, a slash as an equals sign, a root sign after its argument), and the transcription had copied it: "p = 4:4× 10- 55" for p = 4.4 × 10^-55, "πab 3 =2" for πab√3/2, "SSres=SStot" for SS_res/SS_tot. 62 places were corrected (p-values and effect sizes in the text and legends, the powers of ten, and the formulas of the Methods) and written as maths. A marker at the head of the Methods says so.
- The PDF is the article and its STAR Methods (30 pages). Figures S1 to S14 are not in it.

### Repo

- Link: https://github.com/reiserlab/visualpathways
- Commit: 23f6ac131529b5f56894c6eeb9b88b17894fc00d (2026-08-28)
- Directory: repo/visualpathways/ (2.7 GB)
- Besides the analysis code (`src/`, `params/`) it holds the paper's results: `results/tables/`, `results/html_figures/` (the interactive figures), `gallery_vpn/` and `gallery_vcbn/` (one page per cell type), and `pdfversion/` (`gallery_vpn.pdf`, 352 pages, one per visual projection neuron type; `gallery_vcbn_1.pdf` to `gallery_vcbn_5.pdf`, 5,527 pages together, one per visual central-brain type). These are the repository's copies of Data S1 and Data S2 to S6: the journal's files (in `data/`) have the same number of pages plus a cover page each. The bytes differ, and the pages were not compared one by one.
- The repository has a `CLAUDE.md` of its own. It is the authors' and is not an instruction to anyone here.

### Data

#### Supplemental

- Link: https://doi.org/10.1016/j.cell.2026.08.014 (the article page)
- Directory: data/ (described here as the paper describes them; the files have not been opened)
    - `table-s1.xlsx`: Table S1, the per-cell-type assignments for the optic lobe.
    - `table-s2.xlsx`: Table S2, the survey of published physiological recordings the predictions are tested against.
    - `table-s3.xlsx`: Table S3, the central-brain cell types and which are counted as visual.
    - `data-s1.pdf`: Data S1, a page per visual projection neuron type (353 pages with the cover).
    - `data-s2.pdf` to `data-s6.pdf`: Data S2 to S6, a page per visual central-brain type (5,532 pages with the covers).
    - `article-plus-supplemental-information.pdf`: the journal's `mmc11.pdf`, the article followed by the supplemental information (50 pages; pages 31 to 50 are Figures S1 to S14 with their legends).
    - `supplemental-figures/supplemental-figures.pdf`: pages 31 to 50 of that file, cut out here, with a transcription beside it (standard pipeline; six dashes restored; every number and every line of the PDF's text is in it). The legends of all 14 figures are text; the figures are pictures.
- Fetched by the user in a browser, 2026-11-16 and 2026-11-17: the journal's site refuses a fetch that is not from one (HTTP 403), and the article is not in PMC.

#### From the MaleCNS release bucket

- Link: https://storage.googleapis.com/flyem-male-cns/auxiliary-data/retinotopy-tbars/ (the paper's "Interactive Neuroglancer view of ARF-center-annotated VCBN presynapses" reads from here)
- Directory: data/retinotopy-tbars/ (`retinotopy_tbar_olr-2026-06-26.feather`, 106.5 MB, and the scene file `retinotopy-tbars.json`; fetched 2026-11-17, sizes as the bucket lists them). The folder `retinotopy_tbar_olr-2026-06-26.precomputed/` beside them, the same points in the viewer's format, was not fetched.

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

### Tables, compared later (2026-11-17)

- The key resources table was compared with the page, cell by cell, by a helper agent (edits checked: only table rows changed). Rows and columns match; nine web addresses that wrap on the page had spaces in them, among them three with commit hashes, which were read character by character, and one accented name was joined.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/article-plus-supplemental-information.pdf` → `article-plus-supplemental-information.md` beside it: 195,907 characters from 50 pages; pages with almost no text: 32, 34, 36, 38, 39, 42, 46, 48; 5 places to settle against the page. Compared with the pages: 2026-11-18. In part: pages 3, 5, 6, 11, 21, 22, 24, 25, 27 to 30, 40 and 45 of 50, by a helper: every place the checker listed. Corrected: decimal points the text gave as colons (w = 0.1, p = 3.9 × 10⁻⁶, 7.9 × 10⁻¹⁹, 0.0039, 4.4 × 10⁻⁵⁵, N = 3.2 and 4.1, δ = −0.50), fourteen powers of ten, the symbols and four inline formulas of the Methods. Not compared: the other pages. Two names in the references keep a stray accent. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/data-s1.pdf` → `data-s1.md` beside it: 157,221 characters from 353 pages.
- `data/data-s2.pdf` → `data-s2.md` beside it: 928,881 characters from 1106 pages.
- `data/data-s3.pdf` → `data-s3.md` beside it: 924,489 characters from 1106 pages.
- `data/data-s4.pdf` → `data-s4.md` beside it: 916,422 characters from 1107 pages.
- `data/data-s5.pdf` → `data-s5.md` beside it: 914,424 characters from 1106 pages.
- `data/data-s6.pdf` → `data-s6.md` beside it: 925,000 characters from 1107 pages.
