---
id: Q020
title: Is there a fading alarm that ends a flight?
status: open
opened: 2026-11-14
kind: both
raised-by: user
---

# Q020: Is there a fading alarm that ends a flight?

The user's hypothesis: after a threat a population keeps a slowly fading record of it; when it has faded the fly goes to land, and the flight motor circuit stops once landing is confirmed. What supports it in the fly, and can the model hold such a state?

## Why it matters

After a loom the model's flight motor neurons fire without end. Whether that is a model of flight or the model's general failure to stop depends on what ends a flight in the fly.

## What is known

- Model: 37 Hz in the flight power motor neurons for at least 5 s after a loom, not fading; the landing neurons never fire (`findings.md`, entry 13).
- Fly: repeated visual threats give a lasting defensive state that fits a leaky integrator of threat, in walking flies (Gibson et al. 2015).
- Fly: landing is started by vision through the landing neurons and finished by touch (Ache et al. 2019; Kuo et al. 2026). The landing neurons answer vision only in flight.
- Nothing found says a fading alarm is what brings on landing.
- The model's longest time constant is 20 ms, so it has nowhere to keep an alarm for seconds, and nothing in it ends a loop of mutually exciting neurons (`saturation.md`, H7).

## Tried

- 2026-11-14: the 5 s run after a loom.

## Next step

- Connect visual expansion from below (`flow_lift`) in a test harness: does it fire the landing neurons, and does that end the loop?
- Activate the landing neurons directly after a loom: does the loop end?
- A slow variable for the alarm belongs to plan phase 10; the octopamine neurons are the first candidates (Brembs et al. 2007; Ache et al. 2019).

## When answered, update

- `findings.md`, entry 13
- Q002
