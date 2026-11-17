## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.64898/2026.09.14.751322 (bioRxiv; in PMC as PMC13596260, version 1; CC BY-NC-ND)
- Directory: paper/
    - `PMC13596260.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13596260.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. No formulas; one table; the legends of six figures. The file keeps its figures apart from the text, so they stand at the end of the transcription under the heading "Figures and tables (set apart from the text in the source file)", which is not the paper's. Every caption of the XML is in it.
- No PDF: bioRxiv refuses a plain fetch. The figures are in the bundle below as pictures.

### Figures and supplement (Europe PMC's bundle)

- From `https://www.ebi.ac.uk/europepmc/webservices/rest/PMC13596260/supplementaryFiles` (one zip, kept as `data/PMC13596260-supplementary.zip`), unpacked in `data/europepmc-bundle/`:
    - the six figures, each as `.gif` and `.webp`;
    - `media-1.mp4` to `media-4.mp4`: the four supplementary videos;
    - `media-5.pdf`: the supplementary text (6 pages: the legends of the videos and the supplementary tables), with a transcription beside it (one dash restored; every number in it is in the PDF's text). Its tables were compared with the pages on 2026-11-17, cell by cell, by a helper agent (edits checked): two tables that continue over a page were put together again, and one cell that had lost its end was completed ("Δy = -0.15229"); twelve tables, all matching the page now.

### Repo

- Link: https://github.com/agrawallab3-hue/Kuo_landing_2026
- Commit: 782b71fb0984dbb6bebc0fd430b63c16bba6b2c6 (2026-09-24)
- Directory: repo/Kuo_landing_2026/ (2.1 MB)
- No licence file. Notebooks for the figures and a `data/` folder. It has an `AGENTS.md` of its own, which is the authors' and is not an instruction to anyone here. Not run.
