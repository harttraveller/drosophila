2026-11-14. The user put the release off (plan phase 7) and chose phase 8 next, in this order: the tooling (physics, leg model, the unmodified brain's baseline), then a review of the literature, then the changes to the brain. Both bodies stay. The physics was to be chosen by building candidates and measuring.

## Done

- `scripts/spike-articulated/`: one test fly (`spec.json`, `PROTOCOL.md`) built on three engines, each writing `results/<engine>.json`.
  - `own/`: a solver of our own in plain Rust, written in this session.
  - `rapier/` and `mujoco/`: each built and run by a sub-agent from the same two files, told to work only in its folder.
- [[body physics|meta/agent/docs/body-physics.md]]: the results, what each choice means, a recommendation, and what was not measured.
- [[plan|plan.md]] (phase 7 put off; phase 8's order and its step 1), [[benchmarks|benchmarks.md]].

## Checked

- Ours: run by me; the ground's stiffness scanned to find where it stops being stable.
- Rapier: its result file read, and one setting rerun (13.59 mm/s at 0.5 ms, as reported).
- MuJoCo: its result file read, and its quick mode rerun (13.51, 13.24, 13.49, 13.44 mm/s, as reported).
- The three agree on [[walking speed]] within 10% and on standing height within 0.03 mm, which is the check that matters most: three codes written apart from one description.

## A mistake of mine

I told both sub-agents that the gait would give about 9 mm/s with no slip. That is the stroke times the frequency and leaves out that a tripod is always down: the figure is 15.0 mm/s for the middle legs and 11.5 for the others. Both sub-agents found it on their own. The protocol file does not carry the figure.

## Not done

- The choice of engine: it is the user's.
- Steps 2 and 3 of phase 8.
- No binding of MuJoCo to Rust was built. No other machine was used.

## Note of 2026-11-15: Rapier in double precision

The user asked for Rapier's double-precision build to be measured, since the page said it had not been. Done: `rapier3d-f64` behind a feature of the same crate (`--no-default-features --features f64`), the whole protocol, and the single-precision run again on the quiet machine for a fair pair. Double precision is 5 to 6% slower and walks the same; it comes fully to rest; it does not help at 1 ms. [[body physics|body-physics.md]] has it as a fourth column, and [[benchmarks|benchmarks.md]] a row. Our own solver was timed again as well (3.9 to 4.0 microseconds a step). "Single precision" is about digits; neither build is a 32-bit program.
