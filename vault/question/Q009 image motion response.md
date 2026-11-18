---
id: Q009
title: How much of the response to image motion survives a weaker stimulus and a flight state?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
Image motion on one eye turns the fly the right way, but also speeds it up and fires the landing neurons while it stands.

## Why it matters

The turn is one of the four pathways the plan relies on. The rest may be artefacts of injecting current into thousands of cells at once.

## What is known

- Forward command rises from 0.52 to 0.80; one landing event; 340 thousand spikes per second ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]).
- Fly: the landing neurons' visual responses are strongly reduced when the fly is not flying (Ache et al. 2019). The harness has no flight state.
- In a world ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]; [[findings]], entries [[findings#22. The fly follows a turning drum at half its rate|22]] to [[findings#24. Walking in a world is faster than walking in the dark|24]]): a drum at 57 degrees per second holds the turn command at its limit in open loop; in closed loop the fly follows at 0.47 of the drum's rate; image motion alone gives a forward command of 0.3 and leaps, on one direction of turning only; and the fly's own walking raises its forward command from 0.45 to 0.80.

## Tried

- 2026-11-14: the `turn` and `follow` scenarios, 24 runs each. One drum speed only.
- 2026-11-14: whole-network activity of a walking fly in a world against a walking brain alone: 676 against 11.5 thousand spikes per second ([[findings|findings.md]], entry [[findings#28. In a world the brain is sixty times busier|28]]).
- 2026-11-14: image motion at a tenth of its gain, as an arm: 114 thousand spikes per second, and the walking neurons back near the rate the drive alone gives ([[fidelity|fidelity.md]], section [[fidelity#19. The experiment bench: first runs|19]], last part). So the gain is the cause.
- 2026-11-14: seen in playback of a walking fly: the landing command fires once a second, at ticks 6, 56, 106 and so on, on the ground ([[fidelity|fidelity.md]], section [[fidelity#21. What playback showed about the escape|21]]).
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[4 sight|docs/literature-sources/4-sight.md]], "Notes for the reviewer"): two results have the opposite sign to the model: walking flies slow down under visual motion (Creamer 2018), and driving the HS cells of both sides slows walking (Busch 2018). On the fly's own movement: it is cancelled in flight saccades and represented in walking (Kim 2015, Fujiwara 2016) and not suppressed during optomotor turns (Fenk 2021), so [[limitations|limitations.md]], [[limitations#^E4|E4]], may be partly the fly.

## Next step

- A sweep of injection strength, and of the drum's speed in `turn` and `follow`.
- Literature: the gain with which a walking fly follows a drum, open and closed loop.
- Motion on both eyes at once against one eye.
- Decide how a flight state should gate the landing entry (`wing_state` is the channel).

## When answered, update

- [[findings]], entries [[findings#8. Image motion turns the fly with it and speeds it up|8]] and [[findings#18. What the literature check changed|18]]
- the `flow_yaw` and `land` entries in `tools/validate/drosophila_validate/literature.py`
- [[backlog]], the flight state bullet under "Harness"
