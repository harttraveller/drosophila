---
kind: design
status: implemented
created: 2026-11-30
about:
  - "[[retinotopic map]]"
  - "[[ommatidial optics]]"
  - "[[photoreceptor response]]"
  - "[[motion detection]]"
  - "[[Q023 photoreceptor columns]]"
---
How the simulated compound eyes take measured ommatidial viewing directions from [[Zhao 2025]] and deliver world light to the MaleCNS photoreceptors and lamina stand-in senders through a graded phototransduction curve, closing steps 1, 5 and 6 of [[Q023 photoreceptor columns|Q023]]. Both additions are opt-in and off in every preset and default scenario so no existing recording, snapshot or preset changes.

## 1. Measured ommatidial viewing directions (Q023 step 1)

Until now, `Eyes` (`crates/drosophila-core/src/sim/eye.rs`) has placed the 880 left and 892 right MaleCNS medulla columns `(hex1, hex2)` on a uniform 5° sphere centred at 70° azimuth, with the sign of `hex1 - hex2` flagged as a guess ([[limitations#^A7|limitation A7]]).

### Checking the MaleCNS hex axes against the connectome

Direct measurement of the MaleCNS connectome (`malecns-v1.0.superclass-shiu-min1.graph`, synapse-weighted centroid of `Mi9` inputs to `Mi4` inputs on every `T4a`, `T4b`, `T4c` and `T4d` neuron, where `Mi9 -> Mi4` runs along the cell's preferred direction, [[Zhao 2025#^c33]]) settles both axes on both eyes:

| Cell type | Preferred direction (confirmed by MaleCNS LPTC targets) | Left eye `Mi9 -> Mi4` `d(p-q)`, `d(p+q)` | Right eye `Mi9 -> Mi4` `d(p-q)`, `d(p+q)` |
|---|---|---|---|
| `T4a` | Front-to-back (`HSE`/`HSN`/`HSS`, 40,751 synapses) | `-1.720`, `+0.340` (`n = 832`) | `-1.804`, `+0.380` (`n = 849`) |
| `T4b` | Back-to-front (`H2`, 23,915 synapses) | `+1.894`, `-0.293` (`n = 841`) | `+1.935`, `-0.368` (`n = 845`) |
| `T4c` | Upward | `+0.436`, `+2.676` (`n = 892`) | `+0.429`, `+2.841` (`n = 883`) |
| `T4d` | Downward (`VS`, 51,016 synapses) | `+0.253`, `-3.075` (`n = 846`) | `+0.239`, `-3.149` (`n = 859`) |

Thus on both MaleCNS medullas, `+(hex1 + hex2)` points **dorsal (up)** (matching the dorsal rim area at mean `p + q ≈ 64` of `[7, 72]`) and `+(hex1 - hex2)` points **anterior (front)** — confirming that the earlier sign guess in `Eyes::new` had the front end right.

### Mapping Zhao 2025 onto MaleCNS

[[Zhao 2025]] measured viewing directions of 778 right-eye ommatidia from female *D. melanogaster* micro-CT (`ucl_rot_sm` in `eyemap.RData`, paired with lens hex indices `ind_xy` in `hexnb_ind_dist.RData`; [[Zhao 2025#^c17]], [[Zhao 2025#^c27]]). Because of the first optic chiasm ([[Zhao 2025#^c16]], [[Garner 2024#^c07]]), `Zhao 2025`'s lens horizontal coordinate `h_z = p_z - q_z` increases posteriorly (`corr = +0.973` with azimuth from front to back), opposite to MaleCNS medulla `h_m = hex1 - hex2`, while `v_z = p_z + q_z` increases dorsally (`corr = +0.992` with elevation), matching MaleCNS `v_m = hex1 + hex2`.

The male connectome has 892 right columns against the female's 778 (`1.147×`), with the same lattice aspect ratio (standard deviation ratio `1.057` horizontally, `1.081` vertically). A thin-plate spline (`RBFInterpolator`, smoothing `1.0`) fit from `(h_z, v_z)` to `ucl_rot_sm` on the 778 measured ommatidia achieves `0.221°` mean (`0.554°` 95th percentile) 5-fold cross-validation angular error — less than 6% of the interommatidial angle. Aligning MaleCNS right-eye `(-h_m, v_m)` onto `(h_z, v_z)` by matching mean and standard deviation, evaluating the spline, renormalising to unit vectors, and mirroring across the sagittal plane (`y -> -y`) for the left eye yields:

- Azimuth: `[-153.4°, +5.6°]` (right) and `[-5.6°, +153.4°]` (left), giving ~`11°` frontal binocular overlap (31 right / 27 left columns across the midline) and a `~53°` posterior blind zone ([[Zhao 2025#^c19]], [[Zhao 2025#^c21]], [[Fenk 2022#^c23]]).
- Elevation: `[-69.8°, +84.4°]` ([[Zhao 2025#^c19]]), with the dorsal rim area at mean elevation `+57°` to `+59°`.
- Non-uniform interommatidial spacing (`median 3.91°`, smallest front-equatorial, largest rear/periphery; [[Zhao 2025#^c23]], [[Zhao 2025#^c24]]).

A reproducible generator `uv run validate eye-map` reads the `Zhao 2025` data files as pure binary data (never running third-party R scripts) and writes `crates/drosophila-core/annotations/eye-directions-malecns-v1.0.csv` with input SHA-256 digests in its header. Note the residual sex mismatch: the micro-CT optics are from a female head mapped onto a male's column lattice ([[limitations#^A2|limitation A2]]).

### Optional ommatidial acceptance angle

A real ommatidium integrates light over a Gaussian angular acceptance function rather than a pinhole ray: `5.7°` FWHM in standard motion-detector models ([[Behnia 2014#^c50]], [[Matulis 2020#^c53]]) and `7.70°` light-adapted / `9.47°` dark-adapted measured in vivo ([[Juusola 2017#^c27]], [[Juusola 2017#^c28]]). `EyeOptics` adds an optional `acceptance_deg: f64` (default `0.0` = single ray). When positive, each ommatidium samples the scene using the exact 7-ray degree-5 2D isotropic Gaussian quadrature on the tangent plane orthogonal to its axis: centre ray with weight `1/2`, plus 6 equally spaced rays at angular radius `2 * sigma` (`sigma = FWHM / (2 * sqrt(2 * ln 2))`) with weight `1/12` each.

## 2. Graded phototransduction stand-in (Q023 step 5 & 6)

In the fly, photoreceptors depolarise smoothly and compressively with light intensity from a dark rest of `-60` to `-75 mV` to a steady bright plateau of `22` to `40 mV` above rest ([[Dau 2016#^c02]], [[Dau 2016#^c07]], [[Juusola 2001#^c01]], [[Juusola 2001#^c05]], [[Song 2012#^c32]]), with a dark membrane time constant of `~20 ms` ([[Juusola 2001#^c41]]).

The opt-in stand-in `"phototransduction"` (off in every preset, declared in [[deviations]]) converts each column's world radiance `L in [0, 1]` from the `ommatidium` sensor channel into a depolarising receptor current (in mV above rest):

$$I(L) = V_{\max} \frac{L}{L + L_{1/2}}, \qquad V_{\max} = 30\text{ mV},\quad L_{1/2} = 0.25$$

- In darkness (`L = 0`), `I(0) = 0 mV`.
- On the standard striped drum (`turn.json`, `ambient = 0.5`, wall shades `0.1` and `0.9` giving `L = 0.05` and `L = 0.45`), receptor current swings from `5.0 mV` (dark stripe) to `19.3 mV` (bright stripe), a `14.3 mV` modulation comparable to in-vivo naturalistic fluctuations (`~6–7 mV` SD, [[Dau 2016#^c26]]), and reaches `24.0 mV` on full sky (`L = 1.0`), within the measured steady bright plateau (`22–40 mV`, [[Dau 2016#^c07]], [[Juusola 2001#^c05]]).
- Each column's current drives **every** photoreceptor assigned to that column in `Lamina` (`R1-R6`, `R7*`, `R8*`) **and** its `"outer photoreceptors"` stand-in sender when installed.
- When `"phototransduction"` is installed on `sim::Fly`, the `ommatidium` sensor slots are consumed by `Phototransduction` and zeroed before reaching `Rig::tick` so the literature harness's spiking `R7/R8` rate encoder does not inject `68.75 mV` spikes on top of graded currents.
- All `Condition` controls (`BlankInput`, `NoInput`, `FrozenInput`, `SidesCrossed`) are respected identically to `Rig::tick`, and `Fly` / `WorldRecording` replay remains bit-for-bit deterministic because raw `ommatidium` sensor values are already recorded.

## 3. What the experiment tests

`crates/drosophila-core/experiments/seeing-through-the-eye.json` runs the tethered striped-drum optomotor scenario (`turn.json`, `12` stripe pairs, `turn_rate = ±1.0 rad/s`, `seconds = 3.0`, `4` seeds with random initial heading so stripe phase varies across seeds) with all geometry-measured visual features (`flow_yaw`, `flow_pitch`, `loom_*`, `target_size`) switched OFF and `ommatidium` switched ON. It compares:

1. `intact`: spiking photoreceptors baseline (`R7`/`R8` rate encoder).
2. `graded_measured_left`: graded/rectified optic lobe (`PR + L1–L3 + Mi9` tonic, rest rectified, `release_adapt = 100 ms`, `"outer photoreceptors"`, `"phototransduction"`), `Zhao 2025` measured eye geometry + `5.7°` acceptance blur, drum turning left (`+1.0 rad/s`: front-to-back on left eye, back-to-front on right eye).
3. `graded_measured_right`: same, drum turning right (`-1.0 rad/s`: back-to-front on left eye, front-to-back on right eye).
4. `graded_measured_still`: same, stationary drum (`0.0 rad/s`).
5. `graded_uniform_left`: same as (2), but with the old uniform `5°` sphere (`geometry = "uniform"`, `acceptance_deg = 0.0`).
6. `graded_pinhole_left`: same as (2), with `Zhao 2025` measured geometry and 1-ray pinhole (`acceptance_deg = 0.0`).
7. `graded_q031_left` & `graded_q031_right`: same as (2)/(3) plus the `Q031` excitatory glutamate rules onto optic-lobe types lacking `GluClα` ([[Davis 2020]], [[Karuppudurai 2014#^c13]]).
8. `graded_h5_left`: same as (2) plus the blowfly lamina cartridge field potential (`"cartridge potential"`, [[Weckstrom 2010]]).
9. `graded_dark`: same graded/rectified optic lobe with `ommatidium: false` (dark control).

The central scientific question — answered strictly by measurement, with zero engineered behaviour — is whether real ommatidial optics + graded phototransduction + MaleCNS asymmetric connectome wiring produce emergent direction selectivity in `T4a`/`T4b`, `T5a`/`T5b`, `HS`/`H2`, and downstream steering (`DNa02`, `turn_gain`).

## 4. Measured outcome

Implemented and run on MaleCNS (`2.0 s`, `2` seeds per arm, [[fidelity]], section [[fidelity#36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum|36]]; [[findings#49. Real Zhao 2025 eye optics and graded phototransduction drive the optic lobe and lobula plate from a striped drum without runaway, but direction selectivity does not yet emerge from uniform-tau additive graded cells|finding 49]]). **3 of 9 expectations met.**

- World light through `Zhao 2025` measured optics and graded phototransduction reaches every stage of the optic lobe and lobula plate cleanly without runaway (`v:R1-R6` +17.45 mV, `v:L1` −43.16 mV, whole brain `24,857 spikes/s` vs `130,583` in spiking `intact`), and rotating stripes raise `HS`, `H2`, `VS`, and `visual_projection` firing above the stationary drum.
- `5.7°` Gaussian acceptance blur reduces high-frequency edge aliasing relative to 1-ray pinhole (`visual_projection` `0.509` vs `0.603 Hz`; `spikes` `24,857` vs `27,833`).
- True direction selectivity (`T4a`/`T4b`, `T5a`/`T5b`, `HS`, `H2`) and optomotor turning (`turn_gain = −0.021`) do **not** yet emerge cleanly (only `v:T4b_L` meets its directional expectation; `H2_R` leans `+3.25 Hz` overall / `+6.25 Hz` post-transient in the predicted direction within 2-seed variance, while `HS_L` is inverted). Two known model limits explain this without tuning: uniform membrane and adaptation time constants (`tau_membrane = 20 ms`, `release_adapt = 100 ms`; [[limitations#^B1|limitation B1]]) across fast (`Mi1`/`Tm3`) and slow (`Mi4`/`Mi9`/`L3`/`Tm9`) motion-detector inputs, and purely additive current synapses lacking multiplicative/shunting conductance interaction at `T4`/`T5` ([[limitations#^B4|B4]], [[limitations#^B12|B12]]).

