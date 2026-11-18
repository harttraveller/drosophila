## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41593-025-02080-4
- Directory: paper/
- Fetched by the user in a browser. **It is the authors' manuscript as PMC holds it** (PMC12648571; every page is headed "Author Manuscript"; 45 pages), not the journal's typeset article, which is behind a subscription. The wording and numbering of the journal's version may differ.
- The transcription was made with `uv run transcribe pdf` (eight dashes put back). The six colons between digits that the report lists are volume and issue numbers in the reference list.
- **Its 31 numbered equations were typed by hand** from pictures of pages 3, 9, 10, 16 to 19 and 21 to 26, on 2026-11-17 (the converter had left 30 out, and had kept equation (3) as a picture with its number three lines further on). Each has a comment line saying so, and its number as the paper gives it. `latex2mathml` parses all of them; they were read once against the page while typing and not a second time.
- Written as printed. One thing a reader may trip on: equation (21) ends with a second transpose, "(b_0 − b*)^T", where a column vector would be expected.
- **The inline maths was typed on 2026-11-17** by a helper agent reading pictures of the pages, whose edits were then checked: the prose is word for word what it was, and a LaTeX parser reads every span: 302 spans in the article (Results, Discussion, Methods, the figure and Extended Data legends) and 86 in the supplementary note. Every page from 3 to 26 and every legend page was looked at. Found on the way, and put right from the page: three square roots the text had lost ("variance 2.4/ N" is 2.4/√N, and so 1.7/√N and 1.4/√N), and sums and brackets lost in eight places. Typed as printed, though they look like slips of the authors: "g₁* = 1.2 and g₁* = 1.5" (line 308), A^(t) where (l) is expected (line 426), "D > M = 10 and D < M = 160" (line 693). The displayed equations write vectors upright bold where the page has bold italic; the inline maths follows the page.

### Supplementary

- `data/supplementary/41593_2025_2080_MOESM1_ESM.pdf`: Supplementary Information (4 pages), from the journal's public file server, with a transcription beside it. Its eight numbered equations (the state-space system, the observability and controllability matrices, the system split into recorded and unrecorded neurons) were typed by hand from its pages the same day; two had been set down together ahead of the words between them and were put in their place. Inline maths is as the PDF's text gives it. As printed, one figure reference in it is broken ("Fig. ??D").
- Not fetched: the Reporting Summary.

### Code and data

- Zenodo: https://doi.org/10.5281/zenodo.16618353 ("Dataset and code for generating the figures", 2025, CC BY 4.0)
    - `data/zenodo-16618353/Code_NN.zip` (238 MB), fetched over Zenodo's API, md5 as the record gives it.
    - `data/Code_NN/`: the same archive unpacked by the user (128 files; names and sizes equal to the archive's). Python scripts by figure, with `.npz`, `.pt`, `.mat` and `.h5` data.
- GitHub: https://github.com/emebeiran/connconstr, commit f5f397b88f8dd5c2a5c13558ce6039194a284586 (2025-07-30): repo/connconstr/ (996 kB), cloned by the user. No licence file.
- None of the code was run. `.pt` and `.npz` files are not to be opened with a loader that runs code from the file.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41593_2025_2080_MOESM1_ESM.pdf` → `41593_2025_2080_MOESM1_ESM.md` beside it: 11,085 characters.
