2026-12-01. Implemented opt-in per-neuron membrane time constants (`tau_membrane`, [[limitations#^B1|B1]]) and conductance-based shunting synapses (`e_exc`, `e_inh`, [[limitations#^B4|B4]], [[limitations#^B12|B12]]) in `drosophila-core`, verified both against Brian2, ran `emergent-direction-selectivity.json` on MaleCNS, and made the new `vision` photoreceptor-vision preset the default (`latest`) for the desktop app at the user's request.

## What was built

- **Design & experiment first:** wrote [[shunting and cell kinetics]] and `crates/drosophila-core/experiments/emergent-direction-selectivity.json` before writing kernel code.
- **Kernel (`crates/drosophila-core/src/kernel/kinetics.rs`, `fly.rs`, `dense.rs`, `lazy.rs`, `model.rs`, `graded.rs`, `wire.rs`):**
  - `MembraneKinetics<R>` (`Fly::set_tau_membrane`): compact `u16`-indexed table of exact `Decay` and `AdaptTables` per distinct `tau_m`, including the smooth confluent `tau_m == tau_synapse` Taylor limit.
  - `Conductance<R>` (`Fly::set_conductance` / `clear_conductance`): splits arriving spikes and graded pulls into non-negative `(g_e, g_i)` / `(pull_exc, pull_inh)` (handling overlays cleanly via `for_each_effective_edge`) and integrates membrane voltage via portable IEEE-754 exponential Euler (`exp_neg`), matching Brian2's `method="exponential_euler"`.
  - Both live behind `Option<Box<...>>` with hoisted fast paths in `dense.rs` and `lazy.rs`, plus optional trailing `KINETIC1` / `COND\x00\x00\x01\x00` checkpoint sections, leaving untouched flies bit-for-bit identical.
- **Bench & presets (`crates/drosophila-core/src/bench/variant.rs`, `presets/vision.json`):**
  - Added `tau_membrane` and `conductance` fields to `Variant`.
  - Created `crates/drosophila-core/presets/vision.json` extending `lineage` with `Zhao 2025` measured optics (`5.7°` blur), `"outer photoreceptors"`, `"phototransduction"`, graded/rectified optic lobes (`release_adapt = 100 ms`), slow flanking `tau_m = 100 ms`, `Groschner 2022` `T4`/`T5` shunting (`+44` / `−6 mV`), and `ommatidium: true` (geometry-measured visual features off). Pointed `Variant::LATEST_IS` to `"vision"` so the desktop app opens in photoreceptor-vision mode by default while keeping `lineage`, `settled`, and `shiu` intact and selectable.

## Results & verification

- **Brian2 golden tests:** added `graded-tau-membrane` (`method="exact"`) and `graded-conductance-shunting` (`method="exponential_euler"`). All 22/22 golden files match Brian2 spike-for-spike and within `< 1e-9 mV` across Dense/Lazy `f64`/`f32`; `uv run generate-golden --check` passes.
- **Benchmarks:** all 8 `bench_kernel` baseline hashes are bit-identical (`silent dense = 1.953 s`; [[benchmarks]]).
- **MaleCNS findings ([[fidelity]], section [[fidelity#37. Per-neuron membrane kinetics and conductance-based shunting on MaleCNS|37]]; [[findings#50. Conductance-based shunting bounds optic-lobe voltages and eliminates the ~12–15 Hz dark ripple, while emergent direction selectivity remains below 0.1 mV|finding 50]]):**
  - Whole-`ol_intrinsic` conductance shunting (`+44` / `−20 mV`) resolves [[Q032 where a graded cell rests|Q032]] H4: `L1`/`L2` sit at `−13.4` / `−13.6 mV`, `L2`'s `±4.43 mV` oscillation collapses `450×` to `±0.0098 mV`, and whole-brain spiking halves (`25.3k` to `11.9k spikes/s`), but at the additive-calibrated `release_rate` it compresses `L1`/`L2` contrast gain `~10×` and silences post-transient `HS`/`H2`.
  - `T4`/`T5`-only shunting + slow flanking `tau_m = 100 ms` preserves `L1`/`L2` contrast gain, bounds `T4`/`T5` inside `[−6, +44] mV`, cuts `H2`/`VS` noise `4–10×`, and nudges 3/4 `T4` groups PD>ND (`+0.014` to `+0.077 mV`, `H2_L` 2× PD>ND), but meets `0 of 5` quantitative expectations because global `release_adapt = 100 ms` offsets flanking phase lag.
  - Under `lineage` on `escape` and `feed`, `vision` drops whole-brain firing `39–56×` relative to geometry-measured visual injection (`715k` to `12.8k`, `718k` to `18.3k spikes/s`), eliminates spurious standing `act:land`, and keeps zero spurious leaps.
