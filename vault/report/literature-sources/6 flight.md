> Search notes of 2026-11-16, kept as they were written. A search agent found each source with PubMed, Consensus, a web search or alphaXiv and read no more of it than its entry says (`read:`). Nothing here has been reviewed. What an entry says a source "has" rests on its abstract; treat it as a lead. The list to fetch from is `vault/source/index.md`, where each source appears once; a key there can differ by a letter from the key here, and the DOI is what matches them. See `README.md` in this folder.

### 1. The wing motor system: power muscles, steering muscles, the hinge, and the nerve cord circuits

- [ ] **Gordon 2006.** Gordon S, Dickinson MH. Role of calcium in the regulation of mechanical power in insect flight. *Proceedings of the National Academy of Sciences of the United States of America* 103:4311-5, 2006. PMID 16537527.
  - link: https://doi.org/10.1073/pnas.0510109103
  - kind: article
  - access: open (PMC1449689)
  - wanted for: Recordings from identified power muscle fibres in tethered flying flies: the abstract says mechanical power rises and falls with the firing frequency of all the fibres together (not by recruiting units), that muscle calcium rises in proportion to firing rate, and that the motor neurons fire much more slowly than the wings beat. This is the measured relation a `wing_amplitude` or wing power read-out would stand on; the rates themselves are not in the abstract. Bears on: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], [[limitations#^C5|C5]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Iyengar 2014]].** Iyengar A, Wu CF. Flight and seizure motor patterns in Drosophila mutants: simultaneous acoustic and electrophysiological recordings of wing beats and flight muscle activity. *Journal of neurogenetics* 28:316-28, 2014. PMID 25159538.
  - link: https://doi.org/10.3109/01677063.2014.957827
  - kind: article
  - access: open (PMC5555410)
  - wanted for: Gives the numbers the ticket has only from memory: in tethered flight the dorsal longitudinal muscle fires at about 5 Hz while the wings beat at about 200 Hz (abstract). Also flight started by an air puff, and ion channel mutants in which firing rate and wingbeat frequency change separately. Against the model's 37 to 190 Hz in DLMn. Bears on: [[Q024 wing power|Q024]], [[limitations#^C5|C5]], finding 13.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Hürkey 2023.** Hürkey S, Niemeyer N, Schleimer JH, Ryglewski S, Schreiber S, Duch C. Gap junctions desynchronize a neural circuit to stabilize insect flight. *Nature* 618:118-125, 2023. PMID 37225999.
  - link: https://doi.org/10.1038/s41586-023-06099-0
  - kind: article
  - access: open (PMC10232364)
  - wanted for: The five motor neurons of the wing depressor muscle form a pattern generator coupled by weak electrical synapses that turns unpatterned premotor input into a fixed firing sequence splayed out in time, keeping wingbeat power steady; the abstract warns that this needs electrical synapses, which a chemical connectome does not hold. A fitted model with code. Bears on: [[Q024 wing power|Q024]], [[limitations#^C5|C5]], model (what the graph lacks at the power motor neurons).
  - data: code https://doi.org/10.5281/zenodo.7740678 (five-motoneuron model, recorded spike trains; CC BY-NC 4.0, page opened); other figure data https://doi.org/10.5281/zenodo.7737730 (not opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ikeda 1988.** Ikeda K, Koenig JH. Morphological identification of the motor neurons innervating the dorsal longitudinal flight muscle of Drosophila melanogaster. *The Journal of comparative neurology* 273:436-44, 1988. PMID 3145293.
  - link: https://doi.org/10.1002/cne.902730312
  - kind: article
  - access: unknown
  - wanted for: Anatomy that maps motor neuron to muscle fibre: six DLM fibres, five motor neurons (MN1 to MN4 one fibre each, MN5 fibres 5 and 6), with soma positions, MN5 contralateral. Needed to check the `DLMn` typing in the graph. Bears on: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Trimarchi 1994.** Trimarchi JR, Schneiderman AM. The motor neurons innervating the direct flight muscles of Drosophila melanogaster are morphologically specialized. *The Journal of comparative neurology* 340:427-43, 1994. PMID 8188860.
  - link: https://doi.org/10.1002/cne.903400311
  - kind: article
  - access: unknown
  - wanted for: The motor neurons of six direct (steering) flight muscles by backfill: soma clusters, dendrite types, and a correlation of morphology with the muscle's activity in flight and song. For matching steering motor neurons in the connectome to muscles. Bears on: [[limitations#^F8|F8]], body.
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Lindsay 2017.** Lindsay T, Sustar A, Dickinson M. The Function and Organization of the Motor System Controlling Flight Maneuvers in Flies. *Current biology : CB* 27:345-358, 2017. PMID 28132816.
  - link: https://doi.org/10.1016/j.cub.2016.12.018
  - kind: article
  - access: unknown
  - wanted for: Calcium imaging of the complete set of wing steering muscles in flying flies under a broad panel of visual motion: each sclerite has large phasic muscles for big changes and small tonic muscles for fine continuous ones, and a model of how the array sets wing motion. The table of which muscle answers which stimulus is what a steering read-out needs. Bears on: [[limitations#^F4|F4]], [[limitations#^F8|F8]], [[Q013 flight turn neurons|Q013]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Melis 2024.** Melis JM, Siwanowicz I, Dickinson MH. Machine learning reveals the control mechanics of an insect wing hinge. *Nature* 628:795-803, 2024. PMID 38632396.
  - link: https://doi.org/10.1038/s41586-024-07293-4
  - kind: article
  - access: unknown
  - wanted for: Steering muscle activity imaged together with 3D wing motion; a network that predicts wing motion from muscle activity, a model of each sclerite's role, forces measured on a robotic wing, and a physics-based flight simulation built on the hinge model. This is the published path from steering muscle activity to wing kinematics to force for a simulated body. Bears on: [[limitations#^F7|F7]], [[limitations#^F8|F8]], [[limitations#^G2|G2]], body.
  - data: data https://doi.org/10.22002/aypcy-ck464 (CaltechDATA, CC0, 5.6 GB: muscle and wing time series, FlyNet training data, robotic fly forces; page opened); code https://github.com/FlyRanch/mscode-melis-siwanowicz-dickinson (MIT; wing-hinge-cnn, mpc-simulations, robofly, flynet; page opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Heide 1996.** Heide G, Götz KG. Optomotor control of course and altitude in Drosophila melanogaster is correlated with distinct activities of at least three pairs of flight steering muscles. *The Journal of experimental biology* 199:1711-26, 1996. PMID 8708578.
  - link: https://doi.org/10.1242/jeb.199.8.1711
  - kind: article
  - access: unknown
  - wanted for: In fixed flight, the optomotor responses of three pairs of steering muscles (b1, b2, [[limitations#^I1|I1]]) in Drosophila, each with its own preferred direction of pattern motion; said to explain most wingbeat amplitude responses. An experiment that can be encoded muscle by muscle. Bears on: [[limitations#^F8|F8]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lehmann 1996.** Lehmann FO, Götz KG. Activation phase ensures kinematic efficacy in flight-steering muscles of Drosophila melanogaster. *Journal of comparative physiology. A, Sensory, neural, and behavioral physiology* 179:311-22, 1996. PMID 8785006.
  - link: https://doi.org/10.1007/BF00194985
  - kind: article
  - access: unknown
  - wanted for: For the second basalar muscle in Drosophila: spikes go with larger ipsilateral wingbeat amplitude and force, bursts run at about 100 Hz (one spike per two wingbeats), spikes fall in a narrow phase band, and a nerve-to-muscle delay of 1 ms is assumed. Rates and a delay for a phasic steering muscle. Bears on: [[Q030 the tick|Q030]], [[limitations#^F8|F8]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Whitehead 2022.** Whitehead SC, Leone S, Lindsay T, Meiselman MR, Cowan NJ, Dickinson MH, Yapici N, Stern DL, et al. Neuromuscular embodiment of feedback control elements in Drosophila flight. *Science advances* 8:eabo7461, 2022. PMID 36516241.
  - link: https://doi.org/10.1126/sciadv.abo7461
  - kind: article
  - access: open (PMC9750141)
  - wanted for: Manipulating the b1 and b2 motor units in free flight: b1 sets the integral (angle) term and b2 the proportional (angular velocity) term of the pitch stabilisation reflex, and only for pitch. A silence-and-measure experiment with a stated outcome. Bears on: [[limitations#^G2|G2]], [[limitations#^F8|F8]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Deora 2015.** Deora T, Singh AK, Sane SP. Biomechanical basis of wing and haltere coordination in flies. *Proceedings of the National Academy of Sciences of the United States of America* 112:1481-6, 2015. PMID 25605915.
  - link: https://doi.org/10.1073/pnas.1412279112
  - kind: article
  - access: open (PMC4321282)
  - wanted for: Mechanics of the thorax: the wing hinge has a clutch that engages or disengages each wing from the thorax, with a gearbox, giving independent control of each wing. What a body model needs before wing power can be turned into wing motion (wings beating or not). Bears on: [[limitations#^F7|F7]], body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Bergou 2010.** Bergou AJ, Ristroph L, Guckenheimer J, Cohen I, Wang ZJ. Fruit flies modulate passive wing pitching to generate in-flight turns. *Physical review letters* 104:148101, 2010. PMID 20481964.
  - link: https://doi.org/10.1103/PhysRevLett.104.148101
  - kind: article
  - access: unknown
  - wanted for: From free-flight kinematics: the wing hinge acts as a torsional spring that passively resists wing pitching, and a turn is made by shifting the spring's rest angle asymmetrically. A small mechanical model of the hinge that a quasi-steady simulation can use. Bears on: body, [[limitations#^G2|G2]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **[[Cheong 2026]].** Cheong HSJ, Eichler K, Stürner T, Asinof SK, Champion AS, Marin EC, Oram TB, Sumathipala M, et al. Organization of circuits linking descending input to motor output in the Drosophila Male Adult Nerve Cord connectome. *eLife* 13, 2026. PMID 42474298.
  - link: https://doi.org/10.7554/eLife.96084
  - kind: article
  - access: open (PMC13384506, eLife)
  - wanted for: The descending-to-motor organisation of the male nerve cord connectome (MANC): all descending and motor neurons curated and matched to light microscopy, direct DN to MN connections found to be rare, and communities for flight steering, power generation and coordinated wing and leg action. The map from the named descending neurons to wing and leg motor neurons that the harness needs. Bears on: [[Q024 wing power|Q024]], [[Q013 flight turn neurons|Q013]], [[Q008 escape direction|Q008]], [[limitations#^F4|F4]] to [[limitations#^F8|F8]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Lesser 2024.** Lesser E, Azevedo AW, Phelps JS, Elabbady L, Cook A, Syed DS, Mark B, Kuroda S, et al. Synaptic architecture of leg and wing premotor control networks in Drosophila. *Nature* 631:369-377, 2024. PMID 38926579.
  - link: https://doi.org/10.1038/s41586-024-07600-z
  - kind: article
  - access: open (PMC11356479)
  - wanted for: Premotor networks of leg and wing motor neurons in the female nerve cord connectome: modules that link motor neurons of muscles with related function; wing steering modules have a different synaptic architecture that may allow flexible recruitment. Bears on: [[limitations#^F8|F8]], [[Q024 wing power|Q024]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **[[Azevedo 2024]].** Azevedo A, Lesser E, Phelps JS, Mark B, Elabbady L, Kuroda S, Sustar A, Moussa A, et al. Connectomic reconstruction of a female Drosophila ventral nerve cord. *Nature* 631:360-368, 2024. PMID 38926570.
  - link: https://doi.org/10.1038/s41586-024-07389-x
  - kind: article
  - access: open (PMC11348827)
  - wanted for: The female nerve cord connectome with an atlas that maps motor neurons to the muscles they innervate, and the circuits that coordinate leg and wing movements during take-off. The neuron-to-muscle map for wings and legs, and a wiring account of take-off. Bears on: [[limitations#^F7|F7]], [[limitations#^F8|F8]], [[Q028 leg motor neurons|Q028]], finding 29.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **O'Sullivan 2018.** O'Sullivan A, Lindsay T, Prudnikova A, Erdi B, Dickinson M, von Philipsborn AC. Multifunctional Wing Motor Control of Song and Flight. *Current biology : CB* 28:2705-2717.e4, 2018. PMID 30146152.
  - link: https://doi.org/10.1016/j.cub.2018.06.038
  - kind: article
  - access: unknown
  - wanted for: Muscle ensemble imaging in song and in flight: most flight muscles and their motor neurons also shape song, the two behaviours exclude each other, the command for flight overrides that for song, and [[octopamine]] is a candidate for stabilising the flight pattern. Bears on: [[limitations#^D4|D4]], [[limitations#^F8|F8]] (wing extension and song share the wing muscles).
  - priority: B
  - read: abstract; found with: PubMed

### 2. Flight initiation and escape

- [ ] **[[von Reyn 2014]].** von Reyn CR, Breads P, Peek MY, Zheng GZ, Williamson WR, Yee AL, Leonardo A, Card GM. A spike-timing mechanism for action selection. *Nature neuroscience* 17:962-70, 2014. PMID 24908103.
  - link: https://doi.org/10.1038/nn.3741
  - kind: article
  - access: unknown
  - wanted for: The source for the two take-off modes and their order. The abstract says the Giant Fiber circuit has a HIGHER activation threshold than the parallel circuits and that its single spike, by its timing against them, overrides the take-off already under way to force the short mode. So the slow path starting first is not by itself the reverse of the fly; what the body lacks is the override. Bears on: [[limitations#^F6|F6]], finding 29, [[Q008 escape direction|Q008]], [[Q030 the tick|Q030]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **von Reyn 2017.** von Reyn CR, Nern A, Williamson WR, Breads P, Wu M, Namiki S, Card GM. Feature Integration Drives Probabilistic Behavior in the Drosophila Escape Response. *Neuron* 94:1190-1204.e6, 2017. PMID 28641115.
  - link: https://doi.org/10.1016/j.neuron.2017.05.036
  - kind: article
  - access: unknown
  - wanted for: The Giant Fiber sums two looming features linearly (angular velocity from one visual input type, angular size from others); the sum sets which take-off is chosen and when, and biases fast looms to the Giant Fiber escape. The loom parameters that select each mode, with a model to compare the simulated GF against. Bears on: [[limitations#^F6|F6]], [[limitations#^E2|E2]], [[Q018 giant fiber 130 hz|Q018]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ache 2019b.** Ache JM, Polsky J, Alghailani S, Parekh R, Breads P, Peek MY, Bock DD, von Reyn CR, et al. Neural Basis for Looming Size and Velocity Encoding in the Drosophila Giant Fiber Escape Pathway. *Current biology : CB* 29:1073-1081.e4, 2019. PMID 30827912.
  - link: https://doi.org/10.1016/j.cub.2019.01.079
  - kind: article
  - access: unknown
  - wanted for: [[LPLC2]] supplies the whole size component and [[LC4]] the velocity component of the Giant Fiber's looming response, both by direct synapses; a model (linear in angular velocity, Gaussian in angular size) reproduces GF dynamics and predicts its peak time. The harness injects looming at exactly these two types. Bears on: [[limitations#^E2|E2]], [[limitations#^F6|F6]], [[Q018 giant fiber 130 hz|Q018]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Card 2008a.** Card G, Dickinson M. Performance trade-offs in the flight initiation of Drosophila. *The Journal of experimental biology* 211:341-53, 2008. PMID 18203989.
  - link: https://doi.org/10.1242/jeb.012682
  - kind: article
  - access: unknown
  - wanted for: Already cited by the project through an index record without a DOI; listed to supply the DOI. From the abstract: voluntary take-offs raise the wings first and are slower and steadier; visually evoked escapes leave with wings down and tumble, and the legs deliver substantially more power. Bears on: [[limitations#^F6|F6]], [[references|references.md]] (the Card et al. 2008 entry).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Card 2008b.** Card G, Dickinson MH. Visually mediated motor planning in the escape response of Drosophila. *Current biology : CB* 18:1300-7, 2008. PMID 18760606.
  - link: https://doi.org/10.1016/j.cub.2008.07.094
  - kind: article
  - access: unknown
  - wanted for: Flies plan a jump directly away from a looming threat by postural leg adjustments made before take-off, which depend on the starting posture, and plan a direction even when they do not jump. A web search result quoted a mean delay to take-off of about 215 ms from this article (not in the abstract). Bears on: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], [[Q030 the tick|Q030]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Peek 2018]].** Martin Y. Peek. Control of Escape Behavior by Descending Neurons in Drosophila Melanogaster. Doctoral thesis, University of Chicago, 2018.
  - link: http://knowledge.uchicago.edu/record/1415
  - kind: book
  - access: unknown
  - wanted for: Answers [[Q008 escape direction|Q008]] in its abstract: eight descending neurons postsynaptic to [[LC4]]; activating some gives long-mode escapes distinct from the Giant Fiber's; DNp11 activation gives forward jumps, [[DNp02]] and [[DNp04]] co-activation backward jumps, through postural shifts; opposite synaptic gradients from [[LC4]] explain the direction. The thesis behind Dombrovski et al. 2023. Bears on: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], [[limitations#^F6|F6]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Liessem 2025.** Liessem S, Asinof SK, Nern A, Sumathipala M, Rogers E, Erginkaya M, Dallmann CJ, Card GM, et al. Parallel neuronal ensembles control behavior across sensorimotor levels in Drosophila. *bioRxiv*, 2025. PMID 41446144.
  - link: https://doi.org/10.64898/2025.12.13.693955
  - kind: preprint
  - access: open (PMC12724718)
  - wanted for: Preprint. Reconstructs in a whole-CNS connectome the complete feedforward pathway for landing (visual detectors, a dedicated ensemble of descending neurons, a premotor core) and compares it with the take-off pathway: separate at every level although both read the same looming feature. Names the neurons for both and may have the gating. Bears on: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[Q008 escape direction|Q008]], finding 29.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Williamson 2018.** Williamson WR, Peek MY, Breads P, Coop B, Card GM. Tools for Rapid High-Resolution Behavioral Phenotyping of Automatically Isolated Drosophila. *Cell reports* 25:1636-1649.e5, 2018. PMID 30404015.
  - link: https://doi.org/10.1016/j.celrep.2018.10.048
  - kind: article
  - access: unknown
  - wanted for: The FlyPEZ assay: single flies released automatically, looming projected over the fly's visual field, at high resolution in space and time; the abstract reports the input-output function for directional looming-evoked take-offs. The behavioural data set to score a simulated escape against. Bears on: [[Q008 escape direction|Q008]], [[limitations#^F5|F5]], [[limitations#^F6|F6]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Tanouye 1980.** Tanouye MA, Wyman RJ. Motor outputs of giant nerve fiber in Drosophila. *Journal of neurophysiology* 44:405-21, 1980. PMID 6774064.
  - link: https://doi.org/10.1152/jn.1980.44.2.405
  - kind: article
  - access: unknown
  - wanted for: The classical electrophysiology of the Giant Fiber's motor outputs. PubMed holds no abstract; it is expected to have the latencies from brain stimulation to the jump muscle and to the wing depressors, which is the first row of the timing table. Bears on: [[Q030 the tick|Q030]], [[limitations#^F6|F6]].
  - priority: A
  - read: title; found with: PubMed

- [ ] **King 1980.** King DG, Wyman RJ. Anatomy of the giant fibre pathway in Drosophila. I. Three thoracic components of the pathway. *Journal of neurocytology* 9:753-70, 1980. PMID 6782199.
  - link: https://doi.org/10.1007/BF01205017
  - kind: article
  - access: unknown
  - wanted for: Anatomy of the pathway: the Giant Fiber is not a motor axon; it contacts the motor neuron of the ipsilateral jump muscle and an interneuron that drives the motor neurons of the contralateral DLM. The wiring a connectome model of the escape must reproduce. Bears on: [[limitations#^F6|F6]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Allen 2007.** Allen MJ, Murphey RK. The chemical component of the mixed GF-TTMn synapse in Drosophila melanogaster uses [[acetylcholine]] as its neurotransmitter. *The European journal of neuroscience* 26:439-45, 2007. PMID 17650116.
  - link: https://doi.org/10.1111/j.1460-9568.2007.05686.x
  - kind: article
  - access: open (PMC1974813)
  - wanted for: The Giant Fiber's synapse on the jump muscle's motor neuron is mixed: gap junctions (lost in shaking-B2) and a cholinergic chemical component that alone gives a long-latency response. The fast component is one the graph does not hold. Open full text; may have both latencies. Bears on: [[Q030 the tick|Q030]], [[limitations#^F6|F6]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kennedy 2018.** Kennedy T, Broadie K. Newly Identified Electrically Coupled Neurons Support Development of the Drosophila Giant Fiber Model Circuit. *eNeuro* 5, 2018. PMID 30627638.
  - link: https://doi.org/10.1523/ENEURO.0346-18.2018
  - kind: article
  - access: open (PMC6325540)
  - wanted for: Cited by the MaleCNS authors' table for the Giant Fiber and not yet checked by the project. Defines four new neuron types electrically coupled to the Giant Fiber that widely innervate the thoracic ganglion. Electrical coupling again is absent from the graph. Bears on: [[references|references.md]] (unchecked list), model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Trimarchi 1995a.** Trimarchi JR, Schneiderman AM. Flight initiations in Drosophila melanogaster are mediated by several distinct motor patterns. *Journal of comparative physiology. A, Sensory, neural, and behavioral physiology* 176:355-64, 1995. PMID 7707271.
  - link: https://doi.org/10.1007/BF00219061
  - kind: article
  - access: unknown
  - wanted for: Activation patterns of five muscles (jump muscle, three DLM fibres, one DVM) in take-offs evoked by Giant Fiber stimulation, by light, by odour, and voluntary: visual ones match the Giant Fiber pattern, most olfactory and voluntary ones do not. Muscle-level timing to compare a simulated take-off with. Bears on: [[limitations#^F6|F6]], [[Q030 the tick|Q030]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Trimarchi 1995b.** James R. Trimarchi et al. Initiation of flight in the unrestrained fly, Drosophila melanogaster. *Journal of Zoology*, 1995.
  - link: https://consensus.app/papers/details/w:2e72a581-dc41-47f7-a944-f265354b16fb/?utm_source=claude_desktop
  - kind: article
  - access: unknown
  - wanted for: High-speed film of unrestrained take-offs: both kinds push off with the middle legs only (three joints named); voluntary take-off raises and holds the wings for several milliseconds before leg extension, the visual escape does not. A web search gave volume 235, pages 211 to 222, and no DOI. Bears on: [[limitations#^F6|F6]], body (which legs jump).
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Hammond 2007.** Hammond S, O'Shea M. Ontogeny of flight initiation in the fly Drosophila melanogaster: implications for the giant fibre system. *Journal of comparative physiology. A, Neuroethology, sensory, neural, and behavioral physiology* 193:1125-37, 2007. PMID 17851667.
  - link: https://doi.org/10.1007/s00359-007-0265-3
  - kind: article
  - access: unknown
  - wanted for: Voluntary take-off is normal in flies whose Giant Fiber system is defunct, and escape is suppressed for the first hour or so after eclosion. An encodable test: silence the Giant Fiber and voluntary take-off should survive. Bears on: [[limitations#^F6|F6]], experiment library.
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Fotowat 2009.** Fotowat H, Fayyazuddin A, Bellen HJ, Gabbiani F. A novel neuronal pathway for visually guided escape in Drosophila melanogaster. *Journal of neurophysiology* 102:875-85, 2009. PMID 19474177.
  - link: https://doi.org/10.1152/jn.00073.2009
  - kind: article
  - access: open (PMC3817277)
  - wanted for: Escapes from approaching objects that do not rely on the Giant Fibers, with a more complex motor sequence; a second descending pathway recorded electrophysiologically whose activity relates to the timing of escape. Open full text; may have the relation between loom size-to-speed ratio and take-off time. Bears on: [[limitations#^F6|F6]], [[Q030 the tick|Q030]], [[limitations#^E2|E2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mu 2014.** Mu L, Bacon JP, Ito K, Strausfeld NJ. Responses of Drosophila giant descending neurons to visual and mechanical stimuli. *The Journal of experimental biology* 217:2121-9, 2014. PMID 24675562.
  - link: https://doi.org/10.1242/jeb.099135
  - kind: article
  - access: unknown
  - wanted for: Recordings from the Giant Fiber and a second giant descending neuron: the Giant Fiber is reluctant to spike to visual and mechanical stimuli. To set against a model Giant Fiber firing at 130 Hz. Bears on: [[Q018 giant fiber 130 hz|Q018]], [[limitations#^F6|F6]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Chai 2025.** Chai CM, Morrow CM, Parikh DD, Von Reyn CR, Leonardo A, Card GM. Shorter-duration escapes driven by Drosophila giant interneurons promote survival during predation. *Proceedings. Biological sciences* 292:20241724, 2025. PMID 40425165.
  - link: https://doi.org/10.1098/rspb.2024.1724
  - kind: article
  - access: open (PMC12115834)
  - wanted for: Flies with silenced Giant Fibers against wild damselflies: survival falls at some attack speeds and distances; the authors restate that the Giant Fiber enforces the short take-off sequence and does not shorten reaction time. Bears on: [[limitations#^F6|F6]], finding 29.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Zacarias 2018.** Zacarias R, Namiki S, Card GM, Vasconcelos ML, Moita MA. Speed dependent descending control of freezing behavior in Drosophila melanogaster. *Nature communications* 9:3697, 2018. PMID 30209268.
  - link: https://doi.org/10.1038/s41467-018-05875-1
  - kind: article
  - access: open (PMC6135764)
  - wanted for: What a fly does instead of taking off: in a closed arena looming gives freezing or fleeing, chosen by [[walking speed]] at the moment of threat; silencing [[DNp09]] removes freezing and leaves fleeing, activating it gives running or freezing by state. Bears on: experiment library, [[Q020 alarm and landing|Q020]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Zumstein 2004.** Zumstein N, Forman O, Nongthomba U, Sparrow JC, Elliott CJ. Distance and force production during jumping in wild-type and mutant Drosophila melanogaster. *The Journal of experimental biology* 207:3515-22, 2004. PMID 15339947.
  - link: https://doi.org/10.1242/jeb.01181
  - kind: article
  - access: unknown
  - wanted for: The jump itself: peak force from the middle legs measured with a strain gauge (about 101 ± 4.4 for the main jump muscle in wild-type females; the unit, micro-something, was cut off in the part of the abstract read), jump distances in wild type and mutants, no large elastic store, and [[octopamine]] modulation. Numbers for the jump of either body. Bears on: [[Q021 body constants|Q021]], [[limitations#^G4|G4]], body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lima 2005.** Lima SQ, Miesenböck G. Remote control of behavior through genetically targeted photostimulation of neurons. *Cell* 121:141-52, 2005. PMID 15820685.
  - link: https://doi.org/10.1016/j.cell.2005.02.004
  - kind: article
  - access: unknown
  - wanted for: Photostimulation of neurons of the Giant Fiber system gives jumping, wing beating and flight, also in blind flies. The activation experiment that the model's Giant Fiber should reproduce. Cited by the MaleCNS table and unchecked. Bears on: experiment library, [[references|references.md]].
  - priority: B
  - read: abstract; found with: PubMed

### 3. Flight maintenance and the flight state

- [ ] **Cheong 2024.** Cheong HSJ, Boone KN, Bennett MM, Salman F, Ralston JD, Hatch K, Allen RF, Phelps AM, et al. Organization of an ascending circuit that conveys flight motor state in Drosophila. *Current biology : CB* 34:1059-1075.e5, 2024. PMID 38402616.
  - link: https://doi.org/10.1016/j.cub.2024.01.071
  - kind: article
  - access: open (PMC10939832)
  - wanted for: An ascending circuit (the AHN neurons) that carries a predictive signal of wing motor state to sensory and motor networks of wing, haltere and leg. The closest thing found to a wired flight-state signal: a candidate for what should gate the landing neurons and for a `wing_state` connection. Bears on: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[limitations#^E9|E9]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Suver 2012.** Suver MP, Mamiya A, Dickinson MH. [[octopamine|Octopamine]] neurons mediate flight-induced modulation of visual processing in Drosophila. *Current biology : CB* 22:2294-302, 2012. PMID 23142045.
  - link: https://doi.org/10.1016/j.cub.2012.10.034
  - kind: article
  - access: unknown
  - wanted for: [[octopamine|Octopamine]] neurons projecting to the optic lobes become more active in flight and are both necessary and sufficient for the flight boost of the vertical-system motion neurons. A named modulatory population for the flight state. Bears on: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Maimon 2010.** Maimon G, Straw AD, Dickinson MH. Active flight increases the gain of visual motion processing in Drosophila. *Nature neuroscience* 13:393-9, 2010. PMID 20154683.
  - link: https://doi.org/10.1038/nn.2492
  - kind: article
  - access: unknown
  - wanted for: Whole-cell recordings in tethered flight: the responses of vertical-system motion neurons double in flight against rest. The size of the flight-state gain on motion vision. Bears on: [[limitations#^D4|D4]], [[limitations#^E5|E5]], [[Q009 image motion response|Q009]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Manjila 2019.** Manjila SB, Kuruvilla M, Ferveur JF, Sane SP, Hasan G. Extended Flight Bouts Require Disinhibition from GABAergic Mushroom Body Neurons. *Current biology : CB* 29:283-293.e5, 2019. PMID 30612904.
  - link: https://doi.org/10.1016/j.cub.2018.11.070
  - kind: article
  - access: unknown
  - wanted for: What sustains a flight bout: [[octopamine]] neurons excite PAM [[dopamine]] neurons, which inhibit GABAergic mushroom body output neurons; blocking the first two or activating the last shortens flight bouts. A disinhibition after flight starts is proposed to hold the flight state. Bears on: [[Q020 alarm and landing|Q020]], [[limitations#^D4|D4]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Budick 2007.** Budick SA, Reiser MB, Dickinson MH. The role of visual and mechanosensory cues in structuring forward flight in Drosophila melanogaster. *The Journal of experimental biology* 210:4092-103, 2007. PMID 18025010.
  - link: https://doi.org/10.1242/jeb.006502
  - kind: article
  - access: unknown
  - wanted for: Magnetically tethered flies orient into a wind as met in forward flight, depending on wind speed, and wind sensed mechanically offsets the aversion to visual expansion that would otherwise stop a fly flying forward. Bears on: [[limitations#^E9|E9]] (airspeed), [[limitations#^E7|E7]], [[Q007 antennal mechanosensory subtypes|Q007]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Namiki 2018.** Namiki S, Dickinson MH, Wong AM, Korff W, Card GM. The functional organization of descending sensory-motor pathways in Drosophila. *eLife* 7, 2018. PMID 29943730.
  - link: https://doi.org/10.7554/eLife.34272
  - kind: article
  - access: open (PMC6019073, eLife)
  - wanted for: The atlas of descending neuron types with driver lines: the nerve cord is layered for two largely independent kinds of locomotion, walking and flight, with separate descending pathways. The base naming for every DN in this topic. Bears on: [[Q013 flight turn neurons|Q013]], [[Q024 wing power|Q024]], [[limitations#^F4|F4]] to [[limitations#^F8|F8]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Suver 2016.** Suver MP, Huda A, Iwasaki N, Safarik S, Dickinson MH. An Array of Descending Visual Interneurons Encoding Self-Motion in Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 36:11768-11780, 2016. PMID 27852783.
  - link: https://doi.org/10.1523/JNEUROSCI.2277-16.2016
  - kind: article
  - access: open (PMC5125229)
  - wanted for: Three pairs of descending interneurons that integrate nine large-field motion neurons and project to flight motor centres; physiology measured. Candidates for smooth optomotor steering in flight. Bears on: [[limitations#^F4|F4]], [[Q013 flight turn neurons|Q013]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Götz 1987.** Author not given in the tool result (searched as Götz 1987). Course-control, metabolism and wing interference during ultralong tethered flight in Drosophila melanogaster. *Journal of Experimental Biology* 128(1):35-46, 1987.
  - link: https://doi.org/10.1242/jeb.128.1.35
  - kind: article
  - access: unknown
  - wanted for: A web search summary reports a tethered female flying for about 32 hours with brief stops to feed on sucrose, with clap and fling throughout. The upper bound on flight duration when fuel is supplied, and may have metabolic rate over the flight. Bears on: [[Q020 alarm and landing|Q020]], [[limitations#^G3|G3]], [[limitations#^D2|D2]].
  - priority: B
  - read: title; found with: WebSearch

- [ ] **Williams 1943.** Carroll M. Williams et al. The utilization of glycogen by flies during flight and some aspects of the physiological ageing of Drosophila. *Biological Bulletin*, 1943.
  - link: https://consensus.app/papers/details/w:88296853-ee9d-471a-9060-c91ae76f7572/?utm_source=claude_desktop
  - kind: article
  - access: unknown
  - wanted for: Continuous flight to exhaustion (Drosophila funebris and a blowfly, not melanogaster): mean flight length 26 minutes on day one rising to 110 on day seven; glycogen 2.5 to 6 per cent of live weight; wingbeat frequency falls only near the end and flight stops before it reaches 100 per second. How long a flight lasts on reserves and what ends it. Bears on: [[Q020 alarm and landing|Q020]], [[limitations#^G3|G3]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Dickinson 2014.** Dickinson MH. Death Valley, Drosophila, and the Devonian toolkit. *Annual review of entomology* 59:51-72, 2014. PMID 24160432.
  - link: https://doi.org/10.1146/annurev-ento-011613-162041
  - kind: review
  - access: unknown
  - wanted for: Review that walks through a long flight from take-off to landing using what is known of each sensory-motor module, around release experiments in which flies crossed 10 km of desert, probably in a few hours without feeding. The one place the whole sequence is set out; may discuss the tarsal reflex. Bears on: [[Q003 loss of contact starts flight|Q003]], [[Q020 alarm and landing|Q020]], [[limitations#^G3|G3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schnell 2026.** Schnell B. Flexible circuits for visually guided flight control in Drosophila. *Trends in neurosciences* 49:98-110, 2026. PMID 41644320.
  - link: https://doi.org/10.1016/j.tins.2025.12.005
  - kind: review
  - access: unknown
  - wanted for: Recent review of visually guided flight control in Drosophila after the connectome: from fast stabilising reflexes to goal-directed behaviour, with a hierarchy of behavioural modules. A way into the rest. Bears on: [[Q013 flight turn neurons|Q013]], [[limitations#^D4|D4]].
  - priority: B
  - read: abstract; found with: PubMed

### 4. Landing

- [ ] **[[Kuo 2026]].** Kuo TW, Bingenheimer B, Ferguson B, Sunam H, Bermedo-Garcia F, Agrawal S. Sticking the landing: leg mechanosensory feedback coordinates the transition from flight to landing. *bioRxiv*, 2026. PMID 42779841.
  - link: https://doi.org/10.64898/2026.09.14.751322
  - kind: preprint
  - access: open (PMC13596260)
  - wanted for: Already cited by the project through an index record; listed to supply the DOI and the open full text (PubMed Central). Contact on the distal legs of tethered flying flies stops flight, more legs make landing more likely, and a population of inhibitory ascending neurons gathers leg mechanosensory input; pathways were identified with connectomes and optogenetics. The full text should name the neurons [[Q002 leg contact and flight|Q002]] asks for. Bears on: [[Q002 leg contact and flight|Q002]], [[Q003 loss of contact starts flight|Q003]], [[Q020 alarm and landing|Q020]], [[limitations#^E6|E6]], [[references|references.md]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Tammero 2002b.** Tammero LF, Dickinson MH. Collision-avoidance and landing responses are mediated by separate pathways in the fruit fly, Drosophila melanogaster. *The Journal of experimental biology* 205:2785-98, 2002. PMID 12177144.
  - link: https://doi.org/10.1242/jeb.205.18.2785
  - kind: article
  - access: unknown
  - wanted for: Tethered flight with an expanding square: collision avoidance and the landing response go through separate pathways with different spatial sensitivities and latencies, with a model of how the fly chooses. Latencies and thresholds for both responses. Bears on: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[Q030 the tick|Q030]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **van Breugel 2012.** van Breugel F, Dickinson MH. The visual control of landing and obstacle avoidance in the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 215:1783-98, 2012. PMID 22573757.
  - link: https://doi.org/10.1242/jeb.066498
  - kind: article
  - access: unknown
  - wanted for: The whole landing sequence in free flight with 3D tracking: steering to a visual target, deceleration, leg extension before touchdown; in fly-by flights an aversive saccade when the target subtends about 33 degrees. The measured sequence a simulated landing should follow. Bears on: [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

### 5. Steering in flight

- [ ] **Schnell 2017.** Schnell B, Ros IG, Dickinson MH. A Descending Neuron Correlated with the Rapid Steering Maneuvers of Flying Drosophila. *Current biology : CB* 27:1200-1205, 2017. PMID 28392112.
  - link: https://doi.org/10.1016/j.cub.2017.03.004
  - kind: article
  - access: open (PMC6309624)
  - wanted for: Imaging and electrophysiology in tethered flight of a descending neuron whose activity goes with spontaneous and visually evoked fast turns and not with slow compensation of horizontal motion; activation is enough to give turns. Open-loop and closed-loop conditions are stated. Bears on: [[Q013 flight turn neurons|Q013]], [[limitations#^F4|F4]].
  - data: https://doi.org/10.5061/dryad.n7v41 (Dryad, 'Data from: A descending neuron correlated with the rapid steering maneuvers of flying Drosophila'; seen in a web search, not opened)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[Namiki 2022]].** Namiki S, Ros IG, Morrow C, Rowell WJ, Card GM, Korff W, Dickinson MH. A population of descending neurons that regulates the flight motor of Drosophila. *Current biology : CB* 32:1189-1196.e6, 2022. PMID 35090590.
  - link: https://doi.org/10.1016/j.cub.2022.01.008
  - kind: article
  - access: open (PMC9206711)
  - wanted for: Confirms the ticket's line from memory: DNg02, a population of at least 15 near-identical pairs from visual output regions to the dorsal flight neuropil, sets wingbeat amplitude over a wide range by a population code (activating more cells gives more amplitude) and responds to visual motion in flight. Bears on: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], [[limitations#^F4|F4]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Palmer 2022.** Emily H. Palmer et al. (a web search names Palmer, Omoto and Dickinson). The role of a population of descending neurons in the optomotor response in flying Drosophila. *bioRxiv*, 2022.
  - link: https://doi.org/10.1101/2022.12.05.519224
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Silencing DNg02 cells reduces the optomotor response in proportion to the number silenced; they respond most to horizontal motion; but activating them on one side gives symmetric increases of wingbeat amplitude on both sides, so other descending cells onto steering motor neurons are required for the turn. A warning against reading a flight turn from DNg02 left minus right. A journal version was not found. Bears on: [[Q024 wing power|Q024]], [[Q013 flight turn neurons|Q013]], [[limitations#^F4|F4]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Croke 2026.** Croke H, Jang H, Ludlow BK, Leung A, Eichler K, Stürner T, Costa M, Cohen I, et al. Drosophila DNp03 descending neurons serve as a hub within a flight saccade network. *Current biology : CB* 36:133-150.e5, 2026. PMID 41389794.
  - link: https://doi.org/10.1016/j.cub.2025.11.035
  - kind: article
  - access: open (PMC12977095)
  - wanted for: DNp03 as a hub for loom-evoked flight saccades: looming input, direct and indirect output to wing and neck motor neurons, a network of interconnected descending neurons that partly compensates for its loss, and direct inhibition of the landing pathway so that the fly turns away and does not land. Bears on: [[Q013 flight turn neurons|Q013]], [[limitations#^D4|D4]], [[Q020 alarm and landing|Q020]], [[limitations#^F4|F4]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Buchsbaum 2025.** Buchsbaum E, Schnell B. Activity of a descending neuron associated with visually elicited flight saccades in Drosophila. *Current biology : CB* 35:665-671.e4, 2025. PMID 39788121.
  - link: https://doi.org/10.1016/j.cub.2024.12.001
  - kind: article
  - access: unknown
  - wanted for: Patch-clamp of DNp03 in flying flies: responds to ipsilateral looming depending on behavioural state; sustained activity after the stimulus best predicts a saccade. Says DNaX and DNb01 get no direct visual input. Bears on: [[Q013 flight turn neurons|Q013]], [[limitations#^D4|D4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kim 2023.** Kim H, Park H, Lee J, Kim AJ. A visuomotor circuit for evasive flight turns in Drosophila. *Current biology : CB* 33:321-335.e6, 2023. PMID 36603587.
  - link: https://doi.org/10.1016/j.cub.2022.12.014
  - kind: article
  - access: unknown
  - wanted for: [[LPLC2]] and the descending neuron DNp06 underlie evasive flight turns to laterally moving or approaching objects. A second pathway from the looming cells the harness already drives. Bears on: [[Q013 flight turn neurons|Q013]], [[limitations#^E2|E2]], [[limitations#^F4|F4]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Erickson 2026.** Erickson AL, Omoto JJ, Stupski SD, van Breugel F, Dickinson MH. A neural circuit mediating altitude control in Drosophila. *Current biology : CB*, 2026. PMID 43025421.
  - link: https://doi.org/10.1016/j.cub.2026.10.049
  - kind: article
  - access: open (PMC13768747)
  - wanted for: A single descending type, DNa10, for altitude control: input from large-field neurons sensitive to vertical body motion, direct output to three wing motor neurons that regulate lift; activation, imaging and a robotic wing. The only named read-out for lift. Bears on: [[limitations#^F7|F7]], [[limitations#^F8|F8]], [[Q024 wing power|Q024]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Muijres 2014.** Muijres FT, Elzinga MJ, Melis JM, Dickinson MH. Flies evade looming targets by executing rapid visually directed banked turns. *Science (New York, N.Y.)* 344:172-7, 2014. PMID 24723606.
  - link: https://doi.org/10.1126/science.1248955
  - kind: article
  - access: unknown
  - wanted for: Free-flight evasion of looming stimuli: a directed banked turn, a rapid body rotation followed at once by an active counter-rotation, within a few wingbeats, by subtle changes of wing motion. The manoeuvre and its timing. Bears on: [[Q030 the tick|Q030]], [[limitations#^G2|G2]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Fry 2003.** Fry SN, Sayaman R, Dickinson MH. The aerodynamics of free-flight maneuvers in Drosophila. *Science (New York, N.Y.)* 300:495-8, 2003. PMID 12702878.
  - link: https://doi.org/10.1126/science.1081944
  - kind: article
  - access: unknown
  - wanted for: Wing and body kinematics of free-flight saccades replayed on a robotic wing: turns need only subtle changes in wing motion, and inertia, not friction, dominates body dynamics. Bears on: [[limitations#^G2|G2]], body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Bender 2006.** Bender JA, Dickinson MH. Visual stimulation of saccades in magnetically tethered Drosophila. *The Journal of experimental biology* 209:3170-82, 2006. PMID 16888065.
  - link: https://doi.org/10.1242/jeb.02369
  - kind: article
  - access: unknown
  - wanted for: Magnetically tethered flies free to yaw: a saccade changes heading by about 90 degrees in roughly 70 ms; saccades are triggered when an expanding object reaches a threshold size. Bears on: [[Q030 the tick|Q030]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Tammero 2002a.** Tammero LF, Dickinson MH. The influence of visual landscape on the free flight behavior of the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 205:327-43, 2002. PMID 11854370.
  - link: https://doi.org/10.1242/jeb.205.3.327
  - kind: article
  - access: unknown
  - wanted for: 3D free-flight tracks in arenas of different visual texture: straight segments and saccades of about 90 degrees in under 100 ms; saccade rate and speed depend on the visual surround; the expansion experienced before a saccade is similar across surrounds. Statistics to compare simulated free flight with. Bears on: experiment library, [[Q009 image motion response|Q009]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Mronz 2008.** Mronz M, Lehmann FO. The free-flight response of Drosophila to motion of the visual environment. *The Journal of experimental biology* 211:2026-45, 2008. PMID 18552291.
  - link: https://doi.org/10.1242/jeb.008268
  - kind: article
  - access: unknown
  - wanted for: Forward, turning and climbing velocities of freely flying flies in a rotating panorama; centripetal force up to 70 per cent of body weight at top horizontal speed. Measured flight speeds. Bears on: [[Q021 body constants|Q021]], [[limitations#^G4|G4]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Dickinson 2016.** Dickinson MH, Muijres FT. The aerodynamics and control of free flight manoeuvres in Drosophila. *Philosophical transactions of the Royal Society of London. Series B, Biological sciences* 371, 2016. PMID 27528778.
  - link: https://doi.org/10.1098/rstb.2015.0388
  - kind: review
  - access: open (PMC4992712)
  - wanted for: Review of how flies change wing motion to manoeuvre, how sensory feedback regulates it, and what control theory says about the circuit. Bears on: [[limitations#^G2|G2]], [[limitations#^F8|F8]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Hellekes flight trajectories.** Katja Hellekes, Santiago Villalba, John Stowers, Angela Graf, Karin Panser, Etienne Campione, Andrew Straw. A dataset of 3D fly (Drosophila melanogaster) flight trajectories to study the role of neuropeptide degradation in visuo-motor behaviors. Zenodo, 2015.
  - link: https://doi.org/10.5281/zenodo.29193
  - kind: dataset
  - access: open (Zenodo, CC BY 4.0)
  - wanted for: 1.7 GB of 3D free-flight trajectories of control flies and three strains with impaired neuropeptide degradation under several visual stimuli, with a small Python script. The controls are an open source of free-flight speed and turning statistics. The page names no article. Bears on: experiment library, [[Q021 body constants|Q021]].
  - priority: C
  - read: page; found with: WebSearch

### 6. Halteres, wing mechanosensors and the antenna in flight

- [ ] **Dhawan 2026.** Dhawan S, Huang Z, Dickerson BH. A neural connectivity atlas for fly flight control. *Current biology : CB* 36:660-673.e4, 2026. PMID 41564880.
  - link: https://doi.org/10.1016/j.cub.2025.12.024
  - kind: article
  - access: open (PMC12872070)
  - wanted for: A connectivity atlas of the haltere's campaniform fields: the afferents in the connectome, a neural map built by their connectivity, and the flow of fast feedback from haltere receptors to the motor circuits that control wing kinematics. The wiring needed to connect the halteres in the harness. Bears on: [[limitations#^E9|E9]], [[limitations#^G2|G2]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Lesser 2026.** Lesser E, Moussa AJ, Tuthill JC. Peripheral anatomy and central connectivity of proprioceptive sensory neurons in the Drosophila wing. *eLife* 14, 2026. PMID 41805047.
  - link: https://doi.org/10.7554/eLife.107867
  - kind: article
  - access: open (PMC12975126)
  - wanted for: Wing sensory axons reconstructed in the female nerve cord connectome and matched to the sensory structures of the wing with genetic tools: campaniform sensilla have distinct axon shapes and partners, stereotyped across flies. The atlas needed to connect the wing sensors. Bears on: [[limitations#^E9|E9]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Dickerson 2019.** Dickerson BH, de Souza AM, Huda A, Dickinson MH. Flies Regulate Wing Motion via Active Control of a Dual-Function Gyroscope. *Current biology : CB* 29:3517-3524.e3, 2019. PMID 31607538.
  - link: https://doi.org/10.1016/j.cub.2019.08.065
  - kind: article
  - access: open (PMC7307274)
  - wanted for: Visual input in flight modulates haltere steering muscles, which changes haltere feedback to the wing steering muscles: the haltere acts as an adjustable clock that sets the spike timing of wing motor neurons as well as a gyroscope. Bears on: [[limitations#^E9|E9]], [[limitations#^F8|F8]], model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Trimarchi 1997.** Trimarchi JR, Murphey RK. The shaking-B2 mutation disrupts electrical synapses in a flight circuit in adult Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 17:4700-10, 1997. PMID 9169530.
  - link: https://doi.org/10.1523/JNEUROSCI.17-12-04700.1997
  - kind: article
  - access: open (PMC6573327)
  - wanted for: In Drosophila, haltere afferents are dye-coupled to the first basalar motor neuron and drive its muscle at short latency through an electrical component (lost in shaking-B2) and a chemical, probably cholinergic one. The latency of the fastest reflex arc in flight, and again a gap junction. Bears on: [[Q030 the tick|Q030]], [[limitations#^E9|E9]], model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Fayyazuddin 1999.** Fayyazuddin A, Dickinson MH. Convergent mechanosensory input structures the firing phase of a steering motor neuron in the blowfly, Calliphora. *Journal of neurophysiology* 82:1916-26, 1999. PMID 10515981.
  - link: https://doi.org/10.1152/jn.1999.82.4.1916
  - kind: article
  - access: unknown
  - wanted for: Blowfly. Wing and haltere afferents converge on the b1 motor neuron: wing input sets its background firing phase and haltere input advances it during equilibrium reflexes. The rule for combining the two unconnected senses. Bears on: [[limitations#^E9|E9]], [[limitations#^F8|F8]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Dickinson 1999.** Dickinson MH. Haltere-mediated equilibrium reflexes of the fruit fly, Drosophila melanogaster. *Philosophical transactions of the Royal Society of London. Series B, Biological sciences* 354:903-16, 1999. PMID 10382224.
  - link: https://doi.org/10.1098/rstb.1999.0442
  - kind: article
  - access: open (PMC1692594)
  - wanted for: Haltere-mediated reflexes in Drosophila measured by rotating the tethered fly: a full directional tuning map; wing responses vary as simple trigonometric functions of the axis of rotation and mainly stabilise pitch and yaw. Gains to compare a connected haltere pathway with. Bears on: [[limitations#^E9|E9]], [[limitations#^G2|G2]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Sharma 2026.** Sharma T, Sustar A, Omoto JJ, Dickinson MH. The role of haltere campaniform sensilla in equilibrium reflexes of the fruit fly, Drosophila melanogaster. *The Journal of experimental biology* 229, 2026. PMID 41782489.
  - link: https://doi.org/10.1242/jeb.250431
  - kind: article
  - access: unknown
  - wanted for: Silencing or ablating haltere campaniform sensilla genetically: wing and head responses to yaw rotation fall linearly with the number of sensilla removed. An encodable silencing experiment. Bears on: [[limitations#^E9|E9]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Chan 1998.** Chan WP, Prete F, Dickinson MH. Visual input to the efferent control system of a fly's "gyroscope". *Science (New York, N.Y.)* 280:289-92, 1998. PMID 9535659.
  - link: https://doi.org/10.1126/science.280.5361.289
  - kind: article
  - access: unknown
  - wanted for: Haltere muscle motor neurons receive strong excitatory input from directionally selective visual interneurons (blowfly, from memory; the abstract says flies). The origin of the idea that vision steers through the halteres. Bears on: [[limitations#^E9|E9]], [[limitations#^F8|F8]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Cole 1982.** Cole ES, Palka J. The pattern of campaniform sensilla on the wing and haltere of Drosophila melanogaster and several of its homeotic mutants. *Journal of embryology and experimental morphology* 71:41-61, 1982. PMID 6818316.
  - link: https://pubmed.ncbi.nlm.nih.gov/6818316/
  - kind: article
  - access: unknown
  - wanted for: The map of campaniform sensilla on the wing and haltere of Drosophila: six types, with their positions. Anatomy that ties a sensillum to a place. Bears on: [[limitations#^E9|E9]], body.
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Dickinson 1987.** Dickinson MH, Palka J. Physiological properties, time of development, and central projection are correlated in the wing mechanoreceptors of Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 7:4201-8, 1987. PMID 3694271.
  - link: https://doi.org/10.1523/JNEUROSCI.07-12-04201.1987
  - kind: article
  - access: open (PMC6569114)
  - wanted for: The wing's campaniform neurons fall into rapidly and slowly adapting classes that match their central tract and birth date. The only physiology of Drosophila wing mechanoreceptors found. Bears on: [[limitations#^E9|E9]], [[Q030 the tick|Q030]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mamiya 2015.** Mamiya A, Dickinson MH. Antennal mechanosensory neurons mediate wing motor reflexes in flying Drosophila. *The Journal of neuroscience : the official journal of the Society for Neuroscience* 35:7977-91, 2015. PMID 25995481.
  - link: https://doi.org/10.1523/JNEUROSCI.0034-15.2015
  - kind: article
  - access: open (PMC6795184)
  - wanted for: Imaging of Johnston's organ neuron classes in flight: they detect increases in wing-induced airflow and take part in a reflex that lowers the stroke amplitude of the opposite wing. Which antennal cells do what in flight. Bears on: [[limitations#^E7|E7]], [[Q007 antennal mechanosensory subtypes|Q007]], [[limitations#^E9|E9]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ristroph 2010.** Ristroph L, Bergou AJ, Ristroph G, Coumes K, Berman GJ, Guckenheimer J, Wang ZJ, Cohen I. Discovering the flight autostabilizer of fruit flies by inducing aerial stumbles. *Proceedings of the National Academy of Sciences of the United States of America* 107:4820-4, 2010. PMID 20194789.
  - link: https://doi.org/10.1073/pnas.1000615107
  - kind: article
  - access: open (PMC2841947)
  - wanted for: Free-flying flies knocked off course with a magnetic pulse recover by a reflex modelled as feedback from sensed body rotation to wing motion. The first of three perturbation studies (yaw, by the later papers' account). Open full text; may have the response time. Bears on: [[limitations#^G2|G2]], [[Q030 the tick|Q030]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Beatus 2015.** Beatus T, Guckenheimer JM, Cohen I. Controlling roll perturbations in fruit flies. *Journal of the Royal Society, Interface* 12, 2015. PMID 25762650.
  - link: https://doi.org/10.1098/rsif.2015.0075
  - kind: article
  - access: open (PMC4387536)
  - wanted for: Roll: flies correct perturbations of up to 100 degrees within 30 ± 7 ms by a stroke-amplitude asymmetry fitted by a proportional-integral controller, and start to respond within 5 ms. Roll is the most unstable axis. Numbers for the stand-in that now holds roll, and for the timing table. Bears on: [[limitations#^G2|G2]], [[Q030 the tick|Q030]], [[limitations#^K1|K1]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Whitehead 2015.** Whitehead SC, Beatus T, Canale L, Cohen I. Pitch perfect: how fruit flies control their body pitch angle. *The Journal of experimental biology* 218:3508-19, 2015. PMID 26385332.
  - link: https://doi.org/10.1242/jeb.122622
  - kind: article
  - access: unknown
  - wanted for: Pitch: deflections of up to 40 degrees corrected in 29 ± 8 ms by bilateral changes of the stroke, again fitted by proportional-integral control; flies also correct perturbations beyond 150 degrees. Bears on: [[limitations#^G2|G2]], [[Q030 the tick|Q030]].
  - priority: B
  - read: abstract; found with: PubMed

### 7. Aerodynamics and flight dynamics sufficient to simulate

- [ ] **Dickinson 1999b.** Dickinson MH, Lehmann FO, Sane SP. Wing rotation and the aerodynamic basis of insect flight. *Science (New York, N.Y.)* 284:1954-60, 1999. PMID 10373107.
  - link: https://doi.org/10.1126/science.284.5422.1954
  - kind: article
  - access: unknown
  - wanted for: The three mechanisms of force production measured on a robotic wing with Drosophila kinematics: delayed stall, rotational circulation, wake capture. The base of every quasi-steady model of the fly. Bears on: [[limitations#^I3|I3]], body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Sane 2002.** Sane SP, Dickinson MH. The aerodynamic effects of wing rotation and a revised quasi-steady model of flapping flight. *The Journal of experimental biology* 205:1087-96, 2002. PMID 11919268.
  - link: https://doi.org/10.1242/jeb.205.8.1087
  - kind: article
  - access: unknown
  - wanted for: The revised quasi-steady model: translational and rotational force coefficients and added mass, tested against measured force time courses for several kinematic patterns. The equations a wing force model would be written from. Bears on: [[limitations#^I3|I3]], body.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Fry 2005.** Fry SN, Sayaman R, Dickinson MH. The aerodynamics of hovering flight in Drosophila. *The Journal of experimental biology* 208:2303-18, 2005. PMID 15939772.
  - link: https://doi.org/10.1242/jeb.01612
  - kind: article
  - access: unknown
  - wanted for: Wing and body kinematics of hovering and slow forward flight in free-flying D. melanogaster, replayed on a robotic wing: forces through the stroke, quasi-steady mechanisms account for nearly all of the mean force, and flight cost estimates. The reference kinematics for hovering. Bears on: [[limitations#^I3|I3]], [[limitations#^G3|G3]], body.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Lehmann 1998.** Lehmann and Dickinson, as a web search gave them. The control of wing kinematics and flight forces in fruit flies (Drosophila spp.). *Journal of Experimental Biology* 201(3):385-401, 1998.
  - link: https://doi.org/10.1242/jeb.201.3.385
  - kind: article
  - access: unknown
  - wanted for: Tethered flies changing total flight force: force is set mainly through stroke amplitude and frequency, with a rising mean force coefficient; four species of different size. The map from stroke amplitude and frequency to force that a `wing_amplitude` and `wing_frequency` read-out needs. The DOI was seen on one aggregator only and should be checked. Bears on: [[Q024 wing power|Q024]], [[limitations#^F7|F7]], body.
  - priority: A
  - read: title; found with: WebSearch

- [ ] **Dickson 2008.** William B. Dickson, Andrew D. Straw, Michael H. Dickinson. Integrative model of Drosophila flight. *AIAA Journal* 46(9), 2008.
  - link: https://doi.org/10.2514/1.29862
  - kind: article
  - access: unknown
  - wanted for: A 3D dynamic model of the fly's flight system joining flight dynamics, models of the sensory systems and a model of the environment (the 'Grand Unified Fly'). The nearest earlier work to what the project builds for flight. Bears on: model, body, [[limitations#^G2|G2]].
  - priority: A
  - read: page; found with: WebSearch

- [ ] **flybody.** Vaxenburg et al. (see [[references|references.md]]). flybody: an anatomically detailed fruit fly body model for the MuJoCo simulator, with a fluid model for wing forces and flight controllers trained by reinforcement learning.
  - link: https://www.github.com/TuragaLab/flybody
  - kind: code
  - access: open
  - wanted for: Already the source of the project's jointed body; listed for its flight side: the phenomenological fluid model and the flight imitation task. A web search found no separate flight trajectory data set; the preprint is doi 10.1101/2024.03.11.584515. Bears on: [[limitations#^I3|I3]], [[limitations#^H10|H10]], body.
  - priority: B
  - read: page; found with: WebSearch

- [ ] **Cheng 2010.** Cheng B, Fry SN, Huang Q, Deng X. Aerodynamic damping during rapid flight maneuvers in the fruit fly Drosophila. *The Journal of experimental biology* 213:602-12, 2010. PMID 20118311.
  - link: https://doi.org/10.1242/jeb.038778
  - kind: article
  - access: unknown
  - wanted for: Flapping counter-torque: body rotation gives an aerodynamic torque against the turn that is linear in angular velocity; a yaw damping coefficient of about 21 x 10^-12 N m s from free-flight saccades (27 from simulation). A constant for body dynamics in yaw. Bears on: [[limitations#^G2|G2]], [[Q021 body constants|Q021]], body.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ristroph 2013.** Ristroph L, Ristroph G, Morozova S, Bergou AJ, Chang S, Guckenheimer J, Wang ZJ, Cohen I. Active and passive stabilization of body pitch in insect flight. *Journal of the Royal Society, Interface* 10:20130237, 2013. PMID 23697713.
  - link: https://doi.org/10.1098/rsif.2013.0237
  - kind: article
  - access: open (PMC4043156)
  - wanted for: Theory and experiment for pitch: the growth rate of the pitch instability from flapping aerodynamics, the reaction time needed for active control, and passive stability with added drag. Says how fast a controller must be for a fly not to tumble. Bears on: [[limitations#^G2|G2]], [[Q030 the tick|Q030]], [[limitations#^K1|K1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **David 1978.** C. T. David, as a web search gave it. The relationship between body angle and flight speed in free-flying Drosophila. *Physiological Entomology* 3(3):191-195, 1978.
  - link: https://doi.org/10.1111/j.1365-3032.1978.tb00148.x
  - kind: article
  - access: unknown
  - wanted for: The measured relation between body pitch angle and forward speed in free flight (citing sources say angle varies inversely with speed). A body that flies by pitch needs it. Bears on: [[limitations#^G2|G2]], [[Q021 body constants|Q021]].
  - priority: B
  - read: title; found with: WebSearch

- [ ] **Lehmann 1999.** Lehmann FO. Ambient temperature affects free-flight performance in the fruit fly Drosophila melanogaster. *Journal of comparative physiology. B, Biochemical, systemic, and environmental physiology* 169:165-71, 1999. PMID 10335614.
  - link: https://doi.org/10.1007/s003600050207
  - kind: article
  - access: unknown
  - wanted for: Free-flight load lifting against temperature: at 15 C power only just suffices to hover; force saturates near 2.1 times body weight; peak 110 W per kg of muscle at 30 C. Limits of flight and its dependence on temperature. Bears on: [[limitations#^D5|D5]], [[limitations#^G4|G4]], [[Q021 body constants|Q021]].
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Curtsinger 1981.** Curtsinger JW, Laurie-Ahlberg CC. Genetic Variability of Flight Metabolism in DROSOPHILA MELANOGASTER. I. Characterization of Power Output during Tethered Flight. *Genetics* 98:549-64, 1981. PMID 17249099.
  - link: https://doi.org/10.1093/genetics/98.3.549
  - kind: article
  - access: open (PMC1214458)
  - wanted for: Wingbeat frequency, stroke amplitude and power output in tethered flight across lines, ages and temperatures; frequency is the main determinant of power and tracks oxygen consumption. May have the frequency by temperature. Open full text. Bears on: [[limitations#^D5|D5]], [[Q021 body constants|Q021]].
  - priority: C
  - read: abstract; found with: PubMed

### 8. Energy

- [ ] **Lehmann 1997.** Lehmann FO, Dickinson MH. The changes in power requirements and muscle efficiency during elevated force production in the fruit fly Drosophila melanogaster. *The Journal of experimental biology* 200:1133-43, 1997. PMID 9131808.
  - link: https://doi.org/10.1242/jeb.200.7.1133
  - kind: article
  - access: unknown
  - wanted for: Limits of performance in tethered flight: about 80 W per kg of muscle sustained at 24 C, forces to about 150 per cent of body weight, muscle efficiency rising to 10 per cent, with metabolic power measured by respirometry. The cost of flight as a function of force. Bears on: [[limitations#^G3|G3]], [[limitations#^H12|H12]], [[Q021 body constants|Q021]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Wigglesworth 1949.** WIGGLESWORTH VB. The utilization of reserve substances in Drosophila during flight. *The Journal of experimental biology* 26:150-63, illust, 1949. PMID 15395188.
  - link: https://doi.org/10.1242/jeb.26.2.150
  - kind: article
  - access: unknown
  - wanted for: Which reserves are used in flight and how fast: from the index's abstract, glycogen is the main or sole reserve consumed, duration to exhaustion follows glycogen with age, and different substances are compared directly as sources of energy for flight. How long a fly can fly on its reserves, and may have what feeding restores. Bears on: [[limitations#^G3|G3]], [[limitations#^D2|D2]], [[Q020 alarm and landing|Q020]].
  - priority: A
  - read: abstract; found with: PubMed, abstract from Consensus

- [ ] **Berrigan 1997.** Berrigan D, Partridge L. Influence of temperature and activity on the metabolic rate of adult Drosophila melanogaster. *Comparative biochemistry and physiology. Part A, Physiology* 118:1301-7, 1997. PMID 9505434.
  - link: https://doi.org/10.1016/s0300-9629(97)00030-3
  - kind: article
  - access: unknown
  - wanted for: Metabolic rate of adult males against temperature and activity, with an estimate of the minimum cost of transport while walking (about 34 to 38 ml O2 per g per km, with large errors). The only number found for the cost of walking. Bears on: [[limitations#^G3|G3]], [[limitations#^H12|H12]].
  - priority: A
  - read: abstract; found with: PubMed

### 9. Timing

- [ ] **Dickerson 2020.** Dickerson BH. Timing precision in fly flight control: integrating mechanosensory input with muscle physiology. *Proceedings. Biological sciences* 287:20201774, 2020. PMID 33323088.
  - link: https://doi.org/10.1098/rspb.2020.1774
  - kind: review
  - access: open (PMC7779504)
  - wanted for: Review of timing in fly flight control: descending visual commands use a rate code, wing and haltere feedback acts by spike timing at the steering motor neurons, with sub-millisecond control of steering muscles. A guide to every latency in this topic. Bears on: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[limitations#^K2|K2]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Augustin 2011.** Augustin H, Allen MJ, Partridge L. Electrophysiological recordings from the giant fiber pathway of D. melanogaster. *Journal of visualized experiments : JoVE*, 2011. PMID 21304452.
  - link: https://doi.org/10.3791/2412
  - kind: article
  - access: open (PMC3182647)
  - wanted for: Protocol for recording the Giant Fiber pathway: response latency and the ability to follow high-frequency stimuli at the jump muscle and the DLM as assays of each synapse (GF to [[TTMn]], GF to PSI, PSI to DLMn) and of the neuromuscular junctions. Open full text; may have the reference latencies. Bears on: [[Q030 the tick|Q030]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Fuller 2014.** Fuller SB, Straw AD, Peek MY, Murray RM, Dickinson MH. Flying Drosophila stabilize their vision-based velocity controller by sensing wind with their antennae. *Proceedings of the National Academy of Sciences of the United States of America* 111:E1182-91, 2014. PMID 24639532.
  - link: https://doi.org/10.1073/pnas.1323529111
  - kind: article
  - access: open (PMC3977237)
  - wanted for: Flight speed control with and without the aristae: vision regulates groundspeed with a delay of about 100 ms; the antennae give active damping with a delay of about 20 ms. Two measured loop delays for the timing table, and the role of the antenna in speed control. Bears on: [[Q030 the tick|Q030]], [[limitations#^E9|E9]], [[limitations#^E7|E7]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Elzinga 2012.** Elzinga MJ, Dickson WB, Dickinson MH. The influence of sensory delay on the yaw dynamics of a flapping insect. *Journal of the Royal Society, Interface* 9:1685-96, 2012. PMID 22188766.
  - link: https://doi.org/10.1098/rsif.2011.0699
  - kind: article
  - access: open (PMC3367806)
  - wanted for: Yaw turns on a robotic fly with real-time feedback and an imposed sensor delay: how delay limits stability; a fast haltere inner loop damping a slower visual loop fits the data. Bears on: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[limitations#^G2|G2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Chang 2014.** Chang S, Wang ZJ. Predicting fruit fly's sensing rate with insect flight simulations. *Proceedings of the National Academy of Sciences of the United States of America* 111:11246-51, 2014. PMID 25049376.
  - link: https://doi.org/10.1073/pnas.1314738111
  - kind: article
  - access: open (PMC4128102)
  - wanted for: A free-flight simulation with a discrete-time pitch controller: predicts that flies sense their state every wingbeat to stay stable, and proposes the haltere to first basalar motor neuron arc. A published simulator of fly flight and a bound on the tick for flight. Bears on: [[limitations#^K1|K1]], [[Q030 the tick|Q030]], model.
  - priority: A
  - read: abstract; found with: PubMed

### Not found

- A source that losing ground contact starts flight in Drosophila (the starting half of the "tarsal reflex", [[Q003 loss of contact starts flight|Q003]]). Three PubMed queries, one Consensus search and one web search returned only the stopping half ([[Kuo 2026]]). From memory: the reflex was described for larger flies by Fraenkel in the 1930s; not found with the tools. The review Dickinson 2014 and the tethered-flight methods of Brembs 2007 and [[Iyengar 2014]] (which starts flight with an air puff, per its abstract) are the places to look next.
- The distribution of spontaneous flight bout durations in free flight, and a measured cause for a free flight ending other than leg contact or exhaustion. Only tethered durations were found (Götz 1987, Williams 1943, Manjila 2019).
- Wingbeat frequency of D. melanogaster by sex and by temperature in a modern source. Curtsinger 1981 may have it; its abstract gives no numbers. PubMed also holds, without an abstract, Reed, Williams and Chadwick 1942 on wingbeat frequency across Drosophila species (PMID 17247046).
- The primary source for the firing rates of the power motor neurons in flight. From memory: Harcombe and Wyman 1977, "Output pattern generation by Drosophila flight motoneurons", Journal of Neurophysiology; not returned by PubMed queries here. [[Iyengar 2014]] gives about 5 Hz in its abstract.
- Maximum and cruising free-flight speeds as a stated number in an abstract. From memory: Marden, Wolf and Weber 1997 on flies selected for upwind flight; not found. Mronz 2008 and David 1978 should hold speeds in their text.
- The time course of the landing response in flies. From memory: Borst and Bahde in the 1980s, on the housefly; not found with the tools. Tammero 2002b has latencies for Drosophila.
- Anything tying crop contents or recent feeding to flight endurance in Drosophila, beyond Wigglesworth 1949 (substances compared as fuel for flight) and Götz 1987 (feeding stops in a 32 hour flight).
- A journal version of Palmer 2022 (bioRxiv), and of Liessem 2025 (bioRxiv).
- The 130 Hz Giant Fiber figure of [[Q018 giant fiber 130 hz|Q018]]: one web search found no source. It is a number of the published model's code or of a reference project, not of the fly literature searched here.
- Open data for the FlyPEZ take-off experiments (Williamson 2018, [[von Reyn 2014]], Dombrovski 2023), for the free-flight saccade tracks of Censi et al. 2013 (PMID 23468601) and for Whitehead 2022: no repository was seen. A web search says the Whitehead data were to go to Cornell's eCommons; not confirmed.
- Physiology of the haltere and wing campaniform afferents in Drosophila itself (rates, phase, adaptation). Found only Dickinson 1987 for the wing; the detailed recordings are from blowflies and crane flies.

### Notes for the reviewer

- **F6 and finding 29 may be stated the wrong way round.** The abstract of [[von Reyn 2014]] says the Giant Fiber circuit has a higher activation threshold than the parallel take-off circuits and that its spike, by its timing against them, overrides the behaviour already under way to force the short take-off. Chai 2025 restates that the Giant Fiber selects the short sequence "as opposed to reducing reaction time". So the slow path starting first, with the Giant Fiber spike 40 ms later, is not by itself the reverse of the fly. What differs from the fly is that the body ignores the later jump command where the fly's Giant Fiber spike overrides, and that the model's Giant Fiber fires a train where the fly's fires about one spike ([[von Reyn 2014]]; Mu 2014 calls it reluctant to spike).
- **[[Q024 wing power|Q024]]'s two lines from memory are confirmed by abstracts.** Power motor neurons fire far more slowly than the wings beat: about 5 Hz against about 200 Hz ([[Iyengar 2014]]); power rises and falls with the common firing rate of all fibres and with muscle calcium (Gordon 2006); DNg02 sets wingbeat amplitude by a population code ([[Namiki 2022]]). The model's 37 to 190 Hz in DLMn is therefore 7 to 40 times a flight rate. Palmer 2022 adds a caution: activating DNg02 on one side raises amplitude on both, so a turn cannot be read from DNg02 alone. Erickson 2026 names DNa10 for lift.
- **[[Q008 escape direction|Q008]] looks answered by a thesis abstract** ([[Peek 2018]]): DNp11 gives forward jumps, [[DNp02]] with [[DNp04]] backward jumps, and these neurons give long-mode take-offs distinct from the Giant Fiber's. Pooling the three into one `takeoff` event removes exactly the direction signal.
- **[[Q013 flight turn neurons|Q013]]:** PubMed lists the preprint of Ros et al. with a PubMed Central id (PMC10508747), so its full text can be read for the make-up and side of each couplet. Buchsbaum 2025 writes the saccade neurons as "DNaX and DNb01" and says they get no direct visual input; loom-evoked turns go through DNp03 (Croke 2026) and DNp06 (Kim 2023). The correspondence of DNaX, DNae014 and DNa15 should be checked when reading.
- **D4 and [[Q020 alarm and landing|Q020]]: candidates for a flight-state signal were found, a fading alarm was not.** An ascending circuit reports wing motor state (Cheong 2024); [[octopamine]] neurons are necessary and sufficient for the flight boost in motion vision (Suver 2012); a disinhibition through [[dopamine]] neurons and mushroom body output neurons holds a flight bout (Manjila 2019). For what ends a flight the searches gave leg contact ([[Kuo 2026]]), fuel (Williams 1943) and the choice between turning away and landing (Croke 2026: the saccade hub inhibits the landing pathway). Liessem 2025 reconstructs the whole landing pathway in a whole-CNS connectome.
- **[[Q002 leg contact and flight|Q002]]:** the Kuo preprint is in PubMed Central (PMC13596260) with a DOI; its full text should name the inhibitory ascending neurons and the leg mechanosensory pathways.
- **[[Q003 loss of contact starts flight|Q003]] stays open and the literature looks thin.** Nothing found says that loss of contact starts flight in Drosophila.
- **Electrical synapses are a recurring gap between this literature and a chemical connectome.** Four of the fastest paths in this topic depend on them: Giant Fiber to jump motor neuron (Allen 2007), neurons coupled to the Giant Fiber (Kennedy 2018), haltere afferents to the first basalar motor neuron (Trimarchi 1997), and the network of the five power motor neurons (Hürkey 2023, whose abstract makes the point about connectomics). This bears on the model section of [[limitations|limitations.md]] as well as on flight.
- **[[Q030 the tick|Q030]], rows found for the timing table** (each from an abstract unless marked): loom to take-off about 215 ms in one condition (Card 2008b, from a web search snippet); nerve to steering muscle 1 ms, assumed by the authors (Lehmann 1996); perturbation to first wing response 5 ms and to recovery about 30 ms in roll and pitch (Beatus 2015, Whitehead 2015); antenna to wing loop about 20 ms and visual speed loop about 100 ms (Fuller 2014); a saccade of 90 degrees in about 70 ms (Bender 2006); tracking and simulation that conclude flies must sense once per wingbeat, about 5 ms (Chang 2014). Giant Fiber to muscle latencies are expected in Tanouye 1980, Augustin 2011, Allen 2007 and Trimarchi 1995a but are not in their abstracts.
- **Species:** Williams 1943 is Drosophila funebris; the haltere physiology of Fayyazuddin 1999 and probably Chan 1998 is from blowflies; each entry says so. Left out for species: the body saccade kinematics of Muijres et al. 2015 (Drosophila hydei, PMID 25657212) and the blowfly steering muscle recordings of Tu and Dickinson 1996 (PMID 8667294), which give the rule that b1 fires once per wingbeat and steers by phase while b2 fires in bursts.
- **Three of the references the MaleCNS table cites and the project has not checked are here with abstracts:** [[Namiki 2022]] (DNg02), Lima 2005 and Kennedy 2018 (the Giant Fiber).
- **Left out to keep the list short, all found and relevant at lower priority** (PMIDs): Koenig and Ikeda 1980 on DLM firing patterns (6775035), Levine and Wyman 1973 (4197927), Lehmann et al. 2013 on power balancing (23486171), Ehrhardt et al. 2025 on wing premotor cell types (37398009), Teoh et al. 2025 on the tp1 muscle (41279419), Weir and Dickinson 2014 on flight-gated central complex neurons (24108792), Kim et al. 2015 and Fenk et al. 2021 on efference copy in flight (26237362, 34644548), Mongeau and Frye 2017 and Theobald et al. 2010 on optomotor and saccade dynamics (28943085, 20348349), van Breugel et al. 2014 on plume tracking and on [[octopamine]] (24440395, 24526725), Straw et al. 2010 and 2011 (20727759, 20630879), Verbe et al. 2024 and Rauscher et al. 2021 on halteres (39053466, 33499788), Maya et al. 2023, an open-source free-flight kinematics pipeline (37795876), Lehmann et al. 2000 on water loss in flight (10769223).
- **How the entries were read.** PubMed records were fetched through NCBI's E-utilities as well as through the PubMed tool; for long abstracts the first and last parts were read, so "read: abstract" means the opening and the conclusions, and a number quoted in an entry was seen in the text. DOIs of entries found with PubMed are PubMed's; those found with a web search or Consensus are marked, and Lehmann 1998's was seen on one aggregator only.
