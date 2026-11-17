## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-024-07939-3
- Fetched from: https://www.nature.com/articles/s41586-024-07939-3.pdf (the journal's own PDF, open access; 26 pages, the Extended Data figures included)
- Directory: paper/
- The transcription was made with the standard pipeline (the PDF has a text layer). Nine hyphenated terms that lost their hyphen at a line end were put back from the PDF's own text. Every number of two or more characters in it is in the PDF's text.
- The 21 displayed equations were added by a second run with `--enrich-formula` (12 minutes), which reads each equation from its picture with a model. They give the shape of each equation and are not to be trusted for a symbol or an index: the same subscript "central" comes out spelled eight ways, and the resting potential's superscript "rest" once as "test". Each is marked with a comment line in the Markdown. Read an equation against the PDF (Methods, from "Neuronal dynamics" on) before using it.

### Repo

- Link: https://github.com/TuragaLab/flyvis
- Commit: 0a69fa2fc8e1bfe1d837d722c252ab5f5d6fcbfa (2026-10-13)
- Directory: repo/flyvis/ (226 MB)
- Licence: MIT.
- The paper's data and code statements both point here: "Data, trained models and interactive notebooks are available at" this repository.

### Data

#### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-024-07939-3#Sec43
- Directory: data/supplementary/
    - `41586_2024_7939_MOESM1_ESM.pdf`: Supplementary Information (17 pages).
    - `41586_2024_7939_MOESM3_ESM.zip`: Supplementary Data, unpacked beside it in `2023-03-04080C-Supplementary Data/`: the authors' guide to the files (`.docx`), the cell-type connectivity (`.xlsx`), the connectome's average filters (`.json`), the references for filters and signs (`.xlsx`), the references for neural activity (`.xlsx`, `.bib`), the single-neuron connectivity over 91 columns (`.parquet`), and the predictions of activity for every cell type (`.pdf`, 28 MB).
- Not fetched: the Reporting Summary (`MOESM2`) and the Peer Review File (`MOESM4`); neither is needed for the review.

#### Pretrained models

- Not fetched yet. The repository does not hold them: its command `flyvis download-pretrained` takes two files from a Google Drive folder, https://drive.google.com/drive/folders/15_8gPaVVJV6wGAspwkrdN8r-2NxMY4Kj
    - `results_pretrained_models.zip`, sha256 `71c78d4070556a536b13b23ee3139cd2788aa2a9d07d430a223b4edead281db1`
    - `results_umap_and_clustering.zip`, sha256 `6300ec1e678cde4d95300ac88e697b75fda32f6404ebe9a50f71e9f653aa9b19`
- Wanted in: data/pretrained/ (the two files as they are; the checksums are from the repository's `flyvis_cli/download_pretrained_models.py`, which was read and not run).
