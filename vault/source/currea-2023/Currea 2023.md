## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s42003-023-04575-x
- By Europe PMC's record: Measuring compound eye optics with microscope and microCT images. *Communications biology*, 2023. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC9992655.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC9992655.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC9992655.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s42003-023-04575-x.pdf`: the journal's PDF, from https://www.nature.com/articles/s42003-023-04575-x.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 18 files, 14.2 MB. 15 are images (the article's figures among them).
- The other files: `42003_2023_4575_MOESM1_ESM.pdf`, `42003_2023_4575_MOESM2_ESM.pdf`, `42003_2023_4575_MOESM3_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Code availabilityThe ODA module, written in Python, is available for download: www.github.com/jpcurrea/ODA/. The version of the package used in this paper is available in our online dataset at 10.6084/m9.figshare.2152114261. Data availabilityAll datasets and code are freely available at 10.6084/m9.figshare.2152114261. The image stack of the µCT data for the A. mellifera scan was drawn from Taylor et al. (2018)37 and is available at https://www.morphosource.org/Detail/ProjectDetail/Show/project_id/64662."
- http://www.github.com/jpcurrea/ODA/: cloned into `repo/ODA/` at f71606d6f160e97d601cb6e75a0394df1407c3cb (2024-10-09), 488 MB, licence file `LICENSE`. Not run.
- 10.6084/m9.figshare.2152114261: the figshare record did not answer (a collection, or gone)
- https://www.morphosource.org/Detail/ProjectDetail/Show/project_id/646: named in the statement; not fetched.
- https://www.morphosource.org/Detail/ProjectDetail/Show/project_id/64662: named in the statement; not fetched.

### Still wanted

- 10.6084/m9.figshare.2152114261: the figshare record did not answer (a collection, or gone)

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/42003_2023_4575_MOESM1_ESM.pdf` → `42003_2023_4575_MOESM1_ESM.md` beside it: 54,912 characters from 23 pages; 5 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 12, 14, 15 and 19 of 23, by a helper. The correspondence with the reviewers. Five places: all right as they stood; nothing changed.
- `data/supplementary/42003_2023_4575_MOESM2_ESM.pdf` → `42003_2023_4575_MOESM2_ESM.md` beside it: 1,317 characters from 2 pages.
- `data/supplementary/42003_2023_4575_MOESM3_ESM.pdf` → `42003_2023_4575_MOESM3_ESM.md` beside it: 1 characters from 8 pages; pages with almost no text: 1, 2, 3, 4, 5, 6, 7, 8.
