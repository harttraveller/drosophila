2026-11-30. Independent audit of the repository (kernel, data pipeline, presets, harness, body/world/physics, experiment bench, Python package, Tauri backend, and vault) followed by a correctness bug-fix pass.

## Audit conclusion

- No evidence of covert tampering, parameter falsification, or rigged tests.
- Verified live before edits: Brian2 golden files (`uv run generate-golden --check`, 17/17 same), MuJoCo golden files (`uv run body-golden --check`, 2/2 same), `body-model` / `body-figure` (`--check`, same), MaleCNS graph file (`uv run verify-graph`, 26/26 checks pass), Shiu et al. (2024) constants against `.local/reference/Drosophila_brain_model/model.py`, `uv run vault check` (0 problems), Rust tests, 426 Python tests, and Tauri backend tests.
- One explicit safety-filter stop occurred in git history (`0ee58ff`, [[2026-11-16 the literature campaign begun]]), which was recorded and redone in a separate session.

## Fixed

### Kernel
- `crates/drosophila-core/src/kernel/controls.rs`: bounded retry and restart loop in `Graph::rewired` to prevent an unbounded infinite loop on dense/trapped shuffles while keeping first-attempt draw order unchanged; used `saturating_abs()` in `weights_shuffled` and `signs_shuffled`.
- `crates/drosophila-core/src/kernel/fly.rs`: cleared `frozen_until = 0` in `Fly::set_graded(..., true)` so `Dense` and `Lazy` match when a refractory neuron is marked graded; widened `contacts - before` to `i64` in `Fly::set_weight`; checked narrowed `R::from_f64` finiteness in `set_current`, `set_gain`, and `set_sender_current`; released neutral `Graded` storage after unmarking or clearing senders; bounds-checked `Fly::sent` against `neuron_count()`.

### Experiment bench and lamina
- `crates/drosophila-core/src/bench/variant.rs`: clamped scaled edges symmetrically to `±i16::MAX` (forbidding `i16::MIN`); applied `gain` before `silence` in `Variant::apply` so `silence` is not undone by overlapping `gain` rules.
- `crates/drosophila-core/src/sim/lamina.rs`: suppressed stand-in sender currents under `Condition::BlankInput` and `Condition::NoInput`.
- `crates/drosophila-core/src/bench/experiment.rs`: switched `judge()` from fixed `2 * SE` to two-sided 95% Student's $t$ critical values with paired seed differences for two-arm comparisons, changed `Relation::Same` with `by > 0` to a true equivalence test (`|diff| + noise <= by`), guarded `Higher`/`Lower`/`Above`/`Below` against floating-point dust (`1e-12`), summed overlapping `Variant::hold` and `Step::hold` inputs so step termination restores remaining holds, refused invalid windows, and padded action traces to full `trace_ticks`.
- `crates/drosophila-core/src/bench/screen.rs`: normalized `Screen::from_json` and `Screen::from_file` so `latest` and empty variant names are checked consistently with `Experiment::from_json`.

### Body, world, simulation and scenarios
- `crates/drosophila-core/src/sim/body.rs`: fixed `angular_velocity.x` sign (`-state.roll_rate`, matching body-frame right-hand rule), fixed `gravity_direction` Euler formula to match `eye::rotation` (`[sin(p), cos(p)sin(r), -cos(p)cos(r)]`), projected airborne `state.felt` through full 3D `eye::rotation`, and charged airborne energy from actual wing `lift` instead of hardcoded `1.0`.
- `crates/drosophila-core/src/sim/jointed.rs`: fixed `roll` extraction to `atan2(-left_up, up_z)` so pitched and inverted poses are preserved, and updated `state.felt` from root velocity delta minus gravity in body frame.
- `crates/drosophila-core/src/sim/world.rs`: added bottom `z` check for cylinder collisions in `pressing` and `hold`.
- `crates/drosophila-core/src/sim/creature.rs` and `simulation.rs`: applied experimenter `Simulation::set_input` overrides after `body.sense` so body-owned channels are not silently overwritten, and precomputed `neighbours` once per tick instead of rebuilding in $O(N^2)$.
- `crates/drosophila-core/src/sim/scenario.rs` and `harness/channels.rs`: updated `Scenario::mirrored` to mirror `inputs` and `clock` channel labels and signed lateral values.

### Python package and bindings
- `python/drosophila/brain.py` and `shiu.py`: moved `self._apply()` and `self._sensors()` inside the multi-tick loop of `KernelBrain.advance(ms)` so pulses expire on time; kept `input_weight` consistent in `KernelBrain.run_exp()`.
- `python/drosophila/fly.py`: saved and restored `SenseSlot`, `ActionSlot.value`, and `_Sink` state in `Fly.checkpoint()` / `Fly.restore()`.
- `python/src/sim.rs`: cleared `self.replay = None` on `Fly::reset` and `Fly::restore`.

### Validation tools and vault records
- `tools/validate/drosophila_validate/counts.py`: restricted `male_cells` counting to `BRAIN` superclasses (fixing up to 10× inflation on 26 brain types), fixed `PER_CELL` overall ratio to sum per-receiving-cell scaled female contacts (`0.616` instead of raw `0.575`), and merged colliding MaleCNS `(from, to)` pairs by contact-weighted ratios instead of taking the minimum scale. Historical experiments pinning digest `65dcc0946ca46d08` were left unchanged; `COUNTS = 0.609` used by `lineage` is unchanged (`0.609324`).
- `tools/validate/drosophila_validate/lineage.py` and `crates/drosophila-core/presets/lineage.json`: deduplicated the 30 unpredicted neurons present in both `itoleeHl` and `trumanHl` (539 unique neurons, not 569), emitted explicit `sign: 0` rules for clear monoamine lineages so the 1 conflicting neuron (`DNg66`, `LB0` GABA / `00B` octopamine) stays neutral, and corrected the preset's `about` wording for ALLNs.
- Propagated the 569 → 539 correction to [[D002 the lineage preset]], [[saturation]], [[findings]], and as a dated note in [[fidelity]], section 30; updated [[bench]] for Student's $t$ / equivalence judging.

### Tauri backend
- `tauri/backend/src/session.rs`: made `Request::Record(true)` idempotent, cleared `self.eras` on `Request::Record(false)`, deduplicated same-tick snapshots in `keep()`, and used `binary_search_by_key` in `snapshot_at()`.

## Left for later (tracked in [[backlog]])
- Python preset drift (`python/drosophila/preset.py` still lacks `lineage` and graded/sender bindings).
- Persistent worker pool for multi-fly worlds (`simulation.rs`).
- Cancellable progress-reporting screens and queue-thread shutdown in `tauri/backend/src/lib.rs`.
- Full time-series comparison and `JointedBody` dynamic golden checks against MuJoCo (`tests/physics.rs`).
- Separating internal diagnostic checks from biological expectations in `flybench` and marking `held_out` experiments.
