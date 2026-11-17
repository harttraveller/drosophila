## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41593-025-02080-4
- Directory: paper/
- Fetched by the user in a browser. **It is the authors' manuscript as PMC holds it** (PMC12648571; every page is headed "Author Manuscript"; 45 pages), not the journal's typeset article, which is behind a subscription. The wording and numbering of the journal's version may differ.
- The transcription was made with `uv run transcribe pdf` (eight dashes put back). The six colons between digits that the report lists are volume and issue numbers in the reference list.
- **Its 30 displayed formulas are not transcribed**: each is a line `<!-- formula-not-decoded -->`. Inline maths is as the PDF's text gives it. Read both from the PDF. (They were not typed by hand, as was done for Lappalainen 2024 and Li 2026: left for the review of this paper.)

### Supplementary

- `data/supplementary/41593_2025_2080_MOESM1_ESM.pdf`: Supplementary Information (4 pages), from the journal's public file server, with a transcription beside it. Its eight displayed formulas are not transcribed either, and the PDF's text has characters that stand for nothing where matrices are written: read it from the PDF.
- Not fetched: the Reporting Summary.

### Code and data

- Zenodo: https://doi.org/10.5281/zenodo.16618353 ("Dataset and code for generating the figures", 2025, CC BY 4.0)
    - `data/zenodo-16618353/Code_NN.zip` (238 MB), fetched over Zenodo's API, md5 as the record gives it.
    - `data/Code_NN/`: the same archive unpacked by the user (128 files; names and sizes equal to the archive's). Python scripts by figure, with `.npz`, `.pt`, `.mat` and `.h5` data.
- GitHub: https://github.com/emebeiran/connconstr, commit f5f397b88f8dd5c2a5c13558ce6039194a284586 (2025-07-30): repo/connconstr/ (996 kB), cloned by the user. No licence file.
- None of the code was run. `.pt` and `.npz` files are not to be opened with a loader that runs code from the file.
