---
id: Q020
title: Is there a fading alarm that ends a flight?
status: open
opened: 2026-11-14
kind: both
raised-by: user
---
The user's hypothesis: after a threat a population keeps a slowly fading record of it; when it has faded the fly goes to land, and the flight motor circuit stops once landing is confirmed. What supports it in the fly, and can the model hold such a state?

## Why it matters

After a loom the model's flight motor neurons fire without end. Whether that is a model of flight or the model's general failure to stop depends on what ends a flight in the fly.

## What is known

- Model: 37 Hz in the flight power motor neurons for at least 5 s after a loom, not fading; the landing neurons never fire ([[findings]], entry [[findings#13. The flight motor loop after a loom|13]]).
- Fly: repeated visual threats give a lasting defensive state that fits a leaky integrator of threat, in walking flies (Gibson et al. 2015).
- Fly: landing is started by vision through the landing neurons and finished by touch (Ache et al. 2019; [[Kuo 2026|Kuo et al. 2026]]). The landing neurons answer vision only in flight.
- Nothing found says a fading alarm is what brings on landing.
- The model's longest time constant is 20 ms, so it has nowhere to keep an alarm for seconds, and nothing in it ends a loop of mutually exciting neurons ([[saturation]], H7).

## Tried

- 2026-11-14: the 5 s run after a loom.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[6 flight|docs/literature-sources/6-flight.md]], "Notes for the reviewer"): nothing was found for a fading alarm that ends a flight. What was found is about what keeps flight going (Manjila 2019: a path through [[octopamine]], [[dopamine]] neurons and mushroom body output neurons sets the length of a bout; Suver 2012; an ascending circuit carrying wing motor state, Cheong 2024) and about landing as a pathway of its own (Liessem 2025, a preprint). The best described lasting states are in the male's courtship and aggression system (Hoopfer 2015, Jung 2020).

## Next step

- Connect visual expansion from below (`flow_lift`) in a test harness: does it fire the landing neurons, and does that end the loop?
- Activate the landing neurons directly after a loom: does the loop end?
- A slow variable for the alarm belongs to plan phase 10; the [[octopamine]] neurons are the first candidates (Brembs et al. 2007; Ache et al. 2019).

## When answered, update

- [[findings]], entry [[findings#13. The flight motor loop after a loom|13]]
- [[Q002 leg contact and flight|Q002]]
