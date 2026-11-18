---
id: Q002
title: What should leg contact do to flight, and why does the model do the opposite?
status: open
opened: 2026-11-14
kind: both
raised-by: user
---
In the model, driving the legs' touch neurons raises the firing of the flight motor neurons. In the fly, contact on the legs stops flight. Which leg sensors should carry "standing", and what is wrong in the model?

## Why it matters

The body of plan phase 5 will report leg contact on every tick. As encoded now, a standing fly is the most active state the `settled` brain has, and landing can never end a flight.

## What is known

- Model: all six legs "touching" gives 513 thousand spikes per second, drives the flight power motor neurons to 86 Hz and the jump motor neuron to 71 Hz, and stops walking. After a loom the flight motor loop runs at 37 Hz; touch raises it to 87 Hz and it returns to 36 Hz when the touch ends ([[findings]], entries [[findings#12. Standing is not a quiet input|12]] and [[findings#13. The flight motor loop after a loom|13]]).
- The stimulus was every touch bristle of the legs at 150 Hz: 1,665 neurons. The neuron table separates touch bristles from load sensors (campaniform sensilla, only 12 labelled; 180 leg proprioceptors are unspecified), chordotonal organs (392) and hair plates (60).
- Fly: contact on the ends of the legs reliably stops flight in tethered flies, more reliably with more legs, through inhibitory ascending neurons that gather the legs' touch signals ([[Kuo 2026|Kuo et al. 2026]], a preprint).
- Fly: a bristle neuron fires a burst and then slows while the bristle is held (Corfas and Dudai 1990). The harness holds 150 Hz for as long as the leg touches.
- The user's hypothesis: plain contact reads as something outside touching the fly, which it would try to escape; contact ends flight only together with a circuit that signals an intended landing. The preprint speaks against the first half (contact alone suffices) and for something like the second (touch completes a landing that vision began).

- The same question arises for the legs' movement sensors: reporting the fly's own leg speed lowers its forward command from 0.45 to 0.34 at a leg speed of 0.4 and to 0.15 at 1.0 ([[findings]], entry [[findings#19. The fly's own leg speed slows its walk|19]]).

## Tried

- 2026-11-14: the short runs above. No controls.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[6 flight|docs/literature-sources/6-flight.md]], "Notes for the reviewer"): the Kuo preprint now has its authors, a DOI and a text in PubMed Central, so it can be read in full. Cheong 2024 describes an ascending circuit carrying the state of the wing motor.

## Next step

- Drive touch bristles, load sensors and joint sensors separately, at several strengths, with and without a loom half a second before. Read the flight power motor neurons, the jump motor neuron, the landing neurons and the walking neurons. Against a rewired graph and crossed sides.
- Find the inhibitory ascending neurons of the preprint in MaleCNS: ascending, input from leg touch, output to the flight circuit. Check their predicted transmitter, and what silencing or re-signing them does.
- Repeat with the landing neurons (DNp07, DNp10) activated at the moment of contact.
- Encode contact as a brief input at the moment of touch and load as a small steady signal, and repeat.

## When answered, update

- [[findings]], entries [[findings#12. Standing is not a quiet input|12]], [[findings#13. The flight motor loop after a loom|13]], [[findings#16. Rest is not the absence of input|16]] and [[findings#19. The fly's own leg speed slows its walk|19]]
- the `leg_contact` entries in `tools/validate/drosophila_validate/literature.py`
- [[plan]], phase 5 sensors
- [[backlog]], the leg contact bullet under "Harness"
- [[plan]], phase 11's first entries
