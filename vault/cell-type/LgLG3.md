---
kind: cell-type
---
Taste cells of the leg bristles that end in the nerve cord. A member of [[leg sugar cells]].

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons of this type: 162.
- `superclass`: vnc_sensory (162).
- `class`: gustatory (162).
- `subclass`: leg bristle (162).
- `rootSide`: R (84), L (78).
- `entryNerve`: ProLN (59), MetaLN (54), MesoLN (49).
- `mancType`: SNch09 (69), SNch07 (62), SNch05 (12), SNch06 (9), SNch07,SNch09 (7), SNch08 (2), none (1).
- Transmitter predicted for the type (`celltype_predicted_nt`): [[acetylcholine]] (162).
- Transmitter predicted neuron by neuron (`predicted_nt`): [[acetylcholine]] (143), unclear (19).
- Transmitter the table settles on (`consensus_nt`): [[acetylcholine]] (162).

## What the sources say

*2026-11-14, as recorded in [[Q022 leg taste cells|Q022]]; the article has no note in `source/` yet and no claims.* Proposed to taste sugar, with likely sugar receptors, especially Gr5a (Tastekin et al. 2026, text read; [[references]]). The proposal is the authors', from matching the type to labelled receptor lines.

## In the project

- The literature harness gives sugar on a leg to that leg's cells of this type, chosen by the type's name alone: [literature.py:130](../../tools/validate/drosophila_validate/literature.py#L130) `("sugar", ["LgLG3", "LgLG4", "LgAG2"], leg_sugar),`
- In the model it drives Dandelion at 265 Hz and nothing reaches the motor neurons: [[fidelity#18. Sugar on the legs|fidelity, section 18]]; [[Q026 leg sugar goes nowhere|Q026]].
- The experiment that holds it: [sugar-on-the-legs.json:16](../../crates/drosophila-core/experiments/sugar-on-the-legs.json#L16) `LgLG3`

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
