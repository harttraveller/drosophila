# Sources wanted for the literature review

Made on 2026-11-16. This is the list of what to fetch: articles, preprints, datasets and code. Nothing on it has been reviewed yet. Each was found by a search (PubMed, Consensus, a web search, alphaXiv), and what it is wanted for rests on its abstract or on the page that was opened.

**How it was checked.** Every DOI on this page was looked up at Crossref or DataCite and resolves to the title and first author given here. Links without a DOI (a repository, a laboratory page) were opened by the search that found them.

**How to use it.**

- Tick the box when a source is in `meta/research/`.
- Each entry names a folder (`zhao-2025`). Using that name lets the review find the source again without asking.
- An article: the PDF and its transcription by docling. If it has supplementary tables, those are often the part that is wanted; the entry says so under "Data and code" where the search saw them.
- A dataset or a repository: as it comes. If it is very large, say so and it can be narrowed to the files that are needed.
- **A, B, C**: A answers an open question of the project or supplies a measurement it has none of. B is for the experiment library, or widens an A. C is background. Fetch the A's first; "Start here" below is the part of them that the next work waits on.
- "open" means the search saw a free full text (the PubMed Central number or the server is given). "unknown" means it did not see one, which is not the same as paywalled.
- "For:" gives the project's question tickets (Q023) and the entries of `meta/agent/docs/limitations.md` (E3) that the source bears on.

**Section 2** (whole-brain models, the resting brain, and how such models are validated) was searched in a separate session on the same brief and added later the same day. Its list as that session wrote it is `whole-brain.md` beside this page.

**More detail.** The full notes of each search (the complete author lists, what each abstract said, what was looked for and not found, and what the searches suggest about the open questions) are in `meta/agent/docs/literature-sources/`, and for section 2 in `whole-brain.md`.

**600 sources**: 254 marked A, 318 B, 28 C. 508 articles, 39 preprints, 26 reviews, 16 datasets, 6 code, 3 databases, 1 page, 1 book. 434 are marked open access.

## Contents

- [Start here](#start-here)
- 1. Connectomes, annotations and data resources (84)
- 2. Whole-brain models, the resting brain, and validation (62)
- 3. Neurons and synapses: biophysics, transmitters, modulation, timing (57)
- 4. Sight (100)
- 5. Legs, walking, the nerve cord and the body (82)
- 6. Flight, escape, landing, wings and halteres (72)
- 7. Taste and feeding, smell, the antenna, touch, grooming (80)
- 8. Behaviour, internal states, learning, and data to score against (63)
- [Not found: can you find these?](#not-found-can-you-find-these)

## Start here

The ones the next pieces of work wait on. Each is in its section below with its link; they are gathered here so that they can be fetched first.

**Sight, the first change to the model**

- [ ] **Zhao 2025** ([link](https://doi.org/10.1038/s41586-025-09276-5)): where each facet of the eye looks, matched to the columns of the medulla (Q023). Its data deposit and code are wanted with it.
- [ ] **Nern 2025** ([link](https://doi.org/10.1038/s41586-025-08746-0)): the male optic lobe: its column coordinates, and what of the lamina and the outer photoreceptors is missing from the volume.
- [ ] **Hoeller 2026** ([link](https://doi.org/10.1016/j.cell.2026.08.014)): visual pathways traced in the male connectome itself, with a predicted receptive field for each cell type.
- [ ] **Lappalainen 2024** ([link](https://doi.org/10.1038/s41586-024-07939-3)): a working model of the early visual system with graded neurons and constants fitted per cell type, with code and weights.

**The model, its signs and its resting state**

- [ ] **Berg 2026** ([link](https://doi.org/10.1016/j.cell.2026.08.015)): the article that describes the MaleCNS connectome. The project has never read it.
- [ ] **2025malecns repository** ([link](https://github.com/flyconnectome/2025malecns)): the same authors' supplementary tables, as a current copy.
- [ ] **Transmitter ground truth** ([link](https://github.com/funkelab/drosophila_neurotransmitters)): transmitters found by experiment, by cell type, matched to MaleCNS: for the 3,177 neurons with no prediction.
- [ ] **Eckstein 2024** ([link](https://doi.org/10.1016/j.cell.2024.03.016)): the method every sign in the model rests on, and how often it is right.
- [ ] **Liu 2022** ([link](https://doi.org/10.1016/j.cub.2021.11.056)): a measured connection strength set beside its synapse count.
- [ ] **Scheffer 2025** ([link](https://doi.org/10.1101/2025.10.16.682869)): synapse counts differ between imaging methods, which bears on carrying one weight per contact from one connectome to another.
- [ ] **Li 2026** ([link](https://doi.org/10.64898/2026.08.21.745055)): a whole-brain model fitted to recorded spontaneous activity (Q016, Q014).
- [ ] **An 2026** ([link](https://consensus.app/papers/details/w:59f4e77f-2693-4688-bc8d-8f8158683627/?utm_source=claude_desktop)): the published model run in "silent and spontaneously active network states": how a spontaneously active state of that very model was made (Q016).
- [ ] **Pospisil 2024** ([link](https://doi.org/10.1038/s41586-024-07982-0)): a linear model of the whole brain learned from perturbations, with the connectome as a prior: a cheap predictor of which loops dominate (Q014).
- [ ] **Beiran 2025** ([link](https://doi.org/10.1038/s41593-025-02080-4)): when a connectome constrains dynamics, and which neurons would have to be recorded to remove what it leaves open.
- [ ] **Brunton 2026** ([link](https://doi.org/10.64898/2026.03.20.713233)): a worm's connectome made to walk a fly's body: what does and does not count as validation, and the controls that implies.
- [ ] **Aimon 2023 data** ([link](https://doi.org/10.5061/dryad.3bk3j9kpb)): activity by brain region in resting, walking and forced-walking flies (963 MB).
- [ ] **DANDI 000727** ([link](https://doi.org/10.48324/dandi.000727/0.240106.0043)): whole-brain imaging with each fly's walking, the largest open recording found (609.6 GB: say before fetching and it can be narrowed).
- [ ] **Shiu model code** ([link](https://github.com/philshiu/Drosophila_brain_model)): the published model's own code and notebook, for the source of the Giant Fiber figure (Q018) and every constant.
- [ ] **Seki 2010** ([link](https://doi.org/10.1152/jn.00249.2010)): which antennal lobe local neurons are GABAergic (Q012).
- [ ] **Yaksi 2010** ([link](https://doi.org/10.1016/j.neuron.2010.08.041)): excitatory local neurons that act through electrical synapses (Q012).

**The legs, before any motor neuron is connected**

- [ ] **Azevedo 2024** ([link](https://doi.org/10.1038/s41586-024-07389-x)): a leg motor neuron atlas with muscle targets, in the female nerve cord (Q028). Its supplementary table is the thing wanted.
- [ ] **Cheong 2026** ([link](https://doi.org/10.7554/eLife.96084)): the male nerve cord's motor neurons.
- [ ] **Stürner 2025** ([link](https://doi.org/10.1038/s41586-025-08925-z)): descending neurons matched across three datasets, to carry published names to MaleCNS (Q001, Q019).
- [ ] **Sapkal 2024, Supplementary Table 3** ([link](https://pmc.ncbi.nlm.nih.gov/articles/PMC11446846/)): the identifiers of the halting and walking neurons (Q001, Q019).
- [ ] **Pugliese 2026** ([link](https://doi.org/10.1038/s41586-026-11195-y)): leg rhythm simulated from the nerve cord connectome.
- [ ] **Guan 2026** ([link](https://arxiv.org/abs/2609.38665)): what in such a simulation is specific to the real wiring and what a rewired network also gives.
- [ ] **Minnick 2026** ([link](https://arxiv.org/abs/2610.33881)): an untuned spiking connectome whose motor neurons move the legs of a body: the nearest work to this project that was found.
- [ ] **Özdil 2025** ([link](https://arxiv.org/abs/2509.06426)): a leg model with muscles built from X-ray scans.
- [ ] **Vaxenburg 2025** ([link](https://doi.org/10.1038/s41586-025-09029-4)): the full text of the body model's article: which animal the body is (Q029).
- [ ] **Karashchuk 2025** ([link](https://doi.org/10.7554/eLife.99005)): the delays from sense to muscle that walking tolerates (Q030).
- [ ] **Strauss 1990** ([link](https://doi.org/10.1007/BF00192575)): step length, step frequency and swing duration against walking speed, for the gait stand-in (Q021).

**Escape and flight**

- [ ] **von Reyn 2014** ([link](https://doi.org/10.1038/nn.3741)): the two take-off pathways and which acts first (finding 29, Q018).
- [ ] **Peek 2018** ([link](http://knowledge.uchicago.edu/record/1415)): which descending neurons give a forward and which a backward take-off (Q008).
- [ ] **Namiki 2022** ([link](https://doi.org/10.1016/j.cub.2022.01.008)): the descending neurons that set wingbeat amplitude (Q024).
- [ ] **Iyengar 2014** ([link](https://doi.org/10.3109/01677063.2014.957827)): firing of the power muscles in flight (Q024).
- [ ] **Kuo 2026** ([link](https://doi.org/10.64898/2026.09.14.751322)): leg contact and the end of flight (Q002).

**Taste and the antenna**

- [ ] **Jaeger 2018** ([link](https://doi.org/10.7554/eLife.37167)): what the high-salt cells are and what they do (Q004).
- [ ] **Lin 2014** ([link](https://doi.org/10.1038/nn.3827)): thirst and the response to water (Q017).
- [ ] **Hampel 2020** ([link](https://doi.org/10.7554/eLife.59976)): what activating each part of Johnston's organ does (Q007).

**What a real fly does, to score against**

- [ ] **McKenzie-Smith 2025** ([link](https://doi.org/10.1371/journal.pcbi.1012753)): 47 flies tracked for up to seven days each: a time budget for a fly left alone. The data deposit is the thing wanted.
- [ ] **Robie 2017** ([link](https://doi.org/10.1016/j.cell.2017.06.032)): the large activation screen with automated behaviour scores.
- [ ] **Dallmann 2026** ([link](https://doi.org/10.64898/2026.01.04.697356)): central brain neurons that start walking (limitation D1).

## 1. Connectomes, annotations and data resources

### 1.1. The connectomes and their data releases

- [ ] **Berg 2026.** Berg S et al. Sexual dimorphism in the complete Drosophila male central nervous system connectome. *Cell* 189(18):5504-5526.e15, 2026. [doi:10.1016/j.cell.2026.08.015](https://doi.org/10.1016/j.cell.2026.08.015)
  - A · article · open (the preprint, PMC12636603) · folder `berg-2026`
  - For: A1, A2, A3, A5, A6, B4, Q005, Q006, Q023, Q029, `references.md`, L6, and the open item in `references.md`
  - Data and code: <https://male-cns.janelia.org/> (landing page); <https://github.com/flyconnectome/2025malecns> (derived tables); <https://github.com/funkelab/synister_malecns> (transmitter training and inference code, as given in the preprint; not opened)
- [ ] **MaleCNS v1.0 release.** FlyEM (HHMI Janelia) with the University of Cambridge, MRC LMB and Google Research (the organisations the page links; it gives no author list). Male CNS Connectome: download page for v1.0 (released June 8, 2026; v0.9 was October 5, 2025). *male-cns.janelia.org*, 2026. [male-cns.janelia.org/download/](https://male-cns.janelia.org/download/)
  - A · dataset · open (the page states CC-BY 4.0) · folder `malecns-v1-0-release`
  - For: A1, A3, B5, the builder in `crates/drosophila-core/src/data/`
- [ ] **2025malecns repository.** flyconnectome. Supplemental data for Berg et al. (2025). *GitHub*, 2025-2026. [github.com/flyconnectome/2025malecns](https://github.com/flyconnectome/2025malecns)
  - A · dataset · open (the page states no licence) · folder `2025malecns-repository`
  - For: A1, Q005, Q006, L3
- [ ] **Dorkenwald 2024.** Dorkenwald S et al. Neuronal wiring diagram of an adult brain. *Nature* 634(8032):124-138, 2024. [doi:10.1038/s41586-024-07558-y](https://doi.org/10.1038/s41586-024-07558-y)
  - A · article · open (PMC11446842) · folder `dorkenwald-2024`
  - For: A1, B4, L3, Q005, Q006
  - Data and code: <https://doi.org/10.5281/zenodo.10676866> (v783 synapse and connection tables, CC BY 4.0)
- [ ] **FlyWire v783 connectivity.** FlyWire Consortium. FlyWire Whole-brain Connectome Connectivity Data, version 783.0. *Zenodo*, 2024. [doi:10.5281/zenodo.10676866](https://doi.org/10.5281/zenodo.10676866)
  - A · dataset · open (CC BY 4.0, per the record) · folder `flywire-v783-connectivity`
  - For: A1, Q005, Q006, `backlog.md` (presets for a second connectome)
- [ ] **Schlegel 2024.** Schlegel P et al. Whole-brain annotation and multi-connectome cell typing of Drosophila. *Nature* 634(8032):139-152, 2024. [doi:10.1038/s41586-024-07686-5](https://doi.org/10.1038/s41586-024-07686-5)
  - A · article · open (PMC11446831) · folder `schlegel-2024`
  - For: A1, A5, Q005, Q006, A4, Q019
  - Data and code: <https://doi.org/10.5281/zenodo.10877326> (skeletons and NBLAST scores, CC BY 4.0); annotations in the next entry
- [ ] **flywire_annotations.** flyconnectome. Neuron annotations for the FlyWire 783 release (supplemental files of Schlegel et al. 2024, since extended). *GitHub*, 2024-2026. [github.com/flyconnectome/flywire_annotations](https://github.com/flyconnectome/flywire_annotations)
  - A · dataset · open (the page states no licence) · folder `flywire-annotations`
  - For: A1, A5, Q001, Q006, Q019
- [ ] **Marin 2024.** Marin EC et al. Systematic annotation of a complete adult male Drosophila nerve cord connectome reveals principles of functional organisation. *eLife* (reviewed preprint), 2024. [doi:10.7554/elife.97766](https://doi.org/10.7554/eLife.97766)
  - A · preprint · open (eLife; also bioRxiv doi 10.1101/2023.06.05.543407) · folder `marin-2024`
  - For: A3, A4, A5, A9, Q028, model
- [ ] **Cheong 2026.** Cheong HSJ, Eichler K, Stürner T, Asinof SK, Champion AS, Marin EC, Oram TB, Sumathipala M, et al. (16 authors; last: FlyEM Project Team, Jefferis GSXE, Card GM). Organization of circuits linking descending input to motor output in the Drosophila Male Adult Nerve Cord connectome. *eLife* 13, 2026. [doi:10.7554/elife.96084](https://doi.org/10.7554/eLife.96084)
  - A · article · open (PMC13384506) · folder `cheong-2026`
  - For: A5, A9, Q013, Q028, Q011, Q024, Q008, F4 to F8
- [ ] **Azevedo 2024.** Azevedo A et al. Connectomic reconstruction of a female Drosophila ventral nerve cord. *Nature* 631(8020):360-368, 2024. [doi:10.1038/s41586-024-07389-x](https://doi.org/10.1038/s41586-024-07389-x)
  - A · article · open (PMC11348827) · folder `azevedo-2024`
  - For: A9, Q028, A1, H5, body, F7, F8, finding 29
  - Data and code: <https://github.com/htem/FANC_auto_recon> (the `fanc` package, GPL-3.0; the page says the latest reconstruction is restricted to authorised members of the FANC community, through CAVE)
- [ ] **Lesser 2024.** Lesser E et al. Synaptic architecture of leg and wing premotor control networks in Drosophila. *Nature* 631(8020):369-377, 2024. [doi:10.1038/s41586-024-07600-z](https://doi.org/10.1038/s41586-024-07600-z)
  - A · article · open (PMC11356479) · folder `lesser-2024`
  - For: A9, Q028, experiment library, model, F8, Q024
  - Data and code: <https://github.com/htem/FANC_auto_recon/wiki/>
- [ ] **Bates 2026.** Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, Perlman E, Delgado KM, et al. (101 authors; last: Drugowitsch J, Wilson RI, Lee WA). Distributed control circuits across a brain-and-cord connectome. *Nature* 656(8129):957-970, 2026. [doi:10.1038/s41586-026-10735-w](https://doi.org/10.1038/s41586-026-10735-w)
  - A · article · open (PMC13518251) · folder `bates-2026`
  - For: A1, L1, L3, Q005, Q006, Q028
  - Data and code: <https://doi.org/10.7910/DVN/7WTH1N> (next entry); <https://github.com/htem/BANC-project> (code, CC BY 4.0)
- [ ] **BANC v888 data.** Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, et al. Publication version: Distributed control circuits across a brain-and-cord connectome. *Harvard Dataverse*, 2026. [doi:10.7910/dvn/7wth1n](https://doi.org/10.7910/DVN/7WTH1N)
  - A · dataset · open (CC BY 4.0, per the record) · folder `banc-v888-data`
  - For: A1, `backlog.md` (a second connectome)
- [ ] **Compiled connectome tables.** Dorkenwald S, Bates AS (instructors), with tools by Schlegel P and Jefferis GSXE. fly_connectome_data_tutorial. *GitHub*, with data in the Google bucket `gs://lee-lab_brain-and-nerve-cord-fly-connectome/compiled_data/`. [github.com/sjcabs/fly_connectome_data_tutorial](https://github.com/sjcabs/fly_connectome_data_tutorial)
  - A · dataset · open (code MIT; data CC-BY as set by each dataset's creators, per the page) · folder `compiled-connectome-tables`
  - For: A1, `backlog.md`
- [ ] **Nern 2025.** Nern A et al. Connectome-driven neural inventory of a complete visual system. *Nature* 641(8065):1225-1237, 2025. [doi:10.1038/s41586-025-08746-0](https://doi.org/10.1038/s41586-025-08746-0)
  - A · article · open (PMC12119369) · folder `nern-2025`
  - For: Q023, A3, A6, A7, B2, B5, E3, model
  - Data and code: neuPrint dataset `optic-lobe:v1.1`; <https://github.com/reiserlab/male-drosophila-visual-system-connectome-code> (GPL-3.0); cell type explorer <https://reiserlab.github.io/celltype-explorer-drosophila-male-cns/>
- [ ] **Zhao 2025.** Zhao A et al. Eye structure shapes neuron function in Drosophila motion vision. *Nature* 646(8083):135-142, 2025. [doi:10.1038/s41586-025-09276-5](https://doi.org/10.1038/s41586-025-09276-5)
  - A · article · open (PMC12488493) · folder `zhao-2025`
  - For: Q023, A7, `deviations.md` section 4, `crates/drosophila-core/src/sim/eye.rs`, E1, model
  - Data and code: <https://doi.org/10.25378/janelia.29111339.v1> (next entry); code <https://github.com/reiserlab/eyemap_T4>
- [ ] **Eye map micro-CT data.** Iyer N et al. uCT and confocal data for drosophila eyemap. *Janelia Research Campus (figshare)*, 2025. [doi:10.25378/janelia.29111339.v1](https://doi.org/10.25378/janelia.29111339.v1)
  - A · dataset · open (CC BY 4.0, per the record) · folder `zhao-2025` (under its `data/`, where it was put on 2026-11-16)
  - For: Q023, A7
- [ ] **Kind 2021.** Kind E et al. Synaptic targets of photoreceptors specialized to detect color and skylight polarization in Drosophila. *eLife* 10, 2021. [doi:10.7554/elife.71858](https://doi.org/10.7554/eLife.71858)
  - A · article · open (PMC8789284) · folder `kind-2021`
  - For: Q023, A6, E1 to E4, E3, findings 30, experiment library
- [ ] **Meinertzhagen 1991.** Meinertzhagen IA, O'Neil SD. Synaptic organization of columnar elements in the lamina of the wild type in Drosophila melanogaster. *Journal of Comparative Neurology* 305(2):232-263, 1991. [doi:10.1002/cne.903050206](https://doi.org/10.1002/cne.903050206)
  - A · article · unknown · folder `meinertzhagen-1991`
  - For: Q023, A6, Q023 (step 2), model
- [ ] **Codex.** FlyWire (Princeton Neuroscience Institute). Codex, the Connectome Data Explorer: download page. *codex.flywire.ai*. [codex.flywire.ai/api/download](https://codex.flywire.ai/api/download)
  - B · database · open after signing in (the page states no data licence; it refers to the FlyWire terms of service) · folder `codex`
  - For: A1, Q023
- [ ] **Matsliah 2024.** Matsliah A et al. Neuronal parts list and wiring diagram for a visual system. *Nature* 634(8032):166-180, 2024. [doi:10.1038/s41586-024-07981-1](https://doi.org/10.1038/s41586-024-07981-1)
  - B · article · open (PMC11446827) · folder `matsliah-2024`
  - For: A1, E1 to E4, E1, E3, model
- [ ] **Scheffer 2020.** Scheffer LK et al. A connectome and analysis of the adult Drosophila central brain. *eLife* 9, 2020. [doi:10.7554/elife.57443](https://doi.org/10.7554/eLife.57443)
  - B · article · open (PMC7546738) · folder `scheffer-2020`
  - For: A1, A5, B3
  - Data and code: <https://www.janelia.org/project-team/flyem/hemibrain> (v1.2 adjacency tables at `https://storage.cloud.google.com/hemibrain/v1.2/exported-traced-adjacencies-v1.2.tar.gz`; the page states CC-BY)
- [ ] **Takemura 2024.** Takemura Shin-ya et al. A Connectome of the Male Drosophila Ventral Nerve Cord. *eLife* (reviewed preprint), 2024. [doi:10.7554/elife.97769](https://doi.org/10.7554/eLife.97769)
  - B · preprint · open (eLife; also bioRxiv doi 10.1101/2023.06.05.543757) · folder `takemura-2024`
  - For: A1, A9, Q028, Q029 (H3)
  - Data and code: <https://www.janelia.org/project-team/flyem/manc-connectome> (flat files in the Google bucket `flyem-manc-exports`; neuPrint `manc:v1.2.1`; the page states CC-BY)
- [ ] **Phelps 2021.** Phelps JS et al. Reconstruction of motor control circuits in adult Drosophila using automated transmission electron microscopy. *Cell* 184(3):759-774.e18, 2021. [doi:10.1016/j.cell.2020.12.013](https://doi.org/10.1016/j.cell.2020.12.013)
  - B · article · open (PMC8312698) · folder `phelps-2021`
  - For: A9, Q028, Q030, experiment library
- [ ] **Matsliah 2026.** Matsliah A et al. Uncovering Sex Differences in the Drosophila Ventral Nerve Cord Through Connectome Alignment. *bioRxiv*, 2026. [doi:10.64898/2026.06.14.732053](https://doi.org/10.64898/2026.06.14.732053)
  - B · preprint · open (bioRxiv; PMC13307954) · folder `matsliah-2026`
  - For: A1, A5, A2, Q028

### 1.2. Neurotransmitter prediction and its correction

- [ ] **Eckstein 2024.** Eckstein N et al. Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. *Cell* 187(10):2574-2594.e23, 2024. [doi:10.1016/j.cell.2024.03.016](https://doi.org/10.1016/j.cell.2024.03.016)
  - A · article · open (PMC11106717) · folder `eckstein-2024`
  - For: A3, B5, Q012, Q014
  - Data and code: <https://doi.org/10.5281/zenodo.10593546> (CC BY 4.0: synapse-level predictions for FAFB-FlyWire, hemibrain and MANC; `supplemental_data_1.csv`, the ground truth by cell type with the literature source; `supplemental_data_7.csv`, predictions against known transmitters by cell type; the `synister` code)
- [ ] **Transmitter ground truth.** funkelab / flyconnectome (the page gives no author list). drosophila_neurotransmitters: neurotransmitter ground truth. *GitHub* (the address given in Berg et al.; it now resolves to `flyconnectome/drosophila_neurotransmitters`). [github.com/funkelab/drosophila_neurotransmitters](https://github.com/funkelab/drosophila_neurotransmitters)
  - A · dataset · open (CC-BY-4.0, per the page) · folder `transmitter-ground-truth`
  - For: A3, B5, plan phase 10
- [ ] **Lacin 2019.** Lacin H et al. Neurotransmitter identity is acquired in a lineage-restricted manner in the Drosophila CNS. *eLife* 8, 2019. [doi:10.7554/elife.43701](https://doi.org/10.7554/eLife.43701)
  - A · article · open (PMC6504232) · folder `lacin-2019`
  - For: A3, B5
- [ ] **Davis 2020.** Davis FP et al. A genetic, genomic, and computational resource for exploring neural circuit function. *eLife* 9, 2020. [doi:10.7554/elife.50901](https://doi.org/10.7554/eLife.50901)
  - A · article · open (PMC7034979) · folder `davis-2020`
  - For: A3, B5, B2, E1 to E4, E3, model
  - Data and code: <http://www.opticlobe.com> (named in the abstract; not opened)
- [ ] **Liu 2013.** Liu WW, Wilson RI. Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system. *PNAS* 110(25):10294-10299, 2013. [doi:10.1073/pnas.1220560110](https://doi.org/10.1073/pnas.1220560110)
  - A · article · open (PMC3690841) · folder `liu-2013`
  - For: B5, A3, Q012, B4
- [ ] **Pantazis 2008.** Pantazis A et al. Distinct roles for two histamine receptors (hclA and hclB) at the Drosophila photoreceptor synapse. *Journal of Neuroscience* 28(29):7250-7259, 2008. [doi:10.1523/jneurosci.1654-08.2008](https://doi.org/10.1523/JNEUROSCI.1654-08.2008)
  - A · article · open (PMC6670387) · folder `pantazis-2008`
  - For: A3, B5, Q023, A8, E1 to E4
- [ ] **Meissner 2019.** Meissner GW et al. Mapping Neurotransmitter Identity in the Whole-Mount Drosophila Brain Using Multiplex High-Throughput Fluorescence in Situ Hybridization. *Genetics* 211(2):473-482, 2019. [doi:10.1534/genetics.118.301749](https://doi.org/10.1534/genetics.118.301749)
  - B · article · open (PMC6366916) · folder `meissner-2019`
  - For: A3, B5
- [ ] **Wolff 2025.** Wolff T et al. Cell type-specific driver lines targeting the Drosophila central complex and their use to investigate neuropeptide expression and sleep regulation. *eLife* 14, 2025. [doi:10.7554/elife.104764](https://doi.org/10.7554/eLife.104764)
  - B · article · open (PMC12005719) · folder `wolff-2025`
  - For: B5, B6, A3, experiment library, D2, plan phase 10
- [ ] **Deng 2019.** Deng B et al. Chemoconnectomics: Mapping Chemical Transmission in Drosophila. *Neuron* 101(5):876-893.e4, 2019. [doi:10.1016/j.neuron.2019.01.045](https://doi.org/10.1016/j.neuron.2019.01.045)
  - B · article · unknown · folder `deng-2019`
  - For: B5, A3, B6, D2
- [ ] **Croset 2018.** Croset V, Treiber CD, Waddell S. Cellular diversity in the Drosophila midbrain revealed by single-cell transcriptomics. *eLife* 7, 2018. [doi:10.7554/elife.34550](https://doi.org/10.7554/eLife.34550)
  - B · article · open (PMC5927767) · folder `croset-2018`
  - For: A3, B5, B6
- [ ] **Nässel 2018.** Nässel DR. Substrates for Neuronal Cotransmission With Neuropeptides and Small Molecule Neurotransmitters in Drosophila. *Frontiers in Cellular Neuroscience* 12:83, 2018. [doi:10.3389/fncel.2018.00083](https://doi.org/10.3389/fncel.2018.00083)
  - B · review · open (PMC5885757) · folder `nassel-2018`
  - For: B5, B6, A3
- [ ] **Yu 2025.** Yu SC et al. New Synapse Detection in the Whole-Brain Connectome of Drosophila. *bioRxiv*, 2025. [doi:10.1101/2025.07.11.664377](https://doi.org/10.1101/2025.07.11.664377)
  - B · preprint · open (bioRxiv) · folder `yu-2025`
  - For: A1, Q005, Q006, E1 to E4

### 1.3. Synapse counts, physiological strength, error and variability

- [ ] **Liu 2022.** Liu TX et al. Connectomic features underlying diverse synaptic connection strengths and subcellular computation. *Current Biology* 32(3):559-569.e5, 2022. [doi:10.1016/j.cub.2021.11.056](https://doi.org/10.1016/j.cub.2021.11.056)
  - A · article · open (PMC8825683) · folder `liu-2022`
  - For: B3, B4, model
- [ ] **Currier 2025.** Currier TA, Clandinin TR. Infrequent strong connections constrain connectomic predictions of neuronal function. *Cell* 188(16):4366-4381.e14, 2025. [doi:10.1016/j.cell.2025.05.007](https://doi.org/10.1016/j.cell.2025.05.007)
  - A · article · unknown · folder `currier-2025`
  - For: B4, L4, experiment library, E3
- [ ] **Scheffer 2025.** Scheffer LK. Synapse Detection Efficiency in EM Drosophila Connectomics. *bioRxiv*, 2025. [doi:10.1101/2025.10.16.682869](https://doi.org/10.1101/2025.10.16.682869)
  - A · preprint · open (bioRxiv) · folder `scheffer-2025`
  - For: B4, A1
- [ ] **Kazama 2008.** Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. *Neuron* 58(3):401-413, 2008. [doi:10.1016/j.neuron.2008.02.030](https://doi.org/10.1016/j.neuron.2008.02.030)
  - A · article · open (PMC2429849) · folder `kazama-2008`
  - For: B4, B6, B7
- [ ] **Gouwens 2009.** Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. *Journal of Neuroscience* 29(19):6239-6249, 2009. [doi:10.1523/jneurosci.0764-09.2009](https://doi.org/10.1523/JNEUROSCI.0764-09.2009)
  - A · article · open (PMC2709801) · folder `gouwens-2009`
  - For: B1, B3, Q030, B4, model
  - Data and code: https://modeldb.science/118662 (the NEURON model, ModelDB accession 118662; page seen in a search result, not opened)
- [ ] **Turner 2021.** Turner MH, Mann K, Clandinin TR. The connectome predicts resting-state functional connectivity across the Drosophila brain. *Current Biology* 31(11):2386-2394.e3, 2021. [doi:10.1016/j.cub.2021.03.004](https://doi.org/10.1016/j.cub.2021.03.004)
  - A · article · open (PMC8519013) · folder `turner-2021`
  - For: B8, Q016, L4, model
- [ ] **Lappalainen 2024.** Lappalainen JK et al. Connectome-constrained networks predict neural activity across the fly visual system. *Nature* 634(8036):1132-1140, 2024. [doi:10.1038/s41586-024-07939-3](https://doi.org/10.1038/s41586-024-07939-3)
  - A · article · open (PMC11525180) · folder `lappalainen-2024`
  - For: B1, B2, B4, model, E1, E3, E5, Q009, Q023, E1 to E4, L3, L4
  - Data and code: https://github.com/TuragaLab/flyvis
- [ ] **Schlegel 2021.** Schlegel P et al. Information flow, cell types and stereotypy in a full olfactory connectome. *eLife* 10, 2021. [doi:10.7554/elife.66018](https://doi.org/10.7554/eLife.66018)
  - A · article · open (PMC8298098) · folder `schlegel-2021`
  - For: A1, Q006, E (smell), Q012, A5, A4
- [ ] **Tobin 2017.** Tobin WF, Wilson RI, Lee WA. Wiring variations that enable and constrain neural computation in a sensory microcircuit. *eLife* 6, 2017. [doi:10.7554/elife.24838](https://doi.org/10.7554/eLife.24838)
  - B · article · open (PMC5440167) · folder `tobin-2017`
  - For: A1, B4, Q005, Q006
- [ ] **Barnes 2022.** Barnes CL, Bonnéry D, Cardona A. Synaptic counts approximate synaptic contact area in Drosophila. *PLoS ONE* 17(4):e0266064, 2022. [doi:10.1371/journal.pone.0266064](https://doi.org/10.1371/journal.pone.0266064)
  - B · article · open (PMC8979427) · folder `barnes-2022`
  - For: B4
- [ ] **Franconville 2018.** Franconville R, Beron C, Jayaraman V. Building a functional connectome of the Drosophila central complex. *eLife* 7, 2018. [doi:10.7554/elife.37017](https://doi.org/10.7554/eLife.37017)
  - B · article · open (PMC6150698) · folder `franconville-2018`
  - For: B5, experiment library, A3, L4
  - Data and code: https://romainfr.github.io/CX-Functional-Website/
- [ ] **Buhmann 2021.** Buhmann J et al. Automatic detection of synaptic partners in a whole-brain Drosophila electron microscopy data set. *Nature Methods* 18(7):771-774, 2021. [doi:10.1038/s41592-021-01183-7](https://doi.org/10.1038/s41592-021-01183-7)
  - B · article · open (PMC7611460) · folder `buhmann-2021`
  - For: B4, A1
- [ ] **Takemura 2015.** Takemura SY et al. Synaptic circuits and their variations within different columns in the visual system of Drosophila. *PNAS* 112(44):13711-13716, 2015. [doi:10.1073/pnas.1509820112](https://doi.org/10.1073/pnas.1509820112)
  - B · article · open (PMC4640747) · folder `takemura-2015`
  - For: A1, Q005, Q006, Q023 (step 2), model
- [ ] **Cornean 2024.** Cornean J et al. Heterogeneity of synaptic connectivity in the fly visual system. *Nature Communications* 15(1):1570, 2024. [doi:10.1038/s41467-024-45971-z](https://doi.org/10.1038/s41467-024-45971-z)
  - B · article · open (PMC10882054) · folder `cornean-2024`
  - For: A1, B1
- [ ] **Pleijzier 2026.** Pleijzier MW et al. Structured Connectivity Across Multiple Drosophila Mushroom Bodies. *bioRxiv*, 2026. [doi:10.64898/2026.09.06.749654](https://doi.org/10.64898/2026.09.06.749654)
  - B · preprint · open (bioRxiv) · folder `pleijzier-2026`
  - For: A1, D (learning)
- [ ] **Moreno-Sanchez 2024.** Moreno-Sanchez A et al. Morphology and synapse topography optimize linear encoding of synapse numbers in Drosophila looming responsive descending neurons. *bioRxiv*, 2024. [doi:10.1101/2024.04.24.591016](https://doi.org/10.1101/2024.04.24.591016)
  - B · preprint · open (bioRxiv; PMC11071487) · folder `moreno-sanchez-2024`
  - For: B3, B4, Q008, Q018, Q015

### 1.4. Matching cell types across datasets, names, and driver lines

- [ ] **Stürner 2025.** Stürner T et al. Comparative connectomics of Drosophila descending and ascending neurons. *Nature* 643(8070):158-172, 2025. [doi:10.1038/s41586-025-08925-z](https://doi.org/10.1038/s41586-025-08925-z)
  - A · article · open (PMC12222017) · folder `sturner-2025`
  - For: A5, Q001, Q013, Q019
  - Data and code: <https://github.com/flyconnectome/2023neckconnective> (15 tab-separated supplemental files: DNs and ANs of FAFB, FANC and MANC, the identification of DNs against driver-line images, MANC to FANC matching, dimorphic DNs and ANs; no licence stated)
- [ ] **Sapkal 2024, Supplementary Table 3.** Sapkal N, Mancini N, Kumar DS, et al. Supplementary Table 3 of "Neural circuit mechanisms underlying context-specific halting in Drosophila": connectome identities (FlyWire, FANC and MANC IDs, cell types, names). *Nature* (supplement), 2024. [pmc.ncbi.nlm.nih.gov/articles/PMC11446846/](https://pmc.ncbi.nlm.nih.gov/articles/PMC11446846/)
  - A · dataset · open (PMC11446846; the file is listed there as `41586_2024_7854_MOESM4_ESM.xlsx`, 25 KB) · folder `sapkal-2024-supplementary-table-3`
  - For: Q019, Q001, A5
  - Data and code: <https://doi.org/10.17617/3.OIX8RZ> (the article's figure data, Edmond, CC0); <https://github.com/bidaye-lab/Sapkal_et_al_2024> (code; not opened)
- [ ] **Lesser 2026.** Lesser E, Moussa AJ, Tuthill JC. Peripheral anatomy and central connectivity of proprioceptive sensory neurons in the Drosophila wing. *eLife* 14, 2026. [doi:10.7554/elife.107867](https://doi.org/10.7554/eLife.107867)
  - A · article · open (PMC12975126) · folder `lesser-2026`
  - For: A4, E, body, E9, model
- [ ] **Namiki 2018.** Namiki S et al. The functional organization of descending sensory-motor pathways in Drosophila. *eLife* 7, 2018. [doi:10.7554/elife.34272](https://doi.org/10.7554/eLife.34272)
  - B · article · open (PMC6019073) · folder `namiki-2018`
  - For: A5, Q013, Q019, Q024, F4 to F8, experiment library, harness
- [ ] **Sterne 2021.** Sterne GR et al. Classification and genetic targeting of cell types in the primary taste and premotor center of the adult Drosophila brain. *eLife* 10, 2021. [doi:10.7554/elife.71679](https://doi.org/10.7554/eLife.71679)
  - B · article · open (PMC8445619) · folder `sterne-2021`
  - For: Q001, Q019, A5, L3, experiment library
- [ ] **Meissner 2025.** Meissner GW et al. A split-GAL4 driver line resource for Drosophila neuron types. *eLife* 13, 2025. [doi:10.7554/elife.98405](https://doi.org/10.7554/eLife.98405)
  - B · article · open (PMC11759409) · folder `meissner-2025`
  - For: A5, Q001, experiment library
  - Data and code: <https://splitgal4.janelia.org/cgi-bin/splitgal4.cgi> (the address as given in Zhao et al. 2025; not opened)
- [ ] **Clements 2024.** Clements J et al. NeuronBridge: an intuitive web application for neuronal morphology search across large data sets. *BMC Bioinformatics* 25(1):114, 2024. [doi:10.1186/s12859-024-05732-7](https://doi.org/10.1186/s12859-024-05732-7)
  - B · article · open (PMC10943809) · folder `clements-2024`
  - For: Q001, A5
- [ ] **Court 2023.** Court R et al. Virtual Fly Brain-An interactive atlas of the Drosophila nervous system. *Frontiers in Physiology* 14:1076533, 2023. [doi:10.3389/fphys.2023.1076533](https://doi.org/10.3389/fphys.2023.1076533)
  - B · article · open (PMC9908962) · folder `court-2023`
  - For: A5, Q001, Q019

### 1.5. Gap junctions and electrical synapses

- [ ] **Ammer 2022.** Ammer G et al. Anatomical distribution and functional roles of electrical synapses in Drosophila. *Current Biology* 32(9):2022-2036.e4, 2022. [doi:10.1016/j.cub.2022.03.040](https://doi.org/10.1016/j.cub.2022.03.040)
  - A · article · unknown · folder `ammer-2022`
  - For: B6, E1 to E4, experiment library, A8, A3
- [ ] **Hürkey 2023.** Hürkey S et al. Gap junctions desynchronize a neural circuit to stabilize insect flight. *Nature* 618(7963):118-125, 2023. [doi:10.1038/s41586-023-06099-0](https://doi.org/10.1038/s41586-023-06099-0)
  - A · article · open (PMC10232364) · folder `hurkey-2023`
  - For: B6, Q024, F (flight), model, C5, Q015, F7, model (what the graph lacks at the power motor neurons)
  - Data and code: code https://doi.org/10.5281/zenodo.7740678 (five-motoneuron model, recorded spike trains; CC BY-NC 4.0, page opened); other figure data https://doi.org/10.5281/zenodo.7737730 (not opened)
- [ ] **Yaksi 2010.** Yaksi E, Wilson RI. Electrical coupling between olfactory glomeruli. *Neuron* 67(6):1034-1047, 2010. [doi:10.1016/j.neuron.2010.08.041](https://doi.org/10.1016/j.neuron.2010.08.041)
  - A · article · open (PMC2954501) · folder `yaksi-2010`
  - For: B6, `references.md` (smell), Q012, C2, B7
- [ ] **Phelan 2008.** Phelan P et al. Molecular mechanism of rectification at identified electrical synapses in the Drosophila giant fiber system. *Current Biology* 18(24):1955-1960, 2008. [doi:10.1016/j.cub.2008.10.067](https://doi.org/10.1016/j.cub.2008.10.067)
  - B · article · open (PMC2663713) · folder `phelan-2008`
  - For: B6, Q018, Q008, B4, Q030
- [ ] **Kennedy 2018.** Kennedy T, Broadie K. Newly Identified Electrically Coupled Neurons Support Development of the Drosophila Giant Fiber Model Circuit. *eNeuro* 5(6), 2018. [doi:10.1523/eneuro.0346-18.2018](https://doi.org/10.1523/ENEURO.0346-18.2018)
  - B · article · open (PMC6325540) · folder `kennedy-2018`
  - For: B6, Q018, references.md (unchecked list), model
- [ ] **Pézier 2016.** Pézier AP et al. Shaking B Mediates Synaptic Coupling between Auditory Sensory Neurons and the Giant Fiber of Drosophila melanogaster. *PLoS ONE* 11(4):e0152211, 2016. [doi:10.1371/journal.pone.0152211](https://doi.org/10.1371/journal.pone.0152211)
  - B · article · open (PMC4833477) · folder `pezier-2016`
  - For: B6, Q007, Q018
- [ ] **Pokusaeva 2024.** Pokusaeva VO et al. Bilateral interactions of optic-flow sensitive neurons coordinate course control in flies. *Nature Communications* 15(1):8830, 2024. [doi:10.1038/s41467-024-53173-w](https://doi.org/10.1038/s41467-024-53173-w)
  - B · article · open (PMC11470938) · folder `pokusaeva-2024`
  - For: B6, Q006, Q009
- [ ] **Frighetto 2026.** Frighetto G, Dombrovski M, Palacios Castillo LM, Meera P, Mirshahidi PS, Sanfilippo P, Vaccari A, et al. (13 authors; last: Kurmangaliyev YZ, Zipursky SL, Frye MA). Electrical synapses mediate visual orientation behavior. *Current Biology*, 2026. [doi:10.1016/j.cub.2026.09.060](https://doi.org/10.1016/j.cub.2026.09.060)
  - B · article · open (PMC13753596) · folder `frighetto-2026`
  - For: B6, experiment library

### 1.6. Transcriptomes for receptors and channels

- [ ] **Cachero 2026.** Cachero S et al. A global molecular code for birth order and neuronal identity in Drosophila. *Nature* 657(8130):202-212, 2026. [doi:10.1038/s41586-026-10797-w](https://doi.org/10.1038/s41586-026-10797-w)
  - B · article · open (PMC13538039) · folder `cachero-2026`
  - For: B1, B5, A3, plan phase 10
- [ ] **Allen 2026.** Allen AM et al. A high-resolution atlas of the brain predicts lineage and birth order underlying neuronal identity. *Cell Genomics* 6(3):101103, 2026. [doi:10.1016/j.xgen.2025.101103](https://doi.org/10.1016/j.xgen.2025.101103)
  - B · article · open (PMC7618732) · folder `allen-2026`
  - For: B1, B5, A3
- [ ] **Allen 2020.** Allen AM et al. A single-cell transcriptomic atlas of the adult Drosophila ventral nerve cord. *eLife* 9, 2020. [doi:10.7554/elife.54074](https://doi.org/10.7554/eLife.54074)
  - B · article · open (PMC7173974) · folder `allen-2020`
  - For: A3, B5, B1, Q028
- [ ] **Li 2022.** Li H et al. Fly Cell Atlas: A single-nucleus transcriptomic atlas of the adult fruit fly. *Science* 375(6584):eabk2432, 2022. [doi:10.1126/science.abk2432](https://doi.org/10.1126/science.abk2432)
  - B · article · open (PMC8944923) · folder `li-2022`
  - For: A4, B5, body
  - Data and code: <https://flycellatlas.org> (named in the article, per a web search; not opened; no licence found)
- [ ] **Özel 2021.** Özel MN et al. Neuronal diversity and convergence in a visual system developmental atlas. *Nature* 589(7840):88-95, 2021. [doi:10.1038/s41586-020-2879-3](https://doi.org/10.1038/s41586-020-2879-3)
  - B · article · open (PMC7790857) · folder `ozel-2021`
  - For: B2, B5, A3
- [ ] **Kondo 2020.** Kondo S et al. Neurochemical Organization of the Drosophila Brain Visualized by Endogenously Tagged Neurotransmitter Receptors. *Cell Reports* 30(1):284-297.e5, 2020. [doi:10.1016/j.celrep.2019.12.018](https://doi.org/10.1016/j.celrep.2019.12.018)
  - B · article · unknown · folder `kondo-2020`
  - For: B5, B6
- [ ] **Sanfilippo 2024.** Sanfilippo P, Kim AJ, Bhukel A, Yoo J, Mirshahidi PS, Pandey V, Bevir H, Yuen A, et al. (14 authors; last: Wohlschlegel JA, Aso Y, Zipursky SL). Mapping of multiple neurotransmitter receptor subtypes and distinct protein complexes to the connectome. *Neuron* 112(6):942-958.e13, 2024. [doi:10.1016/j.neuron.2023.12.014](https://doi.org/10.1016/j.neuron.2023.12.014)
  - B · article · open (PMC10957333) · folder `sanfilippo-2024`
  - For: B3, B5
- [ ] **Fendl 2020.** Fendl S, Vieira RM, Borst A. Conditional protein tagging methods reveal highly specific subcellular distribution of ion channels in motion-sensing neurons. *eLife* 9, 2020. [doi:10.7554/elife.62953](https://doi.org/10.7554/eLife.62953)
  - B · article · open (PMC7655108) · folder `fendl-2020`
  - For: B2, B3, B5
- [ ] **Davie 2018.** Davie K et al. A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain. *Cell* 174(4):982-998.e20, 2018. [doi:10.1016/j.cell.2018.05.057](https://doi.org/10.1016/j.cell.2018.05.057)
  - C · article · open (PMC6086935) · folder `davie-2018`
  - For: A3, B5

### 1.7. Software and data tools

- [ ] **navis.** Schlegel P, Barnes C, Loesche F, Champion A, dokato, Jagannathan S (the first six creators of the record). navis-org/navis (neuron analysis and visualisation in Python). *Zenodo*, versioned (1.12.0 at the time of the record seen). [doi:10.5281/zenodo.4699382](https://doi.org/10.5281/zenodo.4699382)
  - B · code · open (GPL-3.0, per the record) · folder `navis`
  - For: Q001, Q005, Q006, `tools/`
- [ ] **flyconnectome tools index.** flyconnectome. Tools: an overview of the group's Python and R packages. *GitHub*. [github.com/flyconnectome/tools](https://github.com/flyconnectome/tools)
  - B · page · open · folder `flyconnectome-tools-index`
  - For: A1, `tools/`
- [ ] **cocoa.** flyconnectome. cocoa: comparative connectomics in Python (matching, connectivity, co-clustering and cell typing across FlyWire, hemibrain, MANC and male CNS). *GitHub*. [github.com/flyconnectome/cocoa](https://github.com/flyconnectome/cocoa)
  - B · code · open (licence not seen) · folder `cocoa`
  - For: Q005, Q006, A1
- [ ] **Bates 2020.** Bates AS et al. The natverse, a versatile toolbox for combining and analysing neuroanatomical data. *eLife* 9, 2020. [doi:10.7554/elife.53350](https://doi.org/10.7554/eLife.53350)
  - B · article · open (PMC7242028) · folder `bates-2020`
  - For: A1, Q005, Q006
  - Data and code: <https://natverse.org/coconatfly/>
- [ ] **Plaza 2022.** Plaza SM et al. neuPrint: An open access tool for EM connectomics. *Frontiers in Neuroinformatics* 16:896292, 2022. [doi:10.3389/fninf.2022.896292](https://doi.org/10.3389/fninf.2022.896292)
  - B · article · open (PMC9350508) · folder `plaza-2022`
  - For: `graph-file-format.md`, `tools/verify/`
  - Data and code: <https://github.com/connectome-neuprint/neuprint-python>
- [ ] **Dorkenwald 2025.** Dorkenwald S et al. CAVE: Connectome Annotation Versioning Engine. *Nature Methods* 22(5):1112-1120, 2025. [doi:10.1038/s41592-024-02426-z](https://doi.org/10.1038/s41592-024-02426-z)
  - C · article · open (PMC12074985) · folder `dorkenwald-2025`
  - For: Q019, A1

## 2. Whole-brain models, the resting brain, and validation

### Whole-brain and whole-nervous-system models built on the adult fly connectomes

- [ ] **Minnick 2026.** Minnick JR et al. Sensorimotor behaviour from an untrained brain-and-nerve-cord connectome. *arXiv*, 2026. [arxiv.org/abs/2610.33881](https://arxiv.org/abs/2610.33881)
  - A · preprint · open (arXiv; PMC13738919) · folder `minnick-2026`
  - For: Q014, Q016, Q028, C1, H1, L5, model, experiment library
- [ ] **Li 2026.** Li Q et al. Connectome-constrained modeling identifies neurons and synapses that sustain spontaneous activity in Drosophila. *bioRxiv*, 2026. [doi:10.64898/2026.08.21.745055](https://doi.org/10.64898/2026.08.21.745055)
  - A · preprint · open (bioRxiv) · folder `li-2026`
  - For: Q016, Q014, B8, C4, model, C1, B7
- [ ] **An 2026.** Donggyu An. How sparse can a fly-brain model be? Connection strength, wiring placement, network state and task jointly determine function-preserving compression of the Drosophila connectome. *bioRxiv*, 2026. [consensus.app/papers/details/w:59f4e77f-2693-4688-bc8d-8f8158683627/?utm_source=claude_desktop](https://consensus.app/papers/details/w:59f4e77f-2693-4688-bc8d-8f8158683627/?utm_source=claude_desktop)
  - A · preprint · open (bioRxiv) · folder `an-2026`
  - For: Q016, Q014, L3, C3, model, experiment library
- [ ] **Pugliese 2026.** Pugliese SM et al. Connectome simulations identify a central pattern generator for fly walking. *Nature*, 2026. [doi:10.1038/s41586-026-11195-y](https://doi.org/10.1038/s41586-026-11195-y)
  - A · article · unknown · folder `pugliese-2026`
  - For: Q028, G1, H1, D1, model, experiment library, B2, Q011
  - Data and code: preprint with the same content, open: https://doi.org/10.1101/2025.09.12.675944 (PMC13142387)
- [ ] **Liessem 2026.** Liessem S, Dahlhoff S, Iqbal FM, Palacios-Muñoz A, Cascino-Milani F, Volk H, Erginkaya M, Diniz AM, Gorostiza EA, Büschges A, et al. Control of walking direction by descending and dopaminergic neurons in Drosophila. *Curr Biol*, 2026. [doi:10.1016/j.cub.2026.06.045](https://doi.org/10.1016/j.cub.2026.06.045)
  - A · article · unknown · folder `liessem-2026`
  - For: Q016, Q010, D1, D4, experiment library, Q007, Q030
- [ ] **Pospisil 2024.** Pospisil DA, Aragon MJ, Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Costa M, Eichler K, et al. The fly connectome reveals a path to the effectome. *Nature*, 2024. [doi:10.1038/s41586-024-07982-0](https://doi.org/10.1038/s41586-024-07982-0)
  - A · article · open (PMC11446844) · folder `pospisil-2024`
  - For: Q014, B7, L3, model
- [ ] **Xi 2025.** Wenjie Xi et al. Whole-brain connectomics of Drosophila reveals a robust, distributed architecture for the suppression of feeding during escape. *bioRxiv*, 2025. [consensus.app/papers/details/w:252bbb83-0462-4a0f-9a53-9dc4ca168aaa/?utm_source=claude_desktop](https://consensus.app/papers/details/w:252bbb83-0462-4a0f-9a53-9dc4ca168aaa/?utm_source=claude_desktop)
  - A · preprint · open (bioRxiv) · folder `xi-2025`
  - For: Q027, Q018, F9, experiment library
- [ ] **Ozdil 2026.** Özdil PG et al. Centralized brain networks controlling antennal grooming coordination. *Nat Commun*, 2026. [doi:10.1038/s41467-026-72152-x](https://doi.org/10.1038/s41467-026-72152-x)
  - A · article · open (PMC13314972) · folder `ozdil-2026`
  - For: Q007, E7, experiment library, F8, G5, model, findings 5, findings 33
  - Data and code: code <https://github.com/NeLy-EPFL/antennal-grooming>; data at Harvard Dataverse, doi:10.7910/DVN/N8ITTG (named in the repository's README; the repository page was opened)
- [ ] **Shiu model code.** philshiu (GitHub account; the code of Shiu et al. 2024). Drosophila_brain_model: activate and silence neurons in a computational model based on the fruit fly connectome (the notebook figures.ipynb holds the calculations; the raw output, several GB, is in an online archive the README links). *GitHub repository*. [github.com/philshiu/Drosophila_brain_model](https://github.com/philshiu/Drosophila_brain_model)
  - A · code · open (GitHub) · folder `shiu-model-code`
  - For: Q018, L3, B4
- [ ] **Wang-Chen 2024.** Wang-Chen S et al. NeuroMechFly v2: simulating embodied sensorimotor control in adult Drosophila. *Nat Methods*, 2024. [doi:10.1038/s41592-024-02497-y](https://doi.org/10.1038/s41592-024-02497-y)
  - A · article · unknown · folder `wang-chen-2024`
  - For: body, K1, model, E1, E3, G5, H9, E4, Q002
  - Data and code: code https://github.com/NeLy-EPFL/flygym ; data https://doi.org/10.7910/DVN/3MCEYR ; code snapshot https://doi.org/10.5281/zenodo.12973000
- [ ] **flyvis.** TuragaLab. flyvis: a connectome-constrained deep mechanistic network model of the fruit fly visual system in PyTorch, with pretrained models. *GitHub repository and PyPI package (flyvis 1.2.0)*. [github.com/TuragaLab/flyvis](https://github.com/TuragaLab/flyvis)
  - B · code · open (GitHub) · folder `flyvis`
  - For: E1, E3, Q009, Q023, model
- [ ] **Higuchi 2022.** Kaoruko Higuchi et al. High performance, large-scale multi-compartment Hodgkin-Huxley simulation of Drosophila’s whole-brain neural circuit model. *bioRxiv*, 2022. [consensus.app/papers/details/w:874245ba-e6fe-43fb-ad69-a5b104c304c5/?utm_source=claude_desktop](https://consensus.app/papers/details/w:874245ba-e6fe-43fb-ad69-a5b104c304c5/?utm_source=claude_desktop)
  - B · preprint · open (bioRxiv) · folder `higuchi-2022`
  - For: Q016, B1, B3
- [ ] **FPGAFly 2026.** Authors not given by the tool (University of Tokyo). FPGAFly: A 166.7k-Neuron Fruit-Fly Connectome on One FPGA via Deferred Spike Expansion and Shared-Codeword States. *arXiv*, 2026. [arxiv.org/abs/2610.38118](https://arxiv.org/abs/2610.38118)
  - B · preprint · open (arXiv) · folder `fpgafly-2026`
  - For: Q014, C1, L3
- [ ] **Asis 2026.** Asis DF. Specific, cumulative and reversible odour learning in a whole-brain connectome model of Drosophila. *arXiv*, 2026. [doi:10.48550/arxiv.2611.09930](https://doi.org/10.48550/arxiv.2611.09930)
  - B · preprint · open (arXiv) · folder `asis-2026`
  - For: D3, plan phase 9, model
  - Data and code: code https://github.com/AllMites/neuroplasticfly ; archive https://doi.org/10.5281/zenodo.23017031 (address from the arXiv page as summarised; not opened)
- [ ] **Eon fly-brain.** Eon Systems PBC. fly-brain: the Shiu et al. model in Brian2, Brian2CUDA, PyTorch, NEST GPU and Brian2GeNN, with scripts that compare each backend to Brian2 (active-neuron overlap, per-neuron rate correlation, spike-count ratios). *GitHub repository*. [github.com/eonsystemspbc/fly-brain](https://github.com/eonsystemspbc/fly-brain)
  - B · code · open (GitHub) · folder `eon-fly-brain`
  - For: L3, Q018, B11
- [ ] **Kakaria 2017.** Kakaria KS, de Bivort BL. Ring Attractor Dynamics Emerge from a Spiking Model of the Entire Protocerebral Bridge. *Front Behav Neurosci*, 2017. [doi:10.3389/fnbeh.2017.00008](https://doi.org/10.3389/fnbeh.2017.00008)
  - B · article · open (PMC5306390) · folder `kakaria-2017`
  - For: B1, B4, Q030, model

### How such models are validated, and what a connectome does not fix

- [ ] **Brunton 2026.** Brunton BW et al. The digital sphinx: Can a worm brain control a fly body?. *bioRxiv*, 2026. [doi:10.64898/2026.03.20.713233](https://doi.org/10.64898/2026.03.20.713233)
  - A · preprint · open (bioRxiv; PMC13041780) · folder `brunton-2026`
  - For: L4, L5, model, plan rule on engineered behaviour
- [ ] **Beiran 2025.** Beiran M, Litwin-Kumar A. Prediction of neural activity in connectome-constrained recurrent networks. *Nat Neurosci*, 2025. [doi:10.1038/s41593-025-02080-4](https://doi.org/10.1038/s41593-025-02080-4)
  - A · article · open (PMC12648571) · folder `beiran-2025`
  - For: L4, B1, Q016, model
- [ ] **Cande 2018.** Cande J et al. Optogenetic dissection of descending behavioral control in [Drosophila]. *Elife*, 2018. [doi:10.7554/elife.34275](https://doi.org/10.7554/eLife.34275)
  - A · article · open (PMC6031430) · folder `cande-2018`
  - For: F1, F8, Q008, Q013, experiment library, L3, harness
  - Data and code: <https://doi.org/10.5061/dryad.fr89c0c> (search result: "Data from: Optogenetic dissection of descending behavioral control in Drosophila", CC0; the one file shown is `opto_movies.zip`, 2.21 GB of videos around each activation; not opened)
- [ ] **Robie 2017.** Robie AA, Hirokawa J, Edwards AW, Umayam LA, Lee A, Phillips ML, Card GM, Korff W, Rubin GM, Simpson JH, et al. Mapping the Neural Substrates of Behavior. *Cell*, 2017. [doi:10.1016/j.cell.2017.06.032](https://doi.org/10.1016/j.cell.2017.06.032)
  - A · article · unknown · folder `robie-2017`
  - For: experiment library, L4, L3
  - Data and code: see the next entry
- [ ] **Ceballos 2026.** Ceballos C et al. The Drosophila connectome reveals axo-axonic synapses on descending neurons. *iScience*, 2026. [doi:10.1016/j.isci.2026.115624](https://doi.org/10.1016/j.isci.2026.115624)
  - B · article · open (PMC13126034) · folder `ceballos-2026`
  - For: B3, Q018, experiment library
- [ ] **Real wiring 2026.** Authors not given by the tool (University of Virginia). When Does the Real Wiring Win? Testing connectome structure-function claims against unmeasured physiology. *arXiv*, 2026. [arxiv.org/abs/2611.14508](https://arxiv.org/abs/2611.14508)
  - B · preprint · open (arXiv) · folder `real-wiring-2026`
  - For: L5
- [ ] **Reconstruction differences 2026.** Authors not given by the tool (Wroclaw University of Science and Technology; Comilla University). Reconstruction differences rival individual differences in the fly compass connectome and break trained circuit models. *arXiv*, 2026. [arxiv.org/abs/2610.29205](https://arxiv.org/abs/2610.29205)
  - B · preprint · open (arXiv) · folder `reconstruction-differences-2026`
  - For: A1, L1
- [ ] **Randi 2023.** Randi F et al. Neural signal propagation atlas of Caenorhabditis elegans. *Nature*, 2023. [doi:10.1038/s41586-023-06683-4](https://doi.org/10.1038/s41586-023-06683-4)
  - B · article · open (PMC10632145) · folder `randi-2023`
  - For: B6, L4
- [ ] **Lin 2024.** Lin A, Yang R, Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Costa M, Eichler K, et al. Network statistics of the whole-brain connectome of Drosophila. *Nature*, 2024. [doi:10.1038/s41586-024-07968-y](https://doi.org/10.1038/s41586-024-07968-y)
  - B · article · open (PMC11446825) · folder `lin-2024`
  - For: Q014, B7, A3
  - Data and code: https://codex.flywire.ai
- [ ] **Schuecker 2017.** Schuecker J et al. Fundamental Activity Constraints Lead to Specific Interpretations of the Connectome. *PLoS Comput Biol*, 2017. [doi:10.1371/journal.pcbi.1005179](https://doi.org/10.1371/journal.pcbi.1005179)
  - B · article · open (PMC5287462) · folder `schuecker-2017`
  - For: Q014, Q016, C2
- [ ] **Scheffer 2021.** Scheffer LK, Meinertzhagen IA. A connectome is not enough - what is still needed to understand the brain of Drosophila?. *J Exp Biol*, 2021. [doi:10.1242/jeb.242740](https://doi.org/10.1242/jeb.242740)
  - B · review · unknown · folder `scheffer-2021`
  - For: B1, B5, B6, A8

### Signs, transmitters, and signalling the synapse graph leaves out

- [ ] **Chou 2010.** Chou YH et al. Diversity and wiring variability of olfactory local interneurons in the Drosophila antennal lobe. *Nat Neurosci*, 2010. [doi:10.1038/nn.2489](https://doi.org/10.1038/nn.2489)
  - A · article · open (PMC2847188) · folder `chou-2010`
  - For: Q012, A1, A3
- [ ] **Barth-Maron 2023.** Barth-Maron A, D'Alessandro I, Wilson RI. Interactions between specialized gain control mechanisms in olfactory processing. *Curr Biol*, 2023. [doi:10.1016/j.cub.2023.10.041](https://doi.org/10.1016/j.cub.2023.10.041)
  - A · article · unknown · folder `barth-maron-2023`
  - For: Q012, B7, C5, B2, model
- [ ] **Schenk 2023.** Schenk JE, Gaudry Q. Nonspiking Interneurons in the Drosophila Antennal Lobe Exhibit Spatially Restricted Activity. *eNeuro*, 2023. [doi:10.1523/eneuro.0109-22.2022](https://doi.org/10.1523/ENEURO.0109-22.2022)
  - A · article · open (PMC9884108) · folder `schenk-2023`
  - For: B2, Q012, B3
- [ ] **Kazama 2009.** Kazama H, Wilson RI. Origins of correlated activity in an olfactory circuit. *Nat Neurosci*, 2009. [doi:10.1038/nn.2376](https://doi.org/10.1038/nn.2376)
  - A · article · open (PMC2751859) · folder `kazama-2009`
  - For: Q015, B9, L2, Q016, B8, C4
- [ ] **Ravenscroft 2020.** Ravenscroft TA et al. Drosophila Voltage-Gated Sodium Channels Are Only Expressed in Active Neurons and Are Localized to Distal Axonal Initial Segment-like Domains. *J Neurosci*, 2020. [doi:10.1523/jneurosci.0142-20.2020](https://doi.org/10.1523/JNEUROSCI.0142-20.2020)
  - B · article · open (PMC7574647) · folder `ravenscroft-2020`
  - For: B2, B3

### The resting and behaving brain: brain-wide recordings

- [ ] **Mann 2017.** Mann K, Gallen CL, Clandinin TR. Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila. *Curr Biol*, 2017. [doi:10.1016/j.cub.2017.06.076](https://doi.org/10.1016/j.cub.2017.06.076)
  - A · article · open (PMC5967399) · folder `mann-2017`
  - For: Q016, C4
- [ ] **Aimon 2023.** Aimon S et al. Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Elife*, 2023. [doi:10.7554/elife.85202](https://doi.org/10.7554/eLife.85202)
  - A · article · open (PMC10168698) · folder `aimon-2023`
  - For: Q016, D1, C6, C4
  - Data and code: https://doi.org/10.5061/dryad.3bk3j9kpb ; https://github.com/sophie63/Aimon2022
- [ ] **Aimon 2023 data.** Authors as for Aimon 2023 (the tool gave none). Data from: Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Dryad*, 2023 (962.63 MB). [doi:10.5061/dryad.3bk3j9kpb](https://doi.org/10.5061/dryad.3bk3j9kpb)
  - A · dataset · open (Dryad) · folder `aimon-2023-data`
  - For: Q016, D1
- [ ] **Brezovec 2024.** Brezovec BE et al. Mapping the neural dynamics of locomotion across the Drosophila brain. *Curr Biol*, 2024. [doi:10.1016/j.cub.2023.12.063](https://doi.org/10.1016/j.cub.2023.12.063)
  - A · article · open (PMC13747254) · folder `brezovec-2024`
  - For: Q016, Q006, D1, C4, C6
  - Data and code: https://doi.org/10.48324/dandi.000727/0.240106.0043
- [ ] **DANDI 000727.** Brezovec L et al. Mapping the Neural Dynamics of Locomotion across the Drosophila Brain. *DANDI Archive*, dandiset 000727, 2024 (18 files, 609.6 GB, CC-BY-4.0). [doi:10.48324/dandi.000727/0.240106.0043](https://doi.org/10.48324/dandi.000727/0.240106.0043)
  - A · dataset · open (DANDI) · folder `dandi-000727`
  - For: Q016, D1
- [ ] **Schaffer 2023.** Schaffer ES, Mishra N, Whiteway MR, Li W, Vancura MB, Freedman J, Patel KB, Voleti V, Paninski L, Hillman EMC, et al. The spatial and temporal structure of neural activity across the fly brain. *Nat Commun*, 2023. [doi:10.1038/s41467-023-41261-2](https://doi.org/10.1038/s41467-023-41261-2)
  - A · article · open (PMC10495430) · folder `schaffer-2023`
  - For: Q016, C4, C6, C5
- [ ] **Aimon 2019.** Aimon S et al. Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior. *PLoS Biol*, 2019. [doi:10.1371/journal.pbio.2006732](https://doi.org/10.1371/journal.pbio.2006732)
  - B · article · open (PMC6395010) · folder `aimon-2019`
  - For: Q016, C6
- [ ] **Mann 2021.** Mann K et al. Coupling of activity, metabolism and behaviour across the Drosophila brain. *Nature*, 2021. [doi:10.1038/s41586-021-03497-0](https://doi.org/10.1038/s41586-021-03497-0)
  - B · article · open (PMC10544789) · folder `mann-2021`
  - For: Q016, G3, D2
- [ ] **Future volitional action 2023.** Authors not given by the tool. Neural correlates of future volitional action in Drosophila. *bioRxiv*, 2023. [doi:10.1101/2023.09.08.556917](https://doi.org/10.1101/2023.09.08.556917)
  - B · preprint · open (bioRxiv) · folder `future-volitional-action-2023`
  - For: D1, Q016, Q006
- [ ] **Zucker-Scharff 2026.** Zucker-Scharff I et al. Unique neural activity states predict action selection in response to visual threat. *Curr Biol*, 2026. [doi:10.1016/j.cub.2026.07.077](https://doi.org/10.1016/j.cub.2026.07.077)
  - B · article · unknown · folder `zucker-scharff-2026`
  - For: Q008, Q020, L2, experiment library
- [ ] **Gauthey 2026.** Gauthey W et al. High-speed whole-brain imaging in Drosophila. *Nat Commun*, 2026. [doi:10.1038/s41467-026-72437-1](https://doi.org/10.1038/s41467-026-72437-1)
  - B · article · open (PMC13328740) · folder `gauthey-2026`
  - For: Q016, Q030, L8
- [ ] **Lin 2022.** Albert Lin et al. Imaging whole-brain activity to understand behaviour. *Nature Reviews Physics*, 2022. [consensus.app/papers/details/w:5ab418c9-be02-4551-bfc2-393eed070925/?utm_source=claude_desktop](https://consensus.app/papers/details/w:5ab418c9-be02-4551-bfc2-393eed070925/?utm_source=claude_desktop)
  - C · review · unknown · folder `lin-2022`
  - For: Q016

### Sleep, arousal and field potentials

- [ ] **Nitz 2002.** Nitz DA et al. Electrophysiological correlates of rest and activity in Drosophila melanogaster. *Curr Biol*, 2002. [doi:10.1016/s0960-9822(02)01300-3](https://doi.org/10.1016/s0960-9822(02)01300-3)
  - B · article · unknown · folder `nitz-2002`
  - For: Q016, D2
- [ ] **Yap 2017.** Yap MHW et al. Oscillatory brain activity in spontaneous and induced sleep stages in flies. *Nat Commun*, 2017. [doi:10.1038/s41467-017-02024-y](https://doi.org/10.1038/s41467-017-02024-y)
  - B · article · open (PMC5704022) · folder `yap-2017`
  - For: Q016, D2
- [ ] **Tainton-Heap 2020.** Tainton-Heap LAL et al. A Paradoxical Kind of Sleep in Drosophila melanogaster. *Curr Biol*, 2020. [doi:10.1016/j.cub.2020.10.081](https://doi.org/10.1016/j.cub.2020.10.081)
  - B · article · open (PMC8993047) · folder `tainton-heap-2020`
  - For: Q016, D2

### Firing of identified neurons at rest and in behaviour

- [ ] **Aymanns 2022.** Aymanns F, Chen CL, Ramdya P. Descending neuron population dynamics during odor-evoked and spontaneous limb-dependent behaviors. *Elife*, 2022. [doi:10.7554/elife.81527](https://doi.org/10.7554/eLife.81527)
  - A · article · open (PMC9605690) · folder `aymanns-2022`
  - For: Q016, F1, D1, Q006, Q009, C6, experiment library
- [ ] **Chen 2023.** Chen CL et al. Ascending neurons convey behavioral state to integrative sensory and action selection brain regions. *Nat Neurosci*, 2023. [doi:10.1038/s41593-023-01281-z](https://doi.org/10.1038/s41593-023-01281-z)
  - A · article · open (PMC10076225) · folder `chen-2023`
  - For: E6, E8, Q002, Q016, E4, experiment library
- [ ] **Babski 2024.** Babski H, Codianni M, Bhandawat V. Octopaminergic descending neurons in Drosophila: Connectivity, tonic activity and relation to locomotion. *Heliyon*, 2024. [doi:10.1016/j.heliyon.2024.e29952](https://doi.org/10.1016/j.heliyon.2024.e29952)
  - A · article · open (PMC11064449) · folder `babski-2024`
  - For: Q016, B8, D2, D1, B6, Q020, plan phase 10
- [ ] **Turner 2007.** Turner GC, Bazhenov M, Laurent G. Olfactory representations by Drosophila mushroom body neurons. *J Neurophysiol*, 2007. [doi:10.1152/jn.01283.2007](https://doi.org/10.1152/jn.01283.2007)
  - A · article · unknown · folder `turner-2007`
  - For: B1, Q016, D3, plan phase 9, B (neuron parameters)
- [ ] **Hallem 2006.** Hallem EA, Carlson JR. Coding of odors by a receptor repertoire. *Cell*, 2006. [doi:10.1016/j.cell.2006.01.050](https://doi.org/10.1016/j.cell.2006.01.050)
  - A · article · unknown · folder `hallem-2006`
  - For: Q016, B8, E10, L4, experiment library
- [ ] **Mamiya 2018.** Mamiya A, Gurung P, Tuthill JC. Neural Coding of Leg Proprioception in Drosophila. *Neuron*, 2018. [doi:10.1016/j.neuron.2018.09.009](https://doi.org/10.1016/j.neuron.2018.09.009)
  - A · article · open (PMC6481666) · folder `mamiya-2018`
  - For: E8, Q002, Q016, Q028
- [ ] **Sheeba 2007.** Sheeba V et al. Circadian- and light-dependent regulation of resting membrane potential and spontaneous action potential firing of Drosophila circadian pacemaker neurons. *J Neurophysiol*, 2007. [doi:10.1152/jn.00930.2007](https://doi.org/10.1152/jn.00930.2007)
  - A · article · open (PMC2692874) · folder `sheeba-2007`
  - For: B8, Q016, D2
- [ ] **Ichinose 2017.** Ichinose T, Tanimoto H, Yamagata N. Behavioral Modulation by Spontaneous Activity of Dopamine Neurons. *Front Syst Neurosci*, 2017. [doi:10.3389/fnsys.2017.00088](https://doi.org/10.3389/fnsys.2017.00088)
  - B · review · open (PMC5732226) · folder `ichinose-2017`
  - For: Q016, B8, D2
- [ ] **Ho 2022.** Ho MCW et al. Sleep need-dependent changes in functional connectivity facilitate transmission of homeostatic sleep drive. *Curr Biol*, 2022. [doi:10.1016/j.cub.2022.09.048](https://doi.org/10.1016/j.cub.2022.09.048)
  - B · article · open (PMC9691613) · folder `ho-2022`
  - For: Q016, B4, D2

### Timing inside the nervous system (for the table of delays)

- [ ] **Kadas 2019.** Kadas D, Duch C, Consoulas C. Postnatal Increases in Axonal Conduction Velocity of an Identified Drosophila Interneuron Require Fast Sodium, L-Type Calcium and Shaker Potassium Channels. *eNeuro*, 2019. [doi:10.1523/eneuro.0181-19.2019](https://doi.org/10.1523/ENEURO.0181-19.2019)
  - A · article · open (PMC6709211) · folder `kadas-2019`
  - For: Q030, B4, K1, D5
- [ ] **Augustin 2019.** Augustin H, Zylbertal A, Partridge L. A Computational Model of the Escape Response Latency in the Giant Fiber System of Drosophila melanogaster. *eNeuro*, 2019. [doi:10.1523/eneuro.0423-18.2019](https://doi.org/10.1523/ENEURO.0423-18.2019)
  - A · article · open (PMC6469880) · folder `augustin-2019`
  - For: Q030, K1, B6, Q018, model
- [ ] **von Reyn 2014.** von Reyn CR et al. A spike-timing mechanism for action selection. *Nat Neurosci*, 2014. [doi:10.1038/nn.3741](https://doi.org/10.1038/nn.3741)
  - A · article · unknown · folder `von-reyn-2014` · cited by the project as von Reyn et al. 2014, on less than its full text
  - For: F6, Q018, Q015, Q008, experiment library, Q030, B1, findings 29, finding 29, K1, K2
- [ ] **Ache 2019.** Ache JM et al. Neural Basis for Looming Size and Velocity Encoding in the Drosophila Giant Fiber Escape Pathway. *Curr Biol*, 2019. [doi:10.1016/j.cub.2019.01.079](https://doi.org/10.1016/j.cub.2019.01.079)
  - A · article · unknown · folder `ache-2019`
  - For: Q018, E2, Q008, F6, experiment library, model. (Key has a "b" because the project already cites another Ache et al. 2019.)
- [ ] **von Reyn 2017.** von Reyn CR et al. Feature Integration Drives Probabilistic Behavior in the Drosophila Escape Response. *Neuron*, 2017. [doi:10.1016/j.neuron.2017.05.036](https://doi.org/10.1016/j.neuron.2017.05.036)
  - A · article · unknown · folder `von-reyn-2017`
  - For: Q018, E2, F5, F6, L4, experiment library
- [ ] **Gaudry 2012.** Gaudry Q et al. Asymmetric neurotransmitter release enables rapid odour lateralization in Drosophila. *Nature*, 2012. [doi:10.1038/nature11747](https://doi.org/10.1038/nature11747)
  - B · article · open (PMC3590906) · folder `gaudry-2012`
  - For: Q030, Q005, K2, B4, A1

## 3. Neurons and synapses: biophysics, transmitters, modulation, timing

### Measured electrical properties of identified neurons, and compartmental models

- [ ] **Azevedo 2020.** Azevedo AW et al. A size principle for recruitment of Drosophila leg motor neurons. *eLife*, 2020. [doi:10.7554/elife.56754](https://doi.org/10.7554/eLife.56754)
  - A · article · open (PMC7347388) · folder `azevedo-2020`
  - For: B1, Q028, Q016, body, Q030, H4, experiment library
- [ ] **Groschner 2022.** Groschner LN et al. A biophysical account of multiplication by a single neuron. *Nature*, 2022. [doi:10.1038/s41586-022-04428-3](https://doi.org/10.1038/s41586-022-04428-3)
  - A · article · open (PMC8891015) · folder `groschner-2022`
  - For: B2, B3, B5, experiment library, B8, E1, Q016, model
- [ ] **Behnia 2014.** Behnia R et al. Processing properties of ON and OFF pathways for Drosophila motion detection. *Nature*, 2014. [doi:10.1038/nature13427](https://doi.org/10.1038/nature13427)
  - A · article · open (PMC4243710) · folder `behnia-2014`
  - For: B2, Q030, E1 to E4, E1, E3, model
- [ ] **Inada 2017.** Inada K, Tsuchimoto Y, Kazama H. Origins of Cell-Type-Specific Olfactory Processing in the Drosophila Mushroom Body Circuit. *Neuron*, 2017. [doi:10.1016/j.neuron.2017.06.039](https://doi.org/10.1016/j.neuron.2017.06.039)
  - B · article · unknown (no PMC id) · folder `inada-2017`
  - For: B1
- [ ] **Groschner 2018.** Groschner LN et al. Dendritic Integration of Sensory Evidence in Perceptual Decision-Making. *Cell*, 2018. [doi:10.1016/j.cell.2018.03.075](https://doi.org/10.1016/j.cell.2018.03.075)
  - B · article · open (PMC5947940) · folder `groschner-2018`
  - For: B1, B6

### Neurons that do not spike: graded transmission and how it is modelled

- [ ] **Zheng 2006.** Zheng L et al. Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila. *The Journal of general physiology*, 2006. [doi:10.1085/jgp.200509470](https://doi.org/10.1085/jgp.200509470)
  - A · article · open (PMC2151524) · folder `zheng-2006`
  - For: B2, Q030, E1 to E4, E3, A3, model
- [ ] **Agrawal 2020.** Agrawal S et al. Central processing of leg proprioception in Drosophila. *eLife*, 2020. [doi:10.7554/elife.60299](https://doi.org/10.7554/eLife.60299)
  - A · article · open (PMC7752136) · folder `agrawal-2020`
  - For: B2, Q028, experiment library, E8, Q002
- [ ] **Borst 2025.** Borst A. Differential temporal filtering in the fly optic lobe. *Journal of computational neuroscience*, 2025. [doi:10.1007/s10827-025-00914-5](https://doi.org/10.1007/s10827-025-00914-5)
  - B · article · open (PMC12672718) · folder `borst-2025`
  - For: B1, B2, E1 to E4, model
- [ ] **Vieira 2026.** Vieira RM et al. Distribution and voltage dependence of ion channels shape single-neuron computations. *Proceedings of the National Academy of Sciences of the United States of America*, 2026. [doi:10.1073/pnas.2610600123](https://doi.org/10.1073/pnas.2610600123)
  - B · article · open (PMC13643278) · folder `vieira-2026`
  - For: B1, B2, B3, model

### Synaptic physiology, electrical synapses, and delays

- [ ] **Nagel 2015.** Nagel KI, Hong EJ, Wilson RI. Synaptic and circuit mechanisms promoting broadband transmission of olfactory stimulus dynamics. *Nature neuroscience*, 2015. [doi:10.1038/nn.3895](https://doi.org/10.1038/nn.3895)
  - A · article · open (PMC4289142) · folder `nagel-2015`
  - For: B6, B10, model
- [ ] **Tanouye 1980.** Tanouye MA, Wyman RJ. Motor outputs of giant nerve fiber in Drosophila. *Journal of neurophysiology*, 1980. [doi:10.1152/jn.1980.44.2.405](https://doi.org/10.1152/jn.1980.44.2.405)
  - A · article · unknown (no PMC id) · folder `tanouye-1980`
  - For: Q030, Q018, K1, F6
- [ ] **Karashchuk 2025.** Karashchuk L et al. Sensorimotor delays constrain robust locomotion in a 3D kinematic model of fly walking. *eLife*, 2025. [doi:10.7554/elife.99005](https://doi.org/10.7554/eLife.99005)
  - A · article · open (PMC12081000) · folder `karashchuk-2025`
  - For: Q030, Q028, K1, body, Q028 (H3)
- [ ] **Martelli 2019.** Martelli C, Fiala A. Slow presynaptic mechanisms that mediate adaptation in the olfactory pathway of Drosophila. *eLife*, 2019. [doi:10.7554/elife.43735](https://doi.org/10.7554/eLife.43735)
  - B · article · open (PMC6581506) · folder `martelli-2019`
  - For: B6, B10
- [ ] **Gu 2006.** Gu H, O'Dowd DK. Cholinergic synaptic transmission in adult Drosophila Kenyon cells in situ. *The Journal of neuroscience*, 2006. [doi:10.1523/jneurosci.4109-05.2006](https://doi.org/10.1523/JNEUROSCI.4109-05.2006)
  - B · article · open (PMC6674319) · folder `gu-2006`
  - For: B4, B8
- [ ] **Lee 2003.** Lee D, Su H, O'Dowd DK. GABA receptors containing Rdl subunits mediate fast inhibitory synaptic transmission in Drosophila neurons. *The Journal of neuroscience*, 2003. [doi:10.1523/jneurosci.23-11-04625.2003](https://doi.org/10.1523/JNEUROSCI.23-11-04625.2003)
  - B · article · open (PMC6740792) · folder `lee-2003`
  - For: B4, B5

### Sign of transmission by receptor, cotransmission, and receptor expression by cell type

- [ ] **Karuppudurai 2014.** Karuppudurai T et al. A hard-wired glutamatergic circuit pools and relays UV signals to mediate spectral preference in Drosophila. *Neuron*, 2014. [doi:10.1016/j.neuron.2013.12.010](https://doi.org/10.1016/j.neuron.2013.12.010)
  - A · article · open (PMC3920195) · folder `karuppudurai-2014`
  - For: B5, experiment library
- [ ] **Olsen 2008.** Olsen SR, Wilson RI. Lateral presynaptic inhibition mediates gain control in an olfactory circuit. *Nature*, 2008. [doi:10.1038/nature06864](https://doi.org/10.1038/nature06864)
  - A · article · open (PMC2824883) · folder `olsen-2008`
  - For: B5, B6, B7, Q012, Q014, C5, findings 13
- [ ] **Neurotransmitter ground truth.** flyconnectome (GitHub organisation; the page names no individual authors). drosophila_neurotransmitters: neurotransmitter ground truth. *GitHub repository*, begun July 2024 by the page's account. [github.com/flyconnectome/drosophila_neurotransmitters](https://github.com/flyconnectome/drosophila_neurotransmitters)
  - A · dataset · open (GitHub, CC-BY-4.0) · folder `neurotransmitter-ground-truth`
  - For: A3, B5, plan phase 10
- [ ] **Neuropeptide annotation.** flyconnectome (GitHub organisation, reached at the funkelab address its sister repository gives; no individual authors named). drosophila_neuropeptides: neuropeptide annotation of connectome cell types. *GitHub repository*, year not given on the page. [github.com/funkelab/drosophila_neuropeptides](https://github.com/funkelab/drosophila_neuropeptides)
  - A · dataset · open (GitHub, CC-BY-4.0) · folder `neuropeptide-annotation`
  - For: B6, D2, plan phase 10
- [ ] **Molina-Obando 2019.** Molina-Obando S et al. ON selectivity in the Drosophila visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition. *eLife*, 2019. [doi:10.7554/elife.49373](https://doi.org/10.7554/eLife.49373)
  - B · article · open (PMC6845231) · folder `molina-obando-2019`
  - For: B5, E1 to E4, experiment library
- [ ] **Li 2016.** Li Y et al. Novel Functional Properties of Drosophila CNS Glutamate Receptors. *Neuron*, 2016. [doi:10.1016/j.neuron.2016.10.058](https://doi.org/10.1016/j.neuron.2016.10.058)
  - B · article · open (PMC5145767) · folder `li-2016`
  - For: B5, B4
- [ ] **McCarthy 2011.** McCarthy EV et al. Synchronized bilateral synaptic inputs to Drosophila melanogaster neuropeptidergic rest/arousal neurons. *The Journal of neuroscience*, 2011. [doi:10.1523/jneurosci.2017-10.2011](https://doi.org/10.1523/JNEUROSCI.2017-10.2011)
  - B · article · open (PMC3125135) · folder `mccarthy-2011`
  - For: B5, B8
- [ ] **Rozenfeld 2019.** Rozenfeld E, Lerner H, Parnas M. Muscarinic Modulation of Antennal Lobe GABAergic Local Neurons Shapes Odor Coding and Behavior. *Cell reports*, 2019. [doi:10.1016/j.celrep.2019.10.125](https://doi.org/10.1016/j.celrep.2019.10.125)
  - B · article · open (PMC6900217) · folder `rozenfeld-2019`
  - For: B5, B6, Q012
- [ ] **Oh 2013.** Oh Y et al. Histamine-HisCl1 receptor axis regulates wake-promoting signals in Drosophila melanogaster. *PloS one*, 2013. [doi:10.1371/journal.pone.0068269](https://doi.org/10.1371/journal.pone.0068269)
  - B · article · open (PMC3700972) · folder `oh-2013`
  - For: B5, D2

### Slow modulation: dopamine, serotonin, octopamine, tyramine

- [ ] **Suver 2012.** Suver MP, Mamiya A, Dickinson MH. Octopamine neurons mediate flight-induced modulation of visual processing in Drosophila. *Current biology*, 2012. [doi:10.1016/j.cub.2012.10.034](https://doi.org/10.1016/j.cub.2012.10.034)
  - A · article · unknown (no PMC id) · folder `suver-2012`
  - For: B6, D4, Q009, experiment library, Q020
- [ ] **Pimentel 2016.** Pimentel D et al. Operation of a homeostatic sleep switch. *Nature*, 2016. [doi:10.1038/nature19055](https://doi.org/10.1038/nature19055)
  - A · article · open (PMC4998959) · folder `pimentel-2016`
  - For: B6, D2, B1, plan phase 10, B (neuron parameters)
- [ ] **Yang 2015.** Yang Z et al. Octopamine mediates starvation-induced hyperactivity in adult Drosophila. *Proceedings of the National Academy of Sciences of the United States of America*, 2015. [doi:10.1073/pnas.1417838112](https://doi.org/10.1073/pnas.1417838112)
  - A · article · open (PMC4413307) · folder `yang-2015`
  - For: D1, D2, Q016, experiment library
- [ ] **Inagaki 2012.** Inagaki HK et al. Visualizing neuromodulation in vivo: TANGO-mapping of dopamine signaling reveals appetite control of sugar sensing. *Cell*, 2012. [doi:10.1016/j.cell.2011.12.022](https://doi.org/10.1016/j.cell.2011.12.022)
  - A · article · open (PMC3295637) · folder `inagaki-2012`
  - For: D2, B6, E (taste), experiment library, plan phase 10, Q026
- [ ] **Rosikon 2023.** Rosikon KD, Bone MC, Lawal HO. Regulation and modulation of biogenic amine neurotransmission in Drosophila and Caenorhabditis elegans. *Frontiers in physiology*, 2023. [doi:10.3389/fphys.2023.970405](https://doi.org/10.3389/fphys.2023.970405)
  - B · review · open (PMC9978017) · folder `rosikon-2023`
  - For: B6, D2, plan phase 10
- [ ] **Palacios Castillo 2026.** Palacios Castillo LM et al. Cellular and functional dissection of the octopaminergic and tyraminergic system in the Drosophila brain. *Current biology*, 2026. [doi:10.1016/j.cub.2026.07.076](https://doi.org/10.1016/j.cub.2026.07.076)
  - B · article · open (PMC13523668) · folder `palacios-castillo-2026`
  - For: B6, A3, experiment library
- [ ] **Strother 2018.** Strother JA et al. Behavioral state modulates the ON visual motion pathway of Drosophila. *Proceedings of the National Academy of Sciences of the United States of America*, 2018. [doi:10.1073/pnas.1703090115](https://doi.org/10.1073/pnas.1703090115)
  - B · article · open (PMC5776785) · folder `strother-2018`
  - For: B6, D4, Q009, experiment library
- [ ] **Schützler 2019.** Schützler N et al. Tyramine action on motoneuron excitability and adaptable tyramine/octopamine ratios adjust Drosophila locomotion to nutritional state. *Proceedings of the National Academy of Sciences of the United States of America*, 2019. [doi:10.1073/pnas.1813554116](https://doi.org/10.1073/pnas.1813554116)
  - B · article · open (PMC6397572) · folder `schutzler-2019`
  - For: B6, D2, D1
- [ ] **Howard 2019.** Howard CE et al. Serotonergic Modulation of Walking in Drosophila. *Current biology*, 2019. [doi:10.1016/j.cub.2019.10.042](https://doi.org/10.1016/j.cub.2019.10.042)
  - B · article · open (PMC6935052) · folder `howard-2019`
  - For: B6, D1, experiment library
- [ ] **Marella 2012.** Marella S, Mann K, Scott K. Dopaminergic modulation of sucrose acceptance behavior in Drosophila. *Neuron*, 2012. [doi:10.1016/j.neuron.2011.12.032](https://doi.org/10.1016/j.neuron.2011.12.032)
  - B · article · open (PMC3310174) · folder `marella-2012`
  - For: D2, B6, experiment library
- [ ] **Bonanno 2024.** Bonanno SL et al. Constitutive and Conditional Epitope Tagging of Endogenous G-Protein-Coupled Receptors in Drosophila. *The Journal of neuroscience*, 2024. [doi:10.1523/jneurosci.2377-23.2024](https://doi.org/10.1523/JNEUROSCI.2377-23.2024)
  - B · article · open (PMC11326870) · folder `bonanno-2024`
  - For: B6, A3

### Slow modulation: neuropeptides, internal state, and what the connectome does not show

- [ ] **Nässel 2019.** Nässel DR, Zandawala M. Recent advances in neuropeptide signaling in Drosophila, from genes to physiology and behavior. *Progress in neurobiology*, 2019. [doi:10.1016/j.pneurobio.2019.02.003](https://doi.org/10.1016/j.pneurobio.2019.02.003)
  - A · review · unknown (no PMC id) · folder `nassel-2019`
  - For: B6, D2, plan phase 10
- [ ] **Root 2011.** Root CM et al. Presynaptic facilitation by neuropeptide signaling mediates odor-driven food search. *Cell*, 2011. [doi:10.1016/j.cell.2011.02.008](https://doi.org/10.1016/j.cell.2011.02.008)
  - A · article · open (PMC3073827) · folder `root-2011`
  - For: D2, B6, experiment library, plan phase 10
- [ ] **Jourjine 2016.** Jourjine N et al. Coupled Sensing of Hunger and Thirst Signals Balances Sugar and Water Consumption. *Cell*, 2016. [doi:10.1016/j.cell.2016.06.046](https://doi.org/10.1016/j.cell.2016.06.046)
  - A · article · open (PMC4983267) · folder `jourjine-2016`
  - For: D2, experiment library, Q017, plan phase 10
- [ ] **Held 2025.** Held M et al. Aminergic and peptidergic modulation of insulin-producing cells in Drosophila. *eLife*, 2025. [doi:10.7554/elife.99548](https://doi.org/10.7554/eLife.99548)
  - A · article · open (PMC11893105) · folder `held-2025`
  - For: D2, B5, B6, experiment library
- [ ] **Liessem 2023.** Liessem S et al. Behavioral state-dependent modulation of insulin-producing cells in Drosophila. *Current biology*, 2023. [doi:10.1016/j.cub.2022.12.005](https://doi.org/10.1016/j.cub.2022.12.005)
  - A · article · unknown (no PMC id) · folder `liessem-2023`
  - For: D2, D4, Q016, experiment library
- [ ] **Ko 2015.** Ko KI et al. Starvation promotes concerted modulation of appetitive olfactory behavior via parallel neuromodulatory circuits. *eLife*, 2015. [doi:10.7554/elife.08298](https://doi.org/10.7554/eLife.08298)
  - B · article · open (PMC4531282) · folder `ko-2015`
  - For: D2, B6, experiment library
- [ ] **Inagaki 2014.** Inagaki HK, Panse KM, Anderson DJ. Independent, reciprocal neuromodulatory control of sweet and bitter taste sensitivity during starvation in Drosophila. *Neuron*, 2014. [doi:10.1016/j.neuron.2014.09.032](https://doi.org/10.1016/j.neuron.2014.09.032)
  - B · article · open (PMC4365050) · folder `inagaki-2014`
  - For: D2, B6, E (taste), experiment library, E10, plan phase 10
- [ ] **McKim 2026.** McKim TH et al. Synaptic connectome of a neurosecretory network in the Drosophila brain. *eLife*, 2026. [doi:10.7554/elife.102684](https://doi.org/10.7554/eLife.102684)
  - B · article · open (PMC13657632) · folder `mckim-2026`
  - For: B6, D2, A3
- [ ] **Shafer 2008.** Shafer OT et al. Widespread receptivity to neuropeptide PDF throughout the neuronal circadian clock network of Drosophila revealed by real-time cyclic AMP imaging. *Neuron*, 2008. [doi:10.1016/j.neuron.2008.02.018](https://doi.org/10.1016/j.neuron.2008.02.018)
  - B · article · open (PMC2586874) · folder `shafer-2008`
  - For: B6, D2
- [ ] **Su 2012.** Su CY et al. Non-synaptic inhibition between grouped neurons in an olfactory circuit. *Nature*, 2012. [doi:10.1038/nature11712](https://doi.org/10.1038/nature11712)
  - B · article · open (PMC3518700) · folder `su-2012`
  - For: B6, E (olfaction), experiment library

### Intrinsic activity: the resting brain, spontaneously active neurons, clock neurons

- [ ] **Flourakis 2015.** Flourakis M et al. A Conserved Bicycle Model for Circadian Clock Control of Membrane Excitability. *Cell*, 2015. [doi:10.1016/j.cell.2015.07.036](https://doi.org/10.1016/j.cell.2015.07.036)
  - B · article · open (PMC4537776) · folder `flourakis-2015`
  - For: B8, D2, B1

### Intrinsic slow currents, spike-frequency adaptation, and sensory adaptation

- [ ] **Nagel 2011.** Nagel KI, Wilson RI. Biophysical mechanisms underlying olfactory receptor neuron dynamics. *Nature neuroscience*, 2011. [doi:10.1038/nn.2725](https://doi.org/10.1038/nn.2725)
  - A · article · open (PMC3030680) · folder `nagel-2011`
  - For: B10, B9, E (olfaction), model, E10, Q030
- [ ] **Nagel 2016.** Nagel KI, Wilson RI. Mechanisms Underlying Population Response Dynamics in Inhibitory Interneurons of the Drosophila Antennal Lobe. *The Journal of neuroscience*, 2016. [doi:10.1523/jneurosci.3887-15.2016](https://doi.org/10.1523/JNEUROSCI.3887-15.2016)
  - B · article · open (PMC4829653) · folder `nagel-2016`
  - For: B1, B6, Q012
- [ ] **Gorur-Shandilya 2017.** Gorur-Shandilya S et al. Olfactory receptor neurons use gain control and complementary kinetics to encode intermittent odorant stimuli. *eLife*, 2017. [doi:10.7554/elife.27670](https://doi.org/10.7554/eLife.27670)
  - B · article · open (PMC5524537) · folder `gorur-shandilya-2017`
  - For: B10, E (olfaction)
- [ ] **Wilson 2013.** Wilson RI. Early olfactory processing in Drosophila: mechanisms and principles. *Annual review of neuroscience*, 2013. [doi:10.1146/annurev-neuro-062111-150533](https://doi.org/10.1146/annurev-neuro-062111-150533)
  - B · review · open (PMC3933953) · folder `wilson-2013`
  - For: B10, B6, Q012, E10

### Plasticity outside the mushroom body, and homeostasis

- [ ] **Fisher 2019.** Fisher YE et al. Sensorimotor experience remaps visual input to a heading-direction network. *Nature*, 2019. [doi:10.1038/s41586-019-1772-4](https://doi.org/10.1038/s41586-019-1772-4)
  - B · article · open (PMC7753972) · folder `fisher-2019`
  - For: B6, D3, experiment library, model
- [ ] **Das 2011.** Das S et al. Plasticity of local GABAergic interneurons drives olfactory habituation. *Proceedings of the National Academy of Sciences of the United States of America*, 2011. [doi:10.1073/pnas.1106411108](https://doi.org/10.1073/pnas.1106411108)
  - B · article · open (PMC3169145) · folder `das-2011`
  - For: B6, D3, experiment library
- [ ] **Engel 1996.** Engel JE, Wu CF. Altered habituation of an identified escape circuit in Drosophila memory mutants. *The Journal of neuroscience*, 1996. [doi:10.1523/jneurosci.16-10-03486.1996](https://doi.org/10.1523/JNEUROSCI.16-10-03486.1996)
  - B · article · open (PMC6579151) · folder `engel-1996`
  - For: B6, B10, Q018, experiment library
- [ ] **Ping 2011.** Ping Y, Tsunoda S. Inactivity-induced increase in nAChRs upregulates Shal K(+) channels to stabilize synaptic potentials. *Nature neuroscience*, 2011. [doi:10.1038/nn.2969](https://doi.org/10.1038/nn.2969)
  - B · article · open (PMC3888491) · folder `ping-2011`
  - For: B6, B7, C1
- [ ] **Apostolopoulou 2020.** Apostolopoulou AA, Lin AC. Mechanisms underlying homeostatic plasticity in the Drosophila mushroom body in vivo. *Proceedings of the National Academy of Sciences of the United States of America*, 2020. [doi:10.1073/pnas.1921294117](https://doi.org/10.1073/pnas.1921294117)
  - B · article · open (PMC7368247) · folder `apostolopoulou-2020`
  - For: B6, B7, C1, Q014

### The antennal lobe's local neurons (ticket Q012)

- [ ] **Seki 2010.** Seki Y et al. Physiological and morphological characterization of local interneurons in the Drosophila antennal lobe. *Journal of neurophysiology*, 2010. [doi:10.1152/jn.00249.2010](https://doi.org/10.1152/jn.00249.2010)
  - A · article · unknown (no PMC id) · folder `seki-2010`
  - For: Q012, C2, B1
- [ ] **Huang 2010.** Huang J et al. Functional connectivity and selective odor responses of excitatory local interneurons in Drosophila antennal lobe. *Neuron*, 2010. [doi:10.1016/j.neuron.2010.08.025](https://doi.org/10.1016/j.neuron.2010.08.025)
  - A · article · unknown (no PMC id) · folder `huang-2010`
  - For: Q012, C2, B6

## 4. Sight

### 4.1. Optics and the map of the eye

- [ ] **Hoeller 2026.** Hoeller J et al. The organization of visual pathways in the Drosophila brain. *Cell* 189(18):5552-5570.e10, 2026. [doi:10.1016/j.cell.2026.08.014](https://doi.org/10.1016/j.cell.2026.08.014)
  - A · article · unknown · folder `hoeller-2026`
  - For: Q023, A7, E1 to E3, L3, model
- [ ] **Gonzalez-Bellido 2011.** Gonzalez-Bellido PT, Wardill TJ, Juusola M. Compound eyes and retinal information processing in miniature dipteran species match their specific ecological demands. *Proceedings of the National Academy of Sciences of the United States of America* 108(10):4224-9, 2011. [doi:10.1073/pnas.1014438108](https://doi.org/10.1073/pnas.1014438108)
  - A · article · open (PMC3054003) · folder `gonzalez-bellido-2011`
  - For: A7, Q023, E3
- [ ] **Stavenga 2003.** Stavenga DG. Angular and spectral sensitivity of fly photoreceptors. II. Dependence on facet lens F-number and rhabdomere type in Drosophila. *Journal of Comparative Physiology A* 189(3):189-202, 2003. [doi:10.1007/s00359-003-0390-6](https://doi.org/10.1007/s00359-003-0390-6)
  - A · article · unknown · folder `stavenga-2003`
  - For: A7, E3, Q023
- [ ] **Götz 1964.** Götz KG. Optomotorische Untersuchung des visuellen Systems einiger Augenmutanten der Fruchtfliege Drosophila (PubMed gives the title in English as "Optomoter studies of the visual system of several eye mutants of the fruit fly Drosophila"). *Kybernetik* 2(2):77-92, 1964. [doi:10.1007/bf00288561](https://doi.org/10.1007/BF00288561)
  - A · article · unknown · folder `gotz-1964`
  - For: A7, Q023, Q009, E1
- [ ] **Fenk 2022.** Fenk LM et al. Muscles that move the retina augment compound eye vision in Drosophila. *Nature* 612(7938):116-122, 2022. [doi:10.1038/s41586-022-05317-5](https://doi.org/10.1038/s41586-022-05317-5)
  - A · article · open (PMC10103069) · folder `fenk-2022`
  - For: A7, G5, F8, Q023
- [ ] **Sancer 2019.** Sancer G et al. Modality-Specific Circuits for Skylight Orientation in the Fly Visual System. *Current Biology* 29(17):2812-2825.e4, 2019. [doi:10.1016/j.cub.2019.07.020](https://doi.org/10.1016/j.cub.2019.07.020)
  - B · article · unknown · folder `sancer-2019`
  - For: A7, Q023, E3
- [ ] **Currea 2023.** Currea JP et al. Measuring compound eye optics with microscope and microCT images. *Communications Biology* 6(1):246, 2023. [doi:10.1038/s42003-023-04575-x](https://doi.org/10.1038/s42003-023-04575-x)
  - B · article · open (PMC9992655) · folder `currea-2023`
  - For: A7, Q023
- [ ] **Hilbrant 2014.** Hilbrant M et al. Sexual dimorphism and natural variation within and among species in the Drosophila retinal mosaic. *BMC Evolutionary Biology* 14:240, 2014. [doi:10.1186/s12862-014-0240-x](https://doi.org/10.1186/s12862-014-0240-x)
  - B · article · open (PMC4268811) · folder `hilbrant-2014`
  - For: A2, A7, E3, Q023
- [ ] **Stark 1989.** Stark WS, Sapp R, Carlson SD. Ultrastructure of the ocellar visual system in normal and mutant Drosophila melanogaster. *Journal of Neurogenetics* 5(2):127-53, 1989. [doi:10.3109/01677068909066203](https://doi.org/10.3109/01677068909066203)
  - C · article · unknown · folder `stark-1989`
  - For: E9, model

### 4.2. Photoreceptors

- [ ] **Juusola 2001.** Juusola M, Hardie RC. Light adaptation in Drosophila photoreceptors: I. Response dynamics and signaling efficiency at 25 degrees C. *The Journal of General Physiology* 117(1):3-25, 2001. [doi:10.1085/jgp.117.1.3](https://doi.org/10.1085/jgp.117.1.3)
  - A · article · open (PMC2232468) · folder `juusola-2001`
  - For: E3, B2, B10, Q023 (step 3), Q030
- [ ] **Song 2012.** Song Z et al. Stochastic, adaptive sampling of information by microvilli in fly photoreceptors. *Current Biology* 22(15):1371-80, 2012. [doi:10.1016/j.cub.2012.05.047](https://doi.org/10.1016/j.cub.2012.05.047)
  - A · article · open (PMC3420010) · folder `song-2012`
  - For: E3, B2, B10, model
- [ ] **Henderson 2000.** Henderson SR, Reuss H, Hardie RC. Single photon responses in Drosophila photoreceptors and their regulation by Ca2+. *The Journal of Physiology* 524 Pt 1:179-94, 2000. [doi:10.1111/j.1469-7793.2000.00179.x](https://doi.org/10.1111/j.1469-7793.2000.00179.x)
  - A · article · open (PMC2269851) · folder `henderson-2000`
  - For: E3, B2, Q030, model
- [ ] **Sharkey 2020.** Sharkey CR et al. The spectral sensitivity of Drosophila photoreceptors. *Scientific Reports* 10(1):18242, 2020. [doi:10.1038/s41598-020-74742-1](https://doi.org/10.1038/s41598-020-74742-1)
  - A · article · open (PMC7588446) · folder `sharkey-2020`
  - For: E3 (colour reaches nothing), Q023, model
- [ ] **Juusola 2017.** Juusola M et al. Microsaccadic sampling of moving image information provides Drosophila hyperacute vision. *eLife* 6, 2017. [doi:10.7554/elife.26117](https://doi.org/10.7554/eLife.26117)
  - B · article · open (PMC5584993) · folder `juusola-2017`
  - For: E3, A7, model
- [ ] **Dau 2016.** Dau A et al. Evidence for Dynamic Network Regulation of Drosophila Photoreceptor Function from Mutants Lacking the Neurotransmitter Histamine. *Frontiers in Neural Circuits* 10:19, 2016. [doi:10.3389/fncir.2016.00019](https://doi.org/10.3389/fncir.2016.00019)
  - B · article · open (PMC4801898) · folder `dau-2016`
  - For: E3, A3, B2, experiment library
- [ ] **Hardie 2015.** Hardie RC, Juusola M. Phototransduction in Drosophila. *Current Opinion in Neurobiology* 34:37-45, 2015. [doi:10.1016/j.conb.2015.01.008](https://doi.org/10.1016/j.conb.2015.01.008)
  - B · review · unknown · folder `hardie-2015`
  - For: E3, B2, model
- [ ] **Song 2017.** Song Z, Juusola M. A biomimetic fly photoreceptor model elucidates how stochastic adaptive quantal sampling provides a large dynamic range. *The Journal of Physiology* 595(16):5439-5456, 2017. [doi:10.1113/jp273614](https://doi.org/10.1113/JP273614)
  - B · review · open (PMC5556150) · folder `song-2017`
  - For: E3, B10, Q030, model
- [ ] **Lazar retina model.** Lazar et al. (the search result names no other author). Retina of the fruit fly eyes: a detailed simulation model. Venue and year not given by the search result (the record is in PubMed Central). [www.ncbi.nlm.nih.gov/pmc/articles/PMC4699074/](https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4699074/)
  - B · article · open (PMC4699074) · folder `lazar-retina-model`
  - For: E3, A7, model

### 4.3. Neural superposition and the lamina's wiring

- [ ] **Langen 2015.** Langen M et al. The Developmental Rules of Neural Superposition in Drosophila. *Cell* 162(1):120-33, 2015. [doi:10.1016/j.cell.2015.05.055](https://doi.org/10.1016/j.cell.2015.05.055)
  - B · article · open (PMC4646663) · folder `langen-2015`
  - For: Q023 (step 2), A6
- [ ] **Hummert 2026.** Hummert C et al. (the index gives only the first author). A model of depth-dependent responses from neural superposition in fly compound eyes. *bioRxiv*, 2026. [doi:10.64898/2026.07.28.741303](https://www.alphaxiv.org/abs/10.64898/2026.07.28.741303)
  - B · preprint · open (bioRxiv) · folder `hummert-2026`
  - For: Q023, A6, A7, model

### 4.4. Lamina and medulla

- [ ] **Gengs 2002.** Gengs C et al. The target of Drosophila photoreceptor synaptic transmission is a histamine-gated chloride channel encoded by ort (hclA). *The Journal of Biological Chemistry* 277(44):42113-20, 2002. [doi:10.1074/jbc.m207133200](https://doi.org/10.1074/jbc.M207133200)
  - A · article · unknown · folder `gengs-2002`
  - For: A3, E3, B5, findings 30
- [ ] **Arenz 2017.** Arenz A et al. The Temporal Tuning of the Drosophila Motion Detectors Is Determined by the Dynamics of Their Input Elements. *Current Biology* 27(7):929-944, 2017. [doi:10.1016/j.cub.2017.01.051](https://doi.org/10.1016/j.cub.2017.01.051)
  - A · article · unknown · folder `arenz-2017`
  - For: E1, E3, D4, Q009, model
- [ ] **Drews 2020.** Drews MS et al. Dynamic Signal Compression for Robust Motion Vision in Flies. *Current Biology* 30(2):209-221.e8, 2020. [doi:10.1016/j.cub.2019.10.035](https://doi.org/10.1016/j.cub.2019.10.035)
  - A · article · unknown · folder `drews-2020`
  - For: E1, E5, Q009, model
- [ ] **Schnaitmann 2018.** Schnaitmann C et al. Color Processing in the Early Visual System of Drosophila. *Cell* 172(1-2):318-330.e18, 2018. [doi:10.1016/j.cell.2017.12.018](https://doi.org/10.1016/j.cell.2017.12.018)
  - A · article · unknown · folder `schnaitmann-2018`
  - For: E3, A3, B2, findings 30, experiment library
- [ ] **Pang 2024.** Pang MM et al. A recurrent neural circuit in Drosophila temporally sharpens visual inputs. *Current Biology* 35(2):333-346.e6, 2024. [doi:10.1016/j.cub.2024.11.064](https://doi.org/10.1016/j.cub.2024.11.064)
  - A · article · open (PMC11769683) · folder `pang-2024`
  - For: E3, B2, B6, model
- [ ] **Tuthill 2013.** Tuthill JC et al. Contributions of the 12 neuron classes in the fly lamina to motion vision. *Neuron* 79(1):128-40, 2013. [doi:10.1016/j.neuron.2013.05.024](https://doi.org/10.1016/j.neuron.2013.05.024)
  - B · article · open (PMC3806040) · folder `tuthill-2013`
  - For: experiment library, E1, Q009
- [ ] **Serbe 2016.** Serbe E et al. Comprehensive Characterization of the Major Presynaptic Elements to the Drosophila OFF Motion Detector. *Neuron* 89(4):829-41, 2016. [doi:10.1016/j.neuron.2016.01.006](https://doi.org/10.1016/j.neuron.2016.01.006)
  - B · article · unknown · folder `serbe-2016`
  - For: E1, experiment library, model
- [ ] **Yang 2016.** Yang HH et al. Subcellular Imaging of Voltage and Calcium Signals Reveals Neural Processing In Vivo. *Cell* 166(1):245-57, 2016. [doi:10.1016/j.cell.2016.05.031](https://doi.org/10.1016/j.cell.2016.05.031)
  - B · article · open (PMC5606228) · folder `yang-2016`
  - For: B2, B3, E3, model
- [ ] **Ketkar 2020.** Ketkar MD et al. Luminance Information Is Required for the Accurate Estimation of Contrast in Rapidly Changing Visual Contexts. *Current Biology* 30(4):657-669.e4, 2020. [doi:10.1016/j.cub.2019.12.038](https://doi.org/10.1016/j.cub.2019.12.038)
  - B · article · unknown · folder `ketkar-2020`
  - For: E3, experiment library, model
- [ ] **Clark 2011.** Clark DA et al. Defining the computational structure of the motion detector in Drosophila. *Neuron* 70(6):1165-77, 2011. [doi:10.1016/j.neuron.2011.05.023](https://doi.org/10.1016/j.neuron.2011.05.023)
  - B · article · open (PMC3121538) · folder `clark-2011`
  - For: E1, experiment library, model
- [ ] **Fisher 2015.** Fisher YE et al. A Class of Visual Neurons with Wide-Field Properties Is Required for Local Motion Detection. *Current Biology* 25(24):3178-89, 2015. [doi:10.1016/j.cub.2015.11.018](https://doi.org/10.1016/j.cub.2015.11.018)
  - B · article · unknown · folder `fisher-2015`
  - For: B2, B8, E1, experiment library
- [ ] **Matulis 2020.** Matulis CA et al. Heterogeneous Temporal Contrast Adaptation in Drosophila Direction-Selective Circuits. *Current Biology* 30(2):222-236.e6, 2020. [doi:10.1016/j.cub.2019.11.077](https://doi.org/10.1016/j.cub.2019.11.077)
  - B · article · open (PMC7003801) · folder `matulis-2020`
  - For: B6, B10, E1, E5

### 4.5. Motion detection and the lobula plate

- [ ] **Maisak 2013.** Maisak MS et al. A directional tuning map of Drosophila elementary motion detectors. *Nature* 500(7461):212-6, 2013. [doi:10.1038/nature12320](https://doi.org/10.1038/nature12320)
  - A · article · unknown · folder `maisak-2013`
  - For: E1, experiment library, Q009
- [ ] **Gruntman 2018.** Gruntman E, Romani S, Reiser MB. Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila. *Nature Neuroscience* 21(2):250-257, 2018. [doi:10.1038/s41593-017-0046-4](https://doi.org/10.1038/s41593-017-0046-4)
  - A · article · open (PMC5967973) · folder `gruntman-2018`
  - For: E1, B2, model
- [ ] **Schnell 2010.** Schnell B et al. Processing of horizontal optic flow in three visual interneurons of the Drosophila brain. *Journal of Neurophysiology* 103(3):1646-57, 2010. [doi:10.1152/jn.00950.2009](https://doi.org/10.1152/jn.00950.2009)
  - A · article · unknown · folder `schnell-2010`
  - For: E1, E5, Q009, experiment library
- [ ] **Fujiwara 2016.** Fujiwara T et al. A faithful internal representation of walking movements in the Drosophila visual system. *Nature Neuroscience* 20(1):72-81, 2016. [doi:10.1038/nn.4435](https://doi.org/10.1038/nn.4435)
  - A · article · unknown · folder `fujiwara-2016`
  - For: E4, B2, Q009, experiment library
- [ ] **Strother 2017.** Strother JA et al. The Emergence of Directional Selectivity in the Visual Motion Pathway of Drosophila. *Neuron* 94(1):168-182.e10, 2017. [doi:10.1016/j.neuron.2017.03.010](https://doi.org/10.1016/j.neuron.2017.03.010)
  - A · article · unknown · folder `strother-2017`
  - For: A3, B5, E1, experiment library
- [ ] **Henning 2022.** Henning M et al. Populations of local direction-selective cells encode global motion patterns generated by self-motion. *Science Advances* 8(3):eabi7112, 2022. [doi:10.1126/sciadv.abi7112](https://doi.org/10.1126/sciadv.abi7112)
  - A · article · open (PMC8769539) · folder `henning-2022`
  - For: E1, A7, Q023
- [ ] **Busch 2018.** Busch C, Borst A, Mauss AS. Bi-directional Control of Walking Behavior by Horizontal Optic Flow Sensors. *Current Biology* 28(24):4037-4045.e5, 2018. [doi:10.1016/j.cub.2018.11.010](https://doi.org/10.1016/j.cub.2018.11.010)
  - A · article · unknown · folder `busch-2018`
  - For: Q009, E5, experiment library, findings 22 to 24
- [ ] **Schnell 2014.** Schnell B et al. Cellular mechanisms for integral feedback in visually guided behavior. *Proceedings of the National Academy of Sciences of the United States of America* 111(15):5700-5, 2014. [doi:10.1073/pnas.1400698111](https://doi.org/10.1073/pnas.1400698111)
  - A · article · open (PMC3992680) · folder `schnell-2014`
  - For: B6, D4, Q009, experiment library
- [ ] **Palmer 2022.** Emily H. Palmer et al. (a web search names Palmer, Omoto and Dickinson). The role of a population of descending neurons in the optomotor response in flying Drosophila. *bioRxiv*, 2022. [doi:10.1101/2022.12.05.519224](https://doi.org/10.1101/2022.12.05.519224)
  - A · preprint · open (bioRxiv) · folder `palmer-2022`
  - For: Q024, Q013, F7, experiment library, F4
- [ ] **Borst 2023.** Borst A, Groschner LN. How Flies See Motion. *Annual Review of Neuroscience* 46:17-37, 2023. [doi:10.1146/annurev-neuro-080422-111929](https://doi.org/10.1146/annurev-neuro-080422-111929)
  - B · review · unknown · folder `borst-2023`
  - For: E1, model
- [ ] **Joesch 2008.** Joesch M et al. Response properties of motion-sensitive visual interneurons in the lobula plate of Drosophila melanogaster. *Current Biology* 18(5):368-74, 2008. [doi:10.1016/j.cub.2008.02.022](https://doi.org/10.1016/j.cub.2008.02.022)
  - B · article · unknown · folder `joesch-2008`
  - For: E1, A7, Q023
- [ ] **Haikala 2013.** Haikala V et al. Optogenetic control of fly optomotor responses. *The Journal of Neuroscience* 33(34):13927-34, 2013. [doi:10.1523/jneurosci.0340-13.2013](https://doi.org/10.1523/JNEUROSCI.0340-13.2013)
  - B · article · open (PMC6618655) · folder `haikala-2013`
  - For: experiment library, Q009, Q006
- [ ] **Shinomiya 2022.** Shinomiya K et al. Neuronal circuits integrating visual motion information in Drosophila melanogaster. *Current Biology* 32(16):3529-3544.e2, 2022. [doi:10.1016/j.cub.2022.06.061](https://doi.org/10.1016/j.cub.2022.06.061)
  - B · article · unknown · folder `shinomiya-2022`
  - For: E1, E5, model
- [ ] **Mauss 2015.** Mauss AS et al. Neural Circuit to Integrate Opposing Motions in the Visual Field. *Cell* 162(2):351-362, 2015. [doi:10.1016/j.cell.2015.06.035](https://doi.org/10.1016/j.cell.2015.06.035)
  - B · article · unknown · folder `mauss-2015`
  - For: B5, A3, E1, experiment library
- [ ] **Suver 2016.** Suver MP et al. An Array of Descending Visual Interneurons Encoding Self-Motion in Drosophila. *The Journal of Neuroscience* 36(46):11768-11780, 2016. [doi:10.1523/jneurosci.2277-16.2016](https://doi.org/10.1523/JNEUROSCI.2277-16.2016)
  - B · article · open (PMC5125229) · folder `suver-2016`
  - For: F8 (pitch and roll have nothing connected), Q013, experiment library, F4

### 4.6. Connectome-constrained and task-trained models of the visual system

- [ ] **Cowley 2024.** Cowley BR et al. Mapping model units to visual neurons reveals population code for social behaviour. *Nature* 629(8014):1100-1108, 2024. [doi:10.1038/s41586-024-07451-8](https://doi.org/10.1038/s41586-024-07451-8)
  - B · article · open (PMC11136655) · folder `cowley-2024`
  - For: E2, experiment library, model
- [ ] **Zhou 2022.** Zhou B et al. Shallow neural networks trained to detect collisions recover features of visual loom-selective neurons. *eLife* 11, 2022. [doi:10.7554/elife.72067](https://doi.org/10.7554/eLife.72067)
  - B · article · open (PMC8849349) · folder `zhou-2022`
  - For: E2, model
- [ ] **Correig 2026.** Correig E et al. (the index gives only the first author). Structure alone supports efficient visual computation in the Drosophila visual system. *arXiv* 2610.10023, 2026. [arxiv.org/abs/2610.10023](https://arxiv.org/abs/2610.10023)
  - B · preprint · open (arXiv) · folder `correig-2026`
  - For: E3, L5, model

### 4.7. Visual projection neurons, features and escape

- [ ] **Klapoetke 2017.** Klapoetke NC et al. Ultra-selective looming detection from radial motion opponency. *Nature* 551(7679):237-241, 2017. [doi:10.1038/nature24626](https://doi.org/10.1038/nature24626)
  - A · article · open (PMC7457385) · folder `klapoetke-2017`
  - For: E2, E1, Q018, experiment library
- [ ] **Card 2008a.** Card G, Dickinson MH. Visually mediated motor planning in the escape response of Drosophila. *Current Biology* 18(17):1300-7, 2008. [doi:10.1016/j.cub.2008.07.094](https://doi.org/10.1016/j.cub.2008.07.094)
  - A · article · unknown · folder `card-2008a`
  - For: Q008, F5, Q030, experiment library. (Key has a "b" because the project already cites another Card et al. 2008.), experiment library, L8
- [ ] **Fotowat 2009.** Fotowat H et al. A novel neuronal pathway for visually guided escape in Drosophila melanogaster. *Journal of Neurophysiology* 102(2):875-85, 2009. [doi:10.1152/jn.00073.2009](https://doi.org/10.1152/jn.00073.2009)
  - A · article · open (PMC3817277) · folder `fotowat-2009`
  - For: F6, Q008, Q018, findings 29, experiment library, Q030, E2
- [ ] **Muijres 2014.** Muijres FT et al. Flies evade looming targets by executing rapid visually directed banked turns. *Science* 344(6180):172-7, 2014. [doi:10.1126/science.1248955](https://doi.org/10.1126/science.1248955)
  - A · article · unknown · folder `muijres-2014`
  - For: Q008, Q013, Q030, experiment library, G2
- [ ] **Turner 2022.** Turner MH et al. Visual and motor signatures of locomotion dynamically shape a population code for feature detection in Drosophila. *eLife* 11, 2022. [doi:10.7554/elife.82587](https://doi.org/10.7554/eLife.82587)
  - A · article · open (PMC9651947) · folder `turner-2022`
  - For: E4, E2, Q009
- [ ] **Williamson 2018.** Williamson WR et al. Tools for Rapid High-Resolution Behavioral Phenotyping of Automatically Isolated Drosophila. *Cell Reports* 25(6):1636-1649.e5, 2018. [doi:10.1016/j.celrep.2018.10.048](https://doi.org/10.1016/j.celrep.2018.10.048)
  - A · article · unknown · folder `williamson-2018`
  - For: Q008, F5, experiment library, arena standards, F6, Q030, plan phase 12
- [ ] **Schilling 2015.** Schilling T, Borst A. Local motion detectors are required for the computation of expansion flow-fields. *Biology Open* 4(9):1105-8, 2015. [doi:10.1242/bio.012690](https://doi.org/10.1242/bio.012690)
  - A · article · open (PMC4582123) · folder `schilling-2015`
  - For: E2, experiment library, Q020
- [ ] **Schnell 2017.** Schnell B, Ros IG, Dickinson MH. A Descending Neuron Correlated with the Rapid Steering Maneuvers of Flying Drosophila. *Current Biology* 27(8):1200-1205, 2017. [doi:10.1016/j.cub.2017.03.004](https://doi.org/10.1016/j.cub.2017.03.004)
  - A · article · open (PMC6309624) · folder `schnell-2017`
  - For: Q013, F4, experiment library
  - Data and code: https://doi.org/10.5061/dryad.n7v41 (Dryad, 'Data from: A descending neuron correlated with the rapid steering maneuvers of flying Drosophila'; seen in a web search, not opened)
- [ ] **Wu 2016.** Wu M et al. Visual projection neurons in the Drosophila lobula link feature detection to distinct behavioral programs. *eLife* 5, 2016. [doi:10.7554/elife.21022](https://doi.org/10.7554/eLife.21022)
  - B · article · open (PMC5293491) · folder `wu-2016`
  - For: experiment library, E2, Q008, Q027
- [ ] **Klapoetke 2022.** Klapoetke NC et al. A functionally ordered visual feature map in the Drosophila brain. *Neuron* 110(10):1700-1711.e6, 2022. [doi:10.1016/j.neuron.2022.02.013](https://doi.org/10.1016/j.neuron.2022.02.013)
  - B · article · unknown · folder `klapoetke-2022`
  - For: E2, experiment library
- [ ] **Keleş 2017.** Keleş MF, Frye MA. Object-Detecting Neurons in Drosophila. *Current Biology* 27(5):680-687, 2017. [doi:10.1016/j.cub.2017.01.012](https://doi.org/10.1016/j.cub.2017.01.012)
  - B · article · open (PMC5340600) · folder `keles-2017`
  - For: E2, experiment library
- [ ] **Ribeiro 2018.** Ribeiro IMA et al. Visual Projection Neurons Mediating Directed Courtship in Drosophila. *Cell* 174(3):607-621.e18, 2018. [doi:10.1016/j.cell.2018.06.020](https://doi.org/10.1016/j.cell.2018.06.020)
  - B · article · unknown · folder `ribeiro-2018`
  - For: experiment library, E2, D2
- [ ] **Zacarias 2018.** Zacarias R et al. Speed dependent descending control of freezing behavior in Drosophila melanogaster. *Nature Communications* 9(1):3697, 2018. [doi:10.1038/s41467-018-05875-1](https://doi.org/10.1038/s41467-018-05875-1)
  - B · article · open (PMC6135764) · folder `zacarias-2018`
  - For: experiment library, E2, D1, Q011, Q020, Q008
- [ ] **Morimoto 2020.** Morimoto MM et al. Spatial readout of visual looming in the central brain of Drosophila. *eLife* 9, 2020. [doi:10.7554/elife.57685](https://doi.org/10.7554/eLife.57685)
  - B · article · open (PMC7744102) · folder `morimoto-2020`
  - For: Q008, E2, E9 (the direction of a loom)
- [ ] **Tanaka 2020.** Tanaka R, Clark DA. Object-Displacement-Sensitive Visual Neurons Drive Freezing in Drosophila. *Current Biology* 30(13):2532-2550.e8, 2020. [doi:10.1016/j.cub.2020.04.068](https://doi.org/10.1016/j.cub.2020.04.068)
  - B · article · open (PMC8716191) · folder `tanaka-2020`
  - For: experiment library, E2, model
- [ ] **Dombrovski 2025.** Dombrovski M et al. Molecular gradients shape synaptic specificity of a visuomotor transformation. *Nature* 644(8076):453-462, 2025. [doi:10.1038/s41586-025-09037-4](https://doi.org/10.1038/s41586-025-09037-4)
  - B · article · open (PMC12350164) · folder `dombrovski-2025`
  - For: Q008, E2, E9, experiment library

### 4.8. Visually guided behaviour, quantified

- [ ] **Duistermars 2007.** Duistermars BJ et al. The spatial, temporal and contrast properties of expansion and rotation flight optomotor responses in Drosophila. *The Journal of Experimental Biology* 210(Pt 18):3218-27, 2007. [doi:10.1242/jeb.007807](https://doi.org/10.1242/jeb.007807)
  - A · article · unknown · folder `duistermars-2007`
  - For: Q009, E1, E5, L4, experiment library
- [ ] **Creamer 2018.** Creamer MS, Mano O, Clark DA. Visual Control of Walking Speed in Drosophila. *Neuron* 100(6):1460-1473.e6, 2018. [doi:10.1016/j.neuron.2018.10.028](https://doi.org/10.1016/j.neuron.2018.10.028)
  - A · article · open (PMC6405217) · folder `creamer-2018`
  - For: Q009, E4, E5, experiment library
- [ ] **Chiappe 2010.** Chiappe ME et al. Walking modulates speed sensitivity in Drosophila motion vision. *Current Biology* 20(16):1470-5, 2010. [doi:10.1016/j.cub.2010.06.072](https://doi.org/10.1016/j.cub.2010.06.072)
  - A · article · open (PMC4435946) · folder `chiappe-2010`
  - For: D4, Q009, E5, experiment library
- [ ] **Maimon 2010.** Maimon G, Straw AD, Dickinson MH. Active flight increases the gain of visual motion processing in Drosophila. *Nature Neuroscience* 13(3):393-9, 2010. [doi:10.1038/nn.2492](https://doi.org/10.1038/nn.2492)
  - A · article · unknown · folder `maimon-2010`
  - For: D4, Q009, experiment library, E5
- [ ] **Kim 2015.** Kim AJ, Fitzgerald JK, Maimon G. Cellular evidence for efference copy in Drosophila visuomotor processing. *Nature Neuroscience* 18(9):1247-55, 2015. [doi:10.1038/nn.4083](https://doi.org/10.1038/nn.4083)
  - A · article · open (PMC6327952) · folder `kim-2015`
  - For: E4, Q009, Q030
- [ ] **Fenk 2021.** Fenk LM, Kim AJ, Maimon G. Suppression of motion vision during course-changing, but not course-stabilizing, navigational turns. *Current Biology* 31(20):4608-4619.e3, 2021. [doi:10.1016/j.cub.2021.09.068](https://doi.org/10.1016/j.cub.2021.09.068)
  - A · article · unknown · folder `fenk-2021`
  - For: E4, Q009
- [ ] **Theobald 2010.** Theobald JC, Ringach DL, Frye MA. Dynamics of optomotor responses in Drosophila to perturbations in optic flow. *The Journal of Experimental Biology* 213(Pt 8):1366-75, 2010. [doi:10.1242/jeb.037945](https://doi.org/10.1242/jeb.037945)
  - A · article · open (PMC2846167) · folder `theobald-2010`
  - For: Q009, Q030, L8, experiment library
- [ ] **Cellini 2020.** Cellini B, Mongeau JM. Active vision shapes and coordinates flight motor responses in flies. *Proceedings of the National Academy of Sciences of the United States of America* 117(37):23085-23095, 2020. [doi:10.1073/pnas.1920846117](https://doi.org/10.1073/pnas.1920846117)
  - A · article · open (PMC7502703) · folder `cellini-2020`
  - For: Q030, G5, Q009
- [ ] **Gao 2008.** Gao S et al. The neural substrate of spectral preference in Drosophila. *Neuron* 60(2):328-42, 2008. [doi:10.1016/j.neuron.2008.08.010](https://doi.org/10.1016/j.neuron.2008.08.010)
  - A · article · open (PMC2665173) · folder `gao-2008`
  - For: E3, findings 30, experiment library
- [ ] **Currier 2023.** Currier TA, Pang MM, Clandinin TR. Visual processing in the fly, from photoreceptors to behavior. *Genetics* 224(2), 2023. [doi:10.1093/genetics/iyad064](https://doi.org/10.1093/genetics/iyad064)
  - B · review · open (PMC10213501) · folder `currier-2023`
  - For: E1 to E5, experiment library
- [ ] **Kim 2017a.** Kim AJ et al. Quantitative Predictions Orchestrate Visual Signaling in Drosophila. *Cell* 168(1-2):280-294.e12, 2017. [doi:10.1016/j.cell.2016.12.005](https://doi.org/10.1016/j.cell.2016.12.005)
  - B · article · open (PMC6320683) · folder `kim-2017a`
  - For: E4, G5, Q009
- [ ] **Tammero 2004.** Tammero LF, Frye MA, Dickinson MH. Spatial organization of visuomotor reflexes in Drosophila. *The Journal of Experimental Biology* 207(Pt 1):113-22, 2004. [doi:10.1242/jeb.00724](https://doi.org/10.1242/jeb.00724)
  - B · article · unknown · folder `tammero-2004`
  - For: Q009, E1, experiment library
- [ ] **Mano 2023.** Mano O et al. Long-timescale anti-directional rotation in Drosophila optomotor behavior. *eLife* 12, 2023. [doi:10.7554/elife.86076](https://doi.org/10.7554/eLife.86076)
  - B · article · open (PMC10522332) · folder `mano-2023`
  - For: Q009, E5, experiment library
- [ ] **Bahl 2013.** Bahl A et al. Object tracking in motion-blind flies. *Nature Neuroscience* 16(6):730-8, 2013. [doi:10.1038/nn.3386](https://doi.org/10.1038/nn.3386)
  - B · article · unknown · folder `bahl-2013`
  - For: experiment library, E1, E2, Q009
- [ ] **Maimon 2008.** Maimon G, Straw AD, Dickinson MH. A simple vision-based algorithm for decision making in flying Drosophila. *Current Biology* 18(6):464-70, 2008. [doi:10.1016/j.cub.2008.02.054](https://doi.org/10.1016/j.cub.2008.02.054)
  - B · article · unknown · folder `maimon-2008`
  - For: experiment library, E2
- [ ] **Ofstad 2011.** Ofstad TA, Zuker CS, Reiser MB. Visual place learning in Drosophila melanogaster. *Nature* 474(7350):204-7, 2011. [doi:10.1038/nature10131](https://doi.org/10.1038/nature10131)
  - B · article · open (PMC3169673) · folder `ofstad-2011`
  - For: D3, experiment library, J1, plan phase 9, plan phase 12
- [ ] **Giraldo 2018.** Giraldo YM et al. Sun Navigation Requires Compass Neurons in Drosophila. *Current Biology* 28(17):2845-2852.e4, 2018. [doi:10.1016/j.cub.2018.07.002](https://doi.org/10.1016/j.cub.2018.07.002)
  - B · article · open (PMC7301569) · folder `giraldo-2018`
  - For: experiment library, E3 (brightness as such reaches nothing)
- [ ] **Wernet 2011.** Wernet MF et al. Genetic dissection reveals two separate retinal substrates for polarization vision in Drosophila. *Current Biology* 22(1):12-20, 2011. [doi:10.1016/j.cub.2011.11.028](https://doi.org/10.1016/j.cub.2011.11.028)
  - B · article · open (PMC3258365) · folder `wernet-2011`
  - For: E3, experiment library, Q023
- [ ] **Geurten 2014.** Geurten BR et al. Saccadic body turns in walking Drosophila. *Frontiers in Behavioral Neuroscience* 8:365, 2014. [doi:10.3389/fnbeh.2014.00365](https://doi.org/10.3389/fnbeh.2014.00365)
  - B · article · open (PMC4205811) · folder `geurten-2014`
  - For: G5, G7, E4, experiment library, Q021, G4
- [ ] **Bender 2006.** Bender JA, Dickinson MH. Visual stimulation of saccades in magnetically tethered Drosophila. *The Journal of Experimental Biology* 209(Pt 16):3170-82, 2006. [doi:10.1242/jeb.02369](https://doi.org/10.1242/jeb.02369)
  - B · article · unknown · folder `bender-2006`
  - For: Q008, Q013, F4, Q030, experiment library
- [ ] **Mongeau 2017.** Mongeau JM, Frye MA. Drosophila Spatiotemporally Integrates Visual Signals to Control Saccades. *Current Biology* 27(19):2901-2914.e2, 2017. [doi:10.1016/j.cub.2017.08.035](https://doi.org/10.1016/j.cub.2017.08.035)
  - B · article · open (PMC5634948) · folder `mongeau-2017`
  - For: Q009, experiment library, model
- [ ] **Yamaguchi 2010.** Yamaguchi S, Desplan C, Heisenberg M. Contribution of photoreceptor subtypes to spectral wavelength preference in Drosophila. *Proceedings of the National Academy of Sciences of the United States of America* 107(12):5634-9, 2010. [doi:10.1073/pnas.0809398107](https://doi.org/10.1073/pnas.0809398107)
  - B · article · open (PMC2851746) · folder `yamaguchi-2010`
  - For: E3, A6, experiment library
- [ ] **Mronz 2008.** Mronz M, Lehmann FO. The free-flight response of Drosophila to motion of the visual environment. *The Journal of Experimental Biology* 211(Pt 13):2026-45, 2008. [doi:10.1242/jeb.008268](https://doi.org/10.1242/jeb.008268)
  - B · article · unknown · folder `mronz-2008`
  - For: Q009, experiment library, body, Q021, G4
- [ ] **Reiser 2012.** Reiser MB, Dickinson MH. Visual motion speed determines a behavioral switch from forward flight to expansion avoidance in Drosophila. *The Journal of Experimental Biology* 216(Pt 4):719-32, 2012. [doi:10.1242/jeb.074732](https://doi.org/10.1242/jeb.074732)
  - B · article · unknown · folder `reiser-2012`
  - For: E4, G5, Q009, experiment library

### 4.9. The central complex as far as vision drives it

- [ ] **Garner 2024.** Garner D et al. Connectomic reconstruction predicts visual features used for navigation. *Nature* 634(8032):181-190, 2024. [doi:10.1038/s41586-024-07967-z](https://doi.org/10.1038/s41586-024-07967-z)
  - A · article · open (PMC11446847) · folder `garner-2024`
  - For: Q023, A7, E3, model, experiment library
- [ ] **Seelig 2015.** Seelig JD, Jayaraman V. Neural dynamics for landmark orientation and angular path integration. *Nature* 521(7551):186-91, 2015. [doi:10.1038/nature14446](https://doi.org/10.1038/nature14446)
  - B · article · open (PMC4704792) · folder `seelig-2015`
  - For: B6, experiment library, model
- [ ] **Kim 2017b.** Kim SS et al. Ring attractor dynamics in the Drosophila central brain. *Science* 356(6340):849-853, 2017. [doi:10.1126/science.aal4835](https://doi.org/10.1126/science.aal4835)
  - B · article · unknown · folder `kim-2017b`
  - For: experiment library, B7, model. (Key has a "b" to keep it apart from Kim, Fenk, Lyu and Maimon 2017.)
- [ ] **Green 2019.** Green J et al. A neural heading estimate is compared with an internal goal to guide oriented navigation. *Nature Neuroscience* 22(9):1460-1468, 2019. [doi:10.1038/s41593-019-0444-x](https://doi.org/10.1038/s41593-019-0444-x)
  - B · article · open (PMC7688015) · folder `green-2019`
  - For: experiment library, D1
- [ ] **Westeinde 2024.** Westeinde EA et al. Transforming a head direction signal into a goal-oriented steering command. *Nature* 626(8000):819-826, 2024. [doi:10.1038/s41586-024-07039-2](https://doi.org/10.1038/s41586-024-07039-2)
  - B · article · open (PMC10881397) · folder `westeinde-2024`
  - For: Q006, experiment library, model. (PubMed also lists an author correction, Nature 639:E21, 2025.)
- [ ] **Hulse 2021.** Hulse BK et al. A connectome of the Drosophila central complex reveals network motifs suitable for flexible navigation and context-dependent action selection. *eLife* 10, 2021. [doi:10.7554/elife.66039](https://doi.org/10.7554/eLife.66039)
  - B · article · open (PMC9477501) · folder `hulse-2021`
  - For: A5, model
- [ ] **Seelig 2013.** Seelig JD, Jayaraman V. Feature detection and orientation tuning in the Drosophila central complex. *Nature* 503(7475):262-6, 2013. [doi:10.1038/nature12601](https://doi.org/10.1038/nature12601)
  - B · article · open (PMC3830704) · folder `seelig-2013`
  - For: E3, D4, experiment library

### 4.10. Stimulus and arena standards

- [ ] **Isaacson 2022.** Isaacson M et al. A high-speed, modular display system for diverse neuroscience applications. *bioRxiv*, 2022. [doi:10.1101/2022.08.02.502550](https://doi.org/10.1101/2022.08.02.502550)
  - A · preprint · open (bioRxiv) · folder `isaacson-2022`
  - For: Q009, E2, Q030, experiment library, arena standards
  - Data and code: https://reiserlab.github.io/Modular-LED-Display (the laboratory's documentation site for the display system, found by web search; not opened)
- [ ] **Reiser 2007.** Reiser MB, Dickinson MH. A modular display system for insect behavioral neuroscience. *Journal of Neuroscience Methods* 167(2):127-39, 2007. [doi:10.1016/j.jneumeth.2007.07.019](https://doi.org/10.1016/j.jneumeth.2007.07.019)
  - B · article · unknown · folder `reiser-2007`
  - For: Q009, experiment library, arena standards
- [ ] **Moore 2014.** Moore RJ et al. FicTrac: a visual method for tracking spherical motion and generating fictive animal paths. *Journal of Neuroscience Methods* 225:106-19, 2014. [doi:10.1016/j.jneumeth.2014.01.010](https://doi.org/10.1016/j.jneumeth.2014.01.010)
  - C · article · unknown · folder `moore-2014`
  - For: Q009, experiment library, arena standards

## 5. Legs, walking, the nerve cord and the body

### 5.1. Leg muscles and motor neurons

- [ ] **Baek 2009.** Baek M, Mann RS. Lineage and birth date specify motor neuron targeting and dendritic architecture in adult Drosophila. *J Neurosci* 29(21):6904-16, 2009. [doi:10.1523/jneurosci.1585-09.2009](https://doi.org/10.1523/JNEUROSCI.1585-09.2009)
  - A · article · open (PMC6665603) · folder `baek-2009`
  - For: Q028, A9
- [ ] **Soler 2004.** Soler C et al. Coordinated development of muscles and tendons of the Drosophila leg. *Development* 131(24):6041-51, 2004. [doi:10.1242/dev.01527](https://doi.org/10.1242/dev.01527)
  - A · article · unknown · folder `soler-2004`
  - For: Q028, H5, body
- [ ] **Özdil 2025.** Özdil PG et al. Musculoskeletal simulation of limb movement biomechanics in Drosophila melanogaster. *arXiv* 2509.06426, 2025 (a search result lists it at ICLR 2026). [arxiv.org/abs/2509.06426](https://arxiv.org/abs/2509.06426)
  - A · preprint · open (arXiv) · folder `ozdil-2025`
  - For: Q028, H4, H5, body
- [ ] **Brierley 2012.** Brierley DJ et al. Developmental origins and architecture of Drosophila leg motoneurons. *J Comp Neurol* 520(8):1629-49, 2012. [doi:10.1002/cne.23003](https://doi.org/10.1002/cne.23003)
  - B · article · unknown · folder `brierley-2012`
  - For: Q028, A9
- [ ] **Kuan 2020.** Kuan AT, Phelps JS, Thomas LA, Nguyen TM, Han J, Chen CL, Azevedo AW, et al. (12 authors; last authors Pacureanu A, Lee WA). Dense neuronal reconstruction through X-ray holographic nano-tomography. *Nat Neurosci* 23(12):1637-1643, 2020. [doi:10.1038/s41593-020-0704-9](https://doi.org/10.1038/s41593-020-0704-9)
  - B · article · open (PMC8354006) · folder `kuan-2020`
  - For: Q028, H5, E8
- [ ] **Sustar 2026.** Sustar A et al. Glutamate receptor composition at Drosophila neuromuscular junctions depends on developmental stage and muscle identity. *eLife* 15, 2026. [doi:10.7554/elife.111371](https://doi.org/10.7554/eLife.111371)
  - B · article · open (PMC13722416; eLife) · folder `sustar-2026`
  - For: Q028, H4
- [ ] **Hooper 2009.** Hooper SL et al. Neural control of unloaded leg posture and of leg swing in stick insect, cockroach, and mouse differs from that in larger animals. *J Neurosci* 29(13):4109-19, 2009. [doi:10.1523/jneurosci.5510-08.2009](https://doi.org/10.1523/JNEUROSCI.5510-08.2009)
  - B · article · open (PMC6665391) · folder `hooper-2009`
  - For: H4, H8, I1, body
- [ ] **Ache 2013.** Ache JM, Matheson T. Passive joint forces are tuned to limb use in insects and drive movements without motor activity. *Curr Biol* 23(15):1418-26, 2013. [doi:10.1016/j.cub.2013.06.024](https://doi.org/10.1016/j.cub.2013.06.024)
  - B · article · open (PMC3739007) · folder `ache-2013`
  - For: H7, H8, body
- [ ] **Guschlbauer 2007.** Guschlbauer C, Scharstein H, Büschges A. The extensor tibiae muscle of the stick insect: biomechanical properties of an insect walking leg muscle. *J Exp Biol* 210(Pt 6):1092-108, 2007. [doi:10.1242/jeb.02729](https://doi.org/10.1242/jeb.02729)
  - B · article · unknown · folder `guschlbauer-2007`
  - For: Q028, H4
- [ ] **Enriquez 2015.** Enriquez J et al. Specification of individual adult motor neuron morphologies by combinatorial transcription factor codes. *Neuron* 86(4):955-970, 2015. [doi:10.1016/j.neuron.2015.04.011](https://doi.org/10.1016/j.neuron.2015.04.011)
  - C · article · open (PMC4441546) · folder `enriquez-2015`
  - For: Q028, experiment library

### 5.2. Leg mechanics and kinematics

- [ ] **Ispizua 2026.** Ispizua JI, Abe ETT, Yan J, Othayoth R, Sawtelle S, Atkins F, Shiozaki HM, et al. (16 authors; last authors Tuthill JC, Johnson RE). Whole-body 3D kinematics of freely behaving Drosophila. *bioRxiv*, 2026. [doi:10.64898/2026.05.03.722293](https://doi.org/10.64898/2026.05.03.722293)
  - A · preprint · open (PMC13174342; bioRxiv) · folder `ispizua-2026`
  - For: Q028, Q029, H7, M3, body
- [ ] **Karashchuk 2021.** Karashchuk P et al. Anipose: A toolkit for robust markerless 3D pose estimation. *Cell Rep* 36(13):109730, 2021. [doi:10.1016/j.celrep.2021.109730](https://doi.org/10.1016/j.celrep.2021.109730)
  - A · article · open (PMC8498918) · folder `karashchuk-2021`
  - For: Q028, H5, H15, body
  - Data and code: <https://datadryad.org/dataset/doi:10.5061/dryad.nzs7h44s4> (search result: "Fly and mouse tracking models and kinematics related to Anipose toolkit paper", with `flyangles-dataset.zip`, 3D kinematics from 39 wild-type Berlin flies; not opened)
- [ ] **Pratt 2024.** Pratt BG et al. Miniature linear and split-belt treadmills reveal mechanisms of adaptive motor control in walking Drosophila. *Curr Biol* 34(19):4368-4381.e5, 2024. [doi:10.1016/j.cub.2024.08.006](https://doi.org/10.1016/j.cub.2024.08.006)
  - A · article · open (PMC11461123) · folder `pratt-2024`
  - For: Q028, E8, experiment library
  - Data and code: <https://datadryad.org/dataset/doi:10.5061/dryad.mpg4f4r73> (search result: tracked keypoints of treadmill, freely and tethered walking flies; not opened)
- [ ] **Haustein 2024.** Haustein M et al. A leg model based on anatomical landmarks to study 3D joint kinematics of walking in Drosophila melanogaster. *Front Bioeng Biotechnol* 12:1357598, 2024. [doi:10.3389/fbioe.2024.1357598](https://doi.org/10.3389/fbioe.2024.1357598)
  - A · article · open (PMC11233710) · folder `haustein-2024`
  - For: Q028, H2, H7, H15, body
- [ ] **Ono 2025.** Nozomi Ono et al. Bi-Axial Micro Force Plate Utilizing Dual Laser Displacement Meters for Ground Reaction Force Measurement in Fruit Flies. *IEEE Sensors Journal*, 2025. [consensus.app/papers/details/w:bc83c714-dc03-4ca1-abe3-1f44e2396299/?utm_source=claude_desktop](https://consensus.app/papers/details/w:bc83c714-dc03-4ca1-abe3-1f44e2396299/?utm_source=claude_desktop)
  - A · article · unknown · folder `ono-2025`
  - For: I1, H8, M3, body
- [ ] **Ono 2026a.** Nozomi Ono et al. Ground reaction force measurement of fruit flies using a tilt-adjustable biaxial micro force plate. *Mechanical Engineering Journal*, 2026. [consensus.app/papers/details/w:04ad66c7-84bb-4f65-ad36-10aa447c2d09/?utm_source=claude_desktop](https://consensus.app/papers/details/w:04ad66c7-84bb-4f65-ad36-10aa447c2d09/?utm_source=claude_desktop)
  - B · article · unknown · folder `ono-2026a`
  - For: H9, I1, body
- [ ] **Sugimoto 2022.** Takumi Sugimoto et al. Measurement method of a microspring-supported force plate with an external laser displacement meter. *Measurement Science and Technology*, 2022. [consensus.app/papers/details/w:3ae2ca37-711f-432f-b6d0-d942b6898830/?utm_source=claude_desktop](https://consensus.app/papers/details/w:3ae2ca37-711f-432f-b6d0-d942b6898830/?utm_source=claude_desktop)
  - B · article · unknown · folder `sugimoto-2022`
  - For: Q021, Q029, A2
- [ ] **Ramdya 2017.** Ramdya P et al. Climbing favours the tripod gait over alternative faster insect gaits. *Nat Commun* 8:14494, 2017. [doi:10.1038/ncomms14494](https://doi.org/10.1038/ncomms14494)
  - B · article · open (PMC5321742) · folder `ramdya-2017`
  - For: H9, G1, experiment library, body
- [ ] **Hüsken 2015.** Hüsken M, Hufnagel K, Mende K, Appel E, Meyer H, Peisker H, Tögel M, et al. (11 authors; last authors Gorb SN, Paululat A). Adhesive pad differentiation in Drosophila melanogaster depends on the Polycomb group gene Su(z)2. *J Exp Biol* 218(Pt 8):1159-65, 2015. [doi:10.1242/jeb.108332](https://doi.org/10.1242/jeb.108332)
  - B · article · unknown · folder `husken-2015`
  - For: H9, body
- [ ] **Chun 2021.** Chun C, Biswas T, Bhandawat V. Drosophila uses a tripod gait across all walking speeds, and the geometry of the tripod is important for speed control. *eLife* 10, 2021. [doi:10.7554/elife.65878](https://doi.org/10.7554/eLife.65878)
  - B · article · open (PMC7932689; eLife) · folder `chun-2021`
  - For: G1, G7, H8, body
- [ ] **Wang-Chen 2026a.** Wang-Chen S et al. Precise kinematic and muscle recording in freely behaving flies enabled by closed-loop tracking and annotation-free pose estimation. *bioRxiv*, 2026. [www.epfl.ch/labs/ramdya-lab/wp-content/uploads/2026/03/WangChen_Spotlight_bioRxiv_v1.pdf](https://www.epfl.ch/labs/ramdya-lab/wp-content/uploads/2026/03/WangChen_Spotlight_bioRxiv_v1.pdf)
  - B · preprint · open (laboratory page; no DOI was returned by any tool) · folder `wang-chen-2026a`
  - For: Q028, H5, H6

### 5.3. Walking behaviour, quantified

- [ ] **Strauss 1990.** Strauss R, Heisenberg M. Coordination of legs during straight walking and turning in Drosophila melanogaster. *J Comp Physiol A* 167(3):403-12, 1990. [doi:10.1007/bf00192575](https://doi.org/10.1007/BF00192575)
  - A · article · unknown; no PMC id in PubMed · folder `strauss-1990`
  - For: Q021, G1, G4, G7
- [ ] **Mendes 2013.** Mendes CS et al. Quantification of gait parameters in freely walking wild type and sensory deprived Drosophila melanogaster. *eLife* 2:e00231, 2013. [doi:10.7554/elife.00231](https://doi.org/10.7554/eLife.00231)
  - A · article · open (PMC3545443; eLife) · folder `mendes-2013`
  - For: Q021, G4, G7, E8, experiment library
- [ ] **DeAngelis 2019.** DeAngelis BD, Zavatone-Veth JA, Clark DA. The manifold structure of limb coordination in walking Drosophila. *eLife* 8, 2019. [doi:10.7554/elife.46409](https://doi.org/10.7554/eLife.46409)
  - A · article · open (PMC6598772; eLife) · folder `deangelis-2019`
  - For: Q021, G1, G4, G7
  - Data and code: <https://doi.org/10.5061/dryad.3p9h20r> (search result: "Data from: The manifold structure of limb coordination in walking Drosophila"; not opened)
- [ ] **Wosnitza 2013.** Wosnitza A et al. Inter-leg coordination in the control of walking speed in Drosophila. *J Exp Biol* 216(Pt 3):480-91, 2013. [doi:10.1242/jeb.078139](https://doi.org/10.1242/jeb.078139)
  - A · article · unknown · folder `wosnitza-2013`
  - For: Q021, G1, G7
- [ ] **Szczecinski 2018.** Szczecinski NS et al. Static stability predicts the continuum of interleg coordination patterns in Drosophila. *J Exp Biol* 221(Pt 22), 2018. [doi:10.1242/jeb.189142](https://doi.org/10.1242/jeb.189142)
  - B · article · unknown · folder `szczecinski-2018`
  - For: G1, model
- [ ] **Godesberg 2024.** Godesberg V, Bockemühl T, Büschges A. Natural variability and individuality of walking behavior in Drosophila. *J Exp Biol* 227(22), 2024. [doi:10.1242/jeb.247878](https://doi.org/10.1242/jeb.247878)
  - B · article · open (PMC11607691) · folder `godesberg-2024`
  - For: L1, L2, body
- [ ] **York 2022.** York RA, Brezovec LE, Coughlan J, Herbst S, Krieger A, Lee SY, Pratt B, et al. (13 authors; last authors Tuthill JC, Clandinin TR). The evolutionary trajectory of drosophilid walking. *Curr Biol* 32(14):3005-3015.e6, 2022. [doi:10.1016/j.cub.2022.05.039](https://doi.org/10.1016/j.cub.2022.05.039)
  - B · article · open (PMC9329251) · folder `york-2022`
  - For: Q021, D1, experiment library
  - Data and code: <https://datadryad.org/dataset/doi:10.5061/dryad.z8w9ghxfc> (search result; not opened)
- [ ] **Katsov 2017.** Katsov AY et al. Dynamic structure of locomotor behavior in walking fruit flies. *eLife* 6, 2017. [doi:10.7554/elife.26410](https://doi.org/10.7554/eLife.26410)
  - B · article · open (PMC5526672; eLife) · folder `katsov-2017`
  - For: experiment library, D1
  - Data and code: <https://doi.org/10.5061/dryad.854j2> (the Dryad DOI appeared in a search result through a library proxy; not opened)
- [ ] **Martin 2004.** Martin JR. A portrait of locomotor behaviour in Drosophila determined by a video-tracking paradigm. *Behav Processes* 67(2):207-19, 2004. [doi:10.1016/j.beproc.2004.04.003](https://doi.org/10.1016/j.beproc.2004.04.003)
  - B · article · unknown; no PMC id in PubMed · folder `martin-2004`
  - For: D1, Q016, Q021
- [ ] **Gattuso 2025.** Gattuso HC et al. Inhibitory control explains locomotor statistics in walking Drosophila. *Proc Natl Acad Sci U S A* 122(16):e2407626122, 2025. [doi:10.1073/pnas.2407626122](https://doi.org/10.1073/pnas.2407626122)
  - B · article · open (PMC12037020) · folder `gattuso-2025`
  - For: Q006, Q011, experiment library, model

### 5.4. Leg mechanosensation

- [ ] **Mamiya 2023.** Mamiya A, Sustar A, Siwanowicz I, Qi Y, Lu TC, Gurung P, Chen C, et al. (14 authors; last authors Mhatre N, Tuthill JC). Biomechanical origins of proprioceptor feature selectivity and topographic maps in the Drosophila leg. *Neuron* 111(20):3230-3243.e14, 2023. [doi:10.1016/j.neuron.2023.07.009](https://doi.org/10.1016/j.neuron.2023.07.009)
  - A · article · open (PMC10644877) · folder `mamiya-2023`
  - For: E8, E9, Q028, model
- [ ] **Dallmann 2025.** Dallmann CJ et al. Selective presynaptic inhibition of leg proprioception in behaving Drosophila. *Nature* 647(8089):445-453, 2025. [doi:10.1038/s41586-025-09554-2](https://doi.org/10.1038/s41586-025-09554-2)
  - A · article · open (PMC13070307) · folder `dallmann-2025`
  - For: E8, B3, B4, Q002, model
- [ ] **Pratt 2026.** Pratt BG et al. Proprioceptive limit detectors contribute to sensorimotor control of the Drosophila leg. *Nat Commun* 17(1), 2026. [doi:10.1038/s41467-026-69333-z](https://doi.org/10.1038/s41467-026-69333-z)
  - A · article · open (PMC13009157) · folder `pratt-2026`
  - For: E9, Q028, experiment library
  - Data and code: <https://datadryad.org/dataset/doi:10.5061/dryad.fxpnvx153> (search result, under the preprint's title; not opened)
- [ ] **Custódio 2026.** Ricardo Duarte Custódio et al. Role of leg campaniform sensilla proprioceptive feedback in Drosophila melanogaster adaptive walking. *bioRxiv*, 2026. [consensus.app/papers/details/w:75394bb3-5d39-4660-a957-854746b5cd03/?utm_source=claude_desktop](https://consensus.app/papers/details/w:75394bb3-5d39-4660-a957-854746b5cd03/?utm_source=claude_desktop)
  - A · preprint · open (bioRxiv; no DOI was returned by any tool) · folder `custodio-2026`
  - For: E9, Q002, experiment library
- [ ] **Elabbady 2026.** Elabbady L et al. A central somatotopic map of the fly leg supports spatially targeted grooming. *Curr Biol* 36(9):2192-2206.e4, 2026. [doi:10.1016/j.cub.2026.03.045](https://doi.org/10.1016/j.cub.2026.03.045)
  - A · article · open (PMC13078724) · folder `elabbady-2026`
  - For: Q010, Q002, E6, experiment library, Q028
- [ ] **Chen 2021.** Chen C et al. Functional architecture of neural circuits for leg proprioception in Drosophila. *Curr Biol* 31(23):5163-5175.e7, 2021. [doi:10.1016/j.cub.2021.09.035](https://doi.org/10.1016/j.cub.2021.09.035)
  - B · article · open (PMC8665017) · folder `chen-2021`
  - For: E8, model, experiment library
- [ ] **Lee 2025.** Lee SJ et al. Divergent neural circuits for proprioceptive and exteroceptive sensing of the Drosophila leg. *Nat Commun* 16(1):4105, 2025. [doi:10.1038/s41467-025-59302-3](https://doi.org/10.1038/s41467-025-59302-3)
  - B · article · open (PMC12048489) · folder `lee-2025`
  - For: E8, A4, Q002
- [ ] **Dinges 2021.** Dinges GF et al. Location and arrangement of campaniform sensilla in Drosophila melanogaster. *J Comp Neurol* 529(4):905-925, 2021. [doi:10.1002/cne.24987](https://doi.org/10.1002/cne.24987)
  - B · article · unknown · folder `dinges-2021`
  - For: E9, Q002
- [ ] **Saltin 2025.** Saltin BD et al. A parametric finite element model of leg campaniform sensilla in Drosophila to study campaniform sensilla location and arrangement. *J R Soc Interface* 22(226):20240559, 2025. [doi:10.1098/rsif.2024.0559](https://doi.org/10.1098/rsif.2024.0559)
  - B · article · open (PMC12056673) · folder `saltin-2025`
  - For: E9, Q002, model
- [ ] **Chockley 2022.** Chockley AS et al. Subsets of leg proprioceptors influence leg kinematics but not interleg coordination in Drosophila melanogaster walking. *J Exp Biol* 225(20), 2022. [doi:10.1242/jeb.244245](https://doi.org/10.1242/jeb.244245)
  - B · article · unknown · folder `chockley-2022`
  - For: E8, experiment library
- [ ] **Medeiros 2024.** Medeiros AM et al. Mechanosensory bristles mediate avoidance behavior by triggering sustained local motor activity in Drosophila melanogaster. *Curr Biol* 34(13):2812-2830.e5, 2024. [doi:10.1016/j.cub.2024.05.021](https://doi.org/10.1016/j.cub.2024.05.021)
  - B · article · unknown; no PMC id in PubMed · folder `medeiros-2024`
  - For: Q002, Q010, experiment library, and the open item in `references.md`
- [ ] **Tsubouchi 2017.** Tsubouchi A et al. Topological and modality-specific representation of somatosensory information in the fly brain. *Science* 358(6363):615-623, 2017. [doi:10.1126/science.aan4428](https://doi.org/10.1126/science.aan4428)
  - B · article · unknown; no PMC id in PubMed · folder `tsubouchi-2017`
  - For: Q002, Q003, E6, E8, E9
- [ ] **Höltje 2003.** Höltje M, Hustert R. Rapid mechano-sensory pathways code leg impact and elicit very rapid reflexes in insects. *J Exp Biol* 206(Pt 16):2715-24, 2003. [doi:10.1242/jeb.00492](https://doi.org/10.1242/jeb.00492)
  - B · article · unknown · folder `holtje-2003`
  - For: Q030, K1, Q028
- [ ] **Tuthill 2016.** Tuthill JC, Wilson RI. Mechanosensation and Adaptive Motor Control in Insects. *Curr Biol* 26(20):R1022-R1038, 2016. [doi:10.1016/j.cub.2016.06.070](https://doi.org/10.1016/j.cub.2016.06.070)
  - B · review · open (PMC5120761) · folder `tuthill-2016`
  - For: Q030, E8, E9

### 5.5. Nerve cord circuits for walking

- [ ] **Bidaye 2026.** Bidaye SS et al. Central versus peripheral neural control of a coordinated walking pattern in Drosophila. *bioRxiv*, 2026. [doi:10.64898/2026.04.29.721658](https://doi.org/10.64898/2026.04.29.721658)
  - A · preprint · open (bioRxiv) · folder `bidaye-2026`
  - For: Q011, Q002, Q028, experiment library
- [ ] **Kuo 2026.** Kuo TW et al. Sticking the landing: leg mechanosensory feedback coordinates the transition from flight to landing. *bioRxiv*, 2026. [doi:10.64898/2026.09.14.751322](https://doi.org/10.64898/2026.09.14.751322)
  - A · preprint · open (PMC13596260; bioRxiv) · folder `kuo-2026`
  - For: Q002, Q003, Q020, E6, references.md
- [ ] **Berendes 2016.** Berendes V et al. Speed-dependent interplay between local pattern-generating activity and sensory signals during walking in Drosophila. *J Exp Biol* 219(Pt 23):3781-3793, 2016. [doi:10.1242/jeb.146720](https://doi.org/10.1242/jeb.146720)
  - B · article · unknown · folder `berendes-2016`
  - For: Q028, model
- [ ] **Gowda 2018.** Gowda SBM et al. GABAergic inhibition of leg motoneurons is required for normal walking behavior in freely moving Drosophila. *Proc Natl Acad Sci U S A* 115(9):E2115-E2124, 2018. [doi:10.1073/pnas.1713869115](https://doi.org/10.1073/pnas.1713869115)
  - B · article · open (PMC5834679) · folder `gowda-2018`
  - For: B5, Q028, experiment library
- [ ] **Syed 2026.** Syed DS, Ravbar P, Simpson JH. Inhibitory circuits control leg movements during Drosophila grooming. *eLife* 14, 2026. [doi:10.7554/elife.106446](https://doi.org/10.7554/eLife.106446)
  - B · article · open (PMC12844901; eLife) · folder `syed-2026`
  - For: Q028, model, experiment library
- [ ] **Harris 2015.** Harris RM et al. Neuron hemilineages provide the functional ground plan for the Drosophila ventral nervous system. *eLife* 4, 2015. [doi:10.7554/elife.04493](https://doi.org/10.7554/eLife.04493)
  - B · article · open (PMC4525104; eLife) · folder `harris-2015`
  - For: experiment library, model, Q028, L3
- [ ] **Bidaye 2018.** Bidaye SS, Bockemühl T, Büschges A. Six-legged walking in insects: how CPGs, peripheral feedback, and descending signals generate coordinated and adaptive motor rhythms. *J Neurophysiol* 119(2):459-475, 2018. [doi:10.1152/jn.00658.2017](https://doi.org/10.1152/jn.00658.2017)
  - B · review · unknown · folder `bidaye-2018`
  - For: Q028, plan phase 8 step 4
- [ ] **Büschges 1995.** Büschges A, Wolf H. Nonspiking local interneurons in insect leg motor control. I. Common layout and species-specific response properties of femur-tibia joint control pathways in stick insect and locust. *J Neurophysiol* 73(5):1843-60, 1995. [doi:10.1152/jn.1995.73.5.1843](https://doi.org/10.1152/jn.1995.73.5.1843)
  - B · article · unknown; no PMC id in PubMed · folder `buschges-1995`
  - For: B2, plan phase 8 step 4
- [ ] **Ruthe 2024.** Ruthe A, Mantziaris C, Büschges A. The synaptic drive of central pattern-generating networks to leg motor neurons of a walking insect is motor neuron pool specific. *Curr Biol* 34(4):910-915.e2, 2024. [doi:10.1016/j.cub.2024.01.026](https://doi.org/10.1016/j.cub.2024.01.026)
  - C · article · unknown; no PMC id in PubMed · folder `ruthe-2024`
  - For: Q028, model

### 5.6. Descending control of walking

- [ ] **Bidaye 2020.** Bidaye SS et al. Two Brain Pathways Initiate Distinct Forward Walking Programs in Drosophila. *Neuron* 108(3):469-485.e8, 2020. [doi:10.1016/j.neuron.2020.07.032](https://doi.org/10.1016/j.neuron.2020.07.032)
  - A · article · open (PMC9435592) · folder `bidaye-2020`
  - For: Q011, Q019, D1, experiment library
- [ ] **Dallmann 2026.** Dallmann CJ et al. A dedicated brain circuit controls forward walking in Drosophila. *bioRxiv*, 2026. [doi:10.64898/2026.01.04.697356](https://doi.org/10.64898/2026.01.04.697356)
  - A · preprint · open (bioRxiv) · folder `dallmann-2026`
  - For: D1, Q016, Q011, D4, experiment library
- [ ] **Yang 2024.** Yang HH et al. Fine-grained descending control of steering in walking Drosophila. *Cell* 187(22):6290-6308.e27, 2024. [doi:10.1016/j.cell.2024.08.033](https://doi.org/10.1016/j.cell.2024.08.033)
  - A · article · open (PMC12778575) · folder `yang-2024`
  - For: Q006, F3, G7, experiment library
- [ ] **Rayshubskiy 2025.** Rayshubskiy A et al. Neural circuit mechanisms for steering control in walking Drosophila. *eLife* 13, 2025. [doi:10.7554/elife.102230](https://doi.org/10.7554/eLife.102230)
  - A · article · open (PMC12279373; eLife) · folder `rayshubskiy-2025`
  - For: Q006, F3, experiment library
- [ ] **Feng 2020.** Feng K et al. Distributed control of motor circuits for backward walking in Drosophila. *Nat Commun* 11(1):6166, 2020. [doi:10.1038/s41467-020-19936-x](https://doi.org/10.1038/s41467-020-19936-x)
  - A · article · open (PMC7710706) · folder `feng-2020`
  - For: Q028, experiment library
- [ ] **Bidaye 2014.** Bidaye SS et al. Neuronal control of Drosophila walking direction. *Science* 344(6179):97-101, 2014. [doi:10.1126/science.1249964](https://doi.org/10.1126/science.1249964)
  - B · article · unknown; no PMC id in PubMed · folder `bidaye-2014`
  - For: experiment library, Q011
- [ ] **Sen 2019.** Sen R, Wang K, Dickson BJ. TwoLumps Ascending Neurons Mediate Touch-Evoked Reversal of Walking Direction in Drosophila. *Curr Biol* 29(24):4337-4344.e5, 2019. [doi:10.1016/j.cub.2019.11.004](https://doi.org/10.1016/j.cub.2019.11.004)
  - B · article · unknown; no PMC id in PubMed · folder `sen-2019`
  - For: Q010, experiment library, Q007, findings 5
- [ ] **Braun 2024.** Braun J et al. Descending networks transform command signals into population motor control. *Nature* 630(8017):686-694, 2024. [doi:10.1038/s41586-024-07523-9](https://doi.org/10.1038/s41586-024-07523-9)
  - B · article · open (PMC11186778) · folder `braun-2024`
  - For: Q011, Q014, experiment library
- [ ] **Simpson 2024.** Simpson JH. Descending control of motor sequences in Drosophila. *Curr Opin Neurobiol* 84:102822, 2024. [doi:10.1016/j.conb.2023.102822](https://doi.org/10.1016/j.conb.2023.102822)
  - C · review · open (PMC11215313) · folder `simpson-2024`
  - For: experiment library, F8

### 5.7. Whole-body models and embodied simulation

- [ ] **Vaxenburg 2025.** Vaxenburg R et al. Whole-body physics simulation of fruit fly locomotion. *Nature* 643(8074):1312-1320, 2025. [doi:10.1038/s41586-025-09029-4](https://doi.org/10.1038/s41586-025-09029-4)
  - A · article · open (PMC12310536) · folder `vaxenburg-2025` · cited by the project as Vaxenburg et al. 2025, on less than its full text
  - For: Q029, Q021, A2, H7, H9, I3
  - Data and code: <https://github.com/TuragaLab/flybody> (page opened: Apache-2.0; the front page gives no data deposit and does not state the sex)
- [ ] **Lobato-Rios 2022.** Lobato-Rios V et al. NeuroMechFly, a neuromechanical model of adult Drosophila melanogaster. *Nat Methods* 19(5):620-627, 2022. [doi:10.1038/s41592-022-01466-7](https://doi.org/10.1038/s41592-022-01466-7)
  - A · article · unknown (no PMC id given) · folder `lobato-rios-2022`
  - For: Q028, H4, H5, H15, body
- [ ] **Guan 2026.** Guan I et al. How much of fly walking is written in the wiring? *arXiv* 2609.38665, 2026. [arxiv.org/abs/2609.38665](https://arxiv.org/abs/2609.38665)
  - A · preprint · open (arXiv) · folder `guan-2026`
  - For: Q028, L5, model
- [ ] **Jin 2026.** Jin Z et al. Whole-Brain Connectomic Graph Model Enables Whole-Body Locomotion Control in Fruit Fly. *arXiv* 2602.17997, 2026. [arxiv.org/abs/2602.17997](https://arxiv.org/abs/2602.17997)
  - C · preprint · open (arXiv) · folder `jin-2026`
  - For: model
- [ ] **Wang-Chen 2026b.** Wang-Chen S, Ramdya P. The embodied brain: Bridging the brain, body, and behavior with biorealistic neuromechanical models. *arXiv* 2601.08056, 2026. [arxiv.org/abs/2601.08056](https://arxiv.org/abs/2601.08056)
  - C · review · open (arXiv) · folder `wang-chen-2026b`
  - For: model, body

### 5.8. The body as an animal

- [ ] **David 2003.** David JR et al. Genetic variability of sexual size dimorphism in a natural population of Drosophila melanogaster: an isofemale-line approach. *J Genet* 82(3):79-88, 2003. [doi:10.1007/bf02715810](https://doi.org/10.1007/BF02715810)
  - A · article · unknown · folder `david-2003`
  - For: Q029 (H1, H2), A2
- [ ] **Rossoni 2025.** Daniela M. Rossoni et al. Appendometer: A system for simultaneous, high-throughput morphometry of Drosophila legs and wings. *bioRxiv*, 2025. [doi:10.1101/2025.01.21.634122](https://doi.org/10.1101/2025.01.21.634122)
  - A · preprint · open (bioRxiv) · folder `rossoni-2025`
  - For: Q029, A2, body
- [ ] **Testa 2013.** Testa ND, Ghosh SM, Shingleton AW. Sex-specific weight loss mediates sexual size dimorphism in Drosophila melanogaster. *PLoS One* 8(3):e58936, 2013. [doi:10.1371/journal.pone.0058936](https://doi.org/10.1371/journal.pone.0058936)
  - B · article · open (PMC3610704) · folder `testa-2013`
  - For: Q029, Q021, A2
- [ ] **Ono 2026b.** Ono N et al. A high-precision force plate method for long-term mass monitoring of fruit flies under controlled temperature and humidity. *J Exp Biol* 229(21), 2026. [doi:10.1242/jeb.252725](https://doi.org/10.1242/jeb.252725)
  - B · article · unknown · folder `ono-2026b`
  - For: Q029, Q021, G3
- [ ] **Ng 2008.** Ng CS, Kopp A. Sex combs are important for male mating success in Drosophila melanogaster. *Behav Genet* 38(2):195-201, 2008. [doi:10.1007/s10519-008-9190-7](https://doi.org/10.1007/s10519-008-9190-7)
  - C · article · unknown; no PMC id in PubMed · folder `ng-2008`
  - For: A2, Q029

### 5.9. Other things the legs do: grooming, tapping, jumping

- [ ] **Zumstein 2004.** Zumstein N et al. Distance and force production during jumping in wild-type and mutant Drosophila melanogaster. *J Exp Biol* 207(Pt 20):3515-22, 2004. [doi:10.1242/jeb.01181](https://doi.org/10.1242/jeb.01181)
  - A · article · unknown · folder `zumstein-2004`
  - For: Q021, G4, F6, H4, Q028, body
- [ ] **Eldred 2010.** Eldred CC et al. The mechanical properties of Drosophila jump muscle expressing wild-type and embryonic Myosin isoforms. *Biophys J* 98(7):1218-26, 2010. [doi:10.1016/j.bpj.2009.11.051](https://doi.org/10.1016/j.bpj.2009.11.051)
  - A · article · open (PMC2849092) · folder `eldred-2010`
  - For: Q028, H4
- [ ] **Card 2008b.** Card G, Dickinson M. Performance trade-offs in the flight initiation of Drosophila. *J Exp Biol* 211(Pt 3):341-53, 2008. [doi:10.1242/jeb.012682](https://doi.org/10.1242/jeb.012682)
  - A · article · unknown · folder `card-2008b`
  - For: Q021, F6, G4, and the open item in `references.md`, references.md (the Card et al. 2008 entry)
- [ ] **Hampel 2015.** Hampel S et al. A neural command circuit for grooming movement control. *eLife* 4:e08758, 2015. [doi:10.7554/elife.08758](https://doi.org/10.7554/eLife.08758)
  - A · article · open (PMC4599031; eLife) · folder `hampel-2015`
  - For: A5, experiment library, Q007, findings 5, L8, C5
- [ ] **Trimarchi 1993.** Trimarchi JR, Schneiderman AM. Giant fiber activation of an intrinsic muscle in the mesothoracic leg of Drosophila melanogaster. *J Exp Biol* 177:149-67, 1993. [doi:10.1242/jeb.177.1.149](https://doi.org/10.1242/jeb.177.1.149)
  - B · article · unknown · folder `trimarchi-1993`
  - For: Q030, Q018, Q028
- [ ] **Ravbar 2021.** Ravbar P, Zhang N, Simpson JH. Behavioral evidence for nested central pattern generator control of Drosophila grooming. *eLife* 10, 2021. [doi:10.7554/elife.71508](https://doi.org/10.7554/eLife.71508)
  - B · article · open (PMC8694699; eLife) · folder `ravbar-2021`
  - For: F8, experiment library, body, L8, D5
  - Data and code: <https://datadryad.org/dataset/doi:10.25349/D9QW4J> (Dryad: ethograms of dusted flies and sample videos, by the search tool's account)
- [ ] **Seeds 2014.** Seeds AM et al. A suppression hierarchy among competing motor programs drives sequential grooming in Drosophila. *eLife* 3:e02951, 2014. [doi:10.7554/elife.02951](https://doi.org/10.7554/eLife.02951)
  - B · article · open (PMC4136539; eLife) · folder `seeds-2014`
  - For: F8, B10, experiment library, findings 5, model, finding 33
- [ ] **Guo 2026.** Guo L et al. Segmentally repeated ventral nerve cord circuits drive different leg rubbing behaviors in Drosophila grooming. *iScience* 29(3):114902, 2026. [doi:10.1016/j.isci.2026.114902](https://doi.org/10.1016/j.isci.2026.114902)
  - B · article · open (PMC12933626) · folder `guo-2026`
  - For: F8, Q028, experiment library
- [ ] **Kohatsu 2011.** Kohatsu S, Koganezawa M, Yamamoto D. Female contact activates male-specific interneurons that trigger stereotypic courtship behavior in Drosophila. *Neuron* 69(3):498-508, 2011. [doi:10.1016/j.neuron.2010.12.017](https://doi.org/10.1016/j.neuron.2010.12.017)
  - B · article · unknown · folder `kohatsu-2011`
  - For: J4, E11, experiment library, D2

## 6. Flight, escape, landing, wings and halteres

### 6.1. The wing motor system: power muscles, steering muscles, the hinge, and the nerve cord circuits

- [ ] **Gordon 2006.** Gordon S, Dickinson MH. Role of calcium in the regulation of mechanical power in insect flight. *Proceedings of the National Academy of Sciences of the United States of America* 103:4311-5, 2006. PMID 16537527. [doi:10.1073/pnas.0510109103](https://doi.org/10.1073/pnas.0510109103)
  - A · article · open (PMC1449689) · folder `gordon-2006`
  - For: Q024, F7, C5
- [ ] **Iyengar 2014.** Iyengar A, Wu CF. Flight and seizure motor patterns in Drosophila mutants: simultaneous acoustic and electrophysiological recordings of wing beats and flight muscle activity. *Journal of neurogenetics* 28:316-28, 2014. PMID 25159538. [doi:10.3109/01677063.2014.957827](https://doi.org/10.3109/01677063.2014.957827)
  - A · article · open (PMC5555410) · folder `iyengar-2014`
  - For: Q024, C5, finding 13
- [ ] **Lindsay 2017.** Lindsay T, Sustar A, Dickinson M. The Function and Organization of the Motor System Controlling Flight Maneuvers in Flies. *Current biology : CB* 27:345-358, 2017. PMID 28132816. [doi:10.1016/j.cub.2016.12.018](https://doi.org/10.1016/j.cub.2016.12.018)
  - A · article · unknown · folder `lindsay-2017`
  - For: F4, F8, Q013, experiment library
- [ ] **Melis 2024.** Melis JM, Siwanowicz I, Dickinson MH. Machine learning reveals the control mechanics of an insect wing hinge. *Nature* 628:795-803, 2024. PMID 38632396. [doi:10.1038/s41586-024-07293-4](https://doi.org/10.1038/s41586-024-07293-4)
  - A · article · unknown · folder `melis-2024`
  - For: F7, F8, G2, body
  - Data and code: data https://doi.org/10.22002/aypcy-ck464 (CaltechDATA, CC0, 5.6 GB: muscle and wing time series, FlyNet training data, robotic fly forces; page opened); code https://github.com/FlyRanch/mscode-melis-siwanowicz-dickinson (MIT; wing-hinge-cnn, mpc-simulations, robofly, flynet; page opened)
- [ ] **Ikeda 1988.** Ikeda K, Koenig JH. Morphological identification of the motor neurons innervating the dorsal longitudinal flight muscle of Drosophila melanogaster. *The Journal of comparative neurology* 273:436-44, 1988. PMID 3145293. [doi:10.1002/cne.902730312](https://doi.org/10.1002/cne.902730312)
  - B · article · unknown · folder `ikeda-1988`
  - For: Q024, F7, body
- [ ] **Heide 1996.** Heide G, Götz KG. Optomotor control of course and altitude in Drosophila melanogaster is correlated with distinct activities of at least three pairs of flight steering muscles. *The Journal of experimental biology* 199:1711-26, 1996. PMID 8708578. [doi:10.1242/jeb.199.8.1711](https://doi.org/10.1242/jeb.199.8.1711)
  - B · article · unknown · folder `heide-1996`
  - For: F8, experiment library
- [ ] **Lehmann 1996.** Lehmann FO, Götz KG. Activation phase ensures kinematic efficacy in flight-steering muscles of Drosophila melanogaster. *Journal of comparative physiology. A, Sensory, neural, and behavioral physiology* 179:311-22, 1996. PMID 8785006. [doi:10.1007/bf00194985](https://doi.org/10.1007/BF00194985)
  - B · article · unknown · folder `lehmann-1996`
  - For: Q030, F8
- [ ] **Whitehead 2022.** Whitehead SC, Leone S, Lindsay T, Meiselman MR, Cowan NJ, Dickinson MH, Yapici N, Stern DL, et al. Neuromuscular embodiment of feedback control elements in Drosophila flight. *Science advances* 8:eabo7461, 2022. PMID 36516241. [doi:10.1126/sciadv.abo7461](https://doi.org/10.1126/sciadv.abo7461)
  - B · article · open (PMC9750141) · folder `whitehead-2022`
  - For: G2, F8, experiment library
- [ ] **Deora 2015.** Deora T, Singh AK, Sane SP. Biomechanical basis of wing and haltere coordination in flies. *Proceedings of the National Academy of Sciences of the United States of America* 112:1481-6, 2015. PMID 25605915. [doi:10.1073/pnas.1412279112](https://doi.org/10.1073/pnas.1412279112)
  - B · article · open (PMC4321282) · folder `deora-2015`
  - For: F7, body
- [ ] **O'Sullivan 2018.** O'Sullivan A et al. Multifunctional Wing Motor Control of Song and Flight. *Current biology : CB* 28:2705-2717.e4, 2018. PMID 30146152. [doi:10.1016/j.cub.2018.06.038](https://doi.org/10.1016/j.cub.2018.06.038)
  - B · article · unknown · folder `o-sullivan-2018`
  - For: D4, F8 (wing extension and song share the wing muscles)
- [ ] **Trimarchi 1994.** Trimarchi JR, Schneiderman AM. The motor neurons innervating the direct flight muscles of Drosophila melanogaster are morphologically specialized. *The Journal of comparative neurology* 340:427-43, 1994. PMID 8188860. [doi:10.1002/cne.903400311](https://doi.org/10.1002/cne.903400311)
  - C · article · unknown · folder `trimarchi-1994`
  - For: F8, body
- [ ] **Bergou 2010.** Bergou AJ et al. Fruit flies modulate passive wing pitching to generate in-flight turns. *Physical review letters* 104:148101, 2010. PMID 20481964. [doi:10.1103/physrevlett.104.148101](https://doi.org/10.1103/PhysRevLett.104.148101)
  - C · article · unknown · folder `bergou-2010`
  - For: body, G2

### 6.2. Flight initiation and escape

- [ ] **Peek 2018.** Martin Y. Peek. Control of Escape Behavior by Descending Neurons in Drosophila Melanogaster. Doctoral thesis, University of Chicago, 2018. [knowledge.uchicago.edu/record/1415](http://knowledge.uchicago.edu/record/1415)
  - A · book · unknown · folder `peek-2018`
  - For: Q008, F5, F6
- [ ] **Liessem 2025.** Liessem S, Asinof SK, Nern A, Sumathipala M, Rogers E, Erginkaya M, Dallmann CJ, Card GM, et al. Parallel neuronal ensembles control behavior across sensorimotor levels in Drosophila. *bioRxiv*, 2025. PMID 41446144. [doi:10.64898/2025.12.13.693955](https://doi.org/10.64898/2025.12.13.693955)
  - A · preprint · open (PMC12724718) · folder `liessem-2025`
  - For: D4, Q020, Q008, finding 29, Q002, harness, experiment library
- [ ] **King 1980.** King DG, Wyman RJ. Anatomy of the giant fibre pathway in Drosophila. I. Three thoracic components of the pathway. *Journal of neurocytology* 9:753-70, 1980. PMID 6782199. [doi:10.1007/bf01205017](https://doi.org/10.1007/BF01205017)
  - B · article · unknown · folder `king-1980`
  - For: F6, model
- [ ] **Allen 2007.** Allen MJ, Murphey RK. The chemical component of the mixed GF-TTMn synapse in Drosophila melanogaster uses acetylcholine as its neurotransmitter. *The European journal of neuroscience* 26:439-45, 2007. PMID 17650116. [doi:10.1111/j.1460-9568.2007.05686.x](https://doi.org/10.1111/j.1460-9568.2007.05686.x)
  - B · article · open (PMC1974813) · folder `allen-2007`
  - For: Q030, F6, model
- [ ] **Trimarchi 1995a.** Trimarchi JR, Schneiderman AM. Flight initiations in Drosophila melanogaster are mediated by several distinct motor patterns. *Journal of comparative physiology. A, Sensory, neural, and behavioral physiology* 176:355-64, 1995. PMID 7707271. [doi:10.1007/bf00219061](https://doi.org/10.1007/BF00219061)
  - B · article · unknown · folder `trimarchi-1995a`
  - For: F6, Q030, experiment library
- [ ] **Trimarchi 1995b.** James R. Trimarchi et al. Initiation of flight in the unrestrained fly, Drosophila melanogaster. *Journal of Zoology*, 1995. [consensus.app/papers/details/w:2e72a581-dc41-47f7-a944-f265354b16fb/?utm_source=claude_desktop](https://consensus.app/papers/details/w:2e72a581-dc41-47f7-a944-f265354b16fb/?utm_source=claude_desktop)
  - B · article · unknown · folder `trimarchi-1995b`
  - For: F6, body (which legs jump)
- [ ] **Mu 2014.** Mu L et al. Responses of Drosophila giant descending neurons to visual and mechanical stimuli. *The Journal of experimental biology* 217:2121-9, 2014. PMID 24675562. [doi:10.1242/jeb.099135](https://doi.org/10.1242/jeb.099135)
  - B · article · unknown · folder `mu-2014`
  - For: Q018, F6
- [ ] **Chai 2025.** Chai CM et al. Shorter-duration escapes driven by Drosophila giant interneurons promote survival during predation. *Proceedings. Biological sciences* 292:20241724, 2025. PMID 40425165. [doi:10.1098/rspb.2024.1724](https://doi.org/10.1098/rspb.2024.1724)
  - B · article · open (PMC12115834) · folder `chai-2025`
  - For: F6, finding 29, experiment library (`escape-without-the-giant-fiber`), Q018, plan phase 12
- [ ] **Lima 2005.** Lima SQ, Miesenböck G. Remote control of behavior through genetically targeted photostimulation of neurons. *Cell* 121:141-52, 2005. PMID 15820685. [doi:10.1016/j.cell.2005.02.004](https://doi.org/10.1016/j.cell.2005.02.004)
  - B · article · unknown · folder `lima-2005`
  - For: experiment library, references.md
- [ ] **Hammond 2007.** Hammond S, O'Shea M. Ontogeny of flight initiation in the fly Drosophila melanogaster: implications for the giant fibre system. *Journal of comparative physiology. A, Neuroethology, sensory, neural, and behavioral physiology* 193:1125-37, 2007. PMID 17851667. [doi:10.1007/s00359-007-0265-3](https://doi.org/10.1007/s00359-007-0265-3)
  - C · article · unknown · folder `hammond-2007`
  - For: F6, experiment library

### 6.3. Flight maintenance and the flight state

- [ ] **Cheong 2024.** Cheong HSJ, Boone KN, Bennett MM, Salman F, Ralston JD, Hatch K, Allen RF, Phelps AM, et al. Organization of an ascending circuit that conveys flight motor state in Drosophila. *Current biology : CB* 34:1059-1075.e5, 2024. PMID 38402616. [doi:10.1016/j.cub.2024.01.071](https://doi.org/10.1016/j.cub.2024.01.071)
  - A · article · open (PMC10939832) · folder `cheong-2024`
  - For: D4, Q020, E9
- [ ] **Manjila 2019.** Manjila SB et al. Extended Flight Bouts Require Disinhibition from GABAergic Mushroom Body Neurons. *Current biology : CB* 29:283-293.e5, 2019. PMID 30612904. [doi:10.1016/j.cub.2018.11.070](https://doi.org/10.1016/j.cub.2018.11.070)
  - A · article · unknown · folder `manjila-2019`
  - For: Q020, D4, experiment library, C5
- [ ] **Budick 2007.** Budick SA, Reiser MB, Dickinson MH. The role of visual and mechanosensory cues in structuring forward flight in Drosophila melanogaster. *The Journal of experimental biology* 210:4092-103, 2007. PMID 18025010. [doi:10.1242/jeb.006502](https://doi.org/10.1242/jeb.006502)
  - B · article · unknown · folder `budick-2007`
  - For: E9 (airspeed), E7, Q007
- [ ] **Götz 1987.** Author not given in the tool result (searched as Götz 1987). Course-control, metabolism and wing interference during ultralong tethered flight in Drosophila melanogaster. *Journal of Experimental Biology* 128(1):35-46, 1987. [doi:10.1242/jeb.128.1.35](https://doi.org/10.1242/jeb.128.1.35)
  - B · article · unknown · folder `gotz-1987`
  - For: Q020, G3, D2
- [ ] **Williams 1943.** Carroll M. Williams et al. The utilization of glycogen by flies during flight and some aspects of the physiological ageing of Drosophila. *Biological Bulletin*, 1943. [consensus.app/papers/details/w:88296853-ee9d-471a-9060-c91ae76f7572/?utm_source=claude_desktop](https://consensus.app/papers/details/w:88296853-ee9d-471a-9060-c91ae76f7572/?utm_source=claude_desktop)
  - B · article · unknown · folder `williams-1943`
  - For: Q020, G3
- [ ] **Dickinson 2014.** Dickinson MH. Death Valley, Drosophila, and the Devonian toolkit. *Annual review of entomology* 59:51-72, 2014. PMID 24160432. [doi:10.1146/annurev-ento-011613-162041](https://doi.org/10.1146/annurev-ento-011613-162041)
  - B · review · unknown · folder `dickinson-2014`
  - For: Q003, Q020, G3
- [ ] **Schnell 2026.** Schnell B. Flexible circuits for visually guided flight control in Drosophila. *Trends in neurosciences* 49:98-110, 2026. PMID 41644320. [doi:10.1016/j.tins.2025.12.005](https://doi.org/10.1016/j.tins.2025.12.005)
  - B · review · unknown · folder `schnell-2026`
  - For: Q013, D4

### 6.4. Landing

- [ ] **Tammero 2002a.** Tammero LF, Dickinson MH. Collision-avoidance and landing responses are mediated by separate pathways in the fruit fly, Drosophila melanogaster. *The Journal of experimental biology* 205:2785-98, 2002. PMID 12177144. [doi:10.1242/jeb.205.18.2785](https://doi.org/10.1242/jeb.205.18.2785)
  - A · article · unknown · folder `tammero-2002a`
  - For: D4, Q020, Q030, experiment library
- [ ] **van Breugel 2012.** van Breugel F, Dickinson MH. The visual control of landing and obstacle avoidance in the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 215:1783-98, 2012. PMID 22573757. [doi:10.1242/jeb.066498](https://doi.org/10.1242/jeb.066498)
  - A · article · unknown · folder `van-breugel-2012`
  - For: D4, Q020, experiment library

### 6.5. Steering in flight

- [ ] **Namiki 2022.** Namiki S et al. A population of descending neurons that regulates the flight motor of Drosophila. *Current biology : CB* 32:1189-1196.e6, 2022. PMID 35090590. [doi:10.1016/j.cub.2022.01.008](https://doi.org/10.1016/j.cub.2022.01.008)
  - A · article · open (PMC9206711) · folder `namiki-2022`
  - For: Q024, F7, F4
- [ ] **Croke 2026.** Croke H, Jang H, Ludlow BK, Leung A, Eichler K, Stürner T, Costa M, Cohen I, et al. Drosophila DNp03 descending neurons serve as a hub within a flight saccade network. *Current biology : CB* 36:133-150.e5, 2026. PMID 41389794. [doi:10.1016/j.cub.2025.11.035](https://doi.org/10.1016/j.cub.2025.11.035)
  - A · article · open (PMC12977095) · folder `croke-2026`
  - For: Q013, D4, Q020, F4
- [ ] **Erickson 2026.** Erickson AL et al. A neural circuit mediating altitude control in Drosophila. *Current biology : CB*, 2026. PMID 43025421. [doi:10.1016/j.cub.2026.10.049](https://doi.org/10.1016/j.cub.2026.10.049)
  - A · article · open (PMC13768747) · folder `erickson-2026`
  - For: F7, F8, Q024
- [ ] **Buchsbaum 2025.** Buchsbaum E, Schnell B. Activity of a descending neuron associated with visually elicited flight saccades in Drosophila. *Current biology : CB* 35:665-671.e4, 2025. PMID 39788121. [doi:10.1016/j.cub.2024.12.001](https://doi.org/10.1016/j.cub.2024.12.001)
  - B · article · unknown · folder `buchsbaum-2025`
  - For: Q013, D4
- [ ] **Fry 2003.** Fry SN, Sayaman R, Dickinson MH. The aerodynamics of free-flight maneuvers in Drosophila. *Science (New York, N.Y.)* 300:495-8, 2003. PMID 12702878. [doi:10.1126/science.1081944](https://doi.org/10.1126/science.1081944)
  - B · article · unknown · folder `fry-2003`
  - For: G2, body
- [ ] **Kim 2023.** Kim H et al. A visuomotor circuit for evasive flight turns in Drosophila. *Current biology : CB* 33:321-335.e6, 2023. PMID 36603587. [doi:10.1016/j.cub.2022.12.014](https://doi.org/10.1016/j.cub.2022.12.014)
  - C · article · unknown · folder `kim-2023`
  - For: Q013, E2, F4
- [ ] **Tammero 2002b.** Tammero LF, Dickinson MH. The influence of visual landscape on the free flight behavior of the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 205:327-43, 2002. PMID 11854370. [doi:10.1242/jeb.205.3.327](https://doi.org/10.1242/jeb.205.3.327)
  - C · article · unknown · folder `tammero-2002b`
  - For: experiment library, Q009
- [ ] **Dickinson 2016.** Dickinson MH, Muijres FT. The aerodynamics and control of free flight manoeuvres in Drosophila. *Philosophical transactions of the Royal Society of London. Series B, Biological sciences* 371, 2016. PMID 27528778. [doi:10.1098/rstb.2015.0388](https://doi.org/10.1098/rstb.2015.0388)
  - C · review · open (PMC4992712) · folder `dickinson-2016`
  - For: G2, F8
- [ ] **Hellekes flight trajectories.** Katja Hellekes, Santiago Villalba, John Stowers, Angela Graf, Karin Panser, Etienne Campione, Andrew Straw. A dataset of 3D fly (Drosophila melanogaster) flight trajectories to study the role of neuropeptide degradation in visuo-motor behaviors. Zenodo, 2015. [doi:10.5281/zenodo.29193](https://doi.org/10.5281/zenodo.29193)
  - C · dataset · open (Zenodo, CC BY 4.0) · folder `hellekes-flight-trajectories`
  - For: experiment library, Q021

### 6.6. Halteres, wing mechanosensors and the antenna in flight

- [ ] **Dhawan 2026.** Dhawan S, Huang Z, Dickerson BH. A neural connectivity atlas for fly flight control. *Current biology : CB* 36:660-673.e4, 2026. PMID 41564880. [doi:10.1016/j.cub.2025.12.024](https://doi.org/10.1016/j.cub.2025.12.024)
  - A · article · open (PMC12872070) · folder `dhawan-2026`
  - For: E9, G2, model
- [ ] **Trimarchi 1997.** Trimarchi JR, Murphey RK. The shaking-B2 mutation disrupts electrical synapses in a flight circuit in adult Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 17:4700-10, 1997. PMID 9169530. [doi:10.1523/jneurosci.17-12-04700.1997](https://doi.org/10.1523/JNEUROSCI.17-12-04700.1997)
  - A · article · open (PMC6573327) · folder `trimarchi-1997`
  - For: Q030, E9, model
- [ ] **Dickinson 1999a.** Dickinson MH. Haltere-mediated equilibrium reflexes of the fruit fly, Drosophila melanogaster. *Philosophical transactions of the Royal Society of London. Series B, Biological sciences* 354:903-16, 1999. PMID 10382224. [doi:10.1098/rstb.1999.0442](https://doi.org/10.1098/rstb.1999.0442)
  - A · article · open (PMC1692594) · folder `dickinson-1999a`
  - For: E9, G2, experiment library
- [ ] **Mamiya 2015.** Mamiya A, Dickinson MH. Antennal mechanosensory neurons mediate wing motor reflexes in flying Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 35:7977-91, 2015. PMID 25995481. [doi:10.1523/jneurosci.0034-15.2015](https://doi.org/10.1523/JNEUROSCI.0034-15.2015)
  - A · article · open (PMC6795184) · folder `mamiya-2015`
  - For: E7, Q007, E9
- [ ] **Beatus 2015.** Beatus T, Guckenheimer JM, Cohen I. Controlling roll perturbations in fruit flies. *Journal of the Royal Society, Interface* 12, 2015. PMID 25762650. [doi:10.1098/rsif.2015.0075](https://doi.org/10.1098/rsif.2015.0075)
  - A · article · open (PMC4387536) · folder `beatus-2015`
  - For: G2, Q030, K1
- [ ] **Dickerson 2019.** Dickerson BH et al. Flies Regulate Wing Motion via Active Control of a Dual-Function Gyroscope. *Current biology : CB* 29:3517-3524.e3, 2019. PMID 31607538. [doi:10.1016/j.cub.2019.08.065](https://doi.org/10.1016/j.cub.2019.08.065)
  - B · article · open (PMC7307274) · folder `dickerson-2019`
  - For: E9, F8, model
- [ ] **Fayyazuddin 1999.** Fayyazuddin A, Dickinson MH. Convergent mechanosensory input structures the firing phase of a steering motor neuron in the blowfly, Calliphora. *Journal of neurophysiology* 82:1916-26, 1999. PMID 10515981. [doi:10.1152/jn.1999.82.4.1916](https://doi.org/10.1152/jn.1999.82.4.1916)
  - B · article · unknown · folder `fayyazuddin-1999`
  - For: E9, F8
- [ ] **Sharma 2026.** Sharma T et al. The role of haltere campaniform sensilla in equilibrium reflexes of the fruit fly, Drosophila melanogaster. *The Journal of experimental biology* 229, 2026. PMID 41782489. [doi:10.1242/jeb.250431](https://doi.org/10.1242/jeb.250431)
  - B · article · unknown · folder `sharma-2026`
  - For: E9, experiment library
- [ ] **Dickinson 1987.** Dickinson MH, Palka J. Physiological properties, time of development, and central projection are correlated in the wing mechanoreceptors of Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 7:4201-8, 1987. PMID 3694271. [doi:10.1523/jneurosci.07-12-04201.1987](https://doi.org/10.1523/JNEUROSCI.07-12-04201.1987)
  - B · article · open (PMC6569114) · folder `dickinson-1987`
  - For: E9, Q030
- [ ] **Ristroph 2010.** Ristroph L et al. Discovering the flight autostabilizer of fruit flies by inducing aerial stumbles. *Proceedings of the National Academy of Sciences of the United States of America* 107:4820-4, 2010. PMID 20194789. [doi:10.1073/pnas.1000615107](https://doi.org/10.1073/pnas.1000615107)
  - B · article · open (PMC2841947) · folder `ristroph-2010`
  - For: G2, Q030
- [ ] **Whitehead 2015.** Whitehead SC et al. Pitch perfect: how fruit flies control their body pitch angle. *The Journal of experimental biology* 218:3508-19, 2015. PMID 26385332. [doi:10.1242/jeb.122622](https://doi.org/10.1242/jeb.122622)
  - B · article · unknown · folder `whitehead-2015`
  - For: G2, Q030
- [ ] **Chan 1998.** Chan WP, Prete F, Dickinson MH. Visual input to the efferent control system of a fly's "gyroscope". *Science (New York, N.Y.)* 280:289-92, 1998. PMID 9535659. [doi:10.1126/science.280.5361.289](https://doi.org/10.1126/science.280.5361.289)
  - C · article · unknown · folder `chan-1998`
  - For: E9, F8
- [ ] **Cole 1982.** Cole ES, Palka J. The pattern of campaniform sensilla on the wing and haltere of Drosophila melanogaster and several of its homeotic mutants. *Journal of embryology and experimental morphology* 71:41-61, 1982. PMID 6818316. [pubmed.ncbi.nlm.nih.gov/6818316/](https://pubmed.ncbi.nlm.nih.gov/6818316/)
  - C · article · unknown · folder `cole-1982`
  - For: E9, body

### 6.7. Aerodynamics and flight dynamics sufficient to simulate

- [ ] **Sane 2002.** Sane SP, Dickinson MH. The aerodynamic effects of wing rotation and a revised quasi-steady model of flapping flight. *The Journal of experimental biology* 205:1087-96, 2002. PMID 11919268. [doi:10.1242/jeb.205.8.1087](https://doi.org/10.1242/jeb.205.8.1087)
  - A · article · unknown · folder `sane-2002`
  - For: I3, body
- [ ] **Fry 2005.** Fry SN, Sayaman R, Dickinson MH. The aerodynamics of hovering flight in Drosophila. *The Journal of experimental biology* 208:2303-18, 2005. PMID 15939772. [doi:10.1242/jeb.01612](https://doi.org/10.1242/jeb.01612)
  - A · article · unknown · folder `fry-2005`
  - For: I3, G3, body
- [ ] **Lehmann 1998.** Lehmann and Dickinson, as a web search gave them. The control of wing kinematics and flight forces in fruit flies (Drosophila spp.). *Journal of Experimental Biology* 201(3):385-401, 1998. [doi:10.1242/jeb.201.3.385](https://doi.org/10.1242/jeb.201.3.385)
  - A · article · unknown · folder `lehmann-1998`
  - For: Q024, F7, body
- [ ] **Dickson 2008.** William B. Dickson, Andrew D. Straw, Michael H. Dickinson. Integrative model of Drosophila flight. *AIAA Journal* 46(9), 2008. [doi:10.2514/1.29862](https://doi.org/10.2514/1.29862)
  - A · article · unknown · folder `dickson-2008`
  - For: model, body, G2
- [ ] **Dickinson 1999b.** Dickinson MH, Lehmann FO, Sane SP. Wing rotation and the aerodynamic basis of insect flight. *Science (New York, N.Y.)* 284:1954-60, 1999. PMID 10373107. [doi:10.1126/science.284.5422.1954](https://doi.org/10.1126/science.284.5422.1954)
  - B · article · unknown · folder `dickinson-1999b`
  - For: I3, body
- [ ] **flybody.** Vaxenburg et al. (see references.md). flybody: an anatomically detailed fruit fly body model for the MuJoCo simulator, with a fluid model for wing forces and flight controllers trained by reinforcement learning. [www.github.com/TuragaLab/flybody](https://www.github.com/TuragaLab/flybody)
  - B · code · open · folder `flybody`
  - For: I3, H10, body
- [ ] **Cheng 2010.** Cheng B et al. Aerodynamic damping during rapid flight maneuvers in the fruit fly Drosophila. *The Journal of experimental biology* 213:602-12, 2010. PMID 20118311. [doi:10.1242/jeb.038778](https://doi.org/10.1242/jeb.038778)
  - B · article · unknown · folder `cheng-2010`
  - For: G2, Q021, body
- [ ] **Ristroph 2013.** Ristroph L et al. Active and passive stabilization of body pitch in insect flight. *Journal of the Royal Society, Interface* 10:20130237, 2013. PMID 23697713. [doi:10.1098/rsif.2013.0237](https://doi.org/10.1098/rsif.2013.0237)
  - B · article · open (PMC4043156) · folder `ristroph-2013`
  - For: G2, Q030, K1
- [ ] **David 1978.** C. T. David, as a web search gave it. The relationship between body angle and flight speed in free-flying Drosophila. *Physiological Entomology* 3(3):191-195, 1978. [doi:10.1111/j.1365-3032.1978.tb00148.x](https://doi.org/10.1111/j.1365-3032.1978.tb00148.x)
  - B · article · unknown · folder `david-1978`
  - For: G2, Q021
- [ ] **Lehmann 1999.** Lehmann FO. Ambient temperature affects free-flight performance in the fruit fly Drosophila melanogaster. *Journal of comparative physiology. B, Biochemical, systemic, and environmental physiology* 169:165-71, 1999. PMID 10335614. [doi:10.1007/s003600050207](https://doi.org/10.1007/s003600050207)
  - C · article · unknown · folder `lehmann-1999`
  - For: D5, G4, Q021
- [ ] **Curtsinger 1981.** Curtsinger JW, Laurie-Ahlberg CC. Genetic Variability of Flight Metabolism in DROSOPHILA MELANOGASTER. I. Characterization of Power Output during Tethered Flight. *Genetics* 98:549-64, 1981. PMID 17249099. [doi:10.1093/genetics/98.3.549](https://doi.org/10.1093/genetics/98.3.549)
  - C · article · open (PMC1214458) · folder `curtsinger-1981`
  - For: D5, Q021

### 6.8. Energy

- [ ] **Lehmann 1997.** Lehmann FO, Dickinson MH. The changes in power requirements and muscle efficiency during elevated force production in the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 200:1133-43, 1997. PMID 9131808. [doi:10.1242/jeb.200.7.1133](https://doi.org/10.1242/jeb.200.7.1133)
  - A · article · unknown · folder `lehmann-1997`
  - For: G3, H12, Q021
- [ ] **Wigglesworth 1949.** WIGGLESWORTH VB. The utilization of reserve substances in Drosophila during flight. *The Journal of experimental biology* 26:150-63, illust, 1949. PMID 15395188. [doi:10.1242/jeb.26.2.150](https://doi.org/10.1242/jeb.26.2.150)
  - A · article · unknown · folder `wigglesworth-1949`
  - For: G3, D2, Q020
- [ ] **Berrigan 1997.** Berrigan D, Partridge L. Influence of temperature and activity on the metabolic rate of adult Drosophila melanogaster. *Comparative biochemistry and physiology. Part A, Physiology* 118:1301-7, 1997. PMID 9505434. [doi:10.1016/s0300-9629(97)00030-3](https://doi.org/10.1016/s0300-9629(97)00030-3)
  - A · article · unknown · folder `berrigan-1997`
  - For: G3, H12

### 6.9. Timing

- [ ] **Dickerson 2020.** Dickerson BH. Timing precision in fly flight control: integrating mechanosensory input with muscle physiology. *Proceedings. Biological sciences* 287:20201774, 2020. PMID 33323088. [doi:10.1098/rspb.2020.1774](https://doi.org/10.1098/rspb.2020.1774)
  - A · review · open (PMC7779504) · folder `dickerson-2020`
  - For: Q030, K1, K2
- [ ] **Fuller 2014.** Fuller SB et al. Flying Drosophila stabilize their vision-based velocity controller by sensing wind with their antennae. *Proceedings of the National Academy of Sciences of the United States of America* 111:E1182-91, 2014. PMID 24639532. [doi:10.1073/pnas.1323529111](https://doi.org/10.1073/pnas.1323529111)
  - A · article · open (PMC3977237) · folder `fuller-2014`
  - For: Q030, E9, E7
- [ ] **Chang 2014.** Chang S, Wang ZJ. Predicting fruit fly's sensing rate with insect flight simulations. *Proceedings of the National Academy of Sciences of the United States of America* 111:11246-51, 2014. PMID 25049376. [doi:10.1073/pnas.1314738111](https://doi.org/10.1073/pnas.1314738111)
  - A · article · open (PMC4128102) · folder `chang-2014`
  - For: K1, Q030, model
- [ ] **Augustin 2011.** Augustin H, Allen MJ, Partridge L. Electrophysiological recordings from the giant fiber pathway of D. melanogaster. *Journal of visualized experiments : JoVE*, 2011. PMID 21304452. [doi:10.3791/2412](https://doi.org/10.3791/2412)
  - B · article · open (PMC3182647) · folder `augustin-2011`
  - For: Q030
- [ ] **Elzinga 2012.** Elzinga MJ, Dickson WB, Dickinson MH. The influence of sensory delay on the yaw dynamics of a flapping insect. *Journal of the Royal Society, Interface* 9:1685-96, 2012. PMID 22188766. [doi:10.1098/rsif.2011.0699](https://doi.org/10.1098/rsif.2011.0699)
  - B · article · open (PMC3367806) · folder `elzinga-2012`
  - For: Q030, K1, G2

## 7. Taste and feeding, smell, the antenna, touch, grooming

### Taste receptor neurons: classes, tuning, molecular identity

- [ ] **Dahanukar 2007.** Dahanukar A et al. Two Gr genes underlie sugar reception in Drosophila. *Neuron*, 2007. [doi:10.1016/j.neuron.2007.10.024](https://doi.org/10.1016/j.neuron.2007.10.024)
  - A · article · open (PMC2096712) · folder `dahanukar-2007`
  - For: E10, B10, A4, L4
- [ ] **Hiroi 2004.** Hiroi M et al. Two antagonistic gustatory receptor neurons responding to sweet-salty and bitter taste in Drosophila. *Journal of neurobiology*, 2004. [doi:10.1002/neu.20063](https://doi.org/10.1002/neu.20063)
  - A · article · unknown · folder `hiroi-2004`
  - For: Q004, Q017, A4
- [ ] **Ling 2014.** Ling F et al. The molecular and cellular basis of taste coding in the legs of Drosophila. *The Journal of neuroscience*, 2014. [doi:10.1523/jneurosci.0649-14.2014](https://doi.org/10.1523/JNEUROSCI.0649-14.2014)
  - A · article · open (PMC4028494) · folder `ling-2014`
  - For: Q022, Q026, E10, E11, A2
- [ ] **Jaeger 2018.** Jaeger AH et al. A complex peripheral code for salt taste in [Drosophila]. *eLife*, 2018. [doi:10.7554/elife.37167](https://doi.org/10.7554/eLife.37167)
  - A · article · open (PMC6181562) · folder `jaeger-2018`
  - For: Q004, A4, B5, D2
- [ ] **McDowell 2022.** McDowell SAT, Stanley M, Gordon MD. A molecular mechanism for high salt taste in Drosophila. *Current biology*, 2022. [doi:10.1016/j.cub.2022.06.012](https://doi.org/10.1016/j.cub.2022.06.012)
  - A · article · unknown · folder `mcdowell-2022`
  - For: Q004, B5, experiment library
- [ ] **Cameron 2010.** Cameron P et al. The molecular basis for water taste in Drosophila. *Nature*, 2010. [doi:10.1038/nature09011](https://doi.org/10.1038/nature09011)
  - A · article · open (PMC2865571) · folder `cameron-2010`
  - For: Q017, E10
- [ ] **Engert 2022.** Engert S et al. [Drosophila] gustatory projections are segregated by taste modality and connectivity. *eLife*, 2022. [doi:10.7554/elife.78110](https://doi.org/10.7554/eLife.78110)
  - A · article · open (PMC9170244) · folder `engert-2022`
  - For: A4, Q004, Q005, Q017
- [ ] **Weiss 2011.** Weiss LA et al. The molecular and cellular basis of bitter taste in Drosophila. *Neuron*, 2011. [doi:10.1016/j.neuron.2011.01.001](https://doi.org/10.1016/j.neuron.2011.01.001)
  - B · article · open (PMC3033050) · folder `weiss-2011`
  - For: A4, E10, experiment library
- [ ] **Dweck 2022.** Dweck HKM et al. Ir56b is an atypical ionotropic receptor that underlies appetitive salt response in Drosophila. *Current biology*, 2022. [doi:10.1016/j.cub.2022.02.063](https://doi.org/10.1016/j.cub.2022.02.063)
  - B · article · open (PMC9050924) · folder `dweck-2022`
  - For: A4, Q004, experiment library
- [ ] **Chen 2017.** Chen YD, Dahanukar A. Molecular and Cellular Organization of Taste Neurons in Adult Drosophila Pharynx. *Cell reports*, 2017. [doi:10.1016/j.celrep.2017.11.041](https://doi.org/10.1016/j.celrep.2017.11.041)
  - B · article · open (PMC5736000) · folder `chen-2017`
  - For: A4, E9, Q025
- [ ] **Thistle 2012.** Thistle R et al. Contact chemoreceptors mediate male-male repulsion and male-female attraction during Drosophila courtship. *Cell*, 2012. [doi:10.1016/j.cell.2012.03.045](https://doi.org/10.1016/j.cell.2012.03.045)
  - B · article · open (PMC3365544) · folder `thistle-2012`
  - For: E11, J4, experiment library
- [ ] **Devineni 2021.** Devineni AV et al. Individual bitter-sensing neurons in Drosophila exhibit both ON and OFF responses that influence synaptic plasticity. *Current biology*, 2021. [doi:10.1016/j.cub.2021.10.020](https://doi.org/10.1016/j.cub.2021.10.020)
  - B · article · unknown · folder `devineni-2021`
  - For: B10, E10, Q030
- [ ] **Yanagawa 2014.** Yanagawa A, Guigue AM, Marion-Poll F. Hygienic grooming is induced by contact chemicals in Drosophila melanogaster. *Frontiers in behavioral neuroscience*, 2014. [doi:10.3389/fnbeh.2014.00254](https://doi.org/10.3389/fnbeh.2014.00254)
  - B · article · open (PMC4107972) · folder `yanagawa-2014`
  - For: E9, F8, experiment library
- [ ] **Chen 2019.** Chen YD, Dahanukar A. Recent advances in the genetic basis of taste detection in Drosophila. *Cellular and molecular life sciences*, 2019. [doi:10.1007/s00018-019-03320-0](https://doi.org/10.1007/s00018-019-03320-0)
  - C · review · open (PMC7125039) · folder `chen-2019`
  - For: A4

### Feeding circuits and motor programme

- [ ] **Shiu 2022.** Shiu PK et al. Taste quality and hunger interactions in a feeding sensorimotor circuit. *eLife*, 2022. [doi:10.7554/elife.79887](https://doi.org/10.7554/eLife.79887)
  - A · article · open (PMC9292995) · folder `shiu-2022`
  - For: Q026, Q004, D2, experiment library
- [ ] **McKellar 2020.** McKellar CE et al. Controlling motor neurons of every muscle for fly proboscis reaching. *eLife*, 2020. [doi:10.7554/elife.54978](https://doi.org/10.7554/eLife.54978)
  - A · article · open (PMC7316511) · folder `mckellar-2020`
  - For: Q025, F1, F2, M6, body
- [ ] **Sui 2026.** Sui XW et al. Motor neurons organize Drosophila feeding sequences via a disinhibitory cascade. *Nature neuroscience*, 2026. [doi:10.1038/s41593-026-02412-y](https://doi.org/10.1038/s41593-026-02412-y)
  - A · article · unknown · folder `sui-2026`
  - For: Q025, Q030, F2, model, F (actions)
- [ ] **Qin 2024.** Qin J et al. Pharyngeal mechanosensory neurons control food swallow in [Drosophila melanogaster]. *eLife*, 2024. [doi:10.7554/elife.88614](https://doi.org/10.7554/eLife.88614)
  - A · article · open (PMC11616994) · folder `qin-2024`
  - For: Q025, F2, E9
- [ ] **Itskov 2014.** Itskov PM et al. Automated monitoring and quantitative analysis of feeding behaviour in Drosophila. *Nature communications*, 2014. [doi:10.1038/ncomms5560](https://doi.org/10.1038/ncomms5560)
  - A · article · open (PMC4143931) · folder `itskov-2014`
  - For: Q025, F2, D2, L4, experiment library
- [ ] **Yapici 2016.** Yapici N et al. A Taste Circuit that Regulates Ingestion by Integrating Food and Hunger Signals. *Cell*, 2016. [doi:10.1016/j.cell.2016.02.061](https://doi.org/10.1016/j.cell.2016.02.061)
  - A · article · open (PMC5544016) · folder `yapici-2016`
  - For: Q025, D2, B6, experiment library, C5, plan phase 10
- [ ] **Jacobs 2024.** Jacobs RV et al. Overlap and divergence of neural circuits mediating distinct behavioral responses to sugar. *Cell reports*, 2024. [doi:10.1016/j.celrep.2024.114782](https://doi.org/10.1016/j.celrep.2024.114782)
  - A · article · unknown · folder `jacobs-2024`
  - For: Q026, Q001, findings 6, model, experiment library, Q005, L3, D2
- [ ] **Lin 2014.** Lin S et al. Neural correlates of water reward in thirsty Drosophila. *Nature neuroscience*, 2014. [doi:10.1038/nn.3827](https://doi.org/10.1038/nn.3827)
  - A · article · open (PMC4213141) · folder `lin-2014`
  - For: Q017, D2
- [ ] **Pool 2014.** Pool AH et al. Four GABAergic interneurons impose feeding restraint in Drosophila. *Neuron*, 2014. [doi:10.1016/j.neuron.2014.05.006](https://doi.org/10.1016/j.neuron.2014.05.006)
  - A · article · open (PMC4092013) · folder `pool-2014`
  - For: Q026, Q016, Q025, experiment library
- [ ] **Mann 2013.** Mann K, Gordon MD, Scott K. A pair of interneurons influences the choice between feeding and locomotion in Drosophila. *Neuron*, 2013. [doi:10.1016/j.neuron.2013.06.018](https://doi.org/10.1016/j.neuron.2013.06.018)
  - A · article · open (PMC3750742) · folder `mann-2013`
  - For: Q026, Q002, E6, findings 6, experiment library, Q011
- [ ] **Schwarz 2017.** Schwarz O et al. Motor control of [Drosophila] feeding behavior. *eLife*, 2017. [doi:10.7554/elife.19892](https://doi.org/10.7554/eLife.19892)
  - B · article · open (PMC5315463) · folder `schwarz-2017`
  - For: Q025, L8, experiment library
- [ ] **Walker 2025.** Walker SR, Peña-Garcia M, Devineni AV. Connectomic analysis of taste circuits in Drosophila. *Scientific reports*, 2025. [doi:10.1038/s41598-025-89088-9](https://doi.org/10.1038/s41598-025-89088-9)
  - B · article · open (PMC11821855) · folder `walker-2025`
  - For: Q004, Q017, model
- [ ] **Chu 2014.** Chu B et al. Presynaptic gain control drives sweet and bitter taste integration in Drosophila. *Current biology*, 2014. [doi:10.1016/j.cub.2014.07.020](https://doi.org/10.1016/j.cub.2014.07.020)
  - B · article · unknown · folder `chu-2014`
  - For: B4, Q004, experiment library
- [ ] **Min 2021.** Min S et al. Control of feeding by Piezo-mediated gut mechanosensation in [Drosophila]. *eLife*, 2021. [doi:10.7554/elife.63049](https://doi.org/10.7554/eLife.63049)
  - B · article · open (PMC7920550) · folder `min-2021`
  - For: D2, E9
- [ ] **Tastekin 2025.** Tastekin I et al. Connectomics Reveals a Feed-Forward Swallowing Circuit Driving Protein Appetite. *bioRxiv*, 2025. [doi:10.1101/2025.08.25.671815](https://doi.org/10.1101/2025.08.25.671815)
  - B · preprint · open (PMC12407811) · folder `tastekin-2025`
  - For: Q025, D2

### Olfaction at the periphery; humidity and temperature receptors of the antenna

- [ ] **Münch 2016.** Münch D, Galizia CG. DoOR 2.0--Comprehensive Mapping of Drosophila melanogaster Odorant Responses. *Scientific reports*, 2016. [doi:10.1038/srep21841](https://doi.org/10.1038/srep21841)
  - A · article · open (PMC4766438) · folder `munch-2016`
  - For: E10, J3
  - Data and code: <https://github.com/ropensci/DoOR.data> (see the entry below); web interface at <http://neuro.uni.kn/DoOR>
- [ ] **DoOR database.** Database of Odorant Responses, R data package `DoOR.data` (version 2.0.1 named in the install instructions). [github.com/ropensci/DoOR.data](https://github.com/ropensci/DoOR.data)
  - A · database · open (GitHub) · folder `door-database`
  - For: E10
- [ ] **Couto 2005.** Couto A, Alenius M, Dickson BJ. Molecular, anatomical, and functional organization of the Drosophila olfactory system. *Current biology*, 2005. [doi:10.1016/j.cub.2005.07.034](https://doi.org/10.1016/j.cub.2005.07.034)
  - A · article · unknown · folder `couto-2005`
  - For: E10, A4
- [ ] **Egea-Weiss 2018.** Egea-Weiss A et al. High Precision of Spike Timing across Olfactory Receptor Neurons Allows Rapid Odor Coding in Drosophila. *iScience*, 2018. [doi:10.1016/j.isci.2018.05.009](https://doi.org/10.1016/j.isci.2018.05.009)
  - A · article · open (PMC6147046) · folder `egea-weiss-2018`
  - For: Q030, K2
- [ ] **Knecht 2017.** Knecht ZA et al. Ionotropic Receptor-dependent moist and dry cells control hygrosensation in [Drosophila]. *eLife*, 2017. [doi:10.7554/elife.26654](https://doi.org/10.7554/eLife.26654)
  - A · article · open (PMC5495567) · folder `knecht-2017`
  - For: E9, D2, J6
- [ ] **Marin 2020.** Marin EC et al. Connectomics Analysis Reveals First-, Second-, and Third-Order Thermosensory and Hygrosensory Neurons in the Adult Drosophila Brain. *Current biology*, 2020. [doi:10.1016/j.cub.2020.06.028](https://doi.org/10.1016/j.cub.2020.06.028)
  - A · article · open (PMC7443704) · folder `marin-2020`
  - For: E9, A4
- [ ] **Gallio 2011.** Gallio M et al. The coding of temperature in the Drosophila brain. *Cell*, 2011. [doi:10.1016/j.cell.2011.01.028](https://doi.org/10.1016/j.cell.2011.01.028)
  - A · article · open (PMC3336488) · folder `gallio-2011`
  - For: E9, experiment library
- [ ] **Silbering 2011.** Silbering AF et al. Complementary function and integrated wiring of the evolutionarily distinct Drosophila olfactory subsystems. *The Journal of neuroscience*, 2011. [doi:10.1523/jneurosci.2360-11.2011](https://doi.org/10.1523/JNEUROSCI.2360-11.2011)
  - B · article · open (PMC6623294) · folder `silbering-2011`
  - For: E10, A4
- [ ] **Grabe 2016.** Grabe V et al. Elucidating the Neuronal Architecture of Olfactory Glomeruli in the Drosophila Antennal Lobe. *Cell reports*, 2016. [doi:10.1016/j.celrep.2016.08.063](https://doi.org/10.1016/j.celrep.2016.08.063)
  - B · article · unknown · folder `grabe-2016`
  - For: A1, A4
- [ ] **van Breugel 2018.** van Breugel F, Huda A, Dickinson MH. Distinct activity-gated pathways mediate attraction and aversion to CO[2] in Drosophila. *Nature*, 2018. [doi:10.1038/s41586-018-0732-8](https://doi.org/10.1038/s41586-018-0732-8)
  - B · article · open (PMC6314688) · folder `van-breugel-2018`
  - For: E9, D2, experiment library
- [ ] **Enjin 2016.** Enjin A et al. Humidity Sensing in Drosophila. *Current biology*, 2016. [doi:10.1016/j.cub.2016.03.049](https://doi.org/10.1016/j.cub.2016.03.049)
  - B · article · open (PMC5305172) · folder `enjin-2016`
  - For: E9, J6
- [ ] **Budelli 2019.** Budelli G et al. Ionotropic Receptors Specify the Morphogenesis of Phasic Sensors Controlling Rapid Thermal Preference in Drosophila. *Neuron*, 2019. [doi:10.1016/j.neuron.2018.12.022](https://doi.org/10.1016/j.neuron.2018.12.022)
  - B · article · open (PMC6709853) · folder `budelli-2019`
  - For: E9, B10

### The antennal lobe and beyond; odour-guided behaviour

- [ ] **VFB lLN1.** Virtual Fly Brain, term page for the adult antennal lobe local neuron lLN1 (FBbt_00007395). [www.virtualflybrain.org/term/lln1-fbbt_00007395/](https://www.virtualflybrain.org/term/lln1-fbbt_00007395/)
  - A · database · open (Virtual Fly Brain) · folder `vfb-lln1`
  - For: Q012
- [ ] **van Breugel 2014.** van Breugel F, Dickinson MH. Plume-tracking behavior of flying Drosophila emerges from a set of distinct sensory-motor reflexes. *Current biology*, 2014. [doi:10.1016/j.cub.2013.12.023](https://doi.org/10.1016/j.cub.2013.12.023)
  - A · article · unknown · folder `van-breugel-2014`
  - For: Q030, J3, experiment library, plan phase 12 (wind tunnel)
- [ ] **Bhandawat 2010.** Bhandawat V et al. Olfactory modulation of flight in Drosophila is sensitive, selective and rapid. *The Journal of experimental biology*, 2010. [doi:10.1242/jeb.040402](https://doi.org/10.1242/jeb.040402)
  - A · article · open (PMC2956223) · folder `bhandawat-2010`
  - For: Q030, E7, L4, experiment library
- [ ] **Olsen 2010.** Olsen SR, Bhandawat V, Wilson RI. Divisive normalization in olfactory population codes. *Neuron*, 2010. [doi:10.1016/j.neuron.2010.04.009](https://doi.org/10.1016/j.neuron.2010.04.009)
  - B · article · open (PMC2866644) · folder `olsen-2010`
  - For: Q012, L4, model
- [ ] **Bhandawat 2007.** Bhandawat V et al. Sensory processing in the Drosophila antennal lobe increases reliability and separability of ensemble odor representations. *Nature neuroscience*, 2007. [doi:10.1038/nn1976](https://doi.org/10.1038/nn1976)
  - B · article · open (PMC2838615) · folder `bhandawat-2007`
  - For: L4, E10, Q030
- [ ] **Knaden 2012.** Knaden M et al. Spatial representation of odorant valence in an insect brain. *Cell reports*, 2012. [doi:10.1016/j.celrep.2012.03.002](https://doi.org/10.1016/j.celrep.2012.03.002)
  - B · article · unknown · folder `knaden-2012`
  - For: L4, experiment library
- [ ] **Bell 2016.** Bell JS, Wilson RI. Behavior Reveals Selective Summation and Max Pooling among Olfactory Processing Channels. *Neuron*, 2016. [doi:10.1016/j.neuron.2016.06.011](https://doi.org/10.1016/j.neuron.2016.06.011)
  - B · article · open (PMC5217404) · folder `bell-2016`
  - For: experiment library, J3
- [ ] **Semmelhack 2009.** Semmelhack JL, Wang JW. Select Drosophila glomeruli mediate innate olfactory attraction and aversion. *Nature*, 2009. [doi:10.1038/nature07983](https://doi.org/10.1038/nature07983)
  - B · article · open (PMC2702439) · folder `semmelhack-2009`
  - For: experiment library, E10
- [ ] **Álvarez-Salvado 2018.** Álvarez-Salvado E et al. Elementary sensory-motor transformations underlying olfactory navigation in walking fruit-flies. *eLife*, 2018. [doi:10.7554/elife.37815](https://doi.org/10.7554/eLife.37815)
  - B · article · open (PMC6103744) · folder `alvarez-salvado-2018`
  - For: J3, E7, L4, model, plan phase 12 (wind tunnel), experiment library
  - Data and code: <https://datadryad.org/dataset/doi:10.5061/dryad.g27mq71> (Dryad, about 9.5 GB by the search tool's account)
- [ ] **Demir 2020.** Demir M et al. Walking [Drosophila] navigate complex plumes using stochastic decisions biased by the timing of odor encounters. *eLife*, 2020. [doi:10.7554/elife.57524](https://doi.org/10.7554/eLife.57524)
  - B · article · open (PMC7609052) · folder `demir-2020`
  - For: J3, L4
  - Data and code: <https://datadryad.org/dataset/doi:10.5061/dryad.4j0zpc87z> (Dryad; the page was not opened)
- [ ] **Lazar 2023.** Lazar AA, Liu T, Yeh CH. The functional logic of odor information processing in the Drosophila antennal lobe. *PLoS computational biology*, 2023. [doi:10.1371/journal.pcbi.1011043](https://doi.org/10.1371/journal.pcbi.1011043)
  - B · article · open (PMC10156017) · folder `lazar-2023`
  - For: model, Q012
- [ ] **Early olfactory system review 2026.** Authors not given by the tool. The Connectome and the Quest for the Functional Logic of the Drosophila Early Olfactory System. *arXiv* 2608.19290, 2026. [arxiv.org/abs/2608.19290](https://arxiv.org/abs/2608.19290)
  - B · preprint · open (arXiv) · folder `early-olfactory-system-review-2026`
  - For: model, Q012
- [ ] **Becher 2012.** Becher et al. Yeast, not fruit volatiles mediate Drosophila melanogaster attraction, oviposition and development. *Functional Ecology*, 2012. [doi:10.1111/j.1365-2435.2012.02006.x](https://doi.org/10.1111/j.1365-2435.2012.02006.x)
  - B · article · unknown · folder `becher-2012`
  - For: J3, world

### Johnston's organ and the antenna's mechanics: sound, wind, gravity

- [ ] **Kamikouchi 2006.** Kamikouchi A, Shimada T, Ito K. Comprehensive classification of the auditory sensory projections in the brain of the fruit fly Drosophila melanogaster. *The Journal of comparative neurology*, 2006. [doi:10.1002/cne.21075](https://doi.org/10.1002/cne.21075)
  - A · article · unknown · folder `kamikouchi-2006`
  - For: Q007, E7
- [ ] **Kamikouchi 2009.** Kamikouchi A et al. The neural basis of Drosophila gravity-sensing and hearing. *Nature*, 2009. [doi:10.1038/nature07810](https://doi.org/10.1038/nature07810)
  - A · article · unknown · folder `kamikouchi-2009`
  - For: Q007, E7, E9, J6
- [ ] **Yorozu 2009.** Yorozu S et al. Distinct sensory representations of wind and near-field sound in the Drosophila brain. *Nature*, 2009. [doi:10.1038/nature07843](https://doi.org/10.1038/nature07843)
  - A · article · open (PMC2755041) · folder `yorozu-2009`
  - For: Q007, E7, experiment library
- [ ] **Hampel 2020.** Hampel S et al. Distinct subpopulations of mechanosensory chordotonal organ neurons elicit grooming of the fruit fly antennae. *eLife*, 2020. [doi:10.7554/elife.59976](https://doi.org/10.7554/eLife.59976)
  - A · article · open (PMC7652415) · folder `hampel-2020`
  - For: Q007, findings 5, experiment library
- [ ] **Suver 2019.** Suver MP et al. Encoding of Wind Direction by Central Neurons in Drosophila. *Neuron*, 2019. [doi:10.1016/j.neuron.2019.03.012](https://doi.org/10.1016/j.neuron.2019.03.012)
  - A · article · open (PMC6533146) · folder `suver-2019`
  - For: Q007, E7, E9
- [ ] **Patella 2018.** Patella P, Wilson RI. Functional Maps of Mechanosensory Features in the Drosophila Brain. *Current biology*, 2018. [doi:10.1016/j.cub.2018.02.074](https://doi.org/10.1016/j.cub.2018.02.074)
  - B · article · open (PMC5952606) · folder `patella-2018`
  - For: Q007, E7, E9
- [ ] **Kim 2020.** Kim H et al. Wiring patterns from auditory sensory neurons to the escape and song-relay pathways in fruit flies. *The Journal of comparative neurology*, 2020. [doi:10.1002/cne.24877](https://doi.org/10.1002/cne.24877)
  - B · article · open (PMC7676477) · folder `kim-2020`
  - For: Q007, E9
- [ ] **Suver 2023.** Suver MP, Medina AM, Nagel KI. Active antennal movements in Drosophila can tune wind encoding. *Current biology*, 2023. [doi:10.1016/j.cub.2023.01.020](https://doi.org/10.1016/j.cub.2023.01.020)
  - B · article · open (PMC9992063) · folder `suver-2023`
  - For: F8, G5
- [ ] **Lehnert 2013.** Lehnert BP et al. Distinct roles of TRP channels in auditory transduction and amplification in Drosophila. *Neuron*, 2013. [doi:10.1016/j.neuron.2012.11.030](https://doi.org/10.1016/j.neuron.2012.11.030)
  - B · article · open (PMC3811118) · folder `lehnert-2013`
  - For: Q030, E9
- [ ] **Tootoonian 2012.** Tootoonian S et al. Neural representations of courtship song in the Drosophila brain. *The Journal of neuroscience*, 2012. [doi:10.1523/jneurosci.5104-11.2012](https://doi.org/10.1523/JNEUROSCI.5104-11.2012)
  - B · article · open (PMC3520490) · folder `tootoonian-2012`
  - For: B2, E9
- [ ] **Baker 2022.** Baker CA et al. Neural network organization for courtship-song feature detection in Drosophila. *Current biology*, 2022. [doi:10.1016/j.cub.2022.06.019](https://doi.org/10.1016/j.cub.2022.06.019)
  - B · article · open (PMC9378594) · folder `baker-2022`
  - For: E9, A3, experiment library
- [ ] **Albert 2015.** Albert JT, Göpfert MC. Hearing in Drosophila. *Current opinion in neurobiology*, 2015. [doi:10.1016/j.conb.2015.02.001](https://doi.org/10.1016/j.conb.2015.02.001)
  - C · review · open (PMC4582067) · folder `albert-2015`
  - For: E9

### Touch and pain on head and body; heat avoidance

- [ ] **Ramdya 2014.** Ramdya P et al. Mechanosensory interactions drive collective behaviour in Drosophila. *Nature*, 2014. [doi:10.1038/nature14024](https://doi.org/10.1038/nature14024)
  - A · article · open (PMC4359906) · folder `ramdya-2014`
  - For: Q010, experiment library
- [ ] **Jones 2025.** Jones JM et al. Ascending nociceptive pathways drive rapid escape and sustained avoidance in adult [Drosophila]. *bioRxiv*, 2025. [doi:10.1101/2025.10.28.684868](https://doi.org/10.1101/2025.10.28.684868)
  - A · preprint · open (PMC12636578) · folder `jones-2025`
  - For: E9, experiment library
- [ ] **Eichler 2024.** Eichler K et al. Somatotopic organization among parallel sensory pathways that promote a grooming sequence in [Drosophila]. *eLife*, 2024. [doi:10.7554/elife.87602](https://doi.org/10.7554/eLife.87602)
  - B · article · open (PMC11026096) · folder `eichler-2024`
  - For: E9, Q007, experiment library
- [ ] **Calle-Schuler 2026.** Calle-Schuler SA et al. A comprehensive mechanosensory connectome reveals a somatotopically organized neural circuit architecture controlling stimulus-aimed grooming of the [Drosophila] head. *eLife*, 2026. [doi:10.7554/elife.108044](https://doi.org/10.7554/eLife.108044)
  - B · article · open (PMC13246004) · folder `calle-schuler-2026`
  - For: findings 5, Q007, B4, experiment library
- [ ] **Simões 2021.** Simões JM et al. Robustness and plasticity in Drosophila heat avoidance. *Nature communications*, 2021. [doi:10.1038/s41467-021-22322-w](https://doi.org/10.1038/s41467-021-22322-w)
  - B · article · open (PMC8024383) · folder `simoes-2021`
  - For: E9, J6, model, plan phase 12, experiment library
- [ ] **Liu 2015.** Liu WW, Mazor O, Wilson RI. Thermosensory processing in the Drosophila brain. *Nature*, 2015. [doi:10.1038/nature14170](https://doi.org/10.1038/nature14170)
  - B · article · open (PMC5488797) · folder `liu-2015`
  - For: E9, B8, Q016
- [ ] **Xu 2006.** Xu SY et al. Thermal nociception in adult Drosophila: behavioral characterization and the role of the painless gene. *Genes, brain, and behavior*, 2006. [doi:10.1111/j.1601-183x.2006.00213.x](https://doi.org/10.1111/j.1601-183X.2006.00213.x)
  - B · article · unknown · folder `xu-2006`
  - For: Q030, E9
- [ ] **Corfas 1989.** Corfas G, Dudai Y. Habituation and dishabituation of a cleaning reflex in normal and mutant Drosophila. *The Journal of neuroscience*, 1989. [doi:10.1523/jneurosci.09-01-00056.1989](https://doi.org/10.1523/JNEUROSCI.09-01-00056.1989)
  - B · article · open (PMC6569995) · folder `corfas-1989`
  - For: B10, F8, experiment library
- [ ] **Gallio 2026.** Gallio M. The Cellular and Circuit Basis of Temperature Sensation in [Drosophila]. *Annual review of neuroscience*, 2026. [doi:10.1146/annurev-neuro-102124-032621](https://doi.org/10.1146/annurev-neuro-102124-032621)
  - C · review · open (PMC13359671) · folder `gallio-2026`
  - For: E9

### Grooming

- [ ] **Hampel 2017.** Hampel S et al. Simultaneous activation of parallel sensory pathways promotes a grooming sequence in [Drosophila]. *eLife*, 2017. [doi:10.7554/elife.28804](https://doi.org/10.7554/eLife.28804)
  - B · article · open (PMC5614557) · folder `hampel-2017`
  - For: B6, F8, experiment library
- [ ] **Zhang 2020.** Zhang N, Guo L, Simpson JH. Spatial Comparisons of Mechanosensory Information Govern the Grooming Sequence in Drosophila. *Current biology*, 2020. [doi:10.1016/j.cub.2020.01.045](https://doi.org/10.1016/j.cub.2020.01.045)
  - B · article · open (PMC7184881) · folder `zhang-2020`
  - For: F8, Q010, model
- [ ] **Yoshikawa 2024.** Yoshikawa S, Tang P, Simpson JH. Mechanosensory and command contributions to the Drosophila grooming sequence. *Current biology*, 2024. [doi:10.1016/j.cub.2024.04.003](https://doi.org/10.1016/j.cub.2024.04.003)
  - B · article · open (PMC11179149) · folder `yoshikawa-2024`
  - For: F8, experiment library
- [ ] **Zhang 2022.** Zhang N, Simpson JH. A pair of commissural command neurons induces [Drosophila] wing grooming. *iScience*, 2022. [doi:10.1016/j.isci.2022.103792](https://doi.org/10.1016/j.isci.2022.103792)
  - B · article · open (PMC8859526) · folder `zhang-2022`
  - For: F8, E9
- [ ] **Mueller 2019.** Mueller JM et al. Drosophila melanogaster grooming possesses syntax with distinct rules at different temporal scales. *PLoS computational biology*, 2019. [doi:10.1371/journal.pcbi.1007105](https://doi.org/10.1371/journal.pcbi.1007105)
  - B · article · open (PMC6594582) · folder `mueller-2019`
  - For: L8, F8

## 8. Behaviour, internal states, learning, and data to score against

### Spontaneous behaviour of a fly left alone: time budget, bouts, behaviour maps, datasets

- [ ] **McKenzie-Smith 2025.** McKenzie-Smith GC et al. Capturing continuous, long timescale behavioral changes in Drosophila melanogaster postural data. *PLoS Comput Biol*, 2025. [doi:10.1371/journal.pcbi.1012753](https://doi.org/10.1371/journal.pcbi.1012753)
  - A · article · open (PMC11813078) · folder `mckenzie-smith-2025`
  - For: Q016, D1, D2, C4, finding 33, experiment library, plan phase 12 (empty arena)
  - Data and code: https://doi.org/10.34770/1sab-8845 (one HDF5 file per fly: tracked body parts, behaviour labels, temperature, humidity, lights on and off; cropped videos); code https://github.com/shaevitz-lab/long-timescale-analysis
- [ ] **Berman 2014.** Berman GJ et al. Mapping the stereotyped behaviour of freely moving fruit flies. *J R Soc Interface*, 2014. [doi:10.1098/rsif.2014.0672](https://doi.org/10.1098/rsif.2014.0672)
  - A · article · open (PMC4233753) · folder `berman-2014`
  - For: D1, finding 33, experiment library, L4
- [ ] **Martin 1999.** Martin JR, Ernst R, Heisenberg M. Temporal pattern of locomotor activity in Drosophila melanogaster. *J Comp Physiol A*, 1999. [doi:10.1007/s003590050307](https://doi.org/10.1007/s003590050307)
  - A · article · unknown · folder `martin-1999`
  - For: D1, Q016, D5
- [ ] **Maesani 2015.** Maesani A et al. Fluctuation-Driven Neural Dynamics Reproduce Drosophila Locomotor Patterns. *PLoS Comput Biol*, 2015. [doi:10.1371/journal.pcbi.1004577](https://doi.org/10.1371/journal.pcbi.1004577)
  - A · article · open (PMC4657918) · folder `maesani-2015`
  - For: D1, Q016, C4
  - Data and code: https://doi.org/10.5281/zenodo.32143 (code and data, one archive of 37 MB)
- [ ] **Qiao 2018.** Qiao B et al. Automated analysis of long-term grooming behavior in Drosophila using a k-nearest neighbors classifier. *Elife*, 2018. [doi:10.7554/elife.34497](https://doi.org/10.7554/eLife.34497)
  - A · article · open (PMC5860874) · folder `qiao-2018`
  - For: finding 33, C1, D2, experiment library
- [ ] **Ueno 2012.** Ueno T et al. Dopamine modulates the rest period length without perturbation of its power law distribution in Drosophila melanogaster. *PLoS One*, 2012. [doi:10.1371/journal.pone.0032007](https://doi.org/10.1371/journal.pone.0032007)
  - B · article · open (PMC3281125) · folder `ueno-2012`
  - For: D1, D2, D5, plan phase 10
- [ ] **Werkhoven 2021.** Werkhoven Z et al. The structure of behavioral variation within a genotype. *Elife*, 2021. [doi:10.7554/elife.64988](https://doi.org/10.7554/eLife.64988)
  - B · article · open (PMC8526060) · folder `werkhoven-2021`
  - For: L1, L2
  - Data and code: https://zenodo.org/records/4081667 (data and analysis scripts, about 2.8 GB; the search result says a newer version exists); companion page https://lab.debivort.org/structure-of-behavioral-variability
- [ ] **MABe22 dataset.** Authors not given by the search result. MABe22: A Multi-Species Multi-Task Benchmark for Learned Representations of Behavior. *Caltech data repository*, 2023. [doi:10.22002/rdsa8-rde65](https://doi.org/10.22002/rdsa8-rde65)
  - B · dataset · open (Caltech data repository; the paper is arXiv:2207.10553) · folder `mabe22-dataset`
  - For: experiment library, L4
- [ ] **Soto-Yéber 2018.** Soto-Yéber L et al. The behavior of adult Drosophila in the wild. *PLoS One*, 2018. [doi:10.1371/journal.pone.0209917](https://doi.org/10.1371/journal.pone.0209917)
  - B · article · open (PMC6312304) · folder `soto-yeber-2018`
  - For: plan phase 12

### Action selection and states that outlast a stimulus

- [ ] **Hoopfer 2015.** Hoopfer ED et al. P1 interneurons promote a persistent internal state that enhances inter-male aggression in Drosophila. *Elife*, 2015. [doi:10.7554/elife.11346](https://doi.org/10.7554/eLife.11346)
  - A · article · open (PMC4749567) · folder `hoopfer-2015`
  - For: D2, C5, Q020, plan phase 10, experiment library
- [ ] **Ladd 2025.** Ladd CE, Simpson JH. Behavior choices amongst grooming, feeding and courting in Drosophila show contextual flexibility, not an absolute hierarchy of needs. *J Exp Biol*, 2025. [doi:10.1242/jeb.250826](https://doi.org/10.1242/jeb.250826)
  - B · article · open (PMC12745933) · folder `ladd-2025`
  - For: finding 33, D2, experiment library
- [ ] **Jung 2020.** Jung Y et al. Neurons that Function within an Integrator to Promote a Persistent Behavioral State in Drosophila. *Neuron*, 2020. [doi:10.1016/j.neuron.2019.10.028](https://doi.org/10.1016/j.neuron.2019.10.028)
  - B · article · open (PMC6981076) · folder `jung-2020`
  - For: D2, C5, Q020, plan phase 10
- [ ] **Tsuji 2023.** Tsuji M, Nishizuka Y, Emoto K. Threat gates visual aversion via theta activity in Tachykinergic neurons. *Nat Commun*, 2023. [doi:10.1038/s41467-023-39667-z](https://doi.org/10.1038/s41467-023-39667-z)
  - B · article · open (PMC10345120) · folder `tsuji-2023`
  - For: Q020, D2, plan phase 10

### Activation and silencing screens with quantified behaviour

- [ ] **BABAM and Fly Bowl data.** Branson lab, Janelia. The Browsable Atlas of Behavior-Anatomy Maps (BABAM): user guide, code and data of the Fly Bowl thermogenetic activation screen. *Web page and repository*, year not given. [kristinbranson.github.io/BABAM](https://kristinbranson.github.io/BABAM)
  - A · dataset · open · folder `babam-and-fly-bowl-data`
  - For: experiment library
  - Data and code: http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/BehaviorData.mat ; http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/SupervoxelClusteringData.mat ; http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/AverageAnatomyData.zip ; code https://github.com/kristinbranson/BABAM ; list of statistics https://research.janelia.org/bransonlab/FlyBowl/BehaviorResults/behaviorlist.html
- [ ] **Soffers 2025.** Soffers JHM, Beck E, Sytkowski DJ, Maughan ME, Devarakonda D, Zhu Y, Wilson BA, Chen YD, et al. A library of lineage-specific driver lines connects developing neuronal circuits to behavior in the Drosophila ventral nerve cord. *Elife*, 2025. [doi:10.7554/elife.106042](https://doi.org/10.7554/eLife.106042)
  - A · article · open (PMC12151538) · folder `soffers-2025`
  - For: experiment library, Q028
- [ ] **Zung 2025.** Zung JL et al. An updated catalogue of split-GAL4 driver lines for descending neurons in Drosophila melanogaster. *bioRxiv*, 2025. [doi:10.1101/2025.02.22.639679](https://doi.org/10.1101/2025.02.22.639679)
  - B · preprint · open (bioRxiv) · folder `zung-2025`
  - For: experiment library, Q019
- [ ] **Flood 2013.** Flood TF et al. A large-scale behavioral screen to identify neurons controlling motor programs in the Drosophila brain. *G3 (Bethesda)*, 2013. [doi:10.1534/g3.113.006205](https://doi.org/10.1534/g3.113.006205)
  - B · article · open (PMC3789788) · folder `flood-2013`
  - For: experiment library
- [ ] **Dolan 2019.** Dolan MJ, Frechter S, Bates AS, Dan C, Huoviala P, Roberts RJ, Schlegel P, Dhawan S, et al. Neurogenetic dissection of the Drosophila lateral horn reveals major outputs, diverse behavioural functions, and interactions with the mushroom body. *Elife*, 2019. [doi:10.7554/elife.43079](https://doi.org/10.7554/eLife.43079)
  - B · article · open (PMC6529221) · folder `dolan-2019`
  - For: experiment library
- [ ] **Lau 2021.** Lau CKS, Jelen M, Gordon MD. A closed-loop optogenetic screen for neurons controlling feeding in Drosophila. *G3 (Bethesda)*, 2021. [doi:10.1093/g3journal/jkab073](https://doi.org/10.1093/g3journal/jkab073)
  - B · article · open (PMC8104954) · folder `lau-2021`
  - For: experiment library, Q004, Q026
- [ ] **Robie 2024.** Robie AA et al. The Fly Disco: Hardware and software for optogenetics and fine-grained fly behavior analysis. *bioRxiv*, 2024. [doi:10.1101/2024.11.04.621948](https://doi.org/10.1101/2024.11.04.621948)
  - B · preprint · open (bioRxiv) · folder `robie-2024`
  - For: experiment library, plan phase 12
  - Data and code: the multifly pose dataset (9,701 labelled examples), at https://research.janelia.org/bransonlab/multifly (address from a search result; the page redirected and was not opened)

### Hunger, thirst and feeding state

- [ ] **Yu 2016.** Yu Y et al. Regulation of starvation-induced hyperactivity by insulin and glucagon signaling in adult Drosophila. *Elife*, 2016. [doi:10.7554/elife.15693](https://doi.org/10.7554/eLife.15693)
  - A · article · open (PMC5042652) · folder `yu-2016`
  - For: D1, D2, plan phase 10, experiment library
- [ ] **Lin 2019.** Lin S, Senapati B, Tsao CH. Neural basis of hunger-driven behaviour in Drosophila. *Open Biol*, 2019. [doi:10.1098/rsob.180259](https://doi.org/10.1098/rsob.180259)
  - C · review · open (PMC6451361) · folder `lin-2019`
  - For: D2, plan phase 10

### Sleep, arousal and the clock

- [ ] **Hendricks 2000.** Hendricks JC et al. Rest in Drosophila is a sleep-like state. *Neuron*, 2000. [doi:10.1016/s0896-6273(00)80877-6](https://doi.org/10.1016/s0896-6273(00)80877-6)
  - A · article · unknown · folder `hendricks-2000`
  - For: D2, plan phase 10
- [ ] **Liang 2019.** Liang X et al. Morning and Evening Circadian Pacemakers Independently Drive Premotor Centers via a Specific Dopamine Relay. *Neuron*, 2019. [doi:10.1016/j.neuron.2019.03.028](https://doi.org/10.1016/j.neuron.2019.03.028)
  - A · article · open (PMC6533154) · folder `liang-2019`
  - For: D2, D1, plan phase 10
- [ ] **Reinhard 2024.** Reinhard N, Fukuda A, Manoli G, Derksen E, Saito A, Möller G, Sekiguchi M, Rieger D, et al. Synaptic connectome of the Drosophila circadian clock. *Nat Commun*, 2024. [doi:10.1038/s41467-024-54694-0](https://doi.org/10.1038/s41467-024-54694-0)
  - A · article · open (PMC11621569) · folder `reinhard-2024`
  - For: D2, plan phase 10, harness
- [ ] **Shaw 2000.** Shaw PJ et al. Correlates of sleep and waking in Drosophila melanogaster. *Science*, 2000. [doi:10.1126/science.287.5459.1834](https://doi.org/10.1126/science.287.5459.1834)
  - B · article · unknown · folder `shaw-2000`
  - For: D2, D5
- [ ] **Geissmann 2019.** Geissmann Q, Beckwith EJ, Gilestro GF. Most sleep does not serve a vital function: Evidence from Drosophila melanogaster. *Sci Adv*, 2019. [doi:10.1126/sciadv.aau9253](https://doi.org/10.1126/sciadv.aau9253)
  - B · article · open (PMC6382397) · folder `geissmann-2019`
  - For: D2, L1, plan phase 10
- [ ] **Liu 2016.** Liu S et al. Sleep Drive Is Encoded by Neural Plastic Changes in a Dedicated Circuit. *Cell*, 2016. [doi:10.1016/j.cell.2016.04.013](https://doi.org/10.1016/j.cell.2016.04.013)
  - B · article · open (PMC4892967) · folder `liu-2016`
  - For: D2, plan phase 10, experiment library
- [ ] **De 2023.** De J et al. Re-examining the role of the dorsal fan-shaped body in promoting sleep in Drosophila. *Curr Biol*, 2023. [doi:10.1016/j.cub.2023.07.043](https://doi.org/10.1016/j.cub.2023.07.043)
  - B · article · open (PMC10573663) · folder `de-2023`
  - For: experiment library, D2
- [ ] **Shafer 2021.** Shafer OT, Keene AC. The Regulation of Drosophila Sleep. *Curr Biol*, 2021. [doi:10.1016/j.cub.2020.10.082](https://doi.org/10.1016/j.cub.2020.10.082)
  - C · review · unknown · folder `shafer-2021`
  - For: D2, plan phase 10

### Learning and memory

- [ ] **Tully 1985.** Tully T, Quinn WG. Classical conditioning and retention in normal and mutant Drosophila melanogaster. *J Comp Physiol A*, 1985. [doi:10.1007/bf01350033](https://doi.org/10.1007/BF01350033)
  - A · article · unknown · folder `tully-1985`
  - For: D3, plan phase 9, plan phase 12 (choice chamber), experiment library
- [ ] **Aso 2014.** Aso Y, Hattori D, Yu Y, Johnston RM, Iyer NA, Ngo TT, Dionne H, Abbott LF, et al. The neuronal architecture of the mushroom body provides a logic for associative learning. *Elife*, 2014. [doi:10.7554/elife.04577](https://doi.org/10.7554/eLife.04577)
  - A · article · open (PMC4273437) · folder `aso-2014`
  - For: D3, plan phase 9
- [ ] **Handler 2019.** Handler A et al. Distinct Dopamine Receptor Pathways Underlie the Temporal Sensitivity of Associative Learning. *Cell*, 2019. [doi:10.1016/j.cell.2019.05.040](https://doi.org/10.1016/j.cell.2019.05.040)
  - A · article · open (PMC9012144) · folder `handler-2019`
  - For: D3, plan phase 9
- [ ] **Honegger 2011.** Honegger KS, Campbell RA, Turner GC. Cellular-resolution population imaging reveals robust sparse coding in the Drosophila mushroom body. *J Neurosci*, 2011. [doi:10.1523/jneurosci.1099-11.2011](https://doi.org/10.1523/JNEUROSCI.1099-11.2011)
  - A · article · open (PMC3180869) · folder `honegger-2011`
  - For: D3, plan phase 9, finding 15
- [ ] **Li 2020.** Li F, Lindsey JW, Marin EC, Otto N, Dreher M, Dempsey G, Stark I, Bates AS, et al. The connectome of the adult Drosophila mushroom body provides insights into function. *Elife*, 2020. [doi:10.7554/elife.62576](https://doi.org/10.7554/eLife.62576)
  - B · article · open (PMC7909955) · folder `li-2020`
  - For: D3, plan phase 9
- [ ] **Bennett 2021.** Bennett JEM, Philippides A, Nowotny T. Learning with reinforcement prediction errors in a model of the Drosophila mushroom body. *Nat Commun*, 2021. [doi:10.1038/s41467-021-22592-4](https://doi.org/10.1038/s41467-021-22592-4)
  - B · article · open (PMC8105414) · folder `bennett-2021`
  - For: D3, plan phase 9, experiment library
- [ ] **Booker 1981.** Booker R, Quinn WG. Conditioning of leg position in normal and mutant Drosophila. *Proc Natl Acad Sci U S A*, 1981. [doi:10.1073/pnas.78.6.3940](https://doi.org/10.1073/pnas.78.6.3940)
  - B · article · open (PMC319689) · folder `booker-1981`
  - For: D3, plan phase 9, Q028
- [ ] **Engel 2009.** Engel JE, Wu CF. Neurogenetic approaches to habituation and dishabituation in Drosophila. *Neurobiol Learn Mem*, 2009. [doi:10.1016/j.nlm.2008.08.003](https://doi.org/10.1016/j.nlm.2008.08.003)
  - B · review · open (PMC2730516) · folder `engel-2009`
  - For: B10, D3, Q018, C5, experiment library
- [ ] **Krashes 2009.** Krashes MJ et al. A neural circuit mechanism integrating motivational state with memory expression in Drosophila. *Cell*, 2009. [doi:10.1016/j.cell.2009.08.035](https://doi.org/10.1016/j.cell.2009.08.035)
  - B · article · open (PMC2780032) · folder `krashes-2009`
  - For: D2, D3, plan phases 9 and 10, experiment library
- [ ] **Modi 2020.** Modi MN, Shuai Y, Turner GC. The Drosophila Mushroom Body: From Architecture to Algorithm in a Learning Circuit. *Annu Rev Neurosci*, 2020. [doi:10.1146/annurev-neuro-080317-0621333](https://doi.org/10.1146/annurev-neuro-080317-0621333)
  - C · review · unknown · folder `modi-2020`
  - For: D3, plan phase 9

### Courtship, song and aggression

- [ ] **Berg 2025.** Berg S et al. Sexual dimorphism in the complete connectome of the Drosophila male central nervous system. *bioRxiv*, 2025. [doi:10.1101/2025.10.09.680999](https://doi.org/10.1101/2025.10.09.680999)
  - A · preprint · open (PMC12636603; bioRxiv) · folder `berg-2025` · cited by the project as Berg et al. 2025, on less than its full text
  - For: A (the animal), L6, experiment library
- [ ] **von Philipsborn 2011.** von Philipsborn AC et al. Neuronal control of Drosophila courtship song. *Neuron*, 2011. [doi:10.1016/j.neuron.2011.01.011](https://doi.org/10.1016/j.neuron.2011.01.011)
  - B · article · unknown · folder `von-philipsborn-2011`
  - For: experiment library, finding 33
- [ ] **Coen 2014.** Coen P et al. Dynamic sensory cues shape song structure in Drosophila. *Nature*, 2014. [doi:10.1038/nature13131](https://doi.org/10.1038/nature13131)
  - B · article · unknown · folder `coen-2014`
  - For: experiment library, L4, plan phase 12 (chamber for two flies)
- [ ] **Calhoun 2019.** Calhoun AJ, Pillow JW, Murthy M. Unsupervised identification of the internal states that shape natural behavior. *Nat Neurosci*, 2019. [doi:10.1038/s41593-019-0533-x](https://doi.org/10.1038/s41593-019-0533-x)
  - B · article · open (PMC7819718) · folder `calhoun-2019`
  - For: D2, experiment library, L4
  - Data and code: https://doi.org/10.34770/1zrh-7p66 (Princeton data repository, CC BY 4.0, with a README; contents not opened)
- [ ] **Arthur 2013.** Arthur BJ et al. Multi-channel acoustic recording and automated analysis of Drosophila courtship songs. *BMC Biol*, 2013. [doi:10.1186/1741-7007-11-11](https://doi.org/10.1186/1741-7007-11-11)
  - B · article · open (PMC3599446) · folder `arthur-2013`
  - For: F (actions), body, experiment library
- [ ] **Hindmarsh Sten 2021.** Hindmarsh Sten T et al. Sexual arousal gates visual processing during Drosophila courtship. *Nature*, 2021. [doi:10.1038/s41586-021-03714-w](https://doi.org/10.1038/s41586-021-03714-w)
  - B · article · open (PMC8973426) · folder `hindmarsh-sten-2021`
  - For: D2, plan phase 10, experiment library, model
- [ ] **Chen 2002.** Chen S et al. Fighting fruit flies: a model system for the study of aggression. *Proc Natl Acad Sci U S A*, 2002. [doi:10.1073/pnas.082102599](https://doi.org/10.1073/pnas.082102599)
  - B · article · open (PMC122828) · folder `chen-2002`
  - For: experiment library, plan phase 12 (chamber for two flies)
- [ ] **Cao 2026.** Cao S, Anderson DJ. Neural coordination of wing and leg movements during a terrestrial threat display. *Curr Biol*, 2026. [doi:10.1016/j.cub.2026.09.056](https://doi.org/10.1016/j.cub.2026.09.056)
  - B · article · unknown · folder `cao-2026`
  - For: experiment library, harness

### Navigation, exploration and the standard assays

- [ ] **Soibam 2012.** Soibam B et al. Open-field arena boundary is a primary object of exploration for Drosophila. *Brain Behav*, 2012. [doi:10.1002/brb3.36](https://doi.org/10.1002/brb3.36)
  - A · article · open (PMC3345355) · folder `soibam-2012`
  - For: D1, plan phase 12 (open field), experiment library
- [ ] **Kim 2017c.** Kim IS, Dickinson MH. Idiothetic Path Integration in the Fruit Fly Drosophila melanogaster. *Curr Biol*, 2017. [doi:10.1016/j.cub.2017.06.026](https://doi.org/10.1016/j.cub.2017.06.026)
  - B · article · unknown · folder `kim-2017c`
  - For: D2, D3, C5, plan phase 12, experiment library
- [ ] **Corfas 2019.** Corfas RA, Sharma T, Dickinson MH. Diverse Food-Sensing Neurons Trigger Idiothetic Local Search in Drosophila. *Curr Biol*, 2019. [doi:10.1016/j.cub.2019.03.004](https://doi.org/10.1016/j.cub.2019.03.004)
  - B · article · open (PMC6532790) · folder `corfas-2019`
  - For: experiment library, D2
- [ ] **Colomb 2012.** Colomb J et al. Open source tracking and analysis of adult Drosophila locomotion in Buridan's paradigm with and without visual targets. *PLoS One*, 2012. [doi:10.1371/journal.pone.0042247](https://doi.org/10.1371/journal.pone.0042247)
  - B · article · open (PMC3415391) · folder `colomb-2012`
  - For: plan phase 12, experiment library
- [ ] **Simon 2010.** Simon JC, Dickinson MH. A new chamber for studying the behavior of Drosophila. *PLoS One*, 2010. [doi:10.1371/journal.pone.0008793](https://doi.org/10.1371/journal.pone.0008793)
  - B · article · open (PMC2811731) · folder `simon-2010`
  - For: plan phase 12, experiment library

### Predators and threats

- [ ] **Parigi 2019.** Parigi A et al. The behavioral repertoire of Drosophila melanogaster in the presence of two predator species that differ in hunting mode. *PLoS One*, 2019. [doi:10.1371/journal.pone.0216860](https://doi.org/10.1371/journal.pone.0216860)
  - A · article · open (PMC6544228) · folder `parigi-2019`
  - For: plan phase 12 (predators), experiment library
- [ ] **Combes 2012.** Combes SA et al. Linking biomechanics and ecology through predator-prey interactions: flight performance of dragonflies and their prey. *J Exp Biol*, 2012. [doi:10.1242/jeb.059394](https://doi.org/10.1242/jeb.059394)
  - B · article · unknown · folder `combes-2012`
  - For: plan phase 12 (predators)
- [ ] **Ebrahim 2015.** Ebrahim SA, Dweck HK, Stökl J, Hofferberth JE, Trona F, Weniger K, Rybak J, Seki Y, et al. Drosophila Avoids Parasitoids by Sensing Their Semiochemicals via a Dedicated Olfactory Circuit. *PLoS Biol*, 2015. [doi:10.1371/journal.pbio.1002318](https://doi.org/10.1371/journal.pbio.1002318)
  - B · article · open (PMC4687525) · folder `ebrahim-2015`
  - For: plan phase 12, experiment library

### Ageing, temperature and rearing

- [ ] **Overman 2022.** Overman KE et al. Measuring the repertoire of age-related behavioral changes in Drosophila melanogaster. *PLoS Comput Biol*, 2022. [doi:10.1371/journal.pcbi.1009867](https://doi.org/10.1371/journal.pcbi.1009867)
  - B · article · open (PMC8903287) · folder `overman-2022`
  - For: D5
- [ ] **Carey 2006.** Carey JR et al. Age-specific and lifetime behavior patterns in Drosophila melanogaster and the Mediterranean fruit fly, Ceratitis capitata. *Exp Gerontol*, 2006. [doi:10.1016/j.exger.2005.09.014](https://doi.org/10.1016/j.exger.2005.09.014)
  - B · article · open (PMC2387245) · folder `carey-2006`
  - For: D1, D5, finding 33
- [ ] **Soto-Padilla 2018.** Soto-Padilla A et al. Thermosensory perception regulates speed of movement in response to temperature changes in Drosophila melanogaster. *J Exp Biol*, 2018. [doi:10.1242/jeb.174151](https://doi.org/10.1242/jeb.174151)
  - B · article · unknown · folder `soto-padilla-2018`
  - For: D5, G (reduced body speed)
- [ ] **Li 2021.** Li W et al. Chronic social isolation signals starvation and reduces sleep in Drosophila. *Nature*, 2021. [doi:10.1038/s41586-021-03837-0](https://doi.org/10.1038/s41586-021-03837-0)
  - B · article · open (PMC8429171) · folder `li-2021`
  - For: D5, D2, plan phase 10

### Latencies of whole behaviours, and what ends a flight

- [ ] **Bath 2014.** Bath DE et al. FlyMAD: rapid thermogenetic control of neuronal activity in freely walking Drosophila. *Nat Methods*, 2014. [doi:10.1038/nmeth.2973](https://doi.org/10.1038/nmeth.2973)
  - A · article · unknown · folder `bath-2014`
  - For: Q030, L8, experiment library
- [ ] **DeAngelis 2020.** DeAngelis BD et al. Spatiotemporally precise optogenetic activation of sensory neurons in freely walking Drosophila. *Elife*, 2020. [doi:10.7554/elife.54183](https://doi.org/10.7554/eLife.54183)
  - B · article · open (PMC7198233) · folder `deangelis-2020`
  - For: Q030, Q010, Q005, experiment library
- [ ] **Getting 1971.** Peter A. Getting. The sensory control of motor output in fly proboscis extension. *Journal of Comparative Physiology A*, 1971. [consensus.app/papers/details/w:c91623fc-cf4d-4393-ab32-5d56351e8b0e/?utm_source=claude_desktop](https://consensus.app/papers/details/w:c91623fc-cf4d-4393-ab32-5d56351e8b0e/?utm_source=claude_desktop)
  - B · article · unknown · folder `getting-1971`
  - For: Q030, B10

## Not found: can you find these?

Things the searches looked for and could not reach, or that are remembered and could not be confirmed. Anything marked "from memory" may have a detail wrong: the title, the year or the authors.

**Tables and deposits that belong to sources above**

- [ ] The supplementary table of **Azevedo 2024** that gives, for each leg motor neuron, its muscle. The searches saw that it exists and did not see the table (Q028).
- [ ] **Table S1 of Tastekin et al. 2026** (the body IDs of the taste neurons). The project holds the article and not this table.
- [ ] A table of **viewing direction per ommatidium** from Zhao 2025: whether its data deposit or the `data` folder of its code repository holds one was not confirmed (Q023).
- [ ] The **Figshare deposit of the flybody article** (Vaxenburg 2025, its reference 20: confocal stacks, walking and flight data, trained controllers). No address was found.
- [ ] An **effect table for Cande 2018** (the descending neuron activation screen). Its Dryad deposit holds movies only.
- [ ] Data from the **FlyPEZ take-off experiments** (Williamson 2018, von Reyn 2014, Dombrovski 2023). No repository was seen.
- [ ] The **videos or behaviour-space data of Berman 2014**, the **Fly-vs-Fly dataset** (Eyjolfsdottir and colleagues, ECCV 2014, [doi:10.1007/978-3-319-10605-2_50](https://doi.org/10.1007/978-3-319-10605-2_50)), and the **Zenodo record of Geissmann 2019**.
- [ ] Raw **feeding microstructure data** (flyPAD, Expresso, FLIC). No public repository was found for the original articles.
- [ ] Data deposits for the **whole-brain recordings** of Schaffer 2023, Mann 2017, Turner 2021, Mann 2021 and Gauthey 2026 (section 2). None was seen.
- [ ] The **archived raw output of the published model** (Shiu et al. 2024), for the Giant Fiber figure of the LC4 experiment (Q018). Its address was not seen.
- [ ] Data deposits for Mendes 2013, Wosnitza 2013, Bidaye 2020, Yang 2024, Braun 2024, Pugliese 2026 and Karashchuk 2025 (all in section 5) were not looked for.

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
- [ ] Fraenkel G, 1930s, on the tarsal reflex (loss of ground contact starting flight) in larger flies (Q003).

**Recent sources the tools did not return, from memory**

- [ ] Tschopp FD, Reiser MB and Turaga SC, "A connectome based hexagonal lattice convolutional network model of the Drosophila visual system", arXiv, 2018.
- [ ] van Breugel F and Dickinson MH, "The visual control of landing and obstacle avoidance in the fruit fly Drosophila melanogaster", *Journal of Experimental Biology*, 2012.
- [ ] Cruz TL, Pérez SM and Chiappe ME, "Motor context coordinates visually guided walking in Drosophila", 2021.
- [ ] Mussells Pires P and others, "Converting an allocentric goal into an egocentric steering signal", *Nature*, 2024.
- [ ] DOIs for three preprints found only through an index (An 2026, Higuchi 2022, Xi 2025) and for Lin 2022 (*Nature Reviews Physics*): their links in section 2 are index pages, not the papers.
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
- A report that a fly puts out its proboscis to a looming object (Q027), that touch on a leg turns the fly towards it (Q010), or that losing ground contact starts flight in *Drosophila* (Q003).
- One downloadable table of "cell type, manipulation, behaviour, size of effect" from the large screens.
