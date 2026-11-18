## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1371/journal.pcbi.1012753
- Directory: paper/
    - `PMC11813078.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC11813078.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`: seven inline formulas, the legends of four figures. Every caption of the XML is in it.
    - `journal.pcbi.1012753.pdf`: the journal's PDF (20 pages). For the figures.
- Not compared with the PDF.

### Supplementary files (the journal's)

- `data/pcbi.1012753.s001.pdf`: S1 Table, the metadata of the data collected.
- `data/pcbi.1012753.s002.pdf` to `…s010.pdf`: S1 to S9 Figs.
- None was transcribed or opened.

### Repo

- Link: https://github.com/shaevitz-lab/long-timescale-analysis
- Commit: 45f0673c9ac9ea709cace5e9d69a1fd5e7bf9ebb (2026-02-03)
- Directory: repo/long-timescale-analysis/ (78 MB)
- No licence file. Not run.

### Data: the deposit, which is the thing the index wants

- Link: https://doi.org/10.34770/1sab-8845 (Princeton's data repository; by the index, one HDF5 file per fly with tracked body parts, behaviour labels, temperature, humidity and lights, and cropped videos, for 47 flies of up to seven days each)
- The repository's page answers a plain fetch with a check for a browser ("Verifying connection"), and its files are handed out one by one through Globus, so the fetching is the user's. By the user, the per-fly `.h5` files alone are 100 GB or more.
- **Fetched in part by the user, file by file, 2026-11-17: 18 flies of the paper's 47.** The user stopped there (about half of the `.h5` files, the rest being as much again). In `data/princeton-1sab-8845/`, one file a fly:
    - `20220217_cam1_flid1.h5` to `flid4.h5`, `20220217_cam2_flid5.h5` to `flid8.h5`, `20220217_cam3_flid9.h5` to `flid12.h5`, `20220217_cam4_flid13.h5` to `flid15.h5` (the fifteen flies of the first experiment), and `20220313_cam3_flid16.h5` to `flid18.h5` (three of the second);
    - 56.9 GB together, 2.0 to 4.5 GB each; the recordings run from 75 to 187 hours a fly, 2,170 hours in all.
    - Each of the 18 was opened and its labels and tracks read at their first and last frames, so none is cut short. No checksum was to be had.
- Five more files that had been cut short by stopped downloads (flies 19 to 23 of the second experiment, which could not be opened) were deleted on 2026-11-17 at the user's word. The folder holds the 18 whole files and nothing else.
- Not fetched: the files of the other flies and the videos. The repository's `data/data-index-per-fly.csv` (in `repo/`) lists every fly with its file, well and time of death (68 rows).
- What a file holds, from `20220217_cam1_flid2.h5` (80 hours at 99.96 frames a second, 28,788,480 frames):
    - `behaviors` (one label a frame; 0.7 MB stored) and `behavior_names`: unstereotyped, idle, proboscis extension, fore groom, hind groom, wing groom, altered locomotion, locomotion, on edge;
    - `on_edge`, `temperature`, `relative_humidity` (a value a frame; about 1 MB together);
    - `seconds_elapsed` (128 MB);
    - `tracks` (x and y of 14 body points a frame; 2.0 GB) and `node_names`;
    - attributes: frame rate, start time, lights on and off, arena centre, video quadrant.
- **The time budget the index wants needs only the labels**, under 2 MB a fly; the body-point tracks are nearly all of each file. The tracks are kept as they come; they are not needed for the time budget.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pcbi.1012753.s001.pdf` → `pcbi.1012753.s001.md` beside it: 1,540 characters from 1 pages.
- `data/pcbi.1012753.s002.pdf` → `pcbi.1012753.s002.md` beside it: 820 characters from 1 pages; 2 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: the one page, by a helper. Two units: all right as they stood; nothing changed.
- `data/pcbi.1012753.s003.pdf` → `pcbi.1012753.s003.md` beside it: 396 characters from 1 pages.
- `data/pcbi.1012753.s004.pdf` → `pcbi.1012753.s004.md` beside it: 589 characters from 1 pages.
- `data/pcbi.1012753.s005.pdf` → `pcbi.1012753.s005.md` beside it: 292 characters from 1 pages.
- `data/pcbi.1012753.s006.pdf` → `pcbi.1012753.s006.md` beside it: 655 characters from 1 pages.
- `data/pcbi.1012753.s007.pdf` → `pcbi.1012753.s007.md` beside it: 238 characters from 1 pages.
- `data/pcbi.1012753.s008.pdf` → `pcbi.1012753.s008.md` beside it: 421 characters from 1 pages.
- `data/pcbi.1012753.s009.pdf` → `pcbi.1012753.s009.md` beside it: 369 characters from 1 pages.
- `data/pcbi.1012753.s010.pdf` → `pcbi.1012753.s010.md` beside it: 609 characters from 1 pages.
