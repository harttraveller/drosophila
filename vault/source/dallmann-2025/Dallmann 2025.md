## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-025-09554-2
- By Europe PMC's record: Selective presynaptic inhibition of leg proprioception in behaving Drosophila. *Nature*, 2025. Open access: no.
- Directory: paper/
    - `PMC13070307.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC13070307.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 1, of which displayed: 1
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "Data availabilityCalcium imaging and behavioral data generated for this study is available for download from Dryad (https://doi.org/10.5061/dryad.gqnk98t16). FANC data were analyzed from CAVE materialization version 840, timestamp 2024–01-17T08:10:01.179472. MANC data were analyzed from version 1.0. FAFB/FlyWire data were analyzed from version 783 with synapse predictions from ref.84. Code availabilityAnalyses were performed in Matlab 2023a and Python 3.9. Code to recreate the figures is available on GitHub (https://github.com/chrisjdallmann/feco-inhibition). Python code made use of CAVEclient, neuPrint, and FAFBseg to interact with the connectomes, NAVis and flybrains to visualize neurons, Brian 2 to simulate neural activity, SciPy for statistics, and Matplotlib, seaborn, NumPy, and pandas for general computation and data visualization."
- https://doi.org/10.5061/dryad.gqnk98t16: not fetched: Dryad hands files out to a browser only
- https://github.com/chrisjdallmann/feco-inhibition: cloned into `repo/feco-inhibition/` at e1233f4a987c532c9f1ab42273af21a0a6a50393 (2025-09-02), 3 MB, licence file `LICENSE`. Not run.

### Still wanted

- the supplementary files (9 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1038/s41586-025-09554-2): the text is in
- https://doi.org/10.5061/dryad.gqnk98t16: not fetched: Dryad hands files out to a browser only
