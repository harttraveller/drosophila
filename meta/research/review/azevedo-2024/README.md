## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-024-07389-x
- Directory: paper/
- **Not fetched yet: it needs the user.** The journal gives the PDF to subscribers only (a plain fetch of its address returns the article's web page, which offers "Buy or subscribe"), and what PMC holds (PMC11348827) is the authors' manuscript, which Europe PMC does not serve as XML. Wanted: the article's PDF, the journal's or the manuscript from PMC.

### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-024-07389-x (the files themselves are served to a plain fetch)
- Directory: data/supplementary/
    - `41586_2024_7389_MOESM1_ESM.pdf`: Supplementary Information (49 pages; by the article page, "Supplementary Methods, Supplementary Tables 1 and 2 and Supplementary Figs. 1–18"), with a transcription beside it. **This is the part the index wants**: Supplementary Table 1, the leg motor neurons of the left front leg by nerve, leg segment, function and muscle with their counts; Supplementary Table 2, the same for the wing; and the Supplementary Methods, which say how each motor neuron was matched to its muscle.
    - `41586_2024_7389_MOESM2_ESM.pdf`: the Reporting Summary (3 pages). Not transcribed.
    - `41586_2024_7389_MOESM3_ESM.pdf`: the Peer Review File (26 pages). Not transcribed.
- What was done to the transcription of the Supplementary Information:
    - **The last column of both tables held only the word "link"**, with a hyperlink behind it. The 44 addresses were read from the PDF's annotations and written into the column, in the order of the rows on the page (21 for Table 1, 23 for Table 2). Each is a scene file of the repository named below (`jsons/<muscle>.json`), which lists the segments of that muscle's motor neurons.
    - The file is a manuscript with a number beside every line (to 569), and the converter set each number at the end of its line and made every line a list item. 217 numbers were taken off: those that followed on from one another at line ends, then every remaining bare number that the PDF's own text (with its line numbers removed) does not hold, then four seen in context. The lines were joined again; **where a paragraph ends in the Supplementary Methods is therefore a guess**, made at a full stop before a blank line.
    - After it, every number of two or more characters in the transcription is in the PDF's text. A margin number that happens to equal a number of the text may still stand somewhere; none was found by reading the bare numbers between words.
    - Sixteen pages are pictures (the atlas figures); their legends are text.
    - Two dashes restored by the tool; "P{20XUAS-06XGFP}" corrected from the PDF's text.

### Repos

#### The scene files and tables of the motor neuron atlas

- Link: https://github.com/EllenLesser/Azevedo_Lesser_Phelps_Mark_2023
- Commit: ff363505fd1236e63ee77966239e99280fe1ba12 (2024-03-08)
- Directory: repo/Azevedo_Lesser_Phelps_Mark_2023/ (68 MB)
- Found through the hyperlinks of the supplementary tables; the index did not have it. By its own description, "CSVs and scripts" of the paper and "a space to host json states of neuroglancer views linked in the paper". `jsons/` holds 57 scene files, among them the 44 the tables link to. No licence file. Not run; it holds a `.pkl` file, which is not to be opened with `pickle.load`.

#### The `fanc` package

- Link: https://github.com/htem/FANC_auto_recon
- Commit: 80e61af5aa010b35fd80aa506c014bf481282d50 (2026-10-19)
- Directory: repo/FANC_auto_recon/ (523 MB)
- Licence: GPL-3.0. Not run.

### Named and not fetched

- The confocal images of legs, on Dryad: https://doi.org/10.5061/dryad.k0p2ngfg0 (named in the Supplementary Methods). Dryad gives files only to an account. Not asked for here: they are pictures of GFP in legs, the evidence behind the atlas and not the atlas.
- The reconstruction itself: by the index, the latest is open only to members of the FANC community, through CAVE.
