## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07686-5
- By Europe PMC's record: Whole-brain annotation and multi-connectome cell typing of Drosophila. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11446831.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11446831.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 15, of which displayed: 6
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-024-07686-5.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07686-5.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 64 files, 406.4 MB. 51 are images (the article's figures among them).
- The other files: `41586_2024_7686_MOESM10_ESM.mov`, `41586_2024_7686_MOESM11_ESM.mov`, `41586_2024_7686_MOESM12_ESM.mp4`, `41586_2024_7686_MOESM13_ESM.mov`, `41586_2024_7686_MOESM1_ESM.pdf`, `41586_2024_7686_MOESM2_ESM.pdf`, `41586_2024_7686_MOESM3_ESM.pdf`, `41586_2024_7686_MOESM4_ESM.pdf`, `41586_2024_7686_MOESM5_ESM.tsv`, `41586_2024_7686_MOESM6_ESM.tsv`, `41586_2024_7686_MOESM7_ESM.csv`, `41586_2024_7686_MOESM8_ESM.csv`, `41586_2024_7686_MOESM9_ESM.csv`.

### Data and code

- The article's own statement, as the file has it: "Availability through CATMAID SpacesTo increase the accessibility and reach of the annotated FlyWire connectome, meshes of proofread FlyWire neurons and synapses were skeletonized and imported into CATMAID, a widely used web-based tool for collaborative tracing, annotation and analysis of large-scale neuronal anatomy datasets79,120 (https://catmaid.org; Extended Data Fig. 10). Spatial annotations like skeletons are modelled using PostGIS data types, a PostgreSQL extension that is popular in the geographic information system community. This enables us to reuse many existing tools to work with large spatial datasets, for example, indexes, spatial queries and mesh representation.A publicly available version of the FlyWire CATMAID project is available online (https://fafb-flywire.catmaid.org). This project uses a new extension, called CATMAID Spaces (https://catmaid.org/en/latest/spaces.html), which allows users to create and administer their own tracing and annotation environments on top of publicly available neuronal image volumes and connectomic datasets. Moreover, users can now login through the public authentication service ORCiD (https://www.orcid.org), so that everyone can log-in on public CATMAID projects. Users can also now create personal copies (Spaces) of public projects. The user then becomes an administrator, and can invite other users, along with the management of their permissions in this new project. Invitations are managed through project tokens, which the administrator can generate and send to invitees for access to the project. Both CATMAID platforms can talk to each other and it is possible to load data from the dedicated FAFB-FlyWire server in the more general Spaces environment.Metadata annotations for each neuron (root id, cell type, hemilineage, neurotransmitter) were imported for FlyWire project release 783. Skeletons for all 139,255 proofread neurons were generated from the volumetric meshes (see the ‘High-resolution skeletonization’ section) and imported into CATMAID, resulting in 726,831,877 treenodes. To reduce the import time, skeletons were imported into CATMAID directly as database inserts through SQL, rather than through public RESTful APIs. FlyWire root IDs are available as metadata for each neuron, facilitating interchange with related resources such as FlyWire Codex1. Synapses attached to reconstructed neurons were imported as CATMAID connector objects and attached to neuron skeletons by doing a PostgreSQL query to find the nearest node on each of the partner skeletons. Connector objects were linked to postsynaptic partners only if the downstream neuron was in the proofread data release (180,016,288 connections from the 130,054,535 synapses with at least one partner in the proofread set). Data availabilityData artefacts from this paper are available at GitHub (https://github.com/flyconnectome/flywire_annotations). This includes neuron annotations and other metadata; high-quality skeletons for all proofread FlyWire "
- https://doi.org/10.5281/zenodo.10877326: Zenodo record 10877326: fetched into `data/zenodo-10877326/`: 4 files, 6,294 MB, each with the record's md5
- https://github.com/flyconnectome/flywire_annotations: cloned into `repo/flywire_annotations/` at a83b2776d60d5764cef36b927f5f9679c16c47a2 (2026-09-29), 50 MB, no licence file. Not run.
- https://catmaid.org: named in the statement; not fetched.
- https://fafb-flywire.catmaid.org: named in the statement; not fetched.
- https://catmaid.org/en/latest/spaces.html: named in the statement; not fetched.
- https://www.orcid.org: named in the statement; not fetched.
- http://tinyurl.com/flywire783: named in the statement; not fetched.
- https://flyem.mrc-lmb.cam.ac.uk/flyconnectome/ann/flytable-info-783: named in the statement; not fetched.
- https://flyem.mrc-lmb.cam.ac.uk/flyconnectome/ann/flytable-info-783-all: named in the statement; not fetched.
- https://codex.flywire.ai/: named in the statement; not fetched.
- https://github.com/seung-lab/CAVEclient: cloned into `repo/CAVEclient/` at c57c15f55b6fe9c6dff5e8c6199df57b77b59c2d (2026-07-10), 8 MB, licence file `LICENSE`. Not run.
- 10.5281/zenodo.10676866: Zenodo record 10676866: fetched into `data/zenodo-10676866/`: 5 files, 10,106 MB, each with the record's md5
- https://flyem.mrc-lmb.cam.ac.uk/flyconnectome/ann/flytable-info-783”: named in the statement; not fetched.
- https://flyem.mrc-lmb.cam.ac.uk/flyconnectome/ann/flytable-info-783-all”: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7686_MOESM1_ESM.pdf` → `41586_2024_7686_MOESM1_ESM.md` beside it: 14,107 characters from 7 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 4 and 6 of 7, by a helper. One ratio and two rows of Table 3: all right as they stood; nothing changed.
- `data/supplementary/41586_2024_7686_MOESM2_ESM.pdf` → `41586_2024_7686_MOESM2_ESM.md` beside it: 0 characters.
- `data/supplementary/41586_2024_7686_MOESM3_ESM.pdf` → `41586_2024_7686_MOESM3_ESM.md` beside it: 9,080 characters from 3 pages.
- `data/supplementary/41586_2024_7686_MOESM4_ESM.pdf` → `41586_2024_7686_MOESM4_ESM.md` beside it: 78,107 characters from 30 pages; 3 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 12 and 14 of 30, by a helper. The correspondence with the reviewers. Two ratios and one equals sign: all right as they stood; nothing changed.
