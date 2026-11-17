## Sources

Fetched: 2026-11-17

### Paper

- Link: https://arxiv.org/abs/2509.06426 (version 2, 11 September 2025, by the PDF's stamp)
- Directory: paper/
    - `2509.06426.pdf`: the PDF from https://arxiv.org/pdf/2509.06426 (23 pages, the supplementary material included).
    - `2509.06426.md`: the transcription, made with `uv run transcribe pdf` (five dashes restored; every number in it is in the PDF's text).
    - `source/2509.06426.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2509.06426, unpacked in `source/unpacked/` (17 files: `main.tex`, two bibliographies, the figures). Nothing in it was run.
- **The three displayed equations are from the TeX source, not read from the page**: the reward of the imitation task (1), and in the supplement the total muscle force (S1) and the active force (S2). The converter had left them out. Each has a comment line saying so; the numbers are as the PDF's text has them.
- Corrected from the source: three powers of ten on the line ("15 × 106 steps", twice, is 15 × 10^6; a learning rate of "10-5" is 10^-5) and the unit of three specific tensions ("28mN/mm2" is 28 mN/mm², and so for 37 and 9: millinewtons per square millimetre, as written).
- Inline maths is as the PDF's text gives it. For any formula, read `source/unpacked/main.tex`.
- The tables of muscle parameters were not compared with the pages.

### Data and code

- The paper has no statement of where its code or data are (searched for "availab", "github", "zenodo"). It says the model extends NeuroMechFly.
