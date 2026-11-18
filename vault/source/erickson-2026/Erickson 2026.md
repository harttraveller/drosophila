## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2026.10.049
- By Europe PMC's record: A neural circuit mediating altitude control in Drosophila. *Current biology : CB*, 2026. Open access: no, licence cc by-nc.
- Directory: paper/
    - `PMC13768747.xml`: the full text as JATS XML, from PubMed Central's public data set (the pmc-oa-opendata bucket).
    - `PMC13768747.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 1, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "RESOURCE AVAILABILITYLead contactFurther information and requests for resources and reagents should be directed to Michael H. Dickinson (flyman@caltech.edu).Materials availabilityAll fly lines and materials used in this study are listed in the key resources table. Data and code availabilityThe data analyzed in this paper will be made available via the Caltech Data website (https://data.caltech.edu/). All code for analysis and for the figures will be made available via a github repository (https://github.com/annieerickson/fly-altitude-circuit). Installation instruction and example usage for the 3D tracking software Flynet can be found at https://github.com/FlyRanch/mscode-melis-siwanowicz-dickinson under the flynet, flynet-kalman, and flynet-optimizer modules. The raw free-flight data were analyzed using Braid software (https://strawlab.org/braid/)."
- https://data.caltech.edu/: named in the statement; not fetched.
- https://github.com/annieerickson/fly-altitude-circuit: cloned into `repo/fly-altitude-circuit/` at 3a7bf128ee1b736455a156fa9461cf32b241fc67 (2026-11-08), 1 MB, licence file `LICENSE`. Not run.
- https://github.com/FlyRanch/mscode-melis-siwanowicz-dickinson: cloned into `repo/mscode-melis-siwanowicz-dickinson/` at 4dbfb3236fd8507b551cc7df178410c43c02731f (2023-12-13), 0 MB, licence file `LICENSE.txt`. Not run.
- https://strawlab.org/braid/: named in the statement; not fetched.

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2026.10.049): the text is in
