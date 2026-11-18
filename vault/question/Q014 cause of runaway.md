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

## Next step

- The tests of [[saturation]], section [[saturation#6. Next tests, in order of cost|6]], cheapest first: silence the ascending neurons and repeat `onset` (H5); count the share of connections from unclassified and modulatory neurons on FlyWire v630 (H1).

## When answered, update

- [[saturation]]
- [[fidelity]], sections [[fidelity#5. MaleCNS under the published signs does not come back to rest|5]] to [[fidelity#8. Weight per contact and contact threshold|8]] and [[fidelity#11. The model presets|11]] (dated notes)
- `python/drosophila/preset.py`
- [[plan]], section [[plan#1. Summary|1]] and decision 3
- [[Q012 lln1 bc sign|Q012]]
