# Hoeller 2026 finished off, and Lappalainen 2024 fetched without the user (2026-11-17)

The user confirmed the division of work: "wherever you can identify an operation that I would otherwise have to do you should do it… we'll get the literature down the fastest if I am only doing the things that I am needed to do." They asked what is left for Hoeller 2026 and what is next. Nothing was reviewed.

## Hoeller 2026

- **Data S1 to S6 are in the repository already.** `pdfversion/gallery_vpn.pdf` has 352 pages, one per visual projection neuron type, and `gallery_vcbn_1.pdf` to `_5.pdf` have 5,527 together, one per central-brain type; the paper describes Data S1 as a summary per projection neuron type (about 350) and Data S2 to S6 as summaries for all the central-brain types (over 5,000). Taken as those; not compared with the journal's files.
- **Figures S1 to S14 still need the user.** cell.com answers a fetch that is not from a browser with 403; the article is not in PMC (Europe PMC: not open access there, no supplementary files); the bioRxiv preprint (doi:10.64898/2025.12.22.696097, two versions, December 2025) answers 429, and is the text before the revision anyway.
- The folder's README and the index edits of yesterday are committed now, under the user's word that such steps are mine to do.

## Lappalainen 2024, done without the user except for one thing

- **What can be fetched without a browser, found by trying:** the journal's PDF at `https://www.nature.com/articles/<id>.pdf`; the article page itself, which lists the supplementary files; and those files at `static-content.springer.com`. Europe PMC's PDF render answered 403, and its supplementary-files call returned a file that is not a readable zip.
- Fetched: the PDF (26 pages, Extended Data included), Supplementary Information (17 pages) and the Supplementary Data zip (eight files, unpacked after checking that no name leaves the folder). Left: the Reporting Summary and the Peer Review File.
- `TuragaLab/flyvis` cloned at commit `0a69fa2` (2026-10-13), 226 MB, MIT. None of its code was run.
- **The pretrained models are not in the repository.** Its download script (read, not run) takes two zips from a public Google Drive folder with a key of the authors' written in the script. The key was not used: it is theirs, and the folder is a browser download for the user. The folder's link and the two checksums are in the README.
- **Transcription:** standard pipeline, 7 seconds. Nine hyphens restored; every number of two or more characters is in the PDF's text. Of 1,342 lines of the PDF's text of 25 characters or more, 47 are not in the transcription: running heads, labels inside figures, and the equations.
- **Equations are not transcribed by the standard pipeline**: 21 lines of `<!-- formula-not-decoded -->`. For a paper whose point is a model, that is the part most wanted. A second run with `--enrich-formula` was started into the scratch folder; it had not finished after ten minutes (the first paper took 7 seconds without it) and its result is not in the folder. The README says to read the equations from the PDF. The three transcriptions made before this one have no such placeholder.

## Left

- Hoeller 2026: Figures S1 to S14 (user). Lappalainen 2024: the two Drive files (user); the equations.
- The scripts are still in the scratch folder; not yet a tool.
- Neither box is ticked.

No code changed; checks not run.

## Later the same day: the equations

The run with `--enrich-formula` finished: 705 seconds against 7, and the rest of the Markdown is line for line the same as the first run, with a LaTeX equation where each of the 21 placeholders was. The equations have the right shape and wrong details: the subscript "central" is spelled eight ways across the equations ("contral", "cortarl", "contris", "octral", "ortral", "cetral", "certar", and "central" in only three places), the superscript "rest" comes out once as "test", one loss term has lost the hat on its second argument, and one equation has grown the word "Identively". So they are like the `vlm` pipeline's text: good for the form, not for a symbol. They are in the folder's transcription now, each under a comment line that says it was read from a picture by a model and is not checked; the README says the same. None was corrected by hand: reading the 21 against the PDF belongs to the review of this paper.

For the tool: run the formula option only when the first run leaves placeholders, and mark every equation it gives.

## Later still: the equations typed by hand

The user asked for the equations to be read and corrected by hand. Pages 10 to 14 of the PDF (the Methods) were rendered as pictures of half a column each and read; one line and one legend were looked at again at twice the size.

- **All 21 displayed equations replaced** with LaTeX typed from the page. The machine-read ones are gone from the file; a copy of the transcription as it was is in the scratch folder only.
- **49 pieces of inline maths replaced** as well: 48 in the Methods and the t statistic in one Extended Data legend. The PDF's text layer gives these with the subscripts and superscripts out of order ("τ τ Δt = max( , ) i i" for τ_i = max(τ_i, Δt)), and that is what the converter had copied. Every replacement was made by exact match, once.
- **Checks:** braces, `\left`/`\right` and environments balance in all 113 maths spans of the Methods; `latex2mathml` parses every one; the displayed ones were printed back as plain text and read against the pages again. They were not rendered as pictures.
- **Written as printed, including three things a reader may trip on.** None was changed; they are for the review of this paper:
  - the inline "simple dynamics" on page 10 is printed τ_i V_i = −V_i + Σ_j w_ij f(V_j) + V_i^rest, with no dot over the V on the left, where equation (1) has one;
  - "QP + 2T = 55,185" with Q = 604, P = 91, T = 65: 604 × 91 + 130 is 55,094, and 55,185 is what Q = 605 gives. The other three counts on that page come out as printed;
  - in the definition of d*, the sum runs over θ* and the exponential is printed with θ.
- Maths outside the Methods (the main text and the other legends) was searched for the same disorder and only the one legend was found; it was not read against the pages.

## Later still: both folders complete, both boxes ticked

The user fetched Data S1 to S6 for Hoeller 2026 and the two Google Drive zips for Lappalainen 2024, and asked whether anything else is needed.

- **Hoeller 2026, the supplemental figures.** They were not in the folder, but the journal's `mmc11.pdf` was in the user's Downloads folder: the article followed by the supplemental information, 50 pages, of which pages 31 to 50 are Figures S1 to S14 with legends. Copied into `data/`, the 20 pages cut out as a PDF of their own and transcribed (5 seconds; six dashes restored; all 43 numbers of two or more characters and all 174 lines of 25 characters or more agree with the PDF's text). So the supplemental figures of a Cell paper are in the last `mmc` file, not in a file of their own.
- **Hoeller 2026, Data S1 to S6.** The journal's six files have the page counts of the repository's six plus one cover page each (353 against 352; 5,532 against 5,527). The bytes differ. Pages not compared one by one.
- **Lappalainen 2024, the models.** The two zips in the Downloads folder have exactly the sha256 values written in the repository's download script, and the unpacked folders hold the same names and sizes as the zips (250 files and 65). Not opened: the checkpoints and pickles run code when loaded the usual way, which the README now says.
- The index has four boxes ticked: Zhao 2025, Nern 2025, Hoeller 2026, Lappalainen 2024.
- Two files outside the repository were read for this (the zips and `mmc11.pdf` in the user's Downloads folder), found by listing that folder for the names the user said they had downloaded. Nothing there was changed.

