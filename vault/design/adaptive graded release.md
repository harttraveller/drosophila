How a graded neuron's release forgets a steady voltage (**hypothesis H2** of [[Q032 where a graded cell rests|Q032]]), and how the blowfly lamina cartridge's extracellular field potential (**hypothesis H5**, [[Weckstrom 2010]]) is tested beside it. Designed on 2026-11-30 before any code for either was written; both are opt-in and off in every preset, leaving the published model and fixed-release runs bit for bit what they are today.

## Contents

1. The problem to test
2. Hypothesis H2: per-cell adaptive release
3. Exact equations and the lazy kernel
4. Hypothesis H5: blowfly cartridge extracellular field potential
5. Timed light in experiments
6. Algebraic predictions made before running
7. How it is checked
8. The experiment, written before the code
9. What it gave

## 1. The problem to test

With the fixed rule of release (`release_rest = 20 mV`, `release_span = 40 mV`, `release_rate = 10 Hz/mV`, [[graded neurons]]) and every lamina column given its six outer photoreceptors ([[outer photoreceptors]]), every L1 cell sits 37 to 39 mV below rest in the dark and every L2 sits 65 to 68 mV below rest ([[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]; [[findings#46. With every column given its photoreceptors, every L1 and L2 sits below where its release stops, and the only ones that were in range were the ones light could not reach|finding 46]]). Both sit far below the release floor at −20 mV, so they release nothing in the dark and cannot withdraw release when light hyperpolarises them.

Two mechanisms from the sources read in [[Q032 where a graded cell rests|Q032]] bear directly on this:

- **H2 (release adapts to steady voltage).** In *Drosophila* lamina cells, mean voltage moves less than 5 mV between dark and light ([[Zheng 2006#^c32]]), responses are transient ([[Zheng 2006#^c05]]), and the photoreceptor-to-LMC relation is not a fixed curve — its gain and operating point re-set over seconds ([[Zheng 2009#^c13]], [[Zheng 2009#^c15]], [[Zheng 2009#^c18]]: 1.4 s in bright light, 3.7 s in middle, 5.4 s in dim), requiring both full histamine-receptor sensitivity and L2 feedback ([[Nikolaev 2009#^c10]], [[Nikolaev 2009#^c23]]). In blowfly (*Calliphora*), LMC mean potential returns to its dark level in bright light ([[Juusola 1995a#^c12]]). Faster high-pass filtering is also reported in blowfly (50 to 100 ms, [[Clark 2011#^c44]]) and in *Drosophila* Mi1 (30 ms, [[Matulis 2020#^c38]]).
- **H5 (cartridge extracellular field potential, blowfly).** In *Calliphora* (not *Drosophila*), the extracellular space of a lamina cartridge depolarises slowly with light (first-order time constant 30 ms for dim steps, [[Weckstrom 2010#^c24]]) over a wide receptive field (about 45° vertically and more than 45° horizontally, [[Weckstrom 2010#^c32]]). Because the presynaptic terminal releases according to its transmembrane potential `V_axon - V_FP` ([[Weckstrom 2010#^c01]]), subtracting the field potential cuts a >20 mV wide-field light step back to ~1.5 mV across the terminal once the space has followed ([[Weckstrom 2010#^c34]], [[Weckstrom 2010#^c35]]). Whether *Drosophila*'s cartridge has such a potential is not known to the project ([[limitations#^B13|B13]]).

## 2. Hypothesis H2: per-cell adaptive release

One constant is added to `Release`: `release_adapt` (in milliseconds, default `0.0`). When `release_adapt == 0.0`, adaptation is off and nothing changes.

When `release_adapt > 0.0`, every graded neuron and every sender holds a slow adapted baseline voltage `a` (in millivolts above `v_rest`, starting at `0.0`) that tracks its membrane voltage `u`:

```text
da/dt = (u - a) / tau_adapt
```

Its release is worked out from its voltage relative to `a`, by the same staircase rule:

```text
release = clamp( floor( (u - a + release_rest) / release_step + 1/2 ), 0, ceiling )
```

- **One parameter, no cell-type tuning.** Every graded cell shares the same `tau_adapt`, and no resting offset or gain is fitted per cell type.
- **Steady-state working point.** At any steady voltage `u`, `a` converges to `u`, so `u - a -> 0` and the cell returns to releasing `release.of(0.0)` regardless of how far steady synaptic inputs shifted `u`.
- **What is not modelled.** This moves the operating point (a first-order linear high-pass filter on release) without changing the slope `release_rate` with light level (where the fly also reduces gain in bright light: [[Juusola 1995a#^c45]], [[Juusola 1995a#^c46]], [[Zheng 2009#^c14]]), and without reversal-potential ceilings/floors on voltage.

## 3. Exact equations and the lazy kernel

Over any interval `t` during which a neuron's graded pull `level` (`L`) and held current `I` are constant, define the equilibrium `E = L + I` and shifted variables `u~ = u - E`, `g~ = g - L`, `a~ = a - E`. The three equations are homogeneous and lower-triangular:

```text
du~/dt = (g~ - u~) / tau_m
dg~/dt = -g~ / tau_s
da~/dt = (u~ - a~) / tau_a
```

Their exact closed-form solution over time `t` is:

```text
g~(t) = g~_0 b(t)
u~(t) = u~_0 a_m(t) + g~_0 c(t)
a~(t) = a~_0 p(t)   + u~_0 d(t) + g~_0 e(t)
```

where `a_m(t) = exp(-t / tau_m)`, `b(t) = exp(-t / tau_s)`, `c(t) = (a_m - b) * tau_s / (tau_m - tau_s)`, `p(t) = exp(-t / tau_a)`, and using the kernel `K(tau_x, tau_a; t) = (t / tau_a) * exp(-t / tau_a) * (exp(t * (1/tau_a - 1/tau_x)) - 1) / (t * (1/tau_a - 1/tau_x))` (evaluated via Taylor series when `|z| < 1e-5`, so even `tau_a == tau_m` or `tau_a == tau_s` is exact):

```text
d(t) = K(tau_m, tau_a; t)
e(t) = (tau_s / (tau_m - tau_s)) * (K(tau_m, tau_a; t) - K(tau_s, tau_a; t))
```

A sender (`L = 0, g = 0, E = I`) uses the exact same update on `(u, a)`, keeping a fly with senders bit-identical to a fly whose graph holds those senders as graded neurons.

**Lazy kernel sleep proof.** For a sleeping graded neuron (`I = 0`), `u(t)` stays inside `[min(u_0, g_0, L), max(u_0, g_0, L)]` for all `t >= 0`, and `da/dt = (u - a)/tau_a` implies `a(t)` stays inside `[lo, hi]` where `lo = min(u_0, g_0, L, a_0)` and `hi = max(u_0, g_0, L, a_0)`. Hence `|u(t) - a(t)| <= hi - lo` for every `t >= 0`. Because `Release::of` is non-decreasing, if `release.of(-(hi - lo)) == sent` and `release.of(hi - lo) == sent`, then `release.of(u(t) - a(t)) == sent` for all `t >= 0` and the neuron may provably sleep. When woken, `(u, g, a)` are carried forward over the gap in closed form using precomputed `short` (0..1024) and binary-exponentiated `long` tables, matching the published `(u, g)` catch-up.

**Checkpoints.** When `release_adapt == 0.0` and no field pool is installed, the checkpoint format (`GRADED` / `GRADED_WITH_SENDERS`) and every byte written are unchanged. When either is active, a new marker (`GRADED\x00\x03`) stores `release_adapt`, per-neuron `adapt`, sender `adapt`, and any field pools.

## 4. Hypothesis H5: blowfly cartridge extracellular field potential

Implemented as an opt-in stand-in named `"cartridge potential"` (listed in [[deviations]]; off in every preset), with every constant explicitly labelled as taken from the blowfly *Calliphora vicina* ([[Weckstrom 2010]]):

- **Compartments:** one extracellular potential `f_c` (in mV, starting at `0.0` in the dark) per lamina cartridge `c` on each side (`L` or `R`).
- **Cartridge outer-photoreceptor voltage `v_c`:** weighted average of the cartridge's outer photoreceptors (`R1-R6`) and, when the `"outer photoreceptors"` stand-in is installed, its missing-photoreceptor sender (weighted by `6 - outer` so a column with 0 dataset photoreceptors and a stand-in contributes the same weight as a column with 6 dataset photoreceptors).
- **Spatial pool (blowfly):** all cartridges `c'` on the same eye within hexagonal distance `max(|dh1|, |dh2|, |dh1 - dh2|) <= 4` of `c` (a diameter of 9 columns, about 45° at *Drosophila*'s ~5° interommatidial spacing, [[Fenk 2022#^c19]], [[Currier 2023#^c02]]; matching the ~45° vertical and >45° horizontal receptive field of the blowfly FP, [[Weckstrom 2010#^c32]]). `u_bar_c` is the mean of `v_{c'}` over that neighbourhood.
- **Time constant (blowfly):** `tau_FP = 30.0 ms` ([[Weckstrom 2010#^c24]], blowfly dim-step first-order time constant). At each step `dt`:

```text
f_c' = f_c * exp(-dt / tau_FP) + u_bar_c * (1 - exp(-dt / tau_FP))
```

- **Effect on release:** each outer photoreceptor (`R1-R6`) and stand-in sender in cartridge `c` releases according to `release.of(u - f_c)` ([[Weckstrom 2010#^c01]]). R7 and R8 bypass the lamina cartridge and are not included in the cartridge field pool. When combined with `release_adapt > 0`, photoreceptors in a cartridge field pool use `f_c` as their baseline (no double subtraction) while all other graded neurons adapt via `release_adapt`.
- **Lazy kernel:** the ~3,343 `R1-R6` neurons belonging to field pools are kept awake so Dense and Lazy compute identical `f_c` and identical releases at every step.

## 5. Timed light in experiments

To test adaptive mechanisms, the eye must first settle in the dark before light steps on, and light offset can then be observed in the same run. `Light` gains two optional fields, `from: Option<f64>` and `until: Option<f64>` (seconds from the start of the run, both `None` by default). Existing experiments with untimed `light` behave identically. In a `brain` protocol, `Bench::brain` switches each `Light` entry on at `from.unwrap_or(0.0)` and off at `until`, summing active currents on photoreceptors and stand-in senders together with any `Step::hold` currents. Timed light in a `world` protocol is refused rather than silently ignored.

## 6. Algebraic predictions made before running

Working out the steady states before running (the check missed in [[graded neurons]], section 10):

1. **H2 (`release_adapt > 0`) restores every cell's dark working point.** Even though L1 still settles at ~−39 mV and L2 at ~−68 mV in the dark, `a` follows `u` to those same voltages, so `u - a -> 0` and every L1, L2, L3 and medulla cell releases at `release_rest` (20 mV) in the dark. Settling L2 from 0 to −68 mV within 0.5 mV takes about `5 * tau_adapt`: ~0.5 s at `tau_adapt = 100 ms`, ~0.25 s at `50 ms`, and ~1.25 s at `250 ms` (so `250 ms` will still be partly settling at `t = 0.6 s`, whereas `50 ms` and `100 ms` will be settled). When light steps on at `0.6 s`, photoreceptors rise above `a`, L1/L2 hyperpolarise below `a` and withdraw release, so **Mi1 and Tm3 should rise** and **Tm1 and Tm2 should fall** in the onset window `[0.62, 0.72]`, and then decay back toward their dark level during sustained light (`0.72–1.10 s`), with opposite-sign rebounds after light offset (`1.10 s`).
2. **H5 alone (`cartridge potential`, `release_adapt = 0`) does NOT lift L1/L2 out of their dark floor.** In the dark `u = 0` and `f_c = 0`, so photoreceptors still release `release_rest = 20 mV`, holding L1 at ~−39 mV and L2 at ~−68 mV (below −20 mV). Under wide-field light, `f_c` follows with `tau_FP = 30 ms`, making L1/L2 hyperpolarise transiently and return to their dark level in steady light, while under single-column light (`18_19`), only 1 of ~61 columns in the 45° pool is lit (`f_c ≈ 0.33 mV`), so `L1 of 18_19` should hyperpolarise much more deeply than under wide-field light. Because L1/L2 remain below −20 mV in the dark, Mi1 and Tm1 should still fail to respond via disinhibition under H5 alone.
3. **H5 + H2 combined** uses the blowfly cartridge FP on outer photoreceptors (spatial + 30 ms temporal high-pass) together with H2 on downstream cells (restoring dark working points), so single-column light on `18_19` should drive `Mi1 of 18_19` up and `Tm1 of 18_19` down more strongly and durably than wide-field light.

## 7. How it is checked

- **Against Brian2:** two new golden cases (`graded-adapt-chain`, `graded-adapt-events`) where Brian2 integrates `da/dt = (v - v_0 - a) / tau_adapt : volt` natively with `method="exact"` alongside `dv/dt` and `dg/dt`, checking the dense `f64` kernel to `< 1e-9` mV at every step. Existing 17 golden files remain byte-for-byte unchanged.
- **Dense against Lazy:** exact agreement (`< 1e-6` mV) on adaptive graded networks, sender equivalence (`tests/senders.rs`), and cartridge field pools.
- **Checkpoints and zero-regression:** round-trip equality for adaptive and field-pool flies; bit-identical checkpoints and `bench_kernel` hashes when `release_adapt == 0` and no field pool is installed.

## 8. The experiment, written before the code

`crates/drosophila-core/experiments/adaptive-graded-release.json`. Brain alone under `lineage`, every optic lobe cell graded, `"outer photoreceptors"` stand-in in every arm, 1.5 s total, `tick_ms = 20.0`, 2 seeds (deterministic). Light is `+20 mV` from `0.6 s` to `1.1 s` (experimenter's input, labelled as such); summary measures are taken over the onset window `[0.62, 0.72]`, and `--traces` records all 75 ticks (`0.00–1.50 s`) to inspect dark settling, onset peak, steady-light adaptation, and OFF rebound.

| Arm | What it tests |
|---|---|
| `dark, fixed release` / `light, fixed release` | Baseline from section 33 in the onset window (`release_adapt = 0`) |
| `dark, adapt 100 ms` / `light, adapt 100 ms` | Main H2 test (`tau_adapt = 100 ms`, [[Clark 2011#^c44]]) |
| `light, adapt 100 ms, L1 excitatory` | Mechanism control: flipping L1's sign must invert Mi1 and Tm3 |
| `light, adapt 100 ms, no release at rest` | Mechanism control: `release_rest = 0` prevents withdrawal even with adaptation |
| `dark, adapt 50 ms` / `light, adapt 50 ms` | Faster H2 (`tau_adapt = 50 ms`) |
| `dark, adapt 250 ms` / `light, adapt 250 ms` | Slower H2 (`tau_adapt = 250 ms`) |
| `dark/light/single column 18_19, blowfly cartridge potential` | Pure H5 ([[Weckstrom 2010]], blowfly): wide-field vs single-column spatial pooling, no downstream adaptation |
| `dark/light/single column 18_19, blowfly cartridge potential + adapt 100 ms` | H5 at the photoreceptor terminal + H2 downstream |

Expectations are written from *Drosophila* recordings ([[Yang 2016#^c21]], [[Pang 2024#^c01]], [[Behnia 2014#^c01]], [[Behnia 2014#^c05]]) and from the spatial-pooling prediction of [[Weckstrom 2010#^c32]]; unmet expectations are recorded as findings and never patched.

## 9. What it gave

2026-11-30. The code: `release_adapt` and exact closed-form adaptation in [graded.rs:105](../../crates/drosophila-core/src/kernel/graded.rs#L105) `pub struct Release {` and [graded.rs:392](../../crates/drosophila-core/src/kernel/graded.rs#L392) `pub struct FieldCompartment {`; the blowfly cartridge stand-in (`"cartridge potential"`) in [lamina.rs:339](../../crates/drosophila-core/src/sim/lamina.rs#L339) `pub fn install_cartridge_potential<R: Real>(`; timed `Light` (`from`, `until`) in [lamina.rs:80](../../crates/drosophila-core/src/sim/lamina.rs#L80) `pub struct Light {` and [experiment.rs:939](../../crates/drosophila-core/src/bench/experiment.rs#L939) `pub(super) fn brain(`.

- **Checked against Brian2 and between kernels.** Two new Brian2 golden files (`graded-adapt-chain`, `graded-adapt-events`, with Brian2 integrating `da/dt = (v - v_0 - a) / tau_adapt` via `method="exact"`) match the dense `f64` kernel spike for spike and to `< 1e-9` mV at every step, and Lazy agrees spike for spike (`crates/drosophila-core/tests/golden.rs`; all 19/19 golden files pass `uv run generate-golden --check`). Adaptive senders match equivalent graph neurons bit for bit (`crates/drosophila-core/tests/senders.rs`), Dense and Lazy agree on random adaptive networks and extracellular field pools (`crates/drosophila-core/tests/graded.rs`), and all eight default `bench_kernel` hashes are bit-identical ([[benchmarks]]).
- **The run** ([[fidelity]], section [[fidelity#34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)|34]]; [[findings#47. Adaptive graded release moves every ON and OFF visual cell in the fly's direction, at the cost of driving the dark brain to nearly a million spikes a second|finding 47]]):
  - **H2 (`release_adapt = 50, 100, 250 ms`)** lifts every lamina and medulla cell back into its release range in the dark, and moves **all six recorded cell types** (`L1`, `L2` down; `Mi1`, `Tm3` up; `Tm1`, `Tm2` down) **and all five downstream ON/OFF cell types read** (`Mi4`, `T4` up; `Mi9`, `Tm9`, `T5` down) in the fly's direction at light onset, with opposite-sign rebounds at light offset.
  - **H5 alone (`"cartridge potential"`, blowfly)** produces transient wide-field lamina responses (`L1` −12.4 mV at 60 ms, back to −1.2 mV late) and ~3× deeper sustained single-column responses (`L1 of 18_19` −36.9 mV), confirming spatial pooling, while leaving L1/L2 below their dark floor so medulla responses stay absent.
  - **H5 + H2 combined** enhances single-column medulla contrast (`Mi1 of 18_19` +13.8 mV vs +5.3 mV wide-field; `Tm1 of 18_19` −24.7 mV).
  - **New problem uncovered:** restoring tonic release (`release_rest = 20 mV`, equivalent to 200 Hz spiking) across all 95,501 optic-lobe cells drives spiking `visual_projection` neurons to 55 Hz in total darkness (vs 3.3 Hz under fixed release) and the whole brain to 930,000 spikes/s (vs 102,000). Both mechanisms remain opt-in and off in every preset.
- **Changed from the design:** nothing.
- **Still left out:** reversal-potential voltage bounds (H4 of [[Q032 where a graded cell rests|Q032]]), gain reduction with light level, Python bindings, and recordings of field pools or adaptive baselines.
