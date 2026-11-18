---
kind: source
key: mendes-2013
title: "Quantification of gait parameters in freely walking wild type and sensory deprived Drosophila melanogaster"
authors: Mendes CS, Bartos I, Akay T, Márka S, Mann RS
year: 2013
journal: eLife 2:e00231
doi: 10.7554/eLife.00231
stage: claims
text: paper/PMC3545443.md
conditions: Oregon R, sex not stated, 1 to 7 days old, at room temperature (no number given). Free walking on glass in a tunnel 7 mm wide; only straight walks with no stop were kept (71 videos). 250 frames a second; a foot is in stance while it is seen touching the glass.
read: 2026-11-17, the whole text of the transcription (the publisher's XML), with the decision letter and the authors' response. Figure 2 and Table 2 looked at on the page, for the units; no other figure looked at.
---
# Mendes 2013

Flies walking freely on glass, filmed from below at 250 frames a second with an optical method (frustrated total internal reflection) that lights each foot while it is on the glass. Footprints and the body's centre are followed, not the joints. Wild-type walking is described over 7 to 45 mm/s, and then walking with the leg's sense organs disabled.

## Conditions

- Animal: *Drosophila melanogaster*, Oregon R as wild type. Sex: not stated. Age: 1 to 7 days.
- Reared at 25 °C; filmed "at room temperature" (no number given).
- Selected on a cold plate at least 24 h before, then about 15 minutes in a clean glass vial before filming.
- Free, upright walking on flat horizontal glass inside a tunnel 7 mm wide and 40 mm long, with ultraviolet light at both ends to draw the fly along it.
- 250 frames a second (4 ms a frame), a field of about 1.2 cm²; the stretch filmed was 1.27 cm on average.
- 71 videos of wild-type flies, **kept only if the fly walked straight and did not stop**. One data point is one video, but for phase and metachronal lag.
- A foot is in stance while its light is seen and in swing while it is not: [[mendes-2013#^c37]].
- Three speed groups used throughout: slow under 20 mm/s, medium 20 to 34 mm/s, fast over 34 mm/s.
- Positions relative to the body are divided by body length.
- Sense organs disabled in two ways: the mutation *nan*<sup>36a</sup> (chordotonal organs, in the whole animal), and tetanus toxin in most sensory neurons of the legs (*5-40-Gal4*, *dac*<sup>RE</sup>*-flp*, *UAS-FRT-stop-FRT-TNT*; written 5-40<sup>Leg</sup>>TNT). Both also touch sense organs of the antennae.
- A limit the article states: the method does not follow the leg's joints.

## Claims

- Flies that walked straight without stopping did so at average speeds from 7.2 to 44.7 mm/s, most often at 28 mm/s. ^c01
    - kind:: measurement
    - where:: Results, "Step parameters"; Figure 2A
    - quote:: "Average speeds of each fly varied between 7.2 and 44.7 mm/s with 28 mm/s as the most representative speed"
    - about:: [[walking-speed]]
    - note:: Not how fast flies choose to walk in general: only straight walks with no stop were kept, in a narrow tunnel, over about a centimetre.
- Speeds near 20 mm/s were rare among those walks, though the distribution of speeds does not differ from a normal one by test (Shapiro-Wilk, p = 0.31). ^c02
    - kind:: observation
    - where:: Results, "Step parameters"; Materials and methods, "Statistical analyses"; Figure 2A
    - quote:: "speeds ∼20 mm/s were underrepresented in this data set"
    - quote:: "the histogram shown in Figure 2A is not statistically different from a normal distribution (Shapiro-Wilk test; p=0.31)"
    - about:: [[walking-speed]]
- As a fly walks faster the time a foot is on the ground shortens, while the time it is in the air stays largely constant; at the fastest speeds the two are equal. ^c03
    - kind:: observation
    - where:: Results, "Step parameters"; Figure 2B
    - quote:: "as speed increases, stance phase duration becomes shorter while swing phase duration remains largely constant; at the fastest speeds the durations of both swing and stance phases equalize"
    - about:: [[stance-duration]], [[swing-duration]]
    - note:: Figure 2B on the page, by eye: swing between about 30 and 40 ms at every speed; stance about 170 ms at 7 mm/s and under 40 ms at 45 mm/s.
- The time of one step cycle falls with walking speed up to about 30 mm/s and then holds at about 60 ms, which is 16 steps a second. ^c04
    - kind:: measurement
    - where:: Results, "Step parameters"; Figure 2C
    - quote:: "step period varies inversely with average speed up to approximately 30 mm/s, when step period reaches a steady state of about ∼60 ms, corresponding to a frequency of 16 cycles per s"
    - about:: [[step-period]], [[walking-speed]]
- Swing duration falls slightly with walking speed in wild-type flies: 36 ms at zero speed, less 0.13 ms for each mm/s (straight-line fit; slope p = 0.043). ^c05
    - kind:: measurement
    - where:: Table 2, "Swing duration (Figure 7E)", wild type against *nan*<sup>36a</sup>
    - quote:: "WT y intercept | 746.7 | 93.8 | 0.0 | 291.6 | 32.6 | 0.0 | 3.6 × 10−2 | 1.9 × 10−3"
    - quote:: "WT slope | 47.2 | 3.3 | 0.0 | −70.9 | 9.9 | 0.0 | −1.3 × 10−4 | 6.4 × 10−5"
    - about:: [[swing-duration]], [[walking-speed]]
    - note:: The table prints no units: seconds and mm/s, by the axes of Figure 2B (looked at on the page). The same wild-type fit is printed a second time in the lower half of the table, against 5-40<sup>Leg</sup>>TNT, with a slope of −1.0 × 10⁻⁴ and p = 0.04. By this fit swing is 32 ms at 30 mm/s (our arithmetic).
- Stance duration falls with the logarithm of walking speed in wild-type flies: 0.23 s less 0.054 s for each unit of the natural logarithm of the speed. ^c06
    - kind:: measurement
    - where:: Table 2, "Stance duration (Figure 7F)", wild type; Materials and methods, "Statistical analyses"
    - quote:: "19.1 | 2.1 | 0.0 | 2.3 × 10−1 | 1.2 × 10−2 | 0.0 | −9.2 × 10−4"
    - quote:: "0.6 | 0.1 | 0.0 | −5.4 × 10−2 | 3.5 × 10−3 | 0.0 | 1.8 × 10−2"
    - quote:: "When the relationship between the parameter and the average speed was non linear (stance linearity and stance duration), we transformed the average speed by its natural log."
    - about:: [[stance-duration]], [[walking-speed]]
    - note:: The table prints no units: seconds, by the axis of Figure 2B; the speed is taken to be in mm/s, as everywhere in the article. By this fit stance is 106 ms at 10 mm/s and 46 ms at 30 mm/s (our arithmetic, from coefficients printed to two figures).
- Step length grows almost in a straight line with walking speed: 747 µm at zero speed and 47.2 µm more for each mm/s. ^c07
    - kind:: measurement
    - where:: Results, "Step parameters"; Figure 2E; Table 2, "Step length (Figure 7B)", wild type
    - quote:: "step length increased almost linearly with speed"
    - quote:: "WT y intercept | 746.7 | 93.8 | 0.0"
    - quote:: "WT slope | 47.2 | 3.3 | 0.0"
    - about:: [[step-length]], [[walking-speed]]
    - note:: The table prints no units: µm, by the axis of Figure 2E (looked at on the page), where the points run from about 1.1 mm at 7 mm/s to about 3.4 mm at 45 mm/s. Step length here is the ground between two footprints of one leg ([[mendes-2013#^c08]]), so 2.2 mm at 30 mm/s by the fit (our arithmetic).
- Step length is the distance between two successive footprints of the same leg, with no correction for the direction of travel. ^c08
    - kind:: definition
    - where:: Materials and methods, "Parameter definitions"
    - quote:: "Distance between two successive footprints of the same leg. No normalization in relation of the direction of propagation."
    - about:: [[step-length]]
    - note:: This is the ground covered in a whole cycle, stance and swing together, which other sources call stride length. It is not how far the body moves while one foot is down.
- The period of a step is the time of one cycle of a leg, one swing and one stance. ^c09
    - kind:: definition
    - where:: Materials and methods, "Parameter definitions"
    - quote:: "Time taken to complete one leg cycle consisting of one swing and one stance phase."
    - about:: [[step-period]]
- The speed of a leg in swing rises with walking speed: 19.1 mm/s at zero speed and 0.6 mm/s more for each mm/s. ^c10
    - kind:: measurement
    - where:: Results, "Step parameters"; Figure 2F; Table 2, "Swing speed (Figure 7G)", wild type against *nan*<sup>36a</sup>
    - quote:: "swing speed also follows this trend"
    - quote:: "1.9 × 10−3 | 1.9 × 10−3 | 0.0 | 19.1 | 2.1 | 0.0 | 2.3 × 10−1"
    - quote:: "6.4 × 10−5 | 6.4 × 10−5 | 0.043 | 0.6 | 0.1 | 0.0"
    - about:: [[swing-speed]], [[walking-speed]]
    - note:: mm/s by the axis of Figure 2F (looked at on the page). The article does not define swing speed. The lower half of the table prints the slope as 0.7.
- Swing duration shortens a little with speed in the front legs when compared with the other legs, and the front legs' swing speed follows walking speed more closely. ^c11
    - kind:: observation
    - where:: Results, "Step parameters"; Figure 2—figure supplement 2
    - quote:: "as average speed increases there is a small but noticeable decrease in swing phase duration in the forelegs when compared to other segments"
    - quote:: "foreleg swing speed varies more linearly with average speed, as seen by a larger R value"
    - about:: [[swing-duration]], [[swing-speed]]
- In fast flies (over 34 mm/s) the time from a hind leg's lift to the front leg's lift on the same side equals the hind leg's period, as in a tripod gait; in slow flies (under 20 mm/s) it is 0.505 times the period plus 27.6 ms. ^c12
    - kind:: measurement
    - where:: Results, "Step parameters"; Figure 2D
    - quote:: "hindleg period equals the metachronal lag"
    - quote:: "HLagF = 0.505* PH + 27.6"
    - about:: [[interleg-coordination]]
    - note:: In ms, by the axes of Figure 2D (looked at on the page). 220 metachronal waves.
- The metachronal lag is the time from the start of a hind leg's swing to the start of the next swing of the front leg on the same side. ^c13
    - kind:: definition
    - where:: Materials and methods, "Parameter definitions"
    - quote:: "Time interval between the beginning of swing phase in hindleg and immediate following swing phase onset of the ipsilateral foreleg"
    - about:: [[interleg-coordination]]
- The share of video frames in which the feet on the ground make a tripod is 31% in slow flies, 52% in medium and 65% in fast; the share that make a tetrapod pattern is 25%, 16% and 7%. ^c14
    - kind:: measurement
    - where:: Table 1
    - quote:: "Tripod | 31.37 | Tripod | 51.63 | Tripod | 64.98"
    - quote:: "Tetrapod | 25.45 | Tetrapod | 15.90 | Tetrapod | 7.26"
    - about:: [[interleg-coordination]], [[walking-speed]]
    - note:: Slow is up to 19.9 mm/s, medium 20 to 33.9, fast 34 and over. A frame counts as tripod when exactly the three legs of a tripod are down, so the frames between two tripods count as neither.
- Frames with five feet down are 30% in slow flies, 14% in medium and 13% in fast; frames with all six feet down are 6.4%, 4.8% and 4.3%. ^c15
    - kind:: measurement
    - where:: Table 1
    - quote:: "Pentapod | 30.15 | Pentapod | 14.37 | Pentapod | 13.33"
    - quote:: "111111 | 6.38 | 011111 | 4.30 | 011111 | 4.07"
    - quote:: "111110 | 8.27 | 111111 | 4.76 | 111011 | 4.89"
    - quote:: "110111 | 7.60 | 111110 | 4.61 | 111111 | 4.25"
    - about:: [[interleg-coordination]]
    - note:: The six-feet figures are read from three rows of the table, where the combinations stand in a different order in each column: 6.38 slow, 4.76 medium, 4.25 fast.
- The fastest flies show a tripod in about 70% of frames and a tetrapod pattern in under 10%. ^c16
    - kind:: measurement
    - where:: Results, "Gait parameters"; Figure 4D, E
    - quote:: "the fastest flies in our data set had tripod and tetrapod indexes of ∼70% and <10%, respectively"
    - about:: [[interleg-coordination]]
- There is no speed at which the fly switches from one gait to another: the share of time in each pattern changes gradually with speed. ^c17
    - kind:: observation
    - where:: Results, "Gait parameters"; Figure 4C to E
    - quote:: "there is not an abrupt transition between the tripod and tetrapod gaits at a particular speed. Instead, the proportion of time a fly spends using each gait varies gradually according to average speed"
    - about:: [[interleg-coordination]], [[walking-speed]]
- Patterns with no leg or one leg in the air make up 48% of frames in the slowest group and 21% in the fastest, and they fall at the change from one set of standing legs to the next. ^c18
    - kind:: measurement
    - where:: Results, "Gait parameters"; Table 1
    - quote:: "Noncanonical leg configurations in which none or only one leg is in swing phase account for 48% to 21% of all combinations, depending on the average speed"
    - quote:: "these noncanonical combinations generally occur at the transitions between stances"
    - about:: [[interleg-coordination]]
- At slow speeds there are now and then short runs, of three steps at most, in which the legs swing one at a time from front to back. ^c19
    - kind:: observation
    - where:: Results, "Gait parameters"
    - quote:: "at slow speeds occasional short sequences of pentapod stances (≤3 steps) fit the so-called"
    - about:: [[interleg-coordination]]
- Within each step the body's speed rises and falls: it peaks midway through a stance and is lowest at the change of standing legs, and the swing between the two can reach 30 mm/s in fast flies and is smaller in slow ones. ^c20
    - kind:: measurement
    - where:: Results, "Gait parameters"; Figure 4A′, B′
    - quote:: "with maxima and minima that can differ up to 30 mm/s"
    - quote:: "peak speeds are observed midway through each stance phase"
    - quote:: "The difference between the maxima and minima in these instantaneous speed plots decreases at slower speeds"
    - about:: [[walking-speed]], [[interleg-coordination]]
    - note:: Instantaneous speed is taken over 25 ms or 12.5 ms.
- The two legs of one segment step half a cycle apart, in slow flies and in fast, with more scatter in slow flies. ^c21
    - kind:: measurement
    - where:: Results, "Coordination parameters"; Figure 5C to E
    - quote:: "In both groups, contralateral legs within the same segment display an average phase of approximately 0.5"
    - quote:: "slower animals display a higher degree of variability as seen by a shorter r vector"
    - about:: [[interleg-coordination]]
- Between neighbouring legs of one side (hind against middle, middle against front) the phase is smaller in slow flies. ^c22
    - kind:: observation
    - where:: Results, "Coordination parameters"; Figure 5—figure supplement 2
    - quote:: "Examining hindlegs vs midlegs and midlegs vs forelegs revealed a decrease in the phase values for slower animals"
    - about:: [[interleg-coordination]]
- The phase between two legs is the lag between them divided by the period of the first. ^c23
    - kind:: definition
    - where:: Materials and methods, "Parameter definitions"
    - quote:: "Lag between two legs divided by the period of the first."
    - about:: [[interleg-coordination]]
- The anterior extreme position is where a foot first touches the ground at the end of swing, and the posterior extreme position is where it is at the end of stance, just before it lifts. ^c24
    - kind:: definition
    - where:: Materials and methods, "Parameter definitions"
    - quote:: "Position where the leg first contacts the glass after touchdown at the end of swing phase"
    - quote:: "Position at the end of the stance phase, just before the tarsi enter swing phase."
    - about:: [[foot-placement]]
- At faster speeds every leg touches down further forward and lifts off further back; the middle legs are also placed further out to the side and the hind legs closer to the body. ^c25
    - kind:: observation
    - where:: Results, "Spatial parameters"; Figure 3F
    - quote:: "At faster speeds, for all legs, AEP coordinates are shifted anteriorly, while PEP coordinates are shifted posteriorly."
    - quote:: "at faster speeds midleg AEP and PEP are also shifted laterally"
    - quote:: "the hindlegs are positioned closer to the body at higher speeds"
    - about:: [[foot-placement]], [[walking-speed]]
- The path of the body relative to a standing foot is straighter in faster flies, up to about 34 mm/s, and no straighter above that. ^c26
    - kind:: observation
    - where:: Results, "Spatial parameters"; Figure 3C
    - quote:: "faster animals have straighter stance traces (lower stance linearity indexes) compared to slower animals. This trend is seen up to approximately 34 mm/s, after which this value stabilizes"
    - about:: [[foot-placement]], [[walking-speed]]
- A leg's touchdown points lie closer together from step to step than its lift-off points (in 61 of 71 videos), most clearly in the front legs and hardly in the hind legs; both lie closer together in faster flies. ^c27
    - kind:: measurement
    - where:: Results, "Spatial parameters"; Figure 3E and its supplements
    - quote:: "AEP clustering was smaller than PEP clustering in 61 out of 71 (86%) videos. This difference is largest for the forelegs and is very small for the hindlegs"
    - quote:: "For both AEP and PEP, the footprint clustering values were smaller for faster flies"
    - about:: [[foot-placement]]
- The footprints of the three legs of one side fall closer to one line across the path in fast flies (over 34 mm/s) than in slow ones (under 20 mm/s); between 20 and 34 mm/s the alignment does not follow speed. ^c28
    - kind:: observation
    - where:: Results, "Coordination parameters"; Figure 5B
    - quote:: "At slow speeds (<20 mm/s), footprint alignment values were relatively large while at fast speeds (>34 mm/s) these values were much smaller"
    - quote:: "at intermediate speeds (between 20 and 34 mm/s), there was no correlation between speed and footprint alignment"
    - about:: [[foot-placement]], [[walking-speed]]
- Flies whose leg sense organs are disabled walk more slowly than wild-type flies and still walk in a tripod gait, with normal coordination between left and right and between segments. ^c29
    - kind:: observation
    - where:: Results, "Consequences of impairing leg sensory feedback"; Figure 6C to E
    - quote:: "walked slower than wild type flies but, remarkably, maintained a typical tripod gait"
    - quote:: "These flies also exhibited normal left-right and intersegmental coordination"
    - about:: [[leg-proprioception]], [[interleg-coordination]]
    - conditions:: *nan*<sup>36a</sup> and 5-40<sup>Leg</sup>>TNT
- With the leg sense organs disabled, steps are longer, the body's path over a standing foot is less straight, and touchdown and lift-off points scatter more; the middle legs are placed further from the body. ^c30
    - kind:: observation
    - where:: Results, "Consequences of impairing leg sensory feedback"; Figure 7A to D
    - quote:: "We observed an increase in the step length (Figure 7B); a more wobbly body placement (reflected by an increase in stance linearity, Figure 7C); and a larger variability in footprint clustering"
    - quote:: "midleg placement was farther from the body"
    - about:: [[leg-proprioception]], [[step-length]], [[foot-placement]]
    - conditions:: *nan*<sup>36a</sup> and 5-40<sup>Leg</sup>>TNT
- With the leg sense organs disabled, swing and stance both last longer, so the step period is longer, while the speed of the leg in swing hardly changes. ^c31
    - kind:: observation
    - where:: Results, "Consequences of impairing leg sensory feedback"; Figure 7E to G
    - quote:: "Both swing and stance duration increased (Figure 7E,F) resulting in a longer period."
    - quote:: "swing speeds were minimally affected"
    - about:: [[leg-proprioception]], [[swing-duration]], [[stance-duration]], [[swing-speed]]
    - conditions:: *nan*<sup>36a</sup> and 5-40<sup>Leg</sup>>TNT
- By the fits, disabling the leg sense organs adds about 590 to 620 µm to step length and 17 to 22 ms to swing duration at zero speed. ^c32
    - kind:: measurement
    - where:: Table 2, the rows "Δ y intercept"
    - quote:: "Δ y intercept | 587.4 | 270.5 | 0.0 | 349.8 | 96.4 | 0.0 | 2.2 × 10−2"
    - quote:: "Δ y intercept | 622.8 | 295.3 | 0.038 | 242.2 | 115.7 | 0.039 | 1.7 × 10−2"
    - about:: [[leg-proprioception]], [[step-length]], [[swing-duration]]
    - conditions:: 587.4 µm and 22 ms for *nan*<sup>36a</sup>; 622.8 µm and 17 ms for 5-40<sup>Leg</sup>>TNT
    - note:: Units as in [[mendes-2013#^c05]] and [[mendes-2013#^c07]].
- Cutting off the antennae lengthens swing duration and changes nothing else that was measured. ^c33
    - kind:: observation
    - where:: Results, "Consequences of impairing leg sensory feedback"
    - quote:: "only an increase in swing duration was observed upon surgical removal of the antenna"
    - about:: [[swing-duration]], [[leg-proprioception]]
    - note:: "Data not shown" in the article.
- Several effects of disabling the leg sense organs are larger in slow walkers than in fast ones, among them the effects on stance duration and on footprint alignment. ^c34
    - kind:: observation
    - where:: Results, "Consequences of impairing leg sensory feedback"; Figure 7F, H
    - quote:: "several of the differences we observed in flies deprived of sensory feedback were more pronounced in animals that walked more slowly compared to faster flies"
    - about:: [[leg-proprioception]], [[walking-speed]]
- Flies may use different neural programs for slow, medium and fast walking, and depend less on sensory feedback when walking fast. ^c35
    - kind:: interpretation
    - where:: Results, "Consequences of impairing leg sensory feedback"; Discussion
    - quote:: "These observations are consistent with the idea that flies walking at slow, medium, and fast speeds use distinct neural programs, and that flies walking at fast speeds are less dependent on sensory feedback."
    - about:: [[leg-proprioception]], [[walking-speed]], [[interleg-coordination]]
- Coordination between the legs is not governed mainly by sensory feedback in the fly; signals between the legs' pattern generators inside the nerve cord may be enough for it. ^c36
    - kind:: interpretation
    - where:: Discussion, "Walking by proprioceptive-deficient flies"
    - quote:: "These results suggest that in the fly interleg coordination is not dominated by sensory feedback."
    - quote:: "communication between CPGs, perhaps by local interneurons, may be sufficient for coordination"
    - about:: [[leg-proprioception]], [[interleg-coordination]]
    - note:: The authors add that the sense organs were disabled in all six legs at once, which may be why the result differs from stick insects with one leg treated.
- A leg is in stance in a video frame while its foot is seen on the glass, and in swing while it is not. ^c37
    - kind:: definition
    - where:: Materials and methods, "fTIR apparatus"
    - quote:: "when a leg is in stance phase it is detected by fTIR and the absence of signal indicates a swing phase"
    - about:: [[stance-duration]], [[swing-duration]]
    - note:: Contact with the ground, at 4 ms a frame. [[deangelis-2019#^c15]] decides stance by the leg's speed instead.

## Leads

What the article reports of other sources, to be read there and not cited from here.

- Strauss and Heisenberg 1990: that *Drosophila* mainly use the tripod gait; the definitions of period, step length, lag and phase the article takes over. Could not be had ([[strauss-1990]]).
- Wosnitza et al. 2012, *J Exp Biol*, "Inter-leg coordination in the control of walking speed in Drosophila": speeds given in body lengths; the wave gait at slow speeds; recovery of a partial tripod after one hind leg is cut off.
- Graham 1972: the tripod as "Gait I" and the tetrapod as "Gait II" in the stick insect, by the lag against the period.
- Robie et al. 2010: walking speeds the article calls similar to its own.
- Wilson 1966: stance shortening and swing holding with speed in insects.

## Files

Fetched: 2026-11-17, in place of Strauss 1990, which could not be had (see `strauss-1990/strauss-1990.md`).

### Paper

- Link: https://doi.org/10.7554/eLife.00231
- Directory: paper/
    - `PMC3545443.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY 3.0.
    - `PMC3545443.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. No formulas; two tables; the legends of 22 figures, of which 11 are figure supplements. Every caption of the XML is in it.
    - `elife-00231-v1.pdf`: the journal's PDF (24 pages), from https://cdn.elifesciences.org/articles/00231/elife-00231-v1.pdf. For the figures.
- Not compared with the PDF.

### Data and code

- The article has no supplementary file but three videos (`elife00231v001.avi` to `v003.avi`), which were not fetched.
- Its tracking program, FlyWalker, is said to be "freely available for download at http://biooptics.markalab.org/FlyWalker". Not fetched and the address not tried.
