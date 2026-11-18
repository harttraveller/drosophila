---
kind: subject
type: quantity
aliases: [step frequency, stride frequency, stepping frequency]
---
# Step period

The time of one whole cycle of a leg, a stance and a swing; its inverse is the step frequency.

## What the sources say

Not yet written.

## In the project

- In the gait stand-in the period is not set: it is the stance law's value plus the constant swing. [body.rs:687](../../crates/drosophila-core/src/sim/body.rs#L687) `pub fn step_frequency(&self, speed: f64) -> f64`
- [[D001-the-stepping-law|D001]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c04|c04]] *measurement*. The time of one step cycle falls with walking speed up to about 30 mm/s and then holds at about 60 ms, which is 16 steps a second.
- [[mendes-2013#^c09|c09]] *definition*. The period of a step is the time of one cycle of a leg, one swing and one stance.
