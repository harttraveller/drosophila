## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41592-024-02426-z
- By Europe PMC's record: CAVE: Connectome Annotation Versioning Engine. *Nature methods*, 2025. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC12074985.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC12074985.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41592-024-02426-z.pdf`: the journal's PDF, from https://www.nature.com/articles/s41592-024-02426-z.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 31 files, 4.1 MB. 28 are images (the article's figures among them).
- The other files: `41592_2024_2426_MOESM1_ESM.pdf`, `41592_2024_2426_MOESM2_ESM.pdf`, `41592_2024_2426_MOESM3_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe datasets used in this paper are publicly available. The MICrONS dataset14 can be accessed at https://microns-explorer.org/cortical-mm3 and https://bossdb.org/project/microns-minnie. The FlyWire dataset16 can be accessed at https://flywire.ai. Code availabilityAll code is made publicly available via Git repositories using open-source licenses (MIT, MPL-2.0, GPLv3) at https://github.com/orgs/CAVEconnectome/repositories. We provide individual links to all repositories in Supplementary Table 2 and a description of all parts of CAVE at https://github.com/caveconnectome. Further, all docker images for CAVE services are publicly available at https://hub.docker.com/repositories/caveconnectome. Data and code to transform Source Data files into figures from the paper can be found at https://github.com/CAVEconnectome/CAVEpaper/."
- http://microns-explorer.org/cortical-mm3: named in the statement; not fetched.
- https://bossdb.org/project/microns-minnie: named in the statement; not fetched.
- http://flywire.ai: named in the statement; not fetched.
- https://github.com/orgs/CAVEconnectome/repositories: named in the statement; not fetched.
- http://github.com/caveconnectome: named in the statement; not fetched.
- https://hub.docker.com/repositories/caveconnectome: named in the statement; not fetched.
- https://github.com/CAVEconnectome/CAVEpaper/: cloned into `repo/CAVEpaper/` at ba93dcf98e431eb7e41ae47fd74d1daf10406d69 (2024-08-12), 158 MB, licence file `LICENSE`. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41592_2024_2426_MOESM1_ESM.pdf` → `41592_2024_2426_MOESM1_ESM.md` beside it: 8,082 characters from 4 pages. Compared with the pages: 2026-11-18. All 4 pages, by a helper: Supplementary Table 2 (45 rows) rewritten, its cells having been shifted between columns; Table 1 right. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/41592_2024_2426_MOESM2_ESM.pdf` → `41592_2024_2426_MOESM2_ESM.md` beside it: 0 characters.
- `data/supplementary/41592_2024_2426_MOESM3_ESM.pdf` → `41592_2024_2426_MOESM3_ESM.md` beside it: 15,749 characters from 6 pages.
