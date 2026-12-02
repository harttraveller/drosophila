How per-neuron membrane time constants (`tau_m`, [[limitations#^B1]]) and conductance-based shunting synapses (`e_exc`, `e_inh`, [[limitations#^B4]], [[limitations#^B12]]) are added as opt-in kernel extensions — testing whether real motion direction selectivity in `T4a`/`T4b`, `T5a`/`T5b`, `HS`, `H2` and optomotor turning emerge from the MaleCNS connectome when a tethered fly views a rotating striped drum through its photoreceptors alone ([[Q023 photoreceptor columns|Q023]], [[Q032 where a graded cell rests|Q032]]). Designed on 2026-11-30 before any code was written; both mechanisms are off unless explicitly set, leaving the published model and earlier graded runs bit for bit unchanged.

## Contents

1. The problem to test
2. What the read sources say
3. Mathematical model
4. Kernel and checkpoint design
5. Variant JSON schema
6. How it is checked
7. The experiment, written before the code

## 1. The problem to test

In [[fidelity]], section [[fidelity#36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum|36]] ([[findings#49. Real Zhao 2025 eye optics and graded phototransduction drive the optic lobe and lobula plate from a striped drum without runaway, but direction selectivity does not yet emerge from uniform-tau additive graded cells|finding 49]]), a tethered fly viewing a striped drum through real measured ommatidial optics ([[Zhao 2025]]), 5.7° Gaussian acceptance blur ([[Behnia 2014]]), graded phototransduction, and the graded/rectified MaleCNS optic lobe produced clean contrast-driven responses in `L1`, `L2`, `Mi1`, `Mi4`, `Mi9`, `T4`, `T5`, `HS`, `H2`, and `VS`, with quiet darkness (`0.16 Hz` VPNs).

However, **no motion direction selectivity emerged**: `T4a`, `T4b`, `T5a`, `T5b`, `HS`, and `H2` showed the same response to left (`+1 rad/s`) and right (`-1 rad/s`) drum rotation, and `turn_gain` stayed near `0.00`.

Two missing biophysical ingredients directly explain why:

1. **Uniform temporal filtering ([[limitations#^B1]]):** every neuron in the published kernel shares `tau_membrane = 20 ms`, so the spatially offset flanking inputs to `T4` (`Mi9` leading, `Mi4`/`C3`/`CT1` trailing) and `T5` (`Tm9` leading, `CT1` trailing) have the same temporal filter as the fast central inputs (`Mi1`/`Tm3`, `Tm1`/`Tm2`). Without a temporal delay asymmetry between spatially offset arms, a motion detector cannot distinguish preferred from null direction.
2. **Additive current-based synapses ([[limitations#^B4]], [[limitations#^B12]]):** in a linear current-based membrane, excitation and inhibition simply add and voltage is unbounded. In real *Drosophila* `T4` neurons, inhibition acts as a **conductance shunt** whose reversal potential sits only a few millivolts below rest, creating both preferred-direction supralinear enhancement (release from tonic `Mi9` shunting) and null-direction divisive suppression (coincident `Mi4`/`C3`/`CT1` shunting).

## 2. What the read sources say

- **Temporal filter asymmetry across motion-detector inputs:**
  - `Mi1` (71 ms peak), `Tm3` (53 ms), `Tm1` (56 ms), and `Tm2` (43 ms) are fast band-pass inputs ([[Behnia 2014#^c15]]–[[Behnia 2014#^c18]]), whereas the idealised low-pass delay arm has a time constant around 150 ms for a 1 Hz optimum ([[Behnia 2014#^c43]]).
  - In `T4` receptive-field mapping, fast excitatory inputs on the leading/central side combine with slower inhibitory inputs on the trailing side ([[Gruntman 2018#^c16]]); fitted inhibitory conductance time constants are 150–307 ms versus 6–87 ms for excitation ([[Gruntman 2018#^c29]], [[Gruntman 2018#^c30]]).
  - Sustained low-pass flanking cells (`L3`, `Mi4`, `Mi9`, `Tm9`, `CT1`, `C3`) have slower temporal dynamics than the fast transient central arms (`Mi1`, `Tm3`, `Tm1`, `Tm2`).
- **Conductance-based shunting and reversal potentials:**
  - In *Drosophila* `T4` voltage-clamp recordings and modelling, `E_leak = −65.0 mV`, `E_ACh = −21 mV` (`+44 mV` above leak), `E_Glu = −71 mV` (`−6 mV` below leak), and `E_GABA = −68 mV` (`−3 mV` below leak) ([[Groschner 2022#^c18]], [[Groschner 2022#^c19]]).
  - In [[Gruntman 2018]], `E_rest = −65 mV`, `E_exc = 0 mV` (`+65 mV` above rest), and `E_inh = −70 mV` (`−5 mV` below rest) ([[Gruntman 2018#^c26]]); linear summation accounts for only about half of `T4`'s direction selectivity because it overestimates null-direction responses that shunting inhibition divisively suppresses ([[Gruntman 2018#^c21]], [[Gruntman 2018#^c22]]).
  - In a passive conductance membrane, coinciding excitation with release from tonic inhibition combines supralinearly whenever `|E_inh − E_leak| < E_exc − E_leak` ([[Groschner 2022#^c26]]); `T4`'s input resistance rises to ~147% of baseline just before preferred-direction depolarisation as tonic `Mi9` glutamate inhibition withdraws, and dips under null-direction motion ([[Groschner 2022#^c27]]).

## 3. Mathematical model

### 3.1 Per-neuron membrane time constant (`tau_m`)

Each neuron $i$ has a positive membrane time constant $\tau_{m,i} > 0$ (defaulting to the model's `tau_membrane`). For non-conductance neurons, the exact linear step over $n$ steps of length $\Delta t$ uses:

$$a_i(n) = e^{-n \Delta t / \tau_{m,i}}, \qquad b(n) = e^{-n \Delta t / \tau_s}$$
$$c_i(n) = \frac{\tau_s}{\tau_{m,i} - \tau_s}\bigl(a_i(n) - b(n)\bigr)$$

with the smooth Taylor limit $c_i(n) = (n \Delta t / \tau_{m,i}) a_i(n) (1 + z/2! + z^2/3! + \dots)$ where $z = n \Delta t (1/\tau_{m,i} - 1/\tau_s)$ when $|z| < 10^{-2}$, so $\tau_{m,i} = \tau_s$ is also handled accurately to machine precision. When `release_adapt > 0`, exact `AdaptTables` are computed per distinct $\tau_{m,i}$ so `Dense` and `Lazy` kernels remain exact.

### 3.2 Conductance-based shunting (`e_exc`, `e_inh`)

When a neuron $i$ is marked conductance-based with reversal potentials $e_{\text{exc},i} > 0$ and $e_{\text{inh},i} < 0$ (in millivolts relative to $v_{\text{rest}}$), its synaptic input is split into two non-negative conductances $g_{e,i} \ge 0$ and $g_{i,i} \ge 0$, expressed in units of millivolts of driving force at rest ($u = 0$):

$$\frac{dg_{e,i}}{dt} = \frac{L_{e,i} - g_{e,i}}{\tau_s}, \qquad \frac{dg_{i,i}}{dt} = \frac{L_{i,i} - g_{i,i}}{\tau_s}$$

$$\tau_{m,i}\frac{du_i}{dt} = -u_i + \frac{g_{e,i}}{e_{\text{exc},i}}(e_{\text{exc},i} - u_i) + \frac{g_{i,i}}{|e_{\text{inh},i}|}(e_{\text{inh},i} - u_i) + I_i$$

Simplifying, with total dimensionless conductance $G_i = 1 + g_{e,i}/e_{\text{exc},i} + g_{i,i}/|e_{\text{inh},i}| \ge 1$ and steady-state target $u_{\infty,i} = (g_{e,i} - g_{i,i} + I_i)/G_i$:

$$\tau_{m,i}\frac{du_i}{dt} = -G_i (u_i - u_{\infty,i})$$

Properties:

1. **Zero weight rescaling at rest:** at $u = 0$, the synaptic current equals $g_e - g_i$, matching the published additive model identically for small signals without inventing a new weight constant.
2. **Natural voltage bounds ([[limitations#^B12]]):** with $I_i = 0$ and $g_{e,i}, g_{i,i} \ge 0$, $u_{\infty,i}$ is a convex combination of $0$, $e_{\text{exc},i}$, and $e_{\text{inh},i}$, so $u_i$ stays strictly inside $[e_{\text{inh},i}, e_{\text{exc},i}]$.
3. **True divisive shunting ([[limitations#^B4]]):** excitatory and inhibitory conductances both increase $G_i$ in the denominator while opposing in the numerator. Tonic inhibition ($g_i > 0$ with small $|e_{\text{inh}}|$) holds $G_i$ high; its withdrawal drops $G_i$ (raising input resistance as in [[Groschner 2022#^c27]]), while coincident trailing inhibition spikes $G_i$ and divisively shunts excitation ([[Gruntman 2018#^c22]]).
4. **Exact exponential Euler step (matching Brian2's `method="exponential_euler"`):**
   $$u_i' = u_{\infty,i} + (u_i - u_{\infty,i}) \exp\!\left(-\frac{\Delta t \, G_i}{\tau_{m,i}}\right)$$
   $$g_{e,i}' = L_{e,i} + (g_{e,i} - L_{e,i}) b, \qquad g_{i,i}' = L_{i,i} + (g_{i,i} - L_{i,i}) b$$
   and when adaptive graded release is active, $a_i' = u_i + (a_i - u_i) \exp(-\Delta t / \tau_{\text{adapt}})$ using pre-step $u_i$. Unconditionally stable for any $G_i \ge 1$.
5. **Arrivals and resets:** positive-contact spikes add to $g_e$ and negative-contact spikes add $|c| w$ to $g_i$ (scaled by `gain`); positive-contact graded changes add to `pull_exc` and negative-contact graded changes add to `pull_inh`. The observable `cell.g` is maintained as $g_e - g_i$ and reset along with $g_e = g_i = 0$ on a spike.

## 4. Kernel and checkpoint design

- **Zero overhead when off:** `Fly<R>` stores `kinetics: Option<Box<MembraneKinetics<R>>>` and `conductance: Option<Box<Conductance<R>>>`. Both are `None` until `Fly::set_tau_membrane` or `Fly::set_conductance` is called. When both are `None`, `step_dense`, `step_lazy`, `checkpoint`, and `bench_kernel` hashes are bit-for-bit identical to the published kernel.
- **Compact `MembraneKinetics<R>`:** stores `index: Vec<u16>` (per neuron, `0` = model default) and `table: Vec<TauEntry<R>>` (one precomputed `Decay` short/long table and optional `AdaptTables` per distinct $\tau_m$). Lookup is a single `u16` load with zero `exp` calls during stepping.
- **`Conductance<R>` in `Lazy`:** a conductance-based neuron sleeps cleanly when $g_e = g_i = L_e = L_i = 0$ (where $G \equiv 1$, so exact decay tables apply) and stays awake whenever any of $g_e, g_i, L_e, L_i$ is non-zero, guaranteeing bit-for-bit agreement between `Dense` and `Lazy` for every active conductance cell.
- **Checkpointing:** optional trailing sections (`KINETICS` / `COND\x00\x01`) are appended after any graded section only when non-neutral, so checkpoints of flies without custom kinetics or conductance remain bit-for-bit unchanged.

## 5. Variant JSON schema

Two opt-in fields on `Variant` (`crates/drosophila-core/src/bench/variant.rs`):

- `tau_membrane`: list of `{"where": Selector, "tau_ms": f64}` applied in order (later overrides earlier).
- `conductance`: list of `{"where": Selector, "e_exc": f64, "e_inh": f64}` applied in order, with `e_exc > 0` and `e_inh < 0` in millivolts relative to `v_rest`.

## 6. How it is checked

1. **Brian2 golden tests (`tools/golden/`):**
   - `tau-membrane.json`: mixed fast (`5 ms`), default (`20 ms`), and slow (`100 ms`) neurons with spikes, held currents, and graded cells, checked against Brian2 `method="exact"`.
   - `conductance-shunting.json`: conductance-based spiking and graded neurons (including a minimal 3-arm `T4`-like motif with tonic leading inhibition, central excitation, and delayed trailing inhibition) checked against Brian2 `method="exponential_euler"`.
2. **Rust unit & integration tests:** `Dense == Lazy` exact equivalence, checkpoint/restore round-trip, voltage boundedness within `[e_inh, e_exc]`, supralinear disinhibition vs divisive shunting, and bit-identical baseline `bench_kernel` hashes.

## 7. The experiment, written before the code

`crates/drosophila-core/experiments/emergent-direction-selectivity.json` tests a tethered fly viewing a rotating striped drum (`+1 rad/s` left vs `-1 rad/s` right, and `0 rad/s` still) through its photoreceptors alone (`ommatidium: true`, all geometry-measured visual channels off), using real [[Zhao 2025]] eye geometry, 5.7° acceptance blur, `"outer photoreceptors"`, `"phototransduction"`, and the graded/rectified optic lobe (`seeing-through-the-eye.json` baseline). Arms isolate:

1. `intact` / `baseline_right`: uniform `tau_m = 20 ms`, additive current-based synapses (Task 4 baseline).
2. `tau_only_left` / `tau_only_right`: slow `tau_m = 100 ms` on sustained flanking types (`L3`, `Mi4`, `Mi9`, `Tm9`, `CT1`, `C3`), additive synapses.
3. `shunt_only_left` / `shunt_only_right`: [[Groschner 2022#^c19]] conductance shunting (`e_exc = +44 mV`, `e_inh = -6 mV`) on `T4a`–`T4d` and `T5a`–`T5d`, uniform `tau_m = 20 ms`.
4. `tau_and_shunt_left` / `tau_and_shunt_right`: both slow flanking `tau_m = 100 ms` and [[Groschner 2022#^c19]] shunting on `T4`/`T5`.
5. `tau_shunt_ol_left` / `tau_shunt_ol_right`: conductance shunting across all `ol_intrinsic` (`e_exc = +44 mV`, `e_inh = -20 mV`, overridden to `e_inh = -6 mV` on `T4`/`T5`) plus slow flanking `tau_m = 100 ms`.
6. `tau_shunt_still`: stationary drum control (`0 rad/s`).

## 8. What it gave

Full results are recorded in [[fidelity]], section [[fidelity#37. Per-neuron membrane kinetics and conductance-based shunting on MaleCNS|37]] and [[findings#50. Conductance-based shunting bounds optic-lobe voltages and eliminates the ~12–15 Hz dark ripple, while emergent direction selectivity remains below 0.1 mV|finding 50]]:

- **Brian2 verification:** `graded-tau-membrane` (`method="exact"`) and `graded-conductance-shunting` (`method="exponential_euler"`) both match Brian2 spike-for-spike and to `< 1e-9 mV` at every step across Dense `f64`, Lazy `f64`, Dense `f32`, and Lazy `f32` (22/22 golden files passing). All 8 baseline `bench_kernel` hashes remain bit-identical.
- **Whole-optic-lobe shunting resolves [[limitations#^B12|B12]] and the ~12–15 Hz dark ripple ([[Q032 where a graded cell rests|Q032]] H4):** putting `e_exc = +44 mV, e_inh = -20 mV` across `ol_intrinsic` (`-6 mV` on `T4`/`T5`) keeps `L1`/`L2` at physiological voltages (`-13.4` / `-13.6 mV` vs `-43.2` / `-52.3 mV`), collapses the `L2` oscillation from `±4.4 mV` to `±0.010 mV`, and drops whole-brain spikes `2.1×` (`25,326` to `11,878 spikes/s`), but at the additive-calibrated `release_rate = 10 Hz/mV` it also shunts `L1`/`L2` contrast gain by `1/G_tot² ≈ 1/10`, silencing post-transient `HS`/`H2` (`0.00 Hz`).
- **`T4`/`T5`-only shunting + slow flanking `tau_m`:** keeps `L1`/`L2` contrast gain intact, bounds `T4`/`T5` cleanly inside `[-6, +44] mV`, cuts `H2`/`VS` background noise `4–10×`, and nudges 3 of 4 `T4` populations (`T4a_L`, `T4b_L`, `T4b_R`) in the preferred direction (`+0.014` to `+0.077 mV` post-transient), with `H2_L` `2.0×` higher in its preferred direction (`4.29` vs `2.14 Hz`), but misses all 5 quantitative `0.1 mV` / `0.5 Hz` expectations (`0 of 5` met) because global `release_adapt = 100 ms` adds `+40°` high-pass phase lead that cancels most of the `-50°` low-pass lag of `tau_m = 100 ms` on sustained flanking cells (`L3`, `Mi4`, `Mi9`, `Tm9`).
- **Desktop app default (`vision` preset):** at the user's request to wire real photoreceptor vision as the default app mode, `crates/drosophila-core/presets/vision.json` packages `lineage` + `Zhao 2025` measured optics + `5.7°` blur + `"outer photoreceptors"` + `"phototransduction"` + graded/rectified optic lobes + slow flanking `tau_m = 100 ms` + `Groschner 2022` `T4`/`T5` shunting with `ommatidium: true` and geometry-measured visual features off ([[deviations]], section [[deviations#15. Per-neuron membrane kinetics, conductance-based shunting, and the vision preset|15]]).

## 9. Per-neuron release adaptation and graded stepping speed

To test [[Borst 2025#^c23]], [[Borst 2025#^c42]], [[Borst 2025#^c43]], and [[Currier 2023#^c70]]–[[Currier 2023#^c77]] (transient high-pass lamina/central cells vs sustained low-pass flanking cells `L3`, `Mi4`, `Mi9`, `Tm9`), the kernel also supports opt-in per-neuron release adaptation time constants (`Fly::set_release_adapt(neuron, tau_ms)`, where `0.0` disables adaptation for a sustained cell and `> 0.0` sets its adaptation time constant in ms; `Variant::release_adapt` takes a list of `{"where": Selector, "tau_ms": f64}` rules):

- **Storage and exactness:** `PerNeuronAdapt<R>` inside `Graded<R>` caches exact `AdaptTables<R>` per unique `(tau_membrane, tau_adapt)` pair (`pair_slot[neuron] == 0` means sustained/non-adapting, `>= 1` indexes `pair_tables`). Setting `tau_membrane` after `set_release_adapt` refreshes that neuron's pair slot automatically. When uniform, `per_neuron_adapt` is `None` (zero memory, zero runtime overhead, zero extra checkpoint bytes); when non-neutral, checkpoints append an optional `ADAPT\x00\x01\x00` section.
- **Brian2 verification:** `graded-per-neuron-adapt.json` (global `release_adapt = 100 ms`, sustained `0 ms` + slow `60 ms` flanker + fast `20 ms / 100 ms` center + custom `40 ms / 50 ms` cell, 23 spikes) matches Brian2 `method="exact"` spike-for-spike and to `< 1e-9 mV` at every step across Dense and Lazy (`f64` and `f32`; 23/23 golden files passing).
- **Graded stepping optimisation:** profiling `vision` revealed that `Release::ceiling` was recomputed per neuron per step, `Overlay::row` traversed a `BTreeMap` per arriving graded edge, and `Kernel::Lazy` spent ~2× more time than `Kernel::Dense` when >50% of the brain is continuously active graded optic-lobe cells. Caching `ceiling_f64`, using exact IEEE reciprocal multiply when `release_step` is a power of two (`0.25`), switching `release_of_kind_parts` to branchless `fcsel`/`fmaxnm`/`fminnm`, adding L1-resident bitsets on `Overlay` and `Conductance`, hoisting scalar constants out of the hot loops, and selecting `Kernel::Dense` in `Bench::fly` for variants with graded neurons cut 1.0 s of `vision` from `58.1 s` to `22.1 s` (**2.63× faster**) while keeping all 8 baseline `bench_kernel` hashes bit-identical ([[benchmarks]]).
- **Experimental findings:** recorded in [[fidelity]], section [[fidelity#38. Per-neuron release adaptation, sustained flankers, and graded cascade gain|38]] and [[findings#51. Lamina-only high-pass filtering silences spurious motor bursts while revealing how tonic L1 inhibition pins rectified Mi1 and Mi4 below threshold|finding 51]].

## 10. Per-neuron leak reversal potential

[[findings#51. Lamina-only high-pass filtering silences spurious motor bursts while revealing how tonic L1 inhibition pins rectified Mi1 and Mi4 below threshold|Finding 51]] showed why tonic `L1`–`L3` (`release_rest = 20 mV`) and tonic inhibitory `Mi4`/`CT1`/`C3`/`Mi9` conflict with half-wave rectified medulla cells: `80` tonic steps from `L1` hyperpolarise non-adapting rectified `Mi1` (`−19 mV`) and `Mi4` (`−11 mV`) below their `0 mV` release threshold, while giving tonic `release_rest = 20 mV` to inhibitory `Mi4`/`CT1`/`C3`/`Mi9` pins shunted `T4` near `e_inh = −6 mV`.

[[Borst 2025#^c09]] and [[Borst 2025#^c10]] solve this in the fly optic lobe without artificial tonic release on medulla cells: every neuron shares the same rectified release threshold (`−50 mV`, `u = 0 mV`), and every neuron's leak reversal potential `E_leak` sits at that threshold **except** lamina cells `L1`–`L3`, whose leak reversal sits `30 mV` higher (`E_leak = −20 mV`). Ambient photoreceptor histamine pulls `L1`–`L3` down into their operating range near threshold, simultaneously increasing the inhibitory chloride driving force (`|e_inh − e_leak| = 50 mV` vs `20 mV`, lifting lamina contrast gain under shunting by `2.5×`) and keeping `L3 -> Mi9` and `L2 -> Tm1/Tm2/Tm9` depolarised in darkness without needing tonic `release_rest` on medulla cells.

### Equations

Let `e_L = v_leak` (in mV relative to global `v_rest`, default `0.0`):

- **Additive neuron:** `tau_m * du/dt = (e_L − u) + g + I_held`, integrated exactly by treating `e_L + I_held` as the constant drive term (with `u` and `a` sharing the same equilibrium `level + e_L + I_held`).
- **Conductance-based neuron:**
  `tau_m * du/dt = (e_L − u) + (g_e / e_exc) * (e_exc − u) + (g_i / (−e_inh)) * (e_inh − u) + I_held`
  so `G_tot = 1 + g_e / e_exc + g_i / (−e_inh)` and `u_inf = (e_L + g_e − g_i + I_held) / G_tot`, integrated by the same portable IEEE exponential Euler step.
- **Lazy kernel and neutrality:** stored as `v_leak: Vec<R>` on `Fly<R>` (empty when neutral: zero memory, zero runtime cost, zero extra checkpoint bytes; optional `VLEAK\x00\x01\x00` checkpoint section when non-empty). Any neuron with `v_leak != 0` stays awake in `Kernel::Lazy` (even if a held current temporarily cancels `v_leak`) and is woken by `wake_driven()` after `reset()`/`rest()`, guaranteeing exact `Dense == Lazy` agreement. Unlike held current (`Fly::set_current`), `v_leak` is an intrinsic membrane property and not an experimenter's stimulus.
- **Variant schema:** `v_leak: Vec<LeakRule>` with `{"where": Selector, "mv": f64}` applied in order via `Fly::set_v_leak`.
- **Brian2 verification:** `graded-v-leak.json` (conductance-based lamina–medulla–T4–spiking chain with `v_leak = +30 mV` and `+12 mV`, `tau_m = 60 ms`, `e_inh = −6 mV`, 11 spikes) matches Brian2 `method="exponential_euler"` spike-for-spike and to `< 1e-9 mV` at every step across Dense and Lazy (`f64` and `f32`; 24/24 golden files passing). `crates/drosophila-core/tests/kinetics.rs` further verifies additive and conductance equilibria, exact `2.5×` inhibitory deflection gain, `reset()` preservation, and checkpoint neutrality/round-trip.

### What it gave

Full results are recorded in [[fidelity]], section [[fidelity#39. Per-neuron leak potential (Borst 2025) and wide-field optic-lobe fan-in on MaleCNS|39]] and [[findings#52. Borst 2025 lamina leak potential (+30 mV on L1–L3) drives Mi9 and Tm9 without spurious motor bursts, while unscaled wide-field optic-lobe inhibitors crush medulla and T4/T5 cells|finding 52]] (`crates/drosophila-core/experiments/lamina-leak-potential.json`, 10 arms × 2.0 s, `0 of 6` expectations met):

- **Clean resting behaviour at `release_rate = 10`:** pure [[Borst 2025]] (`release_adapt = 0`, `release_rest = 0`, all `ol_intrinsic` half-wave rectified, `v_leak = +30 mV` on `L1`–`L3`, whole-`ol_intrinsic` shunting) eliminates every spurious motor burst (`leaps = takeoff = jump = abdomen_bend = proboscis_extend = song.pulse = 0.000`), cuts whole-brain firing nearly in half (`7,592` vs `14,050 spikes/s` in `vision`), lifts `L1`/`L2`/`L3` above `0 mV` (`+0.91 / +0.085 / +13.0 mV` vs `−37.0 / −43.1 / −4.64 mV`), and naturally depolarises `Mi9` (`+1.78 mV`) and `Tm9` (`+0.634 mV`) via `L3` without any tonic medulla hack.
- **Two quantitative connectome bottlenecks uncovered:** (1) at `release_rate = 25–40 Hz/mV`, uniform-weight `R1-R6` (~`135–145` contacts onto `L1`/`L2` vs `~34` onto `L3`) pushes `L1`/`L2` to `−8.3` / `−11.9 mV`, silencing `L2`'s cholinergic drive; (2) even when `L1`/`L2`/`L3` are held in their positive biological operating range (`+6.56 / +4.69 / +5.07 mV` via `L1`/`L2` input gain `0.25`), multi-columnar / wide-field optic-lobe inhibitors (`CT1` with `77,156` excitatory contacts/cell, `Dm17` `6,430`, `Pm2b` `3,567`, `Dm6` `2,456`, `Pm2a` `2,452`, `Dm12` `335`, `Dm4` `354`) share the same unit leak conductance as 1-column cells (`Tm1` `130`, `Mi1` `124`, `T4a` `122`) and surge to `+3.0` to `+17.7 mV` (`CT1 = +17.7 mV`, `Dm4 = +11.2 mV`, `Dm12 = +10.9 mV`, `Dm17 = +9.92 mV`, `Dm6 = +6.47 mV`), pinning `Mi1` (`−7.61 mV`), `Tm1` (`−2.82 mV`), `T4a` (`−2.48 mV`) and `T5a` (`−2.82 mV`) below `0 mV` and silencing `HS` (`0 Hz`). In the fly, wide-field neurons scale leak conductance with dendritic area ([[Borst 2025#^c08]]) and `CT1` terminals act as independent local columnar compartments ([[Lappalainen 2024#^c03]], [[Lappalainen 2024#^c55]]). `vision.json` was left unchanged.



