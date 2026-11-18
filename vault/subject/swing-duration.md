---
kind: subject
type: quantity
aliases: [swing time, swing phase duration]
---
# Swing duration

The time a foot is in the air in one step.

## What the sources say

*2026-11-17, from two sources.*

- **They agree** that swing changes little next to stance ([[mendes-2013#^c03]], [[deangelis-2019#^c12]]).
- **They disagree on the direction of the little change.** [[mendes-2013#^c05]]: swing falls slightly as speed rises, 36 ms at zero speed less 0.13 ms for each mm/s (p = 0.043), most in the front legs ([[mendes-2013#^c11]]). [[deangelis-2019#^c10]]: swing rises with speed and is shorter in slow walking; no number is given in the text. The conditions and the rule for "in swing" differ as set out under [[stance-duration]], and the rule of [[deangelis-2019#^c15]] may itself shorten slow swings (a doubt of ours, in the note of [[deangelis-2019#^c10]]).
- **Values.** Mendes's fit gives 35 ms at its slowest walk and 30 ms at its fastest (our arithmetic), and its Figure 2B shows 30 to 40 ms by eye. DeAngelis's text gives no measured value; its model takes 40 ms ([[deangelis-2019#^c55]]).
- **A swing of 30 ms is in neither source.**
- Swing lengthens with the leg sense organs disabled ([[mendes-2013#^c31]], [[mendes-2013#^c32]]) and with the antennae cut off ([[mendes-2013#^c33]]). In a turn the inside middle and hind legs shorten their swings ([[deangelis-2019#^c64]]).

## In the project

- The gait stand-in holds swing at 30 ms at every speed: [body.rs:355](../../crates/drosophila-core/src/sim/body.rs#L355) `swing: 0.03,`
- [[D001 the stepping law of the gait stand-in|D001]]; [[limitations#^G4|limitation G4]]; [[Q021-body-constants|Q021]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c10|c10]] *observation*. Swing duration increases with walking speed, by little when set against the change in stance duration; swings are shorter on average at slow forward speeds.
    - contradicts [[mendes-2013#^c05]]
- [[deangelis-2019#^c12|c12]] *observation*. Differences in walking speed are mostly differences in stance duration, while swing duration stays relatively constant.
    - supports [[mendes-2013#^c03]]
- [[deangelis-2019#^c15|c15]] *definition*. A leg is in swing in a video frame when the speed of its tracked point over the ground, smoothed over five frames, is above 20 mm/s (3.1 pixels a frame, about 0.13 mm a frame), and in stance when it is below.
- [[deangelis-2019#^c51|c51]] *model*. In the model the swing lasts a fixed time, the couplings between legs are fixed, and stance duration is the only thing varied; it sets the interval between one wave of swings along a side and the next.
- [[deangelis-2019#^c55|c55]] *model*. The model's values: swing duration 40 ms; stance duration varied from 40 to 210 ms; cross-body strength α 1/8; integrated by Heun's method with a time step of 0.025 ms. No value but stance duration matters to its behaviour, by the authors' account, and no test of the others was made.
- [[deangelis-2019#^c64|c64]] *observation*. At forward speeds of 15 to 20 mm/s, the faster the fly turns, the shorter the swings and the longer the stances of the middle and hind legs on the inside of the turn. The other four legs (the three outside legs and the inside front leg) change the other way: their swings lengthen slightly and their stances shorten.
- [[deangelis-2019#^c73|c73]] *observation*. Over all walking, a leg spends more time in stance than in swing on average.

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c03|c03]] *observation*. As a fly walks faster the time a foot is on the ground shortens, while the time it is in the air stays largely constant; at the fastest speeds the two are equal.
    - supported by [[deangelis-2019#^c12]]
- [[mendes-2013#^c05|c05]] *measurement*. Swing duration falls slightly with walking speed in wild-type flies: 36 ms at zero speed, less 0.13 ms for each mm/s (straight-line fit; slope p = 0.043).
    - contradicted by [[deangelis-2019#^c10]]
- [[mendes-2013#^c11|c11]] *observation*. Swing duration shortens a little with speed in the front legs when compared with the other legs, and the front legs' swing speed follows walking speed more closely.
- [[mendes-2013#^c31|c31]] *observation*. With the leg sense organs disabled, swing and stance both last longer, so the step period is longer, while the speed of the leg in swing hardly changes.
- [[mendes-2013#^c32|c32]] *measurement*. By the fits, disabling the leg sense organs adds about 590 to 620 µm to step length and 17 to 22 ms to swing duration at zero speed.
- [[mendes-2013#^c33|c33]] *observation*. Cutting off the antennae lengthens swing duration and changes nothing else that was measured.
- [[mendes-2013#^c37|c37]] *definition*. A leg is in stance in a video frame while its foot is seen on the glass, and in swing while it is not.
