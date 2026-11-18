## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-024-07939-3
- Fetched from: https://www.nature.com/articles/s41586-024-07939-3.pdf (the journal's own PDF, open access; 26 pages, the Extended Data figures included)
- Directory: paper/
- The transcription was made with the standard pipeline (the PDF has a text layer). Nine hyphenated terms that lost their hyphen at a line end were put back from the PDF's own text. Every number of two or more characters in it is in the PDF's text.
- The 21 displayed equations of the Methods were typed by hand from the pages of the PDF on 2026-11-17, and so were 49 pieces of inline maths that the PDF's text gives out of order (subscripts after their symbols, as in "Nt t ΔuΔv i j"). They are written as printed and each displayed one has a comment line saying so. A LaTeX parser reads all of them; they were not rendered and compared as pictures. A first attempt with docling's `--enrich-formula` (12 minutes) gave equations of the right shape with wrong symbols and is not what is in the file.
- `PMC11525180.xml` and `PMC11525180.md`, added 2026-11-17: the publisher's full text as JATS XML from Europe PMC (open access, CC BY) and the transcription made from it with `uv run transcribe jats`, with all 121 formulas (21 displayed) as LaTeX from the publisher's MathML. **It is now the transcription to read for the maths.** The 21 equations typed by hand were compared with it one by one: after spacing, font commands and the order of sub- and superscripts are set aside, all 21 are the same.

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

- Link: https://drive.google.com/drive/folders/15_8gPaVVJV6wGAspwkrdN8r-2NxMY4Kj (a Google Drive folder; the repository does not hold the models, its command `flyvis download-pretrained` takes them from here)
- Fetched by the user in a browser, 2026-11-17, and unpacked. Both zips have the sha256 the repository's `flyvis_cli/download_pretrained_models.py` gives (that file was read, not run), and the unpacked folders hold the same file names and sizes as the zips.
    - `results_pretrained_models.zip`, sha256 `71c78d4070556a536b13b23ee3139cd2788aa2a9d07d430a223b4edead281db1`
        - Directory: data/results_pretrained_models/flow/0000/ (50 models, `000` to `049`: for each a `_meta.yaml`, two `.h5` files and two checkpoints; 250 files, 5.3 MB)
    - `results_umap_and_clustering.zip`, sha256 `6300ec1e678cde4d95300ac88e697b75fda32f6404ebe9a50f71e9f653aa9b19`
        - Directory: data/results_umap_and_clustering/flow/0000/umap_and_clustering/ (65 `.pickle` files, one per cell type)
- Inside the zips the top folder is `results/`; here it is named after the zip.
- The checkpoints and the `.pickle` files are not to be opened with `torch.load` or `pickle.load` as they are: both run code from the file. Read them with a loader that does not (`weights_only`), or a plain parser.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/2023-03-04080C-Supplementary Data/Lappalainen_et_al_SI_Data guide.docx` → `Lappalainen_et_al_SI_Data guide.md` beside it: 2,628 characters.
- `data/supplementary/2023-03-04080C-Supplementary Data/Lappalainen_et_al_all_cell_type_neural_activity_predictions.pdf` → `Lappalainen_et_al_all_cell_type_neural_activity_predictions.md` beside it: 631,396 characters from 478 pages; pages with almost no text: 478.
- `data/supplementary/41586_2024_7939_MOESM1_ESM.pdf` → `41586_2024_7939_MOESM1_ESM.md` beside it: 30,756 characters from 17 pages. Compared with the pages: 2026-11-18. Pages 2, 3, 8 to 15 and 17 of 17, by a helper: 8 formulas written in (two had come out as blocks of code); 41 line numbers of the manuscript, which the converter had run into the sentences of pages 15 and 17, taken out, and six words they had split joined. Tables 1 and 2 right. Not compared: the cover, the figures of pages 4 to 7, page 16. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
