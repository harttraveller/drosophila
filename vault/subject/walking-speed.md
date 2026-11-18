---
kind: subject
type: quantity
aliases: [forward speed, forward velocity]
---
# Walking speed

How fast the body moves over the ground while the fly walks, in mm/s. Sources differ in what they report: the average over a stretch of walking, or the speed at each moment, which rises and falls within every step.

## What the sources say

*2026-11-17, from two sources.*

- **The two ranges are of different things.** [[mendes-2013#^c01]]: the average speed of each of 71 chosen straight walks, 7.2 to 44.7 mm/s, most often 28. [[deangelis-2019#^c03]]: every frame of free walking, stopped flies included, −1.3 to 30.4 mm/s for the middle 95%, with peaks at 0 and about 17.5 mm/s ([[deangelis-2019#^c04]]), at 34 °C. Mendes found speeds near 20 mm/s rare among its walks ([[mendes-2013#^c02]]).
- Within each step the body's speed, heading and sideways velocity rise and fall ([[mendes-2013#^c20]], [[deangelis-2019#^c02]]), by up to 30 mm/s in fast walking.
- Speed is changed through stance duration, alike in all legs ([[stance-duration]]); DeAngelis concludes one descending signal would be enough to set it ([[deangelis-2019#^c91]]).

## In the project

- The reduced body's top walking speed: [body.rs:348](../../crates/drosophila-core/src/sim/body.rs#L348) `walk_speed: 30.0,`
- The speed below which it stands: [body.rs:354](../../crates/drosophila-core/src/sim/body.rs#L354) `stand_below: 0.5,`
- Both were quoted from reference projects and not read at a source until this vault: [[limitations#^G4|limitation G4]]; [[Q021-body-constants|Q021]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c01|c01]] *definition*. Forward velocity is the velocity of the body's centre along its heading, lateral velocity is the velocity across its heading, and yaw velocity is the rate at which the heading turns.
- [[deangelis-2019#^c02|c02]] *observation*. As a fly walks, its heading, its lateral velocity and its forward velocity oscillate continuously with the stepping of the legs.
    - supports [[mendes-2013#^c20]]
- [[deangelis-2019#^c03|c03]] *measurement*. Forward velocity of flies free in the arena lies between −1.3 and 30.4 mm/s (the 2.5th and 97.5th percentiles).
    - qualifies [[mendes-2013#^c01]]
- [[deangelis-2019#^c04|c04]] *measurement*. The distribution of forward velocity has two peaks, one at 0 mm/s and one at about 17.5 mm/s.
    - qualifies [[mendes-2013#^c02]]
- [[deangelis-2019#^c06|c06]] *observation*. Flies turn at a broad range of yaw rates at many forward speeds.
- [[deangelis-2019#^c07|c07]] *observation*. Walking sideways, with the heading no longer along the path, happens mostly during turns at high yaw rate and at slow to moderate forward velocity.
- [[deangelis-2019#^c09|c09]] *observation*. Step length grows roughly in a straight line with forward walking speed.
    - supports [[mendes-2013#^c07]]
- [[deangelis-2019#^c10|c10]] *observation*. Swing duration increases with walking speed, by little when set against the change in stance duration; swings are shorter on average at slow forward speeds.
    - contradicts [[mendes-2013#^c05]]
- [[deangelis-2019#^c11|c11]] *measurement*. Stance duration is approximately inversely proportional to forward walking speed: fitted as a power law, it is 932.8 ms times the speed in mm/s raised to the power −1.025 (R² = 0.59).
    - qualifies [[mendes-2013#^c06]]
- [[deangelis-2019#^c12|c12]] *observation*. Differences in walking speed are mostly differences in stance duration, while swing duration stays relatively constant.
    - supports [[mendes-2013#^c03]]
- [[deangelis-2019#^c16|c16]] *observation*. The number of feet in stance falls as forward velocity rises: frames with five or four feet in stance are commoner at slow speeds, and frames with three feet in stance at faster speeds.
    - supports [[mendes-2013#^c14]]
- [[deangelis-2019#^c19|c19]] *measurement*. Tetrapod and wave configurations mostly last a single video frame (about 6.7 ms). Only in the slowest third of walking (forward speed up to 10.2 mm/s) do longer ones occur, for tripod, tetrapod and wave configurations alike.
    - qualifies [[mendes-2013#^c14]]
- [[deangelis-2019#^c20|c20]] *measurement*. Three feet in stance is most probable at a forward velocity of 24 mm/s, four feet at 13 mm/s and five feet at 7 mm/s, and the distribution of forward velocity has no peak at any of the three.
- [[deangelis-2019#^c24|c24]] *measurement*. The left and right legs of each segment are half a cycle apart on average, at every forward walking speed, and at every phase of the common cycle of the six legs.
    - supports [[mendes-2013#^c21]]
- [[deangelis-2019#^c27|c27]] *observation*. At every forward walking speed the distribution of the relative phase of each pair of legs has a single peak.
- [[deangelis-2019#^c28|c28]] *observation*. The relative phase of neighbouring legs of one side (middle against front, hind against middle) moves towards half a cycle as forward velocity rises, the value of a tripod.
    - supports [[mendes-2013#^c22]]
- [[deangelis-2019#^c29|c29]] *observation*. The hind and front legs of one side come closer to stepping in phase as forward velocity rises.
    - supports [[mendes-2013#^c12]]
- [[deangelis-2019#^c30|c30]] *observation*. The scatter of the relative phase of every pair of legs (its angular deviation) falls steadily as forward walking speed rises.
    - supports [[mendes-2013#^c21]]
- [[deangelis-2019#^c31|c31]] *interpretation*. The legs may be coupled to each other more weakly in slow walking than in fast walking.
- [[deangelis-2019#^c33|c33]] *observation*. The joint distribution of two relative phases (left middle against right middle, and left hind against left front) has a single peak, at every forward speed and at the slowest too. It has no peak where a tetrapod or a wave gait would lie, though its tails reach the two places of the tetrapod gaits.
- [[deangelis-2019#^c39|c39]] *observation*. No canonical gait has a forward speed at which its mean coherence peaks, and at slow walking speeds the mean coherence with every gait is low.
- [[deangelis-2019#^c40|c40]] *observation*. At slow walking speeds a tetrapod template is more often the best match than at fast speeds, but when a template other than the tripod is the best match its coherence is lower than the tripod's is when the tripod is the best match.
- [[deangelis-2019#^c56|c56]] *model*. In the model forward walking speed is set by stance duration alone.
- [[deangelis-2019#^c58|c58]] *model*. The model gives a tripod-like pattern at a forward speed of 25 mm/s, at 15 mm/s the tetrapod-like pattern with the offset between the two sides that the flies show, and at 10 mm/s the pattern in which front and hind legs swing together and the middle legs alone.
- [[deangelis-2019#^c70|c70]] *interpretation*. A change of walking speed is one change made alike in all legs; a turn is made of changes that differ from leg to leg and side to side, in several measures of leg movement at once.
- [[deangelis-2019#^c75|c75]] *measurement*. A flash of red light 8 ms long on walking flies that express Chrimson under *VT-050660-Gal4* (the neurons the article calls moonwalker neurons) lowers forward walking speed for about 100 ms.
- [[deangelis-2019#^c78|c78]] *measurement*. A pattern of dots overhead that moves for 50 ms makes walking flies slow down briefly.
- [[deangelis-2019#^c83|c83]] *interpretation*. The circuit that coordinates the fly's legs need not change its couplings with walking speed or hold several patterns: it need only vary stance duration while keeping the same coupling along each side and across the body. In this the fly may differ in kind from animals that have distinct gaits.
    - contradicts [[mendes-2013#^c35]]
- [[deangelis-2019#^c85|c85]] *observation*. When forward speed changes, stance duration changes by a comparable amount in all six legs.
- [[deangelis-2019#^c87|c87]] *interpretation*. Turning and speed are controlled by different circuits, since they change leg movement along different measures and not only in symmetry.
- [[deangelis-2019#^c88|c88]] *interpretation*. The hindmost leg neuropil may have a part of its own in setting walking speed, since swings start in the hind legs.
- [[deangelis-2019#^c90|c90]] *interpretation*. Steady descending input from the brain can set how the legs move while circuits within the nerve cord coordinate them: the choice of action lies in the brain and its carrying out in the nerve cord.
- [[deangelis-2019#^c91|c91]] *interpretation*. A single descending command that carries the wanted stance duration would be enough to set the fly's forward speed.
- [[deangelis-2019#^c93|c93]] *interpretation*. There is no sign of hysteresis in the fly's coordination, that is of a change of pattern at one speed when speeding up and at another when slowing down.

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c01|c01]] *measurement*. Flies that walked straight without stopping did so at average speeds from 7.2 to 44.7 mm/s, most often at 28 mm/s.
    - qualified by [[deangelis-2019#^c03]]
- [[mendes-2013#^c02|c02]] *observation*. Speeds near 20 mm/s were rare among those walks, though the distribution of speeds does not differ from a normal one by test (Shapiro-Wilk, p = 0.31).
    - qualified by [[deangelis-2019#^c04]]
- [[mendes-2013#^c04|c04]] *measurement*. The time of one step cycle falls with walking speed up to about 30 mm/s and then holds at about 60 ms, which is 16 steps a second.
- [[mendes-2013#^c05|c05]] *measurement*. Swing duration falls slightly with walking speed in wild-type flies: 36 ms at zero speed, less 0.13 ms for each mm/s (straight-line fit; slope p = 0.043).
    - contradicted by [[deangelis-2019#^c10]]
- [[mendes-2013#^c06|c06]] *measurement*. Stance duration falls with the logarithm of walking speed in wild-type flies: 0.23 s less 0.054 s for each unit of the natural logarithm of the speed.
    - qualified by [[deangelis-2019#^c11]]
- [[mendes-2013#^c07|c07]] *measurement*. Step length grows almost in a straight line with walking speed: 747 µm at zero speed and 47.2 µm more for each mm/s.
    - supported by [[deangelis-2019#^c09]]
- [[mendes-2013#^c10|c10]] *measurement*. The speed of a leg in swing rises with walking speed: 19.1 mm/s at zero speed and 0.6 mm/s more for each mm/s.
- [[mendes-2013#^c14|c14]] *measurement*. The share of video frames in which the feet on the ground make a tripod is 31% in slow flies, 52% in medium and 65% in fast; the share that make a tetrapod pattern is 25%, 16% and 7%.
    - supported by [[deangelis-2019#^c16]]
    - qualified by [[deangelis-2019#^c19]]
- [[mendes-2013#^c17|c17]] *observation*. There is no speed at which the fly switches from one gait to another: the share of time in each pattern changes gradually with speed.
    - supported by [[deangelis-2019#^c34]]
- [[mendes-2013#^c20|c20]] *measurement*. Within each step the body's speed rises and falls: it peaks midway through a stance and is lowest at the change of standing legs, and the swing between the two can reach 30 mm/s in fast flies and is smaller in slow ones.
    - supported by [[deangelis-2019#^c02]]
- [[mendes-2013#^c25|c25]] *observation*. At faster speeds every leg touches down further forward and lifts off further back; the middle legs are also placed further out to the side and the hind legs closer to the body.
- [[mendes-2013#^c26|c26]] *observation*. The path of the body relative to a standing foot is straighter in faster flies, up to about 34 mm/s, and no straighter above that.
- [[mendes-2013#^c28|c28]] *observation*. The footprints of the three legs of one side fall closer to one line across the path in fast flies (over 34 mm/s) than in slow ones (under 20 mm/s); between 20 and 34 mm/s the alignment does not follow speed.
- [[mendes-2013#^c34|c34]] *observation*. Several effects of disabling the leg sense organs are larger in slow walkers than in fast ones, among them the effects on stance duration and on footprint alignment.
- [[mendes-2013#^c35|c35]] *interpretation*. Flies may use different neural programs for slow, medium and fast walking, and depend less on sensory feedback when walking fast.
    - contradicted by [[deangelis-2019#^c83]]
