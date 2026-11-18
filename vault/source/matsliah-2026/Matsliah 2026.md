## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.64898/2026.06.14.732053
- By Europe PMC's record: Uncovering Sex Differences in the  <i>Drosophila</i>  Ventral Nerve Cord Through Connectome Alignment **, 2026. Open access: yes, licence cc by-nd.
- Directory: paper/
    - `PMC13307954.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13307954.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 17, of which displayed: 3
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 15 files, 8.3 MB. 14 are images (the article's figures among them).
- The other files: `NIHPP2026.06.14.732053v2-supplement-1.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data and Code AvailabilityThe connectomic datasets analyzed in this study are publicly available through the FlyWire Codex (Matsliah et al. 2023) and the corresponding source publications. This includes cell type assignments and sexually dimorphic and sex-specific cell type annotations. FlyWire Codex (https://codex.flywire.ai) provides interactive web-based access to the annotations and results described in this manuscript. All analyses in this study were performed using BANC v626, MANC v1.2.1, and Male CNS v0.9. Version-specific derived data tables are archived in the accompanying GitHub repository, along with source code and data for figures (including high resolution images): https://github.com/murthylab/banc_connectivity_analysis. Source code for the ACDC alignment algorithm is available at http://bit.ly/4uxGb4q."
- https://codex.flywire.ai/: named in the statement; not fetched.
- https://github.com/murthylab/banc_connectivity_analysis: cloned into `repo/banc_connectivity_analysis/` at 6d4be1166ce080e9108aa6e384d5a8e5c4b6432d (2026-09-04), 365 MB, no licence file. Not run.
- http://bit.ly/4uxGb4q: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/NIHPP2026.06.14.732053v2-supplement-1.pdf` → `NIHPP2026.06.14.732053v2-supplement-1.md` beside it: 22,845 characters from 14 pages. Compared with the pages: 2026-11-18. Pages 1 to 4, 9 and 10 of 14, by a helper, and the formulas of page 3 a second time by the agent that ran the check: 23 displayed formulas written in. The converter had left a placeholder for two of them and no trace of the rest, nor of any symbol in the sentences around them; those symbols are written in as maths. One placeholder that stood in the wrong place was taken out and its formula put where the page has it. Not compared: the legends of Figures S2 to S5 and S9 to S12 (pages 5 to 8 and 11 to 14). The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
