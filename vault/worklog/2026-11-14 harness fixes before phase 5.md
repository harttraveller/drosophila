2026-11-14. Agreed with the user as blockers for the world of phase 5, where both would have shown as behaviour.

## Done

- **The turn decoder no longer rebounds after a hard turn** (`crates/drosophila-core/src/harness/decoder.rs`). Its baseline, which removes a standing bias between the sides, now holds still while the turn command is at full scale. Test: `a_hard_turn_leaves_no_rebound`. A turn inside full scale is still absorbed over 8 s.
- **`walk_halt` reads the Brake neurons** ([[AN19A018]]) in place of Bluebell (DNg60), following the full text of Sapkal et al. 2024 (`tools/validate/drosophila_validate/literature.py`; harness regenerated, id `13f17357e6b2fa09`).
- `uv run validate actions` re-run; what changed is at the end of [[fidelity|fidelity.md]], section 16.
- Propagated to [[findings|findings.md]] (entries 14 and 18), [[backlog|backlog.md]] (two bullets removed, one added for Foxglove), [[plan|plan.md]] (the action table), and tickets [[Q001 find foxglove|Q001]] and [[Q006 steering bias|Q006]].
- `uv run check` passes all eight steps.

## Found

- With sugar the Brake neurons are silent and the walk still stops; with grooming they read 0.32. That is the split between the article's two halting mechanisms.
- The Brake neurons fire a little whenever the fly walks, so `walk_halt` reads 0.09 during plain walking.

## Left

- That [[AN19A018]] is the article's Brake neurons is inferred ([[Q019 sapkal name correspondence|Q019]]).
- The plan also gained phase 12 (environments) and a table of senses still to be connected, in an earlier commit the same day.
