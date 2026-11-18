---
kind: population
members:
  - "[[LgLG3]]"
  - "[[LgLG4]]"
  - "[[LgAG2]]"
---
The taste cells of the legs that are proposed to taste sugar: [[LgLG3]] and [[LgLG4]], which end in the nerve cord, and [[LgAG2]], which ascends to the brain.

## What the sources say

*2026-11-14, as recorded in [[Q022 leg taste cells|Q022]]; the article has no note in `source/` yet and no claims.* The three types are the proposal of Tastekin et al. 2026 (text read; [[references]]), made by matching each connectome type to labelled receptor lines. The connectome's own table marks no cell as a sugar cell.

## In the project

- The literature harness drives the three together when a leg stands on sugar: [literature.py:130](../../tools/validate/drosophila_validate/literature.py#L130) `("sugar", ["LgLG3", "LgLG4", "LgAG2"], leg_sugar),`
- Connecting them did not make the model's fly stop or feed: [[Q026 leg sugar goes nowhere|Q026]]; [[fidelity#18. Sugar on the legs|fidelity, section 18]].
- [sugar-on-the-legs.json:16](../../crates/drosophila-core/experiments/sugar-on-the-legs.json#L16) [[LgLG3]] and [numb-legs-on-sugar.json:14](../../crates/drosophila-core/experiments/numb-legs-on-sugar.json#L14) [[LgLG3]] are the experiments on it.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

No claim yet.
