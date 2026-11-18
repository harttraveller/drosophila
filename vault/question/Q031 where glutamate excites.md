---
id: Q031
title: Where in the fly does glutamate excite and where does it inhibit, and what does giving it one sign cost the model?
status: open
opened: 2026-11-17
kind: both
raised-by: user
---
The model makes every [[glutamate]] neuron inhibitory at every target. The user: in the fly [[glutamate]] appears to be excitatory in some brain regions and inhibitory in others. Which regions, or which receiving cells, is not written anywhere in the project with a source.

## Why it matters

- It is not a small set: the connectome's tables settle on [[glutamate]] for 29,443 neurons, and the cell types with most of them are columnar cells of the visual system ([[glutamate]], "In the connectome").
- A wrong sign is not noise. A cell that should excite and is made to inhibit removes a pathway and can make another look like the cause.
- It is already suspected of one failure: a reference project traced the failure of vision from the photoreceptors to [[L1]] being glutamatergic and so only able to inhibit ([[reference review]]).

## What is known

- Model: inhibitory for every target in both built-in sign policies ([policy.rs:203](../../crates/drosophila-core/src/data/policy.rs#L203) `glutamate: Effect::Inhibitory,`). A policy can override the sign for a whole cell type and cannot make it depend on the receiving cell.
- [[sign policy explained]]: it inhibits in most of the central brain, excites at the muscles, and some central neurons carry excitatory [[glutamate]] receptors. [[limitations#^B5|Limitation B5]]: the effect depends on the receptor. Both from memory.
- One predicted [[glutamate]] cell agrees with a published inhibitory identity, DNb01 ([[findings#18. What the literature check changed|finding 18]]).
- No source on [[glutamate]] has been read into the vault.

## Hypotheses

- **H1 (the user, 2026-11-17). [[glutamate|Glutamate]] is excitatory in some brain regions and inhibitory in others.** If the rule is by region, a sign policy by region would be nearer the fly than one sign.
- **H2 (agent). The rule is by receiving cell, not by region**: which [[glutamate]] receptors the cell carries. Then a region is at best a stand-in for it, and the connectome's tables alone cannot give the sign.

## Tried

- 2026-11-17: opened when the transmitters were given notes. Nothing read.

## Next step

- Read into the vault the sources the index already lists for this, all open access by the index: Liu 2013, Li 2016, Molina-Obando 2019, Sustar 2026 (`source/index.md`).
- From them: for which receiving cell types or regions is the sign of [[glutamate]] known, and by what evidence.
- Then test it as an arm of an experiment, not as a change to the default: a policy that overrides the sign for the cell types where excitation is established, against the published rule, on the experiments that pass through the visual system ([[bench]]).

## When answered, update

- [policy.rs:177](../../crates/drosophila-core/src/data/policy.rs#L177) `pub struct SignPolicy` and the two built-in policies
- [[sign policy explained]], "Are the signs for the other transmitters certain?"
- [[limitations#^B5|limitation B5]]
- [[glutamate]]
- [[deviations]], if a policy by receiving cell or region becomes a departure from the published model
