## Sources

### Paper

- Link: https://www.nature.com/articles/s41586-025-09276-5

### Repo

- Link: https://github.com/reiserlab/eyemap_T4

### Data

#### Data generated for this paper

##### Electrophysiological recordings

- Link: https://doi.org/10.25378/janelia.28462100.v1
- Directory: data/electrophysical-recordings-28462100/

##### µCT and confocal stacks

- Link: https://doi.org/10.25378/janelia.29111339.v1
- Directory: data/µCT-and-confocal-stacks-29111339/

##### Split-GAL4 line images (FlyLight)

- Link: https://splitgal4.janelia.org/cgi-bin/splitgal4.cgi

This data was not wholly downloaded as the associated link does not allow a download, but instead instructions for syncing from an s3 bucket:

s3://janelia-flylight-imagery.s3.amazonaws.com

using cyberduck.

There was however a link to a smaller dataset:

> List of split-GAL4 driver lines for the neurons in the mushroom body:
> elife-04577-supp1-v1.xlsx
> For each driver line, the source of the enhancer fragments used to make the p65ADZp and ZpGAL4DBD constructs are given. Most enhancer fragments are from the collection of GAL4 lines described in Jenett et al. (2012). All ZpGAL4DBD constructs are inserted into attP2; the insertion sites of the p65ADZp constructs are indicated by the letter at the end of the driver name as follows: A, su(Hw)attP8; B, attP40; C, VK00027. The cell types in which expression is seen with each driver are indicated in the matrix; the level of expression in each cell type is indicated by the gray scale (see "Materials and methods"). Note that observed expression depends to some extent on the reporter construct used (see Figure 2-figure supplement 1 for an example). The data in this matrix were based on imaging with pJFRC225-5xUAS-IVS-myr::smGFP-FLAG in VK00005. The VK00005 insertion site supports high-expression levels (Pfeiffer et al., 2012); many of the split-GAL4 drivers show more cell type specificity using reporters in attP18 (see the accompanying paper for examples) (Aso et al., 2014). 

Which is included as data/elife-04577-supp1-v1.xlsx

#### Existing datasets the paper used

- FAFB EM-reconstructed neurons (public CATMAID server): https://fafb.catmaid.virtualflybrain.org/
- FAFB-FFN1 automatic segmentation: https://fafb-ffn1.storage.googleapis.com/landing.html
- FAFB-FlyWire automatic segmentation: https://flywire.ai
- Male optic-lobe connectome (neuPrint, v1.1): https://neuprint.janelia.org/?dataset=optic-lobe:v1.1
