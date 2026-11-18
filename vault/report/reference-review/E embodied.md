Reviewed read-only, no code run, no network: `Fly-Brain-AI`, `erojasoficial-byte--fly-brain`, `closed-loop-fly`, `NeuroFly`, `flywire-neuro`, `Jhongdlp--FlyBrain` (all under `.local/reference/`).

How to read the evidence tags: `[code]` means I read the code that does it. `[claim]` means prose only (README, paper draft, design log). `[data]` means a committed result file. Where a result is a number printed in a project's own write-up I mark it `[claim]` even if the script that produces it is present, because I did not run anything.

Relations between the six that matter for weighting them:

- `flywire-neuro/fly-brain-embodied/` is a byte-identical copy of the code in `erojasoficial-byte--fly-brain` (checked with `diff -rq`; only the README, paper PDF, figures and some data files differ). Its own work is in `web/` and the numbered scripts.
- `erojasoficial-byte--fly-brain` and `flywire-neuro` both run Eon's PyTorch port (`code/run_pytorch.py`), not the Shiu Brian2 code. The port differs from Shiu in three ways (see the erojas section).
- `closed-loop-fly` wraps two upstream projects (Xenova's WebGPU MaleCNS LIF and AbijahKaj's fitted optic-lobe rate model) as git submodules. The `vendor/` directories are empty in our clone, so everything said about upstream code rests on `docs/recon.md`, which cites upstream `file:line`. The repo's own `src/` is present and was read.
- `NeuroFly` and `Fly-Brain-AI` use the Shiu Brian2 model directly. `NeuroFly/brain_model/model.py` is a copy of Shiu's `model.py`, which let me check section 4.2 of our research doc against it.
- Only `closed-loop-fly` and `Jhongdlp--FlyBrain` use MaleCNS. The other four are FlyWire v783 (brain only).

---

## Fly-Brain-AI

What it is: FlyWire v783 (138,639 neurons) in Brian2 with Shiu parameters, closed in a loop with FlyGym 1.2.1 (NeuroMechFly, MuJoCo). The body walks on FlyGym's preprogrammed tripod CPG; the brain modulates four CPG parameters. Also a Pugliese-style firing-rate model of the MANC/BANC ventral nerve cord, a Unity viewer, and a hardware abstraction for a physical hexapod. MIT (stated in README; `bridge/README_RELEASE.md` says "MIT (suggested)"). Largely AI-written, has a paper draft. Architecturally the closest to our prototype: typed dataclasses, encoder, runner, decoder, body adapter.

### Missed

- **A fake brain for testing the loop.** `FakeBrainRunner` echoes mean input rate plus noise to the readout neurons, selected by `create_brain_runner(use_fake=True)`. Every experiment has a `--fake-brain` flag. `plastic-fly/bridge/brain_runner.py:18-41`, `:315-330` [code]. Our null `Brain` returns 0 Hz for everything, which exercises plumbing but never produces a non-rest action, so decoders, limits and dead bands cannot be tested without the real kernel.
- **Warm-up as an explicit lifecycle step.** 200 ms at 50 Hz on all sensory neurons before the loop starts. `bridge/brain_runner.py:90-97`, `bridge/config.py:25` [code]. The stated reason is "activity needs time to propagate" (`CLAUDE.md:94`) [claim]. Our `Fly` has no warm-up or calibration phase.
- **Hardware abstraction with safety fields.** `HexapodConfig`: `control_freq_hz=100`, `max_joint_velocity=10 rad/s`, `watchdog_timeout_ms=500`; per-servo `max_torque`, min/max units; a velocity clamp `_enforce_velocity_limits`. `bridge/hexapod_interface.py:44-63`, `:99-105` [code]. The 500 ms watchdog matches the Strandbeest figure in our doc section 8.5. Our prototype has `limit` and `deadband` per sink but no rate-of-change limit and no watchdog.
- **A premotor smoothing layer between decoder and body ("VNC-lite").** Six leaky states (drive L/R, turn L/R, rhythm, stance) with time constants 150-300 ms, mutual inhibition between left and right turn, and body feedback terms. `PAPER_DRAFT.md` section 4.6 [claim]; `bridge/vnc_lite.py` exists (254 lines, not read in full). Our decoders have a slow baseline but no output smoothing or left/right competition.
- **Senses with no channel in our catalog:** olfaction per side (ORNs), vestibular, gustatory-by-contact. See the channel table. Note the caveats below on how these populations were chosen.
- **A motor-neuron-to-joint decoder.** About 328 MANC leg motor neurons mapped to 42 FlyGym joints: `angle_j = rest_j + amplitude_j * tanh(sum_i(direction_i * rate_i) / rate_scale)`, exponential smoothing, adhesion on when tibia is extended past rest. Four joints are unmapped. `bridge/mn_decoder.py:1-34`; mapping in `data/mn_joint_mapping.json` [code]. This is what a legged `body_map` consumer would need; our `BODY_MAP` is display-only.
- **Incremental checkpointing of results.** "ALWAYS checkpoint every result, save incrementally" (`CLAUDE.md:22`) [claim]; `_write_json_atomic` writes to a temp file then renames (`scripts/select_populations.py:31-38`) [code].

### Misunderstandings

- **The "causal ablation" result does not ablate the brain.** The paper says the target population was "silenced ... by setting firing rates to 0 Hz" (`PAPER_DRAFT.md` section 4.5) [claim]. The code zeroes the readout rates after the brain step and before decoding: `apply_ablation(brain_output, ...)`, `experiments/ablation_study.py:107-118`, `:260-261` [code]. Removing the decoder's input removes the decoded command by construction. "10/10 causal tests" therefore says nothing about the connectome. Do not cite it as evidence that wiring matters.
- **Readout groups are chosen to be active, then the shuffled graph is shown to be inactive.** Readout neurons "must be direct downstream targets of sensory neurons" (`CLAUDE.md:96`) [claim]; the selection script supplements each group with the top direct downstream targets "to ensure reliable activity" (`scripts/select_populations.py:10-16`, `:90-107`) [code]. The shuffled control then gives 0.0 Hz in every group (`PAPER_DRAFT.md:63`) [claim]. A one-hop readout chosen from the real graph is silent on a rewired graph by construction. The control is valid as "one-hop pathways are specific", not as "the brain computes the behaviour".
- **"Proprioceptive", "mechanosensory" and "vestibular" populations are not those cell classes.** They are named SEZ types from Shiu's `sez_neurons.pickle` (`diatom`, `mandala`, `weaver`; `crab`, `genie`, `handle`, `handup`, `peahen`; `Asteroid`, `eiffel`, `gazebo`, `trumpet`) assigned to channels by out/in connectivity ratio greater than 1.5. `scripts/select_populations.py:53-57` [code]. The "forward", "rhythm" and "stance" readouts are likewise SEZ types (`mothership`, `lion`, `bobber`; `twirl`, `trogon`, `ruby`, `damsel`; `shark`, `mute`, `aSG1`), `:59-63` [code]. The paper itself reports the decoder groups match published DN phenotypes 33% of the time (`PAPER_DRAFT.md:289`) [claim]. In our terms this is the "arbitrary mode" of doc section 8.3 presented as the anatomical mode.
- **Feature-to-neuron assignment is positional.** 84 joint features are "tiled or truncated" onto 33 neurons in array order; 6 body-state features onto 7 neurons. `bridge/sensory_encoder.py:86-97`, `:112-124` [code]. No neuron corresponds to any joint.
- **Forward drive cannot reach zero.** `forward_drive = max(0.1, tanh(rate/40))` and the CPG amplitude is `0.6 + 0.4 * forward_drive`. `bridge/descending_decoder.py:61`, `bridge/locomotion_bridge.py:63-65` [code]. The fly walks with a silent brain.
- **Sign policy differs between their brain and VNC models.** The Brian2 brain uses Shiu's signed `Excitatory x Connectivity` column (`bridge/brain_runner.py:198`). The VNC rate model sets [[glutamate]] to +1 "Mixed in Drosophila, but default excitatory" and unclear to +1 (`bridge/vnc_firing_rate.py:55-64`). The BANC brain loader sets every sign to +1 (`bridge/brain_runner.py:163-166`) [code]. Our doc section 4.3 treats [[glutamate]] as inhibitory everywhere; this project is a counterexample for the nerve cord.
- **The turn sign convention is inconsistent inside the project.** `LocomotionCommand.turn_drive` is documented "positive = right" (`bridge/interfaces.py:46`); the decoder makes it positive when the turn-left group is more active (`bridge/descending_decoder.py:62`); the bridge then weakens the left legs for positive values (`bridge/locomotion_bridge.py:68-69`); the paper calls +0.364 a "rightward escape" (`PAPER_DRAFT.md` section 2.4). [code/claim]. Our `Walk.turn` fixes the convention in the type ("-1 (right) to 1 (left), like ROS angular.z"), which is the right place; each built-in decoder should have a test that pins it.
- **Poisson input goes into `g`, not `v`, with no delay, and the driven neurons lose their refractory period permanently.** `on_pre='g += w'`, `w = w_syn * f_poi` (68.75 mV), `rfc = 0` set once at build. `bridge/brain_runner.py:264-274` [code]. Shiu adds to `v` (see the NeuroFly section). Three projects, three variants of "Poisson input".

### Details

Sensory channels (all Poisson, into `g`, range `[baseline, max] = [10, 100]` Hz unless noted; `bridge/config.py:29-30`):

| Channel | Physical quantity | Neurons (count) | How selected | Formula | Per side |
|---|---|---|---|---|---|
| gustatory | mean leg contact force, clipped 0-1 | sugar GRNs (20) | hard-coded root IDs from Shiu's notebook | `10 + 90 * mean(force)` | no |
| proprioceptive | 42 joint angles, 42 velocities | SEZ types diatom, mandala, weaver (33) | out/in ratio | `tanh(angle)`, `tanh(0.1 * vel)` mapped to 10-100 Hz, by array position | no |
| mechanosensory | 6 leg contact forces | SEZ types crab, genie, handle, handup, peahen (15) | out/in ratio | `10 + 90 * force`, by array position | no |
| vestibular | body velocity (3), orientation (3) | SEZ types Asteroid, eiffel, gazebo, trumpet (7) | out/in ratio | `tanh(0.5 * v)`, `tanh(ori)` mapped to 10-100 Hz | no |
| olfactory L/R | odor intensity, antenna + palp averaged per side | ORNs (50 per side) | Or42b/DM1, Or85a/DM5 per paper 4.2 | `10 + 90 * odor` | yes |
| visual L/R | mean luminance of one eye (721 ommatidia) | R7/R8 (50 per side) | annotations | `10 + 90 * lum` | yes |
| lplc2 L/R | looming intensity 0-1 (supplied by the experiment) | [[LPLC2]] (108 L, 102 R) | annotations | `10 + 190 * loom` | yes |

Source: `bridge/sensory_encoder.py:74-189`, counts from `data/channel_map_v4_looming.json` [code/data].

Motor channels:

| Output | Neurons (v5 counts) | Formula | Body receives |
|---|---|---|---|
| forward_drive | "forward" group (59) | `max(0.1, tanh(mean_Hz / 40))` | CPG amplitude `0.6 + 0.4 * forward` |
| turn_drive | "turn_left" (136) minus "turn_right" (160) | `tanh((L - R) / 40)` | positive values scale the left legs by `1 - 0.3 * turn`, negative values the right legs |
| step_frequency | "rhythm" (25) | `1 + 1.5 * tanh(mean / 40)` | CPG frequency `12 Hz * f`, clipped 2-30 Hz |
| stance_gain | "stance" (25) | `1 + 0.5 * tanh(mean / 40)` | joint magnitude multiplier |

Source: `bridge/descending_decoder.py:57-65`, `bridge/locomotion_bridge.py:57-77`, `data/decoder_groups_v5_steering.json` [code/data]. Rate is spike count in the 20 ms window divided by the window (`bridge/brain_runner.py:294-303`), so one spike in one neuron reads as 50 Hz; the group mean hides that.

- **Timing.** Brain window 20 ms (earlier 10 ms), 200 body steps of 0.1 ms per brain step, so brain time equals body time. `bridge/config.py:24-26`. State is carried by keeping one Brian2 `Network` alive and calling `net.run(20 ms)` repeatedly; rates are changed with `PoissonGroup.rates = ...` between calls. `bridge/brain_runner.py:284-296` [code].
- **Rewiring control in one line.** `post_idx = rng.permutation(post_idx)` before connecting. `bridge/brain_runner.py:254-259` [code]. Because the multiset of targets is unchanged and weights stay attached to their presynaptic neuron, this preserves out-degree, in-degree, each neuron's sign and the weight distribution. It can create duplicate edges and self-connections. The paper's topology experiment uses a second method, degree-preserving edge swaps with 5x edge-count iterations (`PAPER_DRAFT.md` section 4.7) [claim].
- **Looming result.** 200 Hz on one side's [[LPLC2]]: turn drive +0.364 (loom left) and -0.748 (loom right), control -0.181; shuffled graph escape index 0.053 against 1.112. The left/right asymmetry is attributed to unequal group sizes (174 against 146 DNs). `PAPER_DRAFT.md:88-104` [claim]. A decoder built from unequal left and right groups has a built-in bias.
- **Negative result, LIF nerve cord.** MANC VNC (13,101 neurons, 1.9 M synapses) as adaptive LIF: no flexor/extensor alternation in any of 41 configurations (adaptation 0.3-8.0 mV, synaptic tau 5-100 ms, tonic drive 0.5-3.0 mV, half-centre inhibition scaled up to 20x); best flex/ext correlation +0.36 (wanted negative). `PAPER_DRAFT.md:301` [claim].
- **Rate-model nerve cord.** `tau dR/dt = -R + f(W_exc R(t) + W_inh R(t-d) + I - A)`, `f(x) = max(cap * tanh(a/cap * (x - theta)), 0)`; defaults tau 20 ms, a 10, theta 3, cap 200 Hz, weights 0.005 per synapse with inhibition x2, row-sum normalisation to 0.6, adaptation tau 30 ms b 0.25, inhibitory delay 3 ms, Gaussian noise sigma 0.5 "prevents fixed-point convergence: without noise, the network settles to static rates after ~2 s", dt 0.5 ms, about 1,600 steps/s. `bridge/vnc_firing_rate.py:86-165` [code]. Claimed: anti-phase on 4 of 6 legs (`README.md`) [claim]. Every one of these constants is hand-set; the `pugliese_exact()` preset (weights 0.03, no normalisation, no adaptation) exists alongside, `:167-184`.
- **Negative result, learning.** A 2,314-neuron recurrent policy masked by MANC topology, trained with evolution strategies, learns no faster and no better than Erdos-Renyi or degree-preserving-shuffled masks of the same density. `PAPER_DRAFT.md:247-270` [claim]. Agrees with our doc section 5.4.

### Design ideas

- **Copy:** the four dataclasses in one import-only module (`BodyObservation`, `BrainInput`, `BrainOutput`, `LocomotionCommand`), with the rule "no module imports from any other bridge module except through these types". `bridge/interfaces.py:1-48`. `BrainInput` and `BrainOutput` are just `(neuron_ids, firing_rates_hz)`; the encoder and decoder are pure functions of those. That makes a fake brain trivial and makes ablation-at-the-readout a one-liner (which is also how they fooled themselves, see above).
- **Copy:** `LocomotionCommand` carries `step_frequency` and `stance_gain` as multipliers next to forward and turn. For a legged robot with its own gait controller these are natural extra fields on our `Walk`.
- **Copy:** population files generated by a script and versioned as JSON (`decoder_groups_v2` to `v5`, `channel_map_v3`, `v4`), so an experiment names the exact population set it used.
- **Avoid:** selecting readouts by "what responds" and then testing on the same graph. A catalog entry should be fixed by annotation and literature before any simulation.
- **Avoid:** unequal left and right group sizes in a left-minus-right decoder.

---

## erojasoficial-byte--fly-brain

What it is: FlyWire v783 through Eon's PyTorch LIF port on CUDA, FlyGym NeuroMechFly body with `HybridTurningController` (CPG), plus hand-written flight, grooming, feeding, song and two-fly modes, always-on Hebbian plasticity and a "consciousness index". MIT. A hobby project with a self-published paper; the docstring claim "no hand-coded rules" (`fly_embodied.py:6-7`) is contradicted by the bridge code.

### Missed

- **Hearing and antennal touch through Johnston's organ subtypes.** JO-E and JO-C types for touch (`JO-E`, `JO-EDC`, `JO-EDM`, `JO-EDP`, `JO-EV`, `JO-EVL`, `JO-EVM`, `JO-EVP`, `JO-C`, `JO-CA`, `JO-CL`, `JO-CM`), JO-A and JO-B for sound, selected by exact `cell_type` in the FlyWire annotation table, split by `side`. `somatosensory.py:50-57`, `:153-165` [code]. Our `TILT` uses JO-CE only; we have no sound or touch channel.
- **Smell, per antenna.** ORN_DM1 (Or42b, food) and ORN_DA2 (Or56a, geosmin) by `cell_type`, split by `side`. `olfactory.py:103-124` [code].
- **Grooming as an action** read from aDN1 (two cells). **Flight** triggered by the Giant Fiber. `brain_body_bridge.py:57-59`, `flight.py:64` [code].
- **Several flies at once**, each with its own brain and weight file. `two_flies.py:633-639` [code].
- **A physics watchdog with rollback.** Snapshot `qpos` before every step; after the step check `qacc` and `qvel` for NaN, Inf, or magnitude above 1e10 / 1e8; on divergence `mj_resetData`, restore the snapshot, zero velocities; give up after 20 resets. `two_flies.py:467-527` [code]. The single-fly loop instead skips the step and aborts after 50 consecutive errors, `fly_embodied.py:816-821`. A lockstep adapter for a physics simulator needs something like this.
- **Minimum dwell time on behaviour modes.** A mode change is ignored until the current mode has lasted 0.3 s. `brain_body_bridge.py:582-583`, `:601-606` [code]. Our `ESCAPE` event has no refractory or dwell.
- **Weight persistence.** Synaptic values saved to `data/plastic_weights.pt` on exit and reloaded on start. `brain_body_bridge.py:364-373`, `:400-403` [code]. This is the only checkpoint in any of the six projects, and it does not include membrane state.

### Misunderstandings

- **The brain runs 100 times slower than the body in simulated time.** Body timestep 0.1 ms (`fly_embodied.py:336`), and one 0.1 ms brain step per 100 body steps (`BRAIN_RATIO = 100`, `:518`, `:729-730`). The comment says "10Hz neural update"; it is one brain step per 10 ms of body time. The DN decoder's "50 ms" window is 500 brain steps (`brain_body_bridge.py:491-493`), which spans 5 s of body time. So a DN "rate" here is spikes per brain-second, while the body has moved through 100 times as much time. Any gain or threshold from this project is tied to that dilation and does not transfer.
- **Much of the behaviour bypasses the brain.** The bridge triggers escape directly from contact force above 35 N-units, from standing on a bitter zone, and from repulsive odor above 0.3 ("bridge-level backup"), and adds odor attraction to the turn with gain 10 and sound orientation with gain 0.3, all computed from the environment, not from neurons. `brain_body_bridge.py:565-567`, `:664-669`, `:679-682`, `:721-725` [code]. [[MN9]] (the proboscis motor neuron) is added to forward drive at half weight as "feeding approach", `:631-635`, which has no anatomical basis.
- **Retinotopy is fake.** Ommatidia are mapped to neurons by sorting root IDs and slicing evenly. `visual_system.py:291-303` [code]. Left and right are right; position within the eye is arbitrary.
- **Eon's PyTorch port is not Shiu's model.** (a) Poisson spikes are scaled by 250 and passed through the synaptic path, `wScale * (spikes_input + weighted_spikes)`, so they reach `g` after the 1.8 ms delay, not `v` (`code/run_pytorch.py:184-191`). (b) Poisson-driven neurons keep their refractory period. (c) Refractoriness is implemented only as a gate on input reaching the conductance, `delay_buffer[:, 0, :] * refrac`; `v` keeps integrating (`:85-91`, `:154-163`). (d) Forward Euler, `g * (1 - dt/tau)`. [code]. Our doc section 4.2 says "input that arrives while the target neuron is refractory is dropped": true for this port and for Xenova's kernel, but see the NeuroFly section for what the Brian2 original does.
- **Always-on Hebbian plasticity is presented as "inherent neural tissue property".** `dW = 1e-4 * pre * post * sign - 1e-7 * W` every 10 brain steps over all 15 M synapses, clamped to 3x the original magnitude, persisted between runs. `brain_body_bridge.py:28-30`, `:385-398` [code]. Runs are therefore not reproducible from a seed, and results depend on the history of earlier runs.

### Details

Sensory channels (all Poisson rate through the port's `g` path; `set_sensory_rates` takes the element-wise maximum with whatever rate is already set, `brain_body_bridge.py:432-448`):

| Channel | Physical quantity | Neurons | How selected | Formula | Per side |
|---|---|---|---|---|---|
| vision (default path) | per-ommatidium darkness against the mean of both eyes | T2 and T2a | `cell_type` exact, FlyWire annotations | `contrast = clip((mean - b) / max(mean, 0.05) - 0.3, 0, 1)`; rate `120 Hz * contrast` | yes (eye), fake position |
| touch | max contact-force magnitude over 3 legs of one side | JO-E, JO-C subtypes | `cell_type` exact | `250 Hz * clip((F - 0.3) / (10 - 0.3), 0, 1)` | yes |
| sound | virtual source: amplitude, distance, frequency | JO-A, JO-B | `cell_type` exact | `att = amp / (1 + (d / 40 mm)^2)`; `eff = att * (0.6 * exp(-0.5 * ((f - 200) / 80)^2) + 0.4)`; side weight `0.5 +/- 0.4 * sin(angle)`; `200 Hz * eff * weight`, capped 200 | yes |
| taste | number of feet (z < 0.5 mm) inside a floor zone | sugar GRNs (21 IDs), bitter GRNs (42 IDs) | hard-coded root IDs from Shiu's notebook | sugar `200 Hz * min(n/2, 1)`, bitter `250 Hz * min(n/2, 1)` | no |
| smell | concentration at each antenna, antennae 2.0 mm either side of midline ("exaggerated", real about 0.15 mm) | ORN_DM1, ORN_DA2 | `cell_type` exact | `c = amp / (1 + (d / spread)^2)`; if `c > 0.02`: `180 Hz * min(c, 1)` (DM1), `250 Hz * min(c, 1)` (DA2) | yes |
| keyboard presets | on/off | sugar 21 @ 200 Hz, P9 2 @ 100 Hz, [[LC4]] 104 @ 200 Hz, JO 188 @ 300 Hz, bitter 41 @ 200 Hz, Or56a 39 @ 250 Hz | hard-coded IDs | fixed rate | no |

Sources: `visual_system.py:41-47`, `:331-368`; `somatosensory.py:85-97`, `:173-265`; `gustatory.py:63-67`, `:117-138`; `olfactory.py:69-79`, `:157`, `:218`; `brain_body_bridge.py:80-271` [code].

Motor channels (rate = spikes in a 500-step sliding window / window; "normalised" = `min(rate / 200 Hz, 1)`; `brain_body_bridge.py:488-547`):

| Output | Neurons | Formula | Body receives |
|---|---|---|---|
| forward | P9 L/R, oDN1 L/R (4); [[MN9]] L/R (2) | `mean(P9, oDN1) + 0.5 * mean(MN9)` | part of left/right CPG drive |
| turn | [[DNa01]] L/R, [[DNa02]] L/R | `(DNa01_L - DNa01_R) + 0.5 * (DNa02_L - DNa02_R)` plus the bypass terms | `left = clip(fwd * (1 + turn) - back, -0.5, 1.5)`, `right = clip(fwd * (1 - turn) - back, -0.5, 1.5)` into `HybridTurningController` |
| backward | MDN (4) | mean | subtracted from both drives |
| escape | Giant Fiber (2) | mean normalised > 0.3 (60 Hz) | mode "escape": speed 1.3, turn `4.0 * threat_asym`, where `threat_asym` comes from [[LPLC2]] + 0.5 * [[LC4]] population spike fractions left against right, falling back to the T2 input asymmetry |
| flight | Giant Fiber (2) | mean normalised > 0.06 (12 Hz), 3 s cooldown after landing | scripted: external force on the thorax (lift 1.4 mg at takeoff), orientation overwritten in `qpos` each step |
| groom | aDN1 (2) | mean normalised > 0.02 (4 Hz) | scripted 4 Hz front-leg oscillation |
| feed | [[MN9]] (2) | mean normalised > 0.05 (10 Hz) | drives zero, proboscis joint set to 1.0 |

Sources: `brain_body_bridge.py:37-74`, `:561-563`, `:609-731`; `flight.py:36`, `:64`; `fly_embodied.py:82-104`, `:773-793` [code]. Mode priority is escape, grooming, feeding, walking.

- **The non-spiking visual system, their record.** The module was written to inject every layer (R1-R8 `20 + 180 * b` Hz, L1 on `1 - b`, L2 on `b`, [[Mi1]] tonic 100 Hz, Tm1/Tm2 up to 80 Hz, T2 up to 120 Hz). The current code injects T2 only, "because the Poisson scale factor (250x) causes widespread network noise that activates GF regardless of visual stimulus". The header states the cause as a "50x scale mismatch between Poisson stimulation (amp=250) and network spikes (amp=1), making multi-layer synaptic propagation impossible". `visual_system.py:16-24`, `:331-341` [code comments]. T2 to [[LC4]] to Giant Fiber is left to the connectome. Vision is processed once per 1000 body steps (100 ms), `fly_embodied.py:519`.
- **Model parameters** as in Shiu: tauSyn 5 ms, delay 1.8 ms, rest/reset -52 mV, threshold -45 mV, tauMem 20 ms, refractory 2.2 ms, `scalePoisson` 250, `wScale` 0.275, dt 0.1 ms. `code/run_pytorch.py:35-48` [code]. No measure against runaway or silence other than the T2-only decision.

### Design ideas

- **Copy:** `set_stimulus` (replace everything) against `set_visual_rates` (overwrite a subset) against `set_sensory_rates` (maximum with what is there). Three merge policies for inputs that share neurons. Our `Brain.drive` and `Brain.fire` key inputs by `(population, side)` and replace; two channels that share a population (our `CAMERA` and `LOOMING` both drive [[LPLC2]] and [[LC4]]) overwrite each other silently. A merge rule (sum, max, last) should be explicit.
- **Copy:** registering named populations for monitoring next to the DN readout (`register_population`, `brain_body_bridge.py:470-481`), so a decoder can read [[LPLC2]] left against right to give an escape a direction even though the Giant Fiber is not directional.
- **Avoid:** thresholds on a rate normalised by an arbitrary 200 Hz; write thresholds in Hz.
- **Avoid:** plasticity that is on by default and persisted between runs.

---

## closed-loop-fly

What it is: MaleCNS v1.0 full graph (166,700 neurons, 25,582,938 connections, 124,177,617 synapses) as Xenova's Shiu-style LIF on WebGPU, with AbijahKaj's fitted rate model of the optic lobe (65,799 units) as the visual front end, joined by body ID. The body is a rigid-body cartoon fly in flight (yaw, speed, cosmetic roll; no legs used). MIT code, CC-BY data. One commit, written by an AI agent in four days against a written plan with acceptance criteria. It is the most self-critical of the six: it retracts two of its own headline results in `docs/followups.md`.

### Missed

- **The readout artefact (direct hit on our decoder design).** See "The readout artefact and the gate" below. Our `Action.decode` docstring plans "a slow baseline of about 4.5 s, a dead band"; a baseline-subtracted left-minus-right readout turns a silent pair into a standing turn command.
- **A haltere channel and why it is dangerous.** 205 haltere afferents (`subclass = haltere`: 56 `vnc_sensory` + 149 `sensory_ascending`, sided by `rootSide`), driven by yaw rate at 2 mV/ms per rad/s capped at 3 mV/ms. With left afferents driven for leftward rotation the loop locks into a 2 rad/s spin (drift -3,352 degrees in 30 s). `src/loop.js:57`, `:68-72`; `docs/phase5.md:18-22`; `docs/recon.md:368` [code/claim]. This independently reproduces the Strandbeest finding in our doc section 6.4 that feeding the gyroscope into haltere cells creates positive feedback.
- **Flight and wing outputs.** DNg02 (29 cells, 15 L / 14 R), wing motor neurons (`subclass = wm`, 67), haltere motor neurons (`hm`, 16), wing steering motor neurons by type name (`b1 MN`, `b2 MN`, `b3 MN`, `i1 MN`, `iii3 MN`). `src/worker.js:428-446` [code]. Our catalog has no flight action.
- **Recurrence-off as a third control.** A `silenced` flag: spikes are counted but never delivered. `src/brain/brain.js:87` [code]. Cheaper than rewiring, and it separates "the injected neurons themselves" from "anything the network added".
- **Muting by current instead of by deleting edges.** `mute` puts -50 mV/ms on every neuron of chosen superclasses or body IDs through the ordinary input path. It needs no kernel support, is reversible, and composes with other inputs. `src/worker.js:149-157`; `DECISIONS.md:245-254` [code]. Our `Brain.silence` is documented as zeroing connections, which is a graph edit and cannot be undone cheaply mid-run.
- **Named whole-region ablations:** bridge-off, recurrence-off, central-brain-silenced (37,229 cells, every `cb_*` superclass), haltere-off, neck-cut (all 1,332 descending neurons), decapitated (143,828 cells). `docs/ablations.md:5-13`, `:23-33` [claim]. Note 1,332 descending neurons here against the 1,314 quoted from Strandbeest in our doc section 3.1; the two graphs have the same 166,700 neurons, so one of the counts uses a different superclass filter.
- **Reset with a generation counter**, so frames from before a reset are discarded when they arrive late. `src/worker.js:163-173`, `src/loop.js:113-115`, `:194` [code]. Needed as soon as stepping is asynchronous.
- **Rest capture as a calibration phase.** Readout rest levels are accumulated while the fly hovers and frozen by `captureRest()`; the bridge's own rest is captured after the optic model's 2.5 s warm-up. `src/motor/readout.js:61-79`, `src/worker.js:405-410` [code]. Their first cruise run captured rest while the motor was already on, "which turned the fly during its own calibration second" (`docs/phase5.md:37-38`) [claim].
- **Per-frame telemetry** of wall time split into optic and LIF, spikes per frame, and the gate value. `src/loop.js:127-129` [code]. Spikes per frame is their storm detector: about 33,000 spikes/s is normal, above 1,000,000 per 1.5 s is a storm (`docs/followups.md:177-181`).
- **A backend parity check at every start.** A 257-neuron fixture is stepped 4,800 ticks on CPU and GPU and compared before the real graph is used (max |dv| 5.7e-5 mV). `src/worker.js:111-120`; `docs/phase1.md:57` [code/claim].
- **A heading sense.** The central-complex compass is complete in MaleCNS (EPG 46, PEN 42, delta7 42, PFL3 24, 282 ring neurons, 156 TuBu, 1,009 MeTu) and PFL3 reaches [[DNa02]] with 356 + 380 synapses. `docs/followups.md:323-332` [claim]. It is unusable in the unmodified model (see Details), but it is where a magnetometer or absolute-heading port would go.

### Misunderstandings

- **Steady current, not a Poisson rate, is the right primitive for closed-loop input; and the units need care.** Their "current" is in mV/ms. Each 0.1 ms tick adds `I * dt` to `v` when the neuron is not refractory; a constant `I` settles at `I * tau_m` above rest, so threshold current is `7 mV / 20 ms = 0.35 mV/ms`. `src/brain/inject.js:4-18` [code]. Their reason for not using the Poisson path: "it forces one spike per event (68.75 mV kicks) and removes the refractory period, so it is a rate clamp" (`DECISIONS.md:137-140`). Our `Brain.drive(population, mv)` "hold a steady depolarisation" is the same thing if `mv` means `I * tau_m`, i.e. `mv / 200` added per 0.1 ms step. That should be written down, because the Strandbeest caps then translate as follows (my arithmetic from their closed form `T = 2.2 ms + 20 ms * ln(I*20 / (I*20 - 7))`, `src/brain/inject.js:22-33`): 7 mV is threshold, 15 mV is about 68 Hz for an isolated cell, 30 mV is about 133 Hz. A 180 Hz Poisson preset corresponds to 2.27 mV/ms, i.e. 45 mV (`docs/phase1.md:29-31`).
- **Poisson-driven neurons lose their refractory period only while driven.** In Xenova's kernel `until = t + (rates[i] > 0 ? 0 : 22)`, evaluated at each spike. `src/brain/brain.js:119` [code]. In the Brian2 projects the refractory period is zeroed once at build for every neuron in the input set. Our `Brain.fire` says "hold Poisson input at a rate until replaced"; the kernel has to pick one of these, and it changes rates (our doc 4.2 notes a 17% error from it).
- **[[DNa02]] is used here as a flight steering readout only as a labelled deviation.** The published flight code is the DNg02 population ([[Namiki 2022|Namiki et al. 2022]]). In this model DNg02 never lateralises: direction-selectivity index 0.00 to 0.08 against a 0.3 target, at every bridge gain and tonic drive. [[DNa02]] lateralises in every run because HSS reaches it directly (36-47 synapses). `docs/phase3.md:63-99`, `docs/phase4.md:41-56` [claim]; `src/motor/readout.js:20-30` [code]. For our walking robot [[DNa02]] left minus right is the right choice and this project supports it; it also shows which upstream port drives it best (HS, see Details).
- **Monoamine sign is a network-wide excitability knob.** Xenova's data file gives 0 to the 541 [[dopamine]], [[octopamine]] and [[serotonin]] cells; the worker sets them to +1 at load (`src/worker.js:100-103`) [code]. With them at 0, [[DNa02]] rests at 2/3 Hz instead of 13/12 Hz and DNg02 drops from about 21 to about 14 Hz under HS drive (`docs/followups.md:30-31`, `:45-47`) [claim]. [[histamine|Histamine]] (7,891 cells, including photoreceptors) and unknown (3,177) stay at 0 in Xenova's graph; AbijahKaj uses [[histamine]] -1 (`docs/recon.md:41-45`, `:333-336`) [claim]. Our `Model` has per-type `sign_overrides` but no transmitter-to-sign table; this is the first thing a preset needs.
- **Float accumulation order makes backends diverge after about 36 ms.** CPU sums deliveries sequentially in float32; the GPU sums integer synapse counts atomically and multiplies by 0.275 once. Per-neuron spike counts are identical for 36 ms and then differ; population totals stay matched. `docs/phase1.md:64-77` [claim]. Our doc section 11.3 says "use integer weights where bit-identical results across backends matter"; the corollary is that the CPU reference must also accumulate integers per tick and scale once, or no two backends will agree beyond a few tens of milliseconds.
- **"One run is one sample."** The loop is chaotic. A flight-gain setting that gave +9 degrees drift once gave +175 degrees in two replicates (`docs/followups.md:239-254`). Whether a stimulus decays or tips the network into sustained activity depends on the tick at which it starts, because the Poisson generator is a hash of (neuron, absolute tick, seed) (`docs/phase1.md:79-87`). And all "replicates" from the same reset state on the deterministic GPU kernel are identical, so replicates need varied warm-up lengths (`docs/followups.md:448-449`) [claim]. Any acceptance test of ours must run several realisations.
- **Adaptation is not a fix for runaway activity.** One threshold-shift variable per neuron (+`inc` mV per spike, decay 300 ms): at 0.5 mV per spike storms stop (340,000 spikes per 1.5 s against 1.2 million) but [[DNa02]]'s response to HS falls from 26/6 Hz to 11/7; at 0.1 mV the response survives and the storm is only trimmed; "there is no strength that does both jobs". `docs/followups.md:265-309` [claim]; `src/brain/brain.js:29-32`, `:78-79`, `:120` [code]. This matches the Strandbeest report in our doc 5.2 (adaptation releases the state but cuts the feeding response to a third) and argues against `adaptation="uniform"` as a default.

### Details

**The readout artefact and the gate** (the question about the last commit).

The turn readout is `diffRaw = ((L - restL) - (R - restR)) / (L + R + floor)` with `floor = 5 Hz`, then `turn = clamp(-turnSign * turnGain * diffRaw, +/-0.5)` with a 50 ms first-order lag. `src/motor/readout.js:98-115` [code]. When both [[DNa02]] populations go silent (`L = R = 0`), `diffRaw = -(restL - restR) / floor`. With the measured rest of 13.2 / 12.3 Hz and turn gain 2 that is a fixed command of +0.34 (yaw right) out of a maximum 0.5. Silence became a turn.

What it corrupted:

- Ablations that silence the readout (recurrence-off, neck-cut, decapitated) all "spun" identically at -2,256 degrees in 20 s (`docs/ablations.md:9-13`, `:39`).
- The published "haltere feedback cuts drift 30x" (1,064 to 35 degrees). Mechanism found afterwards: at large yaw rates the right haltere afferents silence both [[DNa02]] sides, the silent pair became a fixed right command, and that happened to oppose the standing left drift. `docs/followups.md:54-112` [claim].
- The published "vision matters" contrast (bridge-off drift 67 degrees against 11 intact).

The gate: scale the turn by `gate = min(1, (L + R) / (restL + restR))`, so the command fades as the evidence disappears and is unchanged at or above rest activity. `src/motor/readout.js:102-103`; an optional `recenterTau` lets the rest levels follow the rates with a time constant (10 s was tested). Added opt-in on 2026-09-07, default-on in the last commit (`gate: 1`, `src/motor/readout.js:45`; `DECISIONS.md:351-365`).

With the gate (`docs/followups.md:122-159`, `:479-487`) [claim]:

| Condition | Original readout | Gated | Gated, re-centring 10 s |
|---|---|---|---|
| intact | -10.9 deg, 0 collisions | +203.6 deg, 1 | +107.5 deg, 0 |
| bridge-off (no vision) | -67.4 deg | +187.7 deg | +73.7 deg |
| haltere-off | -342.2 deg | -5.1 deg | +54.2 deg |
| readout silent (recurrence-off, neck-cut, decapitated, central brain silenced) | -1,608 to -2,256 deg | -2.3 deg, straight | n/a |

Their conclusion: "the loop has no real stabiliser"; intact and vision-off differ by 16 degrees out of 200; re-centring halves drift, so about half of it is the rest asymmetry wandering after calibration. `HANDOFF.md` state paragraph [claim].

The LIF throughput test in the same commit: Xenova's GPU kernel submits each 200-tick batch as ten command encoders of 20 ticks. One encoder of 200 ticks was 27% slower (103.4 against 81.4 ms per frame on an RTX 3070), because the driver overlaps preparation of the next encoder with execution of the current one. Reverted. `docs/followups.md:491-509` [claim]. This qualifies our doc section 11.5 ("encode all substeps of a tick in one GPU submission"): one submission, yes, but several command buffers.

**Channel tables.**

Sensory:

| Channel | Physical quantity | Neurons (count) | How selected | Signal | Per side |
|---|---|---|---|---|---|
| eye | luminance at 1,771 column directions (879 L, 892 R), six 48x48 px cube faces | none directly: feeds the rate model's 5,327 lamina cells L1/L2/L3 | column table from the optic graph | Weber adaptation `stim = min(1.5, 0.5 * lum / mean_1s)`; `tau dV/dt = -V + 0.776 + 0.99 * stim`, tau 19.6 ms; `r = max(0, V)`; then `ext[L1] = -1.657 r`, `ext[L2] = -1.617 r`, `ext[L3] = -0.314 r` | yes |
| bridge (vision into the LIF) | rate-model output of HS, [[LC4]], [[LPLC2]] | HSE/HSN/HSS (6), [[LC4]] (126), [[LPLC2]] (185): 317 cells; option "inputs" = all 1,114 lobula-plate tangential and looming cells | type name regex, matched by body ID | current `= 2 * typeGain * max(0, r - rest)` mV/ms, rate-model `r` in 0 to 5, rest captured after warm-up | by cell |
| haltere proxy (off by default) | body yaw rate | 205 haltere afferents | `subclass = haltere`, `rootSide` | `min(3, 2 * max(0, +/-yawRate))` mV/ms; the page default is sign +1 (`src/loop.js:57`), every reported run uses -1 (left afferents for rightward rotation) | yes |
| flight-state tonic | constant | DNg02 (29) | type regex `^DNg02` | 0.4 or 0.5 mV/ms held (threshold is 0.35) | no |
| wingbeat CPG (opt-in, "fitted stage") | 200 Hz clock, yaw rate | wing steering MNs; haltere afferents | body-ID JSON | time-averaged pulses: MN `0.8 mV/ms * 2/50`; afferent `1.5 mV/ms * 1/50 * (1 +/- clamp(0.1 * yawRate * sign))` | yes |

Sources: `src/eye/photoreceptor.js:15-58`, `src/worker.js:48`, `:384-419`, `:450-453`, `src/loop.js:57`, `:68-72`, `src/motor/wingbeat.js:24-93`, `docs/recon.md:233-249` [code/claim].

Motor (rate = per-neuron exponential moving average of batch spike counts, tau 20 ms, then group mean; `src/brain/rates.js:17-23`, `src/worker.js:469-473`):

| Output | Neurons | Formula | Body receives |
|---|---|---|---|
| turn (default source in code) | DNg02 L/R | see artefact section; `turnSign = +1`, gain 1 (20 was tried) | does not steer in practice |
| turn (used for every closed-loop result) | [[DNa02]] L/R (1 cell each) | same formula, gain 2, floor 5 Hz, max 0.5, lag 50 ms, gate on | `left = mean + turn/2`, `right = mean - turn/2`, clamped 0 to 1 |
| turn ("steering", opt-in) | b1, b2, b3 against i1, iii3, per side | `(agonists/3 - antagonists/2)` left minus right, rest-subtracted, same gate | same |
| thrust | wing MNs (67) | `baseAmp + thrustGain * (wing - rest) / (rest + 5)`; `thrustGain = 0`, `baseAmp = 0.5` hover or 0.7 cruise | constant in practice |
| body | wing amplitudes | `thrust = 6 * (mean - 0.5)`, `yawTorque = -16 * (left - right)`, `bank = -(left - right)`, `sideForce = 8 * (left - right)`; yaw damping 4, drag 1.5, max speed 6, 1 ms physics substeps | rigid body |

Sources: `src/motor/readout.js:20-47`, `:80-117`; `src/motor/wings.js:6-12`; `src/world/fly.js:7-33`; `src/loop.js:48`, `:84` [code]. Forward motion does not come from the brain at all: thrust is a constant base amplitude.

For reference, Xenova's upstream walking controller (per `docs/recon.md:155-178`, upstream code not in our clone) [claim]: walk = mean of {[[DNp09]], [[DNg100]], [[DNg97]]} per side, turn = mean of {[[DNa02]], DNa11, [[DNg13]]} per side, reverse = MDN (4 cells, body IDs 10763, 11288, 11332, 12348), escape = [[DNp01]] (10001 R, 10010 L); exponential average 80 ms; `walking = max(0, (wl + wr)/2 - 6 Hz)`, `reverse = max(0, MDN - 25 Hz)`, `turn = max(0, tl - 15) - max(0, tr - 15)`; `speed = 8 * tanh(walking/30) - 4 * tanh(reverse/90)` mm/s; `yawRate = 3.8 * tanh(turn/45)` rad/s with 40 ms lag; `escape > 100 Hz` triggers a scripted takeoff. Presets: Walk = LC9 both sides (219 cells), Left/Right = LC9 + [[DNa02]] on one side, Fly = [[LC4]] both sides (126), 180 Hz, envelope 80 ms hold then 180 ms decay.

**Timing.** Scene frame 1/60 s; the rate model takes four 4 ms Euler substeps per frame; the LIF runs 160 ticks of 0.1 ms per frame in one batch with the bridge current held at the rate model's end-of-frame value ("rate hold per frame"); body physics 1 ms substeps. The scene advances only when the worker has returned the previous frame, so neural time equals scene time regardless of wall clock (lockstep). `src/loop.js:26`, `:48`, `:131-145`; `src/worker.js:182-258`; `DECISIONS.md:200-203`, `:229-234` [code]. Not real time: 0.156x with the rate model on CPU, 0.20x on GPU, RTX 3070; the LIF alone is 81 ms per 16 ms frame (`docs/followups.md:201-217`). LIF alone: 0.30x silent, 0.24x active at 100-tick batches; JavaScript CPU backend 0.10x (`docs/phase1.md:89-96`) [claim]. Per-substep coupling (one GPU readback per 4 ms) cost 213 ms per frame, 0.08x. State lives in GPU buffers between batches; the only readback per batch is the per-neuron spike-count array (667 KB).

**Kernel facts** (JavaScript reference, `src/brain/brain.js`) [code]:

- Exact exponential update: `v = rest + (v - rest) * EM + g * C`, `g *= ES`, `EM = exp(-dt/tau_m)`, `ES = exp(-dt/tau_s)`, `C = tau_s / (tau_m - tau_s) * (EM - ES)` (`:15-17`, `:76-77`). Not forward Euler.
- Order within a tick: decay and threshold test, then delivery of spikes queued 18 ticks earlier (skipped for refractory targets), then Poisson kicks, then injected current, then reset of the neurons that crossed threshold (`v = rest`, `g = 0`) (`:63-126`).
- Delay queue is 19 lists of spiking neuron indices (`:40`, `:85`, `:123-124`).
- Active set: a neuron is dropped only when `v === rest && g === 0` exactly, "no epsilon cutoff" (`:65-73`).
- Fired list is sorted to keep the float accumulation order of the dense reference (`:84`).
- Poisson: counter-based hash of (index, tick, seed), same on CPU and GPU, kick 68.75 mV into `v` (`:99-106`).
- GPU memory about 225 MB; needs a storage-buffer binding of at least 103.7 MB (`docs/recon.md:135-147`) [claim].

**Population facts for MaleCNS** (annotation columns `superclass`, `subclass`, `somaNeuromere`, `exitNerve`, `class`, `rootSide`; `docs/recon.md:349-371`, from `bench/annotations.py` output) [claim]:

- Motor neurons, 815 total: `vnc_motor` leg `fl`/`ml`/`hl` = 135/116/130 (381; fl 68 L + 67 R, ml 58 + 58, hl 66 + 64), wing `wm` 67, haltere `hm` 16, neck `nm` 24, abdominal `ad` 214, `xm` 6; `cb_motor` 107 (proboscis/pharynx `pm` 67, neck 20, antenna 13, `rm` 7). This reproduces our 815.
- Leg motor neuron types are muscle names (`Ti flexor MN`, `Tr extensor MN`, `Fe reductor MN`).
- Sensory: haltere 205; campaniform sensilla 175; chordotonal organ 403; hair plate 112; leg 858 + leg bristle 688.
- Counts: [[LC4]] 126 (71 L, 55 R), [[LPLC2]] 185 (94 L, 91 R), HS 6, DNg02 29, DNp01-06 12, MDN 4, LC9 219.
- Sign census: [[acetylcholine]] 103,720; [[GABA]] 22,069; [[glutamate]] 29,302; [[histamine]] 7,891; unclear 3,177; monoamines 541.

**Which upstream port drives [[DNa02]].** Three left HS cells at 1.5 mV/ms with nothing else driven: [[DNa02]] 24.4 / 13.8 Hz against 2.8 / 6.8 without (`docs/phase3.md:81-88`). Under a rotating drum the injected HS cells fire 118-175 Hz on one side and about 0 on the other, and the closed loop follows the drum with correlation 0.84 and 0.98 (`docs/phase4.md:44`) [claim]. HS is not in our catalog; our optic-flow channel drives T4/T5 and [[LLPC1]].

**Looming.** Sphere from -45 degrees at 2 units/s, bridge gain 2: [[LC4]] 232 Hz, [[LPLC2]] 145 Hz, [[DNp01]] 207 Hz peak (241 Hz at gain 4), DNp01-06 149 Hz. `docs/phase3.md:51-61` [claim]. Xenova's Poisson preset on [[LC4]] gives [[DNp01]] 300 Hz at 30 ms. The fly then rolls 25 degrees but with the same sign for both approach sides: the Giant Fiber gives no direction (`docs/phase4.md:52-54`).

**Runaway.** With no drive the model is silent. Driving the two AN07B004 cells (DNg02's largest excitatory input, 1,193 synapses) at 0.5 mV/ms or more gives a storm of over a million spikes per 1.5 s in which [[DNa02]] reads zero (`docs/followups.md:161-187`). Bridge gain 4 saturates HS at 175 Hz. "Gain 2 drives the network into Xenova's known sustained-activity regime (9,000 spikes per 10 ms by 500 ms)" (`docs/phase1.md:49-50`) [claim]. Their only countermeasures are small gains, rest subtraction on the bridge, and the optional adaptation term.

**Compass.** A 300 ms pulse on a six-cell EPG wedge with uniform tonic drive: below 0.32 mV/ms the ring is silent when the pulse ends; from 0.33 mV/ms activity persists but always at 52-55 degrees regardless of where the pulse was (tested at 0, 180 and -90 degrees). "A fixed point ... not a continuous attractor"; the usable window is "a few hundredths of a millivolt per millisecond wide and contains no bump". Also, nothing the loop carries reaches the compass within two hops (halteres, HS, [[LC4]], [[LPLC2]] all zero), and the fitted optic model has no MeTu cells. `docs/followups.md:317-389` [claim].

### Design ideas

- **Copy:** an API keyed by dataset body ID, not kernel index: `inject {bodyIds, values}` (mV/ms, held until changed), `inject {clear}`, `watch {bodyIds}`, `rates {bodyIds}`, `mute {superclasses | bodyIds, current}`, `reset {generation}`. `src/worker.js:1-12` [code]. This is the surface our `Brain` exposes, with two additions worth taking: `watch` (a standing subscription returned with every step) and muting by superclass.
- **Copy:** "inject, don't clamp" as the default input semantics, with the reasons in `DECISIONS.md:55-61`: the downstream network still sees the LIF's own version of the cell, and input-on against input-off is a clean A/B.
- **Copy:** labelling. Every hand-set constant is tagged where it is defined ("FITTED STAGE: every constant here is hand-set, not from the connectome", `src/motor/wingbeat.js:4-7`; "DEVIATION", `src/motor/readout.js:22-25`). Our `Evidence` enum has VALIDATED / REPORTED / PROPOSED for pathways; it has nothing for "this number is hand-set", which is a different axis and applies to every gain.
- **Copy:** every phase has a bench script that prints numbers and a written acceptance criterion decided beforehand; outputs are committed (`bench/out/`); published tables are kept reproducible by leaving the old default reachable (`?gate=0`).
- **Copy:** an append-only decision log with "what this rules out" (`DECISIONS.md`).
- **Copy for the camera path:** keep the eye on a yaw-only frame, not on the banking body: "a banked eye collapses both HS sides and locks the loop in a spin" (`DECISIONS.md:169-170`) [claim]. For a robot: stabilise or de-rotate the camera in roll before computing flow.
- **Avoid:** a readout that divides by `L + R + floor` after subtracting rest. Gate by evidence.
- **Avoid:** coupling two models with a GPU readback per substep.

---

## NeuroFly

What it is: FlyWire v783 in Brian2 (Shiu's `model.py`, copied into `brain_model/`), FlyGym NeuroMechFly body with `HybridTurningController`, an odor arena with walls, flyvis for obstacle avoidance. A solo project by a self-described non-neuroscientist. No licence file. The brain is close to decorative: it contributes 0.15 times a left/right spike-count difference to steering; navigation is a hand-written odor-gradient follower.

### Missed

- **Run recording in a standard format.** Every run writes HDF5 with groups `/meta` (parameters), `/behavior` (per-25 ms series: ascending rate, DN asymmetry, distance to food, motor commands, odor left/right, feeding state, position, heading), `/spikes` (compressed spike trains per circuit), `/positions`, `/odor_field`; a separate script regenerates all plots from the file. `README.en.md` "Data format: HDF5"; `fly_brain_body_simulation.py:1240-1300` [code]. Our prototype has no recording at all.
- **Per-step timing log** with proprioception, brain, physics and total milliseconds and an ETA (`README.en.md:340-346`) [claim].
- **A feeding sequence with phases** (extend 0.5 s, eat 2.0 s, retract 0.5 s), triggered by distance below 1.2 mm, not by neurons. `fly_brain_body_simulation.py:143-144`, `:800-820` [code]. Shows what a consumer of our `FEED` channel has to implement: a level in 0 to 1 needs hysteresis and a minimum duration before it is a behaviour.

### Misunderstandings

- **What Shiu's code actually does, checked against the copy at `brain_model/model.py`.** Our doc section 4.2 was written from memory. The source [code]:
  - Equations: `dv/dt = (v_0 - v + g) / t_mbr : volt (unless refractory)` and `dg/dt = -g / tau : volt (unless refractory)` (`:45-46`). Both `v` and `g` are frozen during the refractory period; our doc freezes only `v`.
  - Reset: `v = v_rst; w = 0; g = 0 * mV` (`:52`). The reset zeroes `g`. Our doc omits this.
  - Synapse: `on_pre='g += w'`, delay 1.8 ms (`:175`). In Brian2 the `unless refractory` flag stops integration of the differential equations, not the application of `on_pre` statements, so by Brian2 semantics input arriving during the refractory period is added to `g` and held (not decayed) until the period ends. That is my reading of Brian2, not something this repository tests. It contradicts our doc's "input that arrives while the target neuron is refractory is dropped", which is what Xenova's kernel and Eon's PyTorch port do. The reference behaviour must be settled against Brian2 before a kernel is written, because the three public implementations disagree.
  - Poisson input: `PoissonInput(target_var='v', N=1, rate=r_poi, weight=w_syn * f_poi)` with `f_poi = 250` (`:41`, `:86-92`). It adds 68.75 mV to `v`, not to `g`, and the target's refractory period is set to 0 (`:92`).
  - Integration `method='linear'` (exact for linear equations), `:163`.
  - Default `r_poi = 150 Hz`, `n_run = 30` trials of 1000 ms (`:17-18`, `:39`).
- **"Ascending neurons" in FlyWire are not a proprioceptive channel you can drive meaningfully.** All 1,736 `super_class == "ascending"` neurons get the same Poisson rate, a scalar function of overall joint speed. `fly_brain_body_simulation.py:283-284`, `:660-673` [code]. No leg, joint or side information reaches the brain.
- **The "olfactory" and "feeding" stimulation is constant.** 2,279 neurons matched by the regex `olfactory|olfactori|\born\b|projection.neuron` over three annotation columns, and 408 matched by `sez|fdg|feeding|subesophageal|pharyngeal|gustatory`, are driven at a fixed 80 Hz for the whole run. Odor intensity and feeding state change only the opacity of those dots in the video. `:287-303`, `:377-399` [code]. The README's "odor signal ... modulates the visibility of olfactory neurons" is literal.
- **Obstacle avoidance bypasses the connectome.** flyvis T5a + T5b mean absolute activity, left eye minus right eye, times -0.5, low-passed (decay 0.5 per step) and clipped to +/-0.15, is added directly to the turn command. `:161-167`, `:688-708`, `:827` [code]. Their own comparison: with walls, flyvis on reaches food at step 145 and odor-only also at step 145, against 156 with no walls (`README.en.md:592`) [claim]. It made no measurable difference.

### Details

Sensory channels:

| Channel | Physical quantity | Neurons (count) | How selected | Signal | Per side |
|---|---|---|---|---|---|
| "proprioception" | norm of the change in all joint angles over 25 ms, divided by 8 rad/s, clipped 0-1 | ascending (1,736) | `super_class == "ascending"` | Poisson into `v` at 68.75 mV per event, rate `150 * (0.15 + 0.85 * activity)` Hz, i.e. 22 to 150 Hz, refractory 0 | no |
| vision | mean luminance of each eye (721 ommatidia) | lamina-to-medulla cells | `cell_class == "LA>ME"`, by `side` | Poisson into `v`, `20 + 130 * lum` Hz; unsided cells get the average | yes |
| "olfactory" | none (constant) | 2,279 | regex | Poisson 80 Hz | no |
| "SEZ" | none (constant) | 408 | regex | Poisson 80 Hz | no |

Sources: `fly_brain_body_simulation.py:121`, `:158-159`, `:283-327`, `:377-431`, `:660-687` [code].

Motor channels:

| Output | Neurons | Formula | Body receives |
|---|---|---|---|
| turn bias | every descending neuron in `descending_neurons.csv`, by side (1,299 total) | `lr = (nL - nR) / (nL + nR + 1e-6)` over spikes in the last 25 ms; `dn_bias = 0.15 * lr` | added to `2.5 * tanh(20 * odor_asym)` and the flyvis term; `left = clip(0.75 + bias, 0.1, 1)`, `right = clip(0.75 - bias, 0.1, 1)` into the CPG controller |
| forward | none | constant 0.75 | CPG amplitude |
| feed | none | distance < 1.2 mm | scripted probe |

Sources: `:124-125`, `:306-320`, `:716-721`, `:822-833` [code]. Logged values show DN counts of about 254 against 248 per window and `lr` within +/-0.02 (`README.en.md:342-345`), so the brain's contribution to the turn is about +/-0.003 against an odor term of up to 2.5.

- **Timing.** Decision interval 25 ms; `net.run(25 ms)` then 250 MuJoCo steps of 0.1 ms; brain time equals body time; 400 decisions for 10 s. `:110-122`, `:716` [code]. One Brian2 `Network` kept alive. About 20-30 s of wall time per 25 ms of brain time with the C++ backend, 2.5-3 h per 10 s run (`README.en.md:329-337`) [claim]: roughly 1000 times slower than real time.
- **Brian2 for closed loops.** `PoissonInput` has a rate fixed at creation; they switched to `PoissonGroup` with one-to-one synapses `on_pre='v += w'`, whose `rates` attribute can be reassigned between `run` calls without recompiling. `:394-405`; `tests/test_poisson_rate_update.py:1-22` [code]. Useful if our Python reference kernel is Brian2-based.
- **flyvis in a loop.** `simulate()` re-runs a 1 s grey steady state every call (40 extra frames); calling `forward(stimulus, dt, state=prev_state)` and carrying the state costs one frame per step. `tests/test_flyvis_stateful_timing.py:1-14`, main script `:576-600`, `:688-700` [code]. FlyGym's 721-ommatidia output needs `RetinaMapper.flygym_to_flyvis` to reorder into flyvis's hex convention.
- No control experiment tests the connectome.

### Design ideas

- **Copy:** the HDF5 layout (meta, behaviour series, spike trains per named population, positions) and a plot script that works from the file alone.
- **Copy:** small test scripts that answer one integration question each (`tests/test_poisson_rate_update.py`, `tests/test_flyvis_stateful_timing.py`).
- **Avoid:** selecting populations by regex across several free-text annotation columns.
- **Avoid:** a brain term with weight 0.15 next to a hand-written term with weight 2.5 described as "the brain modulates".

---

## flywire-neuro

What it is: a FastAPI + WebSocket + Three.js application in which the 138,639-neuron FlyWire LIF (the erojas/Eon PyTorch port, on CPU) runs in a background thread, descending-neuron rates select one of several pre-recorded or cached motion controllers, and one fly body persists across behaviours. Plus a set of numbered analysis scripts. MIT. Honest README ("experimental prototype, not a biologically validated digital organism"). The embedded `fly-brain-embodied/` is the erojas code unchanged.

### Missed

- **Three clocks, named and recorded.** Wall time, brain simulation time (0.1 ms LIF steps), body simulation time (30 Hz motor frames). Every recorded row carries a `clock` object saying which timelines its timestamps belong to; the manifest has a `timing_schema`. `README.md:44-56`; `web/backend/simulation_recorder.py:95-103`, `:185-200` [code]. Our doc section 8.4 has lockstep and wall-clock modes but no vocabulary for a third case: the brain slower than the body.
- **A policy for "the brain is slower than real time".** Two modes. Default: the body runs at 30 Hz wall time using the latest available DN snapshot (decoupled). Sync: the body accumulates computed brain milliseconds and advances exactly one 33.33 ms motor frame per 33.33 ms of brain time, publishing hold frames in between so the viewer stays alive. `web/backend/digital_life.py:298-316`, `:324-357` [code]. This is a concrete answer to our open question 7 (falling behind real time): slow the body to the brain, measured, not hard-coded.
- **Lossless run recording by default.** Every start-to-stop run goes to `simulation_records/<timestamp>_<type>/frames.jsonl.gz` with a `manifest.json` (schema version, config, status, counts per event type, byte size). A single writer thread keeps JSON encoding and gzip off the timing path and preserves order. Stimulus commands from the user are recorded as events. `web/backend/simulation_recorder.py:43-58`, `:63-118`; `web/backend/main.py:410-414` [code].
- **A separation between behavioural intent and physical state.** `MotorStateResolver` keeps "what the DNs ask for" apart from "what the body can do now": an airborne fly cannot start feeding; grooming must finish a 233 ms recovery before walking; escape closes the feeding overlay immediately. `web/backend/motor_state_resolver.py:1-7`, `:92-152` [code]. Our `Action` channels are independent; nothing arbitrates between walk, feed and escape when they fire together.
- **Hysteresis and timed states for the escape event.** Enter at 0.08, leave at 0.03 (normalised to 200 Hz, so 16 Hz and 6 Hz); takeoff 400 ms; release after 250 ms without escape; landing 500 ms. `web/backend/motor_state_resolver.py:31-36`, `:63-71`, `:97-114` [code].
- **A response library per sensory channel.** A versioned JSON dataset of DN responses to each stimulus at four intensities, with provenance (dataset version, dt, decoder window, wall time, seed). `web/backend/datasets/dn_calibration_pilot_v1.json`; generator `web/backend/run_calibration_pilot.py:1-50` [data/code]. It uses the model's batch dimension to run four intensities in parallel.
- **Internal state.** A hunger variable (rises 0.02 per second, falls when feeding, scaled by PAM [[dopamine]] activity) sets the P9 input rate to `120 Hz * hunger`. `24_autonomous_fly.py:172-200`, `:669-670` [code]. Crude, but it is the only "internal state" port in the six.
- **A deployment warning** our ROS node will also need: one global simulation per process, no authentication (`README.md:169`).

### Misunderstandings

- **"Persistent" means the body's pose, not the brain's state.** Position, heading, gait phase and flight momentum survive controller changes "until the user presses Stop" (`web/backend/digital_life.py:1-7`, `:251-276`). The brain's state tuple `(conductance, delay buffer, spikes, v, refractory)` lives in a local variable of the brain thread and is discarded on stop; only a CSV of DN rates is saved. `web/backend/brain_interactive.py:133`, `:196-198`, `:61-77` [code]. There is no checkpoint or resume.
- **The body's path is scripted.** Walking and flight clips are chosen by scoring each recorded clip against a list of coverage waypoints (a lawn-mower pattern over the arena), with boundary penalties; the DN steering value only offsets the desired heading by `0.65 * steering` radians. `web/backend/digital_life.py:82-90`, `:805-830` [code]. The brain selects which controller runs (walk, groom, feed, fly); it does not steer or pace it. The README says as much: "most motor output is not generated by a live muscle/physics controller".
- **The loop is open on the sensory side.** Stimuli are buttons; "automatic physical contacts and continuously generated sensory observations are still under development" (`README.md:42`). The sensory contract file defines the channels and how they would be activated but nothing computes them from the world yet.
- **Their own calibration data shows most pathways do not reach the readouts.** Peak DN group response (normalised to 200 Hz) over a 50 ms pulse, single repeat, from `dn_calibration_pilot_v1.json` (I parsed the file) [data]:

  | Stimulus (rate at intensity 1.0) | forward | turn L / R | escape | groom | feed |
  |---|---|---|---|---|---|
  | sugar GRNs, 200 Hz | 0 | 0 / 0 | 0 | 0 | 0.40 |
  | bitter GRNs, 200 Hz | 0 | 0 / 0 | 0 | 0 | 0 |
  | [[LC4]], 200 Hz | 0 | 0.10 / 0 | 0.50 | 0 | 0 |
  | JO, 300 Hz | 0 | 0 / 0 | 0 | 0.05 | 0 |
  | Or56a, 250 Hz | 0 | 0 / 0.15 | 0 | 0 | 0 |
  | P9 itself, 100 Hz | 0.125 | 0.05 / 0 | 0 | 0 | 0 |

  Sugar does not produce forward walking; bitter produces nothing; forward appears only when the forward readout neurons themselves are stimulated; grooming barely crosses its 0.02 threshold at the maximum rate. [[LC4]] gives a left turn bias with a symmetric stimulus. The pulses are short (50 ms), so slow pathways are under-sampled. The standalone script works around the weak grooming path by injecting `0.3 * jo_rate` directly into aDN1 (`24_autonomous_fly.py:412-418`) [code], i.e. it stimulates the readout.

### Details

Sensory channels (web runtime; all Poisson through the Eon port, fixed rate while the button is on; `web/backend/brain_interactive.py:186-193`, IDs and rates from `fly-brain-embodied/brain_body_bridge.py:80-271`) [code]: sugar GRNs 21 @ 200 Hz; bitter GRNs 41 @ 200 Hz; [[LC4]] 104 @ 200 Hz ("visual looming"); JO 188 @ 300 Hz ("antennal touch"); Or56a ORNs 39 @ 250 Hz ("geosmin"); P9 2 @ 100 Hz ("locomotor probe", marked `offline_calibration_only`). No per-side handling. The contract lists `odor_food` with status `requires_attractive_orn_mapping` (`web/backend/sensory_contracts/sensory_contract_v1.json`).

Motor channels (group rate = mean over the group of `min(rate / 200 Hz, 1)`, rate from a 50 ms sliding window; emitted every 10 brain steps):

| Output | Neurons | Threshold (normalised; Hz) | Body receives |
|---|---|---|---|
| walking | P9 L/R, oDN1 L/R | 0.01 (2 Hz) | clip-based walk controller |
| backward | MDN (4) | 0.02 (4 Hz) | reversed gait, 0.72 mm per frame |
| grooming | aDN1 (2) | 0.02 (4 Hz) | cached eye-cleaning frames |
| feeding | [[MN9]] (2) | 0.05 (10 Hz) | proboscis overlay with open/feed/retract phases |
| escape | Giant Fiber (2) | enter 0.08, exit 0.03 | takeoff, flight clips, landing |
| steering | mean(DNa01_L, DNa02_L) - mean(DNa01_R, DNa02_R), clamped to +/-1 | none | heading offset in clip selection |

Intent is the candidate with the largest `rate / threshold`, if at least 1. Sources: `web/backend/motor_state_resolver.py:38-43`, `:63-84`, `:154-157`; `web/backend/brain_interactive.py:143`, `:176`, `:201-210` [code].

**Runtime architecture** (the question about the last commit) [code]:

- Process: one FastAPI app with module-level globals: `_brain`, `_active_sim`, one `SimulationRecorder`, one `RecordingQueue` (an asyncio queue, maxsize 200, that records everything put on it), a list of WebSocket clients. `web/backend/main.py:35-41`.
- Brain thread (`InteractiveBrain._run`): loads the graph, builds `TorchModel(batch=1)` on CPU with 10 threads, then loops as fast as it can: read the active stimulus set under a lock; if it changed, zero the rate vector and set each stimulus's neurons to its rate; one model step (0.1 ms); push DN spikes into the sliding-window decoder; every 10 steps (1 ms of brain time) build a frame with DN group rates, a coarse behaviour label, spike counts for ten populations (PAM, PPL1, three MBON classes by transmitter, [[serotonin]], [[octopamine]], [[GABA]], ACh, [[glutamate]]) and total spikes; hand it to the motor sink and put it on the queue. `web/backend/brain_interactive.py:103-261`. `_emit` blocks on `queue.put(...).result(timeout=5)`, so a full queue back-pressures the brain.
- Body thread (`DigitalLifeBridge._run`): loads motion caches, then ticks at 30 Hz wall time: snapshot the latest brain frame under a lock ("without coupling both thread rates"), update the resolver, produce a pose frame, put it on the queue, sleep to the next tick. `web/backend/digital_life.py:141-157`, `:298-316`. Start-up waits for the body's assets before the brain thread imports PyTorch, to avoid an import race with SciPy (`:128-136`).
- Scheduling between brain and body: latest-value hand-off through a lock; no queue between them. In sync mode the body advances by accumulated brain time (above).
- I/O: one WebSocket; client sends `{cmd: "set_stimuli", stimuli: [...]}`; server broadcasts every queued frame to all clients. `web/backend/main.py:396-446`.
- State: brain state in the thread; body state in the bridge object; recording on disk. Nothing is restored on restart.
- Speed: "231 ms of brain time in 95.58 s of wall time is about 414x" slower than real time on CPU (`README.md:56`) [claim].

Other details:

- **World and sensory-contract formats.** A world is JSON in millimetres with entities that carry a `sensory` block per channel (`taste_sugar: {contact_radius_mm, max_intensity}`, `odor_food: {range_mm, max_intensity}`). A contract maps channel name to `modality`, `brain_stimulus`, `activation` rule, `runtime_environment` flag and a calibration grid (intensities 0.25-1.0, pulse lengths 50-1000 ms), with intensity range fixed at 0 to 1. `web/backend/worlds/microhabitat_v1.json`, `web/backend/sensory_contracts/sensory_contract_v1.json` [data].
- No measure against runaway or silent activity. No vision beyond the [[LC4]] button. No rewiring or ablation control in the web runtime.

### Design ideas

- **Copy:** the three-clock vocabulary and the `clock` field on every recorded row.
- **Copy:** latest-value hand-off between a free-running brain thread and a fixed-rate body thread, with hold frames. It maps directly onto our `SenseSlot.push` / `ActionSlot.value` design, in the other direction.
- **Copy:** a resolver object between decoded intents and actuators, with explicit states, dwell times and a `reason` string on every decision (`MotorDecision.reason`, `web/backend/motor_state_resolver.py:14-25`). The reason string is cheap and makes logs readable.
- **Copy:** the sensory contract as data: channel, modality, target stimulus, activation rule, calibration grid, status. This is close to what our `fly.wire(config, devices)` needs, and its normalised 0-to-1 intensity per channel with a per-channel maximum rate is a simpler user-facing unit than Hz or mV.
- **Copy:** the calibration sweep as a shipped artefact: run each sense at several intensities, record every action's response, version the result. It is both documentation ("what does this channel do in this model") and a regression test for the kernel.
- **Avoid:** a single global simulation in a web process; blocking `put` with a timeout from the simulation thread.

---

## Jhongdlp--FlyBrain

What it is: MaleCNS v1.0 (164,506 typed neurons) as a simple current-based LIF in NumPy/SciPy, driving the boss of a 2D arena game whose engine is a deterministic Rust library with PyO3 and WebAssembly bindings. No physical body: the "body" is a disc with a heading, moved by differential drive read from leg motor neurons. MIT. AI-assisted, written in Spanish. Scientifically the most careful of the six: every experiment has a control chosen before the result, failures are written up, and hand-made parts are listed. `fly/README.md` (869 lines) is the main record; I read it and the code it describes.

### Missed

- **Leg touch as a sense, and it is the one body sense that survived.** Tactile leg sensors selected as `superclass == "vnc_sensory"` and `class == "mechanosensory_tactile"` and `entryNerve in (ProLN, MesoLN, MetaLN)`, sided by `rootSide` (they have no soma in the nervous system); about 900 per side, 369 on one leg. `fly/patas.py:99-107` [code]. Our catalog lists a bump switch to touch neurons as "proposal, untested"; here it is tested with a crossed-wiring control and passes narrowly (Details).
- **Smell of a conspecific and a valence output.** cVA pheromone: 204 [[ORN_DA1]] to 13 [[DA1_lPN]] to Kenyon cells, 10,519 synapses. Output read as a balance between two groups of mushroom-body output neurons (approach against avoid, by [[dopamine]] compartment). `fly/README.md:671-702`, `fly/ataque.py` [claim/code]. An "approach or avoid" action is a channel type we do not have.
- **Reward and punishment as inputs.** Current into PAM (reward) and PPL1 (punishment) [[dopamine]] neurons, which here gate plasticity at Kenyon-cell-to-output synapses instead of acting as synaptic current. `fly/dopamina.py:1-23`, `:93-102` [code].
- **Bit-exact record and replay.** The game engine is a pure function `step(world, player_input, boss_action) -> events`, fixed 1/60 s step, its own PCG32 generator, `libm` for transcendental functions because `sin`, `cos`, `atan2`, `exp` differ between WebAssembly and x86 while add, subtract, multiply, divide and `sqrt` do not. A fight played by the brain in Python is logged as two bytes per tick, re-simulated from scratch before saving to check it reaches the same end state, and replayed in the browser. `CLAUDE.md` "El invariante del que cuelga todo"; `fly/README.md:214-217` [claim]; `engine/src/log.rs`, `engine/tests/determinism.rs` exist. For our Rust kernel: the same three rules (no platform `exp`, own RNG, no hidden state) are what make a recorded run replayable on another machine.
- **Per-tick record of which neurons fired**, for display. `fly/piloto.py:192-194`, `:218-220` [code].
- **A scripted opponent as part of the test rig, and the lesson that it matters as much as the brain.** Their first closed-loop result (0 damage against 60) was an artefact of an opponent that got stuck behind a box after the first dodge. `fly/README.md:175-196` [claim]. For us: the simulated environment in the "premise test" (doc section 15 step 3) can manufacture a result.

### Misunderstandings

- **Reading throttle from the leg motor pools reads global network activity, not a walk command.** Their boss walks on the summed spikes of the 381 leg motor neurons. They first switched walking on with current in [[DNg100]]; "the control without it gave the same: 46 leg spikes per tick with and without. The legs are woken by the whole network when the player approaches; the current only advanced them by 14 ticks. It was removed." `fly/README.md:449-452` [claim]. And: in a recorded fight "[[DNg100]], [[DNa02]] and [[DNa01]] are at 0 Hz, and MDN fires at 23 Hz on one side only" (`:617-618`). This is independent support for the Strandbeest observation in our doc 5.2 that forward drive comes from the network's global state. Our `WALK` action documents throttle as coming "from the leg motor pools" and reverse from MDN; both are unreliable in this model for the stated reasons, and MDN can fire spuriously and one-sidedly.
- **[[DNa02]] does not drive a leg-level turn in the LIF.** With walking on, current into left [[DNa02]] against right, paired by seed over 12 seeds: leg asymmetry +0.43 Hz, t = 1.3, not separable from random bilateral descending pairs (controls up to 0.17 Hz). `fly/README.md:468-487`; `fly/patas.py:117-153` [claim/code]. Reason given: two neurons against a global mode that moves the legs between 2 and 6 Hz by seed. So "turn = [[DNa02]] left minus right" works only as a direct readout of [[DNa02]] (as in closed-loop-fly and Strandbeest), never by reading the legs. Our prototype reads [[DNa02]] directly, which is the right side of this.
- **In a rate model of the cord [[DNa02]] does reach the legs, with the opposite sign to the naive reading.** Pugliese-style rate model, same experiment: -1.81 Hz, t = -21.8, 12 of 12 seeds. Activating one side raises motor activity on that same side; "more activity is not more push: they are flexors and extensors, stance and swing". They anchor the sign on [[DNa02]]'s known behaviour (turns toward its own side, Rayshubskiy et al. 2020). `fly/README.md:599-613` [claim]. Lesson for any left-minus-right decoder on motor pools: the sign must be anchored on a known neuron, not assumed.
- **A weight sweep finds a plateau, and more gain gives less response.** Giant Fiber rate under 100 ms of drive to [[LC4]] + [[LPLC2]], against the same number of random visual projection neurons (`fly/README.md:35-42`) [claim]:

  | scale (threshold units per synapse) | network Hz | GF, looming | GF, control | ratio | latency |
  |---|---|---|---|---|---|
  | 0.01 | 0.17 | 70.2 +/- 0.8 | 0.0 | 70x | 8.4 ms |
  | 0.02 | 0.35 | 76.8 +/- 1.3 | 5.6 +/- 5.7 | 14x | 7.2 ms |
  | 0.03 | 0.52 | 75.8 +/- 1.6 | 2.4 +/- 2.3 | 32x | 6.6 ms |
  | 0.05 | 2.94 | 45.5 +/- 4.9 | 2.0 +/- 2.8 | 23x | 6.5 ms |
  | 0.07 | 7.70 | 37.8 +/- 9.0 | 1.0 +/- 2.0 | 38x | 5.5 ms |

  Above 0.1 "recurrent activity drowns the signal": the network rises to 12-30 Hz, inhibition silences even the directly stimulated cells ([[LC4]] and [[LPLC2]] fall to 2 Hz from the 40 they receive), and the Giant Fiber response becomes "a lottery: between 0 and 49 spikes by seed". "With a single point measured at 0.1 this experiment would have given 25.6x and looked like a success, when it was on the slope of the cliff" (`:66-75`). Their unit is threshold = 1 with Shiu-form dynamics, so 0.03 corresponds to 0.21 mV and Shiu's 0.275 mV is 0.039 (my conversion: 0.275 / 7). Their plateau therefore brackets Shiu's value from below; the 0.30-0.32 mV MaleCNS recalibration in our doc 5.3 would be 0.043-0.046, close to where their response starts to fall. The two are not directly comparable (they drop edges under 5 synapses and add noise), but it is a second opinion against raising the weight for MaleCNS.
- **Background noise level is a regime switch that only shows after seconds.** Noise 2.0 was chosen as "the highest level at which the network stays mute with no synapses". Later: with noise 2.0 and continuous simulation "the network switches itself on", not at start but after a few seconds, settling at about 3 Hz; in that state antennal-lobe local neurons ([[lLN1_bc]] and others) "close olfaction" (DA1 projection neurons at 0 Hz even with direct current), Kenyon cells sit at 3% active, and nothing downstream responds. With noise 1.5 the network stays at 0 Hz and smell passes. "The old experiments did not see it because they measure with a newborn network." The price: at noise 1.5 the looming gain tuned at 2.0 fires the Giant Fiber on 237 ticks instead of 42 (precision 33% against 88%). `fly/README.md:704-734` [claim]. Two points for us: [[lLN1_bc]] is the same cell type our `Model.strandbeest()` overrides to inhibitory, reached independently; and any test shorter than several seconds from a fresh network is not evidence about steady operation.
- **Kenyon cells need a per-type threshold, confirmed independently.** With global parameters 49% of Kenyon cells fire at 12 Hz with no stimulus. A fixed bias current of -3 threshold units brings them to 5.2% at 0.82 Hz (sweep: 0: 48.7%, -1: 27.3%, -2: 12.9%, -3: 5.2%, -4: 2.1%). Removing Kenyon-to-Kenyon synapses was not enough (49% to 46%). `fly/dopamina.py:12-39` [code comments]. Our `Model.strandbeest()` uses a 21.5 mV gap for Kenyon cells, i.e. about 3.1 threshold units instead of 1; their bias of -3 units is the same correction expressed as current (an effective gap of about 4 units). Two projects arrive at the same fix, within about 30% of each other.
- **MaleCNS photoreceptors are mostly unusable, independent of the spiking problem.** 3,377 R1-R6, of which 1,989 are fragments with no output connection of 5 or more synapses, "the eye is at the edge of the scanned volume". The effective eye is 1,382 photoreceptors in 561 columns (right eye about 44% covered, left about 21%). They carry no column annotation; it is inherited from the lamina cell they contact most. `fly/README.md:235-241`; `fly/ojo.py` [claim/code]. Our doc 6.3 says "column positions can be recovered from the annotations" and treats photoreceptor injection as possible but weak; on MaleCNS the retina itself is incomplete.
- **With a real eye model the Giant Fiber goes the wrong way.** When flyvis drives 21,976 optic-lobe neurons, [[DNp01]] fires for receding and translating discs (52-98 Hz) and stays silent for looming (2 Hz). Measured input to the Giant Fiber during looming: 72,704 excitatory ([[LC4]], [[LPLC2]]) against 351,445 inhibitory (GNG300, SAD073, LHAD1g1, IN12B015, CL367; [[GABA]] predictions with confidence 0.81-0.89). "In phase 1 only 311 neurons were stimulated and the rest of the brain did not notice; with real eyes everything notices." They moved the escape readout to the [[LPLC2]] population. `fly/README.md:340-407` [claim]. So "looming drives the Giant Fiber to about 300 Hz" (our doc 5.6) holds for direct injection into [[LC4]]/[[LPLC2]] with the rest of the optic lobe silent. It is a property of the shortcut.
- **[[LC4]] is not looming-selective when driven through an eye model; [[LPLC2]] is, narrowly.** Peak rate in any 250 ms window, gain 3 / gain 6: [[LPLC2]] looming 3.4 / 9.9 Hz against the best control 1.5 / 4.8 (ratio 2.3 / 2.1, criterion was 2); [[LC4]] looming 5.0 / 29.7 against receding 11.8 / 20.1 and dimming 3.1 / 18.1. One seed. `fly/README.md:379-414` [claim]. Our `LOOMING` encoder sends size to [[LPLC2]] and growth rate to [[LC4]]; since we compute looming upstream both are just injection ports, but this is a reason to treat [[LPLC2]] as the primary one.

### Details

**Model** (`fly/red.py`) [code]:

- Graph: `body-annotations` rows with a non-null `type` (164,506), `consensus_nt` mapped [[acetylcholine]] +1; [[glutamate]], [[GABA]], [[histamine]] -1; [[dopamine]], [[octopamine]], [[serotonin]] and unknown 0 (3,070 neurons with modulators at zero). Connections with fewer than 5 synapses dropped: "takes 76% of the edges and leaves 72% of the synaptic mass" (`:22-29`, `:57-72`).
- Units: rest 0, threshold 1. `dt = 0.5 ms`, `tau_m = 20`, `tau_s = 5`, refractory 2.0 ms, scale 0.03 per synapse, noise 2.0 (`:85-97`).
- Step: `I *= exp(-dt/tau_s)`; `I += scale * W[:, fired_last_step].sum(axis=1)`; `e = noise * N(0,1) + ext`; `V += (dt/tau_m) * (-V + I + e)`; refractory neurons held at 0; spike if `V > 1`, reset to 0 (`:129-151`). No synaptic delay beyond one step. `I` is not reset at a spike. Noise is fresh Gaussian current every step on every neuron; my calculation of its stationary effect on an isolated cell is a voltage standard deviation of about `2.0 * sqrt(0.5/40) = 0.22` threshold units (about 1.6 mV).
- Optional `fijas`: indices whose synaptic input is zeroed so that only external current drives them (used to clamp the optic lobe to the eye model) (`:114-119`, `:136-137`).
- Speed: event-driven column sum on a SciPy CSC matrix, 0.7 ms per step at about 1% activity against 7.9 ms for the full product (`:108-111`); 33 steps per game tick in about 23 ms of CPU, i.e. about 0.7x real time at 0.5 ms steps in NumPy (`fly/piloto.py:45-46`); with the whole behaviour stack active about 240 ms per tick (`fly/README.md:816-817`) [claim].

Sensory channels (all steady current in threshold units, added to `ext` for the whole 16.67 ms tick):

| Channel | Physical quantity | Neurons (count) | How selected | Signal | Per side |
|---|---|---|---|---|---|
| looming (shortcut) | angular expansion rate `2 r v / d^2` rad/s summed over approaching projectiles and the player, divided by 3.0 | [[LC4]] + [[LPLC2]] (311) | `type` | `10 * looming` (gain swept: 2.5 misses 80% of shots, 20 fires at everything) | no |
| leg touch | 16 range rays; `touch = clip((1.4 - d) / (1.4 - 0.9), 0, 1)`, max over the rays of one side (front and back rays count for both) | tactile leg sensors (about 900 per side) | `superclass`, `class`, `entryNerve`, `rootSide` | `1.5 * touch` (1.5 gives about 25 Hz) | yes; control = crossed |
| eyes (full path) | two retinas rendered at 5 degrees per ommatidium, eye centre 75 degrees off the midline, through flyvis at 1/120 s | 21,976 per eye, 49 cell types | same type and nearest column (within 0.75 columns) | `gain * max(0, flyvis depolarisation above rest)`, gain 3-6; targets clamped | yes; control = crossed, blind |
| rival odor | distance to opponent | [[ORN_DA1]] (204) | `type` | constants `OLOR = 1.1`, `ESCALA_OLOR = 6.0` (`fly/ataque.py:97-98`) | no |
| pain | touch value | PPL1 | type prefix | `3.0 * pain`; 10.0 needed to move plasticity | no |
| Kenyon bias | constant | KC* | type prefix | -3.0 | no |
| walk switch (experiments only) | constant | [[DNg100]] | `type` | 2.5 (gives about 9 Hz) | no |

Sources: `engine/src/vision.rs:13-57`, `engine/src/python.rs` (`LOOMING_REF = 3.0`), `fly/piloto.py:54`, `:112-126`, `:197-211`, `fly/patas.py:44-51`, `:99-107`, `fly/acople.py:36-40`, `fly/ojo_juego.py:161-162`, `:214-232`, `fly/ojo_flyvis.py:49-56`, `fly/dopamina.py:39`, `:99` [code].

Motor channels:

| Output | Neurons | Formula | Game receives |
|---|---|---|---|
| dodge (shortcut eyes) | [[DNp01]] (2) | any spike in the tick | dash, direction perpendicular to the line to the player (geometry) |
| dodge (real eyes) | [[LPLC2]] | population rate over the last 3 ticks (50 ms) > 1.0 Hz | same |
| turn | leg MNs, `superclass == "vnc_motor"`, `subclass in (fl, ml, hl)`, by `somaSide` | `asym = (R - L) / max(L + R, 1)`; `zero += (asym - zero) / 120`; `heading -= 0.5 * (asym - zero)` rad per tick | heading |
| forward | same | `step_acc += (L + R) / 50`; move one step when `step_acc >= 1` | move in 1 of 64 directions |
| charge | mushroom-body output neurons | approach-minus-avoid spike balance over 6 ticks, threshold = 3 sigma of its own noise measured in the first 90 ticks | charge attack |

Sources: `fly/piloto.py:86-103`, `:213-242`; `fly/patas.py:60-74`; `fly/ojo_juego.py:54`, `:161`, `:240-243`; `fly/README.md:752-754` [code/claim]. The 2 s zero-tracking (`CERO = 120` ticks) exists because "the uncalibrated LIF has a side bias: in one fight the right legs pushed +0.046 the whole time, in another seed the reverse", and without it the boss circled one way 98% of the time; it also swallows any real turn command held longer than 2 s (`fly/piloto.py:87-99`). `GIRO = 0.5` was anchored so that [[DNa02]]'s measured effect on the asymmetry (about 0.04) turns about 75 degrees per second.

**Timing.** One game tick = 1/60 s = 33 LIF steps of 0.5 ms (16.5 ms); with real eyes flyvis runs two substeps per tick at 1/120 s because "its time constants go down to 5 ms and a whole tick is too large a step for its Euler integration" (`fly/ojo_juego.py:50-51`). Lockstep, slower than real time. State is carried in a `Simulador` object (`V`, `I`, refractory counters, last spikes); "if each tick started with a newborn network there would be no dynamics" (`fly/red.py:100-106`).

**Results with their controls** [claim, from `fly/README.md`]:

- Dodging, open loop, 900 ticks, 90 with a projectile incoming: Giant Fiber fired on 40 ticks, precision 88%, coverage 39%, lift 8.8x over chance. Closed loop: damage 110 with no dodge, 44 with the fly, 88 with the same number of dodges at random ticks. They caution that this is 2 hits against 4, and that an `if looming > threshold` rule "probably does as well or better" and was not compared (`:120-137`, `:158-210`).
- Real eyes against that rule: implemented as the yardstick in `fly/ojo_juego.py:128-152` ("if [[LPLC2]] does not approach it, the eye and the brain contribute nothing that a formula does not"); I did not find the numbers written up.
- Touch and walls (`:519-540`): fraction of time against a wall 36% / 32% with touch as wired, 79% / 72% with touch crossed, 79% / 72% with no touch (two fights each). Leg-level contrast in the open-loop test: +0.98 Hz, t = 2.8 over 12 seeds; with 6 seeds it had failed (t = 1.1), and an earlier pass criterion ("5 of 6 seeds with the right sign") had wrongly passed [[DNa02]].
- Tripling the cord's synaptic gain makes the legs fire at 14 Hz with no stimulus; x10 gives 82 Hz. "Not a gain problem but a model problem ... many premotor neurons of the cord are graded" (`:502-507`).
- Photoreceptor injection: lamina 28 to 37 Hz light to dark, [[Mi1]]/Tm3/T4/T5/[[LC4]]/[[LPLC2]] all 0 Hz; with a resting tone in the optic lobe, [[Mi1]]/Tm3 8.9 to 10.3, T4 about 1, T5 about 0.3, LC 0. Cause stated: sign inversions by disinhibition need tonically active graded cells; "a silent neuron cannot be released from inhibition" (`:243-260`).
- flyvis facts: 65 cell types, 45,669 neurons, 721 columns, 734 trained parameters (plus 2,959 fixed); Python 3.9-3.12 only; 1.4 GB peak; about 5x slower than real time at 10 ms steps on CPU; 49 of its 65 types exist by the same name in MaleCNS; [[LPLC2]] gets 55% of its input from types flyvis simulates, [[LC4]] 60% (`:279-309`). T4/T5 columns derived from synaptic neighbours are right 98-100% of the time when tested by hiding the [[Mi1]], Tm1 and Tm9 annotations; orientation between the two grids is anchored on the cross formed by T4/T5 a-d inputs to [[LPLC2]], predicting the third direction within 2 degrees (`:330-338`; `fly/acople.py:50-93`).
- Rate-model cord (`fly/cordon.py`): `tau dr/dt = max(rmax * tanh(a/rmax * (I + sum(w r) - theta)), 0) - r`; per-neuron parameters drawn, not fitted: tau 20 +/- 2 ms, a 1 +/- 0.1, theta 7.5 +/- 0.6, rmax 200 +/- 10; weights 0.03 per signed synapse; gain divided and threshold multiplied by neuron volume relative to the median ("without it there is no rhythm"); descending neurons treated as pure inputs; drive 400 on [[DNg100]]; dt 1 ms (`:35-40`, `:86-117`) [code]. Result: legs oscillate at 8-11 Hz under [[DNg100]] in 6 of 6 replicates, but 21% of 295 descending types also pass the rhythm criterion (the paper reports 3.4%), "our network oscillates too easily" (`fly/README.md:590-597`). Feeding it the LIF brain's descending output breaks the rhythm. A whole-nervous-system rate model has the same narrow window: at 1x reference the brain is mute, from 2x 37-47 thousand neurons switch on (`:628-637`).
- Plasticity: reward pairing moves the valence balance (+4.9 to +80.8 against +34.3 for the no-dopamine control), but in fights "the control kills it": the fly without plasticity behaves the same (`:756-803`).

### Design ideas

- **Copy:** the experimental discipline. (1) A control with the same budget: the same number of dodges at random ticks. (2) A crossed-wiring control for every lateralised sense: left sensor into right neurons. (3) Open loop first on a fixed trace, "in closed loop the dodge changes the trajectory and with it the whole scenario" (`fly/piloto.py:297-303`). (4) Paired seeds, a one-sample t statistic, and a pass criterion written before the numbers. (5) Sweep a parameter and require a plateau before quoting a ratio. Our doc 8.7 lists rewired and shuffled-sign controls; crossed-side and random-timing controls are cheaper and more diagnostic for a robot.
- **Copy:** a "what we put in by hand" list next to every result (`fly/README.md:108-118`, `:439-454`).
- **Copy:** `Simulador(fijas=...)`: a first-class way to say "this population is driven externally; ignore its recurrent input". It is what an encoder that replaces the early visual system needs, and it is the hook for our doc 11.3 idea of leaving replaced stages out of the kernel.
- **Copy:** the single integration point. The engine "does not choose the boss's action: it receives it"; `step(world, input, action)`; a batched Python environment (`VecEnv` takes an `(n, 3)` uint8 array and returns `(n, 43)` float32) because "one step per call makes FFI overhead eat the whole advantage of Rust"; they quote about 50 thousand against about 1 million steps per second (`CLAUDE.md` "La API a Python es batcheada") [claim]. For our PyO3 kernel the analogue is one call per tick, never per substep, and a batch dimension for several flies.
- **Copy:** sensory geometry lives with the environment, not with the brain glue ("it is geometry, not policy", `engine/src/vision.rs:1-9`), so it is deterministic and part of the replay.
- **Avoid:** their own flagged shortcut, mechanical wall avoidance enabled only in recorded fights (`fly/piloto.py:128-149`). Any "make the demo look good" assist must be off in every measurement and visible in the config.

---

## Across these repositories

### 1. Where does locomotion come from?

| Project | Gait / motion source | What the brain changes |
|---|---|---|
| Fly-Brain-AI | FlyGym tripod CPG + preprogrammed steps (`bridge/locomotion_bridge.py:39-50`). Separate rate-model VNC experiment with hand-set constants | four multipliers; forward floored at 0.1 |
| erojas | FlyGym `HybridTurningController` (CPG); scripted grooming, flight, proboscis | left/right drive; mode selection by thresholds; several bypasses |
| closed-loop-fly | rigid-body cartoon flight, constant thrust | yaw only, from [[DNa02]] |
| NeuroFly | FlyGym `HybridTurningController`, constant amplitude 0.75 | +/-0.15 x DN asymmetry on top of a hand-written odor follower |
| flywire-neuro | recorded FlyBody walking/flight clips and cached poses, path chosen against scripted waypoints | which controller plays |
| Jhongdlp | disc with heading; differential drive | heading and step rate from leg motor neuron spike counts; dodge event |

None obtains a gait from the spiking connectome. Three tried: Fly-Brain-AI (41 LIF configurations, none alternates), closed-loop-fly ("there is no CPG in the MaleCNS connectome" as simulated; wing motor neurons fire only as "a driven response"), Jhongdlp (leg motor neurons fire tonically; rhythm only in a separate rate model with volume-scaled parameters, and there too easily). Our doc's rule that legged robots get high-level commands only is supported by all six.

### 2. Descending neurons used, and agreement with our prototype

| Function | Our prototype | erojas / flywire-neuro (FlyWire) | Xenova via closed-loop-fly (MaleCNS) | Fly-Brain-AI | NeuroFly | Jhongdlp (MaleCNS) |
|---|---|---|---|---|---|---|
| turn | [[DNa02]] L - R | [[DNa01]] L - R + 0.5 x [[DNa02]] L - R | [[DNa02]] + DNa11 + [[DNg13]] per side; closed-loop-fly: [[DNa02]] alone | 136 / 160 mixed DNs incl. [[DNa01]], [[DNa02]], [[DNg13]], DNb05/06 | all DNs L - R | leg MNs R - L; [[DNa02]] tested, fails in LIF |
| forward | [[DNp09]], leg motor pools | [[DNp09]] (P9) + oDN1 (+ [[MN9]]) | [[DNp09]] + [[DNg100]] + [[DNg97]] | SEZ types | constant | leg MN sum; [[DNg100]] as switch made no difference |
| backward | MDN | MDN (4) | MDN (4), minus 25 Hz | none | none | none (MDN fires spuriously) |
| escape | Giant Fiber event | Giant Fiber, > 60 Hz mode / > 12 Hz flight; flywire-neuro 16 Hz in, 6 Hz out | [[DNp01]] > 100 Hz | via [[LPLC2]] turn asymmetry | none | any [[DNp01]] spike per tick; [[LPLC2]] rate with real eyes |
| grooming | none | aDN1 > 4 Hz | none | none | none | none |
| feeding | [[MN9]] level | [[MN9]] > 10 Hz | none | none | scripted | none |
| flight | none | scripted after Giant Fiber | DNg02 (fails), [[DNa02]], steering MNs | none | none | none |

Agreement: [[DNa02]] for turning, MDN for reverse, Giant Fiber for escape and [[MN9]] for feeding are the common vocabulary. Disagreement and gaps: (a) several projects add [[DNa01]] (sustained) to [[DNa02]] (transient) and Xenova adds DNa11 and [[DNg13]]; our catalog has [[DNa02]] only. (b) Forward is [[DNp09]] plus [[DNg100]] (BDN2) and/or oDN1 everywhere it is read from descending neurons; our catalog names [[DNp09]] and leaves the rest as "related". (c) Nobody but Strandbeest and Jhongdlp reads leg motor pools, and Jhongdlp shows that reading is network-state, not command. (d) Every project that turns a rate into an event uses a threshold in Hz plus either a dwell time, hysteresis or a cooldown; ours has none specified. (e) The Giant Fiber carries no direction in any project; those that give escape a direction take it from [[LPLC2]]/[[LC4]] left against right or from geometry.

### 3. Loop timing

| Project | Brain step | Body step | Brain per control tick | Brain time vs body time | Wall-clock speed | State between ticks |
|---|---|---|---|---|---|---|
| Fly-Brain-AI | 0.1 ms (Brian2) | 0.1 ms | 20 ms window per 200 body steps | equal | not stated | live Brian2 network |
| erojas | 0.1 ms | 0.1 ms | one 0.1 ms step per 100 body steps | brain 100x slower | paced to 60 fps viewer | state tuple in `BrainEngine` |
| closed-loop-fly | 0.1 ms LIF, 4 ms rate model | 1 ms | 160 LIF ticks + 4 rate substeps per 1/60 s frame | equal (lockstep) | 0.16-0.20x (RTX 3070) | GPU buffers |
| NeuroFly | 0.1 ms (Brian2) | 0.1 ms | 25 ms per 250 body steps | equal | about 0.001x | live Brian2 network |
| flywire-neuro | 0.1 ms | 30 Hz frames | free-running; frame every 1 ms brain time | decoupled, or body slowed to brain | about 0.0024x (CPU) | local variable in thread |
| Jhongdlp | 0.5 ms | 1/60 s | 33 steps per tick | equal (lockstep) | about 0.7x light load, 0.07x full (CPU, NumPy) | `Simulador` object |

Control ticks are 16.7, 20, 25 or 33 ms; our 20 ms is in the middle. No project runs in real time; the only one with a real-time pacing policy is flywire-neuro. Sensors at different rates: erojas processes vision every 100 ms and other senses every brain step, holding the last visual rates and re-applying them after any stimulus change (`fly_embodied.py:519`, `:590-606`); closed-loop-fly holds bridge current for a whole frame. This matches our "hold the most recent sample" rule.

Rate estimation differs everywhere: count per 20 ms window (Fly-Brain-AI), 50 ms sliding window (erojas, flywire-neuro), per-neuron exponential average with tau 20 ms (closed-loop-fly), 80 ms (Xenova), raw count per tick with a 2 s zero-tracker (Jhongdlp). Our `Brain.rate` returns "mean firing rate over the last advance": with a 20 ms tick and a two-cell population each spike is 25 Hz. The estimator and its window need to be parameters of the decoder.

### 4. Runaway and silent activity

- All six are silent with no input. None has a calm resting state. This confirms our doc 5.2 on two datasets and four kernels.
- Countermeasures seen: keep gains small and subtract rest (closed-loop-fly); lower the weight scale and choose noise just below self-ignition (Jhongdlp: scale 0.03, noise 2.0 then 1.5); a Kenyon-cell bias of -3 (Jhongdlp); threshold-shift adaptation (closed-loop-fly: trades storms for responses, no setting does both); inject only one visual layer (erojas); drop edges under 5 synapses (Jhongdlp); nothing at all (Fly-Brain-AI, NeuroFly, flywire-neuro, which avoid the problem by using one-hop readouts, 200 ms warm-up and short pulses).
- Storms have identifiable triggers: two AN07B004 cells (closed-loop-fly), noise above a level only after seconds (Jhongdlp), Poisson input into early visual layers (erojas), multiplying nerve-cord weights by 3 (Jhongdlp).
- Side bias with no stimulus is reported by three projects: [[DNa02]] rest 13.2 / 12.3 Hz and a standing drift of about 10 degrees per second (closed-loop-fly), leg asymmetry +0.046 flipping sign by seed (Jhongdlp), unequal decoder groups (Fly-Brain-AI). Our doc 7 notes a left-turn bias through T4/T5. Any left-minus-right decoder needs rest capture or slow re-centring, and then the gate.

### 5. The non-spiking early visual system

| Project | Approach | Outcome |
|---|---|---|
| erojas | Poisson into every layer, then T2 only | all-layer injection triggered the Giant Fiber regardless of image; T2-only kept |
| NeuroFly | mean eye luminance into all lamina-to-medulla cells; flyvis T5 asymmetry added straight to the turn | no spatial information reaches the brain; flyvis term made no difference to the outcome |
| Fly-Brain-AI | mean eye luminance into 50 R7/R8 per side; scalar looming into [[LPLC2]] | luminance channel is a per-eye brightness meter |
| closed-loop-fly | separate fitted rate model of the optic lobe; inject HS, [[LC4]], [[LPLC2]] output as current by body ID | works open loop (drum following, looming to Giant Fiber); too weak to stabilise heading |
| Jhongdlp | (a) geometry to [[LC4]]/[[LPLC2]]; (b) photoreceptors; (c) flyvis clamping 21,976 homologous neurons per eye | (a) works; (b) dies at the first medulla layer; (c) [[LPLC2]] selective by about 2x, [[LC4]] not, Giant Fiber inverted |

Agreement: injecting at photoreceptors or lamina with a uniform LIF fails (three independent reports). The approach that works is our doc's second or third row: compute features outside and inject at lobula or lobula-plate outputs. Disagreement: which outputs. closed-loop-fly injects HS for yaw (and gets [[DNa02]] lateralisation from three cells per side), Strandbeest and our prototype inject T4/T5 and [[LLPC1]]; Jhongdlp finds [[LPLC2]] the only trustworthy looming port. New facts for doc 6.3: MaleCNS has a usable retina in only 561 columns, and the optic graph used by closed-loop-fly has 1,771 columns (879 left, 892 right) entered at L1/L2/L3 with no photoreceptor units.

### 6. Controls and ablations: does the connectome matter?

| Project | Control | What it shows |
|---|---|---|
| Fly-Brain-AI | zeroing readout rates ("ablation") | nothing about the brain (tautology) |
| Fly-Brain-AI | permuting postsynaptic targets | one-hop sensory-to-readout pathways are specific: looming escape index 1.112 to 0.053 |
| Fly-Brain-AI | random and degree-preserving masks in a learned policy | topology gives no learning advantage |
| closed-loop-fly | seven whole-region silencings; vision off; haltere off; recurrence off | with the artefact removed, intact and vision-off differ by 16 degrees in 200; silencing the readout path flies straight; "no real stabiliser" |
| closed-loop-fly | muting two candidate relay types; monoamines at 0 | a wiring hypothesis falsified; monoamine sign sets excitability |
| Jhongdlp | same number of random neurons; same number of dodges at random ticks | Giant Fiber pathway specific (14-70x); timing better than chance (2 hits against 4) |
| Jhongdlp | crossed touch; no touch | touch wiring matters for wall time (about 34% against 75%) |
| Jhongdlp | random bilateral descending pairs | [[DNa02]] not distinguishable at leg level in the LIF |
| Jhongdlp | plasticity off | [[dopamine]] changes an internal balance but not behaviour |
| erojas, NeuroFly, flywire-neuro | none | n/a |

Overall: the connectome demonstrably matters for short, strong, direct pathways ([[LC4]]/[[LPLC2]] to Giant Fiber; [[LPLC2]] to steering DNs one hop; HS to [[DNa02]]; leg touch to same-side legs; sugar to [[MN9]]). Nothing longer has survived a control in any of these projects, and the two most careful ones say so in their own words. The untested comparison everyone names is against the trivial rule (`if looming > threshold`).

### 7. Patterns and disagreements that should change our prototype or research doc

1. **The model equations in doc 4.2 are incomplete** (from the Shiu source in NeuroFly): `g` is also frozen while refractory, reset zeroes `g`, Poisson input adds 68.75 mV to `v` with refractory 0. And the three public kernels disagree on input during the refractory period (held by Brian2 semantics; dropped by Xenova and by Eon's PyTorch port), on Poisson into `v` or `g`, and on exact-exponential against Euler updates. Pick the Brian2 behaviour as the reference and test against it.
2. **A sign policy by transmitter is missing from `Model`.** Observed policies: monoamines +1 (Shiu, Xenova at load), 0 (Xenova's file, Jhongdlp); [[histamine]] 0 (Xenova), -1 (AbijahKaj, Jhongdlp); [[glutamate]] -1 (most), +1 (Fly-Brain-AI's cord); unknown 0 or +1. closed-loop-fly measured that the monoamine choice alone moves [[DNa02]]'s rest rate sixfold.
3. **Edge threshold and neuron filter are part of the model too:** none (Xenova, 166,700 neurons, 25.58 M edges), at least 5 synapses and typed neurons only (Jhongdlp, 164,506 neurons, 24% of edges, 72% of synapses), at least 2 in the optic lobe and 5 elsewhere (AbijahKaj).
4. **Decoders:** never let silence become a command (gate by evidence); capture rest in an explicit calibration phase taken with actuators off; make the rate window a parameter; give events hysteresis and a cooldown; keep left and right populations equal in size; anchor signs on a known neuron.
5. **Inputs:** steady current is the closed-loop primitive; state its unit (`mV` of steady depolarisation = `mV/ms x 20 ms`; threshold at 7 mV); define what happens when two channels drive the same population; add a way to mark a population as externally clamped.
6. **Channels our catalog lacks that at least two of these projects implement:** smell per antenna (ORN types), antennal touch and sound (JO subtypes), leg touch (MaleCNS tactile afferents), grooming (aDN1), a flight/wing output, [[DNa01]] and [[DNg100]] next to [[DNa02]] and [[DNp09]], HS as an optic-flow port. Channels to keep out or flag: halteres from a gyroscope (positive feedback, two reports), MDN as reverse without a persistence window (spurious one-sided firing), leg motor pools as throttle (global state).
7. **Lifecycle features seen and absent from our prototype:** fake brain; warm-up; rest calibration; reset with generation counter; run recording with named clocks (HDF5 or JSONL); bit-exact replay; physics watchdog; several flies; a resolver that arbitrates between actions; per-tick timing and spike-count telemetry as a storm alarm.
8. **Testing practice:** several realisations per claim, varied by warm-up length or seed; open loop before closed loop; a matched-budget random control and a crossed-side control for every lateralised channel; runs long enough (seconds) to see self-ignition; plateau, not point, for any swept parameter.
