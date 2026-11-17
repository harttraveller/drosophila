## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1101/2025.10.16.682869 (bioRxiv, one version, posted 2025-10-19, CC BY)
- Directory: paper/
- Fetched by the user in a browser (bioRxiv refuses a plain fetch). 27 pages.
- The transcription was made with `uv run transcribe pdf` (one dash put back). Its report lists nothing to settle, and the lines that carry numbers with units were read once by eye. The three tables that carry the paper's results were compared with pictures of pages 8, 9 and 25:
    - the two tables of ratios between data sets agree with the page, cell for cell. In the second (the size comparison) the header reads "FANC, BANC, …" while the rows run "BANC, FANC, …": that is how the paper prints it, not a slip of the transcription;
    - in the table of bands by angle, the last row had been split over two lines; it was put on one.
  The other tables were compared with the page on 2026-11-17 by a helper agent (edits checked: only table rows changed): all ten match, but for a dagger given as another sign in Table 1 and its caption, an underscore lost in a file name of Table 6, and the underscores of the 20 region names of Table 10 (`AMNp_L`, `mVAC_T1_L`).
- The paper says nothing of supplementary files, and has no data or code of its own.

### Existing data the paper used

All of it is other sources' data, each with its own entry in the index; nothing here is to be fetched for this paper.

- FAFB-FlyWire, version 783: https://github.com/flyconnectome/flywire_annotations (index: Schlegel 2024; the project has a copy in `.local/reference/flywire_annotations/`) and https://zenodo.org/records/10676866 (index: Dorkenwald 2024).
- Through neuPrint, https://neuprint.janelia.org: the hemibrain (index: Scheffer 2020), MANC (index: Takemura 2024), the male optic lobe (in `nern-2025/data/`), the male CNS (in `berg-2026/data/`), and the FIB19 data set of part of an optic lobe (no entry in the index).
- BANC: https://codex.flywire.ai/banc (index: Bates 2026).
- The CREMI challenge data: https://cremi.org/data/ (no entry in the index: image volumes with hand-marked synapses, for testing synapse detectors).
- Not public: the full synapse set of "FAFB2" (given to the author by Sven Dorkenwald) and of FANC (by Jasper Phelps).
