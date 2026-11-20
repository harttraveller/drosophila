---
kind: source
key: higuchi-2022
title: "High performance, large-scale multi-compartment Hodgkin-Huxley simulation of Drosophila's whole-brain neural circuit model"
authors: Higuchi K, Kazawa T, Sakai B, Namiki S, Haupt SS, Kanzaki R
year: 2022
journal: bioRxiv (preprint, not peer reviewed)
doi: 10.1101/2022.11.01.512969
stage: partial
text: paper/2022.11.01.512969.full.md
conditions: A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.
read: 2026-11-20, for the model's footing; the whole text (abstract, sections I to VI) read; Fig. 17 to 21 not read as data. The firing rate and its two reference rates, and the synapse counts, looked at on the page (pages 10 and 7 of the PDF); from a PDF, numbers looked at on the page.
---
A whole-brain model of the female fly in which every neuron keeps its traced shape and is split into compartments with Hodgkin-Huxley channels. Connections come from the distance between axon and dendrite regions in a standard brain, not from counted synapses. Most of the article is about making the simulator fast; for the matter of the model's footing it gives the construction of the model, the way it was driven at rest, and one mean firing rate.

## Conditions

- Model of: adult female *Drosophila melanogaster* whole brain. Not an animal experiment: no animals, temperature or preparation.
- Built on: FlyCircuit version 1.2 neuron images (Chiang 2011); 18,728 cells kept after removing cells with broken morphology and larval cells. Cell polarity (axon or dendrite) was not in the database and was estimated by an algorithm based on SPIN with manual correction. Neurotransmitters are said to be in the database; how they were used for the sign is not stated.
- Neuron model: multi-compartment Hodgkin-Huxley, with sodium, potassium and leak currents in the equations. No values are given for the specific membrane capacitance, membrane resistance, axial resistance, maximal conductances or reversal potentials of the whole-brain model, and no resting potential, threshold, refractory period or synaptic time constants.
- Synapses: double exponential decay synapse; time constants and weights not given in the text.
- Driven with: Gaussian white noise current, mean zero, standard deviation "greater than zero" (no value), into one compartment per cell.
- Run: step dt = 0.025 ms or 0.25 ms; simulated time 1 s in the timings. How long the activity was run for the firing rate, and how the rate was counted, is not stated.
- Nothing is said of the model running away, saturating or falling silent, and nothing of any tuning to prevent it.
- Not read for this matter: the benchmark model with silkmoth neuron BN_1056, the optimization of the simulator and its scaling on Fugaku (sections III, V-A).

## Claims

- The neurons are multi-compartment Hodgkin-Huxley models and each chemical synapse is a double exponential decay synapse. ^c01
    - kind:: model
    - where:: III-A, Model framework
    - quote:: "synaptic contacts were implemented using the double exponential decay synapse model"
    - about:: [[whole-brain model]], [[synaptic time constant]]
    - note:: No time constants are given for the synapse.
- The model has 18,728 neurons and 344,861 synapses, an average of 36.8 synapses per neuron, with a fat-tailed distribution of synapses over neurons. ^c02
    - kind:: model
    - where:: IV-B-4, Constructed whole-brain model of Drosophila; Fig. 6
    - quote:: "The model consisted of 18,728 neurons. The total number of synapses was 344,861, and the average number of synapses per neuron was 36.8. The distribution of neurons as shown in Fig.6, was fat tailed."
    - about:: [[synapse count]], [[whole-brain model]]
    - note:: Synapses here are estimated contacts between FlyCircuit neurons, not counted by electron microscopy.
- The number of output synapses of each neuron was set to about 10 to 100: each neuron's number of synapses was normalized into that range. ^c03
    - kind:: model
    - where:: IV-B-3, Synaptic connection estimation
    - quote:: "the output per neuron was set to about 10 to 100, and the number of synapses of each neuron was normalized so as to be within this range."
    - about:: [[synapse count]], [[whole-brain model]]
    - note:: The range was chosen from reports of synapse numbers in the antennal lobe, the mushroom body calyx and the silkmoth (see Leads).
- The existence and number of synapses between two neurons come from Peter's rule: more synapses where the output (axon) and input (dendrite) regions of two neurons are closer. ^c04
    - kind:: model
    - where:: IV-B-3, Synaptic connection estimation
    - quote:: "This algorithm infers that the number of synapses between any given two neurons is inversely correlated to the distances between their output (axon) and input (dendrite) regions."
    - about:: [[synapse count]], [[whole-brain model]]
- A synapse was allowed between compartments only up to a distance of 3.2 µm, chosen because the registration error of the standard brain is 1.1 µm on average (standard deviation 0.2 µm). ^c05
    - kind:: model
    - where:: IV-B-3, Synaptic connection estimation
    - quote:: "Threshold for the existence of synaptic connections was 3.2µm"
    - quote:: "the local registration error in FlyCircuit's standard brain, the database we used for this study, was 1.1µm on average, with a standard deviation of 0.2µm"
    - about:: [[synapse count]]
    - note:: The registration error is a property of the FlyCircuit standard brain, reported there by the source's reference [18].
- The model's synapse file gives each postsynaptic site a neurotransmitter type and a synaptic strength, and the strength field is not used. ^c06
    - kind:: model
    - where:: IV-B-4, NRC format, POSTSYN definition; Listing 6
    - quote:: "POSTSYN: Post-synapse definition The arguments, in order, are: synapse ID, cell ID, compartment location, synapse type, neurotransmitter type, synaptic strength (not used here), and presynaptic cell ID"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
    - note:: In the example lines of Listing 6 the transmitter type reads "unknown" and the type "Chemi". The text does not say how the sign of a synapse was set in the whole-brain run.
- FlyCircuit was chosen as the source of neurons because it covers almost the whole brain and includes the neurotransmitters of the neurons. ^c07
    - kind:: model
    - where:: IV-B-1, Neuron data
    - quote:: "The major advantages of FlyCircuit are that it contains neurons from almost the entire brain and includes their neurotransmitters."
    - about:: [[sign of transmission]]
    - note:: Listing 6's transmitter field reads "unknown"; the source does not say whether the database's transmitter entries were used.
- The "Resting State" is defined as no external input such as sensory input, and was produced by injecting Gaussian white noise current into every cell. ^c08
    - kind:: model
    - where:: IV-C, Whole-brain simulation of Drosophila
    - quote:: "Resting State refers to a state in which there is no external input such as sensory input, and is the basic state for the brain."
    - quote:: "Stimulus: Gaussian white noise current We applied a current injection that follows a constant Gaussian distribution with mean zero and standard deviation greater than zero."
    - about:: [[ongoing brain activity]], [[whole-brain model]]
    - note:: The standard deviation of the current is not given. The model's rest is therefore not silence: it is held up by an injected noise current in every neuron, an input an experimenter applies and not part of the model's wiring.
- The noise current was injected into one compartment per cell: the centre of a local interneuron, or the end of a dendrite for other neuron types. ^c09
    - kind:: model
    - where:: IV-C, Whole-brain simulation of Drosophila
    - quote:: "One compartment from the center part for local interneurons, and one compartment from the endpoint of a dendrite for other neuron types, were used as input targets."
    - about:: [[whole-brain model]], [[ongoing brain activity]]
- In the Resting State simulation the average spike firing rate was 3.2 Hz with a spread of 8.6 Hz. ^c10
    - kind:: model
    - where:: V-B, Whole-brain simulation of Drosophila
    - quote:: "The average spike firing rate in this Resting State simulation was 3.2±8.6 Hz."
    - about:: [[spontaneous firing rate]], [[whole-brain model]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Not a measurement of the fly. Whether "±8.6" is a standard deviation over neurons or over time, the duration of the run and the counting method are not stated. A spread larger than the mean means that rates differ much from neuron to neuron or that the distribution is skewed (our arithmetic: the rate cannot be below zero).
- The model's resting rate is judged to reproduce the overall behaviour of resting neurons in the fly brain, by comparison with a reported mean rate of 4 ± 0.7 Hz for antennal lobe projection neurons and 4.0 to 16.8 Hz for antennal lobe local interneurons. ^c11
    - kind:: interpretation
    - where:: V-B, Whole-brain simulation of Drosophila
    - quote:: "Our Resting State simulation thus reproduces the overall behavior of resting state neurons in the Drosophila brain."
    - about:: [[spontaneous firing rate]], [[whole-brain model]]
    - bears-on:: [[Q016 resting state|Q016]]
    - supports:: [[Higuchi 2022#^c10]]
    - note:: The check is a comparison of one mean over the whole model with the rates of two antennal lobe classes taken from other sources (see Leads); no comparison per cell class or of the distribution is shown. The range for local interneurons is printed "4.0 16.8 Hz", with the dash lost in the PDF's text and on the page.
- The projection neurons and local interneurons of the antennal lobe were given their physiological properties by adjusting maximal conductances of Na+, K+, Ca2+ and AHP channels heuristically; the other neurons were built as the rest of the model. ^c12
    - kind:: model
    - where:: V-C, Olfactory system
    - quote:: "Physiological properties of PNs and LNs were constructed by adjusting maximal conductances of Na + , K + , Ca 2+ , and AHP ion channels heuristically as [38] and [39]."
    - about:: [[whole-brain model]]
    - note:: Applies to the olfactory pathway reconstruction (uniglomerular and multiglomerular projection neurons, local interneurons, Kenyon cells, DPM, DANs, MBONs); the conductance values are not given.
- Olfactory receptor neurons were built as rods and driven by Poisson processes to reproduce time courses reported for coeloconic sensilla. ^c13
    - kind:: model
    - where:: V-C, Olfactory system
    - quote:: "The olfactory responses in ORNs were generated using Poisson processes to reproduce time courses reported in [37]."
    - about:: [[whole-brain model]]
- A standard spike-timing dependent plasticity rule was implemented in the mushroom body lobes, and the synaptic weights between Kenyon cells and MBON6 rose during training with a reward signal on dopamine neurons. ^c14
    - kind:: model
    - where:: V-C, Olfactory system; Fig. 20
    - quote:: "A standard STDP (Spike-timing dependent synaptic plasticity) mechanism was implemented in the MB-lobes."
    - quote:: "Synaptic weights between KC and MBON6 were increased during training(Fig.20)"
    - about:: [[whole-brain model]], [[short-term plasticity]]
    - note:: STDP is a long-term rule; no short-term depression or facilitation is reported. Subject for long-term plasticity is missing. Figures not read as data.
- Many biophysical parameters of the model are not known: the spatial distribution and kinetics of ion channels, and the synaptic weights of each synapse, were determined heuristically, and the authors expect error in them. ^c15
    - kind:: interpretation
    - where:: VI, Conclusions and Future work
    - quote:: "Of cause this complex and nonlinear simulation include some error in many biophysical parameters, for example ion channels' spatial distributions, and these kinetics, synaptic weights of each synapse that we heuristically determined."
    - about:: [[whole-brain model]], [[synaptic strength per contact]]
- A time step of 0.25 ms in place of 0.025 ms let the model run 1 s of activity in 0.97 s on Fugaku. ^c16
    - kind:: model
    - where:: V-B, Whole-brain simulation of Drosophila
    - quote:: "When step time dt was increased to 0.25ms, the simulation execution time for 1 second was 0.97 seconds in the model, and real-time simulation was achieved."
    - about:: [[whole-brain model]]
    - note:: The text does not say whether the activity (the 3.2 Hz) was checked at the larger step.

## Leads

- Wilson RI, Turner GC, Laurent G (2004) Transformation of olfactory representations in the Drosophila antennal lobe. Science 303(5656):366-370 (source's [35]): the mean firing rate of antennal lobe projection neurons without stimulation, given here as 4 ± 0.7 Hz.
- Chou YH, Spletter ML, Yaksi E, Leong JCS, Wilson RI, Luo L (2010) Diversity and wiring variability of olfactory local interneurons in the Drosophila antennal lobe. Nat Neurosci 13(4):439-449 (source's [36]): spontaneous firing of antennal lobe local interneurons, given here as "4.0 16.8 Hz".
- Kazama H, Wilson RI (2009) Origins of correlated activity in an olfactory circuit. Nat Neurosci 12(9):1136 (source's [38]) and Seki Y, Rybak J, Wicher D, Sachse S, Hansson BS (2010) J Neurophysiol 104(2):1007-1019 (source's [39]): the physiology the projection neurons and local interneurons were fitted to.
- Huang YC, Wang CT, Su TS, Kao KW, Lin YJ, Chuang CC, Chiang AS, Lo CC (2019) A single-cell level and connectome-derived computational model of the Drosophila brain. Front Neuroinform 12:99 (source's [3]): the earlier whole-brain model with 20,089 leaky integrate-and-fire neurons whose polarity and connectivity methods this model follows.
- Rybak J et al. (2016) J Comp Neurol 524(9):1920-1956 (source's [31]): post-synapse counts of antennal lobe neurons, "several to about 100".
- Butcher NJ et al. (2012) J Comp Neurol 520(10):2185-2201 (source's [32]): synapses of mushroom body calyx neurons, "several dozens".
- Chiang A-S et al. (2011) Three-dimensional reconstruction of brain-wide wiring networks in Drosophila at single-cell resolution. Curr Biol 21(1):1-11 (source's [18]): FlyCircuit, and the registration error of its standard brain.
- Bates AS et al. (2020) Complete connectomic reconstruction of olfactory projection neurons in the fly brain. Curr Biol 30(16):3183-3199 (source's [30], its reference is split in the transcription): given for a distance of about 1 µm or less between axon terminals and dendrites at which synapses can exist.
- Yao CA, Ignell R, Carlson JR (2005) J Neurosci 25(37):8359-8367 (source's [37]): olfactory receptor neuron response time courses.
- No supplementary file was given.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1101/2022.11.01.512969
- By Europe PMC's record: High performance, large-scale multi-compartment Hodgkin-Huxley simulation of Drosophila’s whole-brain neural circuit model **, 2022. Open access: no.
- Directory: paper/
    - `2022.11.01.512969.full.pdf`: a PDF from https://www.biorxiv.org/content/biorxiv/early/2022/11/01/2022.11.01.512969.full.pdf, a copy Europe PMC's record lists as free. It may be the accepted manuscript or a preprint and not the journal's pages.
    - `2022.11.01.512969.full.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **What was compared with the pages** (`2022.11.01.512969.full.settled.txt`): 2026-11-18. All 12 pages, by helpers: equations 1 to 11 written in from the page (1 to 10 agree term for term with the PDF's own text, including the plus sign the article prints before each β term of equations 3 to 5); no number or unit differed. Left as the converter has it: the list of references is out of the page's order, and one reference is split.
