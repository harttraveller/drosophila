## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.7554/eLife.85202
- Directory: paper/
    - `PMC10168698.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC10168698.md`: **the transcription to read**, made from that XML with `uv run transcribe jats` (six inline formulas; the legends of the figures and of their supplements; four tables). No pictures. Made again on 2026-11-17: the first conversion had passed over the eight figure supplements, which in eLife's files stand inside their parent figure; the tool now sets them after it and reports any caption that does not come through. Nothing else in the file changed.
    - `global-change-in-brain-state-…-drosophila.pdf`: the journal's PDF, version 2 (33 pages), from https://cdn.elifesciences.org/articles/85202/elife-85202-v2.pdf. For the figures. Of 334 sentences of the first transcription (the one without the figure supplements), 299 are in the PDF's text letter for letter; the difference was not looked into.

### Data

#### Supplementary file

- `data/elife-85202-supp1-v2.docx`: Supplementary file 1, "Description of components and putative underlying neurons", from the journal's file server.

#### Time series of regional activity (Dryad)

- Link: https://doi.org/10.5061/dryad.3bk3j9kpb (CC0; five files, 963 MB: `Additional_data.zip` 599 MB, `Walk_anatomical_regions.zip` 176 MB, `Walk_components.zip` 187 MB, `GoodICsdf.pkl`, `README.md`)
- Fetched by the user in a browser, 2026-11-17 (Dryad's API answers "Unauthorized, must have current bearer token" to a plain fetch, and the site's own download goes through a browser's check; no account is needed in a browser), and unpacked.
- Directory: data/dryad-3bk3j9kpb/ (1.5 GB unpacked; the three zips themselves were not kept, so no checksum was compared):
    - `Walk_anatomical_regions/`: 314 files (313 `.npy`, one `.txt`), the ΔF/F time series by brain region with the walk and turn regressors, by the dataset's README the data of Figs. 1 to 3;
    - `Walk_components/`: 260 `.npy` files, the time series of the PCA/ICA components (Figs. 4 to 7);
    - `Additional_data/`: 771 files (706 `.mat`, 63 `.npy`, one `.nii`, one `.png`) in four folders, which the README calls less well curated;
    - `GoodICsdf.pkl`, the table of component identities, and the dataset's own `README.md`.
- The files are named "GAL4 line _ GCaMP version _ frame rate _ experiment ID". None was opened. `GoodICsdf.pkl` is a pickled pandas table: it is not to be opened with `pickle.load` or `pandas.read_pickle` as it is, since both run code from the file; the `.npy` files are to be loaded with `allow_pickle=False`.
- The paper says the original recordings are tens of terabytes and are had by asking the authors.

### Repos

- https://github.com/sophie63/Aimon2022, commit 944c8367d5eed1a4ef477c702e31f31997762d34 (2023-04-26): repo/Aimon2022/ (544 MB). The analysis notebooks and the small processed tables behind the figures. No licence file.
- https://github.com/sophie63/FlyLFM, commit bd25fcf49cab49a668227d2619ca4c85d23e4301 (2023-04-26): repo/FlyLFM/ (3.6 GB). The light-field imaging pipeline. BSD-2-Clause.
- None of the code was run. `.pkl` and `.npy` files there are not to be opened with a loader that runs code from the file.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/elife-85202-supp1-v2.docx` → `elife-85202-supp1-v2.md` beside it: 37,999 characters.
