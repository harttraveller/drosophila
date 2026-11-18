## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-021-22592-4
- By Europe PMC's record: Learning with reinforcement prediction errors in a model of the Drosophila mushroom body. *Nature communications*, 2021. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC8105414.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8105414.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 126, of which displayed: 27
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC8105414.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41467-021-22592-4.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-021-22592-4.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 145 files, 6.5 MB. 138 are images (the article's figures among them).
- The other files: `41467_2021_22592_MOESM1_ESM.pdf`, `41467_2021_22592_MOESM2_ESM.docx`, `41467_2021_22592_MOESM3_ESM.pdf`, `41467_2021_22592_MOESM4_ESM.xlsx`, `41467_2021_22592_MOESM5_ESM.xlsx`, `41467_2021_22592_MOESM6_ESM.pdf`, `41467_2021_22592_MOESM7_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll experimental data in Fig. 5 and Supplementary Figs. 7, 8 were lifted from figures in the cited publications. No additional experimental data was generated in this work75. Source data are provided with this paper. Code availabilityAll of the code that was used for running simulations and analysing data are made available on the archived github repository 10.5281/zenodo.453142075. The most recent version of this code can be found at: https://github.com/BrainsOnBoard/paper_RPEs_in_drosophila_mb."
- https://github.com/BrainsOnBoard/paper_RPEs_in_drosophila_mb: cloned into `repo/paper_RPEs_in_drosophila_mb/` at 7ec52afb9bd7bb748d94d60dea9f483645a2ce8e (2021-02-10), 107 MB, licence file `LICENSE`. Not run.
- 10.5281/zenodo.453142075: the Zenodo record did not answer

### Still wanted

- 10.5281/zenodo.453142075: the Zenodo record did not answer

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2021_22592_MOESM1_ESM.pdf` → `41467_2021_22592_MOESM1_ESM.md` beside it: 40,269 characters from 23 pages. Compared with the pages: 2026-11-18. Pages 2 to 13, 15, 16 and 19 to 21 of 23, by a helper: 19 formulas written in from the page (the Supplementary Note on the two models), with their minus signs; two 'p < 10⁻⁴'; the symbols of several paragraphs written as maths. Not compared: pages 14, 17 and 18 (figures and their legends), the cover and the references. About a hundred short symbols in the legends are still flat (m+, d-), with their signs right. Supplementary Table 1 is a picture in the Markdown. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/41467_2021_22592_MOESM2_ESM.docx` → `41467_2021_22592_MOESM2_ESM.md` beside it: 275 characters.
- `data/supplementary/41467_2021_22592_MOESM3_ESM.pdf` → `41467_2021_22592_MOESM3_ESM.md` beside it: 85,946 characters from 29 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 2 and 8 of 29, by a helper. The correspondence with the reviewers. One colon, in a reference: all right as they stood; nothing changed.
- `data/supplementary/41467_2021_22592_MOESM6_ESM.pdf` → `41467_2021_22592_MOESM6_ESM.md` beside it: 0 characters.
