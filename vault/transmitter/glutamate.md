---
kind: transmitter
---
A fast transmitter whose effect in the fly depends on the receptor of the cell that receives it (from memory; see below). The model gives it one sign.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 29,443 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 2,375.
- The types with most such neurons: `L1` (1,776), `Mi9` (1,775), `TmY5a` (1,364), `Dm3a` (1,204), `Dm3b` (1,137), `Mi2` (986), `Mi13` (910), `Dm3c` (787), `Tm5c` (750), `Dm8a` (572).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. What the project's notes say of it is not from a source read here:

- [[sign policy explained]] says it inhibits in most of the central brain, excites at the muscles, and that some central neurons carry excitatory glutamate receptors. [[limitations#^B5|limitation B5]] says the effect depends on the receptor and that it excites some targets. Both from memory.
- **The user, 2026-11-17: glutamate appears to be excitatory in some brain regions and inhibitory in others.** Not checked at a source.
- Listed in the index (`source/index.md`) for this and not yet fetched, by their titles as listed there: Liu 2013, "Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system"; Li 2016, "Novel Functional Properties of Drosophila CNS Glutamate Receptors"; Molina-Obando 2019, "ON selectivity in the Drosophila visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition"; Sustar 2026, on glutamate receptors at neuromuscular junctions. A title is not a claim: each is to be read.
- Where it excites, where it inhibits, and what one sign costs the model is [[Q031 where glutamate excites|Q031]].

## In the project

- **Inhibitory for every target**, in both built-in policies: [policy.rs:203](../../crates/drosophila-core/src/data/policy.rs#L203) `glutamate: Effect::Inhibitory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- [[limitations#^B5|limitation B5]]; [[limitations#^A3|limitation A3]].
- The cell types with most glutamate neurons are columnar cells of the visual system (above). A reference project traced the failure of vision from the photoreceptors to this: [[L1]] is predicted glutamatergic, so under the sign rule it can only inhibit, and a silent cell cannot be inhibited further ([[reference review]]).
- One predicted glutamate cell agrees with a published inhibitory identity, DNb01: [[findings#18. What the literature check changed|finding 18]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
