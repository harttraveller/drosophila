## Sources

Fetched: 2026-11-16

### Paper

- Link: https://doi.org/10.1038/s41586-025-08746-0
- Directory: paper/
- The transcription is by the standard pipeline (the PDF has a text layer). On 2026-11-17 the six dashes that the converter had dropped at a line end were put back from the PDF's own text ("LMEM" for LM-EM, "splitGAL4" for split-GAL4), and `uv run transcribe check` was run on it: no formula is left out, and the colons between digits in it are ratios.
- `PMC12119369.xml` and `PMC12119369.md`, added 2026-11-17: the publisher's full text as JATS XML, from Europe PMC (open access, CC BY), and the transcription made from it with `uv run transcribe jats`. **This is now the transcription to read for the text and its maths**: its 11 formulas are LaTeX written from the publisher's MathML, where the PDF's text has them flattened and out of order ("∑ σ l = i i lat 2" for σ_lat = √(Σ_i l_i²), in the method that assigns the eye's columns). Every caption of the XML is in it; it has no pictures. The transcription from the PDF is kept beside it, with its page order and its pictures.

### Repo

- Link: https://github.com/reiserlab/male-drosophila-visual-system-connectome-code
- Commit: dbafc73124b5c96e96429cdf2a89d067cae841bc (2025-06-17)
- Directory: repo/male-drosophila-visual-system-connectome-code/

### Data

#### Supplemental

- The supplemental tables are included at data/supplemental-tables/
- The supplemental Fig. 1 is included at data/supplemental-fig-1.pdf
    - It does not make sense to run docling on as it is almost entirely comprised of images

#### From the Google Cloud Storage bucket

> For bulk downloads, the meshes of neurons, ROI boundaries and skeletons are provided as Google Cloud Storage buckets at gs://flyem-optic-lobe. In our shared code (see the Code availability section) we provide programmatic access to these files.

<!-- NOTE: gsutil resulted in 'Python quit unexpectedly'
The data was downloaded from google cloud storage with gsutil (`pipx install gsutil`):

```sh title="./nern-2025/data/"
gsutil -m cp -r "gs://flyem-optic-lobe/v1.1/cross-dataset-comparison" "gs://flyem-optic-lobe/v1.1/optic-lobe-v1.1-neuprint-tables" .
```
-->

The data was downloaded from google cloud storage with gcloud, installed as:

```sh
brew update && brew install --cask gcloud-cli
gcloud components update
```

Then downloaded with:

```sh
CLOUDSDK_AUTH_DISABLE_CREDENTIALS=True gcloud storage cp -r "gs://flyem-optic-lobe/v1.1/cross-dataset-comparison" "gs://flyem-optic-lobe/v1.1/optic-lobe-v1.1-neuprint-tables" .
```

- Directory: data/cross-dataset-comparison/ (732 files, 10 MB)
- Directory: data/optic-lobe-v1.1-neuprint-tables/ (63,129 files, 31.28 GB)

gcloud did not bring the 14 files larger than about 40 MB (17.3 GB in all; macOS showed "could not verify" messages while it ran). Those were fetched on 2026-11-16 over https, from `https://storage.googleapis.com/flyem-optic-lobe/<path>`, and the size of every file in `optic-lobe-v1.1-neuprint-tables/` was then compared with the bucket's listing: all 63,129 are present and of the right size.

Not fetched from the bucket (its listing: <https://storage.googleapis.com/flyem-optic-lobe/?delimiter=/>):

- `v1.1/optic-lobe-v1.1-flat-connectome/` (3.47 GB, six feather files: the same connectome as flat tables)
- `v1.1/neuprint-neo4j-database/` (41 GB: the same tables as a database)
- `v1.1/segmentation/` (meshes and skeletons), `grayscale-clahe-jpeg/` (the image volume), `rois/`, the per-neuropil column and layer volumes, `v1.0/`
- `transforms/MaleCNS_JRC2018M.h5` (16 GB: see "LM-EM Transformation" below)

#### Cell type explorer

- Link: https://doi.org/10.5281/zenodo.10891950
- Directory: data/reiserlab-male-drosophila-visual-system-connectome-f299a12

> The Cell Type Explorer web resource is available at https://reiserlab.github.io/male-drosophila-visual-system-connectome/index.html and can also be downloaded as a zip file from Zenodo (https://doi.org/10.5281/zenodo.10891950)117.

Downloaded from zenodo.

#### LM-EM Transformation

> The LM–EM transformation vectors from our EM sample to the JRC2018M template brain are available from Figshare (https://doi.org/10.6084/m9.figshare.24002001.v1)118. In that file, the ‘dfield’ transformation vectors map points from EM space to LM template space, and ‘invdfield’ vectors map points in the opposite direction.

Not downloaded, 16 GB file, claude said wasn't needed. The same file (the same number of bytes, 16,177,614,446) is in the bucket above at `transforms/MaleCNS_JRC2018M.h5`.
