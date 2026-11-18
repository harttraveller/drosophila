---
kind: subject
type: quantity
aliases: [stride length]
---
# Step length

How far a step carries. **Sources do not all define it**: [[mendes-2013]] takes the ground between two successive footprints of one leg (a whole cycle, also called stride length); [[deangelis-2019]] measures it "in the stationary frame of the camera" and does not say between which two events of a leg. How far the body travels while one foot is down is another quantity, smaller than a stride.

## What the sources say

*2026-11-17, from two sources.*

- **They agree** that step length grows about in a straight line with walking speed ([[mendes-2013#^c07]], [[deangelis-2019#^c09]]).
- Only Mendes gives numbers: 747 µm at zero speed and 47.2 µm more for each mm/s, for the ground between two footprints of one leg ([[mendes-2013#^c08]]). DeAngelis does not say what its step length is taken between ([[deangelis-2019#^c08]]), and its values are in a figure that was not looked at.
- Steps are longer with the leg sense organs disabled ([[mendes-2013#^c30]], [[mendes-2013#^c32]]). In a turn the outside legs lengthen their steps and the inside middle and hind legs shorten theirs ([[deangelis-2019#^c66]]).

## In the project

- The gait stand-in has no step length of its own: it follows from the speed and the two durations. [[limitations#^G7|limitation G7]] says the stance law makes the body travel about 0.9 mm in a stance at any speed.
- [[D001 the stepping law of the gait stand-in|D001]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c08|c08]] *definition*. Step length is measured in the stationary frame of the camera, that is over the ground and not relative to the body.
- [[deangelis-2019#^c09|c09]] *observation*. Step length grows roughly in a straight line with forward walking speed.
    - supports [[mendes-2013#^c07]]
- [[deangelis-2019#^c66|c66]] *observation*. In a turn the outside legs take longer steps the higher the yaw rate, the inside middle and hind legs take shorter ones, and the step length of the inside front leg does not change significantly.
- [[deangelis-2019#^c68|c68]] *measurement*. In a turn the two front legs change their stepping frequency almost alike and their step lengths only modestly differently; what differs is direction. The inside front leg's direction of movement during stance changes more than any other leg's, by up to about 45°, and the movements of both front legs are directed outwards relative to the curve of the path.

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c07|c07]] *measurement*. Step length grows almost in a straight line with walking speed: 747 µm at zero speed and 47.2 µm more for each mm/s.
    - supported by [[deangelis-2019#^c09]]
- [[mendes-2013#^c08|c08]] *definition*. Step length is the distance between two successive footprints of the same leg, with no correction for the direction of travel.
- [[mendes-2013#^c30|c30]] *observation*. With the leg sense organs disabled, steps are longer, the body's path over a standing foot is less straight, and touchdown and lift-off points scatter more; the middle legs are placed further from the body.
- [[mendes-2013#^c32|c32]] *measurement*. By the fits, disabling the leg sense organs adds about 590 to 620 µm to step length and 17 to 22 ms to swing duration at zero speed.
