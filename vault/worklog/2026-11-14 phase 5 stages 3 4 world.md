2026-11-14. Follows [[2026-11-14 no engineered behaviour|2026-11-14-no-engineered-behaviour.md]].

## Done

- **`crates/drosophila-core/src/sim/eye.rs`**: the compound eyes. 881 ommatidia an eye, one ray each. Reports the light on each ommatidium and the measured features.
- **`sim/world.rs`**: the arena, light, air and things; what each sense receives; holding bodies out of walls and things; feeding.
- **`sim/creature.rs`**: a `Mind` trait, so that something other than a brain can drive a body. `Clock` follows a schedule. `Creature` is now over a mind.
- **`sim/simulation.rs`**: a world with several creatures, tallies, held inputs, tethers.
- **`sim/scenario.rs`**: scenario files, mirrored runs, scores, world recordings and replay.
- **`sim/body.rs`**: `Anatomy` (where the eyes, antennae, feet and proboscis are) and `state_mut`, on the `Body` trait.
- **`crates/drosophila-core/scenarios/`**: `drink`, `feed`, `escape`, `turn`, `follow`.
- **`crates/drosophila-core/examples/scenarios.rs`**: the runner, with `--trace` and `--bench`.
- **Tests**: `tests/world.rs` (8), and unit tests in the eye, the world and the clock.
- **Results**: [[fidelity|fidelity.md]], section [[fidelity#17. Phase 5: the fly in a world|17]]; [[findings|findings.md]], entries [[findings#20. A walking fly does not stop for food|20]] to [[findings#25. A rewired brain leaps at random|25]]; [[benchmarks|benchmarks.md]].

## Decisions

- **The fly's own movement is left in what its eyes report.** The plan had expected to remove it. A fly sees it, and removing it would have hidden that walking speeds the fly up (finding 24).
- **The proboscis tastes only what it touches.** So a walking fly cannot feed until taste on the legs is connected, and it was not connected by guess. The gate's feeding claim is reported as not met.
- **Each primary score is one that something blind scores nothing on**: the proboscis out with food less without it; a leap when the ball comes and at no other time; turning the way the stripes go, with the mirror image on odd seeds. The amount drunk is reported beside it, where the clock beats the fly.
- **A tether is a stated preparation**, like the walking drive: fixed for open-loop turning and for the drop held to the proboscis, pivot for closed-loop turning.
- **Image motion is computed from geometry and a loom from an object's size and speed**, not from the light on the ommatidia ([[deviations|deviations.md]], section [[deviations#4. Visual input at motion and loom cells|4]]).
- **A `follow` scenario with the fly not held was replaced**: the fly walked to the wall, which muddied the turn. It gave a gain of 1.08; held on a pivot it gives 0.47.

## Not done

- Stage 5, the brain's side of the photoreceptor path ([[Q023 photoreceptor columns|Q023]]).
- Python bindings for the body and the world (deferred with the user).
- What [[backlog|backlog.md]] lists under "The world: what the first version leaves out".

## Questions

- Opened: [[Q025 pump rate|Q025]] (the pump at 5%).
- Added to: [[Q008 escape direction|Q008]], [[Q009 image motion response|Q009]], [[Q021 body constants|Q021]], [[Q022 leg taste cells|Q022]].

## Claims not checked at a source

- Every constant of the world and of the body's frame ([[Q021 body constants|Q021]]), and the eye's lattice ([[Q023 photoreceptor columns|Q023]]).
- "A fly follows a drum at less than its rate" and "a real fly does not jump at a turning drum" in [[findings|findings.md]], both marked from memory.
