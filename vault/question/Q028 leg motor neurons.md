---
id: Q028
title: Which leg motor neuron moves which joint which way, how hard, and at what tick can the brain hold a leg?
status: open
opened: 2026-11-15
kind: both
raised-by: agent
needs: the jointed body (built 2026-11-15); the literature review planned after it
---
The jointed body has twelve muscle groups to a leg, a pair to each of six driven hinges (six groups and three joints until 2026-11-15). MaleCNS has 381 leg motor neurons in 38 types. Connecting the one to the other needs to know, for each type, the muscle, the joint it moves, the direction and the strength; and the body's stand-in for a muscle has two numbers that were set by hand.

## Why it matters

It is the connection between the nervous system and the body that phase 8 exists for. A wrong assignment (a flexor read as an extensor) makes any result about stepping meaningless, and a hand-set strength decides whether the fly can stand at all.

## What is known

- MaleCNS v1.0, leg motor neurons by type (counted 2026-11-15 from the annotation table; subclasses `fl`, `ml`, `hl`): Acc. ti flexor MN 47, Ti flexor MN 37, Tr flexor MN 35, Acc. tr flexor MN 22, Sternal posterior rotator MN 22, ltm MN 21, Fe reductor MN 20, Sternotrochanter MN 14, Pleural remotor/abductor MN 14, Ti extensor MN 12, Tergotr. MN 12, Sternal anterior rotator MN 12, ltm2-femur MN 12, Tr extensor MN 11, ltm1-tibia MN 9, Ta depressor MN 9 (front legs only), Tergopleural/Pleural promotor MN 8 (front legs only), Sternal adductor MN 6, Ta levator MN 5 (front legs only), and 41 neurons in 19 types named only by number ([[MNml78]], [[MNhl65]] and so on).
- A reading of those names onto the six groups, **from memory and not checked at a source**: tibia flexors to `flex`; tibia extensor to `extend`; trochanter flexors to `lift`; trochanter extensor, sternotrochanter and tergotrochanter to `depress`; promotor and sternal anterior rotator to `protract`; remotor and sternal posterior rotator to `retract`. No group for the femur reductor, the long tendon muscle, the tarsal muscles or the adductor. The 41 numbered neurons have no reading.
- **That reading was of the body as it was until 2026-11-15.** The body now has the flybody model's hinges, and their groups: `lift` and `depress` (the femur), `flex` and `extend` (the tibia), and a `_pos` and `_neg` group for each of `coxa_abduct`, `coxa_twist`, `coxa` and `femur_twist`. `protract` and `retract` are read by nothing. What a hinge of the coxa does to the foot differs between the pairs of legs (read from the model at its standing pose): its `coxa` hinge swings a front foot forwards and up, and a middle or hind foot mostly up and out; its `coxa_twist` hinge swings a middle foot forwards. So a promotor, a remotor, a rotator or an abductor is not one group here: each is some share of the three hinges at the body, and the share differs between the legs. The femur reductor may belong to `femur_twist` (from memory, not checked).
- The front legs have types the others lack, and the counts differ between pairs: the three pairs are not copies of each other.
- The body: with every motor neuron silent it rests on its joints' stops and its abdomen. A rule that opposes each joint's angle and speed holds it standing at a tick of 2 ms ([[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]).
- The body's joints are a reduction of the flybody model's and have not been checked against the fly's anatomy at a source. That model has 11 hinges to a leg (three at the body, two between coxa and femur, one at the tibia, five in the tarsus, the last four coupled by a tendon); this body had 8 until 2026-11-15 (one at the body, about a hand-set axis, and one between coxa and femur) and has the model's 11 since. The motor neurons' names speak of joints this body does not have as such: rotators, an adductor and an abductor at the body, a femur reductor, tarsal muscles. So the mapping of neurons to muscles and the choice of joints are one question.
- With the three driven joints the body had until 2026-11-15 a front foot could hardly be lifted at the back of a step ([[findings]], entry [[findings#31. The jointed body can hardly lift a front foot behind where it stands|31]]). The model's hinges were put back and it can ([[limitations]], [[limitations#^H14|H14]], lifted).
- The published fly bodies drive joints with position servos and have no muscles ([[body engine review]], section [[body engine review#3. What a fly's body asks of an engine|3]]), so there is no model to copy the strength from.

## Hypotheses

- **H1. The names are enough for a first connection**, and what is wrong with it will show as a leg that moves the wrong way under a known drive.
- **H2. The unmodified model's motor neurons are silent or saturated at rest**, as the rest of the network is ([[Q016 resting state|Q016]]), so that the first thing seen with this body is the limp settling and not stepping.
- **H3. A tick of 20 ms is too long for the brain to hold a leg through**, whatever the circuits do, because the delay round the loop is longer than the leg's own time.

## Tried

- 2026-11-15: the types counted; the body built and tested with no brain. Nothing connected yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[5 legs and body|docs/literature-sources/5-legs-and-body.md]], "Notes for the reviewer"): there is more to draw on than this ticket supposes. [[Azevedo 2024]] has a leg motor neuron atlas with muscle targets for the female cord (the table itself was not seen); [[Cheong 2026]] is an account of the male cord's motor neurons; Özdil 2025 is a leg model with Hill-type muscles built from X-ray scans. The jump muscle is the only leg muscle found with measured mechanics (Eldred 2010, Zumstein 2004). Three groups have simulated leg motor circuits from a connectome: [[Pugliese 2026]] (a three-neuron rhythm circuit, [[DNg100]] its strongest driver), [[Guan 2026]] (rhythm also appears in rewired networks; what is specific to the real wiring is the coordination of antagonist pools, which is a warning for the baseline run and a measure to adopt), and [[Minnick 2026]] (an untuned spiking brain-and-cord connectome moving the legs of a body, with a rewired control). Bidaye 2026 gives matching experiments.

## Next step

1. Connect the motor neurons to the muscle groups, each entry marked as hand-set with the name it was read from. For the hinges of the coxa this needs, for each type and each pair of legs, the share of each hinge its muscle turns, which the names do not give: either from the literature first, or as a first guess from the model's geometry (which way each hinge moves the foot), said to be a guess. Then and run the unmodified brain with this body: plan phase 8, step 3. Record what it does.
2. In the literature review: the muscle each type innervates, the joint and direction, and what is measured of force and speed (the leg motor system of the nerve cord connectomes; the size principle in the tibia flexors). Then replace the hand-set numbers.
3. Run the same scenario at ticks of 20, 5, 2 and 1 ms (H3).

## When answered, update

- [[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]
- the harness generator's `leg_muscle` entries and their `source` text, once they exist
- `crates/drosophila-core/src/sim/jointed.rs` (`Muscles`)
- [[plan]], phase 8
