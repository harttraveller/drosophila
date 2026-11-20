---
kind: source
key: kakaria-2017
title: "Ring Attractor Dynamics Emerge from a Spiking Model of the Entire Protocerebral Bridge"
authors: Kakaria KS, de Bivort BL
year: 2017
journal: Frontiers in Behavioral Neuroscience
doi: 10.3389/fnbeh.2017.00008
stage: partial
text: paper/PMC5306390.md
conditions: A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.
read: 2026-11-20, for the model's footing; Abstract, Introduction, Materials and Methods, Results and Discussion read whole (the reference list not read); from the publisher's XML.
---
A spiking model of the Drosophila protocerebral bridge and ellipsoid body circuit (60 model neurons in four classes), wired from the overlap of axonal and dendritic arbors seen by light microscopy, with one strength and one sign for each class-to-class connection. It is driven by background Poisson spikes and by stronger Poisson input standing for a visual cue, and it is checked against the published calcium imaging of a "bump" of activity. Its parameter space is swept to find what makes the circuit silent, seize or form a bump.

## Conditions

- What was modelled: the circuit of the PB-EB cell classes P-EN, P-EG, E-PG and Pintr, 60 model neurons in all. Neurons with the same morphology at the level of neuropil compartments are one model neuron. No autapses. Information flows only from dendritic to axonal compartments.
- Neuron model: leaky integrate-and-fire, Euler's method, step 0.1 ms; the same constants in every neuron (see the claims). Inputs from outside the circuit reach the E-PGs only.
- Input: Poisson spikes upstream of the E-PGs, 5 Hz in the background, up to 120 Hz in a few E-PG inputs standing for a cue.
- Noise: Gaussian noise added to every neuron at every step (see the claims).
- Data the model was built on: the morphological catalogue of Wolff et al. 2015 (light microscopy). No synapse counts, no electrophysiology of these cells.
- Checked against: the calcium imaging of E-PG neurons in walking flies by Seelig and Jayaraman 2015, by the likeness of qualitative behaviours, not by a number.
- Code: MATLAB 2015a and 2016a; the authors give an address for the code.
- Animal, sex, age, temperature: not applicable (a model).

## Claims

- The model neurons are leaky integrate-and-fire units, integrated by Euler's method with a step of 0.1 ms. ^c01
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "Leaky-integrate-and-fire dynamics were used to simulate spiking neurons, and implemented using Euler’s method to evaluate the following equation, with Δ*t* = 10<sup>−4</sup> s"
    - about:: [[whole-brain model]], [[spike threshold]]
    - note:: A model of 60 neurons of one circuit, not of the whole brain; listed under that subject for its neuron model.
- Every model neuron has a membrane capacitance of 0.002 μF, taken from a surface area of 10^-3 cm^2. ^c02
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "*C*<sub>m</sub> is the membrane capacitance (0.002 μF in all neurons, assuming a surface area of 10<sup>−3</sup>cm<sup>2</sup>; Gouwens and Wilson, [2009])"
    - about:: [[membrane capacitance]]
- Every model neuron has a resting potential of −52 mV. ^c03
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "*V*<sub>0</sub> is the resting potential (−52 mV in all neurons; Rohrbough and Broadie, [2002]; Sheeba et al., [2008])"
    - about:: [[resting membrane potential]]
- Every model neuron has a membrane resistance of 10 MΩ. ^c04
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "*R*<sub>m</sub> is the membrane resistance (10 MΩ in all neurons; Gouwens and Wilson, [2009])"
    - about:: [[input resistance]], [[membrane time constant]]
    - note:: The time constant is not given. Our arithmetic: 10 MΩ times 0.002 μF is 20 ms.
- A model neuron fires when its voltage reaches −45 mV, 7 mV above rest. ^c05
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "the firing threshold of −45 mV (*V*<sub>thr</sub>; Sheeba et al., [2008]; Gouwens and Wilson, [2009])"
    - about:: [[spike threshold]]
    - note:: Our arithmetic for the 7 mV: −45 minus −52. A refractory period is not stated; the voltage is not said to be reset or held after a spike.
- When a model neuron fires, a templated spike of 2 ms is inserted in its voltage trace, with a peak of 20 mV that is cosmetic and an undershoot to −72 mV. ^c06
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "is the (purely cosmetic, as it does not affect the circuit dynamics) peak action potential voltage (20 mV"
    - quote:: "*V*<sub>min</sub> is the spike undershoot voltage (−72 mV; Nagel et al., [2015])"
    - quote:: "*t*<sub>AP</sub> is the length of an action potential (2 ms; Gouwens and Wilson, [2009]; Gaudry et al., [2013])"
    - about:: [[spike threshold]], [[refractory period]]
- A spike adds to the sending neuron's output current a templated postsynaptic current with an amplitude of 5 nA and a decay half-life of 5 ms. ^c07
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "*I*<sub>PSC</sub> is the amplitude of a PSC (5 nA; Gaudry et al., [2013])"
    - quote:: "*t*<sub>PSC</sub> is the half-life of PSC decay (5 ms; Gaudry et al., [2013])"
    - about:: [[synaptic time constant]], [[synaptic strength per contact]]
    - note:: The current rises over 2 ms and is cut off after 2 ms plus 7 half-lives. No synaptic delay is stated.
- The rise of the postsynaptic current is given as lasting 2 ms in the equation, and the text calls it "2 s of rise time". ^c08
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "corresponding to 2 s of rise time plus 7 times the decay half-life"
    - about:: [[synaptic time constant]]
    - note:: The equation's range is 0 < t < 2 with t in ms, so "2 s" is most likely a slip for 2 ms. Not settled by the text.
- An excitatory and an inhibitory postsynaptic current are assumed to have the same magnitude and opposite sign. ^c09
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "excitatory and inhibitory PSCs were assumed to have the same magnitude but opposite sign"
    - about:: [[sign of transmission]]
- The strength of a connection is a number of postsynaptic-current equivalents per spike. ^c10
    - kind:: model
    - where:: Materials and Methods, Circuit Physiological Assumptions
    - quote:: "Strength of synapses was implemented as the number of PSC equivalents per action potential."
    - about:: [[synaptic strength per contact]]
- All synapses between two classes of neurons are assumed to have the same strength, and the strengths and signs of these class-to-class connections are the free parameters of the model. ^c11
    - kind:: model
    - where:: Materials and Methods, Circuit Physiological Assumptions
    - quote:: "The important free parameters of the model were the strengths and signs of the synapses between each type of neuron."
    - quote:: "We assume that the strengths of all synapses between two classes of neurons"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: Strength does not come from a count of contacts: no synapse counts were available, only compartment overlap seen by light microscopy.
- A model connection exists wherever an axonal arbor and a dendritic arbor overlap in one neuropil compartment, though the authors note that this is not necessarily a connection. ^c12
    - kind:: model
    - where:: Discussion; Figure 1 legend
    - quote:: "We also make the assumption that if an axon and dendrite overlap in a compartment then they are connected, but this is not necessarily the case."
    - quote:: "Overlap of an axonal arbor and a dendritic arbor within a single anatomical compartment (gray regions) is sufficient to postulate a synapse between neurons."
    - about:: [[synapse count]]
- In the starting configuration every class-to-class connection has a strength of 20 postsynaptic currents, chosen "rather arbitrarily", except the Pintr connections onto P-EN and P-EG, which have 15. ^c13
    - kind:: model
    - where:: Results, Bump Circuit Dynamics
    - quote:: "we assumed, rather arbitrarily, that all synapse classes had a strength of 20 PSCs"
    - quote:: "if the inhibitory synapses between the Pintrs and the P-ENs and those between the Pintrs and P-EGs had strengths of 15"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
    - note:: Strengths were then explored by hand; adjusting only the Pintr onto P-EG and Pintr onto P-EN strengths was enough, by the authors' report ("Synapse strength parameters were explored manually").
- Every neuron is excitatory unless there is evidence otherwise; excitatory neurons give positive currents and inhibitory neurons negative currents. ^c14
    - kind:: model
    - where:: Materials and Methods, Circuit Physiological Assumptions
    - quote:: "Excitatory neurons induced positive, depolarizing currents in their postsynaptic partners and inhibitory neurons negative currents. We assumed all neurons were excitatory unless we had evidence otherwise."
    - about:: [[sign of transmission]]
- The Pintr neurons are taken as inhibitory because they are glutamatergic and their connectivity resembles that of other inhibitory local neurons. ^c15
    - kind:: model
    - where:: Materials and Methods, Circuit Physiological Assumptions
    - quote:: "The Pintrs are glutamatergic (Daniels et al., [2008]) and possess connectivity similar to other inhibitory local neurons in spatially compartmentalized neuropils"
    - quote:: "therefore we assumed they are inhibitory (Liu and Wilson, [2013])"
    - about:: [[glutamate]], [[glutamate receptors]], [[sign of transmission]]
    - note:: An assumption from transmitter and analogy; no receptor or physiology of Pintr targets is given.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- All neurons upstream of the E-PGs are given background firing as a Poisson process at a mean rate of 5 Hz. ^c16
    - kind:: model
    - where:: Materials and Methods, Circuit Physiological Assumptions
    - quote:: "We assumed that background activity in these upstream neurons produced a Poisson-process sequence of action potentials with a mean rate of 5 Hz."
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
    - note:: An assumed rate, not a measured one.
- Each spike upstream of an E-PG gives it the current of one postsynaptic current, and a cue is represented by Poisson spikes at rates peaking at 120 Hz in some E-PG inputs. ^c17
    - kind:: model
    - where:: Materials and Methods, Circuit Physiological Assumptions
    - quote:: "These action potentials induced in the E-PGs excitatory currents with a strength equivalent of one PSC each."
    - quote:: "Poisson-process spikes at higher rates (peaking at 120 Hz) in subsets of E-PG types represented sensory-like input into the PB"
    - about:: [[whole-brain model]]
- Gaussian noise with mean zero and a standard deviation of 3 × 10^-10 V is added to every neuron at every time step, so that the bump can move spontaneously. ^c18
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "random Gaussian noise with mean zero and standard deviation of 3 × 10<sup>−10</sup>V was added to each neuron in each timestep."
    - about:: [[ongoing brain activity]], [[network stability]]
    - note:: The unit is as printed (V). Whether the noise is a voltage per step or per unit time is not stated.
- Electrical coupling is not included in the model, although the authors say it is common in insect neurons. ^c19
    - kind:: model
    - where:: Discussion
    - quote:: "but we have not included any in our model"
    - about:: [[electrical synapses]]
- Every neuron is assumed to have the same integration and firing dynamics, though the authors note that dynamics can differ widely with ion channel expression. ^c20
    - kind:: model
    - where:: Discussion
    - quote:: "we have assumed that every neuron has the same integration and firing dynamics despite the fact that the dynamics can vary significantly based on specific ion channel expression levels"
    - about:: [[whole-brain model]]
- The constants were chosen to match a generic spiking neuron, and the authors say they agree with various Drosophila measurements or with measurements of PB neurons in other species. ^c21
    - kind:: model
    - where:: Materials and Methods, Circuit Simulations
    - quote:: "We used parameter values that correspond to a generic spiking neuron (Hodgkin and Huxley, [1952]), but these values are consistent with various *Drosophila* measurements or measurements of PB neurons in other species."
    - about:: [[whole-brain model]]
    - note:: The constants are cited to other cells and tissues (the sources in each claim above), not to measurements of the PB neurons modelled.
- In the model a single spike upstream of one E-PG is enough to start a bump of activity that lasts indefinitely with no further input spike. ^c22
    - kind:: model
    - where:: Results, Bump Relation to Action Potentials; Figure 3A,B
    - quote:: "even a single action potential upstream of a single input E-PG was sufficient to induce a bump at the position of that action potential that would persist indefinitely in the absence of further action potentials"
    - about:: [[network stability]], [[ongoing brain activity]]
    - note:: A circuit with recurrent excitation kept going by itself, in a model with 5 Hz background input; it is not silent when nothing is driven, though a bump needs an input to start.
    - bears-on:: [[Q016 resting state|Q016]]
- In the model, activity can vanish for tens of milliseconds, with no neuron of the circuit firing, and return at the same position, which the authors take to mean it is held in subthreshold voltages. ^c23
    - kind:: model
    - where:: Results, Bump Relation to Action Potentials; Figure 3C-E
    - quote:: "During these periods, none of the PB neurons would fire any action potentials, even if there were occasional action potentials in the neurons upstream of the E-PGs."
    - quote:: "This implies that the bump can be “stored” in sub-threshold potentials."
    - about:: [[ongoing brain activity]], [[network stability]]
- In the dark, with only background input, the bump drifts at about one glomerulus a second, which the authors say is comparable to what is seen in vivo. ^c24
    - kind:: model
    - where:: Results, Bump Circuit Dynamics; Figure 2D
    - quote:: "(approximately 1 glomeruli/s; Figure 2D)"
    - about:: [[ongoing brain activity]]
    - note:: The in vivo figure is not given in this text.
- The spontaneous shifts of the bump vanish when the input neurons carry no spike noise. ^c25
    - kind:: model
    - where:: Discussion; Figure 3B
    - quote:: "These shifts are absent when there is no spike noise in the input neurons (Figure 3B)."
    - about:: [[ongoing brain activity]]
- When the synapse strengths of the circuit were varied, the circuit fell into 15 modes of activity; three had neurons with essentially no activity and five had seizing neurons. ^c26
    - kind:: model
    - where:: Results, Synapse Strength Parameter Sensitivity; Figure 4
    - quote:: "Of 15 modes, three feature sets of neurons with essentially no activity (modes 1–3) and five feature sets of seizing neurons (modes 11–15)."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Of 24,000 circuits whose synapse strengths were each perturbed with noise of one standard deviation of the baseline value, the vast majority seized or were silent in at least one class, and about 1.5% worked as a ring attractor. ^c27
    - kind:: model
    - where:: Results, Synapse Strength Parameter Sensitivity
    - quote:: "The vast majority of circuits with these more broadly-sampled random parameter configurations seized or were silent in at least one neural subtype but a small portion (~1.5% of 24,000 random parameter configurations) exhibited correct bump phenomena."
    - about:: [[network stability]]
    - note:: Noise of that size reverses the sign of a parameter in 16% of cases, by the authors' account. Works for this 60-neuron circuit only.
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Raising or lowering a class's synapse strength by up to 50% seldom changed the circuit's mode of activity. ^c28
    - kind:: model
    - where:: Results, Synapse Strength Parameter Sensitivity; Figure 4C
    - quote:: "Increasing or decreasing the strength of a synapse class by up to 50% of its baseline value, for example, seldom changes the mode of circuit dynamics"
    - about:: [[network stability]], [[synaptic strength per contact]]
- Making the excitatory drive from the bridge onto the E-PG neurons stronger led, step by step, to too-stable bumps and then to seizure across the whole circuit. ^c29
    - kind:: model
    - where:: Results, Synapse Strength Parameter Sensitivity; Figure 4C
    - quote:: "Increasing the strength of that excitatory drive led to too-stable bumps without competitor selectivity (modes 9 and 10) and eventually seizure across the circuit (mode 11)."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Strengthening inhibition onto the P-EN or P-EG neurons, by reversing the excitatory input or by raising the inhibitory strength, silenced those neurons, while the opposite changes led to seizure. ^c30
    - kind:: model
    - where:: Results, Synapse Strength Parameter Sensitivity; Figure 4C
    - quote:: "Increasing inhibition of P-ENs (by either reversing the excitatory E-PG &gt; P-EN synapses or amplifying the strength of the inhibitory Pintr &gt; P-EN synapses), not surprisingly, eliminated activity in the P-ENs (mode 1)."
    - quote:: "Conversely, the opposite manipulations resulted in a too-stable bump (mode 10) and eventually seizure of the P-ENs (and E-PGs and Pintrs; modes 12 and 15)."
    - about:: [[tonic inhibition]], [[network stability]]
    - note:: Shown for P-ENs; the text gives the same pattern for P-EGs (modes 3, 8 and 13).
- In bump-producing circuits found by random search, almost every connection class could have its sign reversed, except the Pintr onto P-EN and Pintr onto P-EG connections, which could be silenced but not made excitatory. ^c31
    - kind:: model
    - where:: Results, Synapse Strength Parameter Sensitivity; Figure 4D
    - quote:: "Notably, almost all parameters could even have their sign reversed from excitatory to inhibitory or vice versa, and still contribute to a bump-producing circuit."
    - quote:: "The exceptions were the Pintr &gt; P-EN and Pintr &gt; P-EG synapses, which could be silenced but not converted into excitatory synapses, and still produce a bump."
    - about:: [[sign of transmission]], [[network stability]]
    - note:: With compensating changes in the other classes. A result about the model's behaviour, not about the fly's sign.
- A non-spiking graded-potential version of the circuit can also keep a bump with no input, but without the quick bump formation, precision or strong choice between competitors of the spiking version. ^c32
    - kind:: model
    - where:: Results, Bump Relation to Action Potentials; Discussion; Figure 3F,G
    - quote:: "Leaky-integrator implementations (without action potentials) of this model could also produce a bump that persisted in the absence of sensory input"
    - quote:: "However, the bump in this implementation did not have the same rapid spontaneous bump formation, spatial precision, or strong selectivity between competitors seen in the leaky-integrate-and-fire implementation"
    - about:: [[graded transmission]]
    - note:: In that version a connection passes a current of the maximum size times tanh(20 (Vj − V0)); the 20 was found by trial for the most bump-like dynamics.
- Groups of model neurons fire in synchrony, and the authors suggest the synchrony follows from the circuit's topology. ^c33
    - kind:: model
    - where:: Results, Bump Relation to Action Potentials; Discussion
    - quote:: "Several sets of neurons appeared to fire synchronously in the circuit (Figure 3E)"
    - quote:: "Thus, the synchrony in the system may be determined by its topology and not flexible enough to usefully code angular position."
    - about:: [[ongoing brain activity]]
- The model was checked only against the published calcium recordings of the E-PG neurons, qualitatively, by the likeness of its bump behaviours. ^c34
    - kind:: model
    - where:: Abstract; Results, Bump Circuit Dynamics
    - quote:: "we observed patterns of activity that closely resemble the reported Ca<sup>2+</sup> phenomena"
    - quote:: "This bump was almost always distributed over two or three glomeruli (25%–38% of the azimuthal axis), corresponding roughly to the size of the Ca<sup>2+</sup> bump they imaged"
    - about:: [[whole-brain model]]
    - note:: No spike rates, voltages or synaptic measurements of the neurons were compared.
- The authors name three assumptions of the model that may not hold: the direction of information flow, that overlap means connection, and that a contact is a functional synapse. ^c35
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Moreover, axons and dendrites which are in contact do not necessarily form functional synapses"
    - quote:: "Neurons that are adjacent with the resolution provided by light microscopy may not come into physical contact"
    - about:: [[synapse count]], [[whole-brain model]]

## Leads

- Seelig and Jayaraman 2015, calcium imaging of E-PG "wedge" neurons in a walking fly: the bump's stability in the dark, its fading when the fly is still, its jumps between identical stripes. The model is checked against these; read there.
- Gouwens and Wilson 2009; Rohrbough and Broadie 2002; Sheeba et al. 2008; Nagel et al. 2015; Gaudry et al. 2013: the sources of the model's constants (capacitance, resistance, resting potential, threshold, undershoot, spike length, postsynaptic current). Read there for the real values and for which cells they come from.
- Wolff et al. 2015 (the morphological catalogue of the PB) and Lin et al. 2013: where the connectivity comes from.
- Daniels et al. 2008, Liu and Wilson 2013, Chou et al. 2010, Fişek and Wilson 2014: the grounds for calling the Pintrs glutamatergic and inhibitory.
- Pereda 2014: electrical coupling in insect neurons.
- The authors' code, at the address in Materials and Methods, holds the exact parameter table behind Figure 1B (not given).

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.3389/fnbeh.2017.00008
- By Europe PMC's record: Ring Attractor Dynamics Emerge from a Spiking Model of the Entire Protocerebral Bridge. *Frontiers in behavioral neuroscience*, 2017. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5306390.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5306390.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 6, of which displayed: 6
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `fnbeh.2017.00008.pdf`: the journal's PDF, from https://www.frontiersin.org/articles/10.3389/fnbeh.2017.00008/pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 10 files, 0.7 MB. 10 are images (the article's figures among them).
