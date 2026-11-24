---
id: Q012
title: Is `lLN1_bc` excitatory or inhibitory in the fly?
status: open
opened: 2026-11-14
kind: literature
raised-by: agent
---
The `settled` preset makes the antennal lobe cell type [[lLN1_bc]], predicted cholinergic, inhibitory, because that stops the activity that lasts after a smell. Is the override right?

## Why it matters

It is one of three changes `settled` needs to come back to rest, and it has no source. If the prediction is right, the override hides a different problem.

## What is known

- Read on 2026-11-24 ([[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]]):
    - **Nearly all local neurons of the antennal lobe are GABAergic by staining**, one to four in a hundred of those counted cholinergic, and a larger minority neither ([[Chou 2010#^c04]], [[Chou 2010#^c08]], [[Chou 2010#^c09]], [[Seki 2010#^c03]]); many are glutamatergic ([[Chou 2010#^c05]]).
    - **The excitatory local neurons excite projection neurons through electrical synapses**, and their cholinergic synapses go onto inhibitory local neurons ([[Yaksi 2010#^c27]], [[Yaksi 2010#^c28]], [[Yaksi 2010#^c37]]).
    - **Both connectomes predict about a third of the local neurons cholinergic** (137 of 420 in MaleCNS), ten to thirty times what staining finds.
- [[lLN1_bc]]: 30 neurons, predicted [[acetylcholine]] in MaleCNS and dopamine in FlyWire's annotations, excitatory under the published rule in both. Which published class of local neuron it is has not been found in a source.
- [[GLNO]] is not a local neuron of the antennal lobe's kind in question here: its lineage is glutamatergic by the dataset's ground truth, so the published rule makes it inhibitory ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]).
- In the model the saturation hangs on the whole class and not on one type: on FlyWire, [[lLN1_bc]] made inhibitory leaves the lobe saturated, and every local neuron made inhibitory does not ([[fidelity]], section [[fidelity#29. The antennal lobe: its local neurons' signs, on FlyWire and on MaleCNS|29]]).

## Tried

- 2026-11-14: abstracts of the two articles above.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[3 neurons and synapses|docs/literature-sources/3-neurons-and-synapses.md]], "Notes for the reviewer"): [[Seki 2010]] says the local neurons labelled by one driver, earlier reported as cholinergic, were mostly GABAergic. [[Yaksi 2010]] and Huang 2010 say the excitatory local neurons excite projection neurons through electrical synapses, which the connectome does not hold, and also drive inhibitory local neurons. Schenk 2023 and Barth-Maron 2023 report antennal lobe local neurons that do not spike. Whether [[lLN1_bc]] is one of these populations was not found; Schlegel 2021 and Barth-Maron 2023 are where to look. Virtual Fly Brain's pages are said to disagree on its transmitter.
- 2026-11-21: not an answer, two things that bear on it ([[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]). The published model's FlyWire files have [[GLNO]] as inhibitory (predicted GABA there; no usable prediction in MaleCNS), which agrees with what `settled` does to it, and giving [[GLNO]] its excitation back is enough alone to bring the runaway after sugar back. [[lLN1_bc]] is excitatory under the published rule in both datasets' labels (cholinergic here, dopamine there), so FlyWire's label does not support making it inhibitory. And on FlyWire itself the antennal lobe saturates when the receptor neurons fire at their resting rate ([[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|finding 39]]): the smell's lasting activity is not special to MaleCNS.
- 2026-11-24: this is now what the runaway comes down to ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]; [[findings#41. The neurons with no transmitter prediction are mostly inhibitory by lineage; signed that way, the whole runaway comes down to one cell type of the antennal lobe|finding 41]]). With the unpredicted neurons signed by their lineage and the counts brought to FlyWire's, every other part of the runaway is gone and the antennal lobe still saturates after a smell; with [[lLN1_bc]] made inhibitory as well the network is silent after every sense. For [[GLNO]] the question is settled as far as lineage can settle it: its lineage is glutamatergic by the dataset's ground-truth table, so the published rule makes it inhibitory.
- 2026-11-24, later: [[Chou 2010]], [[Seki 2010]] and [[Yaksi 2010]] read; FlyWire and MaleCNS run with the local neurons' signs changed ([[fidelity]], section [[fidelity#29. The antennal lobe: its local neurons' signs, on FlyWire and on MaleCNS|29]]; [[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]]). The override of `settled` is right in direction for a reason it did not have: a local neuron predicted cholinergic is, by the staining, far more likely GABAergic than cholinergic. It is too narrow: the same holds for the other 107 predicted cholinergic.

## Next step

- **The rule into a variant**, with the others of [[Q014 cause of runaway|Q014]]: a local neuron of the antennal lobe inhibits unless a source says it excites. Declared in [[deviations]] with what would replace it: the excitatory local neurons identified by type, and electrical synapses for what they do to projection neurons.
- Which connectome types the excitatory local neurons are. Listed for this and without text here: Olsen 2008, Liu 2013, Huang 2010, Shang 2007. The connectomes' own articles on the antennal lobe may name them.
- Why the projection neurons rest below the fly's rate once the lobe is stable: the receptor neurons' synapse ([[Kazama 2009]]), and the electrical coupling the model lacks.

## When answered, update

- `python/drosophila/preset.py`, the antennal lobe addition
- [[saturation]], H3
- [[fidelity]], sections [[fidelity#7. Activity that outlasts its input|7]], [[fidelity#11. The model presets|11]] and [[fidelity#12. Not done, and open|12]] (dated notes)
- [[deviations]], section 5
- [[findings]], entry [[findings#18. What the literature check changed|18]]
