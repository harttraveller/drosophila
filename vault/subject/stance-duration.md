---
kind: subject
type: quantity
aliases: [stance time, stance phase duration]
---
# Stance duration

The time a foot is on the ground in one step. Sources decide "on the ground" differently (a foot seen touching glass; a foot that is not moving in the camera's view), which shifts the number.

## What the sources say

Not yet written.

## In the project

- The gait stand-in's law for the time a foot is down: [body.rs:683](../../crates/drosophila-core/src/sim/body.rs#L683) `0.9328 * speed.max(self.shape.stand_below).powf(-1.025)`
- The same law written a second time, where the legs are stepped: [body.rs:824](../../crates/drosophila-core/src/sim/body.rs#L824) `let stance = 0.9328 * pace.powf(-1.025);`
- [[D001-the-stepping-law|D001]]; [[limitations#^G1|limitation G1]], [[limitations#^G4|limitation G4]], [[limitations#^G7|limitation G7]]; [[Q021-body-constants|Q021]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c03|c03]] *observation*. As a fly walks faster the time a foot is on the ground shortens, while the time it is in the air stays largely constant; at the fastest speeds the two are equal.
- [[mendes-2013#^c06|c06]] *measurement*. Stance duration falls with the logarithm of walking speed in wild-type flies: 0.23 s less 0.054 s for each unit of the natural logarithm of the speed.
- [[mendes-2013#^c31|c31]] *observation*. With the leg sense organs disabled, swing and stance both last longer, so the step period is longer, while the speed of the leg in swing hardly changes.
