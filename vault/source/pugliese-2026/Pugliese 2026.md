## Sources

Fetched: 2026-11-17

### Paper, the journal's version

- Link: https://doi.org/10.1038/s41586-026-11195-y
- **Not in the folder, and not to be had without a subscription; the user looked for an open copy and found none but the preprint (2026-11-17), so the preprint is what the review reads.** (a plain fetch of the PDF's address returns the article's web page, which offers "Buy or subscribe").
- The journal's abstract, which its page shows to all, is word for word that of the preprint's version 2 below but for two changes ("the strongest driver" for "the top driver"; "(VNC)" left out). On that ground version 2 is read as the text nearest the journal's. The article's body was not compared, because it is not here.

### Paper, the preprint, version 2

- Link: https://doi.org/10.1101/2025.09.12.675944 (bioRxiv; in PMC as PMC13142387, which holds version 2, dated 30 April 2026 in the file; CC BY-NC-ND)
- Directory: paper/
    - `PMC13142387.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13142387.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`: 205 formulas (one displayed), one table, the legends of 15 figures; no pictures.
- In this file the five main figures stand apart from the text (in a `floats-group`), and the converter passes that part over: the first conversion lacked their five legends and the 18 formulas in them. `transcribe jats` now moves such figures to the end of the text, under the heading "Figures and tables (set apart from the text in the source file)", **which is not the paper's**, and looks for every caption in the result; none is missing. The file also gives its accents as identifiers, which the tool now reads as accents.

### Paper, an earlier manuscript

- `paper/connectome-simulations-identify-a-central-pattern-generator-circuit-for-fly-walking.pdf` (31 pages), fetched by the user in a browser, 2026-11-17, with a transcription beside it (`uv run transcribe pdf`; four dashes restored; its one displayed formula typed by hand from the page).
- **It is not the journal's article and not version 2**: it has no journal's or server's mark on it, its abstract and its Methods are worded differently from version 2's ("We used a computational activation screen…" where version 2 and the journal have "A computational activation screen of descending neurons…"; the rate equation written with a rectifying bracket where version 2 writes a maximum), and it carries the preprint's title. It is taken to be the first version of the preprint, which is a guess from those differences.
- Kept for its figures as pictures, which the XML does not have. **Where the two transcriptions differ, version 2 is the later text.**

### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-026-11195-y (the files themselves are served to a plain fetch)
- Directory: data/supplementary/
    - `41586_2026_11195_MOESM1_ESM.pdf`: Supplementary Information (11 pages; by the article page, "Supplementary Discussion and Tables 1–11"), with a transcription beside it (`uv run transcribe pdf`; one dash restored; every number in it is in the PDF's text). **Its eleven tables were compared with the pages on 2026-11-17**, cell by cell, by a helper agent (edits checked: only table rows changed): Tables 2 to 8 matched; Tables 1 and 10 had an empty third column and, in Table 10, rows merged and shifted from one point on; in Table 9 six rows had been run into five and two stood in the wrong order. Each rebuilt table holds exactly the words it held before, and every row of Table 9 is on a line of the PDF's text.
    - `41586_2026_11195_MOESM2_ESM.pdf`: the Reporting Summary (3 pages). Not transcribed.
    - `41586_2026_11195_MOESM3_ESM.pdf`: the Peer Review File (61 pages). Not transcribed.
- Not fetched: Supplementary Videos 1 and 2 (`MOESM4`, `MOESM5`).

### Repo

- Link: https://github.com/smpuglie/Pugliese_cpg_2025, the address the paper gives. It now leads to https://github.com/smpuglie/Pugliese_2026 (the repository was renamed).
- Commit: 10e7661bf414ba7b4c2edf795cd36d0f878c17c0 (2026-09-15)
- Directory: repo/Pugliese_cpg_2025/ (409 MB)
- No licence stated. By the paper, it holds the code of the connectome simulations, the results of the computational experiments and the scripts of the analyses. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2026_11195_MOESM1_ESM.pdf` → `41586_2026_11195_MOESM1_ESM.md` beside it: 29,483 characters.
- `data/supplementary/41586_2026_11195_MOESM2_ESM.pdf` → `41586_2026_11195_MOESM2_ESM.md` beside it: 9,201 characters from 3 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 2 of 3, by a helper. The journal's reporting form. Four colons, in two times: all right as they stood; nothing changed.
- `data/supplementary/41586_2026_11195_MOESM3_ESM.pdf` → `41586_2026_11195_MOESM3_ESM.md` beside it: 168,871 characters from 61 pages; 3 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 21, 22, 34 and 56 of 61, by a helper. The correspondence with the reviewers. One ratio, two equals signs in a command, and two tables: all right as they stood; nothing changed.
