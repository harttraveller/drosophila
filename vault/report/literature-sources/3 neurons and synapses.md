> Search notes of 2026-11-16, kept as they were written. A search agent found each source with PubMed, Consensus, a web search or alphaXiv and read no more of it than its entry says (`read:`). Nothing here has been reviewed. What an entry says a source "has" rests on its abstract; treat it as a lead. The list to fetch from is `vault/source/index.md`, where each source appears once; a key there can differ by a letter from the key here, and the DOI is what matches them. See `README.md` in this folder.

### Measured electrical properties of identified neurons, and compartmental models

- [ ] **Gouwens 2009.** Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. *The Journal of neuroscience*, 2009.
  - link: <https://doi.org/10.1523/JNEUROSCI.0764-09.2009>
  - kind: article
  - access: open (PMC2709801)
  - wanted for: Passive membrane properties of antennal lobe projection neurons deduced from morphology and whole-cell recordings, and a compartmental model: the cells are electrotonically extensive, spikes start in the proximal axon far from the soma, the true resting potential is more negative than somatic recordings suggest, and a unitary input only fits as dozens of release sites spread over many branches. The first place to take per-type constants and the size of the error a point neuron makes. Bears on: [[limitations#^B1|B1]], [[limitations#^B3|B3]], [[limitations#^B4|B4]], model.
  - data: https://modeldb.science/118662 (the NEURON model, ModelDB accession 118662; page seen in a search result, not opened)
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Azevedo 2020.** Azevedo AW, Dickinson ES, Gurung P, Venkatasubramanian L, Mann RS, Tuthill JC. A size principle for recruitment of Drosophila leg motor neurons. *eLife*, 2020.
  - link: <https://doi.org/10.7554/eLife.56754>
  - kind: article
  - access: open (PMC7347388)
  - wanted for: Leg motor neurons that flex the tibia form a gradient of anatomical and electrical properties from small, slow, low-force cells to large, fast, high-force ones, recruited in that order, with different proprioceptive feedback to each. Electrophysiology and calcium imaging in behaving flies; may have input resistance, threshold and firing rates per motor neuron class. Bears on: [[limitations#^B1|B1]], [[Q028 leg motor neurons|Q028]], [[Q016 resting state|Q016]], body.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **[[Liu 2022]].** Liu TX, Davoudian PA, Lizbinski KM, Jeanne JM. Connectomic features underlying diverse synaptic connection strengths and subcellular computation. *Current biology*, 2022.
  - link: <https://doi.org/10.1016/j.cub.2021.11.056>
  - kind: article
  - access: open (PMC8825683)
  - wanted for: Measures, in an olfactory network, how the somatic potential evoked by one presynaptic spike depends on synapse number, density and location taken from the connectome, and fits biophysical models to it. The direct test of the model's rule that a connection's weight is its contact count times one constant. Bears on: [[limitations#^B4|B4]], [[limitations#^B3|B3]], model.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Tobin 2017.** Tobin WF, Wilson RI, Lee WA. Wiring variations that enable and constrain neural computation in a sensory microcircuit. *eLife*, 2017.
  - link: <https://doi.org/10.7554/eLife.24838>
  - kind: article
  - access: open (PMC5440167)
  - wanted for: Electron microscopy of every receptor-neuron-to-projection-neuron synapse in one glomerulus: synapse number covaries with the size of the postsynaptic dendrite (so that total conductance is matched to excitability), ipsilateral inputs give more synapses than contralateral, and some connections are imprecise. Bears on whether raw synapse counts can be compared between postsynaptic cells of different size. Bears on: [[limitations#^B4|B4]], [[limitations#^A1|A1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Groschner 2022.** Groschner LN, Malis JG, Zuidinga B, Borst A. A biophysical account of multiplication by a single neuron. *Nature*, 2022.
  - link: <https://doi.org/10.1038/s41586-022-04428-3>
  - kind: article
  - access: open (PMC8891015)
  - wanted for: Membrane potential recordings from T4 neurons and their columnar inputs in vivo, with conductance-based simulations: direction selectivity arises passively from cholinergic excitation coinciding with release from glutamatergic (GluClalpha) inhibition. A worked case of a non-spiking cell, shunting inhibition and a [[glutamate]] sign that a current-based point neuron cannot reproduce. Bears on: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[limitations#^B5|B5]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Turner 2008.** Turner GC, Bazhenov M, Laurent G. Olfactory representations by Drosophila mushroom body neurons. *Journal of neurophysiology*, 2008.
  - link: <https://doi.org/10.1152/jn.01283.2007>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Recordings from Kenyon cells (from memory, whole-cell and in vivo): high firing thresholds, about ten projection neurons converging on each cell, sparse odour responses. Numbers for a cell type whose threshold is far from the model's common one. Bears on: [[limitations#^B1|B1]], [[limitations#^D3|D3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Inada 2017.** Inada K, Tsuchimoto Y, Kazama H. Origins of Cell-Type-Specific Olfactory Processing in the Drosophila Mushroom Body Circuit. *Neuron*, 2017.
  - link: <https://doi.org/10.1016/j.neuron.2017.06.039>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Physiological properties that differ between the classes of Kenyon cell and that set their odour sensitivity, speed and recruitment of APL inhibition. May have per-class input resistance and threshold. Bears on: [[limitations#^B1|B1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Groschner 2018.** Groschner LN, Chan Wah Hak L, Bogacz R, DasGupta S, Miesenböck G. Dendritic Integration of Sensory Evidence in Perceptual Decision-Making. *Cell*, 2018.
  - link: <https://doi.org/10.1016/j.cell.2018.03.075>
  - kind: article
  - access: open (PMC5947940)
  - wanted for: A class of Kenyon cells integrates synaptic input to threshold over times that match the speed of odour discrimination, set by the amount of the potassium channel Shal (Kv4) in the dendrites. A measured case of an integration time much longer than 20 ms and of the channel that sets it. Bears on: [[limitations#^B1|B1]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Behnia 2014.** Behnia R, Clark DA, Carter AG, Clandinin TR, Desplan C. Processing properties of ON and OFF pathways for Drosophila motion detection. *Nature*, 2014.
  - link: <https://doi.org/10.1038/nature13427>
  - kind: article
  - access: open (PMC4243710)
  - wanted for: In vivo whole-cell recordings from the medulla neurons [[Mi1]], Tm3, Tm1 and Tm2: sign of the response to light and the relative delay of one against the other in each pathway. Response waveforms and delays to check a graded model of the early visual system against. Bears on: [[limitations#^B2|B2]], [[Q030 the tick|Q030]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - priority: B
  - read: abstract; found with: PubMed

### Neurons that do not spike: graded transmission and how it is modelled

- [ ] **Schenk 2023.** Schenk JE, Gaudry Q. Nonspiking Interneurons in the Drosophila Antennal Lobe Exhibit Spatially Restricted Activity. *eNeuro*, 2023.
  - link: <https://doi.org/10.1523/ENEURO.0109-22.2022>
  - kind: article
  - access: open (PMC9884108)
  - wanted for: Inhibitory local neurons of the adult antennal lobe that do not spike: they lack sodium current (apparently by regulation of the sodium channel gene), innervate a patchwork of glomeruli and respond in spatially isolated regions. A non-spiking cell type inside the circuit whose after-activity the settled preset suppresses by a sign override. Bears on: [[limitations#^B2|B2]], [[limitations#^B3|B3]], [[Q012 lln1 bc sign|Q012]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Zheng 2006.** Zheng L, de Polavieja GG, Wolfram V, Asyali MH, Hardie RC, Juusola M. Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila. *The Journal of general physiology*, 2006.
  - link: <https://doi.org/10.1085/jgp.200509470>
  - kind: article
  - access: open (PMC2151524)
  - wanted for: Intracellular recordings in Drosophila of photoreceptors and of the large monopolar cells behind them, to light and to current: graded signalling at the first visual synapse and the negative feedback onto photoreceptors that sets the speed and size of their responses. May have resting potentials and response amplitudes. Bears on: [[limitations#^B2|B2]], [[Q030 the tick|Q030]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Lappalainen 2024]].** Lappalainen JK, Tschopp FD, Prakhya S, McGill M, Nern A, Shinomiya K, Takemura SY, Gruntman E, Macke JH, Turaga SC. Connectome-constrained networks predict neural activity across the fly visual system. *Nature*, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07939-3>
  - kind: article
  - access: open (PMC11525180)
  - wanted for: A network with the measured connectivity of 64 cell types of the optic lobe's motion pathways, in which the unmeasured single-neuron and single-synapse parameters are found by training the network to detect motion; its predictions for single neurons agreed with measurements from 26 studies. A precedent for setting per-type parameters that cannot be measured, and a list of studies to validate against. From memory, not in the abstract: the fitted parameters are a time constant and resting potential per cell type and the units are graded, not spiking. Bears on: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], model.
  - data: https://github.com/TuragaLab/flyvis (code and trained models; repository seen in a search result, not opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Pugliese 2026]].** Pugliese SM, Chou GM, Abe ETT, Turcu D, Lancaster JK, Tuthill JC, Brunton BW. Connectome simulations identify a central pattern generator for fly walking. *Nature*, 2026.
  - link: <https://doi.org/10.1038/s41586-026-11195-y>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Simulation of the nerve cord connectome as a rate model, chosen in part because many nerve cord neurons, premotor ones included, do not spike (from the preprint's text as returned by a web search; each model neuron has four biophysical parameters). Finds a three-neuron circuit sufficient for leg rhythm and a descending pathway (DNb08) confirmed by optogenetics. Bears on: [[limitations#^B2|B2]], [[Q028 leg motor neurons|Q028]], [[limitations#^H1|H1]], model, experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Borst 2025.** Borst A. Differential temporal filtering in the fly optic lobe. *Journal of computational neuroscience*, 2025.
  - link: <https://doi.org/10.1007/s10827-025-00914-5>
  - kind: article
  - access: open (PMC12672718)
  - wanted for: A model in which the different response dynamics of columnar optic lobe neurons, from sustained to transient, come from their intrinsic membrane properties (a hyperpolarization-activated current), beginning in the lamina. Per-type membrane mechanisms for the stages the spiking model leaves silent. Bears on: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], model.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Vieira 2026.** Vieira RM, Deistler M, Guillemet C, Schilling T, Macke JH, Borst A, Groschner LN. Distribution and voltage dependence of ion channels shape single-neuron computations. *Proceedings of the National Academy of Sciences of the United States of America*, 2026.
  - link: <https://doi.org/10.1073/pnas.2610600123>
  - kind: article
  - access: open (PMC13643278)
  - wanted for: Where voltage-gated channels sit in motion-sensitive neurons and their measured activation and inactivation curves, put into a biophysical model that reproduces T5 tuning and shows what sodium channels do in neurons that do not spike. Bears on: [[limitations#^B1|B1]], [[limitations#^B2|B2]], [[limitations#^B3|B3]], model.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Agrawal 2020.** Agrawal S, Dickinson ES, Sustar A, Gurung P, Shepherd D, Truman JW, Tuthill JC. Central processing of leg proprioception in Drosophila. *eLife*, 2020.
  - link: <https://doi.org/10.7554/eLife.60299>
  - kind: article
  - access: open (PMC7752136)
  - wanted for: Recordings from three classes of nerve cord interneuron downstream of the leg's proprioceptors (9A-alpha, 13B-alpha, 10B-alpha) and what activating each does to the leg. May say which of them spike; from the abstract, gives what each encodes and that activating 10B-alpha makes a walking fly pause. Bears on: [[limitations#^B2|B2]], [[Q028 leg motor neurons|Q028]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### Synaptic physiology, electrical synapses, and delays

- [ ] **Kazama 2008.** Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. *Neuron*, 2008.
  - link: <https://doi.org/10.1016/j.neuron.2008.02.030>
  - kind: article
  - access: open (PMC2429849)
  - wanted for: The receptor-neuron-to-projection-neuron synapse measured: unitary synaptic currents, their matching to the size of the postsynaptic dendrite, and short-term depression under strong stimulation. The best-characterised central synapse of the adult fly; source for a unitary potential size and a depression rule. Bears on: [[limitations#^B4|B4]], [[limitations#^B6|B6]], [[limitations#^B7|B7]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Nagel 2015.** Nagel KI, Hong EJ, Wilson RI. Synaptic and circuit mechanisms promoting broadband transmission of olfactory stimulus dynamics. *Nature neuroscience*, 2015.
  - link: <https://doi.org/10.1038/nn.3895>
  - kind: article
  - access: open (PMC4289142)
  - wanted for: The same synapse under fluctuating input: it depresses, yet passes a wide band of frequencies, by two mechanisms: two distinct excitatory postsynaptic currents with different time courses, and presynaptic inhibition that is transient but grows slowly; with simulations. Source for a depression rule, the two components of the excitatory current, and a slow inhibitory variable. Bears on: [[limitations#^B6|B6]], [[limitations#^B10|B10]], model.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Martelli 2019.** Martelli C, Fiala A. Slow presynaptic mechanisms that mediate adaptation in the olfactory pathway of Drosophila. *eLife*, 2019.
  - link: <https://doi.org/10.7554/eLife.43735>
  - kind: article
  - access: open (PMC6581506)
  - wanted for: Projection neuron calcium responses adapt within tens of seconds while receptor neuron calcium stays sustained; attributed to a slow presynaptic depression of release. A time constant in the tens of seconds at an identified synapse. Bears on: [[limitations#^B6|B6]], [[limitations#^B10|B10]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gu 2006.** Gu H, O'Dowd DK. Cholinergic synaptic transmission in adult Drosophila Kenyon cells in situ. *The Journal of neuroscience*, 2006.
  - link: <https://doi.org/10.1523/JNEUROSCI.4109-05.2006>
  - kind: article
  - access: open (PMC6674319)
  - wanted for: Whole-cell recordings from Kenyon cells in the adult brain in situ: fast excitatory synaptic currents through alpha-bungarotoxin-sensitive nicotinic receptors, including currents that do not depend on action potentials. May have amplitude and decay time of the nicotinic current and the rate of spontaneous release. Bears on: [[limitations#^B4|B4]], [[limitations#^B8|B8]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Lee 2003.** Lee D, Su H, O'Dowd DK. [[GABA]] receptors containing Rdl subunits mediate fast inhibitory synaptic transmission in Drosophila neurons. *The Journal of neuroscience*, 2003.
  - link: <https://doi.org/10.1523/JNEUROSCI.23-11-04625.2003>
  - kind: article
  - access: open (PMC6740792)
  - wanted for: GABA-gated synaptic currents through Rdl-containing receptors: miniature inhibitory currents with their amplitude, rise and decay times. In cultured embryonic neurons, not adult ones; no adult measurement of the Rdl current's time course was found. Bears on: [[limitations#^B4|B4]], [[limitations#^B5|B5]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Ammer 2022.** Ammer G, Vieira RM, Fendl S, Borst A. Anatomical distribution and functional roles of electrical synapses in Drosophila. *Current biology*, 2022.
  - link: <https://doi.org/10.1016/j.cub.2022.03.040>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Where electrical synapses (shakB gap junctions) are across the fly nervous system and what losing them does to visual processing. The connectome does not show these; this is the map of what is missing. Bears on: [[limitations#^B6|B6]], [[limitations#^A3|A3]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Phelan 2008.** Phelan P, Goulding LA, Tam JL, Allen MJ, Dawber RJ, Davies JA, Bacon JP. Molecular mechanism of rectification at identified electrical synapses in the Drosophila giant fiber system. *Current biology*, 2008.
  - link: <https://doi.org/10.1016/j.cub.2008.10.067>
  - kind: article
  - access: open (PMC2663713)
  - wanted for: The electrical synapses of the Giant Fiber onto its targets rectify, by different innexin forms on the two sides. Needed to model the fastest pathway in the fly as something other than a chemical synapse with a 1.8 ms delay. Bears on: [[limitations#^B4|B4]], [[limitations#^B6|B6]], [[Q030 the tick|Q030]], [[Q018 giant fiber 130 hz|Q018]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Tanouye 1980.** Tanouye MA, Wyman RJ. Motor outputs of giant nerve fiber in Drosophila. *Journal of neurophysiology*, 1980.
  - link: <https://doi.org/10.1152/jn.1980.44.2.405>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: The classic measurement of the Giant Fiber's motor outputs; may have the latencies from brain stimulation to the jump and flight muscles that [[Q030 the tick|Q030]] quotes from memory. No abstract was available. Bears on: [[Q030 the tick|Q030]], [[Q018 giant fiber 130 hz|Q018]], [[limitations#^K1|K1]].
  - priority: A
  - read: title; found with: PubMed

- [ ] **Kadas 2019.** Kadas D, Duch C, Consoulas C. Postnatal Increases in Axonal Conduction Velocity of an Identified Drosophila Interneuron Require Fast Sodium, L-Type Calcium and Shaker Potassium Channels. *eNeuro*, 2019.
  - link: <https://doi.org/10.1523/ENEURO.0181-19.2019>
  - kind: article
  - access: open (PMC6709211)
  - wanted for: Axonal conduction velocity of the Giant Fiber measured, its rise of 80% in the first day of adult life, and the channels it depends on; the mature axon is still 20 to 60 times slower than fast vertebrate axons. The only measured conduction velocity found for an identified adult fly axon. Bears on: [[Q030 the tick|Q030]], [[limitations#^B4|B4]], [[limitations#^K1|K1]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Augustin 2019.** Augustin H, Zylbertal A, Partridge L. A Computational Model of the Escape Response Latency in the Giant Fiber System of Drosophila melanogaster. *eNeuro*, 2019.
  - link: <https://doi.org/10.1523/ENEURO.0423-18.2019>
  - kind: article
  - access: open (PMC6469880)
  - wanted for: A conductance-based model of the Giant Fiber system that reproduces the measured latency from stimulus to muscle depolarization and says which anatomical and membrane properties set it. A template for path-dependent delays. Bears on: [[Q030 the tick|Q030]], [[Q018 giant fiber 130 hz|Q018]], model.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **[[Karashchuk 2025]].** Karashchuk L, Li JS, Chou GM, Walling-Bell S, Brunton SL, Tuthill JC, Brunton BW. Sensorimotor delays constrain robust locomotion in a 3D kinematic model of fly walking. *eLife*, 2025.
  - link: <https://doi.org/10.7554/eLife.99005>
  - kind: article
  - access: open (PMC12081000)
  - wanted for: A model of fly walking with sensory and motor delays as parameters: walking stays robust only while the delays are within the physiological range (a figure caption returned by a web search gives a summed delay of about 45 ms as the limit). Gathers the delay estimates for the leg loop that [[Q030 the tick|Q030]] asks for. Bears on: [[Q030 the tick|Q030]], [[Q028 leg motor neurons|Q028]], [[limitations#^K1|K1]], body.
  - priority: A
  - read: abstract; found with: WebSearch

- [ ] **[[von Reyn 2014]].** von Reyn CR, Breads P, Peek MY, Zheng GZ, Williamson WR, Yee AL, Leonardo A, Card GM. A spike-timing mechanism for action selection. *Nature neuroscience*, 2014.
  - link: <https://doi.org/10.1038/nn.3741>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Recording from the Giant Fiber during escape in head-fixed flies: the timing of its spike against the parallel, slower pathway decides whether the take-off is short or long, and the Giant Fiber has the higher threshold. A timed, two-outcome experiment to encode. Bears on: [[Q030 the tick|Q030]], [[Q008 escape direction|Q008]], [[limitations#^B1|B1]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

### Sign of transmission by receptor, cotransmission, and receptor expression by cell type

- [ ] **Liu 2013.** Liu WW, Wilson RI. [[glutamate|Glutamate]] is an inhibitory neurotransmitter in the Drosophila olfactory system. *Proceedings of the National Academy of Sciences of the United States of America*, 2013.
  - link: <https://doi.org/10.1073/pnas.1220560110>
  - kind: article
  - access: open (PMC3690841)
  - wanted for: A third of the antennal lobe's local neurons are glutamatergic; [[glutamate]] hyperpolarizes all its major cell types, blocked by picrotoxin or by knocking down GluClalpha, and activating the glutamatergic local neurons inhibits the others; [[glutamate]] is released between glomeruli where [[GABA]] is released within them. The primary evidence for the model's rule that [[glutamate]] inhibits; may have the time course of the glutamate-gated chloride potential. Bears on: [[limitations#^B5|B5]], [[limitations#^B4|B4]], [[Q012 lln1 bc sign|Q012]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Molina-Obando 2019.** Molina-Obando S, Vargas-Fique JF, Henning M, Gür B, Schladt TM, Akhtar J, Berger TK, Silies M. ON selectivity in the Drosophila visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition. *eLife*, 2019.
  - link: <https://doi.org/10.7554/eLife.49373>
  - kind: article
  - access: open (PMC6845231)
  - wanted for: The glutamatergic lamina neuron [[limitations#^L1|L1]] drives the ON pathway through GluClalpha inhibition, together with GABAergic inhibition: targets lose all responses in GluClalpha mutants, yet resist loss of the receptor from one cell type alone. Sign by receptor at the entry to motion vision. Bears on: [[limitations#^B5|B5]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Karuppudurai 2014.** Karuppudurai T, Lin TY, Ting CY, Pursley R, Melnattur KV, Diao F, White BH, Macpherson LJ, et al. (11 authors). A hard-wired glutamatergic circuit pools and relays UV signals to mediate spectral preference in Drosophila. *Neuron*, 2014.
  - link: <https://doi.org/10.1016/j.neuron.2013.12.010>
  - kind: article
  - access: open (PMC3920195)
  - wanted for: [[glutamate|Glutamate]] as an excitor in the central nervous system: the medulla neuron Tm5c receives excitatory glutamatergic input from Dm8 through the kainate receptor Clumsy, pooling about 16 R7 photoreceptors for the preference for ultraviolet. A named pair of cell types for a sign override, with the receptor. Bears on: [[limitations#^B5|B5]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Li 2016.** Li Y, Dharkar P, Han TH, Serpe M, Lee CH, Mayer ML. Novel Functional Properties of Drosophila CNS [[glutamate|Glutamate]] Receptors. *Neuron*, 2016.
  - link: <https://doi.org/10.1016/j.neuron.2016.10.058>
  - kind: article
  - access: open (PMC5145767)
  - wanted for: Properties of the fly's central ionotropic [[glutamate]] receptors expressed outside the fly: KaiR1D forms a rapidly activating and desensitizing receptor, with an unusual pharmacology. For the kinetics of excitatory [[glutamate]] where it exists; says nothing of which neurons carry the receptors. Bears on: [[limitations#^B5|B5]], [[limitations#^B4|B4]].
  - priority: B
  - read: abstract; found with: WebSearch

- [ ] **McCarthy 2011.** McCarthy EV, Wu Y, Decarvalho T, Brandt C, Cao G, Nitabach MN. Synchronized bilateral synaptic inputs to Drosophila melanogaster neuropeptidergic rest/arousal neurons. *The Journal of neuroscience*, 2011.
  - link: <https://doi.org/10.1523/JNEUROSCI.2017-10.2011>
  - kind: article
  - access: open (PMC3125135)
  - wanted for: Whole-cell recordings from the large ventrolateral clock neurons: excitatory nicotinic receptors, inhibitory GABA-A receptors and inhibitory glutamate-gated chloride receptors on one identified cell type, and synchronous cholinergic input to the two sides. Sign of all three fast transmitters measured in one cell. Bears on: [[limitations#^B5|B5]], [[limitations#^B8|B8]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Rozenfeld 2019.** Rozenfeld E, Lerner H, Parnas M. Muscarinic Modulation of Antennal Lobe GABAergic Local Neurons Shapes Odor Coding and Behavior. *Cell reports*, 2019.
  - link: <https://doi.org/10.1016/j.celrep.2019.10.125>
  - kind: article
  - access: open (PMC6900217)
  - wanted for: [[acetylcholine|Acetylcholine]] through the muscarinic type A receptor excites a population of GABAergic local neurons in the antennal lobe and stabilises the receptor-neuron-to-local-neuron synapse, which otherwise depresses strongly. A slow cholinergic effect on named cells, with a behavioural consequence. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[Q012 lln1 bc sign|Q012]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Olsen 2008.** Olsen SR, Wilson RI. Lateral presynaptic inhibition mediates gain control in an olfactory circuit. *Nature*, 2008.
  - link: <https://doi.org/10.1038/nature06864>
  - kind: article
  - access: open (PMC2824883)
  - wanted for: Lateral inhibition in the antennal lobe acts largely on the receptor neurons' terminals, through both ionotropic and metabotropic receptors (from memory, GABA-A and GABA-B), and grows with total input to the lobe; removing most input from other glomeruli broadens a projection neuron's tuning. The measured restraint on a recurrent excitatory circuit, of the kind the model lacks. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^B7|B7]], [[Q012 lln1 bc sign|Q012]], [[Q014 cause of runaway|Q014]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Pantazis 2008.** Pantazis A, Segaran A, Liu CH, Nikolaev A, Rister J, Thum AS, Roeder T, Semenov E, Juusola M, Hardie RC. Distinct roles for two [[histamine]] receptors (hclA and hclB) at the Drosophila photoreceptor synapse. *The Journal of neuroscience*, 2008.
  - link: <https://doi.org/10.1523/JNEUROSCI.1654-08.2008>
  - kind: article
  - access: open (PMC6670387)
  - wanted for: The two histamine-gated chloride channels at the photoreceptor synapse: the receptor on the large monopolar cells is a homomer of HCLA (ort), while HCLB is in the lamina glia and shapes the response. Sign and site of [[histamine]], which the published sign rule does not cover. Bears on: [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[limitations#^A8|A8]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Oh 2013.** Oh Y, Jang D, Sonn JY, Choe J. Histamine-HisCl1 receptor axis regulates wake-promoting signals in Drosophila melanogaster. *PloS one*, 2013.
  - link: <https://doi.org/10.1371/journal.pone.0068269>
  - kind: article
  - access: open (PMC3700972)
  - wanted for: [[histamine|Histamine]] acting in the central brain through HisCl1 promotes and maintains waking, by way of the PDF clock neurons. A [[histamine]] effect outside the eye, on an internal state. Bears on: [[limitations#^B5|B5]], [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Nässel 2018.** Nässel DR. Substrates for Neuronal Cotransmission With Neuropeptides and Small Molecule Neurotransmitters in Drosophila. *Frontiers in cellular neuroscience*, 2018.
  - link: <https://doi.org/10.3389/fncel.2018.00083>
  - kind: review
  - access: open (PMC5885757)
  - wanted for: Review of which fly neurons release a neuropeptide together with a small-molecule transmitter, or two small-molecule transmitters, circuit by circuit. The starting list for cotransmission. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **[[Eckstein 2024]].** Eckstein N, Bates AS, Champion A, Du M, Yin Y, Schlegel P, Lu AK, Rymer T, et al. (23 authors). Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. *Cell*, 2024.
  - link: <https://doi.org/10.1016/j.cell.2024.03.016>
  - kind: article
  - access: open (PMC11106717)
  - wanted for: The method behind the transmitter predictions used in the connectomes: a network trained on six transmitters ([[acetylcholine]], [[glutamate]], [[GABA]], [[serotonin]], [[dopamine]], [[octopamine]]) is right for 87% of single synapses, 94% of neurons and 91% of known cell types, and neurons that develop together mostly use one fast transmitter. Needed to weigh every sign in the model; note that [[histamine]] and tyramine are not among the six. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - data: https://zenodo.org/record/10593546 (supplemental files: synapse-level and neuron-level predictions for FlyWire, hemibrain and MANC; seen in a search result, not opened)
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Neurotransmitter ground truth.** flyconnectome (GitHub organisation; the page names no individual authors). drosophila_neurotransmitters: neurotransmitter ground truth. *GitHub repository*, begun July 2024 by the page's account.
  - link: <https://github.com/flyconnectome/drosophila_neurotransmitters>
  - kind: dataset
  - access: open (GitHub, CC-BY-4.0)
  - wanted for: A curated table (gt_data.csv) of transmitters found by experiment for fly cell types, one row per cell type and study, with the method, a confidence score from 0 to 5, a column for each of ten transmitters (positive, none, negative), and names that cross-match to the connectomes, MaleCNS included; more than 900 cell types from 71 studies at its start in July 2024; CC-BY-4.0. This is the survey of experimentally identified transmitters that plan phase 10 asks for, already machine-readable. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]], plan phase 10.
  - priority: A
  - read: page; found with: WebSearch

- [ ] **Neuropeptide annotation.** flyconnectome (GitHub organisation, reached at the funkelab address its sister repository gives; no individual authors named). drosophila_neuropeptides: neuropeptide annotation of connectome cell types. *GitHub repository*, year not given on the page.
  - link: <https://github.com/funkelab/drosophila_neuropeptides>
  - kind: dataset
  - access: open (GitHub, CC-BY-4.0)
  - wanted for: The companion table (gt_np_data.csv): which neuropeptides which cell types express, with source, evidence and confidence, for the same connectomes including MaleCNS; CC-BY-4.0. Fills the column the transmitter table does not have. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]], plan phase 10.
  - priority: A
  - read: page; found with: WebSearch

- [ ] **Lacin 2019.** Lacin H, Chen HM, Long X, Singer RH, Lee T, Truman JW. Neurotransmitter identity is acquired in a lineage-restricted manner in the Drosophila CNS. *eLife*, 2019.
  - link: <https://doi.org/10.7554/eLife.43701>
  - kind: article
  - access: open (PMC6504232)
  - wanted for: A map of the transmitter used by each of the 34 hemilineages of the adult nerve cord, with the rule that all neurons of a hemilineage use the same one. An experimental check on predicted signs in the nerve cord, hemilineage by hemilineage. Bears on: [[limitations#^A3|A3]], [[limitations#^B5|B5]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Davis 2020.** Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. A genetic, genomic, and computational resource for exploring neural circuit function. *eLife*, 2020.
  - link: <https://doi.org/10.7554/eLife.50901>
  - kind: article
  - access: open (PMC7034979)
  - wanted for: Transcriptomes of identified cell types of the visual system, read against the connectome: transmitter of each type, cases of apparent co-release, and the receptors each type expresses, from which the sign of a connection is inferred. Bears on: [[limitations#^B5|B5]], [[limitations#^A3|A3]], [[limitations#^E1|E1]] to [[limitations#^E4|E4]].
  - data: http://www.opticlobe.com (the expression data, as named in the abstract; not opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Kondo 2020.** Kondo S, Takahashi T, Yamagata N, Imanishi Y, Katow H, Hiramatsu S, Lynn K, Abe A, Kumaraswamy A, Tanimoto H. Neurochemical Organization of the Drosophila Brain Visualized by Endogenously Tagged Neurotransmitter Receptors. *Cell reports*, 2020.
  - link: <https://doi.org/10.1016/j.celrep.2019.12.018>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Lines that report the expression of each neurotransmitter receptor gene, and tools to see where in a cell a receptor sits; shows [[dopamine]] receptors differ in subcellular location between cell types. The resource for receptor by cell type in the central brain. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Deng 2019.** Deng B, Li Q, Liu X, Cao Y, Li B, Qian Y, Xu R, Mao R, et al. (12 authors). Chemoconnectomics: Mapping Chemical Transmission in Drosophila. *Neuron*, 2019.
  - link: <https://doi.org/10.1016/j.neuron.2019.01.045>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: The 'chemoconnectome': a complete set of lines for every transmitter, modulator, neuropeptide and receptor gene of the fly, with expression patterns. A resource that says where each receptor is expressed. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Croset 2018.** Croset V, Treiber CD, Waddell S. Cellular diversity in the Drosophila midbrain revealed by single-cell transcriptomics. *eLife*, 2018.
  - link: <https://doi.org/10.7554/eLife.34550>
  - kind: dataset
  - access: open (PMC5927767)
  - wanted for: Single-cell transcriptomes of the fly midbrain: which transmitter each cluster makes, which neuropeptides are co-expressed with which fast transmitter or amine, and receptor subunit expression. Bears on: [[limitations#^B5|B5]], [[limitations#^B6|B6]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Allen 2020.** Allen AM, Neville MC, Birtles S, Croset V, Treiber CD, Waddell S, Goodwin SF. A single-cell transcriptomic atlas of the adult Drosophila ventral nerve cord. *eLife*, 2020.
  - link: <https://doi.org/10.7554/eLife.54074>
  - kind: dataset
  - access: open (PMC7173974)
  - wanted for: Single-cell transcriptomic atlas of the adult nerve cord (26,000 cells, more than 100 types, grouped by lineage). May give receptor and channel expression by hemilineage, to set against the nerve cord connectome; the abstract does not say so. Bears on: [[limitations#^B1|B1]], [[limitations#^B5|B5]], [[Q028 leg motor neurons|Q028]].
  - priority: B
  - read: abstract; found with: PubMed

### Slow modulation: dopamine, serotonin, octopamine, tyramine

- [ ] **Rosikon 2023.** Rosikon KD, Bone MC, Lawal HO. Regulation and modulation of biogenic amine neurotransmission in Drosophila and Caenorhabditis elegans. *Frontiers in physiology*, 2023.
  - link: <https://doi.org/10.3389/fphys.2023.970405>
  - kind: review
  - access: open (PMC9978017)
  - wanted for: Review of all the amine transmitters of the fly (and the nematode): synthesis, receptors, and what each modulates. A way into the receptor-by-receptor literature. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]], plan phase 10.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Palacios Castillo 2026.** Palacios Castillo LM, Fajner V, Yalbir E, Shahul S, Ruff B, Lee VJ, Koger A, Heller J, et al. (15 authors). Cellular and functional dissection of the octopaminergic and tyraminergic system in the Drosophila brain. *Current biology*, 2026.
  - link: <https://doi.org/10.1016/j.cub.2026.07.076>
  - kind: article
  - access: open (PMC13523668)
  - wanted for: A cell-type-resolved account of the [[octopamine]] and tyramine neurons of the brain, tied to the connectomes, with tests of what individual types do to visually guided behaviour and aggression. The map from the model's [[octopamine]] neurons to named types and effects. Bears on: [[limitations#^B6|B6]], [[limitations#^A3|A3]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Suver 2012.** Suver MP, Mamiya A, Dickinson MH. [[octopamine|Octopamine]] neurons mediate flight-induced modulation of visual processing in Drosophila. *Current biology*, 2012.
  - link: <https://doi.org/10.1016/j.cub.2012.10.034>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: [[octopamine|Octopamine]] neurons that project to the optic lobes become active in flight and are both necessary and sufficient for the increase in gain of visual interneurons during flight. A published effect a modulation mechanism must reproduce, with its controls. Bears on: [[limitations#^B6|B6]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Strother 2018.** Strother JA, Wu ST, Rogers EM, Eliason JLM, Wong AM, Nern A, Reiser MB. Behavioral state modulates the ON visual motion pathway of Drosophila. *Proceedings of the National Academy of Sciences of the United States of America*, 2018.
  - link: <https://doi.org/10.1073/pnas.1703090115>
  - kind: article
  - access: open (PMC5776785)
  - wanted for: Behavioural state changes the temporal tuning of the ON motion pathway: [[octopamine]] neurons give input to the medulla neuron Mi4 and raise its excitability, and are needed for sustained responses to fast motion in walking flies. Modulation of a named cell type with a direction of effect. Bears on: [[limitations#^B6|B6]], [[limitations#^D4|D4]], [[Q009 image motion response|Q009]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Pimentel 2016.** Pimentel D, Donlea JM, Talbot CB, Song SM, Thurston AJF, Miesenböck G. Operation of a homeostatic sleep switch. *Nature*, 2016.
  - link: <https://doi.org/10.1038/nature19055>
  - kind: article
  - access: open (PMC4998959)
  - wanted for: Sleep-promoting neurons of the fan-shaped body switch between an excitable and a silent state; [[dopamine]] switches them off by way of a potassium leak channel (Sandman) moved to the membrane, and Shaker sets their repetitive firing. A slow change of excitability in identified neurons with its mechanism, recorded. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]], [[limitations#^B1|B1]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Schützler 2019.** Schützler N, Girwert C, Hügli I, Mohana G, Roignant JY, Ryglewski S, Duch C. Tyramine action on motoneuron excitability and adaptable tyramine/[[octopamine]] ratios adjust Drosophila locomotion to nutritional state. *Proceedings of the National Academy of Sciences of the United States of America*, 2019.
  - link: <https://doi.org/10.1073/pnas.1813554116>
  - kind: article
  - access: open (PMC6397572)
  - wanted for: Tyramine released into the central nervous system lowers motor neuron excitability and their response to cholinergic input (through one receptor and a fall in L-type calcium current); [[octopamine]] does the opposite; feeding state sets the balance. In larvae, not adults, but the clearest account of the direction and mechanism of both amines on motor neurons. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]], [[limitations#^D1|D1]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Howard 2019.** Howard CE, Chen CL, Tabachnik T, Hormigo R, Ramdya P, Mann RS. Serotonergic Modulation of Walking in Drosophila. *Current biology*, 2019.
  - link: <https://doi.org/10.1016/j.cub.2019.10.042>
  - kind: article
  - access: open (PMC6935052)
  - wanted for: The serotonergic system (from memory, the [[serotonin]] neurons of the nerve cord) modulates [[walking speed]] in many contexts and the response to sudden changes, through receptors with different actions and expression. A slow modulator acting on the walking circuit itself. Bears on: [[limitations#^B6|B6]], [[limitations#^D1|D1]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Yang 2015.** Yang Z, Yu Y, Zhang V, Tian Y, Qi W, Wang L. [[octopamine|Octopamine]] mediates starvation-induced hyperactivity in adult Drosophila. *Proceedings of the National Academy of Sciences of the United States of America*, 2015.
  - link: <https://doi.org/10.1073/pnas.1417838112>
  - kind: article
  - access: open (PMC4413307)
  - wanted for: Starved flies walk more, the walking is directed at finding food and is suppressed by food cues, and [[octopamine]] and its neurons are necessary and sufficient for it (but not for the change in feeding). A measured internal cause of walking. Bears on: [[limitations#^D1|D1]], [[limitations#^D2|D2]], [[Q016 resting state|Q016]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Inagaki 2012.** Inagaki HK, Ben-Tabou de-Leon S, Wong AM, Jagadish S, Ishimoto H, Barnea G, Kitamoto T, Axel R, Anderson DJ. Visualizing neuromodulation in vivo: TANGO-mapping of [[dopamine]] signaling reveals appetite control of sugar sensing. *Cell*, 2012.
  - link: <https://doi.org/10.1016/j.cell.2011.12.022>
  - kind: article
  - access: open (PMC3295637)
  - wanted for: Hunger raises behavioural sensitivity to sugar at least in part through [[dopamine]] released onto the sweet taste neurons themselves, which increases their sugar-evoked calcium entry. Modulation at a sensory terminal; the abstract opens by saying behaviour cannot be predicted from a connectome for this reason. Bears on: [[limitations#^D2|D2]], [[limitations#^B6|B6]], E (taste), experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Marella 2012.** Marella S, Mann K, Scott K. Dopaminergic modulation of sucrose acceptance behavior in Drosophila. *Neuron*, 2012.
  - link: <https://doi.org/10.1016/j.neuron.2011.12.032>
  - kind: article
  - access: open (PMC3310174)
  - wanted for: [[dopamine|Dopamine]] neurons raise proboscis extension to sucrose and not to water or bitter; one [[dopamine]] neuron of the suboesophageal zone triggers proboscis extension and its activity changes with satiety. A single named modulatory neuron with a behavioural readout. Bears on: [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Bonanno 2024.** Bonanno SL, Sanfilippo P, Eamani A, Sampson MM, Kandagedon B, Li K, Burns GD, Makar ME, Zipursky SL, Krantz DE. Constitutive and Conditional Epitope Tagging of Endogenous G-Protein-Coupled Receptors in Drosophila. *The Journal of neuroscience*, 2024.
  - link: <https://doi.org/10.1523/JNEUROSCI.2377-23.2024>
  - kind: article
  - access: open (PMC11326870)
  - wanted for: Tagged endogenous [[serotonin]] and other modulator receptors: where they sit relative to [[serotonin]] release sites, consistent with both synaptic and volume transmission, and one receptor acting both postsynaptically and as an autoreceptor. Evidence on how far the synaptic graph can be trusted for a modulator. Bears on: [[limitations#^B6|B6]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: Consensus

### Slow modulation: neuropeptides, internal state, and what the connectome does not show

- [ ] **Nässel 2019.** Nässel DR, Zandawala M. Recent advances in neuropeptide signaling in Drosophila, from genes to physiology and behavior. *Progress in neurobiology*, 2019.
  - link: <https://doi.org/10.1016/j.pneurobio.2019.02.003>
  - kind: review
  - access: unknown (no PMC id)
  - wanted for: The comprehensive review of fly neuropeptides and peptide hormones: each peptide, its receptors, where it is made, and what it does to physiology and behaviour. The table to work from for sNPF, NPF, tachykinin, AstA, DH44, SIFamide, leucokinin and the insulin-like peptides. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]], plan phase 10.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Root 2011.** Root CM, Ko KI, Jafari A, Wang JW. Presynaptic facilitation by neuropeptide signaling mediates odor-driven food search. *Cell*, 2011.
  - link: <https://doi.org/10.1016/j.cell.2011.02.008>
  - kind: article
  - access: open (PMC3073827)
  - wanted for: Starvation raises the sNPF receptor in a class of olfactory receptor neurons, which facilitates their output synapse and is necessary for odour-driven food search; insulin suppresses the receptor's expression; the facilitation alone makes fed flies search as if starved. Receptor, direction of effect, site and behaviour in one study. Bears on: [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Ko 2015.** Ko KI, Root CM, Lindsay SA, Zaninovich OA, Shepherd AK, Wasserman SA, Kim SM, Wang JW. Starvation promotes concerted modulation of appetitive olfactory behavior via parallel neuromodulatory circuits. *eLife*, 2015.
  - link: <https://doi.org/10.7554/eLife.08298>
  - kind: article
  - access: open (PMC4531282)
  - wanted for: Starvation acts on two glomeruli at once: sNPF sensitises one wired for attraction and tachykinin suppresses one wired for aversion, both at the first synapse. Two peptides, two signs, named targets. Bears on: [[limitations#^D2|D2]], [[limitations#^B6|B6]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Inagaki 2014.** Inagaki HK, Panse KM, Anderson DJ. Independent, reciprocal neuromodulatory control of sweet and bitter taste sensitivity during starvation in Drosophila. *Neuron*, 2014.
  - link: <https://doi.org/10.1016/j.neuron.2014.09.032>
  - kind: article
  - access: open (PMC4365050)
  - wanted for: Starvation raises sweet sensitivity and lowers bitter sensitivity through separate modulatory cascades acting on the taste neurons, recruited at different levels of hunger (sweet first). May name the peptides and neurons of each cascade; the abstract read does not. Bears on: [[limitations#^D2|D2]], [[limitations#^B6|B6]], E (taste), experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Jourjine 2016.** Jourjine N, Mullaney BC, Mann K, Scott K. Coupled Sensing of Hunger and Thirst Signals Balances Sugar and Water Consumption. *Cell*, 2016.
  - link: <https://doi.org/10.1016/j.cell.2016.06.046>
  - kind: article
  - access: open (PMC4983267)
  - wanted for: Four neurons sense a hormone signal of nutrient level and the osmolality of the body; activating them promotes sugar intake and restricts water intake, silencing the reverse. An identified place where hunger and thirst enter the brain. Bears on: [[limitations#^D2|D2]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Held 2025.** Held M, Bisen RS, Zandawala M, Chockley AS, Balles IS, Hilpert S, Liessem S, Cascino-Milani F, Ache JM. Aminergic and peptidergic modulation of insulin-producing cells in Drosophila. *eLife*, 2025.
  - link: <https://doi.org/10.7554/eLife.99548>
  - kind: article
  - access: open (PMC11893105)
  - wanted for: For the insulin-producing cells: which modulator and transmitter receptors they express, their inputs in the connectome, and patch-clamp recordings while each modulatory population is activated, showing which excite and which inhibit, and that cells of the population differ. A template for a receptor-by-receptor table with measured signs. Bears on: [[limitations#^D2|D2]], [[limitations#^B5|B5]], [[limitations#^B6|B6]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Liessem 2023.** Liessem S, Held M, Bisen RS, Haberkern H, Lacin H, Bockemühl T, Ache JM. Behavioral state-dependent modulation of insulin-producing cells in Drosophila. *Current biology*, 2023.
  - link: <https://doi.org/10.1016/j.cub.2022.12.005>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Recordings in vivo: the insulin-producing cells are strongly inhibited during walking and flight and rebound afterwards, through neural pathways and not blood sugar, and change within the time of a behavioural transition. A state-dependent signal with firing rates and time course. Bears on: [[limitations#^D2|D2]], [[limitations#^D4|D4]], [[Q016 resting state|Q016]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **McKim 2026.** McKim TH, Gera J, Gayban AJ, Christie K, Shin J, Reinhard N, Manoli G, Hilpert S, et al. (12 authors). Synaptic connectome of a neurosecretory network in the Drosophila brain. *eLife*, 2026.
  - link: <https://doi.org/10.7554/eLife.102684>
  - kind: article
  - access: open (PMC13657632)
  - wanted for: The synaptic connectome of the brain's neurosecretory cells, with the paracrine links between them and their hormone pathways to the body inferred from single-cell expression of peptides and receptors. Shows how to add the non-synaptic edges to a connectome. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Shafer 2008.** Shafer OT, Kim DJ, Dunbar-Yaffe R, Nikolaev VO, Lohse MJ, Taghert PH. Widespread receptivity to neuropeptide PDF throughout the neuronal circadian clock network of Drosophila revealed by real-time cyclic AMP imaging. *Neuron*, 2008.
  - link: <https://doi.org/10.1016/j.neuron.2008.02.018>
  - kind: article
  - access: open (PMC2586874)
  - wanted for: Real-time imaging of cyclic AMP shows that most clock neurons respond directly to the neuropeptide PDF. May give the time course of a peptide's effect in a living brain. Bears on: [[limitations#^B6|B6]], [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Su 2012.** Su CY, Menuz K, Reisert J, Carlson JR. Non-synaptic inhibition between grouped neurons in an olfactory circuit. *Nature*, 2012.
  - link: <https://doi.org/10.1038/nature11712>
  - kind: article
  - access: open (PMC3518700)
  - wanted for: Receptor neurons housed in the same sensillum inhibit each other without synapses (ephaptic interaction), so that a transient response in one cuts a sustained response in its neighbour. A lateral inhibition at the periphery that no connectome contains. Bears on: [[limitations#^B6|B6]], E (olfaction), experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### Intrinsic activity: the resting brain, spontaneously active neurons, clock neurons

- [ ] **[[Li 2026]].** Qianzhu Li et al. Connectome-constrained modeling identifies neurons and synapses that sustain spontaneous activity in Drosophila. *bioRxiv*, 2026.
  - link: <https://doi.org/10.64898/2026.08.21.745055>
  - kind: preprint
  - access: open (bioRxiv; not peer reviewed)
  - wanted for: A whole-brain model constrained by the FlyWire connectome and fitted to calcium recordings of spontaneous activity in head-fixed flies; in it a sparse set of inhibitory hub neurons and their reciprocal synapses with excitatory partners is necessary and sufficient to sustain resting activity, and the fit recovers lognormal weights and short time constants in visual cells. Bears directly on what the resting state should be and on what restrains the runaway. Bears on: [[Q016 resting state|Q016]], [[Q014 cause of runaway|Q014]], [[limitations#^C1|C1]], [[limitations#^C4|C4]], [[limitations#^B7|B7]], [[limitations#^B8|B8]], model.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Schaffer 2023.** Schaffer ES, Mishra N, Whiteway MR, Li W, Vancura MB, Freedman J, Patel KB, Voleti V, et al. (12 authors). The spatial and temporal structure of neural activity across the fly brain. *Nature communications*, 2023.
  - link: <https://doi.org/10.1038/s41467-023-41261-2>
  - kind: article
  - access: open (PMC10495430)
  - wanted for: Fast volumetric imaging of activity across the brain of behaving flies: the spatial and temporal scales of activity, a global component tied to behaviour, and local clusters tied to cell types. May let one say how much of the brain is active, and on what timescales, in a behaving fly. Bears on: [[Q016 resting state|Q016]], [[limitations#^C4|C4]], [[limitations#^C6|C6]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **[[Brezovec 2024]].** Brezovec BE, Berger AB, Hao YA, Chen F, Druckmann S, Clandinin TR. Mapping the neural dynamics of locomotion across the Drosophila brain. *Current biology*, 2024.
  - link: <https://doi.org/10.1016/j.cub.2023.12.063>
  - kind: article
  - access: open (PMC13747254)
  - wanted for: Volumetric two-photon imaging of the whole brain during walking: where and when activity related to forward and turning movement appears. Recorded brain-wide activity of a walking fly to compare the model's with. Bears on: [[Q016 resting state|Q016]], [[limitations#^C4|C4]], [[limitations#^C6|C6]], [[limitations#^D1|D1]].
  - data: https://dandiarchive.org/dandiset/000727 (the recordings, NWB format, about 610 GB, CC-BY-4.0; seen in a search result, not opened)
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **[[Aimon 2023]].** Aimon S, Cheng KY, Gjorgjieva J, Grunwald Kadow IC. Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *eLife*, 2023.
  - link: <https://doi.org/10.7554/eLife.85202>
  - kind: article
  - access: open (PMC10168698)
  - wanted for: Whole-brain imaging during spontaneous and forced walking: walking changes activity across the brain in all major classes of neuron; activity in some regions precedes spontaneous but not forced walking. Separates what the brain does before it walks from what walking does to the brain. Bears on: [[Q016 resting state|Q016]], [[limitations#^D1|D1]], [[limitations#^C6|C6]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Sheeba 2008.** Sheeba V, Gu H, Sharma VK, O'Dowd DK, Holmes TC. Circadian- and light-dependent regulation of resting membrane potential and spontaneous action potential firing of Drosophila circadian pacemaker neurons. *Journal of neurophysiology*, 2008.
  - link: <https://doi.org/10.1152/jn.00930.2007>
  - kind: article
  - access: open (PMC2692874)
  - wanted for: Whole-cell recordings of the large ventrolateral clock neurons: spontaneous tonic and burst firing, a resting potential and firing rate that are higher in the subjective day than at night, and fast changes with light. Numbers for a spontaneously active cell type and for the daily change in excitability. Bears on: [[limitations#^B8|B8]], [[limitations#^D2|D2]], [[Q016 resting state|Q016]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Flourakis 2015.** Flourakis M, Kula-Eversole E, Hutchison AL, Han TH, Aranda K, Moose DL, White KP, Dinner AR, et al. (13 authors). A Conserved Bicycle Model for Circadian Clock Control of Membrane Excitability. *Cell*, 2015.
  - link: <https://doi.org/10.1016/j.cell.2015.07.036>
  - kind: article
  - access: open (PMC4537776)
  - wanted for: The mechanism of the daily rhythm in clock neuron excitability: a voltage-independent sodium conductance through the NA/NALCN channel depolarizes the neurons in the morning, and basal potassium currents peak in the evening to silence them; the same antiphase cycles drive mouse clock neurons. The currents to put in if time of day is to reach the brain. Bears on: [[limitations#^B8|B8]], [[limitations#^D2|D2]], [[limitations#^B1|B1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kazama 2009.** Kazama H, Wilson RI. Origins of correlated activity in an olfactory circuit. *Nature neuroscience*, 2009.
  - link: <https://doi.org/10.1038/nn.2376>
  - kind: article
  - access: open (PMC2751859)
  - wanted for: Paired recordings from projection neurons: spontaneous spikes are synchronised between cells of one glomerulus, and more so with odour, mainly because each receptor neuron diverges onto all of them. Implies that the ongoing activity of second-order neurons is inherited from the receptor neurons' own spontaneous spikes, which the model's encoders do not supply. Bears on: [[limitations#^B8|B8]], [[Q016 resting state|Q016]], [[limitations#^C4|C4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Babski 2024.** Babski H, Codianni M, Bhandawat V. Octopaminergic descending neurons in Drosophila: Connectivity, tonic activity and relation to locomotion. *Heliyon*, 2024.
  - link: <https://doi.org/10.1016/j.heliyon.2024.e29952>
  - kind: article
  - access: open (PMC11064449)
  - wanted for: [[octopamine|Octopamine]] neurons that descend to the nerve cord, by whole-cell recording in vivo set against the connectomes: their connectivity, tonic activity and relation to locomotion, cluster by cluster. Resting rates of identified modulatory descending neurons. Bears on: [[Q016 resting state|Q016]], [[limitations#^B8|B8]], [[limitations#^D1|D1]], [[limitations#^B6|B6]].
  - priority: B
  - read: abstract; found with: Consensus

### Intrinsic slow currents, spike-frequency adaptation, and sensory adaptation

- [ ] **Nagel 2011.** Nagel KI, Wilson RI. Biophysical mechanisms underlying olfactory receptor neuron dynamics. *Nature neuroscience*, 2011.
  - link: <https://doi.org/10.1038/nn.2725>
  - kind: article
  - access: open (PMC3030680)
  - wanted for: Separates transduction from spike generation in olfactory receptor neurons: spike generation acts as a fixed filter set by intrinsic conductances, and the odour- and receptor-specific dynamics, adaptation included, come from transduction. A two-stage receptor model with measured filters, usable as a stand-in for sensory adaptation. Bears on: [[limitations#^B10|B10]], [[limitations#^B9|B9]], E (olfaction), model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Nagel 2016.** Nagel KI, Wilson RI. Mechanisms Underlying Population Response Dynamics in Inhibitory Interneurons of the Drosophila Antennal Lobe. *The Journal of neuroscience*, 2016.
  - link: <https://doi.org/10.1523/JNEUROSCI.3887-15.2016>
  - kind: article
  - access: open (PMC4829653)
  - wanted for: In vivo response dynamics of a large population of inhibitory local neurons of the antennal lobe: some respond at odour onset, some at offset, some at both, and on different timescales, through network and intrinsic mechanisms that the study separates. Cell-intrinsic dynamics of the interneurons that the model treats as identical. Bears on: [[limitations#^B1|B1]], [[limitations#^B6|B6]], [[Q012 lln1 bc sign|Q012]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gorur-Shandilya 2017.** Gorur-Shandilya S, Demir M, Long J, Clark DA, Emonet T. Olfactory receptor neurons use gain control and complementary kinetics to encode intermittent odorant stimuli. *eLife*, 2017.
  - link: <https://doi.org/10.7554/eLife.27670>
  - kind: article
  - access: open (PMC5524537)
  - wanted for: Gain control in olfactory receptor neurons to the mean and variance of the stimulus, at transduction and at spiking, with kinetics that preserve the timing of odour encounters. Measured adaptation rules for one class of receptor. Bears on: [[limitations#^B10|B10]], E (olfaction).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Wilson 2013.** Wilson RI. Early olfactory processing in Drosophila: mechanisms and principles. *Annual review of neuroscience*, 2013.
  - link: <https://doi.org/10.1146/annurev-neuro-062111-150533>
  - kind: review
  - access: open (PMC3933953)
  - wanted for: Review of early olfactory processing with measured mechanisms at each stage (receptor adaptation, synaptic depression, lateral inhibition), and an argument that the principles carry to other senses. The nearest thing found to a general account of adaptation in fly receptors and first synapses. Bears on: [[limitations#^B10|B10]], [[limitations#^B6|B6]], [[Q012 lln1 bc sign|Q012]].
  - priority: B
  - read: abstract; found with: PubMed

### Plasticity outside the mushroom body, and homeostasis

- [ ] **Fisher 2019.** Fisher YE, Lu J, D'Alessandro I, Wilson RI. Sensorimotor experience remaps visual input to a heading-direction network. *Nature*, 2019.
  - link: <https://doi.org/10.1038/s41586-019-1772-4>
  - kind: article
  - access: open (PMC7753972)
  - wanted for: Whole-cell recordings in vivo from the heading ('compass') neurons: visual cues reach them as inhibition from ring neurons, each compass neuron being inhibited by particular cue positions, and experience remaps this by depressing the visually evoked inhibition. A measured associative plasticity in the central complex. Bears on: [[limitations#^B6|B6]], [[limitations#^D3|D3]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Das 2011.** Das S, Sadanandappa MK, Dervan A, Larkin A, Lee JA, Sudhakaran IP, Priya R, Heidari R, et al. (16 authors). Plasticity of local GABAergic interneurons drives olfactory habituation. *Proceedings of the National Academy of Sciences of the United States of America*, 2011.
  - link: <https://doi.org/10.1073/pnas.1106411108>
  - kind: article
  - access: open (PMC3169145)
  - wanted for: Exposure to an odour selectively reduces the response to that odour, in a short-term and a long-term form; both need cyclic AMP signalling in the multiglomerular GABAergic local neurons of the antennal lobe, and the habituation is attributed to glomerulus-selective potentiation of their inhibitory synapses. A plasticity outside the mushroom body with a behavioural test. Bears on: [[limitations#^B6|B6]], [[limitations#^D3|D3]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Engel 1996.** Engel JE, Wu CF. Altered habituation of an identified escape circuit in Drosophila memory mutants. *The Journal of neuroscience*, 1996.
  - link: <https://doi.org/10.1523/JNEUROSCI.16-10-03486.1996>
  - kind: article
  - access: open (PMC6579151)
  - wanted for: The Giant Fiber escape response habituates: responsiveness declines with stimulus frequency, recovers spontaneously and is restored by a novel stimulus, with the change located in the brain; learning mutants alter the rate. A quantified habituation of an identified pathway that a fixed-weight model cannot show. Bears on: [[limitations#^B6|B6]], [[limitations#^B10|B10]], [[Q018 giant fiber 130 hz|Q018]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ping 2011.** Ping Y, Tsunoda S. Inactivity-induced increase in nAChRs upregulates Shal K(+) channels to stabilize synaptic potentials. *Nature neuroscience*, 2011.
  - link: <https://doi.org/10.1038/nn.2969>
  - kind: article
  - access: open (PMC3888491)
  - wanted for: Blocking activity raises the number of nicotinic receptors and so the size of miniature synaptic currents; a matching rise in Shal potassium channels then holds synaptic potentials steady. A homeostatic rule in fly central neurons, with both of its steps. Bears on: [[limitations#^B6|B6]], [[limitations#^B7|B7]], [[limitations#^C1|C1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Apostolopoulou 2020.** Apostolopoulou AA, Lin AC. Mechanisms underlying homeostatic plasticity in the Drosophila mushroom body in vivo. *Proceedings of the National Academy of Sciences of the United States of America*, 2020.
  - link: <https://doi.org/10.1073/pnas.1921294117>
  - kind: article
  - access: open (PMC7368247)
  - wanted for: The mushroom body in vivo compensates for a lasting loss of inhibition (blocking APL) by changes in Kenyon cell excitation and in APL activation, differently by Kenyon cell type. Evidence that the excitation-inhibition balance the model lacks is actively held in the fly. Bears on: [[limitations#^B6|B6]], [[limitations#^B7|B7]], [[limitations#^C1|C1]], [[Q014 cause of runaway|Q014]].
  - priority: B
  - read: abstract; found with: PubMed

### The antennal lobe's local neurons (ticket Q012)

- [ ] **[[Seki 2010]].** Seki Y, Rybak J, Wicher D, Sachse S, Hansson BS. Physiological and morphological characterization of local interneurons in the Drosophila antennal lobe. *Journal of neurophysiology*, 2010.
  - link: <https://doi.org/10.1152/jn.00249.2010>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Four classes of antennal lobe local neuron characterised by whole-cell recording and morphology, each with its own firing pattern, spike adaptation and afterhyperpolarization; and the finding that the neurons labelled by the krasavietz line, earlier reported as cholinergic, were mostly GABAergic. Bears directly on whether an 'excitatory local neuron' should excite. Bears on: [[Q012 lln1 bc sign|Q012]], [[limitations#^C2|C2]], [[limitations#^B1|B1]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Yaksi 2010]].** Yaksi E, Wilson RI. Electrical coupling between olfactory glomeruli. *Neuron*, 2010.
  - link: <https://doi.org/10.1016/j.neuron.2010.08.041>
  - kind: article
  - access: open (PMC2954501)
  - wanted for: Paired recordings: the excitatory local neurons excite projection neurons through electrical synapses (the coupling passes both signs, survives a block of chemical transmission and is abolished by a gap-junction mutation), and they also drive inhibitory local neurons, so their net effect is excitation when input is weak and recruitment of inhibition when it is strong. The fly's answer to what restrains them. Bears on: [[Q012 lln1 bc sign|Q012]], [[limitations#^C2|C2]], [[limitations#^B6|B6]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Huang 2010.** Huang J, Zhang W, Qiao W, Hu A, Wang Z. Functional connectivity and selective odor responses of excitatory local interneurons in Drosophila antennal lobe. *Neuron*, 2010.
  - link: <https://doi.org/10.1016/j.neuron.2010.08.025>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: The companion study: krasavietz excitatory local neurons and projection neurons are reciprocally connected by dendrodendritic cholinergic synapses and gap junctions, the local neurons take monosynaptic input from receptor neurons, and connections to inhibitory local neurons were rare. With [[Yaksi 2010]], the physiology of what is, from memory, the population Shang et al. 2007 described. Bears on: [[Q012 lln1 bc sign|Q012]], [[limitations#^C2|C2]], [[limitations#^B6|B6]].
  - priority: A
  - read: abstract; found with: WebSearch

- [ ] **Chou 2010.** Chou YH, Spletter ML, Yaksi E, Leong JC, Wilson RI, Luo L. Diversity and wiring variability of olfactory local interneurons in the Drosophila antennal lobe. *Nature neuroscience*, 2010.
  - link: <https://doi.org/10.1038/nn.2489>
  - kind: article
  - access: open (PMC2847188)
  - wanted for: More than 1,500 single local neurons of the antennal lobe: their transmitter profiles, morphological classes and physiology, with large variation between brains. The classification to place [[lLN1_bc]] in, if the connectome's types can be matched to it. Bears on: [[Q012 lln1 bc sign|Q012]], [[limitations#^A1|A1]], [[limitations#^A3|A3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schlegel 2021.** Schlegel P, Bates AS, Stürner T, Jagannathan SR, Drummond N, Hsu J, Serratosa Capdevila L, Javier A, et al. (16 authors). Information flow, cell types and stereotypy in a full olfactory connectome. *eLife*, 2021.
  - link: <https://doi.org/10.7554/eLife.66018>
  - kind: article
  - access: open (PMC8298098)
  - wanted for: The olfactory system of the hemibrain connectome typed cell by cell, with a comparison across brains. Probably where the local neuron type names used in the connectomes (lLN1 and others) are defined and related to earlier classes; the abstract does not say so. Bears on: [[Q012 lln1 bc sign|Q012]], [[limitations#^A5|A5]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Barth-Maron 2023.** Barth-Maron A, D'Alessandro I, Wilson RI. Interactions between specialized gain control mechanisms in olfactory processing. *Current biology*, 2023.
  - link: <https://doi.org/10.1016/j.cub.2023.10.041>
  - kind: article
  - access: unknown (no PMC id)
  - wanted for: Several types of inhibitory local neuron with separate gain control functions: some do not spike, have compartmentalised calcium signals and act within a glomerulus; others are recruited by strong, widespread input and give global presynaptic inhibition; with a model and optogenetic tests. May identify the types by their connectome names. Bears on: [[Q012 lln1 bc sign|Q012]], [[limitations#^B2|B2]], [[limitations#^B7|B7]], model.
  - priority: A
  - read: abstract; found with: PubMed
### Not found

- **A compilation or database of measured electrical properties of fly neurons by cell type.** None was found. A web search returned NeuroElectro (mammalian neurons, by its description) and the FLYBRAIN Neuron Database (morphology). The numbers will have to be gathered paper by paper, starting from the first section above.
- **A survey of which fly cell types spike and which do not.** Not found. Individual cases only: Schenk 2023 and Barth-Maron 2023 (antennal lobe), Zheng 2006 (lamina), Groschner 2022 and Vieira 2026 (T4, T5), [[Pugliese 2026]] (nerve cord premotor neurons, stated in its text), Amin et al. 2020 (APL, already cited by the project). For the nerve cord, the classic recordings are from the locust (Burrows and Siegler 1978, *Journal of Physiology*; Siegler 1985, *Advances in Insect Physiology*: both returned by Consensus with abstracts, no DOI retrieved); no equivalent in the fly was found.
- **Time course of the glutamate-gated chloride current (GluClalpha) and of the Rdl [[GABA]] current at identified adult synapses.** No paper found whose abstract gives them. Liu 2013 and McCarthy 2011 may; Lee 2003 has Rdl kinetics in cultured embryonic neurons; Cully et al. 1996 (*Journal of Biological Chemistry*, doi:10.1074/jbc.271.33.20187, found with PubMed, abstract read) reports a rapidly desensitizing [[glutamate]] response of the cloned channel in oocytes.
- **[[glutamate|Glutamate]] as an excitor of identified adult central neurons, with electrophysiology.** Only Karuppudurai 2014 (kainate receptor at Dm8 to Tm5c) and Li 2016 (receptor properties outside the fly). Nothing found for NMDA receptors on identified central neurons. From memory: NMDA receptors are implicated in olfactory learning and in the sleep-control neurons of the fan-shaped body; not confirmed with the tools.
- **Conduction velocity of any adult axon other than the Giant Fiber, and the conduction time of an ordinary descending neuron from brain to nerve cord.** Not found. Kottmeier et al. 2020 (*Nature Communications*, doi:10.1038/s41467-020-18291-1) measures conduction speed in larval peripheral nerves.
- **A measured synaptic delay at a central chemical synapse of the adult fly.** No abstract found that states one. Kazama 2008, [[Yaksi 2010]] and Huang 2010 made paired or evoked recordings and may give latencies in the text.
- **A review of sensory adaptation across the fly's senses.** Not found; adaptation is treated sense by sense (olfaction here; the other senses are with other agents).
- **A systematic measurement of spike-frequency adaptation in fly central neurons.** Not found. [[Seki 2010]] reports the degree of spike adaptation for each class of local neuron.
- **Maps of dense-core vesicles or peptide release sites in the adult connectomes.** Not found with the tools.
- **Buhl et al. 2026, "Conserved circadian membrane rhythms arise from divergent cellular mechanisms in pacemaker neurons of mice and Drosophila", *Communications Biology*.** Returned by Consensus (first author and abstract only); neither PubMed nor a web search returned it, so it has no DOI here and is not listed.
- **Su et al. 2003, "Fast synaptic currents in Drosophila mushroom body Kenyon cells are mediated by alpha-bungarotoxin-sensitive nicotinic [[acetylcholine]] receptors and picrotoxin-sensitive [[GABA]] receptors", *Journal of Neuroscience*.** Returned by Consensus (first author only); my PubMed query did not return it, so no DOI.
- From memory, not searched for, and probably with the flight agent: the latency of the reflex from the halteres to a wing steering motor neuron (Fayyazuddin and Dickinson, 1990s, in the blowfly).

### Notes for the reviewer

- **[[Q012 lln1 bc sign|Q012]] looks largely answerable from three abstracts.** [[Seki 2010]]: the local neurons labelled by the krasavietz line, "previously reported as cholinergic LNs, were mostly GABAergic". [[Yaksi 2010]] and Huang 2010: the excitatory local neurons (krasavietz-labelled in Huang 2010; from memory, the population Shang et al. 2007 described with the same line) excite projection neurons through electrical synapses (Huang 2010 adds dendrodendritic cholinergic synapses), and by [[Yaksi 2010]] they also drive inhibitory local neurons, so that with strong input their net effect is to recruit inhibition. The three do not fully agree on what the krasavietz line labels, which is itself worth a paragraph in the ticket. So even if [[lLN1_bc]] is cholinergic, the fly's lateral excitation runs largely through gap junctions that the connectome does not contain ([[limitations#^B6|B6]]), and what restrains it is the inhibition it recruits plus presynaptic inhibition (Olsen 2008). Separately, Schenk 2023 and Barth-Maron 2023 report local neurons that do not spike and act only locally; if [[lLN1_bc]] is one of these, its 323 Hz is a product of [[limitations#^B2|B2]] and [[limitations#^B3|B3]] and not of its sign. From memory, not checked: the `lLN1` types of the hemibrain are the "patchy" local neurons, which is the morphology Schenk 2023 describes for its non-spiking cells. Schlegel 2021 and Barth-Maron 2023 are where to check this. Liu 2013 adds that a third of the lobe's local neurons are glutamatergic and inhibitory, so a local neuron type's transmitter prediction has three live possibilities, not two.
- **Plan phase 10's survey of experimentally identified transmitters, and of neuropeptides, already exists as data.** `flyconnectome/drosophila_neurotransmitters` (`gt_data.csv`: per cell type and study, the method, a confidence score, ten transmitters, cross-matched to the connectomes including MaleCNS; CC-BY-4.0) and its companion for neuropeptides (`gt_np_data.csv`). The first thing to do is to join the first table to the 3,177 neurons with no usable prediction and to the 541 amine neurons.
- **"[[glutamate|Glutamate]] excites some targets" ([[limitations#^B5|B5]], "from memory" in [[limitations|limitations.md]]) has thin support in the adult central nervous system as far as abstracts go.** The measured cases found are inhibitory through GluClalpha: antennal lobe (Liu 2013), ON pathway (Molina-Obando 2019), T4 (Groschner 2022), clock neurons (McCarthy 2011), nerve cord (Fan et al. 2025, *Neuroscience Bulletin*, doi:10.1007/s12264-025-01397-1, abstract read). The one excitatory case found is Dm8 to Tm5c through a kainate receptor (Karuppudurai 2014). A sign policy from the survey would be "[[glutamate]] inhibits, with a short list of named exceptions", and the list has to be built from receptor expression (Davis 2020, Kondo 2020, Deng 2019), not assumed.
- **Two published models have already replaced identical spiking units with per-type graded ones**, and say why: [[Lappalainen 2024]] (the single-neuron and synapse parameters of 64 cell types fitted by training; from memory, a time constant and resting potential per type, with graded units) and [[Pugliese 2026]] (a rate model of the nerve cord, because many of its neurons do not spike). The preprint [[Li 2026]] fits a whole-brain model to recorded spontaneous activity and names inhibitory hub neurons as what sustains the resting state: read it for [[Q016 resting state|Q016]] and [[Q014 cause of runaway|Q014]] before designing a resting state by hand.
- **[[Q030 the tick|Q030]]: what the abstracts give.** [[Karashchuk 2025]] treats the leg loop's sensory and motor delays as parameters and finds walking robust up to a summed delay of about 45 ms (from a figure caption returned by a web search, not from the abstract). Kadas 2019 has the only measured conduction velocity found (Giant Fiber). Augustin 2019 models the Giant Fiber pathway's latency; Tanouye 1980 is probably the source of the millisecond latencies quoted from memory in the ticket (no abstract to confirm it). Behnia 2014 gives relative delays between medulla neurons. Nothing found for ordinary descending axons, so a per-path conduction delay will be an estimate from axon length and one measured velocity, and should be labelled so.
- **Much of the classic synaptic physiology is not from adult flies.** Lee 2003 (Rdl currents) is from cultured embryonic neurons; Schützler 2019 (tyramine and [[octopamine]] on motor neurons) is from larvae; the homeostasis literature is mostly the larval neuromuscular junction. Adult, in situ: Gu 2006, Kazama 2008, Nagel 2015, [[Liu 2022]]. Any constant taken from the first group should carry that caveat.
- **The time course of modulators was not found as a tabulated quantity.** What exists is per experiment: seconds for the flight boost and for the insulin cells' inhibition and rebound (Suver 2012, Liessem 2023), tens of seconds for presynaptic adaptation (Martelli 2019), hours for starvation effects that work through receptor expression (Root 2011), a day for clock neurons (Sheeba 2008, Flourakis 2015). Release and clearance kinetics would come from the sensor papers and the voltammetry review listed under "left off" below (Sun 2018, Wan 2021, Shin 2018).
- **How the searching was done.** The PubMed connector was rate limited for most of the session (other agents share it), so after the first calls the same PubMed records were retrieved from NCBI's E-utilities with a small script (esearch, esummary, efetch: PMIDs, authors, journal, year, DOI, PMC id and abstract). Every entry marked "found with: PubMed" or "Consensus" has its authors, year, journal and DOI from those PubMed records. Consensus (eight calls) gave first authors and abstracts only. `read: abstract` means the abstract was retrieved; for most I read the opening and the closing two thirds, not every sentence of the middle.
- **Left off the list to keep it to what earns a download, but found and verified (PubMed record seen, title read; abstract read for most).** Promote any that a section turns out to need:
  - electrical properties and single-cell models: Wilson 2004, Transformation of olfactory representations in the Drosophila antennal lobe (doi:10.1126/science.1090782); Gruntman 2018, Simple integration of fast excitation and offset, delayed inhibition computes directional selectivity in Drosophila (doi:10.1038/s41593-017-0046-4); Günay 2015, Distal spike initiation zone location estimation by morphological simulation of ionic current filtering demonstrated in a novel model of an identified Drosophila motoneuron (doi:10.1371/journal.pcbi.1004189); Berger 2015, Modeling the Influence of Ion Channels on Neuron Dynamics in Drosophila (doi:10.3389/fncom.2015.00139); Cuntz 2013, Preserving neural function under extreme scaling (doi:10.1371/journal.pone.0071540); Azevedo 2017, Active Mechanisms of Vibration Encoding and Frequency Filtering in Central Mechanosensory Neurons (doi:10.1016/j.neuron.2017.09.004); Turner-Evans 2017, Angular velocity integration in a fly heading circuit (doi:10.7554/eLife.23496); Ishida 2026, Neuronal calcium spikes enable vector inversion in the Drosophila brain (doi:10.1016/j.cell.2025.11.040); Herrera-Valdez 2013, Relating ion channel expression, bifurcation structure, and diverse firing patterns in a model of an identified motor neuron (doi:10.1007/s10827-012-0416-6); Ryglewski 2009, Shaker and Shal mediate transient calcium-independent potassium current in a Drosophila flight motoneuron (doi:10.1152/jn.00693.2009).
  - graded neurons and synapses: Joesch 2008, Response properties of motion-sensitive visual interneurons in the lobula plate of Drosophila melanogaster (doi:10.1016/j.cub.2008.02.022); Yang 2016, Subcellular Imaging of Voltage and Calcium Signals Reveals Neural Processing In Vivo (doi:10.1016/j.cell.2016.05.031); Jeanne 2015, Convergence, Divergence, and Reconvergence in a Feedforward Network Improves Neural Speed and Accuracy (doi:10.1016/j.neuron.2015.10.018); Barnes 2022, Synaptic counts approximate synaptic contact area in Drosophila (doi:10.1371/journal.pone.0266064); Lee 1999, Fast excitatory synaptic transmission mediated by nicotinic [[acetylcholine]] receptors in Drosophila neurons (doi:10.1523/JNEUROSCI.19-13-05311.1999); Pooryasin 2021, Unc13A and Unc13B contribute to the decoding of distinct sensory information in Drosophila (doi:10.1038/s41467-021-22180-6); Mu 2014, Responses of Drosophila giant descending neurons to visual and mechanical stimuli (doi:10.1242/jeb.099135); Kottmeier 2020, Wrapping glia regulates neuronal signaling speed and precision in the peripheral nervous system of Drosophila (doi:10.1038/s41467-020-18291-1).
  - sign, receptors, expression: Mauss 2015, Neural Circuit to Integrate Opposing Motions in the Visual Field (doi:10.1016/j.cell.2015.06.035); Cully 1996, Identification of a Drosophila melanogaster glutamate-gated chloride channel sensitive to the antiparasitic agent avermectin (doi:10.1074/jbc.271.33.20187); Fendl 2020, Conditional protein tagging methods reveal highly specific subcellular distribution of ion channels in motion-sensing neurons (doi:10.7554/eLife.62953); Sanfilippo 2024, Mapping of multiple neurotransmitter receptor subtypes and distinct protein complexes to the connectome (doi:10.1016/j.neuron.2023.12.014); Meissner 2019, Mapping Neurotransmitter Identity in the Whole-Mount Drosophila Brain Using Multiplex High-Throughput Fluorescence in Situ Hybridization (doi:10.1534/genetics.118.301749); Bielopolski 2019, Inhibitory muscarinic [[acetylcholine]] receptors enhance aversive olfactory learning in adult Drosophila (doi:10.7554/eLife.48264); Ren 2015, The A- and B-type muscarinic [[acetylcholine]] receptors from Drosophila melanogaster couple to different second messenger pathways (doi:10.1016/j.bbrc.2015.04.141); Root 2008, A presynaptic gain control mechanism fine-tunes olfactory behavior (doi:10.1016/j.neuron.2008.07.003); Enell 2007, gamma-Aminobutyric acid ([[GABA]]) signaling components in Drosophila: immunocytochemical localization of [[GABA]](B) receptors in relation to the [[GABA]](A) receptor subunit RDL and a vesicular [[GABA]] transporter (doi:10.1002/cne.21472); Samara 2025, Columnar cholinergic neurotransmission onto T5 cells of Drosophila (doi:10.1016/j.cub.2025.02.004); Sitaula 2026, Motor neurons integrate cholinergic inputs through spatial organization of diverse nicotinic receptors (doi:10.1093/pnasnexus/pgag173); Sherer 2020, [[octopamine|Octopamine]] neuron dependent aggression requires dVGLUT from dual-transmitting neurons (doi:10.1371/journal.pgen.1008609); Davie 2018, A Single-Cell Transcriptome Atlas of the Aging Drosophila Brain (doi:10.1016/j.cell.2018.05.057); Li 2022, Fly Cell Atlas: A single-nucleus transcriptomic atlas of the adult fruit fly (doi:10.1126/science.abk2432).
  - amines: Karam 2020, Come Fly with Me: An overview of [[dopamine]] receptors in Drosophila melanogaster (doi:10.1111/bcpt.13277); McKinney 2020, Characterization of Drosophila [[octopamine]] receptor neuronal expression using MiMIC-converted Gal4 lines (doi:10.1002/cne.24883); Sizemore 2016, Serotonergic Modulation Differentially Targets Distinct Network Elements within the Antennal Lobe of Drosophila melanogaster (doi:10.1038/srep37119); Tuthill 2014, Wide-field feedback neurons dynamically tune early visual processing (doi:10.1016/j.neuron.2014.04.023); Maimon 2010, Active flight increases the gain of visual motion processing in Drosophila (doi:10.1038/nn.2492); Zhang 2016, Functional integration of a serotonergic neuron in the Drosophila antennal lobe (doi:10.7554/eLife.16836); Sampson 2020, Serotonergic modulation of visual neurons in Drosophila melanogaster (doi:10.1371/journal.pgen.1009003); Pooryasin 2015, Identified Serotonin-Releasing Neurons Induce Behavioral Quiescence and Suppress Mating in Drosophila (doi:10.1523/JNEUROSCI.1638-15.2015); Lebestky 2009, Two different forms of arousal in Drosophila are oppositely regulated by the [[dopamine]] D1 receptor ortholog DopR via distinct neural circuits (doi:10.1016/j.neuron.2009.09.031); Yu 2016, Regulation of starvation-induced hyperactivity by insulin and glucagon signaling in adult Drosophila (doi:10.7554/eLife.15693); Sun 2018, A Genetically Encoded Fluorescent Sensor Enables Rapid and Specific Detection of [[dopamine|Dopamine]] in Flies, Fish, and Mice (doi:10.1016/j.cell.2018.06.042); Wan 2021, A genetically encoded sensor for measuring [[serotonin]] dynamics (doi:10.1038/s41593-021-00823-7); Shin 2018, Drosophila as a Model System for Neurotransmitter Measurements (doi:10.1021/acschemneuro.7b00456).
  - neuropeptides and state: Nässel 2022, Endocrine cybernetics: neuropeptides as molecular switches in behavioural decisions (doi:10.1098/rsob.220174); Nässel 2025, What Drosophila can tell us about state-dependent peptidergic signaling in insects (doi:10.1016/j.ibmb.2025.104275); Kim 2017, Neuromodulation of Innate Behaviors in Drosophila (doi:10.1146/annurev-neuro-072116-031558); Chung 2017, Drosophila Neuropeptide F Signaling Independently Regulates Feeding and Sleep-Wake Behavior (doi:10.1016/j.celrep.2017.05.085); Martelli 2017, SIFamide Translates Hunger Signals into Appetitive and Feeding Behavior in Drosophila (doi:10.1016/j.celrep.2017.06.043); Hergarden 2012, Allatostatin-A neurons inhibit feeding behavior in adult Drosophila (doi:10.1073/pnas.1200778109); Chen 2016, Allatostatin A Signalling in Drosophila Regulates Feeding and Sleep and Is Modulated by PDF (doi:10.1371/journal.pgen.1006346); Zandawala 2018, Modulation of Drosophila post-feeding physiology and behavior by the neuropeptide leucokinin (doi:10.1371/journal.pgen.1007767); Dus 2015, Nutrient Sensor in the Brain Directs the Action of the Brain-Gut Axis in Drosophila (doi:10.1016/j.neuron.2015.05.032); Asahina 2014, Tachykinin-expressing neurons control male-specific aggressive arousal in Drosophila (doi:10.1016/j.cell.2013.11.045); Wohl 2023, Drosophila Tachykininergic Neurons Modulate the Activity of Two Groups of Receptor-Expressing Neurons to Regulate Aggressive Tone (doi:10.1523/JNEUROSCI.1734-22.2023); Reinhard 2024, Synaptic connectome of the Drosophila circadian clock (doi:10.1038/s41467-024-54694-0); Wolff 2025, Cell type-specific driver lines targeting the Drosophila central complex and their use to investigate neuropeptide expression and sleep regulation (doi:10.7554/eLife.104764).
  - intrinsic activity and the resting brain: Cao 2008, Circadian control of membrane excitability in Drosophila melanogaster lateral ventral clock neurons (doi:10.1523/JNEUROSCI.1503-08.2008); Smith 2019, Shaw and Shal voltage-gated potassium channels mediate circadian changes in Drosophila clock neuron excitability (doi:10.1113/JP278826); Fernandez-Chiappe 2021, High-Frequency Neuronal Bursting is Essential for Circadian and Sleep Behaviors in Drosophila (doi:10.1523/JNEUROSCI.2322-20.2020); Mann 2017, Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila (doi:10.1016/j.cub.2017.06.076); [[Turner 2021]], The connectome predicts resting-state functional connectivity across the Drosophila brain (doi:10.1016/j.cub.2021.03.004); Aimon 2019, Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior (doi:10.1371/journal.pbio.2006732); Marquis 2022, Locomotor and olfactory responses in [[dopamine]] neurons of the Drosophila superior-lateral brain (doi:10.1016/j.cub.2022.11.008); Aymanns 2022, Descending neuron population dynamics during odor-evoked and spontaneous limb-dependent behaviors (doi:10.7554/eLife.81527); Ichinose 2017, Behavioral Modulation by Spontaneous Activity of [[dopamine|Dopamine]] Neurons (doi:10.3389/fnsys.2017.00088); Gu 2009, Cav2-type calcium channels encoded by cac regulate AP-independent neurotransmitter release at cholinergic synapses in adult Drosophila brain (doi:10.1152/jn.91103.2008).
  - adaptation, plasticity, homeostasis: Clemens 2018, Fast intensity adaptation enhances the encoding of sound in Drosophila (doi:10.1038/s41467-017-02453-9); Cafaro 2016, Multiple sites of adaptation lead to contrast encoding in the Drosophila olfactory system (doi:10.14814/phy2.12762); Megwa 2023, Temporal dynamics of Na/K pump mediated memory traces: insights from conductance-based models of Drosophila neurons (doi:10.3389/fnins.2023.1154549); Kim 2019, Generation of stable heading representations in diverse visual scenes (doi:10.1038/s41586-019-1767-1); Fisher 2022, [[dopamine|Dopamine]] promotes head direction plasticity during orienting movements (doi:10.1038/s41586-022-05485-4); Sachse 2007, Activity-dependent plasticity in an olfactory circuit (doi:10.1016/j.neuron.2007.10.035); Ramaswami 2014, Network plasticity in adaptive filtering and behavioral habituation (doi:10.1016/j.neuron.2014.04.035); Tabuchi 2018, Clock-Generated Temporal Codes Determine Synaptic Plasticity to Control Sleep (doi:10.1016/j.cell.2018.09.016); Giachello 2017, Regulation of motoneuron excitability and the setting of homeostatic limits (doi:10.1016/j.conb.2016.09.014); Bushey 2011, Sleep and synaptic homeostasis: structural evidence in Drosophila (doi:10.1126/science.1202839); Greenin-Whitehead 2025, Ectopic sodium channel expression decreases excitability of Drosophila Kenyon cells (doi:10.1113/JP288790).
