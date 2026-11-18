The user asked, after the [[2026-11-18 the sources of the index fetched unattended|overnight fetch]], whether anything in the index had been left without a transcription, and then for as many transcriptions as could be run and a spot check of the ones that need it.

## What was found untranscribed

- Every article's PDF had a transcription. One article had been missed: Asis 2026, whose DOI is in lower case in the index, which the tool's match for arXiv did not allow. Fixed, fetched and ticked: 217 sources complete.
- **Supplementary documents were not transcribed at all**: 364 PDF and Word files in the sources' `data/` folders.
- Seven arXiv articles had been transcribed from the PDF and not from the authors' LaTeX.

## What was transcribed

- **Supplementary documents: 366 of 367**, in 182 sources, by the new `uv run intake --supplementary`. 285 PDFs (9,927 pages) and 81 Word files; each has its `.md` and its report beside it, and each source's note lists them under "Supplementary documents transcribed". One old-format Word file of Cameron 2010 gives the converter nothing.
- Of the 285 PDFs, 54 gave almost no text (they are pictures: supplementary figures, forms), 215 have nothing the checker flags, 17 have formulas the converter left out (193 formulas), 14 have signs the PDF's text lost, 21 have numbers the PDF's text lacks. The most flagged: Karashchuk 2021 supplement 4, Groschner 2022, Song 2012 `mmc1`, Gattuso 2025, Bennett 2021, Namiki 2022 `document-s2`, Whitehead 2022, Lappalainen 2024. **None was compared with the pages.**
- **Eight more arXiv articles from the authors' LaTeX** (`<id>.source.md` beside the PDF's transcription; three had one before): Bergou 2010, Correig 2026, Early olfactory system review 2026, FPGAFly 2026, Jin 2026, Real wiring 2026, Reconstruction differences 2026, Wang-Chen 2026b. In five of them the source has a `.bib` file and no numbered bibliography, so citations stand as `[?key]`; the report in the note says how many. Asis 2026 has no LaTeX on arXiv.

## The spot check, and why it is unfinished

Ten articles have a transcription from a PDF alone and a note the program wrote: Asis 2026, David 2003, Higuchi 2022, Lehmann 1997, Marin 2024, Moore 2014, Sane 2002, Tammero 2002b, Tammero 2004, Wang-Chen 2026a. Each was given to a helper on a smaller model with the brief of [[transcription spot check]], a new workflow.

**Twenty minutes in, the tool that shows a picture stopped answering, for every helper and for the main session** (a hook of the host did not respond; reading and writing files through the dedicated tools failed the same way, the shell did not). No helper finished. What was compared before that:

| Article | Pages compared | What came of it |
|---|---|---|
| Higuchi 2022 | 2 and 3 of 12 | equations 1 to 9 written in; they agree with the PDF's own text |
| Lehmann 1997 | 3 and 4 of 11 | equations 1 to 4 written in (one reading only); Table 1 right |
| Moore 2014 | 4 to 7 of 15 | equations 2 to 11 written in; they agree with the PDF's own text; one axis got back its fraction bars |
| Wang-Chen 2026a | 12 and 14 of 29 | equations 1 to 6 written in; they agree with the PDF's own text |
| Asis 2026 | 4 and 19 of 22 | two tables right |
| Tammero 2002b | 5 of 17 | one unit right |
| David 2003, Marin 2024, Sane 2002, Tammero 2004 | none | nothing |

- Each of the first six has a `.settled.txt` beside its transcription saying this, and its note quotes it. The four below have none and still say "Not compared with the pages".
- The helpers changed only formula placeholders: a comparison of each transcription with its copy shows the prose word for word the same, and every formula parses.
- **Still left out by the converter**: 2 formulas in Higuchi 2022, 1 in Lehmann 1997, 1 in Moore 2014, 14 in Wang-Chen 2026a, 12 in Sane 2002, 17 in Tammero 2002b.
- Places helpers named from the text and could not look at: in David 2003, Table 3's header looks scrambled and "0.218 ± 0.68" in the legend of Figure 4 may be 0.068; in Sane 2002 and Tammero 2004, powers of ten are flattened ("1.2×10 -4 m 2 s -1", "10 -6 ·rad"); in Wang-Chen 2026a, "3 × 10-4". None was changed.
- Seen on the way: Higuchi 2022 prints its gating equations 3 to 5 with a plus before the β term, where Hodgkin and Huxley's have a minus ("from memory"). The transcription keeps what the article prints.

## Tools

In [intake.py](../../tools/review/drosophila_review/intake.py) and the `transcribe` program beside it:

- `uv run intake --supplementary` transcribes supplementary documents and writes the section in each note; `uv run intake --again --only <folder>` takes a ticked source again.
- `uv run intake` fetches and transcribes an arXiv article's LaTeX, and puts a `.settled.txt` into the note.
- `uv run transcribe doc` (Word files; the older format through macOS's `textutil`), `uv run transcribe page` (pictures of pages, by number or by words).
- Two faults of `transcribe tex` fixed: a line that is only a comment no longer leaves a paragraph break (pandoc refused one inside a caption), and `\citenamefont` in a bibliography is no longer read as a citation.

## To do when pictures can be read again

1. Run [[transcription spot check]] to its end on the ten articles: the pages above that were not compared.
2. Then the supplementary PDFs, the most flagged first.

`uv run check python` passes.

## Later the same day: the spot check of the ten articles finished

The user restarted the editor, pictures could be read again, and the ten articles went to helpers a second time, with the brief as [[transcription spot check]] now has it.

- **Every page compared** of Asis 2026, David 2003 (but its cover sheet), Higuchi 2022, Lehmann 1997, Moore 2014, Sane 2002, Tammero 2002b and Tammero 2004. Of Wang-Chen 2026a, the first results page and the whole of the Methods (11 of 29 pages). Of Marin 2024, 17 of 183 pages. Each has a `.settled.txt` beside its transcription that says so, and its note quotes it.
- **No formula is left out any more**: 77 were written in from the page in all (Higuchi 11, Lehmann 5, Moore 11, Sane 12, Tammero 2002b 17, Wang-Chen 20, Marin 1), 29 of them on the first pass. The agent that ran the check looked at 47 of them on the page a second time (all of Lehmann's and Tammero 2002b's, 11 of Sane's, 11 of Wang-Chen's, 2 of Moore's, Marin's); all were right.
- **What the pages corrected**, beyond formulas: powers and units flattened onto the line in six articles (`10 -6 ·rad`, `Wkg -1`, `1.2×10 -4 m 2 s -1`, `3 × 10-4`); 52 degree signs set apart from their numbers in Moore 2014; symbols of the running text written as maths in Lehmann 1997, Tammero 2002b and Wang-Chen 2026a; one header cell of David 2003's Table 3; words a line end had run together.
- **Marin 2024's equation 1 was missing without a trace**: in the PDF it is a picture. The transcription now has it. Thirteen ligatures there had come out as pairs of Chinese characters ("de昀椀ned"); they are put back, and the checker now lists such characters.
- **One change of a helper's undone**: "snuggly" in Lehmann 1997, which the helper had made "snugly"; the PDF's own text has the authors' spelling.
- What the first pass had only suspected from the text, the page settled: "0.218 ± 0.68" in David 2003 and "6t is time" in Sane 2002 are what the pages print; the 16 "mm" of Asis 2026 are millimetres.
- Nothing was found that changes a number: no decimal point, sign or unit of a measured value differed in any of the ten. What the converter gets wrong in these PDFs is the typography of maths, not the digits.

