---
kind: worklog
date: 2026-12-01
---
Implemented opt-in per-neuron graded release adaptation (`Fly::set_release_adapt`, `Variant::release_adapt`), verified it against Brian2 (`graded-per-neuron-adapt`), profiled and sped up graded optic-lobe stepping by `2.63×`, and ran MaleCNS experiments separating sustained low-pass flankers from transient high-pass lamina/medulla cells.

## What was done

1. **Per-neuron release adaptation (`crates/drosophila-core/src/kernel/` & `bench/`):**
   - Added `PerNeuronAdapt<R>` in `graded.rs` mapping each neuron to exact `(tau_membrane, tau_adapt)` `AdaptTables<R>` (`pair_slot == 0` = sustained / non-adapting, even when global `release_adapt > 0`, and `> 0` works even when global `release_adapt == 0`). Zero memory/runtime/checkpoint overhead when uniform; optional `ADAPT\x00\x01\x00` trailing checkpoint section when non-neutral.
   - Exposed `Fly::set_release_adapt(neuron, tau_ms)` and `Fly::release_adapt(neuron)` in `fly.rs`, wired `Variant::release_adapt: Vec<TauRule>` in `variant.rs`, and unified `dense.rs` and `lazy.rs` around `Graded::neuron_adapt_tables` and `Graded::step_neuron_adapt_any`.
   - Added Brian2 golden case `graded-per-neuron-adapt` (`tools/golden/drosophila_golden/{cases.py, brian.py, __main__.py}` -> `crates/drosophila-core/tests/golden/graded-per-neuron-adapt.json`, 23 spikes, `< 1e-9 mV` across Dense/Lazy `f64`/`f32`, 23/23 golden files passing) and integration test `per_neuron_release_adapt_sustained_vs_transient_and_checkpoints` in `crates/drosophila-core/tests/kinetics.rs`.
2. **Graded stepping optimisation (`58.1 s -> 22.1 s`, `2.63×` speedup on `vision`):**
   - Sampled release `flybench` and disassembled `step_lazy`, isolating branch mispredictions and repeated `Release::ceiling()` divisions/floors, `Overlay` `BTreeMap` lookups on graded edges, repeated `graded.level()` calls, and `Kernel::Lazy` sleep/wake overhead across ~98k continuously active graded neurons.
   - Cached `ceiling_f64` and exact power-of-2 reciprocal multiply (`0.25 -> * 4.0`), made `release_of_kind_parts` branchless (`fcsel`/`fmaxnm`/`fminnm`), added L1-resident bitsets on `Overlay` and `Conductance`, hoisted loop-invariant scalars in `dense.rs` and `lazy.rs`, added `--vision` to `examples/bench_kernel.rs` (`Dense 24.97 s` vs `Lazy 46.45 s` per sim-s, bit-identical hashes), and switched `Bench::fly` to `Kernel::Dense` for variants with graded neurons (leaving all spiking presets on `Kernel::Lazy`).
3. **MaleCNS experiments (`sustained-flankers-motion.json` + diagnostics):**
   - Wrote and ran `crates/drosophila-core/experiments/sustained-flankers-motion.json` (10 arms × 2.0 s, seed 0) plus two scratch follow-ups (`sustained-alive-mi4` and `graded-gain-shunt`).
   - Recorded all measurements and findings in [[shunting and cell kinetics]], [[fidelity]] (section [[fidelity#38. Per-neuron release adaptation, sustained flankers, and graded cascade gain|38]]), [[findings]] ([[findings#51. Lamina-only high-pass filtering silences spurious motor bursts while revealing how tonic L1 inhibition pins rectified Mi1 and Mi4 below threshold|finding 51]]), [[benchmarks]], [[Q023 photoreceptor columns|Q023]], and [[Q032 where a graded cell rests|Q032]].

## Verification

- `uv run generate-golden --check`: 23/23 `same`.
- `bench_kernel`: all 8 baseline hashes bit-identical to prior records.
- `uv run check rust python`, `uv run vault build && uv run vault check`, and `tauri` backend `fmt`/`clippy`/`test` all passed.
