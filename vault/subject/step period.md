---
kind: subject
type: quantity
aliases: [step frequency, stride frequency, stepping frequency]
---
# Step period

The time of one whole cycle of a leg, a stance and a swing; its inverse is the step frequency.

## What the sources say

*2026-11-17, from two sources.*

- The period falls with speed up to about 30 mm/s and then holds at about 60 ms, 16 steps a second ([[mendes-2013#^c04]]; defined in [[mendes-2013#^c09]]).
- DeAngelis does not report a period: stepping frequency there is the rate of change of a phase taken from the leg's position ([[deangelis-2019#^c21]]), and enters through the embedding ([[deangelis-2019#^c44]]). Turning changes it by about 25% at the highest yaw rates ([[deangelis-2019#^c65]]).
- No source read so far gives the period as a law in speed. In both it follows from stance and swing ([[stance-duration]], [[swing-duration]]).

## In the project

- In the gait stand-in the period is not set: it is the stance law's value plus the constant swing. [body.rs:692](../../crates/drosophila-core/src/sim/body.rs#L692) `pub fn step_frequency(&self, speed: f64) -> f64`
- [[D001 the stepping law of the gait stand-in|D001]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c21|c21]] *definition*. The phase of a leg at each moment is the angle of the analytic signal of the leg's position along the body axis (the position plus i times its Hilbert transform). Phase zero is the leg's rearmost point; the relative phase of two legs is the difference of their phases in each frame, as a fraction of a cycle.
- [[deangelis-2019#^c44|c44]] *observation*. Embedded in three dimensions by UMAP, stretches of the six legs' positions lie on one bell-shaped surface. The place along the bell's axis follows the mean stepping frequency, and the place around it follows a single phase common to all six legs.
- [[deangelis-2019#^c46|c46]] *observation*. Points are spread along the axis of that surface with a single peak, changing smoothly, and roughly evenly around it.
- [[deangelis-2019#^c65|c65]] *measurement*. At the highest yaw rates, turning changes the stepping frequency by about 25% net, and the measures of leg movement by about 25%: a small change to the pattern of straight walking.
- [[deangelis-2019#^c80|c80]] *observation*. In the embedding of [[deangelis-2019#^c44]], both the flash on the moonwalker neurons and the moving dots move a walking fly along the axis of stepping frequency and not off the surface.

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c04|c04]] *measurement*. The time of one step cycle falls with walking speed up to about 30 mm/s and then holds at about 60 ms, which is 16 steps a second.
- [[mendes-2013#^c09|c09]] *definition*. The period of a step is the time of one cycle of a leg, one swing and one stance.
