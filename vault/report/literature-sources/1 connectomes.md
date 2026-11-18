> Search notes of 2026-11-16, kept as they were written. A search agent found each source with PubMed, Consensus, a web search or alphaXiv and read no more of it than its entry says (`read:`). Nothing here has been reviewed. What an entry says a source "has" rests on its abstract; treat it as a lead. The list to fetch from is `vault/source/index.md`, where each source appears once; a key there can differ by a letter from the key here, and the DOI is what matches them. See `README.md` in this folder.

### 1. The connectomes and their data releases

- [ ] **[[Berg 2026]].** Berg S, Beckett IR, Costa M, Schlegel P, Januszewski M, Marin EC, Nern A, Preibisch S, et al. (111 authors; last: Hess HF, Rubin GM, Jefferis GSXE). Sexual dimorphism in the complete Drosophila male central nervous system connectome. *Cell* 189(18):5504-5526.e15, 2026.
  - link: <https://doi.org/10.1016/j.cell.2026.08.015>
  - kind: article
  - access: unknown at the journal (PubMed lists no PMC id for the Cell version, PMID 42691995); the preprint is open (bioRxiv, PMC12636603, doi 10.1101/2025.10.09.680999, title there "Sexual dimorphism in the complete connectome of the Drosophila male central nervous system")
  - wanted for: The article of the project's own dataset, which [[references|references.md]] still cites as "Berg et al. 2025", not read. The preprint's methods (read in part) give the animal (a five-day-old male from a cross of Canton S [[limitations#^G1|G1]] x w1118; only the dissected CNS was imaged), the transmitter classifier (ground truth of ten transmitters, seven output classes, the rule by which a neuron is "unclear"), synapse detection precision and recall (0.82/0.81), completion rates (94% of presynapses, 42% of postsynapses), the thresholds at which a connection is reliable across hemispheres and across brains, the factor (0.581) by which male edge weights were scaled to compare with FlyWire, and that some R1-6 photoreceptors could not be reconstructed. Bears on: [[limitations#^A1|A1]], [[limitations#^A2|A2]], [[limitations#^A3|A3]], [[limitations#^A5|A5]], [[limitations#^A6|A6]], [[limitations#^B4|B4]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[Q023 photoreceptor columns|Q023]], [[Q029 which animal is the body|Q029]], [[references|references.md]].
  - data: <https://male-cns.janelia.org/> (landing page); <https://github.com/flyconnectome/2025malecns> (derived tables); <https://github.com/funkelab/synister_malecns> (transmitter training and inference code, as given in the preprint; not opened)
  - priority: A
  - read: abstract, and page (parts of the preprint's full text at PMC, through a summarising fetch); found with: PubMed

- [ ] **MaleCNS v1.0 release.** FlyEM (HHMI Janelia) with the University of Cambridge, MRC LMB and Google Research (the organisations the page links; it gives no author list). Male CNS Connectome: download page for v1.0 (released June 8, 2026; v0.9 was October 5, 2025). *male-cns.janelia.org*, 2026.
  - link: <https://male-cns.janelia.org/download/>
  - kind: dataset
  - access: open (the page states CC-BY 4.0)
  - wanted for: The exact files behind the project's graph: flat Feather tables at `https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/` (body annotations, `body-neurotransmitters-male-cns-v1.0.feather` with the per-neuron transmitter predictions, connectome weights, synapse points, and `tbar-neurotransmitters-male-cns-v1.0.feather` with per-synapse transmitter probabilities), skeletons, the neuPrint database (`male-cns:v1.0`) and the EM volume under `gs://flyem-male-cns/`. The per-synapse probabilities are what a less coarse sign rule would start from. Bears on: [[limitations#^A1|A1]], [[limitations#^A3|A3]], [[limitations#^B5|B5]], the builder in `crates/drosophila-core/src/data/`.
  - priority: A
  - read: page; found with: WebSearch

- [ ] **2025malecns repository.** flyconnectome. Supplemental data for Berg et al. (2025). *GitHub*, 2025-2026.
  - link: <https://github.com/flyconnectome/2025malecns>
  - kind: dataset
  - access: open (the page states no licence)
  - wanted for: Beyond the two tables the project already uses, it lists `mcns_fw_edge_comp.feather` and `mcns_fw_edge_comp_mappings.json` (edge weights compared between MaleCNS and FlyWire, with a verdict on dimorphism), `male-cns-v1.0-synapse-tbar-precision-recall-by-roi.csv` and `male-cns-v1.0-traced-synapse-capture-by-roi.csv` (synapse detection accuracy and capture by region), and a table of sensorimotor information flow. The edge comparison may let the inputs of the two [[MN9]] and the two [[DNa02]] neurons be compared with the female brain without building a FlyWire graph. Bears on: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^L3|L3]].
  - priority: A
  - read: page; found with: WebSearch

- [ ] **Dorkenwald 2024.** Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Lin A, Costa M, et al. (last: Seung HS, Murthy M, FlyWire Consortium). Neuronal wiring diagram of an adult brain. *Nature* 634(8032):124-138, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07558-y>
  - kind: article
  - access: open (PMC11446842)
  - wanted for: The FlyWire whole-brain connectome of an adult female (139,255 neurons), the second animal for anything in the brain and the connectome the published model was fitted on. Wanted for how the connections, thresholds and transmitter assignments of that dataset were made, so that a result on MaleCNS can be repeated on it. Bears on: [[limitations#^A1|A1]], [[limitations#^B4|B4]], [[limitations#^L3|L3]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]].
  - data: <https://doi.org/10.5281/zenodo.10676866> (v783 synapse and connection tables, CC BY 4.0)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **FlyWire v783 connectivity.** FlyWire Consortium. FlyWire Whole-brain Connectome Connectivity Data, version 783.0. *Zenodo*, 2024.
  - link: <https://doi.org/10.5281/zenodo.10676866>
  - kind: dataset
  - access: open (CC BY 4.0, per the record)
  - wanted for: The files to build a FlyWire graph: `proofread_connections_783.feather` (852 MB; neuron-to-neuron connections per neuropil with synapse counts and mean transmitter probabilities), `flywire_synapses_783.feather` (9.5 GB; about 130 million synapses with transmitter predictions), per-neuron synapse counts and the list of proofread root IDs. Bears on: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[backlog|backlog.md]] (presets for a second connectome).
  - priority: A
  - read: page; found with: WebSearch

- [ ] **Schlegel 2024.** Schlegel P, Yin Y, Bates AS, Dorkenwald S, Eichler K, Brooks P, Han DS, Gkantia M, et al. (last: Hartenstein V, Bock DD, Jefferis GSXE). Whole-brain annotation and multi-connectome cell typing of Drosophila. *Nature* 634(8032):139-152, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07686-5>
  - kind: article
  - access: open (PMC11446831)
  - wanted for: The comparison of FlyWire with hemibrain: about a third of hemibrain cell types could not be re-identified, a definition of cell type that holds across brains, "simple heuristics for the reliability of connections between brains", and stereotypy with occasional variability in neuron count and connectivity. The source for how strong a connection must be before a left-right or animal-to-animal difference means anything. Bears on: [[limitations#^A1|A1]], [[limitations#^A5|A5]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]].
  - data: <https://doi.org/10.5281/zenodo.10877326> (skeletons and NBLAST scores, CC BY 4.0); annotations in the next entry
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **flywire_annotations.** flyconnectome. Neuron annotations for the FlyWire 783 release (supplemental files of Schlegel et al. 2024, since extended). *GitHub*, 2024-2026.
  - link: <https://github.com/flyconnectome/flywire_annotations>
  - kind: dataset
  - access: open (the page states no licence)
  - wanted for: `supplemental_files/Supplemental_file1_neuron_annotations.tsv`: per neuron the class, cell type, `hemibrain_type`, side, nerve, lineage, transmitter, `synonyms`, and a `supertype` column that the page says matches the MaleCNS entry in neuPrint. This is the table that carries a selector written for MaleCNS over to FlyWire, and a second place to look for literature names. Bears on: [[limitations#^A1|A1]], [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], [[Q006 steering bias|Q006]], [[Q019 sapkal name correspondence|Q019]].
  - priority: A
  - read: page; found with: WebSearch

- [ ] **Codex.** FlyWire (Princeton Neuroscience Institute). Codex, the Connectome Data Explorer: download page. *codex.flywire.ai*.
  - link: <https://codex.flywire.ai/api/download>
  - kind: database
  - access: open after signing in (the page states no data licence; it refers to the FlyWire terms of service)
  - wanted for: One place that offers five datasets for download in one format: FAFB v783 (139,255 neurons), BANC v888 (158,262), MANC v1.2.1 (23,665), the male optic lobe v1.1 (52,445) and MaleCNS v1.0 (166,700). Its "visual columns" page (<https://codex.flywire.ai/app/visual_columns_challenge>) gives an assignment of 23,452 columnar neurons of the FAFB right optic lobe to 796 columns. Bears on: [[limitations#^A1|A1]], [[Q023 photoreceptor columns|Q023]].
  - priority: B
  - read: page; found with: WebSearch

- [ ] **Matsliah 2024.** Matsliah A, Yu SC, Kruk K, Bland D, Burke AT, Gager J, Hebditch J, Silverman B, et al. (last: Kim SS, Murthy M, Seung HS). Neuronal parts list and wiring diagram for a visual system. *Nature* 634(8032):166-180, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07981-1>
  - kind: article
  - access: open (PMC11446827)
  - wanted for: The cell types intrinsic to the optic lobe in the female brain and the rules of connection between them, the counterpart of the male optic lobe catalogue for checking a visual pathway in a second animal. Bears on: [[limitations#^A1|A1]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Scheffer 2020.** Scheffer LK, Xu CS, Januszewski M, Lu Z, Takemura SY, Hayworth KJ, Huang GB, Shinomiya K, et al. (108 authors; last: Hess HF, Jain V, Plaza SM). A connectome and analysis of the adult Drosophila central brain. *eLife* 9, 2020.
  - link: <https://doi.org/10.7554/eLife.57443>
  - kind: article
  - access: open (PMC7546738)
  - wanted for: The hemibrain: a third brain (a large part of one female central brain) and the origin of many type names that MaleCNS and FlyWire carry. Wanted for its methods on synapse finding and proofreading and for the `hemibrainType` names the project's tables use. Bears on: [[limitations#^A1|A1]], [[limitations#^A5|A5]].
  - data: <https://www.janelia.org/project-team/flyem/hemibrain> (v1.2 adjacency tables at `https://storage.cloud.google.com/hemibrain/v1.2/exported-traced-adjacencies-v1.2.tar.gz`; the page states CC-BY)
  - priority: B
  - read: abstract, and page (the release page); found with: PubMed

- [ ] **Takemura 2024.** Takemura Shin-ya, Hayworth KJ, Huang GB, Januszewski M, Lu Z, Marin EC, et al. (84 authors; last: Jefferis GSXE, Berg S). A Connectome of the Male Drosophila Ventral Nerve Cord. *eLife* (reviewed preprint), 2024.
  - link: <https://doi.org/10.7554/eLife.97769>
  - kind: preprint
  - access: open (eLife; also bioRxiv doi 10.1101/2023.06.05.543757)
  - wanted for: MANC, a second male nerve cord: the place to check on another male any nerve cord result from MaleCNS (leg and wing motor circuits, the halting neurons). Bears on: [[limitations#^A1|A1]], [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]].
  - data: <https://www.janelia.org/project-team/flyem/manc-connectome> (flat files in the Google bucket `flyem-manc-exports`; neuPrint `manc:v1.2.1`; the page states CC-BY)
  - priority: B
  - read: abstract (bioRxiv record), and page (the release page); found with: WebSearch

- [ ] **Marin 2024.** Marin EC, Morris BJ, Stürner T, Champion AS, Krzeminski D, Badalamente G, et al. (23 authors; last: Shepherd D, Jefferis GSXE). Systematic annotation of a complete adult male Drosophila nerve cord connectome reveals principles of functional organisation. *eLife* (reviewed preprint), 2024.
  - link: <https://doi.org/10.7554/eLife.97766>
  - kind: preprint
  - access: open (eLife; also bioRxiv doi 10.1101/2023.06.05.543407)
  - wanted for: Where the nerve cord's systematic names come from (the scheme behind names such as [[AN19A018]]): hemilineages, serial sets across segments that were "crucial for systematic typing of motor neurons and sensory neurons", a sensory modality for over 5,000 sensory neurons, and the finding that a hemilineage's larval-born neurons generally share a transmitter while earlier-born ones often differ. Bears on: [[limitations#^A3|A3]], [[limitations#^A4|A4]], [[limitations#^A5|A5]], [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]].
  - priority: A
  - read: abstract (bioRxiv record); found with: WebSearch

- [ ] **[[Cheong 2026]].** Cheong HSJ, Eichler K, Stürner T, Asinof SK, Champion AS, Marin EC, Oram TB, Sumathipala M, et al. (16 authors; last: FlyEM Project Team, Jefferis GSXE, Card GM). Organization of circuits linking descending input to motor output in the Drosophila Male Adult Nerve Cord connectome. *eLife* 13, 2026.
  - link: <https://doi.org/10.7554/eLife.96084>
  - kind: article
  - access: open (PMC13384506)
  - wanted for: All descending and motor neurons of MANC proofread and matched by shape to light microscopy, with the communities of neurons tied to walking, flight steering, flight power and combined wing and leg action; direct connections from descending to motor neurons are reported to be infrequent. The basis for reading motor neuron types onto muscles and for the names of descending neurons. Bears on: [[limitations#^A5|A5]], [[limitations#^A9|A9]], [[Q013 flight turn neurons|Q013]], [[Q028 leg motor neurons|Q028]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Azevedo 2024]].** Azevedo A, Lesser E, Phelps JS, Mark B, Elabbady L, Kuroda S, Sustar A, Moussa A, et al. (35 authors; last: Macrina T, Lee WA, Tuthill JC). Connectomic reconstruction of a female Drosophila ventral nerve cord. *Nature* 631(8020):360-368, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07389-x>
  - kind: article
  - access: open (PMC11348827)
  - wanted for: FANC, a female nerve cord (about 45 million synapses, 14,600 cell bodies), with "a motor neuron atlas": the muscle targets of leg and wing motor neurons mapped with driver lines and X-ray holographic nanotomography. This is a published map from motor neuron to muscle, which the project has only from memory. Bears on: [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], [[limitations#^A1|A1]].
  - data: <https://github.com/htem/FANC_auto_recon> (the `fanc` package, GPL-3.0; the page says the latest reconstruction is restricted to authorised members of the FANC community, through CAVE)
  - priority: A
  - read: abstract, and page (the repository); found with: PubMed

- [ ] **Phelps 2021.** Phelps JS, Hildebrand DGC, Graham BJ, Kuan AT, Thomas LA, Nguyen TM, Buhmann J, Azevedo AW, et al. (15 authors; last: Funke J, Tuthill JC, Lee WA). Reconstruction of motor control circuits in adult Drosophila using automated transmission electron microscopy. *Cell* 184(3):759-774.e18, 2021.
  - link: <https://doi.org/10.1016/j.cell.2020.12.013>
  - kind: article
  - access: open (PMC8312698)
  - wanted for: The FANC image volume and a reconstruction of all 507 motor neurons that control the limbs, with a class of leg sensory neurons that synapse directly on the motor neurons with the largest axons. A count to hold the project's 381 leg motor neurons against. Bears on: [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lesser 2024.** Lesser E, Azevedo AW, Phelps JS, Elabbady L, Cook A, Syed DS, Mark B, Kuroda S, et al. (33 authors; last: Dickinson M, Lee WA, Tuthill JC). Synaptic architecture of leg and wing premotor control networks in Drosophila. *Nature* 631(8020):369-377, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07600-z>
  - kind: article
  - access: open (PMC11356479)
  - wanted for: Premotor networks cluster into modules that link motor neurons of muscles with related functions; in most leg modules a premotor neuron's synaptic weight is in proportion to the size of the motor neuron, a wiring basis for recruitment order, and the wing networks lack this. A result a model driven muscle by muscle should reproduce. Bears on: [[limitations#^A9|A9]], [[Q028 leg motor neurons|Q028]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Bates 2026.** Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, Perlman E, Delgado KM, et al. (101 authors; last: Drugowitsch J, Wilson RI, Lee WA). Distributed control circuits across a brain-and-cord connectome. *Nature* 656(8129):957-970, 2026.
  - link: <https://doi.org/10.1038/s41586-026-10735-w>
  - kind: article
  - access: open (PMC13518251)
  - wanted for: BANC, the only other connectome that joins brain and nerve cord in one animal (an adult female), so the only second animal on which a whole sensory-to-motor experiment can be repeated. A web search result quotes the article as saying the R1-R6 photoreceptors and the lamina are not in the dataset. Bears on: [[limitations#^A1|A1]], [[limitations#^L1|L1]], [[limitations#^L3|L3]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]].
  - data: <https://doi.org/10.7910/DVN/7WTH1N> (next entry); <https://github.com/htem/BANC-project> (code, CC BY 4.0)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **BANC v888 data.** Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, et al. Publication version: Distributed control circuits across a brain-and-cord connectome. *Harvard Dataverse*, 2026.
  - link: <https://doi.org/10.7910/DVN/7WTH1N>
  - kind: dataset
  - access: open (CC BY 4.0, per the record)
  - wanted for: The citable snapshot of BANC: per-neuron metadata (cell type, transmitter, hemilineage, behavioural function, identity across datasets), edge lists, per-synapse tables and transmitter predictions. The project's repository page says Codex (`codex.flywire.ai/banc`) holds the version that is still being updated. Bears on: [[limitations#^A1|A1]], [[backlog|backlog.md]] (a second connectome).
  - priority: A
  - read: page (the project repository and the DataCite record); found with: WebSearch

- [ ] **Compiled connectome tables.** Dorkenwald S, Bates AS (instructors), with tools by Schlegel P and Jefferis GSXE. fly_connectome_data_tutorial. *GitHub*, with data in the Google bucket `gs://lee-lab_brain-and-nerve-cord-fly-connectome/compiled_data/`.
  - link: <https://github.com/sjcabs/fly_connectome_data_tutorial>
  - kind: dataset
  - access: open (code MIT; data CC-BY as set by each dataset's creators, per the page)
  - wanted for: Metadata, edge lists and synapse tables for BANC (`banc_888`), FAFB (`fafb_783`), MANC (`manc_121`), hemibrain (`hemibrain_121`) and MaleCNS (`malecns_09`, the v0.9 release) in one schema (`super_class`, `cell_class`, `cell_sub_class`, `cell_type`, transmitter, lineage). The shortest way to a builder for a second connectome. Bears on: [[limitations#^A1|A1]], [[backlog|backlog.md]].
  - priority: A
  - read: page; found with: WebSearch

- [ ] **[[Nern 2025]].** Nern A, Loesche F, Takemura SY, Burnett LE, Dreher M, Gruntman E, Hoeller J, Huang GB, et al. (71 authors; last: Berg S, Rubin GM, Reiser MB). Connectome-driven neural inventory of a complete visual system. *Nature* 641(8065):1225-1237, 2025.
  - link: <https://doi.org/10.1038/s41586-025-08746-0>
  - kind: article
  - access: open (PMC12119369)
  - wanted for: The right optic lobe of the MaleCNS animal: about 53,000 neurons in 732 types. From the full text (read in part): the hexagonal column coordinates "correspond one-for-one to lenses on the compound eye, except for some edge lenses"; the eye's equator was found by counting photoreceptors in lamina cartridges; the lamina is the one neuropil not fully included, R1-R6 and R7/R8 are undercounted; new expression data by FISH and EASI-FISH for 66 more cell types; transmitters predicted are [[acetylcholine]], [[glutamate]], [[GABA]], [[histamine]], [[dopamine]], [[octopamine]] and [[serotonin]]; Mi15 and R8 are named as cases with markers of two transmitters. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A3|A3]], [[limitations#^A6|A6]], [[limitations#^A7|A7]], [[limitations#^B2|B2]], [[limitations#^B5|B5]].
  - data: neuPrint dataset `optic-lobe:v1.1`; <https://github.com/reiserlab/male-drosophila-visual-system-connectome-code> (GPL-3.0); cell type explorer <https://reiserlab.github.io/celltype-explorer-drosophila-male-cns/>
  - priority: A
  - read: abstract, and page (parts of the PMC full text, through a summarising fetch); found with: PubMed

- [ ] **[[Zhao 2025]].** Zhao A, Gruntman E, Nern A, Iyer N, Rogers EM, Koskela S, Siwanowicz I, Dreher M, Flynn MA, Laughland C, Ludwig H, Thomson A, Moran C, Gezahegn B, Bock DD, Reiser MB. Eye structure shapes neuron function in Drosophila motion vision. *Nature* 646(8083):135-142, 2025.
  - link: <https://doi.org/10.1038/s41586-025-09276-5>
  - kind: article
  - access: open (PMC12488493)
  - wanted for: The published map [[Q023 photoreceptor columns|Q023]] asks for. Whole-head micro-CT scans give the viewing direction of every facet, and medulla columns (defined by [[Mi1]] neurons of the FAFB female brain, 779 on the right) are matched one-to-one to ommatidia. From the full text (read in part): sampling of visual space is not uniform, with the smallest angle between ommatidia at the front near the equator; the field reaches from under 10 degrees into the other side in front to about 155 degrees behind, and down to about -70 degrees; binocular overlap is under 20 degrees; the +h axis of the column grid points to the posterior medulla, which is the anterior eye because of the optic chiasm. The numbers per ommatidium are in figures and the deposited data, not in the text read. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[deviations|deviations.md]] section [[deviations#4. Visual input at motion and loom cells|4]], `crates/drosophila-core/src/sim/eye.rs`.
  - data: <https://doi.org/10.25378/janelia.29111339.v1> (next entry); code <https://github.com/reiserlab/eyemap_T4>
  - priority: A
  - read: abstract, and page (parts of the PMC full text, through a summarising fetch); found with: PubMed

- [ ] **Eye map micro-CT data.** Iyer N, Zhao A, Siwanowicz I, Rogers EM. uCT and confocal data for drosophila eyemap. *Janelia Research Campus (figshare)*, 2025.
  - link: <https://doi.org/10.25378/janelia.29111339.v1>
  - kind: dataset
  - access: open (CC BY 4.0, per the record)
  - wanted for: The micro-CT head scans from which the ommatidia directions of [[Zhao 2025|Zhao et al. 2025]] were measured (lens and photoreceptor-tip pairs give each direction). With the code repository (`proc_uCT.R`, `proc_eyemap.R`, a `data/` folder; not opened) it may yield a table of viewing direction per ommatidium to replace the 5-degree lattice. The scanned flies were six- to seven-day-old females, not the MaleCNS male. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]].
  - priority: A
  - read: page (the DataCite record and the code repository's front page); found with: WebSearch

- [ ] **Kind 2021.** Kind E, Longden KD, Nern A, Zhao A, Sancer G, Flynn MA, Laughland CW, Gezahegn B, et al. (17 authors; last: Rubin GM, Reiser MB, Wernet MF). Synaptic targets of photoreceptors specialized to detect color and skylight polarization in Drosophila. *eLife* 10, 2021.
  - link: <https://doi.org/10.7554/eLife.71858>
  - kind: article
  - access: open (PMC8789284)
  - wanted for: The synaptic targets of the R7 and R8 photoreceptors, including those of the dorsal rim, reconstructed by electron microscopy: what the only photoreceptors the simulated eye can drive connect to, to check against MaleCNS. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Meinertzhagen 1991.** Meinertzhagen IA, O'Neil SD. Synaptic organization of columnar elements in the lamina of the wild type in Drosophila melanogaster. *Journal of Comparative Neurology* 305(2):232-263, 1991.
  - link: <https://doi.org/10.1002/cne.903050206>
  - kind: article
  - access: unknown
  - wanted for: The reconstruction of a lamina cartridge of a female fly (R1-R6, R7/R8, L1-L5 and the other columnar cells, per a FlyBase record seen in a web search). May have the synapse counts from R1-R6 onto each lamina cell, which is what an inferred column for the dataset's `R1-R6` neurons would be checked against. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]].
  - priority: B
  - read: title; found with: PubMed

- [ ] **Matsliah 2026.** Matsliah A, Salmon CK, Bates AS, Yang HH, Lee DD, Saul LK, Silverman B, Gager J, et al. (20 authors; last: Lee WCA, Seung HS, Murthy M). Uncovering Sex Differences in the Drosophila Ventral Nerve Cord Through Connectome Alignment. *bioRxiv*, 2026.
  - link: <https://doi.org/10.64898/2026.06.14.732053>
  - kind: preprint
  - access: open (bioRxiv; PMC13307954)
  - wanted for: A method that aligns connectomes by network topology alone, used with "two complete male ventral nerve cord connectomes as references" to give cell types to about 13,000 neurons of the female cord. Evidence that there are two male nerve cords to compare, and a route to typing without hand curation. Bears on: [[limitations#^A1|A1]], [[limitations#^A5|A5]].
  - priority: B
  - read: abstract; found with: PubMed

### 2. Neurotransmitter prediction and its correction

- [ ] **[[Eckstein 2024]].** Eckstein N, Bates AS, Champion A, Du M, Yin Y, Schlegel P, Lu AK, Rymer T, et al. (23 authors; last: Hartenstein V, Jefferis GSXE, Funke J). Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. *Cell* 187(10):2574-2594.e23, 2024.
  - link: <https://doi.org/10.1016/j.cell.2024.03.016>
  - kind: article
  - access: open (PMC11106717)
  - wanted for: The method every sign in the model rests on. The abstract gives the accuracy for six transmitters together: 87% for single synapses, 94% for neurons, 91% for known cell types across a whole brain; and that neurons that develop together largely express one fast transmitter. The article may have the accuracy for each transmitter separately (a confusion matrix), which is what [[limitations|limitations.md]] [[limitations#^A3|A3]] lacks. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - data: <https://doi.org/10.5281/zenodo.10593546> (CC BY 4.0: synapse-level predictions for FAFB-FlyWire, hemibrain and MANC; `supplemental_data_1.csv`, the ground truth by cell type with the literature source; `supplemental_data_7.csv`, predictions against known transmitters by cell type; the `synister` code)
  - priority: A
  - read: abstract, and page (the Zenodo record); found with: PubMed

- [ ] **Transmitter ground truth.** funkelab / flyconnectome (the page gives no author list). drosophila_neurotransmitters: neurotransmitter ground truth. *GitHub* (the address given in Berg et al.; it now resolves to `flyconnectome/drosophila_neurotransmitters`).
  - link: <https://github.com/funkelab/drosophila_neurotransmitters>
  - kind: dataset
  - access: open (CC-BY-4.0, per the page)
  - wanted for: `gt_data.csv`: one row per cell type and study, the transmitter(s) found ([[acetylcholine]], [[glutamate]], [[GABA]], glycine, [[dopamine]], [[serotonin]], [[octopamine]], tyramine, [[histamine]], nitric oxide, each coded as positive, unknown or negative evidence), the study and a confidence of 0 to 5. The page counts over 900 cell types from 71 studies. It links cell types to MaleCNS among other datasets (`inst/extdata/cell_type_cross_matching.csv`), and the MaleCNS article names `gt_sources/male_cns/202509-male_cns_gt_data.csv` as its ground truth. This is the "identities from experiment, type by type" that [[limitations#^A3|A3]] says would lift it, and it records cotransmission. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], plan phase 10.
  - priority: A
  - read: page; found with: WebSearch

- [ ] **Lacin 2019.** Lacin H, Chen HM, Long X, Singer RH, Lee T, Truman JW. Neurotransmitter identity is acquired in a lineage-restricted manner in the Drosophila CNS. *eLife* 8, 2019.
  - link: <https://doi.org/10.7554/eLife.43701>
  - kind: article
  - access: open (PMC6504232)
  - wanted for: A transmitter map of the whole adult nerve cord by experiment: 34 hemilineages, each using one of [[acetylcholine]], [[GABA]] or [[glutamate]], with no neuron found to use more than one. An independent check, hemilineage by hemilineage, of the predicted signs of every nerve cord neuron in MaleCNS. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Davis 2020.** Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. A genetic, genomic, and computational resource for exploring neural circuit function. *eLife* 9, 2020.
  - link: <https://doi.org/10.7554/eLife.50901>
  - kind: article
  - access: open (PMC7034979)
  - wanted for: Transcriptomes of 67 visual system cell types from 100 driver lines, with which the authors identify transmitters, "including cases of apparent co-release", and generate hypotheses from receptor expression. A table of transmitter and receptor by named cell type for the part of the brain where the project's sign rule matters most ([[histamine]], [[glutamate]]). Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^B2|B2]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - data: <http://www.opticlobe.com> (named in the abstract; not opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Meissner 2019.** Meissner GW, Nern A, Singer RH, Wong AM, Malkesman O, Long X. Mapping Neurotransmitter Identity in the Whole-Mount Drosophila Brain Using Multiplex High-Throughput Fluorescence in Situ Hybridization. *Genetics* 211(2):473-482, 2019.
  - link: <https://doi.org/10.1534/genetics.118.301749>
  - kind: article
  - access: open (PMC6366916)
  - wanted for: The FISH method behind much of the ground truth: eight transmitter phenotypes detected in whole brains, with examples of coexpression and of the transmitters of named cell types. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Wolff 2025.** Wolff T, Eddison M, Chen N, Nern A, Sundaramurthi P, Sitaraman D, Rubin GM. Cell type-specific driver lines targeting the Drosophila central complex and their use to investigate neuropeptide expression and sleep regulation. *eLife* 14, 2025.
  - link: <https://doi.org/10.7554/eLife.104764>
  - kind: article
  - access: open (PMC12005719)
  - wanted for: Transmitter and neuropeptide expression by in situ hybridisation in named central complex types: 51 of 85 types examined express at least one neuropeptide, 21 several, and all of them also a small-molecule transmitter. A measure of how common cotransmission with peptides is in one well-typed region. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Deng 2019.** Deng B, Li Q, Liu X, Cao Y, Li B, Qian Y, Xu R, Mao R, Zhou E, Zhang W, Huang J, Rao Y. Chemoconnectomics: Mapping Chemical Transmission in Drosophila. *Neuron* 101(5):876-893.e4, 2019.
  - link: <https://doi.org/10.1016/j.neuron.2019.01.045>
  - kind: article
  - access: unknown
  - wanted for: Knock-in lines for the genes of transmitters, modulators, peptides and their receptors; reports "the coexistence of specific transmitters but mutual exclusion of the major inhibitory and excitatory transmitters in the same neurons". Support, or a limit, for giving a neuron one sign. Bears on: [[limitations#^B5|B5]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Croset 2018.** Croset V, Treiber CD, Waddell S. Cellular diversity in the Drosophila midbrain revealed by single-cell transcriptomics. *eLife* 7, 2018.
  - link: <https://doi.org/10.7554/eLife.34550>
  - kind: article
  - access: open (PMC5927767)
  - wanted for: Single-cell transcriptomes of the central brain in which every neuron is typed by the transmitter or modulator it makes, with peptides that are preferentially co-expressed with a given fast transmitter or monoamine, and receptor subunit expression. Proportions of each transmitter to hold the predicted proportions against. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Nässel 2018.** Nässel DR. Substrates for Neuronal Cotransmission With Neuropeptides and Small Molecule Neurotransmitters in Drosophila. *Frontiers in Cellular Neuroscience* 12:83, 2018.
  - link: <https://doi.org/10.3389/fncel.2018.00083>
  - kind: review
  - access: open (PMC5885757)
  - wanted for: A review of which fly neurons hold a neuropeptide together with a small-molecule transmitter: a way into the cotransmission literature that the one-sign rule leaves out. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Liu 2013.** Liu WW, Wilson RI. [[glutamate|Glutamate]] is an inhibitory neurotransmitter in the Drosophila olfactory system. *PNAS* 110(25):10294-10299, 2013.
  - link: <https://doi.org/10.1073/pnas.1220560110>
  - kind: article
  - access: open (PMC3690841)
  - wanted for: The primary evidence that [[glutamate]] inhibits in the central brain: iontophoresed [[glutamate]] hyperpolarises all major cell types of the antennal lobe, blocked by picrotoxin or by knockdown of the glutamate-gated chloride channel GluClα. The measured basis of the rule "[[glutamate]] inhibits", and the receptor on which it depends. Bears on: [[limitations#^B5|B5]], [[limitations#^A3|A3]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Pantazis 2008.** Pantazis A, Segaran A, Liu CH, Nikolaev A, Rister J, Thum AS, Roeder T, Semenov E, Juusola M, Hardie RC. Distinct roles for two [[histamine]] receptors (hclA and hclB) at the Drosophila photoreceptor synapse. *Journal of Neuroscience* 28(29):7250-7259, 2008.
  - link: <https://doi.org/10.1523/JNEUROSCI.1654-08.2008>
  - kind: article
  - access: open (PMC6670387)
  - wanted for: [[histamine|Histamine]] is the photoreceptor transmitter and directly gates chloride channels on the large monopolar cells; the native receptor's sensitivity is given (EC50 25 micromolar for the HCLA homomer, close to native). The sign for the 7,891 histaminergic neurons that the published rule does not cover. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[Q023 photoreceptor columns|Q023]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Yu 2025.** Yu SC, Bae JA, Matsliah A, Dorkenwald S, Gager J, Hebditch J, et al. (13 authors; last: Seung S, Murthy M). New Synapse Detection in the Whole-Brain Connectome of Drosophila. *bioRxiv*, 2025.
  - link: <https://doi.org/10.1101/2025.07.11.664377>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: A second set of synapses for the whole FlyWire brain (the "Princeton synapses"), with up to 0.23 better F-score where the first set was poor: Johnston's organ neurons, photoreceptors, neurons with dark cytosol, axo-axonic synapses; and better left-right symmetry scores, most of all for photoreceptors. Says that some apparent asymmetries and dead sensory paths in a connectome are detection errors, and which FlyWire synapse set to use. Bears on: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - priority: B
  - read: abstract; found with: Consensus

### 3. Synapse counts, physiological strength, error and variability

- [ ] **[[Liu 2022]].** Liu TX, Davoudian PA, Lizbinski KM, Jeanne JM. Connectomic features underlying diverse synaptic connection strengths and subcellular computation. *Current Biology* 32(3):559-569.e5, 2022.
  - link: <https://doi.org/10.1016/j.cub.2021.11.056>
  - kind: article
  - access: open (PMC8825683)
  - wanted for: The direct comparison the model's "one weight per contact" needs: in an olfactory network, anatomy and physiology of the same connections compared, with the result that "synapse density and location jointly predict the amplitude of the somatic postsynaptic potential evoked by a single presynaptic spike". May have millivolts per synapse to hold against 0.275 mV. Bears on: [[limitations#^B3|B3]], [[limitations#^B4|B4]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Currier 2025.** Currier TA, Clandinin TR. Infrequent strong connections constrain connectomic predictions of neuronal function. *Cell* 188(16):4366-4381.e14, 2025.
  - link: <https://doi.org/10.1016/j.cell.2025.05.007>
  - kind: article
  - access: unknown
  - wanted for: Visual responses of 43 cell types measured and compared with what the connectome predicts: good for some properties (orientation tuning), poor for others (receptive field size); strong inputs are more alike in function than chance and count for more than their share. A measured statement of how far a count of contacts predicts function, and a set of 43 response measurements to test a model against. Bears on: [[limitations#^B4|B4]], [[limitations#^L4|L4]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **[[Scheffer 2025]].** Scheffer LK. Synapse Detection Efficiency in EM Drosophila Connectomics. *bioRxiv*, 2025.
  - link: <https://doi.org/10.1101/2025.10.16.682869>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Raw synapse counts compared across FANC, MANC, FAFB (both synapse sets), MaleCNS, BANC and hemibrain: where one volume was reconstructed by both techniques, FIB-SEM data (MaleCNS, MANC, hemibrain) show more synapses than serial-section data (FAFB, FANC, BANC), "typically by more than 40%". So a weight per contact fitted on FlyWire does not carry over to MaleCNS unchanged. Bears on: [[limitations#^B4|B4]], [[limitations#^A1|A1]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Tobin 2017.** Tobin WF, Wilson RI, Lee WA. Wiring variations that enable and constrain neural computation in a sensory microcircuit. *eLife* 6, 2017.
  - link: <https://doi.org/10.7554/eLife.24838>
  - kind: article
  - access: open (PMC5440167)
  - wanted for: All receptor axons and projection neurons of a left-right pair of glomeruli in one brain: synapse number varies with the size of the postsynaptic dendrite, ipsilateral inputs make more synapses than contralateral ones, and there is imprecision that lowers performance. A measured case of left-right difference inside one animal, and of count not equalling strength. Bears on: [[limitations#^A1|A1]], [[limitations#^B4|B4]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Kazama 2008.** Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. *Neuron* 58(3):401-413, 2008.
  - link: <https://doi.org/10.1016/j.neuron.2008.02.030>
  - kind: article
  - access: open (PMC2429849)
  - wanted for: Unitary synaptic currents at the synapse from olfactory receptor neurons to projection neurons: strong, with many release sites and high release probability, and matched in amplitude to the size of the postsynaptic dendrite. The abstract as retrieved was cut where it turns to strong stimuli; the article may have short-term depression. Measured unitary strength at an identified central synapse, which the model takes as one constant. Bears on: [[limitations#^B4|B4]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gouwens 2009.** Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. *Journal of Neuroscience* 29(19):6239-6249, 2009.
  - link: <https://doi.org/10.1523/JNEUROSCI.0764-09.2009>
  - kind: article
  - access: open (PMC2709801)
  - wanted for: Passive membrane properties of antennal lobe projection neurons from recordings and a compartmental model: the neurons are electrotonically extensive and spikes start far from the soma. Measured membrane constants for one cell class, and a statement of what a point neuron leaves out. Bears on: [[limitations#^B1|B1]], [[limitations#^B3|B3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Barnes 2022.** Barnes CL, Bonnéry D, Cardona A. Synaptic counts approximate synaptic contact area in Drosophila. *PLoS ONE* 17(4):e0266064, 2022.
  - link: <https://doi.org/10.1371/journal.pone.0266064>
  - kind: article
  - access: open (PMC8979427)
  - wanted for: In the larval nervous system the total synaptic area between two neurons is predicted by the number of contacts. Support for using counts as the measure of a connection; the larva, because no adult measurement was found. Bears on: [[limitations#^B4|B4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **[[Turner 2021]].** Turner MH, Mann K, Clandinin TR. The connectome predicts resting-state functional connectivity across the Drosophila brain. *Current Biology* 31(11):2386-2394.e3, 2021.
  - link: <https://doi.org/10.1016/j.cub.2021.03.004>
  - kind: article
  - access: open (PMC8519013)
  - wanted for: By its title, brain-wide functional connectivity at rest is compared with the connectome, region by region. May have a measured correlation to hold a simulated resting brain against, and data on spontaneous activity, of which the model has none. Bears on: [[limitations#^B8|B8]], [[Q016 resting state|Q016]], [[limitations#^L4|L4]].
  - priority: B
  - read: title (the abstract as retrieved was cut before the result); found with: PubMed

- [ ] **Franconville 2018.** Franconville R, Beron C, Jayaraman V. Building a functional connectome of the Drosophila central complex. *eLife* 7, 2018.
  - link: <https://doi.org/10.7554/eLife.37017>
  - kind: article
  - access: open (PMC6150698)
  - wanted for: Connections between 70 pairs of central complex cell types tested by optogenetic stimulation of one and calcium imaging of the other, with pharmacology. Seventy ready-made tests of the form "drive type A, read type B"; the article may give the sign of each. Bears on: [[limitations#^B5|B5]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **[[Lappalainen 2024]].** Lappalainen JK, Tschopp FD, Prakhya S, McGill M, Nern A, Shinomiya K, Takemura SY, Gruntman E, Macke JH, Turaga SC. Connectome-constrained networks predict neural activity across the fly visual system. *Nature* 634(8036):1132-1140, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07939-3>
  - kind: article
  - access: open (PMC11525180)
  - wanted for: By its title, networks constrained by the visual system's connectome that predict recorded neural activity; the abstract's opening says the dynamical properties of neurons cannot be measured as connectivity can. May be an example of how unmeasured strengths and time constants were set and how the result was validated. Bears on: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^B4|B4]], model.
  - priority: C
  - read: abstract (the opening only, as retrieved); found with: PubMed

- [ ] **Buhmann 2021.** Buhmann J, Sheridan A, Malin-Mayor C, Schlegel P, Gerhard S, Kazimiers T, Krause R, Nguyen TM, et al. (17 authors; last: Turaga SC, Cook M, Funke J). Automatic detection of synaptic partners in a whole-brain Drosophila electron microscopy data set. *Nature Methods* 18(7):771-774, 2021.
  - link: <https://doi.org/10.1038/s41592-021-01183-7>
  - kind: article
  - access: open (PMC7611460)
  - wanted for: How the synapses of the FlyWire connectome were detected. May have the precision and recall of that detection, the error on every FlyWire synapse count the published model's weight was fitted to. Bears on: [[limitations#^B4|B4]], [[limitations#^A1|A1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Takemura 2015.** Takemura SY, Xu CS, Lu Z, Rivlin PK, Parag T, Olbris DJ, Plaza S, Zhao T, et al. (29 authors; last: Chklovskii DB, Meinertzhagen IA, Scheffer LK). Synaptic circuits and their variations within different columns in the visual system of Drosophila. *PNAS* 112(44):13711-13716, 2015.
  - link: <https://doi.org/10.1073/pnas.1509820112>
  - kind: article
  - access: open (PMC4640747)
  - wanted for: Seven neighbouring medulla columns reconstructed and compared: the variation in the number of synapses and in the partners between repeats of the same circuit in one animal. A measured spread for a connection's count, which says how large a difference between two sides must be to count. Bears on: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schlegel 2021.** Schlegel P, Bates AS, Stürner T, Jagannathan SR, Drummond N, Hsu J, Serratosa Capdevila L, Javier A, et al. (16 authors; last: Plaza SM, Costa M, Jefferis GSXE). Information flow, cell types and stereotypy in a full olfactory connectome. *eLife* 10, 2021.
  - link: <https://doi.org/10.7554/eLife.66018>
  - kind: article
  - access: open (PMC8298098)
  - wanted for: The whole olfactory system in the hemibrain, with "a first quantitative assessment of inter- versus intra-individual stereotypy" against a second dataset, and a method to extract layers of information flow from sensory input to descending neurons. Bears on: [[limitations#^A1|A1]], [[Q006 steering bias|Q006]], E (smell).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Cornean 2024.** Cornean J, Molina-Obando S, Gür B, Bast A, Ramos-Traslosheros G, Chojetzki J, Lörsch L, Ioannidou M, Taneja R, Schnaitmann C, Silies M. Heterogeneity of synaptic connectivity in the fly visual system. *Nature Communications* 15(1):1570, 2024.
  - link: <https://doi.org/10.1038/s41467-024-45971-z>
  - kind: article
  - access: open (PMC10882054)
  - wanted for: The inputs of several hundred Tm9 neurons across both optic lobes of FAFB: three major inputs and many sparse ones, more variable than other Tm types, and genetic labelling shows the same across individuals. A case where one cell type's wiring is not stereotyped. Bears on: [[limitations#^A1|A1]], [[limitations#^B1|B1]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Pleijzier 2026.** Pleijzier MW, Schlegel P, Serratosa Capdevila L, Cambridge Connectomics Group, FlyEM Project Team, Longden KD, Jefferis GSXE. Structured Connectivity Across Multiple Drosophila Mushroom Bodies. *bioRxiv*, 2026.
  - link: <https://doi.org/10.64898/2026.09.06.749654>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Five mushroom body hemispheres from three connectomes compared: Kenyon cell number and fine connectivity vary, while some pathways (food odour projection neurons through Kenyon cells to approach-promoting output neurons) recur. What in the mushroom body is the animal's and what the species'. Bears on: [[limitations#^A1|A1]], D (learning).
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Moreno-Sanchez 2024.** Moreno-Sanchez A, Vasserman AN, Jang H, Hina BW, von Reyn CR, Ausborn J. Morphology and synapse topography optimize linear encoding of synapse numbers in Drosophila looming responsive descending neurons. *bioRxiv*, 2024.
  - link: <https://doi.org/10.1101/2024.04.24.591016>
  - kind: preprint
  - access: open (bioRxiv; PMC11071487)
  - wanted for: By its title, models of looming-responsive descending neurons in which the depolarisation follows the number of synapses linearly, because of where the synapses sit. May support treating a contact as a fixed push in the escape pathway the project already tests. Bears on: [[limitations#^B3|B3]], [[limitations#^B4|B4]], [[Q008 escape direction|Q008]].
  - priority: B
  - read: title, and the opening of the abstract; found with: Consensus

### 4. Matching cell types across datasets, names, and driver lines

- [ ] **[[Sturner 2025|Stürner 2025]].** Stürner T, Brooks P, Serratosa Capdevila L, Morris BJ, Javier A, Fang S, Gkantia M, Cachero S, et al. (37 authors; last: Costa M, Jefferis GSXE, Eichler K). Comparative connectomics of Drosophila descending and ascending neurons. *Nature* 643(8070):158-172, 2025.
  - link: <https://doi.org/10.1038/s41586-025-08925-z>
  - kind: article
  - access: open (PMC12222017)
  - wanted for: Every descending and ascending neuron of the female nervous system (FAFB and FANC) matched across hemispheres, datasets and sexes with the male cord (MANC), with 51% of descending types matched to light-level driver lines and all ascending populations classified. The reference for descending and ascending neuron names (the `DNg`, `DNp`, `AN` types the harness uses) and for which of them differ between the sexes. Bears on: [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], [[Q013 flight turn neurons|Q013]], [[Q019 sapkal name correspondence|Q019]].
  - data: <https://github.com/flyconnectome/2023neckconnective> (15 tab-separated supplemental files: DNs and ANs of FAFB, FANC and MANC, the identification of DNs against driver-line images, MANC to FANC matching, dimorphic DNs and ANs; no licence stated)
  - priority: A
  - read: abstract, and page (the repository); found with: PubMed

- [ ] **Sapkal 2024, Supplementary Table 3.** Sapkal N, Mancini N, Kumar DS, et al. Supplementary Table 3 of "Neural circuit mechanisms underlying context-specific halting in Drosophila": connectome identities (FlyWire, FANC and MANC IDs, cell types, names). *Nature* (supplement), 2024.
  - link: <https://pmc.ncbi.nlm.nih.gov/articles/PMC11446846/>
  - kind: dataset
  - access: open (PMC11446846; the file is listed there as `41586_2024_7854_MOESM4_ESM.xlsx`, 25 KB)
  - wanted for: The article's own identifier table, which [[Q019 sapkal name correspondence|Q019]] says was not available: the methods state "Electron microscopy identifiers of all neurons from this work are detailed in Supplementary Table 3". It should name Foxglove, Bluebell, Brake, BDN2 and oDN1 by FlyWire, FANC and MANC ID, to be matched to MaleCNS through `mancBodyid` and `flywireType`. The text also names the driver lines (SS40909 for Foxglove, SS31326 for Bluebell). The file itself was not opened. Bears on: [[Q019 sapkal name correspondence|Q019]], [[Q001 find foxglove|Q001]], [[limitations#^A5|A5]].
  - data: <https://doi.org/10.17617/3.OIX8RZ> (the article's figure data, Edmond, CC0); <https://github.com/bidaye-lab/Sapkal_et_al_2024> (code; not opened)
  - priority: A
  - read: page (the PMC full text, supplementary list and availability statements, through a summarising fetch); found with: WebSearch

- [ ] **Namiki 2018.** Namiki S, Dickinson MH, Wong AM, Korff W, Card GM. The functional organization of descending sensory-motor pathways in Drosophila. *eLife* 7, 2018.
  - link: <https://doi.org/10.7554/eLife.34272>
  - kind: article
  - access: open (PMC6019073)
  - wanted for: The origin of the descending neuron names: over 100 driver lines for single descending types, about half of all descending neurons identified, and the map of which brain regions they take input from and which nerve cord layers (leg or wing) they reach. Bears on: [[limitations#^A5|A5]], [[Q013 flight turn neurons|Q013]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Sterne 2021.** Sterne GR, Otsuna H, Dickson BJ, Scott K. Classification and genetic targeting of cell types in the primary taste and premotor center of the adult Drosophila brain. *eLife* 10, 2021.
  - link: <https://doi.org/10.7554/eLife.71679>
  - kind: article
  - access: open (PMC8445619)
  - wanted for: Driver lines for 138 cell types of the subesophageal zone, about a third of its neurons, with single-cell anatomy. From memory, the flower names of the feeding and halting neurons (Foxglove, Bluebell and others) come from this collection; the abstract does not say so. The place to find the anatomy of a named neuron to match against MaleCNS. Bears on: [[Q001 find foxglove|Q001]], [[Q019 sapkal name correspondence|Q019]], [[limitations#^A5|A5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Meissner 2025.** Meissner GW, Vannan A, Jeter J, Close K, DePasquale GM, Dorman Z, Forster K, Beringer JA, et al. (84 authors; last: Zlatic M, Rubin GM, FlyLight Project Team). A split-GAL4 driver line resource for Drosophila neuron types. *eLife* 13, 2025.
  - link: <https://doi.org/10.7554/eLife.98405>
  - kind: article
  - access: open (PMC11759409)
  - wanted for: 3,060 curated split-GAL4 lines for cell types of the adult CNS, with images, tied to connectomes through NeuronBridge. The table that links an experiment's driver line (an "SS" number in an article) to the neurons it labels. Bears on: [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], experiment library.
  - data: <https://splitgal4.janelia.org/cgi-bin/splitgal4.cgi> (the address as given in [[Zhao 2025|Zhao et al. 2025]]; not opened)
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Clements 2024.** Clements J, Goina C, Hubbard PM, Kawase T, Olbris DJ, Otsuna H, Svirskas R, Rokicki K. NeuronBridge: an intuitive web application for neuronal morphology search across large data sets. *BMC Bioinformatics* 25(1):114, 2024.
  - link: <https://doi.org/10.1186/s12859-024-05732-7>
  - kind: article
  - access: open (PMC10943809)
  - wanted for: The tool that finds, for a driver line's image, the electron-microscopy neurons of the same shape (and the reverse); a web search result says its libraries cover hemibrain and MANC and that the service is at neuronbridge.janelia.org. The way to turn SS40909 (Foxglove) into candidate bodies if the supplementary table does not settle it. Whether it covers MaleCNS was not confirmed. Bears on: [[Q001 find foxglove|Q001]], [[limitations#^A5|A5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Court 2023.** Court R, Costa M, Pilgrim C, Millburn G, Holmes A, McLachlan A, Larkin A, Matentzoglu N, et al. (15 authors; last: Armstrong JD, Jefferis GSXE, Osumi-Sutherland D). Virtual Fly Brain-An interactive atlas of the Drosophila nervous system. *Frontiers in Physiology* 14:1076533, 2023.
  - link: <https://doi.org/10.3389/fphys.2023.1076533>
  - kind: article
  - access: open (PMC9908962)
  - wanted for: The database (virtualflybrain.org) that joins neurons of the connectomes, driver-line expression, transcriptomic profiles and the literature under one ontology of names, searchable by name or synonym, with an API. The place to resolve a published name to a term and its synonyms before trusting a `synonyms` column. Bears on: [[limitations#^A5|A5]], [[Q001 find foxglove|Q001]], [[Q019 sapkal name correspondence|Q019]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lesser 2026.** Lesser E, Moussa AJ, Tuthill JC. Peripheral anatomy and central connectivity of proprioceptive sensory neurons in the Drosophila wing. *eLife* 14, 2026.
  - link: <https://doi.org/10.7554/eLife.107867>
  - kind: article
  - access: open (PMC12975126)
  - wanted for: Wing sensory axons of FANC mapped to the sense organs they come from, by driver lines and light microscopy, including a new population of putative proprioceptors that synapse directly on wing steering motor neurons. An example, with a method, of giving connectome sensory axons a place on the body, which the project lacks for most senses. Bears on: [[limitations#^A4|A4]], E, body.
  - priority: B
  - read: abstract; found with: PubMed

### 5. Gap junctions and electrical synapses

- [ ] **Ammer 2022.** Ammer G, Vieira RM, Fendl S, Borst A. Anatomical distribution and functional roles of electrical synapses in Drosophila. *Current Biology* 32(9):2022-2036.e4, 2022.
  - link: <https://doi.org/10.1016/j.cub.2022.03.040>
  - kind: article
  - access: unknown
  - wanted for: The one brain-wide map found: immunostaining of all innexin proteins in the CNS, some in glia and some in neurons, with shakB the most widely expressed neuronal one. Removing shakB from the VS/HS cells gives spontaneous voltage and calcium oscillations, and its loss upstream impairs the ON and OFF motion pathways differently without abolishing direction selectivity. Where electrical coupling is, and two outcomes a model without it will get wrong. Bears on: [[limitations#^B6|B6]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Hürkey 2023.** Hürkey S, Niemeyer N, Schleimer JH, Ryglewski S, Schreiber S, Duch C. Gap junctions desynchronize a neural circuit to stabilize insect flight. *Nature* 618(7963):118-125, 2023.
  - link: <https://doi.org/10.1038/s41586-023-06099-0>
  - kind: article
  - access: open (PMC10232364)
  - wanted for: The pattern generator of the flight power muscles is the motor neurons themselves, joined by weak electrical synapses that spread their firing out in time and turn unpatterned premotor input into a fixed firing sequence. A circuit that a chemical-only connectome cannot reproduce, with recordings and a mathematical model to copy. Bears on: [[limitations#^B6|B6]], [[Q024 wing power|Q024]], F (flight), model.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Phelan 2008.** Phelan P, Goulding LA, Tam JL, Allen MJ, Dawber RJ, Davies JA, Bacon JP. Molecular mechanism of rectification at identified electrical synapses in the Drosophila giant fiber system. *Current Biology* 18(24):1955-1960, 2008.
  - link: <https://doi.org/10.1016/j.cub.2008.10.067>
  - kind: article
  - access: open (PMC2663713)
  - wanted for: By its title and the opening of its abstract, the molecular basis of rectification (current passing forwards in preference) at the identified electrical synapses of the Giant Fiber system. If the Giant Fiber's fast output is electrical, the escape pathway's latency and following frequency in a chemical-only model cannot be right; the article may have the measurements. Bears on: [[limitations#^B6|B6]], [[Q018 giant fiber 130 hz|Q018]], [[Q008 escape direction|Q008]].
  - priority: B
  - read: abstract (the opening, as retrieved); found with: PubMed

- [ ] **Kennedy 2018.** Kennedy T, Broadie K. Newly Identified Electrically Coupled Neurons Support Development of the Drosophila Giant Fiber Model Circuit. *eNeuro* 5(6), 2018.
  - link: <https://doi.org/10.1523/ENEURO.0346-18.2018>
  - kind: article
  - access: open (PMC6325540)
  - wanted for: Four clusters of neurons dye-coupled to the Giant Fiber (GFC1 to GFC4), with driver lines and their anatomy: a list of electrically coupled partners that could be found in MaleCNS by shape. Listed in [[references|references.md]] as cited by the MaleCNS authors' table and not checked. Bears on: [[limitations#^B6|B6]], [[Q018 giant fiber 130 hz|Q018]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Pézier 2016.** Pézier AP, Jezzini SH, Bacon JP, Blagburn JM. Shaking B Mediates Synaptic Coupling between Auditory Sensory Neurons and the Giant Fiber of Drosophila melanogaster. *PLoS ONE* 11(4):e0152211, 2016.
  - link: <https://doi.org/10.1371/journal.pone.0152211>
  - kind: article
  - access: open (PMC4833477)
  - wanted for: Johnston's organ neurons make both chemical and electrical synapses on the Giant Fiber, and the shakB mutation abolishes the transmission. A sensory input to the escape neuron that the connectome's chemical synapses understate. Bears on: [[limitations#^B6|B6]], [[Q007 antennal mechanosensory subtypes|Q007]], [[Q018 giant fiber 130 hz|Q018]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **[[Yaksi 2010]].** Yaksi E, Wilson RI. Electrical coupling between olfactory glomeruli. *Neuron* 67(6):1034-1047, 2010.
  - link: <https://doi.org/10.1016/j.neuron.2010.08.041>
  - kind: article
  - access: open (PMC2954501)
  - wanted for: Paired recordings show that excitatory local neurons of the antennal lobe drive projection neurons through electrical synapses (both polarities pass, chemical block does not stop it, a gap-junction mutation does), and this is the spread of excitation between glomeruli. Qualifies what the project cites Shang et al. 2007 for: the excitatory local neurons exist, but their excitation of projection neurons is electrical, so it is absent from the connectome. Bears on: [[limitations#^B6|B6]], [[references|references.md]] (smell).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Pokusaeva 2024.** Pokusaeva VO, Satapathy R, Symonova O, Joesch M. Bilateral interactions of optic-flow sensitive neurons coordinate course control in flies. *Nature Communications* 15(1):8830, 2024.
  - link: <https://doi.org/10.1038/s41467-024-53173-w>
  - kind: article
  - access: open (PMC11470938)
  - wanted for: Electrical coupling between optic-flow neurons of the two sides (the HS and [[limitations#^H2|H2]] network) is required for proper course control, alongside chemical synapses. A left-right interaction in steering that is not in the connectome, to bear in mind for the steering bias. Bears on: [[limitations#^B6|B6]], [[Q006 steering bias|Q006]], [[Q009 image motion response|Q009]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Frighetto 2026.** Frighetto G, Dombrovski M, Palacios Castillo LM, Meera P, Mirshahidi PS, Sanfilippo P, Vaccari A, et al. (13 authors; last: Kurmangaliyev YZ, Zipursky SL, Frye MA). Electrical synapses mediate visual orientation behavior. *Current Biology*, 2026.
  - link: <https://doi.org/10.1016/j.cub.2026.09.060>
  - kind: article
  - access: open (PMC13753596)
  - wanted for: The visual projection neurons LC17, downstream of T3, are needed for tracking objects in flight, the tracking depends on electrical synapses, and ShakB is highly expressed in LC17 dendrites. A named cell type, a behaviour and a dependence on coupling: a test the chemical-only model should fail. Bears on: [[limitations#^B6|B6]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### 6. Transcriptomes for receptors and channels

- [ ] **Cachero 2026.** Cachero S, Mitletton M, Beckett IR, Marin EC, Capdevila LS, Gkantia M, Soffers JHM, Lacin H, Jefferis GSXE, Donà E. A global molecular code for birth order and neuronal identity in Drosophila. *Nature* 657(8130):202-212, 2026.
  - link: <https://doi.org/10.1038/s41586-026-10797-w>
  - kind: article
  - access: open (PMC13538039)
  - wanted for: A transcriptional atlas of the nerve cord with 38-fold coverage of its reference connectome that "enables robust alignment to the adult connectome", including sex-specific profiles mapped to the connectome. May give, for nerve cord cell types of the connectome, the receptors and channels they express: the data a sign that depends on the receptor, or a threshold per type, would need. Bears on: [[limitations#^B1|B1]], [[limitations#^B5|B5]], [[limitations#^A3|A3]], plan phase 10.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Allen 2026.** Allen AM, Neville MC, Nojima T, Alejevski F, Agarwal D, Sims D, Goodwin SF. A high-resolution atlas of the brain predicts lineage and birth order underlying neuronal identity. *Cell Genomics* 6(3):101103, 2026.
  - link: <https://doi.org/10.1016/j.xgen.2025.101103>
  - kind: article
  - access: open (PMC7618732)
  - wanted for: A single-cell atlas of the adult central brain at ten-fold coverage of every neuron, annotated by hemilineage, cell type and "molecular signatures of underlying physiological properties". The counterpart of the nerve cord atlas for the brain: receptors and channels by hemilineage. Bears on: [[limitations#^B1|B1]], [[limitations#^B5|B5]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Allen 2020.** Allen AM, Neville MC, Birtles S, Croset V, Treiber CD, Waddell S, Goodwin SF. A single-cell transcriptomic atlas of the adult Drosophila ventral nerve cord. *eLife* 9, 2020.
  - link: <https://doi.org/10.7554/eLife.54074>
  - kind: article
  - access: open (PMC7173974)
  - wanted for: 26,000 cells of the nerve cord of five-day-old adults in more than 100 transcriptional types that follow neuroblast of origin and birth order. May have transmitter and receptor expression by type for the nerve cord, to check predicted signs there. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Li 2022.** Li H, Janssens J, De Waegeneer M, Kolluru SS, Davie K, Gardeux V, Saelens W, David FPA, et al. (159 authors). Fly Cell Atlas: A single-nucleus transcriptomic atlas of the adult fruit fly. *Science* 375(6584):eabk2432, 2022.
  - link: <https://doi.org/10.1126/science.abk2432>
  - kind: article
  - access: open (PMC8944923)
  - wanted for: 580,000 nuclei from 15 dissected tissues of each sex and from whole head and body, in over 250 cell types, with sexual dimorphism across the animal. The source for genes expressed in sensory organs (antenna, leg, proboscis, wing, haltere) and muscle, and so for which receptor a sensory cell carries. Bears on: [[limitations#^A4|A4]], [[limitations#^B5|B5]], body.
  - data: <https://flycellatlas.org> (named in the article, per a web search; not opened; no licence found)
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Davie 2018.** Davie K, Janssens J, Koldere D, De Waegeneer M, Pech U, Kreft Ł, Aibar S, Makhzami S, et al. (24 authors; last: Fiers M, Verstreken P, Aerts S). A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain. *Cell* 174(4):982-998.e20, 2018.
  - link: <https://doi.org/10.1016/j.cell.2018.05.057>
  - kind: article
  - access: open (PMC6086935)
  - wanted for: Single-cell transcriptomes of the whole adult brain across the lifespan, 87 initial clusters, browsable in SCope (scope.aertslab.org). A second brain atlas for transmitter and receptor genes by cluster. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Özel 2021.** Özel MN, Simon F, Jafari S, Holguera I, Chen YC, Benhra N, El-Danaf RN, Kapuralin K, Malin JA, Konstantinides N, Desplan C. Neuronal diversity and convergence in a visual system developmental atlas. *Nature* 589(7840):88-95, 2021.
  - link: <https://doi.org/10.1038/s41586-020-2879-3>
  - kind: article
  - access: open (PMC7790857)
  - wanted for: 275,000 single cells of the optic lobe at adult and five pupal stages, assigned to almost 200 cell types. With Davis et al. 2020, the expression of transmitter, receptor and channel genes by optic lobe cell type, for the neurons the model treats wrongly as spiking. Bears on: [[limitations#^B2|B2]], [[limitations#^B5|B5]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kondo 2020.** Kondo S, Takahashi T, Yamagata N, Imanishi Y, Katow H, Hiramatsu S, Lynn K, Abe A, Kumaraswamy A, Tanimoto H. Neurochemical Organization of the Drosophila Brain Visualized by Endogenously Tagged Neurotransmitter Receptors. *Cell Reports* 30(1):284-297.e5, 2020.
  - link: <https://doi.org/10.1016/j.celrep.2019.12.018>
  - kind: article
  - access: unknown
  - wanted for: Reporter lines in the genes of 75 transmitter receptors, with their expression profiled across the brain, and the subcellular place of [[dopamine]] receptors in named cell types. Which receptors are where, by experiment and not by transcript. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Sanfilippo 2024.** Sanfilippo P, Kim AJ, Bhukel A, Yoo J, Mirshahidi PS, Pandey V, Bevir H, Yuen A, et al. (14 authors; last: Wohlschlegel JA, Aso Y, Zipursky SL). Mapping of multiple neurotransmitter receptor subtypes and distinct protein complexes to the connectome. *Neuron* 112(6):942-958.e13, 2024.
  - link: <https://doi.org/10.1016/j.neuron.2023.12.014>
  - kind: article
  - access: open (PMC10957333)
  - wanted for: Tagged receptor subunits placed on the synapses of the connectome in direction-selective neurons: several receptors on one neuron, each at the domain that takes a given input type. Direct evidence that the effect of a transmitter is set per input and per receptor, not per presynaptic neuron. Bears on: [[limitations#^B3|B3]], [[limitations#^B5|B5]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Fendl 2020.** Fendl S, Vieira RM, Borst A. Conditional protein tagging methods reveal highly specific subcellular distribution of ion channels in motion-sensing neurons. *eLife* 9, 2020.
  - link: <https://doi.org/10.7554/eLife.62953>
  - kind: article
  - access: open (PMC7655108)
  - wanted for: Where the receptors GluClα, Rdl and Dα7 and the channels para and Ih sit within motion-sensing neurons. For T4 and T5, which inputs are inhibitory by [[glutamate]] or [[GABA]] and which excitatory by [[acetylcholine]], and where voltage-gated channels are. Bears on: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[limitations#^B5|B5]].
  - priority: B
  - read: abstract; found with: PubMed

### 7. Software and data tools

- [ ] **navis.** Schlegel P, Barnes C, Loesche F, Champion A, dokato, Jagannathan S (the first six creators of the record). navis-org/navis (neuron analysis and visualisation in Python). *Zenodo*, versioned (1.12.0 at the time of the record seen).
  - link: <https://doi.org/10.5281/zenodo.4699382>
  - kind: code
  - access: open (GPL-3.0, per the record)
  - wanted for: The general Python library for neuron skeletons, meshes, NBLAST and transforms between template brains (with `navis-flybrains`, doi 10.5281/zenodo.4966640, GPL-3.0). Needed for matching a neuron by shape between MaleCNS and another dataset, and for mirroring left to right. Bears on: [[Q001 find foxglove|Q001]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], `tools/`.
  - priority: B
  - read: page (the DataCite record); found with: WebSearch

- [ ] **flyconnectome tools index.** flyconnectome. Tools: an overview of the group's Python and R packages. *GitHub*.
  - link: <https://github.com/flyconnectome/tools>
  - kind: page
  - access: open
  - wanted for: One list with addresses of the packages for each dataset: `fafbseg` (FlyWire), `neuprint-python` and `neuprintr` (neuPrint, so MaleCNS, MANC, hemibrain, the optic lobe), `malecns`, `malevnc`, `fancr`, `bancr`, `connecto` (one interface over neuPrint and CAVE), `cocoa` and `coconatfly` (next entries), `neuronbridger`, and `acdc_py` for one-to-one graph matching between two connectomes. Bears on: [[limitations#^A1|A1]], `tools/`.
  - priority: B
  - read: page; found with: WebSearch

- [ ] **cocoa.** flyconnectome. cocoa: comparative connectomics in Python (matching, connectivity, co-clustering and cell typing across FlyWire, hemibrain, MANC and male CNS). *GitHub*.
  - link: <https://github.com/flyconnectome/cocoa>
  - kind: code
  - access: open (licence not seen)
  - wanted for: The tool the dataset authors used to compare connectivity within and across datasets; with it the inputs of one cell type ([[MN9]], [[DNa02]]) can be put side by side for both hemispheres of MaleCNS and of FlyWire. Its own page was not opened; the description is from the tools index. Bears on: [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]], [[limitations#^A1|A1]].
  - priority: B
  - read: page (the tools index only); found with: WebSearch

- [ ] **Bates 2020.** Bates AS, Manton JD, Jagannathan SR, Costa M, Schlegel P, Rohlfing T, Jefferis GS. The natverse, a versatile toolbox for combining and analysing neuroanatomical data. *eLife* 9, 2020.
  - link: <https://doi.org/10.7554/eLife.53350>
  - kind: article
  - access: open (PMC7242028)
  - wanted for: The R toolbox the Cambridge group's analyses are written in; its `coconatfly` package gives one interface for comparing FlyWire, hemibrain, male CNS, MANC, FANC and BANC (per the tools index). Wanted so that the authors' published analyses can be re-run. Bears on: [[limitations#^A1|A1]], [[Q005 one sided sugar response|Q005]], [[Q006 steering bias|Q006]].
  - data: <https://natverse.org/coconatfly/>
  - priority: B
  - read: title (and the tools index for coconatfly); found with: PubMed

- [ ] **Plaza 2022.** Plaza SM, Clements J, Dolafi T, Umayam L, Neubarth NN, Scheffer LK, Berg S. neuPrint: An open access tool for EM connectomics. *Frontiers in Neuroinformatics* 16:896292, 2022.
  - link: <https://doi.org/10.3389/fninf.2022.896292>
  - kind: article
  - access: open (PMC9350508)
  - wanted for: The database and query language behind MaleCNS, MANC, hemibrain and the optic lobe (neuprint.janelia.org): what a `Neuron`, a `ConnectsTo` weight and a region-of-interest count mean in the tables the project's builder reads. Bears on: [[graph file format|graph-file-format.md]], `tools/verify/`.
  - data: <https://github.com/connectome-neuprint/neuprint-python>
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Dorkenwald 2025.** Dorkenwald S, Schneider-Mizell CM, Brittain D, Halageri A, Jordan C, Kemnitz N, Castro MA, Silversmith W, et al. (42 authors; last: da Costa NM, Seung HS, Collman F). CAVE: Connectome Annotation Versioning Engine. *Nature Methods* 22(5):1112-1120, 2025.
  - link: <https://doi.org/10.1038/s41592-024-02426-z>
  - kind: article
  - access: open (PMC12074985)
  - wanted for: The system that serves FlyWire, FANC and BANC: versioned "materialisations" (783, 888) of a segmentation that keeps being edited. Needed to understand why IDs in an article's table may not be the IDs of a later release. Bears on: [[Q019 sapkal name correspondence|Q019]], [[limitations#^A1|A1]].
  - priority: C
  - read: abstract; found with: PubMed

### Not found

- A second adult male brain connectome. FlyWire/FAFB, hemibrain and BANC are female; MANC is a second male nerve cord only. Nothing with a second male brain was found.
- The accuracy of transmitter prediction for each transmitter separately. Eckstein et al.'s abstract gives only the figures for six transmitters together; the parts of the MaleCNS preprint that were read give the method and the "unclear" rule but no accuracy figures, and do not list which seven classes the classifier outputs (the optic lobe article lists seven: [[acetylcholine]], [[glutamate]], [[GABA]], [[histamine]], [[dopamine]], [[octopamine]], [[serotonin]]).
- A published assignment of the R1-R6 photoreceptors to columns or lamina cartridges in any whole-brain connectome. MaleCNS and the male optic lobe say their R1-R6 and lamina are incomplete; a search result quotes the BANC article as saying its lamina is absent; whether FAFB's lamina has been typed by cartridge was not found.
- A table of viewing direction per ommatidium as a file. The [[Zhao 2025|Zhao et al. 2025]] article, its micro-CT deposit and its code were found; whether the deposit or the repository's `data/` folder holds such a table was not confirmed.
- A table of which electrically coupled cell-type pairs exist, brain-wide. Only a protein-level map (Ammer et al. 2022) and single identified cases were found. No method that reads gap junctions from the connectomes' images was found.
- A brain-wide table of receptor expression by connectome cell type. Closest: Davis et al. 2020 (67 optic lobe types) and the two atlases aligned to hemilineages (Cachero et al. 2026, Allen et al. 2026).
- A measurement of unitary connection strength against synapse count for many cell-type pairs outside the olfactory system. [[Liu 2022|Liu et al. 2022]] is the only direct one found; Currier and Clandinin 2025 compares responses, not unitary strengths.
- A licence statement for `flyconnectome/flywire_annotations`, `flyconnectome/2025malecns` and `flyconnectome/2023neckconnective`: their pages state none. Codex's download page states none either.
- Journal ("version of record") DOIs for the two MANC companion articles (Takemura; Marin). Crossref has them only as eLife reviewed preprints of 2024 under the DOIs given above; PubMed does not index them.
- Table S1 of Tastekin et al. 2026 (the body IDs), which [[references|references.md]] says was not read: not located.
- From memory: Hulse et al. 2021 (the central complex connectome, eLife, doi seen in PubMed as 10.7554/eLife.66039) has an appendix that measures how incomplete reconstruction changes connection weights. The abstract does not say so, so it is not listed as an entry.
- From memory: Heinrich et al. 2018, the synaptic cleft segmentation of FAFB that the FlyWire Zenodo record names as a source. Not looked up.
- From memory: the eye of a male fly has somewhat fewer ommatidia than a female's, so a female's eye map would need rescaling for the MaleCNS animal. Not found at a source; Zhao et al. scanned females.

### Notes for the reviewer

- **The MaleCNS article is published and [[references|references.md]] is out of date.** PubMed gives it as Berg et al., *Cell* 189(18):5504-5526, 3 September 2026, doi 10.1016/j.cell.2026.08.015 (preprint: bioRxiv, October 2025, doi 10.1101/2025.10.09.680999, open at PMC12636603). The key by year would now be "[[Berg 2026|Berg et al. 2026]]". The dataset release page states CC-BY 4.0 for the dataset; the supplementary repository still states no licence. v1.0 is dated June 8, 2026.
- **[[Q029 which animal is the body|Q029]], hypothesis H3, looks answered: no.** The preprint's methods, as summarised from the PMC text, say the animal was a five-day-old male from a cross of Canton S G1 x w1118, that hundreds were dissected and 44 checked by X-ray CT, and that only the dissected CNS (brain, neck connective, nerve cord) was imaged. The X-ray scans were of the dissected sample, so the release holds no images of that animal's body or legs. This should be confirmed in the article's methods before [[Q029 which animal is the body|Q029]] is updated.
- **[[Q019 sapkal name correspondence|Q019]] and [[Q001 find foxglove|Q001]]: the identifier table exists and is on PubMed Central.** Sapkal et al.'s Supplementary Table 3 ("Connectome identities: FlyWire/FANC/MANC IDs, community labels, cell types, names") is listed in the PMC record as `41586_2024_7854_MOESM4_ESM.xlsx`. The text names the Foxglove driver line as SS40909 and the Bluebell line as SS31326. The descending-neuron files of [[Sturner 2025|Stürner et al. 2025]] (`2023neckconnective`) give the FAFB, FANC and MANC neurons with matching, so a FlyWire or MANC ID from the table can be carried to MaleCNS through `mancBodyid` or the FlyWire type.
- **[[Q023 photoreceptor columns|Q023]]: there is a published eye map, on the female brain.** [[Zhao 2025|Zhao et al. 2025]] match FAFB medulla columns one-to-one to ommatidia whose viewing directions were measured by micro-CT, and say the +h axis points to the posterior medulla, which is the anterior eye. The sampling is not uniform (finest at the front near the equator), the field runs from under 10 degrees across the midline to about 155 degrees behind, binocular overlap is under 20 degrees. [[Nern 2025|Nern et al. 2025]] say the male optic lobe's hex coordinates correspond one-for-one to lenses, "following the FAFB approach", so the map may carry over to MaleCNS; whether the two coordinate systems share an origin and orientation has to be checked in the two code repositories. For the second step of [[Q023 photoreceptor columns|Q023]], both male articles say the lamina is incomplete and R1-R6 are undercounted (Nern et al. estimate about 2,777 lamina cells missing), so R1-R6 cannot be completed from this dataset whatever rule is used.
- **B4: the weight per contact is not portable between connectomes, and the dataset authors give a factor.** The MaleCNS methods scale male edge weights by 0.581 to compare with FlyWire, and [[Scheffer 2025]] reports FIB-SEM volumes showing over 40% more synapses than serial-section ones. Shiu et al.'s 0.275 mV was fitted on FlyWire. My arithmetic, not a source's: 0.275 x 0.581 is about 0.16 mV, below the 0.2 mV that `settled` uses "because it works". This suggests the runaway on MaleCNS ([[limitations#^C1|C1]], [[limitations#^C2|C2]], [[Q014 cause of runaway|Q014]]) may be partly a units error in the weight, and that an experiment arm at about 0.16 mV is worth writing. The same methods give thresholds for a reliable connection: about 60% of one-synapse connections in one hemisphere are absent from the other or from another brain; an edge needs more than 10 synapses for a 90% chance of being found in the female dataset.
- **[[Q005 one sided sugar response|Q005]] and [[Q006 steering bias|Q006]] may be answerable from a file already in the supplementary repository.** `mcns_fw_edge_comp.feather` in `flyconnectome/2025malecns` compares edge weights between MaleCNS and FlyWire with the hemispheres as separate observations. The inputs of the two [[MN9]] and the two [[DNa02]] neurons can be read from it before any FlyWire graph is built. Yu et al. 2025 also report that re-detecting FlyWire's synapses improved left-right symmetry, so some asymmetries in a connectome are detection error.
- **A3: experimental transmitter identities exist as a maintained table.** `drosophila_neurotransmitters/gt_data.csv` (CC-BY-4.0) holds over 900 cell types with the study and a confidence, and a file specific to MaleCNS. The MaleCNS `consensusNt` field already overrides the prediction with this ground truth where it exists and always sets [[octopamine]] and [[serotonin]] to "unclear"; neurons with fewer than 50 presynapses or confidence under 0.5 are "unclear". That is probably the origin of the project's 3,177 neurons with no usable prediction, and it says which of them are small and which are aminergic.
- **Second animals, in short.** Brain and cord together: BANC (female; Codex, Harvard Dataverse, CC BY 4.0). Brain: FlyWire/FAFB (female, CC BY 4.0 on Zenodo) and hemibrain (female, partial, CC-BY). Nerve cord: MANC (male, CC-BY) and FANC (female; the latest reconstruction is restricted to community members). Codex offers FAFB, BANC, MANC, the male optic lobe and MaleCNS v1.0 for download in one format, and a tutorial bucket holds five datasets in one schema (MaleCNS there is v0.9).
- **Gap junctions are the thinnest sub-area.** One immunostaining map of innexins and a handful of identified coupled pairs (Giant Fiber outputs and inputs, antennal lobe excitatory local neurons to projection neurons, HS/H2, the flight power motor neurons, LC17). Three of these touch things the project already models (escape, flight power, lateral excitation in the antennal lobe).
- **Timing ([[Q030 the tick|Q030]]).** This topic holds no latency measurements; nothing was found here on stimulus-to-response or motor delays.
- **For the DOI check.** The DOIs of datasets and software (Zenodo 10.5281, Harvard Dataverse 10.7910, Janelia figshare 10.25378, Edmond 10.17617) are registered with DataCite, not Crossref; each was confirmed against the DataCite API in this session. The two MANC eLife DOIs are in Crossref as posted content (reviewed preprints). The bioRxiv DOIs with the prefix 10.64898 are 2026 preprints and were returned by PubMed and Crossref with that prefix.
- **Searching.** PubMed was queried through its E-utilities interface as well as the connector, because the connector was rate limited; every citation detail is from a PubMed, Crossref, DataCite, Consensus or bioRxiv result of this session. Four Consensus calls were used. Where a page was read through a summarising fetch, the wording of quotations should be checked against the source before it is cited.
