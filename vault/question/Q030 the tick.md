---
id: Q030
title: What should stand where the tick stands: how long does a fly take from a change at a sense to a change at a muscle, path by path?
status: open
opened: 2026-11-15
kind: both
raised-by: user
needs: the literature review; the experiments run at more than one tick (begun 2026-11-15)
---
Brain and body exchange values once a tick. Every experiment so far has a tick of 20 ms. The user asked (2026-11-15) whether there is a reason for that number, and said that if it changes results it should be recorded and made to match whatever it stands for in the fly.

## Why it matters

The tick is not a quantity of the fly. A fly has no tick: its receptors, neurons and muscles run all the time, each with delays of its own. In the simulation the tick does three things at once, none of them chosen for the fly:

- **It holds every sense still for a tick.** The brain hears a new value at the start of a tick and the same value until the next.
- **It delays every loop through the body by one to two ticks.** Within a tick the order is: the world is sensed, the brain runs the whole tick on that, the actions are read at the end, and the body moves through the tick on them. What the body did is sensed at the start of the next tick. At 20 ms that is 20 to 40 ms round the loop, the same for every sense and every muscle. At 1 ms it is 1 to 2 ms.
- **It is the grain of every event**: a jump is taken at the start of the tick it is commanded in, and a film has one picture a tick.

So a result that depends on a reflex's speed, on the order of two events closer than a tick, or on feedback (anything with the jointed body: [[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]) depends on the tick. And a shorter tick is not "more right" by itself: it takes out a delay that is wrong and puts none in where the fly has one.

## What is known

- **Where 20 ms came from**: the prototype's rig for the Strandbeest ran 20 ms of fly time a tick, and the design carried it over ([[research and design]], section 8.4: "Use a fixed tick. The Strandbeest rig runs 20 ms of fly time per tick"). No reason from the fly is recorded for it, and none was found on looking (2026-11-15). The cost is not a reason either: a tick of 1 ms takes about a tenth more time than one of 20 ms ([[2026-11-15 a shorter tick in the app]]).
- **What the model has of its own**: a step of 0.1 ms; one delay of 1.8 ms at every connection whatever its length ([[limitations]], [[limitations#^B4|B4]]); a decoder's smoothing time, set per entry of the harness. Nothing for a receptor's latency, a nerve's conduction, or a muscle's rise.
- **The core takes any tick** that is a whole number of model steps. An experiment file has `tick_ms`; the app's Simulate has a switch (20, 5, 2, 1 ms).
- **With the jointed body**, a rule written in a test holds the fly standing at a tick of 2 ms; a joint held by feedback through a 20 ms delay is not held ([[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]; [[Q028 leg motor neurons|Q028]]).
- **From memory, not checked at a source, and the reason this is a literature question**: a fly's delays differ by path by more than tenfold. The Giant Fiber's path to the jump muscle is of the order of a millisecond; reflexes from the halteres to the wing's steering muscles are of a few milliseconds; a photoreceptor's response to light lags by something like ten to a few tens of milliseconds depending on how bright it is; behavioural latencies to looming or to taste are tens to hundreds of milliseconds, most of it inside the nervous system. One number for all of them cannot be right.

## Hypotheses

- **H1 (agent). The right tick is the shortest one affordable, with each delay of the fly put where the fly has it**: a latency at each receptor's encoder, a conduction delay that depends on the path, a rise time at each muscle. The tick then stands for nothing and stops mattering, which can be tested: results should stop changing as it shrinks.
- **H2 (agent). Most of what the experiments measure does not depend on the tick**, because it is open loop (a stimulus on, a rate read) and the rates are averages over seconds. What will change: anything timed (latencies), anything with an event, and the path a walking fly takes, which is sensitive to everything.
- **H3 (user, as a direction). Whatever stands in for the tick should match a quantity of the fly**, found in the literature.

## Tried

- 2026-11-15: a walking fly on Simulate at ticks of 20, 5, 2 and 1 ms: the same [[walking speed]] (20 to 22 mm/s under a held walking drive) and another path at each.
- 2026-11-15: the five experiments of `crates/drosophila-core/experiments/` run at 20 ms and again at 1 ms with the same seeds ([[fidelity|fidelity.md]], section [[fidelity#22. The tick: the five experiments at 20 ms and at 1 ms|22]]; [[findings|findings.md]], entry [[findings#32. A shorter tick changes where the fly goes and when it leaps, not what the experiments conclude|32]]). All 22 expectations have the same verdict. The two experiments on the brain alone are the same to the last digit. In a world, firing rates differ by about a hundredth, where the fly ends up by tens of per cent, and the escape comes up to 30 ms sooner. H2 holds for these experiments.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[5 legs and body|docs/literature-sources/5-legs-and-body.md]], "Notes for the reviewer"): latencies found in abstracts: Giant Fiber to a middle-leg muscle 1.46 ms (Trimarchi 1993); in the locust, leg contact to the neuromuscular synapse 5 to 7 ms (Höltje 2003); an odour to a change in flight within about 85 ms (Bhandawat 2010) and the first plume reflex in free flight at 190 ± 75 ms (van Breugel 2014); postural adjustments from about 200 ms before an escape take-off (Card and Dickinson 2008). [[Karashchuk 2025]] is the place to read what delay fly walking tolerates. Not found: a latency for taste, for proboscis extension, for hearing or for touch; a fly leg reflex's gain or latency; a conduction velocity for any axon but the Giant Fiber's (Kadas 2019); a synaptic delay at a central synapse.
- 2026-11-16, later: the topic of whole-brain models was searched in a separate session (`meta/research/review/whole-brain.md`, "Notes for the reviewer"). Leads from abstracts as that search read them, none yet read by the project: for the inside of the nervous system: the conduction velocity of the Giant Fiber's axon (Kadas 2019), a fitted model of latency in the Giant Fiber system (Augustin 2019), and a delay from receptor to central neuron of "a few milliseconds" in smell (Gaudry 2012). Nothing general on delay at a central synapse or on conduction in ordinary thin axons. From memory, the published model takes its 1.8 ms from a study of the larval neuromuscular junction; not confirmed.

## Next step

1. In the literature review: for each sense the harness has and each action it reads, the measured latency from stimulus to receptor response, from receptor to the first central neuron, and from motor neuron to movement; and the measured latency of each behaviour the experiments test (the escape, proboscis extension, the turn to image motion, the stop on sugar). A table of these is the thing to build.
2. Put the delays in as declared parts of the encoders and of the body (each a stand-in with its source), and run the experiments at ticks of 20, 5, 2, 1 and 0.5 ms to see where results stop changing (H1).
3. Until then: say the tick beside every result, as an experiment's file and a film already do, and treat a latency measured in ticks as no finer than a tick.

## When answered, update

- [[limitations]], [[limitations#^K1|K1]] and [[limitations#^K2|K2]]
- [[deviations]]: a new entry for the tick and for each delay put in
- [[research and design]], section 8.4
- the default of `tick_ms` in `crates/drosophila-core/src/bench/experiment.rs` and `sim/fly.rs`, `TICK_MS` in `tauri/backend/src/session.rs` and in `python/drosophila/vocabulary.py`
- [[fidelity]]: the experiments' results at the new tick
- [[Q028 leg motor neurons|Q028]] (the tick at which the brain can hold a leg)
