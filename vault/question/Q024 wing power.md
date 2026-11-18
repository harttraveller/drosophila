---
id: Q024
title: What should the harness read to know that the wings are beating?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---
No harness entry reads wing power. The body therefore has nothing to fly on: by default a jump is a hop. Until 2026-11-14 the body supplied a hover by itself and ended every flight after two seconds. Both were engineered behaviour and are now off ([[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]).

## Why it matters

Whether a fly keeps flying, and when it stops, are decisions of its nervous system. The model already shows activity that outlasts a loom in the flight motor circuit ([[findings]], entry [[findings#13. The flight motor loop after a loom|13]]). If wing power were read from that circuit, the body would fly for as long as the model's circuit runs, and the question of why it never stops ([[Q002 leg contact and flight|Q002]], [[Q020 alarm and landing|Q020]]) would be visible in the world instead of hidden behind a timer.

## What is known

- Model: after a loom, the flight motor neurons typed `DLMn` and `DVMn` fire at 75 to 190 Hz with a few interneuron types, and do not stop ([[fidelity]], section [[fidelity#7. Activity that outlasts its input|7]]; [[findings]], entry [[findings#13. The flight motor loop after a loom|13]]).
- Fly, from memory: the muscles those neurons drive are the power muscles of flight. They are stretch-activated, and their motor neurons fire far more slowly than the wings beat, a few times a second. If so, 75 to 190 Hz is not a flight-like rate.
- Fly, from memory: the descending types `DNg02` regulate the amplitude of the wing stroke.
- Channels exist and are unconnected: `wing_amplitude` (left, right) and `wing_frequency`.

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[6 flight|docs/literature-sources/6-flight.md]], "Notes for the reviewer"): the two "from memory" lines here look confirmed by abstracts: the power muscle fires at about 5 Hz against a wingbeat of about 200 Hz ([[Iyengar 2014]]), and power follows the common firing rate of the fibres (Gordon 2006). DNg02 is said to set wingbeat amplitude by a population code ([[Namiki 2022]]; Palmer 2022), and Erickson 2026 to name DNa10 for lift. On that, the 37 to 190 Hz the model gives the power motor neurons is 7 to 40 times a flight rate.

## Next step

- Literature: which motor neurons carry wing power, their firing rate in flight, and what starts and stops them. Confirm or correct the two "from memory" lines.
- Then add a `wing_amplitude` entry to the literature harness, and run the escape scenario with it: does the fly fly, for how long, and does anything in the model end it?

## When answered, update

- `tools/validate/drosophila_validate/literature.py`: a `wing_amplitude` action
- [[plan]], phase 5: the action table, the row "Flight power"
- [[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]
- [[findings]], entry [[findings#13. The flight motor loop after a loom|13]]
- [[Q002 leg contact and flight|Q002]] and [[Q020 alarm and landing|Q020]]
