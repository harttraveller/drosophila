---
kind: subject
type: quantity
aliases: [stance time, stance phase duration]
---
# Stance duration

The time a foot is on the ground in one step. Sources decide "on the ground" differently (a foot seen touching glass; a foot that is not moving in the camera's view), which shifts the number.

## What the sources say

*2026-11-17, from two sources.*

- **They agree** that a fly walks faster mostly by shortening stance ([[mendes-2013#^c03]], [[deangelis-2019#^c12]]), by a like amount in all six legs ([[deangelis-2019#^c85]]), and that slowing brought on from outside lengthens stance in the same way ([[deangelis-2019#^c76]], [[deangelis-2019#^c79]], [[deangelis-2019#^c81]]).
- **They give different laws.** [[deangelis-2019#^c11]]: 932.8 ms × (speed in mm/s)^−1.025. [[mendes-2013#^c06]]: 230 ms less 54 ms for each unit of the natural logarithm of the speed. By our arithmetic the two meet at about 7 mm/s, the slowest walk Mendes measured, and part above it: 88 ms against 106 ms at 10 mm/s, and 29 ms against 46 ms at 30 mm/s.
- **They did not measure the same thing in the same flies.**

| | [[mendes-2013]] | [[deangelis-2019]] |
|---|---|---|
| Flies | Oregon R, sex not stated | females, strain not named |
| Temperature | "room temperature" | 34 °C, chosen to make flies walk more |
| A leg is in stance | while its foot is seen touching the glass | while its tracked point moves slower than 20 mm/s over the ground ([[deangelis-2019#^c15]]): not contact |
| Walking | chosen straight walks with no stop, in a tunnel | all walking in an open arena, turns included |
| Frames a second | 250 | 150 |

- Neither fit says over which speeds it holds. The walks behind Mendes's run from 7.2 to 44.7 mm/s ([[mendes-2013#^c01]]); 95% of DeAngelis's frames lie between −1.3 and 30.4 mm/s ([[deangelis-2019#^c03]]).
- With the leg sense organs disabled, stance lengthens ([[mendes-2013#^c31]]), most in slow walkers ([[mendes-2013#^c34]]). In a turn the inside middle and hind legs lengthen stance and the other legs shorten it ([[deangelis-2019#^c64]]).
- **Not settled by these two:** which law is nearer the fly this project simulates, a male ([[limitations#^A2|limitation A2]]) at no stated temperature. A third measurement would bear on it (the leads in both notes: Wosnitza et al., Strauss and Heisenberg 1990, which could not be had), and so would DeAngelis's own data, which are in its folder, measured again with a rule nearer to contact.

## In the project

- The gait stand-in's law for the time a foot is down: [body.rs:688](../../crates/drosophila-core/src/sim/body.rs#L688) `0.9328 * speed.max(self.shape.stand_below).powf(-1.025)`
- The same law written a second time, where the legs are stepped: [body.rs:829](../../crates/drosophila-core/src/sim/body.rs#L829) `let stance = 0.9328 * pace.powf(-1.025);`
- [[D001 the stepping law of the gait stand-in|D001]]; [[limitations#^G1|limitation G1]], [[limitations#^G4|limitation G4]], [[limitations#^G7|limitation G7]]; [[Q021-body-constants|Q021]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c11|c11]] *measurement*. Stance duration is approximately inversely proportional to forward walking speed: fitted as a power law, it is 932.8 ms times the speed in mm/s raised to the power −1.025 (R² = 0.59).
    - qualifies [[mendes-2013#^c06]]
- [[deangelis-2019#^c12|c12]] *observation*. Differences in walking speed are mostly differences in stance duration, while swing duration stays relatively constant.
    - supports [[mendes-2013#^c03]]
- [[deangelis-2019#^c15|c15]] *definition*. A leg is in swing in a video frame when the speed of its tracked point over the ground, smoothed over five frames, is above 20 mm/s (3.1 pixels a frame, about 0.13 mm a frame), and in stance when it is below.
- [[deangelis-2019#^c51|c51]] *model*. In the model the swing lasts a fixed time, the couplings between legs are fixed, and stance duration is the only thing varied; it sets the interval between one wave of swings along a side and the next.
- [[deangelis-2019#^c55|c55]] *model*. The model's values: swing duration 40 ms; stance duration varied from 40 to 210 ms; cross-body strength α 1/8; integrated by Heun's method with a time step of 0.025 ms. No value but stance duration matters to its behaviour, by the authors' account, and no test of the others was made.
- [[deangelis-2019#^c56|c56]] *model*. In the model forward walking speed is set by stance duration alone.
- [[deangelis-2019#^c64|c64]] *observation*. At forward speeds of 15 to 20 mm/s, the faster the fly turns, the shorter the swings and the longer the stances of the middle and hind legs on the inside of the turn. The other four legs (the three outside legs and the inside front leg) change the other way: their swings lengthen slightly and their stances shorten.
- [[deangelis-2019#^c73|c73]] *observation*. Over all walking, a leg spends more time in stance than in swing on average.
- [[deangelis-2019#^c76|c76]] *measurement*. The first stance after that flash is longer than the first stance after a random moment, in all six legs taken together (two-sample Kolmogorov-Smirnov test, D = 0.1965, p below 0.05; 492 stances against 546).
- [[deangelis-2019#^c77|c77]] *observation*. In single trials every leg lengthens its stances for hundreds of milliseconds after the 8 ms flash.
- [[deangelis-2019#^c79|c79]] *measurement*. The first stance after the moving dots is longer than the first stance after a random moment, in all six legs taken together (two-sample Kolmogorov-Smirnov test, D = 0.2834, p below 0.05; 354 stances against 582).
- [[deangelis-2019#^c81|c81]] *interpretation*. Slowing that is evoked, by the neurons or through the eyes, changes the coordination of the legs in the same way as the fly's own changes of speed: through stance duration.
- [[deangelis-2019#^c85|c85]] *observation*. When forward speed changes, stance duration changes by a comparable amount in all six legs.
- [[deangelis-2019#^c91|c91]] *interpretation*. A single descending command that carries the wanted stance duration would be enough to set the fly's forward speed.

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c03|c03]] *observation*. As a fly walks faster the time a foot is on the ground shortens, while the time it is in the air stays largely constant; at the fastest speeds the two are equal.
    - supported by [[deangelis-2019#^c12]]
- [[mendes-2013#^c06|c06]] *measurement*. Stance duration falls with the logarithm of walking speed in wild-type flies: 0.23 s less 0.054 s for each unit of the natural logarithm of the speed.
    - qualified by [[deangelis-2019#^c11]]
- [[mendes-2013#^c31|c31]] *observation*. With the leg sense organs disabled, swing and stance both last longer, so the step period is longer, while the speed of the leg in swing hardly changes.
- [[mendes-2013#^c37|c37]] *definition*. A leg is in stance in a video frame while its foot is seen on the glass, and in swing while it is not.
