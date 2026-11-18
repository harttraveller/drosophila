## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cell.2026.08.015
- Directory: paper/
- Fetched by the user in a browser, 2026-11-17 (the journal's site refuses a fetch that is not from one; the article is not in PMC). Open access, CC BY, by the PDF's first page. 39 pages.
- The transcription was made with the standard pipeline. Repairs made from the PDF's own text and pages:
    - 29 dashes that the converter dropped at a line end were put back (page ranges, three DOIs, hyphenated terms), and so were the hyphens of `gs://flyem-male-cns` and `https://male-cns.janelia.org` in the data statement;
    - the six displayed equations (the layering of the flow graph; the t statistic for a dimorphic connection) were typed by hand from the pages, with the symbols of the sentences around them;
    - three decimal points that the PDF's text gives as colons ("p ≤ 0:1" for p ≤ 0.1) were corrected. This is a property of this journal's PDFs: inside maths their text has a colon for a point; a ratio such as "1:1" is a real colon.
- Every number of two or more characters in the transcription is in the PDF's text.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser, 2026-11-17.
- Directory: data/
    - `document-s1.pdf`: Figures S1 to S8 with their legends and the supplemental references (12 pages), with a transcription beside it (`document-s1.md`).
    - `data-s1.pdf`: Data S1, "Detailed analysis of information flow across the connectome and optic lobe annotation" (12 pages: text, two figures, methods), with a transcription beside it (`data-s1.md`).
    - `document-s2.pdf`: the article followed by the supplemental information (51 pages; its last 12 pages have the same text as `document-s1.pdf`). Not transcribed again.
- The paper names nothing else but Videos S1 to S3, which were not fetched. It has no supplemental tables: its tables are the data below.

#### Preprint

- Link: https://doi.org/10.1101/2025.10.09.680999 (bioRxiv, 2025; open in Europe PMC as PPR1098763)
- Not fetched: the journal's version is the one to read.

### Repos

#### Supplemental data of the paper

- Link: https://github.com/flyconnectome/2025malecns
- Commit: 67767d2233657983993ff6c2be48e836a935863c (2026-08-07)
- Directory: repo/2025malecns/ (648 MB)
- The same commit as the project's own copy in `.local/reference/2025malecns/`, from which `uv run validate columns` builds the table of eye columns.
- Its `supplemental_data/` holds the derived tables: sensorimotor flow, the clusters of descending and ascending neurons, the traversal layers, the comparison of edges with FlyWire, the communities, synapse precision and recall by region, and the optic-lobe column and type assignments.

#### Transmitter prediction

- Link: https://github.com/funkelab/synister_malecns
- Commit: 538150285128687ea454827dbdc6666d592fdb2e (2025-02-14)
- Directory: repo/synister_malecns/ (552 kB)
- Training and inference scripts only. Its README says the ground truth is https://github.com/funkelab/drosophila_neurotransmitters filtered at confidence level 3 (a source of its own in the index, "Transmitter ground truth").

### Data

All of it is from the release's public bucket, `gs://flyem-male-cns`, read over https (`https://storage.googleapis.com/flyem-male-cns/<path>`). The dataset's licence is CC BY (the project site's release page). Release v1.0 is dated 2026-06-08 there.

#### The flat connectome, v1.0

- Link: https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/
- Directory: data/flat-connectome-v1.0/ (11 files, 31.32 GB; every size compared with the bucket's listing)
    - `body-annotations-…-minconf-0.5.feather`, `body-neurotransmitters-….feather`, `connectome-weights-…-minconf-0.5.feather`: the three tables the project builds its graph from. Byte for byte the same as the copies in `~/.drosophila/`.
    - `connectome-weights-…-significant-only.feather`, `…-traced-only.feather`: the same graph, filtered.
    - `body-stats-….feather`: synapse counts of every segment.
    - `syn-partners-….feather` (and its two filtered forms): every synapse as a pair of points.
    - `syn-points-….feather`: every synapse point with its region (13 GB).
    - `tbar-neurotransmitters-….feather`: the transmitter prediction for every presynaptic site.

#### Smaller files from the bucket

- `data/README_RELEASE_BUCKET.md`: the bucket's own guide (its text still names v0.9).
- `data/MALECNS_SPECIAL_VERSIONS_README.md`: the guide to `versions-special/`.
- `data/neuroglancer-scenes/`: `male-cns-v1.0.json`, `male-cns-v1.0-clio.json`.
- `data/synapse-ground-truth/`: the three CSV files of `v1.0/synapse-ground-truth/` (boxes, presynaptic points, pre-post connections).
- `data/nblasts/`: the README and the five `matches_…` tables of `v1.0/nblasts/` (the best five matches by shape, MaleCNS against itself mirrored and against FlyWire 783).
- `data/neuprint-inputs/`: from `v1.0/database/neuprint-inputs/`, the neuron table `Neuprint_Neurons.feather` (4.65 GB), the two column-pin tables, `Neuprint_Meta.csv` and `male-cns-v1.0.json` (named `male-cns:v1.0.json` in the bucket).
- `data/site/`: the pages of https://male-cns.janelia.org/ as they were on 2026-11-17 (front page, download, release notes, explore, media).

#### Not fetched from the bucket

- The rest of `v1.0/database/neuprint-inputs/` (102 GB: the synapse-level tables neuPrint is loaded from; the flat connectome above holds the same synapses) and `v1.0/database/neo4j/` (the database itself).
- The eight full score matrices of `v1.0/nblasts/` (81.5 GB).
- The volumes: `em/`, `v1.0/segmentation/`, `v1.0/supervoxels/`, nuclei, masks, `rois/`, meshes, `micro-ct/`, and the earlier releases `v0.9/`, `v0.11/`, `v0.13/`.
- `versions-special/` (segmentations and tables for those who build segmentation algorithms).
- `fruitless-clones/`, `dsx-clones/`, and the `…2mcns_meshes/` folders: not looked into.

### Tables, compared later (2026-11-17)

- The article's four tables were compared with the pages, cell by cell, by a helper agent (edits checked: only table rows changed). All match; two web addresses of the key resources table that wrap on the page had a space in them, taken out. Table 1 repeats its region in both of a region's rows and has its two-line header flattened; the content is the page's.
