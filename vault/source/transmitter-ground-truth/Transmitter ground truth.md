## Sources

Fetched: 2026-11-17

This source is a repository; there is no paper of its own. Its `CITATIONS.md` and `gt_sources/citations.bib` give the studies each entry rests on.

### Repo

- Link: https://github.com/flyconnectome/drosophila_neurotransmitters (the address [[Berg 2026]] gives, `funkelab/drosophila_neurotransmitters`, redirects here)
- Commit: a9417412c8a70fcc9f80a65ca5bc6064eba07be3 (2026-06-23)
- Directory: repo/drosophila_neurotransmitters/ (119 MB)
- Licence: CC BY 4.0 (the repository's `LICENSE`).
- What it holds:
    - `gt_data.csv`: the ground truth, one row per cell type or hemilineage (6,107 rows: 5,303 adult, 804 larval), with the source, the kind of evidence, a confidence from 0 to 5, and a column for each of ten transmitters holding -1, 0 or 1.
    - `gt_sources/`: the same matched to neurons of each dataset. `gt_sources/male_cns/202509-male_cns_gt_data.csv` and `malecns_extra.csv` are the MaleCNS ones; `banc/`, `bates_2024/` (FAFB-FlyWire and others), `nern_et_al_2024/`, `reinhard_et_al_2024/`, `janelia_easi_fish/`, `virtual_fly_brain/` are the rest.
    - `README.md`: what each column means and how the confidence is assigned.
- None of its code (`R/`, `validate.py`) was run.
