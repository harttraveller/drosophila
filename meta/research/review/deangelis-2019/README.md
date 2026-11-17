## Sources

Fetched: 2026-11-17, in place of Strauss 1990, which could not be had (see `strauss-1990/README.md`).

### Paper

- Link: https://doi.org/10.7554/eLife.46409
- Directory: paper/
    - `PMC6598772.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY 4.0.
    - `PMC6598772.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`: 105 formulas written as LaTeX from the publisher's MathML (15 displayed), five tables, the legends of 29 figures, of which 14 are figure supplements. A LaTeX parser reads every formula, and every caption of the XML is in it.
    - `elife-46409-v2.pdf`: the journal's PDF, version 2 (33 pages), from https://cdn.elifesciences.org/articles/46409/elife-46409-v2.pdf. For the figures.
- Not compared with the PDF; no formula was looked at on the page.

### Repo

- Link: https://github.com/ClarkLabCode/GaitPaperCode
- Commit: cbe13667110f786788d34ee47baea7e040df4bde (2023-10-23)
- Directory: repo/GaitPaperCode/ (1.1 MB)
- Licence: GPL-3.0. MATLAB. Not run.

### Data (Dryad)

- Link: https://doi.org/10.5061/dryad.3p9h20r ("Data from: The manifold structure of limb coordination in walking Drosophila"; CC0; 8.33 GB by Dryad's record)
- **Not fetched: it needs the user.** Dryad gives files only to an account. Wanted in: data/dryad-3p9h20r/. It is the limb and body kinematics of the walking flies the article measures, so it is the part a simulated walk would be scored against.
