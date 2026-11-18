> Search notes of 2026-11-16, kept as they were written. A search agent found each source with PubMed, Consensus, a web search or alphaXiv and read no more of it than its entry says (`read:`). Nothing here has been reviewed. What an entry says a source "has" rests on its abstract; treat it as a lead. The list to fetch from is `vault/source/index.md`, where each source appears once; a key there can differ by a letter from the key here, and the DOI is what matches them. See `README.md` in this folder.

### Spontaneous behaviour of a fly left alone: time budget, bouts, behaviour maps, datasets

- [ ] **[[McKenzie-Smith 2025]].** McKenzie-Smith GC, Wolf SW, Ayroles JF, Shaevitz JW. Capturing continuous, long timescale behavioral changes in Drosophila melanogaster postural data. *PLoS Comput Biol*, 2025.
  - link: https://doi.org/10.1371/journal.pcbi.1012753
  - kind: article
  - access: open (PMC11813078)
  - wanted for: 47 single flies filmed at 100 frames a second for up to 7 days in featureless arenas on sucrose-agarose, with pose (about 2 billion instances) and ethograms of grooming, proboscis extension and locomotion by time of day. The reference for what an undriven fly does: time budget, bout lengths, transitions and the daily pattern can be computed from the deposited files and set beside the simulated fly's. Bears on: [[Q016 resting state|Q016]], [[limitations#^D1|D1]], [[limitations#^D2|D2]], [[limitations#^C4|C4]], finding 33, experiment library, plan phase 12 (empty arena).
  - data: https://doi.org/10.34770/1sab-8845 (one HDF5 file per fly: tracked body parts, behaviour labels, temperature, humidity, lights on and off; cropped videos); code https://github.com/shaevitz-lab/long-timescale-analysis
  - priority: A
  - read: abstract, and the data availability statement on the journal page; found with: Consensus

- [ ] **Berman 2014.** Berman GJ, Choi DM, Bialek W, Shaevitz JW. Mapping the stereotyped behaviour of freely moving fruit flies. *J R Soc Interface*, 2014.
  - link: https://doi.org/10.1098/rsif.2014.0672
  - kind: article
  - access: open (PMC4233753)
  - wanted for: The unsupervised behaviour map: flies on the ground perform stereotyped actions about 50% of the time, in over 100 distinguishable states including several modes of locomotion and grooming, with sex differences. The method behind Cande 2018 and Overman 2022; a way to compare a simulated fly's movements with a real one's without naming behaviours first. Bears on: [[limitations#^D1|D1]], finding 33, experiment library, [[limitations#^L4|L4]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Martin 1999.** Martin JR, Ernst R, Heisenberg M. Temporal pattern of locomotor activity in Drosophila melanogaster. *J Comp Physiol A*, 1999.
  - link: https://doi.org/10.1007/s003590050307
  - kind: article
  - access: unknown
  - wanted for: Single flies walking in small tubes: activity comes in bouts, described by counts per bout, bout duration, pause between bouts and bout period; the intervals follow a power law in the dark without food, and food or light abolish it. The pattern depends on sex, genotype and age. Numbers for when a fly with nothing to do starts and stops walking. Bears on: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[limitations#^D5|D5]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Maesani 2015.** Maesani A, Ramdya P, Cruchet S, Gustafson K, Benton R, Floreano D. Fluctuation-Driven Neural Dynamics Reproduce Drosophila Locomotor Patterns. *PLoS Comput Biol*, 2015.
  - link: https://doi.org/10.1371/journal.pcbi.1004577
  - kind: article
  - access: open (PMC4657918)
  - wanted for: Walking bouts of sensory-deprived flies (ten Canton-S flies, 30 min each, dim far-red light, no airflow) and network models in which ongoing fluctuations of activity time the bouts; the models that also fit odour-evoked walking are singled out. A measured answer to "what does a fly with no input do", and a stated hypothesis for where the timing of spontaneous walking comes from, to be tested as an arm and not built in. Bears on: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[limitations#^C4|C4]].
  - data: https://doi.org/10.5281/zenodo.32143 (code and data, one archive of 37 MB)
  - priority: A
  - read: abstract, and the data statement and methods summary on the journal page; found with: Consensus

- [ ] **Qiao 2018.** Qiao B, Li C, Allen VW, Shirasu-Hiza M, Syed S. Automated analysis of long-term grooming behavior in Drosophila using a k-nearest neighbors classifier. *Elife*, 2018.
  - link: https://doi.org/10.7554/eLife.34497
  - kind: article
  - access: open (PMC5860874)
  - wanted for: Flies spend about 13% of their waking time grooming, driven largely by two internal programs, one of them tied to the circadian clock. The number to hold against a simulated fly that grooms 94% to 97% of the time. Bears on: finding 33, [[limitations#^C1|C1]], [[limitations#^D2|D2]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ueno 2012.** Ueno T, Masuda N, Kume S, Kume K. [[dopamine|Dopamine]] modulates the rest period length without perturbation of its power law distribution in Drosophila melanogaster. *PLoS One*, 2012.
  - link: https://doi.org/10.1371/journal.pone.0032007
  - kind: article
  - access: open (PMC3281125)
  - wanted for: Rest bout durations follow a power law and activity bouts do not; the fraction of time active rises in the subjective day and at high temperature by loss of long rests; raising [[dopamine]] signalling shortens rests. Distributions to compare with, and a statement of which variable an arousal signal changes. Bears on: [[limitations#^D1|D1]], [[limitations#^D2|D2]], [[limitations#^D5|D5]], plan phase 10.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Werkhoven 2021.** Werkhoven Z, Bravin A, Skutt-Kakaria K, Reimers P, Pallares LF, Ayroles J, de Bivort BL. The structure of behavioral variation within a genotype. *Elife*, 2021.
  - link: https://doi.org/10.7554/eLife.64988
  - kind: article
  - access: open (PMC8526060)
  - wanted for: Hundreds of inbred flies each put through a pipeline of many assays: how much individuals of one genotype differ, and that the differences have many independent dimensions. The spread between real flies to set beside the spread between simulated flies, which at present is nil for flies given only currents. Bears on: [[limitations#^L1|L1]], [[limitations#^L2|L2]].
  - data: https://zenodo.org/records/4081667 (data and analysis scripts, about 2.8 GB; the search result says a newer version exists); companion page https://lab.debivort.org/structure-of-behavioral-variability
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **MABe22 dataset.** Authors not given by the search result. MABe22: A Multi-Species Multi-Task Benchmark for Learned Representations of Behavior. *Caltech data repository*, 2023.
  - link: https://doi.org/10.22002/rdsa8-rde65
  - kind: dataset
  - access: open (Caltech data repository; the paper is arXiv:2207.10553)
  - wanted for: A benchmark for behaviour classification that includes groups of interacting flies with 4.4 million frames of pose tracking and labelled tasks. A ready test of whether tracks from the simulated fly are told apart from real ones by a classifier trained on real flies. Bears on: experiment library, [[limitations#^L4|L4]].
  - priority: B
  - read: title (search result summary of the record; the record page was not opened); found with: WebSearch

- [ ] **Soto-Yéber 2018.** Soto-Yéber L, Soto-Ortiz J, Godoy P, Godoy-Herrera R. The behavior of adult Drosophila in the wild. *PLoS One*, 2018.
  - link: https://doi.org/10.1371/journal.pone.0209917
  - kind: article
  - access: open (PMC6312304)
  - wanted for: Behaviour of adult D. melanogaster and D. simulans in grape, apple and prickly pear orchards: where they perch, cluster, court, mate and lay, with humidity, temperature, light, fruit pH and the presence of a predatory ant recorded. One of few sources on what the fly's world outside a vial is like. Bears on: plan phase 12.
  - priority: B
  - read: abstract; found with: Consensus

### The brain at rest and the start of walking

- [ ] **[[Li 2026]].** Li Q, Ping W, Zhang K, Wang C. Connectome-constrained modeling identifies neurons and synapses that sustain spontaneous activity in Drosophila. *bioRxiv*, 2026.
  - link: https://doi.org/10.64898/2026.08.21.745055
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: A whole-brain model constrained by the FlyWire connectome and fitted to calcium recordings of spontaneous activity in head-fixed flies; perturbing it, the authors report that a sparse set of inhibitory hub neurons and their reciprocal synapses with excitatory partners are necessary and sufficient to sustain resting activity. It is the ticket's question asked of the same kind of model, with a method (fit to recordings) and a candidate answer to test. Not peer reviewed. Bears on: [[Q016 resting state|Q016]], [[limitations#^C4|C4]], [[Q014 cause of runaway|Q014]], model.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **[[Aimon 2023]].** Aimon S, Cheng KY, Gjorgjieva J, Grunwald Kadow IC. Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Elife*, 2023.
  - link: https://doi.org/10.7554/eLife.85202
  - kind: article
  - access: open (PMC10168698)
  - wanted for: Whole-brain imaging: a global change in activity tightly follows spontaneous bouts of walking, with excitatory, inhibitory and neuromodulatory neurons all taking part and differences between regions. What the brain of a walking fly looks like against a standing one, to compare with the model's two states. Bears on: [[Q016 resting state|Q016]], [[limitations#^C4|C4]], [[limitations#^C6|C6]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Schaffer 2023.** Schaffer ES, Mishra N, Whiteway MR, Li W, Vancura MB, Freedman J, Patel KB, Voleti V, et al. The spatial and temporal structure of neural activity across the fly brain. *Nat Commun*, 2023.
  - link: https://doi.org/10.1038/s41467-023-41261-2
  - kind: article
  - access: open (PMC10495430)
  - wanted for: All cells in a large volume of the brain imaged while flies behave spontaneously: most neurons correlate or anticorrelate with running over seconds to a minute, grooming gives a weaker global response, and the remaining activity is high dimensional in small clusters. Time scales of ongoing activity that the model, whose longest constant is 20 ms, does not have. Bears on: [[Q016 resting state|Q016]], [[limitations#^C4|C4]], [[limitations#^C5|C5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mann 2017.** Mann K, Gallen CL, Clandinin TR. Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila. *Curr Biol*, 2017.
  - link: https://doi.org/10.1016/j.cub.2017.06.076
  - kind: article
  - access: open (PMC5967399)
  - wanted for: Resting-state functional connectivity between atlas regions of the central brain from spontaneous calcium signals. A region-by-region correlation matrix of the resting brain that a simulated resting brain could be scored against; it may have the matrix as data. Bears on: [[Q016 resting state|Q016]], [[limitations#^C4|C4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **[[Dallmann 2026]].** Dallmann CJ, Iqbal FM, Liebscher S, Erginkaya M, Liessem S, Sauer EL, Soyka H, Cascino-Milani F, Goldammer J, Ito K, Ache JM. A dedicated brain circuit controls forward walking in Drosophila. *bioRxiv*, 2026.
  - link: https://doi.org/10.64898/2026.01.04.697356
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Central brain neurons that can start walking and set its speed in a graded way, at the top of a layered circuit that recruits a specific set of descending neurons for forward walking apart from turning; their activity is described as a walking drive, suppressed in flight. Where a fly's reason to walk may enter, and several activation outcomes that can be encoded. Not peer reviewed. Bears on: [[limitations#^D1|D1]], [[Q016 resting state|Q016]], [[Q011 walking pathways coupled|Q011]], [[limitations#^D4|D4]], experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Babski 2024.** Babski H, Codianni M, Bhandawat V. Octopaminergic descending neurons in Drosophila: Connectivity, tonic activity and relation to locomotion. *Heliyon*, 2024.
  - link: https://doi.org/10.1016/j.heliyon.2024.e29952
  - kind: article
  - access: open (PMC11064449)
  - wanted for: By its title, tonic activity of identified octopaminergic descending neurons and how it relates to locomotion; it may have firing rates of named neurons in a fly at rest, which the ticket asks for and which were otherwise not found. The part of the abstract read is general. Bears on: [[Q016 resting state|Q016]], [[Q020 alarm and landing|Q020]], plan phase 10.
  - priority: B
  - read: abstract (the part read does not state the rates); found with: Consensus

### Action selection and states that outlast a stimulus

- [ ] **Seeds 2014.** Seeds AM, Ravbar P, Chung P, Hampel S, Midgley FM, Mensh BD, Simpson JH. A suppression hierarchy among competing motor programs drives sequential grooming in Drosophila. *Elife*, 2014.
  - link: https://doi.org/10.7554/eLife.02951
  - kind: article
  - access: open (PMC4136539)
  - wanted for: Dusted flies clean body parts in a fixed order because earlier cleaning movements suppress later ones, and cleaning a part lowers its sensory drive and lets the next begin; shown by activating neural subsets that drive single cleaning movements in competition. A sequence that ends through the body and the senses, not a timer, and competition experiments to encode. Bears on: finding 33, [[limitations#^B10|B10]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Hampel 2015.** Hampel S, Franconville R, Simpson JH, Seeds AM. A neural command circuit for grooming movement control. *Elife*, 2015.
  - link: https://doi.org/10.7554/eLife.08758
  - kind: article
  - access: open (PMC4599031)
  - wanted for: The layered circuit for antennal grooming: neurons in each layer are enough to bring on antennal grooming, and the layers differ in how long the grooming lasts after activation. The article behind "Hampel 2015" in the MaleCNS authors' table, which [[references|references.md]] lists as not looked up; durations after activation are a time course to compare. Bears on: experiment library, [[limitations#^L8|L8]], [[limitations#^C5|C5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ladd 2025.** Ladd CE, Simpson JH. Behavior choices amongst grooming, feeding and courting in Drosophila show contextual flexibility, not an absolute hierarchy of needs. *J Exp Biol*, 2025.
  - link: https://doi.org/10.1242/jeb.250826
  - kind: article
  - access: open (PMC12745933)
  - wanted for: Assays in which a fly must choose between grooming and feeding, grooming and courting, or feeding and courting: grooming usually comes first, but starvation or a suitable female changes that, and flies alternate in short bouts and do not finish one need before the next. What a fly does when two drives are present at once, quantified. Bears on: finding 33, [[limitations#^D2|D2]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Mann 2013.** Mann K, Gordon MD, Scott K. A pair of interneurons influences the choice between feeding and locomotion in Drosophila. *Neuron*, 2013.
  - link: https://doi.org/10.1016/j.neuron.2013.06.018
  - kind: article
  - access: open (PMC3750742)
  - wanted for: A pair of interneurons in the nerve cord, activated by mechanosensory neurons, that inhibits the start of feeding; silencing them promotes proboscis extension and inhibits locomotion. The reverse of the feeding halt the project already encodes (walking suppressing feeding), in the nerve cord, which MaleCNS includes. Bears on: experiment library, [[Q026 leg sugar goes nowhere|Q026]], [[Q011 walking pathways coupled|Q011]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Zacarias 2018.** Zacarias R, Namiki S, Card GM, Vasconcelos ML, Moita MA. Speed dependent descending control of freezing behavior in Drosophila melanogaster. *Nat Commun*, 2018.
  - link: https://doi.org/10.1038/s41467-018-05875-1
  - kind: article
  - access: open (PMC6135764)
  - wanted for: Flies shown looming stimuli in a closed arena either freeze or flee, and which they do depends on their [[walking speed]] at the time. Silencing [[DNp09]] disrupts freezing and not fleeing; activating both [[DNp09]] neurons gives running or freezing according to state. [[DNp09]] is the P9 neuron the project already drives for walking, so this is a second published outcome for the same neuron. Bears on: experiment library, [[Q008 escape direction|Q008]], [[limitations#^D1|D1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Hoopfer 2015.** Hoopfer ED, Jung Y, Inagaki HK, Rubin GM, Anderson DJ. P1 interneurons promote a persistent internal state that enhances inter-male aggression in Drosophila. *Elife*, 2015.
  - link: https://doi.org/10.7554/eLife.11346
  - kind: article
  - access: open (PMC4749567)
  - wanted for: A screen for aggression-promoting neurons arrives at 8 to 10 P1 neurons of the male. Weak P1 activation gives aggression that persists for minutes after the light is off; strong activation gives wing extension and suppresses aggression while it lasts. A state that outlasts its input by minutes, with a threshold rule, in a male-specific cell type that MaleCNS has. Bears on: [[limitations#^D2|D2]], [[limitations#^C5|C5]], [[Q020 alarm and landing|Q020]], plan phase 10, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Jung 2020.** Jung Y, Kennedy A, Chiu H, Mohammad F, Claridge-Chang A, Anderson DJ. Neurons that Function within an Integrator to Promote a Persistent Behavioral State in Drosophila. *Neuron*, 2020.
  - link: https://doi.org/10.1016/j.neuron.2019.10.028
  - kind: article
  - access: open (PMC6981076)
  - wanted for: P1 neurons are not themselves persistently active; pCd neurons are, are indirect targets of P1, and are needed for the courtship and aggression that persist after P1 activation. Names the cells that hold a state for minutes, which is what the model has no place for. Bears on: [[limitations#^D2|D2]], [[limitations#^C5|C5]], [[Q020 alarm and landing|Q020]], plan phase 10.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Tsuji 2023.** Tsuji M, Nishizuka Y, Emoto K. Threat gates visual aversion via theta activity in Tachykinergic neurons. *Nat Commun*, 2023.
  - link: https://doi.org/10.1038/s41467-023-39667-z
  - kind: article
  - access: open (PMC10345120)
  - wanted for: After a mechanical threat a fly for a time avoids a visual object it would otherwise ignore; one cluster of tachykinin neurons holds the threat as raised activity and gates the aversion. A second defensive state that outlasts the stimulus, beside Gibson et al. 2015, with the neurons named. Bears on: [[Q020 alarm and landing|Q020]], [[limitations#^D2|D2]], plan phase 10.
  - priority: B
  - read: abstract; found with: PubMed

### Activation and silencing screens with quantified behaviour

- [ ] **[[Robie 2017]].** Robie AA, Hirokawa J, Edwards AW, Umayam LA, Lee A, Phillips ML, Card GM, Korff W, Rubin GM, Simpson JH, Reiser MB, Branson K. Mapping the Neural Substrates of Behavior. *Cell*, 2017.
  - link: https://doi.org/10.1016/j.cell.2017.06.032
  - kind: article
  - access: unknown
  - wanted for: The large thermogenetic screen: 2,204 GAL4 lines activated, videos of 400,000 flies, locomotion and social behaviours scored by machine vision, and maps relating brain regions to behaviours. The largest table of "line, activation, behaviour, effect" there is. The lines are broad GAL4 lines and not cell types, so using it needs the expression of each line related to MaleCNS types. Bears on: experiment library, [[limitations#^L3|L3]], [[limitations#^L4|L4]].
  - data: see the next entry
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **BABAM and Fly Bowl data.** Branson lab, Janelia. The Browsable Atlas of Behavior-Anatomy Maps (BABAM): user guide, code and data of the Fly Bowl thermogenetic activation screen. *Web page and repository*, year not given.
  - link: https://kristinbranson.github.io/BABAM
  - kind: dataset
  - access: open
  - wanted for: The screen's results as files. The guide links `BehaviorData.mat` (the behaviour results for the 2,205 lines), `SupervoxelClusteringData.mat` and the per-line anatomy images. A companion results site lists about 203 line-level behaviour statistics (fraction of time in a behaviour, mean of a per-frame feature), each with a summary across all lines. The guide gives no citation for the screen and names no control on the pages read. Bears on: experiment library.
  - data: http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/BehaviorData.mat ; http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/SupervoxelClusteringData.mat ; http://research.janelia.org/bransonlab/FlyBowl/BABAMMATFiles/current/AverageAnatomyData.zip ; code https://github.com/kristinbranson/BABAM ; list of statistics https://research.janelia.org/bransonlab/FlyBowl/BehaviorResults/behaviorlist.html
  - priority: A
  - read: page (the guide and the list of statistics; the files were not opened); found with: WebSearch

- [ ] **Cande 2018.** Cande J, Namiki S, Qiu J, Korff W, Card GM, Shaevitz JW, Stern DL, Berman GJ. Optogenetic dissection of descending behavioral control in Drosophila. *Elife*, 2018.
  - link: https://doi.org/10.7554/eLife.34275
  - kind: article
  - access: open (PMC6031430)
  - wanted for: The descending neuron screen: a large collection of lines for single descending neuron types activated in freely behaving flies, each placed in a two-dimensional behaviour space by where activation sends the fly. Most descending neurons drove stereotyped behaviours, several drove similar ones, and the effect often depended on what the fly was doing before. Cell type to behaviour, for the neurons the harness reads actions from. Bears on: experiment library, [[limitations#^L3|L3]], harness.
  - data: https://doi.org/10.5061/dryad.fr89c0c (one file, `opto_movies.zip`, 2.21 GB: movies from one second before to one second after activation, for experimental and control flies; no table of effects was found in the deposit)
  - priority: A
  - read: abstract; the deposit from a search result summary; found with: PubMed

- [ ] **Namiki 2018.** Namiki S, Dickinson MH, Wong AM, Korff W, Card GM. The functional organization of descending sensory-motor pathways in Drosophila. *Elife*, 2018.
  - link: https://doi.org/10.7554/eLife.34272
  - kind: article
  - access: open (PMC6019073)
  - wanted for: The anatomy and names of roughly half of the descending neurons and over 100 driver lines for single types; a map of which brain regions connect to which layers of the nerve cord, and (from memory) the source of the DNa, DNb, DNg and DNp names that MaleCNS uses. Needed to relate a screen's line to a MaleCNS type. Bears on: experiment library, harness, [[Q019 sapkal name correspondence|Q019]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Zung 2025.** Zung JL, Namiki S, Meissner GW, Costa M, Eichler K, Stürner T, Jefferis GSXE, Managan C, FlyLight Project Team, Korff W, Card GM. An updated catalogue of split-GAL4 driver lines for descending neurons in Drosophila melanogaster. *bioRxiv*, 2025.
  - link: https://doi.org/10.1101/2025.02.22.639679
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: A combined list of 806 split-GAL4 lines for 190 descending neuron types, matched to the types of the electron microscopy datasets. The table that says which published line is which connectome type, without which a screen's result cannot be attached to a MaleCNS neuron. Not peer reviewed. Bears on: experiment library, [[Q019 sapkal name correspondence|Q019]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Harris 2015.** Harris RM, Pfeiffer BD, Rubin GM, Truman JW. Neuron hemilineages provide the functional ground plan for the Drosophila ventral nervous system. *Elife*, 2015.
  - link: https://doi.org/10.7554/eLife.04493
  - kind: article
  - access: open (PMC4525104)
  - wanted for: Each of most of the 33 hemilineages of the nerve cord activated with a heat-sensitive channel: some give leg movements without coordination between legs, some coordinated behaviours such as walking, some complex behaviours such as take-off. A table of "group of nerve cord neurons, activation, behaviour" for the half of the connectome the published model was not validated on. Bears on: experiment library, [[Q028 leg motor neurons|Q028]], [[limitations#^L3|L3]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Soffers 2025.** Soffers JHM, Beck E, Sytkowski DJ, Maughan ME, Devarakonda D, Zhu Y, Wilson BA, Chen YD, et al. A library of lineage-specific driver lines connects developing neuronal circuits to behavior in the Drosophila ventral nerve cord. *Elife*, 2025.
  - link: https://doi.org/10.7554/eLife.106042
  - kind: article
  - access: open (PMC12151538)
  - wanted for: Split-GAL4 lines for most single hemilineages of the nerve cord, and the behaviours brought on by optogenetic activation of each, given as a lineage-to-behaviour map of the whole nerve cord. The newer and fuller version of Harris 2015. Bears on: experiment library, [[Q028 leg motor neurons|Q028]].
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Flood 2013.** Flood TF, Gorczyca M, White BH, Ito K, Yoshihara M. A large-scale behavioral screen to identify neurons controlling motor programs in the Drosophila brain. *G3 (Bethesda)*, 2013.
  - link: https://doi.org/10.1534/g3.113.006205
  - kind: article
  - access: open (PMC3789788)
  - wanted for: 835 GAL4 lines with limited brain expression crossed to a cold-activated channel: paralysis in 84 lines, specific behaviours in 24; with a heat-activated channel, clearer behaviours including flight, feeding and egg-laying. The screen that found the feeding command neuron; a second table of line to behaviour, on other lines than [[Robie 2017]]. Bears on: experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Wu 2016.** Wu M, Nern A, Williamson WR, Morimoto MM, Reiser MB, Card GM, Rubin GM. Visual projection neurons in the Drosophila lobula link feature detection to distinct behavioral programs. *Elife*, 2016.
  - link: https://doi.org/10.7554/eLife.21022
  - kind: article
  - access: open (PMC5293491)
  - wanted for: 22 lobula columnar types described; for several, optogenetic activation in freely moving flies brings on a specific behaviour, and for two the behaviour closely resembles the avoidance a loom evokes. Cell type to behaviour for the visual types the harness injects a loom at. Bears on: experiment library, [[limitations#^E2|E2]], [[Q008 escape direction|Q008]], [[Q027 proboscis on looming|Q027]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Dolan 2019.** Dolan MJ, Frechter S, Bates AS, Dan C, Huoviala P, Roberts RJ, Schlegel P, Dhawan S, et al. Neurogenetic dissection of the Drosophila lateral horn reveals major outputs, diverse behavioural functions, and interactions with the mushroom body. *Elife*, 2019.
  - link: https://doi.org/10.7554/eLife.43079
  - kind: article
  - access: open (PMC6529221)
  - wanted for: Split-GAL4 lines for 82 lateral horn cell types, linked to connectome data, with optogenetic activation finding types that change valence behaviour or specific locomotor programs. Cell type to behaviour for innate responses to smell. Bears on: experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Lau 2021.** Lau CKS, Jelen M, Gordon MD. A closed-loop optogenetic screen for neurons controlling feeding in Drosophila. *G3 (Bethesda)*, 2021.
  - link: https://doi.org/10.1093/g3journal/jkab073
  - kind: article
  - access: open (PMC8104954)
  - wanted for: 122 GAL4 lines activated while the fly feeds: six promote feeding and 35 inhibit it; one line is followed to second-order taste neurons that contact both sweet and bitter sensory neurons. A screen with a scored feeding outcome per line. Bears on: experiment library, [[Q004 high salt cells drive feeding|Q004]], [[Q026 leg sugar goes nowhere|Q026]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Robie 2024.** Robie AA, Taylor AL, Schretter CE, Kabra M, Branson K. The Fly Disco: Hardware and software for optogenetics and fine-grained fly behavior analysis. *bioRxiv*, 2024.
  - link: https://doi.org/10.1101/2024.11.04.621948
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: The rig and analysis pipeline that follow the Fly Bowl: video of groups of flies synchronised to programmed optogenetic stimuli, 21 keypoints per fly, behaviour classifiers and stimulus-triggered statistics. The apparatus and protocol to copy for a simulated activation screen, and the form newer Janelia screen data takes. Not peer reviewed. Bears on: experiment library, plan phase 12.
  - data: the multifly pose dataset (9,701 labelled examples), at https://research.janelia.org/bransonlab/multifly (address from a search result; the page redirected and was not opened)
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Simpson 2024.** Simpson JH. Descending control of motor sequences in Drosophila. *Curr Opin Neurobiol*, 2024.
  - link: https://doi.org/10.1016/j.conb.2023.102822
  - kind: review
  - access: open (PMC11215313)
  - wanted for: A recent review of what descending neurons evoke when activated, what they respond to and how they are wired; the way into the single-neuron activation papers not listed here. Bears on: experiment library.
  - priority: C
  - read: abstract; found with: PubMed

### Hunger, thirst and feeding state

- [ ] **Inagaki 2012.** Inagaki HK, Ben-Tabou de-Leon S, Wong AM, Jagadish S, Ishimoto H, Barnea G, Kitamoto T, Axel R, Anderson DJ. Visualizing neuromodulation in vivo: TANGO-mapping of [[dopamine]] signaling reveals appetite control of sugar sensing. *Cell*, 2012.
  - link: https://doi.org/10.1016/j.cell.2011.12.022
  - kind: article
  - access: open (PMC3295637)
  - wanted for: Hunger raises behavioural sensitivity to sugar at least in part through [[dopamine]] released onto the sugar-sensing taste neurons themselves, which raises their calcium response to sugar. Says where a hunger variable acts (the gain of a sensory neuron's output) and through what; it may have the size of the shift in threshold. Bears on: [[limitations#^D2|D2]], plan phase 10, [[Q026 leg sugar goes nowhere|Q026]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Inagaki 2014.** Inagaki HK, Panse KM, Anderson DJ. Independent, reciprocal neuromodulatory control of sweet and bitter taste sensitivity during starvation in Drosophila. *Neuron*, 2014.
  - link: https://doi.org/10.1016/j.neuron.2014.09.032
  - kind: article
  - access: open (PMC4365050)
  - wanted for: Starvation raises sugar sensitivity and lowers bitter sensitivity through two separate neuromodulatory cascades acting at the periphery, and the sugar change comes at milder hunger than the bitter one. The order and the sites of the two changes, to set gains by. Bears on: [[limitations#^D2|D2]], plan phase 10.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Root 2011.** Root CM, Ko KI, Jafari A, Wang JW. Presynaptic facilitation by neuropeptide signaling mediates odor-driven food search. *Cell*, 2011.
  - link: https://doi.org/10.1016/j.cell.2011.02.008
  - kind: article
  - access: open (PMC3073827)
  - wanted for: Starvation raises the output of specific olfactory receptor neurons (Or42b) through short neuropeptide F and insulin signalling at their terminals, and this is needed for the hungry fly's search for food by smell. Hunger acting as a gain at one named glomerulus, with a behavioural assay of food search. Bears on: [[limitations#^D2|D2]], plan phase 10, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Yu 2016.** Yu Y, Huang R, Ye J, Zhang V, Wu C, Cheng G, Jia J, Wang L. Regulation of starvation-induced hyperactivity by insulin and glucagon signaling in adult Drosophila. *Elife*, 2016.
  - link: https://doi.org/10.7554/eLife.15693
  - kind: article
  - access: open (PMC5042652)
  - wanted for: A starved fly walks more, and keeps doing so. The rise needs the receptor of adipokinetic hormone on a small group of [[octopamine]] neurons in the brain; silencing them abolishes it, activating them brings it on sooner, and insulin signalling on the same cells opposes it. Feeding more when starved is controlled separately. A reason to walk that comes from an energy reserve, which the body already keeps. Bears on: [[limitations#^D1|D1]], [[limitations#^D2|D2]], plan phase 10, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Jourjine 2016.** Jourjine N, Mullaney BC, Mann K, Scott K. Coupled Sensing of Hunger and Thirst Signals Balances Sugar and Water Consumption. *Cell*, 2016.
  - link: https://doi.org/10.1016/j.cell.2016.06.046
  - kind: article
  - access: open (PMC4983267)
  - wanted for: Four neurons that sense a hormone signal of nutrient level and osmolality: activating them promotes sugar intake and limits water intake, silencing them the reverse. Hunger and thirst as inputs to named neurons, with both manipulations and both outcomes stated. Bears on: [[limitations#^D2|D2]], [[Q017 water does nothing|Q017]], plan phase 10, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Yapici 2016.** Yapici N, Cohn R, Schusterreiter C, Ruta V, Vosshall LB. A Taste Circuit that Regulates Ingestion by Integrating Food and Hunger Signals. *Cell*, 2016.
  - link: https://doi.org/10.1016/j.cell.2016.02.061
  - kind: article
  - access: open (PMC5544016)
  - wanted for: An assay that measures single meal bouts at nanolitre scale: ingestion is discrete and set by hunger and sugar concentration. Twelve cholinergic interneurons (IN1) are needed; sugar in a fasted fly gives them a fast, persistent rise in activity that falls with each later bout, and in fed flies the response is smaller and not persistent. Meal statistics, and an activity that persists and tracks satiety. Bears on: [[limitations#^D2|D2]], [[limitations#^C5|C5]], [[Q025 pump rate|Q025]], plan phase 10, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Itskov 2014.** Itskov PM, Moreira JM, Vinnik E, Lopes G, Safarik S, Dickinson MH, Ribeiro C. Automated monitoring and quantitative analysis of feeding behaviour in Drosophila. *Nat Commun*, 2014.
  - link: https://doi.org/10.1038/ncomms5560
  - kind: article
  - access: open (PMC4143931)
  - wanted for: Capacitance measurement of single sips: flies feed by extending the proboscis rhythmically at a frequency that hunger does not change, while hunger and satiety change the microstructure of feeding. The sip rhythm and volume per sip, and which quantities a hunger state may and may not alter. Bears on: [[Q025 pump rate|Q025]], [[limitations#^D2|D2]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Jacobs 2024.** Jacobs RV, Wang CX, Nguyen L, Pruitt TJ, Wang P, Lozada-Perdomo FV, Deere JU, Liphart HA, Devineni AV. Overlap and divergence of neural circuits mediating distinct behavioral responses to sugar. *Cell Rep*, 2024.
  - link: https://doi.org/10.1016/j.celrep.2024.114782
  - kind: article
  - access: unknown
  - wanted for: How one sweet taste drives feeding, the suppression of walking, place preference and learning through circuits that part at the second and third layers; connectome-based simulations predict that bitter overrides sugar at third- and fourth-order neurons, optogenetics agrees, and hunger and diet act earlier. Experiments with outcomes for the sugar pathways the project already tests, and another use of a connectome simulation checked against the fly. Bears on: experiment library, [[Q026 leg sugar goes nowhere|Q026]], [[Q005 one sided sugar response|Q005]], [[limitations#^L3|L3]], [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Lin 2019.** Lin S, Senapati B, Tsao CH. Neural basis of hunger-driven behaviour in Drosophila. *Open Biol*, 2019.
  - link: https://doi.org/10.1098/rsob.180259
  - kind: review
  - access: open (PMC6451361)
  - wanted for: A review of how hunger is sensed, encoded and turned into foraging and feeding in the fly; the way into the peptides and neurons not listed here. Bears on: [[limitations#^D2|D2]], plan phase 10.
  - priority: C
  - read: abstract; found with: PubMed

### Sleep, arousal and the clock

- [ ] **Hendricks 2000.** Hendricks JC, Finn SM, Panckeri KA, Chavkin J, Williams JA, Sehgal A, Pack AI. Rest in Drosophila is a sleep-like state. *Neuron*, 2000.
  - link: https://doi.org/10.1016/s0896-6273(00)80877-6
  - kind: article
  - access: unknown
  - wanted for: One of the two articles that define fly sleep: flies choose a place, stay immobile for periods of up to 157 min at a particular time of the circadian day, respond less to stimuli, and rest more after being kept from rest. The definition and the first numbers for a state the simulated fly lacks. Bears on: [[limitations#^D2|D2]], plan phase 10.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Shaw 2000.** Shaw PJ, Cirelli C, Greenspan RJ, Tononi G. Correlates of sleep and waking in Drosophila melanogaster. *Science*, 2000.
  - link: https://doi.org/10.1126/science.287.5459.1834
  - kind: article
  - access: unknown
  - wanted for: The other defining article: rest has a raised arousal threshold and is regulated homeostatically apart from the clock; it is abundant in young flies and reduced in older ones, and stimulants and hypnotics change it. The criteria (arousal threshold, rebound) an experimenter would have to see in a simulated fly before calling a quiet period sleep. Bears on: [[limitations#^D2|D2]], [[limitations#^D5|D5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Geissmann 2019.** Geissmann Q, Beckwith EJ, Gilestro GF. Most sleep does not serve a vital function: Evidence from Drosophila melanogaster. *Sci Adv*, 2019.
  - link: https://doi.org/10.1126/sciadv.aau9253
  - kind: article
  - access: open (PMC6382397)
  - wanted for: A high-throughput analysis of sleep in single flies by video tracking, with lifelong sleep restriction: some wild-type flies are virtually sleepless at baseline, forced sleep restriction is not necessarily lethal, and circadian drive more than homeostatic regulation sets sleep pressure. It should have the distribution of daily sleep across individuals; it gives a reason to tie a first sleep variable to the clock. Bears on: [[limitations#^D2|D2]], [[limitations#^L1|L1]], plan phase 10.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Pimentel 2016.** Pimentel D, Donlea JM, Talbot CB, Song SM, Thurston AJF, Miesenböck G. Operation of a homeostatic sleep switch. *Nature*, 2016.
  - link: https://doi.org/10.1038/nature19055
  - kind: article
  - access: open (PMC4998959)
  - wanted for: Recordings from the sleep-promoting neurons of the dorsal fan-shaped body: electrically active with high input resistance and long time constants in sleep-deprived flies, silent in rested ones; [[dopamine]] hyperpolarises them within tens of milliseconds and suppresses their excitability within minutes through named potassium channels. A slow state variable with measured time scales and its mechanism, of the kind phase 10 needs. Read with De 2023. Bears on: [[limitations#^D2|D2]], plan phase 10, B (neuron parameters).
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Liu 2016.** Liu S, Liu Q, Tabuchi M, Wu MN. Sleep Drive Is Encoded by Neural Plastic Changes in a Dedicated Circuit. *Cell*, 2016.
  - link: https://doi.org/10.1016/j.cell.2016.04.013
  - kind: article
  - access: open (PMC4892967)
  - wanted for: A subset of ellipsoid body neurons whose activation generates sleep drive; with sleep loss they switch from spiking to burst firing and their calcium, NMDA receptors and synaptic markers rise, and this plasticity is necessary and sufficient for sleep drive. An integrator of time awake, named, with an activation experiment. Bears on: [[limitations#^D2|D2]], plan phase 10, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **De 2023.** De J, Wu M, Lambatan V, Hua Y, Joiner WJ. Re-examining the role of the dorsal fan-shaped body in promoting sleep in Drosophila. *Curr Biol*, 2023.
  - link: https://doi.org/10.1016/j.cub.2023.07.043
  - kind: article
  - access: open (PMC10573663)
  - wanted for: Manipulating the dorsal fan-shaped body gave no effect on sleep that could be mapped to it, and sleep effects earlier put down to it came from the driver's expression in the ventral nerve cord. A warning before "activate the fan-shaped body, the fly sleeps" is encoded as an experiment, and a pointer to nerve cord neurons that MaleCNS contains. Bears on: experiment library, [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Wolff 2025.** Wolff T, Eddison M, Chen N, Nern A, Sundaramurthi P, Sitaraman D, Rubin GM. Cell type-specific driver lines targeting the Drosophila central complex and their use to investigate neuropeptide expression and sleep regulation. *Elife*, 2025.
  - link: https://doi.org/10.7554/eLife.104764
  - kind: article
  - access: open (PMC12005719)
  - wanted for: Split-GAL4 lines for about half of the central complex cell types, a survey of which express which neuropeptides (51 of 85 types at least one), and a screen for types whose activation changes sleep, with cell types that link the clock to the central complex. Cell type to sleep effect, and peptide identities that the transmitter table lacks. Bears on: experiment library, [[limitations#^D2|D2]], plan phase 10.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Liang 2019.** Liang X, Ho MCW, Zhang Y, Li Y, Wu MN, Holy TE, Taghert PH. Morning and Evening Circadian Pacemakers Independently Drive Premotor Centers via a Specific [[dopamine|Dopamine]] Relay. *Neuron*, 2019.
  - link: https://doi.org/10.1016/j.neuron.2019.03.028
  - kind: article
  - access: open (PMC6533154)
  - wanted for: How the clock reaches behaviour: ring neurons of the ellipsoid body show spontaneous morning and evening peaks of activity in the living fly that coincide with the bouts of locomotor activity, driven separately by the morning and evening clock cells through identified PPM3 [[dopamine]] neurons. A named path from time of day to walking, for the `time of day` channel that has nothing connected. Bears on: [[limitations#^D2|D2]], [[limitations#^D1|D1]], plan phase 10.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Reinhard 2024.** Reinhard N, Fukuda A, Manoli G, Derksen E, Saito A, Möller G, Sekiguchi M, Rieger D, et al. Synaptic connectome of the Drosophila circadian clock. *Nat Commun*, 2024.
  - link: https://doi.org/10.1038/s41467-024-54694-0
  - kind: article
  - access: open (PMC11621569)
  - wanted for: The clock network in the FlyWire connectome: about 240 clock neurons and not 150, strong connections between the two sides, indirect light input and the output pathways. The list of which connectome neurons are clock neurons, needed to find them in MaleCNS; it may have the identifiers as a table. Bears on: [[limitations#^D2|D2]], plan phase 10, harness.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Shafer 2021.** Shafer OT, Keene AC. The Regulation of Drosophila Sleep. *Curr Biol*, 2021.
  - link: https://doi.org/10.1016/j.cub.2020.10.082
  - kind: review
  - access: unknown
  - wanted for: A review of the genes and circuits that regulate fly sleep and how sleep ties to the clock, metabolism, social interaction and ageing; the way into the sleep- and wake-promoting neurons not listed here. Bears on: [[limitations#^D2|D2]], plan phase 10.
  - priority: C
  - read: abstract; found with: PubMed

### Learning and memory

- [ ] **Tully 1985.** Tully T, Quinn WG. Classical conditioning and retention in normal and mutant Drosophila melanogaster. *J Comp Physiol A*, 1985.
  - link: https://doi.org/10.1007/BF01350033
  - kind: article
  - access: unknown
  - wanted for: The standard protocol: about 150 flies in a closed chamber exposed in turn to two odours in air currents, twelve electric shock pulses with the first, then a choice between the two odours at the centre of a T-maze; typically 95% of trained flies avoid the shocked odour. The apparatus, the timing and the learning index that almost every later mushroom body paper uses, and so the assay a simulated learning experiment has to copy. Bears on: [[limitations#^D3|D3]], plan phase 9, plan phase 12 (choice chamber), experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Li 2020.** Li F, Lindsey JW, Marin EC, Otto N, Dreher M, Dempsey G, Stark I, Bates AS, et al. The connectome of the adult Drosophila mushroom body provides insights into function. *Elife*, 2020.
  - link: https://doi.org/10.7554/eLife.62576
  - kind: article
  - access: open (PMC7909955)
  - wanted for: The mushroom body in a dense connectome: new parts of the circuit, large visual input, output neurons that connect directly to descending neurons, the structure of sensory input, and the inputs to the [[dopamine]] neurons including feedback from output neurons. The wiring account to check MaleCNS's mushroom body against before a learning rule is put on it. Bears on: [[limitations#^D3|D3]], plan phase 9.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Aso 2014b.** Aso Y, Hattori D, Yu Y, Johnston RM, Iyer NA, Ngo TT, Dionne H, Abbott LF, et al. The neuronal architecture of the mushroom body provides a logic for associative learning. *Elife*, 2014.
  - link: https://doi.org/10.7554/eLife.04577
  - kind: article
  - access: open (PMC4273437)
  - wanted for: The compartment plan: 21 output neuron types with dendrites in 15 compartments along the axons of about 2,000 Kenyon cells, and 20 [[dopamine]] neuron types each projecting to one or at most two compartments. The unit a plasticity rule acts on (one [[dopamine]] type, one compartment, its output neurons), and the companion of Aso et al. 2014 already in [[references|references.md]]. Bears on: [[limitations#^D3|D3]], plan phase 9.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Handler 2019.** Handler A, Graham TGW, Cohn R, Morantte I, Siliciano AF, Zeng J, Li Y, Ruta V. Distinct [[dopamine|Dopamine]] Receptor Pathways Underlie the Temporal Sensitivity of Associative Learning. *Cell*, 2019.
  - link: https://doi.org/10.1016/j.cell.2019.05.040
  - kind: article
  - access: open (PMC9012144)
  - wanted for: The timing rule: an odour association is written or reversed trial by trial according to the timing of [[dopamine]] against the odour, with matching depression or potentiation in the mushroom body; two [[dopamine]] receptors (DopR1, DopR2) through different second messengers give the two directions. The form of a dopamine-gated rule and, it may have, the time window in seconds. Bears on: [[limitations#^D3|D3]], plan phase 9.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Honegger 2011.** Honegger KS, Campbell RA, Turner GC. Cellular-resolution population imaging reveals robust sparse coding in the Drosophila mushroom body. *J Neurosci*, 2011.
  - link: https://doi.org/10.1523/JNEUROSCI.1099-11.2011
  - kind: article
  - access: open (PMC3180869)
  - wanted for: More than 100 Kenyon cells imaged at once: odours activate sparse, distinct sets, and the sparseness holds across odour kinds and concentrations. The fraction of Kenyon cells an odour should activate, which it may have as a number; the first thing to check in the model's mushroom body before any learning. Bears on: [[limitations#^D3|D3]], plan phase 9, finding 15.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Turner 2008.** Turner GC, Bazhenov M, Laurent G. Olfactory representations by Drosophila mushroom body neurons. *J Neurophysiol*, 2008.
  - link: https://doi.org/10.1152/jn.01283.2007
  - kind: article
  - access: unknown
  - wanted for: Whole-cell recordings of Kenyon cells in the living fly: responses are highly selective; the reasons given are fast-decaying excitatory potentials, low convergence (about 10 projection neurons per Kenyon cell on average) and high firing thresholds. Physiological numbers for one cell type against the model's single neuron constants. Bears on: [[limitations#^D3|D3]], plan phase 9, B (neuron parameters), [[Q016 resting state|Q016]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Bennett 2021.** Bennett JEM, Philippides A, Nowotny T. Learning with reinforcement prediction errors in a model of the Drosophila mushroom body. *Nat Commun*, 2021.
  - link: https://doi.org/10.1038/s41467-021-22592-4
  - kind: article
  - access: open (PMC8105414)
  - wanted for: A mushroom body model in which [[dopamine]] neurons signal prediction errors using feedback from output neurons, with plasticity rules stated; an experimentally constrained version and an augmented one reproduce a broad range of conditioning and blocking experiments. Candidate rules to write as variants, and a list of the conditioning experiments a model is expected to reproduce. Bears on: [[limitations#^D3|D3]], plan phase 9, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Asis 2026.** Asis DF. Specific, cumulative and reversible odour learning in a whole-brain connectome model of Drosophila. *arXiv*, 2026.
  - link: https://doi.org/10.48550/arXiv.2611.09930
  - kind: preprint
  - access: open (arXiv)
  - wanted for: By the summary read: a whole-brain leaky integrate-and-fire model of the FlyWire connectome in which the Kenyon cell to output neuron synapses are made plastic, [[dopamine]] weakening each synapse in proportion to its Kenyon cell's firing; pairing an odour with punishment lowers the approach neurons' response to that odour and little to others; reward learning could not be tested because sugar did not recruit the reward [[dopamine]] neurons. The same step plan phase 9 describes, on the same model, by one author and not peer reviewed: worth reading for what failed. Bears on: [[limitations#^D3|D3]], plan phase 9, model.
  - data: code https://github.com/AllMites/neuroplasticfly ; archive https://doi.org/10.5281/zenodo.23017031 (address from the arXiv page as summarised; not opened)
  - priority: B
  - read: page (a summary of the arXiv abstract page); found with: alphaXiv

- [ ] **Ofstad 2011.** Ofstad TA, Zuker CS, Reiser MB. Visual place learning in Drosophila melanogaster. *Nature*, 2011.
  - link: https://doi.org/10.1038/nature10131
  - kind: article
  - access: open (PMC3169673)
  - wanted for: An arena in which flies learn to find a place by the visual surround; silencing small sets of neurons shows the ellipsoid body is needed and the mushroom body is not. A second kind of learning with another substrate, and an apparatus to copy. Bears on: [[limitations#^D3|D3]], plan phase 9, plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Booker 1981.** Booker R, Quinn WG. Conditioning of leg position in normal and mutant Drosophila. *Proc Natl Acad Sci U S A*, 1981.
  - link: https://doi.org/10.1073/pnas.78.6.3940
  - kind: article
  - access: open (PMC319689)
  - wanted for: Single flies, with or without heads, learn to hold a leg lifted to avoid shock; more than 90% of headless wild-type flies reach criterion. Operant learning that needs only the nerve cord, which MaleCNS includes and the jointed body could carry out. Bears on: [[limitations#^D3|D3]], plan phase 9, [[Q028 leg motor neurons|Q028]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Engel 2009.** Engel JE, Wu CF. Neurogenetic approaches to habituation and dishabituation in Drosophila. *Neurobiol Learn Mem*, 2009.
  - link: https://doi.org/10.1016/j.nlm.2008.08.003
  - kind: review
  - access: open (PMC2730516)
  - wanted for: A review of every habituation preparation in the fly: the giant fiber escape response, the landing response, proboscis extension, the olfactory jump, locomotor startle, the leg resistance reflex and the cleaning reflex among them. Each is a response that fades with repetition and recovers, which the model's reflexes do not; the review is the index to the rates. Bears on: [[limitations#^B10|B10]], [[limitations#^D3|D3]], [[Q018 giant fiber 130 hz|Q018]], [[limitations#^C5|C5]], experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Krashes 2009.** Krashes MJ, DasGupta S, Vreede A, White B, Armstrong JD, Waddell S. A neural circuit mechanism integrating motivational state with memory expression in Drosophila. *Cell*, 2009.
  - link: https://doi.org/10.1016/j.cell.2009.08.035
  - kind: article
  - access: open (PMC2780032)
  - wanted for: A sugar memory is shown only by hungry flies. Stimulating neuropeptide F neurons mimics hunger and brings out the memory in fed flies; the peptide's receptor is needed in six [[dopamine]] neurons of the mushroom body, and blocking those neurons releases the memory in fed flies while stimulating them suppresses it in hungry ones. Hunger as a gate on a named set of neurons, with four manipulations and their outcomes. Bears on: [[limitations#^D2|D2]], [[limitations#^D3|D3]], plan phases 9 and 10, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Modi 2020.** Modi MN, Shuai Y, Turner GC. The Drosophila Mushroom Body: From Architecture to Algorithm in a Learning Circuit. *Annu Rev Neurosci*, 2020.
  - link: https://doi.org/10.1146/annurev-neuro-080317-0621333
  - kind: review
  - access: unknown
  - wanted for: A review that sets out the operations of the mushroom body (pattern separation, convergence, plasticity) as a framework; the way into the plasticity measurements not listed here. Bears on: [[limitations#^D3|D3]], plan phase 9.
  - priority: C
  - read: abstract; found with: PubMed

### Courtship, song and aggression

- [ ] **Berg 2025.** Berg S, Beckett IR, Costa M, Schlegel P, Januszewski M, Marin EC, Nern A, Preibisch S, et al. (111 authors; last: Jefferis GS). Sexual dimorphism in the complete connectome of the Drosophila male central nervous system. *bioRxiv*, 2025.
  - link: https://doi.org/10.1101/2025.10.09.680999
  - kind: preprint
  - access: open (PMC12636603; bioRxiv)
  - wanted for: The article that describes MaleCNS, which [[references|references.md]] cites by name only: 166,691 neurons of brain and nerve cord, proofread and annotated with fruitless and doublesex expression and 11,691 types, and the first comparison of male and female brains at synaptic resolution (7,205 types the same in both, 114 dimorphic, 262 male-specific, by the part of the abstract read). Says which neurons of the simulated fly are the male's own, where courtship and aggression experiments apply. Not peer reviewed. Bears on: A (the animal), [[limitations#^L6|L6]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Kohatsu 2011.** Kohatsu S, Koganezawa M, Yamamoto D. Female contact activates male-specific interneurons that trigger stereotypic courtship behavior in Drosophila. *Neuron*, 2011.
  - link: https://doi.org/10.1016/j.neuron.2010.12.017
  - kind: article
  - access: unknown
  - wanted for: Activating fruitless neurons brings on the whole series of courtship acts in a male alone, and the start of courtship goes with activation of the P1 interneurons, the descending P2b interneurons, or both. In a tethered male, touching a foreleg tarsus to a female's abdomen gives a transient calcium rise in P1. A sensory input (contact with a female through the foreleg, whose pheromone taste cells MaleCNS has types for by Tastekin et al. 2026 in [[references|references.md]]) to a command, with the response measured. Bears on: experiment library, [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **von Philipsborn 2011.** von Philipsborn AC, Liu T, Yu JY, Masser C, Bidaye SS, Dickson BJ. Neuronal control of Drosophila courtship song. *Neuron*, 2011.
  - link: https://doi.org/10.1016/j.neuron.2011.01.011
  - kind: article
  - access: unknown
  - wanted for: Five classes of fruitless neuron that trigger or shape song: P1 and [[pIP10]] in the brain for the decision to sing, and [[dPR1]], [[vPR6]] and vMS11 in the thorax as parts of the pattern generator that times and shapes pulses. The activation outcomes behind the song entries of the MaleCNS authors' table, by cell class. Bears on: experiment library, finding 33.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Coen 2014.** Coen P, Clemens J, Weinstein AJ, Pacheco DA, Deng Y, Murthy M. Dynamic sensory cues shape song structure in Drosophila. *Nature*, 2014.
  - link: https://doi.org/10.1038/nature13131
  - kind: article
  - access: unknown
  - wanted for: Much of the variation in a male's song (when pulse, when sine) is explained by what he senses moment to moment, chiefly fast changes in visual and self-motion signals, shown with a quantitative assay, a model and circuit manipulations. A quantified rule from sensed variables to song choice that a simulated male with a simulated female could be scored on. Bears on: experiment library, [[limitations#^L4|L4]], plan phase 12 (chamber for two flies).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Calhoun 2019.** Calhoun AJ, Pillow JW, Murthy M. Unsupervised identification of the internal states that shape natural behavior. *Nat Neurosci*, 2019.
  - link: https://doi.org/10.1038/s41593-019-0533-x
  - kind: article
  - access: open (PMC7819718)
  - wanted for: A model that finds three hidden states in a courting male, each with its own mapping from the female's cues to song, and predicts song choice moment to moment; activating a pair of neurons thought to be song command neurons switches the state. A statistical description of an internal state from behaviour alone, and its data. Bears on: [[limitations#^D2|D2]], experiment library, [[limitations#^L4|L4]].
  - data: https://doi.org/10.34770/1zrh-7p66 (Princeton data repository, CC BY 4.0, with a README; contents not opened)
  - priority: B
  - read: abstract; the deposit from a search result summary; found with: PubMed

- [ ] **Arthur 2013.** Arthur BJ, Sunayama-Morita T, Coen P, Murthy M, Stern DL. Multi-channel acoustic recording and automated analysis of Drosophila courtship songs. *BMC Biol*, 2013.
  - link: https://doi.org/10.1186/1741-7007-11-11
  - kind: article
  - access: open (PMC3599446)
  - wanted for: A 32-channel song recorder and segmentation software, with over 18 hours of song from 75 males of five wild-type strains analysed: the measured features of pulse and sine song and their variation between strains. The reference values (it may have them as tables) for a song the jointed body's wing would have to produce. Bears on: F (actions), body, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ribeiro 2018.** Ribeiro IMA, Drews M, Bahl A, Machacek C, Borst A, Dickson BJ. Visual Projection Neurons Mediating Directed Courtship in Drosophila. *Cell*, 2018.
  - link: https://doi.org/10.1016/j.cell.2018.06.020
  - kind: article
  - access: unknown
  - wanted for: Males with LC10 neurons silenced cannot orient to or stay near the female and do not choose the wing on her side; LC10 responds to small moving objects. The abstract as read was cut off at the result of activating LC10 on one side. Silencing and activation outcomes for a small-target visual type, in the animal's own sex. Bears on: experiment library, [[limitations#^E2|E2]].
  - priority: B
  - read: abstract (cut off before the activation result); found with: PubMed

- [ ] **Hindmarsh Sten 2021.** Hindmarsh Sten T, Li R, Otopalik A, Ruta V. Sexual arousal gates visual processing during Drosophila courtship. *Nature*, 2021.
  - link: https://doi.org/10.1038/s41586-021-03714-w
  - kind: article
  - access: open (PMC8973426)
  - wanted for: In males courting a virtual female, the gain of [[LC10a]] neurons rises during courtship, P1 activity follows the changing intensity of pursuit and tunes that gain, and a small network model of the [[LC10a]] pathway amplified by P1 almost fully gives the male's tracking. An internal state acting as a gain on one visual pathway, with a model to compare. Bears on: [[limitations#^D2|D2]], plan phase 10, experiment library, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Chen 2002.** Chen S, Lee AY, Bowens NM, Huber R, Kravitz EA. Fighting fruit flies: a model system for the study of aggression. *Proc Natl Acad Sci U S A*, 2002.
  - link: https://doi.org/10.1073/pnas.082102599
  - kind: article
  - access: open (PMC122828)
  - wanted for: The ethogram of fighting between males, from 73 experiments and over 2,000 encounters: a 30 min pairing holds on average 27 encounters of mean 11 s, few reach the highest intensity, and a sequence analysis gives the recurring patterns. The list of actions, their rates and their transitions. Bears on: experiment library, plan phase 12 (chamber for two flies).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Cao 2026.** Cao S, Anderson DJ. Neural coordination of wing and leg movements during a terrestrial threat display. *Curr Biol*, 2026.
  - link: https://doi.org/10.1016/j.cub.2026.09.056
  - kind: article
  - access: unknown
  - wanted for: The threat display's command module, 4 to 5 AIP (CL062) neurons, mapped into the male fly connectome (the abstract's words; presumably MaleCNS) with driver lines for four of its main targets: two descending neurons that act together for the wing movements, and two interneurons that act against each other to pattern several descending neurons for the leg movements. A command and its targets named in a male connectome, with activation outcomes. Bears on: experiment library, harness.
  - priority: B
  - read: abstract; found with: PubMed

### Navigation, exploration and the standard assays

- [ ] **Kim 2017.** Kim IS, Dickinson MH. Idiothetic Path Integration in the Fruit Fly Drosophila melanogaster. *Curr Biol*, 2017.
  - link: https://doi.org/10.1016/j.cub.2017.06.026
  - kind: article
  - access: unknown
  - wanted for: A hungry fly that finds a drop of food leaves and returns to it again and again; it does so without visual, olfactory or pheromonal cues, and keeps searching round the original place after the food is moved. A random search with the measured locomotor statistics does not reproduce it. A behaviour that needs a memory lasting minutes, with trajectories to compare, in a large arena to copy. Bears on: [[limitations#^D2|D2]], [[limitations#^D3|D3]], [[limitations#^C5|C5]], plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Corfas 2019.** Corfas RA, Sharma T, Dickinson MH. Diverse Food-Sensing Neurons Trigger Idiothetic Local Search in Drosophila. *Curr Biol*, 2019.
  - link: https://doi.org/10.1016/j.cub.2019.03.004
  - kind: article
  - access: open (PMC6532790)
  - wanted for: The same local search started by optogenetic activation of several kinds of food-sensing neuron, stronger in starved flies, centred on the place of the fictive food even in a constrained maze, and also in tethered flies on a ball. The local search as an activation experiment: which sensory neurons, what the path then looks like. Bears on: experiment library, [[limitations#^D2|D2]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Soibam 2012.** Soibam B, Mann M, Liu L, Tran J, Lobaina M, Kang YY, Gunaratne GH, Pletcher S, Roman G. Open-field arena boundary is a primary object of exploration for Drosophila. *Brain Behav*, 2012.
  - link: https://doi.org/10.1002/brb3.36
  - kind: article
  - access: open (PMC3345355)
  - wanted for: A fly put in a new open arena is very active at first, then settles to a lower steady activity, and spends most of its time at the edge. Arenas of other shapes show this is a preference for the boundary and not wall-touching or fear of the centre, and the fall in activity needs sight of the edge. The open-field protocol, the time course of activity and the share of time at the wall. Bears on: [[limitations#^D1|D1]], plan phase 12 (open field), experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Colomb 2012.** Colomb J, Reiter L, Blaszkiewicz J, Wessnitzer J, Brembs B. Open source tracking and analysis of adult Drosophila locomotion in Buridan's paradigm with and without visual targets. *PLoS One*, 2012.
  - link: https://doi.org/10.1371/journal.pone.0042247
  - kind: article
  - access: open (PMC3415391)
  - wanted for: Buridan's paradigm (a wing-clipped fly on a platform walking between two visual targets it cannot reach) with open tracking and analysis software that extracts eleven metrics of the path, and chance values from computer-generated paths. A standard assay with defined metrics to compute on a simulated fly's path. Bears on: plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Simon 2010.** Simon JC, Dickinson MH. A new chamber for studying the behavior of Drosophila. *PLoS One*, 2010.
  - link: https://doi.org/10.1371/journal.pone.0008793
  - kind: article
  - access: open (PMC2811731)
  - wanted for: The design of a shallow chamber that keeps flies in one layer for video tracking (from memory, the chamber of the Fly Bowl screen). It should have the dimensions and materials, which the abstract does not give. Needed to copy the apparatus of the largest behaviour dataset. Bears on: plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Green 2019.** Green J, Vijayan V, Mussells Pires P, Adachi A, Maimon G. A neural heading estimate is compared with an internal goal to guide oriented navigation. *Nat Neurosci*, 2019.
  - link: https://doi.org/10.1038/s41593-019-0444-x
  - kind: article
  - access: open (PMC7688015)
  - wanted for: Tethered walking flies hold a straight course at a chosen angle for hundreds of body lengths, and this depends on the heading neurons of the central complex; rotating the neural heading estimate makes the fly slow and turn to restore it. A quantified innate navigation behaviour with a perturbation and its outcome. Bears on: experiment library, [[limitations#^D1|D1]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Álvarez-Salvado 2018.** Álvarez-Salvado E, Licata AM, Connor EG, McHugh MK, King BM, Stavropoulos N, Victor JD, Crimaldi JP, Nagel KI. Elementary sensory-motor transformations underlying olfactory navigation in walking fruit-flies. *Elife*, 2018.
  - link: https://doi.org/10.7554/eLife.37815
  - kind: article
  - access: open (PMC6103744)
  - wanted for: A wind tunnel assay for walking flies with controlled odour: odour gives an upwind run while it lasts and a local search when it ends; wind orientation needs the antennal mechanoreceptors; the dependence on odour intensity and history is measured, and a navigation model reproduces the paths. An apparatus to copy, the response functions and a model to compare. Bears on: plan phase 12 (wind tunnel), experiment library, [[limitations#^L4|L4]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Simões 2021.** Simões JM, Levy JI, Zaharieva EE, Vinson LT, Zhao P, Alpert MH, Kath WL, Para A, Gallio M. Robustness and plasticity in Drosophila heat avoidance. *Nat Commun*, 2021.
  - link: https://doi.org/10.1038/s41467-021-22322-w
  - kind: article
  - access: open (PMC8024383)
  - wanted for: Escape turns away from heat need the hot receptor neurons of the antenna; in steep gradients the turn's direction is set by a difference of 0.1 to 1 °C between the antennae; a two-sensor vehicle model approximates the behaviour, and where real flies depart from it is described. A quantified orienting behaviour for the heat source of the environment library. Bears on: plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### Predators and threats

- [ ] **Parigi 2019.** Parigi A, Porter C, Cermak M, Pitchers WR, Dworkin I. The behavioral repertoire of Drosophila melanogaster in the presence of two predator species that differ in hunting mode. *PLoS One*, 2019.
  - link: https://doi.org/10.1371/journal.pone.0216860
  - kind: article
  - access: open (PMC6544228)
  - wanted for: What flies do with a zebra jumping spider (an active hunter) and a Chinese mantid (an ambush predator) present: abdominal lifting, stopping and retreat become more frequent, and the abstract goes on to contrast the two predators. It says the fly's natural predators and its defences are otherwise undocumented. Two predator policies and the fly's observed responses to each. Bears on: plan phase 12 (predators), experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Chai 2025.** Chai CM, Morrow CM, Parikh DD, Von Reyn CR, Leonardo A, Card GM. Shorter-duration escapes driven by Drosophila giant interneurons promote survival during predation. *Proc Biol Sci*, 2025.
  - link: https://doi.org/10.1098/rspb.2024.1724
  - kind: article
  - access: open (PMC12115834)
  - wanted for: Flies with the giant fibers silenced, set against normal flies in an arena with wild-caught damselflies, survive less; the damselflies' attack paths show the silenced flies are caught at some attack speeds and distances that normally allow escape. A real predator's approach measured, and a silencing experiment with a whole-animal outcome for the escape the project already tests without the giant fiber. Bears on: experiment library (`escape-without-the-giant-fiber`), [[Q018 giant fiber 130 hz|Q018]], plan phase 12.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Combes 2012.** Combes SA, Rundle DE, Iwasaki JM, Crall JD. Linking biomechanics and ecology through predator-prey interactions: flight performance of dragonflies and their prey. *J Exp Biol*, 2012.
  - link: https://doi.org/10.1242/jeb.059394
  - kind: article
  - access: unknown
  - wanted for: More than 2,500 predation trials of dragonflies on flying fruit flies and 50 high-speed films of both: flies rarely respond to the approaching dragonfly and rarely succeed when they do; their routine erratic turns defeat more attacks than evasive manoeuvres. How an aerial predator approaches and what saves a flying fly. Bears on: plan phase 12 (predators).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ebrahim 2015.** Ebrahim SA, Dweck HK, Stökl J, Hofferberth JE, Trona F, Weniger K, Rybak J, Seki Y, et al. Drosophila Avoids Parasitoids by Sensing Their Semiochemicals via a Dedicated Olfactory Circuit. *PLoS Biol*, 2015.
  - link: https://doi.org/10.1371/journal.pbio.1002318
  - kind: article
  - access: open (PMC4687525)
  - wanted for: Adults avoid places that smell of Leptopilina wasps through one olfactory receptor neuron type (Or49a and Or85f), tuned to the wasp odours iridomyrmecin, actinidine and nepetalactol, with projection neurons to a part of the lateral horn tied to avoidance. A threat described as an odour with its receptor neurons, the form the environment library needs. Bears on: plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

### Ageing, temperature and rearing

- [ ] **Overman 2022.** Overman KE, Choi DM, Leung K, Shaevitz JW, Berman GJ. Measuring the repertoire of age-related behavioral changes in Drosophila melanogaster. *PLoS Comput Biol*, 2022.
  - link: https://doi.org/10.1371/journal.pcbi.1009867
  - kind: article
  - access: open (PMC8903287)
  - wanted for: The full behaviour map as a function of age: the repertoire changes with age differently in the two sexes while its stereotypy and complexity stay much the same, and the changes fit a change in the overall energy budget. Says how far the age of the flies in a reference dataset matters. Bears on: [[limitations#^D5|D5]].
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Carey 2006.** Carey JR, Papadopoulos N, Kouloussis N, Katsoyannos B, Müller HG, Wang JL, Tseng YK. Age-specific and lifetime behavior patterns in Drosophila melanogaster and the Mediterranean fruit fly, Ceratitis capitata. *Exp Gerontol*, 2006.
  - link: https://doi.org/10.1016/j.exger.2005.09.014
  - kind: article
  - access: open (PMC2387245)
  - wanted for: Single flies of both sexes scored every 10 min for two hours a day from eclosion to death for walking, preening, feeding, flying and resting. A hand-scored time budget over the whole life, the plainest statement of how a fly divides its time. Bears on: [[limitations#^D1|D1]], [[limitations#^D5|D5]], finding 33.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Soto-Padilla 2018.** Soto-Padilla A, Ruijsink R, Sibon OCM, van Rijn H, Billeter JC. Thermosensory perception regulates speed of movement in response to temperature changes in Drosophila melanogaster. *J Exp Biol*, 2018.
  - link: https://doi.org/10.1242/jeb.174151
  - kind: article
  - access: unknown
  - wanted for: [[walking speed|Walking speed]] against temperature in an arena where temperature is changed quickly: in wild-type flies speed follows models of enzyme kinetics, yet mutants of a thermosensory receptor in the brain do not respond at all, so the change is a response and not only physiology. The curve an experimenter must match to compare speeds measured at different temperatures. Bears on: [[limitations#^D5|D5]], G (reduced body speed).
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Li 2021.** Li W, Wang Z, Syed S, Lyu C, Lincoln S, O'Neil J, Nguyen AD, Feng I, Young MW. Chronic social isolation signals starvation and reduces sleep in Drosophila. *Nature*, 2021.
  - link: https://doi.org/10.1038/s41586-021-03837-0
  - kind: article
  - access: open (PMC8429171)
  - wanted for: Flies kept alone for long sleep less and eat more, through peptidergic columnar neurons of the fan-shaped body; activating those neurons makes a short isolation act like a long one. How a fly was housed changes its baseline, so a reference dataset's housing has to be known; and a named set of neurons for a slow state. Bears on: [[limitations#^D5|D5]], [[limitations#^D2|D2]], plan phase 10.
  - priority: B
  - read: abstract; found with: PubMed

### Latencies of whole behaviours, and what ends a flight

- [ ] **Card 2008b.** Card G, Dickinson MH. Visually mediated motor planning in the escape response of Drosophila. *Curr Biol*, 2008.
  - link: https://doi.org/10.1016/j.cub.2008.07.094
  - kind: article
  - access: unknown
  - wanted for: High-speed film of escapes from a looming stimulus: about 200 ms before take-off the fly begins postural adjustments that set the direction of the jump away from the stimulus, and these depend on its starting posture. A time course of a whole behaviour (not the article of the same authors and year already in [[references|references.md]]), and the measured basis of escape direction. Bears on: [[Q030 the tick|Q030]], [[Q008 escape direction|Q008]], [[limitations#^L8|L8]].
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **[[von Reyn 2014]].** von Reyn CR, Breads P, Peek MY, Zheng GZ, Williamson WR, Yee AL, Leonardo A, Card GM. A spike-timing mechanism for action selection. *Nat Neurosci*, 2014.
  - link: https://doi.org/10.1038/nn.3741
  - kind: article
  - access: unknown
  - wanted for: A looming stimulus gives either a long escape sequence that starts stable flight or a short one that gives up stability for speed, and which one is decided by when the giant fiber spikes relative to the parallel pathways, recorded in the fly. Durations of both sequences (it should have them in the text) and a rule that depends on timing finer than a 20 ms tick. Bears on: [[Q030 the tick|Q030]], [[limitations#^K1|K1]], [[limitations#^K2|K2]], [[Q018 giant fiber 130 hz|Q018]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Williamson 2018.** Williamson WR, Peek MY, Breads P, Coop B, Card GM. Tools for Rapid High-Resolution Behavioral Phenotyping of Automatically Isolated Drosophila. *Cell Rep*, 2018.
  - link: https://doi.org/10.1016/j.celrep.2018.10.048
  - kind: article
  - access: unknown
  - wanted for: The apparatus (FlyPEZ) that releases one fly at a time, tracks it and shows it a looming stimulus on a spherical display; used to model the input-output function of directional escape take-offs and to find a millisecond-scale change from silencing one visual projection neuron type. The apparatus to copy for the escape assay, and a silencing result stated in milliseconds. Bears on: [[Q030 the tick|Q030]], plan phase 12, experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Bath 2014.** Bath DE, Stowers JR, Hörmann D, Poehlmann A, Dickson BJ, Straw AD. FlyMAD: rapid thermogenetic control of neuronal activity in freely walking Drosophila. *Nat Methods*, 2014.
  - link: https://doi.org/10.1038/nmeth.2973
  - kind: article
  - access: unknown
  - wanted for: Neurons of a freely walking fly activated or silenced within seconds or fractions of a second by a targeted laser; shown on neurons for locomotion, vision and courtship, and used to find different timing between activation and song for two cell types linked to song. It should have latencies from activation of named neurons to the start of the behaviour. Bears on: [[Q030 the tick|Q030]], [[limitations#^L8|L8]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Bhandawat 2010.** Bhandawat V, Maimon G, Dickinson MH, Wilson RI. Olfactory modulation of flight in Drosophila is sensitive, selective and rapid. *J Exp Biol*, 2010.
  - link: https://doi.org/10.1242/jeb.040402
  - kind: article
  - access: open (PMC2956223)
  - wanted for: In tethered flight an odour raises wingbeat frequency and turns the fly upwind; the change can begin within about 85 ms of the start of olfactory transduction, and a handful of spikes in one receptor neuron type is enough. A behavioural latency for smell and the number of spikes that suffices. Bears on: [[Q030 the tick|Q030]], [[limitations#^L4|L4]], experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **van Breugel 2014.** van Breugel F, Dickinson MH. Plume-tracking behavior of flying Drosophila emerges from a set of distinct sensory-motor reflexes. *Curr Biol*, 2014.
  - link: https://doi.org/10.1016/j.cub.2013.12.023
  - kind: article
  - access: unknown
  - wanted for: Over 70 hours of free flight in a wind tunnel set against each fly's odour experience: three reflexes, each with its delay, the first 190 ± 75 ms after meeting the plume (the abstract as read was cut off there). Latencies of whole behaviours in free flight and a wind tunnel protocol. Bears on: [[Q030 the tick|Q030]], plan phase 12 (wind tunnel).
  - priority: B
  - read: abstract (first part); found with: PubMed

- [ ] **DeAngelis 2020.** DeAngelis BD, Zavatone-Veth JA, Gonzalez-Suarez AD, Clark DA. Spatiotemporally precise optogenetic activation of sensory neurons in freely walking Drosophila. *Elife*, 2020.
  - link: https://doi.org/10.7554/eLife.54183
  - kind: article
  - access: open (PMC7198233)
  - wanted for: Brief optogenetic activation of touch bristle neurons or sweet taste neurons on a single leg or body region of a walking fly, with the change in walking and [[interleg coordination|limb coordination]] that follows; the two have opposite effects on turning. The stimulus is one the harness can give (one leg's cells), and the response is a time course. Bears on: [[Q030 the tick|Q030]], [[Q010 touch turns the fly|Q010]], [[Q005 one sided sugar response|Q005]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Sui 2026.** Sui XW, Yi JJ, Zhou Y, Wang YL, Zhang X, Tu Y, Cao LH, Luo DG. Motor neurons organize Drosophila feeding sequences via a disinhibitory cascade. *Nat Neurosci*, 2026.
  - link: https://doi.org/10.1038/s41593-026-02412-y
  - kind: article
  - access: unknown
  - wanted for: Four feeding motor neurons recorded at once in a feeding fly: food starts rhythmic firing in a leading motor neuron, whose [[glutamate]] excites its muscle and disinhibits a premotor neuron, which recruits the next, a wave that passes down the chain with millisecond precision and does not depend on the pumping rate. Firing patterns and timing of the pump's motor neurons. Bears on: [[Q025 pump rate|Q025]], [[Q030 the tick|Q030]], F (actions).
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Getting 1971.** Peter A. Getting. The sensory control of motor output in fly proboscis extension. *Journal of Comparative Physiology A*, 1971.
  - link: https://consensus.app/papers/details/w:c91623fc-cf4d-4393-ab32-5d56351e8b0e/?utm_source=claude_desktop
  - kind: article
  - access: unknown
  - wanted for: In the blowfly Phormia regina, not Drosophila (no Drosophila measurement of this was found): sugar on one labellar hair, with the sensory spikes and the spikes of the proboscis extensor muscle both recorded. Extension is triggered by summation of sensory spikes over 20 ms after the first; the motor response's length depends on sensory rate and duration; the response habituates. The only source found for the time from taste spikes to the proboscis motor output. No DOI was returned. Bears on: [[Q030 the tick|Q030]], [[limitations#^B10|B10]].
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Manjila 2019.** Manjila SB, Kuruvilla M, Ferveur JF, Sane SP, Hasan G. Extended Flight Bouts Require Disinhibition from GABAergic Mushroom Body Neurons. *Curr Biol*, 2019.
  - link: https://doi.org/10.1016/j.cub.2018.11.070
  - kind: article
  - access: unknown
  - wanted for: How long a flight bout lasts is set by a chain: [[octopamine]] neurons of the subesophageal zone excite PAM [[dopamine]] neurons, which inhibit GABAergic output neurons of the mushroom body; blocking the first two or activating the last shortens flight bouts. The nearest thing found to "what keeps a flight going", with three manipulations and their outcomes. Bears on: [[Q020 alarm and landing|Q020]], [[limitations#^D4|D4]], [[limitations#^C5|C5]], experiment library.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Liessem 2025.** Liessem S, Asinof SK, Nern A, Sumathipala M, Rogers E, Erginkaya M, Dallmann CJ, Card GM, Ache JM. Parallel neuronal ensembles control behavior across sensorimotor levels in Drosophila. *bioRxiv*, 2025.
  - link: https://doi.org/10.64898/2025.12.13.693955
  - kind: preprint
  - access: open (PMC12724718; bioRxiv)
  - wanted for: The whole feedforward pathway for landing in a whole-CNS connectome, from visual feature detectors through a dedicated set of descending neurons to a premotor circuit, kept apart at every level from the take-off pathway though both read the same visual feature; and a scheme of descending neurons as overlapping ensembles. The landing neurons and their inputs, for the test the ticket proposes. Not peer reviewed. Bears on: [[Q020 alarm and landing|Q020]], [[Q002 leg contact and flight|Q002]], [[limitations#^D4|D4]], harness, experiment library.
  - priority: B
  - read: abstract; found with: Consensus

### Not found

- A deposit of the videos or the behaviour-space data of Berman 2014 (110 flies, an hour each): a web search found the article and its arXiv copy and no repository.
- A table of effects per line for Cande 2018: the Dryad deposit found holds movies only.
- The Zenodo record for Geissmann 2019: a search result says raw video for 19 flies is on Zenodo; the record was not located.
- A download page for the Fly-vs-Fly dataset (pairs of flies, about 22 hours, 10 social actions, annotated). The paper is Eyjolfsdottir and colleagues, "Detecting Social Actions of Fruit Flies", ECCV 2014 (doi:10.1007/978-3-319-10605-2_50, checked at Crossref); the files were not found.
- Tracking data from the Janelia four-arm olfactory arena used for learning screens (Aso and Rubin): a search found image data at the split-GAL4 site and no behaviour deposit.
- The latency of proboscis extension to sugar in Drosophila, in milliseconds: no abstract found states it. Getting 1971 is the blowfly.
- A collection of firing rates of identified neurons in a resting fly ([[Q016 resting state|Q016]]'s first next step): not found as such; the whole-brain sources listed are calcium imaging.
- Any study showing that a fading alarm or arousal ends a flight ([[Q020 alarm and landing|Q020]]): not found.
- Trimarchi and Schneiderman on flight initiation by visual and olfactory stimuli, with latencies (from memory: two articles of the 1990s); a PubMed author and title search returned nothing.
- Dethier's account of the fed fly's "dance", the local search after sugar (from memory: the blowfly, 1950s to 1970s); not searched for by name and not confirmed.
- Götz and Biesinger 1985 on centrophobism, and Bastock and Manning 1955 on the courtship sequence (both from memory); not searched for by name and not confirmed.
- "Drosophila are hosts to the first described parasitoid wasp of adult flies" (Moore et al. 2024, Nature, by the Consensus index): a PubMed title search returned nothing and no DOI was obtained.
- A table giving, for an undisturbed fly, the fraction of time in each behaviour: no abstract gives one. The [[McKenzie-Smith 2025]] files should allow it to be computed.

### Notes for the reviewer

- **The reference for "a fly left alone" exists as data.** [[McKenzie-Smith 2025]] deposits pose and behaviour labels for 47 flies over up to 7 days each, with the time of lights on and off. A time budget, bout length distributions and a transition matrix by time of day can be computed from it and used as the target the simulated fly is scored against. Maesani 2015 adds a small deposited set for flies deprived of sensory input, and Carey 2006 a hand-scored lifetime budget. Qiao 2018 gives one number to hold against finding 33: about 13% of waking time grooming.
- **What is public from the screens, exactly.** [[Robie 2017]]: a MATLAB file of line-level statistics for 2,205 GAL4 lines (about 203 statistics a line), linked from the BABAM guide; the lines are broad, so each result is about a set of neurons that has to be worked out from the line's expression, and the files were not opened here. Cande 2018: movies only (2.21 GB); the cell type to behaviour table would have to be taken from the article's figures and supplement. Harris 2015 and Soffers 2025 give behaviour by nerve cord hemilineage, which is usable directly only if the MaleCNS neuron table carries hemilineage (not checked here). Wu 2016, Dolan 2019 and Lau 2021 give cell type or line to behaviour in the text. Zung 2025 is the key from a published descending neuron line to a connectome type. No source found offers a single downloadable table of "cell type, manipulation, behaviour, effect size".
- **[[Q016 resting state|Q016]] has three new leads.** [[Li 2026]] (preprint) fits a FlyWire-constrained whole-brain model to recordings of spontaneous activity and reports that a sparse set of inhibitory hub neurons sustains it. [[Dallmann 2026]] (preprint) describes central brain neurons that start walking and carry a graded "walking drive". Maesani 2015 gives data and a fluctuation model for the timing of bouts. None gives firing rates of named neurons at rest; that part of the ticket's next step probably has to be assembled from single cell type papers in the other topics' lists.
- **[[Q020 alarm and landing|Q020]]: nothing found supports a fading alarm that ends flight.** What was found is about what keeps flight going (Manjila 2019: [[octopamine]] to [[dopamine]] to GABAergic mushroom body output neurons sets bout length) and a separate, dedicated landing pathway (Liessem 2025). The ticket may be better put as "what maintains the flight state, and what removes it". For lasting states in general the best-described cells are in the male's courtship and aggression system (Hoopfer 2015; Jung 2020: P1 starts a state that pCd neurons hold for minutes), and MaleCNS, being male, has them.
- **[[Q030 the tick|Q030]]: latencies read in abstracts.** Odour to a change in flight, within about 85 ms (Bhandawat 2010). First reflex after meeting an odour plume in free flight, 190 ± 75 ms (van Breugel 2014). Postural adjustments begin about 200 ms before an escape take-off (Card 2008b). Blowfly proboscis extension is triggered by summation over 20 ms after the first taste spike (Getting 1971). [[dopamine|Dopamine]] hyperpolarises sleep-promoting neurons within tens of milliseconds and changes their excitability within minutes (Pimentel 2016). [[von Reyn 2014]], Bath 2014 and Williamson 2018 should hold more in their text.
- **Sleep experiments need care before encoding.** De 2023, and Jones et al. 2023 (PLoS Biol, doi:10.1371/journal.pbio.3002012, abstract read, not listed), report that the sleep effect of the usual dorsal fan-shaped body driver comes from neurons outside it, in the ventral nerve cord. Pimentel 2016 and the driver-based literature should be read with that.
- **Two classics are already held.** The user's PDFs in `meta/research/paper/` are Quinn, Harris and Benzer 1974 (PNAS 71:708-12, doi:10.1073/pnas.71.3.708, PMID 4207071, PMC388082) and Tempel, Bonini, Dawson and Quinn 1983 (PNAS 80:1482-6, doi:10.1073/pnas.80.5.1482, PMID 6572401, PMC393622); citation details from PubMed. They are not listed above because nothing has to be fetched.
- **Berg 2025 fills a gap in [[references|references.md]]**, which cites the MaleCNS article by name only: the PubMed record is the bioRxiv preprint (PMID 41279223).
- **Others are doing the project's next steps on the same model, in preprints.** Asis 2026 (listed) adds a learning rule to a whole-brain LIF model; Xi and Chen 2025 (bioRxiv, doi:10.64898/2025.12.14.694122, abstract read, not listed) simulate escape suppressing feeding and grooming on FlyWire and name the neurons; Jacobs 2024 (listed) checks connectome simulations of the sugar pathway against optogenetics. Each is a place to see how a whole-brain model was tested against the fly.
- **Found, abstract read, and left out to keep the list to what will be fetched** (a second pass could take them): Berman, Bialek and Shaevitz 2016 (PNAS, hierarchy of behaviour over time); Katsov and colleagues 2017 (eLife, structure of walking); Gattuso and colleagues 2025 (PNAS, a model of locomotor statistics); Maye and colleagues 2007 (PLoS One, order in spontaneous flight turns); Ferris, Green and Maimon 2018 (Curr Biol, spontaneous flight turns abolished by silencing while visual turns remain); Mueller and colleagues 2019 and Zhang, Guo and Simpson 2020 (grooming rules); Cheriyamkunnel and colleagues 2021 (feeding before courtship, tyramine); Lebestky and colleagues 2009 (startle arousal); Zhang, Rogulja and Crickmore 2016 and 2019 (mating drive); Deutsch and colleagues 2020 (a persistent state in females); Bidaye and colleagues 2014 and 2020 (backward and forward walking commands); Braun and colleagues 2024 and Aymanns and colleagues 2022 (descending neuron populations); Sterne and colleagues 2021, Rubin and Aso 2024, Shuai and colleagues 2025 and Meissner and colleagues 2025 (driver line collections); Pool and colleagues 2014, Shiu and colleagues 2022, Münch and colleagues 2022, Lin and colleagues 2014, Albin and colleagues 2015, Ja and colleagues 2007 and Corrales-Carvajal and colleagues 2016 (feeding and thirst); Huber and colleagues 2004, Wiggin and colleagues 2020, Abhilash and colleagues 2026, van Alphen and colleagues 2013, Tainton-Heap and colleagues 2021, Raccuglia and colleagues 2019 and 2025, Guo and colleagues 2016, Flourakis and colleagues 2015, Sheeba and colleagues 2008, Shafer and colleagues 2022 and Vanin and colleagues 2012 (sleep and clock); Tully and colleagues 1994, Krashes and Waddell 2008, Takemura and colleagues 2017, Owald and colleagues 2015, Berry and colleagues 2018, Felsenberg and colleagues 2017, Gkanias and colleagues 2022, Jiang and Litwin-Kumar 2021, Abdelrahman and colleagues 2021, Siegel and Hall 1979, Keleman and colleagues 2012, Wustmann and colleagues 1996, Duerr and Quinn 1982 (learning); Shiozaki and colleagues 2024, Roemschied and colleagues 2023, Clowney and colleagues 2015, Dankert and colleagues 2009, Asahina and colleagues 2014, Duistermars and colleagues 2018, Chiu and colleagues 2021, Markow and Hanson 1981 (courtship and aggression); Behbahani and colleagues 2021, Titova and colleagues 2023, Besson and Martin 2005, Valente and colleagues 2007, Steck and colleagues 2012, Sayeed and Benzer 1996, Giraldo and colleagues 2018 (navigation and assays); de la Flor and colleagues 2017, Muijres and colleagues 2014 (threats); Fotowat and colleagues 2009, Schwarz and colleagues 2017 (escape and proboscis timing). The search log with their PubMed records is `(a scratch file, not kept)
- **How the entries were checked.** PubMed records were read through NCBI's E-utilities with a small script (the same database as the PubMed tool, in a compact form); abstracts were read in full for most entries and in their first 600 to 900 characters for the rest; where the part read stopped short of a point, the entry says so or says "may have" or "should have". Every DOI in this file was looked up on 2026-11-16 at Crossref, or at the DOI resolver for the dataset and arXiv DOIs, and each resolved to the same first author and title. bioRxiv DOIs with the prefix 10.64898 are as the tools returned them. Consensus was called seven times.
- **Thin places.** Natural predators and the fly's behaviour outside the laboratory: few sources, and Parigi 2019 says as much. Behavioural latencies stated as numbers: scattered, mostly inside methods and figures. Published time budgets: old and hand-scored until the 2025 dataset.
