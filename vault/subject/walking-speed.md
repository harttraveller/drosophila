---
kind: subject
type: quantity
aliases: [forward speed, forward velocity]
---
# Walking speed

How fast the body moves over the ground while the fly walks, in mm/s. Sources differ in what they report: the average over a stretch of walking, or the speed at each moment, which rises and falls within every step.

## What the sources say

Not yet written.

## In the project

- The reduced body's top walking speed: [body.rs:346](../../crates/drosophila-core/src/sim/body.rs#L346) `walk_speed: 30.0,`
- The speed below which it stands: [body.rs:352](../../crates/drosophila-core/src/sim/body.rs#L352) `stand_below: 0.5,`
- Both were quoted from reference projects and not read at a source until this vault: [[limitations#^G4|limitation G4]]; [[Q021-body-constants|Q021]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c01|c01]] *measurement*. Flies that walked straight without stopping did so at average speeds from 7.2 to 44.7 mm/s, most often at 28 mm/s.
- [[mendes-2013#^c02|c02]] *observation*. Speeds near 20 mm/s were rare among those walks, though the distribution of speeds does not differ from a normal one by test (Shapiro-Wilk, p = 0.31).
- [[mendes-2013#^c04|c04]] *measurement*. The time of one step cycle falls with walking speed up to about 30 mm/s and then holds at about 60 ms, which is 16 steps a second.
- [[mendes-2013#^c05|c05]] *measurement*. Swing duration falls slightly with walking speed in wild-type flies: 36 ms at zero speed, less 0.13 ms for each mm/s (straight-line fit; slope p = 0.043).
- [[mendes-2013#^c06|c06]] *measurement*. Stance duration falls with the logarithm of walking speed in wild-type flies: 0.23 s less 0.054 s for each unit of the natural logarithm of the speed.
- [[mendes-2013#^c07|c07]] *measurement*. Step length grows almost in a straight line with walking speed: 747 µm at zero speed and 47.2 µm more for each mm/s.
- [[mendes-2013#^c10|c10]] *measurement*. The speed of a leg in swing rises with walking speed: 19.1 mm/s at zero speed and 0.6 mm/s more for each mm/s.
- [[mendes-2013#^c14|c14]] *measurement*. The share of video frames in which the feet on the ground make a tripod is 31% in slow flies, 52% in medium and 65% in fast; the share that make a tetrapod pattern is 25%, 16% and 7%.
- [[mendes-2013#^c17|c17]] *observation*. There is no speed at which the fly switches from one gait to another: the share of time in each pattern changes gradually with speed.
- [[mendes-2013#^c20|c20]] *measurement*. Within each step the body's speed rises and falls: it peaks midway through a stance and is lowest at the change of standing legs, and the swing between the two can reach 30 mm/s in fast flies and is smaller in slow ones.
- [[mendes-2013#^c25|c25]] *observation*. At faster speeds every leg touches down further forward and lifts off further back; the middle legs are also placed further out to the side and the hind legs closer to the body.
- [[mendes-2013#^c26|c26]] *observation*. The path of the body relative to a standing foot is straighter in faster flies, up to about 34 mm/s, and no straighter above that.
- [[mendes-2013#^c28|c28]] *observation*. The footprints of the three legs of one side fall closer to one line across the path in fast flies (over 34 mm/s) than in slow ones (under 20 mm/s); between 20 and 34 mm/s the alignment does not follow speed.
- [[mendes-2013#^c34|c34]] *observation*. Several effects of disabling the leg sense organs are larger in slow walkers than in fast ones, among them the effects on stance duration and on footprint alignment.
- [[mendes-2013#^c35|c35]] *interpretation*. Flies may use different neural programs for slow, medium and fast walking, and depend less on sensory feedback when walking fast.
