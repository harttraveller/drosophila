---
kind: subject
type: quantity
aliases: [swing time, swing phase duration]
---
# Swing duration

The time a foot is in the air in one step.

## What the sources say

Not yet written.

## In the project

- The gait stand-in holds swing at 30 ms at every speed: [body.rs:353](../../crates/drosophila-core/src/sim/body.rs#L353) `swing: 0.03,`
- [[D001-the-stepping-law|D001]]; [[limitations#^G4|limitation G4]]; [[Q021-body-constants|Q021]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c03|c03]] *observation*. As a fly walks faster the time a foot is on the ground shortens, while the time it is in the air stays largely constant; at the fastest speeds the two are equal.
- [[mendes-2013#^c05|c05]] *measurement*. Swing duration falls slightly with walking speed in wild-type flies: 36 ms at zero speed, less 0.13 ms for each mm/s (straight-line fit; slope p = 0.043).
- [[mendes-2013#^c11|c11]] *observation*. Swing duration shortens a little with speed in the front legs when compared with the other legs, and the front legs' swing speed follows walking speed more closely.
- [[mendes-2013#^c31|c31]] *observation*. With the leg sense organs disabled, swing and stance both last longer, so the step period is longer, while the speed of the leg in swing hardly changes.
- [[mendes-2013#^c32|c32]] *measurement*. By the fits, disabling the leg sense organs adds about 590 to 620 µm to step length and 17 to 22 ms to swing duration at zero speed.
- [[mendes-2013#^c33|c33]] *observation*. Cutting off the antennae lengthens swing duration and changes nothing else that was measured.
