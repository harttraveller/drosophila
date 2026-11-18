---
kind: subject
type: behaviour
aliases: [gait, limb coordination]
---
# Coordination between the legs

Which legs are on the ground together and in what order they step: the phase of each leg against the others, the patterns called tripod, tetrapod and wave, and how these change with speed.

## What the sources say

*2026-11-17, from two sources.*

- **They agree that the fly has no separate gaits.** The share of each pattern changes smoothly with speed and there is no speed at which the fly switches ([[mendes-2013#^c17]], [[deangelis-2019#^c34]], [[deangelis-2019#^c27]], [[deangelis-2019#^c33]], [[deangelis-2019#^c93]]).
- **They agree that left and right legs of a segment step half a cycle apart at every speed** ([[mendes-2013#^c21]], [[deangelis-2019#^c24]]), with more scatter in slow walking ([[mendes-2013#^c21]], [[deangelis-2019#^c30]]). Part of that scatter is made by the way phase is measured ([[deangelis-2019#^c32]]).
- **They agree that the legs of one side are not a tripod at every speed.** Neighbours are about 0.4 of a cycle apart on average and hind against front about 0.85 ([[deangelis-2019#^c25]]), and both move towards the tripod's values as the fly speeds up ([[deangelis-2019#^c28]], [[deangelis-2019#^c29]], [[mendes-2013#^c12]], [[mendes-2013#^c22]]). A tripod is seen in a third of frames in slow walking and two thirds in fast ([[mendes-2013#^c14]]); DeAngelis finds the same direction, fewer feet down at higher speed ([[deangelis-2019#^c16]], [[deangelis-2019#^c20]]).
- A share of frames is not time spent in a gait: the patterns other than the tripod mostly last one frame ([[deangelis-2019#^c19]]), and fall between one set of standing legs and the next ([[mendes-2013#^c18]]).
- **They differ in what they conclude.** Mendes: perhaps different neural programs for slow, medium and fast walking ([[mendes-2013#^c35]]). DeAngelis: one circuit with fixed couplings and one varied quantity, stance duration, is enough ([[deangelis-2019#^c83]]); its model shows this in kind ([[deangelis-2019#^c62]]) and misses in degree at slow speeds ([[deangelis-2019#^c63]]). Neither tested the other's.
- Without the leg sense organs the tripod and the half-cycle between left and right remain ([[mendes-2013#^c29]]).
- What the nerve cord would have to hold, by DeAngelis's model: inhibition both ways between the left and right leg neuropils of a segment, and from each leg neuropil to the one in front ([[deangelis-2019#^c82]]). The connectome can be asked.

## In the project

- The gait stand-in steps the legs as two tripods exactly half a cycle apart, at every speed: [body.rs:38](../../crates/drosophila-core/src/sim/body.rs#L38) `pub(super) const TRIPOD: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];`
- [[D001 the stepping law of the gait stand-in|D001]]; [[limitations#^G1|limitation G1]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[deangelis-2019]]

Females, wild type of a strain not named, at 34 °C. Free walking in groups on glass in a round arena, turns included. 150 frames a second; a leg is in stance while its tracked point moves slower than 20 mm/s over the ground, which is not contact with the ground.

- [[deangelis-2019#^c02|c02]] *observation*. As a fly walks, its heading, its lateral velocity and its forward velocity oscillate continuously with the stepping of the legs.
    - supports [[mendes-2013#^c20]]
- [[deangelis-2019#^c13|c13]] *definition*. The three canonical gaits of a six-legged walker are: tripod, two groups of three legs swinging in turn; tetrapod, three groups of two legs swinging in sequence, in a left and a right form; wave, each leg swinging alone. In all of them swings pass from back to front along each side. As phases of the legs (left front, middle, hind, then right front, middle, hind, in cycles) they are: tripod 0, 1/2, 0, 1/2, 0, 1/2; left tetrapod 1/3, 2/3, 0, 0, 1/3, 2/3; right tetrapod 2/3, 0, 1/3, 0, 1/3, 2/3; wave 1/6, 1/3, 1/2, 2/3, 5/6, 0.
- [[deangelis-2019#^c14|c14]] *definition*. The stance configuration of a fly in a video frame is the list of which of its six legs are in stance and which in swing; configurations are grouped by the number of feet in stance.
- [[deangelis-2019#^c16|c16]] *observation*. The number of feet in stance falls as forward velocity rises: frames with five or four feet in stance are commoner at slow speeds, and frames with three feet in stance at faster speeds.
    - supports [[mendes-2013#^c14]]
- [[deangelis-2019#^c17|c17]] *observation*. The two sets of three standing legs that make up the tripod gait occur about equally often at every forward speed; the different sets of four and of five standing legs do not occur equally often.
- [[deangelis-2019#^c18|c18]] *observation*. The commonest sets of four standing legs are those one lift-off or one touchdown away from a tripod.
- [[deangelis-2019#^c19|c19]] *measurement*. Tetrapod and wave configurations mostly last a single video frame (about 6.7 ms). Only in the slowest third of walking (forward speed up to 10.2 mm/s) do longer ones occur, for tripod, tetrapod and wave configurations alike.
    - qualifies [[mendes-2013#^c14]]
- [[deangelis-2019#^c20|c20]] *measurement*. Three feet in stance is most probable at a forward velocity of 24 mm/s, four feet at 13 mm/s and five feet at 7 mm/s, and the distribution of forward velocity has no peak at any of the three.
- [[deangelis-2019#^c21|c21]] *definition*. The phase of a leg at each moment is the angle of the analytic signal of the leg's position along the body axis (the position plus i times its Hilbert transform). Phase zero is the leg's rearmost point; the relative phase of two legs is the difference of their phases in each frame, as a fraction of a cycle.
- [[deangelis-2019#^c22|c22]] *observation*. The number of feet in stance rises and falls twice in each cycle of a leg, at every forward speed and whichever leg's phase it is plotted against; it does not do so three or six times. The same holds when the swing threshold is halved, and along the cyclic coordinate of the embedding of [[deangelis-2019#^c44]].
- [[deangelis-2019#^c23|c23]] *interpretation*. A rise and fall twice a cycle means tetrapod and wave gaits do not make up a large share of walking; a small share would not show in this analysis.
- [[deangelis-2019#^c24|c24]] *measurement*. The left and right legs of each segment are half a cycle apart on average, at every forward walking speed, and at every phase of the common cycle of the six legs.
    - supports [[mendes-2013#^c21]]
- [[deangelis-2019#^c25|c25]] *measurement*. Taken over all speeds, neighbouring legs of one side (middle against front, hind against middle) are about 0.4 of a cycle apart on average, not half a cycle as in a perfect tripod, and the hind and front legs of one side are about 0.85 of a cycle apart, not in phase.
- [[deangelis-2019#^c26|c26]] *observation*. The commonest set of phases among the six legs is not that of any canonical gait; it is nearest the tripod's, and it does not fit the tetrapod or the wave gait.
- [[deangelis-2019#^c27|c27]] *observation*. At every forward walking speed the distribution of the relative phase of each pair of legs has a single peak.
- [[deangelis-2019#^c28|c28]] *observation*. The relative phase of neighbouring legs of one side (middle against front, hind against middle) moves towards half a cycle as forward velocity rises, the value of a tripod.
    - supports [[mendes-2013#^c22]]
- [[deangelis-2019#^c29|c29]] *observation*. The hind and front legs of one side come closer to stepping in phase as forward velocity rises.
    - supports [[mendes-2013#^c12]]
- [[deangelis-2019#^c30|c30]] *observation*. The scatter of the relative phase of every pair of legs (its angular deviation) falls steadily as forward walking speed rises.
    - supports [[mendes-2013#^c21]]
- [[deangelis-2019#^c31|c31]] *interpretation*. The legs may be coupled to each other more weakly in slow walking than in fast walking.
- [[deangelis-2019#^c32|c32]] *interpretation*. Part of the greater scatter of relative phase in slow walking is a property of the phase measure: a leg passes through half a cycle in stance and half in swing, so when stance is much longer than swing the phase runs at two different rates and the difference between two legs spreads.
- [[deangelis-2019#^c33|c33]] *observation*. The joint distribution of two relative phases (left middle against right middle, and left hind against left front) has a single peak, at every forward speed and at the slowest too. It has no peak where a tetrapod or a wave gait would lie, though its tails reach the two places of the tetrapod gaits.
- [[deangelis-2019#^c34|c34]] *interpretation*. A fly walking of its own accord uses one continuum of coordination between its legs, with no preferred separate patterns.
    - supports [[mendes-2013#^c17]]
- [[deangelis-2019#^c35|c35]] *observation*. Single stretches of walking that look like a tripod gait or like a tetrapod gait can be picked out. In the tetrapod-like ones, the two legs that would swing together in a canonical tetrapod gait are slightly apart in time, which keeps left and right legs about half a cycle apart.
- [[deangelis-2019#^c36|c36]] *observation*. There is a pattern of stepping, outside the canonical gaits, in which front and hind legs swing together while each middle leg swings alone.
- [[deangelis-2019#^c37|c37]] *definition*. Coherence with a gait is a number from zero to one that says how closely the six legs' phases at one moment match that gait's template: the length of the average of six unit vectors, each at the angle of a leg's phase less its template phase.
- [[deangelis-2019#^c38|c38]] *measurement*. Coherence with the tripod gait is sharply peaked at about 0.9; coherence with the tetrapod and wave gaits is spread more widely and peaks lower.
- [[deangelis-2019#^c39|c39]] *observation*. No canonical gait has a forward speed at which its mean coherence peaks, and at slow walking speeds the mean coherence with every gait is low.
- [[deangelis-2019#^c40|c40]] *observation*. At slow walking speeds a tetrapod template is more often the best match than at fast speeds, but when a template other than the tripod is the best match its coherence is lower than the tripod's is when the tripod is the best match.
- [[deangelis-2019#^c41|c41]] *interpretation*. Flies show no strong sign of preferring the canonical tetrapod or wave gait.
- [[deangelis-2019#^c42|c42]] *observation*. The principal components of short stretches of the six legs' positions come in pairs of equal weight that are shifted copies of each other, and the first two pick out a single stepping frequency: faster and slower stepping fall at the same distance from the centre of their plane.
- [[deangelis-2019#^c43|c43]] *definition*. The leg data that are embedded are stretches of 31 video frames (100 ms either side of a centre frame) of the two coordinates of each of the six leg points, 372 numbers a stretch; the mean of each stretch is taken off, and each number is scaled across stretches to zero mean and unit variance.
- [[deangelis-2019#^c44|c44]] *observation*. Embedded in three dimensions by UMAP, stretches of the six legs' positions lie on one bell-shaped surface. The place along the bell's axis follows the mean stepping frequency, and the place around it follows a single phase common to all six legs.
- [[deangelis-2019#^c45|c45]] *observation*. As a fly walks forward, its successive stretches of leg data go round that surface in one sense: clockwise, seen from the mouth of the bell.
- [[deangelis-2019#^c46|c46]] *observation*. Points are spread along the axis of that surface with a single peak, changing smoothly, and roughly evenly around it.
- [[deangelis-2019#^c47|c47]] *interpretation*. The form of that surface is what a set of coupled oscillators gives when all share one frequency and the frequency differs from one stretch of walking to the next.
- [[deangelis-2019#^c48|c48]] *model*. Made-up leg traces for the canonical gaits come from six coupled nonlinear oscillators, one a leg, each with a position along the body axis and a second variable whose sign says swing or stance. Each gait is made with swing durations drawn evenly over the range that gives a tripod gait stepping frequencies between 5 and 12.5 Hz, and white Gaussian noise is added at a signal-to-noise ratio of 12.5.
- [[deangelis-2019#^c49|c49]] *model*. Embedded the same way, made-up data of pure canonical gaits fall on a separate surface for each gait, even when tripod is 98% of the stretches, the left and the right tetrapod 0.5% each and the wave gait 1%.
- [[deangelis-2019#^c53|c53]] *model*. In the model a leg's phase advances at half its swing rate for as long as it and the leg behind it on the same side are both in swing; this is the means chosen to make each leg swing after the leg behind it. The coupling runs one way, from back to front, acts only during swing, and is the same at every stance duration.
- [[deangelis-2019#^c54|c54]] *model*. In the model the two sides are held half a cycle apart by a further term in the divisor of each leg's swing rate: a strength α times the sine of the phase of the same leg on the other side less the leg's own phase. α is 1/8, and values from 1/8 to 1/2 give the same behaviour in kind.
- [[deangelis-2019#^c57|c57]] *model*. The model gives a tripod gait, a wave gait and every pattern between them as stance duration is varied. It cannot give the canonical tetrapod gait, because its two sides are always half a cycle apart.
- [[deangelis-2019#^c58|c58]] *model*. The model gives a tripod-like pattern at a forward speed of 25 mm/s, at 15 mm/s the tetrapod-like pattern with the offset between the two sides that the flies show, and at 10 mm/s the pattern in which front and hind legs swing together and the middle legs alone.
- [[deangelis-2019#^c59|c59]] *model*. In the model, as in the flies, fewer feet are in stance at higher forward speed, and the number of feet in stance rises and falls twice in a leg's cycle at every speed, because each wave of swings along a side acts as one event and the two sides are always exactly half a cycle apart.
- [[deangelis-2019#^c60|c60]] *model*. In the model, as in the flies, the mean phase between left and right legs is half a cycle at every speed, while the mean phases between legs of one side change with speed: neighbours towards half a cycle and hind against front towards in phase as speed rises.
- [[deangelis-2019#^c61|c61]] *model*. In the model, as in the flies, the scatter of the relative phase of every pair of legs falls as forward speed rises.
- [[deangelis-2019#^c62|c62]] *interpretation*. With one fixed set of couplings and one varied parameter, the model captures in kind the main features of how the fly's leg coordination varies when it walks straight.
- [[deangelis-2019#^c63|c63]] *model*. The model departs from the flies in this: the mean phases between legs of one side shift further with speed in the model than in the flies, and most at slow speeds. Three reasons are offered: the flies' data include turning and the model has none; the timing of swings along a side varies less in the model; and the model's swing has one fixed duration while the flies' swings vary more and are shorter on average at slow speeds.
- [[deangelis-2019#^c71|c71]] *observation*. The peaks of yaw rate fall at a preferred point of the stepping cycle, a preferred phase for each leg: the three legs of the tripod that holds the inside front leg are nearly at their rearmost, and the three of the tripod that holds the outside front leg nearly at their foremost.
- [[deangelis-2019#^c72|c72]] *measurement*. For each of the six legs the distribution of its phase at the peaks of yaw rate differs from the distribution of its phase over all walking: the Kuiper V statistic is 1.08 × 10⁻¹, 1.67 × 10⁻¹ and 1.77 × 10⁻¹ for the legs labelled O1, O2 and O3 and 1.07 × 10⁻¹, 2.33 × 10⁻¹ and 1.16 × 10⁻¹ for I1, I2 and I3, each with p below 10⁻⁵.
- [[deangelis-2019#^c74|c74]] *interpretation*. A turn is a change to the stepping pattern made at a precise point in that pattern, so the control of turning and the control of the straight-walking pattern must be coupled, in the nervous system or through the mechanics of the body.
- [[deangelis-2019#^c80|c80]] *observation*. In the embedding of [[deangelis-2019#^c44]], both the flash on the moonwalker neurons and the moving dots move a walking fly along the axis of stepping frequency and not off the surface.
- [[deangelis-2019#^c81|c81]] *interpretation*. Slowing that is evoked, by the neurons or through the eyes, changes the coordination of the legs in the same way as the fly's own changes of speed: through stance duration.
- [[deangelis-2019#^c82|c82]] *interpretation*. The nerve cord should hold inhibition in both directions between the left and right leg neuropils of a segment, and inhibition from each leg neuropil to the one in front of it on the same side.
- [[deangelis-2019#^c83|c83]] *interpretation*. The circuit that coordinates the fly's legs need not change its couplings with walking speed or hold several patterns: it need only vary stance duration while keeping the same coupling along each side and across the body. In this the fly may differ in kind from animals that have distinct gaits.
    - contradicts [[mendes-2013#^c35]]
- [[deangelis-2019#^c84|c84]] *interpretation*. A continuum of coordination that is simple to control may be the better arrangement for an animal with a small circuit for its legs.
- [[deangelis-2019#^c90|c90]] *interpretation*. Steady descending input from the brain can set how the legs move while circuits within the nerve cord coordinate them: the choice of action lies in the brain and its carrying out in the nerve cord.
- [[deangelis-2019#^c92|c92]] *model*. The phase measure holds up under noise: for made-up right tetrapod gaits (a duty cycle of 2/3) with noise at signal-to-noise ratios of 12.5 and 1.25, more noise widens the distribution of relative phase but does not change the number or the place of its peaks.
- [[deangelis-2019#^c93|c93]] *interpretation*. There is no sign of hysteresis in the fly's coordination, that is of a change of pattern at one speed when speeding up and at another when slowing down.
- [[deangelis-2019#^c94|c94]] *observation*. Embedded by t-SNE in place of UMAP, the flies' leg data fall into separate pieces, and so do data from the model, which are continuous by construction: the pieces come from the method.

### [[mendes-2013]]

Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.

- [[mendes-2013#^c12|c12]] *measurement*. In fast flies (over 34 mm/s) the time from a hind leg's lift to the front leg's lift on the same side equals the hind leg's period, as in a tripod gait; in slow flies (under 20 mm/s) it is 0.505 times the period plus 27.6 ms.
    - supported by [[deangelis-2019#^c29]]
- [[mendes-2013#^c13|c13]] *definition*. The metachronal lag is the time from the start of a hind leg's swing to the start of the next swing of the front leg on the same side.
- [[mendes-2013#^c14|c14]] *measurement*. The share of video frames in which the feet on the ground make a tripod is 31% in slow flies, 52% in medium and 65% in fast; the share that make a tetrapod pattern is 25%, 16% and 7%.
    - supported by [[deangelis-2019#^c16]]
    - qualified by [[deangelis-2019#^c19]]
- [[mendes-2013#^c15|c15]] *measurement*. Frames with five feet down are 30% in slow flies, 14% in medium and 13% in fast; frames with all six feet down are 6.4%, 4.8% and 4.3%.
- [[mendes-2013#^c16|c16]] *measurement*. The fastest flies show a tripod in about 70% of frames and a tetrapod pattern in under 10%.
- [[mendes-2013#^c17|c17]] *observation*. There is no speed at which the fly switches from one gait to another: the share of time in each pattern changes gradually with speed.
    - supported by [[deangelis-2019#^c34]]
- [[mendes-2013#^c18|c18]] *measurement*. Patterns with no leg or one leg in the air make up 48% of frames in the slowest group and 21% in the fastest, and they fall at the change from one set of standing legs to the next.
- [[mendes-2013#^c19|c19]] *observation*. At slow speeds there are now and then short runs, of three steps at most, in which the legs swing one at a time from front to back.
- [[mendes-2013#^c20|c20]] *measurement*. Within each step the body's speed rises and falls: it peaks midway through a stance and is lowest at the change of standing legs, and the swing between the two can reach 30 mm/s in fast flies and is smaller in slow ones.
    - supported by [[deangelis-2019#^c02]]
- [[mendes-2013#^c21|c21]] *measurement*. The two legs of one segment step half a cycle apart, in slow flies and in fast, with more scatter in slow flies.
    - supported by [[deangelis-2019#^c24]]
    - supported by [[deangelis-2019#^c30]]
- [[mendes-2013#^c22|c22]] *observation*. Between neighbouring legs of one side (hind against middle, middle against front) the phase is smaller in slow flies.
    - supported by [[deangelis-2019#^c28]]
- [[mendes-2013#^c23|c23]] *definition*. The phase between two legs is the lag between them divided by the period of the first.
- [[mendes-2013#^c29|c29]] *observation*. Flies whose leg sense organs are disabled walk more slowly than wild-type flies and still walk in a tripod gait, with normal coordination between left and right and between segments.
- [[mendes-2013#^c35|c35]] *interpretation*. Flies may use different neural programs for slow, medium and fast walking, and depend less on sensory feedback when walking fast.
    - contradicted by [[deangelis-2019#^c83]]
- [[mendes-2013#^c36|c36]] *interpretation*. Coordination between the legs is not governed mainly by sensory feedback in the fly; signals between the legs' pattern generators inside the nerve cord may be enough for it.
