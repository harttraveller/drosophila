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
