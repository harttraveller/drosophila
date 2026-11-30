---
kind: worklog
date: 2026-11-30
about:
  - "[[Q023 photoreceptor columns]]"
  - "[[eye geometry and phototransduction]]"
  - "[[retinotopic map]]"
  - "[[ommatidial optics]]"
  - "[[photoreceptor response]]"
---
Connected real measured ommatidial optics ([[Zhao 2025]]) and graded photoreceptor phototransduction (`Dau 2016`, `Juusola 2001`, `Behnia 2014`) to the live graded/rectified MaleCNS optic lobe (`Q023` steps 1, 5 and 6), wrote the design and experiment first, ran the striped-drum optomotor experiment on MaleCNS, and recorded the results.

## What was done

1. **Connectome orientation verification & `Zhao 2025` eye map (`uv run validate eye-map`):**
   - Verified directly on MaleCNS `T4a`–`T4d` `Mi9 -> Mi4` synaptic centroids (`malecns-v1.0.superclass-shiu-min1.graph`) that `+(hex1 + hex2)` points dorsal and `+(hex1 - hex2)` points anterior on both eyes (confirming `Eyes::new`'s front sign and the first optic chiasm reflection relative to `Zhao 2025`'s lens coordinates).
   - Built `tools/validate/drosophila_validate/eye_map.py` (reading `eyemap.RData` and `hexnb_ind_dist.RData` strictly as binary RDX2 data without running third-party R code) fitting a thin-plate spline (`0.221°` mean / `0.554°` p95 5-fold CV angular error) onto all 1,772 MaleCNS columns and generating `crates/drosophila-core/annotations/eye-directions-malecns-v1.0.csv`.
2. **Core optics & phototransduction stand-in (all opt-in, off in every preset):**
   - Added `EyeDirection` / `eye_directions("malecns-v1.0")` in `crates/drosophila-core/src/data/annotations.rs`.
   - Added `EyeGeometry` (`Uniform` default, `Measured`), `EyeOptics` (`geometry`, `acceptance_deg`), `Eyes::measured()`, `Eyes::from_optics`, and exact 7-ray degree-5 2D isotropic Gaussian quadrature for angular acceptance blur in `crates/drosophila-core/src/sim/eye.rs`, wired into `Scenario::optics` and `Simulation::with_eyes`.
   - Added `PHOTOTRANSDUCTION` (`"phototransduction"` stand-in: `V_max = 30 mV`, `L_half = 0.25`) in `crates/drosophila-core/src/sim/lamina.rs`, integrated into `sim::Fly` (`tick`, `reset`, `checkpoint`/`restore`, full `Condition` handling, zeroing spiking `ommatidium` harness slots) and `Variant::stand_ins`.
   - Fixed a panic in `Report::markdown()` (`crates/drosophila-core/src/bench/experiment.rs`) when arms in the same world experiment have different score-term sets (e.g., rotating vs stationary drum arms).
3. **MaleCNS experiment (`crates/drosophila-core/experiments/seeing-through-the-eye.json`):**
   - Ran 10 arms × 2 seeds × 2.0 s on MaleCNS (`target/release/flybench run --traces`): **3 of 9 expectations met** ([[fidelity]], section [[fidelity#36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum|36]]; [[findings#49. Real Zhao 2025 eye optics and graded phototransduction drive the optic lobe and lobula plate from a striped drum without runaway, but direction selectivity does not yet emerge from uniform-tau additive graded cells|finding 49]]).
   - World light reaches `R1-R6` (`+17.45 mV`), `L1`/`L2`, `T4`/`T5`, and spiking `HS`/`H2`/`VS` above static-drum firing without runaway (`24,857 spikes/s` vs `130,583` in spiking `intact`), and `5.7°` acceptance blur cleanly reduces high-frequency edge aliasing relative to 1-ray pinhole.
   - True direction selectivity and optomotor turning (`turn_gain = -0.021`) do not yet emerge cleanly, pinpointing the next biophysical requirements: cell-type-specific membrane/synaptic kinetics (`Mi1`/`Tm3` fast vs `Mi4`/`Mi9`/`L3`/`Tm9` slow) and conductance-based shunting inhibition at `T4`/`T5`.
4. **Vault & checks:**
   - Updated [[eye geometry and phototransduction]], [[fidelity]] (§36), [[findings]] (#49), [[deviations]] (§1, §14), [[limitations]] (`A6`, `A7`, `E3`), and [[Q023 photoreceptor columns|Q023]].
