---
kind: worklog
date: 2026-12-01
---
Implemented opt-in per-neuron leak reversal potential offsets (`v_leak`, relative to `v_rest`), verified them against Brian2, and tested [[Borst 2025]]'s optic-lobe resting architecture (`E_leak = −20 mV` on `L1`–`L3` vs `−50 mV` elsewhere, shared rectified release threshold at `−50 mV`) on MaleCNS.

## Done

1. **Design and experiment written before kernel code:** added section [[shunting and cell kinetics#10. Per-neuron leak reversal potential|10]] to [[shunting and cell kinetics]] and created `crates/drosophila-core/experiments/lamina-leak-potential.json` (10 arms × 2.0 s on `turn.json`, photoreceptors only).
2. **Kernel and variant implementation:**
   - Added `v_leak: Vec<R>`, `Fly::set_v_leak`, `Fly::v_leak`, `wake_driven()` support, and optional trailing `VLEAK\x00\x01\x00` checkpoint round-trip (zero overhead and zero bytes when neutral) in `crates/drosophila-core/src/kernel/fly.rs`.
   - Wired `v_leak` into all additive, adapting, and conductance-based branches of `crates/drosophila-core/src/kernel/dense.rs` and `crates/drosophila-core/src/kernel/lazy.rs` (keeping `v_leak != 0` neurons awake in `Kernel::Lazy` even if a held current temporarily cancels `v_leak`).
   - Added `LeakRule` and `Variant::v_leak` (`{"where": Selector, "mv": f64}`) to `crates/drosophila-core/src/bench/variant.rs`.
3. **Brian2 verification and tests:**
   - Added `v_leak` support to `tools/golden/drosophila_golden/{cases.py, brian.py, __main__.py}` and generated `crates/drosophila-core/tests/golden/graded-v-leak.json` (5-neuron conductance-based lamina–medulla–T4–spiking chain with `v_leak = +30 mV` and `+12 mV`, 11 spikes). Matches Brian2 `method="exponential_euler"` spike-for-spike and within `< 1e-9 mV` at every step across Dense and Lazy (`f64` and `f32`; 24/24 golden files passing).
   - Added `v_leak_additive_conductance_reset_and_checkpoints` in `crates/drosophila-core/tests/kinetics.rs` verifying additive equilibrium, conductance equilibrium, exact `2.5×` inhibitory deflection gain, `reset()` preservation, `Dense == Lazy` after clearing cancelling current, and checkpoint neutrality/round-trip.
4. **MaleCNS experiment and diagnostics:**
   - Ran `lamina-leak-potential.json` (`0 of 6` expectations met) plus two targeted diagnostics (`diag-borst-operating-point` and `diag-widefield-voltages`), recorded in [[fidelity]], section [[fidelity#39. Per-neuron leak potential (Borst 2025) and wide-field optic-lobe fan-in on MaleCNS|39]] and [[findings#52. Borst 2025 lamina leak potential (+30 mV on L1–L3) drives Mi9 and Tm9 without spurious motor bursts, while unscaled wide-field optic-lobe inhibitors crush medulla and T4/T5 cells|finding 52]].
   - Uncovered the exact structural bottleneck: under uniform unit leak conductance, multi-columnar / pan-retinal optic-lobe inhibitors (`CT1` 77,156 exc contacts -> `+17.7 mV`; `Dm4`/`Dm12`/`Dm17`/`Dm6`/`Dm15`/`Pm2b`/`Pm2a` `+3.0` to `+11.2 mV`) dominate columnar cells (`122–130` exc contacts) and pin `Mi1`, `Tm1`, `T4`, and `T5` below `0 mV`.
   - Updated [[limitations]] (`B1`, `B3`), [[Q023 photoreceptor columns|Q023]], and [[Q032 where a graded cell rests|Q032]]. Left `vision.json` unchanged.
