How graded neurons that half-wave rectify at release (zero tonic output at rest, releasing only when depolarised above their baseline) are distinguished from the early visual cells and Mi9 that release tonically in darkness — testing why [[adaptive graded release]] flooded spiking visual projection neurons in total darkness ([[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]]; [[Q032 where a graded cell rests|Q032]], next step 4) and testing the optic-lobe excitatory glutamate calls of [[Q031 where glutamate excites|Q031]] on top of live ON and OFF pathways. Designed on 2026-11-30 before any code was written; opt-in and off in every preset, leaving the published model and earlier graded runs bit for bit unchanged.

## Contents

1. The problem to test
2. What the connectome arithmetic shows
3. What the read sources say
4. Kernel and experiment design
5. Algebraic predictions made before running
6. How it is checked
7. The experiment, written before the code
8. What it gave

## 1. The problem to test

Adaptive graded release (`release_adapt > 0`, [[adaptive graded release]]) lifted every lamina and medulla neuron out of its dark floor and moved all six recorded cell types (`L1`, `L2` down; `Mi1`, `Tm3` up; `Tm1`, `Tm2` down) and five downstream ON/OFF types (`Mi4`, `T4` up; `Mi9`, `Tm9`, `T5` down) in the fly's direction at light onset ([[fidelity]], section [[fidelity#34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)|34]]).

It also exposed a large failure: restoring `release_rest = 20 mV` across all 95,501 optic-lobe cells (`ol_intrinsic` and `ol_sensory`) drove spiking `visual_projection` neurons to **54.6 Hz** and the whole brain to **930,480 spikes/s** in total darkness ([[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]]).

## 2. What the connectome arithmetic shows

Under the `lineage` preset (`weight = 0.16748 mV`, `tau_synapse = 5 ms`), tonic release at `release_rest = 20 mV` and `release_rate = 10 Hz/mV` is equivalent to a continuous 200 Hz spike train from every graded cell, adding `+0.16748 mV` per excitatory contact. Just **41.8 net excitatory contacts** push any spiking neuron past threshold (`+7.0 mV`).

Evaluating the exact steady-state dark DC pull onto all 71,199 non-optic-lobe spiking neurons in MaleCNS (`malecns-v1.0.superclass-shiu-min1.graph`, `lineage` signs):

| Tonic subset | Tonic cells | `release_rest` / `rate` | Spiking neurons > +7 mV in dark | VPNs > +7 mV (of 9,201) | Max VPN dark pull |
|---|---:|---|---:|---:|---:|
| All optic lobe (`ol_intrinsic` + `ol_sensory`) | 95,501 | 20 mV / 10 Hz/mV | 6,059 | 5,836 | +4,783 mV |
| All optic lobe (uniformly lowered rest) | 95,501 | 5 mV / 10 Hz/mV | 3,366 | 3,260 | +1,196 mV |
| All optic lobe (uniformly lowered rest) | 95,501 | 2 mV / 10 Hz/mV | 1,381 | 1,317 | +478 mV |
| All optic lobe (uniformly lowered rate) | 95,501 | 20 mV / 2 Hz/mV | 2,860 | 2,761 | +957 mV |
| Photoreceptors + lamina (`L1`–`L5`, `C2`, `C3`, `Lai`) + `Mi9` | 20,367 | 20 mV / 10 Hz/mV | 89 | 80 | +150.9 mV |
| Photoreceptors + `L1`–`L3` + `Mi9` (minimal tonic set) | 13,200 | 20 mV / 10 Hz/mV | 27 | 20 | +14.1 mV |

The dark flood does **not** come from photoreceptors or lamina monopolar cells. It comes from deeper medulla and lobula projection inputs (`T4a`–`T4d`, `T5a`–`T5d`, `T2`/`T2a`, `T3`, `Tm3`, `Tm4`, `Tm5Y`) releasing continuously at 200 Hz in total darkness onto spiking visual projection neurons (`HSN` alone receives 8,251 contacts from `T5a` and 6,385 from `T4a`, totalling +2,451 mV in darkness; `LPLC2` receives hundreds of contacts from `Tm5Y`, `T4`, `T5`; `LC4` from `T2`, `TmY3`, `Tm4`, `Tm2`, `Tm3`). Uniformly lowering `release_rest` or `release_rate` leaves thousands of VPNs saturated in darkness while weakening early-eye hyperpolarisation withdrawal.

## 3. What the read sources say

The project's read sources draw a sharp biological line between early visual neurons that release tonically in both directions and deeper medulla/lobula interneurons whose output is half-wave rectified:

- **Tonic / bidirectional early cells and Mi9:**
  - **Photoreceptors** release histamine tonically in darkness ([[Juusola 1995a#^c54]], blowfly; [[Weckstrom 2010#^c41]], blowfly; [[Dau 2016#^c28]], *Drosophila*).
  - **Lamina monopolar cells (`L1`, `L2`, `L3`)** carry both light increments and decrements linearly in voltage and terminal calcium without half-wave rectification ([[Yang 2016#^c37]], [[Clark 2011#^c13]], [[Clark 2011#^c14]], [[Clark 2011#^c21]]), and hyperpolarisation reduces transmitter release onto their medulla targets ([[Pang 2024#^c24]], [[Davis 2020#^c59]]).
  - **`Mi9`** maintains continuous activity in darkness and inhibits `T4` through glutamate/GluClα until light falls on its receptive-field centre ([[Groschner 2022#^c08]], [[Fendl 2020#^c29]]).
- **Half-wave rectification at release in medulla and lobula cells:**
  - In **`Mi1`, `Tm3`, `Tm1` and `Tm2`**, membrane voltage follows both light and dark (with partial rectification: [[Behnia 2014#^c02]], [[Behnia 2014#^c03]], [[Behnia 2014#^c06]], [[Behnia 2014#^c07]], [[Behnia 2014#^c29]], [[Behnia 2014#^c30]], [[Behnia 2014#^c31]]), whereas presynaptic terminal calcium is strongly **half-wave rectified**: depolarisation produces large calcium increases and hyperpolarisation minimal decreases, making `Mi1`/`Tm3` calcium selective for light and `Tm1`/`Tm2` calcium selective for dark ([[Yang 2016#^c39]], [[Yang 2016#^c40]], [[Yang 2016#^c41]], [[Yang 2016#^c42]]). [[Yang 2016#^c44]] and [[Yang 2016#^c48]] place this rectification where voltage becomes calcium (thresholding by voltage-gated calcium channels) and conclude it accounts for ON/OFF selectivity in `T4` and `T5` ([[Yang 2016#^c46]]; review: [[Currier 2023#^c65]], [[Currier 2023#^c66]]).
  - Connectome-constrained optic-lobe models likewise rectify non-tonic output at rest so cells release nothing at rest (`max(0, v - v_rest)`: [[Borst 2025#^c09]], [[Lappalainen 2024#^c06]], [[Lappalainen 2024#^c28]], [[Ozdil 2026#^c04]]), with [[Borst 2025#^c10]] giving tonic resting drive only to `L1`–`L3`.
- **What is not settled by the sources:**
  - Whether lamina interneurons beyond `L1`–`L3` (`L4`, `L5`, `C2`, `C3`, `Lai`) release tonically or rectify at rest. Both the minimal tonic set (`ol_sensory` + `L1`–`L3` + `Mi9`) and the broader lamina tonic set (`ol_sensory` + `L1`–`L5`, `C2`, `C3`, `Lai` + `Mi9`) are tested as separate arms.
  - The exact voltage-to-calcium threshold offset of each cell type (no per-cell-type threshold is fitted; rectified release begins at `0 mV` above the cell's adapted baseline).
  - Which optic-lobe intrinsic cells actually spike (for example, `Lawf2` depolarises and spikes, [[Currier 2023#^c53]]).

## 4. Kernel and experiment design

No new model constant is introduced. A graded neuron can now be marked with one of two graded modes via `GradedKind` (`Spiking = 0`, `Tonic = 1`, `Rectified = 2`), replacing `Vec<bool>` in `Graded<R>` at the exact same 1 byte per neuron:

- **`Tonic`** (`Fly::set_graded(neuron, true)` or `Fly::set_graded_kind(neuron, GradedKind::Tonic)`): unchanged — releases `Release::of(u - baseline)`, centred on `release_rest` at rest.
- **`Rectified`** (`Fly::set_graded_kind(neuron, GradedKind::Rectified)`): releases `Release::of_rectified(u - baseline)`, using the same `step`, `span`, `rate`, `ceiling`, and `adapt`, with `rest = 0.0`:

```text
release_rectified(d) = clamp( floor( d / release_step + 1/2 ), 0, ceiling )
```

Because of the `+ 1/2` centring, a rectified neuron at exact rest (`u - baseline = 0`) sits in the middle of step `0` (`[-step/2, +step/2)`), so floating-point round-off cannot chatter between `0` and `1` and it releases `0` whenever `u <= baseline`.

- **Lazy kernel sleep proof.** `Release::of_rectified` is monotonically non-decreasing, so the exact same bound (`|u(t) - a(t)| <= hi - lo` with adaptation, and `u, g, level` without) guarantees that if `release.of_kind(kind, -span) == sent` and `release.of_kind(kind, span) == sent`, the neuron's release cannot change without new input and it may provably sleep.
- **Checkpoints.** Flies with no rectified neurons write the exact existing markers (`GRADED\x00\x01`, `GRADED\x00\x02`, or `GRADED\x00\x03`) bit for bit unchanged. When at least one neuron is `Rectified`, the checkpoint writes `GRADED\x00\x04`, which appends the ascending `u32` list of rectified neurons to the extended layout; `restore` accepts all four markers.
- **Variant schema.** `Variant` gains an optional `graded_rectified: Vec<Selector>` field (`skip_serializing_if = "Vec::is_empty"`). In `Variant::apply`, `graded_rectified` is applied first and `graded` is applied second, so `graded` overrides `graded_rectified` for neurons matched by both. An arm can therefore mark the whole optic lobe rectified and mark only the tonic subset (`ol_sensory`, `L1`–`L3`, `Mi9`) tonic without listing hundreds of cell types.

## 5. Algebraic predictions made before running

1. **Dark baseline quietness (Hypothesis A1 vs baseline & Hypothesis B).** Under `dark, minimal tonic (PR+L1-L3+Mi9)`, only 20 of 9,201 VPNs (and 0 of `HSN`, `HSE`, `HSS`, `H2`, `VS`, `LPLC2`, `LC4`, `LC10a`) receive > +7 mV DC pull in darkness, so dark VPN firing should collapse from ~55 Hz to near zero (< 2 Hz) and `cb_intrinsic` to < 1 Hz. Under `dark, all tonic rest 5 mV` (Hypothesis B), 3,260 VPNs remain above threshold, so dark VPN firing should remain high (tens of Hz).
2. **ON pathway propagation to spiking visual projection neurons.** At light onset (`0.6–1.1 s`), `L1`–`L3` hyperpolarise and withdraw tonic release, depolarising `Mi1`, `Tm3`, and `Mi4` above their adapted baseline `a`. Crossing `u - a > 0`, `Mi1` and `Tm3` emit rectified excitatory release onto `T4` (which is simultaneously disinhibited by `Mi9` hyperpolarising). `T4` depolarises above `a` and drives spiking ON-receiving visual projection neurons (`HSN`, `H2`, `LPLC2`, `LC4`, and `visual_projection` overall) cleanly above their quiet dark baseline! Meanwhile `Tm1`, `Tm2`, `Tm9` hyperpolarise below `a` and remain rectified at zero release during light onset (`T5` stays quiet during ON).
3. **OFF pathway rebound at light offset.** When light turns off at `1.1 s`, `L1`–`L3` rebound depolarising above `a`, driving `Tm1`, `Tm2`, and `Tm9` above `a` so they emit rectified excitatory release onto `T5`, driving OFF-receiving VPNs at light offset while `Mi1`/`Tm3` remain rectified at zero.
4. **Paired `L1 excitatory` control.** Comparing `light, minimal tonic, L1 excitatory` against its own paired dark baseline (`dark, minimal tonic, L1 excitatory`), flipping `L1` to excitatory must invert `Mi1` and `Tm3` (falling instead of rising at light onset) and abolish ON disinhibition of `T4`.
5. **Q031 optic-lobe excitatory glutamate (`Davis 2020`, `Karuppudurai 2014`).** Reversing glutamate from inhibitory to excitatory onto the cell types where `GluClα` is called off (`L1`, `Dm9`, `Tm9`, `T1`, `R1-R6`, `R7*`, `R8*`, plus `Tm5c`, [[glutamate receptor calls by cell type]]) is tested on live ON/OFF pathways; this is an open experimental test whose outcome (whether `Tm9`, `L1`, `Dm9`, `T5`, or `Tm5c` improve or change) will be recorded honestly.

## 6. How it is checked

- **Against Brian2:** a new golden case (`graded-rectified-adapt`) with a tonic adaptive sender feeding a rectified adaptive interneuron feeding a spiking neuron, checked to `< 1e-9` mV at every step (`uv run generate-golden --check`, 20/20 golden files).
- **Dense against Lazy:** exact agreement on mixed tonic + rectified adaptive networks, sleep/wake correctness, and `GRADED\x00\x04` checkpoint round-trip (`crates/drosophila-core/tests/graded.rs`).
- **Variant precedence & zero regression:** unit tests in `crates/drosophila-core/tests/bench.rs` for `graded_rectified` + `graded` override, plus bit-identical default `bench_kernel` hashes.

## 7. The experiment, written before the code

`crates/drosophila-core/experiments/rectified-optic-lobe.json`. Brain alone under `lineage`, `"outer photoreceptors"` stand-in in every arm, `1.5 s`, `tick_ms = 20.0`, 2 seeds. Light is `+20 mV` from `0.6 s` to `1.1 s` (experimenter's input); summary window is `[0.62, 0.72] s`, and `--traces` records all 75 ticks (`0.00–1.50 s`) including dark settling, ON onset, plateau, and OFF rebound (`1.10–1.50 s`).

| Arm pair (dark / light) | What it tests |
|---|---|
| `all tonic adapt 100 ms` | Finding 47 baseline: all 95,501 optic-lobe cells tonic (`release_rest = 20 mV`) |
| `all tonic rest 5 mV` | Hypothesis B control: lowering uniform `release_rest` to 5 mV across all optic-lobe cells |
| `minimal tonic (PR+L1-L3+Mi9)` | Hypothesis A1: `ol_sensory` + `L1`, `L2`, `L3`, `Mi9` tonic; all other `ol_intrinsic` rectified |
| `lamina tonic (PR+lamina+Mi9)` | Hypothesis A2: `ol_sensory` + `L1`–`L5`, `C2`, `C3`, `Lai`, `Mi9` tonic; deeper `ol_intrinsic` rectified |
| `minimal tonic + H5` (+ `single column 18_19`) | Hypothesis A1 combined with blowfly `"cartridge potential"` stand-in ([[Weckstrom 2010]]) |
| `minimal tonic + Q031 glutamate` | Hypothesis A1 plus [[Davis 2020]] / [[Karuppudurai 2014#^c13]] excitatory glutamate calls ([[Q031 where glutamate excites|Q031]]) |
| `minimal tonic, L1 excitatory` | Paired mechanism control: flipping `L1` to excitatory under Hypothesis A1 |

## 8. What it gave

2026-11-30. The code: `GradedKind` and `Release::of_rectified` in [graded.rs:78](../../crates/drosophila-core/src/kernel/graded.rs#L78) `pub enum GradedKind {` and [graded.rs:211](../../crates/drosophila-core/src/kernel/graded.rs#L211) `pub fn of_rectified(&self, u: f64) -> i32 {`; `Fly::set_graded_kind` and `GRADED\x00\x04` checkpoints in [fly.rs:840](../../crates/drosophila-core/src/kernel/fly.rs#L840) `pub fn set_graded_kind(&mut self, neuron: u32, kind: GradedKind) -> Result<(), KernelError> {`; `Variant::graded_rectified` (applied before `graded`) in [variant.rs:247](../../crates/drosophila-core/src/bench/variant.rs#L247) `pub graded_rectified: Vec<Selector>,`.

- **Checked against Brian2 and between kernels.** New Brian2 golden file `graded-rectified-adapt` matches the dense `f64` kernel spike for spike and to `< 1e-9` mV at every step, and Lazy agrees spike for spike (`crates/drosophila-core/tests/golden.rs`; all 20/20 golden files pass `uv run generate-golden --check`). Dense and Lazy agree on mixed tonic/rectified ON/OFF circuits and `GRADED\x00\x04` checkpoint round-trips (`crates/drosophila-core/tests/graded.rs`), and all eight default `bench_kernel` hashes remain bit-identical ([[benchmarks]]).
- **The run** ([[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]; [[findings#48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate|finding 48]]; 14 of 15 expectations met):
  - **Dark spiking flood resolved (~124× reduction in VPNs, ~82× whole brain):** `visual_projection` dark firing falls from 54.6 Hz (`all tonic adapt 100 ms`) to **0.442 Hz** (`minimal tonic (PR+L1-L3+Mi9)`) and **0.628 Hz** (`lamina tonic (PR+lamina+Mi9)`), whole-brain spikes/s from 930,480 to **11,400**, and `cb_intrinsic` from 9.18 to **0.113 Hz**, with `HSN`, `LPLC2`, `LC4`, and `LC10a` at 0.0 Hz in the dark onset window. Uniformly lowering `release_rest` to 5 mV (Hypothesis B) fails to fix the flood (`175,120 spikes/s`, `6.66 Hz` VPNs, `HSN` 235 Hz, `LPLC2` 95 Hz in darkness) while weakening medulla ON/OFF amplitudes by 2 to 3×.
  - **All ON/OFF pathways preserved and paired controls pass:** `L1` (−18.1 mV), `L2` (−13.3 mV), `L3` (−2.85 mV), `L5` (+1.73 mV), `Mi1` (+4.09 mV, peak +5.71), `Tm3` (+5.96 mV, peak +7.13), `Mi4` (+1.97 mV), `Mi9` (−1.08 mV), `T4` (+1.22 mV), `Tm1` (−5.29 mV, peak −8.54), `Tm2` (−2.06 mV), `Tm9` (−0.88 mV), and `T5` (−1.05 mV) all move in the fly's direction; single-column H5 contrast enhancement holds (`Mi1 of 18_19` +10.25 mV vs +1.32 wide-field; `Tm1 of 18_19` −19.15 vs −3.51); and the paired `L1 excitatory` control cleanly inverts `Mi1` (−6.20 mV), `Tm3` (−7.69 mV), `L5` (−9.23 mV), and abolishes `T4` depolarisation (−0.09 mV).
  - **One unmet expectation (`visual_projection` in `[0.62, 0.72] s`):** VPNs rose only `+0.049 Hz` (`0.442` to `0.491 Hz`) inside the 20–120 ms onset window (below the +0.5 Hz bar). In the full 75-tick traces, the multi-hop graded cascade reaches spiking VPNs at `0.80–0.88 s` (200–280 ms after onset), where `visual_projection` rises `+0.51 Hz` above dark and `LC4` jumps to `18.3 Hz` (A1), `31.3 Hz` (Q031), and `84.1 Hz` (A2).
  - **Q031 optic-lobe excitatory glutamate ([[Davis 2020]], [[Karuppudurai 2014#^c13]]):** reversing glutamate to excitatory onto `L1`, `Dm9`, `Tm9`, `T1`, `R1-R6`, `R7*`, `R8*`, and `Tm5c` on live ON/OFF pathways makes the dark brain **26% quieter** (`8,400` vs `11,400 spikes/s`; VPNs `0.337` vs `0.442 Hz`), strengthens ON hyperpolarisation in `Tm9` (peak −2.38 vs −1.50 mV) and `T5` (peak −3.31 vs −1.76 mV), enlarges `Tm5c` OFF rebound 2.9× (+3.13 vs +1.08 mV), and leaves `L1`/`Mi1`/`Tm3` intact.
  - **Residual dark oscillation:** a mild ~12–15 Hz dark ripple (±1.5 mV in `T4`/`T5`, brief bursts in `VS`/`H2`/`HSN`) remains from the ~20 tonic-driven VPNs and feedback loops; both `graded_rectified` and `release_adapt` remain opt-in and off in every preset.
- **Changed from the design:** nothing.
