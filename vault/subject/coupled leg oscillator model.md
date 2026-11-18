---
kind: subject
type: model
---
# The model of six coupled leg oscillators

A model in [[deangelis-2019]]: each leg is a phase, the legs of one side are coupled from back to front, the two sides are held half a cycle apart, swing lasts a fixed time, and stance duration is the one thing varied. It is the authors' model of the fly's coordination, not a measurement of the fly.

## What the sources say

Not yet written.

## In the project

- Nothing in the project implements it. The gait stand-in ([[D001 the stepping law of the gait stand-in|D001]]) is a simpler thing of the same family: fixed swing, stance set by speed, but with the legs locked in two tripods at every speed.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c50|c50]] *model*. In the model each leg is a phase running from 0 to 2π, in swing while the phase is below π and in stance while it is above. The model makes phases, not positions of the feet.
- [[deangelis-2019#^c51|c51]] *model*. In the model the swing lasts a fixed time, the couplings between legs are fixed, and stance duration is the only thing varied; it sets the interval between one wave of swings along a side and the next.
- [[deangelis-2019#^c52|c52]] *model*. In the model the hind leg of each side runs free of the other legs of its side: its phase advances by π in one swing duration while in swing and by π in one stance duration while in stance. Swings start at the hind leg.
- [[deangelis-2019#^c53|c53]] *model*. In the model a leg's phase advances at half its swing rate for as long as it and the leg behind it on the same side are both in swing; this is the means chosen to make each leg swing after the leg behind it. The coupling runs one way, from back to front, acts only during swing, and is the same at every stance duration.
- [[deangelis-2019#^c54|c54]] *model*. In the model the two sides are held half a cycle apart by a further term in the divisor of each leg's swing rate: a strength α times the sine of the phase of the same leg on the other side less the leg's own phase. α is 1/8, and values from 1/8 to 1/2 give the same behaviour in kind.
- [[deangelis-2019#^c55|c55]] *model*. The model's values: swing duration 40 ms; stance duration varied from 40 to 210 ms; cross-body strength α 1/8; integrated by Heun's method with a time step of 0.025 ms. No value but stance duration matters to its behaviour, by the authors' account, and no test of the others was made.
- [[deangelis-2019#^c56|c56]] *model*. In the model forward walking speed is set by stance duration alone.
- [[deangelis-2019#^c57|c57]] *model*. The model gives a tripod gait, a wave gait and every pattern between them as stance duration is varied. It cannot give the canonical tetrapod gait, because its two sides are always half a cycle apart.
- [[deangelis-2019#^c58|c58]] *model*. The model gives a tripod-like pattern at a forward speed of 25 mm/s, at 15 mm/s the tetrapod-like pattern with the offset between the two sides that the flies show, and at 10 mm/s the pattern in which front and hind legs swing together and the middle legs alone.
- [[deangelis-2019#^c59|c59]] *model*. In the model, as in the flies, fewer feet are in stance at higher forward speed, and the number of feet in stance rises and falls twice in a leg's cycle at every speed, because each wave of swings along a side acts as one event and the two sides are always exactly half a cycle apart.
- [[deangelis-2019#^c60|c60]] *model*. In the model, as in the flies, the mean phase between left and right legs is half a cycle at every speed, while the mean phases between legs of one side change with speed: neighbours towards half a cycle and hind against front towards in phase as speed rises.
- [[deangelis-2019#^c61|c61]] *model*. In the model, as in the flies, the scatter of the relative phase of every pair of legs falls as forward speed rises.
- [[deangelis-2019#^c62|c62]] *interpretation*. With one fixed set of couplings and one varied parameter, the model captures in kind the main features of how the fly's leg coordination varies when it walks straight.
- [[deangelis-2019#^c63|c63]] *model*. The model departs from the flies in this: the mean phases between legs of one side shift further with speed in the model than in the flies, and most at slow speeds. Three reasons are offered: the flies' data include turning and the model has none; the timing of swings along a side varies less in the model; and the model's swing has one fixed duration while the flies' swings vary more and are shorter on average at slow speeds.
- [[deangelis-2019#^c82|c82]] *interpretation*. The nerve cord should hold inhibition in both directions between the left and right leg neuropils of a segment, and inhibition from each leg neuropil to the one in front of it on the same side.
- [[deangelis-2019#^c83|c83]] *interpretation*. The circuit that coordinates the fly's legs need not change its couplings with walking speed or hold several patterns: it need only vary stance duration while keeping the same coupling along each side and across the body. In this the fly may differ in kind from animals that have distinct gaits.
    - contradicts [[mendes-2013#^c35]]
- [[deangelis-2019#^c88|c88]] *interpretation*. The hindmost leg neuropil may have a part of its own in setting walking speed, since swings start in the hind legs.
- [[deangelis-2019#^c91|c91]] *interpretation*. A single descending command that carries the wanted stance duration would be enough to set the fly's forward speed.
