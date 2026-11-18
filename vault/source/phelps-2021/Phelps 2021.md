## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cell.2020.12.013
- By Europe PMC's record: Reconstruction of motor control circuits in adult Drosophila using automated transmission electron microscopy. *Cell*, 2021. Open access: no.
- Directory: paper/
    - `PMC8312698.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC8312698.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 9 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "RESOURCE AVAILABILITYLead contactFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Wei-Chung Allen Lee (wei-chung_lee@hms.harvard.edu).Materials availabilityAll unique reagents generated in this study are available from the Lead Contact.Data and code availabilityThe EM dataset and reconstructions are freely available. EM image data and neuron tracings are publicly viewable at Virtual Fly Brain (https://fanc.catmaid.virtualflybrain.org/). Neuron reconstructions can be downloaded from (https://github.com/htem/GridTape_VNC_paper/tree/master/neuron_reconstructions). EM image data can be viewed and downloaded from BossDB (https://bossdb.org/project/phelps_hildebrand_graham2020). EM image data can be downloaded in CATMAID-ready JPEG tiles from a public Google Cloud bucket (gs://vnc1_r066/alignmentV3/jpgs_for_catmaid) using Google Cloud Console, the API Link, or gsutil (https://cloud.google.com/storage/docs/access-public-data). Reel-to-reel instrumentation designs and software are available at (https://github.com/htem/GridTapeStage). Code for analysis and figures is available at (https://github.com/htem/GridTape_VNC_paper/tree/master/figures_and_analysis/). Additional code is available at (https://github.com/htem/GridTape_VNC_paper, https://github.com/htem, https://www.lee.hms.harvard.edu/resources), or upon reasonable request."
- https://fanc.catmaid.virtualflybrain.org/: named in the statement; not fetched.
- https://github.com/htem/GridTape_VNC_paper/tree/master/neuron_reconstructions: cloned into `repo/GridTape_VNC_paper/` at 5097916fb0d8a0ca627fe4583575ecd6d4cf1ed9 (2026-07-21), 1,662 MB, licence file `LICENSE`. Not run.
- https://bossdb.org/project/phelps_hildebrand_graham2020: named in the statement; not fetched.
- https://cloud.google.com/storage/docs/access-public-data: named in the statement; not fetched.
- https://github.com/htem/GridTapeStage: cloned into `repo/GridTapeStage/` at 252e992ca1fd8d1c686b6eecc4474d7048cd5948 (2024-05-01), 39 MB, licence file `LICENSE.md`. Not run.
- https://github.com/htem/GridTape_VNC_paper/tree/master/figures_and_analysis/: cloned into `repo/GridTape_VNC_paper/` at 5097916fb0d8a0ca627fe4583575ecd6d4cf1ed9 (2026-07-21), 1,662 MB, licence file `LICENSE`. Not run.
- https://github.com/htem/GridTape_VNC_paper: cloned into `repo/GridTape_VNC_paper/` at 5097916fb0d8a0ca627fe4583575ecd6d4cf1ed9 (2026-07-21), 1,662 MB, licence file `LICENSE`. Not run.
- https://github.com/htem: named in the statement; not fetched.
- https://www.lee.hms.harvard.edu/resources: named in the statement; not fetched.

### Still wanted

- the supplementary files (14 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2020.12.013): the text is in
