## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.isci.2018.05.009
- By Europe PMC's record: High Precision of Spike Timing across Olfactory Receptor Neurons Allows Rapid Odor Coding in Drosophila. *iScience*, 2018. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6147046.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6147046.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 21 files, 9.5 MB. 8 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc10.mp3`, `mmc11.mp3`, `mmc12.mp3`, `mmc13.zip`, `mmc2.mp3`, `mmc3.mp3`, `mmc4.mp3`, `mmc5.mp3`, `mmc6.mp3`, `mmc7.mp3`, `mmc8.mp3`, `mmc9.mp3`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 23,687 characters from 11 pages; 13 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1, 4, 5 and 7 to 11 of 11 (the others are figures), by a helper. 17 powers of ten written as printed (10⁻⁸ to 10⁻²); four formulas that are pictures in the PDF, and that the Markdown had only as pictures, written in beside them (pages 9 and 10: the detection accuracy and the three equations of the model neuron); four symbols the converter had dropped from the sentences of page 10. Table S1 right in every cell; 12 units and one ratio right as they stood.
