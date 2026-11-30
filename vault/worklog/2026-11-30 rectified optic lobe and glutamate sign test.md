2026-11-30. Resolved the dark spiking flood of [[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]] ([[Q032 where a graded cell rests|Q032]], Next Step 4) and ran the first test of [[Q031 where glutamate excites|Q031]]'s optic-lobe excitatory glutamate calls on live ON/OFF visual pathways.

## What was done

1. **Diagnosed the dark spiking flood on MaleCNS (`lineage` signs):**
   - Exact steady-state dark DC pull onto all 71,199 non-optic-lobe spiking neurons showed that 6,059 spiking neurons (5,836 of 9,201 `visual_projection` neurons, max +4,783 mV) exceed threshold when all 95,501 optic-lobe cells release tonically at `release_rest = 20 mV` (`200 Hz` spiking equivalent). The drive comes from deeper medulla/lobula outputs (`T4a`–`T4d`, `T5a`–`T5d`, `T2`/`T2a`, `T3`, `Tm3`, `Tm4`, `Tm5Y`), not photoreceptors or lamina cells.
   - Uniformly reducing `release_rest` to 5 mV still leaves 3,366 spiking neurons > +7 mV (3,260 VPNs, max +1,196 mV). Restricting tonic release to photoreceptors, `L1`–`L3`, and `Mi9` (13,200 cells, per [[Yang 2016#^c37]], [[Clark 2011#^c13]], [[Groschner 2022#^c08]], [[Fendl 2020#^c29]]) and half-wave rectifying deeper medulla/lobula outputs (per [[Yang 2016#^c39]], [[Yang 2016#^c44]], [[Yang 2016#^c48]], [[Currier 2023#^c65]], [[Borst 2025#^c09]]) cuts spiking neurons > +7 mV in darkness from 6,059 to 27 (20 VPNs, max +14.1 mV, zero `HSN`/`H2`/`VS`/`LPLC2`/`LC4`/`LC10a`).
2. **Designed and wrote the experiment before code:**
   - [[rectified graded release]] (`vault/design/rectified graded release.md`).
   - `crates/drosophila-core/experiments/rectified-optic-lobe.json` (15 paired variants testing all-tonic baseline, Hypothesis B `release_rest = 5 mV`, Hypothesis A1 `PR+L1-L3+Mi9` tonic, Hypothesis A2 `PR+lamina+Mi9` tonic, A1 + blowfly H5 wide-field & single-column `18_19`, A1 + Q031 excitatory glutamate, and paired `L1 excitatory` control).
3. **Implemented half-wave rectified graded release (opt-in, off in every preset, zero extra memory):**
   - `crates/drosophila-core/src/kernel/{graded.rs, dense.rs, lazy.rs, fly.rs, mod.rs}`: `GradedKind` (`Spiking`/`Tonic`/`Rectified`, replacing `Vec<bool>` at 1 byte/neuron), `Release::of_rectified`, `Fly::set_graded_kind` / `graded_kind` / `is_rectified` / `rectified_neurons`, lazy sleep soundness via `of_kind`, and `GRADED\x00\x04` checkpoint marker while keeping `GRADED\x00\x01`–`\x03` bit-identical.
   - `crates/drosophila-core/src/bench/variant.rs`: `Variant::graded_rectified` applied before `Variant::graded` (so `graded` cleanly overrides `graded_rectified`).
4. **Verified against Brian2 and ran on MaleCNS:**
   - Added Brian2 golden case `graded-rectified-adapt` (`tools/golden/drosophila_golden/{cases.py, brian.py, __main__.py}`, `crates/drosophila-core/tests/{golden.rs, common/network.rs}`, `python/tests/test_kernel.py`); all 20/20 golden files pass `uv run generate-golden --check` and Dense `f64` matches Brian2 to `< 1e-9` mV at every step.
   - Added unit/integration tests in `tests/graded.rs` and `tests/bench.rs`; verified all 8 default `bench_kernel` hashes remain bit-identical ([[benchmarks]]).
   - Ran `target/release/flybench run --traces crates/drosophila-core/experiments/rectified-optic-lobe.json` on MaleCNS (477.3 s, 14 of 15 expectations met).

## Key results

- **Dark spiking flood resolved:** dark `visual_projection` firing fell **123.6×** (`54.6` to `0.442 Hz`), `cb_intrinsic` **81.2×** (`9.18` to `0.113 Hz`), and whole-brain firing **81.6×** (`930,480` to `11,400 spikes/s`), whereas uniformly lowering `release_rest` to 5 mV left VPNs at `6.66 Hz` (`HSN` 235 Hz, `LPLC2` 95 Hz; `175,120 spikes/s`).
- **ON/OFF pathways & controls intact:** all six recorded types (`L1`, `L2`, `Mi1`, `Tm3`, `Tm1`, `Tm2`) and downstream `L3`, `L5`, `Mi4`, `Mi9`, `Tm9`, `T4`, `T5` move in the fly's direction; single-column H5 enhancement holds (`Mi1 of 18_19` +10.25 vs +1.32 mV wide-field); paired `L1 excitatory` control inverts `Mi1`/`Tm3`/`L5` and abolishes `T4` ON depolarisation.
- **VPN response latency (1 unmet expectation):** `visual_projection` rose `+0.049 Hz` inside `[0.62, 0.72] s` (below +0.5 Hz) and peaked `+0.51 Hz` later at `0.80–0.84 s` (`LC4` +18.3 Hz in A1, +31.3 Hz in Q031, +84.1 Hz in A2).
- **Q031 optic-lobe excitatory glutamate on live pathways:** reversing glutamate onto `L1`, `Dm9`, `Tm9`, `T1`, `R1-R6`, `R7*`, `R8*`, and `Tm5c` quiets the dark brain a further 26% (`8,400 spikes/s`, `0.337 Hz` VPNs), strengthens `Tm9`/`T5` ON hyperpolarisation (peaks −2.38 and −3.31 mV), enlarges `Tm5c` OFF rebound 2.9× (+3.13 mV), and leaves `L1`/`Mi1`/`Tm3` intact.

## Vault updated

- [[rectified graded release]]
- [[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]
- [[findings]], entry [[findings#48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate|48]]
- [[deviations]], section [[deviations#13. Half-wave rectified graded release|13]]
- [[limitations]], entries [[limitations#^B2|B2]], [[limitations#^B5|B5]], [[limitations#^E3|E3]]
- [[benchmarks]]
- [[Q032 where a graded cell rests|Q032]], [[Q031 where glutamate excites|Q031]], [[Q023 photoreceptor columns|Q023]]
