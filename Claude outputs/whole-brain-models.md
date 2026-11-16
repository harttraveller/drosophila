## Whole-brain models, the resting brain, and how such models are validated

### Whole-brain and whole-nervous-system models built on the adult fly connectomes

- [ ] **Minnick 2026.** Minnick JR, Gonzalez-Ferrer J, Geng J, Eshraghian JK, Mostajo-Radji MA, Haussler D, Teodorescu M. Sensorimotor behaviour from an untrained brain-and-nerve-cord connectome. *arXiv*, 2026.
  - link: <https://www.alphaxiv.org/abs/2610.33881>
  - kind: preprint
  - access: open (arXiv; PMC13738919)
  - wanted for: The nearest published thing to this project: one brain-and-cord connectome run as a spiking network of 172,433 neurons with a published brain model's untuned parameters, alone and inside a simulated body, with two fixed rules joining them (odours and looming drive sensory neurons, motor neurons move the legs). The abstract gives numbers to compare against: a signal reaches the motor neurons a pathway is known to drive when the pathway supplies about 2% or more of their input; 95% of odour sources reached, against 18% for a rewiring that keeps each neuron's connection counts and signs. It may say how the authors kept the network out of saturation, and which connectome it is (the abstract does not name it). Bears on: Q014, Q016, Q028, C1, H1, L5, model, experiment library.
  - priority: A
  - read: abstract; found with: PubMed, alphaXiv

- [ ] **Li 2026.** Li Q, Ping W, Zhang K, Wang C. Connectome-constrained modeling identifies neurons and synapses that sustain spontaneous activity in Drosophila. *bioRxiv*, 2026.
  - link: <https://doi.org/10.64898/2026.08.21.745055>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: A FlyWire whole-brain model fitted to calcium recordings of spontaneous activity in head-fixed flies. The abstract says the fitted model shows lognormal synaptic weights, scale-free avalanches and short intrinsic time constants in visual cells, and that a sparse set of inhibitory hub neurons and their reciprocal synapses with excitatory partners is necessary and sufficient to sustain resting-state activity. Wanted for what a resting state of the model should look like and what sustains it; may name the hub neurons and the recordings fitted to. Bears on: Q016, Q014, B8, C4, model.
  - priority: A
  - read: abstract; found with: Consensus, bioRxiv

- [ ] **An 2026.** Donggyu An. How sparse can a fly-brain model be? Connection strength, wiring placement, network state and task jointly determine function-preserving compression of the Drosophila connectome. *bioRxiv*, 2026.
  - link: <https://consensus.app/papers/details/w:59f4e77f-2693-4688-bc8d-8f8158683627/?utm_source=claude_desktop>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Works inside the Shiu et al. model: removes connections by six rules and measures what is kept of three validated circuits (sugar-evoked proboscis extension, its suppression by bitter, grooming pathway specificity), in "silent and spontaneously active network states". Wanted for how a spontaneously active state of the published model was made, and for a ready list of the model's validated behaviours with a measure of each. Bears on: Q016, Q014, L3, C3, model, experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Pugliese 2026.** Pugliese SM, Chou GM, Abe ETT, Turcu D, Lancaster JK, Tuthill JC, Brunton BW. Connectome simulations identify a central pattern generator for fly walking. *Nature*, 2026.
  - link: <https://doi.org/10.1038/s41586-026-11195-y>
  - kind: article
  - access: unknown
  - wanted for: Dynamic simulations of the nerve cord connectomes. A computational activation screen of descending neurons finds DNg100 the strongest driver of rhythmic leg motor activity; pruning leaves a three-neuron rhythm generator (one inhibitory, two excitatory) that is necessary and sufficient in four connectome datasets; a second pathway (DNb08) was predicted and confirmed with optogenetics in behaving flies. Wanted for how neuron and synapse parameters were chosen for a cord model, for the leg motor rhythm to expect when DNg100 is driven, and for the DNb08 experiment as a test. Bears on: Q028, G1, H1, D1, model, experiment library.
  - data: preprint with the same content, open: https://doi.org/10.1101/2025.09.12.675944 (PMC13142387)
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Liessem 2026.** Liessem S, Dahlhoff S, Iqbal FM, Palacios-Muñoz A, Cascino-Milani F, Volk H, Erginkaya M, Diniz AM, Gorostiza EA, Büschges A, et al. Control of walking direction by descending and dopaminergic neurons in Drosophila. *Curr Biol*, 2026.
  - link: <https://doi.org/10.1016/j.cub.2026.06.045>
  - kind: article
  - access: unknown
  - wanted for: In vivo electrophysiology of moonwalker descending neurons (antennal touch turns walking from forward to backward) and of dopaminergic "DopaMeander" neurons (drive forward walking with more turning; single-neuron activity follows turning to the same side); models in which their activity predicts parameters of spontaneous walking; both are gated out during flight. Wanted for recorded rates of named walking neurons in standing and walking flies, and for a state gate that the model lacks. Bears on: Q016, Q010, D1, D4, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Pospisil 2024.** Pospisil DA, Aragon MJ, Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Costa M, Eichler K, et al. The fly connectome reveals a path to the effectome. *Nature*, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07982-0>
  - kind: article
  - access: open (PMC11446844)
  - wanted for: A method for learning a causal, linear dynamical model of the whole fly brain from optogenetic perturbations with the connectome as a prior; tested against connectome-based linear and more biophysical simulations. Its analysis of the connectome proposes that whole-brain dynamics come from many small circuits acting largely independently. Wanted for the linear analysis as a cheap predictor of which loops dominate (the runaway), and for how a whole-brain model could be checked by perturbation. Bears on: Q014, B7, L3, model.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lappalainen 2024.** Lappalainen JK, Tschopp FD, Prakhya S, McGill M, Nern A, Shinomiya K, Takemura SY, Gruntman E, Macke JH, Turaga SC. Connectome-constrained networks predict neural activity across the fly visual system. *Nature*, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07939-3>
  - kind: article
  - access: open (PMC11525180)
  - wanted for: A network with the measured connectivity of the optic lobe motion pathways and unknown single-neuron and synapse parameters, the parameters found by training on a motion task; a web result says its predictions agreed with measurements across 26 studies. Wanted as the worked example of graded (non-spiking) early vision on a connectome, and as a possible replacement for injecting motion at T4 and T5. Bears on: E1, E3, E5, B2, Q009, Q023, model.
  - data: https://github.com/TuragaLab/flyvis
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **flyvis.** TuragaLab. flyvis: a connectome-constrained deep mechanistic network model of the fruit fly visual system in PyTorch, with pretrained models. *GitHub repository and PyPI package (flyvis 1.2.0)*.
  - link: <https://github.com/TuragaLab/flyvis>
  - kind: code
  - access: open (GitHub)
  - wanted for: The official code and pretrained models of Lappalainen et al. 2024. Wanted to read which cell types and parameters the model has, and to produce reference responses of lamina, medulla and T4/T5 cells to the stimuli the simulated eye gives. Bears on: E1, E3, Q009, Q023, model.
  - priority: B
  - read: page (search result of the repository page); found with: WebSearch

- [ ] **Higuchi 2022.** Kaoruko Higuchi et al. High performance, large-scale multi-compartment Hodgkin-Huxley simulation of Drosophila’s whole-brain neural circuit model. *bioRxiv*, 2022.
  - link: <https://consensus.app/papers/details/w:874245ba-e6fe-43fb-ad69-a5b104c304c5/?utm_source=claude_desktop>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: A whole-brain model of the fly from multi-compartment Hodgkin-Huxley neurons with published morphologies, run near real time on a supercomputer; the abstract speaks of simulating "the resting state". Wanted for what they took as a resting state and how they set it; may have firing-rate statistics. Bears on: Q016, B1, B3.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **FPGAFly 2026.** Authors not given by the tool (University of Tokyo). FPGAFly: A 166.7k-Neuron Fruit-Fly Connectome on One FPGA via Deferred Spike Expansion and Shared-Codeword States. *arXiv*, 2026.
  - link: <https://www.alphaxiv.org/abs/2610.38118>
  - kind: preprint
  - access: open (arXiv)
  - wanted for: The neuron count is that of MaleCNS, so this is an independent implementation of a whole-nervous-system spiking model on the same data. May report firing rates or a saturation under the published model, to set against the runaway seen here. Bears on: Q014, C1, L3.
  - priority: B
  - read: title; found with: alphaXiv

- [ ] **Odour learning model 2026.** Authors not given by the tool. Specific, cumulative and reversible odour learning in a whole-brain connectome model of Drosophila. *arXiv*, 2026.
  - link: <https://www.alphaxiv.org/abs/2611.09930>
  - kind: preprint
  - access: open (arXiv)
  - wanted for: Adds learning to a FlyWire whole-brain model that otherwise keeps every synapse fixed. Wanted for the rule used at the mushroom body's output synapses and how it was tested. Bears on: D3, plan phase 9, model.
  - priority: B
  - read: title; found with: alphaXiv

- [ ] **Xi 2025.** Wenjie Xi et al. Whole-brain connectomics of Drosophila reveals a robust, distributed architecture for the suppression of feeding during escape. *bioRxiv*, 2025.
  - link: <https://consensus.app/papers/details/w:252bbb83-0462-4a0f-9a53-9dc4ca168aaa/?utm_source=claude_desktop>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Simulations on FlyWire v783 of escape against feeding and grooming: escape is triggered by a fraction of the LC4/LPLC2 input and pauses feeding and grooming; named neurons (DNge031/CB0565) act on the premotor neuron Roundup to stop feeding. Wanted for the proboscis that comes out on a looming ball here: it names the path that should prevent it. May state Giant Fiber rates under LC4 drive. Bears on: Q027, Q018, F9, experiment library.
  - priority: A
  - read: abstract; found with: Consensus

- [ ] **Ozdil 2026.** Özdil PG, Arreguit J, Scherrer C, Hurtak F, Ijspeert A, Ramdya P. Centralized brain networks controlling antennal grooming coordination. *Nat Commun*, 2026.
  - link: <https://doi.org/10.1038/s41467-026-72152-x>
  - kind: article
  - access: open (PMC13314972)
  - wanted for: Antennal grooming as synchronised movements of head, antennae and front legs, which go on without feedback from the other parts. An antennal grooming network taken from the brain connectome, with a simulated activation screen: the cell classes that matter form motifs of recurrent excitation and broadcast inhibition, and the inhibition was confirmed by manipulating the "asteroid" neurons. Wanted for the neurons of antennal grooming, a measured kinematic description, and a test with a stated outcome. Bears on: Q007, E7, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Shiu model code.** philshiu (GitHub account; the code of Shiu et al. 2024). Drosophila_brain_model: activate and silence neurons in a computational model based on the fruit fly connectome (the notebook figures.ipynb holds the calculations; the raw output, several GB, is in an online archive the README links). *GitHub repository*.
  - link: <https://github.com/philshiu/Drosophila_brain_model>
  - kind: code
  - access: open (GitHub)
  - wanted for: To settle where the Giant Fiber figure for the LC4 experiment comes from: the search found no source for it, so the remaining ways are the authors' notebook and their archived raw output. Also the reference for every constant of the model. Bears on: Q018, L3, B4.
  - priority: A
  - read: page (search result of the README; the repository itself was not opened); found with: WebSearch

- [ ] **Eon fly-brain.** Eon Systems PBC. fly-brain: the Shiu et al. model in Brian2, Brian2CUDA, PyTorch, NEST GPU and Brian2GeNN, with scripts that compare each backend to Brian2 (active-neuron overlap, per-neuron rate correlation, spike-count ratios). *GitHub repository*.
  - link: <https://github.com/eonsystemspbc/fly-brain>
  - kind: code
  - access: open (GitHub)
  - wanted for: A second set of independent implementations of the published model with a stated method of comparing implementations, to set beside this project's own validation. Its README quotes 91% prediction accuracy for the published model; the source of that figure should be found before it is used. Bears on: L3, Q018, B11.
  - priority: B
  - read: page (search result of the README); found with: WebSearch

- [ ] **Wang-Chen 2024.** Wang-Chen S, Stimpfling VA, Lam TKC, Özdil PG, Genoud L, Hurtak F, Ramdya P. NeuroMechFly v2: simulating embodied sensorimotor control in adult Drosophila. *Nat Methods*, 2024.
  - link: <https://doi.org/10.1038/s41592-024-02497-y>
  - kind: article
  - access: unknown
  - wanted for: NeuroMechFly v2: a simulated fly body with vision and olfaction and a framework for closing the loop between a controller and the body. Wanted for how another project joins senses and actions to a body, and for its published data and code. Bears on: body, K1, model.
  - data: code https://github.com/NeLy-EPFL/flygym ; data https://doi.org/10.7910/DVN/3MCEYR ; code snapshot https://doi.org/10.5281/zenodo.12973000
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kakaria 2017.** Kakaria KS, de Bivort BL. Ring Attractor Dynamics Emerge from a Spiking Model of the Entire Protocerebral Bridge. *Front Behav Neurosci*, 2017.
  - link: <https://doi.org/10.3389/fnbeh.2017.00008>
  - kind: article
  - access: open (PMC5306390)
  - wanted for: A spiking model of the protocerebral bridge and ellipsoid body that shows ring-attractor behaviour. Wanted for its leaky integrate-and-fire constants and their stated sources: the published whole-brain model may have taken its constants from here (from memory; check). Bears on: B1, B4, Q030, model.
  - priority: B
  - read: abstract; found with: PubMed

### How such models are validated, and what a connectome does not fix

- [ ] **Brunton 2026.** Brunton BW, Abe ETT, Hu LJ, Tuthill JC. The digital sphinx: Can a worm brain control a fly body?. *bioRxiv*, 2026.
  - link: <https://doi.org/10.64898/2026.03.20.713233>
  - kind: preprint
  - access: open (bioRxiv; PMC13041780)
  - wanted for: A worm connectome joined to a fly body by a trained network walks like a fly. The authors' point: behaviour that looks right can be had without biological fidelity, so connectome-body models are easy to overinterpret unless components and interfaces are grounded in biology. Wanted as the stated standard for what counts as validation, and for the controls it implies. Bears on: L4, L5, model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Beiran 2025.** Beiran M, Litwin-Kumar A. Prediction of neural activity in connectome-constrained recurrent networks. *Nat Neurosci*, 2025.
  - link: <https://doi.org/10.1038/s41593-025-02080-4>
  - kind: article
  - access: open (PMC12648571)
  - wanted for: Theory with a teacher and a student network that share a connectome and differ in unmeasured neuron and synapse parameters: a connectome often does not substantially constrain dynamics, recordings from a small subset of neurons remove the degeneracy, and the theory says which neurons to record. Wanted for deciding which measured rates would constrain the model most. Bears on: L4, B1, Q016, model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Currier 2025.** Currier TA, Clandinin TR. Infrequent strong connections constrain connectomic predictions of neuronal function. *Cell*, 2025.
  - link: <https://doi.org/10.1016/j.cell.2025.05.007>
  - kind: article
  - access: unknown
  - wanted for: Visual responses of 43 cell types measured and compared with predictions from the connectome: accurate for some properties (orientation tuning), poor for others (receptive field size); strong inputs are more alike in function and weigh more than their share. Wanted as a measured test set for predictions from wiring, and for the rule that weight is not simply proportional to contacts. Bears on: B4, L4, E3, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Liu 2021.** Liu TX, Davoudian PA, Lizbinski KM, Jeanne JM. Connectomic features underlying diverse synaptic connection strengths and subcellular computation. *Curr Biol*, 2021.
  - link: <https://doi.org/10.1016/j.cub.2021.11.056>
  - kind: article
  - access: open (PMC8825683)
  - wanted for: Anatomy and physiology compared for neurons of the antennal lobe: synapse density and location together predict the size of the somatic potential evoked by one presynaptic spike. Wanted for a measured relation between synapse count and connection strength, in place of one weight per contact. Bears on: B4, B3, model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Moreno-Sanchez 2024.** Anthony Moreno‐Sanchez et al. Morphology and synapse topography optimize linear encoding of synapse numbers in Drosophila looming responsive descending neurons. *bioRxiv*, 2024.
  - link: <https://consensus.app/papers/details/w:fce7f7e6-6d2a-466b-9863-93d4ddb003cd/?utm_source=claude_desktop>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Multicompartment models of looming-responsive descending neurons, fitted to recordings and built on EM morphology and synapse places: dendrites normalise the size of single inputs, and synapse numbers from each visual projection neuron type are encoded linearly. Wanted for the Giant Fiber's input from LC4 and LPLC2: support for weight in proportion to count on this path, and a fitted model of the cell. Bears on: Q018, Q015, B3, B4.
  - priority: B
  - read: abstract; found with: Consensus

- [ ] **Gouwens 2009.** Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. *J Neurosci*, 2009.
  - link: <https://doi.org/10.1523/JNEUROSCI.0764-09.2009>
  - kind: article
  - access: open (PMC2709801)
  - wanted for: Passive membrane properties and a compartmental model of antennal lobe projection neurons: electrotonically extensive, spikes start in the proximal axon, one unitary input is dozens of release sites, resting potential more negative than thought. Wanted for measured membrane constants of one central cell type against the model's single neuron. Bears on: B1, B3, Q030.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ceballos 2026.** Ceballos C, Lopez J, Roachford T, Sanchez D, Jara S, Robbins K, Spencer CL, Murphey R, Pena RFO. The Drosophila connectome reveals axo-axonic synapses on descending neurons. *iScience*, 2026.
  - link: <https://doi.org/10.1016/j.isci.2026.115624>
  - kind: article
  - access: open (PMC13126034)
  - wanted for: All synapses made onto the axons of the 1,314 descending neurons inside the cord, in the male connectome. A group of eight ascending neurons (AN08B098) synapses on the Giant Fibers; they are cholinergic by staining, and activating them raises the Giant Fiber's excitability. Wanted as a test on MaleCNS itself with a stated outcome, and for what a point neuron loses. Bears on: B3, Q018, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Real wiring 2026.** Authors not given by the tool (University of Virginia). When Does the Real Wiring Win? Testing connectome structure-function claims against unmeasured physiology. *arXiv*, 2026.
  - link: <https://www.alphaxiv.org/abs/2611.14508>
  - kind: preprint
  - access: open (arXiv)
  - wanted for: On comparisons of measured wiring with shuffled or rewired wiring, and how they can be confounded by what is not measured. Wanted for the design of the rewired-graph control. Bears on: L5.
  - priority: B
  - read: title; found with: alphaXiv

- [ ] **Reconstruction differences 2026.** Authors not given by the tool (Wroclaw University of Science and Technology; Comilla University). Reconstruction differences rival individual differences in the fly compass connectome and break trained circuit models. *arXiv*, 2026.
  - link: <https://www.alphaxiv.org/abs/2610.29205>
  - kind: preprint
  - access: open (arXiv)
  - wanted for: Compares one circuit across reconstructions from different animals and pipelines. Wanted for how much of a result on one connectome is the animal and how much the reconstruction. Bears on: A1, L1.
  - priority: B
  - read: title; found with: alphaXiv

- [ ] **Cande 2018.** Cande J, Namiki S, Qiu J, Korff W, Card GM, Shaevitz JW, Stern DL, Berman GJ. Optogenetic dissection of descending behavioral control in [Drosophila]. *Elife*, 2018.
  - link: <https://doi.org/10.7554/eLife.34275>
  - kind: article
  - access: open (PMC6031430)
  - wanted for: Behaviour of freely moving flies when single descending neuron types are activated with light, mapped in a behaviour space, across a large collection of lines: most types drive stereotyped behaviour, several types drive similar behaviour, and the result often depends on what the fly was doing before. Wanted as a table of descending neuron to behaviour to test the decoders against. Bears on: F1, F8, Q008, Q013, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Robie 2017.** Robie AA, Hirokawa J, Edwards AW, Umayam LA, Lee A, Phillips ML, Card GM, Korff W, Rubin GM, Simpson JH, et al. Mapping the Neural Substrates of Behavior. *Cell*, 2017.
  - link: <https://doi.org/10.1016/j.cell.2017.06.032>
  - kind: article
  - access: unknown
  - wanted for: Behavioural effects of activating 2,204 genetically targeted populations of neurons, from videos of 400,000 flies, as browsable brain-behaviour maps and software. Wanted as a source of quantified activation phenotypes. Bears on: experiment library, L4.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Franconville 2018.** Franconville R, Beron C, Jayaraman V. Building a functional connectome of the Drosophila central complex. *Elife*, 2018.
  - link: <https://doi.org/10.7554/eLife.37017>
  - kind: article
  - access: open (PMC6150698)
  - wanted for: Connections between 70 pairs of central complex cell types tested by stimulating one with light and imaging the other, with pharmacology. Wanted as measured sign and presence of connections to check predicted transmitters and weights against. Bears on: A3, B5, L4.
  - data: https://romainfr.github.io/CX-Functional-Website/
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Sterne 2021.** Sterne GR, Otsuna H, Dickson BJ, Scott K. Classification and genetic targeting of cell types in the primary taste and premotor center of the adult [Drosophila] brain. *Elife*, 2021.
  - link: <https://doi.org/10.7554/eLife.71679>
  - kind: article
  - access: open (PMC8445619)
  - wanted for: Split-GAL4 lines for 138 cell types of the subesophageal zone, the taste and premotor centre, with their anatomy. May be the set of neurons whose activation the published model was tested against (the model's article says it validated predictions by optogenetic activation); check. Bears on: L3, A5, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Randi 2023.** Randi F, Sharma AK, Dvali S, Leifer AM. Neural signal propagation atlas of Caenorhabditis elegans. *Nature*, 2023.
  - link: <https://doi.org/10.1038/s41586-023-06683-4>
  - kind: article
  - access: open (PMC10632145)
  - wanted for: Another animal (the nematode; no such atlas exists for the fly). Signal propagation measured between 23,433 pairs of neurons by activating one and imaging all: it differs from predictions made from anatomy, in part through signalling outside synapses, and predicts spontaneous activity better than anatomy does. Wanted as the measured size of the gap between a wiring diagram and function. Bears on: B6, L4.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lin 2024.** Lin A, Yang R, Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Costa M, Eichler K, et al. Network statistics of the whole-brain connectome of Drosophila. *Nature*, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07968-y>
  - kind: article
  - access: open (PMC11446825)
  - wanted for: Statistics of the whole-brain wiring diagram: motifs of two and three neurons with their strengths, related to transmitter and cell type; a rich club holding 30% of the neurons; subnetworks by brain region. Wanted for the counts of reciprocal and recurrent excitatory motifs when asking what makes the model run away. Bears on: Q014, B7, A3.
  - data: https://codex.flywire.ai
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schuecker 2017.** Schuecker J, Schmidt M, van Albada SJ, Diesmann M, Helias M. Fundamental Activity Constraints Lead to Specific Interpretations of the Connectome. *PLoS Comput Biol*, 2017.
  - link: <https://doi.org/10.1371/journal.pcbi.1005179>
  - kind: article
  - access: open (PMC5287462)
  - wanted for: Another animal (a model of macaque visual cortex). A method: a mean-field reduction lets two requirements on activity (no quiescence, global stability) refine the connectivity within its uncertainty; small changes are enough, and the network sits near an instability. Wanted as a principled way to do what the `settled` preset does by hand. Bears on: Q014, Q016, C2.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Scheffer 2021.** Scheffer LK, Meinertzhagen IA. A connectome is not enough - what is still needed to understand the brain of Drosophila?. *J Exp Biol*, 2021.
  - link: <https://doi.org/10.1242/jeb.242740>
  - kind: review
  - access: unknown
  - wanted for: A list, by the authors of the hemibrain, of what is still needed beyond a connectome to understand the fly brain. Wanted as a checklist against the limitations page. Bears on: B1, B5, B6, A8.
  - priority: B
  - read: abstract; found with: PubMed

### Signs, transmitters, and signalling the synapse graph leaves out

- [ ] **Eckstein 2024.** Eckstein N, Bates AS, Champion A, Du M, Yin Y, Schlegel P, Lu AK, Rymer T, Finley-May S, Paterson T, et al. Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. *Cell*, 2024.
  - link: <https://doi.org/10.1016/j.cell.2024.03.016>
  - kind: article
  - access: open (PMC11106717)
  - wanted for: The source of the predicted transmitters: accuracy 87% for single synapses, 94% for neurons and 91% for known cell types, for six transmitters. Wanted for the error to expect in the sign of a connection, and for which transmitters and cell types are predicted worst. Bears on: A3, Q012, Q014.
  - data: predictions for FlyWire, hemibrain and the male nerve cord, with the code: https://zenodo.org/record/10593546
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Liu 2013.** Liu WW, Wilson RI. Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system. *Proc Natl Acad Sci U S A*, 2013.
  - link: <https://doi.org/10.1073/pnas.1220560110>
  - kind: article
  - access: open (PMC3690841)
  - wanted for: In the antennal lobe glutamate hyperpolarises all major cell types through the glutamate-gated chloride channel GluClα; one third of local neurons there are glutamatergic. The measured basis for treating glutamate as inhibitory, in one region. Bears on: B5, A3, Q012.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Deng 2019.** Deng B, Li Q, Liu X, Cao Y, Li B, Qian Y, Xu R, Mao R, Zhou E, Zhang W, et al. Chemoconnectomics: Mapping Chemical Transmission in Drosophila. *Neuron*, 2019.
  - link: <https://doi.org/10.1016/j.neuron.2019.01.045>
  - kind: article
  - access: unknown
  - wanted for: Knock-in lines for the genes of transmitters, modulators, peptides and their receptors. The abstract reports that specific transmitters coexist in neurons but the major excitatory and inhibitory ones exclude each other. Wanted for evidence on neurons with more than one transmitter. Bears on: B5, A3.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Davis 2020.** Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. A genetic, genomic, and computational resource for exploring neural circuit function. *Elife*, 2020.
  - link: <https://doi.org/10.7554/eLife.50901>
  - kind: article
  - access: open (PMC7034979)
  - wanted for: Transcriptomes for 100 driver lines covering 67 cell types (mostly visual system): identifies transmitters, cases of apparent co-release, and receptors expressed. Wanted to check predicted transmitters of visual cell types and to find the receptor on the receiving side, which sets the sign. Bears on: A3, B5, E3.
  - data: http://www.opticlobe.com
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Nassel 2018.** Nässel DR. Substrates for Neuronal Cotransmission With Neuropeptides and Small Molecule Neurotransmitters in Drosophila. *Front Cell Neurosci*, 2018.
  - link: <https://doi.org/10.3389/fncel.2018.00083>
  - kind: review
  - access: open (PMC5885757)
  - wanted for: Review of neurons that hold a peptide together with a small-molecule transmitter. Background for what treating a connection as one fast sign leaves out. Bears on: B5, B6.
  - priority: C
  - read: abstract; found with: PubMed

- [ ] **Ammer 2022.** Ammer G, Vieira RM, Fendl S, Borst A. Anatomical distribution and functional roles of electrical synapses in Drosophila. *Curr Biol*, 2022.
  - link: <https://doi.org/10.1016/j.cub.2022.03.040>
  - kind: article
  - access: unknown
  - wanted for: A map of all gap-junction proteins (innexins) in the central nervous system; shakB is the most widespread in neurons; their role shown in the VS/HS cells. Wanted for where electrical synapses are, since the connectome and the model have none. Bears on: B6, A8.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Hurkey 2023.** Hürkey S, Niemeyer N, Schleimer JH, Ryglewski S, Schreiber S, Duch C. Gap junctions desynchronize a neural circuit to stabilize insect flight. *Nature*, 2023.
  - link: <https://doi.org/10.1038/s41586-023-06099-0>
  - kind: article
  - access: open (PMC10232364)
  - wanted for: The flight motor neurons form a pattern generator joined by weak electrical synapses that spread their firing out in time, against the usual expectation of synchrony. Wanted for the flight motor neurons that fire without end here, for what stops neurons with a shared input firing in step, and for any model of wing power. Bears on: C5, Q015, Q024, B6, F7.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Yaksi 2010.** Yaksi E, Wilson RI. Electrical coupling between olfactory glomeruli. *Neuron*, 2010.
  - link: <https://doi.org/10.1016/j.neuron.2010.08.041>
  - kind: article
  - access: open (PMC2954501)
  - wanted for: Excitatory local neurons of the antennal lobe act on projection neurons through electrical synapses (abolished by a gap-junction mutation), and also excite inhibitory local neurons, so they drive both direct excitation and indirect inhibition. Wanted for the `lLN1_bc` override: if that type is these cells, a cholinergic prediction could be right and what restrains them is missing from the model. Bears on: Q012, C2, B6, B7.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Chou 2010.** Chou YH, Spletter ML, Yaksi E, Leong JC, Wilson RI, Luo L. Diversity and wiring variability of olfactory local interneurons in the Drosophila antennal lobe. *Nat Neurosci*, 2010.
  - link: <https://doi.org/10.1038/nn.2489>
  - kind: article
  - access: open (PMC2847188)
  - wanted for: More than 1,500 antennal lobe local neurons classified by genetics, anatomy and physiology: diverse in transmitter, connectivity and physiology, and variable between brains. Wanted to place `lLN1_bc` in a published class with a known transmitter. Bears on: Q012, A1.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Barth-Maron 2023.** Barth-Maron A, D'Alessandro I, Wilson RI. Interactions between specialized gain control mechanisms in olfactory processing. *Curr Biol*, 2023.
  - link: <https://doi.org/10.1016/j.cub.2023.10.041>
  - kind: article
  - access: unknown
  - wanted for: Several types of inhibitory interneuron of the antennal lobe with separate gain control functions and their interaction. Wanted for what holds the lobe's activity down after an odour. Bears on: Q012, B7, C5.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schenk 2023.** Schenk JE, Gaudry Q. Nonspiking Interneurons in the Drosophila Antennal Lobe Exhibit Spatially Restricted Activity. *eNeuro*, 2023.
  - link: <https://doi.org/10.1523/ENEURO.0109-22.2022>
  - kind: article
  - access: open (PMC9884108)
  - wanted for: Inhibitory local neurons of the antennal lobe that do not spike. Wanted for which central neurons should not be modelled as spiking. Bears on: B2, Q012.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ravenscroft 2020.** Ravenscroft TA, Janssens J, Lee PT, Tepe B, Marcogliese PC, Makhzami S, Holmes TC, Aerts S, Bellen HJ. Drosophila Voltage-Gated Sodium Channels Are Only Expressed in Active Neurons and Are Localized to Distal Axonal Initial Segment-like Domains. *J Neurosci*, 2020.
  - link: <https://doi.org/10.1523/JNEUROSCI.0142-20.2020>
  - kind: article
  - access: open (PMC7574647)
  - wanted for: Expression of the fly's only voltage-gated sodium channel: in 23% of larval neurons, broadly in the adult; it sits in a distal axonal segment where spikes start. Wanted as a possible marker of which neurons spike. Bears on: B2, B3.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Kazama 2009.** Kazama H, Wilson RI. Origins of correlated activity in an olfactory circuit. *Nat Neurosci*, 2009.
  - link: <https://doi.org/10.1038/nn.2376>
  - kind: article
  - access: open (PMC2751859)
  - wanted for: Paired recordings in the antennal lobe: projection neurons of one glomerulus fire spontaneous spikes in synchrony, mainly because each receptor neuron diverges onto all of them; different glomeruli are only weakly correlated. Wanted for how much synchrony real shared input gives, against neurons held by one current. Bears on: Q015, B9, L2, Q016.
  - priority: A
  - read: abstract; found with: PubMed

### The resting and behaving brain: brain-wide recordings

- [ ] **Mann 2017.** Mann K, Gallen CL, Clandinin TR. Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila. *Curr Biol*, 2017.
  - link: <https://doi.org/10.1016/j.cub.2017.06.076>
  - kind: article
  - access: open (PMC5967399)
  - wanted for: Methods to measure intrinsic functional connectivity from spontaneous whole-brain calcium activity in resting flies. Wanted as the measured resting pattern to compare a resting model with. Bears on: Q016, C4.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Turner 2021.** Turner MH, Mann K, Clandinin TR. The connectome predicts resting-state functional connectivity across the Drosophila brain. *Curr Biol*, 2021.
  - link: <https://doi.org/10.1016/j.cub.2021.03.004>
  - kind: article
  - access: open (PMC8519013)
  - wanted for: Resting-state correlations between brain regions follow direct region-to-region connectivity of the hemibrain connectome, tightly in some regions and through indirect paths in others (the mushroom body). Wanted as an existing test of a connectome against resting activity that the model can repeat. Bears on: Q016, L4, model.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Aimon 2023.** Aimon S, Cheng KY, Gjorgjieva J, Grunwald Kadow IC. Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Elife*, 2023.
  - link: <https://doi.org/10.7554/eLife.85202>
  - kind: article
  - access: open (PMC10168698)
  - wanted for: Whole-brain light-field imaging: a global change of activity tied to bouts of spontaneous walking, in excitatory, inhibitory and modulatory neurons; serotonergic neurons inhibited during walking; activity in some areas leads walking only when it is spontaneous. Wanted for what the brain of a standing fly does against a walking one, and what precedes a spontaneous walk. Bears on: Q016, D1, C6.
  - data: https://doi.org/10.5061/dryad.3bk3j9kpb ; https://github.com/sophie63/Aimon2022
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Aimon 2023 data.** Authors as for Aimon 2023 (the tool gave none). Data from: Global change in brain state during spontaneous and forced walk in Drosophila is composed of combined activity patterns of different neuron classes. *Dryad*, 2023 (962.63 MB).
  - link: <https://doi.org/10.5061/dryad.3bk3j9kpb>
  - kind: dataset
  - access: open (Dryad)
  - wanted for: Time series of activity by brain region for resting, spontaneously walking and forced-walking flies. The article says the raw data (tens of TB) is on request only. Bears on: Q016, D1.
  - priority: A
  - read: page (search result of the Dryad page and of the article's data statement); found with: WebSearch

- [ ] **Brezovec 2024.** Brezovec BE, Berger AB, Hao YA, Chen F, Druckmann S, Clandinin TR. Mapping the neural dynamics of locomotion across the Drosophila brain. *Curr Biol*, 2024.
  - link: <https://doi.org/10.1016/j.cub.2023.12.063>
  - kind: article
  - access: open (PMC13747254)
  - wanted for: Two-photon imaging of the whole brain of walking flies registered to a common atlas: signals for forward and for angular velocity are clustered and form maps in many regions. Wanted for brain-wide activity in rest and walking with open data. Bears on: Q016, Q006, D1.
  - data: https://doi.org/10.48324/dandi.000727/0.240106.0043
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **DANDI 000727.** Brezovec L, Berger A, Druckmann S, Clandinin T. Mapping the Neural Dynamics of Locomotion across the Drosophila Brain. *DANDI Archive*, dandiset 000727, 2024 (18 files, 609.6 GB, CC-BY-4.0).
  - link: <https://doi.org/10.48324/dandi.000727/0.240106.0043>
  - kind: dataset
  - access: open (DANDI)
  - wanted for: The recordings of Brezovec et al. 2024: whole-brain calcium imaging with the walking of each fly. The largest open recording of the resting and walking fly brain found. Bears on: Q016, D1.
  - priority: A
  - read: page (search result of the dandiset page); found with: WebSearch

- [ ] **Schaffer 2023.** Schaffer ES, Mishra N, Whiteway MR, Li W, Vancura MB, Freedman J, Patel KB, Voleti V, Paninski L, Hillman EMC, et al. The spatial and temporal structure of neural activity across the fly brain. *Nat Commun*, 2023.
  - link: <https://doi.org/10.1038/s41467-023-41261-2>
  - kind: article
  - access: open (PMC10495430)
  - wanted for: All cells in a large volume of the brain imaged while flies behaved spontaneously: most neurons follow running and flailing over seconds to a minute, grooming gives a weaker global response, and the remaining activity is high dimensional and local. Wanted for the time scales and dimensionality a resting and behaving model should show. No data repository was seen. Bears on: Q016, C4, C6.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Aimon 2019.** Aimon S, Katsuki T, Jia T, Grosenick L, Broxton M, Deisseroth K, Sejnowski TJ, Greenspan RJ. Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior. *PLoS Biol*, 2019.
  - link: <https://doi.org/10.1371/journal.pbio.2006732>
  - kind: article
  - access: open (PMC6395010)
  - wanted for: Near-whole-brain calcium and voltage imaging at high speed: activity rises across the brain when the fly walks but not when it grooms, most in dopamine neurons; patterns of spontaneous voltage activity. Wanted for the voltage recordings, the nearest thing to brain-wide electrical activity. Bears on: Q016, C6.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mann 2021.** Mann K, Deny S, Ganguli S, Clandinin TR. Coupling of activity, metabolism and behaviour across the Drosophila brain. *Nature*, 2021.
  - link: <https://doi.org/10.1038/s41586-021-03497-0>
  - kind: article
  - access: open (PMC10544789)
  - wanted for: Activity and metabolic flux imaged together across resting and active states: even minimal movements bring large changes in activity and energy use across the brain. Wanted for the size of the change between rest and movement, and as the only source found that ties activity to energy. Bears on: Q016, G3, D2.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Future volitional action 2023.** Authors not given by the tool. Neural correlates of future volitional action in Drosophila. *bioRxiv*, 2023.
  - link: <https://doi.org/10.1101/2023.09.08.556917>
  - kind: preprint
  - access: open (bioRxiv)
  - wanted for: Whole-brain imaging of flies walking in the dark, 270 minutes pooled: a global rise at the start of movement and a break of symmetry between hemispheres at turns, with activity that precedes the action. Wanted for what in the brain comes before a spontaneous walk or turn. Bears on: D1, Q016, Q006.
  - priority: B
  - read: page (search result of the preprint); found with: WebSearch

- [ ] **Zucker-Scharff 2026.** Zucker-Scharff I, Brezovec BE, Hao YA, Wang Y, Choi M, Su SJ, Clandinin TR. Unique neural activity states predict action selection in response to visual threat. *Curr Biol*, 2026.
  - link: <https://doi.org/10.1016/j.cub.2026.07.077>
  - kind: article
  - access: unknown
  - wanted for: Brain-wide imaging during a looming stimulus: a broad rise in many regions, different patterns for different locomotor responses, a quiescent state where the brain responds and the fly does not, and the state before the stimulus predicts the response. Wanted for the escape experiments: what besides the loom decides the response. Bears on: Q008, Q020, L2, experiment library.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gauthey 2026.** Gauthey W, Lin A, Ahmed OM, Leifer AM, Murthy M, Thiberge SY. High-speed whole-brain imaging in Drosophila. *Nat Commun*, 2026.
  - link: <https://doi.org/10.1038/s41467-026-72437-1>
  - kind: article
  - access: open (PMC13328740)
  - wanted for: Whole-brain calcium imaging at 28 volumes a second (60 for the central brain). Wanted for brain-wide recordings fast enough to compare time courses; may have data. Bears on: Q016, Q030, L8.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Lin 2022.** Albert Lin et al. Imaging whole-brain activity to understand behaviour. *Nature Reviews Physics*, 2022.
  - link: <https://consensus.app/papers/details/w:5ab418c9-be02-4551-bfc2-393eed070925/?utm_source=claude_desktop>
  - kind: review
  - access: unknown
  - wanted for: Review of whole-brain imaging across small animals. A way into the rest of this literature. Bears on: Q016.
  - priority: C
  - read: title; found with: Consensus

### Sleep, arousal and field potentials

- [ ] **Nitz 2002.** Nitz DA, van Swinderen B, Tononi G, Greenspan RJ. Electrophysiological correlates of rest and activity in Drosophila melanogaster. *Curr Biol*, 2002.
  - link: <https://doi.org/10.1016/s0960-9822(02)01300-3>
  - kind: article
  - access: unknown
  - wanted for: Field potentials recorded in the medial brain of awake, moving flies: brain electrical activity follows the state of activity. Wanted for an electrical measure of the resting brain that is not calcium. Bears on: Q016, D2.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Yap 2017.** Yap MHW, Grabowska MJ, Rohrscheib C, Jeans R, Troup M, Paulk AC, van Alphen B, Shaw PJ, van Swinderen B. Oscillatory brain activity in spontaneous and induced sleep stages in flies. *Nat Commun*, 2017.
  - link: <https://doi.org/10.1038/s41467-017-02024-y>
  - kind: article
  - access: open (PMC5704022)
  - wanted for: Field potentials in spontaneous and induced sleep: a 7 to 10 Hz oscillation in the central brain at the transition into sleep, then low-amplitude activity. Wanted for what a brain-wide rhythm in the fly looks like and when it occurs. Bears on: Q016, D2.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Tainton-Heap 2020.** Tainton-Heap LAL, Kirszenblat LC, Notaras ET, Grabowska MJ, Jeans R, Feng K, Shaw PJ, van Swinderen B. A Paradoxical Kind of Sleep in Drosophila melanogaster. *Curr Biol*, 2020.
  - link: <https://doi.org/10.1016/j.cub.2020.10.081>
  - kind: article
  - access: open (PMC8993047)
  - wanted for: Calcium activity of thousands of neurons across a volume of the brain during spontaneous sleep: it goes from an active, wake-like stage to a less active one; sleep induced through the dorsal fan-shaped body keeps wake-like activity while the fly stops responding. Wanted for how the activity of a quiet, immobile fly differs from an awake one; may have fractions of active neurons. Bears on: Q016, D2.
  - priority: B
  - read: abstract; found with: PubMed

### Firing of identified neurons at rest and in behaviour

- [ ] **Aymanns 2022.** Aymanns F, Chen CL, Ramdya P. Descending neuron population dynamics during odor-evoked and spontaneous limb-dependent behaviors. *Elife*, 2022.
  - link: <https://doi.org/10.7554/eLife.81527>
  - kind: article
  - access: open (PMC9605690)
  - wanted for: Close to 100 descending neurons recorded together in tethered flies that walk, groom and rest: most of those recorded encode walking, many of them turning, fewer are active in head grooming and in resting. Wanted for what the population the decoders read from does in a resting fly. Bears on: Q016, F1, D1, Q006.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Chen 2023.** Chen CL, Aymanns F, Minegishi R, Matsuda VDV, Talabot N, Günel S, Dickson BJ, Ramdya P. Ascending neurons convey behavioral state to integrative sensory and action selection brain regions. *Nat Neurosci*, 2023.
  - link: <https://doi.org/10.1038/s41593-023-01281-z>
  - kind: article
  - access: open (PMC10076225)
  - wanted for: Hundreds of identified ascending neurons imaged in behaving flies: they carry behavioural state, self-motion to one brain region and discrete actions to another. Wanted for what the cord tells the brain in a standing and a walking fly, where here leg contact floods the brain. Bears on: E6, E8, Q002, Q016.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Babski 2024.** Babski H, Codianni M, Bhandawat V. Octopaminergic descending neurons in Drosophila: Connectivity, tonic activity and relation to locomotion. *Heliyon*, 2024.
  - link: <https://doi.org/10.1016/j.heliyon.2024.e29952>
  - kind: article
  - access: open (PMC11064449)
  - wanted for: In vivo whole-cell recordings of octopaminergic descending neurons: their connectivity, tonic activity and relation to locomotion. Wanted for a measured tonic rate of an identified neuron in a resting fly. Bears on: Q016, B8, D2.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ichinose 2017.** Ichinose T, Tanimoto H, Yamagata N. Behavioral Modulation by Spontaneous Activity of Dopamine Neurons. *Front Syst Neurosci*, 2017.
  - link: <https://doi.org/10.3389/fnsys.2017.00088>
  - kind: review
  - access: open (PMC5732226)
  - wanted for: Review: many dopamine neurons of the fly are active without a stimulus, and that activity follows internal state. A way to the measured spontaneous rates. Bears on: Q016, B8, D2.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Turner 2007.** Turner GC, Bazhenov M, Laurent G. Olfactory representations by Drosophila mushroom body neurons. *J Neurophysiol*, 2007.
  - link: <https://doi.org/10.1152/jn.01283.2007>
  - kind: article
  - access: unknown
  - wanted for: In vivo whole-cell recordings of Kenyon cells: sparse odour responses because excitatory potentials decay fast, about 10 projection neurons converge on each cell, and firing thresholds are high. Wanted for a cell class whose threshold and resting silence are measured, against one threshold for all neurons. Bears on: B1, Q016, D3.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Hallem 2006.** Hallem EA, Carlson JR. Coding of odors by a receptor repertoire. *Cell*, 2006.
  - link: <https://doi.org/10.1016/j.cell.2006.01.050>
  - kind: article
  - access: unknown
  - wanted for: Responses of the antenna's receptor repertoire to over 100 odours; inhibitory responses are widespread, which implies a resting rate to be inhibited. May have the spontaneous rate of each receptor type, the steady input the brain gets with no odour. Bears on: Q016, B8, E10.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Mamiya 2018.** Mamiya A, Gurung P, Tuthill JC. Neural Coding of Leg Proprioception in Drosophila. *Neuron*, 2018.
  - link: <https://doi.org/10.1016/j.neuron.2018.09.009>
  - kind: article
  - access: open (PMC6481666)
  - wanted for: Leg proprioceptors imaged during controlled movement of the tibia: one group encodes position, one direction of movement, one movement and vibration. Wanted for which leg sensors signal steadily in a standing fly and which are silent. Bears on: E8, Q002, Q016.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Sheeba 2007.** Sheeba V, Gu H, Sharma VK, O'Dowd DK, Holmes TC. Circadian- and light-dependent regulation of resting membrane potential and spontaneous action potential firing of Drosophila circadian pacemaker neurons. *J Neurophysiol*, 2007.
  - link: <https://doi.org/10.1152/jn.00930.2007>
  - kind: article
  - access: open (PMC2692874)
  - wanted for: Whole-cell recordings of the large lateral clock neurons: tonic and burst spontaneous firing, changed by light and by time of day. Wanted for neurons that fire with no input (pacemakers), which the model has none of. Bears on: B8, Q016, D2.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Ho 2022.** Ho MCW, Tabuchi M, Xie X, Brown MP, Luu S, Wang S, Kolodkin AL, Liu S, Wu MN. Sleep need-dependent changes in functional connectivity facilitate transmission of homeostatic sleep drive. *Curr Biol*, 2022.
  - link: <https://doi.org/10.1016/j.cub.2022.09.048>
  - kind: article
  - access: open (PMC9691613)
  - wanted for: Perforated patch recordings of the compass (EPG) neurons: spontaneous firing rises after sleep deprivation; paired recordings give the excitatory response to their R5 input. Wanted for a spontaneous rate and a measured unitary connection in the central complex. Bears on: Q016, B4, D2.
  - priority: B
  - read: abstract; found with: PubMed

### Timing inside the nervous system (for the table of delays)

- [ ] **Kadas 2019.** Kadas D, Duch C, Consoulas C. Postnatal Increases in Axonal Conduction Velocity of an Identified Drosophila Interneuron Require Fast Sodium, L-Type Calcium and Shaker Potassium Channels. *eNeuro*, 2019.
  - link: <https://doi.org/10.1523/ENEURO.0181-19.2019>
  - kind: article
  - access: open (PMC6709211)
  - wanted for: Conduction velocity of the Giant Fiber axon: it rises by 80% in the first day of adult life, depends on named ion channels, and the mature velocity is compared in the abstract with other axons (the sentence was cut off in what was read). Wanted for a measured conduction velocity in a fly axon, to turn path length into delay. Bears on: Q030, B4, K1, D5.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Augustin 2019.** Augustin H, Zylbertal A, Partridge L. A Computational Model of the Escape Response Latency in the Giant Fiber System of Drosophila melanogaster. *eNeuro*, 2019.
  - link: <https://doi.org/10.1523/ENEURO.0423-18.2019>
  - kind: article
  - access: open (PMC6469880)
  - wanted for: A conductance-based model of the Giant Fiber system that reproduces the measured latency from stimulus to muscle depolarisation and its lengthening with age; anatomy matters more than conductance densities. Wanted for the measured latencies it was fitted to and its parts (axon, electrical synapse, motor neuron) as stand-ins for a delay per path. Bears on: Q030, K1, B6.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **von Reyn 2014.** von Reyn CR, Breads P, Peek MY, Zheng GZ, Williamson WR, Yee AL, Leonardo A, Card GM. A spike-timing mechanism for action selection. *Nat Neurosci*, 2014.
  - link: <https://doi.org/10.1038/nn.3741>
  - kind: article
  - access: unknown
  - wanted for: Recordings of the Giant Fiber in head-fixed flies escaping a looming stimulus: the timing of its spike against the parallel pathways decides between the short and the long take-off; the Giant Fiber has the higher threshold. Wanted for the order of the two escapes and for what the Giant Fiber does in a fly, which by this abstract is spike timing and not a sustained rate. Bears on: F6, Q018, Q015, Q008, experiment library.
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Ache 2019b.** Ache JM, Polsky J, Alghailani S, Parekh R, Breads P, Peek MY, Bock DD, von Reyn CR, Card GM. Neural Basis for Looming Size and Velocity Encoding in the Drosophila Giant Fiber Escape Pathway. *Curr Biol*, 2019.
  - link: <https://doi.org/10.1016/j.cub.2019.01.079>
  - kind: article
  - access: unknown
  - wanted for: Patch recordings of the Giant Fiber: LPLC2 gives its response to the size of a looming object and LC4 to the speed; both synapse on it directly; a model sums the two. The abstract says the timing of a single Giant Fiber spike sets the take-off type. Wanted for the recorded response to compare the LC4 experiment with. Bears on: Q018, E2, Q008.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **von Reyn 2017.** von Reyn CR, Nern A, Williamson WR, Breads P, Wu M, Namiki S, Card GM. Feature Integration Drives Probabilistic Behavior in the Drosophila Escape Response. *Neuron*, 2017.
  - link: <https://doi.org/10.1016/j.neuron.2017.05.036>
  - kind: article
  - access: unknown
  - wanted for: Removing the LC4 input shows it carries angular velocity and other inputs angular size; the Giant Fiber sums them linearly, which sets the choice and timing of the motor program. Wanted for the measured loom response and the model fitted to it. Bears on: Q018, E2, F5.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Gaudry 2012.** Gaudry Q, Hong EJ, Kain J, de Bivort BL, Wilson RI. Asymmetric neurotransmitter release enables rapid odour lateralization in Drosophila. *Nature*, 2012.
  - link: <https://doi.org/10.1038/nature11747>
  - kind: article
  - access: open (PMC3590906)
  - wanted for: Each receptor neuron spike releases about 40% more transmitter on its own side, so central neurons on that side spike a few milliseconds earlier and at a 30 to 50% higher rate; a walking fly detects a 5% asymmetry and turns in less than a stride. Wanted for a measured receptor-to-central delay and a behavioural latency in olfaction. Bears on: Q030, Q005, K2.
  - priority: B
  - read: abstract; found with: PubMed

### The connectomes and their data

- [ ] **Berg 2026.** Berg S, Beckett IR, Costa M, Schlegel P, Januszewski M, Marin EC, Nern A, Preibisch S, Qiu W, Takemura SY, et al. Sexual dimorphism in the complete Drosophila male central nervous system connectome. *Cell*, 2026.
  - link: <https://doi.org/10.1016/j.cell.2026.08.015>
  - kind: article
  - access: unknown
  - wanted for: The article of the MaleCNS connectome, which the project cites only by its data repository: 166,700 neurons and 11,710 types in the abstract, with fruitless and doublesex expression and a comparison with the female brain. Wanted for the full citation, for how transmitters were predicted in this dataset, and for which cell types are male-specific or dimorphic. Bears on: A1, A2, A3, A5, L6.
  - data: https://male-cns.janelia.org/ ; https://github.com/flyconnectome/2025malecns ; preprint https://doi.org/10.1101/2025.10.09.680999
  - priority: A
  - read: abstract; found with: PubMed

- [ ] **Bates 2026.** Bates AS, Phelps JS, Kim M, Yang HH, Matsliah A, Ajabi Z, Perlman E, Delgado KM, Osman MAM, Salmon CK, et al. Distributed control circuits across a brain-and-cord connectome. *Nature*, 2026.
  - link: <https://doi.org/10.1038/s41586-026-10735-w>
  - kind: article
  - access: open (PMC13518251)
  - wanted for: A second connectome that joins brain and nerve cord (the abstract does not give the animal's sex). It reports that motor, endocrine and visceral output neurons are influenced mainly by sensory neurons of the same body part, in local loops linked by ascending and descending neurons. Wanted as a second animal against which a feature of MaleCNS can be checked, the left-right asymmetries among them, and for the local sensory-to-motor loops the reduced body leaves out. Bears on: A1, Q006, L1.
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Dorkenwald 2024.** Dorkenwald S, Matsliah A, Sterling AR, Schlegel P, Yu SC, McKellar CE, Lin A, Costa M, Eichler K, Yin Y, et al. Neuronal wiring diagram of an adult brain. *Nature*, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07558-y>
  - kind: article
  - access: open (PMC11446842)
  - wanted for: The FlyWire whole-brain wiring diagram: 139,255 neurons of an adult female. The connectome the published model was built and validated on. Bears on: L3, A1.
  - data: connections and synapses with transmitter predictions, release 783: https://zenodo.org/records/10676866 ; skeletons and NBLAST scores: https://zenodo.org/records/10877326
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Schlegel 2024.** Schlegel P, Yin Y, Bates AS, Dorkenwald S, Eichler K, Brooks P, Han DS, Gkantia M, Dos Santos M, Munnelly EJ, et al. Whole-brain annotation and multi-connectome cell typing of Drosophila. *Nature*, 2024.
  - link: <https://doi.org/10.1038/s41586-024-07686-5>
  - kind: article
  - access: open (PMC11446831)
  - wanted for: The annotation of the FlyWire brain: 8,453 cell types, 3,643 of them matched to the hemibrain. Wanted for carrying names between datasets. Bears on: A4, A5, Q019.
  - data: https://github.com/flyconnectome/flywire_annotations
  - priority: B
  - read: abstract; found with: PubMed

- [ ] **Scheffer 2020.** Scheffer LK, Xu CS, Januszewski M, Lu Z, Takemura SY, Hayworth KJ, Huang GB, Shinomiya K, Maitlin-Shepard J, Berg S, et al. A connectome and analysis of the adult Drosophila central brain. *Elife*, 2020.
  - link: <https://doi.org/10.7554/eLife.57443>
  - kind: article
  - access: open (PMC7546738)
  - wanted for: The hemibrain connectome and its analysis, including distributions of connection strength and the electrical consequences of compartments. Background and a third animal for the central brain. Bears on: A1, B3.
  - priority: C
  - read: abstract; found with: PubMed

### Not found

- The source of the "about 130 Hz" Giant Fiber rate for the LC4 experiment on FlyWire (Q018). No article, repository page or search result seen states it. The remaining ways are the authors' notebook and archived raw output (entry "Shiu model code"); the address of that archive was not seen.
- A measurement of synaptic delay at a central synapse of the adult fly, and the source of the model's 1.8 ms. From memory, the published model cites a study of the larval neuromuscular junction for it; not confirmed with the tools.
- Any table or database of electrical properties by cell type for the adult fly (membrane time constant, threshold, resting potential, input resistance). Only single-cell-type articles were found (Gouwens 2009, Turner 2007, Sheeba 2007).
- A brain-wide figure for firing in a resting fly (mean rate per neuron, or spikes per second for the whole brain) to set against the model's 11.5 thousand or 1.2 million spikes a second. The brain-wide recordings found are calcium or field potentials, not spike counts.
- Data repositories for Schaffer 2023, Mann 2017, Turner 2021, Mann 2021 and Gauthey 2026. None was seen in a tool result; the articles' data statements were not read.
- Which published class of antennal lobe local neuron the MaleCNS type `lLN1_bc` is (Q012). The classes are in Chou 2010 and Yaksi 2010; nothing found maps the type name to them. From memory, the hemibrain olfactory connectome article (Schlegel et al. 2021, eLife, "Information flow, cell types and stereotypy in a full olfactory connectome"; it appeared by title in one result list) defines the lLN types.
- DOIs for the arXiv entries and for the bioRxiv entries found only through Consensus (An 2026, Higuchi 2022, Xi 2025, Moreno-Sanchez 2024). No tool returned them, so their links are the alphaXiv or Consensus record pages. Lin 2022 (Nature Reviews Physics) likewise.
- Authors of four arXiv entries and one bioRxiv entry ("Authors not given by the tool").
- From memory, not looked for or not found: an article by Kato and co-authors on whole-brain dynamics in the nematode (2015); a connectome-constrained latent variable model of whole-brain activity in the nematode (the Consensus record has no authors); measured firing-rate statistics for the fly central complex compass neurons during rest.

### Notes for the reviewer

- **Minnick 2026 is very nearly this project** (a brain-and-cord connectome as a spiking network with a published brain model's untuned parameters, alone and in a body, PMC13738919). Its abstract gives two numbers that can be tested here directly: a pathway carries a signal to its motor neurons when it supplies about 2% or more of their input, and a rewiring that keeps connection counts and signs falls from 95% to 18% on its task. The abstract says nothing of saturation; whether and how they avoided the runaway of Q014 is the first thing to read it for.
- **Q016 has three model-side sources and two open datasets.** Li 2026 fits a FlyWire whole-brain model to spontaneous calcium recordings and reports that a sparse set of inhibitory hub neurons sustains the resting state. An 2026 runs the published model in "silent and spontaneously active network states", so a recipe for a spontaneously active state of that very model may exist. Higuchi 2022 simulates a "resting state". For comparison data: DANDI 000727 (609.6 GB, whole-brain imaging with walking) and the Dryad set of Aimon 2023 (963 MB, activity by region in rest, spontaneous and forced walking). All of it is calcium: the ticket's "published firing rates of identified neurons" exist only cell type by cell type (the section on firing of identified neurons), and no brain-wide spike rate was found.
- **Q018, Q015 and F6: the fly's Giant Fiber may not have a rate to compare with.** The abstracts of von Reyn 2014 and Ache 2019b describe the Giant Fiber's contribution to escape as the timing of a single spike, with a higher threshold than the parallel pathways. If the text bears this out, 133 Hz and 274 Hz are both far from the fly whatever the published model gives, and the test to encode is whether and when the first spike comes, against the slower pathway. No source for the 130 Hz figure was found.
- **Q012: the override may be hiding missing electrical synapses.** Yaksi 2010 (abstract): excitatory local neurons of the antennal lobe excite projection neurons through gap junctions and also excite the inhibitory local neurons. A cholinergic `lLN1_bc` would then be right, and what restrains the loop in the fly (recruited inhibition; glutamate acting as an inhibitor through GluClα, Liu 2013) is what to look at. Nothing found ties the type name to that class.
- **`references.md` can now cite the MaleCNS article**: Berg et al., Cell 2026, doi:10.1016/j.cell.2026.08.015 (PMID 42691995); the abstract gives 166,700 neurons and 11,710 types. The bioRxiv version is doi:10.1101/2025.10.09.680999.
- **L5 (controls) has a small literature of its own in 2026**: Brunton 2026 (a worm connectome walks a fly body), "Real wiring 2026", and the rewiring in Minnick 2026 that keeps each neuron's connection counts and signs. Read together they should say what a random-wiring control has to preserve; Brunton's abstract says outright that behaviour alone does not validate.
- **C5 and B6**: Hürkey 2023 shows the flight motor neurons are a pattern generator held out of synchrony by weak electrical synapses. Flight motor neurons firing at 37 Hz without end after a loom may be a network that needs its gap junctions, not only a loop that needs inhibition.
- **A1**: Bates 2026 is a second brain-and-cord connectome, so there is now a second animal to check a MaleCNS feature against. The sex of the animal was not in the abstract.
- **Q030 is thin for the inside of the nervous system.** Found: conduction velocity of the Giant Fiber axon (Kadas 2019), a fitted latency model of the Giant Fiber system (Augustin 2019), and a receptor-to-central delay of "a few milliseconds" in olfaction (Gaudry 2012). Nothing general on central synaptic delay or on conduction in ordinary, thin axons.
- **On the search itself**: PubMed keyword search was unreliable in this session (rate limits shared with the other agents, and empty results for queries that should match), so discovery went through Consensus, alphaXiv and web search, and PubMed was used to confirm citations and DOIs. Coverage of older electrophysiology is therefore thinner than of recent modelling. Seven of the eight allowed Consensus calls were used.
- **Titles**: PubMed drops italic words from some titles ("in  during"). Where the Consensus record or a web result gave the full title it is used; where none did, the missing word is in square brackets. Years are those PubMed returned, which for some articles is the year of online publication (Wilson 2003, Sheeba 2007, Liu 2021, Gaudry 2012, Tainton-Heap 2020).
- **Overlap with other topics**: the Giant Fiber, antennal lobe, sleep and descending-neuron entries are here only for what they say about validation, rest, synchrony and timing; the agents on escape, smell, internal state and walking will have the fuller lists.
