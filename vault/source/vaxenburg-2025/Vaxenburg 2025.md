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
- **Its inline maths was typed on 2026-11-17** by a helper agent reading pictures of the pages, whose edits were then checked: the prose is word for word what it was, and a LaTeX parser reads every span: 169 spans, sections 1.1 to 1.6 and the table legends, in the notation of the displayed formulas. Four places are printed inconsistently by the authors and are kept as printed (an italic K at line 106, italic subscripts at lines 130 and 253, italic f at line 90). Underscores the text had lost in names of the software were put back (`dm_control`, `part_sternum_side`, `joint_filter`), and five detached umlauts joined.
- **All 21 Supplementary Tables were compared with the pages on 2026-11-17**, cell by cell, by the same helper: Tables 1, 7, 9 and 11 matched as they were. In Tables 2, 3, 6, 8, 10, 12, 15 and 21 the converter had run several printed lines into one row, and they were split so that a row is a line of the page; the network tables 17 to 19 and the two-line header of Table 5 were rebuilt; in the rest only names and exponents needed mending. Parameter names got back their underscores (`eye_camera_fovy`, `min_replay_size`, `body_pitch_angle`) and 16 powers of ten their exponents (`10 -4` is 10^-4, `4×10 6` is 4×10^6). No digit was changed. Table 21 was looked at again on the page afterwards. A comment line above four tables says which cells span two columns on the page.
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

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2025_9029_MOESM1_ESM.pdf` → `41586_2025_9029_MOESM1_ESM.md` beside it: 70,007 characters.
- `data/supplementary/41586_2025_9029_MOESM2_ESM.pdf` → `41586_2025_9029_MOESM2_ESM.md` beside it: 0 characters.
- `data/supplementary/41586_2025_9029_MOESM3_ESM.pdf` → `41586_2025_9029_MOESM3_ESM.md` beside it: 148,488 characters from 52 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 8 of 52, by a helper. The correspondence with the reviewers. One ratio: all right as they stood; nothing changed.
