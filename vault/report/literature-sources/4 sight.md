> Search notes of 2026-11-16, kept as they were written. A search agent found each source with PubMed, Consensus, a web search or alphaXiv and read no more of it than its entry says (`read:`). Nothing here has been reviewed. What an entry says a source "has" rests on its abstract; treat it as a lead. The list to fetch from is `vault/source/index.md`, where each source appears once; a key there can differ by a letter from the key here, and the DOI is what matches them. See `README.md` in this folder.

### 1. Optics and the map of the eye

- [ ] **[[Zhao 2025]].** Zhao A, Gruntman E, Nern A, Iyer N, Rogers EM, Koskela S, Siwanowicz I, Dreher M, Flynn MA, Laughland C, Ludwig H, Thomson A, Moran C, Gezahegn B, Bock DD, Reiser MB. Eye structure shapes neuron function in Drosophila motion vision. *Nature* 646(8083):135-142, 2025.
  - link: https://doi.org/10.1038/s41586-025-09276-5
  - kind: article
  - access: open (PMC12488493)
  - wanted for: The abstract says whole-head micro-CT scans were used "to map the viewing directions of all compound eye facets", finding a non-uniform sampling of visual space, and that this was tied to T4 neurons reconstructed in the full adult fly brain EM volume. This is the published map from eye facet (and so medulla column) to direction in visual space that [[Q023 photoreceptor columns|Q023]]'s first next step asks for; it may also settle which end of the horizontal hex axis is the front, the interommatidial angle across the eye and the binocular overlap. How it was read: PubMed abstract, and the PubMed Central text through a summarising fetch: the binocular overlap is given as less than 20 degrees and the posterior blind spot as about 50 degrees, the interommatidial angle is smallest at the front near the equator, the micro-CT flies were female, and ommatidia were matched one to one to medulla columns, defined as [[Mi1]] arbours in layer M10, from the centre outwards using the equator. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[limitations#^E1|E1]], model.
  - data: https://doi.org/10.25378/janelia.29111339.v1 (micro-CT and confocal stacks) and https://github.com/reiserlab/eyemap_T4 (analysis code in R, with `data` folders; opened, the page does not say whether a table of viewing directions per column is among them); the recordings are a separate deposit, 10.25378/janelia.28462100.v1. All three are from the article's data and code availability statements as returned by a fetch of its PubMed Central page.
  - priority: A
  - read: page; found with: PubMed

- [ ] **[[Nern 2025]].** Nern A, Loesche F, Takemura SY, Burnett LE, Dreher M, Gruntman E, Hoeller J, Huang GB, Januszewski M, Klapoetke NC, Koskela S, Longden KD, Lu Z, Preibisch S, Qiu W, Rogers EM, Seenivasan P, Zhao A, et al., Berg S, Rubin GM, Reiser MB. Connectome-driven neural inventory of a complete visual system. *Nature* 641(8065):1225-1237, 2025.
  - link: https://doi.org/10.1038/s41586-025-08746-0
  - kind: article
  - access: open (PMC12119369)
  - wanted for: The connectome of the right optic lobe of a male fly, part of the male CNS volume: about 53,000 neurons in 732 types, with a framework that quantifies the anatomy of visual neurons. From the first part of the text (the Methods were not reached): the dataset holds every optic lobe neuropil whole "except for the most peripheral neuropil, the lamina"; R1-6 "are undercounted in the data set", with an estimated 2,777 lamina cells and 459 R7 and R8 photoreceptors missing; the medulla's hexagonal coordinates were built from 15 columnar cell types and "correspond one-for-one to lenses on the compound eye (except for some lenses on the edge)"; and the eye's equator was identified as an anatomical reference. So this is the source for why the outer photoreceptors have no column (the lamina is not all there), for the column coordinates, and, through the equator, for tying the lattice to the eye map of [[Zhao 2025]]. Its Methods and Extended Data Fig. 5 (the limits of the R7 and R8 data) are what to read. How it was read: PubMed abstract, and the first 100,000 characters of the PubMed Central text through a summarising fetch. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[limitations#^A7|A7]], [[limitations#^E3|E3]], model.
  - data: https://neuprint.janelia.org/?dataset=optic-lobe:v1.1 (the address given in the data availability statement of [[Zhao 2025]]; not opened)
  - priority: A
  - read: page; found with: PubMed

- [ ] **[[Hoeller 2026]].** Hoeller J, Zhao A, Nern A, Rogers EM, Romani S, Reiser MB. The organization of visual pathways in the Drosophila brain. *Cell* 189(18):5552-5570.e10, 2026.
  - link: https://doi.org/10.1016/j.cell.2026.08.014
  - kind: article
  - access: unknown
  - wanted for: Using the male connectome (the abstract's words), signals are traced from the photoreceptors through the optic lobes and on into the central brain; network analyses give classes of pathway with distinct mixtures of input, and predictions of receptive-field structure that agree with physiological data and extend to thousands of uncharacterised types. Its keywords include "eye maps". This is the analysis of sight in the very dataset the project runs: it may hold the map from this animal's columns to directions in visual space, and it gives a predicted receptive field per cell type to compare a simulated eye against. A web search found a Janelia page that lists a preprint of it. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[limitations#^E1|E1]] to [[limitations#^E3|E3]], [[limitations#^L3|L3]], model.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Matsliah 2024.** Matsliah A, Yu SC, Kruk K, Bland D, Burke AT, Gager J, Hebditch J, Silverman B, Willie KP, Willie R, Sorek M, Sterling AR, Kind E, Garner D, Sancer G, Wernet MF, Kim SS, Murthy M, Seung HS, and a group author. Neuronal parts list and wiring diagram for a visual system. *Nature* 634(8032):166-180, 2024.
  - link: https://doi.org/10.1038/s41586-024-07981-1
  - kind: article
  - access: open (PMC11446827)
  - wanted for: The complete list of cell types intrinsic to the optic lobe in the FlyWire (female) connectome and the rules of connection between them, with hypotheses of each type's role in motion, object and colour vision. A second animal for the optic lobe (limitation [[limitations#^A1|A1]]) and the type-level wiring diagram to check a staged model of the medulla against. Bears on: [[limitations#^A1|A1]], [[limitations#^E1|E1]], [[limitations#^E3|E3]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gonzalez-Bellido 2011.** Gonzalez-Bellido PT, Wardill TJ, Juusola M. Compound eyes and retinal information processing in miniature dipteran species match their specific ecological demands. *Proceedings of the National Academy of Sciences of the United States of America* 108(10):4224-9, 2011.
  - link: https://doi.org/10.1073/pnas.1014438108
  - kind: article
  - access: open (PMC3054003)
  - wanted for: In vivo intracellular recordings and EM of Drosophila photoreceptors compared with the killer fly's: lens and optical properties, spatial resolution and rate of information transfer. May have the measured acceptance angle and interommatidial angle of Drosophila (the abstract gives only the ratio between the species). Bears on: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]], [[limitations#^E3|E3]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Stavenga 2003.** Stavenga DG. Angular and spectral sensitivity of fly photoreceptors. II. Dependence on facet lens F-number and rhabdomere type in Drosophila. *Journal of Comparative Physiology A* 189(3):189-202, 2003.
  - link: https://doi.org/10.1007/s00359-003-0390-6
  - kind: article
  - access: unknown
  - wanted for: A wave-optical model of the facet lens and rhabdomere that gives the angular sensitivity (a Gaussian, as a function of F-number and wavelength) of the slender R7/R8 rhabdomeres and the wider R1-6 rhabdomeres of Drosophila. The source for the acceptance function to put on each simulated ommatidium in place of one ray. Bears on: [[limitations#^A7|A7]], [[limitations#^E3|E3]], [[Q023 photoreceptor columns|Q023]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Sancer 2019.** Sancer G, Kind E, Plazaola-Sasieta H, Balke J, Pham T, Hasan A, Münch LO, Courgeon M, Mathejczyk TF, Wernet MF. Modality-Specific Circuits for Skylight Orientation in the Fly Visual System. *Current Biology* 29(17):2812-2825.e4, 2019.
  - link: https://doi.org/10.1016/j.cub.2019.07.020
  - kind: article
  - access: unknown
  - wanted for: The medulla columns behind the dorsal rim area: only there do both R7 and R8 end in the R7 layer, on two cell types found nowhere else (Dm-DRA1 from R7, Dm-DRA2 from R8). A way to recognise dorsal rim columns in the connectome by their wiring, which checks the "up" of the simulated eye's lattice, and the first stage of the polarised light pathway. Bears on: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]], [[limitations#^E3|E3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Götz 1964.** Götz KG. Optomotorische Untersuchung des visuellen Systems einiger Augenmutanten der Fruchtfliege Drosophila (PubMed gives the title in English as "Optomoter studies of the visual system of several eye mutants of the fruit fly Drosophila"). *Kybernetik* 2(2):77-92, 1964.
  - link: https://doi.org/10.1007/BF00288561
  - kind: article
  - access: unknown
  - wanted for: The classic measurement of the eye's optics from the optomotor torque of fixed-flight flies to rotating striped drums of different period and speed: an interommatidial angle of 4.6 degrees and an acceptance angle of 3.5 degrees (from the English summary in the Consensus record; PubMed holds no abstract), a maximum torque of about 0.04 dyn cm, and the remark that the interommatidial angle is not the same across the eye. The source for the two numbers the simulated eye needs first (it uses 5 degrees and one ray), and the original optomotor tuning data. Note on the citation: In German. How it was read: Consensus. Bears on: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]], [[Q009 image motion response|Q009]], [[limitations#^E1|E1]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Currea 2023.** Currea JP, Sondhi Y, Kawahara AY, Theobald J. Measuring compound eye optics with microscope and microCT images. *Communications Biology* 6(1):246, 2023.
  - link: https://doi.org/10.1038/s42003-023-04575-x
  - kind: article
  - access: open (PMC9992655)
  - wanted for: Two open-source programs: one counts ommatidia and measures their diameter in 2D images, the other takes a micro-CT scan and calculates anatomical acuity, sensitivity and field of view across the eye; validated on fruit flies among others. May have a full map of interommatidial angle and field of view for a Drosophila eye, and is the tool to derive one from a scan. Bears on: [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Hilbrant 2014.** Hilbrant M, Almudi I, Leite DJ, Kuncheria L, Posnien N, Nunes MD, McGregor AP. Sexual dimorphism and natural variation within and among species in the Drosophila retinal mosaic. *BMC Evolutionary Biology* 14:240, 2014.
  - link: https://doi.org/10.1186/s12862-014-0240-x
  - kind: article
  - access: open (PMC4268811)
  - wanted for: The frequency and distribution of ommatidium types (pale, yellow, dorsal rim) by rhodopsin expression in both sexes of several strains: the number of dorsal rim ommatidia does not vary, females have larger eyes, and Rh3-expressing ommatidia are more frequent in females. The male against female difference in the eye and in the pale to yellow ratio, for an eye that belongs to a male. Bears on: [[limitations#^A2|A2]], [[limitations#^A7|A7]], [[limitations#^E3|E3]], [[Q023 photoreceptor columns|Q023]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Stark 1989.** Stark WS, Sapp R, Carlson SD. Ultrastructure of the ocellar visual system in normal and mutant Drosophila melanogaster. *Journal of Neurogenetics* 5(2):127-53, 1989.
  - link: https://doi.org/10.3109/01677068909066203
  - kind: article
  - access: unknown
  - wanted for: The three ocelli by electron microscopy: about 80 photoreceptors each, with open rhabdomeres, whose axons end on 4 giant interneurons per ganglion that project to the brain, with feedback synapses onto the receptor terminals. The count and wiring of a light sense that the project's list of senses does not mention. Bears on: [[limitations#^E9|E9]], model.
  - priority: C
  - read: abstract; found with: Consensus

- [ ] **Fenk 2022.** Fenk LM, Avritzer SC, Weisman JL, Nair A, Randt LD, Mohren TL, Siwanowicz I, Maimon G. Muscles that move the retina augment compound eye vision in Drosophila. *Nature* 612(7938):116-122, 2022.
  - link: https://doi.org/10.1038/s41586-022-05317-5
  - kind: article
  - access: open (PMC10103069)
  - wanted for: Flies move their retinas under the fixed lenses with muscles: smooth tracking of visual motion, small saccades when the scene is still, and vergence movements when crossing gaps; when the retina moves, visual receptive fields shift with it, and impairing the retinal motor neurons changes gap crossing. Shows that where an ommatidium looks is not fixed to the head, names an action (retinal movement, with its motor neurons) that is not among the actions the project's documents list, and bounds how exact a static eye map can be. Bears on: [[limitations#^A7|A7]], [[limitations#^G5|G5]], [[limitations#^F8|F8]], [[Q023 photoreceptor columns|Q023]].
  - priority: A
  - read: abstract; found with: PubMed

### 2. Photoreceptors

- [ ] **Juusola 2001.** Juusola M, Hardie RC. Light adaptation in Drosophila photoreceptors: I. Response dynamics and signaling efficiency at 25 degrees C. *The Journal of General Physiology* 117(1):3-25, 2001.
  - link: https://doi.org/10.1085/jgp.117.1.3
  - kind: article
  - access: open (PMC2232468)
  - wanted for: Voltage responses of Drosophila photoreceptors in vivo to fluctuating contrast and to injected current over a 4 log unit range of adapting light: how responses become larger and faster with light level, bump latency distribution, signal-to-noise ratio, and an information capacity that saturates near 200 bits/s. The primary numbers for a graded photoreceptor (gain, speed and latency against light level). Bears on: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], [[Q023 photoreceptor columns|Q023]] (step 3), [[Q030 the tick|Q030]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Song 2012.** Song Z, Postma M, Billings SA, Coca D, Hardie RC, Juusola M. Stochastic, adaptive sampling of information by microvilli in fly photoreceptors. *Current Biology* 22(15):1371-80, 2012.
  - link: https://doi.org/10.1016/j.cub.2012.05.047
  - kind: article
  - access: open (PMC3420010)
  - wanted for: A biophysically realistic model of the Drosophila photoreceptor (30,000 microvilli, each giving quantum bumps and then refractory for about 100 to 200 ms) compared with single cell recordings; reproduces adaptation and contrast encoding of natural light changes. The candidate photoreceptor model for the stage before the lamina. Bears on: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^B10|B10]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Juusola 2017.** Juusola M, Dau A, Song Z, Solanki N, Rien D, Jaciuch D, Dongre SA, Blanchard F, de Polavieja GG, Hardie RC, Takalo J. Microsaccadic sampling of moving image information provides Drosophila hyperacute vision. *eLife* 6, 2017.
  - link: https://doi.org/10.7554/eLife.26117
  - kind: article
  - access: open (PMC5584993)
  - wanted for: Electrophysiology, optics and behaviour showing that R1-R6 encoding is best for fast high-contrast bursts, and that refractory phototransduction with rapid photomechanical contractions of the photoreceptors sharpens the image of moving objects beyond the optical limit. Says what a static-optics eye model leaves out; may have receptive field widths and contraction time courses. Bears on: [[limitations#^E3|E3]], [[limitations#^A7|A7]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Dau 2016.** Dau A, Friederich U, Dongre S, Li X, Bollepalli MK, Hardie RC, Juusola M. Evidence for Dynamic Network Regulation of Drosophila Photoreceptor Function from Mutants Lacking the Neurotransmitter [[histamine|Histamine]]. *Frontiers in Neural Circuits* 10:19, 2016.
  - link: https://doi.org/10.3389/fncir.2016.00019
  - kind: article
  - access: open (PMC4801898)
  - wanted for: R1-R6 recordings in a mutant with no [[histamine]]: without the inhibitory [[histamine]] input the interneurons are depolarised and their excitatory feedback depolarises the photoreceptors. Evidence, with voltages, that the photoreceptor's output is shaped by feedback from the lamina, and an experiment (no [[histamine]]) that could be encoded as a test. Bears on: [[limitations#^E3|E3]], [[limitations#^A3|A3]], [[limitations#^B2|B2]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Henderson 2000.** Henderson SR, Reuss H, Hardie RC. Single photon responses in Drosophila photoreceptors and their regulation by Ca2+. *The Journal of Physiology* 524 Pt 1:179-94, 2000.
  - link: https://doi.org/10.1111/j.1469-7793.2000.00179.x
  - kind: article
  - access: open (PMC2269851)
  - wanted for: Quantum bumps under whole-cell voltage clamp of dissociated ommatidia, analysed for amplitude, rise and decay times and latency: about 10 pA at -70 mV, half-width about 20 ms, about 15 channels; the response to flashes of up to 750 photons is the linear sum of bumps convolved with their latency dispersion. The elementary response and the latency distribution from which a photoreceptor impulse response is built. Bears on: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[Q030 the tick|Q030]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Hardie 2015.** Hardie RC, Juusola M. Phototransduction in Drosophila. *Current Opinion in Neurobiology* 34:37-45, 2015.
  - link: https://doi.org/10.1016/j.conb.2015.01.008
  - kind: review
  - access: unknown
  - wanted for: A review of the transduction cascade (PLC, TRP and TRPL channels) and of the molecularly explicit models that account for single photon responses 10 to 100 times faster than vertebrate rods and for signalling in full sunlight. The way into the photoreceptor models and their parameters. Bears on: [[limitations#^E3|E3]], [[limitations#^B2|B2]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Sharkey 2020.** Sharkey CR, Blanco J, Leibowitz MM, Pinto-Benito D, Wardill TJ. The spectral sensitivity of Drosophila photoreceptors. *Scientific Reports* 10(1):18242, 2020.
  - link: https://doi.org/10.1038/s41598-020-74742-1
  - kind: article
  - access: open (PMC7588446)
  - wanted for: Spectral sensitivities of the photoreceptor classes measured in vivo, with the effect of screening pigment and ocular pigments; all classes shifted from earlier measurements (the Rh6 peak from 508 to 600 nm in the red-eyed fly). The spectral sensitivity curves to turn a light spectrum in the world into drive on R1-6, R7 and R8 subtypes. Bears on: [[limitations#^E3|E3]] (colour reaches nothing), [[Q023 photoreceptor columns|Q023]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Song 2017.** Song Z, Juusola M. A biomimetic fly photoreceptor model elucidates how stochastic adaptive quantal sampling provides a large dynamic range. *The Journal of Physiology* 595(16):5439-5456, 2017.
  - link: https://doi.org/10.1113/JP273614
  - kind: review
  - access: open (PMC5556150)
  - wanted for: A review of the computational R1-R6 photoreceptor model and its four quantal sampling factors: the number of microvilli (30,000), the quantum bump waveform, the latency distribution between photon arrival and bump, and the refractory period distribution. The shortest statement of what a photoreceptor model needs as parameters, including the latency; code for the model was not found by search (see Not found). Bears on: [[limitations#^E3|E3]], [[limitations#^B10|B10]], [[Q030 the tick|Q030]], model.
  - priority: B
  - read: abstract; found with: WebSearch

- [ ] **Lazar retina model.** Lazar et al. (the search result names no other author). Retina of the fruit fly eyes: a detailed simulation model. Venue and year not given by the search result (the record is in PubMed Central).
  - link: https://www.ncbi.nlm.nih.gov/pmc/articles/PMC4699074/
  - kind: article
  - access: open (PMC4699074)
  - wanted for: By the search summary, a full-scale simulation of the fly retina that was linked to a lamina model in the Neurokernel environment. May be a ready description of how to go from a scene to the inputs of every photoreceptor of both eyes (ommatidial optics, photoreceptor model), which is the stage the project has to build; a Neurokernel design document on it is on Zenodo by the same search (zenodo.org/records/30036). Bears on: [[limitations#^E3|E3]], [[limitations#^A7|A7]], model.
  - priority: B
  - read: title; found with: WebSearch

### 3. Neural superposition and the lamina's wiring

- [ ] **Meinertzhagen 1991.** Meinertzhagen IA, O'Neil SD. Synaptic organization of columnar elements in the lamina of the wild type in Drosophila melanogaster. *The Journal of Comparative Neurology* 305(2):232-63, 1991.
  - link: https://doi.org/10.1002/cne.903050206
  - kind: article
  - access: unknown
  - wanted for: One lamina cartridge of a female fly reconstructed through its whole depth from serial EM, with a complete catalogue of the synapses among its 12 neuron types (R1-R6 terminals, R7, R8, [[limitations#^L1|L1]] to [[limitations#^L5|L5]], [[limitations#^C2|C2]], [[limitations#^C3|C3]], T1, the amacrine cell) and the [[limitations#^L4|L4]] connections between neighbouring cartridges. The reference wiring of a cartridge to check an inferred R1-R6 column assignment against. Bears on: [[Q023 photoreceptor columns|Q023]] (step 2), [[limitations#^A6|A6]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Kind 2021.** Kind E, Longden KD, Nern A, Zhao A, Sancer G, Flynn MA, Laughland CW, Gezahegn B, Ludwig HD, Thomson AG, Obrusnik T, Alarcón PG, Dionne H, Bock DD, Rubin GM, Reiser MB, Wernet MF. Synaptic targets of photoreceptors specialized to detect color and skylight polarization in Drosophila. *eLife* 10, 2021.
  - link: https://doi.org/10.7554/eLife.71858
  - kind: article
  - access: open (PMC8789284)
  - wanted for: The synaptic targets of the R7 and R8 photoreceptors, including those of the polarisation-sensitive dorsal rim area, reconstructed from EM and followed to the optic lobes and central brain; dorsal rim photoreceptors target fewer cell types and lack strong connections to the lobula. Says what R7 and R8 (the only photoreceptors the simulated eye can drive today) should reach, pale against yellow against dorsal rim. Bears on: [[limitations#^E3|E3]], [[Q023 photoreceptor columns|Q023]], findings 30, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Berg 2026]].** Berg S, Beckett IR, Costa M, Schlegel P, Januszewski M, Marin EC, Nern A, Preibisch S, Qiu W, Takemura SY, et al., Card GM, Ribeiro C, Reiser MB, Hess HF, Rubin GM, Jefferis GS. Sexual dimorphism in the complete Drosophila male central nervous system connectome. *Cell* 189(18):5504-5526, 2026.
  - link: https://doi.org/10.1016/j.cell.2026.08.015
  - kind: article
  - access: open (the preprint, PMC12636603)
  - wanted for: The article that describes the connectome the project runs (166,700 neurons and 11,710 types by the journal abstract), which [[references|references.md]] cites as "Berg et al. 2025" by the name of its data repository only. Wanted here for what it says of the photoreceptors and lamina of this animal (how many R1-R6 terminals are in the volume and why they have no column), which the abstract does not give; it says the sensory periphery is largely the same in the two sexes. How the citation was put together: the author list is PubMed's for the preprint (bioRxiv 2025, doi 10.1101/2025.10.09.680999, PubMed record 41279223, titled "Sexual dimorphism in the complete connectome of the Drosophila male central nervous system"); the journal title and year are from the Consensus record, the volume and pages from a Janelia listing returned by a web search, and the journal DOI from that search, confirmed as present in PubMed (record 42691995). Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[limitations#^A1|A1]], [[limitations#^L6|L6]].
  - priority: A
  - read: abstract; found with: WebSearch

- [ ] **Takemura 2015.** Takemura SY, Xu CS, Lu Z, Rivlin PK, Parag T, Olbris DJ, Plaza S, Zhao T, Katz WT, Umayam L, Weaver C, Hess HF, Horne JA, Nunez-Iglesias J, Aniceto R, Chang LA, Lauchie S, Nasca A, Ogundeyi O, Sigmund C, Takemura S, Tran J, Langille C, Le Lacheur K, McLin S, Shinomiya A, Chklovskii DB, Meinertzhagen IA, Scheffer LK. Synaptic circuits and their variations within different columns in the visual system of Drosophila. *Proceedings of the National Academy of Sciences of the United States of America* 112(44):13711-6, 2015.
  - link: https://doi.org/10.1073/pnas.1509820112
  - kind: article
  - access: open (PMC4640747)
  - wanted for: The synaptic circuits of seven neighbouring medulla columns reconstructed and compared: how much the number of synapses and the partners vary from column to column, with fewer than 1% of contacts outside the consensus circuit. The measure of how alike columns are, which says how far an inference from a column's strongest partners (the proposed way to give R1-R6 a column) can be trusted. Bears on: [[Q023 photoreceptor columns|Q023]] (step 2), [[limitations#^A1|A1]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Langen 2015.** Langen M, Agi E, Altschuler DJ, Wu LF, Altschuler SJ, Hiesinger PR. The Developmental Rules of Neural Superposition in Drosophila. *Cell* 162(1):120-33, 2015.
  - link: https://doi.org/10.1016/j.cell.2015.05.055
  - kind: article
  - access: open (PMC4646663)
  - wanted for: Imaging of growth cones in the pupa and a computational model: three simple rules are enough to produce the neural superposition wiring by which R1-R6 axons from different ommatidia are sorted into cartridges. May give, as a geometric rule on the lattice, which neighbouring ommatidia's R1 to R6 end in a given cartridge, which is what an assignment of R1-R6 to columns needs when the terminals themselves cannot be followed. Bears on: [[Q023 photoreceptor columns|Q023]] (step 2), [[limitations#^A6|A6]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Hummert 2026.** Hummert C et al. (the index gives only the first author). A model of depth-dependent responses from neural superposition in fly compound eyes. *bioRxiv*, 2026.
  - link: https://www.alphaxiv.org/abs/10.64898/2026.07.28.741303
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: A computational model of fly eye optics joined to a lamina model: the optical axes of the photoreceptors that pool in one cartridge are not parallel but converge 3 to 4 mm in front of the eye, so that lamina monopolar cell responses carry a component that depends on distance. A worked model of neural superposition optics (which receptors of which ommatidia, with what axes) that a simulated eye with R1-R6 would have to reproduce. Note on the citation: not peer reviewed. How it was read: Consensus record. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A6|A6]], [[limitations#^A7|A7]], model.
  - priority: B
  - read: abstract; found with: alphaXiv

### 4. Lamina and medulla

- [ ] **Gengs 2002.** Gengs C, Leung HT, Skingsley DR, Iovchev MI, Yin Z, Semenov EP, Burg MG, Hardie RC, Pak WL. The target of Drosophila photoreceptor synaptic transmission is a histamine-gated chloride channel encoded by ort (hclA). *The Journal of Biological Chemistry* 277(44):42113-20, 2002.
  - link: https://doi.org/10.1074/jbc.M207133200
  - kind: article
  - access: unknown
  - wanted for: Shows that the channel needed for transmission from photoreceptors to the lamina neurons [[limitations#^L1|L1]]/[[limitations#^L2|L2]] is the histamine-gated chloride channel encoded by ort; ort mutants lose the on and off transients of the electroretinogram. The source for the sign of the first synapse ([[histamine]] opens a chloride channel), which the published sign rule does not cover. Bears on: [[limitations#^A3|A3]], [[limitations#^E3|E3]], [[limitations#^B5|B5]], findings 30.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Tuthill 2013.** Tuthill JC, Nern A, Holtz SL, Rubin GM, Reiser MB. Contributions of the 12 neuron classes in the fly lamina to motion vision. *Neuron* 79(1):128-40, 2013.
  - link: https://doi.org/10.1016/j.neuron.2013.05.024
  - kind: article
  - access: open (PMC3806040)
  - wanted for: Each of the 12 lamina neuron classes depolarised and hyperpolarised in turn, with the fly's behavioural responses to a set of motion stimuli quantified; [[limitations#^L2|L2]], [[limitations#^L4|L4]], [[limitations#^C2|C2]] and [[limitations#^C3|C3]] are required for normal detection of directional motion. Twenty-four silence-or-activate experiments on named cell types with a stated behavioural outcome. Bears on: experiment library, [[limitations#^E1|E1]], [[Q009 image motion response|Q009]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Behnia 2014.** Behnia R, Clark DA, Carter AG, Clandinin TR, Desplan C. Processing properties of ON and OFF pathways for Drosophila motion detection. *Nature* 512(7515):427-30, 2014.
  - link: https://doi.org/10.1038/nature13427
  - kind: article
  - access: open (PMC4243710)
  - wanted for: In vivo patch-clamp recordings of [[Mi1]], Tm3, Tm1 and Tm2: [[Mi1]] and Tm3 respond to brightness increments with [[Mi1]] delayed relative to Tm3; Tm1 and Tm2 to decrements with Tm1 delayed relative to Tm2. Measured voltage filters of four medulla cell types, and a correlator model constrained by them. Bears on: [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[Q030 the tick|Q030]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Arenz 2017.** Arenz A, Drews MS, Richter FG, Ammer G, Borst A. The Temporal Tuning of the Drosophila Motion Detectors Is Determined by the Dynamics of Their Input Elements. *Current Biology* 27(7):929-944, 2017.
  - link: https://doi.org/10.1016/j.cub.2017.01.051
  - kind: article
  - access: unknown
  - wanted for: The spatiotemporal response properties of all columnar input elements of T4 and T5, by two-photon calcium imaging, with large differences in temporal dynamics among them; and the shift of T4/T5 temporal tuning to higher frequencies under [[octopamine]] receptor activation, explained by the speeding of the inputs. The table of receptive fields and time constants per medulla cell type, and the state dependence of it. Bears on: [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Serbe 2016.** Serbe E, Meier M, Leonhardt A, Borst A. Comprehensive Characterization of the Major Presynaptic Elements to the Drosophila OFF Motion Detector. *Neuron* 89(4):829-41, 2016.
  - link: https://doi.org/10.1016/j.neuron.2016.01.006
  - kind: article
  - access: unknown
  - wanted for: Calcium imaging of Tm1, Tm2, Tm4 and Tm9 (an array of spatiotemporal filters onto T5), showing T5 is the first direction-selective stage of the OFF pathway, and silencing of the four in combinations with the effect on OFF motion detection. Bears on: [[limitations#^E1|E1]], experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Yang 2016.** Yang HH, St-Pierre F, Sun X, Ding X, Lin MZ, Clandinin TR. Subcellular Imaging of Voltage and Calcium Signals Reveals Neural Processing In Vivo. *Cell* 166(1):245-57, 2016.
  - link: https://doi.org/10.1016/j.cell.2016.05.031
  - kind: article
  - access: open (PMC5606228)
  - wanted for: Voltage and calcium imaging in the visual system with subcellular resolution: across synapses the kinetics, amplitude and sign of voltage responses to light change, and ON and OFF selectivity arises in the step from voltage to calcium. Evidence for where the sign inversion and rectification happen in graded neurons, which a spiking point model cannot express. Bears on: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[limitations#^E3|E3]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ketkar 2020.** Ketkar MD, Sporar K, Gür B, Ramos-Traslosheros G, Seifert M, Silies M. Luminance Information Is Required for the Accurate Estimation of Contrast in Rapidly Changing Visual Contexts. *Current Biology* 30(4):657-669.e4, 2020.
  - link: https://doi.org/10.1016/j.cub.2019.12.038
  - kind: article
  - access: unknown
  - wanted for: Two-photon imaging and behaviour showing that distinct OFF-pathway inputs carry contrast and luminance, and that the luminance pathway through [[limitations#^L3|L3]] is required for behaviour when light falls suddenly. Says what [[limitations#^L3|L3]] does as against [[limitations#^L1|L1]] and [[limitations#^L2|L2]], and gives a behavioural test of it. Bears on: [[limitations#^E3|E3]], experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Drews 2020.** Drews MS, Leonhardt A, Pirogova N, Richter FG, Schuetzenberger A, Braun L, Serbe E, Borst A. Dynamic Signal Compression for Robust Motion Vision in Flies. *Current Biology* 30(2):209-221.e8, 2020.
  - link: https://doi.org/10.1016/j.cub.2019.10.035
  - kind: article
  - access: unknown
  - wanted for: An exhaustive map of functional properties of the neurons of the motion circuit, showing that local responses are compressed by surround contrast through fast, spatially integrating neural feedback; convolutional networks trained to estimate velocity of natural scenes need this compression to match the fly. The measurement of contrast normalisation the project would need for motion responses to scale with contrast as a fly's do. Bears on: [[limitations#^E1|E1]], [[limitations#^E5|E5]], [[Q009 image motion response|Q009]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Davis 2020.** Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. A genetic, genomic, and computational resource for exploring neural circuit function. *eLife* 9, 2020.
  - link: https://doi.org/10.7554/eLife.50901
  - kind: article
  - access: open (PMC7034979)
  - wanted for: Transcriptomes of 67 cell types of the visual system (100 driver lines), used to identify each type's neurotransmitter (with cases of apparent co-release) and its receptors. An experimental source for the transmitter and the receptor of photoreceptors, lamina and medulla cells, in place of predictions, and so for the sign of each connection in the early visual system. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^E3|E3]], model.
  - data: http://www.opticlobe.com (named in the abstract; not opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Schnaitmann 2018.** Schnaitmann C, Haikala V, Abraham E, Oberhauser V, Thestrup T, Griesbeck O, Reiff DF. Color Processing in the Early Visual System of Drosophila. *Cell* 172(1-2):318-330.e18, 2018.
  - link: https://doi.org/10.1016/j.cell.2017.12.018
  - kind: article
  - access: unknown
  - wanted for: Colour opponency is already present in the terminals of R7 and R8: the R7 and R8 of one ommatidium inhibit each other directly through HisCl1 [[histamine]] receptors and get further feedback inhibition that needs Ort. For the only photoreceptors the simulated eye drives, this gives the first connection (R7 to R8 and back), its sign and its receptor, and a measurable outcome (opponent responses in the terminals) that needs graded cells. Bears on: [[limitations#^E3|E3]], [[limitations#^A3|A3]], [[limitations#^B2|B2]], findings 30, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Zheng 2006.** Zheng L, de Polavieja GG, Wolfram V, Asyali MH, Hardie RC, Juusola M. Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila. *The Journal of General Physiology* 127(5):495-510, 2006.
  - link: https://doi.org/10.1085/jgp.200509470
  - kind: article
  - access: open (PMC2151524)
  - wanted for: Intracellular responses of photoreceptors and of the large monopolar cells of the lamina, in wild type and in synaptic mutants, to light pulses, current pulses and naturalistic stimuli: the lamina interneurons feed back on the photoreceptor terminals in a negative loop that sets the speed and amplitude of the photoreceptor response. Voltage recordings on both sides of the first synapse (the transfer from R1-R6 to [[limitations#^L1|L1]]/[[limitations#^L2|L2]], with sign and time course), which is the stage the project's model loses. Bears on: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^A3|A3]], [[Q030 the tick|Q030]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Pang 2024.** Pang MM, Chen F, Xie M, Druckmann S, Clandinin TR, Yang HH. A recurrent neural circuit in Drosophila temporally sharpens visual inputs. *Current Biology* 35(2):333-346.e6, 2024.
  - link: https://doi.org/10.1016/j.cub.2024.11.064
  - kind: article
  - access: open (PMC11769683)
  - wanted for: Two-photon voltage imaging of [[limitations#^L1|L1]] and [[limitations#^L2|L2]]: biphasic responses to brief flashes with a second phase often larger than the first, shaped by recurrent circuitry, and a dynamical model informed by genetic dissection and tested on moving natural images. Measured temporal filters of the first interneurons after the photoreceptors, with a fitted model. Bears on: [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^B6|B6]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Clark 2011.** Clark DA, Bursztyn L, Horowitz MA, Schnitzer MJ, Clandinin TR. Defining the computational structure of the motion detector in Drosophila. *Neuron* 70(6):1165-77, 2011.
  - link: https://doi.org/10.1016/j.neuron.2011.05.023
  - kind: article
  - access: open (PMC3121538)
  - wanted for: Cell-type-specific silencing, minimal motion stimuli and calcium imaging of two input pathways of the motion detector, which respond preferentially to light and to dark moving edges, with a numerical model of the edge preferences. Silencing experiments on the lamina output pathways with behavioural outcomes by edge polarity. Bears on: [[limitations#^E1|E1]], experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Fisher 2015.** Fisher YE, Leong JC, Sporar K, Ketkar MD, Gohl DM, Clandinin TR, Silies M. A Class of Visual Neurons with Wide-Field Properties Is Required for Local Motion Detection. *Current Biology* 25(24):3178-89, 2015.
  - link: https://doi.org/10.1016/j.cub.2015.11.018
  - kind: article
  - access: unknown
  - wanted for: Tm9 takes functional input from [[limitations#^L3|L3]] and [[limitations#^L1|L1]] and passes it to T5; its spatial receptive field is large and its responses sustained, a tonic signal about the light pattern; silencing Tm9 strongly reduces T5 responses and motion-evoked behaviour. A cell whose job is a sustained, graded signal, and a silencing experiment with outcomes in T5 and in behaviour. Bears on: [[limitations#^B2|B2]], [[limitations#^B8|B8]], [[limitations#^E1|E1]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Matulis 2020.** Matulis CA, Chen J, Gonzalez-Suarez AD, Behnia R, Clark DA. Heterogeneous Temporal Contrast Adaptation in Drosophila Direction-Selective Circuits. *Current Biology* 30(2):222-236.e6, 2020.
  - link: https://doi.org/10.1016/j.cub.2019.11.077
  - kind: article
  - access: open (PMC7003801)
  - wanted for: Temporal contrast adaptation measured in neurons across the motion circuit: strong in several ON-pathway cells, almost complete and fast in [[Mi1]], and passed on as smaller motion responses in the direction-selective cells. Which cells adapt to contrast and how fast, which the model (no adaptation of any kind) cannot show. Bears on: [[limitations#^B6|B6]], [[limitations#^B10|B10]], [[limitations#^E1|E1]], [[limitations#^E5|E5]].
  - priority: B
  - read: abstract; found with: PubMed

### 5. Motion detection and the lobula plate

- [ ] **Maisak 2013.** Maisak MS, Haag J, Ammer G, Serbe E, Meier M, Leonhardt A, Schilling T, Bahl A, Rubin GM, Nern A, Dickson BJ, Reiff DF, Hopp E, Borst A. A directional tuning map of Drosophila elementary motion detectors. *Nature* 500(7461):212-6, 2013.
  - link: https://doi.org/10.1038/nature12320
  - kind: article
  - access: unknown
  - wanted for: Calcium imaging of T4 and T5: subpopulations tuned to the four cardinal directions end in four layers of the lobula plate; T4 responds to moving ON edges and T5 to OFF edges; blocking T4 or T5 removes the responses of lobula plate cells, and the turning of tethered walking flies, to ON or OFF edges respectively. The definition of what the project injects at T4/T5 today, and two block experiments with a behavioural outcome. Bears on: [[limitations#^E1|E1]], experiment library, [[Q009 image motion response|Q009]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Gruntman 2018.** Gruntman E, Romani S, Reiser MB. Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila. *Nature Neuroscience* 21(2):250-257, 2018.
  - link: https://doi.org/10.1038/s41593-017-0046-4
  - kind: article
  - access: open (PMC5967973)
  - wanted for: In vivo whole-cell recordings of T4: direction selectivity comes from spatially offset fast excitation and slow inhibition, and a passive conductance-based model of the T4 cell predicts its responses to moving stimuli. Membrane potential data and a fitted model for the first direction-selective cell. Bears on: [[limitations#^E1|E1]], [[limitations#^B2|B2]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Groschner 2022.** Groschner LN, Malis JG, Zuidinga B, Borst A. A biophysical account of multiplication by a single neuron. *Nature* 603(7899):119-123, 2022.
  - link: https://doi.org/10.1038/s41586-022-04428-3
  - kind: article
  - access: open (PMC8891015)
  - wanted for: Membrane potentials of T4 and of its columnar input elements recorded in vivo, with conductance-based simulations: the multiplication-like step is the coincidence of cholinergic excitation with release from glutamatergic inhibition through the glutamate-gated chloride channel GluClα, which also shapes optomotor behaviour. A case where [[glutamate]] inhibits and release from inhibition carries the signal, which needs tonic activity the model lacks. Bears on: [[limitations#^B5|B5]], [[limitations#^B8|B8]], [[limitations#^E1|E1]], [[Q016 resting state|Q016]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Borst 2023.** Borst A, Groschner LN. How Flies See Motion. *Annual Review of Neuroscience* 46:17-37, 2023.
  - link: https://doi.org/10.1146/annurev-neuro-080422-111929
  - kind: review
  - access: unknown
  - wanted for: A review of the motion circuit that brings together each neuron's identity, connections, transmitters, receptors and membrane potential responses as the basis of a biophysically realistic model of direction selectivity. The way into the rest of the T4/T5 literature. Bears on: [[limitations#^E1|E1]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schnell 2010.** Schnell B, Joesch M, Forstner F, Raghu SV, Otsuna H, Ito K, Borst A, Reiff DF. Processing of horizontal optic flow in three visual interneurons of the Drosophila brain. *Journal of Neurophysiology* 103(3):1646-57, 2010.
  - link: https://doi.org/10.1152/jn.00950.2009
  - kind: article
  - access: unknown
  - wanted for: The first whole-cell recordings of the three HS cells (HSN, HSE, HSS): excited by front-to-back and inhibited by back-to-front motion on the same side, with contrast and velocity dependence, receptive fields, and coupling among HS cells and to cells of the other side. Tuning curves to check the simulated HS cells against once motion is computed from light. Bears on: [[limitations#^E1|E1]], [[limitations#^E5|E5]], [[Q009 image motion response|Q009]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Joesch 2008.** Joesch M, Plett J, Borst A, Reiff DF. Response properties of motion-sensitive visual interneurons in the lobula plate of Drosophila melanogaster. *Current Biology* 18(5):368-74, 2008.
  - link: https://doi.org/10.1016/j.cub.2008.02.022
  - kind: article
  - access: unknown
  - wanted for: Whole-cell recordings of six VS cells: direction-selective for vertical motion, receptive fields arranged in sequence along the eye's azimuth and widened by lateral connections between VS cells. The vertical counterpart of the HS data; it may also give a check on which end of the eye map is the front, if each VS cell's azimuth is given. Bears on: [[limitations#^E1|E1]], [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Haikala 2013.** Haikala V, Joesch M, Borst A, Mauss AS. Optogenetic control of fly optomotor responses. *The Journal of Neuroscience* 33(34):13927-34, 2013.
  - link: https://doi.org/10.1523/JNEUROSCI.0340-13.2013
  - kind: article
  - access: open (PMC6618655)
  - wanted for: Optogenetic activation of the HS cells alone gives yaw head movements in fixed flies and yaw turning in tethered flying flies. An activation experiment on a named cell type with a stated outcome, to encode as a test of the path from HS cells to steering. Bears on: experiment library, [[Q009 image motion response|Q009]], [[Q006 steering bias|Q006]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Fujiwara 2016.** Fujiwara T, Cruz TL, Bohnslav JP, Chiappe ME. A faithful internal representation of walking movements in the Drosophila visual system. *Nature Neuroscience* 20(1):72-81, 2016.
  - link: https://doi.org/10.1038/nn.4435
  - kind: article
  - access: unknown
  - wanted for: HS cells carry quantitative, direction-selective signals of the fly's own angular and forward walking velocity without vision, as graded changes of membrane potential in these non-spiking cells; the non-visual and visual selectivity cooperate only when the visual input matches the movement; HS cells promote leg-based turning. Shows that a walking fly's optic flow cells do get a copy of its own movement, and states that HS cells do not spike. Bears on: [[limitations#^E4|E4]], [[limitations#^B2|B2]], [[Q009 image motion response|Q009]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Strother 2017.** Strother JA, Wu ST, Wong AM, Nern A, Rogers EM, Le JQ, Rubin GM, Reiser MB. The Emergence of Directional Selectivity in the Visual Motion Pathway of Drosophila. *Neuron* 94(1):168-182.e10, 2017.
  - link: https://doi.org/10.1016/j.neuron.2017.03.010
  - kind: article
  - access: unknown
  - wanted for: The neuron types with the most synapses onto T4, each imaged (none is direction selective), each silenced in turn with the effect on T4's direction selectivity and on ON motion behaviour, and the sign of each connection onto T4 found by photoactivation. Measured signs for the inputs of T4 to set against the transmitter predictions, and a set of silencing experiments. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], [[limitations#^E1|E1]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Henning 2022.** Henning M, Ramos-Traslosheros G, Gür B, Silies M. Populations of local direction-selective cells encode global motion patterns generated by self-motion. *Science Advances* 8(3):eabi7112, 2022.
  - link: https://doi.org/10.1126/sciadv.abi7112
  - kind: article
  - access: open (PMC8769539)
  - wanted for: The population of T4/T5 cells is not uniformly tuned to four directions: it encodes six types of optic flow, and the four classic subtypes are a local subset. Together with [[Zhao 2025]], this says that the preferred direction of a T4/T5 cell depends on where it is on the eye, which the injection of geometric motion at T4/T5 must respect. Bears on: [[limitations#^E1|E1]], [[limitations#^A7|A7]], [[Q023 photoreceptor columns|Q023]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Shinomiya 2022.** Shinomiya K, Nern A, Meinertzhagen IA, Plaza SM, Reiser MB. Neuronal circuits integrating visual motion information in Drosophila melanogaster. *Current Biology* 32(16):3529-3544.e2, 2022.
  - link: https://doi.org/10.1016/j.cub.2022.06.061
  - kind: article
  - access: unknown
  - wanted for: An EM reconstruction of the synaptic partners of T4/T5 in the lobula plate: new cell types, the convergence of ON and OFF pathways, the core motif with bilayer interneurons for motion opponency, and projections into the lobula. The catalogue of what reads T4/T5, to check which downstream cells the injected motion reaches and should reach. Bears on: [[limitations#^E1|E1]], [[limitations#^E5|E5]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mauss 2015.** Mauss AS, Pankova K, Arenz A, Nern A, Rubin GM, Borst A. Neural Circuit to Integrate Opposing Motions in the Visual Field. *Cell* 162(2):351-362, 2015.
  - link: https://doi.org/10.1016/j.cell.2015.06.035
  - kind: article
  - access: unknown
  - wanted for: Local inhibitory interneurons of the lobula plate carry direction-selective inhibition to wide-field neurons of the opposite preferred direction; shown by anatomy, molecular characterisation, manipulation of activity and recordings. The source of the null-direction hyperpolarisation of the tangential cells, which depends on the sign of these interneurons being right in the model. Bears on: [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[limitations#^E1|E1]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Busch 2018.** Busch C, Borst A, Mauss AS. Bi-directional Control of Walking Behavior by Horizontal Optic Flow Sensors. *Current Biology* 28(24):4037-4045.e5, 2018.
  - link: https://doi.org/10.1016/j.cub.2018.11.010
  - kind: article
  - access: unknown
  - wanted for: Optogenetic depolarisation and hyperpolarisation of HS cells in tethered walking flies evoke opposite turning, and either one applied to both sides slows walking. Two experiments with stated outcomes for the walking fly; the second contradicts what the model does (image motion speeds the fly up). Bears on: [[Q009 image motion response|Q009]], [[limitations#^E5|E5]], experiment library, findings 22 to 24.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Suver 2016.** Suver MP, Huda A, Iwasaki N, Safarik S, Dickinson MH. An Array of Descending Visual Interneurons Encoding Self-Motion in Drosophila. *The Journal of Neuroscience* 36(46):11768-11780, 2016.
  - link: https://doi.org/10.1523/JNEUROSCI.2277-16.2016
  - kind: article
  - access: open (PMC5125229)
  - wanted for: Three pairs of identified descending interneurons that take input from wide-field visual interneurons and project to the flight motor centres; in flight each responds best to rotation about one of three body axes, and linear combinations of nine upstream tangential cells predict their responses; each correlates with a set of motor programmes. Named cells for the step from optic flow to flight steering, with tuning. Bears on: [[limitations#^F8|F8]] (pitch and roll have nothing connected), [[Q013 flight turn neurons|Q013]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schnell 2014.** Schnell B, Weir PT, Roth E, Fairhall AL, Dickinson MH. Cellular mechanisms for integral feedback in visually guided behavior. *Proceedings of the National Academy of Sciences of the United States of America* 111(15):5700-5, 2014.
  - link: https://doi.org/10.1073/pnas.1400698111
  - kind: article
  - access: open (PMC3992680)
  - wanted for: The optomotor response of flying flies follows a time course consistent with temporal integration of horizontal motion; whole-cell recordings of HS cells in tethered flight show steady-state responses at high speeds that are absent at rest, but no integration in the membrane potential, while calcium in the terminals builds up along the time course of the behaviour. A slow variable (seconds) in the optomotor pathway that the model, with nothing slower than 20 ms, cannot hold; and HS responses by flight state. Bears on: [[limitations#^B6|B6]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Palmer 2022.** Palmer EH et al. (the index gives only the first author). The role of a population of descending neurons in the optomotor response in flying Drosophila. *bioRxiv*, 2022.
  - link: https://consensus.app/papers/details/w:1e89d171-b905-4a5f-9d9d-c407dd466fa4/?utm_source=claude_desktop
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: The DNg02 descending neurons as a core part of the optomotor response in flight: when they are chronically inactivated the response shrinks in proportion to the number of cells silenced, which the authors read as a population code for bilaterally asymmetric steering, on top of their role in regulating flight power. A graded silencing experiment on a named type that the MaleCNS authors' table also lists (the DNg02 types, flight). Note on the citation: not peer reviewed. Bears on: [[Q024 wing power|Q024]], [[Q013 flight turn neurons|Q013]], [[limitations#^F7|F7]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

### 6. Connectome-constrained and task-trained models of the visual system

- [ ] **[[Lappalainen 2024]].** Lappalainen JK, Tschopp FD, Prakhya S, McGill M, Nern A, Shinomiya K, Takemura SY, Gruntman E, Macke JH, Turaga SC. Connectome-constrained networks predict neural activity across the fly visual system. *Nature* 634(8036):1132-1140, 2024.
  - link: https://doi.org/10.1038/s41586-024-07939-3
  - kind: article
  - access: open (PMC11525180)
  - wanted for: A network with the measured connectivity of 64 cell types of the motion pathways of the optic lobe, with single-neuron and synapse parameters unknown and then optimised by deep learning to detect motion; its predictions agreed with measurements of neural activity across 26 studies. Two things for the project: a working graded (non-spiking) model of the stages from photoreceptor to T4/T5 that could stand where the dead path is, and the list of 26 studies with the tuning each cell type was checked against, which is a ready benchmark. Bears on: [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^B2|B2]], [[limitations#^L3|L3]], [[limitations#^L4|L4]], model.
  - data: https://github.com/TuragaLab/flyvis (opened: a PyTorch implementation, MIT licence, offers pretrained models; documentation at turagalab.github.io/flyvis/)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Cowley 2024.** Cowley BR, Calhoun AJ, Rangarajan N, Ireland E, Turner MH, Pillow JW, Murthy M. Mapping model units to visual neurons reveals population code for social behaviour. *Nature* 629(8014):1100-1108, 2024.
  - link: https://doi.org/10.1038/s41586-024-07451-8
  - kind: article
  - access: open (PMC11136655)
  - wanted for: A deep network whose units are mapped one to one onto visual projection neuron types by "knockout training": the behavioural changes of courting males when each of more than a dozen cell types is silenced are used to fit it. The silencing data are a set of experiments (silence a named LC type, measure the male's behaviour towards a female) that could be encoded as tests, and the conclusion (combinations of types, not single channels, drive behaviour) bears on injecting features at single LC types. Bears on: [[limitations#^E2|E2]], experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Zhou 2022.** Zhou B, Li Z, Kim S, Lafferty J, Clark DA. Shallow neural networks trained to detect collisions recover features of visual loom-selective neurons. *eLife* 11, 2022.
  - link: https://doi.org/10.7554/eLife.72067
  - kind: article
  - access: open (PMC8849349)
  - wanted for: Anatomically constrained shallow networks trained to detect impending collisions; one of the two solutions matches the dendritic weighting of [[LPLC2]] and reproduces measured [[LPLC2]] responses to many stimuli. A model of how [[LPLC2]]'s loom response follows from motion inputs, for computing the loom signal from T4/T5 activity in place of injecting it. Bears on: [[limitations#^E2|E2]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Wang-Chen 2024.** Wang-Chen S, Stimpfling VA, Lam TKC, Özdil PG, Genoud L, Hurtak F, Ramdya P. NeuroMechFly v2: simulating embodied sensorimotor control in adult Drosophila. *Nature Methods* 21(12):2353-2362, 2024.
  - link: https://doi.org/10.1038/s41592-024-02497-y
  - kind: article
  - access: unknown
  - wanted for: An embodied fly model with vision, olfaction and ascending feedback, including fly-fly following driven by a connectome-constrained visual network. Shows how another project put a simulated compound eye on a body and joined it to such a network; may give the eye model's ommatidia count and optics. Bears on: [[limitations#^E1|E1]], [[limitations#^E3|E3]], [[limitations#^G5|G5]], model, body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Correig 2026.** Correig E et al. (the index gives only the first author). Structure alone supports efficient visual computation in the Drosophila visual system. *arXiv* 2610.10023, 2026.
  - link: https://www.alphaxiv.org/abs/2610.10023
  - kind: preprint
  - access: open (arXiv)
  - wanted for: Couples the proofread adult connectome to "an anatomically faithful model of its eye": visual input goes into the eye model, through the connectome, and is read by a linear decoder centred on Kenyon cells, with the graph and the eye geometry fixed and only scalar synaptic gains and thresholds learned; compared with rewired graphs at matched wiring cost. The nearest published thing to what the project attempts (sight from a connectome with an eye model in front), so its eye model and the way it gets signal through the early visual system are worth knowing. How it was read: Consensus record. Bears on: [[limitations#^E3|E3]], [[limitations#^L5|L5]], model.
  - priority: B
  - read: abstract; found with: alphaXiv

### 7. Visual projection neurons, features and escape

- [ ] **Wu 2016.** Wu M, Nern A, Williamson WR, Morimoto MM, Reiser MB, Card GM, Rubin GM. Visual projection neurons in the Drosophila lobula link feature detection to distinct behavioral programs. *eLife* 5, 2016.
  - link: https://doi.org/10.7554/eLife.21022
  - kind: article
  - access: open (PMC5293491)
  - wanted for: The anatomy of 22 lobula columnar (LC) types and, for several, the behaviour evoked by optogenetic activation in freely moving flies; two types give avoidance like that to a loom and respond to looming, another responds to a small moving object; activation on one side gives turning towards or away depending on type. The catalogue of "activate LC type X, the fly does Y", each of which can be a test. Bears on: experiment library, [[limitations#^E2|E2]], [[Q008 escape direction|Q008]], [[Q027 proboscis on looming|Q027]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Klapoetke 2017.** Klapoetke NC, Nern A, Peek MY, Rogers EM, Breads P, Rubin GM, Reiser MB, Card GM. Ultra-selective looming detection from radial motion opponency. *Nature* 551(7679):237-241, 2017.
  - link: https://doi.org/10.1038/nature24626
  - kind: article
  - access: open (PMC7457385)
  - wanted for: [[LPLC2]]: each of the four arms of its dendrite lies in one lobula plate layer along that layer's preferred direction, so the cell responds to outward motion from the centre of its receptive field, with inhibition for inward motion; it does not respond to contraction, wide-field rotation or luminance change, and it ends on the giant fibre. The mechanism by which a loom signal arises from T4/T5, and the stimuli [[LPLC2]] must not answer, which the injected signal cannot be checked against today. Bears on: [[limitations#^E2|E2]], [[limitations#^E1|E1]], [[Q018 giant fiber 130 hz|Q018]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ache 2019b.** Ache JM, Polsky J, Alghailani S, Parekh R, Breads P, Peek MY, Bock DD, von Reyn CR, Card GM. Neural Basis for Looming Size and Velocity Encoding in the Drosophila Giant Fiber Escape Pathway. *Current Biology* 29(6):1073-1081.e4, 2019.
  - link: https://doi.org/10.1016/j.cub.2019.01.079
  - kind: article
  - access: unknown
  - wanted for: Patch-clamp recordings of the giant fibre: [[LC4]] gives the angular velocity component of its looming response and [[LPLC2]] the whole angular size component; silencing [[LPLC2]] removes the size component; both synapse directly on the giant fibre; a model (a linear function of angular velocity plus a Gaussian function of angular size) reproduces the response and its peak time. The abstract also says it is the timing of a single giant fibre spike that sets the kind of take-off, which is the thing to compare the model's giant fibre with, not a sustained rate. Bears on: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^E2|E2]], [[limitations#^F6|F6]], experiment library, model. (Key has a "b" because the project already cites another Ache et al. 2019.)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Card 2008b.** Card G, Dickinson MH. Visually mediated motor planning in the escape response of Drosophila. *Current Biology* 18(17):1300-7, 2008.
  - link: https://doi.org/10.1016/j.cub.2008.07.094
  - kind: article
  - access: unknown
  - wanted for: High-speed video of escapes from a looming stimulus: about 200 ms before take-off flies begin postural adjustments that place the centre of mass so that leg extension pushes them away from the stimulus; the adjustments depend on the starting posture, and a direction is planned even when the fly does not jump. The behavioural measurement of escape direction and its timing. Bears on: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], [[Q030 the tick|Q030]], experiment library. (Key has a "b" because the project already cites another Card et al. 2008.)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Klapoetke 2022.** Klapoetke NC, Nern A, Rogers EM, Rubin GM, Reiser MB, Card GM. A functionally ordered visual feature map in the Drosophila brain. *Neuron* 110(10):1700-1711.e6, 2022.
  - link: https://doi.org/10.1016/j.neuron.2022.02.013
  - kind: article
  - access: unknown
  - wanted for: Single-neuron calcium imaging of 10 optic glomeruli: their selectivity for looming against drifting objects and their size tuning, with new detectors for objects below the lens resolution ([[LC18]]) and for line motion (LC25), and a connectome analysis of which glomeruli downstream neurons combine. Tuning for ten LC types under one set of stimuli. Bears on: [[limitations#^E2|E2]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Keleş 2017.** Keleş MF, Frye MA. Object-Detecting Neurons in Drosophila. *Current Biology* 27(5):680-687, 2017.
  - link: https://doi.org/10.1016/j.cub.2017.01.012
  - kind: article
  - access: open (PMC5340600)
  - wanted for: [[LC11]] responds to a small dark moving object in any direction (down to 2.2 degrees, less than half a facet) and little to flicker, long bars or gratings; the responsive area is 20 degrees wide; blocking inhibition abolishes the small-object selectivity. Numbers for a small-target detector. Bears on: [[limitations#^E2|E2]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ribeiro 2018.** Ribeiro IMA, Drews M, Bahl A, Machacek C, Borst A, Dickson BJ. Visual Projection Neurons Mediating Directed Courtship in Drosophila. *Cell* 174(3):607-621.e18, 2018.
  - link: https://doi.org/10.1016/j.cell.2018.06.020
  - kind: article
  - access: unknown
  - wanted for: Males with LC10 silenced cannot orient towards or stay near the female or choose the wing on her side; LC10 responds to small moving objects; activating LC10 on one side gives orienting and extension of the wing on that side, more strongly in a courtship state set by P1 neurons. Silencing and activation experiments with outcomes for the male connectome, and a state dependence the model lacks. Bears on: experiment library, [[limitations#^E2|E2]], [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Fotowat 2009.** Fotowat H, Fayyazuddin A, Bellen HJ, Gabbiani F. A novel neuronal pathway for visually guided escape in Drosophila melanogaster. *Journal of Neurophysiology* 102(2):875-85, 2009.
  - link: https://doi.org/10.1152/jn.00073.2009
  - kind: article
  - access: open (PMC3817277)
  - wanted for: Escape from looming stimuli does not rely on the giant fibres and is a less stereotyped motor sequence than the one they evoke; its timing follows descending interneurons that signal a threshold angular size of the approaching object. Electrophysiology of the second (non giant fibre) escape pathway, with the timing rule; bears on the order of the model's two escapes. Bears on: [[limitations#^F6|F6]], [[Q008 escape direction|Q008]], [[Q018 giant fiber 130 hz|Q018]], findings 29, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Zacarias 2018.** Zacarias R, Namiki S, Card GM, Vasconcelos ML, Moita MA. Speed dependent descending control of freezing behavior in Drosophila melanogaster. *Nature Communications* 9(1):3697, 2018.
  - link: https://doi.org/10.1038/s41467-018-05875-1
  - kind: article
  - access: open (PMC6135764)
  - wanted for: Flies shown looming stimuli in a closed arena freeze or flee, with the probability depending on [[walking speed]] at the time; silencing the [[DNp09]] descending neurons disrupts freezing and not fleeing; activating both [[DNp09]] gives running and freezing depending on state. [[DNp09]] is the P9 neuron that the project's references list, after Sapkal et al. 2024, as a command for forward walking with turning; this says what else it does, and gives a quantified choice (freeze or flee against [[walking speed]]) for a loom shown to a walking fly. Bears on: experiment library, [[limitations#^E2|E2]], [[limitations#^D1|D1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Muijres 2014.** Muijres FT, Elzinga MJ, Melis JM, Dickinson MH. Flies evade looming targets by executing rapid visually directed banked turns. *Science* 344(6180):172-7, 2014.
  - link: https://doi.org/10.1126/science.1248955
  - kind: article
  - access: unknown
  - wanted for: High-speed video and tracking of flying flies meeting looming stimuli: a directed banked turn (a fast body rotation and an active counter-rotation) made within a few wingbeats. The measured evasive manoeuvre in flight and its speed, to compare with the turn the model commands in flight on a loom. Bears on: [[Q008 escape direction|Q008]], [[Q013 flight turn neurons|Q013]], [[Q030 the tick|Q030]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Morimoto 2020.** Morimoto MM, Nern A, Zhao A, Rogers EM, Wong AM, Isaacson MD, Bock DD, Rubin GM, Reiser MB. Spatial readout of visual looming in the central brain of Drosophila. *eLife* 9, 2020.
  - link: https://doi.org/10.7554/eLife.57685
  - kind: article
  - access: open (PMC7744102)
  - wanted for: LC6 (loom responsive): cell types downstream of its glomerulus respond more strongly to looming in different parts of the visual field, so position survives where retinotopy seems lost; EM reconstruction of all LC6 inputs to the glomerulus shows the circuits for this and for suppression from the other side. Evidence, with named downstream types, that the direction of a loom is carried past the glomerulus. Bears on: [[Q008 escape direction|Q008]], [[limitations#^E2|E2]], [[limitations#^E9|E9]] (the direction of a loom).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Tanaka 2020.** Tanaka R, Clark DA. Object-Displacement-Sensitive Visual Neurons Drive Freezing in Drosophila. *Current Biology* 30(13):2532-2550.e8, 2020.
  - link: https://doi.org/10.1016/j.cub.2020.04.068
  - kind: article
  - access: open (PMC8716191)
  - wanted for: [[LC11]] is necessary for the stopping of walking flies at a small visual object and its activation promotes stopping; a quantitative model of its small-object selectivity from fast-adapting, size-tuned inputs reproduces its responses. A silencing and an activation experiment with a walking outcome, and a fitted model of a small-target cell. Bears on: experiment library, [[limitations#^E2|E2]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Turner 2022.** Turner MH, Krieger A, Pang MM, Clandinin TR. Visual and motor signatures of locomotion dynamically shape a population code for feature detection in Drosophila. *eLife* 11, 2022.
  - link: https://doi.org/10.7554/eLife.82587
  - kind: article
  - access: open (PMC9651947)
  - wanted for: Volumetric imaging across the population of visual projection neurons: features are represented jointly, and the cells tuned to small objects have their gain reduced during walking saccades by a motor-related signal and by a visual signal of the animal's rotation. Suppression of self-motion at the feature detectors in a walking fly, which is the case [[limitations#^E4|E4]] leaves open. Bears on: [[limitations#^E4|E4]], [[limitations#^E2|E2]], [[Q009 image motion response|Q009]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[von Reyn 2014]].** von Reyn CR, Breads P, Peek MY, Zheng GZ, Williamson WR, Yee AL, Leonardo A, Card GM. A spike-timing mechanism for action selection. *Nature Neuroscience* 17(7):962-70, 2014.
  - link: https://doi.org/10.1038/nn.3741
  - kind: article
  - access: unknown
  - wanted for: A looming stimulus gives either a long take-off sequence that starts stable flight or a short one that gives up stability for speed; intracellular recording of the giant fibre during head-fixed escape shows that the timing of its spike relative to the parallel circuits decides which; a model in which the giant fibre circuit has the higher threshold but can override. The measured order and timing of the two escape pathways, against which the model's reversed order ([[limitations#^F6|F6]]) is to be judged, and giant fibre recordings to replace the second-hand 130 Hz figure. Bears on: [[limitations#^F6|F6]], [[Q018 giant fiber 130 hz|Q018]], [[Q008 escape direction|Q008]], findings 29, [[Q030 the tick|Q030]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Williamson 2018.** Williamson WR, Peek MY, Breads P, Coop B, Card GM. Tools for Rapid High-Resolution Behavioral Phenotyping of Automatically Isolated Drosophila. *Cell Reports* 25(6):1636-1649.e5, 2018.
  - link: https://doi.org/10.1016/j.celrep.2018.10.048
  - kind: article
  - access: unknown
  - wanted for: The FlyPEZ system (single flies released onto a platform under a spherical projection display and filmed at high speed), used to model the input-output function of directional looming-evoked escape take-offs and to show a millisecond-scale effect of silencing one visual projection neuron type. The take-off direction against loom direction function that [[Q008 escape direction|Q008]] needs, and the standard apparatus for loom escape experiments. Bears on: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], experiment library, arena standards.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **von Reyn 2017.** von Reyn CR, Nern A, Williamson WR, Breads P, Wu M, Namiki S, Card GM. Feature Integration Drives Probabilistic Behavior in the Drosophila Escape Response. *Neuron* 94(6):1190-1204.e6, 2017.
  - link: https://doi.org/10.1016/j.neuron.2017.05.036
  - kind: article
  - access: unknown
  - wanted for: A visual projection neuron type carries approach information to the giant fibre; removing it during looming stimuli shows it encodes angular expansion velocity, while other inputs encode angular size; the choice and timing of the motor programme come from linear integration of the two in the giant fibre, which biases fast looms to giant fibre escapes. May have escape probability and timing against the loom's size-to-speed ratio, which is what a simulated loom experiment would be scored on. Bears on: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^F6|F6]], [[limitations#^E2|E2]], [[limitations#^L4|L4]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Dombrovski 2025.** Dombrovski M, Zang Y, Frighetto G, Vaccari A, Jang H, Mirshahidi PS, Xie F, Sanfilippo P, Hina BW, Rehan A, Hussein RH, Mirshahidi PS, Lee C, Morris A, Frye MA, von Reyn CR, Kurmangaliyev YZ, Card GM, Zipursky SL. Molecular gradients shape synaptic specificity of a visuomotor transformation. *Nature* 644(8076):453-462, 2025.
  - link: https://doi.org/10.1038/s41586-025-09037-4
  - kind: article
  - access: open (PMC12350164)
  - wanted for: [[LPLC2]] drives escape preferentially for stimuli approaching from the dorsal visual field, with weaker responses ventrally, matching a dorsoventral gradient of synapse number at its inputs and outputs. A graded, position-dependent weight from a loom detector onto escape neurons: something the connectome's contact counts should show and a simulated escape should reproduce (more escapes to looms from above). Bears on: [[Q008 escape direction|Q008]], [[limitations#^E2|E2]], [[limitations#^E9|E9]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schilling 2015.** Schilling T, Borst A. Local motion detectors are required for the computation of expansion flow-fields. *Biology Open* 4(9):1105-8, 2015.
  - link: https://doi.org/10.1242/bio.012690
  - kind: article
  - access: open (PMC4582123)
  - wanted for: Tethered flying flies turn away from an expansion flow field shown at the side and make a landing response to one shown in front; the response does not depend on the overall luminance change or edge acceleration, and it is lost when T4 and T5 are blocked. A block experiment with two outcomes (no avoidance turn, no landing response), and the statement that in the fly a patterned surface that expands does drive these responses, where the project's loom is measured for compact objects only. Bears on: [[limitations#^E2|E2]], experiment library, [[Q020 alarm and landing|Q020]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Schnell 2017.** Schnell B, Ros IG, Dickinson MH. A Descending Neuron Correlated with the Rapid Steering Maneuvers of Flying Drosophila. *Current Biology* 27(8):1200-1205, 2017.
  - link: https://doi.org/10.1016/j.cub.2017.03.004
  - kind: article
  - access: open (PMC6309624)
  - wanted for: A descending neuron (not named in the abstract) whose activity goes with spontaneous and visually elicited fast turns in tethered flight, not with the slower compensatory response to horizontal motion, and whose activation appears sufficient for turns. A candidate for the neuron from which a flight saccade is read; with Ros et al. 2024 (already cited) it bears on the sign of the flight turn decoder. Bears on: [[Q013 flight turn neurons|Q013]], [[limitations#^F4|F4]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### 8. Visually guided behaviour, quantified

- [ ] **Currier 2023.** Currier TA, Pang MM, Clandinin TR. Visual processing in the fly, from photoreceptors to behavior. *Genetics* 224(2), 2023.
  - link: https://doi.org/10.1093/genetics/iyad064
  - kind: review
  - access: open (PMC10213501)
  - wanted for: A FlyBook review that starts with vision-guided behaviours and the common methods for probing visual circuits, then goes from the periphery to descending motor control: contrast and motion detection, feature selectivity, navigation and visual learning. The one review to read first; it should lead to the primary sources for every sub-area here. Bears on: [[limitations#^E1|E1]] to [[limitations#^E5|E5]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Duistermars 2007.** Duistermars BJ, Chow DM, Condro M, Frye MA. The spatial, temporal and contrast properties of expansion and rotation flight optomotor responses in Drosophila. *The Journal of Experimental Biology* 210(Pt 18):3218-27, 2007.
  - link: https://doi.org/10.1242/jeb.007807
  - kind: article
  - access: unknown
  - wanted for: The spatial, temporal and contrast properties of rotation and expansion stimuli varied systematically, with the time course and amplitude of the steering response of tethered flying flies quantified. The tuning curves (response against temporal frequency, spatial wavelength and contrast) that a simulated optomotor experiment in flight would be scored against. Bears on: [[Q009 image motion response|Q009]], [[limitations#^E1|E1]], [[limitations#^E5|E5]], [[limitations#^L4|L4]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Creamer 2018.** Creamer MS, Mano O, Clark DA. Visual Control of Walking Speed in Drosophila. *Neuron* 100(6):1460-1473.e6, 2018.
  - link: https://doi.org/10.1016/j.neuron.2018.10.028
  - kind: article
  - access: open (PMC6405217)
  - wanted for: Walking flies slow down with visual motion, by an algorithm tuned to the speed of the motion and largely independent of its direction and spatial structure, through circuits that overlap with those for turning. The measured effect of image motion on forward [[walking speed]]: in the model image motion raises the forward command (findings 22 to 24), where the abstract says flies slow. Bears on: [[Q009 image motion response|Q009]], [[limitations#^E4|E4]], [[limitations#^E5|E5]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Chiappe 2010.** Chiappe ME, Seelig JD, Reiser MB, Jayaraman V. Walking modulates speed sensitivity in Drosophila motion vision. *Current Biology* 20(16):1470-5, 2010.
  - link: https://doi.org/10.1016/j.cub.2010.06.072
  - kind: article
  - access: open (PMC4435946)
  - wanted for: Calcium imaging of HS cells in head-fixed flies walking on a ball: responses to motion are stronger when walking than when resting, scale with [[walking speed]], and the best temporal frequency shifts upward. The walking-state gain on motion vision, which the model has no state for. Bears on: [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], [[limitations#^E5|E5]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Maimon 2010.** Maimon G, Straw AD, Dickinson MH. Active flight increases the gain of visual motion processing in Drosophila. *Nature Neuroscience* 13(3):393-9, 2010.
  - link: https://doi.org/10.1038/nn.2492
  - kind: article
  - access: unknown
  - wanted for: Whole-cell recordings of VS cells in tethered flies: peak-to-peak responses to motion double in flight compared with rest, with a lower membrane resistance suggesting more synaptic drive. The number for the flight-state gain. Bears on: [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Suver 2012.** Suver MP, Mamiya A, Dickinson MH. [[octopamine|Octopamine]] neurons mediate flight-induced modulation of visual processing in Drosophila. *Current Biology* 22(24):2294-302, 2012.
  - link: https://doi.org/10.1016/j.cub.2012.10.034
  - kind: article
  - access: unknown
  - wanted for: [[octopamine|Octopamine]] applied to a resting fly mimics the flight boost of VS cell responses; [[octopamine]] neurons that project to the optic lobes are more active in flight and are necessary and sufficient for the boost. Names the modulator and the cells that would carry a flight state to the visual system. Bears on: [[limitations#^D4|D4]], [[limitations#^B6|B6]], [[Q009 image motion response|Q009]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Kim 2015.** Kim AJ, Fitzgerald JK, Maimon G. Cellular evidence for efference copy in Drosophila visuomotor processing. *Nature Neuroscience* 18(9):1247-55, 2015.
  - link: https://doi.org/10.1038/nn.4083
  - kind: article
  - access: open (PMC6327952)
  - wanted for: Visual neurons receive motor-related inputs during rapid flight turns, with the sign and latency to cancel each cell's visual response to the turn; the abstract speaks of precise measurements of behavioural and neuronal response latencies. The evidence that the fly does remove its own movement from what optic flow cells report, for fast turns in flight. Bears on: [[limitations#^E4|E4]], [[Q009 image motion response|Q009]], [[Q030 the tick|Q030]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Kim 2017.** Kim AJ, Fenk LM, Lyu C, Maimon G. Quantitative Predictions Orchestrate Visual Signaling in Drosophila. *Cell* 168(1-2):280-294.e12, 2017.
  - link: https://doi.org/10.1016/j.cell.2016.12.005
  - kind: article
  - access: open (PMC6320683)
  - wanted for: Motion-sensitive visual neurons regulate gaze-stabilising head movements; during flight turns, motor-related inputs silence their predicted responses to rotation about the axis of the turn and keep sensitivity about the others. Says how much is cancelled and for which axis, and bears on the head not moving in the reduced body. Bears on: [[limitations#^E4|E4]], [[limitations#^G5|G5]], [[Q009 image motion response|Q009]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Fenk 2021.** Fenk LM, Kim AJ, Maimon G. Suppression of motion vision during course-changing, but not course-stabilizing, navigational turns. *Current Biology* 31(20):4608-4619.e3, 2021.
  - link: https://doi.org/10.1016/j.cub.2021.09.068
  - kind: article
  - access: unknown
  - wanted for: Patch-clamp recordings in tethered flying flies: motor-related signals in motion-sensitive neurons during turns to looming discs and spontaneous turns, weak or absent during optomotor turns. The rule for when the fly's own motion is suppressed, which is what [[limitations#^E4|E4]] leaves open. Bears on: [[limitations#^E4|E4]], [[Q009 image motion response|Q009]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Theobald 2010.** Theobald JC, Ringach DL, Frye MA. Dynamics of optomotor responses in Drosophila to perturbations in optic flow. *The Journal of Experimental Biology* 213(Pt 8):1366-75, 2010.
  - link: https://doi.org/10.1242/jeb.037945
  - kind: article
  - access: open (PMC2846167)
  - wanted for: White-noise analysis in tethered flight giving the linear filters from optic flow about three axes to the sum and difference of wingbeat amplitudes: pure delays of about 20 ms and a time to peak of about 100 ms, and the filters predict over half the variance for most stimuli. The time course of the optomotor response as a kernel that a simulated fly's response could be compared with directly, and a behavioural latency for vision in flight. Bears on: [[Q009 image motion response|Q009]], [[Q030 the tick|Q030]], [[limitations#^L8|L8]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Cellini 2020.** Cellini B, Mongeau JM. Active vision shapes and coordinates flight motor responses in flies. *Proceedings of the National Academy of Sciences of the United States of America* 117(37):23085-23095, 2020.
  - link: https://doi.org/10.1073/pnas.1920846117
  - kind: article
  - access: open (PMC7502703)
  - wanted for: A control-theoretic study of gaze stabilisation in tethered flight: head movements follow the visual stimulus in as little as 10 ms and wing steering lags by more than 40 ms; fixing the head lowers wingbeat frequency and thrust. Latencies for two motor outputs of vision, and a measure of what a body with a fixed head ([[limitations#^G5|G5]]) gets wrong. Bears on: [[Q030 the tick|Q030]], [[limitations#^G5|G5]], [[Q009 image motion response|Q009]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Tammero 2004.** Tammero LF, Frye MA, Dickinson MH. Spatial organization of visuomotor reflexes in Drosophila. *The Journal of Experimental Biology* 207(Pt 1):113-22, 2004.
  - link: https://doi.org/10.1242/jeb.00724
  - kind: article
  - access: unknown
  - wanted for: In a flight simulator, flies turn away from visual expansion centred at the side with three times the amplitude of their response to rotation; motion confined to the rear visual field inverts the optomotor response. A test of where on the eye motion is injected, and of motion on one eye against both (a next step of [[Q009 image motion response|Q009]]). Bears on: [[Q009 image motion response|Q009]], [[limitations#^E1|E1]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Mano 2023.** Mano O, Choi M, Tanaka R, Creamer MS, Matos NCB, Shomar JW, Badwan BA, Clandinin TR, Clark DA. Long-timescale anti-directional rotation in Drosophila optomotor behavior. *eLife* 12, 2023.
  - link: https://doi.org/10.7554/eLife.86076
  - kind: article
  - access: open (PMC10522332)
  - wanted for: With long-lasting, high-contrast, slow-moving stimuli flies suppress and even reverse the optomotor turn over several seconds; it needs T4 and T5 and seems to arise downstream of the lobula plate. A warning for scoring: "turns with the drum" is not the fly's response under every stimulus, and the project's drum (57 degrees per second, held) may be such a stimulus. Bears on: [[Q009 image motion response|Q009]], [[limitations#^E5|E5]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Bahl 2013.** Bahl A, Ammer G, Schilling T, Borst A. Object tracking in motion-blind flies. *Nature Neuroscience* 16(6):730-8, 2013.
  - link: https://doi.org/10.1038/nn.3386
  - kind: article
  - access: unknown
  - wanted for: Blocking T4 and T5 abolishes the optomotor response completely, yet the flies still fixate a black bar, less well: a position circuit runs in parallel with the motion circuit. A block experiment with two stated outcomes (no optomotor turn; bar fixation kept), and the reason bar fixation cannot be had from T4/T5 injection alone. Bears on: experiment library, [[limitations#^E1|E1]], [[limitations#^E2|E2]], [[Q009 image motion response|Q009]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Maimon 2008.** Maimon G, Straw AD, Dickinson MH. A simple vision-based algorithm for decision making in flying Drosophila. *Current Biology* 18(6):464-70, 2008.
  - link: https://doi.org/10.1016/j.cub.2008.02.054
  - kind: article
  - access: unknown
  - wanted for: In free flight and in a tethered flight simulator, flies are attracted to long vertical objects and repelled by small ones, the aversion depending on the vertical size of the moving object and not on looming. A rule of object response by size to score a simulated fly against (a post against a small ball). Bears on: experiment library, [[limitations#^E2|E2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ofstad 2011.** Ofstad TA, Zuker CS, Reiser MB. Visual place learning in Drosophila melanogaster. *Nature* 474(7350):204-7, 2011.
  - link: https://doi.org/10.1038/nature10131
  - kind: article
  - access: open (PMC3169673)
  - wanted for: A visual place learning platform: flies form and keep visual place memories that guide navigation; silencing neurons of the ellipsoid body, not the mushroom bodies, prevents it. The assay and the outcome for visual place learning, for when the model can learn. Bears on: [[limitations#^D3|D3]], experiment library, [[limitations#^J1|J1]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Giraldo 2018.** Giraldo YM, Leitch KJ, Ros IG, Warren TL, Weir PT, Dickinson MH. Sun Navigation Requires Compass Neurons in Drosophila. *Current Biology* 28(17):2845-2852.e4, 2018.
  - link: https://doi.org/10.1016/j.cub.2018.07.002
  - kind: article
  - access: open (PMC7301569)
  - wanted for: In a flight simulator flies hold arbitrary headings to a simulated sun and remember them for hours; E-PG cells track the sun stimulus; with E-PG silenced flies no longer hold arbitrary headings and show frontal phototaxis instead. A silencing experiment with a behavioural outcome that separates compass-guided heading from reflex phototaxis. Bears on: experiment library, [[limitations#^E3|E3]] (brightness as such reaches nothing).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Wernet 2011.** Wernet MF, Velez MM, Clark DA, Baumann-Klausener F, Brown JR, Klovstad M, Labhart T, Clandinin TR. Genetic dissection reveals two separate retinal substrates for polarization vision in Drosophila. *Current Biology* 22(1):12-20, 2011.
  - link: https://doi.org/10.1016/j.cub.2011.11.028
  - kind: article
  - access: open (PMC3258365)
  - wanted for: Flies align with the e-vector of linearly polarised light shown from above or below; R7 and R8 of the dorsal rim ommatidia are necessary and sufficient for the dorsal response, and combinations of outer and inner photoreceptors serve the ventral one. A behaviour that depends on named photoreceptors of named ommatidia, which the R7/R8 path could be tested on. Bears on: [[limitations#^E3|E3]], experiment library, [[Q023 photoreceptor columns|Q023]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Geurten 2014.** Geurten BR, Jähde P, Corthals K, Göpfert MC. Saccadic body turns in walking Drosophila. *Frontiers in Behavioral Neuroscience* 8:365, 2014.
  - link: https://doi.org/10.3389/fnbeh.2014.00365
  - kind: article
  - access: open (PMC4205811)
  - wanted for: Tracking of freely walking flies: they separate turning from forward movement by saccades of about 15 degrees within a tenth of a second; the head moves up to 20 degrees on the body but moves with the body during saccadic turns. Numbers for how a walking fly turns (to compare with the turn command the model produces), and evidence on what a fixed head costs in walking. Bears on: [[limitations#^G5|G5]], [[limitations#^G7|G7]], [[limitations#^E4|E4]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Bender 2006.** Bender JA, Dickinson MH. Visual stimulation of saccades in magnetically tethered Drosophila. *The Journal of Experimental Biology* 209(Pt 16):3170-82, 2006.
  - link: https://doi.org/10.1242/jeb.02369
  - kind: article
  - access: unknown
  - wanted for: Free-flight body saccades change heading by about 90 degrees in roughly 70 ms; on a magnetic tether flies turn on average 35 degrees in 80 ms; saccades are triggered when an expanding object reaches a threshold size, with timing that depends little on the course of the expansion. The kinematics of the flight saccade and the trigger rule for expansion-evoked turns, against which the model's flight turn on a loom is to be set. Bears on: [[Q008 escape direction|Q008]], [[Q013 flight turn neurons|Q013]], [[limitations#^F4|F4]], [[Q030 the tick|Q030]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mongeau 2017.** Mongeau JM, Frye MA. Drosophila Spatiotemporally Integrates Visual Signals to Control Saccades. *Current Biology* 27(19):2901-2914.e2, 2017.
  - link: https://doi.org/10.1016/j.cub.2017.08.035
  - kind: article
  - access: open (PMC5634948)
  - wanted for: In magnetically tethered flight a moving bar is followed by bouts of saccades with little smooth movement, a moving panorama by smooth movement with occasional saccades; bar-fixation saccades are triggered by a threshold in the time integral of the bar's error angle, optomotor saccades by a threshold in the integral of velocity. A quantitative account of bar tracking against panorama following, with a control model to compare with. Bears on: [[Q009 image motion response|Q009]], experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Yamaguchi 2010.** Yamaguchi S, Desplan C, Heisenberg M. Contribution of photoreceptor subtypes to spectral wavelength preference in Drosophila. *Proceedings of the National Academy of Sciences of the United States of America* 107(12):5634-9, 2010.
  - link: https://doi.org/10.1073/pnas.0809398107
  - kind: article
  - access: open (PMC2851746)
  - wanted for: Differential phototaxis between spectrally different lights with subsets of photoreceptors blocked: the choice between UV and blue, and between blue and green, for flies lacking R7, either type of R8, or R1-R6. A table of outcomes by photoreceptor subtype (the preference each mutant shows) that the photoreceptor path could be tested on once anything downstream responds; says phototaxis uses all photoreceptor types where motion uses R1-R6 only. Bears on: [[limitations#^E3|E3]], [[limitations#^A6|A6]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gao 2008.** Gao S, Takemura SY, Ting CY, Huang S, Lu Z, Luan H, Rister J, Thum AS, Yang M, Hong ST, Wang JW, Odenwald WF, White BH, Meinertzhagen IA, Lee CH. The neural substrate of spectral preference in Drosophila. *Neuron* 60(2):328-42, 2008.
  - link: https://doi.org/10.1016/j.neuron.2008.08.010
  - kind: article
  - access: open (PMC2665173)
  - wanted for: The first interneurons after R7 and R8 from serial EM (Tm5 from R7, Tm9 from R8, with indirect R1-R6 input; the wide-field Dm8 takes 13 to 16 R7s), and the finding that Dm8 is necessary and sufficient for phototaxis towards ultraviolet over green. A named pathway from R7 to a behaviour with a silencing and a rescue experiment: the first thing the R7/R8 path of the simulated eye should be able to reproduce. Bears on: [[limitations#^E3|E3]], findings 30, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Mronz 2008.** Mronz M, Lehmann FO. The free-flight response of Drosophila to motion of the visual environment. *The Journal of Experimental Biology* 211(Pt 13):2026-45, 2008.
  - link: https://doi.org/10.1242/jeb.008268
  - kind: article
  - access: unknown
  - wanted for: Forward, turning and climbing velocities of single freely flying flies from high-speed video, in a still and in a rotating panorama: saccades of on average 120 degrees within 130 ms when the surround is still, circular flight paths whose radius grows with the surround's speed when it rotates, with a force-balance model of turning. The optomotor response in free flight with numbers, as against tethered flight. Bears on: [[Q009 image motion response|Q009]], experiment library, body.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Reiser 2012.** Reiser MB, Dickinson MH. Visual motion speed determines a behavioral switch from forward flight to expansion avoidance in Drosophila. *The Journal of Experimental Biology* 216(Pt 4):719-32, 2012.
  - link: https://doi.org/10.1242/jeb.074732
  - kind: article
  - access: unknown
  - wanted for: In a tethered flight arena the turning response to visual expansion depends on its speed: flies steer towards the focus of expansion at low temporal frequency and away from it at high, and the inversion depends on whether the head is fixed to the thorax; a model of correlator-type detectors reproduces the pattern of straight flight and saccades in free flight. The reason a fly can fly forwards at all without avoiding its own optic flow, with the stimulus values at which the response turns over. Bears on: [[limitations#^E4|E4]], [[limitations#^G5|G5]], [[Q009 image motion response|Q009]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

### 9. The central complex as far as vision drives it

- [ ] **Seelig 2015.** Seelig JD, Jayaraman V. Neural dynamics for landmark orientation and angular path integration. *Nature* 521(7551):186-91, 2015.
  - link: https://doi.org/10.1038/nature14446
  - kind: article
  - access: open (PMC4704792)
  - wanted for: Calcium imaging in head-fixed flies walking on a ball in a virtual reality arena: the population of neurons whose dendrites tile the ellipsoid body encodes the fly's azimuth, follows visual landmarks when there are any, keeps going on self-motion in the dark, and persists when both are absent. The defining measurement of the heading signal; the persistence is a thing the model (nothing lasts longer than 20 ms) should be tested for. Bears on: [[limitations#^B6|B6]], experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kim 2017b.** Kim SS, Rouault H, Druckmann S, Jayaraman V. Ring attractor dynamics in the Drosophila central brain. *Science* 356(6340):849-853, 2017.
  - link: https://doi.org/10.1126/science.aal4835
  - kind: article
  - access: unknown
  - wanted for: In flying flies an optogenetically imposed bump of activity replaces the existing heading representation and is then maintained by the circuit; a network with local excitation and global inhibition accounts for it. An activation experiment with an outcome in neural activity, and the network model to compare the connectome's own dynamics with. Bears on: experiment library, [[limitations#^B7|B7]], model. (Key has a "b" to keep it apart from Kim, Fenk, Lyu and Maimon 2017.)
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Fisher 2019.** Fisher YE, Lu J, D'Alessandro I, Wilson RI. Sensorimotor experience remaps visual input to a heading-direction network. *Nature* 576(7785):121-125, 2019.
  - link: https://doi.org/10.1038/s41586-019-1772-4
  - kind: article
  - access: open (PMC7753972)
  - wanted for: Whole-cell recordings of compass neurons: a visual cue evokes synaptic inhibition through the ring (R) neurons, each compass neuron being inhibited only by particular cue positions, and the pattern reorganises over minutes in an altered virtual environment. The sign and the physiology of the visual input to the compass, and plasticity the model does not have. Bears on: [[limitations#^D3|D3]], [[limitations#^B6|B6]], model, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Green 2019.** Green J, Vijayan V, Mussells Pires P, Adachi A, Maimon G. A neural heading estimate is compared with an internal goal to guide oriented navigation. *Nature Neuroscience* 22(9):1460-1468, 2019.
  - link: https://doi.org/10.1038/s41593-019-0444-x
  - kind: article
  - access: open (PMC7688015)
  - wanted for: Tethered walking flies hold a straight course along a bearing for hundreds of body lengths, a behaviour that depends on heading neurons; when the heading estimate is rotated by chemogenetics the fly slows and turns to bring it back. A quantified visually guided walking behaviour (menotaxis) and a perturbation experiment on the compass. Bears on: experiment library, [[limitations#^D1|D1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Westeinde 2024.** Westeinde EA, Kellogg E, Dawson PM, Lu J, Hamburg L, Midler B, Druckmann S, Wilson RI. Transforming a head direction signal into a goal-oriented steering command. *Nature* 626(8000):819-826, 2024.
  - link: https://doi.org/10.1038/s41586-024-07039-2
  - kind: article
  - access: open (PMC10881397)
  - wanted for: Imaging, electrophysiology and chemogenetic stimulation of the three populations that join the heading system to locomotion: PFL3R is recruited when the fly faces left of its goal and drives right turns, PFL3L the reverse, and PFL2 raises steering speed when the fly is far from its goal. Named steering cells with signs and an outcome, to test in the connectome, and bearing on the unexplained left lean of the steering neurons. Bears on: [[Q006 steering bias|Q006]], experiment library, model. (PubMed also lists an author correction, Nature 639:E21, 2025.)
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Hulse 2021.** Hulse BK, Haberkern H, Franconville R, Turner-Evans D, Takemura SY, Wolff T, Noorman M, Dreher M, Dan C, Parekh R, Hermundstad AM, Rubin GM, Jayaraman V. A connectome of the Drosophila central complex reveals network motifs suitable for flexible navigation and context-dependent action selection. *eLife* 10, 2021.
  - link: https://doi.org/10.7554/eLife.66039
  - kind: article
  - access: open (PMC9477501)
  - wanted for: The complete EM connectome of the central complex with its neuron types, its sensory (including visual) and motor pathways, and the motifs proposed to extract and hold head direction. The reference for which cell types carry vision into the compass and steering out of it, to map onto MaleCNS types. Bears on: [[limitations#^A5|A5]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Garner 2024.** Garner D, Kind E, Lai JYH, Nern A, Zhao A, Houghton L, Sancer G, Wolff T, Rubin GM, Wernet MF, Kim SS. Connectomic reconstruction predicts visual features used for navigation. *Nature* 634(8032):181-190, 2024.
  - link: https://doi.org/10.1038/s41586-024-07967-z
  - kind: article
  - access: open (PMC11446847)
  - wanted for: Every neuron of the anterior visual pathway reconstructed (MeTu neurons from the medulla to the anterior optic tubercle, TuBu neurons to the bulb, ER neurons to the compass neurons), with four MeTu types in ten subtypes, and for any ER neuron an inferred visual feature and the area of the visual field it draws on, some confirmed by physiology. The complete path from medulla columns to the compass, with predicted receptive fields per ring neuron: a ready test for a simulated eye that maps columns to directions. Bears on: [[Q023 photoreceptor columns|Q023]], [[limitations#^A7|A7]], [[limitations#^E3|E3]], model, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Seelig 2013.** Seelig JD, Jayaraman V. Feature detection and orientation tuning in the Drosophila central complex. *Nature* 503(7475):262-6, 2013.
  - link: https://doi.org/10.1038/nature12601
  - kind: article
  - access: open (PMC3830704)
  - wanted for: Calcium imaging of ring neurons in head-fixed walking and flying flies: their dendrites are visually responsive and retinotopic, with receptive fields of excitatory and inhibitory subfields and orientation tuning that favours vertical features; responses are smaller in flight and unchanged by walking. Measured receptive fields of the visual input to the central complex, and a state effect in the opposite direction to that on motion vision. Bears on: [[limitations#^E3|E3]], [[limitations#^D4|D4]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### 10. Stimulus and arena standards

- [ ] **Reiser 2007.** Reiser MB, Dickinson MH. A modular display system for insect behavioral neuroscience. *Journal of Neuroscience Methods* 167(2):127-39, 2007.
  - link: https://doi.org/10.1016/j.jneumeth.2007.07.019
  - kind: article
  - access: unknown
  - wanted for: The modular LED panel arena (panels of 8 by 8 LEDs with per-pixel brightness, tiled into, for example, a cylinder of 44 panels) used in much of the tethered fly work listed here, with experiments on the contrast dependence of object orientation and on ground motion in flight. The geometry, pixel size and brightness control of the standard arena, so that a simulated drum can match the real one. Bears on: [[Q009 image motion response|Q009]], experiment library, arena standards.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Moore 2014.** Moore RJ, Taylor GJ, Paulk AC, Pearson T, van Swinderen B, Srinivasan MV. FicTrac: a visual method for tracking spherical motion and generating fictive animal paths. *Journal of Neuroscience Methods* 225:106-19, 2014.
  - link: https://doi.org/10.1016/j.jneumeth.2014.01.010
  - kind: article
  - access: unknown
  - wanted for: The camera-based tracking of an air-supported ball that turns a tethered walking fly's movements into a fictive path, with closed-loop visual fixation shown in Drosophila. Defines what "turning" and "[[walking speed|forward speed]]" mean in the tethered walking experiments the project would compare with (ball rotation, not body movement). Bears on: [[Q009 image motion response|Q009]], experiment library, arena standards.
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Isaacson 2022.** Isaacson M, Ferguson L, Loesche F, Ganguly I, Chen J, Chiu A, Liu J, Dickson W, Reiser M. A high-speed, modular display system for diverse neuroscience applications. *bioRxiv*, 2022.
  - link: https://doi.org/10.1101/2022.08.02.502550
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: The current generation of the modular LED arena (millisecond refresh, precise synchronisation, chosen colour combinations), used here to probe the speed limits of motion vision and the role of colour in tethered flying flies, to map the tuning of visual projection neurons across the field of view by calcium imaging, and to build low-latency closed-loop virtual environments. The temporal and spatial resolution of today's standard arena, the upper speed limit of the fly's motion vision as behaviour shows it, and a map of projection neuron tuning by position in the visual field. Not peer reviewed; bioRxiv lists no published version. Bears on: [[Q009 image motion response|Q009]], [[limitations#^E2|E2]], [[Q030 the tick|Q030]], experiment library, arena standards.
  - data: https://reiserlab.github.io/Modular-LED-Display (the laboratory's documentation site for the display system, found by web search; not opened)
  - priority: A
  - read: abstract; found with: WebSearch

### Not found

- A connectome, or any published table, in which the R1-R6 terminals are assigned to lamina cartridges or medulla columns for a whole eye. Searched with PubMed, Consensus and a web search. What came back instead: the male optic lobe article says its lamina is not all in the volume and R1-6 are undercounted ([[Nern 2025]]), and a web search summary of a 2026 article on the BANC connectome says R1-R6 and the lamina's intrinsic cells are missing from that dataset as well (not opened, not listed).
- A count of ommatidia by sex with numbers, at a primary source. [[Zhao 2025]] says "around 750" in its text; Hilbrant 2014 says females have the larger eyes; neither abstract gives counts for males and females.
- Released code for the Song and Juusola photoreceptor model (the stochastic microvilli model). A web search found the articles and no repository. The same search named a "Drosophila Photo-transduction Simulator" (Nikolic and others, Matlab, hosted at Imperial College); it was not opened and is not listed.
- Götz KG and Wenking H, "Visual control of locomotion in the walking fruitfly Drosophila", Journal of Comparative Physiology, 1973: the classic measurement of optomotor turning in walking flies. From memory. A PubMed author query returned nothing.
- Strauss R, Schuster S and Götz KG, "Processing of artificial visual feedback in the walking fruit fly Drosophila melanogaster", Journal of Experimental Biology, 1997: closed-loop optomotor gain in walking. From memory. A PubMed query did not return it.
- Buchner E, "Elementary movement detectors in an insect visual system", Biological Cybernetics, 1976, and Buchner's 1971 thesis with the map of interommatidial angles across the Drosophila eye. From memory; not searched for beyond the queries above.
- Heisenberg M and Wolf R, "Vision in Drosophila: Genetics of Microbehavior", Springer, 1984: the book that collects the classical optomotor, fixation and eye-optics numbers. From memory; not searched for.
- Cruz TL, Pérez SM and Chiappe ME, "Motor context coordinates visually guided walking in Drosophila", 2021: walking flies' use of visual feedback by motor context. From memory. A PubMed query did not return it.
- van Breugel F and Dickinson MH, "The visual control of landing and obstacle avoidance in the fruit fly Drosophila melanogaster", Journal of Experimental Biology, 2012: free-flight landing against expansion. From memory. A PubMed query did not return it.
- Mussells Pires P and others, "Converting an allocentric goal into an egocentric steering signal", Nature, 2024: the companion of Westeinde 2024 on PFL3. From memory. A PubMed query did not return it.
- Tschopp FD, Reiser MB and Turaga SC, "A connectome based hexagonal lattice convolutional network model of the Drosophila visual system", arXiv, 2018: the forerunner of the [[Lappalainen 2024]] model. From memory. An alphaXiv search did not return it.
- Any report that a fly extends its proboscis to a looming stimulus ([[Q027 proboscis on looming|Q027]]). A PubMed query for proboscis, looming and Drosophila together returned nothing.
- A measurement of the flicker fusion frequency or temporal resolution of Drosophila vision as a behavioural limit. Not searched for directly; Isaacson 2022 says it probed "the speed limits of motion vision".
- The source of the "about 130 Hz" giant fibre figure of [[Q018 giant fiber 130 hz|Q018]]. Not looked for: it belongs to the Shiu et al. model and its code, not to the visual literature. See the note below on what the visual literature says of the giant fibre.

### Notes for the reviewer

- **[[Q023 photoreceptor columns|Q023]], step 1 (where each ommatidium looks) looks answerable from three sources that fit together.** [[Zhao 2025]] mapped the viewing direction of every facet by micro-CT and matched ommatidia one to one to medulla columns (in the female FAFB brain), from the centre outwards using the equator; its micro-CT data and analysis code are deposited. [[Nern 2025]] says the male optic lobe's hexagonal coordinates "correspond one-for-one to lenses on the compound eye" and that the eye's equator was identified in it. [[Hoeller 2026]] analyses visual pathways in the male connectome itself and has "eye maps" among its keywords. From the fetched text of [[Zhao 2025]]: binocular overlap under 20 degrees, a posterior blind spot of about 50 degrees, and the interommatidial angle smallest at the front near the equator, so a uniform 5 degree lattice about a middle 70 degrees to the side is wrong in a known direction. Götz 1964 gives 4.6 degrees between ommatidia and a 3.5 degree acceptance angle.
- **[[Q023 photoreceptor columns|Q023]], step 2 (a column for each R1-R6) probably cannot be done from this dataset.** [[Nern 2025]] says the lamina is the one optic lobe neuropil not wholly in the volume and that R1-6 are undercounted, with an estimated 2,777 lamina cells missing. No dataset with R1-R6 assigned was found. A suggestion, not a finding: since neural superposition brings the six receptors that look at one point onto one cartridge, a model could give each column one pooled R1-R6 input and need only the column-to-direction map of step 1; [[Lappalainen 2024]] is a working model that starts at the photoreceptors and runs graded cells to T4/T5, with code and pretrained weights.
- **[[Q018 giant fiber 130 hz|Q018]]: the fly's giant fibre is described by the timing of one spike, not a rate.** The abstracts of [[von Reyn 2014]] and Ache 2019b both say that the timing of a single giant fibre spike decides the kind of take-off. A sustained 130 Hz has nothing in the animal to be compared with. Ache 2019b offers what can be compared: the giant fibre's response to a loom as a linear function of angular velocity (from [[LC4]]) plus a Gaussian function of angular size (from [[LPLC2]]), with its peak time.
- **F6 and finding 29 (the order of the two escapes) should be read again against [[von Reyn 2014]] and Fotowat 2009.** By their abstracts the giant fibre circuit has the higher threshold, escape from looming stimuli does not rely on it, and it is the relative timing of the giant fibre spike and the parallel pathway that selects the short take-off. "The slow take-off pathway is recruited first" may therefore not be the reverse of the fly.
- **[[Q009 image motion response|Q009]]: two results have the opposite sign to the model's.** Creamer 2018 (walking flies slow down with visual motion) and Busch 2018 (driving HS cells on both sides slows walking), where the model's fly speeds up under image motion. For the size of the response: Chiappe 2010 and Maimon 2010 give the gain of motion-sensitive cells by walking and flight state (doubling in flight), Suver 2012 names [[octopamine]] as the carrier, Theobald 2010 gives the optomotor filter in flight (about 20 ms delay, about 100 ms to peak), Schnell 2014 a slow integrating component, and Mano 2023 warns that long, slow, high-contrast rotation makes flies turn against the drum.
- **E4 is partly the fly and partly not.** A copy of the fly's own movement reaches its optic flow cells in flight saccades (Kim 2015) and in walking (Fujiwara 2016), and small-object cells are turned down during walking saccades (Turner 2022), but motion vision is not suppressed during optomotor turns (Fenk 2021). So leaving self-motion in is right for course-stabilising turns and wrong for course-changing ones.
- **A walking command neuron has a second published role.** Zacarias 2018: silencing [[DNp09]] (P9, which [[references|references.md]] lists as a command for forward walking with turning) disrupts freezing to looming stimuli and leaves fleeing, and activating both [[DNp09]] gives running and freezing depending on state. A loom shown to a walking fly should therefore be scored on freezing as well as on take-off.
- **[[references|references.md]] can now cite the MaleCNS article in full.** See the entry [[Berg 2026]] under sub-area 3: Cell 189(18):5504-5526, 2026, doi 10.1016/j.cell.2026.08.015 (PubMed record 42691995), with the preprint at doi 10.1101/2025.10.09.680999. The companion on vision in the same dataset is [[Hoeller 2026]], in the same issue.
- **The eye is not fixed to the head.** Fenk 2022 shows flies move their retinas under the lenses with muscles, smoothly and in saccades, and that receptive fields move with them. A static map of viewing directions is a resting position.
- **Where the literature looked thin:** electrical recordings from Drosophila lamina cells (Zheng 2006 is the one found; the rest is imaging); ommatidia counts by sex; anything on the ocelli beyond anatomy; and [[Q027 proboscis on looming|Q027]], for which nothing was found.
- **Size of the list.** It is longer than the brief expected, because the topic has ten sub-areas. The priority A entries are the working set; nineteen weaker entries that had been drafted were removed before writing this file.
- **Tools and checking.** Three of the eight Consensus calls allowed were used. PubMed was rate limited throughout. Citations with a DOI were taken from PubMed metadata records, except Isaacson 2022 (the bioRxiv tool) and the journal details of [[Berg 2026]] (see its entry); at the end all 113 PubMed DOIs in this file were searched for in PubMed as identifiers and found; the remaining DOI (Isaacson 2022) was confirmed with the bioRxiv tool. Four entries have no DOI and are linked as the tools gave them: Palmer 2022, Hummert 2026, Correig 2026 and the Lazar retina model.
