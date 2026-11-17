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
- **Not fetched: it needs the user.** The repository's page answers a plain fetch with a check for a browser ("Verifying connection"), so not even its size could be read. Wanted in: data/princeton-1sab-8845/. If it is very large, the per-fly HDF5 files are the part wanted and the videos can wait.
