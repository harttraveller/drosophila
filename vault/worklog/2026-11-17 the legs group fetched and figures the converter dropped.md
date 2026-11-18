While the user fetched [[Yaksi 2010]] and [[Seki 2010]], everything a plain fetch could get for the next group of "Start here" ("The legs, before any motor neuron is connected", eleven sources) was fetched, transcribed and written up. Nothing was reviewed.

## Two faults of the XML conversion, found and mended in `tools/review`

Both were silent: the report of `transcribe jats` was clean and whole figure legends were missing.

- **A figure inside a figure is passed over.** eLife sets each figure supplement inside its parent figure, and docling reads only the parent. [[Cheong 2026]] lacked 24 legends. **[[Aimon 2023]], converted earlier and described in its README as having them, lacked eight**; it was converted again and its README corrected. The tool now sets each inner figure after its parent.
- **Figures kept apart from the text are passed over.** An author's manuscript in PMC (here the bioRxiv preprint of [[Pugliese 2026]]) holds its figures in a `floats-group` after the body. The five legends of the main figures, with 18 formulas, were missing. The tool now moves them to the end of the text under a heading of its own, which the report names as not the paper's.
- **The check that would have caught both is now made every time**: after the conversion each caption of the XML is looked for in the Markdown, and any that is missing is listed. [[Eckstein 2024]] and [[Pospisil 2024]] were converted again in a scratch folder with it: nothing missing, and the result is the same as the files in place.
- Also: an accent given as an identifier (`<mi>ˆ</mi>`) is read as an accent, and two more symbols have LaTeX.
- Four tests added (29 in the package). `uv run check python` passes.

## What else was learnt about fetching

- **arXiv gives the authors' TeX source** (`https://arxiv.org/e-print/<id>`), and for a preprint that settles the formulas: the displayed equations of [[Guan 2026]] (15), [[Minnick 2026]] (2) and Özdil 2025 (3) were taken from it, not read off the page, and their powers of ten checked against it. One thing to watch: a supplement restarts its equation numbers (Özdil's (S1), (S2)), so the numbers were checked against the PDF's text.
- **Nature serves an article's supplementary files to a plain fetch even when the article itself is for subscribers.** For such an article the address of the PDF answers 200 with the web page, not a PDF: the first bytes must be looked at.
- **A table cell that says only "link" has an address behind it** in the PDF's annotations. [[Azevedo 2024]]'s two supplementary tables (motor neurons by muscle) had 44, each a scene file in a repository the index did not have; it was cloned.
- A manuscript with line numbers in the right margin comes out with a number at the end of each line and each line a list item (Azevedo's Supplementary Information). Cleaned with a scratch script; `tools/review` handles only numbers at the start of a line. Not built into the tool.

## The eleven sources

- **Ticked (six):** [[Cheong 2026]], [[Sturner 2025|Stürner 2025]], [[Karashchuk 2025]] (from the publisher's XML, with the journal's PDF, supplementary files and repository); [[Guan 2026]], [[Minnick 2026]], Özdil 2025 (arXiv PDF and TeX source).
- **In place but for a fetch still running:** [[Vaxenburg 2025]] (XML, PDF, repository; the 21 displayed formulas of its Supplementary Information typed by hand from the pages; the model's datasets on Janelia's figshare, 4.3 GB, found in a footnote and being fetched) and Sapkal 2024's Supplementary Table 3 (the table, the article, all supplementary tables and source data, the repository; one archive of the 211 GB of figure data on Edmond, the connectome-model simulations, 5.7 GB, being fetched).
- **Need the user:** [[Azevedo 2024]] (the article is for subscribers; its Supplementary Information, which holds the tables the index wants, is in place), [[Pugliese 2026]] (the journal's article; the preprint and the journal's supplement are in place), [[Strauss 1990]].

## Seen in passing, for the review (not followed up)

- [[Vaxenburg 2025]]'s Supplementary Information says its flight reference trajectories are of *Drosophila hydei*, and the journal's page describes Supplementary Video 3 as confocal imaging of the body parts of "a single female Drosophila". Both bear on [[Q029 which animal is the body|Q029]].
- [[Seki 2010]], Table 1, gives a firing threshold, input resistance and spike shape for four classes of antennal lobe local neuron ([[Q012 lln1 bc sign|Q012]]).

## For the tool, not done

- Line numbers at the end of a line (above).
- A count, in `transcribe pdf`'s report, of how many of the PDF text's lost signs the converter recovered (see the entry on [[Seki 2010]]).

## Later the same day: what the user fetched, and Strauss 1990 given up

- **[[Azevedo 2024]]**: the user's PDF is the authors' manuscript from PMC. Transcribed (two exponents corrected). Ticked.
- **[[Pugliese 2026]]**: the user's PDF turned out not to be the journal's article, nor the version already transcribed. Its abstract and Methods are worded differently from the preprint's version 2 (the PMC XML), while **the journal's abstract is version 2's but for two words**. So the XML transcription stays the one to read, and the PDF is kept as an earlier manuscript, for its figures; that it is version 1 is a guess. The journal's typeset article is for subscribers and is not in the folder. Ticked, with that said in the index and the README.
- **[[Seki 2010]]**: the four files the user fetched are the article's own Figures 1 to 4, not Supplemental Figs. S1 to S4 (each was looked at against its legend). The journal's site refuses a plain fetch, so whether the supplement is still offered is the user's to see. Not ticked.
- **[[Strauss 1990]] cannot be had** (the user: paywalled, no open copy). The index now has a third mark, `[-]`, for a source that could not be had, and its entry says what stands in. Two open articles of the index's section 5.3 with the same measurements ([[step length]], frequency and [[swing duration]] against speed) were fetched in its place: **[[Mendes 2013]]** (ticked) and **[[DeAngelis 2019]]** (article and code in place; its Dryad dataset of walking kinematics, 8.3 GB, needs the user). [[Q021 body constants|Q021]] has a dated note; nothing else in the project cited [[Strauss 1990]] (searched).
- 28 boxes ticked, one marked not obtainable.

## Later still: Seki 2010 closed; what Dryad asks for

- The user found [[Seki 2010]]'s supplement at the foot of the article page: one PDF, Supplemental Figs. 1 to 4 (8 pages), transcribed. Supplemental Fig. 4 is the [[GABA]] and ChAT staining behind the article's counts ([[Q012 lln1 bc sign|Q012]]). Ticked: 29 boxes.
- **Corrected: Dryad does not need an account.** The user showed the request a browser makes; the site hands files out through that request, behind a check a plain fetch does not pass, and only the API wants a token. Every README and index line that said "account" was changed. The download stays the user's: the browser's cookies and tokens were not replayed.
- The user's request lists the six files of [[DeAngelis 2019]]'s dataset with their sizes, which sum to the record's 8,329,531,331 bytes; they are in that folder's README, to check the zip against when it arrives.
