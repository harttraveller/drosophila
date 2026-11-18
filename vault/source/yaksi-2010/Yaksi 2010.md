## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.neuron.2010.08.041
- Directory: paper/
- Fetched by the user in a browser (the journal's site refuses a plain fetch; what PMC holds, PMC2954501, is the authors' manuscript, which Europe PMC does not serve as XML). 16 pages: the article (pages 1 to 15) and, as its last page, the journal's errata page. That page carries this article's erratum (https://doi.org/10.1016/j.neuron.2010.11.012) and, above it, the erratum of another article (Min et al., on tau), which is nothing to do with the fly; both are in the transcription.
- The transcription was made with `uv run transcribe pdf`. Seven dashes dropped at a line end were put back. **The text this PDF carries misreads its symbol font**, as the PDFs of Current Biology do ([[Liu 2022]], [[Brezovec 2024]]), and the transcription had copied it; 47 places were corrected:
    - a mu came out as "m", which here turns one real unit into another: Cd²⁺ at 100 μM (not mM), the [[GABA]] receptor antagonists at 5 μM picrotoxin and 20 μM CGP54626 (twice), and the erratum's three concentrations (mecamylamine 50 μM, α-bungarotoxin 5 μM, D-tubocurarine 50 μM);
    - a minus sign came out as a character with no meaning: the exponent of all 30 odour dilutions in the legends of Figures 8 and 9 (written here as 10^-2), and "[[GABA]]− LNs";
    - a tilde the same way: ∼10 mV and ∼40 mV (the sizes of the attenuated and the full spikes), ∼265 mOsm, "a further ∼10-fold";
    - 25°C, a 40× objective (given as "403"), and α-bungarotoxin (given as "a-", twice).
  Every one of these was looked at on the page, except that of the 30 exponents about half were in the crops looked at and the rest follow the same rule.
- Real millimolar, left as it was and seen on the page: the two saline recipes ("in mM") and the all-trans-retinal stock (35 mM).
- The erratum corrects the legend of Figure S1, not the article: there the concentrations of the three nicotinic antagonists had been written wrongly.
- Superscripts are flat in the transcription: "Cd 2+" is Cd²⁺ and "shakB 2" is the allele shakB².
- Not compared with the pages: the reference list.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser, 2026-11-17.
- Directory: data/
    - `document-s1.pdf`: Figures S1 to S5 with their legends (6 pages), with a transcription beside it (`document-s1.md`). It is the corrected file the erratum speaks of: its Figure S1 legend gives 50 µM, 5 µM and 50 µM. This PDF's text has its symbols right. Three dashes were put back by the tool and two more by hand from the PDF's text ("eLN-to-iLN", "broadly-expressed"); one exponent written on the line was corrected from the page (all odors at 10^-2 dilutions).
- The article names nothing else: it cites Figures S1 to S5 and has no statement of data or code.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/document-s1.pdf` → `document-s1.md` beside it: 9,463 characters.
