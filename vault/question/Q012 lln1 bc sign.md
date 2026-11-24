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

- 30 neurons, predicted [[acetylcholine]]; they fire at 323 Hz in the loop that follows a smell ([[fidelity]], section [[fidelity#7. Activity that outlasts its input|7]]). One reference project made the same override.
- Many local neurons of the antennal lobe are GABAergic (Wilson and Laurent 2005).
- A population of cholinergic, excitatory local neurons exists there (Shang et al. 2007). Whether [[lLN1_bc]] is that population is not known.
- The second overridden type, [[GLNO]], has an unclear prediction.

## Tried

- 2026-11-14: abstracts of the two articles above.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[3 neurons and synapses|docs/literature-sources/3-neurons-and-synapses.md]], "Notes for the reviewer"): [[Seki 2010]] says the local neurons labelled by one driver, earlier reported as cholinergic, were mostly GABAergic. [[Yaksi 2010]] and Huang 2010 say the excitatory local neurons excite projection neurons through electrical synapses, which the connectome does not hold, and also drive inhibitory local neurons. Schenk 2023 and Barth-Maron 2023 report antennal lobe local neurons that do not spike. Whether [[lLN1_bc]] is one of these populations was not found; Schlegel 2021 and Barth-Maron 2023 are where to look. Virtual Fly Brain's pages are said to disagree on its transmitter.
- 2026-11-21: not an answer, two things that bear on it ([[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]). The published model's FlyWire files have [[GLNO]] as inhibitory (predicted GABA there; no usable prediction in MaleCNS), which agrees with what `settled` does to it, and giving [[GLNO]] its excitation back is enough alone to bring the runaway after sugar back. [[lLN1_bc]] is excitatory under the published rule in both datasets' labels (cholinergic here, dopamine there), so FlyWire's label does not support making it inhibitory. And on FlyWire itself the antennal lobe saturates when the receptor neurons fire at their resting rate ([[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|finding 39]]): the smell's lasting activity is not special to MaleCNS.
- 2026-11-24: this is now what the runaway comes down to ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]; [[findings#41. The neurons with no transmitter prediction are mostly inhibitory by lineage; signed that way, the whole runaway comes down to one cell type of the antennal lobe|finding 41]]). With the unpredicted neurons signed by their lineage and the counts brought to FlyWire's, every other part of the runaway is gone and the antennal lobe still saturates after a smell; with [[lLN1_bc]] made inhibitory as well the network is silent after every sense. For [[GLNO]] the question is settled as far as lineage can settle it: its lineage is glutamatergic by the dataset's ground-truth table, so the published rule makes it inhibitory.

## Next step

- Find what [[lLN1_bc]] corresponds to in published classifications of antennal lobe local neurons, and its transmitter.
- If it is excitatory in the fly, find what restrains it there, and remove the override in favour of that.

## When answered, update

- `python/drosophila/preset.py`, the antennal lobe addition
- [[saturation]], H3
- [[fidelity]], sections [[fidelity#7. Activity that outlasts its input|7]], [[fidelity#11. The model presets|11]] and [[fidelity#12. Not done, and open|12]] (dated notes)
- [[deviations]], section 5
- [[findings]], entry [[findings#18. What the literature check changed|18]]
