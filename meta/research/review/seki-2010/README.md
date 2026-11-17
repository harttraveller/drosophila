## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1152/jn.00249.2010 (Journal of Neurophysiology 104: 1007-1019, 2010, by the PDF's first page)
- Directory: paper/
- Fetched by the user in a browser (the article is not in PMC). 13 pages.
- The transcription was made with `uv run transcribe pdf`. Twelve dashes dropped at a line end were put back by the tool and one more by hand ("water-immersion").
- **This PDF's text layer, as a plain reader gives it, has lost every sign set in the journal's symbol font**: 116 minus, plus-minus, tilde, less-than, multiplication and omega signs come out as control characters, and every equals sign and mu as nothing at all ("approximately 50 mV" for −50 mV, "39.0 4.1" for −39.0 ± 4.1, "50 m" for 50 μm). The converter reads the fonts itself and got them right, so the transcription has them. What was checked:
    - by count, each kind against the PDF: 49 plus-minus signs, 21 minus signs, 23 tildes, 10 less-than signs, 6 multiplication signs, 2 omegas, all present;
    - on the page: Table 1 whole, −50 mV, ×40 and ×63, 6-11 MΩ, ∼10 Hz, the μm of the image intervals.
  For this reason the tool's line "characters in the PDF's text that stand for nothing" is long for this paper and is not a list of faults in the transcription.
- Corrected by hand:
    - Table 1 (the electrophysiological properties of the four classes) had its four rows run together into one. It was rebuilt from the page, with a comment line above it; the lines printed under the columns (which classes differ) are in a last row labelled "Differences", a label that is not the paper's.
    - The converter wrote mu, omega and gamma as bold mathematical letters; they are plain letters now (20 places, the table's heading among them).
    - The filled square of four figure legends ("after the 1st spike (■)") had come out as "(c143)".
- Left as printed: "Images were obtained at 0.45-46 μm intervals for ×63" (so on the page; 0.45-0.46 is probably meant, which is a guess).
- Not compared with the pages: the reference list, and the figure legends beyond the places above.

### Figures

- `data/fig-1.jpeg` to `fig-4.jpeg`: the article's own Figures 1 to 4 as the journal's page shows them (the preparation; the firing of the four classes; their morphology; the branching trees), fetched by the user, 2026-11-17. They are the figures of the PDF, not the supplement; each was looked at and matches its legend in the article.

### Supplemental

- **Not in the folder.** The article says "The online version of this article contains supplemental data" and cites Supplemental Figs. S1 to S4 (S1: further recordings of each class). The journal's site refuses a plain fetch (HTTP 403), so whether its page still offers the supplement could not be looked at from here. Wanted, if the page has it: the supplemental file or files, into `data/`.
- Two files put in `data/` earlier on 2026-11-17 (`document-s1.pdf`, `document-s2.pdf`) were byte for byte the supplemental files of Brezovec 2024, and the user took them out again the same day.
