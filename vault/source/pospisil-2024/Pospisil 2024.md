## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-024-07982-0
- Directory: paper/
    - `PMC11446844.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC11446844.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. Its 53 formulas (11 displayed) are LaTeX written from the XML's MathML; subscripts and superscripts of the running text are kept as `<sub>` and `<sup>`; citation numbers are in square brackets. No pictures.
    - `the-fly-connectome-reveals-a-path-to-the-effectome.pdf`: the journal's PDF (24 pages, Extended Data included), fetched from https://www.nature.com/articles/s41586-024-07982-0.pdf. For the figures. Of 375 sentences of the transcription (60 letters or more, no formula), 362 are in the PDF's text letter for letter.

### Supplementary

- Page: https://www.nature.com/articles/s41586-024-07982-0
- Directory: data/supplementary/
    - `41586_2024_7982_MOESM1_ESM.pdf`: Supplementary Information (13 pages; five sections: the graphical model of the estimator, the experimental approach, the estimator under nonlinear dynamics, further simulations, further analyses of the connectome), with a transcription beside it made with `uv run transcribe pdf`. This PDF was made by LaTeX and its text gives the ligature ff as an arrow and a multiplication sign as another: 64 "ff", one "ffl", four "×" and one "≈" were put back. **Its eight numbered formulas were typed by hand from pictures of pages 3, 7 and 8 on 2026-11-17** (the converter had left nine placeholders; the ninth stood for a sentence of inline maths, which was typed too), and so was the inline maths of the paragraphs on those pages and the simple symbols elsewhere ($X_t$, $\mathbf{W}_0$): 51 inline spans. Each displayed formula has a comment line saying so and its number as a tag. A LaTeX parser reads all of them; each was read against the page once. One subscript is by rule and not read at magnification: the entry of the conductance matrix written $\mathbf{W}_{0_{i,j}}$.
- Not fetched: the Reporting Summary and the Peer Review File.

### Repo

- Link: https://github.com/dp4846/conn2eff
- Commit: 9781b03cdbadaa4e1fc95e49fb945669d75d082f (2024-10-02)
- Directory: repo/conn2eff/ (344 kB)
- The paper's code. The repository states no licence. The paper says the loadings of all eigencircuits are here; the repository as cloned holds code only, so they are made by running it (not run).

### Existing data the paper used

- FlyWire, through Codex: https://codex.flywire.ai/api/download

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7982_MOESM1_ESM.pdf` → `41586_2024_7982_MOESM1_ESM.md` beside it: 38,440 characters.
