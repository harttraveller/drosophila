## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cell.2017.06.032
- Directory: paper/
- `mapping-the-neural-substrates-of-behavior.pdf`: the journal's PDF (43 pages: the article, its STAR Methods, and Figures S1 to S8 with their legends), fetched by the user in a browser, 2026-11-17.
- The transcription was made with `uv run transcribe pdf`. **The text this PDF carries misreads its maths and symbol fonts throughout**, and the transcription had copied it. Corrected, about 110 places:
    - **a multiplication sign came out as a "3"**, which changes the sense of a result: lines "jumped up to 1003 more than control", "chased up to 203 more" and "groomed their wings over 53 more" are 100×, 20× and 5× (seen on the page); so also "1024×1024 pixel frames" and the eleven dimensions of the apparatus ("12.7 × 305 × 381 mm", seen);
    - a less-than-or-equal sign came out as "%" and a greater-than-or-equal sign as "R": "(FDR ≤ 0.1)", "(p ≤ 0.005)" and the like, 16 places, and "behavior score ≥ 0.5", "expression level ≥ 0.5" (four seen on the page, the rest by the same rule);
    - a mu came out as "m": the scale bars (50 μm, 10 μm; seven places), z = 72.5 μm (twice), "<1 μm³ of the brain" for a voxel, and the antibody concentrations (2, 2.5 and 5 μg/ml). Seen on the page: one scale bar, the voxel, 2 μg/ml. The real millimetres were left (the arena, the plates, the camera's distance, "5 mm ≈ 2 body lengths", the areas in mm²);
    - a tilde, a degree sign and a minus sign came out as characters with no meaning: "∼30,000", "∼10 male", "21.8°C", "10^-5", "k − 1", 38 places;
    - inline maths of the Methods, where brackets, commas, bars and Greek letters were misread ("Pðxt j xt 1Þ" for P(x_t | x_t−1), "½ ð3p=4Þ; ð3p=4Þ" for [−(3π/4), (3π/4)], "s ij ˛ f 1; + 1g" for s^ij ∈ {−1, +1}), about 35 places, by rule from the displayed formulas beside them and from the pages read for those. They are written on the line, with sub- and superscripts not marked.
- **The 23 displayed formulas of the Methods were typed by hand from pictures of pages 19 to 28** (the background model, the pixel and sex classifiers, the behaviour statistics, the bootstrap tests of correlation, the normalisations, and the behaviour-anatomy correlation with its logical combinations). Each has a comment line saying so; the paper does not number them. A LaTeX parser reads all of them. Two things about them: the superscripts i and j of the outlier count are very small on the page and were read at high magnification; and the low-value score b⁻ is printed with (x − μ) in its numerator like the high-value one, and is typed as printed.
- After it the tool lists no lost character and no formula left out. Every number in the transcription is in the PDF's text but for four in web addresses of the reference list.
- The article's three tables were compared with the pages on 2026-11-17 by a helper agent (edits checked: only table rows changed): the key resources table had seven cells with a stray space or a lost superscript; the table of statistical tests had lost four exponents ("2; 205 2;205" is 2,205^2,205), which were restored there and in the running text; and panel C of Figure 2, a table of the classifiers' accuracy that the converter had left as one cell, was transcribed from the picture (14 rows; it has no text layer, so nothing checks it but the eye).
- Not compared with the pages: the figure legends beyond the places above, and the reference list.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser, 2026-11-17.
- Directory: data/
    - `document-s1.pdf`: Tables S1 to S7 (53 pages), with a transcription beside it (`uv run transcribe pdf`). **All seven tables were set right against the PDF on 2026-11-17:**
        - Table S1, the GAL4 lines of the screen: rebuilt from the PDF's own text, one printed row to a row; the converter had run 197 pairs of rows together. 2,206 rows, holding exactly the cells the converter's tables held.
        - Table S2, the definitions of the 116 per-frame features: by a helper agent reading the pages (PDF pages 16 to 26). 95 entries had been run together and are separate again; the 100 equations are LaTeX as printed, and the names have their underscores (`velmag_ctr`). Several equations look like slips of the authors and are typed as printed: `velmag_ctr`, `velmag_nose` and `velmag_tail` have a minus between the two squares under the root, where `velmag` has a plus (looked at again on the page for `velmag_ctr`); `accmag` has y where x is expected in one fraction.
        - Tables S3, S4 and S5: compared cell by cell by the same helper. S3 and two of S4's three pages matched; on S4's second page five pairs of rows had been run together and two cells had drifted; S5 was rebuilt, its three formulas as LaTeX.
        - Table S6, the 872 behaviour statistics (871 distinct; the page prints one twice): rebuilt from the PDF by where each character stands on the page, because rows had been run together and the PDF's text has a space where the page has an underscore in a name. It holds exactly the words the converter's tables held; one row was set by hand, where two names overprint on the page.
        - Table S7, the split-GAL4 lines: printed sideways and read turned by the converter; rebuilt, 12 columns and 21 rows, each line's name and video count checked against the PDF's text.
      The helper's edits were checked: Tables S1 and S6 are untouched by it, and a LaTeX parser reads every formula.
    - `data-s1/` (261 MB, 2,092 files): the designs of the arena and the code of the pipeline (mostly MATLAB, some Python and C++).
    - `data-s2/` (541 MB, 10 files): parameters of the tracker and of the anatomy analysis.
    - `data-s3/` (711 MB, 71 files): the 17 behaviour classifiers (`.jab`) and their scripts.
    - None of these was opened or run. `data-s2/` holds two `.pickle` files, which are not to be opened with `pickle.load`.
- Not fetched: Movies S1 to S4.

### Data: BABAM and the Fly Bowl screen

- Page: https://kristinbranson.github.io/BABAM
- Directory: data/babam/, from http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/ :
    - `BehaviorData.mat` (27,896,142 bytes): the behaviour statistics of the screen.
    - `SupervoxelClusteringData.mat` (48,933,880 bytes).
    - `AverageAnatomyData.zip` (26,179,889,978 bytes, the size the server gives): the average expression image of each GAL4 line. Not unpacked. Its listing reads through to the end: 6,468 entries in a folder `AverageAnatomyData20141028/`, 2,159 `.mat` files and 4,308 `.png` pictures, 29.1 GB unpacked.
- The sizes of all three files are those the server gives. No checksum is published. None was opened; they are MATLAB files, to be read with a plain reader.
- Not fetched: the list of statistics, https://research.janelia.org/bransonlab/FlyBowl/BehaviorResults/behaviorlist.html.

### Repo

- Link: https://github.com/kristinbranson/BABAM
- Commit: c98256a3add96fbed0c1606e752c882e52071336 (2023-05-17)
- Directory: repo/BABAM/ (20 MB)
- No licence file. MATLAB. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/document-s1.pdf` → `document-s1.md` beside it: 192,821 characters.
