---
id: Q024
title: What should the harness read to know that the wings are beating?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---

# Q024: What should the harness read to know that the wings are beating?

No harness entry reads wing power. The body therefore has nothing to fly on: by default a jump is a hop. Until 2026-11-14 the body supplied a hover by itself and ended every flight after two seconds. Both were engineered behaviour and are now off (`deviations.md`, section 7).

## Why it matters

Whether a fly keeps flying, and when it stops, are decisions of its nervous system. The model already shows activity that outlasts a loom in the flight motor circuit (`findings.md`, entry 13). If wing power were read from that circuit, the body would fly for as long as the model's circuit runs, and the question of why it never stops (Q002, Q020) would be visible in the world instead of hidden behind a timer.

## What is known

- Model: after a loom, the flight motor neurons typed `DLMn` and `DVMn` fire at 75 to 190 Hz with a few interneuron types, and do not stop (`fidelity.md`, section 7; `findings.md`, entry 13).
- Fly, from memory: the muscles those neurons drive are the power muscles of flight. They are stretch-activated, and their motor neurons fire far more slowly than the wings beat, a few times a second. If so, 75 to 190 Hz is not a flight-like rate.
- Fly, from memory: the descending types `DNg02` regulate the amplitude of the wing stroke.
- Channels exist and are unconnected: `wing_amplitude` (left, right) and `wing_frequency`.

## Tried

- Nothing yet.

## Next step

- Literature: which motor neurons carry wing power, their firing rate in flight, and what starts and stops them. Confirm or correct the two "from memory" lines.
- Then add a `wing_amplitude` entry to the literature harness, and run the escape scenario with it: does the fly fly, for how long, and does anything in the model end it?

## When answered, update

- `tools/validate/drosophila_validate/literature.py`: a `wing_amplitude` action
- `plan.md`, phase 5: the action table, the row "Flight power"
- `deviations.md`, section 7
- `findings.md`, entry 13
- Q002 and Q020
