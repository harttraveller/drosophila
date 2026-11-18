---
kind: subject
type: behaviour
aliases: [gait, limb coordination]
---
# Coordination between the legs

Which legs are on the ground together and in what order they step: the phase of each leg against the others, the patterns called tripod, tetrapod and wave, and how these change with speed.

## What the sources say

Not yet written.

## In the project

- The gait stand-in steps the legs as two tripods exactly half a cycle apart, at every speed: [body.rs:38](../../crates/drosophila-core/src/sim/body.rs#L38) `pub(super) const TRIPOD: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];`
- [[D001-the-stepping-law|D001]]; [[limitations#^G1|limitation G1]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c12|c12]] *measurement*. In fast flies (over 34 mm/s) the time from a hind leg's lift to the front leg's lift on the same side equals the hind leg's period, as in a tripod gait; in slow flies (under 20 mm/s) it is 0.505 times the period plus 27.6 ms.
- [[mendes-2013#^c13|c13]] *definition*. The metachronal lag is the time from the start of a hind leg's swing to the start of the next swing of the front leg on the same side.
- [[mendes-2013#^c14|c14]] *measurement*. The share of video frames in which the feet on the ground make a tripod is 31% in slow flies, 52% in medium and 65% in fast; the share that make a tetrapod pattern is 25%, 16% and 7%.
- [[mendes-2013#^c15|c15]] *measurement*. Frames with five feet down are 30% in slow flies, 14% in medium and 13% in fast; frames with all six feet down are 6.4%, 4.8% and 4.3%.
- [[mendes-2013#^c16|c16]] *measurement*. The fastest flies show a tripod in about 70% of frames and a tetrapod pattern in under 10%.
- [[mendes-2013#^c17|c17]] *observation*. There is no speed at which the fly switches from one gait to another: the share of time in each pattern changes gradually with speed.
- [[mendes-2013#^c18|c18]] *measurement*. Patterns with no leg or one leg in the air make up 48% of frames in the slowest group and 21% in the fastest, and they fall at the change from one set of standing legs to the next.
- [[mendes-2013#^c19|c19]] *observation*. At slow speeds there are now and then short runs, of three steps at most, in which the legs swing one at a time from front to back.
- [[mendes-2013#^c20|c20]] *measurement*. Within each step the body's speed rises and falls: it peaks midway through a stance and is lowest at the change of standing legs, and the swing between the two can reach 30 mm/s in fast flies and is smaller in slow ones.
- [[mendes-2013#^c21|c21]] *measurement*. The two legs of one segment step half a cycle apart, in slow flies and in fast, with more scatter in slow flies.
- [[mendes-2013#^c22|c22]] *observation*. Between neighbouring legs of one side (hind against middle, middle against front) the phase is smaller in slow flies.
- [[mendes-2013#^c23|c23]] *definition*. The phase between two legs is the lag between them divided by the period of the first.
- [[mendes-2013#^c29|c29]] *observation*. Flies whose leg sense organs are disabled walk more slowly than wild-type flies and still walk in a tripod gait, with normal coordination between left and right and between segments.
- [[mendes-2013#^c35|c35]] *interpretation*. Flies may use different neural programs for slow, medium and fast walking, and depend less on sensory feedback when walking fast.
- [[mendes-2013#^c36|c36]] *interpretation*. Coordination between the legs is not governed mainly by sensory feedback in the fly; signals between the legs' pattern generators inside the nerve cord may be enough for it.
