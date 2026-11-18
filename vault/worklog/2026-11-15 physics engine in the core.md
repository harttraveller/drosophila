2026-11-15. The user decided on an engine of our own for the articulated body (plan phase 8), and said what they want of it later: things of the world that fall and collide under physics at a fly's scale, and places that resemble somewhere (a table top, a kitchen, something natural), most of all once the photoreceptors carry sight.

## Done

- **Records**: the decision, the engine's scope and those later wishes in [[plan|plan.md]] (phases 8 and 12) and [[backlog|backlog.md]]; memory.
- **`crates/drosophila-core/src/physics`**: `exact.rs` (sine and cosine from exact operations), `spatial.rs`, `mechanism.rs` (a body as data; the six-legged test bodies), `engine.rs` (the step). Ported from the spike, with the ground and the joints' stops taken at the end of the step, a quaternion for the root, and no allocation in a step.
- **`tests/physics.rs`**: nine tests, against physics and against MuJoCo.
- **`tools/bodyref`** (`uv run body-golden`): the cases the core's test writes, run in MuJoCo from Python; golden files in `tests/golden/body/`.
- **`examples/bench_body.rs`**, and its figures in [[benchmarks|benchmarks.md]].
- **`serde_json` with `float_roundtrip`** in the core, so that a number read from a file is the number written, to the last bit. Every existing test still passes with it.
- Docs: [[body physics|body-physics.md]] section [[body physics#7. MuJoCo on a fly with tarsal segments as light as a real one's|7]], [[body engine review|body-engine-review.md]], [[plan|plan.md]], [[backlog|backlog.md]], `AGENTS.md`.

## Found

- **MuJoCo is not a firm reference on a leg with real masses.** For the fly with tarsal segments of 0.00005 mg its answer runs from 6.4 to 13.2 mm/s with its own settings ([[body physics|body-physics.md]], section [[body physics#7. MuJoCo on a fly with tarsal segments as light as a real one's|7]]). Ours gives 12.0 and holds to 0.2% across steps. The golden file for that case uses MuJoCo's `discrete` integrator and is allowed 15%.
- The conservation test first failed because the test body's joints have ranges, and freely swinging joints hit their stops, whose dampers take energy out. The test now removes the ranges.
- `serde_json` does not read a float back exactly without `float_roundtrip`: the mechanism's round trip was off by a unit in the last place.

## A slip

I ran `uv sync` without the `test` extra while adding the tool, which took pytest out of the environment. Put back with `uv sync --extra test`. It also removed packages the root `pyproject.toml` no longer names (the commented-out docs extra).

## Not done

[[backlog|backlog.md]], "The physics engine: what is left". The body that uses the engine (the leg at the grain of the motor pools) is the next step.
