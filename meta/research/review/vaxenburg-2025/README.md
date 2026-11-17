## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-025-09029-4
- Directory: paper/
    - `PMC12310536.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC12310536.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`: eight formulas (one displayed), the legends of 12 figures (Extended Data among them); no pictures. Every caption of the XML is in it.
    - `s41586-025-09029-4.pdf`: the journal's PDF (24 pages), from https://www.nature.com/articles/s41586-025-09029-4.pdf. For the figures.
- Not compared with the PDF.

### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-025-09029-4
- Directory: data/supplementary/
    - `41586_2025_9029_MOESM1_ESM.pdf`: Supplementary Information (24 pages; by the article page, "Supplementary Methods, Supplementary Fig. 1, Supplementary Tables 1–21 and Supplementary References"), with a transcription beside it (`uv run transcribe pdf`). This is where the body model is specified: the fluid forces on the wings, the tasks and their rewards, and the tables of joints, actuators, sensors and hyperparameters.
    - `41586_2025_9029_MOESM2_ESM.pdf`: the Reporting Summary (3 pages). Not transcribed.
    - `41586_2025_9029_MOESM3_ESM.pdf`: the Peer Review File (52 pages). Not transcribed.
- **The 21 displayed formulas of the Supplementary Information were typed by hand from pictures of pages 5 to 11** (the converter had left 22 placeholders; equation (14) had been counted twice). Numbered (1) to (19), and two without a number (the sum of the fluid forces; the drag force). Each has a comment line saying so. A LaTeX parser reads all of them; each was read against the page once, as it was typed, and they were not rendered and compared as pictures.
- Inline maths in that transcription is as the PDF's text gives it, with 17 large brackets lost and subscripts on the line.
- **The 21 tables were not compared with the pages**, and the check lists 25 lines of the PDF's text that are not in the transcription letter for letter, most of them table rows: read a table against the PDF before a number is taken from it.
- Not fetched: Supplementary Videos 1 to 5 (`MOESM4` to `MOESM8`).

### Repo

- Link: https://github.com/TuragaLab/flybody
- Commit: d015e9bfe441bd90ae431bac24c55cb74bdbce26 (2025-07-30)
- Directory: repo/flybody/ (290 MB)
- Licence: Apache-2.0. The same commit as the project's own copy in `.local/reference/flybody/`, from which `uv run body-model` and `uv run body-figure` read the body. Not run.

### Data: the model's datasets on Janelia's figshare

- Link: https://doi.org/10.25378/janelia.25309105 (version 4, 2025-05-07; GPL 3.0+ by the record). Named in a footnote of the Supplementary Information as its "Supplementary data"; the index did not have it.
- Directory: data/figshare-25309105/, seven files, 4.33 GB: `dataset_fly-confocal-stack.zip` (1.24 GB, the confocal images the body was built from), `datasets_walking-imitation.zip` (3.02 GB), `datasets_flight-imitation.zip` (12.9 MB), `dataset_fly-grooming-poses.zip`, `trained-fly-policies.zip`, `flight-controller-reuse-checkpoints.zip`, `videos_fly-anatomy.zip`.
- Fetched 2026-11-17; each file has the md5 figshare gives for it. Not unpacked; by their listings: the confocal stack is 14 `.tif` files (4.2 GB unpacked), the walking data two `.hdf5` files (6.5 GB unpacked), the flight data one `.hdf5` and one `.npy`, the anatomy videos 12 `.avi`, and the two archives of trained networks are TensorFlow checkpoints.
- `dataset_fly-grooming-poses.zip` holds one `.pkl` file: it is not to be opened with `pickle.load`, which runs code from the file.
