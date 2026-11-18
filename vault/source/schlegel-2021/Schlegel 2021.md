## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.66018
- By Europe PMC's record: Information flow, cell types and stereotypy in a full olfactory connectome. *eLife*, 2021. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC8298098.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC8298098.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 15, of which displayed: 8
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 26
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 2
        -     §
        -     ∕
        - maths that does not parse as LaTeX: 0
    - `elife-66018-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/66018/elife-66018-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 93 files, 106.9 MB. 76 are images (the article's figures among them).
- The other files: `elife-66018-fig1-video1-pmcvs_normal.mp4`, `elife-66018-fig1-video1.mp4`, `elife-66018-fig2-video1-pmcvs_normal.mp4`, `elife-66018-fig2-video1.mp4`, `elife-66018-supp1.csv`, `elife-66018-supp10.obj`, `elife-66018-supp11.zip`, `elife-66018-supp12.zip`, `elife-66018-supp2.csv`, `elife-66018-supp3.csv`, `elife-66018-supp4.csv`, `elife-66018-supp5.csv`, `elife-66018-supp6.csv`, `elife-66018-supp7.csv`, `elife-66018-supp8.csv`, `elife-66018-supp9.csv`, `elife-66018-transrepform1.docx`.

### Data and code

- The article's own statement, as the file has it: "Data and tool availabilityHemibrain versions 1.1 and 1.2 data are available via neuPrint (https://neuprint.janelia.org/) (Clements et al., 2020; Scheffer et al., 2020). New FAFB tracing data presented in this study will be made available through the public CATMAID instance hosted by Virtual Fly Brain (https://fafb.catmaid.virtualflybrain.org/) upon publication. Previously published FAFB data is already available on the site. FlyWire DNs shown in Figure 14 can be viewed at https://flywire.ai/#links/Schlegel2021a/showcase.Analyses were performed in R and in Python using open source packages. As part of this paper, we have developed various new packages to fetch, process and analyse hemibrain data and integrated them with existing neuroanatomy libraries (Bates et al., 2020a). Table 1 gives an overview of the main software resources used. The packages used for specific analyses will be identified in each section of our methods.Table 1.R and Python packages used and developed in this study.LanguageNameGithub repositoryVersioned DOIDescriptionBy the authorsRneuprintr natverse/neuprintr 10.5281/zenodo.3843545 Query data from neuPrintRhemibrainr natverse/hemibrainr 10.5281/zenodo.4969908 Analyse hemibrain data and metadataRcatmaid natverse/rcatmaid 10.5281/zenodo.3357143 Query CATMAID data (e.g. for FAFB)Rnat.jrcbrains natverse/nat.jrcbrains 10.5281/zenodo.4966564 Map between brain templates (inc hemibrain and FAFB)Rnat.nblast natverse/nat.nblast 10.5281/zenodo.4966689 Morphological comparisonPythonnavis schlegelp/navis 10.5281/zenodo.4751181 Query and process neuron dataPythonnavis-flybrains schlegelp/navis-flybrains 10.5281/zenodo.4966641 Map between brain templates (inc hemibrain and FAFB)Pythonpymaid schlegelp/pymaid 10.5281/zenodo.4724559 Query CATMAID data (e.g. for FAFB)Pythonfafbseg flyconnectome/fafbseg-py 10.5281/zenodo.4966610 Work with autosegmented FAFB data (e.g. FlyWire)Third partyPythonneuprint-python connectome-neuprint/ neuprint-python 10.5281/zenodo.4968061 Query data from neuPrint, developed by Stuart Berg (Janelia Research Campus)Where appropriate, we have added short tutorials to the documentation of above packages demonstrating some of the analyses performed in this paper. We also provide example code snippets directly related to the analyses in this paper at https://github.com/flyconnectome/2020hemibrain_examples (Schlegel, 2021; copy archived at swh:1:rev:73b386e7f6db7a565d2b5eb798c3b06e1d3e0092). Data availabilityThe hemibrain connectome including our annotations is hosted via neuPrint at https://neuprint.janelia.org. Published data (neuronal reconstructions and connectivity) from the FAFB EM data set is hosted by Virtual Fly Brain (VFB) at https://catmaid.virtualflybrain.org. A snapshot of the FAFB data used in this study will be shared with VFB prior to publication. Meta data (e.g. neuron classifications, axon-dendrite splits, glomeruli meshes, etc) are included in the manuscript and supporting files. In addition, we maintain "
- https://neuprint.janelia.org/: named in the statement; not fetched.
- https://fafb.catmaid.virtualflybrain.org/: named in the statement; not fetched.
- https://flywire.ai/#links/Schlegel2021a/showcase: named in the statement; not fetched.
- https://github.com/natverse/neuprintr: cloned into `repo/neuprintr/` at e74bf69fb1b06c0d555c8b4fea7c6f0e500ca564 (2026-06-02), 8 MB, no licence file. Not run.
- https://doi.org/10.5281/zenodo.3843545: Zenodo record 3843545: fetched into `data/zenodo-3843545/`: 1 files, 4 MB, each with the record's md5
- https://github.com/natverse/hemibrainr: cloned into `repo/hemibrainr/` at 9d31eb21e3ff5127152debc978f0ee5c8751b750 (2026-09-18), 167 MB, no licence file. Not run.
- https://doi.org/10.5281/zenodo.4969908: Zenodo record 4969908: fetched into `data/zenodo-4969908/`: 1 files, 67 MB, each with the record's md5
- https://github.com/natverse/rcatmaid: cloned into `repo/rcatmaid/` at d71197badd9498b241102c51f9b7f99596397e67 (2022-08-14), 12 MB, licence file `LICENSE.md`. Not run.
- https://doi.org/10.5281/zenodo.3357143: Zenodo record 3357143: fetched into `data/zenodo-3357143/`: 1 files, 0 MB, each with the record's md5
- https://github.com/natverse/nat.jrcbrains: cloned into `repo/nat.jrcbrains/` at 016d0482be16e0c59f096ac840f064891c87d3b9 (2026-02-11), 22 MB, licence file `LICENSE.md`. Not run.
- https://doi.org/10.5281/zenodo.4966564: Zenodo record 4966564: fetched into `data/zenodo-4966564/`: 1 files, 11 MB, each with the record's md5
- https://github.com/natverse/nat.nblast: cloned into `repo/nat.nblast/` at a925f1ef4e89258dcca2a11c07dd1f7084ffbde5 (2026-08-24), 2 MB, no licence file. Not run.
- https://doi.org/10.5281/zenodo.4966689: Zenodo record 4966689: fetched into `data/zenodo-4966689/`: 1 files, 2 MB, each with the record's md5
- https://github.com/schlegelp/navis: cloned into `repo/navis/` at 889caf80022f0588e183696d896da25afd854e2b (2026-11-03), 129 MB, licence file `LICENSE`. Not run.
- https://doi.org/10.5281/zenodo.4751181: Zenodo record 4751181: fetched into `data/zenodo-4751181/`: 1 files, 36 MB, each with the record's md5
- https://github.com/schlegelp/navis-flybrains: cloned into `repo/navis-flybrains/` at 1c38ba6420449f6ab879c18f2a44bdc75548cc28 (2026-11-14), 205 MB, licence file `LICENSE`. Not run.
- https://doi.org/10.5281/zenodo.4966641: Zenodo record 4966641: fetched into `data/zenodo-4966641/`: 1 files, 11 MB, each with the record's md5
- https://github.com/schlegelp/pymaid: cloned into `repo/pymaid/` at eee814c3ddbcbffec206654e7e22d59244e1f418 (2026-08-08), 26 MB, licence file `LICENSE`. Not run.
- https://doi.org/10.5281/zenodo.4724559: Zenodo record 4724559: fetched into `data/zenodo-4724559/`: 1 files, 8 MB, each with the record's md5
- https://github.com/flyconnectome/fafbseg-py: cloned into `repo/fafbseg-py/` at b62bed6572afb98ac6e64e738b8805341e7ee027 (2026-10-24), 73 MB, licence file `LICENSE`. Not run.
- https://doi.org/10.5281/zenodo.4966610: Zenodo record 4966610: fetched into `data/zenodo-4966610/`: 1 files, 1 MB, each with the record's md5
- https://github.com/connectome-neuprint/neuprint-python: cloned into `repo/neuprint-python/` at c0fa55426d1be2527fa78b1e4af3b93c21044f6f (2026-10-20), 22 MB, licence file `LICENSE`. Not run.
- https://doi.org/10.5281/zenodo.4968061: Zenodo record 4968061: fetched into `data/zenodo-4968061/`: 1 files, 4 MB, each with the record's md5
- https://github.com/flyconnectome/2020hemibrain_examples: cloned into `repo/2020hemibrain_examples/` at 7526ac36af25f3045bb7edf6a9e5cf2bff7a255b (2021-11-21), 1 MB, licence file `LICENSE`. Not run.
- https://archive.softwareheritage.org/swh:1:dir:f1569b237e9e27de28f1d55760dd65a1ba81124b;origin=https://github.com/flyconnectome/2020hemibrain_examples;visit=swh:1:snp:00c847df1bee8c90eceb9eee510c868f463b2517;anchor=swh:1:rev:73b386e7f6db7a565d2b5eb798c3b06e1d3e0092: cloned into `repo/2020hemibrain_examples/` at 7526ac36af25f3045bb7edf6a9e5cf2bff7a255b (2021-11-21), 1 MB, licence file `LICENSE`. Not run.
- https://flywire.ai/#links/Schlegel2021a/showcase.Analyses: named in the statement; not fetched.
- https://catmaid.virtualflybrain.org: named in the statement; not fetched.
- https://github.com/flyconnectome/hemibrain_olf_data: cloned into `repo/hemibrain_olf_data/` at 3a952a1b9526795a458e175809023cdd2f8fcaaa (2022-12-21), 31 MB, licence file `LICENSE`. Not run.
- https://archive.softwareheritage.org/swh:1:rev:dcad3064b258bb807222c31d739c1c917ed309f6: named in the statement; not fetched.
- https://archive.softwareheritage.org/swh:1:rev:73b386e7f6db7a565d2b5eb798c3b06e1d3e0092: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-66018-transrepform1.docx` → `elife-66018-transrepform1.md` beside it: 5,195 characters.
