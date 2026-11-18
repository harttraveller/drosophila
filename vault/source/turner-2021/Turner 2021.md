## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cub.2021.03.004
- Directory: paper/
- **Not fetched yet: it needs the user.** The journal's site refuses a plain fetch, and PMC holds the authors' manuscript (PMC8519013), which is not served as XML. Wanted from the article page: the PDF and every supplemental file.

### Data

- Link: https://doi.org/10.6084/m9.figshare.13349282 ("Drosophila central brain connectivity", version 3, 2021-02-23, MIT)
- Directory: data/figshare-13349282/ (five files, 252 MB; each md5 compared with the record's; fetched over figshare's file server without a browser)
    - `data_TurnerMannClandinin.tar.gz`, unpacked beside it (4.4 GB): for each fly, the fluorescence of each brain region at 1.2 Hz in two atlases (`ito_responses/`, `branson_responses/`), the atlas masks registered to each fly, the structural connectivity computed from the hemibrain (`connectome_connectivity/`, `hemi_2_atlas/`), the template brains and the results of a subsampling analysis.
    - `StructuralMatrix_branson.csv`, `CorrelationMatrix_branson.csv`: structural and functional connectivity in the fine atlas.
    - `body_ids.csv`: the hemibrain bodies used for the structural connectivity.
    - `registration.xform.zip`: not unpacked.
- This is the recording [[Li 2026]] fits its whole-brain model to. The pandas data frames in it are files that run code when loaded the usual way.

### Repo

- Link: https://github.com/mhturner/SC-FC
- Commit: fac372f9e12b5879c72b8aababe8af08f3e6fa3e (2021-02-22)
- Directory: repo/SC-FC/ (836 kB)
- Licence: MIT. The analysis and figure code for the data above. Not run.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2021.03.004
- By Europe PMC's record: The connectome predicts resting-state functional connectivity across the Drosophila brain. *Current biology : CB*, 2021. Open access: no.
- Directory: paper/
    - `PMC8519013.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC8519013.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 3
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "Resource AvailabilityLead ContactRequests for resources and information not made available here should be directed to and will be fulfilled by the Lead Contact, Max Turner (mhturner@stanford.edu).Materials AvailabilityThis study did not generate new unique reagents.Data and Code AvailabilityAll analysis code can be accessed at https://github.com/mhturner/SC-FC. Data from the hemibrain connectome (v1.2)4 was accessed using the Python neuPrint bindings as well as the R natverse package neuprintr (see key resources table). Functional data and derived structural connectivity measures can be accessed via figshare (https://doi.org/10.6084/m9.figshare.13349282)."
- https://doi.org/10.6084/m9.figshare.13349282: figshare record 13349282: fetched into `data/figshare-13349282/`: 5 files, 240 MB, each with the record's md5
- https://github.com/mhturner/SC-FC: cloned into `repo/SC-FC/` at fac372f9e12b5879c72b8aababe8af08f3e6fa3e (2021-02-22), 1 MB, licence file `LICENSE`. Not run.

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2021.03.004): the text is in
