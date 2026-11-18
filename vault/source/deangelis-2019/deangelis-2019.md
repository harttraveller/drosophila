## Sources

Fetched: 2026-11-17, in place of Strauss 1990, which could not be had (see `strauss-1990/strauss-1990.md`).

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
- Fetched by the user in a browser, 2026-11-17, and unpacked (Dryad's site hands files out through a browser's own request, behind a check that a plain fetch does not pass, and its API wants a token; no account is needed in a browser). The zip was not kept and Dryad's record gives no checksum for a plain reader, so the check made is by name and size.
- Directory: data/dryad-3p9h20r/. **All six files are there, each with exactly the size the browser's request named**; together 8,329,531,331 bytes, which is the size Dryad's record gives:
    - `Tripod-gait.mat`, 173,301 bytes;
    - `step_aspect_ratio_model_integrated_20181031-MatchExpDataFormat.mat`, 120,668,894;
    - `20181126_CanonicalGaits-DataTable.mat`, 1,396,598,137;
    - `20181025_VisualStimulus-isod1_50ms_random_dots_20180126-merged_down_downcam_Steps(_down_cam).mat`, 1,507,863,650;
    - `20181025_20180530-20180614_IsoD1_Glass_MaskedModel_1000PCs_amplitude_phase_down_downcam_Steps(_down_cam).mat`, 2,341,425,021;
    - `20181025_20180501-20180511_Moonwalker-8ms_Glass_MaskedModel_1000PCs_amplitude_phase_down_downcam_Steps(_down_cam).mat`, 2,962,802,328.
- By their headers, the three files of 2018-10-25 and 2018-11-26 named `…Steps(_down_cam).mat` are MATLAB 7.3 files (HDF5 inside, readable with an HDF5 reader) and the other three are MATLAB 5.0 files. None was opened beyond its header line.
- It is the limb and body kinematics of the walking flies the article measures, so it is the part a simulated walk would be scored against.
