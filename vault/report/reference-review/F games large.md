Reviewed read-only under `.local/reference/`. Nothing was built or run. `[code]` means I read the code that does it; `[claim]` means prose only. Line numbers are the file's own.

One cross-check outside the assigned repositories was needed to judge the kernels: the Shiu reference `Drosophila_brain_model/model.py` (lines 44-55, 85-92). It is cited where used.

Summary of what each project actually simulates:

| Repository | Dataset and graph | Neuron model | Step | Environment | Trained? |
|---|---|---|---|---|---|
| doomfly | MaleCNS v1.0, 166,700 neurons, 25,582,938 edges, no threshold | Shiu LIF, current injection | 0.1 ms | ViZDoom, in-process | Fixed decoder; a plasticity rule on 4,184 edges, failed validation |
| fly-brain-minecraft | MaleCNS v1.0 via neuPrint, 176,422 neurons, 6,287,749 edges (5 or more synapses) | Shiu LIF, Poisson generators plus injected current, gain 0.65 | 0.5 ms in game | Minecraft Fabric mod, in-JVM threads | No |
| neurocraft-fly-public | MaleCNS v1.0, 166,700 / 25,582,938 (same policy as doomfly) | Leaky tanh rate model, not spiking | 10 ms | Minecraft Fabric mod, loopback WebSocket to Python | No (one historical ridge readout on a 128-neuron fixture) |
| flyhard | MaleCNS v1.0, 165,122 `Traced` neurons, 25,563,197 edges | Unsigned leaky tanh rate model, trainable edge gains | 4 graph updates per 50 ms | NeuroMechFly leg in MuJoCo turning a wheel that steers CARLA | Yes, 25.7 M parameters by behaviour cloning |
| fly-craftax | MaleCNS v1.0 without VNC, about 146k neurons, about 5 M edges (5 or more synapses) | Shiu LIF in JAX, Poisson kicks | 0.1 ms | Craftax-Classic, in-process JAX scan | Fixed readout, then PPO on a linear readout |

---

## doomfly

What it is: a full MaleCNS v1.0 graph run as a Shiu-style LIF network that plays ViZDoom from screen pixels. MIT. One public snapshot commit, heavily self-audited, largely AI-written, and unusually candid: its own review documents record that vision does not work and that learning failed. This is the kernel the Strandbeest project adapted.

### Kernel in detail

Graph build (gives 166,700 and 25,582,938):

- Source files: the three flat-connectome feathers, `body-annotations-male-cns-v1.0-minconf-0.5.feather`, `body-neurotransmitters-male-cns-v1.0.feather`, and `connectome-weights-male-cns-v1.0-minconf-0.5.feather` (the full file, not the traced-only one). `doom/datasets.json:19-21` [code]
- Node policy: keep every annotation row whose `superclass` is non-null and non-empty and whose `status` is not `Glia`. No restriction to `status == Traced`, no requirement of a cell type. `doom/connectome.py:64-70`, `doom/datasets.json:11` [code]. Result: 166,700 retained; 33,013 unresolved objects and 11,864 non-neuronal objects excluded. `docs/doom-neuroscience-review.md:44-56` [claim, matches manifest]
- Edge policy: keep every edge row whose two endpoints are retained. No weight threshold, self-connections kept. `doom/connectome.py:45-49`, `doom/datasets.json:12` [code]. Result: 25,582,938 directed edges carrying 124,177,617 contacts; 10,299,701 of the edges are single-contact; 101 self-edges; out of 151,856,684 raw rows and 311,833,243 raw contacts. `docs/doom-neuroscience-review.md:42-51` [claim]; `outputs/doom/malecns_v1/manifest.json` has `neurons 166700, edges 25582938, synaptic_contacts 124177617` [data].
- Neuron IDs are sorted and kept as exact integers; a float ID is rejected. `doom/connectome.py:19-31` [code]

Sign policy: split `consensus_nt` on commas. [[acetylcholine|Acetylcholine]] gives +1. [[GABA]], [[glutamate]] or [[histamine]] gives −1. If the cell has no fast transmitter, both signs, or no prediction, it is "ambiguous" and gets `ambiguous_sign`, default +1. `doom/transmitters.py:5-21` [code]. 3,718 cells fall in the ambiguous group. `outputs/doom/malecns_v1/manifest.json: uncertain_sign_neurons` [data]. The parameter exists so the sign of that group can be flipped as a sensitivity test.

Weight scale: `weight = count × sign(pre) × 0.275`, stored as **float32**, one per edge. `doom/prepare.py:23` [code]. There are no integer weights anywhere in doomfly.

Data structures (`doom/engine.py:50-77`, `doom/native.py:16-20`) [code]:

| Array | Type and shape | Meaning |
|---|---|---|
| `ptr` | int64 [n+1] | CSR row pointers, indexed by presynaptic neuron |
| `post` | int32 [E] | postsynaptic index per edge |
| `weight` | float32 [E] | signed mV per presynaptic spike |
| `v`, `g` | float32 [n] | membrane voltage (starts −52) and synaptic variable |
| `refractory` | int16 [n] | steps remaining |
| `drive` | float32 [n] | external current, in mV of steady-state depolarisation |
| `queue` | int32 [19 × n] | delay ring: 19 slots, each a list of neuron indices that spiked |
| `queue_count` | int32 [19] | fill level of each slot |
| `counts` | int32 [n] | spikes in the current call |
| `active`, `active_flag`, `nactive` | int32 [n], uint8 [n], int32 [1] | active set |
| `last`, `previous_drive` | int64 [n], float32 [n] | native kernel only: time each neuron was last brought up to date, and the drive it was integrated under |

Step function, dense reference (`doom/engine.py:14-48`) [code], per 0.1 ms step:

1. For each active neuron: if `refractory > 0`, decrement it. If it is now 0: `v = −52 + (v + 52)·av + drive·(1 − av) + g·(av − ag)/3`, then `g *= ag`, with `av = exp(−dt/20)`, `ag = exp(−dt/5)`. The factor `(av − ag)/3` is the exact one-step solution (`τs/(τm − τs) = 5/15`). If `v > −45`: count a spike and append the neuron to ring slot `(cursor + 18) % 19`.
2. Deliver slot `cursor % 19`: for each neuron that spiked 18 steps ago, for each outgoing edge, **skip the target if it is refractory**, else `g[post] += weight` and add the target to the active set.
3. Reset every neuron that spiked in this step: `v = −52`, `g = 0`, `refractory = 22`.

So the order is integrate, threshold, deliver, reset. A spike at step t reaches `g` at t+18 and first affects `v` at t+19. A neuron that fires at t is frozen for steps t+1 to t+21 and integrates again at t+22.

Native kernel (`doom/kernel.cpp:7-56`) [code]: same model, but subthreshold evolution is lazy. Each neuron carries `last`; `evolve(i, now)` applies the closed-form solution over the `d` elapsed steps at once, using lookup tables of `exp(−dt·d/20)` and `exp(−dt·d/5)` for d < 1024 (`kernel.cpp:13-22`). A neuron leaves the active set when `v ≤ −45` and `drive ≤ 7` and `drive + g ≤ 7` (`kernel.cpp:37`), meaning it cannot reach threshold without a new input. It is woken by an incoming spike or a changed drive. All neurons are brought up to date at the end of each call so voltages can be read (`kernel.cpp:55`). The file's docstring says "Native SIMD" (`doom/native.py:1`) but the code is scalar and single-threaded [code].

Refractory handling: counter is int16, 22 steps. `v` and `g` are both frozen while refractory (no decay), and arriving input is discarded, not saved. `doom/engine.py:37-39`, `doom/kernel.cpp:17-19,45` [code].

Input model: constant current only. `drive` is added inside the membrane equation. There are no Poisson inputs, and driven neurons keep their refractory period. `doom/engine.py:88-93` [code]. The review says so explicitly: "direct visual current instead of its Poisson optogenetic-style input ... The reference also removes refractoriness for its directly stimulated Poisson targets; this Doom proxy does not." `docs/doom-neuroscience-review.md:133-138` [claim].

Build and binding: `clang++ -O3 -std=c++17 -shared -fPIC`, loaded with `ctypes`; the runtime refuses to load a library whose source or binary SHA-256 differs from the recorded one. `doom/build_kernel.py:12-18`, `doom/native.py:9-11` [code]. Only `dt = 0.1` is accepted (`doom/engine.py:52`).

Measured speed [claim]: Apple M1 Pro, 0.208× real time over a 25-minute segment; median 75.1 ms of kernel time per 28.6 ms simulated interval, maximum 1,158.6 ms. `docs/doom-performance-review.md:8-16`. After forcing `OPENBLAS_NUM_THREADS=1` (the luminance transform was being oversubscribed: 0.493 ms versus 38.065 ms per conversion at 1 versus 10 threads), a short sample ran at 0.662×. `docs/doom-performance-review.md:53-55,103-104`.

### Vision encoder: how a frame becomes drive

- Target cells: `type == 'R1-R6'` photoreceptors. 3,377 exist; 3,335 get a pixel; 42 stay in the graph undriven. `outputs/doom/malecns_v1/manifest.json` [data]
- Position of each photoreceptor: for each R1-R6 cell, sum its contact counts onto [[L1]], [[L2]], [[L3]] targets that have `assignedOlHex1`, grouped by `(assignedOlHex1, assignedOlHex2)`; take the modal column. Map to a plane with `x = h1 − 0.5·h2`, `y = (√3/2)·h2`. `doom/prepare.py:28-43` [code]. Median confidence (share of contacts in the modal column) is 1.0; 15 cells are below 0.8.
- Screen mapping: per eye (by `rootSide`), normalise x and y to 0-1. Left eye `u = 0.60·x`, right eye `u = 0.40 + 0.60·(1 − x)`, `v = 1 − y`. The two eyes therefore overlap in the middle 20% of the screen. `doom/prepare.py:46-51` [code]. The review calls this an arbitrary orientation with no measured optics. The mapped inputs are lopsided: **1,107 left, 2,228 right**. `docs/doom-neuroscience-review.md:85-92` [claim]
- Sampling: bilinear sample of the 640×480 RGB frame at each `(u, v)`, sRGB to linear, luminance `0.2126 R + 0.7152 G + 0.0722 B`. `doom/game.py:92-101` [code]
- Signal: `L ← L + (1 − exp(−interval_ms/10))·(clip(L_frame, 0, 1) − L)`, updated once per call, then `drive = 30·L/(0.02 + L)` mV on each photoreceptor, held for the whole interval. `doom/engine.py:86-92` [code]
- Lamina: every [[L1]], [[L2]], [[L3]], [[L5]] cell gets a constant 12 mV. `doom/prepare.py:66`, `doom/engine.py:91` [code]. Reason given: photoreceptors are histaminergic, so they are inhibitory under the sign policy; without a resting lamina rate, light can change nothing.
- v6 adds 811 R8 cells (330 [[R8p]] driven by the blue channel, 481 [[R8y]] by green, same `30·x/(0.02+x)` law) and flips 390 existing R8→aMe12 edges to positive. `doom_learning_v6/visual.py:50-55,88`, `docs/doom-learning-iteration-log.md:19-30` [code]

### Motor decoder

`doom/engine.py:102-127` [code]. Spike counts per tick are converted to Hz, then smoothed: `rate ← rate·exp(−s/0.1) + raw·(1 − exp(−s/0.1))` (100 ms time constant).

| Mode | Turn | Move | Shoot |
|---|---|---|---|
| `bci` (default, used live) | `clip(0.12 × (DNp20_R − DNp20_L), −6, 6)` degrees per tic | `clip(0.4 × ΣDNpe017 Hz, 0, 20)` | any DNpe017 spike in this tick (raw count, not the smoothed rate) |
| `biological` (comparison) | `clip(0.06 × (DNa02_R − DNa02_L), −6, 6)` | `clip(0.3 × (DNp09 − MDN), −20, 20)` | any [[MN9]] spike in this tick |

Positive turn is to the right in ViZDoom, checked by test. `tests/test_doom.py:72-75` [code]. Readout cells and IDs: DNp20 R 10059, L 10162; DNpe017 L 10527, R 555871; [[DNa02]] R 10360, L 523769; [[DNp09]] L 10783, R 11177; MDN ×4; [[MN9]] L 10331, R 16949. `outputs/doom/malecns_v1/manifest.json` [data]. Sides come from `somaSide`. `doom/prepare.py:54` [code]

### Tick structure

`doom/server.py:108-199` [code]. One loop iteration per Doom tic (35 Hz): read frame, sample retina, compute `steps = round(tick × 10000/35) − cursor` (alternating 285 and 286 substeps, 28.57 ms), advance the brain, decode, send one action, advance the game exactly one tic. Neural and game clocks stay within 0.1 ms. If the brain is ahead of the wall clock the loop sleeps (`server.py:198-199`); if behind, nothing is skipped and the whole game runs slow. The reported speed is displayed.

### Missed

- **Named run conditions as a first-class switch.** `--condition intact | blank_vision | frozen_vision | retina_disconnected | all_edges_disconnected | controls_clamped`, labelled in every output frame. `doom/server.py:54-57,117-121,129-131,254` [code]. Our `Model.control` covers rewiring and sign shuffling only; it has nothing for input ablations (blank, frozen) or an output clamp.
- **Checkpoint and restore of full kernel state**, including the delay ring and decoder filter state, written atomically with a SHA-256 and an identity record (graph hash, kernel hash, seed, decoder, condition); a mismatch refuses to load; two generations kept. `doom/checkpoint.py:14-15,30-77` [code]. Our `Brain` has no state export. The decoder's smoothed rates are part of the state that must be saved.
- **Per-tick audit log**: SHA-256 of the input frame, of the sensory vector, and of the spike-count vector, plus requested and applied actions, as JSON lines. `doom/server.py:138-150` [code]. This makes a run replayable and comparable.
- **Three clocks reported separately**: wall seconds, neural seconds, game seconds, and their ratio. `doom/server.py:165-166` [code]
- **`reset(keep_memory=)`** that restores fast state but can keep learned weights. `doom_learning_v6/brain.py:78-83` [code]
- **Reward and punishment inputs.** Positive score schedules 200 ms of 30 mV on [[LB3c]] sugar cells (`doom/reward.py:9-11`, `doom/engine.py:93`); damage schedules 200 ms of +4 mV on the two [[PPL101]] [[dopamine]] cells (`doom/training.py:47,66`) [code]. We have no channel for an aversive or rewarding event.
- **A general stimulation argument**: `step(..., stimulation=[(indices, current), ...])` adds arbitrary per-cell currents on top of the sensory drive. `doom_learning_v6/brain.py:94-100` [code]. Our `Brain.drive` replaces the value for a population; it cannot add a second current to cells that already have one.
- **Mutable weights for a subset of edges** and a separate "modulatory" delivery path for the 541 [[dopamine]], [[octopamine]] and [[serotonin]] cells, which in the learning kernels stop producing fast excitation and deposit a 100 ms trace on their targets instead. `doom_learning_v6/kernel.cpp:62-69`, `doom_learning_v6/brain.py:51` [code]

### Misunderstandings

- **doomfly has no integer weights, no 8-bit refractory counter, and no sparse spike lists in the sense our section 11.3 implies.** Weights are float32 (`doom/prepare.py:23`); the refractory counter is int16 (`doom/engine.py:68`); the delay ring is a pre-allocated dense `int32[19 × n]` block (12.7 MB) used as 19 index lists (`doom/engine.py:69`). The integer-weight and u8 techniques in our section 11.3 are Strandbeest's own changes (or come from elsewhere), not something inherited from doomfly.
- **Our section 4.2 equations omit two things the kernel does and Shiu does.** On a spike `g` is reset to 0 as well as `v` (`doom/engine.py:46`; Shiu `model.py:55`: `eq_rst: 'v = v_rst; w = 0; g = 0 * mV'`). And `g` does not decay during the refractory period, because `dg/dt` also carries `(unless refractory)` (Shiu `model.py:46`; `doom/engine.py:24-27`). Both are checked against Brian2 2.5.1 by `tests/test_doom_reference.py:21-46`, which requires identical spike bins and `v`, `g` within 0.002 mV on a 4-neuron network with a strong autapse and convergent excitation and inhibition. [code]
- **"Input that arrives while refractory is dropped" is confirmed, and it was a real bug here first.** doomfly originally accumulated those inputs; its review found 39 mismatched neuron/time bins against Brian2 in a 4-cell, 90 ms test and fixed both back ends. `docs/doom-neuroscience-review.md:140-146` [claim], `doom/engine.py:37-39` [code].
- **The prototype's `drive(mV)` matches doomfly's signal; `fire(Hz)` does not exist in doomfly.** A drive of 7 mV or less never fires a silent neuron in this model (the gap is exactly 7 mV and there is no noise). The kernel uses that as its sleep test (`doom/kernel.cpp:37`). So `UNCALIBRATED = 1.0` mV gains in `core.py` would produce no spikes at all.
- **The "biological" readout that our WALK action is built on produced zero actions here.** With [[DNa02]] for turning, [[DNp09]] minus MDN for forward and [[MN9]] for attack, the fly did nothing under visual input. `docs/doom-status.md:25-27` [claim]. The authors then chose DNp20 and DNpe017 because they responded to the screen, and say so: "These cells/gains were selected after observing responses ... There is no fly 'shooting neuron'." `docs/doom-neuroscience-review.md:198-200` [claim].
- **Driving photoreceptors fails for a specific reason.** After one second each of eight test patterns, all 6,865 T4 cells, all 6,720 T5 cells and all 4,064 Kenyon cells had zero spikes. `docs/doom-learning-review.md:17-22` [claim]. Our section 5.1 quotes Strandbeest's 0.9 Hz; this is an independent confirmation with cell counts.
- **Per-side photoreceptor counts are unequal in MaleCNS** (1,107 left versus 2,228 right mapped R1-R6). Any encoder that drives "all cells on a side" injects twice the input on the right. Our research doc section 7 records a left-turn bias under T4/T5 drive; unequal reconstruction completeness per side is a candidate cause to check.
- **The 0.275 mV scale was not refitted.** The review states there is "no biological validation of transferring one global gain from the older brain model to this larger brain-plus-VNC reconstruction." `docs/doom-neuroscience-review.md:162-163` [claim]. Strandbeest's 0.31 is therefore not a doomfly value.

### Details

Sensory channels:

| Channel | Game quantity | Neurons, how selected | Signal | Gain, units | Per side |
|---|---|---|---|---|---|
| Luminance | linear-light luminance at one screen point, 0-1 | 3,335 of 3,377 `type == 'R1-R6'`, positioned by modal `assignedOlHex1/2` of their L1-L3 targets | current | `30·L/(0.02+L)` mV after a 10 ms low-pass updated once per 28.6 ms | left eye covers u 0-0.6, right eye 0.4-1.0; 1,107 L, 2,228 R |
| Lamina bias | none (constant) | all `type in (L1, L2, L3, L5)` | current | 12 mV | none |
| Colour (v6) | linear sRGB blue or green at one point | 330 [[R8p]] (blue), 481 [[R8y]] (green) | current | `30·x/(0.02+x)` mV | same viewports |
| Reward (optional) | positive score | 23 `type == 'LB3c'` | current | 30 mV for 200 ms | none |
| Punishment (v6) | non-fatal health loss | 2 `type == 'PPL101'` | current | +4 mV for 2,000 steps; repeated hits extend it; cancelled at respawn | none |
| Tonic (v6) | none | 2 [[MBON11]], 2 [[PPL101]] | current | 9.87 mV and 11.3125 mV, fitted so the cells fire near 37 Hz and 20 Hz | none |

Motor channels: see the decoder table above. Smoothing 100 ms; clamps ±6 degrees per tic and 0-20 (or ±20) move units; attack is a per-tick event with no smoothing and no refractory.

Runaway and silence:

- With no input the network produces no spikes at all. `docs/doom-neuroscience-review.md:296` [claim]
- The live controls keep firing on a black screen because the 12 mV lamina current is a non-visual drive; removing it silences the controls even with the image present. `docs/doom-neuroscience-review.md:297-299` [claim]. So the "behaviour" is mostly the tonic current, the same finding Strandbeest reported for its throttle.
- No clamp on voltage: strong inhibition pushes `v` below −100 mV. `docs/doom-neuroscience-review.md:160-161` [claim]
- Kenyon cells: rest and reset −60 mV instead of −52 (so a 15 mV gap), plus spike-triggered adaptation of 8 mV decaying with 200 ms, applied to KCs only and integrated exactly. `doom_learning_v6/brain.py:14-16,44`, `doom_learning_v6/kernel.cpp:27-33,46-48` [code]. Adaptation cut KC spikes under a white stimulus from 36,169 to 7,860 but still recruited 1,475 of 4,064 KCs. `docs/doom-learning-iteration-log.md:91-93` [claim]
- Background current is not monotonic: "this recurrent spiking system is not monotonic in bias", so the fitted value is the best observed point of a sweep, not a bisection. `doom_learning_v6/calibration.py:8-10` [code comment]

Discrete actions: shoot is "any spike of DNpe017 in the tick". Arbitrary and stated as such. The alternative, [[MN9]] (proboscis motor neuron) for shoot, is a role analogy only.

Training and controls: the decoder is never trained. Plasticity (v1 to v6) acts on 4,184 existing KC→[[MBON11]] edges with a dopamine-gated rule adapted from Huang et al. 2024; eta 0.001, traces 1 s, weight filter 50 ms, decay 1,800 s, bounds 0.1 to 2.0 of the original weight, updated in bins of at most 10 ms. `doom_learning_v6/rule.py:12-15`, `doom_learning/circuit.py:8-15` [code]. Every validation gate failed: the conditioning assay gave the same 93.79% suppression with and without the imposed reinforcement. `docs/doom-learning-iteration-log.md:133-136` [claim]. Controls run: frozen weights, shuffled reinforcement timing, blank vision, clamped controls, all edges disconnected. There is no control without the connectome (no rewired graph, no plain policy). In the one comparison that bears on vision, **black input scored more kills than live vision** in all three seeds (3, 3, 2 against 1, 1, 1). `docs/doom-neuroscience-review.md:282-288` [claim]

Interface between brain and game: one Python process. ViZDoom is called through its Python binding (`doom/game.py:51-55`); the kernel through `ctypes`. Spectators read the state over plain HTTP GET on `127.0.0.1:8766` (`/state`, `/health`, `/index`, `/segments/...`), published at most 8 times per second as JSON with a base64 JPEG; there is no write endpoint. `doom/server.py:210-241`, `doom/broadcast.py:10-13` [code]

### Design ideas

- **Copy: the Brian2 oracle test.** A 4-neuron graph with an autapse and mixed-sign convergence, three drive phases, run at two call cadences (0.1 ms and 10 ms) against both back ends. `tests/test_doom_reference.py:5-46` [code]. This is the cheapest way to settle our section 4.2 before writing the Rust kernel, and it should be our first kernel test alongside the [[MN9]] check.
- **Copy: the lazy-versus-dense equivalence test** with changing inputs. `tests/test_doom.py:47-55` [code]. An active-set kernel needs a dense twin to be trusted.
- **Copy: the sleep criterion** `v ≤ θ and drive ≤ gap and drive + g ≤ gap` (`doom/kernel.cpp:37`). It is exact, not a tolerance.
- **Copy: bind a native library to its source hash** (`doom/native.py:9-11`). Relevant to shipping wheels.
- **Copy: validate every array before the foreign call** (dtype, contiguity, CSR monotonicity, index bounds, finiteness). `doom/engine.py:57-65` [code]
- **Avoid: calling the kernel with a different interval and expecting the same result.** The sensory low-pass is updated once per call, so "long single calls and multiple short calls need not produce the same neural response". `docs/doom-neuroscience-review.md:102-108` [claim]. Our `Brain.advance(ms)` should keep encoder filters outside the kernel or make them step-size independent.
- **Avoid: choosing readout neurons after looking at responses** and then describing the result as fly behaviour. doomfly labels its default decoder "bci" for this reason. Our `Evidence` enum could carry a value for "selected post hoc for responsiveness".

---

## fly-brain-minecraft

What it is: a Fabric mod for Minecraft 1.21.1 that runs one Shiu-style LIF brain per fly mob on its own thread, with the widest sensory and motor catalogue of any project here. MaleCNS v1.0 fetched from neuPrint. Java, with Python data tools. Code MIT, bundled connectome CC BY 4.0. One commit; substantial tests (56 JUnit) and headless benches; documentation is unusually specific about what is hand-built.

### Missed

Senses we have no channel for, all implemented in `brain/SensoryEncoders.java` (paths below are under `src/main/java/com/fruitfly/`) [code]:

- **Smell**: per-glomerulus drive on `ORN_<glomerulus>` types, with a table from odour source to glomeruli (`entity/OdorTable.java:34-96`, for example apple → DM1, DM2, VA2, DM4; geosmin-like aversive → DA2, DL4; CO2 → V). Rate `250 Hz × hill(max(0, drive − 0.6·adapted))`, adaptation time constant 2 s, and a bilateral gain `1 ± 0.3·sin(bearing)` so the antenna nearer the source fires more. `SensoryEncoders.java:27,199-218`
- **Hearing**: `subclass:auditory` Johnston's organ cells (114), 150 Hz maximum; a conspecific's song is weighted 0.3 so it does not trigger escape. `SensoryEncoders.java:44-46,235-242`
- **Wind**: `subclass:wind_gravity` Johnston's organ cells (475), per side, 180 Hz maximum, driven by own airspeed with a ±40% left-right split from sideways drift. `SensoryEncoders.java:243-244`, `entity/WorldSenses.java:88-93`
- **Touch by body region**: head bristles `prefix:BM_`; legs `class:mechanosensory_tactile&nerve:ProLN|MesoLN|MetaLN`; wing `...&nerve:ADMN`; notum `...&nerve:PDMN|DMetaN`; abdomen `...&nerve:AbN3|AbN4`; 200 Hz maximum. `SensoryEncoders.java:128-134,246-253`
- **Damage**: drives every bristle group at once (`max(touch, damage)`). `SensoryEncoders.java:246-253`
- **Dust or rain on the head** (grooming trigger): `subclass:grooming` plus `prefix:JO-F`, and eye and taste bristles [[BM_InOm]], [[BM_Taste]]. `SensoryEncoders.java:127-130,245-249`
- **Temperature and humidity**: [[TRN_VP2]] hot, `TRN_VP3a/b` cold, [[HRN_VP4]] dry, [[HRN_VP5]] and [[HRN_VP1d]] moist; 150 and 120 Hz maxima. `SensoryEncoders.java:137-140,260-265`
- **Proprioception**: haltere afferents (`class:mechanosensory_proprioceptive&subclass:haltere`) driven by a wingbeat flag; leg hair plates driven at 45 Hz when the legs are on the ground. `SensoryEncoders.java:135-136,254-255`
- **Taste split by organ**: tarsal ([[LgLG3]], [[LgLG4]], [[WG2]]), labellar ([[LB3b]], [[LB3c]]) and pharyngeal (`PhG1a-c`) sugar cells are separate; labellar cells are driven only once the proboscis is out, which closes a loop through the feed readout. `entity/TasteTable.java:28-30`, `entity/WorldSenses.java:199-207`
- **Contact pheromones**: male foreleg cells `LgLG5-8`, `LgLG1a/b` for female cuticle; [[LgAG1]], [[LgLG2]] for male. `entity/TasteTable.java:49-53`

Actions we have no channel for, all in `brain/MotorMap.java:79-116` [code]: halt (DNg60, DNg74), brake ([[AN19A018]]), take-off (DNp11, [[DNp02]], [[DNp04]]), landing (DNp07, DNp10), flight power and flight yaw (DNg02, DNp03), grooming by body part (antenna DNg62 and DNge078; head DNg12, DNg07, DNg08; leg DNg11; abdomen DNp29), courtship state (pC1), song ([[pIP10]]) and song mode ([[pMP2]]), a wing motor pool (`subclass:wm`) and leg motor pools (`subclass:fl`, `ml`, `hl`) with a right-minus-left asymmetry channel.

Lifecycle and safety:

- **Mode arbitration.** A priority ladder (escape, flight state machine, brake, halt, backward, forward, feed, groom, song, idle) with on-thresholds, an off-ratio of 0.5 for hysteresis, a 250 ms minimum dwell, a 200 ms escape lock-out and a 400 ms minimum flight time. `brain/MotorDecoder.java:74-82,165-224` [code]. Our actions are independent slots; nothing stops "feed" and "walk" from both being non-zero.
- **Event refractory.** One Giant Fiber spike is one jump; further spikes are ignored for 1,500 ms. `brain/MotorDecoder.java:81,156-159` [code]. Our `ESCAPE` event has no refractory.
- **Several flies at once**: one immutable shared `Connectome`, one `LifNetwork` and thread per fly, capped by `maxBrains` (default 4). `FruitFlyConfig.java:24`, `docs/ARCHITECTURE.md:78-79` [code/claim]
- **Pause and resume** of each brain, and a synchronous `tickNow()` for tests. `brain/BrainRunner.java:85-89,96-101` [code]
- **Per-population postsynaptic gain** as a model parameter: `setPostsynapticGain(ids, gain)` multiplies all input to those cells. `brain/LifNetwork.java:216-222` [code]. Our `Model` has `threshold_gap_mv` for the same purpose (Kenyon cells) but no input-gain alternative.
- **Runtime stimulation and watching by population string**: `/fruitfly stim <population> <hz> [seconds]`, `/fruitfly watch <population>`. `README.md:78-79` [claim]. This is our `Brain.fire`/`Brain.rate` exposed as a console.
- **Spike log for display**: a reservoir sample of up to 8,192 spikes per tick with their substep. `brain/LifNetwork.java:384-402` [code]

### Misunderstandings

- **Weight scale goes the other way from Strandbeest.** This project found 0.275 mV too *strong* on MaleCNS and uses `gain = 0.65`, an effective 0.179 mV per synapse. At gain 1.0 Kenyon cells fire at 64 Hz during a sugar stimulus; at 0.75 a grooming stimulus tips the network into runaway within 200 ms (spikes per tick ×5, KCs at 39 Hz, grooming neurons shut off); at 0.55 [[MN9]] is intermittent. `brain/LifConfig.java:33-39`, `docs/VALIDATION.md:253-262` [claim, with bench commands]. An independent Brian2-equivalent study in the same repository recommends lower still, about 0.125 mV, and says the Shiu 80%-of-maximum [[MN9]] criterion lands near 0.21 mV but "inside the runaway regime for non-sugar pathways". `docs/FOLLOWUPS.md:16-22` [claim]. Caveat: this graph keeps only edges with 5 or more synapses (90.3 M of 125 M synapses), so the numbers are not directly comparable with a no-threshold graph. Our research doc section 5.3 gives 0.30-0.32 from Strandbeest; the two projects disagree in direction, and our `Model.strandbeest(weight_mv=0.31)` is the high outlier.
- **Refractory input is handled differently here, and it is the non-Shiu way.** Arriving input is added to `g` even while the neuron is refractory; only the decay and the voltage update are skipped. `brain/LifNetwork.java:326-339` [code], and the architecture note says so: "v and g frozen, inputs still accumulate in g" (`docs/ARCHITECTURE.md:36`). doomfly and fly-craftax both measured Brian2 dropping such input. So this project's rates are not a replication of Shiu's dynamics.
- **Why the visual pathway is silent, stated mechanistically.** "L1 is glutamatergic, so the ON pathway is structurally unreachable in a silent LIF". `docs/ARCHITECTURE.md:118` [claim]. Under the sign policy [[glutamate]] is inhibitory, so L1 can only inhibit [[Mi1]], and a silent [[Mi1]] cannot be inhibited further. With lamina tonic drive, L1/L2/L3 fire about 40/27/33 Hz in the dark and about 10 Hz in light, but [[Mi1]], Tm1-3, T4 and T5 stay at 0. `docs/VALIDATION.md:168-181` [claim]
- **A sub-threshold bias does nothing.** The repository's own correction: a "tonic depolarising bias of 3-6 mV" is "arithmetically impossible. Threshold is 7 mV above rest; in a noiseless LIF a 6.9 mV bias fires at exactly 0.0 Hz". `docs/research/gaps/gap-2.md:50-51` [claim]. Any background-drive option in our `Model` has to be above 7 mV or come with noise.
- **Driving Johnston's organ gravity cells triggers grooming.** Wind/gravity cells at 150 Hz drive the antennal grooming descending neurons aDN1 (DNg62) to 180-210 Hz and aDN2 (DNge078) to 130-160 Hz. `docs/VALIDATION.md:139-154` [claim]. Our `TILT` channel uses exactly this population. In this project `tilt` exists in the frame but is hard-wired to 0 (`entity/WorldSenses.java:97`) and shares the cells with wind through a `max` (`SensoryEncoders.java:243-244`). A tilted robot would, in this model, mostly produce a grooming command.
- **"JO-CE" is not a cell type.** In MaleCNS the gravity and wind afferents are the neuPrint `subclass` value `wind_gravity`, 475 cells, with types JO-CL, JO-CM, JO-DA, JO-DP, JO-ED1, JO-ED2_a/b/c, JO-EV1, JO-EV2, JO-EV3, JO-EV5, JO-EV6 and others. `docs/research/sensory-mapping.md:647-648` [claim, from a neuPrint query]. Our `JO_CE` selector string needs to be a subclass query or an explicit type list.
- **Taste cell types and counts, which confirm ours and name them.** Sugar = [[LB3b]] (11) + [[LB3c]] (23) = 34; water = [[LB3a]] (17); high salt = [[LB3d]] (26, glutamatergic, so inhibitory under the policy); bitter = [[LB1a]] (11) + [[LB1b]] (6) + [[LB1c]] (16) + [[LB1d]] (5) = 38. `docs/research/sensory-mapping.md:274-286`, `docs/VALIDATION.md:46,80` [claim, counts printed by the bench]. These match the 34/17/26/38 in `core.py` and give the selectors that are currently free text. doomfly uses only [[LB3c]] for sugar.
- **MDN is noisy.** "In this model strong sensory input produces diffuse ~13 Hz MDN activity", so backward walking needs more than 20 Hz sustained (rate ceiling 40 Hz × threshold 0.5, 150 ms smoothing). `brain/MotorMap.java:88-90` [code]. This supports the persistence rule in our research doc section 7 and gives a number.
- **The wing motor pool is not usable as a flight gate**: it "saturates under odor/mechanosensation and used to lock the fly in FLYING". `docs/ARCHITECTURE.md:150-152` [claim]. A warning for our `BODY_MAP` and for reading throttle from leg motor pools.
- **Forward walking still does not emerge.** Despite a five-term forward channel, "Descending neurons show a diffuse ~9 Hz mean with no clear steering signal", so approach to food is "a reflex layer, not the connectome". `docs/VALIDATION.md:220-222`, `README.md:48` [claim]. `entity/FlyBody.java:44-82` implements that layer: chemotaxis, aversion, random exploration bouts and collision turns, active only when forward, yaw and backward are all below 0.05 [code].
- **neuPrint's neuron set is not the flat-file set.** 176,422 `:Neuron` nodes here (`tools/fetch_neuprint.py:111`) against 166,700 from the flat annotations with a superclass. Our "166,700" is a property of one filter, not of the dataset.

### Details

Kernel (`brain/LifNetwork.java`) [code]: CSR by presynaptic neuron with **u16 synapse counts** per edge (`:408-414`) and one float scale per presynaptic neuron, `sign × 0.275 × gain` (`:94-100`). This is where integer weights appear in this group. Delay ring is a dense `float[19][n]` of summed input (`:28,86`), not index lists. Refractory is an int "until step" (`:26,246`). Active set with compaction in the integrate loop; a neuron stays active while refractory, has pending input, has injected current, or `|v − rest|` or `|g|` exceeds 0.02 mV (`:357-364`). Integration is parallel over chunks of the active list when 4,000 or more are active; spike delivery is serial (`:269-295`). Threshold test is `v >= −45` (`:333`), Shiu uses `>`. Step is 0.1 ms by default in `LifConfig` but 0.5 ms in the game and in all benches (`docs/VALIDATION.md:18`), with the claim that 0.1 ms "is ~4x slower and changes no fixed point because the integrator is exact per step" (`docs/VALIDATION.md:241-242`). At 0.5 ms the 1.8 ms delay rounds to 4 steps (2.0 ms) and 2.2 ms refractory to 4 steps (2.0 ms).

Two input modes: `setStimulusRate(i, hz)` makes the neuron itself a Poisson generator (per-step probability `hz × dt / 1000`; on a hit it emits a spike, resets, and becomes refractory) (`:152-165,236-251`); `setInjectedCurrent(i, mV per ms)` adds `value × dt` to `v` each step (`:183-196,331`). A current of 0.5 mV/ms is a steady state of 10 mV.

Graph: neuPrint `MATCH (n:Neuron)`, edges with `weight >= 5` by default. `tools/fetch_neuprint.py:111,148,164` [code]. Signs from `consensusNt`, falling back to `predictedNt` (confidence 0.5 or more), then `celltypePredictedNt`; [[acetylcholine]], [[dopamine]], [[octopamine]], [[serotonin]], unclear and empty are +1; [[glutamate]], [[GABA]] and [[histamine]] −1. `tools/build_flyb.py:47-57`, `docs/ARCHITECTURE.md:22-25` [code]

Sensory channels (all Poisson unless marked; `hill(s) = s^1.5 / (0.2^1.5 + s^1.5)`):

| Channel | Game quantity | Neurons and selector | Rate law | Per side |
|---|---|---|---|---|
| Photoreceptors | luminance per column 0-1 from a ray cast (light level × block albedo), half the rays refreshed per tick | R1-R6, R7, R8 of each medulla column (colour ignored), column from strongest hex-bearing target | `80 Hz × eff^0.8`, `eff` = luminance relative to a 1 s adapted level (fraction 0.5) | by eye; 1,769 columns (877 L, 892 R), 1,407 with photoreceptors |
| Lamina tonic | constant | L1, L2, L3 of each column | injected current 0.5 mV/ms (about 40 Hz in the dark); scaled by `1 − eff` in columns with no photoreceptor | by column |
| OFF transient | luminance decrement this tick | L2, L3 of the column | `180 Hz × hill(|ΔL| / 0.3)`, one tick | by column |
| ON transient | luminance increment this tick | [[Mi1]] of the column | same | by column |
| Looming speed | expansion rate of an entity's angular size, deg/s | [[LC4]] (126) | `200 Hz × hill(contrast × e/(e + 200))` | eye that sees it (azimuth sign) |
| Looming size | angular size, deg | [[LPLC2]] (185) | `200 Hz × hill(contrast × exp(−½((size − 60)/25)²))` | same |
| Small object | size under 15°, speed over 5 deg/s | [[LC11]], [[LC18]] | `200 Hz × hill(contrast × v/(v + 100))` | same |
| Fly-like target | small object, another fly, within ±70° | [[LC10a]] | `200 Hz × hill(max(0.4, v/(v+100)))` | same |
| Yaw optic flow | own yaw rate, deg/s | [[HSE]], [[HSN]], [[HSS]] | `200 Hz × max(0, ±yaw)/(|yaw| + 300)`; turning right drives the left HS | by side |
| Pitch and roll flow | own pitch and roll rate | `prefix:VS` | `200 Hz × r/(r + 300)`, ×0.5 on the side opposite the roll | by side |
| Smell | odour concentration per glomerulus, `strength × exp(−distance/λ)` | `ORN_<glomerulus>` per side | `250 Hz × hill(drive − 0.6·adapted)`, 2 s adaptation | gain `1 ± 0.3·sin(bearing)` |
| Taste | contact with a food block or item, 0-1 | GRN types from `TasteTable` | `120 Hz × hill(drive)` | none |
| Sound | level 0-1 in two bands, plus song × 0.3 | `subclass:auditory` | `150 Hz × hill(level)` | both sides equal |
| Wind / tilt | airspeed fraction, or tilt (always 0) | `subclass:wind_gravity` | `180 Hz × hill(max(wind, tilt))` | left and right separate |
| Dust | rain 0.6 | `subclass:grooming`, `prefix:JO-F` | `150 Hz × hill(dust)` | none |
| Touch | collision 0.8 head, 0.5 legs; damage | bristle groups by nerve (see Missed) | `200 Hz × hill(max(touch, damage))` | none |
| Hot, cold, dry, moist | biome temperature, rain, water | [[TRN_VP2]]; `TRN_VP3a/b`; [[HRN_VP4]]; [[HRN_VP5]], [[HRN_VP1d]] | 150 or 120 Hz × hill | none |
| Wingbeat | flying flag | haltere proprioceptors | `150 Hz × hill(1)` | none |
| Ground contact | on-ground flag | leg hair plates | 45 Hz | none |

Sources: `brain/SensoryEncoders.java:26-47,199-335`, `entity/WorldSenses.java:73-304` [code]. A rate under 0.01 Hz is set to 0 (`SensoryEncoders.java:340`).

Motor channels. Each channel value is `Σ weight × min(1, rate / rMax)` over its terms, where `rate` is the population mean over the last 50 ms tick, then a low-pass with the channel's time constant. `brain/MotorDecoder.java:126-152` [code]. Default `rMax` is 50 Hz.

| Channel | Terms (weight, rMax) | Smoothing | Mode threshold | Game action |
|---|---|---|---|---|
| forward | [[DNp09]] 0.3, [[DNg100]] 0.25, DNge053 0.15, DNge050 0.15, [[DNg97]] 0.15 | 150 ms | 0.08 | walk speed fraction |
| yaw | [[DNa02]] R +1 / L −1; [[DNg13]] R +0.5 / L −0.5 (rMax 100); [[DNa01]] R +0.25 / L −0.25 | 100 ms | none | turn rate, positive right |
| backward | MDN 1.0 (rMax 40) | 150 ms | 0.5 | `forward = −0.5 × max(backward, 0.3)` |
| halt | DNg60 0.6, DNg74_a/b 0.4 | 250 ms | 0.25 | forward ×0.2, yaw ×0.1 |
| brake | [[AN19A018]] 1.0 | 250 ms | 0.25 | forward and yaw 0 |
| jump | [[DNp01]], event: any spike in the tick | none | spike | impulse away from the largest looming object and up; then flight |
| take-off | DNp11 0.5, [[DNp02]] 0.25, [[DNp04]] 0.25 | 25 ms | 0.3 | enter flying |
| landing | DNp07 0.5 (rMax 92), DNp10 0.5 | 25 ms | 0.3 | descend |
| flight power | `prefix:DNg02` | 100 ms | 0.3 | stay flying |
| groom (antenna) | DNg62 0.5, DNge078 0.5 | 300 ms | 0.2 | grooming animation, forward 0 |
| feed | [[MN9]] 0.6 (rMax 60), DNg67, DNge080, DNge173, DNge174 0.1 each | 100 ms | 0.2 | proboscis out, eat |
| song | [[pIP10]] | 500 ms | 0.2 | one wing out |
| leg motor, asymmetry | `subclass:fl,ml,hl` (rMax 30), right minus left | 150 ms | none | display only |

Source: `brain/MotorMap.java:79-116`, `brain/MotorDecoder.java:74-82`, `entity/FlyBody.java:88-107` [code]. The body applies a further smoothing `x += 0.35 × (target − x)` per tick (`FlyBody.java:106-107`).

Validation numbers [claim, `docs/VALIDATION.md`, gain 0.65, dt 0.5 ms, i9-14900KF, 8 worker threads]:

- Sugar cells at 80-120 Hz: [[MN9]] 30-90 Hz, Kenyon cells 0 (`:48-67`).
- Bitter plus sugar: [[MN9]] 0 for the whole run (`:97-105`).
- `LC4/R` (55 cells) and `LPLC2/R` (91 cells) at 150 Hz: Giant Fiber 330-370 Hz, [[TTMn]] 60-80 Hz (`:117-128`).
- Two glomeruli at 40 Hz: projection neurons saturate near 410 Hz, all 686 ALPNs average 134 Hz (`:212-218`).
- Speed: 23-37 ms of compute per 50 ms tick for feeding (1.49× real time); 62-67 ms for bitter (0.82×); about 100,000 active neurons in the worst cases (`:228-236`).
- Rejected stabilisers (`:269-274`): delta synapses (runaway at any gain that still drives [[MN9]]), in-degree normalisation at 300 synapses (fixes the antennal lobe but silences [[MN9]] and the Giant Fiber), spike-frequency adaptation ("kills the projection-neuron response", `docs/ARCHITECTURE.md:105-106`).

A vision recipe the authors measured but have not adopted [claim, `docs/research/gaps/gap-2.md:17-43`]: drive only L2 and L3 with Poisson input `200 Hz × (clip(L_filtered − L, 0, 1) + 0.3 × (1 − L))`, never L1, keep 0.275 mV. Reported result: Giant Fiber fires 28-53 Hz for looming and stays silent for static and drifting stimuli, with an emergent anterior/posterior split between [[DNp02]] and DNp11; [[LPLC2]] stays silent; T4 stays at 0. This is the only report in this group of an emergent looming response from lamina-level input.

Discrete actions: jump = Giant Fiber spike (direct biological basis: the Giant Fiber is the escape command neuron and [[TTMn]] its jump motor neuron); feed = [[MN9]] above threshold (Shiu's validated pathway); groom = aDN1/aDN2 (Hampel 2015, reproduced in Shiu 2024); land, halt, backward, song from named literature neurons. No "attack" or "place" action exists. The mapping from each mode to motion is hand-built in `FlyBody`.

Interface: everything is in one JVM. The game thread fills a `SensoryFrame` and submits a closure to the brain thread's lock-free inbox; the brain thread drains the inbox at the tick boundary, runs 50 ms of brain time, runs the decoder in a post-step hook, and publishes an immutable `BrainSnapshot` through a volatile field. `brain/BrainRunner.java:27-31,76,137-165` [code]. Tick rate 20 Hz. Client HUD telemetry every 2 ticks (10 Hz), about 0.8 kB (`FruitFlyConfig.java:57-61`).

### Design ideas

- **Copy: three engine-independent layers with the same names we already chose.** `SensoryFrame` (plain values the world fills), `SensoryEncoders` (frame to neuron drive) and `MotorMap` + `MotorDecoder` (rates to a command), all in a package with no Minecraft imports. `docs/ARCHITECTURE.md:30-68`. This is our device / encoder / port split, already working in a second language.
- **Copy: the motor map as data.** `Channel(name, tau, spikeEvent).add(spec, weight, rMax)` (`brain/MotorMap.java:19-64`). Normalising each population by its own ceiling rate before weighting is a better primitive than our bare "left minus right", and one `spikeEvent` flag separates rate channels from event channels.
- **Copy: a population selector grammar.** `DNa02/L`, `prefix:ORN_DM1`, `class:gustatory`, `subclass:wm`, `superclass:vnc_motor`, `body:10783`, intersections with `&`, unions with `,`. `brain/PopulationIndex.java:13-26` [code]. Our `Population.select` is free text waiting for exactly this.
- **Copy: the answer to "what if the brain is slower than real time".** The runner never skips neural time; it publishes a smoothed `realTimeFactor = 0.9·old + 0.1·min(1, tick/wall)` so the body can slow down, and only if it falls more than 10 ticks behind does it drop the backlog. `brain/BrainRunner.java:102-115` [code]. This is one concrete policy for our open question in `core.ticks`.
- **Copy: an `objectChannels` switch** that turns the analytic feature channels off so the same scene can be run through the photoreceptor path alone. `SensoryEncoders.java:49-53,301` [code]. It keeps the honest comparison one flag away.
- **Copy: label reflex-layer control in the output.** The HUD shows `[REFLEX]` whenever the hand-built layer, not the brain, is steering (`README.md:48`, `FlyBody.java:42-80`). Our `Actions` could carry the same flag.
- **Avoid: a hidden fallback controller.** The reflex layer is on by default (`FruitFlyConfig.java:50`) and produces most of the visible locomotion. For a robot this is the section 5.4 problem in its plainest form.
- **Avoid: sharing one population between two channels with `max`** (wind and tilt here). It makes the channels indistinguishable downstream.

---

## neurocraft-fly-public

What it is: a Minecraft 1.21.5 Fabric mod plus a local Python "neural service", connected by an authenticated loopback WebSocket. The network is the same retained MaleCNS graph as doomfly but run as a **leaky tanh rate model with a 10 ms step**, not a spiking model. Hand-chosen population readouts select scripted body programs. MIT. Source release candidate 0.2.0-rc.7 with a very large test and governance apparatus (2,832 Python tests claimed, `docs/MODEL_CARD.md:199`). Not a Shiu model, so its numbers do not transfer, but its interface and packaging are the most developed here.

### Missed

- **Receipts for applied commands.** The body replies to each command with what it actually applied: `requested_motors`, `applied_motors`, `clamp_fields`, `applied_tick`, a `validation` status and the world state before. `packages/protocol/golden/actuation_receipt.json` [data]. Our sinks return nothing, so a clamp or a dropped command is invisible to the caller and to any log.
- **A validity window on every command.** Each action carries `observation_tick`, `target_tick`, `valid_through_tick` and the neural step range it was computed over. `packages/protocol/golden/action.json` [data]. The body applies a command only on its target tick, and "retires" a late one with a neutral action instead of applying it. `docs/adr/0011-lateness-retirement-in-the-command-validator.md:41` [claim]. Our watchdog idea (stop after 500 ms without a command) covers silence but not staleness.
- **Fail-neutral faults.** On timeout, disconnect, invalid state or identity mismatch the body "enters `PAUSED_FAULT`, applies neutral action, clears controller-owned actuation state". `docs/adr/0003-minecraft-and-transport.md:70` [claim]. A `fault` message reports `neutral_applied: true`. `packages/protocol/golden/fault.json` [data]
- **Bounded hand-off queues with stated overflow behaviour**: a one-slot latest-observation queue that counts how many observations it coalesced, and a two-slot command queue whose overflow is an error. `services/neural-engine/src/neurocraft_service/queues.py:12-24,38-49` [code]. The observation message carries `bridge_observations_coalesced` so the brain side knows it missed samples.
- **Control messages**: pause, resume, reset, and named interventions (lesion, stimulation) as protocol messages with acknowledgements. `packages/protocol/golden/control_command.json`, `intervention_control_command.json`, `reset_control_ack.json` [data]; `packages/controller-runtime/src/neurocraft_controller/__init__.py` exports `NamedLesion`, `NamedStimulation` [code].
- **Fail-closed population binding.** Each selector declares the count it expects and construction refuses on any drift; populations must also be pairwise disjoint. `packages/controller-runtime/src/neurocraft_controller/embodied_senses.py:86-90,322-336` [code]. Our `Population.count` is informational only.
- **Missing and clamped sensor fields are reported, not zero-filled**: every observation has `missing_fields` and `clamped_fields`. `packages/protocol/golden/observation.json` [data]. Our `SenseSlot.take` cannot distinguish "no new sample" from "sensor failed".
- **A no-policy body contract.** `Embodiment` protocol: `identity`, `reset()`, `observe(...)`, `apply(command) -> transition`, `provenance()`, with the rule that a body "has no goal, no target, no reward, no plan, no oscillator and no scripted fallback". `packages/embodiment-runtime/src/neurocraft_embodiment/seam.py:10-15,243-275` [code]. A second body (FlyGym 2.1.0) is an opt-in lane behind the same protocol.
- **Graph controls as a small library**: `shuffled_weights` (permute counts over fixed edges), `degree_preserving_rewire` (directed double-edge swaps, a requested number of swaps, fails if it cannot complete them), `lesion_mask`, and a permuted-sign overlay. `packages/experiment-sdk/src/neurocraft_experiments/controls.py:35-94`, `nulls.py` [code]. This is our section 8.7 already written, including the failure mode we had not specified (what if the swaps cannot all be done).

### Misunderstandings

- **This is not a spiking model and does not use 0.275 mV.** Dynamics: `W_ij = sign × count_ij / max(1, Σ_k count_ik)` (incoming normalisation), `z = 0.9·Σ W·a[n−1] + 1.0·s + p + b`, `a[n+1] = λ·a[n] + (1 − λ)·tanh(z)`, `λ = exp(−10 ms / 50 ms)`, float64, zero baseline, no noise. `docs/MODEL_CARD.md:80-101` [claim; implementation in `packages/neural-runtime/src/neurocraft_neural/full_engine.py`, not read line by line]. If our research doc lists this project among Shiu reimplementations, that is wrong. It is the "20 ms step turns the network into a rate model" case of our section 11.6, at 10 ms.
- **Unknown transmitter is 0 here, not +1.** [[acetylcholine|Acetylcholine]], [[dopamine]], [[octopamine]], [[serotonin]] and tyramine +1; [[GABA]], [[glutamate]], [[histamine]] −1; unknown or unrecognised 0, so those edges carry nothing. `docs/MODEL_CARD.md:103-108` [claim]. Our section 4.3 presents unknown → excitatory as "the Shiu policy"; in this group it is two for (doomfly, fly-brain-minecraft) and two against (this project sets 0, fly-craftax drops the edge).
- **`rootSide` is empty for [[LC4]].** "The census guess of `rootSide` was checked against the pinned table and found null for all 126 [[LC4]] rows; `somaSide` carries the measured 71 L / 55 R split." `packages/controller-runtime/src/neurocraft_controller/embodied_senses.py:13-16` [code comment with fail-closed counts at `:86-88`]. And for sensory afferents the reverse: "Sensory side is rootSide, not somaSide." `events_senses.py:34` [code]. Our `side=` argument needs a per-population rule; one column does not work for both.
- **[[LC4]] is 126 cells and unbalanced, 71 left and 55 right.** Driving "[[LC4]] on a side" at a fixed rate gives the left 29% more input. Same class of problem as doomfly's photoreceptors.
- **A looming drive that reads proximity fires forever at a wall.** The first live session ended with the fly "wedged in a top corner ... until the operator quit" because a standing wall in the front ray was a standing [[LC4]] drive. The fix was to drive [[LC4]] only on the *rise* of proximity above a leaky mean (`drive = max(0, raw − m)`, `m ← (1 − 1/8)·m + (1/8)·raw`, one update per tick, mean initialised to the first sample). `packages/controller-runtime/src/neurocraft_controller/loom_senses.py:9-36`, `embodied_senses.py:721,734-735` [code]. Directly relevant to our proposed "range sensor → looming" channel in `registration.py`: it must encode range *rate*, and must initialise so that an obstacle already present at start-up is not an event.
- **The widely quoted negative result was narrower than stated.** "The connectome is a poor policy network" rested on one ridge readout over a 128-neuron, 887-edge fixture imitating a synthetic open-loop teacher: 95.66× the MSE of a capacity-matched direct controller. It never touched the full network or a closed loop, and the project retracted the general sentence. `docs/adr/0038-trained-readout-result-scope.md:12-38` [claim]. If our section 5.4 cites this project as "a plain network does as well or better", it should carry that scope.

### Details

Population selectors on the flat-file annotation columns, with counts enforced in code:

| Population | Selector | Count (L / R) | Side column | Source |
|---|---|---|---|---|
| [[LC4]] | `type == 'LC4'` | 126 (71 / 55) | `somaSide` | `embodied_senses.py:86-88` |
| Visual | `class == 'visual'` | 6,091 | none | `embodied_senses.py:89` |
| Bristles | `subclass == 'mechanosensory bristle'` | 2,206 | none | `embodied_senses.py:90` |
| Labellar taste | `class == 'gustatory'` and `subclass == 'labellar bristle'` | 163 (82 / 81) | `rootSide` | `events_senses.py:36` |
| Grooming afferents | `class == 'mechanosensory'` and `subclass == 'grooming'` | 65 (40 / 25) | `rootSide` | `events_senses.py:37` |
| [[MN9]] | `type == 'MN9'` | 2 (1 / 1) | `somaSide` | `events_senses.py:38` |
| Antennal motor | `superclass == 'cb_motor'` and `subclass == 'am'` | 13 (6 / 7) | `somaSide` | `events_senses.py:39` |
| [[TTMn]] | `type == 'TTMn'` | 2 (1 / 1) | `somaSide` | `escape_reflex.py:72-76` |

Note the flat-file column values differ from neuPrint's (`mechanosensory bristle` here, `mechanosensory_tactile` in fly-brain-minecraft).

Sensory channels (drive is a dimensionless input to the rate model, gain 1.0, uniform over the population):

| Channel | Game quantity | Population | Encoding | Per side |
|---|---|---|---|---|
| threat_left / right | ray distance to an approaching player or mob | [[LC4]] by `somaSide` | rectified rise of `clip(1 − d/d_max, 0, 1)` over a leaky mean (α = 1/8 per tick) | left ray → left [[LC4]], right ray → right [[LC4]] |
| threat_front | front ray | both [[LC4]] sides | same, half amplitude to each side, per-population sum clipped to 1 | split equally |
| light | local light level 0-15 | 6,091 visual-class cells | `light / 15`, absolute | none |
| touch | collision flag | 2,206 bristle cells | two-sided transient against the leaky mean | none |
| attack | player attack attempt | 2,206 bristle cells | amplitude-1 pulse, eligible 8 ticks | none |
| food | food nearby event | 163 labellar taste cells | amplitude-1 pulse | none |
| brush | brush item used on the fly | 65 grooming afferents | amplitude-1 pulse | none |

Sources: `embodied_senses.py:545-583`, `events_senses.py:32-40`, `docs/MODEL_CARD.md:129-136`.

Motor channels: readouts gate scripted programs; they do not produce motion.

| Source event (must also be observed) | Readout | Threshold | Program |
|---|---|---|---|
| attack attempt | absolute change in [[TTMn]] pair mean | ≥ 0.002 | FLEE |
| player approach | rectified [[TTMn]] "jump" scalar | ≥ 0.01138908104093503 | ESCAPE_JUMP |
| mob approach | same | same | BANK |
| food near | positive change in [[MN9]] pair mean | ≥ 0.0001 | LAND, then FEED on contact |
| brush | positive change in mean of 13 antennal motor cells | ≥ 0.0003 | GROOM |
| light change | absolute change in mean of the two [[DNa01]] | ≥ 0.000001 | HOVER |

`docs/MODEL_CARD.md:131-136` [claim]. Change scores compare with the mean of the preceding four observations; holds 24-60 ticks; global cooldown 120 ticks; the jump mapping is `clip(gain × mean(TTMn) × scale, 0, 1)` added to vertical thrust (`escape_reflex.py:95-100` [code]). The earlier two-sided version drove the fly downward on collision, "a downward slam", and was rectified (`escape_reflex.py:86-94`).

Thresholds of 10⁻⁶ show how small the signals are after incoming normalisation. The same neural input for a player and a mob yields different programs because Minecraft, not the network, supplies the actor category (`docs/MODEL_CARD.md:146-148`).

Discrete actions: there is no "attack" by the fly; the player's attack is an input. Jump from [[TTMn]] has a direct anatomical basis (it is the jump muscle motor neuron); feed from [[MN9]] likewise; groom from antennal motor cells is plausible; "HOVER on light change via [[DNa01]]" is arbitrary and stated as hand-chosen (`docs/MODEL_CARD.md:158-161`).

Runaway and silence: cannot run away by construction (tanh output, each neuron's inputs sum to at most 1 in magnitude, recurrent gain 0.9). With no input, activity stays exactly zero, and baseline CRUISE still moves the body (`docs/MODEL_CARD.md:175-177`). The early visual system is not modelled: light is one scalar on all 6,091 visual-class cells.

Controls compared: original weights, one seeded weight shuffle, no input. In the showcase takes the shuffle "retained five of six target responses" and none appeared with input disabled (`README.md:179-181`) [claim]. The shuffle keeps endpoints and signs, so it is a weak control, and the project says so. No rewired-graph or no-connectome control is available in the live profile.

Interface between brain and game:

- Transport: the Java mod is a WebSocket client (JDK 21 `java.net.http.WebSocket`); the Python service (`websockets==17.0.1`) listens on loopback only. Subprotocol `neurocraft.v2`, JSON text frames, 64 KiB message limit, compression off. `docs/adr/0003-minecraft-and-transport.md:64-66` [claim]. gRPC and embedded Python were considered and rejected (`:100-101`).
- Handshake: `hello` with a 32-byte client nonce and `HMAC-SHA256(token, transcript)`; `hello_ack` with the server's HMAC; the token never crosses the wire. `docs/adr/0007-mutual-hmac-handshake.md:26-28`, `packages/protocol/golden/hello.json` [claim/data]
- Every message carries an `identity` block: run id, session epoch, entity id, and hashes of graph, adapter, dynamics, decoder and observation schema. A mismatch is a fault.
- Observation (20 Hz, one per game tick): `observation_seq`, `game_tick`, `sent_monotonic_ns`, `bridge_observations_coalesced`, `sensors{position_m, velocity_m_s, yaw_rad, pitch_rad, on_ground, horizontal_collision, vertical_collision, in_fluid, local_light, ray_max_distance_m, ray_distances_m[6]}`, `missing_fields`, `clamped_fields`. Units are in the field names. `packages/protocol/golden/observation.json` [data]
- Action: `command_seq`, `observation_seq`, `observation_tick`, `target_tick`, `valid_through_tick`, `neural_step_start/end`, `state_digest`, `motors{forward_thrust, lateral_thrust, vertical_thrust, yaw_torque, pitch_torque}` each in −1..1, `neutral`. `packages/protocol/golden/action.json` [data]
- Timing: five 10 ms neural updates per observation; a command computed from tick T targets T+2 (100 ms budget). The one-tick budget was abandoned after sessions died within two seconds on `DEADLINE_MISSED`; measured step cost on the author's machine was p50 38.9 ms, p99 56.7 ms. `docs/adr/0022-two-tick-action-budget.md:10,15,39`, `docs/ARCHITECTURE.md:74-78` [claim]
- Golden message files are shared by the Java and Python test suites so the two implementations cannot drift. `packages/protocol/golden/` [data]

Packaging and versioning:

- A `uv` workspace with seven Python distributions: `neurocraft-connectome`, `neurocraft-neural`, `neurocraft-protocol`, `neurocraft-controller`, `neurocraft-embodiment`, `neurocraft-experiments`, `neurocraft-service`. Root `pyproject.toml` is a non-installable umbrella (`[tool.uv] package = false`, `pyproject.toml:36`) that lists the seven. All built with `hatchling==1.31.0`; inter-package and third-party dependencies are pinned exactly (`numpy==2.2.5`, `pyarrow==21.0.0`, `websockets==17.0.1`). `pyproject.toml`, `packages/*/pyproject.toml` [code]
- The protocol and connectome packages have **zero third-party dependencies**; only the service depends on `websockets`. Typed (`py.typed`) and checked with `mypy --strict`.
- Version numbers do not line up: every Python distribution and the root are `0.1.0`, while the release is `0.2.0-rc.7`, a number that exists only in `mod/gradle.properties:10` and `CITATION.cff:13` [code].
- Not published to PyPI and no built artifacts. The release is a curated source export with `RELEASE_MANIFEST.json` (schema `neurocraft.public-source-candidate.v1`, 796 files with hashes, `distribution_ready: false`, `status: candidate-pending-release-review`) verified by `python3 -I scripts/build_public_release.py --verify-source .` [data].
- Toolchain is pinned to the patch: "Python 3.13.18 and uv 0.13.6 exactly", enforced by `required-version = "==0.13.6"` (`pyproject.toml:37`). Platform support is one development Mac; Linux "experimental"; Windows unqualified (`docs/RELEASE_SCOPE.md`).
- The optional FlyGym body is deliberately *not* an extra, because `uv` would resolve it into the lock file and the licence audit; it is recorded in a `[tool.neurocraft...]` table and installed by hand. `packages/embodiment-runtime/pyproject.toml` [code]
- The native kernel is C99 loaded by `ctypes`, built by `make`, with a sidecar JSON binding source hash and library hash; a pure-NumPy fallback exists and carries a different identity because its floating-point results differ. Row sums are done left to right by exactly one thread so results are bit-identical across thread counts. `packages/neural-runtime/src/neurocraft_neural/spmv_kernel.py:1-50` [code]
- One console script: `neurocraft-neural-service`. `services/neural-engine/pyproject.toml` [code]

Public API shape: there is no single entry object. Each package exports a flat list of 20 to 40 names. The parts closest to ours (`packages/neural-runtime/src/neurocraft_neural/adapters.py`) [code]:

- `SensorChannel(name, unit, targets=(SensorTarget(body_id, weight), ...), gain=1.0, offset=0.0, clip_min=-1.0, clip_max=1.0, saturation="none"|"tanh")` (`:36-46`). A `unit` string is mandatory (`:96-97`). Targets must have the `sensory` role in the graph (`:129-133`).
- `SensoryAdapter(graph, channels).encode({name: value}) -> EncodedStimulation`; the observation must contain exactly the declared names, no more and no fewer (`:200-205`). Encoding is `clip(gain·raw + offset)`, optional tanh, times each target weight (`:210-217`).
- `MotorPool(name, members=(PoolMember(body_id, weight), ...), gain=1.0, dead_zone=0.0)` (`:247-251`); members must be motor or descending neurons (`:298-302`). `MotorDecoder.decode(state) -> MotorFrame` computes `clip(gain × Σ w·a / Σ|w|, −1, 1)` and zeroes values inside the dead zone (`:358-367`).
- Hard capacity limits: at most 32 sensor channels and 64 sensor targets in total, 16 motor pools and 64 members, weights and parameters at most 8 in magnitude (`:21-26`). The stated purpose is "low-capacity" boundaries, so the interface cannot do the computing.
- `NeuralEngine`, `DynamicsConfig`, and overlays (`SignOverlay`, `WeightOverlay`, `TopologyOverlay`, `DelayOverlay`) for controls. `neurocraft_neural/__init__.py` [code]

### Design ideas

- **Copy: a required unit on every channel, and units in wire field names** (`position_m`, `yaw_rad`, `velocity_m_s`). Our signal dataclasses do the second (`roll_rad`, `growth_deg_s`); `Sense` has no unit field for custom channels.
- **Copy: capacity limits on user-defined channels**, or at least report channel fan-in. It is a simple, checkable guard against section 5.4. Our `fly.sense.add` accepts any encoder.
- **Copy: role checks on targets.** A sense may only drive neurons annotated sensory; an action may only read motor or descending neurons. Our "anatomical mode" could be defined by exactly this test, and "arbitrary mode" by failing it.
- **Copy: split the transport-free protocol into its own dependency-free package** with golden messages. If we add a ROS 2 adapter and a UDP microcontroller bridge, both should share one message definition and one set of fixtures.
- **Copy: `target_tick` on commands and receipts back from the body.** These are the two things a robot bridge needs that an in-process game loop does not.
- **Copy: degrade explicitly.** When the C kernel is missing, the fallback is used but recorded with its own identity and a reason string. Our Python reference versus Rust kernel should be distinguishable in any saved result.
- **Avoid: exact patch-level pins of interpreter and package manager for users.** Installation here requires one specific `uv` and Python patch release and has been done on one machine. This is the opposite of our "pip-installable without a toolchain" requirement.
- **Avoid: version numbers that live in different places.** Python packages say 0.1.0, the release says 0.2.0-rc.7.
- **Avoid: a hash on everything.** Identity hashes on graph, kernel and configuration are useful. Hashing every encoded vector and decoded frame in pure Python (`adapters.py:63-72,221-236`) puts cryptography in the control loop.
- **Avoid: a five-axis command type as the only motor currency.** They later had to carry the whole neural state alongside it for a legged body (`seam.py:17-25`). Our typed action slots avoid this.

---

## flyhard

What it is: a trained rate model on MaleCNS connectivity that moves a NeuroMechFly foreleg (MuJoCo, via FlyGym) to turn a passive steering wheel, whose measured angle steers a CARLA car. MIT. A one-day pilot with one training seed. It is not a Shiu model and not a simulation of the fly: connectivity is unsigned and every edge is trained. Mostly useful to us for its body-side mechanics and clock handling.

### Missed

- **A measured actuator in the loop.** The network never commands the car. It commands seven leg joint targets; a wheel with no actuator turns through a constraint at the foot; the wheel's *measured* angle becomes CARLA steering, which agrees with the mapping to within 1.86e-9. `src/flyhard/cockpit.py:73-75,113`, `docs/carla-video-2026-09-09.md:25` [code/claim]. The causal check is a matched run with the grip disabled: peak steering falls by more than 99.98% (`docs/carla-video-2026-09-09.md:27`). Our prototype has no notion of verifying that an output had a physical effect.
- **Slew-rate limit on every joint target**: 3.0 rad/s, applied in the body, independent of the controller. `src/flyhard/cockpit.py:32,133-135` [code]. Our `_shape` has a magnitude limit and a dead band but no rate limit.
- **Joint-level outputs.** Seven position targets for one leg at 200 Hz. We decided legged robots get high-level commands only; this is the one project here that outputs joint angles, and it needed training to do so.

### Misunderstandings

- **This is not connectome dynamics in our sense.** State update: `state ← (1 − leak)·state + leak·tanh(W·state + drive)`, with `W = (count / total incoming count) × (0.05 + 0.90·sigmoid(edge_gain))`, all weights positive, transmitter predictions "downloaded but ... not yet used". `src/flyhard/connectome.py:53-59,73-78`, `docs/pilot-2026-09-09.md:47` [code]. The 25,563,197 edge gains and 165,122 leaks are all trained (25,728,319 parameters). State is reset to zero at every 50 ms decision and run for four updates (`src/flyhard/motor_policy.py:28-30`), so it is a four-layer recurrent function with no memory.
- **The interfaces are random.** Ten input features are assigned to the 6,365 `superclass == 'vnc_sensory'` neurons by a random index and a random sign; the output is a fixed random 7 × 708 projection of the `vnc_motor` neurons. `src/flyhard/motor_policy.py:15-17`, `scripts/train_wheel.py:69` [code]; counts from `docs/pilot-2026-09-09.md:23` [claim]. Nothing is anatomical beyond the superclass. This is our "arbitrary mode" (section 8.3) in pure form.
- **A different neuron count again**: `status == 'Traced'` gives 165,122 neurons, 25,563,197 edges and 124,025,046 synapses, and the script notes this "differs from the published headline census" of 166,691. `scripts/prepare_graph.py:52-62`, `docs/pilot-2026-09-09.md:45` [code]. So 166,700 (superclass filter), 166,691 (paper), 165,122 (Traced) and 176,422 (neuPrint) are four different node sets for "MaleCNS v1.0". Our `Brain(dataset="malecns-1.0")` must name the filter.

### Details

- Sensory channels: requested wheel angle / 0.5, its square, measured wheel angle / 0.5, and seven joint angles as `(q − neutral) / scale`, all clamped to ±2, written as a current into `vnc_sensory` neurons. `src/flyhard/motor_policy.py:23-27` [code]
- Motor channels: `action = neutral + scale × tanh(state[vnc_motor] · D)`, `D` a frozen random matrix rescaled once so each output has standard deviation 0.15. `src/flyhard/motor_policy.py:34,36-43` [code]
- Training: behaviour cloning from an inverse-kinematics teacher, 1,200 demonstrations, Adam at learning rate 0.04, 600 updates, batch 16, 186 s on an A6000, 3.0 GB peak. Result 0 of 100 held-out targets before, 100 of 100 after, one seed. `scripts/train_wheel.py:86-98`, `docs/pilot-2026-09-09.md:27-36` [code/claim]
- Controls: the only comparison is the same model before training. The report says it "does not establish that fly topology is better than a shuffled graph or an ordinary policy"; a conventional-policy baseline and degree-preserving shuffled graphs are planned, not run. `docs/pilot-2026-09-09.md:39`, `docs/experiment-plan.md:126-128` [claim]
- Clocks: neural decisions 20 Hz, joint commands 200 Hz, body physics 20 kHz (50 µs step), CARLA world and cameras 25 Hz, all advanced to common endpoints; maximum camera/body clock mismatch 0.537 µs. `src/flyhard/cockpit.py:30-31`, `docs/carla-video-2026-09-09.md:17-19` [code/claim]. 24 simulated seconds took 82.9 wall seconds.
- Interface: one Python process holds PyTorch and MuJoCo; CARLA is driven through its client API in synchronous mode. `scripts/capture_carla_cockpit.py` [not read in full]
- A practical PyTorch note: sparse-CSR backward on the full graph tried to allocate 101.57 GiB; a custom autograd function computing the edge gradient as `dot(dL/dY[i], X[j])` in chunks of 262,144 edges brought it to about 3 GB. `src/flyhard/connectome.py:11-41` [code]. Relevant only if we ever train on the graph.
- Runaway: tanh and incoming normalisation; not applicable to a spiking kernel. Early visual system: not used at all; "Vision and the brain's sensory pathways have not been demonstrated" (`docs/pilot-2026-09-09.md:49`).

### Design ideas

- **Copy: an intervention that breaks the output path** as a standard check (grip disabled, wheel locked, pedal contact blocked). For a robot: run with motors unplugged or wheels lifted and confirm the logged commands and the logged motion separate.
- **Copy: validate by replay.** A fresh physics run driven only by the recorded neural actions reproduces every joint position exactly. `docs/carla-video-2026-09-09.md:29` [claim]. With a simulated body this is a cheap determinism test for `fly.step`.
- **Copy: state the timing convention in the trace** ("activity at decision start caused the following 50 ms of body motion", `scripts/train_wheel.py:37`).
- **Avoid: describing a model with 25.7 M trained parameters and random interfaces as fly-brain control.** The project itself does not, but its framing shows how far "connectome-based" can stretch.

---

## fly-craftax

What it is: a hobby project that runs the Shiu LIF model in JAX on the MaleCNS brain (no VNC) and plays Craftax-Classic, first with a fixed descending-neuron readout and then with a PPO-trained linear readout. MIT. Small (about 1,500 lines of Python), with a Brian2 oracle and the cleanest set of controls and negative results in this group.

### Missed

- **Internal state as sensory input.** Hunger → `NPFL1-I` (2 cells); thirst → `class == 'hygrosensory'` (66 cells); fatigue → [[ER5]] (21 cells); each at `deficit/9 × 100 Hz`. `flycraftax/drive.py:30,42-50`, `tracker.md:46-47` [code]. We have no channel for battery level or any internal variable. Their caveats: hunger is a 2-cell channel; thirst and fatigue use "proxy cell types"; and "Fatigue via [[ER5]] cannot propagate: [[ER5]] is purely inhibitory into a zero-baseline network" (`tracker.md:120-122`).
- **Batched brains.** State arrays are `(B, N)`; one sparse matrix serves all environments; `reset_envs(state, done)` resets only the brains whose episode ended. `flycraftax/brain.py:39-45,145-152` [code]. Our `Fly` owns one `Brain`; a per-brain reset mask is the minimal API for several flies on one kernel.
- **A "sleep" action** read from `FB6*` and `FB7*` fan-shaped-body tangential cells. `flycraftax/readout.py:32` [code]
- **A per-run silencing mask** multiplied into delivered spikes (`flycraftax/brain.py:115`), so silencing does not need a rebuilt weight matrix. Our `Brain.silence` says "zero every connection", which implies rebuilding.
- **Readout normalisation from a baseline run**: each signal is z-scored against its mean and standard deviation under a random policy, with a floor on the standard deviation of one spike per window per cell. `flycraftax/readout.py:56-68` [code]

### Misunderstandings

- **Brian2's refractory semantics, measured.** The docstring of `step` records probes against Brian2 (`flycraftax/brain.py:83-96`) [code comment]:
  - "Brian2 skips *every* write to them while a neuron is refractory -- not just the ODE. A synaptic `g += w` (and a Poisson `v += kick`) landing on a refractory target is dropped outright ... a 6000-synapse input delivered at step 39 to a neuron that spiked at step 30 left g at exactly 0.0."
  - "A neuron that spikes at step t is frozen for t+1..t+21 and accepts input again at t+22", so the counter is decremented before it is tested. A neuron kicked every step spikes at steps 1, 24, 47 (interval 23 steps).
  - "Reset runs after the synapse slot, so a kick landing on a spiking step is wiped."
  This agrees with doomfly in every point and should replace the "written from memory" note in our section 4.2.
- **Poisson input in Shiu is a voltage kick, not a rate on the neuron.** `kick = 0.275 × 250 = 68.75 mV` added to `v` with probability `rate × dt` per step, and driven cells get `rfc = 0`. `flycraftax/brain.py:22,58-64,117-119` [code], matching Shiu `model.py:85-92` (`target_var='v'`, `weight = w_syn × f_poi`, `neu[i].rfc = 0`). Our `Brain.fire(population, hz)` should be specified this way if it is to reproduce Shiu's [[MN9]] numbers; fly-brain-minecraft's version (the neuron becomes a generator and keeps its refractory period) is a different input model.
- **A per-step bias is step-size dependent.** Their tonic lamina input is added to `v` once per step, so it "settles at `bias / (1 − b)` mV above rest -- about 200x the per-step value at dt = 0.1 ms, so 0.04 mV/step is roughly 8 mV ... the same `bias` at a different dt is a different current". `flycraftax/brain.py:97-104` [code comment]. Our `Brain.drive(mv)` should mean steady-state millivolts (as doomfly's does), never a per-step increment.
- **[[DNp09]] is silent here too.** "`forward` is exactly 0 in every unshuffled condition" over 2,000 actions × 8 environments. `tracker.md:99` [claim]. Together with doomfly's zero-action result this is two independent MaleCNS projects in which [[DNp09]] does not fire under photoreceptor-level visual input. Our `WALK` action reads [[DNp09]].
- **The left-right turn difference is tiny and biased.** The turn signal has a measured baseline of 4.06 Hz toward one side; subtracting it "on the 25 Hz spike lattice inverted the standing bias", so they force the turn baseline to zero. The observed "100:1 left-turn asymmetry rests on four single neurons and is non-visual". `flycraftax/readout.py:93-95`, `tracker.md:53,99` [code/claim]. Compare our research doc section 7 ("the model turns left more readily than right").
- **The sugar check did not reproduce on MaleCNS with this selection.** Driving all 165 labellar taste cells at 100 Hz for 500 ms: "MN9_L fires 2-10 Hz over seeds, MN9_R never (net-inhibitory in-edges), ~9.5k active neurons vs Shiu's 404. Rate does not rise with drive and drops above 100 Hz". `tracker.md:78` [claim]. They attribute it to having "no sugar-specific GRN labels, so the [[MN9]] validation drives all 165 labellar GRNs (sugar, bitter, water together)" (`tracker.md:121`). fly-brain-minecraft shows the sugar subtypes *are* identifiable ([[LB3b]], [[LB3c]]) and that bitter cells silence [[MN9]], which explains this result. Our section 4.5 validation target needs the 34 sugar cells specifically.
- **Unknown transmitter means the edge is dropped.** Sign from `consensus_nt`, fallback `celltype_predicted_nt`, else 0 and the edge is removed. `flycraftax/data.py:63-65,99` [code]

### Details

Kernel: dense, not event-driven. `W` is a JAX `BCOO` sparse matrix of shape (N, N) with rows = postsynaptic; each step does `W @ delayed_spikes` for the whole batch. Delay ring is a dense float32 array `(18, B, N)`; refractory int32 `(B, N)`. `flycraftax/brain.py:39-45,53-55,114-116` [code]. Exact exponential update with `c = (b − a)·τs/(τm − τs)` (`:32-36`). Measured on an RTX 4090: 3,817 steps per second at batch 1 (0.38× real time), 152 steps per second at batch 32, under 1 GB; "Sparse matvec is 90% of the step and gather-bound, so batching scales poorly". `tracker.md:76` [claim]

Graph: flat annotations with `superclass` set and not starting with `vnc` (about 146k neurons); the traced-only edge file with `weight >= 5` (about 5 M edges); side is `somaSide`, falling back to `rootSide`, then `unknown`. `flycraftax/data.py:57,66,75` [code]

Sensory channels:

| Channel | Game quantity | Neurons | Signal | Gain | Per side |
|---|---|---|---|---|---|
| Luminance | frame luminance at a point on a radial map around the agent (angle = azimuth, distance = elevation) | `R1-R6`, column from modal L1-L3 target | Poisson kick | `value × 100 Hz` | left hemifield to left eye; 491 left and 585 right columns; 1,983 outer photoreceptors missing from the traced-only file |
| Colour | blue, green channel | [[R8p]] (blue), [[R8y]] (green) | Poisson kick | `value × 100 Hz` | same |
| Lamina bias | constant | [[L1]]-[[L5]] | bias | 0.04 mV per step (about 8 mV) | none |
| Hunger | `(9 − food)/9` | `NPFL1-I` (2) | Poisson kick | × 100 Hz | none |
| Thirst | `(9 − drink)/9` | `class == 'hygrosensory'` (66) | Poisson kick | × 100 Hz | none |
| Fatigue | `(9 − energy)/9` | [[ER5]] (21) | Poisson kick | × 100 Hz | none |

Sources: `flycraftax/retina.py:16-17,56-68,91-105`, `flycraftax/drive.py:13,29-50` [code]

Motor channels (fixed readout): population mean rate over 200 steps (20 ms), z-scored, `argmax`, and no-op unless the best z is at least 1.0. `flycraftax/readout.py:46-60` [code]

| Action | Neurons | Signal |
|---|---|---|
| forward | [[DNp09]] | mean rate |
| backward | [[MDN]] | mean rate |
| turn left / right | [[DNa01]] + [[DNa02]], left minus right, and its negative | difference, baseline forced to 0 |
| do (interact) | [[MN9]] | mean rate |
| sleep | types starting `FB6`, `FB7` | mean rate |

One spike in a 20 ms window is 50 Hz for one cell (`SPIKE_HZ`, `readout.py:17`), so the effective thresholds are "1/2/1/1/2/10 spikes per window" (`tracker.md:99`). **This is the same 20 ms tick as our prototype**: with two-cell populations the per-tick rate is a lattice of 25 Hz steps, and any per-tick decoder is deciding on single spikes.

Discrete actions: "do" (Craftax's interact, attack and collect) is mapped to [[MN9]], the proboscis motor neuron; "sleep" to dorsal fan-shaped-body cells. The first is an analogy (mouth action), the second follows the sleep literature. Both are stated as not validated: "Locomotion DN mapping is from optogenetics and hobby projects, not validated in the Shiu model" (`tracker.md:119`).

Calibration sweep (`tracker.md:95`) [claim]: over weight 0.275 and 0.44 mV and lamina bias 0.04, 0.06, 0.10 mV per step, a dark screen always gave *higher* L1 rates than a real frame (so light does suppress the lamina), the active fraction never exceeded 0.139 (no runaway on the thresholded brain-only graph), and [[DNp09]] fired only at 0.275 / 0.10. Light modulation of L1 falls as bias rises: 26%, 14%, 7%.

Results with controls (`tracker.md:97-99,105-107`) [claim]:

- Zero-shot, mean survival over 8 environments: full 154.8, black screen 138.5, frozen frame 145.0, inputs disconnected 168.0, shuffled wiring 164.9, random actions 114.1. No condition separates from `full`. "`black` and `static` match `full` action-for-action to within 0.01, so vision contributes nothing to behaviour"; "pure noop out-survives the wired fly".
- PPO on a linear readout of 1,314 descending-neuron rates (learning rate 3e-3, 76,800 environment steps, 58.6 min): more achievements, not longer survival. On a held-out seed: trained 176.4, trained with black screen 204.4, frozen frame 143.8, disconnected 159.4, **open-loop alternation of forward and interact 192.9**, random 149.9. Conclusion in their words: "the trained readout is best described as a clock with a small drive-dependent jitter, not a visually guided policy".

The controls: black, static (first frame held), disconnected (all Poisson input zero, bias kept), shuffled (edge targets permuted, in-degree distribution kept), random policy, and open-loop alternation. `flycraftax/loop.py:15-17,43,99-111` [code]. No plain-network control without the connectome was trained, but the open-loop clock plays that role and wins.

Interface: everything is one JIT-compiled JAX `lax.scan` over actions: observation → drive → 200 brain steps → readout → environment step. `flycraftax/loop.py:94-131,146` [code]. There is no process boundary.

### Design ideas

- **Copy: the ablation set as an enum on the rollout** (`ABLATIONS`, `POLICIES`), with an assertion that the label matches how the agent was built so a run cannot be mislabelled (`flycraftax/loop.py:85-86`).
- **Copy: an open-loop baseline matched to the trained policy's action mix.** It is the cheapest test of whether closed-loop sensing matters, and it is what exposed the PPO result.
- **Copy: assert index ranges in NumPy before handing arrays to the compiled kernel.** "JAX drops out-of-range scatter indices silently" (`flycraftax/brain.py:49-52,59-63`). The same class of bug exists across an FFI boundary.
- **Copy: version the derived-graph cache by loader version and threshold** (`connectome_v{N}_t{threshold}.npz`, `flycraftax/data.py:10,90`), and invalidate a retina cache when the neuron count changes (`flycraftax/retina.py:46-48`).
- **Avoid: `argmax` over heterogeneous neural signals as an action selector.** With thresholds of one or two spikes, the outcome is set by the normalisation floor ("the floor sets the gain", `tracker.md:95`), not by the brain.

---

## Across these repositories

Patterns that recur:

1. **Photoreceptor-level vision does not propagate in the uniform LIF model, in three independent MaleCNS implementations.** doomfly: T4 and T5 at zero spikes. fly-brain-minecraft: [[Mi1]], Tm1-3, T4, T5 at zero. fly-craftax: black and frozen screens behave identically to live vision. All three add a tonic lamina current because photoreceptors are histaminergic and inhibitory; the current then becomes the main source of downstream activity (doomfly's controls fire on a black screen). The mechanistic explanation is fly-brain-minecraft's: L1 is glutamatergic, so the ON pathway cannot be switched on from silence. Our decision to inject at feature-detector cells stands; none of these projects validates the Farnebäck encoder, since none uses one.
2. **[[DNp09]] does not fire.** Zero actions in doomfly's biological decoder, exactly zero in fly-craftax, and a hand-built reflex layer in fly-brain-minecraft. Forward walking from descending neurons is the least supported part of our `WALK` action.
3. **Feeding and escape are the pathways that work**, where they were tested with the right cells: sugar ([[LB3b]], [[LB3c]]) → [[MN9]] at 30-90 Hz and bitter suppression; [[LC4]] + [[LPLC2]] → Giant Fiber at 330-370 Hz → [[TTMn]]. Both in fly-brain-minecraft only; doomfly and fly-craftax did not test them cleanly.
4. **Every project marks its own interface as engineered**, and the two that ran input ablations (doomfly, fly-craftax) found the ablated condition did as well or better. No project in this group shows the real wiring beating a control on a task.
5. **Brian2 refractory semantics are now pinned by two independent measurements** (doomfly test, fly-craftax probe): input to a refractory neuron is dropped, `g` is frozen and then reset to 0 on a spike, a neuron is frozen for 21 steps and integrates again on the 22nd. fly-brain-minecraft does not follow this.
6. **Common tick sizes**: 20 ms (fly-craftax, ours), 28.57 ms (doomfly), 50 ms (both Minecraft projects, flyhard). All hold the sensory input constant within a tick and all call back into host code once per tick.
7. **Event detection is "any spike in the tick"** for jump (fly-brain-minecraft) and shoot (doomfly), with a refractory added by the more careful project (1,500 ms).
8. **Exponential smoothing of rates before decoding**: 100 ms (doomfly), 25-500 ms per channel (fly-brain-minecraft), a four-observation mean (neurocraft). Nobody uses the 4-5 s baseline subtraction that Strandbeest describes; fly-craftax's z-score against a random-policy baseline is the nearest equivalent.
9. **Native kernels are C or C++ loaded through `ctypes` and bound to a source hash** (doomfly, neurocraft). Neither uses a binding generator.

Disagreements:

| Question | doomfly | fly-brain-minecraft | neurocraft | flyhard | fly-craftax |
|---|---|---|---|---|---|
| Node set | superclass set, not glia: 166,700 | neuPrint `:Neuron`: 176,422 | same as doomfly | `status == Traced`: 165,122 | superclass set, not `vnc_*`: about 146k |
| Edge threshold | none | 5 or more | none | none | 5 or more (traced-only file) |
| Weight per synapse | 0.275 mV, not refitted | 0.179 mV (gain 0.65); own study says 0.125 | normalised by in-degree | normalised, then trained | 0.275 mV |
| Unknown transmitter | +1 (flag to flip) | +1 | 0 | signs unused | edge dropped |
| [[histamine\|Histamine]] | −1 | −1 | −1 | unused | −1 |
| Input signal | current, mV | Poisson generator and current, mV/ms | dimensionless drive | current | Poisson kick 68.75 mV, bias mV/step |
| Input during refractory | dropped | accumulated | not applicable | not applicable | dropped |
| Weight storage | float32 per edge | u16 count per edge, float per presynaptic neuron | float64 normalised | float32 | float32 BCOO |
| Step | 0.1 ms | 0.5 ms | 10 ms | 12.5 ms equivalent | 0.1 ms |
| Kernel | event-driven, lazy, serial | event-driven, parallel integrate | dense SpMV, threaded C | dense SpMV, GPU | dense SpMV, GPU |
| Speed, one brain | 0.2-0.66× (M1 Pro) | 0.8-1.5× (i9, 8 threads, dt 0.5 ms) | about 39 ms per 50 ms (M4 Max, 8 threads) | not comparable | 0.38× (RTX 4090) |
| Kenyon cell fix | rest −60 mV plus adaptation 8 mV / 200 ms | input gain 0.25 | none | none | none |
| Turn readout | [[DNa02]] R − L (unused); DNp20 R − L | [[DNa02]] + 0.5 [[DNg13]] + 0.25 [[DNa01]], R − L | [[DNa01]] pair (as a gate) | none | [[DNa01]] + [[DNa02]], L − R |
| Side column | `rootSide` for eyes, `somaSide` for readouts | neuPrint side | `somaSide` central, `rootSide` sensory | none | `somaSide` then `rootSide` |

All turn readouts agree on direction: the right-side neuron turns the fly right. Our "[[DNa02]] left minus right, positive = left" is consistent with them.

Items for the prototype, in order of how much they change it:

1. Fix section 4.2 from the code: `g = 0` on reset, `g` frozen while refractory, input dropped while refractory, Poisson as a 68.75 mV kick with refractory 0 on driven cells. Add the Brian2 toy-graph oracle as the first kernel test.
2. Name the graph filter in `Brain(dataset=...)`; "malecns-1.0" alone is ambiguous across four node counts and two edge thresholds.
3. Give `Population` a real selector grammar, an enforced count, and a declared side column. Replace `JO_CE` with the `wind_gravity` subclass or explicit types; set sugar to [[LB3b]] + [[LB3c]], water [[LB3a]], high salt [[LB3d]], bitter `LB1a-d`.
4. Normalise per-side drive per cell or report cell counts per side; [[LC4]] is 71/55 and mapped photoreceptors 1,107/2,228.
5. Define `drive` as steady-state mV and note that 7 mV or less produces nothing.
6. Add mode arbitration, event refractory, a rate limit, and a staleness rule (target tick) next to the existing limit and dead band.
7. Add input-ablation controls (blank, frozen, disconnected) and an open-loop baseline beside the rewired and shuffled-sign graph controls.
8. Treat tilt → gravity afferents with care: in the one project that drove those cells, the downstream result was grooming.
