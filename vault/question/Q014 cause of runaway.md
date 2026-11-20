---
id: Q014
title: What makes MaleCNS run away under the published model?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---
On MaleCNS the published model goes from silence to a million spikes per second on any input and stays there. Which causes account for it, and in what shares?

## Why it matters

It decides what the default model can be used for, how fast the kernel runs, and what a faithful fix would be. [[saturation]] is the page for this question and holds its full context.

## What is known

- Three measured contributions and seven hypotheses with their status are in [[saturation]], sections [[saturation#3. What is known about the cause|3]] and 4.
- Four driven neurons are enough to start it ([[findings]], entry [[findings#11. Under the published signs, four neurons start the runaway|11]]).
- An independent group simulated MaleCNS with the Shiu model under the published sign rule at 0.275 mV per contact, every proofread neuron, taste cells at 200 Hz, and reports robust [[MN9]] firing (Tastekin et al. 2026, text read). It reports no other neuron, so it does not say whether the rest of the brain ran away.

## Tried

- See [[saturation]], section 3.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[1 connectomes|docs/literature-sources/1-connectomes.md]], "Notes for the reviewer"): the weight per contact may not carry from one connectome to another. The MaleCNS article's methods are said to scale male connection weights by 0.581 to compare them with FlyWire, and [[Scheffer 2025]] (a preprint) to report over 40% more synapses in volumes imaged as MaleCNS was than in serial sections. The search agent's arithmetic, not a source's: 0.275 mV × 0.581 is about 0.16 mV, below the 0.2 mV of `settled`. An arm at that weight is worth writing. [[Li 2026]] (a preprint) fits a whole-brain model to recorded spontaneous activity and names a sparse set of inhibitory hub neurons as what holds the resting state. The topic of whole-brain models was not searched (`docs/literature-sources/README.md`).
- 2026-11-16, later: the topic of whole-brain models was searched in a separate session (`meta/research/review/whole-brain.md`, "Notes for the reviewer"). Leads from abstracts as that search read them, none yet read by the project: [[Minnick 2026]] runs a brain-and-cord connectome as a spiking network with a published brain model's untuned parameters; its abstract says nothing of saturation, so whether and how it avoided this runaway is the first thing to read it for. [[Pospisil 2024]] gives a linear model of the whole brain that could serve as a cheap predictor of which loops dominate. Hürkey 2023 shows the flight motor neurons held out of synchrony by weak electrical synapses, so activity that outlasts its input there ([[limitations|limitations.md]], [[limitations#^C5|C5]]) may be a network that needs its gap junctions and not only a loop that needs inhibition.

- 2026-11-20: the sources the index lists for this were read into the vault (55 for the model's footing; [[network stability]], [[whole-brain model]], [[synapse count]] and [[synaptic strength per contact]] say what they say together), and H2 was run as an experiment ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings#34. Correcting the weight for the dataset's higher synapse counts does not end the runaway; at the project's own ratio the network sits on its edge|finding 34]]).
    - *No source reports this runaway or explains it.* The published model's article reports no test of the network with its input removed ([[Shiu 2024#^c15]], [[Shiu 2024#^c16]]: the weight was chosen from one motor neuron's rate). The lead that an independent group ran MaleCNS and saw no runaway stands as it was: it reports one neuron.
    - *Other groups that run a connectome as a network arrange its stability by hand*, each in its own way: one class of connection in the antennal lobe scaled to 0.15 after it sustained itself with no input ([[Minnick 2026#^c28]]); a matrix "scaled for stability" ([[Pospisil 2024]]); constants per cell type and a penalty on silent or exploding activity during fitting ([[Lappalainen 2024]]); strengths per class with most random choices seizing or silent ([[Kakaria 2017]]); and, for macaque cortex, counts changed by 11% ([[Schuecker 2017]]). [[network stability]] has the claims.
    - *Two models run away when inhibition is taken out*, as this one does when a prediction turns an inhibitory cell excitatory (H1, H3): a fitted rate model when a few inhibitory cells are silenced ([[Li 2026]]) and the published model with noise when weak edges are removed ([[An 2026#^c22]]).
    - *H2, measured:* scaling the weight by each ratio a source gives between the datasets' synapse counts (0.79, 1/1.49, 0.581) leaves 840, 630 and 490 thousand spikes a second after the input has ended. At this project's 1/1.9 the network is at its boundary: some flies run away, some do not. The 0.581 of the entry of 2026-11-16 is the preprint's figure ([[Berg 2025#^c01]]); the published article gives 0.79 for the same step ([[Berg 2026#^c13]]).
    - *H6 and H7 have support from the fly and no test here.* Strength goes with the count inside one receiving cell ([[Tobin 2017#^c21]]) and not between cells: larger cells get less from each synapse and have more of them ([[Tobin 2017#^c26]]), and it is the count over the cell's surface that predicts a measured connection ([[Liu 2022#^c09]]). The one synapse measured at rest depresses with use ([[Kazama 2009#^c23]]). [[synaptic strength per contact]] and [[short-term plasticity]] have the claims.
    - *H4, the brakes that do not spike:* confirmed for the optic lobe by recordings ([[graded transmission]]); for the mushroom body nothing was read (Lin 2014 and Amin 2020 are cited in [[saturation]] from abstracts).
    - *Listed for this and not read:* none of the sources the index lists for Q014 was left unread but those with no text on this machine; `uv run intake --list` names them.
- 2026-11-20, later: two of the next steps were run ([[fidelity]], section [[fidelity#24. The runaway: the loop through the nerve cord, and the authors' rule for the weight|24]]; [[findings#37. The runaway is the brain's own: taking away the nerve cord does not end it, and the authors' rule for the weight gives the published weight again|finding 37]]). *H5 is not the cause:* silencing the ascending neurons, the descending neurons or the whole nerve cord leaves the central brain at 33 Hz a neuron. *The authors' rule for the weight gives the published weight again on MaleCNS* (67 Hz of [[MN9]] at 100 Hz of sugar is reached between 0.25 and 0.275 mV), while stability asks for half of it: the path to the motor neuron and the brain's loops do not scale alike between the two connectomes.
- 2026-11-20, later still: the contact counts of the two connectomes were compared by matched pair of cell types, and a correction run ([[fidelity]], section [[fidelity#25. Where MaleCNS's extra contacts are, and a correction class by class|25]]; [[findings#38. MaleCNS's extra contacts sit in the brain's loops more than on its paths out|finding 38]]). MaleCNS has 1.54 times FlyWire's contacts overall, 1.2 to 1.4 times on the paths out and 2 to 2.5 times in the loops the runaway lives in. Scaling three classes' outputs to FlyWire's counts halves the saturated firing; nothing coarse brings it to rest.

## Next step

- A graph policy that brings each pair of cell types' contact count to FlyWire's, as a named variant, off by default, and `onset` on it. It is code in the graph builder; the comparison it would use is `scripts/contact-counts/compare.py`.
- With the counts corrected, the antennal lobe still sustains itself: [[Q012 lln1 bc sign|Q012]] is then the next thing to read for.
- Record which cell classes fire, in order, in the 100 ms it takes to saturate, to find where the growth starts (H1, H3, H4).
- Count the share of connections from unclassified and modulatory neurons on FlyWire v630 (H1).
- H6 as an arm: a graph policy that compresses contact counts. It needs a rule in the bench for a function of the count; the bench has only a scale.
- H7 (depression at the receptor neurons' synapse, with the two constants [[Kazama 2009#^c28]] gives) is a change to the neuron model and goes in as a named variant, off by default.

## When answered, update

- [[saturation]]
- [[fidelity]], sections [[fidelity#5. MaleCNS under the published signs does not come back to rest|5]] to [[fidelity#8. Weight per contact and contact threshold|8]] and [[fidelity#11. The model presets|11]] (dated notes)
- `python/drosophila/preset.py`
- [[plan]], section [[plan#1. Summary|1]] and decision 3
- [[Q012 lln1 bc sign|Q012]]
