2026-11-14.

## Done

- **`crates/drosophila-core/src/sim/body.rs`** (new): the `Body` interface, `Ground` and `Flat`, and `ReducedBody` with its `Shape` (numbers), `Parts` (engineered parts, each with an off switch) and `State`.
- **`crates/drosophila-core/src/sim/creature.rs`** (new): `Creature`, a fly and a body ticked together. Sensor channels can be switched off for the brain; `leg_contact` is off by default.
- **Tests**: `crates/drosophila-core/tests/body.rs` (6, the plan's physical checks) and one in `tests/sim.rs` (a creature on the small graph feeds, jumps, flies and lands).
- **[[plan|plan.md]]**: what stages 1 and 2 built. **[[Q021 body constants|Q021]]** opened: the body's constants are the reference projects' quotations and were not read at their sources.
- `uv run check` passes all eight steps.

## Decisions

- **The body is generic in `Creature`**, behind the `Body` interface, so a body with joints can take its place (plan rule 12).
- **Hover carries a tilted body.** The hover part asks for the amplitude that holds the body up at its present tilt; otherwise a fly that pitches forward to travel sinks.
- **A jump goes towards the side the fly is turning to.** The turn command is the only direction the brain gives; in the model a loom on one side turns the fly away from it ([[findings|findings.md]], entry [[findings#7. A loom stops the walk and turns the fly away|7]]).
- **A flight ends after 2 s unless the brain lands sooner.** The model's flight motor activity never stops by itself ([[findings|findings.md]], entry [[findings#13. The flight motor loop after a loom|13]]), so without this a fly that has jumped never comes down. It is a declared part with an off switch.
- **Air drag was chosen**, at 8 per second, so that cruise speed falls in the quoted range of free flight. It has no source.

## Not done

- No world: the eye, smell, taste and touch are stage 3.
- Not bound in Python yet.
- No benchmark of the body's cost per fly-second.
- The body uses the platform's sine and cosine, so two machines may differ in the last bit; the plan asks for software versions if replays are to match across machines.

## Note, 2026-11-14, later the same day

Three of the decisions above were reversed after the user's review: the hover, the flight limit and the steered jump are engineered behaviour, as is the walking urge reported by the body. All four are now off by default ([[2026-11-14 no engineered behaviour|2026-11-14-no-engineered-behaviour.md]]; [[deviations|deviations.md]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]). The body's stand-ins are the gait, the flight stabiliser and the energy account.

