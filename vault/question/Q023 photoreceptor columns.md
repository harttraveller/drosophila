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

- 2026-11-24: 36 sources read for the eye ([[2026-11-24 the eye read into the vault and a neuron that does not spike]]); what they say together is in [[retinotopic map]], [[ommatidial optics]], [[photoreceptor types]] and [[photoreceptor response]]. For step 1: columns match lenses one for one except at the edge, and a map from column to viewing direction exists for another fly, made by fitting one fly's eye to another's medulla ([[Zhao 2025#^c27]]); it has not been taken into the simulated eye. For step 2: counted, and more than half of the L1 and L2 cells have no outer photoreceptor in the dataset ([[fidelity]], section [[fidelity#31. What MaleCNS holds of the eye's first cells|31]]), so giving each `R1-R6` neuron a column cannot complete the eye; a stand-in for the missing ones is the way. For step 3: built as a neuron that does not spike, in no preset ([[graded neurons]]); the first run moves the lamina as the fly's and leaves the cells out of their working range ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]; [[Q032 where a graded cell rests|Q032]]).
- 2026-11-24, later: steps 2 and 4. The dataset's annotation table gives a column to the neurons of fifteen cell types, which the project had not read; with them each outer photoreceptor is given the column most of its contacts go to (3,343 of 3,377), and a stand-in for the missing ones was designed, built and run ([[outer photoreceptors]]; [[2026-11-24 a stand-in for the outer photoreceptors the dataset lacks|worklog]]; [[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]). It does what it is declared to do, and with it every L1 and L2 is out of its range in the dark ([[findings#46. With every column given its photoreceptors, every L1 and L2 sits below where its release stops, and the only ones that were in range were the ones light could not reach|finding 46]]).
- 2026-11-30: step 3 / [[Q032 where a graded cell rests|Q032]]. Adaptive graded release (H2) and the blowfly cartridge extracellular potential stand-in (H5) were designed, verified against Brian2, and run column-by-column (`18_19`) and wide-field ([[adaptive graded release]]; [[fidelity]], section [[fidelity#34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)|34]]; [[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]]). Light now reaches `Mi1`, `Tm3`, `Tm1`, `Tm2`, `Mi4`, `Mi9`, `Tm9`, `T4` and `T5` with the fly's ON/OFF polarities, though restoring tonic dark release across all 95,501 optic-lobe cells floods spiking visual projection neurons in darkness.
- 2026-11-30, later: dark spiking flood resolved via half-wave rectified graded release for medulla and lobula cells (`graded_rectified`, keeping `ol_sensory`, `L1`–`L3`, and `Mi9` tonic; [[rectified graded release]]; [[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]; [[findings#48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate|finding 48]]). Dark `visual_projection` firing drops 124× (54.6 to 0.442 Hz, whole brain 11,400 spikes/s) while keeping all ON/OFF visual pathways intact, unblocking steps 1, 5 and 6 (real eye geometry from [[Zhao 2025]] and graded photoreceptor phototransduction).

## Next step

1. Literature: a published map from medulla column, or from ommatidium, to viewing direction, and which end of the horizontal axis is the front. If the front is the other end, change one sign in `Eyes::new`.
2. **Done 2026-11-24.** Each `R1-R6` neuron is given the column most of its contacts onto L1, L2, L3 and T1 go to (`optic_column`; an inference). A third of them are in the volume.
3. A photoreceptor that is not a spiking neuron: graded, and releasing its transmitter at rest, so that light can release its targets from inhibition. Built 2026-11-24 as something a run switches on ([[graded neurons]]); what is left of it is [[Q032 where a graded cell rests|Q032]].
4. A stand-in for the outer photoreceptors the dataset lacks: the light at the point a column looks at, put on that column's lamina cells as six outer photoreceptors would put it, with the contacts the cartridges that have them show. Declared, switchable, the same for every fly. **Built 2026-11-24** ([[outer photoreceptors]]); in no preset.
5. What the eye puts on a photoreceptor: its response to light and its adaptation ([[photoreceptor response]], [[sensory adaptation]]). Not designed.
6. The simulated eye's light on the outer photoreceptors and the senders: the harness's `ommatidium` entries reach R7 and R8 only, as firing rates. Not designed; it waits for step 5.

## When answered, update

- [[plan]], phase 5: stage 5 and the table of senses
- [[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]
- [[graph file format]], section [[graph file format#10. What is added in memory when a file is opened|10]]
- `crates/drosophila-core/annotations/` and `tools/validate/drosophila_validate/columns.py`, if the outer photoreceptors are added
- the `ommatidium` entries in `tools/validate/drosophila_validate/literature.py`
- `crates/drosophila-core/src/sim/eye.rs`: the lattice, if a real one is found
- [[references]]
