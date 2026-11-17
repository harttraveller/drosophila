## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.64898/2026.08.21.745055 (bioRxiv, one version, 2026-08-25, CC BY-NC-ND)
- Directory: paper/
- Fetched by the user in a browser (bioRxiv refuses a plain fetch). 32 pages: the article and its Methods.
- The transcription was made with `uv run transcribe pdf` (11 dashes put back). Corrected from pictures of the pages:
    - the twelve numbered equations of the Methods, which the converter had left out, were typed by hand from pages 20, 21, 22, 24, 25 and 28 (equation (3), two lines, had been two placeholders);
    - **powers of ten**. This PDF's text gives an exponent with no gap: "1.5 × 107" is 1.5 × 10^7, "1016" is 10^16, "10-3" is 10^-3. 38 were written with a caret: 26 after a multiplication sign (the p-values and counts), and twelve that stand alone (10^-300, 10^21–10^22, 10^16 twice, ∼10^2, ∼10^3, 10^-1 four times, the learning rate 10^-3, the range 10^-3–10^-5). Seen on the page: 1.5 × 10^7, 10^16, λ ≈ 10^-1, the learning rate, and the range; the rest follow from the rule;
    - the symbols with a hat, a superscript and a subscript that had come apart ("ˆ Fk(t)", "W out i", "nsyn i,k") were written as maths.
- **The inline maths was typed on 2026-11-17** by a helper agent reading pictures of the pages, whose edits were then checked: the prose is word for word what it was, and a LaTeX parser reads every span: 279 spans in the article and 116 in the supplement, with every page of both looked at (but the reference lists). Powers of ten stay outside the dollar signs, as before. Five hyphens lost at a line end were put back in the article and two in the supplement.

### Supplementary

- Link: the preprint's page, as above. Fetched by the user in a browser.
- Directory: data/
    - `supplementary.pdf` (26 pages): Supplementary Figs. 1 to 13, Supplementary Tables 1 to 3 and Supplementary Notes 1 to 4, in one file, with a transcription beside it (`supplementary.md`, made with `uv run transcribe pdf`; eight dashes put back).
    - Its seven numbered equations (the baseline's loss, the avalanche definitions, the likelihood-ratio statistic) had been left out and were typed by hand from pages 19, 20 and 22; two had been set down after the sentence that follows them and were put back in their place.
    - Fourteen powers of ten written with no gap were corrected, as in the article ("1.5 × 107", "10-308").
    - The supplement's tables were compared with the page on 2026-11-17, cell by cell: Supplementary Table 2 (the abbreviations of the neuropils) had group headings split over two columns, two rows run together and one merged row ("CRE SCL"), and was mended, 84 rows in all now; Tables 1 and 3 matched but for one cell. Four more powers of ten written on the line were found and corrected ("∼ 1021" is ∼10^21; "-104" and "-107" are −10^4 and −10^7; "107 magnitudes" is 10^7), two of them looked at again on the page.

### Data and code

- The paper's own preprocessed data, trained weights and figure code: "will be made available upon acceptance of the manuscript". Nothing to fetch yet.
- The recordings it is fitted to are those of Turner, Mann and Clandinin: https://doi.org/10.6084/m9.figshare.13349282, fetched into `turner-2021/data/` (their own source in the index).

### Repo

- Link: https://github.com/chaobrain/brainx
- Commit: 4547f6f3956dcbb31a65de892255a58f82e3fb6d (2026-11-08)
- Directory: repo/brainx/ (36 MB)
- Licence: Apache-2.0. This is the simulation framework the paper says its code is built on, not the paper's code. Not run.
