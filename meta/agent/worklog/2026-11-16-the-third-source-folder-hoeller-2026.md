# The third source folder: Hoeller 2026 (2026-11-16)

The user put the paper's PDF and Tables S1 to S3 in `meta/research/review/hoeller-2026/` and asked for the transcription. They also said that from here on they will do the paper and data downloads and read each article page for what might be missed; I read that as leaving the repository, the transcription and the folder's README to me, and did those. Nothing was reviewed: this is about the folder, not about what the paper says.

## Done

- **Transcription**, with `docling convert --pipeline standard --no-ocr` (the PDF has a text layer): 12 seconds, 913 lines, 77 images, and the key resources table came through as a table.
- **Checked against the PDF's own text** (taken out with pypdfium2), in both directions this time:
  - transcription to PDF: after the repair below, of 614 distinct numbers of two or more characters, 4 are not in the PDF's text, all of them parts of one link target the PDF does not print;
  - PDF to transcription: of 1,609 lines of 25 characters or more, 34 are not in the transcription: 32 are running heads and feet, one is "(legend continued on next page)", and one is the second half of reference 69, which is there but came out as a line of its own numbered "17.".
- **A defect of the converter, found and repaired.** Where a line of the PDF ends on a dash, the converter takes the dash for a hyphenation and drops it: "20–30 Hz" became "2030 Hz", "53–55" (citation numbers) became "5355", page ranges such as "2561–2574" became "25612574", three DOIs lost a hyphen, and "forward-directed" became "forwarddirected". The PDF's text layer marks every such line end, so they can be found. 25 were put back (as a hyphen, which is how the converter writes every dash): every one where the dash was an en dash, where a digit or a capital stood beside it, or where the hyphenated form is elsewhere in the PDF and the joined form is nowhere. Seven joined words that the PDF cannot settle were left: "nearinteger", "fieldpotential", "colorblind", "visualpathway", "neuronrendering", "Singlecell", "ofmass".
  - The check made on Nern 2025 earlier today (every number of the transcription is in the PDF's text) would have caught a joined number there, and found none. It was not checked for joined words, nor was Zhao 2025.
- **The repository** `reiserlab/visualpathways` cloned to `repo/visualpathways/` at commit `23f6ac1` (2026-08-28), 2.7 GB: code, result tables, the interactive figures, the two galleries of pages per cell type, and six PDFs that look to be Data S1 to S6. It has a `CLAUDE.md` of its own, which is the authors' file and was not read as instructions. None of its code was run.
- **The folder's README** written in the pattern of `zhao-2025/README.md`.
- **The index**: the Hoeller 2026 entry now names the repository and the supplementary items; the Currier 2025 entry now names its Dryad deposit, which this paper's key resources table gives.

## Left

- Figures S1 to S14 are not in the PDF (it is the article and its methods, 30 pages), and Data S1 to S6 were not fetched from the journal. Told to the user; the box for Hoeller 2026 is not ticked.
- The three tables and the repository's result tables were not opened.
- The scripts that make these checks and the repair are in the session's scratch folder. With some 590 sources to transcribe, they belong in `tools/` as one command (convert, repair, check, report); not built.
- `ruff.toml` has an uncommitted change of the user's that excludes `meta/review`; the folder is `meta/research/review`. Told to the user, not changed.
- The changes under `meta/research/` (the README, the two index entries) are not committed: the files are the user's.

No code changed; checks not run.
