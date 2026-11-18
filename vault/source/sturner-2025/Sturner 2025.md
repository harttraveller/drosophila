---
aliases:
  - Stürner 2025
---
## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-025-08925-z
- Directory: paper/
    - `PMC12222017.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC12222017.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. No formulas; the legends of all 19 figures (Extended Data among them); no pictures. Every caption of the XML is in it.
    - `s41586-025-08925-z.pdf`: the journal's PDF (32 pages, 117 MB), from https://www.nature.com/articles/s41586-025-08925-z.pdf. For the figures.
- Not compared with the PDF.

### Data

#### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-025-08925-z
- Directory: data/supplementary/
    - `41586_2025_8925_MOESM1_ESM.zip`: "Supplementary Files 1–16 and guide", unpacked beside it in `2024-06-12178B-s1/`: the guide (`.docx`), fifteen tab-separated files and one `.xlsx`. By their names: the seed planes of FAFB and FANC (1, 2), the identification of sensory ascending neurons in FAFB (3), **the identification of descending neurons against driver-line images (4)**, the descending neurons of FAFB, FANC and MANC (5 to 7), the ascending and sensory ascending neurons of FAFB, FANC and MANC (8 to 11), the identification of ascending neurons (12), other MANC to FANC matching (13), the dimorphic descending and ascending neurons (14, 15), and user edits (16).
    - `41586_2025_8925_MOESM2_ESM.pdf`: the Reporting Summary (3 pages). Not transcribed.
- The files were not opened.

### Repo

- Link: https://github.com/flyconnectome/2023neckconnective
- Commit: 94637d7d82920234ef0bfdbf383c000e74a8b45a (2025-09-05)
- Directory: repo/2023neckconnective/ (15 MB)
- No licence stated. The index says it holds the same supplemental files; the two copies were not compared. Not run.

### Named and not fetched

- The software the article lists (navis, fafbseg, malevnc, coconatfly, fancr and others) and the connectomes themselves.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/2024-06-12178B-s1/2024-06-12178B-SIGuide.docx` → `2024-06-12178B-SIGuide.md` beside it: 5,495 characters.
- `data/supplementary/41586_2025_8925_MOESM2_ESM.pdf` → `41586_2025_8925_MOESM2_ESM.md` beside it: 0 characters.
