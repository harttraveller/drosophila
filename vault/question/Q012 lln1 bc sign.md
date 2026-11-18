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

## Next step

- Find what [[lLN1_bc]] corresponds to in published classifications of antennal lobe local neurons, and its transmitter.
- If it is excitatory in the fly, find what restrains it there, and remove the override in favour of that.

## When answered, update

- `python/drosophila/preset.py`, the antennal lobe addition
- [[saturation]], H3
- [[fidelity]], sections [[fidelity#7. Activity that outlasts its input|7]], [[fidelity#11. The model presets|11]] and [[fidelity#12. Not done, and open|12]] (dated notes)
- [[deviations]], section 5
- [[findings]], entry [[findings#18. What the literature check changed|18]]
