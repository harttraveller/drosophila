## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.64898/2026.05.03.722293
- By Europe PMC's record: Whole-body 3D kinematics of freely behaving  <i>Drosophila</i> **, 2026. Open access: no.
- Directory: paper/
    - `PMC13174342.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13174342.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 17 files, 194.7 MB. 10 are images (the article's figures among them).
- The other files: `NIHPP2026.05.03.722293V1-supplement-1.pdf`, `media-1.mp4`, `media-2.mp4`, `media-3.mp4`, `media-4.mp4`, `media-5.mp4`, `media-6.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data and Code AvailabilityAll code developed for and used in this study is available on GitHub (https://github.com/elliottabe/3d_tracking_dataset and https://github.com/moments-behavior). A curated 3D kinematics dataset can be downloaded at this link."
- https://github.com/elliottabe/3d_tracking_dataset: cloned into `repo/3d_tracking_dataset/` at d346fcc50bc67e41ef57f98a44c0f53bebb2ab8f (2026-05-05), 156 MB, no licence file. Not run.
- https://github.com/moments-behavior: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHPP2026.05.03.722293V1-supplement-1.pdf` → `NIHPP2026.05.03.722293V1-supplement-1.md` beside it: 2,936 characters from 2 pages.
