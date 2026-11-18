## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41593-019-0533-x
- By Europe PMC's record: Unsupervised identification of the internal states that shape natural behavior. *Nature neuroscience*, 2019. Open access: no.
- Directory: paper/
    - `PMC7819718.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC7819718.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 26, of which displayed: 26
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 4 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at http://arks.princeton.edu/ark:/88435/dsp01rv042w888. Code availabilityThe code for tracking flies (DeepFlyTrack) is available at https://github.com/murthylab/DeepFlyTrack. The code for running the GLM–HMM algorithm is available at https://github.com/murthylab/GLMHMM."
- https://doi.org/10.34770/1zrh-7p66: not a kind of address the program fetches.
- http://arks.princeton.edu/ark:/88435/dsp01rv042w888: named in the statement; not fetched.
- https://github.com/murthylab/DeepFlyTrack: cloned into `repo/DeepFlyTrack/` at 5e454a024b6604d6331da2c721bee556b68bb902 (2019-08-08), 10 MB, no licence file. Not run.
- https://github.com/murthylab/GLMHMM: cloned into `repo/GLMHMM/` at 25d8e26532b44f59b85d192a6cc46643fa4a4fcf (2020-01-15), 1 MB, no licence file. Not run.

### Still wanted

- the supplementary files (2 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1038/s41593-019-0533-x): the text is in
- https://doi.org/10.34770/1zrh-7p66: to be looked at by hand
