## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cub.2023.12.063
- Directory: paper/
- Fetched by the user in a browser (the journal's site refuses a plain fetch; PMC holds the authors' manuscript, PMC13747254, not served as XML). 22 pages.
- The transcription was made with `uv run transcribe pdf` (five dashes put back). **The text this PDF carries misreads its symbol font**, as [[Liu 2022]]'s does, and 16 places were corrected from pictures of the pages:
    - a mu had come out as "m" and a multiplication sign as "3": the voxel is 2.6 × 2.6 × 5 μm (not "2.6 3 2.6 3 5 mm"), the anatomical scan 0.6 × 0.6 × 1 μm per voxel, and so "15 μm", "5 μm", "100 μm", "10μm";
    - a degree sign had come out as a character with no meaning: 60°/s (twice), 25 °C, 30 °C;
    - two powers of ten: 1x10^-4, 1x10^-8.
  Seen on the page: both voxel sizes (in the text and in the Methods), 5 μm and 100 μm apart, 10μm, 60°/s, 30 °C, 1x10^-8. Real millimetres were left: the walking threshold of 1.8 mm/s, the 9 mm ball, the 100 mm lens.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser.
- Directory: data/
    - `document-s1.pdf`: the supplemental figures and Table S1 (12 pages), with a transcription beside it. Table S1, the names and hemibrain body IDs of the neurons of the "turning" network (59) and the "forward" network (54), had come through with cells of neighbouring rows run together; it was rebuilt from the PDF's text, each entry put in its column by where it stands on the page, and holds the same 112 distinct IDs as before. On 2026-11-17 every row was compared by a program with the lines of the PDF's text: all 113 are there. Five names stand in the PDF's text without their underscore ("PS016R"); the page has it, as the table does (looked at).
    - `document-s2.pdf`: the article followed by the supplemental information (34 pages). Not transcribed again.

### Repos

- https://github.com/bellabrez/brezovec_topography, commit bc5b65c32721993e8133c6e28a05386052a37f3b (2023-08-16): repo/brezovec_topography/ (276 kB), cloned by the user. The paper's analysis code; no licence file. Not run.
- https://github.com/VirtualFlyBrain/DrosAdultHalfBRAINdomains, commit 116a2eef9988d3925b0f7dae9bc507c1d272b5f6 (2026-11-12): repo/DrosAdultHalfBRAINdomains/ (4.9 GB), cloned by the user. The neuropil atlas of Ito et al. that the paper names; CC BY 4.0.

### Data: DANDI dandiset 000727

- Link: https://doi.org/10.48324/dandi.000727/0.240106.0043 (CC BY 4.0; nine female flies, one NWB file each of about 67 GB, and a video of each; 609.6 GB in all)
- **Only part of each file was taken**, read over the network from DANDI's storage without fetching the rest:
    - `processing/behavior`: the ball tracker's traces (FicTrac; 90,000 samples a fly: position, heading, speed, rotation);
    - `processing/ophys/TwoPhotonSeriesFunctionalGreenProcessed`: the processed functional recording (3,384 volumes of 314 × 146 × 91 voxels, about 17.4 GB a fly), copied chunk by chunk as stored;
    - the `general` metadata.
- Not taken, about 50 GB a fly: the two anatomical scans (36 GB) and the raw functional recording in two channels (15 GB), which serve to redo the registration; and the videos.
- Directory: data/dandi-000727/, one file a fly, `sub-fly-<n>.h5` (HDF5 with the same internal paths as the NWB file, but not a complete NWB file).
- Status: see the list at the end of this file.

### Not fetched: the JRC2018 templates

- Link: https://www.janelia.org/open-science/jrc-2018-brain-templates (the files are on figshare)
- The paper names them as a resource. None is needed for a comparison by named brain region, which is what is planned; they would be needed to compare voxel by voxel. If that comes: the three central-brain templates, the Unisex-Female and Unisex-Male transforms (h5), and JRC2018 Male to FlyEM Male CNS (the same file as `transforms/MaleCNS_JRC2018M.h5` in the bucket `flyem-optic-lobe`, 16 GB).

### What of the DANDI files is in the folder

- sub-fly-087: behaviour and the processed recording (17,428,787,115 bytes of stored chunks, equal to the source's count; 5,733 chunks).
- sub-fly-089: the same, 17,631,367,732 bytes.
- sub-fly-094: the same, 16,847,623,449 bytes.
- sub-fly-097: the same, 15,970,884,120 bytes.
- sub-fly-098: the same, 16,556,548,743 bytes.
- sub-fly-099: the same, 17,212,579,948 bytes.
- sub-fly-100: the same, 17,545,820,513 bytes.
- sub-fly-101: the same, 16,756,147,055 bytes.
- sub-fly-105: the same, 18,295,922,570 bytes.

Fetched 2026-11-17. For every fly the bytes of stored chunks written equal the count the source reports, and the count of chunks is 5,733. Each file was then opened: the recording has the shape 3,384 × 314 × 146 × 91 (32-bit floats), the first and the last volume read, and the behaviour group holds 30 datasets. The nine files are 154.4 GB together.

### Tables, compared later (2026-11-17)

- The key resources table of the article matches the page (compared cell by cell by a helper agent). "DF/F" in the Methods was a misread ΔF/F and is corrected; the formula it stands in is printed flat on the page ("(1-e-t/4)*(-e-t/8)") and is left so.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/document-s1.pdf` → `document-s1.md` beside it: 12,636 characters.
- `data/document-s2.pdf` → `document-s2.md` beside it: 125,679 characters from 34 pages; pages with almost no text: 30, 32; 5 places to settle against the page. Compared with the pages: 2026-11-18. Pages 4, 5, 7, 8, 19, 20, 21 and 34 of 34, by a helper: every place the checker listed. The document is the article with its STAR Methods. Corrected: μm where the text had mm in eleven places (2.6 × 2.6 × 5 μm, 15 μm, 100 μm apart), × where it had 3, '20×' for '203', five degree signs, 1x10⁻⁸ and 1x10⁻⁴, the subscripts of the salts. One degree sign (the legend of Figure 5) was written without its page being looked at. Not compared: the other 26 pages. Table S1's rows are merged in places; its values are right. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
