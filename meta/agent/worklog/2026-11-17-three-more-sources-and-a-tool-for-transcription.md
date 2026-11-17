# Three more sources begun, and a tool for transcription (2026-11-17)

The user said to go on with the next sources under "Start here" and to tell them what is left for a browser. Nothing was reviewed.

## Structured full text instead of a PDF

- **Europe PMC serves the full text of an open-access article as JATS XML**: `https://www.ebi.ac.uk/europepmc/webservices/rest/<PMCID>/fullTextXML`. For Eckstein 2024 (PMC11106717) it is the publisher's version, CC BY, with 22 displayed and 118 inline formulas as MathML, the 13 figure legends, the key resources table and the list of supplements. The service answered 503 several times before it answered 200; a retry is enough.
- **It is not there for an author's manuscript**: Liu 2022 (PMC8825683, NIHMS1762248, no open licence) answers 500, and Europe PMC's and PMC's PDF addresses refuse a plain fetch.
- **docling reads JATS and leaves every formula out** ("we assigned a confidence value  to a neuron n as:"). So the formulas are converted here: each is replaced by a token in a copy of the XML, docling converts the copy, and the tokens are replaced by LaTeX written from the MathML. For Eckstein 2024 all 140 came through, `latex2mathml` parses every one, and the sentences of the XML are in the Markdown.
- This removes, for articles that have it, the whole class of error found today in the PDFs: the text is the publisher's text, not what a PDF's fonts happen to give.

## The tool: `tools/review/`, `uv run transcribe`

The scripts of the last two days were in the session's scratch folder. They are now a workspace package with three commands (`pdf`, `jats`, `check`), described in `CLAUDE.md` and in the review folder's README.

- `dashes.py`: the repair of dashes dropped at a line end. `checks.py`: numbers the PDF's text lacks, lines of the PDF's text the Markdown lacks, and the list of places to settle by eye (formulas left out; a colon between digits, an overline run or root sign, a power of ten on the line, an equals sign tight between symbols, a semicolon inside brackets). `mathml.py`, `jats.py`: the conversion above; the XML is parsed with defusedxml. Twelve tests on made-up inputs.
- Run on a fresh copy of the Hoeller 2026 PDF it lists every place corrected by hand yesterday and today (57 places), which is the test that matters.
- **It found what the scripts had missed.** The first two transcriptions (Zhao 2025, Nern 2025) were made before the dash repair existed: five and six dashes were missing ("LOP1LOP4", "19F01LexA", "LMEM", "splitGAL4"), now put back. One in Hoeller 2026 (inside a web address) had been skipped by a rule that was too cautious. The report also showed two powers of ten written on the line, in Berg 2026 ("1×10- 4") and Lappalainen 2024 ("2.6 × 10 -6"); both corrected.
- `uv run check python` passes (378 tests). The full `uv run check` was started; its result is in the note below.
- Not in the tool: fetching (the XML, a journal's PDF, a bucket, a Zenodo record). Those scripts are still in the scratch folder.

## The three sources

- **Transmitter ground truth**: `flyconnectome/drosophila_neurotransmitters` cloned at `a941741` (2026-06-23), 119 MB, CC BY 4.0. `gt_data.csv` has 6,107 rows; `gt_sources/male_cns/` holds the match to MaleCNS. The address Berg 2026 gives redirects to this one. Complete; ticked.
- **Eckstein 2024**: the XML and its Markdown are in `paper/`. The Zenodo record 10593546 (v2.0.0, 2024-05-09, CC BY 4.0, 12.5 GB in 12 files with content; six files of the record are empty, 0 bytes, by the record's own listing) is being fetched with each md5 checked. The XML's list of supplements names Document S1 (supplemental references) and Data S1 to S8; the record has `supplemental_data_1` to `_8`. Left for the user: the journal's PDF, for the figures.
- **Liu 2022**: nothing can be fetched without a browser; the folder has a README that says what is wanted.
