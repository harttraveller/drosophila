## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.64898/2026.01.04.697356 (bioRxiv, "this version posted January 4, 2026", by the PDF's margin)
- Directory: paper/
    - `a-dedicated-brain-circuit-controls-forward-walking-in-drosophila.pdf`: the preprint's PDF (41 pages, Supplementary Figs. 1 to 5 with their legends included), fetched by the user in a browser, 2026-11-17 (bioRxiv refuses a plain fetch, and the preprint is not in PMC).
    - The transcription beside it was made with `uv run transcribe pdf`. No dash was dropped and no formula left out; every number in it is in the PDF's text, and the PDF's text has no lost sign. Its millimetres are millimetres (the ball, the platforms, the gap, light power per mm²), by a reading of the 13 the tool lists.
- Not compared with the pages: the figure legends and the reference list.

### Supplementary tables

- Directory: data/, fetched by the user from the preprint's page, 2026-11-17:
    - `table-1.xlsx`: one sheet, 197 rows under the headings `connectome_dataset`, `connectome_id`, `cell_type`, `community_name`, `super_class`, `motor_program`, `motor_function`: **the neurons of the forward-walking circuit with their identifiers in the connectomes**.
    - `table-2.xlsx`: the genotypes, their sources, and which figure uses which (two sheets).
    - `table-3.xlsx`: sample sizes by figure and panel.
  Only the headings and the row counts were looked at.
- Not in the folder: Supplementary Videos 1 to 7.

### Repo

- Link: https://github.com/chrisjdallmann/roadrunner
- Commit: 58669cfea002c6bc0e02504d06de2e08a351aea5 (2026-05-15)
- Directory: repo/roadrunner/ (9.6 MB)
- Licence: MIT. By the paper, the code to recreate the figures (MATLAB and Python). Not run.

### Named and not fetched

- The behavioural and electrophysiology data: "will be available for download at the time of publication".
- https://zenodo.org/records/14872850: the VVD Viewer, version 1.7.4 (software the authors used to overlay skeletons; not data).
- The connectomes the paper used: FAFB/FlyWire version 783 from Codex, and MANC version 1.2.1 from neuPrint.
