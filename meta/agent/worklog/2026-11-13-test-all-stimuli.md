# `drosophila test`: every stimulus in turn by default

Date: 2026-11-13

## Request

Make the default mode of `drosophila test` alternate between all the other stimuli at evenly spaced intervals. The random stimulus, the default until now, was seen to drive the bitter neurons strongly.

Directive checked: `meta/agent/directives/python-development.md`.

## What was done

- `python/drosophila/trial.py`: a plan now holds stages (a name and the neurons driven) instead of one driven set. `stimulus="all"`, the new default, makes one stage per stimulus the graph has neurons for, in the order sugar, bitter, water, light, smell, loom, random. A trial gives each stage the same share of its length; when the length does not divide, the shares differ by one step.
- At a change of stage the previous neurons lose their input and get their refractory period back, and the brain is put to rest unless the plan says otherwise.
- `crates/drosophila-core/src/kernel/fly.rs`: `Fly::rest` puts every neuron at rest and discards spikes in transit without turning the clock back. Bound as `Population.rest`.
- `python/drosophila/cli.py`: `--stimulus all` is the default; `--rest` / `--no-rest` (default on). Without the display, a line names each stimulus as it starts.
- `python/drosophila/trial_view.py`: the summary names the stimulus being given and its place in the sequence, and says what happens to the brain between stimuli.
- The output file's `run` record lists each stage with the step it began at and its neurons.
- With several stages there is no "driven" bar; "water neurons" was added to the populations so that every named stimulus has a bar.

## Why the brain is put to rest between stimuli

Checked before building. Under the published signs, with the sugar input switched off after 200 ms, the brain kept firing at 1.2 million spikes per second for the 300 ms watched, with no input. Stimuli alternated on one running brain would therefore all look alike after the first. Recorded in the plan as a finding for phase 3.

With rest, 100 ms of each on the default graph (seed 0) gave: sugar 62 thousand spikes, bitter 22 thousand, water 2 thousand, light 123 thousand, smell 162 thousand, loom 63 thousand, random 85 thousand.

## Tests

- Rust: a fly that was busy, then put to rest and given listed input events, gives exactly the spikes and final state of a new fly given the same events, shifted by the steps already run. Both kernels.
- Python: stage order and equal shares, an uneven length, a length too short for every stage, rest against no rest on a pair of neurons that sustains itself, the output record, the display's summary, and the command's default on the real brain.
- `uv run check` passes all eight steps.

## Not done

- The random stage still drives sensory neurons picked without regard to kind, so it still includes whatever bitter neurons it happens to pick. It is now one stage of seven and no longer the default.
- Not seen in a real terminal.
