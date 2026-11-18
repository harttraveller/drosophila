The user downloaded the first source of the literature campaign by hand, [[Zhao 2025|meta/research/review/zhao-2025/]] (paper, data, repository), wrote `meta/research/review/README.md` to say how the folders are laid out, and asked whether the structure is good. Nothing was reviewed: this is about the folder, not about what the paper says.

## What was found

- **Layout.** `paper/`, `data/`, `repo/` under an author-year folder, the name the index gives. Good as it is. A deposit that belongs to a paper sits in that paper's `data/`, not in a folder of its own; the index entry for the eye map's micro-CT deposit now says so.
- **The ignore rules reach too far.** `.gitignore` has `data` and `repo` with no path, so they hold for the whole repository: `git check-ignore` shows a new file in `crates/drosophila-core/src/data/` (the graph builder) would be ignored. Reported to the user; not changed, the file is theirs.
- **The notes on where things came from are not tracked**, because they are inside the ignored folders (`data/index.md`, a `SOURCE.md`). The repository clone is at commit `99d2a43` (2025-07-09) of `reiserlab/eyemap_T4`, which is written down nowhere that is tracked.
- **The transcription.** The README's command uses docling's `vlm` pipeline, which reads the page as a picture. Compared with the text the PDF itself carries (taken out with pypdfium2):
  - numbers held: of 301 distinct numbers of two or more characters in the body, 299 are in the PDF's text, and the other two are a comma read as a point in a pair of reference numbers and a grant number;
  - names did not: "inter-ommatial" for inter-ommatidial (4 times), "multicouple stachic" for multicolour stochastic, "neopils", "hexamethylidilazane", "natervalue" for the natverse package, "FAFB-FFNI", garbled genotypes, garbled author names in the reference list;
  - from the reporting summary on, 1,240 of the file's 1,960 lines are a loop ("Plants" 331 times, "GFP anti-" 281 times);
  - 79 image files, 48 of them under 5 kB.
- **The same PDF through `--pipeline standard --no-ocr`** (written to the session's scratch folder, not kept): 16 seconds, 628 lines, 14 images (the figures), no loop, and none of the misreadings above, because it takes the PDF's own text. Neither run gave a test of tables or equations: this paper's body has none that either produced.
- **What is committed.** The PDF (22 MB) and the 79 images went into `dev` with the Markdown. Over some 500 articles that is of the order of 10 GB of history, and about half the list is paywalled.
- **What was fetched that is not wanted.** `elife-04577-supp1-v1.xlsx` is, by its own description, the driver-line list of a 2014 paper on the mushroom body; the FlyLight imagery is pictures of driver lines. Neither is needed. The 12 GB of micro-CT stacks are raw scans; the processed tables that ticket [[Q023 photoreceptor columns|Q023]] asks for look to be the `.RData` files in the repository's `data/` folder (`eyemap.RData`, `lens_ixy.RData`, `med_ixy.RData`, `microCT/`), which have not been opened.

## For the review step

A transcription made with the `vlm` pipeline is good for reading and for numbers, and is not to be trusted for a name (a cell type, a driver line, a reagent, a package, an author) or a symbol: check those against the PDF before writing them down. Say in [[references|references.md]] which transcription was read.

## Not done

No code changed; checks not run. The `.RData` and `.mat` files were not opened (they are untrusted data, and R's `load` is not a safe reader for them: a plain parser is wanted). Nothing in the README, `.gitignore` or the user's folders was changed.

## Later the same day: the user's changes, looked at

The user scoped the ignore rules to `meta/research/review/*/data/`, `*/repo/` and `*/paper/` (so nothing of a paper is tracked now, the transcription included), moved the notes on sources to a tracked [[Zhao 2025|zhao-2025/README.md]], renamed the micro-CT folder to ASCII, added the `standard --no-ocr` command to the review README, and made the transcription again with it. Checked: a new file in `crates/drosophila-core/src/data/` is no longer ignored; the transcription is 628 lines with 14 images, no loop and none of the misreadings listed above; both commands in the README parse. Left to the user: the repository's commit (`99d2a43`) and the date fetched are not yet in the source's README, and the spreadsheet from the 2014 mushroom-body paper is still in `data/` described as part of this source.
