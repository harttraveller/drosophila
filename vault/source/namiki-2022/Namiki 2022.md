## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cub.2022.01.008
- Directory: paper/
    - `PMC9206711.xml`: the authors' manuscript as JATS XML, from Europe PMC (CC BY).
    - `PMC9206711.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`: ten formulas (three displayed), the legends of four figures, the key resources table. The file keeps its figures apart from the text, so they stand at the end of the transcription under the heading "Figures and tables (set apart from the text in the source file)", which is not the paper's. Every caption of the XML is in it.
- `a-population-o-descending-neurons-that-regulates-the-flight-motor-of-drosophila.pdf`: the journal's PDF (15 pages: the report and its STAR Methods; open access, CC BY), fetched by the user in a browser, 2026-11-17. **For the figures only.** Its text layer has the symbol-font defect of this journal's PDFs (degree signs, tildes and minus signs lost: "spatial frequency = 36" for 36°, "200 W kg 1" for ~200 W kg⁻¹), which the XML does not have, so the transcription made from the PDF was not kept.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser, 2026-11-17, as `mmc1.pdf` and `mmc2.pdf`, and copied here from the user's downloads under the names used for this journal's files elsewhere in the review.
- Directory: data/
    - `document-s1.pdf`: the Supplemental Information (6 pages: Table S1, the anatomy of the 50 driver lines of the activation screen with the cells each targets, and Figures S1 to S4 with their legends), with a transcription beside it (`uv run transcribe pdf`; every number in it is in the PDF's text; nothing listed to settle). Table S1 had rows run together near its end and was rebuilt from the PDF's own text, one line to a row: 50 rows, holding the same cells as the converter's table; the last eight rows were compared with the page.
    - `document-s2.pdf`: the article followed by the supplemental information (21 pages). Not transcribed again.
- Two files of 6 kB that had been saved into `paper/` under these names were not PDFs but the site's "Just a moment..." page; they were removed.

### Data (Mendeley Data)

- Link: https://doi.org/10.17632/7g984jm2zc.1 ("Data for Namiki et al., A population of descending neurons that regulate the flight motor of Drosophila"; CC BY 4.0). By the article, all its data and its analysis code.
- Fetched by the user in a browser, 2026-11-17 (the site's public record lists no files to a plain fetch).
- Directory: data/mendeley-7g984jm2zc/ (163 MB, 11 files in three folders named for Figures 1, 3 and 4): four `.hdf5` datasets, four Python scripts of the analysis, and the same `README` (`.docx`) three times. None was opened or run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/document-s1.pdf` → `document-s1.md` beside it: 9,172 characters.
- `data/document-s2.pdf` → `document-s2.md` beside it: 89,949 characters from 21 pages; 5 places to settle against the page. Compared with the pages: 2026-11-18. Pages 2 to 8 and 10 to 21 of 21, by a helper, and one unit a second time by the agent that ran the check. The document is the article with its STAR Methods and supplement. Three formulas written in (page 14). Corrected: 72 x 36 μm and 72 x 29 μm where the text had mm, fourteen degree signs, five tildes (∼200 Hz, ∼30 ms), W kg⁻¹, mW/mm², the symbols around the formulas; six rows of Table S1 that the converter had merged. Not compared: the cover and the references. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
