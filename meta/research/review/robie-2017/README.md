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
- Not compared with the pages: the figure legends beyond the places above, and the reference list.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser, 2026-11-17.
- Directory: data/
    - `document-s1.pdf`: Tables S1 to S7 (53 pages: the GAL4 lines of the screen; the definitions of the per-frame features; the training of the behaviour classifiers; and so on to the split-GAL4 lines), with a transcription beside it (`uv run transcribe pdf`; every number in it is in the PDF's text). **Its tables were not compared with the pages**, and Table S2 gives each feature's equation in a maths font whose text is out of order (subscripts and brackets on the line, five root signs, 17 large brackets lost): take an equation of Table S2 from the PDF, not from the transcription.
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
