# Phase 5, stage 1, first part: a fly in Rust

2026-11-14. Plan rule 17: everything the toolkit can do is in the Rust crate.

## Done

- **`crates/drosophila-core/src/sim/`** (new module): `Fly`, `Options`, `Checkpoint`, `Recording`, `SimError`.
  - `Fly::tick` takes every sensor value and returns every actuator value.
  - `warm_up`, `calibrate`, `veto`, `reset`, `checkpoint`, `restore`.
  - `record`, `finish_recording`, `replay`. A recording is JSON: the seed, what it was made on, inputs by tick (only where they change), calibrations and vetoes, and state hashes.
- **`Rig::resync`** (`harness/rig.rs`): a fly's spike counters are not in its checkpoint, so after a restore the rig's last-seen counts were stale. Found by the checkpoint test: the first tick after a restore read 760 Hz where 118 was right.
- **`python/src/sim.rs`**: `drosophila.rs.Fly`, `FlyCheckpoint`, `ReplayDiverged`; stubs in `rs.pyi`.
- Tests: `crates/drosophila-core/tests/sim.rs` (8), `python/tests/test_sim.py` (3). The small harness graph of the harness tests moved to `tests/common` so both use it.
- `uv run check` passes all eight steps (363 Python tests).

## Decisions

- **Two types are called `Fly`.** `kernel::Fly` is one fly's neurons; `sim::Fly` owns one with its rig. Renaming the kernel's would touch every kernel file and test; left as it is and said in the module's documentation.
- **A recording must start on a fresh fly**, and `record` refuses otherwise. The Python `Fly` only advised it.
- **What is done to the brain directly** (silencing, weights) is not recorded; a replay of such a run reports that it diverged, with the tick.
- **Sensor values are stored only where they change**, so a steady input costs one frame.

## Not done

- The Python `drosophila.fly.Fly` is not on `rs.Fly` yet. That is the second part of stage 1.
- The recording does not hash the decoders' state, only the brain's.
- No benchmark of the recording's cost per tick.
