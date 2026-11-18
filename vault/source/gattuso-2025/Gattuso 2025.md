## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1073/pnas.2407626122
- By Europe PMC's record: Inhibitory control explains locomotor statistics in walking &lt;i&gt;Drosophila&lt;/i&gt;. *Proceedings of the National Academy of Sciences of the United States of America*, 2025. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC12037020.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC12037020.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 66, of which displayed: 9
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC12037020.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 11 files, 10.2 MB. 10 are images (the article's figures among them).
- The other files: `pnas.2407626122.sapp.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data, Materials, and Software AvailabilityAll new behavioral and imaging data is available on zenodo at 10.5281/zenodo.15047774 (70). All model and analysis code is available on Github at https://github.com/nagellab/Gattusoetal2025 (71). Data Availability StatementAll new behavioral and imaging data is available on zenodo at 10.5281/zenodo.15047774 (70). All model and analysis code is available on Github at https://github.com/nagellab/Gattusoetal2025 (71)."
- https://doi.org/10.5281/zenodo.15047774: Zenodo record 15047774: not fetched: 3 files, 16.6 GB, over the limit of 15 GB for one deposit
- https://github.com/nagellab/Gattusoetal2025: cloned into `repo/Gattusoetal2025/` at c72b9e31ecd5df22749b7ca76ba89cafed7239ad (2025-03-18), 0 MB, licence file `LICENSE`. Not run.

### Still wanted

- https://doi.org/10.5281/zenodo.15047774: Zenodo record 15047774: not fetched: 3 files, 16.6 GB, over the limit of 15 GB for one deposit

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/pnas.2407626122.sapp.pdf` → `pnas.2407626122.sapp.md` beside it: 61,484 characters from 25 pages; 24 places to settle against the page. Compared with the pages: 2026-11-18. All 25 pages, by a helper, and equations 2 to 9 a second time by the agent that ran the check: 33 displayed formulas of the mathematical appendix written in (the converter had left 40 placeholders; the surplus were taken out), and the table of eigenvalues on page 25; the symbols of the appendix's running text and of the legends of Figures S2 to S4 written as maths; µW/mm². One line that the converter had put after a formula is back before it. Tables 1 to 3 right. Least certain: the layout of the large matrix of equation 28. Page 17 prints '$I_S=-0.03$ corresponds to $k_C=1.87$ s⁻¹', kept as printed. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
