---
id: Q023
title: Which photoreceptors belong to which ommatidium, and where does each ommatidium look?
status: open
opened: 2026-11-14
kind: both
raised-by: user
---
The user asked on 2026-11-14 that the eye have two paths to the brain: measured features into the cells that carry them, and light into individual photoreceptors. The second needs to know, for every photoreceptor, which facet of the eye it sits behind, and which way that facet points.

## Why it matters

The aim is a fly whose vision starts where a fly's does. The feature path does the eye's work by hand ([[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]). The photoreceptor path is expected to work poorly at first, since light at the photoreceptors gives nothing downstream in this model ([[fidelity]], section [[fidelity#6. Sign choices|6]]), but it must not be foreclosed: it is where a better model of the eye would be tested.

## What is known

- **Built 2026-11-14** (plan phase 5, stage 5; [[fidelity]], section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]): the simulated eye has the ommatidia of the MaleCNS animal; each R7 and R8 neuron is tied to its ommatidium through `eye_column` ([[graph file format]], section [[graph file format#10. What is added in memory when a file is opened|10]]); the channel `ommatidium` carries the light on each; the literature harness puts it on the photoreceptors. What follows is what is still not known.
- **Which ommatidium each inner photoreceptor sits behind: known**, from the dataset authors' table of optic column assignments (Berg et al. 2025, supplementary data): 892 right and 880 left columns, with an R7 in 691 and 608 of them and an R8 in 704 and 625.
- **The outer photoreceptors are not in that table.** MaleCNS has `R1-R6` neurons, 2,265 on the right and 1,112 on the left, with no column. An eye has about 750 ommatidia with six outer photoreceptors each (from memory), so they are far from complete, and they are the ones that carry motion vision (from memory).
- **Where each ommatidium looks: not known.** The dataset gives two hex coordinates for each column and says the middle of the eye is at 18, 19, that the sum of the coordinates runs along the eye's vertical and that the other axis is "somewhat parallel to the perceived horizon" (the notes on coordinate systems in the authors' code repository). The dorsal rim columns are where both coordinates are large, so up is known. Which end of the other axis is the front is not, and neither is the angle between neighbours or how the lattice bends over the eye. The simulated eye takes 5 degrees, a middle 70 degrees to the side, and one end as the front.
- **In the model the light goes no further than the photoreceptors**, with [[histamine]] inhibitory or excitatory ([[fidelity]], sections [[fidelity#6. Sign choices|6]] and [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]).
- A harness entry picks neurons by any text column of the neuron table, so no change to units or to the graph file was needed.

## Tried

- 2026-11-14: counted the annotation table.
- 2026-11-14: built the path and ran `crates/drosophila-core/experiments/seeing-by-photoreceptors.json`.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[4 sight|docs/literature-sources/4-sight.md]], "Notes for the reviewer"): step 1 looks answerable. [[Zhao 2025]] mapped the viewing direction of every facet by micro-CT and matched ommatidia one to one to medulla columns in the female brain, with data and code deposited (whether as a table per ommatidium was not confirmed); [[Nern 2025]] says the male optic lobe's hex coordinates correspond one for one to lenses and that the eye's equator was found; [[Hoeller 2026]] analyses visual pathways in the male connectome itself. Step 2 probably cannot be done from this dataset: [[Nern 2025]] says the lamina is not all in the volume and R1-R6 are undercounted, and no dataset with R1-R6 assigned to cartridges was found. For step 3, [[Lappalainen 2024]] is a working graded model from photoreceptors to T4/T5 with code and weights.

## Next step

1. Literature: a published map from medulla column, or from ommatidium, to viewing direction, and which end of the horizontal axis is the front. If the front is the other end, change one sign in `Eyes::new`.
2. The outer photoreceptors: whether each `R1-R6` neuron can be given a column from its strongest partner that has one (an inference), and whether enough of them are in the volume for that to be worth doing.
3. A photoreceptor that is not a spiking neuron: graded, and releasing its transmitter at rest, so that light can release its targets from inhibition. This is a change to the model (plan phase 10; [[Q016 resting state|Q016]] on the resting state).

## When answered, update

- [[plan]], phase 5: stage 5 and the table of senses
- [[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]
- [[graph file format]], section [[graph file format#10. What is added in memory when a file is opened|10]]
- `crates/drosophila-core/annotations/` and `tools/validate/drosophila_validate/columns.py`, if the outer photoreceptors are added
- the `ommatidium` entries in `tools/validate/drosophila_validate/literature.py`
- `crates/drosophila-core/src/sim/eye.rs`: the lattice, if a real one is found
- [[references]]
