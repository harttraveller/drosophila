The user said to go on with the next sources under "Start here" and to tell them what is left for a browser. Nothing was reviewed.

## Structured full text instead of a PDF

- **Europe PMC serves the full text of an open-access article as JATS XML**: `https://www.ebi.ac.uk/europepmc/webservices/rest/<PMCID>/fullTextXML`. For [[Eckstein 2024]] (PMC11106717) it is the publisher's version, CC BY, with 22 displayed and 118 inline formulas as MathML, the 13 figure legends, the key resources table and the list of supplements. The service answered 503 several times before it answered 200; a retry is enough.
- **It is not there for an author's manuscript**: [[Liu 2022]] (PMC8825683, NIHMS1762248, no open licence) answers 500, and Europe PMC's and PMC's PDF addresses refuse a plain fetch.
- **docling reads JATS and leaves every formula out** ("we assigned a confidence value  to a neuron n as:"). So the formulas are converted here: each is replaced by a token in a copy of the XML, docling converts the copy, and the tokens are replaced by LaTeX written from the MathML. For [[Eckstein 2024]] all 140 came through, `latex2mathml` parses every one, and the sentences of the XML are in the Markdown.
- This removes, for articles that have it, the whole class of error found today in the PDFs: the text is the publisher's text, not what a PDF's fonts happen to give.

## The tool: `tools/review/`, `uv run transcribe`

The scripts of the last two days were in the session's scratch folder. They are now a workspace package with three commands (`pdf`, `jats`, `check`), described in `CLAUDE.md` and in the review folder's README.

- `dashes.py`: the repair of dashes dropped at a line end. `checks.py`: numbers the PDF's text lacks, lines of the PDF's text the Markdown lacks, and the list of places to settle by eye (formulas left out; a colon between digits, an overline run or root sign, a power of ten on the line, an equals sign tight between symbols, a semicolon inside brackets). `mathml.py`, `jats.py`: the conversion above; the XML is parsed with defusedxml. Twelve tests on made-up inputs.
- Run on a fresh copy of the [[Hoeller 2026]] PDF it lists every place corrected by hand yesterday and today (57 places), which is the test that matters.
- **It found what the scripts had missed.** The first two transcriptions ([[Zhao 2025]], [[Nern 2025]]) were made before the dash repair existed: five and six dashes were missing ("LOP1LOP4", "19F01LexA", "LMEM", "splitGAL4"), now put back. One in [[Hoeller 2026]] (inside a web address) had been skipped by a rule that was too cautious. The report also showed two powers of ten written on the line, in [[Berg 2026]] ("1×10- 4") and [[Lappalainen 2024]] ("2.6 × 10 -6"); both corrected.
- `uv run check python` passes (378 tests). The full `uv run check` was started; its result is in the note below.
- Not in the tool: fetching (the XML, a journal's PDF, a bucket, a Zenodo record). Those scripts are still in the scratch folder.

## The three sources

- **Transmitter ground truth**: `flyconnectome/drosophila_neurotransmitters` cloned at `a941741` (2026-06-23), 119 MB, CC BY 4.0. `gt_data.csv` has 6,107 rows; `gt_sources/male_cns/` holds the match to MaleCNS. The address [[Berg 2026]] gives redirects to this one. Complete; ticked.
- **[[Eckstein 2024]]**: the XML and its Markdown are in `paper/`. The Zenodo record 10593546 (v2.0.0, 2024-05-09, CC BY 4.0, 12.5 GB in 12 files with content; six files of the record are empty, 0 bytes, by the record's own listing) is being fetched with each md5 checked. The XML's list of supplements names Document S1 (supplemental references) and Data S1 to S8; the record has `supplemental_data_1` to `_8`. Left for the user: the journal's PDF, for the figures.
- **[[Liu 2022]]**: nothing can be fetched without a browser; the folder has a README that says what is wanted.

## Later the same day: Liu 2022, and a second way a PDF's text goes wrong

The user fetched the [[Liu 2022]] article and its supplements, and the [[Eckstein 2024]] PDF.

- **[[Liu 2022]]'s PDF (Current Biology, 2022) misreads its symbol font**, differently from the 2026 Cell PDFs. In its text a minus sign and a tilde are characters with no meaning, a multiplication sign is a "3", a mu is an "m" and an omega is a "U". So the transcription said the reversal potential "was set to 10 mV" with a stray mark for the minus, "0.6 mF/cm 2" for 0.6 μF/cm², "17.2 kU cm 2" for 17.2 kΩ cm² and "60 mm" for 60 μm: the parameters of the paper's compartmental model, some of them wrong by a factor of a thousand as written. The tool's report, as it stood this morning, listed none of them. Found by reading the lines with numbers and units after the report came back clean.
- **31 places corrected** from pictures of pages 4, 7, 9, 14, 16 and 17; which were looked at and which follow the rule is in the folder's README.
- **The tool now lists these too**: a character that stands for nothing (in the Markdown, and in the PDF's own text, where a converter may drop it without a trace), a "3" between a number and a power of ten, a unit written with m or U. Run over the six articles so far, it lists only real millimetres and millilitres in the others, and ligatures inside figures.
- **The lesson for the checks**: a report with nothing in it is not a clean paper. Each new publisher and year can misread in a new way. After the report, the lines that carry numbers with units are read once by eye.
- Two faults of mine in the tool, found on its first real use and fixed: it ran docling from the wrong folder, so the links to the figures were written with the path from the repository's root (and, after a first fix, as absolute paths); and while tidying I deleted the folder that held this paper's figure images, which were made again by running the conversion once more.
- **The XML conversion now puts citation numbers in square brackets.** In the XML they are superscripts and came out set against the word before ("hormones24,25,26", "[[GABA]].86,87,88"), where a number can be misread.
- **[[Eckstein 2024]]'s PDF against its XML**: of 448 sentences of the Markdown made from the XML (60 letters or more, no formula), 425 are found letter for letter in the PDF's text; the two of the other 23 that were looked at are sentences the PDF's text interrupts with a page foot or figure lettering. So the XML is the text of the journal's version.
- **[[Liu 2022]]'s own deposits** were fetched: the repository `txzliu/connectome_to_function` (commit `19d5a00`, MIT) and three Zenodo records, every md5 checked. The three data archives were unpacked. [[Liu 2022]] is ticked: seven boxes.
- **[[Eckstein 2024]]'s Zenodo record** came down whole: 12 files, 12,534,221,139 bytes, every md5 as the record gives it. The first table's columns are those the paper gives for Data S1. [[Eckstein 2024]] is ticked: eight boxes. The full `uv run check` run this morning passed every step; after the later changes to the tool `uv run check python` passed (the Rust and app parts were not touched and not run again).
