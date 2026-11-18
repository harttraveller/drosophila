---
id: Q008
title: Does the model's escape carry a direction?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---
A loom on the left turns the fly to the right and fires the take-off neurons. Is the direction of the escape in the wiring, as it is in the fly?

## Why it matters

The plan assumed the jump direction would have to be engineered. If it is in the model, the body can read it.

## What is known

- Model: loom on the left gives a walking turn of -0.84 and a full turn in flight to the right; none of it on a rewired graph ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).
- Fly: two neurons downstream of a loom-detecting cell type promote opposite take-off directions (Dombrovski et al. 2023, abstract). The abstract does not name them; the MaleCNS authors' table cites the article for [[DNp02]], [[DNp04]] and DNp11.
- The harness pools those three into one `takeoff` event.
- In a world the fly leaves the ground 0.22 s after a ball appears at its side, on every run, also with its sides crossed. Played back, the leap is the gentle take-off, which the take-off neurons command 40 ms before the Giant Fiber fires ([[fidelity]], section [[fidelity#21. What playback showed about the escape|21]]): this was first read as the reverse of the fly's order, which the abstract of [[von Reyn 2014|von Reyn et al. 2014]] does not support ([[limitations]], [[limitations#^F6|F6]]). The body sends a leap the way it faces, since nothing gives it a direction ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]; [[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]).

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[6 flight|docs/literature-sources/6-flight.md]], "Notes for the reviewer"): the abstract of a thesis ([[Peek 2018]]) says DNp11 gives forward jumps and [[DNp02]] with [[DNp04]] backward ones, and that these are take-offs of the long kind. If so, pooling the three removes the direction. The claim here that the order of the two escape paths is the reverse of the fly's was corrected today ([[limitations|limitations.md]], [[limitations#^F6|F6]]; [[von Reyn 2014|von Reyn et al. 2014]]).

## Next step

- Read the article's full text for which neuron promotes which direction.
- Crossed sides. A loom from the front and from behind, reading [[DNp02]], [[DNp04]] and DNp11 separately.

## When answered, update

- [[findings]], entry [[findings#7. A loom stops the walk and turns the fly away|7]]
- the `takeoff` entry in `tools/validate/drosophila_validate/literature.py`
- [[backlog]], the take-off bullet under "Harness"
- [[plan]], section [[plan#2. What the first version will and will not do|2]], the take-off row
- [[references]], the Dombrovski entry
