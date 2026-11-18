## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://arxiv.org/abs/2610.29205
- By Europe PMC's record: Reply to Letter to the Editor: "Critical Appraisal of Caval Valve Implantation Procedure in 7 Cases of Torrential Tricuspid Regurgitation". *Anatolian journal of cardiology*, 2025. Open access: no.
- Directory: paper/
    - `2610.29205.pdf`: arXiv's PDF, from https://arxiv.org/pdf/2610.29205
    - `2610.29205.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **Not compared with the pages**: a PDF's text can give signs, tables and formulas wrongly.
    - `source/2610.29205.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2610.29205, unpacked in `source/unpacked/` (10 files). Nothing in it was run.
    - `2610.29205.source.md`: **the transcription to read for maths and tables**, made from the authors' LaTeX (`main.tex`) with `uv run transcribe tex`. Its maths and tables are the authors' own text, not read from the page. What the tool reported:
        - citations written as numbers: 52
        - citation keys that no bibliography has: 31
        -     basnak2025
        -     bates2025banc
        -     beiran2025
        -     berg2026
        -     biswas2024
        -     buhmann2021
        -     chessfly_v1

### Data and code

- The article's own statement, as the file has it: "Connectomes are publicly available via FlyWire Codex (male CNS v1.0 and v0.9, FAFB v783, BANC v888 and v626, downloaded 14 October 2026) and neuPrint (hemibrain v1.2.1, male CNS). Fly imaging is available via DANDI (dandiset 000289). Code, extracted connectomes, neuron maps and all result tables are available at https://github.com/ donti507/chessfly (folder new\_study/). The preregistration is publicly available at doi:10.5281/zenodo.23382486. The authors used AI assistants (Anthropic's Claude) for code development, data-analysis support, literature search and drafting. All analyses, results and text were checked and approved by the authors, who take full responsibility for the content. M.A.A.Y. designed the study, built the network model together with N.T.N., ran the experiments and wrote the manuscript; N.T.N. performed the statistical analyses and built the network model together with M.A.A.Y.; both authors reviewed and approved the manuscript."
- https://github.com/: named in the statement; not fetched.
- 10.5281/zenodo.23382486: Zenodo record 23382486: fetched into `data/zenodo-23382486/`: 1 files, 0 MB, each with the record's md5
