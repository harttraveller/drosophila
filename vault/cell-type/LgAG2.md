---
kind: cell-type
---
Taste cells of the leg bristles that ascend to the brain. A member of [[leg sugar cells]].

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons of this type: 11.
- `superclass`: sensory_ascending (11).
- `class`: gustatory (11).
- `subclass`: leg bristle (11).
- `rootSide`: R (6), L (5).
- `entryNerve`: MesoLN (4), ProLN (4), MetaLN (3).
- `mancType`: SAch01 (11).
- Transmitter predicted for the type (`celltype_predicted_nt`): [[acetylcholine]] (11).
- Transmitter predicted neuron by neuron (`predicted_nt`): [[acetylcholine]] (11).
- Transmitter the table settles on (`consensus_nt`): [[acetylcholine]] (11).

## What the sources say

*2026-11-14, as recorded in [[Q022 leg taste cells|Q022]]; the article has no note in `source/` yet and no claims.* Proposed to taste sugar (Tastekin et al. 2026, text read; [[references]]).

## In the project

- Driven by sugar on its leg in the literature harness: [literature.py:130](../../tools/validate/drosophila_validate/literature.py#L130) `("sugar", ["LgLG3", "LgLG4", "LgAG2"], leg_sugar),`
- In the model it drives [[DNg103]] at 92 Hz: [[fidelity#18. Sugar on the legs|fidelity, section 18]]; [[Q026 leg sugar goes nowhere|Q026]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
