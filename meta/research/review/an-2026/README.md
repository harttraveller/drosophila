## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.64898/2026.09.19.752860 (bioRxiv; the PDF calls itself "Preprint v2"; the DOI was found through Europe PMC by the title)
- Directory: paper/
- Fetched by the user in a browser (bioRxiv refuses a plain fetch). 33 pages, the supplementary note and tables included.
- The manuscript is set with a number before every line. `uv run transcribe pdf` takes them out: 734 lines of the transcription that held only a line number, and two numbers that had got into the text before a table. 16 dashes that the converter dropped at a line end were put back, seven of them in number ranges ("0.591.24" was 0.59-1.24, "348361" was 348-361), which the numbers hid until the tool was taught to see past them.
- After that every number of the transcription is in the PDF's text. The report lists three root signs and one equals sign; all four are as printed (the paper writes its formulas in running text: "σ√τₘ", "G=(V,E,w)").
- Its tables were compared with the pages on 2026-11-17, cell by cell, by a helper agent whose edits were then checked (nothing but table rows changed). Two tables that continue over a page had been split, with the second half set down after the next table, and one cell was cut in two: Table 1 (the budget k and the retained graph) and the table of hypotheses of Supplementary Note S1 were put together again. No cell value was changed. Four tables now, where the converter had made six.

### Repo

- Link: https://github.com/aikian/flylite
- Commit: cba2afaa7b722936c7682d68e2dd1c5b05e24aa5 (2026-09-25)
- Directory: repo/flylite/ (6.3 MB), cloned by the user
- Licence: MIT. The paper's code, with its result tables in `results/` (the paper says every number in it is checked against these by `scripts/check_numbers.py`). Not run.

### Data

- None of its own to fetch: it runs the published model on the FlyWire connectome.
