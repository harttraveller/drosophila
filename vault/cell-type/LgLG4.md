---
kind: cell-type
---
Taste cells of the leg bristles that end in the nerve cord. A member of [[leg sugar cells]].

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons of this type: 43.
- `superclass`: vnc_sensory (43).
- `class`: gustatory (42), none (1).
- `subclass`: leg bristle (42), taste bristle (1).
- `rootSide`: L (23), R (20).
- `entryNerve`: ProLN (16), MetaLN (14), MesoLN (13).
- `mancType`: SNch11 (41), none (2).
- Transmitter predicted for the type (`celltype_predicted_nt`): [[acetylcholine]] (43).
- Transmitter predicted neuron by neuron (`predicted_nt`): [[acetylcholine]] (22), [[glutamate]] (15), unclear (6).
- Transmitter the table settles on (`consensus_nt`): [[acetylcholine]] (43).

## What the sources say

*2026-11-14, as recorded in [[Q022 leg taste cells|Q022]]; the article has no note in `source/` yet and no claims.* Proposed to taste sugar, matched to cells labelled by Gr64f and Ir56b, and the start of the path traced to [[MN9]] and [[MN11D]] (Tastekin et al. 2026, text read; [[references]]).

## In the project

- Driven by sugar on its leg in the literature harness, with [[LgLG3]] and [[LgAG2]]: [literature.py:130](../../tools/validate/drosophila_validate/literature.py#L130) `("sugar", ["LgLG3", "LgLG4", "LgAG2"], leg_sugar),`
- In the model it drives [[AN01B004]] at 49 Hz, [[AN05B106]] at 80 Hz and [[DNg103]] at 121 Hz, and [[MN9]] at 2 Hz: [[fidelity#18. Sugar on the legs|fidelity, section 18]]; [[Q026 leg sugar goes nowhere|Q026]].
- One of the 43 neurons has the subclass `taste bristle` and no class, so a count by class and subclass gives 42, the figure in [[Q022 leg taste cells|Q022]]. The harness selects by the type's name and drives all 43.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
