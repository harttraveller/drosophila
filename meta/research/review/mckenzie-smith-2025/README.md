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
- **In the folder so far (2026-11-17): three flies of 47**, `data/princeton-1sab-8845/20220217_cam1_flid1.h5`, `…flid2.h5`, `…flid3.h5` (3.04, 2.15 and 3.66 GB).
- What a file holds, from `20220217_cam1_flid2.h5` (80 hours at 99.96 frames a second, 28,788,480 frames):
    - `behaviors` (one label a frame; 0.7 MB stored) and `behavior_names`: unstereotyped, idle, proboscis extension, fore groom, hind groom, wing groom, altered locomotion, locomotion, on edge;
    - `on_edge`, `temperature`, `relative_humidity` (a value a frame; about 1 MB together);
    - `seconds_elapsed` (128 MB);
    - `tracks` (x and y of 14 body points a frame; 2.0 GB) and `node_names`;
    - attributes: frame rate, start time, lights on and off, arena centre, video quadrant.
- **The time budget the index wants needs only the labels**, under 2 MB a fly; the body-point tracks are nearly all of each file. So the three files are enough to settle a method, and the labels of the other 44 flies are what is still wanted. Whether they can be read out of the remote files without fetching them whole depends on whether a file's download address is open to a plain fetch; not yet tried, and asked of the user.
- The repository's `data/data-index-per-fly.csv` (in `repo/`) lists every fly with its file, well and time of death.
