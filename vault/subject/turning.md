---
kind: subject
type: behaviour
aliases: [yaw]
---
A change of heading while walking: how fast the heading turns (yaw velocity), walking sideways, and what each leg does differently in a turn.

## What the sources say

Not yet written.

## In the project

- The reduced body turns at up to 400 degrees a second, a number from one reference project: [body.rs:351](../../crates/drosophila-core/src/sim/body.rs#L351) `turn_rate: 400.0_f64.to_radians(),`
- The gait stand-in steps by the body's speed and not by its turning, so a body turning on the spot has every foot down: [[limitations#^G7|limitation G7]]. [[Q021 body constants|Q021]]; [[Q006 steering bias|Q006]]; [[Q013 flight turn neurons|Q013]] is turning in flight, not this.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c11|c11]] *measurement*. Some walking-related components correlated with turning left or right: Pearson's R of 0.63 (SD 0.16, 12 components) and 0.59 (SD 0.20, 8 components).
- [[Aimon 2019#^c12|c12]] *measurement*. Of two components correlated with turning toward one side, the V-shaped one led the other: the peak of the cross-correlation was at 68 ms for GCaMP6F (SEM 11 ms, 6 pairs), and about 80 ms with a Cha-Gal4 driver.

### [[DeAngelis 2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[DeAngelis 2019#^c01|c01]] *definition*. Forward velocity is the velocity of the body's centre along its heading, lateral velocity is the velocity across its heading, and yaw velocity is the rate at which the heading turns.
- [[DeAngelis 2019#^c02|c02]] *observation*. As a fly walks, its heading, its lateral velocity and its forward velocity oscillate continuously with the stepping of the legs.
    - supports [[Mendes 2013#^c20]]
- [[DeAngelis 2019#^c05|c05]] *observation*. Lateral velocity and yaw velocity are distributed roughly symmetrically about zero: the population of flies has no preferred side.
- [[DeAngelis 2019#^c06|c06]] *observation*. Flies turn at a broad range of yaw rates at many forward speeds.
- [[DeAngelis 2019#^c07|c07]] *observation*. Walking sideways, with the heading no longer along the path, happens mostly during turns at high yaw rate and at slow to moderate forward velocity.
- [[DeAngelis 2019#^c64|c64]] *observation*. At forward speeds of 15 to 20 mm/s, the faster the fly turns, the shorter the swings and the longer the stances of the middle and hind legs on the inside of the turn. The other four legs (the three outside legs and the inside front leg) change the other way: their swings lengthen slightly and their stances shorten.
- [[DeAngelis 2019#^c65|c65]] *measurement*. At the highest yaw rates, turning changes the stepping frequency by about 25% net, and the measures of leg movement by about 25%: a small change to the pattern of straight walking.
- [[DeAngelis 2019#^c66|c66]] *observation*. In a turn the outside legs take longer steps the higher the yaw rate, the inside middle and hind legs take shorter ones, and the step length of the inside front leg does not change significantly.
- [[DeAngelis 2019#^c68|c68]] *measurement*. In a turn the two front legs change their stepping frequency almost alike and their step lengths only modestly differently; what differs is direction. The inside front leg's direction of movement during stance changes more than any other leg's, by up to about 45°, and the movements of both front legs are directed outwards relative to the curve of the path.
- [[DeAngelis 2019#^c69|c69]] *interpretation*. The fly makes the path of its inside front leg shorter than that of its outside front leg by pushing with the front legs away from its path and not along it.
- [[DeAngelis 2019#^c70|c70]] *interpretation*. A change of walking speed is one change made alike in all legs; a turn is made of changes that differ from leg to leg and side to side, in several measures of leg movement at once.
- [[DeAngelis 2019#^c71|c71]] *observation*. The peaks of yaw rate fall at a preferred point of the stepping cycle, a preferred phase for each leg: the three legs of the tripod that holds the inside front leg are nearly at their rearmost, and the three of the tripod that holds the outside front leg nearly at their foremost.
- [[DeAngelis 2019#^c72|c72]] *measurement*. For each of the six legs the distribution of its phase at the peaks of yaw rate differs from the distribution of its phase over all walking: the Kuiper V statistic is 1.08 × 10⁻¹, 1.67 × 10⁻¹ and 1.77 × 10⁻¹ for the legs labelled O1, O2 and O3 and 1.07 × 10⁻¹, 2.33 × 10⁻¹ and 1.16 × 10⁻¹ for I1, I2 and I3, each with p below 10⁻⁵.
- [[DeAngelis 2019#^c74|c74]] *interpretation*. A turn is a change to the stepping pattern made at a precise point in that pattern, so the control of turning and the control of the straight-walking pattern must be coupled, in the nervous system or through the mechanics of the body.
- [[DeAngelis 2019#^c86|c86]] *interpretation*. In a turn the output to each leg is set separately, half-segment by half-segment: a command for one whole side would not give the changes seen.
- [[DeAngelis 2019#^c87|c87]] *interpretation*. Turning and speed are controlled by different circuits, since they change leg movement along different measures and not only in symmetry.
- [[DeAngelis 2019#^c89|c89]] *interpretation*. The front legs, and so the front leg neuropil, have a part of their own in turning.
