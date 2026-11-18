The user asked for as much of [the index of sources](../source/index.md) as could be fetched overnight, with whatever could not be fetched written under its heading, unticked, for them to go through in the morning.

## What was done

- **`uv run intake` was run over all 547 unticked sources**, twice, the second time with more routes, and then once more over the sources each later route bore on. Before: 42 of 590 ticked. After: **216 ticked, 373 unticked, 1 marked not obtainable** (Strauss 1990, as before).
- **Of the 573 articles, preprints and reviews, 349 now have a transcription to read.** 202 are ticked. 147 have the text and still want the PDF for the figures, supplementary files or data. 222 want the article itself.
- About 140 GB of data and code came in; `vault/source/` holds 535 GB.
- **Nothing was read.** Every note the program wrote says so. 26 of the transcriptions are from a PDF and were not compared with the pages; the rest are from the publisher's XML or the authors' LaTeX.
- Each unticked entry has a line "Still wanted" that says what is missing and where it is. `uv run intake --list` prints the same grouped by the site that has it, the A's first; a copy as of this morning is in `tmp/intake/wanted.md` (not tracked).
- Each entry of the index now links its source's note beside the folder's name.
- Ten entries had only a search tool's link. Their DOIs were looked up in Crossref by title and written into the index, each with a note saying so.

## Routes added to the tool

All are plain fetches from services that offer them; [intake.py](../../tools/review/drosophila_review/intake.py) has each.

- **PubMed Central's public data set** (the `pmc-oa-opendata` bucket): the XML of articles NCBI's E-utilities refuse to hand out, and the PDF, figures and supplementary files of open ones that Europe PMC's archive lacks.
- **Copies Europe PMC's record lists as free**: a university's or Zenodo's copy of an article whose publisher refuses. Eight articles came in this way. The note says the copy may be the accepted manuscript and not the journal's pages.
- **An eLife reviewed preprint** is not in Europe PMC under eLife's DOI. eLife's interface names the preprint that was reviewed, and that is looked for. [[Marin 2024]]'s text is therefore the bioRxiv version, and its note says so.
- **CaltechDATA, OSF, and a file an address names outright** (the hemibrain's adjacency tables, from the public address of Google's storage).
- **An article the index gives without a DOI**: by its arXiv, PubMed Central or PubMed number, or a link that is itself a PDF.
- A Dataverse table is fetched in its original form and checked against that form's size.

## What went wrong, and what was changed

- **A false tick.** Götz 1964 was ticked from a Zenodo copy that is one page, the summary. A copy is now taken for the article only if its text is longer than 6,000 characters; the entry is unticked again. Every other transcription was checked for length: the shortest PDF transcription is 18,000 characters, and one XML is short because the source is a one-page meeting abstract.
- **A reader's note overwritten.** [[Turner 2021]] had a note written by hand and an unticked box; the first run replaced the note. It was restored from the repository. The tool now keeps a note it did not write and puts its report under `## Unattended fetch` at the end.
- **Where a text came from was said wrongly on a second run**: 88 notes said "from Europe PMC" of a file fetched from NCBI. The notes were corrected and the tool now tells by the file.
- PubMed Central's newer XML carries an element that made the converter refuse the file. `transcribe jats` removes it. The sources that failed on it were run again.
- Addresses in a statement ran into the next word or a footnote's number ("zenodo.19424913.The"). The first kind is cleaned. The second cannot be told from a real number: Bennett 2021 and Currea 2023 each name a record that does not answer, and stay unticked for it.

## Left for the user

- **The articles at sites that refuse a plain fetch**, 310 in all between whole articles and PDFs wanted for figures: Elsevier 139, Journal of Experimental Biology and Development 33, Nature 24, Journal of Neuroscience 21, PNAS 17, Wiley 13, bioRxiv 12, Springer 12, Science 9, Journal of Neurophysiology 8, Royal Society 6, Annual Reviews 5, others 11.
- **Supplementary files** of 91 sources, mostly authors' manuscripts in PubMed Central, whose files neither archive holds.
- **Dryad** (31 deposits) and **Mendeley Data** (8), which hand files to a browser only.
- **13 deposits over the size limit** (15 GB in the last run), about 1.3 TB together: Bates 2026 (499 GB and 252 GB), Rayshubskiy 2025 (147 GB), Mano 2023 (89 GB), Dombrovski 2025 (15, 24 and 45 GB), Gauthey 2026 (35 and 45 GB), MABe22 (34 GB), Cornean 2024 (29 GB), Parigi 2019 (23 GB), Gattuso 2025 (17 GB). `uv run intake --only <folder> --each-gb <n>` fetches one.
- **20 pages to be looked at by hand** (a project's website, a download page behind an account), 7 repositories that did not clone, and one video of Haustein 2024's deposit that failed twice.
- A PDF put in a source's `paper/` and supplementary files put in its `data/` are taken up by the next `uv run intake`: it transcribes the PDF if there is no text yet, writes the note again and ticks the box when nothing is wanted.

## Not done

- No source was read into the vault. By [[vault interaction]], that happens when work needs it.
- The PDF transcriptions were not settled against the pages (`uv run transcribe check`, `uv run transcribe tables`).
- The arXiv articles were transcribed from the PDF, not from the authors' LaTeX, which `uv run transcribe tex` reads better.

`uv run check python` passes (42 tests of the tool).
