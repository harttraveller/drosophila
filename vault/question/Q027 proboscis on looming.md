---
id: Q027
title: Why does the model's fly put its proboscis out when a ball looms?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
In the escape scenario the proboscis comes a fifth of the way out for about 0.4 s, starting 80 ms after the ball appears. Nothing is tasted. Whether a fly does this is not known to this project.

## Why it matters

It is a motor output with no stimulus of its kind. Either the looming input reaches the proboscis motor neurons through the model's brain, which says something about the typing or the signs, or the harness's looming senses drive cells they should not.

## What is known

- Model ([[fidelity]], section [[fidelity#21. What playback showed about the escape|21]]): the `proboscis_extend` command rises from tick 154, peaks at 0.37 at tick 160, and the proboscis reaches 0.22 of full extension. Seen in one fly, seed 0, with and without the Giant Fiber. The measure `proboscis_out` stays 0, so no score has shown it.
- Fly: nothing checked at a source.

## Hypotheses

- **H1. Spill from the looming input.** The harness injects current into every looming-sensitive cell at once, as it does for image motion ([[Q009 image motion response|Q009]]), and some of it reaches [[MN9]].
- **H2. A real path** from looming-sensitive descending or visual projection neurons to the proboscis motor neurons, which in the fly is held down by something the model lacks.

## Tried

- 2026-11-14: seen in playback only.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[4 sight|docs/literature-sources/4-sight.md]], "Notes for the reviewer"): nothing was found that reports a fly putting its proboscis out to a looming object (a PubMed query for proboscis, looming and *Drosophila* together returned nothing).

## Next step

1. Count it: the peak of `act:proboscis_extend` in the window after the ball, over the seeds of `escape-without-the-giant-fiber`, as a measure.
2. An arm with the looming gain at a tenth (H1).
3. Trace the shortest paths from the harness's looming cells to [[MN9]] with a screen.

## When answered, update

- [[fidelity]], section [[fidelity#21. What playback showed about the escape|21]]
- [[findings]], entry [[findings#29. The take-off neurons beat the Giant Fiber, and the escape is a half-millimetre hop|29]]
