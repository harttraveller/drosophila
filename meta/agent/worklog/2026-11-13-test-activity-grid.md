# An activity grid in `drosophila test`

Date: 2026-11-13

## Request

A grid of about 42 by 18 dots in the live display of `drosophila test`, each dot a group of nearby neurons, lit by activity. Agreed before building: bin neurons by where their cell bodies really are, and shade by firing rate instead of on or off.

Directive checked: `meta/agent/directives/python-development.md`.

## What was done

- `crates/drosophila-core/src/data/table.rs`: `Table::points` reads a column of three-number lists (MaleCNS `somaLocation`), with a unit test.
- `python/src/lib.rs`, `rs.pyi`: `GraphFile.neuron_points(column)` returns it as bytes, NaN where a neuron has no value.
- `python/drosophila/trial.py`:
  - `positions` takes `somaLocation`, and `tosomaLocation` where that is missing.
  - `layout` bins neurons by x across and z down. Those are the two axes in which brain and nerve cord do not overlap.
  - A plan carries the grid; a trial counts spikes per occupied cell through the kernel's group counters and reports a rate per cell with every frame.
  - `Trial.mean_rates` replaces code in the command that broke once cells were added to the groups. A test caught it.
- `python/drosophila/trial_view.py`: the grid is drawn beside the rate bars, or under them on a terminal narrower than 114 columns. Five shades: dark grey for a silent cell, then four greens above 0, 2, 10 and 30 spikes per second per neuron.
- Tests: binning, rates per cell, shading, placement at two widths, no grid when the graph has no positions, and the real figures below.

## Results

- 140,638 of 166,700 neurons have a position and fall into 329 of the 756 cells. Row 6 is empty (the neck).
- The 26,062 without one are mostly sensory neurons and about 7,700 optic lobe neurons. They are in no cell.
- On real data, sugar lights the middle of the brain first and spreads; light starts at the outer edges of the optic lobes and moves inwards.
- A grid does not change a run: same state hash with and without it.
- `uv run check` passes all eight steps: 118 Rust tests, 296 Python tests.

## Found on the way

The first layout collapsed the rate bars and the grid to zero height, and my display test did not notice because it read the widgets' text, not their place on screen. The test now checks position and size.

## Not done

- No grid for FlyWire: the published files have no positions.
- The thresholds of the shades are a first guess, not tuned by eye on a real terminal.
- The picture was checked as text and by widget placement in a simulated terminal. I have not seen it in a real one.
