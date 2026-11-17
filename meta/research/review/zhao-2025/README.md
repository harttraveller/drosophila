## Sources

Fetched: 2026-11-16

### Paper

- Link: https://doi.org/10.1038/s41586-025-09276-5
- Directory: paper/
- The transcription is by the standard pipeline (the PDF has a text layer). On 2026-11-17 the five dashes that the converter had dropped at a line end were put back from the PDF's own text ("LOP1LOP4" for LOP1-LOP4, "19F01LexA" for 19F01-LexA), and `uv run transcribe check` was run on it: no formula is left out, and the colons between digits in it are ratios.
- `PMC12488493.xml` and `PMC12488493.md`, added 2026-11-17: the publisher's full text as JATS XML, from Europe PMC (open access, CC BY), and the transcription made from it with `uv run transcribe jats`. **This is now the transcription to read for the text and its maths**: its one formula and its subscripts and superscripts are the publisher's, where the PDF's text has them on the line. Every caption of the XML is in it; it has no pictures. The transcription from the PDF is kept beside it, with its page order and its pictures. The inter-ommatidial angles are printed on the page as plain text ("mean(|v2v6|, |v3v5|)"), in both.

### Repo

- Link: https://github.com/reiserlab/eyemap_T4
- Commit: 99d2a43123db636cedb55af9ff31a59657e7d17e (2025-07-09)
- Directory: repo/eyemap_T4/

### Data

#### Data generated for this paper

##### Electrophysiological recordings

- Link: https://doi.org/10.25378/janelia.28462100.v1
- Page: https://janelia.figshare.com/articles/dataset/H2_recordings_data_And_Plot_Script/28462100
- Directory: data/electrophysical-recordings-28462100/

##### µCT and confocal stacks

- Link: https://doi.org/10.25378/janelia.29111339.v1
- Directory: data/uct-and-confocal-stacks-29111339/

##### Split-GAL4 line images (FlyLight)

- Link: https://splitgal4.janelia.org/cgi-bin/splitgal4.cgi
- Not fetched: pictures of driver lines, not needed for the review.

#### Existing datasets the paper used

- FAFB EM-reconstructed neurons (public CATMAID server): https://fafb.catmaid.virtualflybrain.org/
- FAFB-FFN1 automatic segmentation: https://fafb-ffn1.storage.googleapis.com/landing.html
- FAFB-FlyWire automatic segmentation: https://flywire.ai
- Male optic-lobe connectome (neuPrint, v1.1): https://neuprint.janelia.org/?dataset=optic-lobe:v1.1
