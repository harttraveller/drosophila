## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.3389/fninf.2022.896292
- By Europe PMC's record: <i>neu</i>Print: An open access tool for EM connectomics. *Frontiers in neuroinformatics*, 2022. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC9350508.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC9350508.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 7, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `fninf.2022.896292.pdf`: the journal's PDF, from https://www.frontiersin.org/articles/10.3389/fninf.2022.896292/pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 13 files, 0.7 MB. 12 are images (the article's figures among them).
- The other files: `Data_Sheet_1.PDF`.

### Data and code

- The article's own statement, as the file has it: "Data availability statementThe datasets presented in this study can be found in online repositories. The names of the repository/repositories and accession number(s) can be found below: https://neuprint-examples.janelia.org; https://neuprint.janelia.org; https://github.com/JaneliaSciComp/SharkViewer; https://github.com/google/neuroglancer; https://github.com/connectome-neuprint/neuPrintExplorerPlugins; https://github.com/connectome-neuprint/neuPrintHTTP; https://github.com/connectome-neuprint/neuprint-python; https://github.com/connectome-neuprint/neuPrint; https://natverse.org/neuprintr; https://doi.org/10.5281/zenodo.6842208. Data Availability StatementThe datasets presented in this study can be found in online repositories. The names of the repository/repositories and accession number(s) can be found below: https://neuprint-examples.janelia.org; https://neuprint.janelia.org; https://github.com/JaneliaSciComp/SharkViewer; https://github.com/google/neuroglancer; https://github.com/connectome-neuprint/neuPrintExplorerPlugins; https://github.com/connectome-neuprint/neuPrintHTTP; https://github.com/connectome-neuprint/neuprint-python; https://github.com/connectome-neuprint/neuPrint; https://natverse.org/neuprintr; https://doi.org/10.5281/zenodo.6842208."
- https://github.com/connectome-neuprint/neuprint-python: cloned into `repo/neuprint-python/` at c0fa55426d1be2527fa78b1e4af3b93c21044f6f (2026-10-20), 22 MB, licence file `LICENSE`. Not run.
- https://neuprint-examples.janelia.org: named in the statement; not fetched.
- https://neuprint.janelia.org: named in the statement; not fetched.
- https://github.com/JaneliaSciComp/SharkViewer: cloned into `repo/SharkViewer/` at f060680ce586c55de19557ee7e61e0204ef8bbea (2022-12-20), 4 MB, licence file `LICENSE.txt`. Not run.
- https://github.com/google/neuroglancer: cloned into `repo/neuroglancer/` at 2d7f2588fd075f9ddc56a2e0c6553367979aa22c (2026-11-17), 24 MB, licence file `LICENSE`. Not run.
- https://github.com/connectome-neuprint/neuPrintExplorerPlugins: cloned into `repo/neuPrintExplorerPlugins/` at 216146c97df66086995bc04fcd539eaec84421fa (2024-04-19), 2 MB, licence file `LICENSE.txt`. Not run.
- https://github.com/connectome-neuprint/neuPrintHTTP: cloned into `repo/neuPrintHTTP/` at 6307ee7f75f8fcd47f7d6d45061520f73806a1ef (2026-11-13), 1 MB, no licence file. Not run.
- https://github.com/connectome-neuprint/neuPrint: cloned into `repo/neuPrint/` at 8ca2eb7113f4d7d5b4c3ca3cb8f336d8dc352fa4 (2022-10-12), 72 MB, licence file `LICENSE.txt`. Not run.
- https://natverse.org/neuprintr: named in the statement; not fetched.
- https://doi.org/10.5281/zenodo.6842208: Zenodo record 6842208: fetched into `data/zenodo-6842208/`: 37 files, 6,900 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/Data_Sheet_1.PDF` → `Data_Sheet_1.md` beside it: 9,124 characters from 7 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 4 of 7, by a helper. One ratio: all right as they stood; nothing changed.
