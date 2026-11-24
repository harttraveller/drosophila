# Sources wanted for the literature review

Made on 2026-11-16. This is the list of what to fetch: articles, preprints, datasets and code. Nothing on it has been reviewed yet. Each was found by a search (PubMed, Consensus, a web search, alphaXiv), and what it is wanted for rests on its abstract or on the page that was opened.

**How it was checked.** Every DOI on this page was looked up at Crossref or DataCite and resolves to the title and first author given here. Links without a DOI (a repository, a laboratory page) were opened by the search that found them.

**How to use it.**

- Each source is one heading with one box, and is on this page once. Tick the box (`[x]`) when the source is in `vault/source/<folder>/`.
- A box marked `[-]` is a source that could not be had (behind a paywall with no open copy, or gone). Its entry says who found that and when, and what stands in for it. It is not to be cited for more than the search saw of it.
- Each entry names a folder (`zhao-2025`). Using that name lets the review find the source again without asking.
- An article: the PDF and its transcription by docling. If it has supplementary tables, those are often the part that is wanted; the entry says so under "Data and code" where the search saw them.
- A dataset or a repository: as it comes. If it is very large, say so and it can be narrowed to the files that are needed. One that belongs to an article is inside that article's entry, under "Also fetch", and goes in the article's folder (`data/` or `repo/`), as in `zhao-2025`.
- **A, B, C**: A answers an open question of the project or supplies a measurement it has none of. B is for the experiment library, or widens an A. C is background. Fetch the A's first; "Start here" below is the part of them that the next work waits on. Those are listed there in full and not again in their section; the section says which they are.
- "open" means the search saw a free full text (the PubMed Central number or the server is given). "unknown" means it did not see one, which is not the same as paywalled.
- "For:" gives the project's question tickets ([[Q023 photoreceptor columns|Q023]]) and the entries of [[limitations]] ([[limitations#^E3|E3]]) that the source bears on.

**Section 2** (whole-brain models, the resting brain, and how such models are validated) was searched in a separate session on the same brief and added later the same day. Its list as that session wrote it is `whole-brain.md` beside this page.

**More detail.** The full notes of each search (the complete author lists, what each abstract said, what was looked for and not found, and what the searches suggest about the open questions) are in `vault/report/literature-sources/`, and for section 2 in `whole-brain.md`.

**Added 2026-11-24:** nineteen sources on the fly's first visual synapse and the lamina's wiring, for [[Q032 where a graded cell rests|Q032]] and [[Q023 photoreceptor columns|Q023]] (Laughlin 1987, Uusitalo 1995a and 1995b, Juusola 1995a, 1995b and 1996, Stuart 2007, Hardie 1989, Zheng 2009, Nikolaev 2009, van Hateren 1990, Freifeld 2013, Rivera-Alba 2011; and, when the user found Laughlin 1987 and Uusitalo 1995a paywalled, six open ones in their place: Weckström 2010, Uusitalo 2000, Rusanen 2016, Mansour 2026, Kashef 2026a and 2026b). They are not in the counts that follow.

**600 sources under 590 headings** (ten datasets and repositories are inside the article they belong to): 254 marked A, 318 B, 28 C. 508 articles, 39 preprints, 26 reviews, 16 datasets, 6 code, 3 databases, 1 page, 1 book. 434 are marked open access.

## Contents

- Start here (41)
- 1. Connectomes, annotations and data resources (66)
- 2. Whole-brain models, the resting brain, and validation (47)
- 3. Neurons and synapses: biophysics, transmitters, modulation, timing (55)
- 4. Sight (99)
- 5. Legs, walking, the nerve cord and the body (76)
- 6. Flight, escape, landing, wings and halteres (69)
- 7. Taste and feeding, smell, the antenna, touch, grooming (76)
- 8. Behaviour, internal states, learning, and data to score against (61)
- Not found: can you find these?

## Start here

The ones the next pieces of work wait on, in the order to fetch them. Each is listed here in full and is not repeated in its section.

### Sight, the first change to the model

#### [x] Zhao 2025

Zhao A et al. Eye structure shapes neuron function in Drosophila motion vision. *Nature* 646(8083):135-142, 2025.

- **Why first:** Where each facet of the eye looks, matched to the columns of the medulla ([[Q023 photoreceptor columns|Q023]]). Its data deposit and code are wanted with it.
- **Link:** [doi:10.1038/s41586-025-09276-5](https://doi.org/10.1038/s41586-025-09276-5) · open (PMC12488493)
- **Data and code:** <https://github.com/reiserlab/eyemap_T4> (code); <https://doi.org/10.25378/janelia.28462100.v1> (recordings of the H2 neuron; found by the user when fetching, 2026-11-16)
- **Also fetch, into the same folder:** **Eye map micro-CT data.** Iyer N et al. uCT and confocal data for drosophila eyemap. *Janelia Research Campus (figshare)*, 2025. [doi:10.25378/janelia.29111339.v1](https://doi.org/10.25378/janelia.29111339.v1)
  - A · dataset · open (CC BY 4.0, per the record)
  - For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]]
- **Folder:** `zhao-2025` · [[Zhao 2025]]
- A · article · from 1.1. The connectomes and their data releases
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[deviations]] section [[deviations#4. Visual input at motion and loom cells|4]], `crates/drosophila-core/src/sim/eye.rs`, [[limitations#^E1|E1]], model

#### [x] Nern 2025

Nern A et al. Connectome-driven neural inventory of a complete visual system. *Nature* 641(8065):1225-1237, 2025.
 d
- **Why first:** The male optic lobe: its column coordinates, and what of the lamina and the outer photoreceptors is missing from the volume.
- **Link:** [doi:10.1038/s41586-025-08746-0](https://doi.org/10.1038/s41586-025-08746-0) · open (PMC12119369)
- **Data and code:** neuPrint dataset `optic-lobe:v1.1`; <https://github.com/reiserlab/male-drosophila-visual-system-connectome-code> (GPL-3.0); cell type explorer <https://reiserlab.github.io/celltype-explorer-drosophila-male-cns/>
- **Folder:** `nern-2025` · [[Nern 2025]]
- A · article · from 1.1. The connectomes and their data releases
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A3|A3]], [[limitations#^A6|A6]], [[limitations#^A7|A7]], [[limitations#^B2|B2]], [[limitations#^B5|B5]], [[limitations#^E3|E3]], model

#### [x] Hoeller 2026

Hoeller J et al. The organization of visual pathways in the Drosophila brain. *Cell* 189(18):5552-5570.e10, 2026.

- **Why first:** Visual pathways traced in the male connectome itself, with a predicted receptive field for each cell type.
- **Link:** [doi:10.1016/j.cell.2026.08.014](https://doi.org/10.1016/j.cell.2026.08.014) · open (CC BY, by the PDF)
- **Data and code:** <https://github.com/reiserlab/visualpathways> (GPL-3.0: analysis code, result tables, the per-cell-type galleries); Tables S1 to S3, Figures S1 to S14 and Data S1 to S6 on the article page
- **Folder:** `hoeller-2026` · [[Hoeller 2026]]
- A · article · from 4.1. Optics and the map of the eye
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[limitations#^E1|E1]] to [[limitations#^E3|E3]], [[limitations#^L3|L3]], model

#### [x] Lappalainen 2024

Lappalainen JK et al. Connectome-constrained networks predict neural activity across the fly visual system. *Nature* 634(8036):1132-1140, 2024.

- **Why first:** A working model of the early visual system with graded neurons and constants fitted per cell type, with code and weights.
- **Link:** [doi:10.1038/s41586-024-07939-3](https://doi.org/10.1038/s41586-024-07939-3) · open (PMC11525180)
- **Data and code:** Supplementary Information and Supplementary Data on the article page (fetched 2026-11-17); the pretrained models are not in the repository but in a Google Drive folder, <https://drive.google.com/drive/folders/15_8gPaVVJV6wGAspwkrdN8r-2NxMY4Kj> (`results_pretrained_models.zip`, `results_umap_and_clustering.zip`; fetched 2026-11-17)
- **Also fetch, into the same folder:** **flyvis.** TuragaLab. flyvis: a connectome-constrained deep mechanistic network model of the fruit fly visual system in PyTorch, with pretrained models. *GitHub repository and PyPI package (flyvis 1.2.0)*. [github.com/TuragaLab/flyvis](https://github.com/TuragaLab/flyvis)
  - B · code · open (GitHub)
  - For: [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[Q009 image motion response|Q009]], [[Q023 photoreceptor columns|Q023]], model
- **Folder:** `lappalainen-2024` · [[Lappalainen 2024]]
- A · article · from 1.3. Synapse counts, physiological strength, error and variability
- For: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^B4|B4]], model, [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^E5|E5]], [[Q009 image motion response|Q009]], [[Q023 photoreceptor columns|Q023]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], [[limitations#^L3|L3]], [[limitations#^L4|L4]]

### The model, its signs and its resting state

#### [ ] Shiu 2024

Shiu PK, Sterne GR, Spiller N, et al. A Drosophila computational brain model reveals sensorimotor processing. *Nature* 634:210-219, 2024.

- **Why first:** The model this project implements. Until 2026-11-20 only its abstract had been read ([[references]]); its neuron model, its constants and what it was checked against are the first claims the model's footing needs.
- **Link:** [doi:10.1038/s41586-024-07763-9](https://doi.org/10.1038/s41586-024-07763-9) · open (PMID 39358519)
- **Still wanted (2026-11-20, after an unattended fetch):** https://edmond.mpdl.mpg.de/dataset.xhtml?persistentId=doi:10.17617/3.CZODIW: Dataverse (edmond.mpg.de): 9 of 10 files in `data/dataverse-3.czodiw/`; failed: results.zip.
- **Folder:** `shiu-2024` · [[Shiu 2024]]
- A · article
- For: [[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]], [[Q031 where glutamate excites|Q031]], [[Q030 the tick|Q030]]

#### [x] Berg 2026

Berg S et al. Sexual dimorphism in the complete Drosophila male central nervous system connectome. *Cell* 189(18):5504-5526.e15, 2026.

- **Why first:** The article that describes the MaleCNS connectome. The project has never read it. With it: the same authors' supplementary tables, as a current copy.
- **Link:** [doi:10.1016/j.cell.2026.08.015](https://doi.org/10.1016/j.cell.2026.08.015) · open (CC BY, by the PDF; not in PMC, and the journal's site needs a browser)
- **Data and code:** <https://male-cns.janelia.org/> (landing page); the release bucket `gs://flyem-male-cns`, read at <https://storage.googleapis.com/flyem-male-cns/> (the v1.0 flat connectome, 31 GB, and smaller tables fetched; what was left is in the folder's README); <https://github.com/funkelab/synister_malecns> (transmitter training and inference code, as given in the preprint)
- **Also fetch, into the same folder:** **2025malecns repository.** flyconnectome. Supplemental data for Berg et al. (2025). *GitHub*, 2025-2026. [github.com/flyconnectome/2025malecns](https://github.com/flyconnectome/2025malecns)
  - A · dataset · open (the page states no licence)
  - For: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^L3|L3]]
- **Folder:** `berg-2026` · [[Berg 2026]]
- A · article · from 1.1. The connectomes and their data releases
- For: [[limitations#^A1|A1]], [[limitations#^A2|A2]], [[limitations#^A3|A3]], [[limitations#^A5|A5]], [[limitations#^A6|A6]], [[limitations#^B4|B4]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[Q023 photoreceptor columns|Q023]], [[Q029 which animal is the body|Q029]], [[references]], [[limitations#^L6|L6]], and the open item in [[references]]

#### [x] Transmitter ground truth

funkelab / flyconnectome (the page gives no author list). drosophila_neurotransmitters: neurotransmitter ground truth. *GitHub* (the address given in Berg et al.; it now resolves to `flyconnectome/drosophila_neurotransmitters`).

- **Why first:** Transmitters found by experiment, by cell type, matched to MaleCNS: for the 3,177 neurons with no prediction.
- **Link:** [github.com/funkelab/drosophila_neurotransmitters](https://github.com/funkelab/drosophila_neurotransmitters) · open (CC-BY-4.0, per the page)
- **Folder:** `transmitter-ground-truth` · [[Transmitter ground truth]]
- A · dataset · from 1.2. Neurotransmitter prediction and its correction
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], plan phase 10

#### [x] Eckstein 2024

Eckstein N et al. Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. *Cell* 187(10):2574-2594.e23, 2024.

- **Why first:** The method every sign in the model rests on, and how often it is right.
- **Link:** [doi:10.1016/j.cell.2024.03.016](https://doi.org/10.1016/j.cell.2024.03.016) · open (PMC11106717; CC BY; the full text as XML is at Europe PMC and was fetched 2026-11-17; the PDF needs a browser)
- **Data and code:** <https://doi.org/10.5281/zenodo.10593546> (CC BY 4.0: synapse-level predictions for FAFB-FlyWire, hemibrain and MANC; `supplemental_data_1.csv`, the ground truth by cell type with the literature source; `supplemental_data_7.csv`, predictions against known transmitters by cell type; the `synister` code)
- **Folder:** `eckstein-2024` · [[Eckstein 2024]]
- A · article · from 1.2. Neurotransmitter prediction and its correction
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[Q012 lln1 bc sign|Q012]], [[Q014 cause of runaway|Q014]]

#### [x] Liu 2022

Liu TX et al. Connectomic features underlying diverse synaptic connection strengths and subcellular computation. *Current Biology* 32(3):559-569.e5, 2022.

- **Why first:** A measured connection strength set beside its synapse count.
- **Link:** [doi:10.1016/j.cub.2021.11.056](https://doi.org/10.1016/j.cub.2021.11.056) · needs a browser (PMC8825683 is the authors' manuscript, not under an open licence: no XML from Europe PMC, and the PDF is refused to a plain fetch)
- **Data and code:** Data S1 to S4 and Table S2 on the article page; <https://github.com/txzliu/connectome_to_function> (MIT: the NEURON models); Zenodo <https://doi.org/10.5281/zenodo.5716323>, <https://doi.org/10.5281/zenodo.5716321>, <https://doi.org/10.5281/zenodo.5711439> (all fetched 2026-11-17)
- **Folder:** `liu-2022` · [[Liu 2022]]
- A · article · from 1.3. Synapse counts, physiological strength, error and variability
- For: [[limitations#^B3|B3]], [[limitations#^B4|B4]], model

#### [x] Scheffer 2025

Scheffer LK. Synapse Detection Efficiency in EM Drosophila Connectomics. *bioRxiv*, 2025.

- **Why first:** Synapse counts differ between imaging methods, which bears on carrying one weight per contact from one connectome to another.
- **Link:** [doi:10.1101/2025.10.16.682869](https://doi.org/10.1101/2025.10.16.682869) · open (bioRxiv)
- **Folder:** `scheffer-2025` · [[Scheffer 2025]]
- A · preprint · from 1.3. Synapse counts, physiological strength, error and variability
- For: [[limitations#^B4|B4]], [[limitations#^A1|A1]]

#### [x] Li 2026

Li Q et al. Connectome-constrained modeling identifies neurons and synapses that sustain spontaneous activity in Drosophila. *bioRxiv*, 2026.

- **Why first:** A whole-brain model fitted to recorded spontaneous activity ([[Q016 resting state|Q016]], [[Q014 cause of runaway|Q014]]).
- **Link:** [doi:10.64898/2026.08.21.745055](https://doi.org/10.64898/2026.08.21.745055) · open (bioRxiv)
- **Data and code:** none of its own yet ("upon acceptance"); built on <https://github.com/chaobrain/brainx> (Apache-2.0, cloned 2026-11-17); fitted to the recordings of [[Turner 2021]] (figshare, fetched into `turner-2021`). Supplementary Figs. 1 to 13, Tables 1 to 3 and Notes 1 to 4 are on the preprint's page
- **Folder:** `li-2026` · [[Li 2026]]
- A · preprint · from section 2: Whole-brain and whole-nervous-system models built on the adult fly connectomes
- For: [[Q016 resting state|Q016]], [[Q014 cause of runaway|Q014]], [[limitations#^B8|B8]], [[limitations#^C4|C4]], model, [[limitations#^C1|C1]], [[limitations#^B7|B7]]

#### [x] An 2026

Donggyu An. How sparse can a fly-brain model be? Connection strength, wiring placement, network state and task jointly determine function-preserving compression of the Drosophila connectome. *bioRxiv*, 2026.

- **Why first:** The published model run in "silent and spontaneously active network states": how a spontaneously active state of that very model was made ([[Q016 resting state|Q016]]).
- **Link:** [doi:10.64898/2026.09.19.752860](https://doi.org/10.64898/2026.09.19.752860) · open (bioRxiv; the DOI found through Europe PMC by the title, 2026-11-17)
- **Data and code:** <https://github.com/aikian/flylite> (MIT: the code and its result tables)
- **Folder:** `an-2026` · [[An 2026]]
- A · preprint · from section 2: Whole-brain and whole-nervous-system models built on the adult fly connectomes
- For: [[Q016 resting state|Q016]], [[Q014 cause of runaway|Q014]], [[limitations#^L3|L3]], [[limitations#^C3|C3]], model, experiment library

#### [x] Pospisil 2024

Pospisil DA, Aragon MJ, Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Costa M, Eichler K, et al. The fly connectome reveals a path to the effectome. *Nature*, 2024.

- **Why first:** A linear model of the whole brain learned from perturbations, with the connectome as a prior: a cheap predictor of which loops dominate ([[Q014 cause of runaway|Q014]]).
- **Link:** [doi:10.1038/s41586-024-07982-0](https://doi.org/10.1038/s41586-024-07982-0) · open (PMC11446844)
- **Data and code:** <https://github.com/dp4846/conn2eff> (code; no licence stated); Supplementary Information on the article page (fetched 2026-11-17)
- **Folder:** `pospisil-2024` · [[Pospisil 2024]]
- A · article · from section 2: Whole-brain and whole-nervous-system models built on the adult fly connectomes
- For: [[Q014 cause of runaway|Q014]], [[limitations#^B7|B7]], [[limitations#^L3|L3]], model

#### [x] Beiran 2025

Beiran M, Litwin-Kumar A. Prediction of neural activity in connectome-constrained recurrent networks. *Nat Neurosci*, 2025.

- **Why first:** When a connectome constrains dynamics, and which neurons would have to be recorded to remove what it leaves open.
- **Link:** [doi:10.1038/s41593-025-02080-4](https://doi.org/10.1038/s41593-025-02080-4) · subscribers only at the journal; the authors' manuscript is free at PMC12648571, in a browser
- **Data and code:** <https://doi.org/10.5281/zenodo.16618353> (CC BY 4.0: data and figure code, 238 MB); <https://github.com/emebeiran/connconstr>
- **Folder:** `beiran-2025` · [[Beiran 2025]]
- A · article · from section 2: How such models are validated, and what a connectome does not fix
- For: [[limitations#^L4|L4]], [[limitations#^B1|B1]], [[Q016 resting state|Q016]], model

#### [x] Brunton 2026

Brunton BW et al. The digital sphinx: Can a worm brain control a fly body?. *bioRxiv*, 2026.

- **Why first:** A worm's connectome made to walk a fly's body: what does and does not count as validation, and the controls that implies.
- **Link:** [doi:10.64898/2026.03.20.713233](https://doi.org/10.64898/2026.03.20.713233) · open (bioRxiv; PMC13041780)
- **Data and code:** <https://github.com/Brunton-Lab/DigitalSphinx2026> (GPL-3.0: code, results, pretrained weights)
- **Folder:** `brunton-2026` · [[Brunton 2026]]
- A · preprint · from section 2: How such models are validated, and what a connectome does not fix
- For: [[limitations#^L4|L4]], [[limitations#^L5|L5]], model, plan rule on engineered behaviour

#### [x] Aimon 2023

Aimon S et al. Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Elife*, 2023.

- **Why first:** Its data: activity by brain region in resting, walking and forced-walking flies (963 MB).
- **Link:** [doi:10.7554/elife.85202](https://doi.org/10.7554/eLife.85202) · open (PMC10168698)
- **Data and code:** <https://github.com/sophie63/Aimon2022> (code and small processed tables); <https://github.com/sophie63/FlyLFM> (the imaging pipeline, BSD-2-Clause); both cloned 2026-11-17. Dryad gives its files to a browser and not to a plain fetch, so the user fetched the record; it is in the folder (2026-11-17)
- **Also fetch, into the same folder:** **[[Aimon 2023]] data.** Authors as for [[Aimon 2023]] (the tool gave none). Data from: Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Dryad*, 2023 (962.63 MB). [doi:10.5061/dryad.3bk3j9kpb](https://doi.org/10.5061/dryad.3bk3j9kpb)
  - A · dataset · open (Dryad)
  - For: [[Q016 resting state|Q016]], [[limitations#^D1|D1]]
- **Folder:** `aimon-2023` · [[Aimon 2023]]
- A · article · from section 2: The resting and behaving brain: brain-wide recordings
- For: [[Q016 resting state|Q016]], [[limitations#^D1|D1]], [[limitations#^C6|C6]], [[limitations#^C4|C4]]

#### [x] Brezovec 2024

Brezovec BE et al. Mapping the neural dynamics of locomotion across the Drosophila brain. *Curr Biol*, 2024.

- **Why first:** Its data: whole-brain imaging with each fly's walking, the largest open recording found (609.6 GB: say before fetching and it can be narrowed).
- **Link:** [doi:10.1016/j.cub.2023.12.063](https://doi.org/10.1016/j.cub.2023.12.063) · open (PMC13747254)
- **Also fetch, into the same folder:** **DANDI 000727.** Brezovec L et al. Mapping the Neural Dynamics of Locomotion across the Drosophila Brain. *DANDI Archive*, dandiset 000727, 2024 (18 files, 609.6 GB, CC-BY-4.0). [doi:10.48324/dandi.000727/0.240106.0043](https://doi.org/10.48324/dandi.000727/0.240106.0043)
  - A · dataset · open (DANDI)
  - For: [[Q016 resting state|Q016]], [[limitations#^D1|D1]]
- **Data and code:** <https://doi.org/10.48324/dandi.000727/0.240106.0043> (DANDI, CC BY 4.0, 609.6 GB; taken in part on 2026-11-17: for each of the nine flies the processed functional recording and the behaviour, 154 GB together); <https://github.com/bellabrez/brezovec_topography> (code)
- **Folder:** `brezovec-2024` · [[Brezovec 2024]]
- A · article · from section 2: The resting and behaving brain: brain-wide recordings
- For: [[Q016 resting state|Q016]], [[Q006 steering bias|Q006]], [[limitations#^D1|D1]], [[limitations#^C4|C4]], [[limitations#^C6|C6]]

#### [x] Shiu model code

philshiu (GitHub account; the code of Shiu et al. 2024). Drosophila_brain_model: activate and silence neurons in a computational model based on the fruit fly connectome (the notebook figures.ipynb holds the calculations; the raw output, several GB, is in an online archive the README links). *GitHub repository*.

- **Why first:** The published model's own code and notebook, for the source of the Giant Fiber figure ([[Q018 giant fiber 130 hz|Q018]]) and every constant.
- **Link:** [github.com/philshiu/Drosophila_brain_model](https://github.com/philshiu/Drosophila_brain_model) · open (GitHub)
- **Data and code:** the raw output of the paper's simulations, <https://doi.org/10.17617/3.CZODIW> (Edmond, MIT, `results.zip` 4.5 GB; fetched 2026-11-17)
- **Folder:** `shiu-model-code` · [[Shiu model code]]
- A · code · from section 2: Whole-brain and whole-nervous-system models built on the adult fly connectomes
- For: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^L3|L3]], [[limitations#^B4|B4]]

#### [x] Seki 2010

Seki Y et al. Physiological and morphological characterization of local interneurons in the Drosophila antennal lobe. *Journal of neurophysiology*, 2010.

- **Why first:** Which antennal lobe local neurons are GABAergic ([[Q012 lln1 bc sign|Q012]]).
- **Link:** [doi:10.1152/jn.00249.2010](https://doi.org/10.1152/jn.00249.2010) · unknown (no PMC id)
- **Data and code:** none deposited; Supplemental Figs. 1 to 4 (one PDF on the article page) are in the folder
- **Folder:** `seki-2010` · [[Seki 2010]]
- A · article · from section 3: The antennal lobe's local neurons (ticket [[Q012 lln1 bc sign|Q012]])
- For: [[Q012 lln1 bc sign|Q012]], [[limitations#^C2|C2]], [[limitations#^B1|B1]]

#### [x] Yaksi 2010

Yaksi E, Wilson RI. Electrical coupling between olfactory glomeruli. *Neuron* 67(6):1034-1047, 2010.

- **Why first:** Excitatory local neurons that act through electrical synapses ([[Q012 lln1 bc sign|Q012]]).
- **Link:** [doi:10.1016/j.neuron.2010.08.041](https://doi.org/10.1016/j.neuron.2010.08.041) · open (PMC2954501)
- **Data and code:** none deposited; the supplemental figures (S1 to S5) are in the folder, in the version the erratum corrected
- **Folder:** `yaksi-2010` · [[Yaksi 2010]]
- A · article · from 1.5. Gap junctions and electrical synapses
- For: [[limitations#^B6|B6]], [[references]] (smell), [[Q012 lln1 bc sign|Q012]], [[limitations#^C2|C2]], [[limitations#^B7|B7]]

### The legs, before any motor neuron is connected

#### [x] Azevedo 2024

Azevedo A et al. Connectomic reconstruction of a female Drosophila ventral nerve cord. *Nature* 631(8020):360-368, 2024.

- **Why first:** A leg motor neuron atlas with muscle targets, in the female nerve cord ([[Q028 leg motor neurons|Q028]]). Its supplementary table is the thing wanted.
- **Link:** [doi:10.1038/s41586-024-07389-x](https://doi.org/10.1038/s41586-024-07389-x) · open (PMC11348827)
- **Data and code:** <https://github.com/htem/FANC_auto_recon> (the `fanc` package, GPL-3.0; the page says the latest reconstruction is restricted to authorised members of the FANC community, through CAVE); <https://github.com/EllenLesser/Azevedo_Lesser_Phelps_Mark_2023> (the scene files the supplementary tables link to, one per muscle, and the paper's tables and scripts; found through those links, 2026-11-17); the Supplementary Information (Supplementary Tables 1 and 2 and the methods of the motor neuron atlas) is in the folder; the article in the folder is the authors' manuscript from PMC (fetched by the user, 2026-11-17)
- **Folder:** `azevedo-2024` · [[Azevedo 2024]]
- A · article · from 1.1. The connectomes and their data releases
- For: [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], [[limitations#^A1|A1]], [[limitations#^H5|H5]], body, [[limitations#^F7|F7]], [[limitations#^F8|F8]], finding 29

#### [x] Cheong 2026

Cheong HSJ, Eichler K, Stürner T, Asinof SK, Champion AS, Marin EC, Oram TB, Sumathipala M, et al. (16 authors; last: FlyEM Project Team, Jefferis GSXE, Card GM). Organization of circuits linking descending input to motor output in the Drosophila Male Adult Nerve Cord connectome. *eLife* 13, 2026.

- **Why first:** The male nerve cord's motor neurons.
- **Link:** [doi:10.7554/elife.96084](https://doi.org/10.7554/eLife.96084) · open (PMC13384506)
- **Data and code:** <https://github.com/gmcard/Cheong_et_al_2024_eLife> (CC-BY-4.0); Supplementary files 1 to 8 on the article page (fetched 2026-11-17; file 3 is the motor neurons with their light-level matches)
- **Folder:** `cheong-2026` · [[Cheong 2026]]
- A · article · from 1.1. The connectomes and their data releases
- For: [[limitations#^A5|A5]], [[limitations#^A9|A9]], [[Q013 flight turn neurons|Q013]], [[Q028 leg motor neurons|Q028]], [[Q011 walking pathways coupled|Q011]], [[Q024 wing power|Q024]], [[Q008 escape direction|Q008]], [[limitations#^F4|F4]] to [[limitations#^F8|F8]]

#### [x] Stürner 2025

Stürner T et al. Comparative connectomics of Drosophila descending and ascending neurons. *Nature* 643(8070):158-172, 2025.

- **Why first:** Descending neurons matched across three datasets, to carry published names to MaleCNS ([[Q001 find foxglove|Q001]], [[Q019 sapkal name correspondence|Q019]]).
- **Link:** [doi:10.1038/s41586-025-08925-z](https://doi.org/10.1038/s41586-025-08925-z) · open (PMC12222017)
- **Data and code:** <https://github.com/flyconnectome/2023neckconnective> (15 tab-separated supplemental files: DNs and ANs of FAFB, FANC and MANC, the identification of DNs against driver-line images, MANC to FANC matching, dimorphic DNs and ANs; no licence stated); the journal's Supplementary Files 1 to 16 (fetched 2026-11-17)
- **Folder:** `sturner-2025` · [[Sturner 2025]]
- A · article · from 1.4. Matching cell types across datasets, names, and driver lines
- For: [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], [[Q013 flight turn neurons|Q013]], [[Q019 sapkal name correspondence|Q019]]

#### [x] Sapkal 2024, Supplementary Table 3

Sapkal N, Mancini N, Kumar DS, et al. Supplementary Table 3 of "Neural circuit mechanisms underlying context-specific halting in Drosophila": connectome identities (FlyWire, FANC and MANC IDs, cell types, names). *Nature* (supplement), 2024.

- **Why first:** The identifiers of the halting and walking neurons ([[Q001 find foxglove|Q001]], [[Q019 sapkal name correspondence|Q019]]).
- **Link:** [pmc.ncbi.nlm.nih.gov/articles/PMC11446846/](https://pmc.ncbi.nlm.nih.gov/articles/PMC11446846/) · open (PMC11446846; the file is listed there as `41586_2024_7854_MOESM4_ESM.xlsx`, 25 KB)
- **Data and code:** <https://doi.org/10.17617/3.OIX8RZ> (the article's figure data, Edmond, CC0); <https://github.com/bidaye-lab/Sapkal_et_al_2024> (code; not opened). In the folder (2026-11-17): the table, the article, Supplementary Tables 1 and 2, the source data, the repository, and of the Edmond record (211 GB) the archive of the connectome-model simulations (5.7 GB)
- **Folder:** `sapkal-2024-supplementary-table-3` · [[Sapkal 2024 Supplementary Table 3]]
- A · dataset · from 1.4. Matching cell types across datasets, names, and driver lines
- For: [[Q019 sapkal name correspondence|Q019]], [[Q001 find foxglove|Q001]], [[limitations#^A5|A5]]

#### [x] Pugliese 2026

Pugliese SM et al. Connectome simulations identify a central pattern generator for fly walking. *Nature*, 2026.

- **Why first:** Leg rhythm simulated from the nerve cord connectome.
- **Link:** [doi:10.1038/s41586-026-11195-y](https://doi.org/10.1038/s41586-026-11195-y) · unknown
- **Data and code:** preprint with the same content, open: https://doi.org/10.1101/2025.09.12.675944 (PMC13142387); <https://github.com/smpuglie/Pugliese_cpg_2025> (now `smpuglie/Pugliese_2026`; code and results of the simulations); the journal's Supplementary Information is in the folder; the text in the folder is the preprint's version 2 (PMC), whose abstract is the journal's but for two words; the journal's typeset article is for subscribers and is not in the folder (2026-11-17)
- **Folder:** `pugliese-2026` · [[Pugliese 2026]]
- A · article · from section 2: Whole-brain and whole-nervous-system models built on the adult fly connectomes
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^G1|G1]], [[limitations#^H1|H1]], [[limitations#^D1|D1]], model, experiment library, [[limitations#^B2|B2]], [[Q011 walking pathways coupled|Q011]]

#### [x] Guan 2026

Guan I et al. How much of fly walking is written in the wiring? *arXiv* 2609.38665, 2026.

- **Why first:** What in such a simulation is specific to the real wiring and what a rewired network also gives.
- **Link:** [arxiv.org/abs/2609.38665](https://arxiv.org/abs/2609.38665) · open (arXiv)
- **Data and code:** none out yet (to be deposited "upon publication"); the authors' TeX source from arXiv is in the folder
- **Folder:** `guan-2026` · [[Guan 2026]]
- A · preprint · from 5.7. Whole-body models and embodied simulation
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^L5|L5]], model

#### [x] Minnick 2026

Minnick JR et al. Sensorimotor behaviour from an untrained brain-and-nerve-cord connectome. *arXiv*, 2026.

- **Why first:** An untuned spiking connectome whose motor neurons move the legs of a body: the nearest work to this project that was found.
- **Link:** [arxiv.org/abs/2610.33881](https://arxiv.org/abs/2610.33881) · open (arXiv; PMC13738919)
- **Data and code:** none named in the paper; the authors' TeX source from arXiv is in the folder
- **Folder:** `minnick-2026` · [[Minnick 2026]]
- A · preprint · from section 2: Whole-brain and whole-nervous-system models built on the adult fly connectomes
- For: [[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]], [[Q028 leg motor neurons|Q028]], [[limitations#^C1|C1]], [[limitations#^H1|H1]], [[limitations#^L5|L5]], model, experiment library

#### [x] Özdil 2025

Özdil PG et al. Musculoskeletal simulation of limb movement biomechanics in Drosophila melanogaster. *arXiv* 2509.06426, 2025 (a search result lists it at ICLR 2026).

- **Why first:** A leg model with muscles built from X-ray scans.
- **Link:** [arxiv.org/abs/2509.06426](https://arxiv.org/abs/2509.06426) · open (arXiv)
- **Data and code:** none named in the paper; the authors' TeX source from arXiv is in the folder
- **Folder:** `ozdil-2025` · [[Ozdil 2025]]
- A · preprint · from 5.1. Leg muscles and motor neurons
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H4|H4]], [[limitations#^H5|H5]], body

#### [x] Vaxenburg 2025

Vaxenburg R et al. Whole-body physics simulation of fruit fly locomotion. *Nature* 643(8074):1312-1320, 2025.

- **Why first:** The full text of the body model's article: which animal the body is ([[Q029 which animal is the body|Q029]]).
- **Link:** [doi:10.1038/s41586-025-09029-4](https://doi.org/10.1038/s41586-025-09029-4) · open (PMC12310536)
- **Data and code:** <https://github.com/TuragaLab/flybody> (page opened: Apache-2.0; the front page gives no data deposit and does not state the sex); the model's datasets, <https://doi.org/10.25378/janelia.25309105> (Janelia's figshare, GPL 3.0+, 4.3 GB: the confocal stack the body was built from, the walking and flight reference data, trained policies; named in a footnote of the Supplementary Information; fetched 2026-11-17)
- **Folder:** `vaxenburg-2025` · [[Vaxenburg 2025]]
- A · article · from 5.7. Whole-body models and embodied simulation
- For: [[Q029 which animal is the body|Q029]], [[Q021 body constants|Q021]], [[limitations#^A2|A2]], [[limitations#^H7|H7]], [[limitations#^H9|H9]], [[limitations#^I3|I3]]
- Cited by the project as [[Vaxenburg 2025|Vaxenburg et al. 2025]], on less than its full text

#### [x] Karashchuk 2025

Karashchuk L et al. Sensorimotor delays constrain robust locomotion in a 3D kinematic model of fly walking. *eLife*, 2025.

- **Why first:** The delays from sense to muscle that walking tolerates ([[Q030 the tick|Q030]]).
- **Link:** [doi:10.7554/elife.99005](https://doi.org/10.7554/eLife.99005) · open (PMC12081000)
- **Data and code:** <https://github.com/lambdaloop/layered-walking> (code; no data: a computational study)
- **Folder:** `karashchuk-2025` · [[Karashchuk 2025]]
- A · article · from section 3: Synaptic physiology, electrical synapses, and delays
- For: [[Q030 the tick|Q030]], [[Q028 leg motor neurons|Q028]], [[limitations#^K1|K1]], body, [[Q028 leg motor neurons|Q028]] ([[limitations#^H3|H3]])

#### [-] Strauss 1990

Strauss R, Heisenberg M. Coordination of legs during straight walking and turning in Drosophila melanogaster. *J Comp Physiol A* 167(3):403-12, 1990.

- **Why first:** [[step length|Step length]], step frequency and [[swing duration]] against [[walking speed]], for the gait stand-in ([[Q021 body constants|Q021]]).
- **Link:** [doi:10.1007/bf00192575](https://doi.org/10.1007/BF00192575) · unknown; no PMC id in PubMed
- **Not obtainable** (the user, 2026-11-17): behind the publisher's paywall, and no open copy was found. [[Mendes 2013]] and [[DeAngelis 2019]] (section 5.3) were fetched in its place for the same measurements.
- **Folder:** `strauss-1990` · [[Strauss 1990]]
- A · article · from 5.3. Walking behaviour, quantified
- For: [[Q021 body constants|Q021]], [[limitations#^G1|G1]], [[limitations#^G4|G4]], [[limitations#^G7|G7]]

### Escape and flight

#### [x] von Reyn 2014

von Reyn CR et al. A spike-timing mechanism for action selection. *Nat Neurosci*, 2014.

- **Why first:** The two take-off pathways and which acts first (finding 29, [[Q018 giant fiber 130 hz|Q018]]).
- **Link:** [doi:10.1038/nn.3741](https://doi.org/10.1038/nn.3741) · unknown
- **Data and code:** none deposited; the journal's Supplementary Information and the article (fetched by the user) are in the folder (2026-11-17)
- **Folder:** `von-reyn-2014` · [[von Reyn 2014]]
- A · article · from section 2: Timing inside the nervous system (for the table of delays)
- For: [[limitations#^F6|F6]], [[Q018 giant fiber 130 hz|Q018]], [[Q015 currents in step|Q015]], [[Q008 escape direction|Q008]], experiment library, [[Q030 the tick|Q030]], [[limitations#^B1|B1]], findings 29, finding 29, [[limitations#^K1|K1]], [[limitations#^K2|K2]]
- Cited by the project as [[von Reyn 2014|von Reyn et al. 2014]], on less than its full text

#### [x] Peek 2018

Martin Y. Peek. Control of Escape Behavior by Descending Neurons in Drosophila Melanogaster. Doctoral thesis, University of Chicago, 2018.

- **Why first:** Which descending neurons give a forward and which a backward take-off ([[Q008 escape direction|Q008]]).
- **Link:** [knowledge.uchicago.edu/record/1415](http://knowledge.uchicago.edu/record/1415) · unknown
- **Data and code:** the thesis PDF is served by the university's repository (fetched 2026-11-17); the FlyPEZ designs and software are in a Dropbox folder named in the thesis (not fetched)
- **Folder:** `peek-2018` · [[Peek 2018]]
- A · book · from 6.2. Flight initiation and escape
- For: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], [[limitations#^F6|F6]]

#### [x] Namiki 2022

Namiki S et al. A population of descending neurons that regulates the flight motor of Drosophila. *Current biology : CB* 32:1189-1196.e6, 2022. PMID 35090590.

- **Why first:** The descending neurons that set wingbeat amplitude ([[Q024 wing power|Q024]]).
- **Link:** [doi:10.1016/j.cub.2022.01.008](https://doi.org/10.1016/j.cub.2022.01.008) · open (PMC9206711)
- **Data and code:** <https://doi.org/10.17632/7g984jm2zc.1> (Mendeley Data, CC BY 4.0: all data and analysis code; fetched by the user, in the folder). The text from PMC's XML and the journal's PDF are in the folder (2026-11-17); the supplemental file (Figures S1 to S4, Table S1) was fetched by the user and is in the folder
- **Folder:** `namiki-2022` · [[Namiki 2022]]
- A · article · from 6.5. Steering in flight
- For: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], [[limitations#^F4|F4]]

#### [x] Iyengar 2014

Iyengar A, Wu CF. Flight and seizure motor patterns in Drosophila mutants: simultaneous acoustic and electrophysiological recordings of wing beats and flight muscle activity. *Journal of neurogenetics* 28:316-28, 2014. PMID 25159538.

- **Why first:** Firing of the power muscles in flight ([[Q024 wing power|Q024]]).
- **Link:** [doi:10.3109/01677063.2014.957827](https://doi.org/10.3109/01677063.2014.957827) · open (PMC5555410)
- **Data and code:** none seen; the authors' manuscript from PMC is in the folder (fetched by the user, 2026-11-17); so is the supplementary material from its PMC page
- **Folder:** `iyengar-2014` · [[Iyengar 2014]]
- A · article · from 6.1. The wing motor system: power muscles, steering muscles, the hinge, and the nerve cord circuits
- For: [[Q024 wing power|Q024]], [[limitations#^C5|C5]], finding 13

#### [x] Kuo 2026

Kuo TW et al. Sticking the landing: leg mechanosensory feedback coordinates the transition from flight to landing. *bioRxiv*, 2026.

- **Why first:** Leg contact and the end of flight ([[Q002 leg contact and flight|Q002]]).
- **Link:** [doi:10.64898/2026.09.14.751322](https://doi.org/10.64898/2026.09.14.751322) · open (PMC13596260; bioRxiv)
- **Data and code:** <https://github.com/agrawallab3-hue/Kuo_landing_2026> (notebooks and data of the figures; no licence); figures, four videos and the supplementary text from Europe PMC's bundle (fetched 2026-11-17)
- **Folder:** `kuo-2026` · [[Kuo 2026]]
- A · preprint · from 5.5. Nerve cord circuits for walking
- For: [[Q002 leg contact and flight|Q002]], [[Q003 loss of contact starts flight|Q003]], [[Q020 alarm and landing|Q020]], [[limitations#^E6|E6]], [[references]]

### Taste and the antenna

#### [x] Jaeger 2018

Jaeger AH et al. A complex peripheral code for salt taste in [Drosophila]. *eLife*, 2018.

- **Why first:** What the high-salt cells are and what they do ([[Q004 high salt cells drive feeding|Q004]]).
- **Link:** [doi:10.7554/elife.37167](https://doi.org/10.7554/eLife.37167) · open (PMC6181562)
- **Data and code:** the source data of Figures 2 to 6 on the article page (fetched 2026-11-17)
- **Folder:** `jaeger-2018` · [[Jaeger 2018]]
- A · article · from section 7: Taste receptor neurons: classes, tuning, molecular identity
- For: [[Q004 high salt cells drive feeding|Q004]], [[limitations#^A4|A4]], [[limitations#^B5|B5]], [[limitations#^D2|D2]]

#### [x] Lin 2014

Lin S et al. Neural correlates of water reward in thirsty Drosophila. *Nature neuroscience*, 2014.

- **Why first:** Thirst and the response to water ([[Q017 water does nothing|Q017]]).
- **Link:** [doi:10.1038/nn.3827](https://doi.org/10.1038/nn.3827) · open (PMC4213141)
- **Data and code:** none deposited; Supplementary Figures 1 to 9 and Supplementary Table 1 are in the folder (2026-11-17)
- **Folder:** `lin-2014` · [[Lin 2014]]
- A · article · from section 7: Feeding circuits and motor programme
- For: [[Q017 water does nothing|Q017]], [[limitations#^D2|D2]]

#### [x] Hampel 2020

Hampel S et al. Distinct subpopulations of mechanosensory chordotonal organ neurons elicit grooming of the fruit fly antennae. *eLife*, 2020.

- **Why first:** What activating each part of Johnston's organ does ([[Q007 antennal mechanosensory subtypes|Q007]]).
- **Link:** [doi:10.7554/elife.59976](https://doi.org/10.7554/eLife.59976) · open (PMC7652415)
- **Data and code:** Supplementary files 1 and 2 on the article page (the traced Johnston's organ neurons and their all-to-all connectivity; fetched 2026-11-17)
- **Folder:** `hampel-2020` · [[Hampel 2020]]
- A · article · from section 7: Johnston's organ and the antenna's mechanics: sound, wind, gravity
- For: [[Q007 antennal mechanosensory subtypes|Q007]], findings 5, experiment library

### What a real fly does, to score against

#### [x] McKenzie-Smith 2025

McKenzie-Smith GC et al. Capturing continuous, long timescale behavioral changes in Drosophila melanogaster postural data. *PLoS Comput Biol*, 2025.

- **Why first:** 47 flies tracked for up to seven days each: a time budget for a fly left alone. The data deposit is the thing wanted.
- **Link:** [doi:10.1371/journal.pcbi.1012753](https://doi.org/10.1371/journal.pcbi.1012753) · open (PMC11813078)
- **Data and code:** https://doi.org/10.34770/1sab-8845 (one HDF5 file per fly: tracked body parts, behaviour labels, temperature, humidity, lights on and off; cropped videos); code https://github.com/shaevitz-lab/long-timescale-analysis; the article, its supplementary files and the code are in the folder (2026-11-17); of the data deposit, which is handed out file by file through Globus, the user fetched 18 flies of 47 (57 GB, 2,170 hours of labelled behaviour) and stopped there
- **Folder:** `mckenzie-smith-2025` · [[McKenzie-Smith 2025]]
- A · article · from section 8: Spontaneous behaviour of a fly left alone: time budget, bouts, behaviour maps, datasets
- For: [[Q016 resting state|Q016]], [[limitations#^D1|D1]], [[limitations#^D2|D2]], [[limitations#^C4|C4]], finding 33, experiment library, plan phase 12 (empty arena)

#### [x] Robie 2017

Robie AA, Hirokawa J, Edwards AW, Umayam LA, Lee A, Phillips ML, Card GM, Korff W, Rubin GM, Simpson JH, et al. Mapping the Neural Substrates of Behavior. *Cell*, 2017.

- **Why first:** The large activation screen with automated behaviour scores.
- **Link:** [doi:10.1016/j.cell.2017.06.032](https://doi.org/10.1016/j.cell.2017.06.032) · unknown
- **Also fetch, into the same folder:** **BABAM and Fly Bowl data.** Branson lab, Janelia. The Browsable Atlas of Behavior-Anatomy Maps (BABAM): user guide, code and data of the Fly Bowl thermogenetic activation screen. *Web page and repository*, year not given. [kristinbranson.github.io/BABAM](https://kristinbranson.github.io/BABAM)
  - A · dataset · open
  - For: experiment library
  - Data and code: http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/BehaviorData.mat ; http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/SupervoxelClusteringData.mat ; http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/AverageAnatomyData.zip ; code https://github.com/kristinbranson/BABAM ; list of statistics https://research.janelia.org/bransonlab/FlyBowl/BehaviorResults/behaviorlist.html
- **Data and code:** the two `.mat` files, the anatomy archive (26 GB) and the repository are in the folder (2026-11-17), and so are the article, Tables S1 to S7 and Data S1 to S3, fetched by the user
- **Folder:** `robie-2017` · [[Robie 2017]]
- A · article · from section 2: How such models are validated, and what a connectome does not fix
- For: experiment library, [[limitations#^L4|L4]], [[limitations#^L3|L3]]

#### [x] Dallmann 2026

Dallmann CJ et al. A dedicated brain circuit controls forward walking in Drosophila. *bioRxiv*, 2026.

- **Why first:** Central brain neurons that start walking (limitation [[limitations#^D1|D1]]).
- **Link:** [doi:10.64898/2026.01.04.697356](https://doi.org/10.64898/2026.01.04.697356) · open (bioRxiv)
- **Data and code:** <https://github.com/chrisjdallmann/roadrunner> (code of the figures); three supplementary tables on the preprint's page, the first being the circuit's neurons with their connectome identifiers (fetched by the user, 2026-11-17); the recordings are promised "at the time of publication"
- **Folder:** `dallmann-2026` · [[Dallmann 2026]]
- A · preprint · from 5.6. Descending control of walking
- For: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[Q011 walking pathways coupled|Q011]], [[limitations#^D4|D4]], experiment library

## 1. Connectomes, annotations and data resources

### 1.1. The connectomes and their data releases

*Listed elsewhere on this page: [[Berg 2026]] (under Start here); 2025malecns repository (inside [[Berg 2026]], under Start here); [[Cheong 2026]] (under Start here); [[Azevedo 2024]] (under Start here); [[Nern 2025]] (under Start here); [[Zhao 2025]] (under Start here); Eye map micro-CT data (inside [[Zhao 2025]], under Start here).*

#### [ ] MaleCNS v1.0 release

FlyEM (HHMI Janelia) with the University of Cambridge, MRC LMB and Google Research (the organisations the page links; it gives no author list). Male CNS Connectome: download page for v1.0 (released June 8, 2026; v0.9 was October 5, 2025). *male-cns.janelia.org*, 2026.

- **Link:** [male-cns.janelia.org/download/](https://male-cns.janelia.org/download/) · open (the page states CC-BY 4.0)
- **Still wanted (2026-11-18, after an unattended fetch):** https://male-cns.janelia.org/download/: to be looked at by hand.
- **Folder:** `malecns-v1-0-release` · [[MaleCNS v1.0 release]]
- A · dataset
- For: [[limitations#^A1|A1]], [[limitations#^A3|A3]], [[limitations#^B5|B5]], the builder in `crates/drosophila-core/src/data/`

#### [x] Dorkenwald 2024

Dorkenwald S et al. Neuronal wiring diagram of an adult brain. *Nature* 634(8032):124-138, 2024.

- **Link:** [doi:10.1038/s41586-024-07558-y](https://doi.org/10.1038/s41586-024-07558-y) · open (PMC11446842)
- **Also fetch, into the same folder:** **FlyWire v783 connectivity.** FlyWire Consortium. FlyWire Whole-brain Connectome Connectivity Data, version 783.0. *Zenodo*, 2024. [doi:10.5281/zenodo.10676866](https://doi.org/10.5281/zenodo.10676866)
  - A · dataset · open (CC BY 4.0, per the record)
  - For: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[backlog]] (presets for a second connectome)
- **Folder:** `dorkenwald-2024` · [[Dorkenwald 2024]]
- A · article
- For: [[limitations#^A1|A1]], [[limitations#^B4|B4]], [[limitations#^L3|L3]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]]

#### [x] Schlegel 2024

Schlegel P et al. Whole-brain annotation and multi-connectome cell typing of Drosophila. *Nature* 634(8032):139-152, 2024.

- **Link:** [doi:10.1038/s41586-024-07686-5](https://doi.org/10.1038/s41586-024-07686-5) · open (PMC11446831)
- **Data and code:** <https://doi.org/10.5281/zenodo.10877326> (skeletons and NBLAST scores, CC BY 4.0)
- **Also fetch, into the same folder:** **flywire_annotations.** flyconnectome. Neuron annotations for the FlyWire 783 release (supplemental files of Schlegel et al. 2024, since extended). *GitHub*, 2024-2026. [github.com/flyconnectome/flywire_annotations](https://github.com/flyconnectome/flywire_annotations)
  - A · dataset · open (the page states no licence)
  - For: [[limitations#^A1|A1]], [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], [[Q006 steering bias|Q006]], [[Q019 sapkal name correspondence|Q019]]
- **Folder:** `schlegel-2024` · [[Schlegel 2024]]
- A · article
- For: [[limitations#^A1|A1]], [[limitations#^A5|A5]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^A4|A4]], [[Q019 sapkal name correspondence|Q019]]

#### [x] Marin 2024

Marin EC et al. Systematic annotation of a complete adult male Drosophila nerve cord connectome reveals principles of functional organisation. *eLife* (reviewed preprint), 2024.

- **Link:** [doi:10.7554/elife.97766](https://doi.org/10.7554/eLife.97766) · open (eLife; also bioRxiv doi 10.1101/2023.06.05.543407)
- **Folder:** `marin-2024` · [[Marin 2024]]
- A · preprint
- For: [[limitations#^A3|A3]], [[limitations#^A4|A4]], [[limitations#^A5|A5]], [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], model

#### [ ] Lesser 2024

Lesser E et al. Synaptic architecture of leg and wing premotor control networks in Drosophila. *Nature* 631(8020):369-377, 2024.

- **Link:** [doi:10.1038/s41586-024-07600-z](https://doi.org/10.1038/s41586-024-07600-z) · open (PMC11356479)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41586-024-07600-z): the text is in.
- **Data and code:** <https://github.com/htem/FANC_auto_recon/wiki/>
- **Folder:** `lesser-2024` · [[Lesser 2024]]
- A · article
- For: [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], experiment library, model, [[limitations#^F8|F8]], [[Q024 wing power|Q024]]

#### [ ] Bates 2026

Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, Perlman E, Delgado KM, et al. (101 authors; last: Drugowitsch J, Wilson RI, Lee WA). Distributed control circuits across a brain-and-cord connectome. *Nature* 656(8129):957-970, 2026.

- **Link:** [doi:10.1038/s41586-026-10735-w](https://doi.org/10.1038/s41586-026-10735-w) · open (PMC13518251)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.7910/dvn/7wth1n: Dataverse (dataverse.harvard.edu): not fetched: 379 files, 499.2 GB, over the limit of 15 GB for one deposit; 10.7910/DVN/8TFGGB: Dataverse (dataverse.harvard.edu): not fetched: 489 files, 251.9 GB, over the limit of 15 GB for one deposit.
- **Data and code:** <https://github.com/htem/BANC-project> (code, CC BY 4.0)
- **Also fetch, into the same folder:** **BANC v888 data.** Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, et al. Publication version: Distributed control circuits across a brain-and-cord connectome. *Harvard Dataverse*, 2026. [doi:10.7910/dvn/7wth1n](https://doi.org/10.7910/DVN/7WTH1N)
  - A · dataset · open (CC BY 4.0, per the record)
  - For: [[limitations#^A1|A1]], [[backlog]] (a second connectome)
- **Folder:** `bates-2026` · [[Bates 2026]]
- A · article
- For: [[limitations#^A1|A1]], [[limitations#^L1|L1]], [[limitations#^L3|L3]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[Q028 leg motor neurons|Q028]]

#### [x] Compiled connectome tables

Dorkenwald S, Bates AS (instructors), with tools by Schlegel P and Jefferis GSXE. fly_connectome_data_tutorial. *GitHub*, with data in the Google bucket `gs://lee-lab_brain-and-nerve-cord-fly-connectome/compiled_data/`.

- **Link:** [github.com/sjcabs/fly_connectome_data_tutorial](https://github.com/sjcabs/fly_connectome_data_tutorial) · open (code MIT; data CC-BY as set by each dataset's creators, per the page)
- **Folder:** `compiled-connectome-tables` · [[Compiled connectome tables]]
- A · dataset
- For: [[limitations#^A1|A1]], [[backlog]]

#### [x] Kind 2021

Kind E et al. Synaptic targets of photoreceptors specialized to detect color and skylight polarization in Drosophila. *eLife* 10, 2021.

- **Link:** [doi:10.7554/elife.71858](https://doi.org/10.7554/eLife.71858) · open (PMC8789284)
- **Folder:** `kind-2021` · [[Kind 2021]]
- A · article
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], [[limitations#^E3|E3]], findings 30, experiment library

#### [ ] Meinertzhagen 1991

Meinertzhagen IA, O'Neil SD. Synaptic organization of columnar elements in the lamina of the wild type in Drosophila melanogaster. *Journal of Comparative Neurology* 305(2):232-263, 1991.

- **Link:** [doi:10.1002/cne.903050206](https://doi.org/10.1002/cne.903050206) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/cne.903050206): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `meinertzhagen-1991` · [[Meinertzhagen 1991]]
- A · article
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[Q023 photoreceptor columns|Q023]] (step 2), model

#### [ ] Codex

FlyWire (Princeton Neuroscience Institute). Codex, the Connectome Data Explorer: download page. *codex.flywire.ai*.

- **Link:** [codex.flywire.ai/api/download](https://codex.flywire.ai/api/download) · open after signing in (the page states no data licence; it refers to the FlyWire terms of service)
- **Still wanted (2026-11-18, after an unattended fetch):** https://codex.flywire.ai/api/download: to be looked at by hand.
- **Folder:** `codex` · [[Codex]]
- B · database
- For: [[limitations#^A1|A1]], [[Q023 photoreceptor columns|Q023]]

#### [x] Matsliah 2024

Matsliah A et al. Neuronal parts list and wiring diagram for a visual system. *Nature* 634(8032):166-180, 2024.

- **Link:** [doi:10.1038/s41586-024-07981-1](https://doi.org/10.1038/s41586-024-07981-1) · open (PMC11446827)
- **Folder:** `matsliah-2024` · [[Matsliah 2024]]
- B · article
- For: [[limitations#^A1|A1]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], [[limitations#^E1|E1]], [[limitations#^E3|E3]], model

#### [ ] Scheffer 2020

Scheffer LK et al. A connectome and analysis of the adult Drosophila central brain. *eLife* 9, 2020.

- **Link:** [doi:10.7554/elife.57443](https://doi.org/10.7554/eLife.57443) · open (PMC7546738)
- **Still wanted (2026-11-18, after an unattended fetch):** https://www.janelia.org/project-team/flyem/hemibrain: to be looked at by hand; https://doi.org/10.25378/janelia.11676099.v2: figshare record 11676099: the record lists no file.
- **Data and code:** <https://www.janelia.org/project-team/flyem/hemibrain> (v1.2 adjacency tables at `https://storage.cloud.google.com/hemibrain/v1.2/exported-traced-adjacencies-v1.2.tar.gz`; the page states CC-BY)
- **Folder:** `scheffer-2020` · [[Scheffer 2020]]
- B · article
- For: [[limitations#^A1|A1]], [[limitations#^A5|A5]], [[limitations#^B3|B3]]

#### [ ] Takemura 2024

Takemura Shin-ya et al. A Connectome of the Male Drosophila Ventral Nerve Cord. *eLife* (reviewed preprint), 2024.

- **Link:** [doi:10.7554/elife.97769](https://doi.org/10.7554/eLife.97769) · open (eLife; also bioRxiv doi 10.1101/2023.06.05.543757)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.7554/eLife.97769): it is not in Europe PMC's open set and its publisher does not serve a plain fetch; https://www.janelia.org/project-team/flyem/manc-connectome: to be looked at by hand.
- **Data and code:** <https://www.janelia.org/project-team/flyem/manc-connectome> (flat files in the Google bucket `flyem-manc-exports`; neuPrint `manc:v1.2.1`; the page states CC-BY)
- **Folder:** `takemura-2024` · [[Takemura 2024]]
- B · preprint
- For: [[limitations#^A1|A1]], [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], [[Q029 which animal is the body|Q029]] ([[limitations#^H3|H3]])

#### [ ] Phelps 2021

Phelps JS et al. Reconstruction of motor control circuits in adult Drosophila using automated transmission electron microscopy. *Cell* 184(3):759-774.e18, 2021.

- **Link:** [doi:10.1016/j.cell.2020.12.013](https://doi.org/10.1016/j.cell.2020.12.013) · open (PMC8312698)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (14 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2020.12.013): the text is in.
- **Folder:** `phelps-2021` · [[Phelps 2021]]
- B · article
- For: [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], [[Q030 the tick|Q030]], experiment library

#### [x] Matsliah 2026

Matsliah A et al. Uncovering Sex Differences in the Drosophila Ventral Nerve Cord Through Connectome Alignment. *bioRxiv*, 2026.

- **Link:** [doi:10.64898/2026.06.14.732053](https://doi.org/10.64898/2026.06.14.732053) · open (bioRxiv; PMC13307954)
- **Folder:** `matsliah-2026` · [[Matsliah 2026]]
- B · preprint
- For: [[limitations#^A1|A1]], [[limitations#^A5|A5]], [[limitations#^A2|A2]], [[Q028 leg motor neurons|Q028]]

### 1.2. Neurotransmitter prediction and its correction

*Listed elsewhere on this page: [[Eckstein 2024]] (under Start here); Transmitter ground truth (under Start here).*

#### [x] Lacin 2019

Lacin H et al. Neurotransmitter identity is acquired in a lineage-restricted manner in the Drosophila CNS. *eLife* 8, 2019.

- **Link:** [doi:10.7554/elife.43701](https://doi.org/10.7554/eLife.43701) · open (PMC6504232)
- **Folder:** `lacin-2019` · [[Lacin 2019]]
- A · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]]

#### [ ] Davis 2020

Davis FP et al. A genetic, genomic, and computational resource for exploring neural circuit function. *eLife* 9, 2020.

- **Link:** [doi:10.7554/elife.50901](https://doi.org/10.7554/eLife.50901) · open (PMC7034979)
- **Fetched by the user, 2026-11-24:** the deposit's data tables at NCBI GEO (GSE116969), in `data/geo-GSE116969/`. http://www.opticlobe.com, the same table to explore by hand, was not needed.
- **Data and code:** <http://www.opticlobe.com> (named in the abstract; not opened)
- **Folder:** `davis-2020` · [[Davis 2020]]
- A · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^B2|B2]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], [[limitations#^E3|E3]], model, [[Q031 where glutamate excites|Q031]]

#### [ ] Liu 2013

Liu WW, Wilson RI. [[glutamate|Glutamate]] is an inhibitory neurotransmitter in the Drosophila olfactory system. *PNAS* 110(25):10294-10299, 2013.

- **Link:** [doi:10.1073/pnas.1220560110](https://doi.org/10.1073/pnas.1220560110) · open (PMC3690841)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1220560110): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `liu-2013` · [[Liu 2013]]
- A · article
- For: [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[Q012 lln1 bc sign|Q012]], [[limitations#^B4|B4]], [[Q031 where glutamate excites|Q031]]

#### [ ] Pantazis 2008

Pantazis A et al. Distinct roles for two [[histamine]] receptors (hclA and hclB) at the Drosophila photoreceptor synapse. *Journal of Neuroscience* 28(29):7250-7259, 2008.

- **Link:** [doi:10.1523/jneurosci.1654-08.2008](https://doi.org/10.1523/JNEUROSCI.1654-08.2008) · free to read in a browser at PubMed Central (PMC6670387); the library's own interface says the publisher does not allow the full text to be downloaded by a program (2026-11-24), so it is for the user to save
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.1654-08.2008): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `pantazis-2008` · [[Pantazis 2008]]
- A · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[Q023 photoreceptor columns|Q023]], [[limitations#^A8|A8]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]]

#### [x] Meissner 2019

Meissner GW et al. Mapping Neurotransmitter Identity in the Whole-Mount Drosophila Brain Using Multiplex High-Throughput Fluorescence in Situ Hybridization. *Genetics* 211(2):473-482, 2019.

- **Link:** [doi:10.1534/genetics.118.301749](https://doi.org/10.1534/genetics.118.301749) · open (PMC6366916)
- **Folder:** `meissner-2019` · [[Meissner 2019]]
- B · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]]

#### [x] Wolff 2025

Wolff T et al. Cell type-specific driver lines targeting the Drosophila central complex and their use to investigate neuropeptide expression and sleep regulation. *eLife* 14, 2025.

- **Link:** [doi:10.7554/elife.104764](https://doi.org/10.7554/eLife.104764) · open (PMC12005719)
- **Folder:** `wolff-2025` · [[Wolff 2025]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^A3|A3]], experiment library, [[limitations#^D2|D2]], plan phase 10

#### [ ] Deng 2019

Deng B et al. Chemoconnectomics: Mapping Chemical Transmission in Drosophila. *Neuron* 101(5):876-893.e4, 2019.

- **Link:** [doi:10.1016/j.neuron.2019.01.045](https://doi.org/10.1016/j.neuron.2019.01.045) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2019.01.045): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `deng-2019` · [[Deng 2019]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[limitations#^B6|B6]], [[limitations#^D2|D2]]

#### [x] Croset 2018

Croset V, Treiber CD, Waddell S. Cellular diversity in the Drosophila midbrain revealed by single-cell transcriptomics. *eLife* 7, 2018.

- **Link:** [doi:10.7554/elife.34550](https://doi.org/10.7554/eLife.34550) · open (PMC5927767)
- **Folder:** `croset-2018` · [[Croset 2018]]
- B · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^B6|B6]]

#### [x] Nässel 2018

Nässel DR. Substrates for Neuronal Cotransmission With Neuropeptides and Small Molecule Neurotransmitters in Drosophila. *Frontiers in Cellular Neuroscience* 12:83, 2018.

- **Link:** [doi:10.3389/fncel.2018.00083](https://doi.org/10.3389/fncel.2018.00083) · open (PMC5885757)
- **Folder:** `nassel-2018` · [[Nassel 2018]]
- B · review
- For: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^A3|A3]]

#### [ ] Yu 2025

Yu SC et al. New Synapse Detection in the Whole-Brain Connectome of Drosophila. *bioRxiv*, 2025.

- **Link:** [doi:10.1101/2025.07.11.664377](https://doi.org/10.1101/2025.07.11.664377) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2025.07.11.664377): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `yu-2025` · [[Yu 2025]]
- B · preprint
- For: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]]

### 1.3. Synapse counts, physiological strength, error and variability

*Listed elsewhere on this page: [[Liu 2022]] (under Start here); [[Scheffer 2025]] (under Start here); [[Lappalainen 2024]] (under Start here).*

#### [ ] Currier 2025

Currier TA, Clandinin TR. Infrequent strong connections constrain connectomic predictions of neuronal function. *Cell* 188(16):4366-4381.e14, 2025.

- **Link:** [doi:10.1016/j.cell.2025.05.007](https://doi.org/10.1016/j.cell.2025.05.007) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cell.2025.05.007): it is not in Europe PMC's open set and its publisher does not serve a plain fetch; https://doi.org/10.5061/dryad.pg4f4qs1j: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://doi.org/10.5061/dryad.pg4f4qs1j> (Dryad: "physiological receptive-field data and analysis code", as given in the key resources table of [[Hoeller 2026]]; not opened)
- **Folder:** `currier-2025` · [[Currier 2025]]
- A · article
- For: [[limitations#^B4|B4]], [[limitations#^L4|L4]], experiment library, [[limitations#^E3|E3]]

#### [ ] Kazama 2008

Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. *Neuron* 58(3):401-413, 2008.

- **Link:** [doi:10.1016/j.neuron.2008.02.030](https://doi.org/10.1016/j.neuron.2008.02.030) · open (PMC2429849)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2008.02.030): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kazama-2008` · [[Kazama 2008]]
- A · article
- For: [[limitations#^B4|B4]], [[limitations#^B6|B6]], [[limitations#^B7|B7]]

#### [ ] Gouwens 2009

Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. *Journal of Neuroscience* 29(19):6239-6249, 2009.

- **Link:** [doi:10.1523/jneurosci.0764-09.2009](https://doi.org/10.1523/JNEUROSCI.0764-09.2009) · open (PMC2709801)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (6 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1523/JNEUROSCI.0764-09.2009): the text is in; https://modeldb.science/118662: to be looked at by hand.
- **Data and code:** https://modeldb.science/118662 (the NEURON model, ModelDB accession 118662; page seen in a search result, not opened)
- **Folder:** `gouwens-2009` · [[Gouwens 2009]]
- A · article
- For: [[limitations#^B1|B1]], [[limitations#^B3|B3]], [[Q030 the tick|Q030]], [[limitations#^B4|B4]], model

#### [ ] Turner 2021

Turner MH, Mann K, Clandinin TR. The connectome predicts resting-state functional connectivity across the Drosophila brain. *Current Biology* 31(11):2386-2394.e3, 2021.

- **Link:** [doi:10.1016/j.cub.2021.03.004](https://doi.org/10.1016/j.cub.2021.03.004) · needs a browser (PMC8519013 is the authors' manuscript)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2021.03.004): the text is in.
- **Data and code:** <https://doi.org/10.6084/m9.figshare.13349282> (MIT: regional fluorescence of each fly at 1.2 Hz in two atlases, with the structural connectivity from the hemibrain; 252 MB, fetched 2026-11-17); <https://github.com/mhturner/SC-FC> (MIT, cloned)
- **Folder:** `turner-2021` · [[Turner 2021]]
- A · article
- For: [[limitations#^B8|B8]], [[Q016 resting state|Q016]], [[limitations#^L4|L4]], model

#### [x] Schlegel 2021

Schlegel P et al. Information flow, cell types and stereotypy in a full olfactory connectome. *eLife* 10, 2021.

- **Link:** [doi:10.7554/elife.66018](https://doi.org/10.7554/eLife.66018) · open (PMC8298098)
- **Folder:** `schlegel-2021` · [[Schlegel 2021]]
- A · article
- For: [[limitations#^A1|A1]], [[Q006 steering bias|Q006]], E (smell), [[Q012 lln1 bc sign|Q012]], [[limitations#^A5|A5]], [[limitations#^A4|A4]]

#### [ ] Tobin 2017

Tobin WF, Wilson RI, Lee WA. Wiring variations that enable and constrain neural computation in a sensory microcircuit. *eLife* 6, 2017.

- **Link:** [doi:10.7554/elife.24838](https://doi.org/10.7554/eLife.24838) · open (PMC5440167)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.24838.007.
- **Folder:** `tobin-2017` · [[Tobin 2017]]
- B · article
- For: [[limitations#^A1|A1]], [[limitations#^B4|B4]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]]

#### [x] Barnes 2022

Barnes CL, Bonnéry D, Cardona A. Synaptic counts approximate synaptic contact area in Drosophila. *PLoS ONE* 17(4):e0266064, 2022.

- **Link:** [doi:10.1371/journal.pone.0266064](https://doi.org/10.1371/journal.pone.0266064) · open (PMC8979427)
- **Folder:** `barnes-2022` · [[Barnes 2022]]
- B · article
- For: [[limitations#^B4|B4]]

#### [ ] Franconville 2018

Franconville R, Beron C, Jayaraman V. Building a functional connectome of the Drosophila central complex. *eLife* 7, 2018.

- **Link:** [doi:10.7554/elife.37017](https://doi.org/10.7554/eLife.37017) · open (PMC6150698)
- **Still wanted (2026-11-18, after an unattended fetch):** https://romainfr.github.io/CX-Functional-Website/: to be looked at by hand.
- **Data and code:** https://romainfr.github.io/CX-Functional-Website/
- **Folder:** `franconville-2018` · [[Franconville 2018]]
- B · article
- For: [[limitations#^B5|B5]], experiment library, [[limitations#^A3|A3]], [[limitations#^L4|L4]]

#### [ ] Buhmann 2021

Buhmann J et al. Automatic detection of synaptic partners in a whole-brain Drosophila electron microscopy data set. *Nature Methods* 18(7):771-774, 2021.

- **Link:** [doi:10.1038/s41592-021-01183-7](https://doi.org/10.1038/s41592-021-01183-7) · open (PMC7611460)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41592-021-01183-7): the text is in.
- **Folder:** `buhmann-2021` · [[Buhmann 2021]]
- B · article
- For: [[limitations#^B4|B4]], [[limitations#^A1|A1]]

#### [ ] Takemura 2015

Takemura SY et al. Synaptic circuits and their variations within different columns in the visual system of Drosophila. *PNAS* 112(44):13711-13716, 2015.

- **Link:** [doi:10.1073/pnas.1509820112](https://doi.org/10.1073/pnas.1509820112) · open (PMC4640747)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1509820112): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `takemura-2015` · [[Takemura 2015]]
- B · article
- For: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[Q023 photoreceptor columns|Q023]] (step 2), model

#### [ ] Cornean 2024

Cornean J et al. Heterogeneity of synaptic connectivity in the fly visual system. *Nature Communications* 15(1):1570, 2024.

- **Link:** [doi:10.1038/s41467-024-45971-z](https://doi.org/10.1038/s41467-024-45971-z) · open (PMC10882054)
- **Still wanted (2026-11-18, after an unattended fetch):** https://zenodo.org/doi/10.5281/zenodo.10361474: Zenodo record 10361475: not fetched: 1 files, 29.0 GB, over the limit of 15 GB for one deposit; https://github.com/silieslab/Cornean_Molina-Obando_etal_202474: not cloned (it may be private or gone): https://github.com/silieslab/Cornean_Molina-Obando_etal_202474.
- **Folder:** `cornean-2024` · [[Cornean 2024]]
- B · article
- For: [[limitations#^A1|A1]], [[limitations#^B1|B1]]

#### [ ] Pleijzier 2026

Pleijzier MW et al. Structured Connectivity Across Multiple Drosophila Mushroom Bodies. *bioRxiv*, 2026.

- **Link:** [doi:10.64898/2026.09.06.749654](https://doi.org/10.64898/2026.09.06.749654) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.64898/2026.09.06.749654): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `pleijzier-2026` · [[Pleijzier 2026]]
- B · preprint
- For: [[limitations#^A1|A1]], D (learning)

#### [x] Moreno-Sanchez 2024

Moreno-Sanchez A et al. Morphology and synapse topography optimize linear encoding of synapse numbers in Drosophila looming responsive descending neurons. *bioRxiv*, 2024.

- **Link:** [doi:10.1101/2024.04.24.591016](https://doi.org/10.1101/2024.04.24.591016) · open (bioRxiv; PMC11071487)
- **Folder:** `moreno-sanchez-2024` · [[Moreno-Sanchez 2024]]
- B · preprint
- For: [[limitations#^B3|B3]], [[limitations#^B4|B4]], [[Q008 escape direction|Q008]], [[Q018 giant fiber 130 hz|Q018]], [[Q015 currents in step|Q015]]

### 1.4. Matching cell types across datasets, names, and driver lines

*Listed elsewhere on this page: [[Sturner 2025|Stürner 2025]] (under Start here); Sapkal 2024, Supplementary Table 3 (under Start here).*

#### [ ] Lesser 2026

Lesser E, Moussa AJ, Tuthill JC. Peripheral anatomy and central connectivity of proprioceptive sensory neurons in the Drosophila wing. *eLife* 14, 2026.

- **Link:** [doi:10.7554/elife.107867](https://doi.org/10.7554/eLife.107867) · open (PMC12975126)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.mgqnk99b5: not fetched: Dryad hands files out to a browser only.
- **Folder:** `lesser-2026` · [[Lesser 2026]]
- A · article
- For: [[limitations#^A4|A4]], E, body, [[limitations#^E9|E9]], model

#### [x] Namiki 2018

Namiki S et al. The functional organization of descending sensory-motor pathways in Drosophila. *eLife* 7, 2018.

- **Link:** [doi:10.7554/elife.34272](https://doi.org/10.7554/eLife.34272) · open (PMC6019073)
- **Folder:** `namiki-2018` · [[Namiki 2018]]
- B · article
- For: [[limitations#^A5|A5]], [[Q013 flight turn neurons|Q013]], [[Q019 sapkal name correspondence|Q019]], [[Q024 wing power|Q024]], [[limitations#^F4|F4]] to [[limitations#^F8|F8]], experiment library, harness

#### [x] Sterne 2021

Sterne GR et al. Classification and genetic targeting of cell types in the primary taste and premotor center of the adult Drosophila brain. *eLife* 10, 2021.

- **Link:** [doi:10.7554/elife.71679](https://doi.org/10.7554/eLife.71679) · open (PMC8445619)
- **Folder:** `sterne-2021` · [[Sterne 2021]]
- B · article
- For: [[Q001 find foxglove|Q001]], [[Q019 sapkal name correspondence|Q019]], [[limitations#^A5|A5]], [[limitations#^L3|L3]], experiment library

#### [ ] Meissner 2025

Meissner GW et al. A split-GAL4 driver line resource for Drosophila neuron types. *eLife* 13, 2025.

- **Link:** [doi:10.7554/elife.98405](https://doi.org/10.7554/eLife.98405) · open (PMC11759409)
- **Still wanted (2026-11-18, after an unattended fetch):** https://splitgal4.janelia.org/cgi-bin/splitgal4.cgi: to be looked at by hand; https://doi.org/10.25378/janelia.21266625.v1: the figshare record only points elsewhere (https://data.janelia.org/5S4xE): by hand.
- **Data and code:** <https://splitgal4.janelia.org/cgi-bin/splitgal4.cgi> (the address as given in [[Zhao 2025|Zhao et al. 2025]]; not opened)
- **Folder:** `meissner-2025` · [[Meissner 2025]]
- B · article
- For: [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], experiment library

#### [x] Clements 2024

Clements J et al. NeuronBridge: an intuitive web application for neuronal morphology search across large data sets. *BMC Bioinformatics* 25(1):114, 2024.

- **Link:** [doi:10.1186/s12859-024-05732-7](https://doi.org/10.1186/s12859-024-05732-7) · open (PMC10943809)
- **Folder:** `clements-2024` · [[Clements 2024]]
- B · article
- For: [[Q001 find foxglove|Q001]], [[limitations#^A5|A5]]

#### [ ] Court 2023

Court R et al. Virtual Fly Brain-An interactive atlas of the Drosophila nervous system. *Frontiers in Physiology* 14:1076533, 2023.

- **Link:** [doi:10.3389/fphys.2023.1076533](https://doi.org/10.3389/fphys.2023.1076533) · open (PMC9908962)
- **Still wanted (2026-11-18, after an unattended fetch):** https://github.com/VirtualFlyBrain/VFB_similarity_import/tree/vFrontiers/stats: not cloned (it may be private or gone): https://github.com/VirtualFlyBrain/VFB_similarity_import.
- **Folder:** `court-2023` · [[Court 2023]]
- B · article
- For: [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], [[Q019 sapkal name correspondence|Q019]]

### 1.5. Gap junctions and electrical synapses

*Listed elsewhere on this page: [[Yaksi 2010]] (under Start here).*

#### [ ] Ammer 2022

Ammer G et al. Anatomical distribution and functional roles of electrical synapses in Drosophila. *Current Biology* 32(9):2022-2036.e4, 2022.

- **Link:** [doi:10.1016/j.cub.2022.03.040](https://doi.org/10.1016/j.cub.2022.03.040) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2022.03.040): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ammer-2022` · [[Ammer 2022]]
- A · article
- For: [[limitations#^B6|B6]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], experiment library, [[limitations#^A8|A8]], [[limitations#^A3|A3]]

#### [x] Hürkey 2023

Hürkey S et al. Gap junctions desynchronize a neural circuit to stabilize insect flight. *Nature* 618(7963):118-125, 2023.

- **Link:** [doi:10.1038/s41586-023-06099-0](https://doi.org/10.1038/s41586-023-06099-0) · open (PMC10232364)
- **Data and code:** code https://doi.org/10.5281/zenodo.7740678 (five-motoneuron model, recorded spike trains; CC BY-NC 4.0, page opened); other figure data https://doi.org/10.5281/zenodo.7737730 (not opened)
- **Folder:** `hurkey-2023` · [[Hurkey 2023]]
- A · article
- For: [[limitations#^B6|B6]], [[Q024 wing power|Q024]], F (flight), model, [[limitations#^C5|C5]], [[Q015 currents in step|Q015]], [[limitations#^F7|F7]], model (what the graph lacks at the power motor neurons)

#### [x] Phelan 2008

Phelan P et al. Molecular mechanism of rectification at identified electrical synapses in the Drosophila giant fiber system. *Current Biology* 18(24):1955-1960, 2008.

- **Link:** [doi:10.1016/j.cub.2008.10.067](https://doi.org/10.1016/j.cub.2008.10.067) · open (PMC2663713)
- **Folder:** `phelan-2008` · [[Phelan 2008]]
- B · article
- For: [[limitations#^B6|B6]], [[Q018 giant fiber 130 hz|Q018]], [[Q008 escape direction|Q008]], [[limitations#^B4|B4]], [[Q030 the tick|Q030]]

#### [x] Kennedy 2018

Kennedy T, Broadie K. Newly Identified Electrically Coupled Neurons Support Development of the Drosophila Giant Fiber Model Circuit. *eNeuro* 5(6), 2018.

- **Link:** [doi:10.1523/eneuro.0346-18.2018](https://doi.org/10.1523/ENEURO.0346-18.2018) · open (PMC6325540)
- **Folder:** `kennedy-2018` · [[Kennedy 2018]]
- B · article
- For: [[limitations#^B6|B6]], [[Q018 giant fiber 130 hz|Q018]], [[references]] (unchecked list), model

#### [x] Pézier 2016

Pézier AP et al. Shaking B Mediates Synaptic Coupling between Auditory Sensory Neurons and the Giant Fiber of Drosophila melanogaster. *PLoS ONE* 11(4):e0152211, 2016.

- **Link:** [doi:10.1371/journal.pone.0152211](https://doi.org/10.1371/journal.pone.0152211) · open (PMC4833477)
- **Folder:** `pezier-2016` · [[Pezier 2016]]
- B · article
- For: [[limitations#^B6|B6]], [[Q007 antennal mechanosensory subtypes|Q007]], [[Q018 giant fiber 130 hz|Q018]]

#### [x] Pokusaeva 2024

Pokusaeva VO et al. Bilateral interactions of optic-flow sensitive neurons coordinate course control in flies. *Nature Communications* 15(1):8830, 2024.

- **Link:** [doi:10.1038/s41467-024-53173-w](https://doi.org/10.1038/s41467-024-53173-w) · open (PMC11470938)
- **Folder:** `pokusaeva-2024` · [[Pokusaeva 2024]]
- B · article
- For: [[limitations#^B6|B6]], [[Q006 steering bias|Q006]], [[Q009 image motion response|Q009]]

#### [ ] Frighetto 2026

Frighetto G, Dombrovski M, Palacios Castillo LM, Meera P, Mirshahidi PS, Sanfilippo P, Vaccari A, et al. (13 authors; last: Kurmangaliyev YZ, Zipursky SL, Frye MA). Electrical synapses mediate visual orientation behavior. *Current Biology*, 2026.

- **Link:** [doi:10.1016/j.cub.2026.09.060](https://doi.org/10.1016/j.cub.2026.09.060) · open (PMC13753596)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2026.09.060): the text is in.
- **Folder:** `frighetto-2026` · [[Frighetto 2026]]
- B · article
- For: [[limitations#^B6|B6]], experiment library

### 1.6. Transcriptomes for receptors and channels

#### [x] Cachero 2026

Cachero S et al. A global molecular code for birth order and neuronal identity in Drosophila. *Nature* 657(8130):202-212, 2026.

- **Link:** [doi:10.1038/s41586-026-10797-w](https://doi.org/10.1038/s41586-026-10797-w) · open (PMC13538039)
- **Folder:** `cachero-2026` · [[Cachero 2026]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B5|B5]], [[limitations#^A3|A3]], plan phase 10, [[Q031 where glutamate excites|Q031]]

#### [ ] Allen 2026

Allen AM et al. A high-resolution atlas of the brain predicts lineage and birth order underlying neuronal identity. *Cell Genomics* 6(3):101103, 2026.

- **Link:** [doi:10.1016/j.xgen.2025.101103](https://doi.org/10.1016/j.xgen.2025.101103) · open (PMC7618732)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: GSE296540.
- **Folder:** `allen-2026` · [[Allen 2026]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B5|B5]], [[limitations#^A3|A3]]

#### [x] Allen 2020

Allen AM et al. A single-cell transcriptomic atlas of the adult Drosophila ventral nerve cord. *eLife* 9, 2020.

- **Link:** [doi:10.7554/elife.54074](https://doi.org/10.7554/eLife.54074) · open (PMC7173974)
- **Folder:** `allen-2020` · [[Allen 2020]]
- B · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^B1|B1]], [[Q028 leg motor neurons|Q028]]

#### [ ] Li 2022

Li H et al. Fly Cell Atlas: A single-nucleus transcriptomic atlas of the adult fruit fly. *Science* 375(6584):eabk2432, 2022.

- **Link:** [doi:10.1126/science.abk2432](https://doi.org/10.1126/science.abk2432) · open (PMC8944923)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1126/science.abk2432): the text is in; https://flycellatlas.org: to be looked at by hand.
- **Data and code:** <https://flycellatlas.org> (named in the article, per a web search; not opened; no licence found)
- **Folder:** `li-2022` · [[Li 2022]]
- B · article
- For: [[limitations#^A4|A4]], [[limitations#^B5|B5]], body

#### [x] Özel 2021

Özel MN et al. Neuronal diversity and convergence in a visual system developmental atlas. *Nature* 589(7840):88-95, 2021.

- **Link:** [doi:10.1038/s41586-020-2879-3](https://doi.org/10.1038/s41586-020-2879-3) · open (PMC7790857)
- **Folder:** `ozel-2021` · [[Ozel 2021]]
- B · article
- For: [[limitations#^B2|B2]], [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[Q031 where glutamate excites|Q031]]

#### [ ] Kurmangaliyev 2020

Kurmangaliyev YZ et al. Transcriptional Programs of Circuit Assembly in the Drosophila Visual System. *Neuron*, 2020.

- **Why:** a further set of optic lobe transcriptomes by cell type, to check receptor expression against [[Ozel 2021]] and [[Davis 2020]] (from memory that it resolves identified cell types; not from the article). Title, first author, year and journal as Crossref gives them for the DOI (2026-11-20).
- **Link:** [doi:10.1016/j.neuron.2020.10.006](https://doi.org/10.1016/j.neuron.2020.10.006) · unknown
- **Folder:** `kurmangaliyev-2020`
- B · article · added 2026-11-20 from the reading for the model's footing
- For: [[Q031 where glutamate excites|Q031]], [[limitations#^B5|B5]]

#### [ ] Kondo 2020

Kondo S et al. Neurochemical Organization of the Drosophila Brain Visualized by Endogenously Tagged Neurotransmitter Receptors. *Cell Reports* 30(1):284-297.e5, 2020.

- **Link:** [doi:10.1016/j.celrep.2019.12.018](https://doi.org/10.1016/j.celrep.2019.12.018) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.celrep.2019.12.018): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kondo-2020` · [[Kondo 2020]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[Q031 where glutamate excites|Q031]]

#### [ ] Sanfilippo 2024

Sanfilippo P, Kim AJ, Bhukel A, Yoo J, Mirshahidi PS, Pandey V, Bevir H, Yuen A, et al. (14 authors; last: Wohlschlegel JA, Aso Y, Zipursky SL). Mapping of multiple neurotransmitter receptor subtypes and distinct protein complexes to the connectome. *Neuron* 112(6):942-958.e13, 2024.

- **Link:** [doi:10.1016/j.neuron.2023.12.014](https://doi.org/10.1016/j.neuron.2023.12.014) · open (PMC10957333)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2023.12.014): the text is in.
- **Folder:** `sanfilippo-2024` · [[Sanfilippo 2024]]
- B · article
- For: [[limitations#^B3|B3]], [[limitations#^B5|B5]]

#### [x] Fendl 2020

Fendl S, Vieira RM, Borst A. Conditional protein tagging methods reveal highly specific subcellular distribution of ion channels in motion-sensing neurons. *eLife* 9, 2020.

- **Link:** [doi:10.7554/elife.62953](https://doi.org/10.7554/eLife.62953) · open (PMC7655108)
- **Folder:** `fendl-2020` · [[Fendl 2020]]
- B · article
- For: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[limitations#^B5|B5]], [[Q031 where glutamate excites|Q031]]

#### [x] Davie 2018

Davie K et al. A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain. *Cell* 174(4):982-998.e20, 2018.

- **Link:** [doi:10.1016/j.cell.2018.05.057](https://doi.org/10.1016/j.cell.2018.05.057) · open (PMC6086935)
- **Folder:** `davie-2018` · [[Davie 2018]]
- C · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[Q031 where glutamate excites|Q031]]

### 1.7. Software and data tools

#### [x] navis

Schlegel P, Barnes C, Loesche F, Champion A, dokato, Jagannathan S (the first six creators of the record). navis-org/navis (neuron analysis and visualisation in Python). *Zenodo*, versioned (1.12.0 at the time of the record seen).

- **Link:** [doi:10.5281/zenodo.4699382](https://doi.org/10.5281/zenodo.4699382) · open (GPL-3.0, per the record)
- **Folder:** `navis` · [[navis]]
- B · code
- For: [[Q001 find foxglove|Q001]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], `tools/`

#### [x] flyconnectome tools index

flyconnectome. Tools: an overview of the group's Python and R packages. *GitHub*.

- **Link:** [github.com/flyconnectome/tools](https://github.com/flyconnectome/tools) · open
- **Folder:** `flyconnectome-tools-index` · [[flyconnectome tools index]]
- B · page
- For: [[limitations#^A1|A1]], `tools/`

#### [x] cocoa

flyconnectome. cocoa: comparative connectomics in Python (matching, connectivity, co-clustering and cell typing across FlyWire, hemibrain, MANC and male CNS). *GitHub*.

- **Link:** [github.com/flyconnectome/cocoa](https://github.com/flyconnectome/cocoa) · open (licence not seen)
- **Folder:** `cocoa` · [[cocoa]]
- B · code
- For: [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^A1|A1]]

#### [ ] Bates 2020

Bates AS et al. The natverse, a versatile toolbox for combining and analysing neuroanatomical data. *eLife* 9, 2020.

- **Link:** [doi:10.7554/elife.53350](https://doi.org/10.7554/eLife.53350) · open (PMC7242028)
- **Still wanted (2026-11-18, after an unattended fetch):** https://natverse.org/coconatfly/: to be looked at by hand.
- **Data and code:** <https://natverse.org/coconatfly/>
- **Folder:** `bates-2020` · [[Bates 2020]]
- B · article
- For: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]]

#### [x] Plaza 2022

Plaza SM et al. neuPrint: An open access tool for EM connectomics. *Frontiers in Neuroinformatics* 16:896292, 2022.

- **Link:** [doi:10.3389/fninf.2022.896292](https://doi.org/10.3389/fninf.2022.896292) · open (PMC9350508)
- **Data and code:** <https://github.com/connectome-neuprint/neuprint-python>
- **Folder:** `plaza-2022` · [[Plaza 2022]]
- B · article
- For: [[graph file format]], `tools/verify/`

#### [x] Dorkenwald 2025

Dorkenwald S et al. CAVE: Connectome Annotation Versioning Engine. *Nature Methods* 22(5):1112-1120, 2025.

- **Link:** [doi:10.1038/s41592-024-02426-z](https://doi.org/10.1038/s41592-024-02426-z) · open (PMC12074985)
- **Folder:** `dorkenwald-2025` · [[Dorkenwald 2025]]
- C · article
- For: [[Q019 sapkal name correspondence|Q019]], [[limitations#^A1|A1]]

## 2. Whole-brain models, the resting brain, and validation

### Whole-brain and whole-nervous-system models built on the adult fly connectomes

*Listed elsewhere on this page: [[Minnick 2026]] (under Start here); [[Li 2026]] (under Start here); [[An 2026]] (under Start here); [[Pugliese 2026]] (under Start here); [[Pospisil 2024]] (under Start here); Shiu model code (under Start here); flyvis (inside [[Lappalainen 2024]], under Start here).*

#### [ ] Liessem 2026

Liessem S, Dahlhoff S, Iqbal FM, Palacios-Muñoz A, Cascino-Milani F, Volk H, Erginkaya M, Diniz AM, Gorostiza EA, Büschges A, et al. Control of walking direction by descending and dopaminergic neurons in Drosophila. *Curr Biol*, 2026.

- **Link:** [doi:10.1016/j.cub.2026.06.045](https://doi.org/10.1016/j.cub.2026.06.045) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2026.06.045): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `liessem-2026` · [[Liessem 2026]]
- A · article
- For: [[Q016 resting state|Q016]], [[Q010 touch turns the fly|Q010]], [[limitations#^D1|D1]], [[limitations#^D4|D4]], experiment library, [[Q007 antennal mechanosensory subtypes|Q007]], [[Q030 the tick|Q030]]

#### [ ] Xi 2025

Wenjie Xi et al. Whole-brain connectomics of Drosophila reveals a robust, distributed architecture for the suppression of feeding during escape. *bioRxiv*, 2025.

- **Link:** [doi:10.64898/2025.12.14.694122](https://doi.org/10.64898/2025.12.14.694122) · open (bioRxiv) (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.64898/2025.12.14.694122): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `xi-2025` · [[Xi 2025]]
- A · preprint
- For: [[Q027 proboscis on looming|Q027]], [[Q018 giant fiber 130 hz|Q018]], [[limitations#^F9|F9]], experiment library

#### [x] Ozdil 2026

Özdil PG et al. Centralized brain networks controlling antennal grooming coordination. *Nat Commun*, 2026.

- **Link:** [doi:10.1038/s41467-026-72152-x](https://doi.org/10.1038/s41467-026-72152-x) · open (PMC13314972)
- **Data and code:** code <https://github.com/NeLy-EPFL/antennal-grooming>; data at Harvard Dataverse, doi:10.7910/DVN/N8ITTG (named in the repository's README; the repository page was opened)
- **Folder:** `ozdil-2026` · [[Ozdil 2026]]
- A · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E7|E7]], experiment library, [[limitations#^F8|F8]], [[limitations#^G5|G5]], model, findings 5, findings 33

#### [ ] Wang-Chen 2024

Wang-Chen S et al. NeuroMechFly v2: simulating embodied sensorimotor control in adult Drosophila. *Nat Methods*, 2024.

- **Link:** [doi:10.1038/s41592-024-02497-y](https://doi.org/10.1038/s41592-024-02497-y) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/s41592-024-02497-y): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Data and code:** code https://github.com/NeLy-EPFL/flygym ; data https://doi.org/10.7910/DVN/3MCEYR ; code snapshot https://doi.org/10.5281/zenodo.12973000
- **Folder:** `wang-chen-2024` · [[Wang-Chen 2024]]
- A · article
- For: body, [[limitations#^K1|K1]], model, [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^G5|G5]], [[limitations#^H9|H9]], [[limitations#^E4|E4]], [[Q002 leg contact and flight|Q002]]

#### [x] Higuchi 2022

Kaoruko Higuchi et al. High performance, large-scale multi-compartment Hodgkin-Huxley simulation of Drosophila’s whole-brain neural circuit model. *bioRxiv*, 2022.

- **Link:** [doi:10.1101/2022.11.01.512969](https://doi.org/10.1101/2022.11.01.512969) · open (bioRxiv) (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Folder:** `higuchi-2022` · [[Higuchi 2022]]
- B · preprint
- For: [[Q016 resting state|Q016]], [[limitations#^B1|B1]], [[limitations#^B3|B3]]

#### [x] FPGAFly 2026

Authors not given by the tool (University of Tokyo). FPGAFly: A 166.7k-Neuron Fruit-Fly Connectome on One FPGA via Deferred Spike Expansion and Shared-Codeword States. *arXiv*, 2026.

- **Link:** [arxiv.org/abs/2610.38118](https://arxiv.org/abs/2610.38118) · open (arXiv)
- **Folder:** `fpgafly-2026` · [[FPGAFly 2026]]
- B · preprint
- For: [[Q014 cause of runaway|Q014]], [[limitations#^C1|C1]], [[limitations#^L3|L3]]

#### [x] Asis 2026

Asis DF. Specific, cumulative and reversible odour learning in a whole-brain connectome model of Drosophila. *arXiv*, 2026.

- **Link:** [doi:10.48550/arxiv.2611.09930](https://doi.org/10.48550/arxiv.2611.09930) · open (arXiv)
- **Data and code:** code https://github.com/AllMites/neuroplasticfly ; archive https://doi.org/10.5281/zenodo.23017031 (address from the arXiv page as summarised; not opened)
- **Folder:** `asis-2026` · [[Asis 2026]]
- B · preprint
- For: [[limitations#^D3|D3]], plan phase 9, model

#### [x] Eon fly-brain

Eon Systems PBC. fly-brain: the Shiu et al. model in Brian2, Brian2CUDA, PyTorch, NEST GPU and Brian2GeNN, with scripts that compare each backend to Brian2 (active-neuron overlap, per-neuron rate correlation, spike-count ratios). *GitHub repository*.

- **Link:** [github.com/eonsystemspbc/fly-brain](https://github.com/eonsystemspbc/fly-brain) · open (GitHub)
- **Folder:** `eon-fly-brain` · [[Eon fly-brain]]
- B · code
- For: [[limitations#^L3|L3]], [[Q018 giant fiber 130 hz|Q018]], [[limitations#^B11|B11]]

#### [x] Kakaria 2017

Kakaria KS, de Bivort BL. Ring Attractor Dynamics Emerge from a Spiking Model of the Entire Protocerebral Bridge. *Front Behav Neurosci*, 2017.

- **Link:** [doi:10.3389/fnbeh.2017.00008](https://doi.org/10.3389/fnbeh.2017.00008) · open (PMC5306390)
- **Folder:** `kakaria-2017` · [[Kakaria 2017]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B4|B4]], [[Q030 the tick|Q030]], model

### How such models are validated, and what a connectome does not fix

*Listed elsewhere on this page: [[Brunton 2026]] (under Start here); [[Beiran 2025]] (under Start here); [[Robie 2017]] (under Start here).*

#### [ ] Cande 2018

Cande J et al. Optogenetic dissection of descending behavioral control in [Drosophila]. *Elife*, 2018.

- **Link:** [doi:10.7554/elife.34275](https://doi.org/10.7554/eLife.34275) · open (PMC6031430)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.fr89c0c: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://doi.org/10.5061/dryad.fr89c0c> (search result: "Data from: Optogenetic dissection of descending behavioral control in Drosophila", CC0; the one file shown is `opto_movies.zip`, 2.21 GB of videos around each activation; not opened)
- **Folder:** `cande-2018` · [[Cande 2018]]
- A · article
- For: [[limitations#^F1|F1]], [[limitations#^F8|F8]], [[Q008 escape direction|Q008]], [[Q013 flight turn neurons|Q013]], experiment library, [[limitations#^L3|L3]], harness

#### [ ] Ceballos 2026

Ceballos C et al. The Drosophila connectome reveals axo-axonic synapses on descending neurons. *iScience*, 2026.

- **Link:** [doi:10.1016/j.isci.2026.115624](https://doi.org/10.1016/j.isci.2026.115624) · open (PMC13126034)
- **Still wanted (2026-11-18, after an unattended fetch):** https://data.mendeley.com/datasets/dh4vghvtpm/1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `ceballos-2026` · [[Ceballos 2026]]
- B · article
- For: [[limitations#^B3|B3]], [[Q018 giant fiber 130 hz|Q018]], experiment library

#### [x] Real wiring 2026

Authors not given by the tool (University of Virginia). When Does the Real Wiring Win? Testing connectome structure-function claims against unmeasured physiology. *arXiv*, 2026.

- **Link:** [arxiv.org/abs/2611.14508](https://arxiv.org/abs/2611.14508) · open (arXiv)
- **Folder:** `real-wiring-2026` · [[Real wiring 2026]]
- B · preprint
- For: [[limitations#^L5|L5]]

#### [x] Reconstruction differences 2026

Authors not given by the tool (Wroclaw University of Science and Technology; Comilla University). Reconstruction differences rival individual differences in the fly compass connectome and break trained circuit models. *arXiv*, 2026.

- **Link:** [arxiv.org/abs/2610.29205](https://arxiv.org/abs/2610.29205) · open (arXiv)
- **Folder:** `reconstruction-differences-2026` · [[Reconstruction differences 2026]]
- B · preprint
- For: [[limitations#^A1|A1]], [[limitations#^L1|L1]]

#### [x] Randi 2023

Randi F et al. Neural signal propagation atlas of Caenorhabditis elegans. *Nature*, 2023.

- **Link:** [doi:10.1038/s41586-023-06683-4](https://doi.org/10.1038/s41586-023-06683-4) · open (PMC10632145)
- **Folder:** `randi-2023` · [[Randi 2023]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^L4|L4]]

#### [ ] Lin 2024

Lin A, Yang R, Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Costa M, Eichler K, et al. Network statistics of the whole-brain connectome of Drosophila. *Nature*, 2024.

- **Link:** [doi:10.1038/s41586-024-07968-y](https://doi.org/10.1038/s41586-024-07968-y) · open (PMC11446825)
- **Still wanted (2026-11-18, after an unattended fetch):** https://codex.flywire.ai: to be looked at by hand.
- **Data and code:** https://codex.flywire.ai
- **Folder:** `lin-2024` · [[Lin 2024]]
- B · article
- For: [[Q014 cause of runaway|Q014]], [[limitations#^B7|B7]], [[limitations#^A3|A3]]

#### [ ] Schuecker 2017

Schuecker J et al. Fundamental Activity Constraints Lead to Specific Interpretations of the Connectome. *PLoS Comput Biol*, 2017.

- **Link:** [doi:10.1371/journal.pcbi.1005179](https://doi.org/10.1371/journal.pcbi.1005179) · open (PMC5287462)
- **Still wanted (2026-11-18, after an unattended fetch):** http://dx.doi.org/10.5061/dryad.vn342: not fetched: Dryad hands files out to a browser only.
- **Folder:** `schuecker-2017` · [[Schuecker 2017]]
- B · article
- For: [[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]], [[limitations#^C2|C2]]

#### [ ] Scheffer 2021

Scheffer LK, Meinertzhagen IA. A connectome is not enough - what is still needed to understand the brain of Drosophila?. *J Exp Biol*, 2021.

- **Link:** [doi:10.1242/jeb.242740](https://doi.org/10.1242/jeb.242740) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.242740): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `scheffer-2021` · [[Scheffer 2021]]
- B · review
- For: [[limitations#^B1|B1]], [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^A8|A8]]

### Signs, transmitters, and signalling the synapse graph leaves out

#### [x] Chou 2010

Chou YH et al. Diversity and wiring variability of olfactory local interneurons in the Drosophila antennal lobe. *Nat Neurosci*, 2010.

- **Link:** [doi:10.1038/nn.2489](https://doi.org/10.1038/nn.2489) · open (PMC2847188)
- **Folder:** `chou-2010` · [[Chou 2010]]
- A · article
- For: [[Q012 lln1 bc sign|Q012]], [[limitations#^A1|A1]], [[limitations#^A3|A3]]

#### [ ] Barth-Maron 2023

Barth-Maron A, D'Alessandro I, Wilson RI. Interactions between specialized gain control mechanisms in olfactory processing. *Curr Biol*, 2023.

- **Link:** [doi:10.1016/j.cub.2023.10.041](https://doi.org/10.1016/j.cub.2023.10.041) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2023.10.041): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `barth-maron-2023` · [[Barth-Maron 2023]]
- A · article
- For: [[Q012 lln1 bc sign|Q012]], [[limitations#^B7|B7]], [[limitations#^C5|C5]], [[limitations#^B2|B2]], model

#### [x] Schenk 2023

Schenk JE, Gaudry Q. Nonspiking Interneurons in the Drosophila Antennal Lobe Exhibit Spatially Restricted Activity. *eNeuro*, 2023.

- **Link:** [doi:10.1523/eneuro.0109-22.2022](https://doi.org/10.1523/ENEURO.0109-22.2022) · open (PMC9884108)
- **Folder:** `schenk-2023` · [[Schenk 2023]]
- A · article
- For: [[limitations#^B2|B2]], [[Q012 lln1 bc sign|Q012]], [[limitations#^B3|B3]]

#### [x] Kazama 2009

Kazama H, Wilson RI. Origins of correlated activity in an olfactory circuit. *Nat Neurosci*, 2009.

- **Link:** [doi:10.1038/nn.2376](https://doi.org/10.1038/nn.2376) · open (PMC2751859)
- **Folder:** `kazama-2009` · [[Kazama 2009]]
- A · article
- For: [[Q015 currents in step|Q015]], [[limitations#^B9|B9]], [[limitations#^L2|L2]], [[Q016 resting state|Q016]], [[limitations#^B8|B8]], [[limitations#^C4|C4]]

#### [ ] Ravenscroft 2020

Ravenscroft TA et al. Drosophila Voltage-Gated Sodium Channels Are Only Expressed in Active Neurons and Are Localized to Distal Axonal Initial Segment-like Domains. *J Neurosci*, 2020.

- **Link:** [doi:10.1523/jneurosci.0142-20.2020](https://doi.org/10.1523/JNEUROSCI.0142-20.2020) · open (PMC7574647)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.0142-20.2020): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ravenscroft-2020` · [[Ravenscroft 2020]]
- B · article
- For: [[limitations#^B2|B2]], [[limitations#^B3|B3]]

### The resting and behaving brain: brain-wide recordings

*Listed elsewhere on this page: [[Aimon 2023]] (under Start here); [[Aimon 2023]] data (inside [[Aimon 2023]], under Start here); [[Brezovec 2024]] (under Start here); DANDI 000727 (inside [[Brezovec 2024]], under Start here).*

#### [ ] Mann 2017

Mann K, Gallen CL, Clandinin TR. Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila. *Curr Biol*, 2017.

- **Link:** [doi:10.1016/j.cub.2017.06.076](https://doi.org/10.1016/j.cub.2017.06.076) · open (PMC5967399)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2017.06.076): the text is in; http://dx.doi.org/10.17632/8b6nw2xxhn.1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `mann-2017` · [[Mann 2017]]
- A · article
- For: [[Q016 resting state|Q016]], [[limitations#^C4|C4]]

#### [x] Schaffer 2023

Schaffer ES, Mishra N, Whiteway MR, Li W, Vancura MB, Freedman J, Patel KB, Voleti V, Paninski L, Hillman EMC, et al. The spatial and temporal structure of neural activity across the fly brain. *Nat Commun*, 2023.

- **Link:** [doi:10.1038/s41467-023-41261-2](https://doi.org/10.1038/s41467-023-41261-2) · open (PMC10495430)
- **Folder:** `schaffer-2023` · [[Schaffer 2023]]
- A · article
- For: [[Q016 resting state|Q016]], [[limitations#^C4|C4]], [[limitations#^C6|C6]], [[limitations#^C5|C5]]

#### [x] Aimon 2019

Aimon S et al. Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior. *PLoS Biol*, 2019.

- **Link:** [doi:10.1371/journal.pbio.2006732](https://doi.org/10.1371/journal.pbio.2006732) · open (PMC6395010)
- **Folder:** `aimon-2019` · [[Aimon 2019]]
- B · article
- For: [[Q016 resting state|Q016]], [[limitations#^C6|C6]]

#### [ ] Mann 2021

Mann K et al. Coupling of activity, metabolism and behaviour across the Drosophila brain. *Nature*, 2021.

- **Link:** [doi:10.1038/s41586-021-03497-0](https://doi.org/10.1038/s41586-021-03497-0) · open (PMC10544789)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41586-021-03497-0): the text is in.
- **Folder:** `mann-2021` · [[Mann 2021]]
- B · article
- For: [[Q016 resting state|Q016]], [[limitations#^G3|G3]], [[limitations#^D2|D2]]

#### [ ] Future volitional action 2023

Authors not given by the tool. Neural correlates of future volitional action in Drosophila. *bioRxiv*, 2023.

- **Link:** [doi:10.1101/2023.09.08.556917](https://doi.org/10.1101/2023.09.08.556917) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2023.09.08.556917): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `future-volitional-action-2023` · [[Future volitional action 2023]]
- B · preprint
- For: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[Q006 steering bias|Q006]]

#### [ ] Zucker-Scharff 2026

Zucker-Scharff I et al. Unique neural activity states predict action selection in response to visual threat. *Curr Biol*, 2026.

- **Link:** [doi:10.1016/j.cub.2026.07.077](https://doi.org/10.1016/j.cub.2026.07.077) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2026.07.077): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `zucker-scharff-2026` · [[Zucker-Scharff 2026]]
- B · article
- For: [[Q008 escape direction|Q008]], [[Q020 alarm and landing|Q020]], [[limitations#^L2|L2]], experiment library

#### [ ] Gauthey 2026

Gauthey W et al. High-speed whole-brain imaging in Drosophila. *Nat Commun*, 2026.

- **Link:** [doi:10.1038/s41467-026-72437-1](https://doi.org/10.1038/s41467-026-72437-1) · open (PMC13328740)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.5281/zenodo.17613016: Zenodo record 17613016: not fetched: 3 files, 34.5 GB, over the limit of 15 GB for one deposit; 10.5281/zenodo.17618684: Zenodo record 17618684: not fetched: 1 files, 45.4 GB, over the limit of 15 GB for one deposit.
- **Folder:** `gauthey-2026` · [[Gauthey 2026]]
- B · article
- For: [[Q016 resting state|Q016]], [[Q030 the tick|Q030]], [[limitations#^L8|L8]]

#### [ ] Lin 2022

Albert Lin et al. Imaging whole-brain activity to understand behaviour. *Nature Reviews Physics*, 2022.

- **Link:** [doi:10.1038/s42254-022-00430-w](https://doi.org/10.1038/s42254-022-00430-w) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1038/s42254-022-00430-w): the text is in.
- **Folder:** `lin-2022` · [[Lin 2022]]
- C · review
- For: [[Q016 resting state|Q016]]

### Sleep, arousal and field potentials

#### [ ] Nitz 2002

Nitz DA et al. Electrophysiological correlates of rest and activity in Drosophila melanogaster. *Curr Biol*, 2002.

- **Link:** [doi:10.1016/s0960-9822(02)01300-3](https://doi.org/10.1016/s0960-9822(02)01300-3) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/s0960-9822(02): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `nitz-2002` · [[Nitz 2002]]
- B · article
- For: [[Q016 resting state|Q016]], [[limitations#^D2|D2]]

#### [x] Yap 2017

Yap MHW et al. Oscillatory brain activity in spontaneous and induced sleep stages in flies. *Nat Commun*, 2017.

- **Link:** [doi:10.1038/s41467-017-02024-y](https://doi.org/10.1038/s41467-017-02024-y) · open (PMC5704022)
- **Folder:** `yap-2017` · [[Yap 2017]]
- B · article
- For: [[Q016 resting state|Q016]], [[limitations#^D2|D2]]

#### [ ] Tainton-Heap 2020

Tainton-Heap LAL et al. A Paradoxical Kind of Sleep in Drosophila melanogaster. *Curr Biol*, 2020.

- **Link:** [doi:10.1016/j.cub.2020.10.081](https://doi.org/10.1016/j.cub.2020.10.081) · open (PMC8993047)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2020.10.081): the text is in.
- **Folder:** `tainton-heap-2020` · [[Tainton-Heap 2020]]
- B · article
- For: [[Q016 resting state|Q016]], [[limitations#^D2|D2]]

### Firing of identified neurons at rest and in behaviour

#### [x] Aymanns 2022

Aymanns F, Chen CL, Ramdya P. Descending neuron population dynamics during odor-evoked and spontaneous limb-dependent behaviors. *Elife*, 2022.

- **Link:** [doi:10.7554/elife.81527](https://doi.org/10.7554/eLife.81527) · open (PMC9605690)
- **Folder:** `aymanns-2022` · [[Aymanns 2022]]
- A · article
- For: [[Q016 resting state|Q016]], [[limitations#^F1|F1]], [[limitations#^D1|D1]], [[Q006 steering bias|Q006]], [[Q009 image motion response|Q009]], [[limitations#^C6|C6]], experiment library

#### [ ] Chen 2023

Chen CL et al. Ascending neurons convey behavioral state to integrative sensory and action selection brain regions. *Nat Neurosci*, 2023.

- **Link:** [doi:10.1038/s41593-023-01281-z](https://doi.org/10.1038/s41593-023-01281-z) · open (PMC10076225)
- **Still wanted (2026-11-18, after an unattended fetch):** https://github.com/NeLy-EPFL/Ascending_neuron_screen_analysis_pipelineAxoID: not cloned (it may be private or gone): https://github.com/NeLy-EPFL/Ascending_neuron_screen_analysis_pipelineAxoID.
- **Folder:** `chen-2023` · [[Chen 2023]]
- A · article
- For: [[limitations#^E6|E6]], [[limitations#^E8|E8]], [[Q002 leg contact and flight|Q002]], [[Q016 resting state|Q016]], [[limitations#^E4|E4]], experiment library

#### [x] Babski 2024

Babski H, Codianni M, Bhandawat V. Octopaminergic descending neurons in Drosophila: Connectivity, tonic activity and relation to locomotion. *Heliyon*, 2024.

- **Link:** [doi:10.1016/j.heliyon.2024.e29952](https://doi.org/10.1016/j.heliyon.2024.e29952) · open (PMC11064449)
- **Folder:** `babski-2024` · [[Babski 2024]]
- A · article
- For: [[Q016 resting state|Q016]], [[limitations#^B8|B8]], [[limitations#^D2|D2]], [[limitations#^D1|D1]], [[limitations#^B6|B6]], [[Q020 alarm and landing|Q020]], plan phase 10

#### [ ] Turner 2007

Turner GC, Bazhenov M, Laurent G. Olfactory representations by Drosophila mushroom body neurons. *J Neurophysiol*, 2007.

- **Link:** [doi:10.1152/jn.01283.2007](https://doi.org/10.1152/jn.01283.2007) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.01283.2007): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `turner-2007` · [[Turner 2007]]
- A · article
- For: [[limitations#^B1|B1]], [[Q016 resting state|Q016]], [[limitations#^D3|D3]], plan phase 9, B (neuron parameters)

#### [ ] Hallem 2006

Hallem EA, Carlson JR. Coding of odors by a receptor repertoire. *Cell*, 2006.

- **Link:** [doi:10.1016/j.cell.2006.01.050](https://doi.org/10.1016/j.cell.2006.01.050) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cell.2006.01.050): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `hallem-2006` · [[Hallem 2006]]
- A · article
- For: [[Q016 resting state|Q016]], [[limitations#^B8|B8]], [[limitations#^E10|E10]], [[limitations#^L4|L4]], experiment library

#### [ ] Mamiya 2018

Mamiya A, Gurung P, Tuthill JC. Neural Coding of Leg Proprioception in Drosophila. *Neuron*, 2018.

- **Link:** [doi:10.1016/j.neuron.2018.09.009](https://doi.org/10.1016/j.neuron.2018.09.009) · open (PMC6481666)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (4 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2018.09.009): the text is in.
- **Folder:** `mamiya-2018` · [[Mamiya 2018]]
- A · article
- For: [[limitations#^E8|E8]], [[Q002 leg contact and flight|Q002]], [[Q016 resting state|Q016]], [[Q028 leg motor neurons|Q028]]

#### [ ] Sheeba 2007

Sheeba V et al. Circadian- and light-dependent regulation of resting membrane potential and spontaneous action potential firing of Drosophila circadian pacemaker neurons. *J Neurophysiol*, 2007.

- **Link:** [doi:10.1152/jn.00930.2007](https://doi.org/10.1152/jn.00930.2007) · open (PMC2692874)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.00930.2007): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `sheeba-2007` · [[Sheeba 2007]]
- A · article
- For: [[limitations#^B8|B8]], [[Q016 resting state|Q016]], [[limitations#^D2|D2]]

#### [x] Ichinose 2017

Ichinose T, Tanimoto H, Yamagata N. Behavioral Modulation by Spontaneous Activity of [[dopamine|Dopamine]] Neurons. *Front Syst Neurosci*, 2017.

- **Link:** [doi:10.3389/fnsys.2017.00088](https://doi.org/10.3389/fnsys.2017.00088) · open (PMC5732226)
- **Folder:** `ichinose-2017` · [[Ichinose 2017]]
- B · review
- For: [[Q016 resting state|Q016]], [[limitations#^B8|B8]], [[limitations#^D2|D2]]

#### [ ] Ho 2022

Ho MCW et al. Sleep need-dependent changes in functional connectivity facilitate transmission of homeostatic sleep drive. *Curr Biol*, 2022.

- **Link:** [doi:10.1016/j.cub.2022.09.048](https://doi.org/10.1016/j.cub.2022.09.048) · open (PMC9691613)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2022.09.048): the text is in.
- **Folder:** `ho-2022` · [[Ho 2022]]
- B · article
- For: [[Q016 resting state|Q016]], [[limitations#^B4|B4]], [[limitations#^D2|D2]]

### Timing inside the nervous system (for the table of delays)

*Listed elsewhere on this page: [[von Reyn 2014]] (under Start here).*

#### [x] Kadas 2019

Kadas D, Duch C, Consoulas C. Postnatal Increases in Axonal Conduction Velocity of an Identified Drosophila Interneuron Require Fast Sodium, L-Type Calcium and Shaker Potassium Channels. *eNeuro*, 2019.

- **Link:** [doi:10.1523/eneuro.0181-19.2019](https://doi.org/10.1523/ENEURO.0181-19.2019) · open (PMC6709211)
- **Folder:** `kadas-2019` · [[Kadas 2019]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^B4|B4]], [[limitations#^K1|K1]], [[limitations#^D5|D5]]

#### [x] Augustin 2019

Augustin H, Zylbertal A, Partridge L. A Computational Model of the Escape Response Latency in the Giant Fiber System of Drosophila melanogaster. *eNeuro*, 2019.

- **Link:** [doi:10.1523/eneuro.0423-18.2019](https://doi.org/10.1523/ENEURO.0423-18.2019) · open (PMC6469880)
- **Folder:** `augustin-2019` · [[Augustin 2019]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[limitations#^B6|B6]], [[Q018 giant fiber 130 hz|Q018]], model

#### [ ] Ache 2019

Ache JM et al. Neural Basis for Looming Size and Velocity Encoding in the Drosophila Giant Fiber Escape Pathway. *Curr Biol*, 2019.

- **Link:** [doi:10.1016/j.cub.2019.01.079](https://doi.org/10.1016/j.cub.2019.01.079) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2019.01.079): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ache-2019` · [[Ache 2019]]
- A · article
- For: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^E2|E2]], [[Q008 escape direction|Q008]], [[limitations#^F6|F6]], experiment library, model. (Key has a "b" because the project already cites another Ache et al. 2019.)

#### [ ] von Reyn 2017

von Reyn CR et al. Feature Integration Drives Probabilistic Behavior in the Drosophila Escape Response. *Neuron*, 2017.

- **Link:** [doi:10.1016/j.neuron.2017.05.036](https://doi.org/10.1016/j.neuron.2017.05.036) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2017.05.036): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `von-reyn-2017` · [[von Reyn 2017]]
- A · article
- For: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^E2|E2]], [[limitations#^F5|F5]], [[limitations#^F6|F6]], [[limitations#^L4|L4]], experiment library

#### [x] Gaudry 2012

Gaudry Q et al. Asymmetric neurotransmitter release enables rapid odour lateralization in Drosophila. *Nature*, 2012.

- **Link:** [doi:10.1038/nature11747](https://doi.org/10.1038/nature11747) · open (PMC3590906)
- **Folder:** `gaudry-2012` · [[Gaudry 2012]]
- B · article
- For: [[Q030 the tick|Q030]], [[Q005 one sided sugar response|Q005]], [[limitations#^K2|K2]], [[limitations#^B4|B4]], [[limitations#^A1|A1]]

## 3. Neurons and synapses: biophysics, transmitters, modulation, timing

### Measured electrical properties of identified neurons, and compartmental models

#### [ ] Azevedo 2020

Azevedo AW et al. A size principle for recruitment of Drosophila leg motor neurons. *eLife*, 2020.

- **Link:** [doi:10.7554/elife.56754](https://doi.org/10.7554/eLife.56754) · open (PMC7347388)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.76hdr7stb: not fetched: Dryad hands files out to a browser only.
- **Folder:** `azevedo-2020` · [[Azevedo 2020]]
- A · article
- For: [[limitations#^B1|B1]], [[Q028 leg motor neurons|Q028]], [[Q016 resting state|Q016]], body, [[Q030 the tick|Q030]], [[limitations#^H4|H4]], experiment library

#### [x] Groschner 2022

Groschner LN et al. A biophysical account of multiplication by a single neuron. *Nature*, 2022.

- **Link:** [doi:10.1038/s41586-022-04428-3](https://doi.org/10.1038/s41586-022-04428-3) · open (PMC8891015)
- **Folder:** `groschner-2022` · [[Groschner 2022]]
- A · article
- For: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[limitations#^B5|B5]], experiment library, [[limitations#^B8|B8]], [[limitations#^E1|E1]], [[Q016 resting state|Q016]], model

#### [ ] Behnia 2014

Behnia R et al. Processing properties of ON and OFF pathways for Drosophila motion detection. *Nature*, 2014.

- **Link:** [doi:10.1038/nature13427](https://doi.org/10.1038/nature13427) · open (PMC4243710)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1038/nature13427): the text is in.
- **Folder:** `behnia-2014` · [[Behnia 2014]]
- A · article
- For: [[limitations#^B2|B2]], [[Q030 the tick|Q030]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], [[limitations#^E1|E1]], [[limitations#^E3|E3]], model

#### [ ] Inada 2017

Inada K, Tsuchimoto Y, Kazama H. Origins of Cell-Type-Specific Olfactory Processing in the Drosophila Mushroom Body Circuit. *Neuron*, 2017.

- **Link:** [doi:10.1016/j.neuron.2017.06.039](https://doi.org/10.1016/j.neuron.2017.06.039) · unknown (no PMC id)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2017.06.039): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `inada-2017` · [[Inada 2017]]
- B · article
- For: [[limitations#^B1|B1]]

#### [x] Groschner 2018

Groschner LN et al. Dendritic Integration of Sensory Evidence in Perceptual Decision-Making. *Cell*, 2018.

- **Link:** [doi:10.1016/j.cell.2018.03.075](https://doi.org/10.1016/j.cell.2018.03.075) · open (PMC5947940)
- **Folder:** `groschner-2018` · [[Groschner 2018]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B6|B6]]

### Neurons that do not spike: graded transmission and how it is modelled

#### [x] Zheng 2006

Zheng L et al. Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila. *The Journal of general physiology*, 2006.

- **Link:** [doi:10.1085/jgp.200509470](https://doi.org/10.1085/jgp.200509470) · open (PMC2151524)
- **Folder:** `zheng-2006` · [[Zheng 2006]]
- A · article
- For: [[limitations#^B2|B2]], [[Q030 the tick|Q030]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], [[limitations#^E3|E3]], [[limitations#^A3|A3]], model

#### [ ] Agrawal 2020

Agrawal S et al. Central processing of leg proprioception in Drosophila. *eLife*, 2020.

- **Link:** [doi:10.7554/elife.60299](https://doi.org/10.7554/eLife.60299) · open (PMC7752136)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.k3j9kd55t: not fetched: Dryad hands files out to a browser only.
- **Folder:** `agrawal-2020` · [[Agrawal 2020]]
- A · article
- For: [[limitations#^B2|B2]], [[Q028 leg motor neurons|Q028]], experiment library, [[limitations#^E8|E8]], [[Q002 leg contact and flight|Q002]]

#### [x] Borst 2025

Borst A. Differential temporal filtering in the fly optic lobe. *Journal of computational neuroscience*, 2025.

- **Link:** [doi:10.1007/s10827-025-00914-5](https://doi.org/10.1007/s10827-025-00914-5) · open (PMC12672718)
- **Folder:** `borst-2025` · [[Borst 2025]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], model

#### [x] Vieira 2026

Vieira RM et al. Distribution and voltage dependence of ion channels shape single-neuron computations. *Proceedings of the National Academy of Sciences of the United States of America*, 2026.

- **Link:** [doi:10.1073/pnas.2610600123](https://doi.org/10.1073/pnas.2610600123) · open (PMC13643278)
- **Folder:** `vieira-2026` · [[Vieira 2026]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^B3|B3]], model

#### [-] Laughlin 1987

Laughlin SB, Howard J, Blakeslee B. Synaptic limitations to contrast coding in the retina of the blowfly Calliphora. *Proceedings of the Royal Society of London. Series B, Biological sciences* 231(1265):437-67, 1987.

- **Why:** The relation between a photoreceptor's voltage and the lamina cell's response at the first synapse, in the blowfly: by its abstract, the shape of that curve, its gain, and that the curve is kept centred on the mean response to the background. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1098/rspb.1987.0054](https://doi.org/10.1098/rspb.1987.0054) · unknown (no PMC id in PubMed)
- **Not obtainable** (the user, 2026-11-24): behind the publisher's paywall; a public index of works (OpenAlex) lists no open copy. Only its abstract was read ([[references]]). [[Juusola 1995a]] was read and Weckström 2010 (below) listed in its place for the same synapse.
- **Folder:** `laughlin-1987`
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], model

#### [-] Uusitalo 1995a

Uusitalo RO, Juusola M, Kouvalainen E, Weckström M. Tonic transmitter release in a graded potential synapse. *Journal of Neurophysiology* 74(1):470-3, 1995.

- **Why:** Whether a fly's photoreceptor releases in the dark, and how far below its resting potential release stops: by its abstract, both are measured. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1152/jn.1995.74.1.470](https://doi.org/10.1152/jn.1995.74.1.470) · unknown (no PMC id in PubMed)
- **Not obtainable** (the user, 2026-11-24): behind the publisher's paywall; a public index of works (OpenAlex) lists no open copy. Only its abstract was read ([[references]]). Uusitalo 2000 (below), by the same authors on the same synapse, is listed in its place.
- **Folder:** `uusitalo-1995a`
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]], model

#### [x] Juusola 1995a

Juusola M, Uusitalo RO, Weckström M. Transfer of graded potentials at the photoreceptor-interneuron synapse. *The Journal of General Physiology* 105(1):117-48, 1995.

- **Why:** Recordings on both sides of the first synapse in the blowfly at backgrounds over six decades of light: how its gain and its filtering change with the light level, and a model of release at rest. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1085/jgp.105.1.117](https://doi.org/10.1085/jgp.105.1.117) · open (PMC2216927)
- **Folder:** `juusola-1995a` · [[Juusola 1995a]]
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], model

#### [ ] Juusola 1995b

Juusola M, Weckström M, Uusitalo RO, Korenberg MJ, French AS. Nonlinear models of the first synapse in the light-adapted fly retina. *Journal of Neurophysiology* 74(6):2538-47, 1995.

- **Why:** The same synapse as a nonlinear system at eight light levels: by its abstract, what kind of cascade describes it and how its gain falls with light adaptation. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1152/jn.1995.74.6.2538](https://doi.org/10.1152/jn.1995.74.6.2538) · unknown (no PMC id in PubMed)
- **Folder:** `juusola-1995b`
- B · article
- For: [[Q032 where a graded cell rests|Q032]], model

#### [ ] Juusola 1996

Juusola M, French AS, Uusitalo RO, Weckström M. Information processing by graded-potential transmission through tonically active synapses. *Trends in Neurosciences* 19(7):292-7, 1996.

- **Why:** A review of synapses between neurons that do not spike, and of adaptation at them. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1016/S0166-2236(96)10028-X](https://doi.org/10.1016/S0166-2236(96)10028-X) · unknown (no PMC id in PubMed)
- **Folder:** `juusola-1996`
- B · review
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]]

#### [ ] Stuart 2007

Stuart AE, Borycz J, Meinertzhagen IA. The dynamics of signaling at the histaminergic photoreceptor synapse of arthropods. *Progress in Neurobiology* 82(4):202-27, 2007.

- **Why:** A review of the photoreceptor's histamine synapse: release, the chloride channel it opens, and how histamine is cleared and recycled. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1016/j.pneurobio.2007.03.006](https://doi.org/10.1016/j.pneurobio.2007.03.006) · unknown (no PMC id in PubMed)
- **Folder:** `stuart-2007`
- B · review
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]]

#### [ ] Hardie 1989

Hardie RC. A histamine-activated chloride channel involved in neurotransmission at a photoreceptor synapse. *Nature* 339(6227):704-6, 1989.

- **Why:** The histamine receptor of the blowfly's lamina cells as a chloride channel: the measurement behind the sign the presets give histamine. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1038/339704a0](https://doi.org/10.1038/339704a0) · unknown (no PMC id in PubMed)
- **Folder:** `hardie-1989`
- B · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B5|B5]]

#### [ ] Weckström 2010

Weckström M, Laughlin S. Extracellular potentials modify the transfer of information at photoreceptor output synapses in the blowfly compound eye. *The Journal of Neuroscience* 30(28):9557-66, 2010.

- **Why:** Stands in for Laughlin 1987, which is behind a paywall, and is by one of its authors: by its abstract, the first synapse's high gain, what keeps release going in the dark (the space outside the terminals sits 30 mV below the retina), and how the potential of that space re-sets the synapse's working range as the light changes. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1523/JNEUROSCI.6122-09.2010](https://doi.org/10.1523/JNEUROSCI.6122-09.2010) · free to read in a browser at PubMed Central (PMC6632427); the library's own interface says the publisher does not allow the full text to be downloaded by a program (2026-11-24), so it is for the user to save
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.6122-09.2010): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `weckstrom-2010` · [[Weckstrom 2010]]
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], model

#### [ ] Uusitalo 2000

Uusitalo RO, Weckström M. Potentiation in the first visual synapse of the fly compound eye. *Journal of Neurophysiology* 83(4):2103-12, 2000.

- **Why:** Stands in for Uusitalo 1995a, by the same authors on the same synapse of the blowfly: by its abstract, release in the dark, adaptation to long backgrounds, and a shift of the chloride equilibrium potential of the lamina cell after bright light. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1152/jn.2000.83.4.2103](https://doi.org/10.1152/jn.2000.83.4.2103) · unknown (no PMC id in PubMed; a public index of works lists a free copy at the publisher)
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.2000.83.4.2103): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `uusitalo-2000` · [[Uusitalo 2000]]
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]], [[limitations#^B12|B12]]

#### [ ] Rusanen 2016

Rusanen J, Weckström M. Frequency-selective transmission of graded signals in large monopolar neurons of blowfly Calliphora vicina compound eye. *Journal of Neurophysiology* 115(4):2052-64, 2016.

- **Why:** The lamina cells' own membrane in the blowfly, recorded in the dark at the synaptic zone and in the axon: potassium conductances by cell type (L1/2 against L3) and what they do to a graded signal on its way to the medulla. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1152/jn.00747.2015](https://doi.org/10.1152/jn.00747.2015) · free to read in a browser at PubMed Central (PMC4869513); the library's own interface says the publisher does not allow the full text to be downloaded by a program (2026-11-24), so it is for the user to save
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.00747.2015): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `rusanen-2016` · [[Rusanen 2016]]
- B · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B1|B1]], [[limitations#^B2|B2]]

#### [x] Mansour 2026

Mansour N, Takalo J, Kemppainen J, et al., Juusola M. Synaptic high-frequency jumping synchronises vision to high-speed behaviour. *Nature Communications* 17(1):3863, 2026.

- **Why:** Recordings from photoreceptors and lamina cells of the housefly with a model of the synapse between them: by its abstract, how the transfer shifts to higher frequencies during fast motion. Title, authors and journal as a public index of works (OpenAlex) gives them for the DOI (2026-11-24); the author list there has 22 names.
- **Link:** [doi:10.1038/s41467-026-72509-2](https://doi.org/10.1038/s41467-026-72509-2) · open (the journal)
- **Folder:** `mansour-2026` · [[Mansour 2026]]
- B · article
- For: [[Q032 where a graded cell rests|Q032]], model

#### [ ] Kashef 2026a

Kashef GM, de Ruyter van Steveninck RR. Efficient transmission in the blowfly early visual synapses through the regularization of vesicle release. *bioRxiv*, 2026.

- **Why:** How many vesicles the first synapse of the blowfly would have to release to carry the signal the lamina cell shows, and what that says about release in a tonic synapse. Title and authors as a public index of works (OpenAlex) gives them for the DOI (2026-11-24). Not peer reviewed.
- **Link:** [doi:10.64898/2026.06.11.731739](https://doi.org/10.64898/2026.06.11.731739) · open (bioRxiv)
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.64898/2026.06.11.731739): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kashef-2026a` · [[Kashef 2026a]]
- B · preprint
- For: [[Q032 where a graded cell rests|Q032]], model

#### [ ] Kashef 2026b

Kashef GM, de Ruyter van Steveninck RR. A phenomenological model of synaptic activity in the blowfly lamina. *bioRxiv*, 2026.

- **Why:** A model of release at the first synapse of the blowfly and of the potential outside the terminals, from the same authors. Title and authors as a public index of works (OpenAlex) gives them for the DOI (2026-11-24). Not peer reviewed.
- **Link:** [doi:10.64898/2026.11.01.763551](https://doi.org/10.64898/2026.11.01.763551) · open (bioRxiv)
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.64898/2026.11.01.763551): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kashef-2026b` · [[Kashef 2026b]]
- B · preprint
- For: [[Q032 where a graded cell rests|Q032]], model

#### [ ] Laughlin 1989

Laughlin SB, Osorio D. Mechanisms for neural signal enhancement in the blowfly compound eye. *Journal of Experimental Biology* 144(1):113-146, 1989.

- **Why:** Named by [[Juusola 1995a]] as the source for what light increments and decrements do to release from the photoreceptor terminals, and for whether the total released changes with light adaptation. Title, authors and journal as a public index of works (OpenAlex) gives them for the DOI (2026-11-24); not read.
- **Link:** [doi:10.1242/jeb.144.1.113](https://doi.org/10.1242/jeb.144.1.113) · unknown: that index lists no open copy; from memory the journal lets its older volumes be read freely, which was not checked
- **Folder:** `laughlin-1989`
- B · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]]

### Synaptic physiology, electrical synapses, and delays

*Listed elsewhere on this page: [[Karashchuk 2025]] (under Start here).*

#### [x] Nagel 2015

Nagel KI, Hong EJ, Wilson RI. Synaptic and circuit mechanisms promoting broadband transmission of olfactory stimulus dynamics. *Nature neuroscience*, 2015.

- **Link:** [doi:10.1038/nn.3895](https://doi.org/10.1038/nn.3895) · open (PMC4289142)
- **Folder:** `nagel-2015` · [[Nagel 2015]]
- A · article
- For: [[limitations#^B6|B6]], [[limitations#^B10|B10]], model

#### [ ] Tanouye 1980

Tanouye MA, Wyman RJ. Motor outputs of giant nerve fiber in Drosophila. *Journal of neurophysiology*, 1980.

- **Link:** [doi:10.1152/jn.1980.44.2.405](https://doi.org/10.1152/jn.1980.44.2.405) · unknown (no PMC id)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.1980.44.2.405): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `tanouye-1980` · [[Tanouye 1980]]
- A · article
- For: [[Q030 the tick|Q030]], [[Q018 giant fiber 130 hz|Q018]], [[limitations#^K1|K1]], [[limitations#^F6|F6]]

#### [x] Martelli 2019

Martelli C, Fiala A. Slow presynaptic mechanisms that mediate adaptation in the olfactory pathway of Drosophila. *eLife*, 2019.

- **Link:** [doi:10.7554/elife.43735](https://doi.org/10.7554/eLife.43735) · open (PMC6581506)
- **Folder:** `martelli-2019` · [[Martelli 2019]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^B10|B10]]

#### [ ] Gu 2006

Gu H, O'Dowd DK. Cholinergic synaptic transmission in adult Drosophila Kenyon cells in situ. *The Journal of neuroscience*, 2006.

- **Link:** [doi:10.1523/jneurosci.4109-05.2006](https://doi.org/10.1523/JNEUROSCI.4109-05.2006) · open (PMC6674319)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.4109-05.2006): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `gu-2006` · [[Gu 2006]]
- B · article
- For: [[limitations#^B4|B4]], [[limitations#^B8|B8]]

#### [ ] Lee 2003

Lee D, Su H, O'Dowd DK. [[GABA]] receptors containing Rdl subunits mediate fast inhibitory synaptic transmission in Drosophila neurons. *The Journal of neuroscience*, 2003.

- **Link:** [doi:10.1523/jneurosci.23-11-04625.2003](https://doi.org/10.1523/JNEUROSCI.23-11-04625.2003) · open (PMC6740792)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.23-11-04625.2003): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lee-2003` · [[Lee 2003]]
- B · article
- For: [[limitations#^B4|B4]], [[limitations#^B5|B5]]

### Sign of transmission by receptor, cotransmission, and receptor expression by cell type

#### [ ] Karuppudurai 2014

Karuppudurai T et al. A hard-wired glutamatergic circuit pools and relays UV signals to mediate spectral preference in Drosophila. *Neuron*, 2014.

- **Link:** [doi:10.1016/j.neuron.2013.12.010](https://doi.org/10.1016/j.neuron.2013.12.010) · open (PMC3920195)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2013.12.010): the text is in.
- **Folder:** `karuppudurai-2014` · [[Karuppudurai 2014]]
- A · article
- For: [[limitations#^B5|B5]], experiment library

#### [ ] Olsen 2008

Olsen SR, Wilson RI. Lateral presynaptic inhibition mediates gain control in an olfactory circuit. *Nature*, 2008.

- **Link:** [doi:10.1038/nature06864](https://doi.org/10.1038/nature06864) · open (PMC2824883)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nature06864): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `olsen-2008` · [[Olsen 2008]]
- A · article
- For: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^B7|B7]], [[Q012 lln1 bc sign|Q012]], [[Q014 cause of runaway|Q014]], [[limitations#^C5|C5]], findings 13

#### [x] Neurotransmitter ground truth

flyconnectome (GitHub organisation; the page names no individual authors). drosophila_neurotransmitters: neurotransmitter ground truth. *GitHub repository*, begun July 2024 by the page's account.

- **Link:** [github.com/flyconnectome/drosophila_neurotransmitters](https://github.com/flyconnectome/drosophila_neurotransmitters) · open (GitHub, CC-BY-4.0)
- **Folder:** `neurotransmitter-ground-truth` · [[Neurotransmitter ground truth]]
- A · dataset
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], plan phase 10

#### [x] Neuropeptide annotation

flyconnectome (GitHub organisation, reached at the funkelab address its sister repository gives; no individual authors named). drosophila_neuropeptides: neuropeptide annotation of connectome cell types. *GitHub repository*, year not given on the page.

- **Link:** [github.com/funkelab/drosophila_neuropeptides](https://github.com/funkelab/drosophila_neuropeptides) · open (GitHub, CC-BY-4.0)
- **Folder:** `neuropeptide-annotation` · [[Neuropeptide annotation]]
- A · dataset
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]], plan phase 10

#### [x] Molina-Obando 2019

Molina-Obando S et al. ON selectivity in the Drosophila visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition. *eLife*, 2019.

- **Link:** [doi:10.7554/elife.49373](https://doi.org/10.7554/eLife.49373) · open (PMC6845231)
- **Folder:** `molina-obando-2019` · [[Molina-Obando 2019]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], experiment library

#### [ ] Li 2016

Li Y et al. Novel Functional Properties of Drosophila CNS [[glutamate|Glutamate]] Receptors. *Neuron*, 2016.

- **Link:** [doi:10.1016/j.neuron.2016.10.058](https://doi.org/10.1016/j.neuron.2016.10.058) · open (PMC5145767)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2016.10.058): the text is in.
- **Folder:** `li-2016` · [[Li 2016]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^B4|B4]]

#### [ ] McCarthy 2011

McCarthy EV et al. Synchronized bilateral synaptic inputs to Drosophila melanogaster neuropeptidergic rest/arousal neurons. *The Journal of neuroscience*, 2011.

- **Link:** [doi:10.1523/jneurosci.2017-10.2011](https://doi.org/10.1523/JNEUROSCI.2017-10.2011) · open (PMC3125135)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1523/JNEUROSCI.2017-10.2011): the text is in.
- **Folder:** `mccarthy-2011` · [[McCarthy 2011]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^B8|B8]]

#### [x] Rozenfeld 2019

Rozenfeld E, Lerner H, Parnas M. Muscarinic Modulation of Antennal Lobe GABAergic Local Neurons Shapes Odor Coding and Behavior. *Cell reports*, 2019.

- **Link:** [doi:10.1016/j.celrep.2019.10.125](https://doi.org/10.1016/j.celrep.2019.10.125) · open (PMC6900217)
- **Folder:** `rozenfeld-2019` · [[Rozenfeld 2019]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[Q012 lln1 bc sign|Q012]]

#### [x] Oh 2013

Oh Y et al. Histamine-HisCl1 receptor axis regulates wake-promoting signals in Drosophila melanogaster. *PloS one*, 2013.

- **Link:** [doi:10.1371/journal.pone.0068269](https://doi.org/10.1371/journal.pone.0068269) · open (PMC3700972)
- **Folder:** `oh-2013` · [[Oh 2013]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^D2|D2]]

### Slow modulation: dopamine, serotonin, octopamine, tyramine

#### [ ] Suver 2012

Suver MP, Mamiya A, Dickinson MH. [[octopamine|Octopamine]] neurons mediate flight-induced modulation of visual processing in Drosophila. *Current biology*, 2012.

- **Link:** [doi:10.1016/j.cub.2012.10.034](https://doi.org/10.1016/j.cub.2012.10.034) · unknown (no PMC id)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2012.10.034): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `suver-2012` · [[Suver 2012]]
- A · article
- For: [[limitations#^B6|B6]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library, [[Q020 alarm and landing|Q020]]

#### [x] Pimentel 2016

Pimentel D et al. Operation of a homeostatic sleep switch. *Nature*, 2016.

- **Link:** [doi:10.1038/nature19055](https://doi.org/10.1038/nature19055) · open (PMC4998959)
- **Folder:** `pimentel-2016` · [[Pimentel 2016]]
- A · article
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]], [[limitations#^B1|B1]], plan phase 10, B (neuron parameters)

#### [ ] Yang 2015

Yang Z et al. [[octopamine|Octopamine]] mediates starvation-induced hyperactivity in adult Drosophila. *Proceedings of the National Academy of Sciences of the United States of America*, 2015.

- **Link:** [doi:10.1073/pnas.1417838112](https://doi.org/10.1073/pnas.1417838112) · open (PMC4413307)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1417838112): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `yang-2015` · [[Yang 2015]]
- A · article
- For: [[limitations#^D1|D1]], [[limitations#^D2|D2]], [[Q016 resting state|Q016]], experiment library

#### [ ] Inagaki 2012

Inagaki HK et al. Visualizing neuromodulation in vivo: TANGO-mapping of [[dopamine]] signaling reveals appetite control of sugar sensing. *Cell*, 2012.

- **Link:** [doi:10.1016/j.cell.2011.12.022](https://doi.org/10.1016/j.cell.2011.12.022) · open (PMC3295637)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2011.12.022): the text is in.
- **Folder:** `inagaki-2012` · [[Inagaki 2012]]
- A · article
- For: [[limitations#^D2|D2]], [[limitations#^B6|B6]], E (taste), experiment library, plan phase 10, [[Q026 leg sugar goes nowhere|Q026]]

#### [x] Rosikon 2023

Rosikon KD, Bone MC, Lawal HO. Regulation and modulation of biogenic amine neurotransmission in Drosophila and Caenorhabditis elegans. *Frontiers in physiology*, 2023.

- **Link:** [doi:10.3389/fphys.2023.970405](https://doi.org/10.3389/fphys.2023.970405) · open (PMC9978017)
- **Folder:** `rosikon-2023` · [[Rosikon 2023]]
- B · review
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]], plan phase 10

#### [ ] Palacios Castillo 2026

Palacios Castillo LM et al. Cellular and functional dissection of the octopaminergic and tyraminergic system in the Drosophila brain. *Current biology*, 2026.

- **Link:** [doi:10.1016/j.cub.2026.07.076](https://doi.org/10.1016/j.cub.2026.07.076) · open (PMC13523668)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (6 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2026.07.076): the text is in.
- **Folder:** `palacios-castillo-2026` · [[Palacios Castillo 2026]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^A3|A3]], experiment library

#### [x] Strother 2018

Strother JA et al. Behavioral state modulates the ON visual motion pathway of Drosophila. *Proceedings of the National Academy of Sciences of the United States of America*, 2018.

- **Link:** [doi:10.1073/pnas.1703090115](https://doi.org/10.1073/pnas.1703090115) · open (PMC5776785)
- **Folder:** `strother-2018` · [[Strother 2018]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library

#### [ ] Schützler 2019

Schützler N et al. Tyramine action on motoneuron excitability and adaptable tyramine/[[octopamine]] ratios adjust Drosophila locomotion to nutritional state. *Proceedings of the National Academy of Sciences of the United States of America*, 2019.

- **Link:** [doi:10.1073/pnas.1813554116](https://doi.org/10.1073/pnas.1813554116) · open (PMC6397572)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1813554116): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `schutzler-2019` · [[Schutzler 2019]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]], [[limitations#^D1|D1]]

#### [ ] Howard 2019

Howard CE et al. Serotonergic Modulation of Walking in Drosophila. *Current biology*, 2019.

- **Link:** [doi:10.1016/j.cub.2019.10.042](https://doi.org/10.1016/j.cub.2019.10.042) · open (PMC6935052)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2019.10.042): the text is in.
- **Folder:** `howard-2019` · [[Howard 2019]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D1|D1]], experiment library

#### [ ] Marella 2012

Marella S, Mann K, Scott K. Dopaminergic modulation of sucrose acceptance behavior in Drosophila. *Neuron*, 2012.

- **Link:** [doi:10.1016/j.neuron.2011.12.032](https://doi.org/10.1016/j.neuron.2011.12.032) · open (PMC3310174)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2011.12.032): the text is in.
- **Folder:** `marella-2012` · [[Marella 2012]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library

#### [ ] Bonanno 2024

Bonanno SL et al. Constitutive and Conditional Epitope Tagging of Endogenous G-Protein-Coupled Receptors in Drosophila. *The Journal of neuroscience*, 2024.

- **Link:** [doi:10.1523/jneurosci.2377-23.2024](https://doi.org/10.1523/JNEUROSCI.2377-23.2024) · open (PMC11326870)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.2377-23.2024): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bonanno-2024` · [[Bonanno 2024]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^A3|A3]]

### Slow modulation: neuropeptides, internal state, and what the connectome does not show

#### [ ] Nässel 2019

Nässel DR, Zandawala M. Recent advances in neuropeptide signaling in Drosophila, from genes to physiology and behavior. *Progress in neurobiology*, 2019.

- **Link:** [doi:10.1016/j.pneurobio.2019.02.003](https://doi.org/10.1016/j.pneurobio.2019.02.003) · unknown (no PMC id)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.pneurobio.2019.02.003): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `nassel-2019` · [[Nassel 2019]]
- A · review
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]], plan phase 10

#### [ ] Root 2011

Root CM et al. Presynaptic facilitation by neuropeptide signaling mediates odor-driven food search. *Cell*, 2011.

- **Link:** [doi:10.1016/j.cell.2011.02.008](https://doi.org/10.1016/j.cell.2011.02.008) · open (PMC3073827)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2011.02.008): the text is in.
- **Folder:** `root-2011` · [[Root 2011]]
- A · article
- For: [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library, plan phase 10

#### [ ] Jourjine 2016

Jourjine N et al. Coupled Sensing of Hunger and Thirst Signals Balances Sugar and Water Consumption. *Cell*, 2016.

- **Link:** [doi:10.1016/j.cell.2016.06.046](https://doi.org/10.1016/j.cell.2016.06.046) · open (PMC4983267)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (6 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2016.06.046): the text is in.
- **Folder:** `jourjine-2016` · [[Jourjine 2016]]
- A · article
- For: [[limitations#^D2|D2]], experiment library, [[Q017 water does nothing|Q017]], plan phase 10

#### [x] Held 2025

Held M et al. Aminergic and peptidergic modulation of insulin-producing cells in Drosophila. *eLife*, 2025.

- **Link:** [doi:10.7554/elife.99548](https://doi.org/10.7554/eLife.99548) · open (PMC11893105)
- **Folder:** `held-2025` · [[Held 2025]]
- A · article
- For: [[limitations#^D2|D2]], [[limitations#^B5|B5]], [[limitations#^B6|B6]], experiment library

#### [ ] Liessem 2023

Liessem S et al. Behavioral state-dependent modulation of insulin-producing cells in Drosophila. *Current biology*, 2023.

- **Link:** [doi:10.1016/j.cub.2022.12.005](https://doi.org/10.1016/j.cub.2022.12.005) · unknown (no PMC id)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2022.12.005): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `liessem-2023` · [[Liessem 2023]]
- A · article
- For: [[limitations#^D2|D2]], [[limitations#^D4|D4]], [[Q016 resting state|Q016]], experiment library

#### [ ] Ko 2015

Ko KI et al. Starvation promotes concerted modulation of appetitive olfactory behavior via parallel neuromodulatory circuits. *eLife*, 2015.

- **Link:** [doi:10.7554/elife.08298](https://doi.org/10.7554/eLife.08298) · open (PMC4531282)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.08298.007.
- **Folder:** `ko-2015` · [[Ko 2015]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library

#### [ ] Inagaki 2014

Inagaki HK, Panse KM, Anderson DJ. Independent, reciprocal neuromodulatory control of sweet and bitter taste sensitivity during starvation in Drosophila. *Neuron*, 2014.

- **Link:** [doi:10.1016/j.neuron.2014.09.032](https://doi.org/10.1016/j.neuron.2014.09.032) · open (PMC4365050)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2014.09.032): the text is in.
- **Folder:** `inagaki-2014` · [[Inagaki 2014]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^B6|B6]], E (taste), experiment library, [[limitations#^E10|E10]], plan phase 10

#### [x] McKim 2026

McKim TH et al. Synaptic connectome of a neurosecretory network in the Drosophila brain. *eLife*, 2026.

- **Link:** [doi:10.7554/elife.102684](https://doi.org/10.7554/eLife.102684) · open (PMC13657632)
- **Folder:** `mckim-2026` · [[McKim 2026]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]], [[limitations#^A3|A3]]

#### [ ] Shafer 2008

Shafer OT et al. Widespread receptivity to neuropeptide PDF throughout the neuronal circadian clock network of Drosophila revealed by real-time cyclic AMP imaging. *Neuron*, 2008.

- **Link:** [doi:10.1016/j.neuron.2008.02.018](https://doi.org/10.1016/j.neuron.2008.02.018) · open (PMC2586874)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2008.02.018): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `shafer-2008` · [[Shafer 2008]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D2|D2]]

#### [x] Su 2012

Su CY et al. Non-synaptic inhibition between grouped neurons in an olfactory circuit. *Nature*, 2012.

- **Link:** [doi:10.1038/nature11712](https://doi.org/10.1038/nature11712) · open (PMC3518700)
- **Folder:** `su-2012` · [[Su 2012]]
- B · article
- For: [[limitations#^B6|B6]], E (olfaction), experiment library

### Intrinsic activity: the resting brain, spontaneously active neurons, clock neurons

#### [ ] Flourakis 2015

Flourakis M et al. A Conserved Bicycle Model for Circadian Clock Control of Membrane Excitability. *Cell*, 2015.

- **Link:** [doi:10.1016/j.cell.2015.07.036](https://doi.org/10.1016/j.cell.2015.07.036) · open (PMC4537776)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (11 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2015.07.036): the text is in.
- **Folder:** `flourakis-2015` · [[Flourakis 2015]]
- B · article
- For: [[limitations#^B8|B8]], [[limitations#^D2|D2]], [[limitations#^B1|B1]]

### Intrinsic slow currents, spike-frequency adaptation, and sensory adaptation

#### [x] Nagel 2011

Nagel KI, Wilson RI. Biophysical mechanisms underlying olfactory receptor neuron dynamics. *Nature neuroscience*, 2011.

- **Link:** [doi:10.1038/nn.2725](https://doi.org/10.1038/nn.2725) · open (PMC3030680)
- **Folder:** `nagel-2011` · [[Nagel 2011]]
- A · article
- For: [[limitations#^B10|B10]], [[limitations#^B9|B9]], E (olfaction), model, [[limitations#^E10|E10]], [[Q030 the tick|Q030]]

#### [ ] Nagel 2016

Nagel KI, Wilson RI. Mechanisms Underlying Population Response Dynamics in Inhibitory Interneurons of the Drosophila Antennal Lobe. *The Journal of neuroscience*, 2016.

- **Link:** [doi:10.1523/jneurosci.3887-15.2016](https://doi.org/10.1523/JNEUROSCI.3887-15.2016) · open (PMC4829653)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.3887-15.2016): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `nagel-2016` · [[Nagel 2016]]
- B · article
- For: [[limitations#^B1|B1]], [[limitations#^B6|B6]], [[Q012 lln1 bc sign|Q012]]

#### [ ] Gorur-Shandilya 2017

Gorur-Shandilya S et al. Olfactory receptor neurons use gain control and complementary kinetics to encode intermittent odorant stimuli. *eLife*, 2017.

- **Link:** [doi:10.7554/elife.27670](https://doi.org/10.7554/eLife.27670) · open (PMC5524537)
- **Still wanted (2026-11-18, after an unattended fetch):** https://github.com/emonetlab/spikesort.kontroller: not cloned (it may be private or gone): https://github.com/emonetlab/spikesort.kontroller.
- **Folder:** `gorur-shandilya-2017` · [[Gorur-Shandilya 2017]]
- B · article
- For: [[limitations#^B10|B10]], E (olfaction)

#### [ ] Wilson 2013

Wilson RI. Early olfactory processing in Drosophila: mechanisms and principles. *Annual review of neuroscience*, 2013.

- **Link:** [doi:10.1146/annurev-neuro-062111-150533](https://doi.org/10.1146/annurev-neuro-062111-150533) · open (PMC3933953)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1146/annurev-neuro-062111-150533): the text is in.
- **Folder:** `wilson-2013` · [[Wilson 2013]]
- B · review
- For: [[limitations#^B10|B10]], [[limitations#^B6|B6]], [[Q012 lln1 bc sign|Q012]], [[limitations#^E10|E10]]

### Plasticity outside the mushroom body, and homeostasis

#### [ ] Fisher 2019

Fisher YE et al. Sensorimotor experience remaps visual input to a heading-direction network. *Nature*, 2019.

- **Link:** [doi:10.1038/s41586-019-1772-4](https://doi.org/10.1038/s41586-019-1772-4) · open (PMC7753972)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1038/s41586-019-1772-4): the text is in.
- **Folder:** `fisher-2019` · [[Fisher 2019]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D3|D3]], experiment library, model

#### [ ] Das 2011

Das S et al. Plasticity of local GABAergic interneurons drives olfactory habituation. *Proceedings of the National Academy of Sciences of the United States of America*, 2011.

- **Link:** [doi:10.1073/pnas.1106411108](https://doi.org/10.1073/pnas.1106411108) · open (PMC3169145)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1106411108): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `das-2011` · [[Das 2011]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^D3|D3]], experiment library

#### [ ] Engel 1996

Engel JE, Wu CF. Altered habituation of an identified escape circuit in Drosophila memory mutants. *The Journal of neuroscience*, 1996.

- **Link:** [doi:10.1523/jneurosci.16-10-03486.1996](https://doi.org/10.1523/JNEUROSCI.16-10-03486.1996) · open (PMC6579151)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.16-10-03486.1996): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `engel-1996` · [[Engel 1996]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^B10|B10]], [[Q018 giant fiber 130 hz|Q018]], experiment library

#### [x] Ping 2011

Ping Y, Tsunoda S. Inactivity-induced increase in nAChRs upregulates Shal K(+) channels to stabilize synaptic potentials. *Nature neuroscience*, 2011.

- **Link:** [doi:10.1038/nn.2969](https://doi.org/10.1038/nn.2969) · open (PMC3888491)
- **Folder:** `ping-2011` · [[Ping 2011]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^B7|B7]], [[limitations#^C1|C1]]

#### [ ] Apostolopoulou 2020

Apostolopoulou AA, Lin AC. Mechanisms underlying homeostatic plasticity in the Drosophila mushroom body in vivo. *Proceedings of the National Academy of Sciences of the United States of America*, 2020.

- **Link:** [doi:10.1073/pnas.1921294117](https://doi.org/10.1073/pnas.1921294117) · open (PMC7368247)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1921294117): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `apostolopoulou-2020` · [[Apostolopoulou 2020]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^B7|B7]], [[limitations#^C1|C1]], [[Q014 cause of runaway|Q014]]

### The antennal lobe's local neurons (ticket Q012)

*Listed elsewhere on this page: [[Seki 2010]] (under Start here).*

#### [ ] Huang 2010

Huang J et al. Functional connectivity and selective odor responses of excitatory local interneurons in Drosophila antennal lobe. *Neuron*, 2010.

- **Link:** [doi:10.1016/j.neuron.2010.08.025](https://doi.org/10.1016/j.neuron.2010.08.025) · unknown (no PMC id)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2010.08.025): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `huang-2010` · [[Huang 2010]]
- A · article
- For: [[Q012 lln1 bc sign|Q012]], [[limitations#^C2|C2]], [[limitations#^B6|B6]]

## 4. Sight

### 4.1. Optics and the map of the eye

*Listed elsewhere on this page: [[Hoeller 2026]] (under Start here).*

#### [ ] Gonzalez-Bellido 2011

Gonzalez-Bellido PT, Wardill TJ, Juusola M. Compound eyes and retinal information processing in miniature dipteran species match their specific ecological demands. *Proceedings of the National Academy of Sciences of the United States of America* 108(10):4224-9, 2011.

- **Link:** [doi:10.1073/pnas.1014438108](https://doi.org/10.1073/pnas.1014438108) · open (PMC3054003)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1014438108): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `gonzalez-bellido-2011` · [[Gonzalez-Bellido 2011]]
- A · article
- For: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]], [[limitations#^E3|E3]]

#### [ ] Stavenga 2003

Stavenga DG. Angular and spectral sensitivity of fly photoreceptors. II. Dependence on facet lens F-number and rhabdomere type in Drosophila. *Journal of Comparative Physiology A* 189(3):189-202, 2003.

- **Link:** [doi:10.1007/s00359-003-0390-6](https://doi.org/10.1007/s00359-003-0390-6) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/s00359-003-0390-6): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `stavenga-2003` · [[Stavenga 2003]]
- A · article
- For: [[limitations#^A7|A7]], [[limitations#^E3|E3]], [[Q023 photoreceptor columns|Q023]]

#### [ ] Götz 1964

Götz KG. Optomotorische Untersuchung des visuellen Systems einiger Augenmutanten der Fruchtfliege Drosophila (PubMed gives the title in English as "Optomoter studies of the visual system of several eye mutants of the fruit fly Drosophila"). *Kybernetik* 2(2):77-92, 1964.

- **Link:** [doi:10.1007/bf00288561](https://doi.org/10.1007/BF00288561) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/BF00288561): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `gotz-1964` · [[Gotz 1964]]
- A · article
- For: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]], [[Q009 image motion response|Q009]], [[limitations#^E1|E1]]

#### [ ] Fenk 2022

Fenk LM et al. Muscles that move the retina augment compound eye vision in Drosophila. *Nature* 612(7938):116-122, 2022.

- **Link:** [doi:10.1038/s41586-022-05317-5](https://doi.org/10.1038/s41586-022-05317-5) · open (PMC10103069)
- **Still wanted (2026-11-18, after an unattended fetch):** https://github.com/MaimonLab/EyeTrackerForm: not cloned (it may be private or gone): https://github.com/MaimonLab/EyeTrackerForm.
- **Folder:** `fenk-2022` · [[Fenk 2022]]
- A · article
- For: [[limitations#^A7|A7]], [[limitations#^G5|G5]], [[limitations#^F8|F8]], [[Q023 photoreceptor columns|Q023]]

#### [ ] Sancer 2019

Sancer G et al. Modality-Specific Circuits for Skylight Orientation in the Fly Visual System. *Current Biology* 29(17):2812-2825.e4, 2019.

- **Link:** [doi:10.1016/j.cub.2019.07.020](https://doi.org/10.1016/j.cub.2019.07.020) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2019.07.020): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `sancer-2019` · [[Sancer 2019]]
- B · article
- For: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]], [[limitations#^E3|E3]]

#### [ ] Currea 2023

Currea JP et al. Measuring compound eye optics with microscope and microCT images. *Communications Biology* 6(1):246, 2023.

- **Link:** [doi:10.1038/s42003-023-04575-x](https://doi.org/10.1038/s42003-023-04575-x) · open (PMC9992655)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.6084/m9.figshare.2152114261: the figshare record did not answer (a collection, or gone).
- **Folder:** `currea-2023` · [[Currea 2023]]
- B · article
- For: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]]

#### [x] Hilbrant 2014

Hilbrant M et al. Sexual dimorphism and natural variation within and among species in the Drosophila retinal mosaic. *BMC Evolutionary Biology* 14:240, 2014.

- **Link:** [doi:10.1186/s12862-014-0240-x](https://doi.org/10.1186/s12862-014-0240-x) · open (PMC4268811)
- **Folder:** `hilbrant-2014` · [[Hilbrant 2014]]
- B · article
- For: [[limitations#^A2|A2]], [[limitations#^A7|A7]], [[limitations#^E3|E3]], [[Q023 photoreceptor columns|Q023]]

#### [ ] Stark 1989

Stark WS, Sapp R, Carlson SD. Ultrastructure of the ocellar visual system in normal and mutant Drosophila melanogaster. *Journal of Neurogenetics* 5(2):127-53, 1989.

- **Link:** [doi:10.3109/01677068909066203](https://doi.org/10.3109/01677068909066203) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.3109/01677068909066203): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `stark-1989` · [[Stark 1989]]
- C · article
- For: [[limitations#^E9|E9]], model

### 4.2. Photoreceptors

#### [x] Juusola 2001

Juusola M, Hardie RC. Light adaptation in Drosophila photoreceptors: I. Response dynamics and signaling efficiency at 25 degrees C. *The Journal of General Physiology* 117(1):3-25, 2001.

- **Link:** [doi:10.1085/jgp.117.1.3](https://doi.org/10.1085/jgp.117.1.3) · open (PMC2232468)
- **Folder:** `juusola-2001` · [[Juusola 2001]]
- A · article
- For: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], [[Q023 photoreceptor columns|Q023]] (step 3), [[Q030 the tick|Q030]]

#### [x] Song 2012

Song Z et al. Stochastic, adaptive sampling of information by microvilli in fly photoreceptors. *Current Biology* 22(15):1371-80, 2012.

- **Link:** [doi:10.1016/j.cub.2012.05.047](https://doi.org/10.1016/j.cub.2012.05.047) · open (PMC3420010)
- **Folder:** `song-2012` · [[Song 2012]]
- A · article
- For: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], model

#### [ ] Henderson 2000

Henderson SR, Reuss H, Hardie RC. Single photon responses in Drosophila photoreceptors and their regulation by Ca2+. *The Journal of Physiology* 524 Pt 1:179-94, 2000.

- **Link:** [doi:10.1111/j.1469-7793.2000.00179.x](https://doi.org/10.1111/j.1469-7793.2000.00179.x) · open (PMC2269851)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1111/j.1469-7793.2000.00179.x): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `henderson-2000` · [[Henderson 2000]]
- A · article
- For: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[Q030 the tick|Q030]], model

#### [x] Sharkey 2020

Sharkey CR et al. The spectral sensitivity of Drosophila photoreceptors. *Scientific Reports* 10(1):18242, 2020.

- **Link:** [doi:10.1038/s41598-020-74742-1](https://doi.org/10.1038/s41598-020-74742-1) · open (PMC7588446)
- **Folder:** `sharkey-2020` · [[Sharkey 2020]]
- A · article
- For: [[limitations#^E3|E3]] (colour reaches nothing), [[Q023 photoreceptor columns|Q023]], model

#### [x] Juusola 2017

Juusola M et al. Microsaccadic sampling of moving image information provides Drosophila hyperacute vision. *eLife* 6, 2017.

- **Link:** [doi:10.7554/elife.26117](https://doi.org/10.7554/eLife.26117) · open (PMC5584993)
- **Folder:** `juusola-2017` · [[Juusola 2017]]
- B · article
- For: [[limitations#^E3|E3]], [[limitations#^A7|A7]], model

#### [x] Dau 2016

Dau A et al. Evidence for Dynamic Network Regulation of Drosophila Photoreceptor Function from Mutants Lacking the Neurotransmitter [[histamine|Histamine]]. *Frontiers in Neural Circuits* 10:19, 2016.

- **Link:** [doi:10.3389/fncir.2016.00019](https://doi.org/10.3389/fncir.2016.00019) · open (PMC4801898)
- **Folder:** `dau-2016` · [[Dau 2016]]
- B · article
- For: [[limitations#^E3|E3]], [[limitations#^A3|A3]], [[limitations#^B2|B2]], experiment library

#### [ ] Hardie 2015

Hardie RC, Juusola M. Phototransduction in Drosophila. *Current Opinion in Neurobiology* 34:37-45, 2015.

- **Link:** [doi:10.1016/j.conb.2015.01.008](https://doi.org/10.1016/j.conb.2015.01.008) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.conb.2015.01.008): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `hardie-2015` · [[Hardie 2015]]
- B · review
- For: [[limitations#^E3|E3]], [[limitations#^B2|B2]], model

#### [x] Song 2017

Song Z, Juusola M. A biomimetic fly photoreceptor model elucidates how stochastic adaptive quantal sampling provides a large dynamic range. *The Journal of Physiology* 595(16):5439-5456, 2017.

- **Link:** [doi:10.1113/jp273614](https://doi.org/10.1113/JP273614) · open (PMC5556150)
- **Folder:** `song-2017` · [[Song 2017]]
- B · review
- For: [[limitations#^E3|E3]], [[limitations#^B10|B10]], [[Q030 the tick|Q030]], model

#### [x] Lazar retina model

Lazar et al. (the search result names no other author). Retina of the fruit fly eyes: a detailed simulation model. Venue and year not given by the search result (the record is in PubMed Central).

- **Link:** [www.ncbi.nlm.nih.gov/pmc/articles/PMC4699074/](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4699074/) · open (PMC4699074)
- **Folder:** `lazar-retina-model` · [[Lazar retina model]]
- B · article
- For: [[limitations#^E3|E3]], [[limitations#^A7|A7]], model

### 4.3. Neural superposition and the lamina's wiring

#### [ ] Langen 2015

Langen M et al. The Developmental Rules of Neural Superposition in Drosophila. *Cell* 162(1):120-33, 2015.

- **Link:** [doi:10.1016/j.cell.2015.05.055](https://doi.org/10.1016/j.cell.2015.05.055) · open (PMC4646663)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (16 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2015.05.055): the text is in.
- **Folder:** `langen-2015` · [[Langen 2015]]
- B · article
- For: [[Q023 photoreceptor columns|Q023]] (step 2), [[limitations#^A6|A6]]

#### [ ] Hummert 2026

Hummert C et al. (the index gives only the first author). A model of depth-dependent responses from neural superposition in fly compound eyes. *bioRxiv*, 2026.

- **Link:** [doi:10.64898/2026.07.28.741303](https://www.alphaxiv.org/abs/10.64898/2026.07.28.741303) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** https://www.alphaxiv.org/abs/10.64898/2026.07.28.741303: to be looked at by hand.
- **Folder:** `hummert-2026` · [[Hummert 2026]]
- B · preprint
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[limitations#^A7|A7]], model

#### [ ] Rivera-Alba 2011

Rivera-Alba M, Vitaladevuni SN, Mishchenko Y, Lu Z, Takemura SY, Scheffer L, Meinertzhagen IA, Chklovskii DB, de Polavieja GG. Wiring economy and volume exclusion determine neuronal placement in the Drosophila brain. *Current Biology* 21(23):2000-5, 2011.

- **Why:** A reconstruction of one whole lamina cartridge of Drosophila with its synapses: the contacts from the six outer photoreceptors onto each lamina cell, for the stand-in the dataset's missing photoreceptors need (from memory that its supplementary tables give the counts; not from the abstract). Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1016/j.cub.2011.10.022](https://doi.org/10.1016/j.cub.2011.10.022) · open (PMC3244492)
- **Still wanted (2026-11-24, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2011.10.022): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `rivera-alba-2011` · [[Rivera-Alba 2011]]
- A · article
- For: [[Q023 photoreceptor columns|Q023]] (step 4), [[limitations#^A6|A6]]

### 4.4. Lamina and medulla

#### [ ] Gengs 2002

Gengs C et al. The target of Drosophila photoreceptor synaptic transmission is a histamine-gated chloride channel encoded by ort (hclA). *The Journal of Biological Chemistry* 277(44):42113-20, 2002.

- **Link:** [doi:10.1074/jbc.m207133200](https://doi.org/10.1074/jbc.M207133200) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1074/jbc.M207133200): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `gengs-2002` · [[Gengs 2002]]
- A · article
- For: [[limitations#^A3|A3]], [[limitations#^E3|E3]], [[limitations#^B5|B5]], findings 30

#### [ ] Arenz 2017

Arenz A et al. The Temporal Tuning of the Drosophila Motion Detectors Is Determined by the Dynamics of Their Input Elements. *Current Biology* 27(7):929-944, 2017.

- **Link:** [doi:10.1016/j.cub.2017.01.051](https://doi.org/10.1016/j.cub.2017.01.051) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2017.01.051): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `arenz-2017` · [[Arenz 2017]]
- A · article
- For: [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], model

#### [ ] Drews 2020

Drews MS et al. Dynamic Signal Compression for Robust Motion Vision in Flies. *Current Biology* 30(2):209-221.e8, 2020.

- **Link:** [doi:10.1016/j.cub.2019.10.035](https://doi.org/10.1016/j.cub.2019.10.035) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2019.10.035): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `drews-2020` · [[Drews 2020]]
- A · article
- For: [[limitations#^E1|E1]], [[limitations#^E5|E5]], [[Q009 image motion response|Q009]], model

#### [ ] Schnaitmann 2018

Schnaitmann C et al. Color Processing in the Early Visual System of Drosophila. *Cell* 172(1-2):318-330.e18, 2018.

- **Link:** [doi:10.1016/j.cell.2017.12.018](https://doi.org/10.1016/j.cell.2017.12.018) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cell.2017.12.018): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `schnaitmann-2018` · [[Schnaitmann 2018]]
- A · article
- For: [[limitations#^E3|E3]], [[limitations#^A3|A3]], [[limitations#^B2|B2]], findings 30, experiment library

#### [ ] Pang 2024

Pang MM et al. A recurrent neural circuit in Drosophila temporally sharpens visual inputs. *Current Biology* 35(2):333-346.e6, 2024.

- **Link:** [doi:10.1016/j.cub.2024.11.064](https://doi.org/10.1016/j.cub.2024.11.064) · open (PMC11769683)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2024.11.064): the text is in; https://doi.org/10.5061/dryad.ngf1vhj4c: not fetched: Dryad hands files out to a browser only.
- **Folder:** `pang-2024` · [[Pang 2024]]
- A · article
- For: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^B6|B6]], model

#### [ ] Tuthill 2013

Tuthill JC et al. Contributions of the 12 neuron classes in the fly lamina to motion vision. *Neuron* 79(1):128-40, 2013.

- **Link:** [doi:10.1016/j.neuron.2013.05.024](https://doi.org/10.1016/j.neuron.2013.05.024) · open (PMC3806040)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2013.05.024): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `tuthill-2013` · [[Tuthill 2013]]
- B · article
- For: experiment library, [[limitations#^E1|E1]], [[Q009 image motion response|Q009]]

#### [ ] Serbe 2016

Serbe E et al. Comprehensive Characterization of the Major Presynaptic Elements to the Drosophila OFF Motion Detector. *Neuron* 89(4):829-41, 2016.

- **Link:** [doi:10.1016/j.neuron.2016.01.006](https://doi.org/10.1016/j.neuron.2016.01.006) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2016.01.006): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `serbe-2016` · [[Serbe 2016]]
- B · article
- For: [[limitations#^E1|E1]], experiment library, model

#### [ ] Yang 2016

Yang HH et al. Subcellular Imaging of Voltage and Calcium Signals Reveals Neural Processing In Vivo. *Cell* 166(1):245-57, 2016.

- **Link:** [doi:10.1016/j.cell.2016.05.031](https://doi.org/10.1016/j.cell.2016.05.031) · open (PMC5606228)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (9 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2016.05.031): the text is in.
- **Folder:** `yang-2016` · [[Yang 2016]]
- B · article
- For: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[limitations#^E3|E3]], model

#### [ ] Ketkar 2020

Ketkar MD et al. Luminance Information Is Required for the Accurate Estimation of Contrast in Rapidly Changing Visual Contexts. *Current Biology* 30(4):657-669.e4, 2020.

- **Link:** [doi:10.1016/j.cub.2019.12.038](https://doi.org/10.1016/j.cub.2019.12.038) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2019.12.038): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ketkar-2020` · [[Ketkar 2020]]
- B · article
- For: [[limitations#^E3|E3]], experiment library, model

#### [ ] Clark 2011

Clark DA et al. Defining the computational structure of the motion detector in Drosophila. *Neuron* 70(6):1165-77, 2011.

- **Link:** [doi:10.1016/j.neuron.2011.05.023](https://doi.org/10.1016/j.neuron.2011.05.023) · open (PMC3121538)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2011.05.023): the text is in.
- **Folder:** `clark-2011` · [[Clark 2011]]
- B · article
- For: [[limitations#^E1|E1]], experiment library, model

#### [ ] Fisher 2015

Fisher YE et al. A Class of Visual Neurons with Wide-Field Properties Is Required for Local Motion Detection. *Current Biology* 25(24):3178-89, 2015.

- **Link:** [doi:10.1016/j.cub.2015.11.018](https://doi.org/10.1016/j.cub.2015.11.018) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2015.11.018): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fisher-2015` · [[Fisher 2015]]
- B · article
- For: [[limitations#^B2|B2]], [[limitations#^B8|B8]], [[limitations#^E1|E1]], experiment library

#### [ ] Matulis 2020

Matulis CA et al. Heterogeneous Temporal Contrast Adaptation in Drosophila Direction-Selective Circuits. *Current Biology* 30(2):222-236.e6, 2020.

- **Link:** [doi:10.1016/j.cub.2019.11.077](https://doi.org/10.1016/j.cub.2019.11.077) · open (PMC7003801)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2019.11.077): the text is in.
- **Folder:** `matulis-2020` · [[Matulis 2020]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^B10|B10]], [[limitations#^E1|E1]], [[limitations#^E5|E5]]

#### [x] Zheng 2009

Zheng L, Nikolaev A, Wardill TJ, O'Kane CJ, de Polavieja GG, Juusola M. Network adaptation improves temporal representation of naturalistic stimuli in Drosophila eye: I dynamics. *PLoS ONE* 4(1):e4307, 2009.

- **Why:** Voltage recordings from photoreceptors and lamina cells of Drosophila itself to repeated naturalistic contrast: how the lamina cells' output adapts within seconds. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1371/journal.pone.0004307](https://doi.org/10.1371/journal.pone.0004307) · open (PMC2628724)
- **Folder:** `zheng-2009` · [[Zheng 2009]]
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B10|B10]], [[limitations#^B2|B2]]

#### [x] Nikolaev 2009

Nikolaev A, Zheng L, Wardill TJ, O'Kane CJ, de Polavieja GG, Juusola M. Network adaptation improves temporal representation of naturalistic stimuli in Drosophila eye: II mechanisms. *PLoS ONE* 4(1):e4306, 2009.

- **Why:** The companion: what the adaptation needs, from mutants of the histamine receptor and of the feedback from L2 to the photoreceptors. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1371/journal.pone.0004306](https://doi.org/10.1371/journal.pone.0004306) · open (PMC2628722)
- **Folder:** `nikolaev-2009` · [[Nikolaev 2009]]
- A · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B10|B10]]

#### [ ] Uusitalo 1995b

Uusitalo RO, Juusola M, Weckström M. Graded responses and spiking properties of identified first-order visual interneurons of the fly compound eye. *Journal of Neurophysiology* 73(5):1782-92, 1995.

- **Why:** Which of L1, L2 and L3 can spike, and from what voltage, in a larger fly: by its abstract, L1 and L3 can when hyperpolarised and L2 cannot. Bears on which cells a run marks graded. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1152/jn.1995.73.5.1782](https://doi.org/10.1152/jn.1995.73.5.1782) · unknown (no PMC id in PubMed)
- **Folder:** `uusitalo-1995b`
- B · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B2|B2]]

#### [ ] van Hateren 1990

van Hateren JH, Laughlin SB. Membrane parameters, signal transmission, and the design of a graded potential neuron. *Journal of Comparative Physiology A* 166(4):437-48, 1990.

- **Why:** The membrane of a lamina cell of the blowfly as a cable, fitted to recordings: its resistances and how a graded signal travels along it. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1007/BF00192015](https://doi.org/10.1007/BF00192015) · open: a public index of works (OpenAlex) lists a copy in the University of Groningen's research database, https://research.rug.nl/en/publications/435ec320-ed16-4cab-bf63-a8be99f2e633 (2026-11-24; not opened)
- **Folder:** `van-hateren-1990`
- B · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^B1|B1]], [[limitations#^B3|B3]]

#### [ ] Freifeld 2013

Freifeld L, Clark DA, Schnitzer MJ, Horowitz MA, Clandinin TR. GABAergic lateral interactions tune the early stages of visual processing in Drosophila. *Neuron* 78(6):1075-89, 2013.

- **Why:** L2's receptive field and its responses to dark and light in Drosophila, by imaging, and what GABA from other cells does to them. Citation and DOI as PubMed gives them (2026-11-24); not looked up at Crossref.
- **Link:** [doi:10.1016/j.neuron.2013.04.024](https://doi.org/10.1016/j.neuron.2013.04.024) · open (PMC3694283)
- **Still wanted (2026-11-24, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2013.04.024): the text is in.
- **Folder:** `freifeld-2013` · [[Freifeld 2013]]
- B · article
- For: [[Q032 where a graded cell rests|Q032]], [[limitations#^E3|E3]], experiment library

### 4.5. Motion detection and the lobula plate

#### [ ] Maisak 2013

Maisak MS et al. A directional tuning map of Drosophila elementary motion detectors. *Nature* 500(7461):212-6, 2013.

- **Link:** [doi:10.1038/nature12320](https://doi.org/10.1038/nature12320) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nature12320): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `maisak-2013` · [[Maisak 2013]]
- A · article
- For: [[limitations#^E1|E1]], experiment library, [[Q009 image motion response|Q009]]

#### [x] Gruntman 2018

Gruntman E, Romani S, Reiser MB. Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila. *Nature Neuroscience* 21(2):250-257, 2018.

- **Link:** [doi:10.1038/s41593-017-0046-4](https://doi.org/10.1038/s41593-017-0046-4) · open (PMC5967973)
- **Folder:** `gruntman-2018` · [[Gruntman 2018]]
- A · article
- For: [[limitations#^E1|E1]], [[limitations#^B2|B2]], model

#### [ ] Schnell 2010

Schnell B et al. Processing of horizontal optic flow in three visual interneurons of the Drosophila brain. *Journal of Neurophysiology* 103(3):1646-57, 2010.

- **Link:** [doi:10.1152/jn.00950.2009](https://doi.org/10.1152/jn.00950.2009) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.00950.2009): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `schnell-2010` · [[Schnell 2010]]
- A · article
- For: [[limitations#^E1|E1]], [[limitations#^E5|E5]], [[Q009 image motion response|Q009]], experiment library

#### [ ] Fujiwara 2016

Fujiwara T et al. A faithful internal representation of walking movements in the Drosophila visual system. *Nature Neuroscience* 20(1):72-81, 2016.

- **Link:** [doi:10.1038/nn.4435](https://doi.org/10.1038/nn.4435) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nn.4435): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fujiwara-2016` · [[Fujiwara 2016]]
- A · article
- For: [[limitations#^E4|E4]], [[limitations#^B2|B2]], [[Q009 image motion response|Q009]], experiment library

#### [ ] Strother 2017

Strother JA et al. The Emergence of Directional Selectivity in the Visual Motion Pathway of Drosophila. *Neuron* 94(1):168-182.e10, 2017.

- **Link:** [doi:10.1016/j.neuron.2017.03.010](https://doi.org/10.1016/j.neuron.2017.03.010) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2017.03.010): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `strother-2017` · [[Strother 2017]]
- A · article
- For: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^E1|E1]], experiment library

#### [x] Henning 2022

Henning M et al. Populations of local direction-selective cells encode global motion patterns generated by self-motion. *Science Advances* 8(3):eabi7112, 2022.

- **Link:** [doi:10.1126/sciadv.abi7112](https://doi.org/10.1126/sciadv.abi7112) · open (PMC8769539)
- **Folder:** `henning-2022` · [[Henning 2022]]
- A · article
- For: [[limitations#^E1|E1]], [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]]

#### [ ] Busch 2018

Busch C, Borst A, Mauss AS. Bi-directional Control of Walking Behavior by Horizontal Optic Flow Sensors. *Current Biology* 28(24):4037-4045.e5, 2018.

- **Link:** [doi:10.1016/j.cub.2018.11.010](https://doi.org/10.1016/j.cub.2018.11.010) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2018.11.010): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `busch-2018` · [[Busch 2018]]
- A · article
- For: [[Q009 image motion response|Q009]], [[limitations#^E5|E5]], experiment library, findings 22 to 24

#### [ ] Schnell 2014

Schnell B et al. Cellular mechanisms for integral feedback in visually guided behavior. *Proceedings of the National Academy of Sciences of the United States of America* 111(15):5700-5, 2014.

- **Link:** [doi:10.1073/pnas.1400698111](https://doi.org/10.1073/pnas.1400698111) · open (PMC3992680)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1400698111): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `schnell-2014` · [[Schnell 2014]]
- A · article
- For: [[limitations#^B6|B6]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library

#### [ ] Palmer 2022

Emily H. Palmer et al. (a web search names Palmer, Omoto and Dickinson). The role of a population of descending neurons in the optomotor response in flying Drosophila. *bioRxiv*, 2022.

- **Link:** [doi:10.1101/2022.12.05.519224](https://doi.org/10.1101/2022.12.05.519224) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2022.12.05.519224): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `palmer-2022` · [[Palmer 2022]]
- A · preprint
- For: [[Q024 wing power|Q024]], [[Q013 flight turn neurons|Q013]], [[limitations#^F7|F7]], experiment library, [[limitations#^F4|F4]]

#### [ ] Borst 2023

Borst A, Groschner LN. How Flies See Motion. *Annual Review of Neuroscience* 46:17-37, 2023.

- **Link:** [doi:10.1146/annurev-neuro-080422-111929](https://doi.org/10.1146/annurev-neuro-080422-111929) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1146/annurev-neuro-080422-111929): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `borst-2023` · [[Borst 2023]]
- B · review
- For: [[limitations#^E1|E1]], model

#### [ ] Joesch 2008

Joesch M et al. Response properties of motion-sensitive visual interneurons in the lobula plate of Drosophila melanogaster. *Current Biology* 18(5):368-74, 2008.

- **Link:** [doi:10.1016/j.cub.2008.02.022](https://doi.org/10.1016/j.cub.2008.02.022) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2008.02.022): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `joesch-2008` · [[Joesch 2008]]
- B · article
- For: [[limitations#^E1|E1]], [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]]

#### [ ] Haikala 2013

Haikala V et al. Optogenetic control of fly optomotor responses. *The Journal of Neuroscience* 33(34):13927-34, 2013.

- **Link:** [doi:10.1523/jneurosci.0340-13.2013](https://doi.org/10.1523/JNEUROSCI.0340-13.2013) · open (PMC6618655)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.0340-13.2013): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `haikala-2013` · [[Haikala 2013]]
- B · article
- For: experiment library, [[Q009 image motion response|Q009]], [[Q006 steering bias|Q006]]

#### [ ] Shinomiya 2022

Shinomiya K et al. Neuronal circuits integrating visual motion information in Drosophila melanogaster. *Current Biology* 32(16):3529-3544.e2, 2022.

- **Link:** [doi:10.1016/j.cub.2022.06.061](https://doi.org/10.1016/j.cub.2022.06.061) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2022.06.061): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `shinomiya-2022` · [[Shinomiya 2022]]
- B · article
- For: [[limitations#^E1|E1]], [[limitations#^E5|E5]], model

#### [ ] Mauss 2015

Mauss AS et al. Neural Circuit to Integrate Opposing Motions in the Visual Field. *Cell* 162(2):351-362, 2015.

- **Link:** [doi:10.1016/j.cell.2015.06.035](https://doi.org/10.1016/j.cell.2015.06.035) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cell.2015.06.035): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `mauss-2015` · [[Mauss 2015]]
- B · article
- For: [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[limitations#^E1|E1]], experiment library

#### [ ] Suver 2016

Suver MP et al. An Array of Descending Visual Interneurons Encoding Self-Motion in Drosophila. *The Journal of Neuroscience* 36(46):11768-11780, 2016.

- **Link:** [doi:10.1523/jneurosci.2277-16.2016](https://doi.org/10.1523/JNEUROSCI.2277-16.2016) · open (PMC5125229)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.2277-16.2016): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `suver-2016` · [[Suver 2016]]
- B · article
- For: [[limitations#^F8|F8]] (pitch and roll have nothing connected), [[Q013 flight turn neurons|Q013]], experiment library, [[limitations#^F4|F4]]

### 4.6. Connectome-constrained and task-trained models of the visual system

#### [ ] Cowley 2024

Cowley BR et al. Mapping model units to visual neurons reveals population code for social behaviour. *Nature* 629(8014):1100-1108, 2024.

- **Link:** [doi:10.1038/s41586-024-07451-8](https://doi.org/10.1038/s41586-024-07451-8) · open (PMC11136655)
- **Still wanted (2026-11-18, after an unattended fetch):** https://dandiarchive.org/dandiset/000951/: not fetched: a DANDI set, usually large: to be chosen from by hand.
- **Folder:** `cowley-2024` · [[Cowley 2024]]
- B · article
- For: [[limitations#^E2|E2]], experiment library, model

#### [x] Zhou 2022

Zhou B et al. Shallow neural networks trained to detect collisions recover features of visual loom-selective neurons. *eLife* 11, 2022.

- **Link:** [doi:10.7554/elife.72067](https://doi.org/10.7554/eLife.72067) · open (PMC8849349)
- **Folder:** `zhou-2022` · [[Zhou 2022]]
- B · article
- For: [[limitations#^E2|E2]], model

#### [ ] Correig 2026

Correig E et al. (the index gives only the first author). Structure alone supports efficient visual computation in the Drosophila visual system. *arXiv* 2610.10023, 2026.

- **Link:** [arxiv.org/abs/2610.10023](https://arxiv.org/abs/2610.10023) · open (arXiv)
- **Still wanted (2026-11-18, after an unattended fetch):** https://github.com/flyconnectome/flywire_annotatio: not cloned (it may be private or gone): https://github.com/flyconnectome/flywire_annotatio.
- **Folder:** `correig-2026` · [[Correig 2026]]
- B · preprint
- For: [[limitations#^E3|E3]], [[limitations#^L5|L5]], model

### 4.7. Visual projection neurons, features and escape

#### [x] Klapoetke 2017

Klapoetke NC et al. Ultra-selective looming detection from radial motion opponency. *Nature* 551(7679):237-241, 2017.

- **Link:** [doi:10.1038/nature24626](https://doi.org/10.1038/nature24626) · open (PMC7457385)
- **Folder:** `klapoetke-2017` · [[Klapoetke 2017]]
- A · article
- For: [[limitations#^E2|E2]], [[limitations#^E1|E1]], [[Q018 giant fiber 130 hz|Q018]], experiment library

#### [ ] Card 2008a

Card G, Dickinson MH. Visually mediated motor planning in the escape response of Drosophila. *Current Biology* 18(17):1300-7, 2008.

- **Link:** [doi:10.1016/j.cub.2008.07.094](https://doi.org/10.1016/j.cub.2008.07.094) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2008.07.094): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `card-2008a` · [[Card 2008a]]
- A · article
- For: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], [[Q030 the tick|Q030]], experiment library. (Key has a "b" because the project already cites another Card et al. 2008.), experiment library, [[limitations#^L8|L8]]

#### [ ] Fotowat 2009

Fotowat H et al. A novel neuronal pathway for visually guided escape in Drosophila melanogaster. *Journal of Neurophysiology* 102(2):875-85, 2009.

- **Link:** [doi:10.1152/jn.00073.2009](https://doi.org/10.1152/jn.00073.2009) · open (PMC3817277)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.00073.2009): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fotowat-2009` · [[Fotowat 2009]]
- A · article
- For: [[limitations#^F6|F6]], [[Q008 escape direction|Q008]], [[Q018 giant fiber 130 hz|Q018]], findings 29, experiment library, [[Q030 the tick|Q030]], [[limitations#^E2|E2]]

#### [ ] Muijres 2014

Muijres FT et al. Flies evade looming targets by executing rapid visually directed banked turns. *Science* 344(6180):172-7, 2014.

- **Link:** [doi:10.1126/science.1248955](https://doi.org/10.1126/science.1248955) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.1248955): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `muijres-2014` · [[Muijres 2014]]
- A · article
- For: [[Q008 escape direction|Q008]], [[Q013 flight turn neurons|Q013]], [[Q030 the tick|Q030]], experiment library, [[limitations#^G2|G2]]

#### [ ] Turner 2022

Turner MH et al. Visual and motor signatures of locomotion dynamically shape a population code for feature detection in Drosophila. *eLife* 11, 2022.

- **Link:** [doi:10.7554/elife.82587](https://doi.org/10.7554/eLife.82587) · open (PMC9651947)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.h44j0zpp8: not fetched: Dryad hands files out to a browser only.
- **Folder:** `turner-2022` · [[Turner 2022]]
- A · article
- For: [[limitations#^E4|E4]], [[limitations#^E2|E2]], [[Q009 image motion response|Q009]]

#### [ ] Williamson 2018

Williamson WR et al. Tools for Rapid High-Resolution Behavioral Phenotyping of Automatically Isolated Drosophila. *Cell Reports* 25(6):1636-1649.e5, 2018.

- **Link:** [doi:10.1016/j.celrep.2018.10.048](https://doi.org/10.1016/j.celrep.2018.10.048) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.celrep.2018.10.048): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `williamson-2018` · [[Williamson 2018]]
- A · article
- For: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], experiment library, arena standards, [[limitations#^F6|F6]], [[Q030 the tick|Q030]], plan phase 12

#### [x] Schilling 2015

Schilling T, Borst A. Local motion detectors are required for the computation of expansion flow-fields. *Biology Open* 4(9):1105-8, 2015.

- **Link:** [doi:10.1242/bio.012690](https://doi.org/10.1242/bio.012690) · open (PMC4582123)
- **Folder:** `schilling-2015` · [[Schilling 2015]]
- A · article
- For: [[limitations#^E2|E2]], experiment library, [[Q020 alarm and landing|Q020]]

#### [ ] Schnell 2017

Schnell B, Ros IG, Dickinson MH. A Descending Neuron Correlated with the Rapid Steering Maneuvers of Flying Drosophila. *Current Biology* 27(8):1200-1205, 2017.

- **Link:** [doi:10.1016/j.cub.2017.03.004](https://doi.org/10.1016/j.cub.2017.03.004) · open (PMC6309624)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (4 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2017.03.004): the text is in; https://doi.org/10.5061/dryad.n7v41: not fetched: Dryad hands files out to a browser only.
- **Data and code:** https://doi.org/10.5061/dryad.n7v41 (Dryad, 'Data from: A descending neuron correlated with the rapid steering maneuvers of flying Drosophila'; seen in a web search, not opened)
- **Folder:** `schnell-2017` · [[Schnell 2017]]
- A · article
- For: [[Q013 flight turn neurons|Q013]], [[limitations#^F4|F4]], experiment library

#### [ ] Wu 2016

Wu M et al. Visual projection neurons in the Drosophila lobula link feature detection to distinct behavioral programs. *eLife* 5, 2016.

- **Link:** [doi:10.7554/elife.21022](https://doi.org/10.7554/eLife.21022) · open (PMC5293491)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.21022.042.
- **Folder:** `wu-2016` · [[Wu 2016]]
- B · article
- For: experiment library, [[limitations#^E2|E2]], [[Q008 escape direction|Q008]], [[Q027 proboscis on looming|Q027]]

#### [ ] Klapoetke 2022

Klapoetke NC et al. A functionally ordered visual feature map in the Drosophila brain. *Neuron* 110(10):1700-1711.e6, 2022.

- **Link:** [doi:10.1016/j.neuron.2022.02.013](https://doi.org/10.1016/j.neuron.2022.02.013) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2022.02.013): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `klapoetke-2022` · [[Klapoetke 2022]]
- B · article
- For: [[limitations#^E2|E2]], experiment library

#### [ ] Keleş 2017

Keleş MF, Frye MA. Object-Detecting Neurons in Drosophila. *Current Biology* 27(5):680-687, 2017.

- **Link:** [doi:10.1016/j.cub.2017.01.012](https://doi.org/10.1016/j.cub.2017.01.012) · open (PMC5340600)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2017.01.012): the text is in.
- **Folder:** `keles-2017` · [[Keles 2017]]
- B · article
- For: [[limitations#^E2|E2]], experiment library

#### [ ] Ribeiro 2018

Ribeiro IMA et al. Visual Projection Neurons Mediating Directed Courtship in Drosophila. *Cell* 174(3):607-621.e18, 2018.

- **Link:** [doi:10.1016/j.cell.2018.06.020](https://doi.org/10.1016/j.cell.2018.06.020) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cell.2018.06.020): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ribeiro-2018` · [[Ribeiro 2018]]
- B · article
- For: experiment library, [[limitations#^E2|E2]], [[limitations#^D2|D2]]

#### [x] Zacarias 2018

Zacarias R et al. Speed dependent descending control of freezing behavior in Drosophila melanogaster. *Nature Communications* 9(1):3697, 2018.

- **Link:** [doi:10.1038/s41467-018-05875-1](https://doi.org/10.1038/s41467-018-05875-1) · open (PMC6135764)
- **Folder:** `zacarias-2018` · [[Zacarias 2018]]
- B · article
- For: experiment library, [[limitations#^E2|E2]], [[limitations#^D1|D1]], [[Q011 walking pathways coupled|Q011]], [[Q020 alarm and landing|Q020]], [[Q008 escape direction|Q008]]

#### [x] Morimoto 2020

Morimoto MM et al. Spatial readout of visual looming in the central brain of Drosophila. *eLife* 9, 2020.

- **Link:** [doi:10.7554/elife.57685](https://doi.org/10.7554/eLife.57685) · open (PMC7744102)
- **Folder:** `morimoto-2020` · [[Morimoto 2020]]
- B · article
- For: [[Q008 escape direction|Q008]], [[limitations#^E2|E2]], [[limitations#^E9|E9]] (the direction of a loom)

#### [ ] Tanaka 2020

Tanaka R, Clark DA. Object-Displacement-Sensitive Visual Neurons Drive Freezing in Drosophila. *Current Biology* 30(13):2532-2550.e8, 2020.

- **Link:** [doi:10.1016/j.cub.2020.04.068](https://doi.org/10.1016/j.cub.2020.04.068) · open (PMC8716191)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2020.04.068): the text is in.
- **Folder:** `tanaka-2020` · [[Tanaka 2020]]
- B · article
- For: experiment library, [[limitations#^E2|E2]], model

#### [ ] Dombrovski 2025

Dombrovski M et al. Molecular gradients shape synaptic specificity of a visuomotor transformation. *Nature* 644(8076):453-462, 2025.

- **Link:** [doi:10.1038/s41586-025-09037-4](https://doi.org/10.1038/s41586-025-09037-4) · open (PMC12350164)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.5281/zenodo.14968994: Zenodo record 14968994: not fetched: 95 files, 15.1 GB, over the limit of 15 GB for one deposit; 10.5281/zenodo.14969126: Zenodo record 14969126: not fetched: 70 files, 24.1 GB, over the limit of 15 GB for one deposit; 10.5281/zenodo.14969478: Zenodo record 14969478: not fetched: 36 files, 45.4 GB, over the limit of 15 GB for one deposit.
- **Folder:** `dombrovski-2025` · [[Dombrovski 2025]]
- B · article
- For: [[Q008 escape direction|Q008]], [[limitations#^E2|E2]], [[limitations#^E9|E9]], experiment library

### 4.8. Visually guided behaviour, quantified

#### [ ] Duistermars 2007

Duistermars BJ et al. The spatial, temporal and contrast properties of expansion and rotation flight optomotor responses in Drosophila. *The Journal of Experimental Biology* 210(Pt 18):3218-27, 2007.

- **Link:** [doi:10.1242/jeb.007807](https://doi.org/10.1242/jeb.007807) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.007807): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `duistermars-2007` · [[Duistermars 2007]]
- A · article
- For: [[Q009 image motion response|Q009]], [[limitations#^E1|E1]], [[limitations#^E5|E5]], [[limitations#^L4|L4]], experiment library

#### [ ] Creamer 2018

Creamer MS, Mano O, Clark DA. Visual Control of Walking Speed in Drosophila. *Neuron* 100(6):1460-1473.e6, 2018.

- **Link:** [doi:10.1016/j.neuron.2018.10.028](https://doi.org/10.1016/j.neuron.2018.10.028) · open (PMC6405217)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2018.10.028): the text is in.
- **Folder:** `creamer-2018` · [[Creamer 2018]]
- A · article
- For: [[Q009 image motion response|Q009]], [[limitations#^E4|E4]], [[limitations#^E5|E5]], experiment library

#### [ ] Chiappe 2010

Chiappe ME et al. Walking modulates speed sensitivity in Drosophila motion vision. *Current Biology* 20(16):1470-5, 2010.

- **Link:** [doi:10.1016/j.cub.2010.06.072](https://doi.org/10.1016/j.cub.2010.06.072) · open (PMC4435946)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2010.06.072): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `chiappe-2010` · [[Chiappe 2010]]
- A · article
- For: [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], [[limitations#^E5|E5]], experiment library

#### [ ] Maimon 2010

Maimon G, Straw AD, Dickinson MH. Active flight increases the gain of visual motion processing in Drosophila. *Nature Neuroscience* 13(3):393-9, 2010.

- **Link:** [doi:10.1038/nn.2492](https://doi.org/10.1038/nn.2492) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nn.2492): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `maimon-2010` · [[Maimon 2010]]
- A · article
- For: [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library, [[limitations#^E5|E5]]

#### [ ] Kim 2015

Kim AJ, Fitzgerald JK, Maimon G. Cellular evidence for efference copy in Drosophila visuomotor processing. *Nature Neuroscience* 18(9):1247-55, 2015.

- **Link:** [doi:10.1038/nn.4083](https://doi.org/10.1038/nn.4083) · open (PMC6327952)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (4 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/nn.4083): the text is in.
- **Folder:** `kim-2015` · [[Kim 2015]]
- A · article
- For: [[limitations#^E4|E4]], [[Q009 image motion response|Q009]], [[Q030 the tick|Q030]]

#### [ ] Fenk 2021

Fenk LM, Kim AJ, Maimon G. Suppression of motion vision during course-changing, but not course-stabilizing, navigational turns. *Current Biology* 31(20):4608-4619.e3, 2021.

- **Link:** [doi:10.1016/j.cub.2021.09.068](https://doi.org/10.1016/j.cub.2021.09.068) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2021.09.068): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fenk-2021` · [[Fenk 2021]]
- A · article
- For: [[limitations#^E4|E4]], [[Q009 image motion response|Q009]]

#### [ ] Theobald 2010

Theobald JC, Ringach DL, Frye MA. Dynamics of optomotor responses in Drosophila to perturbations in optic flow. *The Journal of Experimental Biology* 213(Pt 8):1366-75, 2010.

- **Link:** [doi:10.1242/jeb.037945](https://doi.org/10.1242/jeb.037945) · open (PMC2846167)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.037945): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `theobald-2010` · [[Theobald 2010]]
- A · article
- For: [[Q009 image motion response|Q009]], [[Q030 the tick|Q030]], [[limitations#^L8|L8]], experiment library

#### [ ] Cellini 2020

Cellini B, Mongeau JM. Active vision shapes and coordinates flight motor responses in flies. *Proceedings of the National Academy of Sciences of the United States of America* 117(37):23085-23095, 2020.

- **Link:** [doi:10.1073/pnas.1920846117](https://doi.org/10.1073/pnas.1920846117) · open (PMC7502703)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1920846117): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `cellini-2020` · [[Cellini 2020]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^G5|G5]], [[Q009 image motion response|Q009]]

#### [ ] Gao 2008

Gao S et al. The neural substrate of spectral preference in Drosophila. *Neuron* 60(2):328-42, 2008.

- **Link:** [doi:10.1016/j.neuron.2008.08.010](https://doi.org/10.1016/j.neuron.2008.08.010) · open (PMC2665173)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2008.08.010): the text is in.
- **Folder:** `gao-2008` · [[Gao 2008]]
- A · article
- For: [[limitations#^E3|E3]], findings 30, experiment library

#### [x] Currier 2023

Currier TA, Pang MM, Clandinin TR. Visual processing in the fly, from photoreceptors to behavior. *Genetics* 224(2), 2023.

- **Link:** [doi:10.1093/genetics/iyad064](https://doi.org/10.1093/genetics/iyad064) · open (PMC10213501)
- **Folder:** `currier-2023` · [[Currier 2023]]
- B · review
- For: [[limitations#^E1|E1]] to [[limitations#^E5|E5]], experiment library

#### [ ] Kim 2017a

Kim AJ et al. Quantitative Predictions Orchestrate Visual Signaling in Drosophila. *Cell* 168(1-2):280-294.e12, 2017.

- **Link:** [doi:10.1016/j.cell.2016.12.005](https://doi.org/10.1016/j.cell.2016.12.005) · open (PMC6320683)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (9 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2016.12.005): the text is in.
- **Folder:** `kim-2017a` · [[Kim 2017a]]
- B · article
- For: [[limitations#^E4|E4]], [[limitations#^G5|G5]], [[Q009 image motion response|Q009]]

#### [x] Tammero 2004

Tammero LF, Frye MA, Dickinson MH. Spatial organization of visuomotor reflexes in Drosophila. *The Journal of Experimental Biology* 207(Pt 1):113-22, 2004.

- **Link:** [doi:10.1242/jeb.00724](https://doi.org/10.1242/jeb.00724) · unknown
- **Folder:** `tammero-2004` · [[Tammero 2004]]
- B · article
- For: [[Q009 image motion response|Q009]], [[limitations#^E1|E1]], experiment library

#### [ ] Mano 2023

Mano O et al. Long-timescale anti-directional rotation in Drosophila optomotor behavior. *eLife* 12, 2023.

- **Link:** [doi:10.7554/elife.86076](https://doi.org/10.7554/eLife.86076) · open (PMC10522332)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5281/zenodo.19424913: Zenodo record 19424913: not fetched: 1 files, 88.7 GB, over the limit of 15 GB for one deposit.
- **Folder:** `mano-2023` · [[Mano 2023]]
- B · article
- For: [[Q009 image motion response|Q009]], [[limitations#^E5|E5]], experiment library

#### [ ] Bahl 2013

Bahl A et al. Object tracking in motion-blind flies. *Nature Neuroscience* 16(6):730-8, 2013.

- **Link:** [doi:10.1038/nn.3386](https://doi.org/10.1038/nn.3386) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nn.3386): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bahl-2013` · [[Bahl 2013]]
- B · article
- For: experiment library, [[limitations#^E1|E1]], [[limitations#^E2|E2]], [[Q009 image motion response|Q009]]

#### [ ] Maimon 2008

Maimon G, Straw AD, Dickinson MH. A simple vision-based algorithm for decision making in flying Drosophila. *Current Biology* 18(6):464-70, 2008.

- **Link:** [doi:10.1016/j.cub.2008.02.054](https://doi.org/10.1016/j.cub.2008.02.054) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2008.02.054): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `maimon-2008` · [[Maimon 2008]]
- B · article
- For: experiment library, [[limitations#^E2|E2]]

#### [x] Ofstad 2011

Ofstad TA, Zuker CS, Reiser MB. Visual place learning in Drosophila melanogaster. *Nature* 474(7350):204-7, 2011.

- **Link:** [doi:10.1038/nature10131](https://doi.org/10.1038/nature10131) · open (PMC3169673)
- **Folder:** `ofstad-2011` · [[Ofstad 2011]]
- B · article
- For: [[limitations#^D3|D3]], experiment library, [[limitations#^J1|J1]], plan phase 9, plan phase 12

#### [ ] Giraldo 2018

Giraldo YM et al. Sun Navigation Requires Compass Neurons in Drosophila. *Current Biology* 28(17):2845-2852.e4, 2018.

- **Link:** [doi:10.1016/j.cub.2018.07.002](https://doi.org/10.1016/j.cub.2018.07.002) · open (PMC7301569)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2018.07.002): the text is in.
- **Folder:** `giraldo-2018` · [[Giraldo 2018]]
- B · article
- For: experiment library, [[limitations#^E3|E3]] (brightness as such reaches nothing)

#### [ ] Wernet 2011

Wernet MF et al. Genetic dissection reveals two separate retinal substrates for polarization vision in Drosophila. *Current Biology* 22(1):12-20, 2011.

- **Link:** [doi:10.1016/j.cub.2011.11.028](https://doi.org/10.1016/j.cub.2011.11.028) · open (PMC3258365)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2011.11.028): the text is in.
- **Folder:** `wernet-2011` · [[Wernet 2011]]
- B · article
- For: [[limitations#^E3|E3]], experiment library, [[Q023 photoreceptor columns|Q023]]

#### [x] Geurten 2014

Geurten BR et al. Saccadic body turns in walking Drosophila. *Frontiers in Behavioral Neuroscience* 8:365, 2014.

- **Link:** [doi:10.3389/fnbeh.2014.00365](https://doi.org/10.3389/fnbeh.2014.00365) · open (PMC4205811)
- **Folder:** `geurten-2014` · [[Geurten 2014]]
- B · article
- For: [[limitations#^G5|G5]], [[limitations#^G7|G7]], [[limitations#^E4|E4]], experiment library, [[Q021 body constants|Q021]], [[limitations#^G4|G4]]

#### [ ] Bender 2006

Bender JA, Dickinson MH. Visual stimulation of saccades in magnetically tethered Drosophila. *The Journal of Experimental Biology* 209(Pt 16):3170-82, 2006.

- **Link:** [doi:10.1242/jeb.02369](https://doi.org/10.1242/jeb.02369) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.02369): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bender-2006` · [[Bender 2006]]
- B · article
- For: [[Q008 escape direction|Q008]], [[Q013 flight turn neurons|Q013]], [[limitations#^F4|F4]], [[Q030 the tick|Q030]], experiment library

#### [ ] Mongeau 2017

Mongeau JM, Frye MA. Drosophila Spatiotemporally Integrates Visual Signals to Control Saccades. *Current Biology* 27(19):2901-2914.e2, 2017.

- **Link:** [doi:10.1016/j.cub.2017.08.035](https://doi.org/10.1016/j.cub.2017.08.035) · open (PMC5634948)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (4 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2017.08.035): the text is in.
- **Folder:** `mongeau-2017` · [[Mongeau 2017]]
- B · article
- For: [[Q009 image motion response|Q009]], experiment library, model

#### [ ] Yamaguchi 2010

Yamaguchi S, Desplan C, Heisenberg M. Contribution of photoreceptor subtypes to spectral wavelength preference in Drosophila. *Proceedings of the National Academy of Sciences of the United States of America* 107(12):5634-9, 2010.

- **Link:** [doi:10.1073/pnas.0809398107](https://doi.org/10.1073/pnas.0809398107) · open (PMC2851746)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.0809398107): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `yamaguchi-2010` · [[Yamaguchi 2010]]
- B · article
- For: [[limitations#^E3|E3]], [[limitations#^A6|A6]], experiment library

#### [ ] Mronz 2008

Mronz M, Lehmann FO. The free-flight response of Drosophila to motion of the visual environment. *The Journal of Experimental Biology* 211(Pt 13):2026-45, 2008.

- **Link:** [doi:10.1242/jeb.008268](https://doi.org/10.1242/jeb.008268) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.008268): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `mronz-2008` · [[Mronz 2008]]
- B · article
- For: [[Q009 image motion response|Q009]], experiment library, body, [[Q021 body constants|Q021]], [[limitations#^G4|G4]]

#### [ ] Reiser 2012

Reiser MB, Dickinson MH. Visual motion speed determines a behavioral switch from forward flight to expansion avoidance in Drosophila. *The Journal of Experimental Biology* 216(Pt 4):719-32, 2012.

- **Link:** [doi:10.1242/jeb.074732](https://doi.org/10.1242/jeb.074732) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.074732): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `reiser-2012` · [[Reiser 2012]]
- B · article
- For: [[limitations#^E4|E4]], [[limitations#^G5|G5]], [[Q009 image motion response|Q009]], experiment library

### 4.9. The central complex as far as vision drives it

#### [x] Garner 2024

Garner D et al. Connectomic reconstruction predicts visual features used for navigation. *Nature* 634(8032):181-190, 2024.

- **Link:** [doi:10.1038/s41586-024-07967-z](https://doi.org/10.1038/s41586-024-07967-z) · open (PMC11446847)
- **Folder:** `garner-2024` · [[Garner 2024]]
- A · article
- For: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[limitations#^E3|E3]], model, experiment library

#### [x] Seelig 2015

Seelig JD, Jayaraman V. Neural dynamics for landmark orientation and angular path integration. *Nature* 521(7551):186-91, 2015.

- **Link:** [doi:10.1038/nature14446](https://doi.org/10.1038/nature14446) · open (PMC4704792)
- **Folder:** `seelig-2015` · [[Seelig 2015]]
- B · article
- For: [[limitations#^B6|B6]], experiment library, model

#### [ ] Kim 2017b

Kim SS et al. Ring attractor dynamics in the Drosophila central brain. *Science* 356(6340):849-853, 2017.

- **Link:** [doi:10.1126/science.aal4835](https://doi.org/10.1126/science.aal4835) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.aal4835): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kim-2017b` · [[Kim 2017b]]
- B · article
- For: experiment library, [[limitations#^B7|B7]], model. (Key has a "b" to keep it apart from Kim, Fenk, Lyu and Maimon 2017.)

#### [x] Green 2019

Green J et al. A neural heading estimate is compared with an internal goal to guide oriented navigation. *Nature Neuroscience* 22(9):1460-1468, 2019.

- **Link:** [doi:10.1038/s41593-019-0444-x](https://doi.org/10.1038/s41593-019-0444-x) · open (PMC7688015)
- **Folder:** `green-2019` · [[Green 2019]]
- B · article
- For: experiment library, [[limitations#^D1|D1]]

#### [x] Westeinde 2024

Westeinde EA et al. Transforming a head direction signal into a goal-oriented steering command. *Nature* 626(8000):819-826, 2024.

- **Link:** [doi:10.1038/s41586-024-07039-2](https://doi.org/10.1038/s41586-024-07039-2) · open (PMC10881397)
- **Folder:** `westeinde-2024` · [[Westeinde 2024]]
- B · article
- For: [[Q006 steering bias|Q006]], experiment library, model. (PubMed also lists an author correction, Nature 639:E21, 2025.)

#### [x] Hulse 2021

Hulse BK et al. A connectome of the Drosophila central complex reveals network motifs suitable for flexible navigation and context-dependent action selection. *eLife* 10, 2021.

- **Link:** [doi:10.7554/elife.66039](https://doi.org/10.7554/eLife.66039) · open (PMC9477501)
- **Folder:** `hulse-2021` · [[Hulse 2021]]
- B · article
- For: [[limitations#^A5|A5]], model

#### [x] Seelig 2013

Seelig JD, Jayaraman V. Feature detection and orientation tuning in the Drosophila central complex. *Nature* 503(7475):262-6, 2013.

- **Link:** [doi:10.1038/nature12601](https://doi.org/10.1038/nature12601) · open (PMC3830704)
- **Folder:** `seelig-2013` · [[Seelig 2013]]
- B · article
- For: [[limitations#^E3|E3]], [[limitations#^D4|D4]], experiment library

### 4.10. Stimulus and arena standards

#### [ ] Isaacson 2022

Isaacson M et al. A high-speed, modular display system for diverse neuroscience applications. *bioRxiv*, 2022.

- **Link:** [doi:10.1101/2022.08.02.502550](https://doi.org/10.1101/2022.08.02.502550) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2022.08.02.502550): it is not in Europe PMC's open set and its publisher does not serve a plain fetch; https://reiserlab.github.io/Modular-LED-Display: to be looked at by hand.
- **Data and code:** https://reiserlab.github.io/Modular-LED-Display (the laboratory's documentation site for the display system, found by web search; not opened)
- **Folder:** `isaacson-2022` · [[Isaacson 2022]]
- A · preprint
- For: [[Q009 image motion response|Q009]], [[limitations#^E2|E2]], [[Q030 the tick|Q030]], experiment library, arena standards

#### [ ] Reiser 2007

Reiser MB, Dickinson MH. A modular display system for insect behavioral neuroscience. *Journal of Neuroscience Methods* 167(2):127-39, 2007.

- **Link:** [doi:10.1016/j.jneumeth.2007.07.019](https://doi.org/10.1016/j.jneumeth.2007.07.019) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.jneumeth.2007.07.019): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `reiser-2007` · [[Reiser 2007]]
- B · article
- For: [[Q009 image motion response|Q009]], experiment library, arena standards

#### [x] Moore 2014

Moore RJ et al. FicTrac: a visual method for tracking spherical motion and generating fictive animal paths. *Journal of Neuroscience Methods* 225:106-19, 2014.

- **Link:** [doi:10.1016/j.jneumeth.2014.01.010](https://doi.org/10.1016/j.jneumeth.2014.01.010) · unknown
- **Folder:** `moore-2014` · [[Moore 2014]]
- C · article
- For: [[Q009 image motion response|Q009]], experiment library, arena standards

## 5. Legs, walking, the nerve cord and the body

### 5.1. Leg muscles and motor neurons

*Listed elsewhere on this page: Özdil 2025 (under Start here).*

#### [ ] Baek 2009

Baek M, Mann RS. Lineage and birth date specify motor neuron targeting and dendritic architecture in adult Drosophila. *J Neurosci* 29(21):6904-16, 2009.

- **Link:** [doi:10.1523/jneurosci.1585-09.2009](https://doi.org/10.1523/JNEUROSCI.1585-09.2009) · open (PMC6665603)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.1585-09.2009): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `baek-2009` · [[Baek 2009]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^A9|A9]]

#### [ ] Soler 2004

Soler C et al. Coordinated development of muscles and tendons of the Drosophila leg. *Development* 131(24):6041-51, 2004.

- **Link:** [doi:10.1242/dev.01527](https://doi.org/10.1242/dev.01527) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/dev.01527): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `soler-2004` · [[Soler 2004]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H5|H5]], body

#### [ ] Brierley 2012

Brierley DJ et al. Developmental origins and architecture of Drosophila leg motoneurons. *J Comp Neurol* 520(8):1629-49, 2012.

- **Link:** [doi:10.1002/cne.23003](https://doi.org/10.1002/cne.23003) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/cne.23003): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `brierley-2012` · [[Brierley 2012]]
- B · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^A9|A9]]

#### [x] Kuan 2020

Kuan AT, Phelps JS, Thomas LA, Nguyen TM, Han J, Chen CL, Azevedo AW, et al. (12 authors; last authors Pacureanu A, Lee WA). Dense neuronal reconstruction through X-ray holographic nano-tomography. *Nat Neurosci* 23(12):1637-1643, 2020.

- **Link:** [doi:10.1038/s41593-020-0704-9](https://doi.org/10.1038/s41593-020-0704-9) · open (PMC8354006)
- **Folder:** `kuan-2020` · [[Kuan 2020]]
- B · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H5|H5]], [[limitations#^E8|E8]]

#### [x] Sustar 2026

Sustar A et al. [[glutamate|Glutamate]] receptor composition at Drosophila neuromuscular junctions depends on developmental stage and muscle identity. *eLife* 15, 2026.

- **Link:** [doi:10.7554/elife.111371](https://doi.org/10.7554/eLife.111371) · open (PMC13722416; eLife)
- **Folder:** `sustar-2026` · [[Sustar 2026]]
- B · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H4|H4]]

#### [ ] Hooper 2009

Hooper SL et al. Neural control of unloaded leg posture and of leg swing in stick insect, cockroach, and mouse differs from that in larger animals. *J Neurosci* 29(13):4109-19, 2009.

- **Link:** [doi:10.1523/jneurosci.5510-08.2009](https://doi.org/10.1523/JNEUROSCI.5510-08.2009) · open (PMC6665391)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.5510-08.2009): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `hooper-2009` · [[Hooper 2009]]
- B · article
- For: [[limitations#^H4|H4]], [[limitations#^H8|H8]], [[limitations#^I1|I1]], body

#### [x] Ache 2013

Ache JM, Matheson T. Passive joint forces are tuned to limb use in insects and drive movements without motor activity. *Curr Biol* 23(15):1418-26, 2013.

- **Link:** [doi:10.1016/j.cub.2013.06.024](https://doi.org/10.1016/j.cub.2013.06.024) · open (PMC3739007)
- **Folder:** `ache-2013` · [[Ache 2013]]
- B · article
- For: [[limitations#^H7|H7]], [[limitations#^H8|H8]], body

#### [ ] Guschlbauer 2007

Guschlbauer C, Scharstein H, Büschges A. The extensor tibiae muscle of the stick insect: biomechanical properties of an insect walking leg muscle. *J Exp Biol* 210(Pt 6):1092-108, 2007.

- **Link:** [doi:10.1242/jeb.02729](https://doi.org/10.1242/jeb.02729) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.02729): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `guschlbauer-2007` · [[Guschlbauer 2007]]
- B · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H4|H4]]

#### [ ] Enriquez 2015

Enriquez J et al. Specification of individual adult motor neuron morphologies by combinatorial transcription factor codes. *Neuron* 86(4):955-970, 2015.

- **Link:** [doi:10.1016/j.neuron.2015.04.011](https://doi.org/10.1016/j.neuron.2015.04.011) · open (PMC4441546)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (9 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2015.04.011): the text is in.
- **Folder:** `enriquez-2015` · [[Enriquez 2015]]
- C · article
- For: [[Q028 leg motor neurons|Q028]], experiment library

### 5.2. Leg mechanics and kinematics

#### [x] Ispizua 2026

Ispizua JI, Abe ETT, Yan J, Othayoth R, Sawtelle S, Atkins F, Shiozaki HM, et al. (16 authors; last authors Tuthill JC, Johnson RE). Whole-body 3D kinematics of freely behaving Drosophila. *bioRxiv*, 2026.

- **Link:** [doi:10.64898/2026.05.03.722293](https://doi.org/10.64898/2026.05.03.722293) · open (PMC13174342; bioRxiv)
- **Folder:** `ispizua-2026` · [[Ispizua 2026]]
- A · preprint
- For: [[Q028 leg motor neurons|Q028]], [[Q029 which animal is the body|Q029]], [[limitations#^H7|H7]], [[limitations#^M3|M3]], body

#### [ ] Karashchuk 2021

Karashchuk P et al. Anipose: A toolkit for robust markerless 3D pose estimation. *Cell Rep* 36(13):109730, 2021.

- **Link:** [doi:10.1016/j.celrep.2021.109730](https://doi.org/10.1016/j.celrep.2021.109730) · open (PMC8498918)
- **Still wanted (2026-11-18, after an unattended fetch):** https://datadryad.org/dataset/doi:10.5061/dryad.nzs7h44s4: not fetched: Dryad hands files out to a browser only; https://doi.org/10.5061/dryad.nzs7h44s4: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.5061/dryad.nzs7h44s4> (search result: "Fly and mouse tracking models and kinematics related to Anipose toolkit paper", with `flyangles-dataset.zip`, 3D kinematics from 39 wild-type Berlin flies; not opened)
- **Folder:** `karashchuk-2021` · [[Karashchuk 2021]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H5|H5]], [[limitations#^H15|H15]], body

#### [ ] Pratt 2024

Pratt BG et al. Miniature linear and split-belt treadmills reveal mechanisms of adaptive motor control in walking Drosophila. *Curr Biol* 34(19):4368-4381.e5, 2024.

- **Link:** [doi:10.1016/j.cub.2024.08.006](https://doi.org/10.1016/j.cub.2024.08.006) · open (PMC11461123)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (8 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2024.08.006): the text is in; https://datadryad.org/dataset/doi:10.5061/dryad.mpg4f4r73: not fetched: Dryad hands files out to a browser only; https://doi.org/10.5061/dryad.mpg4f4r73: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.5061/dryad.mpg4f4r73> (search result: tracked keypoints of treadmill, freely and tethered walking flies; not opened)
- **Folder:** `pratt-2024` · [[Pratt 2024]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^E8|E8]], experiment library

#### [ ] Haustein 2024

Haustein M et al. A leg model based on anatomical landmarks to study 3D joint kinematics of walking in Drosophila melanogaster. *Front Bioeng Biotechnol* 12:1357598, 2024.

- **Link:** [doi:10.3389/fbioe.2024.1357598](https://doi.org/10.3389/fbioe.2024.1357598) · open (PMC11233710)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.7910/DVN/BBNPYX: Dataverse (dataverse.harvard.edu): 258 of 259 files in `data/dataverse-bbnpyx/`; failed: 201217_bolt-Chr_Fly03_M_T002cam-1.mp4.
- **Folder:** `haustein-2024` · [[Haustein 2024]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H2|H2]], [[limitations#^H7|H7]], [[limitations#^H15|H15]], body

#### [ ] Ono 2025

Nozomi Ono et al. Bi-Axial Micro Force Plate Utilizing Dual Laser Displacement Meters for Ground Reaction Force Measurement in Fruit Flies. *IEEE Sensors Journal*, 2025.

- **Link:** [doi:10.1109/jsen.2025.3557095](https://doi.org/10.1109/JSEN.2025.3557095) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1109/JSEN.2025.3557095): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ono-2025` · [[Ono 2025]]
- A · article
- For: [[limitations#^I1|I1]], [[limitations#^H8|H8]], [[limitations#^M3|M3]], body

#### [ ] Ono 2026a

Nozomi Ono et al. Ground reaction force measurement of fruit flies using a tilt-adjustable biaxial micro force plate. *Mechanical Engineering Journal*, 2026.

- **Link:** [doi:10.1299/mej.26-00125](https://doi.org/10.1299/mej.26-00125) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1299/mej.26-00125): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ono-2026a` · [[Ono 2026a]]
- B · article
- For: [[limitations#^H9|H9]], [[limitations#^I1|I1]], body

#### [ ] Sugimoto 2022

Takumi Sugimoto et al. Measurement method of a microspring-supported force plate with an external laser displacement meter. *Measurement Science and Technology*, 2022.

- **Link:** [doi:10.1088/1361-6501/ac7b12](https://doi.org/10.1088/1361-6501/ac7b12) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1088/1361-6501/ac7b12): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `sugimoto-2022` · [[Sugimoto 2022]]
- B · article
- For: [[Q021 body constants|Q021]], [[Q029 which animal is the body|Q029]], [[limitations#^A2|A2]]

#### [x] Ramdya 2017

Ramdya P et al. Climbing favours the tripod gait over alternative faster insect gaits. *Nat Commun* 8:14494, 2017.

- **Link:** [doi:10.1038/ncomms14494](https://doi.org/10.1038/ncomms14494) · open (PMC5321742)
- **Folder:** `ramdya-2017` · [[Ramdya 2017]]
- B · article
- For: [[limitations#^H9|H9]], [[limitations#^G1|G1]], experiment library, body

#### [ ] Hüsken 2015

Hüsken M, Hufnagel K, Mende K, Appel E, Meyer H, Peisker H, Tögel M, et al. (11 authors; last authors Gorb SN, Paululat A). Adhesive pad differentiation in Drosophila melanogaster depends on the Polycomb group gene Su(z)2. *J Exp Biol* 218(Pt 8):1159-65, 2015.

- **Link:** [doi:10.1242/jeb.108332](https://doi.org/10.1242/jeb.108332) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.108332): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `husken-2015` · [[Husken 2015]]
- B · article
- For: [[limitations#^H9|H9]], body

#### [ ] Chun 2021

Chun C, Biswas T, Bhandawat V. Drosophila uses a tripod gait across all walking speeds, and the geometry of the tripod is important for speed control. *eLife* 10, 2021.

- **Link:** [doi:10.7554/elife.65878](https://doi.org/10.7554/eLife.65878) · open (PMC7932689; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.5061/dryad.m63xsj41g: not fetched: Dryad hands files out to a browser only.
- **Folder:** `chun-2021` · [[Chun 2021]]
- B · article
- For: [[limitations#^G1|G1]], [[limitations#^G7|G7]], [[limitations#^H8|H8]], body

#### [x] Wang-Chen 2026a

Wang-Chen S et al. Precise kinematic and muscle recording in freely behaving flies enabled by closed-loop tracking and annotation-free pose estimation. *bioRxiv*, 2026.

- **Link:** [www.epfl.ch/labs/ramdya-lab/wp-content/uploads/2026/03/WangChen_Spotlight_bioRxiv_v1.pdf](https://www.epfl.ch/labs/ramdya-lab/wp-content/uploads/2026/03/WangChen_Spotlight_bioRxiv_v1.pdf) · open (laboratory page; no DOI was returned by any tool)
- **Folder:** `wang-chen-2026a` · [[Wang-Chen 2026a]]
- B · preprint
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H5|H5]], [[limitations#^H6|H6]]

### 5.3. Walking behaviour, quantified

*Listed elsewhere on this page: [[Strauss 1990]] (under Start here).*

#### [x] Mendes 2013

Mendes CS et al. Quantification of gait parameters in freely walking wild type and sensory deprived Drosophila melanogaster. *eLife* 2:e00231, 2013.

- **Link:** [doi:10.7554/elife.00231](https://doi.org/10.7554/eLife.00231) · open (PMC3545443; eLife)
- **Data and code:** none deposited; three videos on the article page (not fetched); the tracking program FlyWalker at a laboratory address (not fetched). Fetched 2026-11-17 in place of [[Strauss 1990]].
- **Folder:** `mendes-2013` · [[Mendes 2013]]
- A · article
- For: [[Q021 body constants|Q021]], [[limitations#^G4|G4]], [[limitations#^G7|G7]], [[limitations#^E8|E8]], experiment library

#### [x] DeAngelis 2019

DeAngelis BD, Zavatone-Veth JA, Clark DA. The manifold structure of limb coordination in walking Drosophila. *eLife* 8, 2019.

- **Link:** [doi:10.7554/elife.46409](https://doi.org/10.7554/eLife.46409) · open (PMC6598772; eLife)
- **Data and code:** <https://doi.org/10.5061/dryad.3p9h20r> (Dryad, CC0, 8.33 GB: the walking flies' limb and body kinematics; Dryad gives files to a browser and not to a plain fetch, so the user fetched it; in the folder, 2026-11-17, six files with the sizes Dryad names); <https://github.com/ClarkLabCode/GaitPaperCode> (GPL-3.0). The article and the code were fetched 2026-11-17 in place of [[Strauss 1990]].
- **Folder:** `deangelis-2019` · [[DeAngelis 2019]]
- A · article
- For: [[Q021 body constants|Q021]], [[limitations#^G1|G1]], [[limitations#^G4|G4]], [[limitations#^G7|G7]]

#### [ ] Wosnitza 2013

Wosnitza A et al. Inter-leg coordination in the control of walking speed in Drosophila. *J Exp Biol* 216(Pt 3):480-91, 2013.

- **Link:** [doi:10.1242/jeb.078139](https://doi.org/10.1242/jeb.078139) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.078139): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `wosnitza-2013` · [[Wosnitza 2013]]
- A · article
- For: [[Q021 body constants|Q021]], [[limitations#^G1|G1]], [[limitations#^G7|G7]]

#### [ ] Szczecinski 2018

Szczecinski NS et al. Static stability predicts the continuum of interleg coordination patterns in Drosophila. *J Exp Biol* 221(Pt 22), 2018.

- **Link:** [doi:10.1242/jeb.189142](https://doi.org/10.1242/jeb.189142) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.189142): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `szczecinski-2018` · [[Szczecinski 2018]]
- B · article
- For: [[limitations#^G1|G1]], model

#### [x] Godesberg 2024

Godesberg V, Bockemühl T, Büschges A. Natural variability and individuality of walking behavior in Drosophila. *J Exp Biol* 227(22), 2024.

- **Link:** [doi:10.1242/jeb.247878](https://doi.org/10.1242/jeb.247878) · open (PMC11607691)
- **Folder:** `godesberg-2024` · [[Godesberg 2024]]
- B · article
- For: [[limitations#^L1|L1]], [[limitations#^L2|L2]], body

#### [ ] York 2022

York RA, Brezovec LE, Coughlan J, Herbst S, Krieger A, Lee SY, Pratt B, et al. (13 authors; last authors Tuthill JC, Clandinin TR). The evolutionary trajectory of drosophilid walking. *Curr Biol* 32(14):3005-3015.e6, 2022.

- **Link:** [doi:10.1016/j.cub.2022.05.039](https://doi.org/10.1016/j.cub.2022.05.039) · open (PMC9329251)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2022.05.039): the text is in; https://datadryad.org/dataset/doi:10.5061/dryad.z8w9ghxfc: not fetched: Dryad hands files out to a browser only; https://doi.org/10.5061/dryad.z8w9ghxfc: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.5061/dryad.z8w9ghxfc> (search result; not opened)
- **Folder:** `york-2022` · [[York 2022]]
- B · article
- For: [[Q021 body constants|Q021]], [[limitations#^D1|D1]], experiment library

#### [ ] Katsov 2017

Katsov AY et al. Dynamic structure of locomotor behavior in walking fruit flies. *eLife* 6, 2017.

- **Link:** [doi:10.7554/elife.26410](https://doi.org/10.7554/eLife.26410) · open (PMC5526672; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.854j2: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://doi.org/10.5061/dryad.854j2> (the Dryad DOI appeared in a search result through a library proxy; not opened)
- **Folder:** `katsov-2017` · [[Katsov 2017]]
- B · article
- For: experiment library, [[limitations#^D1|D1]]

#### [ ] Martin 2004

Martin JR. A portrait of locomotor behaviour in Drosophila determined by a video-tracking paradigm. *Behav Processes* 67(2):207-19, 2004.

- **Link:** [doi:10.1016/j.beproc.2004.04.003](https://doi.org/10.1016/j.beproc.2004.04.003) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.beproc.2004.04.003): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `martin-2004` · [[Martin 2004]]
- B · article
- For: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[Q021 body constants|Q021]]

#### [ ] Gattuso 2025

Gattuso HC et al. Inhibitory control explains locomotor statistics in walking Drosophila. *Proc Natl Acad Sci U S A* 122(16):e2407626122, 2025.

- **Link:** [doi:10.1073/pnas.2407626122](https://doi.org/10.1073/pnas.2407626122) · open (PMC12037020)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5281/zenodo.15047774: Zenodo record 15047774: not fetched: 3 files, 16.6 GB, over the limit of 15 GB for one deposit.
- **Folder:** `gattuso-2025` · [[Gattuso 2025]]
- B · article
- For: [[Q006 steering bias|Q006]], [[Q011 walking pathways coupled|Q011]], experiment library, model

### 5.4. Leg mechanosensation

#### [ ] Mamiya 2023

Mamiya A, Sustar A, Siwanowicz I, Qi Y, Lu TC, Gurung P, Chen C, et al. (14 authors; last authors Mhatre N, Tuthill JC). Biomechanical origins of proprioceptor feature selectivity and topographic maps in the Drosophila leg. *Neuron* 111(20):3230-3243.e14, 2023.

- **Link:** [doi:10.1016/j.neuron.2023.07.009](https://doi.org/10.1016/j.neuron.2023.07.009) · open (PMC10644877)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (7 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2023.07.009): the text is in.
- **Folder:** `mamiya-2023` · [[Mamiya 2023]]
- A · article
- For: [[limitations#^E8|E8]], [[limitations#^E9|E9]], [[Q028 leg motor neurons|Q028]], model

#### [ ] Dallmann 2025

Dallmann CJ et al. Selective presynaptic inhibition of leg proprioception in behaving Drosophila. *Nature* 647(8089):445-453, 2025.

- **Link:** [doi:10.1038/s41586-025-09554-2](https://doi.org/10.1038/s41586-025-09554-2) · open (PMC13070307)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (9 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41586-025-09554-2): the text is in; https://doi.org/10.5061/dryad.gqnk98t16: not fetched: Dryad hands files out to a browser only.
- **Folder:** `dallmann-2025` · [[Dallmann 2025]]
- A · article
- For: [[limitations#^E8|E8]], [[limitations#^B3|B3]], [[limitations#^B4|B4]], [[Q002 leg contact and flight|Q002]], model

#### [ ] Pratt 2026

Pratt BG et al. Proprioceptive limit detectors contribute to sensorimotor control of the Drosophila leg. *Nat Commun* 17(1), 2026.

- **Link:** [doi:10.1038/s41467-026-69333-z](https://doi.org/10.1038/s41467-026-69333-z) · open (PMC13009157)
- **Still wanted (2026-11-18, after an unattended fetch):** https://datadryad.org/dataset/doi:10.5061/dryad.fxpnvx153: not fetched: Dryad hands files out to a browser only; 10.5061/dryad.fxpnvx153: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.5061/dryad.fxpnvx153> (search result, under the preprint's title; not opened)
- **Folder:** `pratt-2026` · [[Pratt 2026]]
- A · article
- For: [[limitations#^E9|E9]], [[Q028 leg motor neurons|Q028]], experiment library

#### [ ] Custódio 2026

Ricardo Duarte Custódio et al. Role of leg campaniform sensilla proprioceptive feedback in Drosophila melanogaster adaptive walking. *bioRxiv*, 2026.

- **Link:** [doi:10.64898/2026.07.22.740025](https://doi.org/10.64898/2026.07.22.740025) · open (bioRxiv) (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.64898/2026.07.22.740025): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `custodio-2026` · [[Custodio 2026]]
- A · preprint
- For: [[limitations#^E9|E9]], [[Q002 leg contact and flight|Q002]], experiment library

#### [ ] Elabbady 2026

Elabbady L et al. A central somatotopic map of the fly leg supports spatially targeted grooming. *Curr Biol* 36(9):2192-2206.e4, 2026.

- **Link:** [doi:10.1016/j.cub.2026.03.045](https://doi.org/10.1016/j.cub.2026.03.045) · open (PMC13078724)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2026.03.045): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `elabbady-2026` · [[Elabbady 2026]]
- A · article
- For: [[Q010 touch turns the fly|Q010]], [[Q002 leg contact and flight|Q002]], [[limitations#^E6|E6]], experiment library, [[Q028 leg motor neurons|Q028]]

#### [ ] Chen 2021

Chen C et al. Functional architecture of neural circuits for leg proprioception in Drosophila. *Curr Biol* 31(23):5163-5175.e7, 2021.

- **Link:** [doi:10.1016/j.cub.2021.09.035](https://doi.org/10.1016/j.cub.2021.09.035) · open (PMC8665017)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.rfj6q57bm: not fetched: Dryad hands files out to a browser only.
- **Folder:** `chen-2021` · [[Chen 2021]]
- B · article
- For: [[limitations#^E8|E8]], model, experiment library

#### [x] Lee 2025

Lee SJ et al. Divergent neural circuits for proprioceptive and exteroceptive sensing of the Drosophila leg. *Nat Commun* 16(1):4105, 2025.

- **Link:** [doi:10.1038/s41467-025-59302-3](https://doi.org/10.1038/s41467-025-59302-3) · open (PMC12048489)
- **Folder:** `lee-2025` · [[Lee 2025]]
- B · article
- For: [[limitations#^E8|E8]], [[limitations#^A4|A4]], [[Q002 leg contact and flight|Q002]]

#### [ ] Dinges 2021

Dinges GF et al. Location and arrangement of campaniform sensilla in Drosophila melanogaster. *J Comp Neurol* 529(4):905-925, 2021.

- **Link:** [doi:10.1002/cne.24987](https://doi.org/10.1002/cne.24987) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/cne.24987): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dinges-2021` · [[Dinges 2021]]
- B · article
- For: [[limitations#^E9|E9]], [[Q002 leg contact and flight|Q002]]

#### [ ] Saltin 2025

Saltin BD et al. A parametric finite element model of leg campaniform sensilla in Drosophila to study campaniform sensilla location and arrangement. *J R Soc Interface* 22(226):20240559, 2025.

- **Link:** [doi:10.1098/rsif.2024.0559](https://doi.org/10.1098/rsif.2024.0559) · open (PMC12056673)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1098/rsif.2024.0559): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `saltin-2025` · [[Saltin 2025]]
- B · article
- For: [[limitations#^E9|E9]], [[Q002 leg contact and flight|Q002]], model

#### [ ] Chockley 2022

Chockley AS et al. Subsets of leg proprioceptors influence leg kinematics but not interleg coordination in Drosophila melanogaster walking. *J Exp Biol* 225(20), 2022.

- **Link:** [doi:10.1242/jeb.244245](https://doi.org/10.1242/jeb.244245) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.244245): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `chockley-2022` · [[Chockley 2022]]
- B · article
- For: [[limitations#^E8|E8]], experiment library

#### [ ] Medeiros 2024

Medeiros AM et al. Mechanosensory bristles mediate avoidance behavior by triggering sustained local motor activity in Drosophila melanogaster. *Curr Biol* 34(13):2812-2830.e5, 2024.

- **Link:** [doi:10.1016/j.cub.2024.05.021](https://doi.org/10.1016/j.cub.2024.05.021) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2024.05.021): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `medeiros-2024` · [[Medeiros 2024]]
- B · article
- For: [[Q002 leg contact and flight|Q002]], [[Q010 touch turns the fly|Q010]], experiment library, and the open item in [[references]]

#### [ ] Tsubouchi 2017

Tsubouchi A et al. Topological and modality-specific representation of somatosensory information in the fly brain. *Science* 358(6363):615-623, 2017.

- **Link:** [doi:10.1126/science.aan4428](https://doi.org/10.1126/science.aan4428) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.aan4428): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `tsubouchi-2017` · [[Tsubouchi 2017]]
- B · article
- For: [[Q002 leg contact and flight|Q002]], [[Q003 loss of contact starts flight|Q003]], [[limitations#^E6|E6]], [[limitations#^E8|E8]], [[limitations#^E9|E9]]

#### [ ] Höltje 2003

Höltje M, Hustert R. Rapid mechano-sensory pathways code leg impact and elicit very rapid reflexes in insects. *J Exp Biol* 206(Pt 16):2715-24, 2003.

- **Link:** [doi:10.1242/jeb.00492](https://doi.org/10.1242/jeb.00492) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.00492): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `holtje-2003` · [[Holtje 2003]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[Q028 leg motor neurons|Q028]]

#### [ ] Tuthill 2016

Tuthill JC, Wilson RI. Mechanosensation and Adaptive Motor Control in Insects. *Curr Biol* 26(20):R1022-R1038, 2016.

- **Link:** [doi:10.1016/j.cub.2016.06.070](https://doi.org/10.1016/j.cub.2016.06.070) · open (PMC5120761)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2016.06.070): the text is in.
- **Folder:** `tuthill-2016` · [[Tuthill 2016]]
- B · review
- For: [[Q030 the tick|Q030]], [[limitations#^E8|E8]], [[limitations#^E9|E9]]

### 5.5. Nerve cord circuits for walking

*Listed elsewhere on this page: [[Kuo 2026]] (under Start here).*

#### [ ] Bidaye 2026

Bidaye SS et al. Central versus peripheral neural control of a coordinated walking pattern in Drosophila. *bioRxiv*, 2026.

- **Link:** [doi:10.64898/2026.04.29.721658](https://doi.org/10.64898/2026.04.29.721658) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.64898/2026.04.29.721658): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bidaye-2026` · [[Bidaye 2026]]
- A · preprint
- For: [[Q011 walking pathways coupled|Q011]], [[Q002 leg contact and flight|Q002]], [[Q028 leg motor neurons|Q028]], experiment library

#### [ ] Berendes 2016

Berendes V et al. Speed-dependent interplay between local pattern-generating activity and sensory signals during walking in Drosophila. *J Exp Biol* 219(Pt 23):3781-3793, 2016.

- **Link:** [doi:10.1242/jeb.146720](https://doi.org/10.1242/jeb.146720) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.146720): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `berendes-2016` · [[Berendes 2016]]
- B · article
- For: [[Q028 leg motor neurons|Q028]], model

#### [x] Gowda 2018

Gowda SBM et al. GABAergic inhibition of leg motoneurons is required for normal walking behavior in freely moving Drosophila. *Proc Natl Acad Sci U S A* 115(9):E2115-E2124, 2018.

- **Link:** [doi:10.1073/pnas.1713869115](https://doi.org/10.1073/pnas.1713869115) · open (PMC5834679)
- **Folder:** `gowda-2018` · [[Gowda 2018]]
- B · article
- For: [[limitations#^B5|B5]], [[Q028 leg motor neurons|Q028]], experiment library

#### [x] Syed 2026

Syed DS, Ravbar P, Simpson JH. Inhibitory circuits control leg movements during Drosophila grooming. *eLife* 14, 2026.

- **Link:** [doi:10.7554/elife.106446](https://doi.org/10.7554/eLife.106446) · open (PMC12844901; eLife)
- **Folder:** `syed-2026` · [[Syed 2026]]
- B · article
- For: [[Q028 leg motor neurons|Q028]], model, experiment library

#### [ ] Harris 2015

Harris RM et al. Neuron hemilineages provide the functional ground plan for the Drosophila ventral nervous system. *eLife* 4, 2015.

- **Link:** [doi:10.7554/elife.04493](https://doi.org/10.7554/eLife.04493) · open (PMC4525104; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.04493.039.
- **Folder:** `harris-2015` · [[Harris 2015]]
- B · article
- For: experiment library, model, [[Q028 leg motor neurons|Q028]], [[limitations#^L3|L3]]

#### [ ] Bidaye 2018

Bidaye SS, Bockemühl T, Büschges A. Six-legged walking in insects: how CPGs, peripheral feedback, and descending signals generate coordinated and adaptive motor rhythms. *J Neurophysiol* 119(2):459-475, 2018.

- **Link:** [doi:10.1152/jn.00658.2017](https://doi.org/10.1152/jn.00658.2017) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.00658.2017): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bidaye-2018` · [[Bidaye 2018]]
- B · review
- For: [[Q028 leg motor neurons|Q028]], plan phase 8 step 4

#### [ ] Büschges 1995

Büschges A, Wolf H. Nonspiking local interneurons in insect leg motor control. I. Common layout and species-specific response properties of femur-tibia joint control pathways in stick insect and locust. *J Neurophysiol* 73(5):1843-60, 1995.

- **Link:** [doi:10.1152/jn.1995.73.5.1843](https://doi.org/10.1152/jn.1995.73.5.1843) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.1995.73.5.1843): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `buschges-1995` · [[Buschges 1995]]
- B · article
- For: [[limitations#^B2|B2]], plan phase 8 step 4

#### [ ] Ruthe 2024

Ruthe A, Mantziaris C, Büschges A. The synaptic drive of central pattern-generating networks to leg motor neurons of a walking insect is motor neuron pool specific. *Curr Biol* 34(4):910-915.e2, 2024.

- **Link:** [doi:10.1016/j.cub.2024.01.026](https://doi.org/10.1016/j.cub.2024.01.026) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2024.01.026): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ruthe-2024` · [[Ruthe 2024]]
- C · article
- For: [[Q028 leg motor neurons|Q028]], model

### 5.6. Descending control of walking

*Listed elsewhere on this page: [[Dallmann 2026]] (under Start here).*

#### [ ] Bidaye 2020

Bidaye SS et al. Two Brain Pathways Initiate Distinct Forward Walking Programs in Drosophila. *Neuron* 108(3):469-485.e8, 2020.

- **Link:** [doi:10.1016/j.neuron.2020.07.032](https://doi.org/10.1016/j.neuron.2020.07.032) · open (PMC9435592)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (5 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2020.07.032): the text is in.
- **Folder:** `bidaye-2020` · [[Bidaye 2020]]
- A · article
- For: [[Q011 walking pathways coupled|Q011]], [[Q019 sapkal name correspondence|Q019]], [[limitations#^D1|D1]], experiment library

#### [x] Yang 2024

Yang HH et al. Fine-grained descending control of steering in walking Drosophila. *Cell* 187(22):6290-6308.e27, 2024.

- **Link:** [doi:10.1016/j.cell.2024.08.033](https://doi.org/10.1016/j.cell.2024.08.033) · open (PMC12778575)
- **Folder:** `yang-2024` · [[Yang 2024]]
- A · article
- For: [[Q006 steering bias|Q006]], [[limitations#^F3|F3]], [[limitations#^G7|G7]], experiment library

#### [ ] Rayshubskiy 2025

Rayshubskiy A et al. Neural circuit mechanisms for steering control in walking Drosophila. *eLife* 13, 2025.

- **Link:** [doi:10.7554/elife.102230](https://doi.org/10.7554/eLife.102230) · open (PMC12279373; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.7910/DVN/0NCLP1: Dataverse (dataverse.harvard.edu): not fetched: 380 files, 147.0 GB, over the limit of 15 GB for one deposit.
- **Folder:** `rayshubskiy-2025` · [[Rayshubskiy 2025]]
- A · article
- For: [[Q006 steering bias|Q006]], [[limitations#^F3|F3]], experiment library

#### [x] Feng 2020

Feng K et al. Distributed control of motor circuits for backward walking in Drosophila. *Nat Commun* 11(1):6166, 2020.

- **Link:** [doi:10.1038/s41467-020-19936-x](https://doi.org/10.1038/s41467-020-19936-x) · open (PMC7710706)
- **Folder:** `feng-2020` · [[Feng 2020]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], experiment library

#### [ ] Bidaye 2014

Bidaye SS et al. Neuronal control of Drosophila walking direction. *Science* 344(6179):97-101, 2014.

- **Link:** [doi:10.1126/science.1249964](https://doi.org/10.1126/science.1249964) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.1249964): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bidaye-2014` · [[Bidaye 2014]]
- B · article
- For: experiment library, [[Q011 walking pathways coupled|Q011]]

#### [ ] Sen 2019

Sen R, Wang K, Dickson BJ. TwoLumps Ascending Neurons Mediate Touch-Evoked Reversal of Walking Direction in Drosophila. *Curr Biol* 29(24):4337-4344.e5, 2019.

- **Link:** [doi:10.1016/j.cub.2019.11.004](https://doi.org/10.1016/j.cub.2019.11.004) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2019.11.004): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `sen-2019` · [[Sen 2019]]
- B · article
- For: [[Q010 touch turns the fly|Q010]], experiment library, [[Q007 antennal mechanosensory subtypes|Q007]], findings 5

#### [x] Braun 2024

Braun J et al. Descending networks transform command signals into population motor control. *Nature* 630(8017):686-694, 2024.

- **Link:** [doi:10.1038/s41586-024-07523-9](https://doi.org/10.1038/s41586-024-07523-9) · open (PMC11186778)
- **Folder:** `braun-2024` · [[Braun 2024]]
- B · article
- For: [[Q011 walking pathways coupled|Q011]], [[Q014 cause of runaway|Q014]], experiment library

#### [x] Simpson 2024

Simpson JH. Descending control of motor sequences in Drosophila. *Curr Opin Neurobiol* 84:102822, 2024.

- **Link:** [doi:10.1016/j.conb.2023.102822](https://doi.org/10.1016/j.conb.2023.102822) · open (PMC11215313)
- **Folder:** `simpson-2024` · [[Simpson 2024]]
- C · review
- For: experiment library, [[limitations#^F8|F8]]

### 5.7. Whole-body models and embodied simulation

*Listed elsewhere on this page: [[Vaxenburg 2025]] (under Start here); [[Guan 2026]] (under Start here).*

#### [ ] Lobato-Rios 2022

Lobato-Rios V et al. NeuroMechFly, a neuromechanical model of adult Drosophila melanogaster. *Nat Methods* 19(5):620-627, 2022.

- **Link:** [doi:10.1038/s41592-022-01466-7](https://doi.org/10.1038/s41592-022-01466-7) · unknown (no PMC id given)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/s41592-022-01466-7): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lobato-rios-2022` · [[Lobato-Rios 2022]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H4|H4]], [[limitations#^H5|H5]], [[limitations#^H15|H15]], body

#### [x] Jin 2026

Jin Z et al. Whole-Brain Connectomic Graph Model Enables Whole-Body Locomotion Control in Fruit Fly. *arXiv* 2602.17997, 2026.

- **Link:** [arxiv.org/abs/2602.17997](https://arxiv.org/abs/2602.17997) · open (arXiv)
- **Folder:** `jin-2026` · [[Jin 2026]]
- C · preprint
- For: model

#### [x] Wang-Chen 2026b

Wang-Chen S, Ramdya P. The embodied brain: Bridging the brain, body, and behavior with biorealistic neuromechanical models. *arXiv* 2601.08056, 2026.

- **Link:** [arxiv.org/abs/2601.08056](https://arxiv.org/abs/2601.08056) · open (arXiv)
- **Folder:** `wang-chen-2026b` · [[Wang-Chen 2026b]]
- C · review
- For: model, body

### 5.8. The body as an animal

#### [x] David 2003

David JR et al. Genetic variability of sexual size dimorphism in a natural population of Drosophila melanogaster: an isofemale-line approach. *J Genet* 82(3):79-88, 2003.

- **Link:** [doi:10.1007/bf02715810](https://doi.org/10.1007/BF02715810) · unknown
- **Folder:** `david-2003` · [[David 2003]]
- A · article
- For: [[Q029 which animal is the body|Q029]] ([[limitations#^H1|H1]], [[limitations#^H2|H2]]), [[limitations#^A2|A2]]

#### [ ] Rossoni 2025

Daniela M. Rossoni et al. Appendometer: A system for simultaneous, high-throughput morphometry of Drosophila legs and wings. *bioRxiv*, 2025.

- **Link:** [doi:10.1101/2025.01.21.634122](https://doi.org/10.1101/2025.01.21.634122) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2025.01.21.634122): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `rossoni-2025` · [[Rossoni 2025]]
- A · preprint
- For: [[Q029 which animal is the body|Q029]], [[limitations#^A2|A2]], body

#### [x] Testa 2013

Testa ND, Ghosh SM, Shingleton AW. Sex-specific weight loss mediates sexual size dimorphism in Drosophila melanogaster. *PLoS One* 8(3):e58936, 2013.

- **Link:** [doi:10.1371/journal.pone.0058936](https://doi.org/10.1371/journal.pone.0058936) · open (PMC3610704)
- **Folder:** `testa-2013` · [[Testa 2013]]
- B · article
- For: [[Q029 which animal is the body|Q029]], [[Q021 body constants|Q021]], [[limitations#^A2|A2]]

#### [ ] Ono 2026b

Ono N et al. A high-precision force plate method for long-term mass monitoring of fruit flies under controlled temperature and humidity. *J Exp Biol* 229(21), 2026.

- **Link:** [doi:10.1242/jeb.252725](https://doi.org/10.1242/jeb.252725) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.252725): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ono-2026b` · [[Ono 2026b]]
- B · article
- For: [[Q029 which animal is the body|Q029]], [[Q021 body constants|Q021]], [[limitations#^G3|G3]]

#### [ ] Ng 2008

Ng CS, Kopp A. Sex combs are important for male mating success in Drosophila melanogaster. *Behav Genet* 38(2):195-201, 2008.

- **Link:** [doi:10.1007/s10519-008-9190-7](https://doi.org/10.1007/s10519-008-9190-7) · unknown; no PMC id in PubMed
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/s10519-008-9190-7): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ng-2008` · [[Ng 2008]]
- C · article
- For: [[limitations#^A2|A2]], [[Q029 which animal is the body|Q029]]

### 5.9. Other things the legs do: grooming, tapping, jumping

#### [ ] Zumstein 2004

Zumstein N et al. Distance and force production during jumping in wild-type and mutant Drosophila melanogaster. *J Exp Biol* 207(Pt 20):3515-22, 2004.

- **Link:** [doi:10.1242/jeb.01181](https://doi.org/10.1242/jeb.01181) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.01181): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `zumstein-2004` · [[Zumstein 2004]]
- A · article
- For: [[Q021 body constants|Q021]], [[limitations#^G4|G4]], [[limitations#^F6|F6]], [[limitations#^H4|H4]], [[Q028 leg motor neurons|Q028]], body

#### [ ] Eldred 2010

Eldred CC et al. The mechanical properties of Drosophila jump muscle expressing wild-type and embryonic Myosin isoforms. *Biophys J* 98(7):1218-26, 2010.

- **Link:** [doi:10.1016/j.bpj.2009.11.051](https://doi.org/10.1016/j.bpj.2009.11.051) · open (PMC2849092)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.bpj.2009.11.051): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `eldred-2010` · [[Eldred 2010]]
- A · article
- For: [[Q028 leg motor neurons|Q028]], [[limitations#^H4|H4]]

#### [ ] Card 2008b

Card G, Dickinson M. Performance trade-offs in the flight initiation of Drosophila. *J Exp Biol* 211(Pt 3):341-53, 2008.

- **Link:** [doi:10.1242/jeb.012682](https://doi.org/10.1242/jeb.012682) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.012682): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `card-2008b` · [[Card 2008b]]
- A · article
- For: [[Q021 body constants|Q021]], [[limitations#^F6|F6]], [[limitations#^G4|G4]], and the open item in [[references]], [[references]] (the Card et al. 2008 entry)

#### [ ] Hampel 2015

Hampel S et al. A neural command circuit for grooming movement control. *eLife* 4:e08758, 2015.

- **Link:** [doi:10.7554/elife.08758](https://doi.org/10.7554/eLife.08758) · open (PMC4599031; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.08758.031, eLife.08758.032, eLife.08758.033, eLife.08758.034.
- **Folder:** `hampel-2015` · [[Hampel 2015]]
- A · article
- For: [[limitations#^A5|A5]], experiment library, [[Q007 antennal mechanosensory subtypes|Q007]], findings 5, [[limitations#^L8|L8]], [[limitations#^C5|C5]]

#### [ ] Trimarchi 1993

Trimarchi JR, Schneiderman AM. Giant fiber activation of an intrinsic muscle in the mesothoracic leg of Drosophila melanogaster. *J Exp Biol* 177:149-67, 1993.

- **Link:** [doi:10.1242/jeb.177.1.149](https://doi.org/10.1242/jeb.177.1.149) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.177.1.149): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `trimarchi-1993` · [[Trimarchi 1993]]
- B · article
- For: [[Q030 the tick|Q030]], [[Q018 giant fiber 130 hz|Q018]], [[Q028 leg motor neurons|Q028]]

#### [ ] Ravbar 2021

Ravbar P, Zhang N, Simpson JH. Behavioral evidence for nested central pattern generator control of Drosophila grooming. *eLife* 10, 2021.

- **Link:** [doi:10.7554/elife.71508](https://doi.org/10.7554/eLife.71508) · open (PMC8694699; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** https://datadryad.org/dataset/doi:10.25349/D9QW4J: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.25349/D9QW4J> (Dryad: ethograms of dusted flies and sample videos, by the search tool's account)
- **Folder:** `ravbar-2021` · [[Ravbar 2021]]
- B · article
- For: [[limitations#^F8|F8]], experiment library, body, [[limitations#^L8|L8]], [[limitations#^D5|D5]]

#### [ ] Seeds 2014

Seeds AM et al. A suppression hierarchy among competing motor programs drives sequential grooming in Drosophila. *eLife* 3:e02951, 2014.

- **Link:** [doi:10.7554/elife.02951](https://doi.org/10.7554/eLife.02951) · open (PMC4136539; eLife)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.02951.028, eLife.02951.029, eLife.02951.030.
- **Folder:** `seeds-2014` · [[Seeds 2014]]
- B · article
- For: [[limitations#^F8|F8]], [[limitations#^B10|B10]], experiment library, findings 5, model, finding 33

#### [x] Guo 2026

Guo L et al. Segmentally repeated ventral nerve cord circuits drive different leg rubbing behaviors in Drosophila grooming. *iScience* 29(3):114902, 2026.

- **Link:** [doi:10.1016/j.isci.2026.114902](https://doi.org/10.1016/j.isci.2026.114902) · open (PMC12933626)
- **Folder:** `guo-2026` · [[Guo 2026]]
- B · article
- For: [[limitations#^F8|F8]], [[Q028 leg motor neurons|Q028]], experiment library

#### [ ] Kohatsu 2011

Kohatsu S, Koganezawa M, Yamamoto D. Female contact activates male-specific interneurons that trigger stereotypic courtship behavior in Drosophila. *Neuron* 69(3):498-508, 2011.

- **Link:** [doi:10.1016/j.neuron.2010.12.017](https://doi.org/10.1016/j.neuron.2010.12.017) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2010.12.017): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kohatsu-2011` · [[Kohatsu 2011]]
- B · article
- For: [[limitations#^J4|J4]], [[limitations#^E11|E11]], experiment library, [[limitations#^D2|D2]]

## 6. Flight, escape, landing, wings and halteres

### 6.1. The wing motor system: power muscles, steering muscles, the hinge, and the nerve cord circuits

*Listed elsewhere on this page: [[Iyengar 2014]] (under Start here).*

#### [ ] Gordon 2006

Gordon S, Dickinson MH. Role of calcium in the regulation of mechanical power in insect flight. *Proceedings of the National Academy of Sciences of the United States of America* 103:4311-5, 2006. PMID 16537527.

- **Link:** [doi:10.1073/pnas.0510109103](https://doi.org/10.1073/pnas.0510109103) · open (PMC1449689)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.0510109103): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `gordon-2006` · [[Gordon 2006]]
- A · article
- For: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], [[limitations#^C5|C5]]

#### [ ] Lindsay 2017

Lindsay T, Sustar A, Dickinson M. The Function and Organization of the Motor System Controlling Flight Maneuvers in Flies. *Current biology : CB* 27:345-358, 2017. PMID 28132816.

- **Link:** [doi:10.1016/j.cub.2016.12.018](https://doi.org/10.1016/j.cub.2016.12.018) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2016.12.018): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lindsay-2017` · [[Lindsay 2017]]
- A · article
- For: [[limitations#^F4|F4]], [[limitations#^F8|F8]], [[Q013 flight turn neurons|Q013]], experiment library

#### [ ] Melis 2024

Melis JM, Siwanowicz I, Dickinson MH. Machine learning reveals the control mechanics of an insect wing hinge. *Nature* 628:795-803, 2024. PMID 38632396.

- **Link:** [doi:10.1038/s41586-024-07293-4](https://doi.org/10.1038/s41586-024-07293-4) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/s41586-024-07293-4): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Data and code:** data https://doi.org/10.22002/aypcy-ck464 (CaltechDATA, CC0, 5.6 GB: muscle and wing time series, FlyNet training data, robotic fly forces; page opened); code https://github.com/FlyRanch/mscode-melis-siwanowicz-dickinson (MIT; wing-hinge-cnn, mpc-simulations, robofly, flynet; page opened)
- **Folder:** `melis-2024` · [[Melis 2024]]
- A · article
- For: [[limitations#^F7|F7]], [[limitations#^F8|F8]], [[limitations#^G2|G2]], body

#### [ ] Ikeda 1988

Ikeda K, Koenig JH. Morphological identification of the motor neurons innervating the dorsal longitudinal flight muscle of Drosophila melanogaster. *The Journal of comparative neurology* 273:436-44, 1988. PMID 3145293.

- **Link:** [doi:10.1002/cne.902730312](https://doi.org/10.1002/cne.902730312) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/cne.902730312): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ikeda-1988` · [[Ikeda 1988]]
- B · article
- For: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], body

#### [ ] Heide 1996

Heide G, Götz KG. Optomotor control of course and altitude in Drosophila melanogaster is correlated with distinct activities of at least three pairs of flight steering muscles. *The Journal of experimental biology* 199:1711-26, 1996. PMID 8708578.

- **Link:** [doi:10.1242/jeb.199.8.1711](https://doi.org/10.1242/jeb.199.8.1711) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.199.8.1711): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `heide-1996` · [[Heide 1996]]
- B · article
- For: [[limitations#^F8|F8]], experiment library

#### [ ] Lehmann 1996

Lehmann FO, Götz KG. Activation phase ensures kinematic efficacy in flight-steering muscles of Drosophila melanogaster. *Journal of comparative physiology. A, Sensory, neural, and behavioral physiology* 179:311-22, 1996. PMID 8785006.

- **Link:** [doi:10.1007/bf00194985](https://doi.org/10.1007/BF00194985) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/BF00194985): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lehmann-1996` · [[Lehmann 1996]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^F8|F8]]

#### [x] Whitehead 2022

Whitehead SC, Leone S, Lindsay T, Meiselman MR, Cowan NJ, Dickinson MH, Yapici N, Stern DL, et al. Neuromuscular embodiment of feedback control elements in Drosophila flight. *Science advances* 8:eabo7461, 2022. PMID 36516241.

- **Link:** [doi:10.1126/sciadv.abo7461](https://doi.org/10.1126/sciadv.abo7461) · open (PMC9750141)
- **Folder:** `whitehead-2022` · [[Whitehead 2022]]
- B · article
- For: [[limitations#^G2|G2]], [[limitations#^F8|F8]], experiment library

#### [ ] Deora 2015

Deora T, Singh AK, Sane SP. Biomechanical basis of wing and haltere coordination in flies. *Proceedings of the National Academy of Sciences of the United States of America* 112:1481-6, 2015. PMID 25605915.

- **Link:** [doi:10.1073/pnas.1412279112](https://doi.org/10.1073/pnas.1412279112) · open (PMC4321282)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1412279112): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `deora-2015` · [[Deora 2015]]
- B · article
- For: [[limitations#^F7|F7]], body

#### [ ] O'Sullivan 2018

O'Sullivan A et al. Multifunctional Wing Motor Control of Song and Flight. *Current biology : CB* 28:2705-2717.e4, 2018. PMID 30146152.

- **Link:** [doi:10.1016/j.cub.2018.06.038](https://doi.org/10.1016/j.cub.2018.06.038) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2018.06.038): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `o-sullivan-2018` · [[O'Sullivan 2018]]
- B · article
- For: [[limitations#^D4|D4]], [[limitations#^F8|F8]] (wing extension and song share the wing muscles)

#### [ ] Trimarchi 1994

Trimarchi JR, Schneiderman AM. The motor neurons innervating the direct flight muscles of Drosophila melanogaster are morphologically specialized. *The Journal of comparative neurology* 340:427-43, 1994. PMID 8188860.

- **Link:** [doi:10.1002/cne.903400311](https://doi.org/10.1002/cne.903400311) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/cne.903400311): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `trimarchi-1994` · [[Trimarchi 1994]]
- C · article
- For: [[limitations#^F8|F8]], body

#### [x] Bergou 2010

Bergou AJ et al. Fruit flies modulate passive wing pitching to generate in-flight turns. *Physical review letters* 104:148101, 2010. PMID 20481964.

- **Link:** [doi:10.1103/physrevlett.104.148101](https://doi.org/10.1103/PhysRevLett.104.148101) · unknown
- **Folder:** `bergou-2010` · [[Bergou 2010]]
- C · article
- For: body, [[limitations#^G2|G2]]

### 6.2. Flight initiation and escape

*Listed elsewhere on this page: [[Peek 2018]] (under Start here).*

#### [ ] Liessem 2025

Liessem S, Asinof SK, Nern A, Sumathipala M, Rogers E, Erginkaya M, Dallmann CJ, Card GM, et al. Parallel neuronal ensembles control behavior across sensorimotor levels in Drosophila. *bioRxiv*, 2025. PMID 41446144.

- **Link:** [doi:10.64898/2025.12.13.693955](https://doi.org/10.64898/2025.12.13.693955) · open (PMC12724718)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.64898/2025.12.13.693955): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `liessem-2025` · [[Liessem 2025]]
- A · preprint
- For: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[Q008 escape direction|Q008]], finding 29, [[Q002 leg contact and flight|Q002]], harness, experiment library

#### [ ] King 1980

King DG, Wyman RJ. Anatomy of the giant fibre pathway in Drosophila. I. Three thoracic components of the pathway. *Journal of neurocytology* 9:753-70, 1980. PMID 6782199.

- **Link:** [doi:10.1007/bf01205017](https://doi.org/10.1007/BF01205017) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/BF01205017): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `king-1980` · [[King 1980]]
- B · article
- For: [[limitations#^F6|F6]], model

#### [x] Allen 2007

Allen MJ, Murphey RK. The chemical component of the mixed GF-TTMn synapse in Drosophila melanogaster uses [[acetylcholine]] as its neurotransmitter. *The European journal of neuroscience* 26:439-45, 2007. PMID 17650116.

- **Link:** [doi:10.1111/j.1460-9568.2007.05686.x](https://doi.org/10.1111/j.1460-9568.2007.05686.x) · open (PMC1974813)
- **Folder:** `allen-2007` · [[Allen 2007]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^F6|F6]], model

#### [ ] Trimarchi 1995a

Trimarchi JR, Schneiderman AM. Flight initiations in Drosophila melanogaster are mediated by several distinct motor patterns. *Journal of comparative physiology. A, Sensory, neural, and behavioral physiology* 176:355-64, 1995. PMID 7707271.

- **Link:** [doi:10.1007/bf00219061](https://doi.org/10.1007/BF00219061) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/BF00219061): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `trimarchi-1995a` · [[Trimarchi 1995a]]
- B · article
- For: [[limitations#^F6|F6]], [[Q030 the tick|Q030]], experiment library

#### [ ] Trimarchi 1995b

James R. Trimarchi et al. Initiation of flight in the unrestrained fly, Drosophila melanogaster. *Journal of Zoology*, 1995.

- **Link:** [doi:10.1111/j.1469-7998.1995.tb05138.x](https://doi.org/10.1111/j.1469-7998.1995.tb05138.x) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1111/j.1469-7998.1995.tb05138.x): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `trimarchi-1995b` · [[Trimarchi 1995b]]
- B · article
- For: [[limitations#^F6|F6]], body (which legs jump)

#### [ ] Mu 2014

Mu L et al. Responses of Drosophila giant descending neurons to visual and mechanical stimuli. *The Journal of experimental biology* 217:2121-9, 2014. PMID 24675562.

- **Link:** [doi:10.1242/jeb.099135](https://doi.org/10.1242/jeb.099135) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.099135): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `mu-2014` · [[Mu 2014]]
- B · article
- For: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^F6|F6]]

#### [x] Chai 2025

Chai CM et al. Shorter-duration escapes driven by Drosophila giant interneurons promote survival during predation. *Proceedings. Biological sciences* 292:20241724, 2025. PMID 40425165.

- **Link:** [doi:10.1098/rspb.2024.1724](https://doi.org/10.1098/rspb.2024.1724) · open (PMC12115834)
- **Folder:** `chai-2025` · [[Chai 2025]]
- B · article
- For: [[limitations#^F6|F6]], finding 29, experiment library (`escape-without-the-giant-fiber`), [[Q018 giant fiber 130 hz|Q018]], plan phase 12

#### [ ] Lima 2005

Lima SQ, Miesenböck G. Remote control of behavior through genetically targeted photostimulation of neurons. *Cell* 121:141-52, 2005. PMID 15820685.

- **Link:** [doi:10.1016/j.cell.2005.02.004](https://doi.org/10.1016/j.cell.2005.02.004) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cell.2005.02.004): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lima-2005` · [[Lima 2005]]
- B · article
- For: experiment library, [[references]]

#### [ ] Hammond 2007

Hammond S, O'Shea M. Ontogeny of flight initiation in the fly Drosophila melanogaster: implications for the giant fibre system. *Journal of comparative physiology. A, Neuroethology, sensory, neural, and behavioral physiology* 193:1125-37, 2007. PMID 17851667.

- **Link:** [doi:10.1007/s00359-007-0265-3](https://doi.org/10.1007/s00359-007-0265-3) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/s00359-007-0265-3): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `hammond-2007` · [[Hammond 2007]]
- C · article
- For: [[limitations#^F6|F6]], experiment library

### 6.3. Flight maintenance and the flight state

#### [ ] Cheong 2024

Cheong HSJ, Boone KN, Bennett MM, Salman F, Ralston JD, Hatch K, Allen RF, Phelps AM, et al. Organization of an ascending circuit that conveys flight motor state in Drosophila. *Current biology : CB* 34:1059-1075.e5, 2024. PMID 38402616.

- **Link:** [doi:10.1016/j.cub.2024.01.071](https://doi.org/10.1016/j.cub.2024.01.071) · open (PMC10939832)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2024.01.071): the text is in.
- **Folder:** `cheong-2024` · [[Cheong 2024]]
- A · article
- For: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[limitations#^E9|E9]]

#### [ ] Manjila 2019

Manjila SB et al. Extended Flight Bouts Require Disinhibition from GABAergic Mushroom Body Neurons. *Current biology : CB* 29:283-293.e5, 2019. PMID 30612904.

- **Link:** [doi:10.1016/j.cub.2018.11.070](https://doi.org/10.1016/j.cub.2018.11.070) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2018.11.070): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `manjila-2019` · [[Manjila 2019]]
- A · article
- For: [[Q020 alarm and landing|Q020]], [[limitations#^D4|D4]], experiment library, [[limitations#^C5|C5]]

#### [ ] Budick 2007

Budick SA, Reiser MB, Dickinson MH. The role of visual and mechanosensory cues in structuring forward flight in Drosophila melanogaster. *The Journal of experimental biology* 210:4092-103, 2007. PMID 18025010.

- **Link:** [doi:10.1242/jeb.006502](https://doi.org/10.1242/jeb.006502) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.006502): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `budick-2007` · [[Budick 2007]]
- B · article
- For: [[limitations#^E9|E9]] (airspeed), [[limitations#^E7|E7]], [[Q007 antennal mechanosensory subtypes|Q007]]

#### [ ] Götz 1987

Author not given in the tool result (searched as Götz 1987). Course-control, metabolism and wing interference during ultralong tethered flight in Drosophila melanogaster. *Journal of Experimental Biology* 128(1):35-46, 1987.

- **Link:** [doi:10.1242/jeb.128.1.35](https://doi.org/10.1242/jeb.128.1.35) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.128.1.35): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `gotz-1987` · [[Gotz 1987]]
- B · article
- For: [[Q020 alarm and landing|Q020]], [[limitations#^G3|G3]], [[limitations#^D2|D2]]

#### [ ] Williams 1943

Carroll M. Williams et al. The utilization of glycogen by flies during flight and some aspects of the physiological ageing of Drosophila. *Biological Bulletin*, 1943.

- **Link:** [doi:10.2307/1538009](https://doi.org/10.2307/1538009) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.2307/1538009): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `williams-1943` · [[Williams 1943]]
- B · article
- For: [[Q020 alarm and landing|Q020]], [[limitations#^G3|G3]]

#### [ ] Dickinson 2014

Dickinson MH. Death Valley, Drosophila, and the Devonian toolkit. *Annual review of entomology* 59:51-72, 2014. PMID 24160432.

- **Link:** [doi:10.1146/annurev-ento-011613-162041](https://doi.org/10.1146/annurev-ento-011613-162041) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1146/annurev-ento-011613-162041): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickinson-2014` · [[Dickinson 2014]]
- B · review
- For: [[Q003 loss of contact starts flight|Q003]], [[Q020 alarm and landing|Q020]], [[limitations#^G3|G3]]

#### [ ] Schnell 2026

Schnell B. Flexible circuits for visually guided flight control in Drosophila. *Trends in neurosciences* 49:98-110, 2026. PMID 41644320.

- **Link:** [doi:10.1016/j.tins.2025.12.005](https://doi.org/10.1016/j.tins.2025.12.005) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.tins.2025.12.005): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `schnell-2026` · [[Schnell 2026]]
- B · review
- For: [[Q013 flight turn neurons|Q013]], [[limitations#^D4|D4]]

### 6.4. Landing

#### [ ] Tammero 2002a

Tammero LF, Dickinson MH. Collision-avoidance and landing responses are mediated by separate pathways in the fruit fly, Drosophila melanogaster. *The Journal of experimental biology* 205:2785-98, 2002. PMID 12177144.

- **Link:** [doi:10.1242/jeb.205.18.2785](https://doi.org/10.1242/jeb.205.18.2785) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.205.18.2785): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `tammero-2002a` · [[Tammero 2002a]]
- A · article
- For: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[Q030 the tick|Q030]], experiment library

#### [ ] van Breugel 2012

van Breugel F, Dickinson MH. The visual control of landing and obstacle avoidance in the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 215:1783-98, 2012. PMID 22573757.

- **Link:** [doi:10.1242/jeb.066498](https://doi.org/10.1242/jeb.066498) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.066498): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `van-breugel-2012` · [[van Breugel 2012]]
- A · article
- For: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], experiment library

### 6.5. Steering in flight

*Listed elsewhere on this page: [[Namiki 2022]] (under Start here).*

#### [ ] Croke 2026

Croke H, Jang H, Ludlow BK, Leung A, Eichler K, Stürner T, Costa M, Cohen I, et al. Drosophila DNp03 descending neurons serve as a hub within a flight saccade network. *Current biology : CB* 36:133-150.e5, 2026. PMID 41389794.

- **Link:** [doi:10.1016/j.cub.2025.11.035](https://doi.org/10.1016/j.cub.2025.11.035) · open (PMC12977095)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (9 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2025.11.035): the text is in; https://github.com/Drexel-NCE-Lab/Croke_2025_Data_and_Code: not cloned (it may be private or gone): https://github.com/Drexel-NCE-Lab/Croke_2025_Data_and_Code.
- **Folder:** `croke-2026` · [[Croke 2026]]
- A · article
- For: [[Q013 flight turn neurons|Q013]], [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[limitations#^F4|F4]]

#### [ ] Erickson 2026

Erickson AL et al. A neural circuit mediating altitude control in Drosophila. *Current biology : CB*, 2026. PMID 43025421.

- **Link:** [doi:10.1016/j.cub.2026.10.049](https://doi.org/10.1016/j.cub.2026.10.049) · open (PMC13768747)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2026.10.049): the text is in.
- **Folder:** `erickson-2026` · [[Erickson 2026]]
- A · article
- For: [[limitations#^F7|F7]], [[limitations#^F8|F8]], [[Q024 wing power|Q024]]

#### [ ] Buchsbaum 2025

Buchsbaum E, Schnell B. Activity of a descending neuron associated with visually elicited flight saccades in Drosophila. *Current biology : CB* 35:665-671.e4, 2025. PMID 39788121.

- **Link:** [doi:10.1016/j.cub.2024.12.001](https://doi.org/10.1016/j.cub.2024.12.001) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2024.12.001): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `buchsbaum-2025` · [[Buchsbaum 2025]]
- B · article
- For: [[Q013 flight turn neurons|Q013]], [[limitations#^D4|D4]]

#### [ ] Fry 2003

Fry SN, Sayaman R, Dickinson MH. The aerodynamics of free-flight maneuvers in Drosophila. *Science (New York, N.Y.)* 300:495-8, 2003. PMID 12702878.

- **Link:** [doi:10.1126/science.1081944](https://doi.org/10.1126/science.1081944) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.1081944): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fry-2003` · [[Fry 2003]]
- B · article
- For: [[limitations#^G2|G2]], body

#### [ ] Kim 2023

Kim H et al. A visuomotor circuit for evasive flight turns in Drosophila. *Current biology : CB* 33:321-335.e6, 2023. PMID 36603587.

- **Link:** [doi:10.1016/j.cub.2022.12.014](https://doi.org/10.1016/j.cub.2022.12.014) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2022.12.014): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kim-2023` · [[Kim 2023]]
- C · article
- For: [[Q013 flight turn neurons|Q013]], [[limitations#^E2|E2]], [[limitations#^F4|F4]]

#### [x] Tammero 2002b

Tammero LF, Dickinson MH. The influence of visual landscape on the free flight behavior of the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 205:327-43, 2002. PMID 11854370.

- **Link:** [doi:10.1242/jeb.205.3.327](https://doi.org/10.1242/jeb.205.3.327) · unknown
- **Folder:** `tammero-2002b` · [[Tammero 2002b]]
- C · article
- For: experiment library, [[Q009 image motion response|Q009]]

#### [ ] Dickinson 2016

Dickinson MH, Muijres FT. The aerodynamics and control of free flight manoeuvres in Drosophila. *Philosophical transactions of the Royal Society of London. Series B, Biological sciences* 371, 2016. PMID 27528778.

- **Link:** [doi:10.1098/rstb.2015.0388](https://doi.org/10.1098/rstb.2015.0388) · open (PMC4992712)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1098/rstb.2015.0388): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickinson-2016` · [[Dickinson 2016]]
- C · review
- For: [[limitations#^G2|G2]], [[limitations#^F8|F8]]

#### [x] Hellekes flight trajectories

Katja Hellekes, Santiago Villalba, John Stowers, Angela Graf, Karin Panser, Etienne Campione, Andrew Straw. A dataset of 3D fly (Drosophila melanogaster) flight trajectories to study the role of neuropeptide degradation in visuo-motor behaviors. Zenodo, 2015.

- **Link:** [doi:10.5281/zenodo.29193](https://doi.org/10.5281/zenodo.29193) · open (Zenodo, CC BY 4.0)
- **Folder:** `hellekes-flight-trajectories` · [[Hellekes flight trajectories]]
- C · dataset
- For: experiment library, [[Q021 body constants|Q021]]

### 6.6. Halteres, wing mechanosensors and the antenna in flight

#### [ ] Dhawan 2026

Dhawan S, Huang Z, Dickerson BH. A neural connectivity atlas for fly flight control. *Current biology : CB* 36:660-673.e4, 2026. PMID 41564880.

- **Link:** [doi:10.1016/j.cub.2025.12.024](https://doi.org/10.1016/j.cub.2025.12.024) · open (PMC12872070)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2025.12.024): the text is in.
- **Folder:** `dhawan-2026` · [[Dhawan 2026]]
- A · article
- For: [[limitations#^E9|E9]], [[limitations#^G2|G2]], model

#### [ ] Trimarchi 1997

Trimarchi JR, Murphey RK. The shaking-B2 mutation disrupts electrical synapses in a flight circuit in adult Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 17:4700-10, 1997. PMID 9169530.

- **Link:** [doi:10.1523/jneurosci.17-12-04700.1997](https://doi.org/10.1523/JNEUROSCI.17-12-04700.1997) · open (PMC6573327)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.17-12-04700.1997): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `trimarchi-1997` · [[Trimarchi 1997]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^E9|E9]], model

#### [ ] Dickinson 1999a

Dickinson MH. Haltere-mediated equilibrium reflexes of the fruit fly, Drosophila melanogaster. *Philosophical transactions of the Royal Society of London. Series B, Biological sciences* 354:903-16, 1999. PMID 10382224.

- **Link:** [doi:10.1098/rstb.1999.0442](https://doi.org/10.1098/rstb.1999.0442) · open (PMC1692594)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1098/rstb.1999.0442): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickinson-1999a` · [[Dickinson 1999a]]
- A · article
- For: [[limitations#^E9|E9]], [[limitations#^G2|G2]], experiment library

#### [ ] Mamiya 2015

Mamiya A, Dickinson MH. Antennal mechanosensory neurons mediate wing motor reflexes in flying Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 35:7977-91, 2015. PMID 25995481.

- **Link:** [doi:10.1523/jneurosci.0034-15.2015](https://doi.org/10.1523/JNEUROSCI.0034-15.2015) · open (PMC6795184)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.0034-15.2015): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `mamiya-2015` · [[Mamiya 2015]]
- A · article
- For: [[limitations#^E7|E7]], [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E9|E9]]

#### [ ] Beatus 2015

Beatus T, Guckenheimer JM, Cohen I. Controlling roll perturbations in fruit flies. *Journal of the Royal Society, Interface* 12, 2015. PMID 25762650.

- **Link:** [doi:10.1098/rsif.2015.0075](https://doi.org/10.1098/rsif.2015.0075) · open (PMC4387536)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1098/rsif.2015.0075): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `beatus-2015` · [[Beatus 2015]]
- A · article
- For: [[limitations#^G2|G2]], [[Q030 the tick|Q030]], [[limitations#^K1|K1]]

#### [ ] Dickerson 2019

Dickerson BH et al. Flies Regulate Wing Motion via Active Control of a Dual-Function Gyroscope. *Current biology : CB* 29:3517-3524.e3, 2019. PMID 31607538.

- **Link:** [doi:10.1016/j.cub.2019.08.065](https://doi.org/10.1016/j.cub.2019.08.065) · open (PMC7307274)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (4 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2019.08.065): the text is in; http://dx.doi.org/10.17632/kp9hbmxn47.1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `dickerson-2019` · [[Dickerson 2019]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^F8|F8]], model

#### [ ] Fayyazuddin 1999

Fayyazuddin A, Dickinson MH. Convergent mechanosensory input structures the firing phase of a steering motor neuron in the blowfly, Calliphora. *Journal of neurophysiology* 82:1916-26, 1999. PMID 10515981.

- **Link:** [doi:10.1152/jn.1999.82.4.1916](https://doi.org/10.1152/jn.1999.82.4.1916) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1152/jn.1999.82.4.1916): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fayyazuddin-1999` · [[Fayyazuddin 1999]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^F8|F8]]

#### [ ] Sharma 2026

Sharma T et al. The role of haltere campaniform sensilla in equilibrium reflexes of the fruit fly, Drosophila melanogaster. *The Journal of experimental biology* 229, 2026. PMID 41782489.

- **Link:** [doi:10.1242/jeb.250431](https://doi.org/10.1242/jeb.250431) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.250431): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `sharma-2026` · [[Sharma 2026]]
- B · article
- For: [[limitations#^E9|E9]], experiment library

#### [ ] Dickinson 1987

Dickinson MH, Palka J. Physiological properties, time of development, and central projection are correlated in the wing mechanoreceptors of Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 7:4201-8, 1987. PMID 3694271.

- **Link:** [doi:10.1523/jneurosci.07-12-04201.1987](https://doi.org/10.1523/JNEUROSCI.07-12-04201.1987) · open (PMC6569114)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.07-12-04201.1987): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickinson-1987` · [[Dickinson 1987]]
- B · article
- For: [[limitations#^E9|E9]], [[Q030 the tick|Q030]]

#### [ ] Ristroph 2010

Ristroph L et al. Discovering the flight autostabilizer of fruit flies by inducing aerial stumbles. *Proceedings of the National Academy of Sciences of the United States of America* 107:4820-4, 2010. PMID 20194789.

- **Link:** [doi:10.1073/pnas.1000615107](https://doi.org/10.1073/pnas.1000615107) · open (PMC2841947)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1000615107): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ristroph-2010` · [[Ristroph 2010]]
- B · article
- For: [[limitations#^G2|G2]], [[Q030 the tick|Q030]]

#### [ ] Whitehead 2015

Whitehead SC et al. Pitch perfect: how fruit flies control their body pitch angle. *The Journal of experimental biology* 218:3508-19, 2015. PMID 26385332.

- **Link:** [doi:10.1242/jeb.122622](https://doi.org/10.1242/jeb.122622) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.122622): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `whitehead-2015` · [[Whitehead 2015]]
- B · article
- For: [[limitations#^G2|G2]], [[Q030 the tick|Q030]]

#### [ ] Chan 1998

Chan WP, Prete F, Dickinson MH. Visual input to the efferent control system of a fly's "gyroscope". *Science (New York, N.Y.)* 280:289-92, 1998. PMID 9535659.

- **Link:** [doi:10.1126/science.280.5361.289](https://doi.org/10.1126/science.280.5361.289) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.280.5361.289): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `chan-1998` · [[Chan 1998]]
- C · article
- For: [[limitations#^E9|E9]], [[limitations#^F8|F8]]

#### [ ] Cole 1982

Cole ES, Palka J. The pattern of campaniform sensilla on the wing and haltere of Drosophila melanogaster and several of its homeotic mutants. *Journal of embryology and experimental morphology* 71:41-61, 1982. PMID 6818316.

- **Link:** [pubmed.ncbi.nlm.nih.gov/6818316/](https://pubmed.ncbi.nlm.nih.gov/6818316/) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://pubmed.ncbi.nlm.nih.gov/6818316/): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `cole-1982` · [[Cole 1982]]
- C · article
- For: [[limitations#^E9|E9]], body

### 6.7. Aerodynamics and flight dynamics sufficient to simulate

#### [x] Sane 2002

Sane SP, Dickinson MH. The aerodynamic effects of wing rotation and a revised quasi-steady model of flapping flight. *The Journal of experimental biology* 205:1087-96, 2002. PMID 11919268.

- **Link:** [doi:10.1242/jeb.205.8.1087](https://doi.org/10.1242/jeb.205.8.1087) · unknown
- **Folder:** `sane-2002` · [[Sane 2002]]
- A · article
- For: [[limitations#^I3|I3]], body

#### [ ] Fry 2005

Fry SN, Sayaman R, Dickinson MH. The aerodynamics of hovering flight in Drosophila. *The Journal of experimental biology* 208:2303-18, 2005. PMID 15939772.

- **Link:** [doi:10.1242/jeb.01612](https://doi.org/10.1242/jeb.01612) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.01612): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fry-2005` · [[Fry 2005]]
- A · article
- For: [[limitations#^I3|I3]], [[limitations#^G3|G3]], body

#### [ ] Lehmann 1998

Lehmann and Dickinson, as a web search gave them. The control of wing kinematics and flight forces in fruit flies (Drosophila spp.). *Journal of Experimental Biology* 201(3):385-401, 1998.

- **Link:** [doi:10.1242/jeb.201.3.385](https://doi.org/10.1242/jeb.201.3.385) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.201.3.385): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lehmann-1998` · [[Lehmann 1998]]
- A · article
- For: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], body

#### [ ] Dickson 2008

William B. Dickson, Andrew D. Straw, Michael H. Dickinson. Integrative model of Drosophila flight. *AIAA Journal* 46(9), 2008.

- **Link:** [doi:10.2514/1.29862](https://doi.org/10.2514/1.29862) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.2514/1.29862): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickson-2008` · [[Dickson 2008]]
- A · article
- For: model, body, [[limitations#^G2|G2]]

#### [ ] Dickinson 1999b

Dickinson MH, Lehmann FO, Sane SP. Wing rotation and the aerodynamic basis of insect flight. *Science (New York, N.Y.)* 284:1954-60, 1999. PMID 10373107.

- **Link:** [doi:10.1126/science.284.5422.1954](https://doi.org/10.1126/science.284.5422.1954) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.284.5422.1954): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickinson-1999b` · [[Dickinson 1999b]]
- B · article
- For: [[limitations#^I3|I3]], body

#### [x] flybody

Vaxenburg et al. (see [[references]]). flybody: an anatomically detailed fruit fly body model for the MuJoCo simulator, with a fluid model for wing forces and flight controllers trained by reinforcement learning.

- **Link:** [www.github.com/TuragaLab/flybody](https://www.github.com/TuragaLab/flybody) · open
- **Folder:** `flybody` · [[flybody]]
- B · code
- For: [[limitations#^I3|I3]], [[limitations#^H10|H10]], body

#### [ ] Cheng 2010

Cheng B et al. Aerodynamic damping during rapid flight maneuvers in the fruit fly Drosophila. *The Journal of experimental biology* 213:602-12, 2010. PMID 20118311.

- **Link:** [doi:10.1242/jeb.038778](https://doi.org/10.1242/jeb.038778) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.038778): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `cheng-2010` · [[Cheng 2010]]
- B · article
- For: [[limitations#^G2|G2]], [[Q021 body constants|Q021]], body

#### [x] Ristroph 2013

Ristroph L et al. Active and passive stabilization of body pitch in insect flight. *Journal of the Royal Society, Interface* 10:20130237, 2013. PMID 23697713.

- **Link:** [doi:10.1098/rsif.2013.0237](https://doi.org/10.1098/rsif.2013.0237) · open (PMC4043156)
- **Folder:** `ristroph-2013` · [[Ristroph 2013]]
- B · article
- For: [[limitations#^G2|G2]], [[Q030 the tick|Q030]], [[limitations#^K1|K1]]

#### [ ] David 1978

C. T. David, as a web search gave it. The relationship between body angle and flight speed in free-flying Drosophila. *Physiological Entomology* 3(3):191-195, 1978.

- **Link:** [doi:10.1111/j.1365-3032.1978.tb00148.x](https://doi.org/10.1111/j.1365-3032.1978.tb00148.x) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1111/j.1365-3032.1978.tb00148.x): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `david-1978` · [[David 1978]]
- B · article
- For: [[limitations#^G2|G2]], [[Q021 body constants|Q021]]

#### [ ] Lehmann 1999

Lehmann FO. Ambient temperature affects free-flight performance in the fruit fly Drosophila melanogaster. *Journal of comparative physiology. B, Biochemical, systemic, and environmental physiology* 169:165-71, 1999. PMID 10335614.

- **Link:** [doi:10.1007/s003600050207](https://doi.org/10.1007/s003600050207) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/s003600050207): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `lehmann-1999` · [[Lehmann 1999]]
- C · article
- For: [[limitations#^D5|D5]], [[limitations#^G4|G4]], [[Q021 body constants|Q021]]

#### [ ] Curtsinger 1981

Curtsinger JW, Laurie-Ahlberg CC. Genetic Variability of Flight Metabolism in DROSOPHILA MELANOGASTER. I. Characterization of Power Output during Tethered Flight. *Genetics* 98:549-64, 1981. PMID 17249099.

- **Link:** [doi:10.1093/genetics/98.3.549](https://doi.org/10.1093/genetics/98.3.549) · open (PMC1214458)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1093/genetics/98.3.549): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `curtsinger-1981` · [[Curtsinger 1981]]
- C · article
- For: [[limitations#^D5|D5]], [[Q021 body constants|Q021]]

### 6.8. Energy

#### [x] Lehmann 1997

Lehmann FO, Dickinson MH. The changes in power requirements and muscle efficiency during elevated force production in the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 200:1133-43, 1997. PMID 9131808.

- **Link:** [doi:10.1242/jeb.200.7.1133](https://doi.org/10.1242/jeb.200.7.1133) · unknown
- **Folder:** `lehmann-1997` · [[Lehmann 1997]]
- A · article
- For: [[limitations#^G3|G3]], [[limitations#^H12|H12]], [[Q021 body constants|Q021]]

#### [ ] Wigglesworth 1949

WIGGLESWORTH VB. The utilization of reserve substances in Drosophila during flight. *The Journal of experimental biology* 26:150-63, illust, 1949. PMID 15395188.

- **Link:** [doi:10.1242/jeb.26.2.150](https://doi.org/10.1242/jeb.26.2.150) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.26.2.150): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `wigglesworth-1949` · [[Wigglesworth 1949]]
- A · article
- For: [[limitations#^G3|G3]], [[limitations#^D2|D2]], [[Q020 alarm and landing|Q020]]

#### [ ] Berrigan 1997

Berrigan D, Partridge L. Influence of temperature and activity on the metabolic rate of adult Drosophila melanogaster. *Comparative biochemistry and physiology. Part A, Physiology* 118:1301-7, 1997. PMID 9505434.

- **Link:** [doi:10.1016/s0300-9629(97)00030-3](https://doi.org/10.1016/s0300-9629(97)00030-3) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/s0300-9629(97): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `berrigan-1997` · [[Berrigan 1997]]
- A · article
- For: [[limitations#^G3|G3]], [[limitations#^H12|H12]]

### 6.9. Timing

#### [ ] Dickerson 2020

Dickerson BH. Timing precision in fly flight control: integrating mechanosensory input with muscle physiology. *Proceedings. Biological sciences* 287:20201774, 2020. PMID 33323088.

- **Link:** [doi:10.1098/rspb.2020.1774](https://doi.org/10.1098/rspb.2020.1774) · open (PMC7779504)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1098/rspb.2020.1774): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dickerson-2020` · [[Dickerson 2020]]
- A · review
- For: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[limitations#^K2|K2]]

#### [ ] Fuller 2014

Fuller SB et al. Flying Drosophila stabilize their vision-based velocity controller by sensing wind with their antennae. *Proceedings of the National Academy of Sciences of the United States of America* 111:E1182-91, 2014. PMID 24639532.

- **Link:** [doi:10.1073/pnas.1323529111](https://doi.org/10.1073/pnas.1323529111) · open (PMC3977237)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1323529111): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `fuller-2014` · [[Fuller 2014]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^E9|E9]], [[limitations#^E7|E7]]

#### [ ] Chang 2014

Chang S, Wang ZJ. Predicting fruit fly's sensing rate with insect flight simulations. *Proceedings of the National Academy of Sciences of the United States of America* 111:11246-51, 2014. PMID 25049376.

- **Link:** [doi:10.1073/pnas.1314738111](https://doi.org/10.1073/pnas.1314738111) · open (PMC4128102)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.1314738111): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `chang-2014` · [[Chang 2014]]
- A · article
- For: [[limitations#^K1|K1]], [[Q030 the tick|Q030]], model

#### [x] Augustin 2011

Augustin H, Allen MJ, Partridge L. Electrophysiological recordings from the giant fiber pathway of D. melanogaster. *Journal of visualized experiments : JoVE*, 2011. PMID 21304452.

- **Link:** [doi:10.3791/2412](https://doi.org/10.3791/2412) · open (PMC3182647)
- **Folder:** `augustin-2011` · [[Augustin 2011]]
- B · article
- For: [[Q030 the tick|Q030]]

#### [ ] Elzinga 2012

Elzinga MJ, Dickson WB, Dickinson MH. The influence of sensory delay on the yaw dynamics of a flapping insect. *Journal of the Royal Society, Interface* 9:1685-96, 2012. PMID 22188766.

- **Link:** [doi:10.1098/rsif.2011.0699](https://doi.org/10.1098/rsif.2011.0699) · open (PMC3367806)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1098/rsif.2011.0699): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `elzinga-2012` · [[Elzinga 2012]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[limitations#^G2|G2]]

## 7. Taste and feeding, smell, the antenna, touch, grooming

### Taste receptor neurons: classes, tuning, molecular identity

*Listed elsewhere on this page: [[Jaeger 2018]] (under Start here).*

#### [ ] Dahanukar 2007

Dahanukar A et al. Two Gr genes underlie sugar reception in Drosophila. *Neuron*, 2007.

- **Link:** [doi:10.1016/j.neuron.2007.10.024](https://doi.org/10.1016/j.neuron.2007.10.024) · open (PMC2096712)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2007.10.024): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `dahanukar-2007` · [[Dahanukar 2007]]
- A · article
- For: [[limitations#^E10|E10]], [[limitations#^B10|B10]], [[limitations#^A4|A4]], [[limitations#^L4|L4]]

#### [ ] Hiroi 2004

Hiroi M et al. Two antagonistic gustatory receptor neurons responding to sweet-salty and bitter taste in Drosophila. *Journal of neurobiology*, 2004.

- **Link:** [doi:10.1002/neu.20063](https://doi.org/10.1002/neu.20063) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/neu.20063): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `hiroi-2004` · [[Hiroi 2004]]
- A · article
- For: [[Q004 high salt cells drive feeding|Q004]], [[Q017 water does nothing|Q017]], [[limitations#^A4|A4]]

#### [ ] Ling 2014

Ling F et al. The molecular and cellular basis of taste coding in the legs of Drosophila. *The Journal of neuroscience*, 2014.

- **Link:** [doi:10.1523/jneurosci.0649-14.2014](https://doi.org/10.1523/JNEUROSCI.0649-14.2014) · open (PMC4028494)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.0649-14.2014): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `ling-2014` · [[Ling 2014]]
- A · article
- For: [[Q022 leg taste cells|Q022]], [[Q026 leg sugar goes nowhere|Q026]], [[limitations#^E10|E10]], [[limitations#^E11|E11]], [[limitations#^A2|A2]]

#### [ ] McDowell 2022

McDowell SAT, Stanley M, Gordon MD. A molecular mechanism for high salt taste in Drosophila. *Current biology*, 2022.

- **Link:** [doi:10.1016/j.cub.2022.06.012](https://doi.org/10.1016/j.cub.2022.06.012) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2022.06.012): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `mcdowell-2022` · [[McDowell 2022]]
- A · article
- For: [[Q004 high salt cells drive feeding|Q004]], [[limitations#^B5|B5]], experiment library

#### [x] Cameron 2010

Cameron P et al. The molecular basis for water taste in Drosophila. *Nature*, 2010.

- **Link:** [doi:10.1038/nature09011](https://doi.org/10.1038/nature09011) · open (PMC2865571)
- **Folder:** `cameron-2010` · [[Cameron 2010]]
- A · article
- For: [[Q017 water does nothing|Q017]], [[limitations#^E10|E10]]

#### [x] Engert 2022

Engert S et al. [Drosophila] gustatory projections are segregated by taste modality and connectivity. *eLife*, 2022.

- **Link:** [doi:10.7554/elife.78110](https://doi.org/10.7554/eLife.78110) · open (PMC9170244)
- **Folder:** `engert-2022` · [[Engert 2022]]
- A · article
- For: [[limitations#^A4|A4]], [[Q004 high salt cells drive feeding|Q004]], [[Q005 one sided sugar response|Q005]], [[Q017 water does nothing|Q017]]

#### [ ] Weiss 2011

Weiss LA et al. The molecular and cellular basis of bitter taste in Drosophila. *Neuron*, 2011.

- **Link:** [doi:10.1016/j.neuron.2011.01.001](https://doi.org/10.1016/j.neuron.2011.01.001) · open (PMC3033050)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2011.01.001): the text is in.
- **Folder:** `weiss-2011` · [[Weiss 2011]]
- B · article
- For: [[limitations#^A4|A4]], [[limitations#^E10|E10]], experiment library

#### [ ] Dweck 2022

Dweck HKM et al. Ir56b is an atypical ionotropic receptor that underlies appetitive salt response in Drosophila. *Current biology*, 2022.

- **Link:** [doi:10.1016/j.cub.2022.02.063](https://doi.org/10.1016/j.cub.2022.02.063) · open (PMC9050924)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (7 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2022.02.063): the text is in.
- **Folder:** `dweck-2022` · [[Dweck 2022]]
- B · article
- For: [[limitations#^A4|A4]], [[Q004 high salt cells drive feeding|Q004]], experiment library

#### [ ] Chen 2017

Chen YD, Dahanukar A. Molecular and Cellular Organization of Taste Neurons in Adult Drosophila Pharynx. *Cell reports*, 2017.

- **Link:** [doi:10.1016/j.celrep.2017.11.041](https://doi.org/10.1016/j.celrep.2017.11.041) · open (PMC5736000)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (9 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.celrep.2017.11.041): the text is in.
- **Folder:** `chen-2017` · [[Chen 2017]]
- B · article
- For: [[limitations#^A4|A4]], [[limitations#^E9|E9]], [[Q025 pump rate|Q025]]

#### [ ] Thistle 2012

Thistle R et al. Contact chemoreceptors mediate male-male repulsion and male-female attraction during Drosophila courtship. *Cell*, 2012.

- **Link:** [doi:10.1016/j.cell.2012.03.045](https://doi.org/10.1016/j.cell.2012.03.045) · open (PMC3365544)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2012.03.045): the text is in.
- **Folder:** `thistle-2012` · [[Thistle 2012]]
- B · article
- For: [[limitations#^E11|E11]], [[limitations#^J4|J4]], experiment library

#### [ ] Devineni 2021

Devineni AV et al. Individual bitter-sensing neurons in Drosophila exhibit both ON and OFF responses that influence synaptic plasticity. *Current biology*, 2021.

- **Link:** [doi:10.1016/j.cub.2021.10.020](https://doi.org/10.1016/j.cub.2021.10.020) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2021.10.020): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `devineni-2021` · [[Devineni 2021]]
- B · article
- For: [[limitations#^B10|B10]], [[limitations#^E10|E10]], [[Q030 the tick|Q030]]

#### [x] Yanagawa 2014

Yanagawa A, Guigue AM, Marion-Poll F. Hygienic grooming is induced by contact chemicals in Drosophila melanogaster. *Frontiers in behavioral neuroscience*, 2014.

- **Link:** [doi:10.3389/fnbeh.2014.00254](https://doi.org/10.3389/fnbeh.2014.00254) · open (PMC4107972)
- **Folder:** `yanagawa-2014` · [[Yanagawa 2014]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^F8|F8]], experiment library

#### [ ] Chen 2019

Chen YD, Dahanukar A. Recent advances in the genetic basis of taste detection in Drosophila. *Cellular and molecular life sciences*, 2019.

- **Link:** [doi:10.1007/s00018-019-03320-0](https://doi.org/10.1007/s00018-019-03320-0) · open (PMC7125039)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1007/s00018-019-03320-0): the text is in.
- **Folder:** `chen-2019` · [[Chen 2019]]
- C · review
- For: [[limitations#^A4|A4]]

### Feeding circuits and motor programme

*Listed elsewhere on this page: [[Lin 2014]] (under Start here).*

#### [x] Shiu 2022

Shiu PK et al. Taste quality and hunger interactions in a feeding sensorimotor circuit. *eLife*, 2022.

- **Link:** [doi:10.7554/elife.79887](https://doi.org/10.7554/eLife.79887) · open (PMC9292995)
- **Folder:** `shiu-2022` · [[Shiu 2022]]
- A · article
- For: [[Q026 leg sugar goes nowhere|Q026]], [[Q004 high salt cells drive feeding|Q004]], [[limitations#^D2|D2]], experiment library

#### [x] McKellar 2020

McKellar CE et al. Controlling motor neurons of every muscle for fly proboscis reaching. *eLife*, 2020.

- **Link:** [doi:10.7554/elife.54978](https://doi.org/10.7554/eLife.54978) · open (PMC7316511)
- **Folder:** `mckellar-2020` · [[McKellar 2020]]
- A · article
- For: [[Q025 pump rate|Q025]], [[limitations#^F1|F1]], [[limitations#^F2|F2]], [[limitations#^M6|M6]], body

#### [ ] Sui 2026

Sui XW et al. Motor neurons organize Drosophila feeding sequences via a disinhibitory cascade. *Nature neuroscience*, 2026.

- **Link:** [doi:10.1038/s41593-026-02412-y](https://doi.org/10.1038/s41593-026-02412-y) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/s41593-026-02412-y): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `sui-2026` · [[Sui 2026]]
- A · article
- For: [[Q025 pump rate|Q025]], [[Q030 the tick|Q030]], [[limitations#^F2|F2]], model, F (actions)

#### [ ] Qin 2024

Qin J et al. Pharyngeal mechanosensory neurons control food swallow in [Drosophila melanogaster]. *eLife*, 2024.

- **Link:** [doi:10.7554/elife.88614](https://doi.org/10.7554/eLife.88614) · open (PMC11616994)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.vdncjsz4q: not fetched: Dryad hands files out to a browser only.
- **Folder:** `qin-2024` · [[Qin 2024]]
- A · article
- For: [[Q025 pump rate|Q025]], [[limitations#^F2|F2]], [[limitations#^E9|E9]]

#### [x] Itskov 2014

Itskov PM et al. Automated monitoring and quantitative analysis of feeding behaviour in Drosophila. *Nature communications*, 2014.

- **Link:** [doi:10.1038/ncomms5560](https://doi.org/10.1038/ncomms5560) · open (PMC4143931)
- **Folder:** `itskov-2014` · [[Itskov 2014]]
- A · article
- For: [[Q025 pump rate|Q025]], [[limitations#^F2|F2]], [[limitations#^D2|D2]], [[limitations#^L4|L4]], experiment library

#### [ ] Yapici 2016

Yapici N et al. A Taste Circuit that Regulates Ingestion by Integrating Food and Hunger Signals. *Cell*, 2016.

- **Link:** [doi:10.1016/j.cell.2016.02.061](https://doi.org/10.1016/j.cell.2016.02.061) · open (PMC5544016)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (8 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2016.02.061): the text is in.
- **Folder:** `yapici-2016` · [[Yapici 2016]]
- A · article
- For: [[Q025 pump rate|Q025]], [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library, [[limitations#^C5|C5]], plan phase 10

#### [ ] Jacobs 2024

Jacobs RV et al. Overlap and divergence of neural circuits mediating distinct behavioral responses to sugar. *Cell reports*, 2024.

- **Link:** [doi:10.1016/j.celrep.2024.114782](https://doi.org/10.1016/j.celrep.2024.114782) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.celrep.2024.114782): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `jacobs-2024` · [[Jacobs 2024]]
- A · article
- For: [[Q026 leg sugar goes nowhere|Q026]], [[Q001 find foxglove|Q001]], findings 6, model, experiment library, [[Q005 one sided sugar response|Q005]], [[limitations#^L3|L3]], [[limitations#^D2|D2]]

#### [ ] Pool 2014

Pool AH et al. Four GABAergic interneurons impose feeding restraint in Drosophila. *Neuron*, 2014.

- **Link:** [doi:10.1016/j.neuron.2014.05.006](https://doi.org/10.1016/j.neuron.2014.05.006) · open (PMC4092013)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (4 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2014.05.006): the text is in.
- **Folder:** `pool-2014` · [[Pool 2014]]
- A · article
- For: [[Q026 leg sugar goes nowhere|Q026]], [[Q016 resting state|Q016]], [[Q025 pump rate|Q025]], experiment library

#### [ ] Mann 2013

Mann K, Gordon MD, Scott K. A pair of interneurons influences the choice between feeding and locomotion in Drosophila. *Neuron*, 2013.

- **Link:** [doi:10.1016/j.neuron.2013.06.018](https://doi.org/10.1016/j.neuron.2013.06.018) · open (PMC3750742)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2013.06.018): the text is in.
- **Folder:** `mann-2013` · [[Mann 2013]]
- A · article
- For: [[Q026 leg sugar goes nowhere|Q026]], [[Q002 leg contact and flight|Q002]], [[limitations#^E6|E6]], findings 6, experiment library, [[Q011 walking pathways coupled|Q011]]

#### [ ] Schwarz 2017

Schwarz O et al. Motor control of [Drosophila] feeding behavior. *eLife*, 2017.

- **Link:** [doi:10.7554/elife.19892](https://doi.org/10.7554/eLife.19892) · open (PMC5315463)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.19892.035.
- **Folder:** `schwarz-2017` · [[Schwarz 2017]]
- B · article
- For: [[Q025 pump rate|Q025]], [[limitations#^L8|L8]], experiment library

#### [x] Walker 2025

Walker SR, Peña-Garcia M, Devineni AV. Connectomic analysis of taste circuits in Drosophila. *Scientific reports*, 2025.

- **Link:** [doi:10.1038/s41598-025-89088-9](https://doi.org/10.1038/s41598-025-89088-9) · open (PMC11821855)
- **Folder:** `walker-2025` · [[Walker 2025]]
- B · article
- For: [[Q004 high salt cells drive feeding|Q004]], [[Q017 water does nothing|Q017]], model

#### [ ] Chu 2014

Chu B et al. Presynaptic gain control drives sweet and bitter taste integration in Drosophila. *Current biology*, 2014.

- **Link:** [doi:10.1016/j.cub.2014.07.020](https://doi.org/10.1016/j.cub.2014.07.020) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2014.07.020): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `chu-2014` · [[Chu 2014]]
- B · article
- For: [[limitations#^B4|B4]], [[Q004 high salt cells drive feeding|Q004]], experiment library

#### [x] Min 2021

Min S et al. Control of feeding by Piezo-mediated gut mechanosensation in [Drosophila]. *eLife*, 2021.

- **Link:** [doi:10.7554/elife.63049](https://doi.org/10.7554/eLife.63049) · open (PMC7920550)
- **Folder:** `min-2021` · [[Min 2021]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^E9|E9]]

#### [x] Tastekin 2025

Tastekin I et al. Connectomics Reveals a Feed-Forward Swallowing Circuit Driving Protein Appetite. *bioRxiv*, 2025.

- **Link:** [doi:10.1101/2025.08.25.671815](https://doi.org/10.1101/2025.08.25.671815) · open (PMC12407811)
- **Folder:** `tastekin-2025` · [[Tastekin 2025]]
- B · preprint
- For: [[Q025 pump rate|Q025]], [[limitations#^D2|D2]]

### Olfaction at the periphery; humidity and temperature receptors of the antenna

#### [ ] Münch 2016

Münch D, Galizia CG. DoOR 2.0--Comprehensive Mapping of Drosophila melanogaster Odorant Responses. *Scientific reports*, 2016.

- **Link:** [doi:10.1038/srep21841](https://doi.org/10.1038/srep21841) · open (PMC4766438)
- **Still wanted (2026-11-18, after an unattended fetch):** http://neuro.uni.kn/DoOR: to be looked at by hand.
- **Data and code:** web interface at <http://neuro.uni.kn/DoOR>
- **Also fetch, into the same folder:** **DoOR database.** Database of Odorant Responses, R data package `DoOR.data` (version 2.0.1 named in the install instructions). [github.com/ropensci/DoOR.data](https://github.com/ropensci/DoOR.data)
  - A · database · open (GitHub)
  - For: [[limitations#^E10|E10]]
- **Folder:** `munch-2016` · [[Munch 2016]]
- A · article
- For: [[limitations#^E10|E10]], [[limitations#^J3|J3]]

#### [ ] Couto 2005

Couto A, Alenius M, Dickson BJ. Molecular, anatomical, and functional organization of the Drosophila olfactory system. *Current biology*, 2005.

- **Link:** [doi:10.1016/j.cub.2005.07.034](https://doi.org/10.1016/j.cub.2005.07.034) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2005.07.034): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `couto-2005` · [[Couto 2005]]
- A · article
- For: [[limitations#^E10|E10]], [[limitations#^A4|A4]]

#### [x] Egea-Weiss 2018

Egea-Weiss A et al. High Precision of Spike Timing across Olfactory Receptor Neurons Allows Rapid Odor Coding in Drosophila. *iScience*, 2018.

- **Link:** [doi:10.1016/j.isci.2018.05.009](https://doi.org/10.1016/j.isci.2018.05.009) · open (PMC6147046)
- **Folder:** `egea-weiss-2018` · [[Egea-Weiss 2018]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^K2|K2]]

#### [ ] Knecht 2017

Knecht ZA et al. Ionotropic Receptor-dependent moist and dry cells control hygrosensation in [Drosophila]. *eLife*, 2017.

- **Link:** [doi:10.7554/elife.26654](https://doi.org/10.7554/eLife.26654) · open (PMC5495567)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.26654.005, eLife.26654.007, eLife.26654.009, eLife.26654.010.
- **Folder:** `knecht-2017` · [[Knecht 2017]]
- A · article
- For: [[limitations#^E9|E9]], [[limitations#^D2|D2]], [[limitations#^J6|J6]]

#### [x] Marin 2020

Marin EC et al. Connectomics Analysis Reveals First-, Second-, and Third-Order Thermosensory and Hygrosensory Neurons in the Adult Drosophila Brain. *Current biology*, 2020.

- **Link:** [doi:10.1016/j.cub.2020.06.028](https://doi.org/10.1016/j.cub.2020.06.028) · open (PMC7443704)
- **Folder:** `marin-2020` · [[Marin 2020]]
- A · article
- For: [[limitations#^E9|E9]], [[limitations#^A4|A4]]

#### [ ] Gallio 2011

Gallio M et al. The coding of temperature in the Drosophila brain. *Cell*, 2011.

- **Link:** [doi:10.1016/j.cell.2011.01.028](https://doi.org/10.1016/j.cell.2011.01.028) · open (PMC3336488)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2011.01.028): the text is in.
- **Folder:** `gallio-2011` · [[Gallio 2011]]
- A · article
- For: [[limitations#^E9|E9]], experiment library

#### [ ] Silbering 2011

Silbering AF et al. Complementary function and integrated wiring of the evolutionarily distinct Drosophila olfactory subsystems. *The Journal of neuroscience*, 2011.

- **Link:** [doi:10.1523/jneurosci.2360-11.2011](https://doi.org/10.1523/JNEUROSCI.2360-11.2011) · open (PMC6623294)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.2360-11.2011): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `silbering-2011` · [[Silbering 2011]]
- B · article
- For: [[limitations#^E10|E10]], [[limitations#^A4|A4]]

#### [ ] Grabe 2016

Grabe V et al. Elucidating the Neuronal Architecture of Olfactory Glomeruli in the Drosophila Antennal Lobe. *Cell reports*, 2016.

- **Link:** [doi:10.1016/j.celrep.2016.08.063](https://doi.org/10.1016/j.celrep.2016.08.063) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.celrep.2016.08.063): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `grabe-2016` · [[Grabe 2016]]
- B · article
- For: [[limitations#^A1|A1]], [[limitations#^A4|A4]]

#### [x] van Breugel 2018

van Breugel F, Huda A, Dickinson MH. Distinct activity-gated pathways mediate attraction and aversion to CO[2] in Drosophila. *Nature*, 2018.

- **Link:** [doi:10.1038/s41586-018-0732-8](https://doi.org/10.1038/s41586-018-0732-8) · open (PMC6314688)
- **Folder:** `van-breugel-2018` · [[van Breugel 2018]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^D2|D2]], experiment library

#### [ ] Enjin 2016

Enjin A et al. Humidity Sensing in Drosophila. *Current biology*, 2016.

- **Link:** [doi:10.1016/j.cub.2016.03.049](https://doi.org/10.1016/j.cub.2016.03.049) · open (PMC5305172)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2016.03.049): the text is in.
- **Folder:** `enjin-2016` · [[Enjin 2016]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^J6|J6]]

#### [ ] Budelli 2019

Budelli G et al. Ionotropic Receptors Specify the Morphogenesis of Phasic Sensors Controlling Rapid Thermal Preference in Drosophila. *Neuron*, 2019.

- **Link:** [doi:10.1016/j.neuron.2018.12.022](https://doi.org/10.1016/j.neuron.2018.12.022) · open (PMC6709853)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2018.12.022): the text is in.
- **Folder:** `budelli-2019` · [[Budelli 2019]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^B10|B10]]

### The antennal lobe and beyond; odour-guided behaviour

#### [ ] VFB lLN1

Virtual Fly Brain, term page for the adult antennal lobe local neuron lLN1 (FBbt_00007395).

- **Link:** [www.virtualflybrain.org/term/lln1-fbbt_00007395/](https://www.virtualflybrain.org/term/lln1-fbbt_00007395/) · open (Virtual Fly Brain)
- **Still wanted (2026-11-18, after an unattended fetch):** https://www.virtualflybrain.org/term/lln1-fbbt_00007395/: to be looked at by hand.
- **Folder:** `vfb-lln1` · [[VFB lLN1]]
- A · database
- For: [[Q012 lln1 bc sign|Q012]]

#### [ ] van Breugel 2014

van Breugel F, Dickinson MH. Plume-tracking behavior of flying Drosophila emerges from a set of distinct sensory-motor reflexes. *Current biology*, 2014.

- **Link:** [doi:10.1016/j.cub.2013.12.023](https://doi.org/10.1016/j.cub.2013.12.023) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2013.12.023): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `van-breugel-2014` · [[van Breugel 2014]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^J3|J3]], experiment library, plan phase 12 (wind tunnel)

#### [ ] Bhandawat 2010

Bhandawat V et al. Olfactory modulation of flight in Drosophila is sensitive, selective and rapid. *The Journal of experimental biology*, 2010.

- **Link:** [doi:10.1242/jeb.040402](https://doi.org/10.1242/jeb.040402) · open (PMC2956223)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.040402): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bhandawat-2010` · [[Bhandawat 2010]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^E7|E7]], [[limitations#^L4|L4]], experiment library

#### [ ] Olsen 2010

Olsen SR, Bhandawat V, Wilson RI. Divisive normalization in olfactory population codes. *Neuron*, 2010.

- **Link:** [doi:10.1016/j.neuron.2010.04.009](https://doi.org/10.1016/j.neuron.2010.04.009) · open (PMC2866644)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2010.04.009): the text is in.
- **Folder:** `olsen-2010` · [[Olsen 2010]]
- B · article
- For: [[Q012 lln1 bc sign|Q012]], [[limitations#^L4|L4]], model

#### [ ] Bhandawat 2007

Bhandawat V et al. Sensory processing in the Drosophila antennal lobe increases reliability and separability of ensemble odor representations. *Nature neuroscience*, 2007.

- **Link:** [doi:10.1038/nn1976](https://doi.org/10.1038/nn1976) · open (PMC2838615)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nn1976): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bhandawat-2007` · [[Bhandawat 2007]]
- B · article
- For: [[limitations#^L4|L4]], [[limitations#^E10|E10]], [[Q030 the tick|Q030]]

#### [ ] Knaden 2012

Knaden M et al. Spatial representation of odorant valence in an insect brain. *Cell reports*, 2012.

- **Link:** [doi:10.1016/j.celrep.2012.03.002](https://doi.org/10.1016/j.celrep.2012.03.002) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.celrep.2012.03.002): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `knaden-2012` · [[Knaden 2012]]
- B · article
- For: [[limitations#^L4|L4]], experiment library

#### [ ] Bell 2016

Bell JS, Wilson RI. Behavior Reveals Selective Summation and Max Pooling among Olfactory Processing Channels. *Neuron*, 2016.

- **Link:** [doi:10.1016/j.neuron.2016.06.011](https://doi.org/10.1016/j.neuron.2016.06.011) · open (PMC5217404)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2016.06.011): the text is in.
- **Folder:** `bell-2016` · [[Bell 2016]]
- B · article
- For: experiment library, [[limitations#^J3|J3]]

#### [x] Semmelhack 2009

Semmelhack JL, Wang JW. Select Drosophila glomeruli mediate innate olfactory attraction and aversion. *Nature*, 2009.

- **Link:** [doi:10.1038/nature07983](https://doi.org/10.1038/nature07983) · open (PMC2702439)
- **Folder:** `semmelhack-2009` · [[Semmelhack 2009]]
- B · article
- For: experiment library, [[limitations#^E10|E10]]

#### [ ] Álvarez-Salvado 2018

Álvarez-Salvado E et al. Elementary sensory-motor transformations underlying olfactory navigation in walking fruit-flies. *eLife*, 2018.

- **Link:** [doi:10.7554/elife.37815](https://doi.org/10.7554/eLife.37815) · open (PMC6103744)
- **Still wanted (2026-11-18, after an unattended fetch):** https://datadryad.org/dataset/doi:10.5061/dryad.g27mq71: not fetched: Dryad hands files out to a browser only; https://dx.doi.org/10.5061/dryad.g27mq71: not fetched: Dryad hands files out to a browser only; https://dx.doi.org/10.5061/dryad.g27mq71Available: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.5061/dryad.g27mq71> (Dryad, about 9.5 GB by the search tool's account)
- **Folder:** `alvarez-salvado-2018` · [[Alvarez-Salvado 2018]]
- B · article
- For: [[limitations#^J3|J3]], [[limitations#^E7|E7]], [[limitations#^L4|L4]], model, plan phase 12 (wind tunnel), experiment library

#### [ ] Demir 2020

Demir M et al. Walking [Drosophila] navigate complex plumes using stochastic decisions biased by the timing of odor encounters. *eLife*, 2020.

- **Link:** [doi:10.7554/elife.57524](https://doi.org/10.7554/eLife.57524) · open (PMC7609052)
- **Still wanted (2026-11-18, after an unattended fetch):** https://datadryad.org/dataset/doi:10.5061/dryad.4j0zpc87z: not fetched: Dryad hands files out to a browser only; https://doi.org/10.5061/dryad.4j0zpc87z: not fetched: Dryad hands files out to a browser only.
- **Data and code:** <https://datadryad.org/dataset/doi:10.5061/dryad.4j0zpc87z> (Dryad; the page was not opened)
- **Folder:** `demir-2020` · [[Demir 2020]]
- B · article
- For: [[limitations#^J3|J3]], [[limitations#^L4|L4]]

#### [x] Lazar 2023

Lazar AA, Liu T, Yeh CH. The functional logic of odor information processing in the Drosophila antennal lobe. *PLoS computational biology*, 2023.

- **Link:** [doi:10.1371/journal.pcbi.1011043](https://doi.org/10.1371/journal.pcbi.1011043) · open (PMC10156017)
- **Folder:** `lazar-2023` · [[Lazar 2023]]
- B · article
- For: model, [[Q012 lln1 bc sign|Q012]]

#### [x] Early olfactory system review 2026

Authors not given by the tool. The Connectome and the Quest for the Functional Logic of the Drosophila Early Olfactory System. *arXiv* 2608.19290, 2026.

- **Link:** [arxiv.org/abs/2608.19290](https://arxiv.org/abs/2608.19290) · open (arXiv)
- **Folder:** `early-olfactory-system-review-2026` · [[Early olfactory system review 2026]]
- B · preprint
- For: model, [[Q012 lln1 bc sign|Q012]]

#### [ ] Becher 2012

Becher et al. Yeast, not fruit volatiles mediate Drosophila melanogaster attraction, oviposition and development. *Functional Ecology*, 2012.

- **Link:** [doi:10.1111/j.1365-2435.2012.02006.x](https://doi.org/10.1111/j.1365-2435.2012.02006.x) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1111/j.1365-2435.2012.02006.x): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `becher-2012` · [[Becher 2012]]
- B · article
- For: [[limitations#^J3|J3]], world

### Johnston's organ and the antenna's mechanics: sound, wind, gravity

*Listed elsewhere on this page: [[Hampel 2020]] (under Start here).*

#### [ ] Kamikouchi 2006

Kamikouchi A, Shimada T, Ito K. Comprehensive classification of the auditory sensory projections in the brain of the fruit fly Drosophila melanogaster. *The Journal of comparative neurology*, 2006.

- **Link:** [doi:10.1002/cne.21075](https://doi.org/10.1002/cne.21075) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1002/cne.21075): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kamikouchi-2006` · [[Kamikouchi 2006]]
- A · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E7|E7]]

#### [ ] Kamikouchi 2009

Kamikouchi A et al. The neural basis of Drosophila gravity-sensing and hearing. *Nature*, 2009.

- **Link:** [doi:10.1038/nature07810](https://doi.org/10.1038/nature07810) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nature07810): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kamikouchi-2009` · [[Kamikouchi 2009]]
- A · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E7|E7]], [[limitations#^E9|E9]], [[limitations#^J6|J6]]

#### [x] Yorozu 2009

Yorozu S et al. Distinct sensory representations of wind and near-field sound in the Drosophila brain. *Nature*, 2009.

- **Link:** [doi:10.1038/nature07843](https://doi.org/10.1038/nature07843) · open (PMC2755041)
- **Folder:** `yorozu-2009` · [[Yorozu 2009]]
- A · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E7|E7]], experiment library

#### [ ] Suver 2019

Suver MP et al. Encoding of Wind Direction by Central Neurons in Drosophila. *Neuron*, 2019.

- **Link:** [doi:10.1016/j.neuron.2019.03.012](https://doi.org/10.1016/j.neuron.2019.03.012) · open (PMC6533146)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (5 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2019.03.012): the text is in.
- **Folder:** `suver-2019` · [[Suver 2019]]
- A · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E7|E7]], [[limitations#^E9|E9]]

#### [ ] Patella 2018

Patella P, Wilson RI. Functional Maps of Mechanosensory Features in the Drosophila Brain. *Current biology*, 2018.

- **Link:** [doi:10.1016/j.cub.2018.02.074](https://doi.org/10.1016/j.cub.2018.02.074) · open (PMC5952606)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2018.02.074): the text is in.
- **Folder:** `patella-2018` · [[Patella 2018]]
- B · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E7|E7]], [[limitations#^E9|E9]]

#### [ ] Kim 2020

Kim H et al. Wiring patterns from auditory sensory neurons to the escape and song-relay pathways in fruit flies. *The Journal of comparative neurology*, 2020.

- **Link:** [doi:10.1002/cne.24877](https://doi.org/10.1002/cne.24877) · open (PMC7676477)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1002/cne.24877): the text is in.
- **Folder:** `kim-2020` · [[Kim 2020]]
- B · article
- For: [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E9|E9]]

#### [ ] Suver 2023

Suver MP, Medina AM, Nagel KI. Active antennal movements in Drosophila can tune wind encoding. *Current biology*, 2023.

- **Link:** [doi:10.1016/j.cub.2023.01.020](https://doi.org/10.1016/j.cub.2023.01.020) · open (PMC9992063)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (5 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2023.01.020): the text is in.
- **Folder:** `suver-2023` · [[Suver 2023]]
- B · article
- For: [[limitations#^F8|F8]], [[limitations#^G5|G5]]

#### [ ] Lehnert 2013

Lehnert BP et al. Distinct roles of TRP channels in auditory transduction and amplification in Drosophila. *Neuron*, 2013.

- **Link:** [doi:10.1016/j.neuron.2012.11.030](https://doi.org/10.1016/j.neuron.2012.11.030) · open (PMC3811118)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2012.11.030): the text is in.
- **Folder:** `lehnert-2013` · [[Lehnert 2013]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^E9|E9]]

#### [ ] Tootoonian 2012

Tootoonian S et al. Neural representations of courtship song in the Drosophila brain. *The Journal of neuroscience*, 2012.

- **Link:** [doi:10.1523/jneurosci.5104-11.2012](https://doi.org/10.1523/JNEUROSCI.5104-11.2012) · open (PMC3520490)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1523/JNEUROSCI.5104-11.2012): the text is in.
- **Folder:** `tootoonian-2012` · [[Tootoonian 2012]]
- B · article
- For: [[limitations#^B2|B2]], [[limitations#^E9|E9]]

#### [ ] Baker 2022

Baker CA et al. Neural network organization for courtship-song feature detection in Drosophila. *Current biology*, 2022.

- **Link:** [doi:10.1016/j.cub.2022.06.019](https://doi.org/10.1016/j.cub.2022.06.019) · open (PMC9378594)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2022.06.019): the text is in.
- **Folder:** `baker-2022` · [[Baker 2022]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^A3|A3]], experiment library

#### [x] Albert 2015

Albert JT, Göpfert MC. Hearing in Drosophila. *Current opinion in neurobiology*, 2015.

- **Link:** [doi:10.1016/j.conb.2015.02.001](https://doi.org/10.1016/j.conb.2015.02.001) · open (PMC4582067)
- **Folder:** `albert-2015` · [[Albert 2015]]
- C · review
- For: [[limitations#^E9|E9]]

### Touch and pain on head and body; heat avoidance

#### [x] Ramdya 2014

Ramdya P et al. Mechanosensory interactions drive collective behaviour in Drosophila. *Nature*, 2014.

- **Link:** [doi:10.1038/nature14024](https://doi.org/10.1038/nature14024) · open (PMC4359906)
- **Folder:** `ramdya-2014` · [[Ramdya 2014]]
- A · article
- For: [[Q010 touch turns the fly|Q010]], experiment library

#### [ ] Jones 2025

Jones JM et al. Ascending nociceptive pathways drive rapid escape and sustained avoidance in adult [Drosophila]. *bioRxiv*, 2025.

- **Link:** [doi:10.1101/2025.10.28.684868](https://doi.org/10.1101/2025.10.28.684868) · open (PMC12636578)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.5061/dryad.fbg79cp8k: not fetched: Dryad hands files out to a browser only.
- **Folder:** `jones-2025` · [[Jones 2025]]
- A · preprint
- For: [[limitations#^E9|E9]], experiment library

#### [x] Eichler 2024

Eichler K et al. Somatotopic organization among parallel sensory pathways that promote a grooming sequence in [Drosophila]. *eLife*, 2024.

- **Link:** [doi:10.7554/elife.87602](https://doi.org/10.7554/eLife.87602) · open (PMC11026096)
- **Folder:** `eichler-2024` · [[Eichler 2024]]
- B · article
- For: [[limitations#^E9|E9]], [[Q007 antennal mechanosensory subtypes|Q007]], experiment library

#### [x] Calle-Schuler 2026

Calle-Schuler SA et al. A comprehensive mechanosensory connectome reveals a somatotopically organized neural circuit architecture controlling stimulus-aimed grooming of the [Drosophila] head. *eLife*, 2026.

- **Link:** [doi:10.7554/elife.108044](https://doi.org/10.7554/eLife.108044) · open (PMC13246004)
- **Folder:** `calle-schuler-2026` · [[Calle-Schuler 2026]]
- B · article
- For: findings 5, [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^B4|B4]], experiment library

#### [x] Simões 2021

Simões JM et al. Robustness and plasticity in Drosophila heat avoidance. *Nature communications*, 2021.

- **Link:** [doi:10.1038/s41467-021-22322-w](https://doi.org/10.1038/s41467-021-22322-w) · open (PMC8024383)
- **Folder:** `simoes-2021` · [[Simoes 2021]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^J6|J6]], model, plan phase 12, experiment library

#### [x] Liu 2015

Liu WW, Mazor O, Wilson RI. Thermosensory processing in the Drosophila brain. *Nature*, 2015.

- **Link:** [doi:10.1038/nature14170](https://doi.org/10.1038/nature14170) · open (PMC5488797)
- **Folder:** `liu-2015` · [[Liu 2015]]
- B · article
- For: [[limitations#^E9|E9]], [[limitations#^B8|B8]], [[Q016 resting state|Q016]]

#### [ ] Xu 2006

Xu SY et al. Thermal nociception in adult Drosophila: behavioral characterization and the role of the painless gene. *Genes, brain, and behavior*, 2006.

- **Link:** [doi:10.1111/j.1601-183x.2006.00213.x](https://doi.org/10.1111/j.1601-183X.2006.00213.x) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1111/j.1601-183X.2006.00213.x): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `xu-2006` · [[Xu 2006]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^E9|E9]]

#### [ ] Corfas 1989

Corfas G, Dudai Y. Habituation and dishabituation of a cleaning reflex in normal and mutant Drosophila. *The Journal of neuroscience*, 1989.

- **Link:** [doi:10.1523/jneurosci.09-01-00056.1989](https://doi.org/10.1523/JNEUROSCI.09-01-00056.1989) · open (PMC6569995)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1523/JNEUROSCI.09-01-00056.1989): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `corfas-1989` · [[Corfas 1989]]
- B · article
- For: [[limitations#^B10|B10]], [[limitations#^F8|F8]], experiment library

#### [ ] Gallio 2026

Gallio M. The Cellular and Circuit Basis of Temperature Sensation in [Drosophila]. *Annual review of neuroscience*, 2026.

- **Link:** [doi:10.1146/annurev-neuro-102124-032621](https://doi.org/10.1146/annurev-neuro-102124-032621) · open (PMC13359671)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1146/annurev-neuro-102124-032621): the text is in.
- **Folder:** `gallio-2026` · [[Gallio 2026]]
- C · review
- For: [[limitations#^E9|E9]]

### Grooming

#### [x] Hampel 2017

Hampel S et al. Simultaneous activation of parallel sensory pathways promotes a grooming sequence in [Drosophila]. *eLife*, 2017.

- **Link:** [doi:10.7554/elife.28804](https://doi.org/10.7554/eLife.28804) · open (PMC5614557)
- **Folder:** `hampel-2017` · [[Hampel 2017]]
- B · article
- For: [[limitations#^B6|B6]], [[limitations#^F8|F8]], experiment library

#### [ ] Zhang 2020

Zhang N, Guo L, Simpson JH. Spatial Comparisons of Mechanosensory Information Govern the Grooming Sequence in Drosophila. *Current biology*, 2020.

- **Link:** [doi:10.1016/j.cub.2020.01.045](https://doi.org/10.1016/j.cub.2020.01.045) · open (PMC7184881)
- **Still wanted (2026-11-18, after an unattended fetch):** https://data.mendeley.com/datasets/fxz8dgywcd/1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `zhang-2020` · [[Zhang 2020]]
- B · article
- For: [[limitations#^F8|F8]], [[Q010 touch turns the fly|Q010]], model

#### [ ] Yoshikawa 2024

Yoshikawa S, Tang P, Simpson JH. Mechanosensory and command contributions to the Drosophila grooming sequence. *Current biology*, 2024.

- **Link:** [doi:10.1016/j.cub.2024.04.003](https://doi.org/10.1016/j.cub.2024.04.003) · open (PMC11179149)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2024.04.003): the text is in.
- **Folder:** `yoshikawa-2024` · [[Yoshikawa 2024]]
- B · article
- For: [[limitations#^F8|F8]], experiment library

#### [ ] Zhang 2022

Zhang N, Simpson JH. A pair of commissural command neurons induces [Drosophila] wing grooming. *iScience*, 2022.

- **Link:** [doi:10.1016/j.isci.2022.103792](https://doi.org/10.1016/j.isci.2022.103792) · open (PMC8859526)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.17632/87ngcrv7xw.1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `zhang-2022` · [[Zhang 2022]]
- B · article
- For: [[limitations#^F8|F8]], [[limitations#^E9|E9]]

#### [x] Mueller 2019

Mueller JM et al. Drosophila melanogaster grooming possesses syntax with distinct rules at different temporal scales. *PLoS computational biology*, 2019.

- **Link:** [doi:10.1371/journal.pcbi.1007105](https://doi.org/10.1371/journal.pcbi.1007105) · open (PMC6594582)
- **Folder:** `mueller-2019` · [[Mueller 2019]]
- B · article
- For: [[limitations#^L8|L8]], [[limitations#^F8|F8]]

## 8. Behaviour, internal states, learning, and data to score against

### Spontaneous behaviour of a fly left alone: time budget, bouts, behaviour maps, datasets

*Listed elsewhere on this page: [[McKenzie-Smith 2025]] (under Start here).*

#### [x] Berman 2014

Berman GJ et al. Mapping the stereotyped behaviour of freely moving fruit flies. *J R Soc Interface*, 2014.

- **Link:** [doi:10.1098/rsif.2014.0672](https://doi.org/10.1098/rsif.2014.0672) · open (PMC4233753)
- **Folder:** `berman-2014` · [[Berman 2014]]
- A · article
- For: [[limitations#^D1|D1]], finding 33, experiment library, [[limitations#^L4|L4]]

#### [ ] Martin 1999

Martin JR, Ernst R, Heisenberg M. Temporal pattern of locomotor activity in Drosophila melanogaster. *J Comp Physiol A*, 1999.

- **Link:** [doi:10.1007/s003590050307](https://doi.org/10.1007/s003590050307) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/s003590050307): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `martin-1999` · [[Martin 1999]]
- A · article
- For: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[limitations#^D5|D5]]

#### [x] Maesani 2015

Maesani A et al. Fluctuation-Driven Neural Dynamics Reproduce Drosophila Locomotor Patterns. *PLoS Comput Biol*, 2015.

- **Link:** [doi:10.1371/journal.pcbi.1004577](https://doi.org/10.1371/journal.pcbi.1004577) · open (PMC4657918)
- **Data and code:** https://doi.org/10.5281/zenodo.32143 (code and data, one archive of 37 MB)
- **Folder:** `maesani-2015` · [[Maesani 2015]]
- A · article
- For: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[limitations#^C4|C4]]

#### [x] Qiao 2018

Qiao B et al. Automated analysis of long-term grooming behavior in Drosophila using a k-nearest neighbors classifier. *Elife*, 2018.

- **Link:** [doi:10.7554/elife.34497](https://doi.org/10.7554/eLife.34497) · open (PMC5860874)
- **Folder:** `qiao-2018` · [[Qiao 2018]]
- A · article
- For: finding 33, [[limitations#^C1|C1]], [[limitations#^D2|D2]], experiment library

#### [x] Ueno 2012

Ueno T et al. [[dopamine|Dopamine]] modulates the rest period length without perturbation of its power law distribution in Drosophila melanogaster. *PLoS One*, 2012.

- **Link:** [doi:10.1371/journal.pone.0032007](https://doi.org/10.1371/journal.pone.0032007) · open (PMC3281125)
- **Folder:** `ueno-2012` · [[Ueno 2012]]
- B · article
- For: [[limitations#^D1|D1]], [[limitations#^D2|D2]], [[limitations#^D5|D5]], plan phase 10

#### [ ] Werkhoven 2021

Werkhoven Z et al. The structure of behavioral variation within a genotype. *Elife*, 2021.

- **Link:** [doi:10.7554/elife.64988](https://doi.org/10.7554/eLife.64988) · open (PMC8526060)
- **Still wanted (2026-11-18, after an unattended fetch):** https://lab.debivort.org/structure-of-behavioral-variability: to be looked at by hand.
- **Data and code:** https://zenodo.org/records/4081667 (data and analysis scripts, about 2.8 GB; the search result says a newer version exists); companion page https://lab.debivort.org/structure-of-behavioral-variability
- **Folder:** `werkhoven-2021` · [[Werkhoven 2021]]
- B · article
- For: [[limitations#^L1|L1]], [[limitations#^L2|L2]]

#### [ ] MABe22 dataset

Authors not given by the search result. MABe22: A Multi-Species Multi-Task Benchmark for Learned Representations of Behavior. *Caltech data repository*, 2023.

- **Link:** [doi:10.22002/rdsa8-rde65](https://doi.org/10.22002/rdsa8-rde65) · open (Caltech data repository; the paper is arXiv:2207.10553)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.22002/rdsa8-rde65: CaltechDATA record rdsa8-rde65: not fetched: 24 files, 34.0 GB, over the limit of 15 GB for one deposit.
- **Folder:** `mabe22-dataset` · [[MABe22 dataset]]
- B · dataset
- For: experiment library, [[limitations#^L4|L4]]

#### [x] Soto-Yéber 2018

Soto-Yéber L et al. The behavior of adult Drosophila in the wild. *PLoS One*, 2018.

- **Link:** [doi:10.1371/journal.pone.0209917](https://doi.org/10.1371/journal.pone.0209917) · open (PMC6312304)
- **Folder:** `soto-yeber-2018` · [[Soto-Yeber 2018]]
- B · article
- For: plan phase 12

### Action selection and states that outlast a stimulus

#### [ ] Hoopfer 2015

Hoopfer ED et al. P1 interneurons promote a persistent internal state that enhances inter-male aggression in Drosophila. *Elife*, 2015.

- **Link:** [doi:10.7554/elife.11346](https://doi.org/10.7554/eLife.11346) · open (PMC4749567)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.11346.022, eLife.11346.023, eLife.11346.024.
- **Folder:** `hoopfer-2015` · [[Hoopfer 2015]]
- A · article
- For: [[limitations#^D2|D2]], [[limitations#^C5|C5]], [[Q020 alarm and landing|Q020]], plan phase 10, experiment library

#### [x] Ladd 2025

Ladd CE, Simpson JH. Behavior choices amongst grooming, feeding and courting in Drosophila show contextual flexibility, not an absolute hierarchy of needs. *J Exp Biol*, 2025.

- **Link:** [doi:10.1242/jeb.250826](https://doi.org/10.1242/jeb.250826) · open (PMC12745933)
- **Folder:** `ladd-2025` · [[Ladd 2025]]
- B · article
- For: finding 33, [[limitations#^D2|D2]], experiment library

#### [ ] Jung 2020

Jung Y et al. Neurons that Function within an Integrator to Promote a Persistent Behavioral State in Drosophila. *Neuron*, 2020.

- **Link:** [doi:10.1016/j.neuron.2019.10.028](https://doi.org/10.1016/j.neuron.2019.10.028) · open (PMC6981076)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2019.10.028): the text is in.
- **Folder:** `jung-2020` · [[Jung 2020]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^C5|C5]], [[Q020 alarm and landing|Q020]], plan phase 10

#### [ ] Tsuji 2023

Tsuji M, Nishizuka Y, Emoto K. Threat gates visual aversion via theta activity in Tachykinergic neurons. *Nat Commun*, 2023.

- **Link:** [doi:10.1038/s41467-023-39667-z](https://doi.org/10.1038/s41467-023-39667-z) · open (PMC10345120)
- **Still wanted (2026-11-18, after an unattended fetch):** https://data.mendeley.com/datasets/xjknk7wxms/1: not fetched: Mendeley Data hands files out to a browser only; 10.17632/kn7csgjbbv.1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `tsuji-2023` · [[Tsuji 2023]]
- B · article
- For: [[Q020 alarm and landing|Q020]], [[limitations#^D2|D2]], plan phase 10

### Activation and silencing screens with quantified behaviour

*Listed elsewhere on this page: BABAM and Fly Bowl data (inside [[Robie 2017]], under Start here).*

#### [x] Soffers 2025

Soffers JHM, Beck E, Sytkowski DJ, Maughan ME, Devarakonda D, Zhu Y, Wilson BA, Chen YD, et al. A library of lineage-specific driver lines connects developing neuronal circuits to behavior in the Drosophila ventral nerve cord. *Elife*, 2025.

- **Link:** [doi:10.7554/elife.106042](https://doi.org/10.7554/eLife.106042) · open (PMC12151538)
- **Folder:** `soffers-2025` · [[Soffers 2025]]
- A · article
- For: experiment library, [[Q028 leg motor neurons|Q028]]

#### [ ] Zung 2025

Zung JL et al. An updated catalogue of split-GAL4 driver lines for descending neurons in Drosophila melanogaster. *bioRxiv*, 2025.

- **Link:** [doi:10.1101/2025.02.22.639679](https://doi.org/10.1101/2025.02.22.639679) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2025.02.22.639679): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `zung-2025` · [[Zung 2025]]
- B · preprint
- For: experiment library, [[Q019 sapkal name correspondence|Q019]]

#### [x] Flood 2013

Flood TF et al. A large-scale behavioral screen to identify neurons controlling motor programs in the Drosophila brain. *G3 (Bethesda)*, 2013.

- **Link:** [doi:10.1534/g3.113.006205](https://doi.org/10.1534/g3.113.006205) · open (PMC3789788)
- **Folder:** `flood-2013` · [[Flood 2013]]
- B · article
- For: experiment library

#### [x] Dolan 2019

Dolan MJ, Frechter S, Bates AS, Dan C, Huoviala P, Roberts RJ, Schlegel P, Dhawan S, et al. Neurogenetic dissection of the Drosophila lateral horn reveals major outputs, diverse behavioural functions, and interactions with the mushroom body. *Elife*, 2019.

- **Link:** [doi:10.7554/elife.43079](https://doi.org/10.7554/eLife.43079) · open (PMC6529221)
- **Folder:** `dolan-2019` · [[Dolan 2019]]
- B · article
- For: experiment library

#### [x] Lau 2021

Lau CKS, Jelen M, Gordon MD. A closed-loop optogenetic screen for neurons controlling feeding in Drosophila. *G3 (Bethesda)*, 2021.

- **Link:** [doi:10.1093/g3journal/jkab073](https://doi.org/10.1093/g3journal/jkab073) · open (PMC8104954)
- **Folder:** `lau-2021` · [[Lau 2021]]
- B · article
- For: experiment library, [[Q004 high salt cells drive feeding|Q004]], [[Q026 leg sugar goes nowhere|Q026]]

#### [ ] Robie 2024

Robie AA et al. The Fly Disco: Hardware and software for optogenetics and fine-grained fly behavior analysis. *bioRxiv*, 2024.

- **Link:** [doi:10.1101/2024.11.04.621948](https://doi.org/10.1101/2024.11.04.621948) · open (bioRxiv)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1101/2024.11.04.621948): it is not in Europe PMC's open set and its publisher does not serve a plain fetch; https://research.janelia.org/bransonlab/multifly: to be looked at by hand.
- **Data and code:** the multifly pose dataset (9,701 labelled examples), at https://research.janelia.org/bransonlab/multifly (address from a search result; the page redirected and was not opened)
- **Folder:** `robie-2024` · [[Robie 2024]]
- B · preprint
- For: experiment library, plan phase 12

### Hunger, thirst and feeding state

#### [ ] Yu 2016

Yu Y et al. Regulation of starvation-induced hyperactivity by insulin and glucagon signaling in adult Drosophila. *Elife*, 2016.

- **Link:** [doi:10.7554/elife.15693](https://doi.org/10.7554/eLife.15693) · open (PMC5042652)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.15693.019.
- **Folder:** `yu-2016` · [[Yu 2016]]
- A · article
- For: [[limitations#^D1|D1]], [[limitations#^D2|D2]], plan phase 10, experiment library

#### [x] Lin 2019

Lin S, Senapati B, Tsao CH. Neural basis of hunger-driven behaviour in Drosophila. *Open Biol*, 2019.

- **Link:** [doi:10.1098/rsob.180259](https://doi.org/10.1098/rsob.180259) · open (PMC6451361)
- **Folder:** `lin-2019` · [[Lin 2019]]
- C · review
- For: [[limitations#^D2|D2]], plan phase 10

### Sleep, arousal and the clock

#### [ ] Hendricks 2000

Hendricks JC et al. Rest in Drosophila is a sleep-like state. *Neuron*, 2000.

- **Link:** [doi:10.1016/s0896-6273(00)80877-6](https://doi.org/10.1016/s0896-6273(00)80877-6) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/s0896-6273(00): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `hendricks-2000` · [[Hendricks 2000]]
- A · article
- For: [[limitations#^D2|D2]], plan phase 10

#### [ ] Liang 2019

Liang X et al. Morning and Evening Circadian Pacemakers Independently Drive Premotor Centers via a Specific [[dopamine|Dopamine]] Relay. *Neuron*, 2019.

- **Link:** [doi:10.1016/j.neuron.2019.03.028](https://doi.org/10.1016/j.neuron.2019.03.028) · open (PMC6533154)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (1 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2019.03.028): the text is in.
- **Folder:** `liang-2019` · [[Liang 2019]]
- A · article
- For: [[limitations#^D2|D2]], [[limitations#^D1|D1]], plan phase 10

#### [x] Reinhard 2024

Reinhard N, Fukuda A, Manoli G, Derksen E, Saito A, Möller G, Sekiguchi M, Rieger D, et al. Synaptic connectome of the Drosophila circadian clock. *Nat Commun*, 2024.

- **Link:** [doi:10.1038/s41467-024-54694-0](https://doi.org/10.1038/s41467-024-54694-0) · open (PMC11621569)
- **Folder:** `reinhard-2024` · [[Reinhard 2024]]
- A · article
- For: [[limitations#^D2|D2]], plan phase 10, harness

#### [ ] Shaw 2000

Shaw PJ et al. Correlates of sleep and waking in Drosophila melanogaster. *Science*, 2000.

- **Link:** [doi:10.1126/science.287.5459.1834](https://doi.org/10.1126/science.287.5459.1834) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1126/science.287.5459.1834): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `shaw-2000` · [[Shaw 2000]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^D5|D5]]

#### [x] Geissmann 2019

Geissmann Q, Beckwith EJ, Gilestro GF. Most sleep does not serve a vital function: Evidence from Drosophila melanogaster. *Sci Adv*, 2019.

- **Link:** [doi:10.1126/sciadv.aau9253](https://doi.org/10.1126/sciadv.aau9253) · open (PMC6382397)
- **Folder:** `geissmann-2019` · [[Geissmann 2019]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^L1|L1]], plan phase 10

#### [ ] Liu 2016

Liu S et al. Sleep Drive Is Encoded by Neural Plastic Changes in a Dedicated Circuit. *Cell*, 2016.

- **Link:** [doi:10.1016/j.cell.2016.04.013](https://doi.org/10.1016/j.cell.2016.04.013) · open (PMC4892967)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (8 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2016.04.013): the text is in.
- **Folder:** `liu-2016` · [[Liu 2016]]
- B · article
- For: [[limitations#^D2|D2]], plan phase 10, experiment library

#### [ ] De 2023

De J et al. Re-examining the role of the dorsal fan-shaped body in promoting sleep in Drosophila. *Curr Biol*, 2023.

- **Link:** [doi:10.1016/j.cub.2023.07.043](https://doi.org/10.1016/j.cub.2023.07.043) · open (PMC10573663)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (3 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2023.07.043): the text is in.
- **Folder:** `de-2023` · [[De 2023]]
- B · article
- For: experiment library, [[limitations#^D2|D2]]

#### [ ] Shafer 2021

Shafer OT, Keene AC. The Regulation of Drosophila Sleep. *Curr Biol*, 2021.

- **Link:** [doi:10.1016/j.cub.2020.10.082](https://doi.org/10.1016/j.cub.2020.10.082) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2020.10.082): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `shafer-2021` · [[Shafer 2021]]
- C · review
- For: [[limitations#^D2|D2]], plan phase 10

### Learning and memory

#### [ ] Tully 1985

Tully T, Quinn WG. Classical conditioning and retention in normal and mutant Drosophila melanogaster. *J Comp Physiol A*, 1985.

- **Link:** [doi:10.1007/bf01350033](https://doi.org/10.1007/BF01350033) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/BF01350033): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `tully-1985` · [[Tully 1985]]
- A · article
- For: [[limitations#^D3|D3]], plan phase 9, plan phase 12 (choice chamber), experiment library

#### [ ] Aso 2014

Aso Y, Hattori D, Yu Y, Johnston RM, Iyer NA, Ngo TT, Dionne H, Abbott LF, et al. The neuronal architecture of the mushroom body provides a logic for associative learning. *Elife*, 2014.

- **Link:** [doi:10.7554/elife.04577](https://doi.org/10.7554/eLife.04577) · open (PMC4273437)
- **Still wanted (2026-11-18, after an unattended fetch):** supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.04577.045.
- **Folder:** `aso-2014` · [[Aso 2014]]
- A · article
- For: [[limitations#^D3|D3]], plan phase 9

#### [ ] Handler 2019

Handler A et al. Distinct [[dopamine|Dopamine]] Receptor Pathways Underlie the Temporal Sensitivity of Associative Learning. *Cell*, 2019.

- **Link:** [doi:10.1016/j.cell.2019.05.040](https://doi.org/10.1016/j.cell.2019.05.040) · open (PMC9012144)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (11 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2019.05.040): the text is in.
- **Folder:** `handler-2019` · [[Handler 2019]]
- A · article
- For: [[limitations#^D3|D3]], plan phase 9

#### [ ] Honegger 2011

Honegger KS, Campbell RA, Turner GC. Cellular-resolution population imaging reveals robust sparse coding in the Drosophila mushroom body. *J Neurosci*, 2011.

- **Link:** [doi:10.1523/jneurosci.1099-11.2011](https://doi.org/10.1523/JNEUROSCI.1099-11.2011) · open (PMC3180869)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1523/JNEUROSCI.1099-11.2011): the text is in.
- **Folder:** `honegger-2011` · [[Honegger 2011]]
- A · article
- For: [[limitations#^D3|D3]], plan phase 9, finding 15

#### [x] Li 2020

Li F, Lindsey JW, Marin EC, Otto N, Dreher M, Dempsey G, Stark I, Bates AS, et al. The connectome of the adult Drosophila mushroom body provides insights into function. *Elife*, 2020.

- **Link:** [doi:10.7554/elife.62576](https://doi.org/10.7554/eLife.62576) · open (PMC7909955)
- **Folder:** `li-2020` · [[Li 2020]]
- B · article
- For: [[limitations#^D3|D3]], plan phase 9

#### [ ] Bennett 2021

Bennett JEM, Philippides A, Nowotny T. Learning with reinforcement prediction errors in a model of the Drosophila mushroom body. *Nat Commun*, 2021.

- **Link:** [doi:10.1038/s41467-021-22592-4](https://doi.org/10.1038/s41467-021-22592-4) · open (PMC8105414)
- **Still wanted (2026-11-18, after an unattended fetch):** 10.5281/zenodo.453142075: the Zenodo record did not answer.
- **Folder:** `bennett-2021` · [[Bennett 2021]]
- B · article
- For: [[limitations#^D3|D3]], plan phase 9, experiment library

#### [ ] Booker 1981

Booker R, Quinn WG. Conditioning of leg position in normal and mutant Drosophila. *Proc Natl Acad Sci U S A*, 1981.

- **Link:** [doi:10.1073/pnas.78.6.3940](https://doi.org/10.1073/pnas.78.6.3940) · open (PMC319689)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.78.6.3940): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `booker-1981` · [[Booker 1981]]
- B · article
- For: [[limitations#^D3|D3]], plan phase 9, [[Q028 leg motor neurons|Q028]]

#### [ ] Engel 2009

Engel JE, Wu CF. Neurogenetic approaches to habituation and dishabituation in Drosophila. *Neurobiol Learn Mem*, 2009.

- **Link:** [doi:10.1016/j.nlm.2008.08.003](https://doi.org/10.1016/j.nlm.2008.08.003) · open (PMC2730516)
- **Still wanted (2026-11-18, after an unattended fetch):** the article's PDF, for its figures (https://doi.org/10.1016/j.nlm.2008.08.003): the text is in.
- **Folder:** `engel-2009` · [[Engel 2009]]
- B · review
- For: [[limitations#^B10|B10]], [[limitations#^D3|D3]], [[Q018 giant fiber 130 hz|Q018]], [[limitations#^C5|C5]], experiment library

#### [ ] Krashes 2009

Krashes MJ et al. A neural circuit mechanism integrating motivational state with memory expression in Drosophila. *Cell*, 2009.

- **Link:** [doi:10.1016/j.cell.2009.08.035](https://doi.org/10.1016/j.cell.2009.08.035) · open (PMC2780032)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (7 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cell.2009.08.035): the text is in.
- **Folder:** `krashes-2009` · [[Krashes 2009]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^D3|D3]], plan phases 9 and 10, experiment library

#### [ ] Modi 2020

Modi MN, Shuai Y, Turner GC. The Drosophila Mushroom Body: From Architecture to Algorithm in a Learning Circuit. *Annu Rev Neurosci*, 2020.

- **Link:** [doi:10.1146/annurev-neuro-080317-0621333](https://doi.org/10.1146/annurev-neuro-080317-0621333) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1146/annurev-neuro-080317-0621333): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `modi-2020` · [[Modi 2020]]
- C · review
- For: [[limitations#^D3|D3]], plan phase 9

### Courtship, song and aggression

#### [x] Berg 2025

Berg S et al. Sexual dimorphism in the complete connectome of the Drosophila male central nervous system. *bioRxiv*, 2025.

- **Link:** [doi:10.1101/2025.10.09.680999](https://doi.org/10.1101/2025.10.09.680999) · open (PMC12636603; bioRxiv)
- **Folder:** `berg-2025` · [[Berg 2025]]
- A · preprint
- For: A (the animal), [[limitations#^L6|L6]], experiment library
- Cited by the project as Berg et al. 2025, on less than its full text

#### [ ] von Philipsborn 2011

von Philipsborn AC et al. Neuronal control of Drosophila courtship song. *Neuron*, 2011.

- **Link:** [doi:10.1016/j.neuron.2011.01.011](https://doi.org/10.1016/j.neuron.2011.01.011) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.neuron.2011.01.011): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `von-philipsborn-2011` · [[von Philipsborn 2011]]
- B · article
- For: experiment library, finding 33

#### [ ] Coen 2014

Coen P et al. Dynamic sensory cues shape song structure in Drosophila. *Nature*, 2014.

- **Link:** [doi:10.1038/nature13131](https://doi.org/10.1038/nature13131) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nature13131): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `coen-2014` · [[Coen 2014]]
- B · article
- For: experiment library, [[limitations#^L4|L4]], plan phase 12 (chamber for two flies)

#### [ ] Calhoun 2019

Calhoun AJ, Pillow JW, Murthy M. Unsupervised identification of the internal states that shape natural behavior. *Nat Neurosci*, 2019.

- **Link:** [doi:10.1038/s41593-019-0533-x](https://doi.org/10.1038/s41593-019-0533-x) · open (PMC7819718)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (2 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41593-019-0533-x): the text is in; https://doi.org/10.34770/1zrh-7p66: to be looked at by hand.
- **Data and code:** https://doi.org/10.34770/1zrh-7p66 (Princeton data repository, CC BY 4.0, with a README; contents not opened)
- **Folder:** `calhoun-2019` · [[Calhoun 2019]]
- B · article
- For: [[limitations#^D2|D2]], experiment library, [[limitations#^L4|L4]]

#### [x] Arthur 2013

Arthur BJ et al. Multi-channel acoustic recording and automated analysis of Drosophila courtship songs. *BMC Biol*, 2013.

- **Link:** [doi:10.1186/1741-7007-11-11](https://doi.org/10.1186/1741-7007-11-11) · open (PMC3599446)
- **Folder:** `arthur-2013` · [[Arthur 2013]]
- B · article
- For: F (actions), body, experiment library

#### [ ] Hindmarsh Sten 2021

Hindmarsh Sten T et al. Sexual arousal gates visual processing during Drosophila courtship. *Nature*, 2021.

- **Link:** [doi:10.1038/s41586-021-03714-w](https://doi.org/10.1038/s41586-021-03714-w) · open (PMC8973426)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (8 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41586-021-03714-w): the text is in.
- **Folder:** `hindmarsh-sten-2021` · [[Hindmarsh Sten 2021]]
- B · article
- For: [[limitations#^D2|D2]], plan phase 10, experiment library, model

#### [ ] Chen 2002

Chen S et al. Fighting fruit flies: a model system for the study of aggression. *Proc Natl Acad Sci U S A*, 2002.

- **Link:** [doi:10.1073/pnas.082102599](https://doi.org/10.1073/pnas.082102599) · open (PMC122828)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1073/pnas.082102599): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `chen-2002` · [[Chen 2002]]
- B · article
- For: experiment library, plan phase 12 (chamber for two flies)

#### [ ] Cao 2026

Cao S, Anderson DJ. Neural coordination of wing and leg movements during a terrestrial threat display. *Curr Biol*, 2026.

- **Link:** [doi:10.1016/j.cub.2026.09.056](https://doi.org/10.1016/j.cub.2026.09.056) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2026.09.056): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `cao-2026` · [[Cao 2026]]
- B · article
- For: experiment library, harness

### Navigation, exploration and the standard assays

#### [x] Soibam 2012

Soibam B et al. Open-field arena boundary is a primary object of exploration for Drosophila. *Brain Behav*, 2012.

- **Link:** [doi:10.1002/brb3.36](https://doi.org/10.1002/brb3.36) · open (PMC3345355)
- **Folder:** `soibam-2012` · [[Soibam 2012]]
- A · article
- For: [[limitations#^D1|D1]], plan phase 12 (open field), experiment library

#### [ ] Kim 2017c

Kim IS, Dickinson MH. Idiothetic Path Integration in the Fruit Fly Drosophila melanogaster. *Curr Biol*, 2017.

- **Link:** [doi:10.1016/j.cub.2017.06.026](https://doi.org/10.1016/j.cub.2017.06.026) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.cub.2017.06.026): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `kim-2017c` · [[Kim 2017c]]
- B · article
- For: [[limitations#^D2|D2]], [[limitations#^D3|D3]], [[limitations#^C5|C5]], plan phase 12, experiment library

#### [ ] Corfas 2019

Corfas RA, Sharma T, Dickinson MH. Diverse Food-Sensing Neurons Trigger Idiothetic Local Search in Drosophila. *Curr Biol*, 2019.

- **Link:** [doi:10.1016/j.cub.2019.03.004](https://doi.org/10.1016/j.cub.2019.03.004) · open (PMC6532790)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (6 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2019.03.004): the text is in; 10.17632/85wyz34nm6.1: not fetched: Mendeley Data hands files out to a browser only.
- **Folder:** `corfas-2019` · [[Corfas 2019]]
- B · article
- For: experiment library, [[limitations#^D2|D2]]

#### [x] Colomb 2012

Colomb J et al. Open source tracking and analysis of adult Drosophila locomotion in Buridan's paradigm with and without visual targets. *PLoS One*, 2012.

- **Link:** [doi:10.1371/journal.pone.0042247](https://doi.org/10.1371/journal.pone.0042247) · open (PMC3415391)
- **Folder:** `colomb-2012` · [[Colomb 2012]]
- B · article
- For: plan phase 12, experiment library

#### [x] Simon 2010

Simon JC, Dickinson MH. A new chamber for studying the behavior of Drosophila. *PLoS One*, 2010.

- **Link:** [doi:10.1371/journal.pone.0008793](https://doi.org/10.1371/journal.pone.0008793) · open (PMC2811731)
- **Folder:** `simon-2010` · [[Simon 2010]]
- B · article
- For: plan phase 12, experiment library

### Predators and threats

#### [ ] Parigi 2019

Parigi A et al. The behavioral repertoire of Drosophila melanogaster in the presence of two predator species that differ in hunting mode. *PLoS One*, 2019.

- **Link:** [doi:10.1371/journal.pone.0216860](https://doi.org/10.1371/journal.pone.0216860) · open (PMC6544228)
- **Still wanted (2026-11-18, after an unattended fetch):** https://figshare.com/articles/Drosophila_Behavioural_repertoire_under_predation_risk/8072171/3: figshare record 8072171: not fetched: 30 files, 23.1 GB, over the limit of 15 GB for one deposit.
- **Folder:** `parigi-2019` · [[Parigi 2019]]
- A · article
- For: plan phase 12 (predators), experiment library

#### [ ] Combes 2012

Combes SA et al. Linking biomechanics and ecology through predator-prey interactions: flight performance of dragonflies and their prey. *J Exp Biol*, 2012.

- **Link:** [doi:10.1242/jeb.059394](https://doi.org/10.1242/jeb.059394) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.059394): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `combes-2012` · [[Combes 2012]]
- B · article
- For: plan phase 12 (predators)

#### [x] Ebrahim 2015

Ebrahim SA, Dweck HK, Stökl J, Hofferberth JE, Trona F, Weniger K, Rybak J, Seki Y, et al. Drosophila Avoids Parasitoids by Sensing Their Semiochemicals via a Dedicated Olfactory Circuit. *PLoS Biol*, 2015.

- **Link:** [doi:10.1371/journal.pbio.1002318](https://doi.org/10.1371/journal.pbio.1002318) · open (PMC4687525)
- **Folder:** `ebrahim-2015` · [[Ebrahim 2015]]
- B · article
- For: plan phase 12, experiment library

### Ageing, temperature and rearing

#### [x] Overman 2022

Overman KE et al. Measuring the repertoire of age-related behavioral changes in Drosophila melanogaster. *PLoS Comput Biol*, 2022.

- **Link:** [doi:10.1371/journal.pcbi.1009867](https://doi.org/10.1371/journal.pcbi.1009867) · open (PMC8903287)
- **Folder:** `overman-2022` · [[Overman 2022]]
- B · article
- For: [[limitations#^D5|D5]]

#### [ ] Carey 2006

Carey JR et al. Age-specific and lifetime behavior patterns in Drosophila melanogaster and the Mediterranean fruit fly, Ceratitis capitata. *Exp Gerontol*, 2006.

- **Link:** [doi:10.1016/j.exger.2005.09.014](https://doi.org/10.1016/j.exger.2005.09.014) · open (PMC2387245)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1016/j.exger.2005.09.014): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `carey-2006` · [[Carey 2006]]
- B · article
- For: [[limitations#^D1|D1]], [[limitations#^D5|D5]], finding 33

#### [ ] Soto-Padilla 2018

Soto-Padilla A et al. Thermosensory perception regulates speed of movement in response to temperature changes in Drosophila melanogaster. *J Exp Biol*, 2018.

- **Link:** [doi:10.1242/jeb.174151](https://doi.org/10.1242/jeb.174151) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1242/jeb.174151): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `soto-padilla-2018` · [[Soto-Padilla 2018]]
- B · article
- For: [[limitations#^D5|D5]], G (reduced body speed)

#### [ ] Li 2021

Li W et al. Chronic social isolation signals starvation and reduces sleep in Drosophila. *Nature*, 2021.

- **Link:** [doi:10.1038/s41586-021-03837-0](https://doi.org/10.1038/s41586-021-03837-0) · open (PMC8429171)
- **Still wanted (2026-11-18, after an unattended fetch):** the supplementary files (13 listed in the article's XML); the article's PDF, for its figures (https://doi.org/10.1038/s41586-021-03837-0): the text is in.
- **Folder:** `li-2021` · [[Li 2021]]
- B · article
- For: [[limitations#^D5|D5]], [[limitations#^D2|D2]], plan phase 10

### Latencies of whole behaviours, and what ends a flight

#### [ ] Bath 2014

Bath DE et al. FlyMAD: rapid thermogenetic control of neuronal activity in freely walking Drosophila. *Nat Methods*, 2014.

- **Link:** [doi:10.1038/nmeth.2973](https://doi.org/10.1038/nmeth.2973) · unknown
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1038/nmeth.2973): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `bath-2014` · [[Bath 2014]]
- A · article
- For: [[Q030 the tick|Q030]], [[limitations#^L8|L8]], experiment library

#### [ ] DeAngelis 2020

DeAngelis BD et al. Spatiotemporally precise optogenetic activation of sensory neurons in freely walking Drosophila. *Elife*, 2020.

- **Link:** [doi:10.7554/elife.54183](https://doi.org/10.7554/eLife.54183) · open (PMC7198233)
- **Still wanted (2026-11-18, after an unattended fetch):** https://doi.org/10.5061/dryad.nzs7h44nk: not fetched: Dryad hands files out to a browser only; https://doi.org/10.5061/dryad.3p9h20r: not fetched: Dryad hands files out to a browser only.
- **Folder:** `deangelis-2020` · [[DeAngelis 2020]]
- B · article
- For: [[Q030 the tick|Q030]], [[Q010 touch turns the fly|Q010]], [[Q005 one sided sugar response|Q005]], experiment library

#### [ ] Getting 1971

Peter A. Getting. The sensory control of motor output in fly proboscis extension. *Journal of Comparative Physiology A*, 1971.

- **Link:** [doi:10.1007/bf00297793](https://doi.org/10.1007/BF00297793) · unknown (the DOI is from Crossref's record of this title, looked up 2026-11-18; the entry had only a search tool's link)
- **Still wanted (2026-11-18, after an unattended fetch):** the article itself (https://doi.org/10.1007/BF00297793): it is not in Europe PMC's open set and its publisher does not serve a plain fetch.
- **Folder:** `getting-1971` · [[Getting 1971]]
- B · article
- For: [[Q030 the tick|Q030]], [[limitations#^B10|B10]]

## Not found: can you find these?

Things the searches looked for and could not reach, or that are remembered and could not be confirmed. Anything marked "from memory" may have a detail wrong: the title, the year or the authors.

**Tables and deposits that belong to sources above**

- [ ] The supplementary table of **[[Azevedo 2024]]** that gives, for each leg motor neuron, its muscle. The searches saw that it exists and did not see the table ([[Q028 leg motor neurons|Q028]]).
- [ ] **Table S1 of Tastekin et al. 2026** (the body IDs of the taste neurons). The project holds the article and not this table.
- [ ] A table of **viewing direction per ommatidium** from [[Zhao 2025]]: whether its data deposit or the `data` folder of its code repository holds one was not confirmed ([[Q023 photoreceptor columns|Q023]]).
- [ ] The **Figshare deposit of the flybody article** ([[Vaxenburg 2025]], its reference 20: confocal stacks, walking and flight data, trained controllers). No address was found.
- [ ] An **effect table for Cande 2018** (the descending neuron activation screen). Its Dryad deposit holds movies only.
- [ ] Data from the **FlyPEZ take-off experiments** (Williamson 2018, [[von Reyn 2014]], Dombrovski 2023). No repository was seen.
- [ ] The **videos or behaviour-space data of Berman 2014**, the **Fly-vs-Fly dataset** (Eyjolfsdottir and colleagues, ECCV 2014, [doi:10.1007/978-3-319-10605-2_50](https://doi.org/10.1007/978-3-319-10605-2_50)), and the **Zenodo record of Geissmann 2019**.
- [ ] Raw **feeding microstructure data** (flyPAD, Expresso, FLIC). No public repository was found for the original articles.
- [ ] Data deposits for the **whole-brain recordings** of Schaffer 2023, Mann 2017, [[Turner 2021]], Mann 2021 and Gauthey 2026 (section 2). None was seen. *2026-11-17: [[Turner 2021]]'s was found through [[Li 2026]]'s data statement (figshare, doi:10.6084/m9.figshare.13349282) and fetched; the other four are still not seen.*
- [ ] The **archived raw output of the published model** (Shiu et al. 2024), for the Giant Fiber figure of the [[LC4]] experiment ([[Q018 giant fiber 130 hz|Q018]]). Its address was not seen.
- [ ] Data deposits for [[Mendes 2013]], Wosnitza 2013, Bidaye 2020, Yang 2024, Braun 2024, [[Pugliese 2026]] and [[Karashchuk 2025]] (all in section 5) were not looked for.

**Older and classical sources, from memory**

- [ ] Miller A, "The internal anatomy and histology of the imago of Drosophila melanogaster", in Demerec's *Biology of Drosophila*, 1950: the classical description of the muscles of the legs and head.
- [ ] Heisenberg M and Wolf R, *Vision in Drosophila: Genetics of Microbehavior*, Springer, 1984.
- [ ] Götz KG and Wenking H, "Visual control of locomotion in the walking fruitfly Drosophila", *Journal of Comparative Physiology*, 1973.
- [ ] Strauss R, Schuster S and Götz KG, "Processing of artificial visual feedback in the walking fruit fly Drosophila melanogaster", *Journal of Experimental Biology*, 1997.
- [ ] Buchner E, "Elementary movement detectors in an insect visual system", *Biological Cybernetics*, 1976, and his 1971 thesis with the map of interommatidial angles.
- [ ] Götz KG and Biesinger R, 1985, on centrophobism; Bastock M and Manning A, 1955, on the courtship sequence.
- [ ] Harcombe ES and Wyman RJ, "Output pattern generation by Drosophila flight motoneurons", *Journal of Neurophysiology*, 1977.
- [ ] Fujishiro N, Kijima H and Morita H, 1984, on impulse frequency in labellar taste neurons; Dethier VG, *The Hungry Fly*; Vandervorst P and Ghysen A, 1980, on the bristle-evoked scratch reflex; Szebenyi AL, 1969, on cleaning behaviour.
- [ ] Trimarchi JR and Schneiderman AM, two articles of the 1990s on flight initiation by visual and olfactory stimuli, with latencies.
- [ ] Fraenkel G, 1930s, on the tarsal reflex (loss of ground contact starting flight) in larger flies ([[Q003 loss of contact starts flight|Q003]]).

**Recent sources the tools did not return, from memory**

- [ ] Tschopp FD, Reiser MB and Turaga SC, "A connectome based hexagonal lattice convolutional network model of the Drosophila visual system", arXiv, 2018.
- [ ] van Breugel F and Dickinson MH, "The visual control of landing and obstacle avoidance in the fruit fly Drosophila melanogaster", *Journal of Experimental Biology*, 2012.
- [ ] Cruz TL, Pérez SM and Chiappe ME, "Motor context coordinates visually guided walking in Drosophila", 2021.
- [ ] Mussells Pires P and others, "Converting an allocentric goal into an egocentric steering signal", *Nature*, 2024.
- [ ] DOIs for three preprints found only through an index ([[An 2026]], Higuchi 2022, Xi 2025) and for Lin 2022 (*Nature Reviews Physics*): their links in section 2 are index pages, not the papers.
- [ ] Aminzare Z, Srivastava V and Holmes P, "Gait transitions in a phase oscillator model of an insect central pattern generator", about 2018.

**Things that seem not to exist**

The searches found none of these, which is itself worth knowing. If you know of one, it would be worth more than most of the list.

- A second adult male brain connectome.
- The outer photoreceptors (R1 to R6) assigned to lamina cartridges for a whole eye, in any connectome.
- A compilation of measured electrical properties of fly neurons by cell type, or a survey of which cell types spike.
- A brain-wide table of which cell types are joined by electrical synapses.
- A measured conduction velocity for any adult axon other than the Giant Fiber, and a measured delay at a central synapse.
- A brain-wide figure for firing in a resting fly (a mean rate per neuron, or spikes a second for the whole brain). The brain-wide recordings found are calcium imaging or field potentials.
- A measured mass and leg segment lengths for an adult male, and a body model built from a male.
- The mechanics (force, speed) of any leg muscle other than the jump muscle, and the adhesion force of the foot.
- The latency of proboscis extension to sugar, and a wild-type pumping rate and volume per pump, as numbers.
- A report that a fly puts out its proboscis to a looming object ([[Q027 proboscis on looming|Q027]]), that touch on a leg turns the fly towards it ([[Q010 touch turns the fly|Q010]]), or that losing ground contact starts flight in *Drosophila* ([[Q003 loss of contact starts flight|Q003]]).
- One downloadable table of "cell type, manipulation, behaviour, size of effect" from the large screens.
