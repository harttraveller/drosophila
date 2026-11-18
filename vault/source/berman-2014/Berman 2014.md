## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1098/rsif.2014.0672
- By Europe PMC's record: Mapping the stereotyped behaviour of freely moving fruit flies. *Journal of the Royal Society, Interface*, 2014. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC4233753.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4233753.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 49 files, 2.8 MB. 48 are images (the article's figures among them).
- The other files: `rsif20140672supp1.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data accessibilityExample code for running the algorithms can be found at https://github.com/gordonberman/MotionMapper. For access to raw image data, mail to J.W.S. at shaevitz@princeton.edu."
- https://github.com/gordonberman/MotionMapper: cloned into `repo/MotionMapper/` at 1b7e84931beae780ffd765b850a4a7f7378acace (2020-09-08), 0 MB, no licence file. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/rsif20140672supp1.pdf` → `rsif20140672supp1.md` beside it: 7,878 characters from 9 pages.
