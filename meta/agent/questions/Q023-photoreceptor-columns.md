---
id: Q023
title: Which photoreceptors belong to which ommatidium, and where does each ommatidium look?
status: open
opened: 2026-11-14
kind: both
raised-by: user
needs: a unit table that can carry a column
---

# Q023: Which photoreceptors belong to which ommatidium, and where does each ommatidium look?

The user asked on 2026-11-14 that the eye have two paths to the brain: measured features into the cells that carry them, and light into individual photoreceptors. The second needs to know, for every photoreceptor, which facet of the eye it sits behind, and which way that facet points.

## Why it matters

The aim is a fly whose vision starts where a fly's does. The feature path does the eye's work by hand (`deviations.md`, section 4). The photoreceptor path is expected to work poorly at first, since light at the photoreceptors gives nothing downstream in this model (`fidelity.md`, section 6), but it must not be foreclosed: it is where a better model of the eye would be tested.

## What is known

- The body's side exists: the simulated eye is a lattice of ommatidia, each with a direction, and reports the light each one receives (`crates/drosophila-core/src/sim/eye.rs`). The lattice is regular and hand-set, not a fly's.
- MaleCNS photoreceptors, from the annotation table (counted 2026-11-14): `R1-R6` 2,265 on the right and 1,112 on the left; `R7` and `R8` in their subtypes (pale, yellow, dorsal rim, unclear), about 700 of each on the right and 610 to 625 on the left. An eye has about 750 ommatidia with six outer photoreceptors each (from memory), so the outer ones are far from complete here.
- The annotation table gives a column (`assignedOlHex1`, `assignedOlHex2`; 1 to 36 by 1 to 39) for 23,720 neurons, 13,267 on the right and 10,453 on the left. No photoreceptor has one.
- A supplementary table of the MaleCNS release lists, for 892 right and 880 left columns, the column's L1, R7 and R8 neurons (`plan-research/R2-body-world.md`, section 3.1; seen by the research agent, not opened in this task).
- Nothing in the references gives the direction a column looks in. Reference projects each made a rule of their own (the same section).
- A unit, which is what a harness entry names, is one cell type on one side (`graph-file-format.md`, section 7). It cannot name one column.
- A harness entry can already pick neurons by any text column of the neuron table (`where`), as the leg entries do with the nerve a cell enters by. So the brain's side needs a column on the neuron table that names each photoreceptor's ommatidium, and not a change to units.

## Tried

- 2026-11-14: counted the annotation table as above.

## Next step

1. Read the MaleCNS optic lobe article and its eye map for the directions, and check whether a published map from medulla column to viewing direction exists.
2. Give the unit table a column: a unit is then a type on a side in a column, where the neuron has one. This changes the graph file format, the builder and the independent verifier.
3. Bring the supplementary column table in as a source, for R7 and R8. For the outer photoreceptors, decide between the strongest partner with a column (an inference) and leaving them out.
4. Add a channel with one element per ommatidium and harness entries from each to its photoreceptors. Then measure what the brain does with it, against the feature path.

## When answered, update

- `plan.md`, phase 5: stage 5 and the table of senses
- `deviations.md`, section 4
- `graph-file-format.md`, section 7, if units gain a column
- `crates/drosophila-core/src/sim/eye.rs`: the lattice, if a real one is found
- `references.md`
