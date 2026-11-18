Repositories reviewed (all under `.local/reference/`): fly-brain-drone, fly-self-driving, FlyPong, fly-flappy, flyt3, gnat, fly-wirehead, flyfear.

Method: source read, nothing executed from the repositories. Two data files were parsed with my own script to recover parameters the code reads at run time (`fly-flappy/public/brain/meta.bin`). Evidence tags: `[code]` I read the code that does it; `[claim]` prose only; `[data]` read out of a shipped data file. Paths are relative to each repository.

Headline: of eight projects, only **gnat** (FlyWire, 668 neurons) gets usable closed-loop behaviour out of anatomical inputs and descending-neuron readouts, and it does so with five engineered additions to the neuron model. Both robotics-like projects end up **not** using a spiking connectome for control: fly-brain-drone falls back to FlyVis plus hand-written rules after its MaleCNS LIF path failed every benchmark; fly-self-driving trains 25.7 M gains inside the graph by backpropagation, with random input and output maps.

---

## fly-brain-drone

What it is: MuJoCo quadrotor that searches for a coloured target from its own camera. MaleCNS v1.0 through neuPrint (`male-cns:v1.0`, token needed), **subnetwork only** (31,120 to 31,532 neurons of the visual motion pathway), own PyTorch LIF at 1 ms. MIT. Simulator only, no hardware. Largely AI-written but with an unusually candid "honesty ledger". The MaleCNS LIF path is **not** in the working controller: the shipped `search`/`demo` commands run pretrained FlyVis plus an engineered colour readout (`src/cli.py:62-70`, `PROJECT_STATUS.md:10-21`).

### Sensory channels

| Channel | Quantity | Neurons and selection | Signal | Per side |
|---|---|---|---|---|
| Brightness, LIF path `[code]` | Mean brightness of the left and right half of a 160x120 frame (`src/vision/encoder.py:165-182`), or a two-sensor bearing model `clip(fwd ± lat, 0, 1) / (1 + 0.1 d²)` (`encoder.py:43-91`) | `type in [R1-R6, R7d, R7p, R7y, R8d, R8p, R8y]` (`src/brain/pathways.py:26`) | Injected current, arbitrary units that act as mV: `drive = 15.0 * (1 - brightness)`; light **reduces** drive (`encoder.py:180-181`, `src/experiments/phase2_visual_response.py:29-44`) | By `instance` suffix `_L` / `_R`, because `somaSide` is null for `R1-R6` (`pathways.py:179-188`) |
| "Rest of brain" `[code]` | Constant | Every non-photoreceptor neuron in the subnetwork | `AMBIENT_DRIVE = 8.5`, chosen to sit above the 7 mV threshold gap (`phase2_visual_response.py:46-57`) | none |
| Looming, LIF path `[code]` | Wall proximity from **world coordinates**, `1 / (1 + dist²)` weighted by lateral direction (`encoder.py:119-162`) | `type in [LC4, LC6, LC16, LPLC1, LPLC2, LC11, LC12, LC15]` (`pathways.py:105`) | Extra current `5.0 * signal` on top of ambient (`src/experiments/phase6_navigation.py:91-92`) | instance suffix |
| Retina, FlyVis path `[code]` | 160x120 RGB, fovy 90 (`src/drone/drone.py:77`) resampled by `BoxEye(extent=5, kernel_size=13)` to 91 ommatidia (`src/vision/flyvis_backend.py:103`, `PROJECT_STATUS.md:130-132`) | FlyVis input cells R1 to R8 | R1 to R6 = RGB mean, R7 = blue (UV proxy), R8 = green, values 0 to 1 (`flyvis_backend.py:213-231`) | one cyclopean eye |
| Obstacle rays `[code]` | 5 `mj_ray` casts at -60, -30, 0, 30, 60 degrees (`drone.py:233-258`) | none, goes to hand-written rules | metres | left/right mean |

### Motor channels

| Channel | Neurons | Decoding | Smoothing and thresholds | Command |
|---|---|---|---|---|
| Yaw, LIF `[code]` | Originally [[DNa02]] L/R; replaced by HS/VS: `type in [HSN, HSE, HSS, HST, VS, VST1, VST2, VSm]` per side (`pathways.py:71`, `src/control/motor_decoder.py:81-94`) | `yaw = 3.0 * (mean_left - mean_right)` (`motor_decoder.py:76,96-101`) | Activity is a per-step EMA of spikes, decay 0.9 (`phase4_closed_loop.py:41,78`) | yaw, positive = left |
| Avoidance `[code]` | [[DNp01]] pair for urgency; LC populations for direction | `urgency = max(DNp01_L, DNp01_R)`; `avoid = urgency * (right_loom - left_loom)`; `yaw += 2.0 * avoid` (`motor_decoder.py:148-181`) | same EMA | added to yaw |
| Rescue phototaxis `[code]` | Photoreceptors L/R (reads the input layer back) | mean >= 0.095: spin at 0.6; else `yaw = 12 * (right - left)`, forward only if `abs(diff) <= 0.02` (`motor_decoder.py:194-242`) | | yaw, forward gate |
| Optic flow, FlyVis `[code]` | T4a-d, T5a-d population means | `horizontal = 0.5 * (T4b + T5b - T4a - T5a)`, `vertical = 0.5 * (T4c + T5c - T4d - T5d)` (`flyvis_backend.py:46-54`) | clipped to ±0.3 | yaw damping term |
| Food salience `[code]` | none (computed on the hex-sampled receptor drive) | `red = 3L - G - B`; `w = max(red - G - 0.08, 0)`; `error = -sum(v*w)/sum(w)/extent`; `conf = min(1, sum(w) / (0.03 n))` (`flyvis_backend.py:289-310`) | visible if `conf > 0.02` | target bearing |
| Final controller `[code]` | | `yaw = (2.2*error if visible else 0.65) - 1.5*clip(motion_x, ±0.3)`; `forward = visible and abs(error) <= 0.70` (`src/experiments/phase25_r7_r8_food_search.py:73-78`) | | yaw rate, forward on/off |

### From command to vehicle `[code]`

- Yaw is a desired rate: `clip(yaw, ±1) * 1.5 rad/s`, closed by a rate loop `torque_z = 0.08 * (desired - omega_z)`, with roll and pitch rate damping `-0.1 * omega` (`drone.py:160-182`).
- Forward is an **external force**, not thrust vectoring: 1.5 N along body +X with viscous drag `1.5 * v`, capped at 2.0 N (`drone.py:135-158`). Rotors only hold hover thrust.
- Up/altitude: never neural, always 0 (`motor_decoder.py:16-20,45-46`).
- Limits and fallbacks: yaw clip; force cap; rotor thrust clip `[0, 4 x hover]` (`src/drone/physics.py:52`); `reset_if_unstable` teleports to a safe pose if height > 3 m (8 m default), speed > 15 m/s or state is non-finite (`drone.py:201-224`); the dashboard pauses the round after a recovery (`src/visualization/flyvis_dashboard.py:930-936`); looming-escape direction is latched for at least 90 physics steps and until 1.35 m clearance (`src/control/flight_behavior.py:33-68`). No watchdog, no E-stop.
- Loop: MuJoCo timestep 0.005 s, 200 Hz (`src/environment/world.py:60`). LIF path: one 1 ms LIF step per 5 ms physics step, so brain time runs at one fifth of body time and nobody remarks on it (`phase4_closed_loop.py:77-83`, `src/brain/neurons.py:20`). FlyVis path: one frame every 20 physics steps = 10 Hz of simulated time (`phase25:18,67`), but FlyVis is advanced with `dt = 1/50` per frame (`flyvis_backend.py:67,190-193`), a 5x time-base mismatch. Phase 17 ran FlyVis at 2 Hz (`phase17_flyvis_camera_search.py:23`).

### Missed

- **No flight channel exists anywhere in this space.** The project looked for a forward or altitude pathway and found none it could justify: "FORWARD/UP are NOT grounded in any verified pathway" (`motor_decoder.py:16-20`). Our catalog has `walk` only. A drone user needs a steer-only action (yaw rate) that does not imply a walking throttle, and documentation that altitude and forward speed must come from the user's own controller.
- Random-fraction lesion as a first-class control (`lesion_mask`, 10/20/30 % of neurons; `src/brain/simulator.py:108-113`, `src/experiments/benchmark.py:160-167`). Our `silence(population)` covers named groups only. Note the semantic difference: here a lesioned neuron still integrates but never emits; Shiu zeroes its connections.
- Colour (R7/R8) as a sense. We list no colour channel.
- A benchmark harness with non-neural controls built in: `rule_based` (same two sensor scalars, hand formula) and `random` (smoothed random-walk yaw) run on identical trials (`benchmark.py:71-78,120-125`).
- Divergence reset for the simulated body, and a paused state after recovery, as safety behaviours distinct from actuator limits.

### Misunderstandings

- **[[DNa02]] left-minus-right is not a safe default steering readout on MaleCNS.** In the 31k-neuron pathway [[DNa02]] receives only 3 to 4 connections from HS/VS, and they are unequal: DNa02_R gets 72 synapse-weight from 4 connections, DNa02_L 66 from 3. At gain 0.3 the right cell out-fires the left whichever eye is stimulated (`docs/scientific_assumptions.md:91-103`, `motor_decoder.py:54-64`) `[claim, query results not in repo]`. Our research doc 5.6 lists "motion drives [[DNa02]] asymmetrically" under "what does work"; here it did not, and the bias was structural. Baseline subtraction must be on by default, and a population readout (HS/VS, or the wider DN family below) should be offered.
- There is **no direct T4/T5 to [[DNa02]]** and no direct T4/T5 to [[DNp01]] edge; HS/VS and [[LC4]]/[[LPLC2]] are required intermediates (`pathways.py:79-83,96-119`) `[claim]`. HS/VS also projects to DNp17 (12 cells), DNpe008 (19), DNb03 (4), DNg41 (2), DNg46 (2) (`pathways.py:137-151`). The central complex has zero direct edges to or from this pathway (`pathways.py:123-135`).
- Driving photoreceptors with a uniform LIF does not produce motion signals, even with a real moving bar: T4/T5 forward-versus-reverse difference was -0.011 to +0.024 spikes over 400 steps (`scientific_assumptions.md:405-437`). Adding per-type time constants, per-edge delays, graded cells and a three-branch Mi/Tm correlator reached "roughly 55%" (`PROJECT_STATUS.md:79-84`, machinery at `simulator.py:52-90,254-321`). This agrees with research doc 5.1 and 6.3 and is the strongest independent confirmation of them in my set.
- A sign convention bug survived four phases of demos: the mixer applied yaw with the wrong sign, so every closed-loop demo before the fix turned the wrong way (`scientific_assumptions.md:276-300`, `physics.py:42-46`). Our `Walk.turn` docstring ("-1 right to 1 left, like ROS angular.z") needs an executable test against a body, not only a comment.

### Details

- neuPrint counts: 176,422 `:Neuron` nodes, 165,122 with status "Traced", 141,781 with `somaLocation` (`src/brain/connectome.py:59-66`). So "165,122" in our research doc 3.1 is the Traced subset, not a contact-count threshold.
- Type names and counts (2026-09-16 query): `R1-R6` is one combined type, 3,377 cells; R7 d/p/y 82/332/482; R8 d/p/y 76/330/481; L1 to L5 about 1,770 to 1,790 each; [[Mi1]] 1,773; Tm1 1,777; T4a-d 1,684/1,690/1,778/1,709; T5a-d 1,664/1,715/1,720/1,620 (`pathways.py:157-162`).
- Strong edges: [[LC4]] to [[DNp01]] about 6,362 total weight, [[LPLC2]] to [[DNp01]] about 4,862, T5d to [[LPLC2]] 4,817 connections / 19,165 weight (`pathways.py:100-114`).
- LIF parameters: tau_m 15 ms, rest -52, threshold -45, refractory 2 ms, dt 1 ms, weight = `gain * count * sign` with gain 0.2 (unfit), one-step delay, no synaptic variable (`neurons.py:15-20`, `simulator.py:323-336`). Signs: ACh +, [[GABA]]/Glu/[[histamine]] -, DA/5-HT/OA/unclear + (`neurons.py:32-41`).
- neuPrint practicalities: `fetch_neurons` and `fetch_adjacencies` exhausted memory; lean Cypher with server-side `sum(c.weight)` fixed it (`connectome.py:21-25,111-127`). A cache keyed by name alone silently served a stale subnetwork after the type list changed (`connectome.py:106-109`).
- Building the external-input tensor each step cost 83 % of closed-loop wall time; a persistent buffer with in-place index fills gave 792 to 1,126 steps/s (`simulator.py:358-366`).
- Benchmark, N = 6 per condition, food-reach rate: connectome 0.167, lesion-10 0.0, lesion-20 0.167, lesion-30 0.0, rule-based 0.167, random 0.167 (`experiments/results/benchmark_summary.csv`). The connectome controller is indistinguishable from random.
- FlyVis ablation, three paired starts: 1,122.7 steps camera-only versus 1,044.7 with FlyVis damping, 6.95 % fewer (`experiments/results/flyvis_ablation.csv`, `PROJECT_STATUS.md:60-70`). FlyVis contributes damping only; target finding is the colour rule.
- A learned linear readout of R1 to R6 activity scored 94.4 % visibility in one scene and 27.8 % (57.1 % left/right sign) on a held-out background (`PROJECT_STATUS.md:91-96`).

### Design ideas

- Copy: every population constant carries its literature citation and the date it was verified against the dataset (`pathways.py`). Our `Population` has `select` and `count`; add `source` and `verified`.
- Copy: decoder constructors fail loudly if a population resolves to the wrong count ("Expected exactly one DNp01_L and one DNp01_R ... Re-verify", `motor_decoder.py:130-134`).
- Copy: the per-stage, baseline-subtracted LEFT / RIGHT / NEUTRAL diagnostic for locating where a signal dies along a pathway (`scientific_assumptions.md:314-326`). This is a reusable validation tool for any sense-to-action pair.
- Copy: `MotorCommand` records which fields are neural and which are caller-set (`motor_decoder.py:40-47`). Our `Walk` should make the same distinction visible, for example when throttle falls back to a constant.
- Avoid: phase-numbered experiment scripts that each rebuild the loop by hand (30 of them).

---

## fly-self-driving

What it is: the MaleCNS graph (165,122 Traced neurons, 25,563,197 edges, built by MarkUnthank/flyhard as `graph-traced-v1`) used as the sparsity mask of a **trainable recurrent rate network** that steers a car in a numpy ray-cast street simulator. Not LIF, not Shiu. MIT. Simulator only. Built by agents in a few weeks; one training seed per condition. It is a patch set and task suite on top of flyhard.

### Sensory and motor channels `[code]`

| Channel | Quantity | Neurons and selection | Signal |
|---|---|---|---|
| Camera | 64x32 grayscale, ray-cast, every 50 ms (`tasks/street/street_env.py:24,28,329-331`) | all 4,114 nodes with `superclass == 'ol_sensory'` (`tasks/street/train_street.py:207`) | Each neuron reads **one random pixel with a random sign**, drawn once with seed 123: `drive = clamp((pix - 0.5) * 2, ±2) * sign` (`train_street.py:29-40`). No retinotopy, no sides. |
| Steering | | all 708 nodes with `superclass == 'vnc_motor'` | `steer = 0.5 rad * tanh(state[motor] @ d)`, `d ~ N(0,1)/sqrt(708)` frozen, rescaled once so the untrained output std is 0.5 (`train_street.py:34,45-46,54-58`) |
| Speed (task v6) | | second fixed vector over the same 708 | `14 m/s * sigmoid(.)` `[claim: docs/method.md:11; that code is not in the repository]` |

### From command to vehicle `[code]`

Kinematic bicycle, wheelbase 2.6 m, fixed 8 m/s, decision period 50 ms, steering clipped to ±0.5 rad and slew-limited to 4 rad/s (`street_env.py:22-26,146-153`). Four graph updates per decision, state carried across decisions and zeroed at episode start (`train_street.py:42-43,138`). No safety layer or fallback; an episode ends at the first collision or off-road event (`street_env.py:159-168`). In v6 the speed output "never dropped below 7.1 m/s" and the one time braking was needed it hit the pedestrian (`docs/results.md:35`) `[claim]`.

### What is trained, how, and against what

- Model `[code]`: `value_e = base_e * (0.05 + 0.90 * sigmoid(gain_e))` with `base_e = count_e / sum of counts into the postsynaptic neuron`; `leak_i = 0.05 + 0.90 * sigmoid(l_i)`; `state = (1 - leak) * state + leak * tanh(W @ state + drive)` (`flyhard-patches/connectome.py:119-145`). **Unsigned**: every edge is positive, no transmitter data is used ("E01 uses unsigned transmission", `connectome.py:4-5`).
- Trained: 25,563,197 edge gains + 165,122 leaks = 25,728,319 parameters. Input and output maps are frozen random. So this is **not** a fixed reservoir with a trained readout; it is the reverse.
- How `[code]`: behaviour cloning from a pure-pursuit expert with noise sigma 0.06 on the executed steering (`train_street.py:70-86,181`); truncated BPTT over windows of 16 decisions (default 8), batch 4, Adam lr 0.04, gradient clip 1.0, MSE on steer/0.5, two warm-up decisions without gradient (`train_street.py:227-246`); 1,200 updates; then DAgger, 3 rounds x 500 updates on 30 roads with the expert relabelling the states the policy reached (`train_street.py:89-122,252-261`).
- Controls `[claim: docs/results.md, numbers in results/*.json]`:

| Model | Street with traffic (of 20) | Flat road (of 20) |
|---|---|---|
| Connectome + DAgger, window 16 | 20, 19, 19 on three sets | |
| Same recipe, rewired graph | 16 | "did as well or better" |
| MLP, one hidden layer of 40 (46k params) | 18 | 16 to 20 over 3 seeds |
| Linear | 12 | 4 to 19 |
| Connectome, state reset each decision | | 3 to 7 |
| Connectome, state carried | 12 (cloning only) | 17 |

- The rewired control `[code]`: `graph['col'] = rng.permutation(n)[graph['col']]` (`train_street.py:204-205`). This relabels the presynaptic index of every edge through one node permutation: each neuron keeps its in-degree and incoming weights, the out-degree sequence is shuffled across neurons. The prose says "permuted over all edges" (`docs/method.md:33`); the code is a node relabelling.
- Speed task v6: rewired 5/20, a second training seed of the real graph 13/20 (`docs/results.md:27-33`).

### Missed

- **Per-tick episode recording as a deliverable.** `record_episode.py` writes pose, commands, every other agent, the exact frame the brain consumed, and the state of all neurons with a soma position (`activity [T, 140,024] float16`, plus `motor [T, 708]`), so any renderer can replay it later (`tasks/street/record_episode.py:54-95`). We have no recording or replay concept.
- Batched lockstep evaluation of many bodies against one model (`train_street.py:133-162`; state is `[neurons, batch]`). Our `Brain` is one fly.
- The finding that **carrying state between decisions** is what made the graph usable (3/20 to 17/20; `docs/results.md:46-47`). Our tick model already carries state; the lesson is to never offer a reset-per-tick mode as a default.

### Misunderstandings

- Our research doc 8.3 describes "arbitrary mode" as "a fixed recurrent network and a trained readout". This project shows the other variant (frozen random readout, trained internal gains) and its control result is mixed: the specific wiring did not matter on the easy task and a 46k-parameter MLP beat it; the wiring pulled ahead only on the harder task, with one seed. Label any such mode as engineering, not fly biology, and ship the rewired control with it.
- Research doc 3.1 guessed that the 165,122-neuron graph "drops connections below 3 contacts". This graph has 165,122 neurons and 25.56 M edges, so 165,122 is the Traced filter with all edges kept (`README.md:3`).

### Details

- Superclass strings: `ol_sensory` (4,114 in the Traced graph; 6,098 in the 166,700 graph, see fly-flappy), `vnc_motor` (708). Our "815 motor neurons" = 708 `vnc_motor` + 107 `cb_motor`.
- Kernel `[code]`: PyTorch's CSR-value backward allocated a dense N x N intermediate (101.57 GiB) on the full graph; a custom `autograd.Function` computes the exact edge gradient `dot(dL/dY[i], X[j])` in chunks (`flyhard-patches/connectome.py:15-53`). cuSPARSE re-converts a transposed CSR on every call; caching the transposed structure is "2.5x faster" `[claim]` (`connectome.py:44-67`). MPS has no sparse CSR, so gather + chunked `index_add_` over 4,194,304 edges per chunk (`connectome.py:70-100`).
- Cost: 1,200 updates took 5,788 s on Apple MPS (`results/street/street-v5-measured-stateful.json`, `training_seconds`); "about 35 minutes on one H100" `[claim]`.
- Graph identity is pinned by sha256 in every result file (`graph_sha256: eff4093b...`).

### Design ideas

- Copy: `rollout(seed, policy, steps)` where `policy(image, car) -> command` (`street_env.py:369-381`). The expert, the baselines and the brain all fit the same callable, which is what makes controls cheap.
- Copy: typed failure causes (`off_road`, `parked_car`, `oncoming_car`, `traffic_car`) rather than one success bit.
- Copy: `FLY_TASK_VERSION` keeps old task versions bit-reproducible when the scene generator changes (`street_env.py:34,82-98`).
- Copy the honesty rule: "one training seed per condition ... we report gaps, not verdicts".

---

## FlyPong

What it is: Pong paddle driven by a MaleCNS v1.0 subgraph fetched from neuPrint (44,989 neurons, 1,157,952 edges; `connectome_data/metadata.json`). Dimensionless LIF in numpy/scipy, 4 substeps per game frame. Dopamine-gated three-factor plasticity. No licence file. Portuguese README of 1,300 lines recording 18 "findings", most of them negative. Research-grade as a log of pitfalls, not as a controller.

### Channels `[code]`

| Channel | Quantity | Neurons and selection | Signal |
|---|---|---|---|
| Ball position | ball y as a Gaussian bump along a 1-D "retina", scaled by ball proximity | role `photoreceptor`: neuPrint regex `R[1-8](-6)?[dpy]?` (`fetch_connectome.py:45`), ordered by the first principal component of each cell's presynaptic-site centroid (`fetch_connectome.py:77-116`) | Current per substep: `6.0 * (0.3 + 0.7 * (1 - x/width)) * exp(-0.5 * ((pos - y/h) / 0.08)²)` (`game/sensory_map.py:6-27`) |
| Reward | bounce +1, miss -1, optional shaping | `PAM.*` (positive) and `PPL1.*` (negative), 332 cells in total | Current 8.0 for 6 steps (`main.py:25-26,196-212`) |
| Paddle | | `DNa10.*|GF|GiantFiber.*|DNp01.*` = 4 cells; "up" = instance ending `_R`, "down" = `_L` (`sim/network.py:205-215`) | Spike counts over the 4 substeps: `diff = (down_mean - up_mean) - baseline_diff`; `abs(diff) < 0.15` gives 0, else ±1 (`game/motor_read.py:5-23`); `baseline_diff` measured over 200 frames with the ball parked at centre (`main.py:171-194`) |

Other roles in the subgraph: `interneuron` (L1-L5, [[Mi1]]/4/9, Tm1/2/4/9; 28,699), `motion` (T4*, T5*; 13,585), `object` ([[LC4]], [[LPLC2]]; 311), `target` ([[LC10a]]; 275).

### Missed

- **A reward input and a plasticity hook.** `dopamine = 0.90 * dopamine + (PAM_rate - PPL1_rate)`; `dw = 0.02 * dopamine * pre_trace * post_spike` on the synapses from motion/object/target cells onto the descending cells only; traces decay 0.85 per step; accumulated change clipped to ±3.0 around each synapse's initial weight (`sim/network.py:19-22,107-122,261-288`). Our prototype has no way to say "this is good" to the brain. The result here is negative (below), so this argues for an extension point, not a built-in.
- **Decoder calibration against a neutral stimulus** before the run, to remove a structural bias between the two readout groups (`main.py:171-194`). Our decoders have a slow running baseline only.
- Causal pruning as a kernel option: keep nodes that lie on a path from any driven population to any read population (forward BFS intersected with backward BFS), always keeping the I/O roles (`sim/network.py:139-203`). This is the general form of the untested reduction in research doc 11.3.
- A synthetic graph generator with the same schema for offline tests, stamped as synthetic in its metadata (`fetch_connectome.py:154-257,293-296`).

### Misunderstandings

- **Their photoreceptor population contains no R1-R6.** The regex matches [[R7d]], [[R7p]], [[R7y]], [[R8d]], [[R8p]], [[R8y]] but not the MaleCNS type string `R1-R6`; the returned count, 1,783, is exactly 82+332+482+76+330+481 (`connectome_data/metadata.json` versus fly-brain-drone `pathways.py:159`). The authors did not notice. Inference from counts, not stated in the repository. Lesson for our `Population.select`: selection must be exact-match lists checked against expected counts, never loose patterns.
- [[DNa02]] again fails as a visually driven readout: in this subgraph it receives **zero** synapses from [[LC4]], [[LPLC2]], T4 or T5; the two Giant Fibers receive 146 and 165 from [[LC4]]/[[LPLC2]] (`README.md:256-289`, Achado 6). Its input is dominated by central-complex heading cells (PFL3: 736 synapses; `docs/achado-16-viabilidade-complexo-central.md:11-13`) `[claim]`. They switched to DNa10, which gets 801 synapses from [[LC10a]], yet [[LC10a]] is only about 2.7 % of DNa10's input (`README.md:1211-1213`) `[claim]`.
- Weights here are **unsigned**: `weight * 0.3`, no neurotransmitter lookup anywhere (`sim/network.py:94`). Histaminergic photoreceptors and GABAergic cells excite. Any behaviour reported is of a different network than the signed one.
- Photoreceptors have no direct edges to T4/T5 (zero edges between the two roles before lamina and medulla types were added; `fetch_connectome.py:46-53`). Obvious to a fly biologist, but it cost them a full iteration; an induced subgraph needs an audit of edges per role pair.

### Details

- LIF: `tau_m = 10` steps, rest 0, reset 0, threshold 1, refractory 2 steps, `v += (I - (v - rest)) * dt / tau` (`sim/neurons.py:6-36`). Weight = raw contact count x 0.3; mean plastic weight about 10.8, so one presynaptic spike moves the cell by about 1 threshold.
- neuPrint regex is a **full match** (`=~`): `T4` matches nothing, `T4.*` is needed (`fetch_connectome.py:41-44`).
- `somaLocation` exists for 11 of 1,783 photoreceptors; presynaptic-site centroids exist for all (`fetch_connectome.py:100-107`). The PCA axis was never shown to be dorsoventral and the resulting ball-to-readout relation was not monotonic (`README.md` Achado 3).
- Plasticity verdict `[claim, README]`: no learning in any variant (sparse, dense, shaped reward, isolated synthetic channel). Mechanism found: negative reward events outnumber positive ones, so the rule depresses every eligible synapse. Two fixes (frequency normalisation, tonic baseline) were implemented (`sim/network.py:23-27,272-283`) and tested: one made it worse (p = 0.009), one had no effect (p = 0.98).
- A linear no-network baseline with the same one-frame delay and sensory resolution scores 100 % on every seed (`game/baseline_policy.py`, `README.md:1262-1268`).
- One game seed locked into a degenerate periodic orbit in three separate experiments and inflated averages each time (`README.md:1286-1308`). Closed-loop metrics need a check for periodic lock-in.
- Sharing one RNG stream between game physics and a new stochastic mechanism made the no-plasticity control "improve" in 100 % of seeds (`docs/GUIA-PARA-PROJETOS-SIMILARES.md:90-103`).

### Design ideas

- Copy: `docs/GUIA-PARA-PROJETOS-SIMILARES.md` as a checklist for our data layer: audit real partners of every candidate input and output cell before choosing it; check returned counts; audit edges per role pair; do not trust `somaLocation`; clip plastic deltas, not absolute weights; separate RNG streams per mechanism; report p-values with few seeds.
- Copy: the evolution code inherits hyperparameters only, never learned weights (`evolution/genome.py:1-8`).
- Avoid: splitting a readout pool "first half / second half by index". It put both Giant Fibers in one group and both disconnected [[DNa02]] in the other (`README.md:256-300`, Achado 6).

---

## fly-flappy

What it is: browser Flappy Bird where a Web Worker steps all 166,700 MaleCNS neurons (25,088,107 connections) at 50 Hz. The brain is a web export from alextitonis/fly.ai (`python -m flybrain export --web`, with `sensory_input=False`: edges **into** sensory neurons removed). The neuron model is fly.ai's, not Shiu's. TypeScript, no licence file, small and AI-written (`prd.md` is a 3,100-line generated spec).

### Channels `[code]`

| Channel | Quantity | Neurons | Signal |
|---|---|---|---|
| Approach | `a = clamp(1 - distanceToPipe / 300)` | [[LC4]] both sides (126 cells: L 71, R 55 `[data]`) | added to membrane each 20 ms tick, in units of threshold (`src/brain/FlyEncoder.ts:6,11`, `src/brain/flyBrain.worker.ts:16,19`) |
| Approach | `clamp(0.9 a + 0.04)` | [[LPLC2]] both sides (185: L 94, R 91) | same |
| Gap above / climbing | `clamp(abs(err)/240)` if gap is above, plus `0.35 * clamp(abs(vy)/520)` if rising | [[LC10a]] left (135) | same |
| Gap below / falling | mirror | [[LC10a]] right (140) | same |
| Flap, "pure" mode | | [[DNp01]] (2 cells) | any [[DNp01]] spike in a tick counts; **2 spiking ticks within 100 ms, then a 120 ms cooldown**, gives one flap (`src/brain/FlyDecoder.ts:4-11`, `worker.ts:20`) |
| Flap, trained modes | | 12 features: `TARGET_DN` L/R (DNae002, DNae001, DNg111, DNge109, DNb01, [[DNg13]], DNge103, DNp54), `LOOM_DN` L/R (DNa07, DNae004, DNg40, [[DNp04]], DNp06, DNp103, DNp34, DNp35, DNp71, DNpe025, DNpe045, DNpe056), `ESCAPE_DN` L/R ([[DNp01]], [[DNp04]], DNg40, DNp71), DNae002 L/R, DNg111 L/R, [[DNp01]] L/R (`worker.ts:15`) | feature = fraction of the group that spiked this tick / 0.3, capped at 1 (`worker.ts:18`); EMA `0.86 / 0.14`; logistic regression (`src/brain/Readout.ts:6-10`) |

### The trained readout does almost nothing

- Teacher is a hand rule: flap if (bird more than 8 px below gap centre and `vy > -60`) or within 38 px of the gap bottom (`worker.ts:21`).
- Online: SGD lr 0.018, positive class weight 2, L2 5e-4, weights clipped to ±6 (`worker.ts:22`). Fast: 1,200 synthetic ticks, standardise, 120 epochs at lr 0.12, 80/20 split (`worker.ts:23-24`).
- After fitting, weights are **overwritten by hand**: `w[0] >= 0.8`, `w[1] <= -0.8`, `w[4], w[5], w[10], w[11] >= 0.35` (`worker.ts:25`).
- The decision is then gated by a second hand rule: flap only if `learned >= threshold` **and** bird below `gapCentre + 8 - (learned - 0.5) * 12` **and** `vy > -70` (`src/brain/TrainedFlightPolicy.ts:4-9`). In "fast model" mode the threshold is 0 (`worker.ts:19`), so the hand rule decides and the readout moves the trigger line by at most ±6 px.
- No non-connectome control. This is the cleanest example in my set of research doc 5.4 ("the interface can do all the work").

### Missed

- Graph integrity check at load: neuron and connection counts in the manifest must equal those parsed from the binary, and `neurons === 166700` (`src/brain/BrainLoader.ts:7`, `worker.ts:9`).
- `reset(seed)` as a first-class call that clears membrane, drive, traces and decoder state and reseeds the noise generator (`worker.ts:29`).
- A stated policy for a brain that cannot keep up: the main thread drops a tick if the previous one has not returned (`src/brain/FlyBrain.ts:18`). The body never waits for the brain.
- Event decoding parameters as data: spike-count threshold, window and cooldown (`FlyDecoder.ts:4`). Our `escape` event has none of the three.

### Details

- fly.ai parameters `[data, header of public/brain/meta.bin]`: `dt 0.02 s, tau 0.1 s, gain 3.0, tonic 0.14, noise_hz 1.2, noise_amp 0.22`, `sensory_input: false`. Update `[code]`: `x = exp(-dt/tau) * v + gain * sum(w of neurons that fired last tick) + tonic + drive`, plus `noise_amp` with probability `noise_hz * dt`; fire and reset to 0 if `x >= 1`. No refractory period, one-tick (20 ms) delay (`worker.ts:17`). This is the "20 ms step, effectively a rate model" project of research doc 11.6. Tonic alone settles at `0.14 / (1 - e^-0.2) = 0.77` of threshold, so one noise kick of 0.22 almost fires a cell: spontaneous activity by construction.
- Weight file: CSC by presynaptic neuron, varint column lengths and delta-coded rows, one byte per weight (sign bit + 7-bit log magnitude, `exp(ln_min * (1 - q/127))`, `ln_min = -11.69`), mean quantisation error 2.3 %, max 4.7 %; 57.6 MB for 25.1 M connections (`worker.ts:13`, `public/brain/brain.json`). Event-driven propagation over last tick's spike list (`worker.ts:17`).
- Superclass counts in the 166,700-neuron graph `[data, meta.bin]`: ol_intrinsic 89,403; cb_intrinsic 32,164; vnc_intrinsic 13,161; visual_projection 9,201; vnc_sensory 6,370; ol_sensory 6,098; cb_sensory 4,868; ascending_neuron 1,846; descending_neuron 1,314; vnc_motor 708; visual_centrifugal 563; sensory_ascending 537; cb_motor 107; vnc_efferent 94; cb_endocrine 72; ENS 50; plus eleven small or `_tbc` classes. Side: 81,823 L, 83,935 R, 942 unassigned.
- Type counts in that export `[data]`: [[LC4]] 126, [[LPLC2]] 185, LC9 219, [[LC10a]] 275, LC10c 255, [[LC10d]] 214, [[LLPC1]] 285, LPC1 224, T4a-d 1,684/1,690/1,778/1,710, T5a-d 1,664/1,715/1,720/1,620, [[DNa01]] 2, [[DNa02]] 2, [[DNp09]] 2, [[DNg100]] 2, [[DNp01]] 2, MDN 4, HSE/HSN/HSS 2 each. **Caveat:** fly.ai relabels some types (`R1-6`, undivided `R7`/`R8`, [[LB3]]), so absences below need checking against the Janelia annotation file.
  - Our prototype says [[LLPC1]] has 72 cells; this export has 285.
  - No type named [[MN9]], `JO-CE`, or anything with "sugar", "water", "salt", "bitter". Johnston's organ types present: JO-A*, JO-B*, JO-CA1, JO-CA2, JO-CL, JO-CM, JO-DA, JO-DP, JO-ED*, JO-EV*, JO-FD*, JO-FV, JO-mz, JO-unclear. Taste-like labels present: LB1a-e, LB2a-d, [[LB3]], LB4a, [[claw_tpGRN]], [[dorsal_tpGRN]]. The stonkfly lineage selects sugar as `type == "LB3c"` (see fly-wirehead). Our selectors `type = MN9`, "JO-CE" and the four GRN populations are placeholders that will not resolve as written.

### Design ideas

- Copy: the two-file format (manifest JSON + typed binary with magic and header) and browser Cache API storage; the 1-byte log weight is a good option for a wheel-size prebuilt graph.
- Copy: `SharedArrayBuffer` for the activity vector when cross-origin isolated, transferable buffer otherwise (`worker.ts:9`).
- Avoid: labelling a mode "trained" when a rule gates the output.

---

## flyt3

What it is: MaleCNS v1.0 (166,700 neurons, flat feather files, doomfly node and edge policy) as a batched GPU threshold-unit network that plays tic-tac-toe (the README title still says Connect Four) and classifies wildfire images. Trained part: a linear readout by REINFORCE, or KC-to-MBON weights by a [[dopamine]] rule. No licence file. AI-written, deployed on a home k3s cluster. The "fire experiment" is image classification, not a fire-related circuit.

### Channels `[code]`

| Channel | Quantity | Neurons and selection | Signal |
|---|---|---|---|
| Own pieces | 9 board cells | 54 cells: `superclass == 'ol_sensory' and type == 'R1-R6'`, picked by `linspace` over sorted bodyId, 6 per board cell (`flyc4/connectome.py:88-91`) | current 2.4 / 6 per neuron for the whole decision window (`flyc4/sim.py:61-73`) |
| Opponent pieces | 9 board cells | 45 cells: type starts with `R8`, 5 per cell (`connectome.py:93-97`) | current 1.2 / 5 |
| Image (fire) | 54 brightness patches (6x9) and 45 red-dominance patches (5x9) | the same 99 cells | `2.4 * value` (`flyc4/fire_detect.py:35-59`) |
| Punishment | loss of a game | `type == 'PPL101'` | current -3.0 for 32 ticks (`sim.py:117-122`) |
| Move | | top 512 `descending_neuron` + top 512 `vnc_motor` by out-degree (`connectome.py:100-112`) | spike count / window (96 or 64 ticks), x 20, linear layer, masked softmax over 9 cells (`flyc4/policy.py:17-24`) |
| Image class | | the 1,024 busiest non-sensory neurons on a sample (`fire_detect.py:62-72`) | `log1p(count)` over 48 ticks, 64-unit MLP |

Board position bears no relation to retinal position; cells are spread by ID order.

### Learning, reward and internal state

- REINFORCE with value baseline and entropy bonus on the linear readout; AdamW lr 3e-2; half self-play, half against random (`flyc4/train.py:46-113,147`). 62 % wins against a random player after 1,000,448 games (`MODEL_CARD.md:13`) `[claim]`.
- **The [[dopamine]] pulse is decorative.** `punish()` runs a separate simulation whose result is discarded, and every `run()` re-initialises membrane state (`sim.py:80,117-122`; call at `train.py:85-89`). Nothing downstream can depend on it.
- Mushroom-body learner (`flyc4/mushroom.py`): a separate non-spiking model on two real count matrices, PN to KC and KC to MBON. Types: KC = type contains [[KC]]; MBON = `^MBON`; DANs = `^PAM`, `^PPL1`; PN = type contains `PN` minus the others (`mushroom.py:54-60`). KC code = top 200 of `PN @ pn_kc` (stand-in for APL inhibition; `mushroom.py:192-197`). MBON valence from DAN input: PAM-only gives "avoid", PPL1-only gives "approach", mixed resolved by lobe token in the instance name (`mushroom.py:79-99`). Value = approach drive minus avoid drive. Update: `dw = -eta * KC * signed_RPE`, weights kept in `[0, w0]` (`mushroom.py:270-286`), RPE = game outcome minus predicted value (`flyc4/train_mb.py:81-90`). Input is a fixed random sparse projection of the 99 board features plus an action code onto olfactory projection neurons (`mushroom.py:164-177`), so the entry point is arbitrary. 74 % wins against random after 1,000,000 games (`MODEL_CARD.md:14`) `[claim]`. Tic-tac-toe is solved; these are weak results.
- Fire `[claim]`: aerial 3-class 55.2 % (chance 33 %); satellite 5-class 60.8 % against **85.7 % for a pooled-pixel MLP on the same 99 inputs with no circuit** (`MODEL_CARD.md:15-16,29-33`). An earlier artefact published as the circuit result was that pixel MLP, mislabelled. No rewired-graph control here; the README defers that to another repository.

### Misunderstandings

- **The simulation appears to run the graph backwards.** The CSR is built with rows = presynaptic neuron and columns = postsynaptic (`connectome.py:80-84,132`), then used as `cur = torch.sparse.mm(W, s_prev)` (`sim.py:36-37,93`). That delivers current to the presynaptic neuron from the spikes of its postsynaptic partners. Thresholds scale with true in-degree while the effective fan-in is the out-degree, and the "top by outgoing synapses" readout choice then selects the cells that receive the most under the reversal. From reading only; not run. Compare flyfear, which builds `csr_matrix((w, (post, pre)))` for the same `W @ a` (`flyfear/brain/connectome.py:53`). Worth a guard in our kernel API: a unit test that a spike in A raises B for a known A to B edge.
- Sign policy differs from everyone else: only [[GABA]] is negative; [[glutamate]] and [[histamine]] are excitatory (`connectome.py:59-61`).

### Details

- Annotation schema used `[code]`: annotations file columns `bodyId`, `superclass`, `status` (exclude `'Glia'`), `type`, `instance`; transmitter file indexed by `body` with `consensus_nt`; edge file columns `body_pre`, `body_post`, `weight` (`connectome.py:20-22,51-66`). Node policy: superclass non-empty and status not Glia gives 166,700.
- Dynamics: `v = 0.85 v + W s + drive + noise`; spike if `v > theta_i * exp(12 * (rate_i - 0.03))`; reset 0. `theta_i = 0.15 * sqrt(indeg_i + 1)`. Weight `= log1p(count) / sqrt(outdeg_pre + 1) * sign`. `rate_i` is an EMA (0.97) of the neuron's firing across the batch (`connectome.py:78`, `sim.py:25-39,93-99`). The noise term is drawn once per run and shared by the whole batch (`sim.py:88`).
- IDs are kept as exact integers and rejected if they arrive as floats (`connectome.py:30-37`).
- Region silencing by superclass prefix: optic (`ol_`, `visual_`), central (`cb_`, ascending, descending, ENS), VNC (rest) (`connectome.py:118-124`, `sim.py:53-59`).

### Design ideas

- Copy: batch dimension in the kernel state (`[N, B]`), which makes parameter sweeps and many-fly runs one call.
- Copy: keeping the non-neural baseline (`pixel_baseline.npz`) next to the circuit result, and the public correction when one was mislabelled as the other.
- Avoid: hard-coded absolute data paths (`/library/datasets/...`) in library code.

---

## gnat

What it is: Rust port of DesktopFly (Swift). A desktop pet on Wayland driven by 668 **FlyWire FAFB v783** neurons and 18,968 signed synapses (`data/circuit.json`), 1 ms LIF with several engineered additions. Code MIT; data CC BY-NC 4.0. Mature for its size: five crates, 91 tests, CI, seeded and reproducible. The most useful design reference in my set, and the only Rust kernel.

### Channels `[code]`

| Channel | Quantity | Neurons | Signal | Per side |
|---|---|---|---|---|
| Looming | cursor approach: `clamp(6 * approach / dist) * clamp(1 - dist/800) + 0.5 * clamp((130 - dist)/130)`, 0 to 1 (`crates/gnat/src/app.rs:409-432`) | [[LC4]] + [[LPLC2]] (162 left, 152 right) | `v += loom * 0.30 * sensory_gate` every ms (`crates/gnat-sim/src/lif.rs:25,398-409`) | weight `clamp(0.5 ± 0.5 * cross, 0.12, 1)` by bearing relative to heading (`app.rs:434-442`) |
| Air puff / vibration | cursor speed near the fly, `clamp(speed/1500) * clamp(1 - dist/500)`; typing activity x 0.30 | 16 partner neurons of super class `sensory` | `v += puff * 0.12 * gate` (`lif.rs:418-423`) | none |
| [[leg proprioception\|Leg proprioception]] | walking intensity and gait phase from the body | 27 `ascending` partners | `v += gait_drive * 0.09 * (0.5 + 0.5 * sin(2 pi phase + phi_k))`, a random fixed phase per neuron (`lif.rs:410-417`) | none |
| Circadian / sleep | activity multiplier from local hour (`crates/gnat-body/src/circadian.rs:5-16`) | all neurons | scales every baseline and the noise rate: `1 - (1 - a) * 0.35`, x 0.75 asleep (`app.rs:478-481`, `lif.rs:381,390`) | |
| Sensory gate | asleep or awake | loom and puff inputs | x 0.55 when asleep (`app.rs:481`) | |
| Click stimulation | pick a cluster in the brain view | any index set | `stimulate(indices, strength, duration_ms)`, queue bounded at 8 (`lif.rs:341-355`) | |

| Action | Neurons | Decoding (`crates/gnat-body/src/signals.rs:67-87`) | Thresholds and state |
|---|---|---|---|
| Escape take-off (event) | [[DNp01]] (2) | a latch set by any GF spike, cleared by the one consumer (`lif.rs:321-323,496`) | 2.0 s cooldown in the body (`crates/gnat-body/src/fly.rs:301,449`) |
| Turn | [[DNa01]] + [[DNa02]], left minus right | `turn = clamp(((L - R) - baseline) * 0.04, ±1)` rad/s; `baseline += (diff - baseline) * dt / 8` | 8 s high-pass |
| Walk speed | [[DNp09]] (2) | `walk = clamp(rate / 10, 0, 1.3)`; speed `= (14 + 55 * walk) * tempo` pt/s (`fly.rs:515`) | start walking above 0.22, stop below 0.08 (`fly.rs:493-498`) |
| Reverse | MDN (4) | `rate > 8 Hz` | starts a 0.5 s backward timer (`fly.rs:505-510`) |
| Groom | DNg11 (6) | `rate / 8` | on above 0.5, off below 0.3 after 0.6 s (`fly.rs:483-488`) |
| Wing raise | [[DNp02]], [[DNp04]], DNp11 (6) | `clamp(rate / 10, 0, 1.3)` | |
| Arousal | all 668 | `clamp(pop_rate / 20, 0, 1)` | |

Rates are per-population EMAs with alpha 1/120 per ms of `spikes * 1000 / population` (`lif.rs:27,502-513`).

### Missed

- **Internal state as an input.** Circadian activity, sleep, a sensory gate and thermal tempo all modulate the network or the body. Our prototype has no concept of arousal or time of day, and no handle for "scale all baselines".
- **Body-to-brain feedback that is rhythmic.** Gait phase, not only speed, goes back into ascending neurons. Our `leg_speed` carries magnitude per side only.
- Actions we lack: grooming (DNg11), wing or flight-manoeuvre drive ([[DNp02]]/04/11), arousal as a scalar output. Senses we lack: wind or air puff, substrate vibration.
- **Discrete transitions need hysteresis, not a dead band.** Every behavioural switch here has separate on and off thresholds and a minimum dwell time.
- **Event latch semantics.** The GF event is a latch read by exactly one consumer ("Reading it clears the latch, so exactly one caller may consume it"). Our `ActionSlot.emit` fans an event out to several sinks; the latch model and a cooldown need to be explicit.
- A bounded telemetry channel between the simulation and a viewer: `SpikeBus` capacity 256, spikes subsampled under load with stride `len / 12` (`crates/gnat/src/brain.rs:28-40`, `lif.rs:469-476`).
- A falling-behind policy: sub-millisecond remainders are carried and at most 50 ms of brain time is run per frame (`app.rs:31,484-488`). The brain silently slows; nothing queues up.
- Named invariants as a shipped test suite ("alive but not seizing"): GF silent over 4 s of rest; GF fires within about 10 ms of an abrupt loom (measured 4 ms); walk-drive duty cycle 20 to 50 %; siesta duty above 3 %; all four asserted over four fixed seeds (`crates/gnat-sim/src/simtest.rs:65-73`, `README.md` "Status").

### Misunderstandings

- **FlyWire licence.** `data/DATA_LICENSE.md` states FlyWire Codex data is **CC BY-NC 4.0** and the derived circuit inherits it. Research doc 3.2 and 14 say "described as CC-BY". Non-commercial terms would matter for any FlyWire-derived graph we redistribute. Check at the source.
- The DNa left/right asymmetry is persistent in FlyWire too: spontaneous [[DNa02]] L/R = 9.4 / 5.7 Hz (`README.md:58`, simtest output). With fly-brain-drone and FlyPong that makes three projects on two datasets. The 8 s adaptation here and the 4.5 s baseline in the Strandbeest rig are the same fix; it should be the default for any left-minus-right decoder, with the time constant exposed.
- Escape is modelled as a **race**: excitation lands in the same millisecond, [[GABA]] and [[glutamate]] are delayed 4 ms, and LC-to-GF weights are boosted x 6 to stand in for gap junctions (`lif.rs:32-41,251-256,452-464`). "Slow ramps lose that race by design" (`README.md`). Shiu's single 1.8 ms delay has no such asymmetry; research doc 5.6 reports GF reaching 300 Hz under Shiu dynamics, so the two models get escape for different reasons. If our looming encoder ramps its drive, results will depend on which model is underneath.
- A reduced circuit is a legitimate product: 668 neurons, chosen as 9 core populations plus 330 strongest partners "so the command neurons are not driven by noise alone" (`README.md`, `crates/gnat-sim/src/circuit.rs:13-17`). Our design assumes the full graph.

### Details

- Constants (`lif.rs:14-47`): decay 0.9512 per ms (tau 20 ms), threshold 1.0, reset 0, refractory 2 ms, `WEIGHT_SCALE = 0.0008` per signed contact, spontaneous kick 0.42 with probability 0.0022 per neuron per ms (x 6 during a 400 ms "arousal burst" every 15 to 40 s, first at 12 s), inhibition floor `V_FLOOR = -2.0` ("Without it, a strongly inhibited neuron takes seconds to climb back to threshold and the circuit latches silent").
- Per-role constant baseline drive (`lif.rs:221-235`): partners uniform 0.010 to 0.070; [[LC4]]/[[LPLC2]] 0.004; [[DNa01]]/02, MDN, DNg11, wing DNs 0.036; [[DNp09]] 0.038; GF 0.002. Resting level is `baseline * 20.4` against threshold 1.0, so command DNs idle at about 0.73 and noise makes them fire a few Hz. Command baselines are deliberately side-symmetric "so asymmetries come from network dynamics rather than from luck".
- "The operating point is razor-thin": multiplying baselines by a raw 0.55 silences whole populations, hence the compression toward 1 (`README.md:146-150`, `crates/gnat/src/app.rs:476-481`).
- Measured (`README.md:57-65`): spontaneous population 5.48 Hz per neuron, LC 0 Hz at rest and 180 Hz on loom, GF 0 spikes at rest, 2 on a 0.4 s loom, first at 4 ms.
- Stochastic tests are measured over 40 seeds rather than loosened: ledge following 85 %, [[DNp09]] stimulation 92 %, DNa-left turn 98 % (`README.md`, `crates/gnat-body/examples/seed_survey.rs`).
- `circuit.json` schema: `neurons[{id, type, role, side, pos}]`, `edges[[pre, post, signed_count]]` (`circuit.rs:86-101`); loader rejects out-of-range edges.

### Design ideas

- Copy the crate split: `gnat-sim` (kernel, no OS dependencies), `gnat-body` (rates to behaviour, no OS dependencies), `gnat-senses`, `gnat-overlay`, coordinator. It matches our core / encoders-decoders / adapters layering and proves it in Rust.
- Copy `Inputs` (a plain struct of normalised drives the coordinator sets each frame) and `Rates` / `Signals` (a plain struct the body reads) (`lif.rs:94-124`, `signals.rs:12-34`). `SignalBuilder` is shared by the render loop and the tests "so both exercise the identical mapping".
- Copy: one named module owns each coordinate-frame conversion, with its own tests ("A sign error in that conversion looks exactly like a behaviour bug").
- Copy: seeded RNG (xoshiro128++) and invariants asserted across several seeds.
- Copy: a behaviour test suite that stimulates real neurons and checks the body (GF stimulation gives flight; [[DNp09]] gives walking; DNa-left gives a left turn), next to tests that hand-build signals to exercise body mechanics alone.
- Copy: `scare` raises the looming drive and lets the circuit decide, so it can fail; it is not a scripted take-off.
- Note: with several flies only the first has a brain (`README.md` "More than one fly").

---

## fly-wirehead

What it is: a full MaleCNS v1.0 spiking simulation (166,700 neurons, 25,582,938 connections) "watching" short videos, with a 3D animated fly. Shiu parameters at 0.1 ms in a C++17 kernel called through ctypes. It is nftechie/stonkfly at commit 78ef3e0 (the DOOMFLY lineage) with the trading controller removed (`flywirehead/upstream.json`). MIT. An art piece, but it carries the lineage's kernel, importer, checkpointing and plasticity code, which makes it the best source in my set for **checking research doc 4.2**.

### Channels `[code]`

| Channel | Quantity | Neurons and selection | Signal |
|---|---|---|---|
| Luminance | 90x160 RGB frame, linear-light Rec. 709 luminance sampled at each receptor's screen coordinate (`flywirehead/neural/sensory.py:6-17`) | 3,335 of 3,377 `type == 'R1-R6'`; each placed at the modal `(assignedOlHex1, assignedOlHex2)` column of its L1/L2/L3 targets, weighted by contacts (`flywirehead/neural/prepare.py:37-61`) | low-pass `L += (1 - exp(-interval/10 ms)) * (L_frame - L)`, then current `30 * L / (0.02 + L)` mV (`flywirehead/neural/brain.py:226-231`) |
| Colour | linear sRGB B for [[R8p]], G for [[R8y]] | 811 [[R8p]] / [[R8y]], placed the same way (`flywirehead/neural/visual.py:18-69,130-143`) | same transform |
| Tonic lamina | constant | `type in [L1, L2, L3, L5]` (`prepare.py:117-119`) | 12 mV (`brain.py:214,230`) |
| "Reward" | every accepted frame | 15 `type == 'PAM11'` | 20 mV for the whole 50 ms interval (`flywirehead/engine.py:12,66`); manual pulse 200 ms, replaces rather than adds (`engine.py:41-43,60-74`) |
| Body animation | | `type in [MN9, DNp09]`: mean rate; [[DNa02]] right minus left by `somaSide` (`engine.py:30-32,94-95`) | presentation only; 100 ms attack, 700 ms release `[claim, docs/model.md:28]` |

Eye sides come from `rootSide`; the two eyes map onto overlapping halves of the screen, left 0 to 0.6, right 0.4 to 1.0 (`prepare.py:65-72`).

### Learning, reward and internal state

- Plastic synapses: all 7,835 existing KC to MBON07 / [[MBON11]] connections (`flywirehead/neural/circuit.py:12-28`; `docs/model.md:26`). Compartments: PAM11 (15 cells) with MBON07 (4), [[PPL101]] (2) with [[MBON11]] (2); counts asserted at load (`circuit.py:20-21`).
- Rule (`flywirehead/neural/rule.py:27-64`), after Huang et al. 2024: in 10 ms bins, `drive = eta * (kc_hz * (G^T dan_trace) - (G^T dan_hz) * kc_trace)` with 1 s traces; a two-stage memory `u` (decay 1,800 s) filtered into `w` (0.05 s); efficacy kept within 0.1 to 2.0 of baseline; `eta = 0.001`; `G` = each DAN's share of DAN-to-MBON contacts (`circuit.py:31-45`). Weight applied as `baseline * (1 + w)` (`brain.py:344-347`). An older in-kernel depression rule is disabled (`brain.py:321-326`).
- Kenyon cells get their own physiology: rest -60 mV (a 15 mV gap) and spike-frequency adaptation of 8 mV per spike decaying over 200 ms (`brain.py:29-31,107-108`; `flywirehead/neural/kernel.cpp:31-32,46-48`). Compare the Strandbeest preset's 21.5 mV gap.
- **Modulatory neurons do not transmit as fast synapses.** Cells predicted [[dopamine]], [[octopamine]] or [[serotonin]] deliver a slow "modulation" trace (tau 100 ms) to their targets instead of `g += w`; the trace is recorded and not used by the dynamics (`brain.py:129-131`, `kernel.cpp:62-81`). This departs from the Shiu policy in research doc 4.3 (modulators excitatory).
- What it shows: with the current, PAM11 fires 87 to 93 Hz; without it, 0 spikes in 200 ms; 3,087 plastic edges changed after one stimulated trial (`docs/validation.md:84,134-138`) `[claim]`. No behaviour depends on any of it. "This is a mechanism check, not a claim of learned preference".

### Missed

- **Checkpoint and exact restore.** `checkpoint(path)` writes every state array (v, g, refractory, drive, delay queue, active set, traces, adaptation, plastic weights) with hashes of the graph, the kernel source and binary, the parameters and the population index sets; `restore` refuses on any mismatch or non-finite value; replay after restore reproduces the spike hash exactly (`brain.py:366-446`, `docs/validation.md:86`). Saved every two active minutes and on Ctrl-C. Our `Fly(brain=...)` mentions a "checkpointed brain" with no interface.
- **Provenance in every record.** Each observation returns `input_sha256` and `spike_sha256` (`engine.py:102-103`); the native library is rebuilt unless its source and binary hashes match a sidecar record (`brain.py:36-61`).
- Gating: no accepted frame means no neural time advances and no stimulation is delivered; one observer at a time (`docs/model.md:20,43`). A "hold the brain while the sensor is stalled" policy, the opposite of our "hold the last sample".
- A stimulation call with explicit dose accounting (`stimulus_ms`, `stimulus_current_mv`, pending pulse) and a rule that repeated requests replace the pending pulse.
- `--frozen` and `--no-video-reward` run directories as built-in controls.

### Misunderstandings (this is the check of research doc 4.2)

From `kernel.cpp` `[code]` and the lineage's own audit against Shiu's `model.py` at commit 91bdd1e (vendored at `flyfear/research/neuroscience-review.md:123-147`) `[claim]`:

- The equations in 4.2 are right: `dv/dt = (rest - v + drive + g) / 20 ms`, `dg/dt = -g / 5 ms`, spike when `v > -45`, delay 1.8 ms, refractory 2.2 ms, increment `count * 0.275 mV * sign`.
- **Missing from 4.2: the reset also sets `g = 0`** (`kernel.cpp:89-91`; review line 128).
- **Missing from 4.2: `g` is frozen and write-protected during refractoriness**, as is `v`. Brian2's `unless refractory` makes the variable read-only "including synaptic writes". The lineage originally froze `g` but still added arriving weights; a 4-cell, 90 ms test against Brian2 showed 39 mismatched bins until fixed (review lines 140-147). In the kernel: arrivals are applied only `if (refractory[j] == 0)` (`kernel.cpp:85`), and `evolve` skips the refractory steps for both variables (`kernel.cpp:24-28`).
- Confirmed: the reference removes refractoriness for directly Poisson-driven cells; this lineage drives with current and does not (review lines 137-138).
- Exact integration is available in closed form and is what the kernel uses: over `d` steps with constant drive `I`, `v = rest + (v - rest) a + I (1 - a) + g (a - b) / 3`, `g = g b`, `a = exp(-d dt / 20)`, `b = exp(-d dt / 5)`; the `/3` is `tau_g / (tau_m - tau_g)` (`kernel.cpp:29-30`).

Other points:

- Our taste populations: this lineage's sugar population is `type == 'LB3c'` (`prepare.py:120`), "23 [[LB3c]] cells" in the DOOM experiment, with the note that "their sugar identity is a cell-type/homology assumption" (`flyfear/research/neuroscience-review.md:214-217`). Our prototype lists 34 sugar cells from the Strandbeest write-up. Two projects, two selections.
- One receptor-specific sign exception is hard-coded: R8 to aMe12 edges are made positive (`visual.py:81-87`). Our `sign_overrides` is keyed by cell type; this one is keyed by (pre type, post type).

### Details

- Active set, exact criterion: a neuron stays active if `v > -45` or `drive > gap` or `drive + g > gap`, with `gap = -45 - rest`; otherwise it sleeps until an input wakes it, and its state is advanced lazily in one closed-form jump (`kernel.cpp:23-36,53-57`). All neurons are materialised at the end of each call (`kernel.cpp:93-95`). "It does not delete neurons or weak edges."
- Delay ring: `delay + 1 = 19` slots, each a list of neuron indices; spikes are queued at emission and their outgoing edges applied 18 steps later (`kernel.cpp:20,42,60,83-86`; allocation `flywirehead/neural/state.py:64`).
- Kernel build: `c++ -O3 -std=c++17 -shared -fPIC`, one file of 96 lines, single-threaded (`brain.py:49-52`).
- Activity level `[claim, docs/validation.md:83,124]`: median 61,731 spikes per 50 ms = 1.23 M spikes per simulated second, about 7.4 Hz averaged over all neurons, with video input plus the 12 mV lamina current. White versus black frame: 127,378 versus 92,952 spikes per 100 ms, so most activity is not the image.
- Node policy (`flywirehead/neural/datasets.json`): every entry with an assigned superclass including `_tbc`, minus status Glia; all edges, self-connections and single-contact edges kept. Lineage audit numbers: 124,177,617 contacts; 10,299,701 single-contact connections; 101 self-connections; 3,718 cells with an ambiguous sign; mapped receptors are lopsided, 1,107 left and 2,228 right (`flyfear/research/neuroscience-review.md:42-51,90-92,167-169`) `[claim]`.
- Sign rule: ACh +; [[GABA]], [[glutamate]], [[histamine]] -; a co-transmitter string with exactly one fast sign uses it; everything else takes an explicit `ambiguous_sign` parameter, +1 or -1, never dropped (`flywirehead/neural/transmitters.py:6-24`).
- Step granularity: the Python wrapper calls the kernel in blocks of at most 100 steps (10 ms) so the plasticity rule sees 10 ms rate bins (`brain.py:318-350`).

### Design ideas

- Copy: source lockfiles with sha256 for every downloaded file and every derived array (`sources.lock.json`, `arrays.lock.json`), verified on prepare.
- Copy: `ambiguous_sign` as one explicit model parameter, with the count of affected neurons reported.
- Copy: population counts asserted at load (`(15, 2, 4, 2)` for PAM11, [[PPL101]], MBON07, [[MBON11]]).
- Copy: "Missing/disconnected engines display no measurements; there is no fake fallback."
- Copy: a refusal to reuse one dataset's retinal map for another ("Female retinal projection is unresolved; do not silently copy the male sensory map", `prepare.py:32-35`).

---

## flyfear

What it is: a Godot horror game in which a "director" picks scare events for a human player. The full MaleCNS v1.0 graph (166,700 / 25,582,938) is run as a **rate reservoir** in scipy on CPU; a linear contextual bandit outside the graph learns which event makes the player flinch. MIT. AI-built, Turkish README. It does **not** model fear or escape in the fly: no looming cells, no Giant Fiber. The "fear" is the player's.

### Channels `[code]`

| Channel | Quantity | Neurons and selection | Signal |
|---|---|---|---|
| Player telemetry, 8 features | x/6, (z+5)/11, look vector x/z/y, speed, pause time, retreat speed, each clipped to ±1 (`brain/director.py:17-20`) | the 3,377 `type == 'R1-R6'` cells sorted by bodyId and cut into 8 consecutive groups of 423 or 422 (`brain/connectome.py:62-63`) | constant drive `0.2 + 0.8 * (v + 1) / 2` (`connectome.py:144`) |
| Event choice | | mean activity of all [[L1]] (1,776), [[L2]] (1,779), [[L3]] (1,772), [[Mi1]] (1,773) cells, mapped to lights / steps / silhouette / flight height (`connectome.py:64`); plus 8 "context" groups, the 32 cells per input group with the strongest summed input (`connectome.py:98-103`) | 12 features + bias into a discounted LinUCB: ridge 0.1, discount 0.97, bonus `0.12 * sqrt(x^T A^-1 x)`, 10 % exploration (`director.py:58-117`) |
| Fly body in the game | | the same four means | `lateral = clamp((L1 - L2) * 15, ±1)`, `climb = clamp((L3 + Mi1) * 5, ±0.75)`, `speed = clamp(abs(L1) * 40, 4.8, 8.0)` (`game/fly.gd:128-130`); stops if the reading is stale or all zero (`fly.gd:121-123`) |

Reward is a movement proxy over a 2 s window: `0.40 * retreat + 0.35 * turn + 0.25 * stop` (`director.py:22-29`), or the player's own 0 / 0.5 / 1 rating, weighted x 3.

### Learning and controls

- Only the external bandit learns. "No connectome synapses are modified" (`director.py:59`).
- Controls `[claim, reports/learning-v3/README.md]`, synthetic players: random 0.2675, fixed neural policy 0.2722, personalised 0.3693, zero reward 0.2662, shuffled reward 0.2683. After a preference change: learned 0.3708, **neural features zeroed 0.2915** (`tools/train.py:67,129`). So the reservoir features help the bandit a little. There is no rewired-graph control and no "raw telemetry straight into the bandit" control, so nothing shows the fly wiring matters.

### Missed

- **A rate limiter on discrete actions**: at most 5 events per 60 s, at least 8 s between events, at least 16 s before repeating one; enforced on both sides of the link (`director.py:39-56`, `README.md:127`). Our `escape` event can command a full-speed actuator and has no budget.
- **Deadline with a safe default**: a reply later than 1.5 s is discarded and the default action applies; replies carrying an old request id, or arriving while paused or after a reconnect, are ignored; reconnect every 3 s resets neural state (`README.md:125`) `[claim; client code in game/director.gd not read line by line]`.
- An "applied" acknowledgement: the budget and the learner count an event only after the body confirms it was carried out (`README.md:127`).
- Persistence with a schema and model version and an explicit refusal to load incompatible files (`director.py:153-175`).

### Misunderstandings

- Third sign policy in my set: modulators and unclear cells get sign **0**, silencing the outputs of 3,718 neurons while keeping the edges (`connectome.py:36-37`, `data/manifest.json`).
- The vendored review of DOOMFLY (`research/neuroscience-review.md`) corrects the picture our research doc has of that lineage, which we knew by listing only:
  - With **black input the model scored more kills than with live vision** (3, 3, 2 against 1, 1, 1 over three seeds), because the 12 mV tonic lamina current drives the readout cells; removing that current silences them even with the image present (lines 282-299). Background drive added to cure silence becomes the source of behaviour.
  - "Removing all external input produces no spikes from the resting state" (line 296): agrees with research doc 5.2.
  - DOOM decoder: DNp20 right minus left gives turn, `clip(0.12 * dHz, ±6)` degrees per tic; DNpe017 summed gives forward, `clip(0.4 * Hz, 0, 20)`; any DNpe017 spike presses attack for one tic; rates through a 100 ms exponential filter. "These cells/gains were selected after observing responses" (lines 182-200).
  - Timing: 35 Hz game tics, 285 or 286 substeps of 0.1 ms each, "aligned to within 0.1 ms" (lines 248-250). The sensory low-pass is applied once per interval and held, so "long single calls and multiple short calls need not produce the same neural response" (lines 102-106).
  - Strong inhibition drives voltages below -100 mV in this model (lines 160-161). There is no floor in Shiu dynamics; gnat adds one.

### Details

- Rate model: `W[post, pre] = count * sign(pre) / max(1, total count into post)`; `a += 0.35 * (tanh(1.5 * W @ a + drive) - a)`, 24 iterations per decision, state carried within a round, no noise (`connectome.py:53-59,146-147`). Signed non-zero edges: 24,559,135 (`README.md:161`).
- Cell counts in the 166,700 graph: R1-R6 3,377; L1 1,776; L2 1,779; L3 1,772; [[Mi1]] 1,773 (`README.md` tables) `[claim, consistent with data/mapping.json]`.
- Importer checks: source sha256 against a lock file, integer ID dtype, positive finite weights, edge accounting (source edges and contacts versus retained), unique IDs (`connectome.py:22-52,70-77`).
- Display columns used: `somaLocation`, `somaSide`, `superclass in [ol_intrinsic, cb_intrinsic, ol_sensory, visual_projection]` (`connectome.py:105-108`).

### Design ideas

- Copy the adapter contract in one line: `info`, `reset()`, `step(normalized[8]) -> dict` (`connectome.py:82`), with input validation at the boundary (shape, finite, within ±1; `connectome.py:138-140`).
- Copy: `'engineering_mapping': True` written into the mapping file itself (`connectome.py:68`), so the label travels with the data. This is our 8.3 "label the mode" idea made concrete.
- Copy: the ablation test "zero every edge and all 12 neural features go to zero", which proves the readout cannot bypass the graph (`README.md:194`).

---

## Across these repositories

### Anatomical use versus arbitrary substrate

| Project | Input | Output | What is trained | Non-connectome control |
|---|---|---|---|---|
| gnat | anatomical (loom to [[LC4]]/[[LPLC2]] by eye, gait to ascending, puff to sensory) | anatomical (GF, [[DNa01]]/02, MDN, [[DNp09]], DNg11) | nothing | none needed; invariants instead |
| fly-brain-drone, LIF path | anatomical (photoreceptors by eye, LC cells) | anatomical ([[DNa02]], then HS/VS; [[DNp01]]) | nothing | random and rule-based controllers, lesions: all about 17 % |
| fly-brain-drone, shipped path | FlyVis retina (anatomical), colour rule on inputs | T4/T5 opponent mean + hand rules | nothing in the loop (FlyVis pretrained) | camera-only versus +FlyVis: 7 % fewer steps |
| fly-wirehead | anatomical (retinotopic R1-R6, R8), PAM11 current | [[DNa02]], [[DNp09]], "[[MN9]]" for animation only | KC to MBON07/11 by a local rule | frozen and no-reward runs; no behaviour to compare |
| FlyPong | semi-anatomical (R7/R8 along a PCA axis) | DNa10 + GF by side; up/down mapping arbitrary | 3-factor rule on synapses into the DNs | LR = 0 control identical; linear baseline 100 % |
| fly-flappy | metaphorical (game state to [[LC4]]/[[LPLC2]]/[[LC10a]]) | [[DNp01]] spikes, or logistic readout of DN groups behind a hand rule | logistic readout | none |
| fly-self-driving | arbitrary (random pixel to ol_sensory) | arbitrary (random frozen vector over vnc_motor) | 25.7 M gains and leaks inside the graph, BPTT + DAgger | rewired graph, linear, MLP-40: mixed, one seed |
| flyt3 | arbitrary (R1-R6/R8 by ID order) | arbitrary (1,024 DN/MN by out-degree) | linear readout (REINFORCE); or KC-MBON rule; or MLP decoder | pixel MLP beats the circuit 85.7 to 60.8 |
| flyfear | arbitrary (telemetry to R1-R6 chunks by ID) | arbitrary (L1/L2/L3/[[Mi1]] means) | external LinUCB | features-off ablation only |

Pattern: where a non-connectome control was run on an arbitrary mapping, it matched or beat the connectome (flyt3, FlyPong, fly-self-driving on the easy task). The one partial exception is a single-seed result.

### Dataset, model and departures from Shiu

| Project | Dataset | Neurons | Model | Departures from Shiu |
|---|---|---|---|---|
| fly-wirehead | MaleCNS flat files | 166,700 | Shiu LIF, 0.1 ms, 0.275 mV | current drive, KC rest -60 mV + adaptation, modulators give no fast input, one sign exception, plasticity |
| gnat | FlyWire v783 | 668 | LIF, 1 ms | no synaptic variable, per-role baselines, noise + bursts, inhibition delayed 4 ms, x 6 gap-junction boost, voltage floor |
| fly-brain-drone | MaleCNS via neuPrint | 31k | LIF, 1 ms, tau 15 ms | no synaptic variable, unfit gain 0.2, ambient drive on every cell, optional graded cells and per-type delays |
| FlyPong | MaleCNS via neuPrint | 45k | dimensionless LIF | **unsigned**, count x 0.3, plasticity |
| fly-flappy | MaleCNS via fly.ai | 166,700 | leaky threshold unit, 20 ms | no refractory, tonic + noise, log-quantised weights, edges into sensory cells removed |
| flyt3 | MaleCNS flat files | 166,700 | leaky threshold unit, abstract tick | only [[GABA]] inhibitory, `log1p(count)/sqrt(outdeg)`, homeostatic threshold, state reset per decision, probably transposed |
| fly-self-driving | MaleCNS (flyhard, Traced) | 165,122 | trainable tanh rate RNN | unsigned, row-normalised, learned gains and leaks |
| flyfear | MaleCNS flat files | 166,700 | tanh rate iteration | row-normalised, modulators sign 0 |

Seven of eight use MaleCNS. One of eight runs the Shiu model. **None uses Poisson input**; all inject current. Useful current sizes against the 7 mV gap: 8.5 (ambient), 12 (tonic lamina), 15 (photoreceptor tonic), 20 (PAM11), 30 (photoreceptor saturation, sugar pulse).

### Runaway and silence

| Project | Against silence | Against runaway |
|---|---|---|
| gnat | per-role baseline at 0.2 to 0.75 of threshold; random kicks; periodic bursts | voltage floor -2; delayed inhibition; compressed global scale; invariant tests over seeds |
| fly-wirehead | 12 mV tonic lamina current; 20 mV on PAM11 | KC adaptation and lower rest; modulators' fast output removed; otherwise nothing (about 7.4 Hz mean) |
| fly-brain-drone | 8.5 on every neuron, 15 on photoreceptors | nothing; EMA on the readout |
| fly-flappy | tonic 0.14 + noise 1.2 Hz x 0.22 | edges into sensory cells removed; reset; nothing else |
| flyt3 | drive only | threshold `x exp(12 (rate - 0.03))`, fan-out normalisation, threshold proportional to sqrt(in-degree), reset every decision |
| FlyPong | stimulus never below 30 % | nothing (and all-excitatory); delta clip on plastic weights; degenerate orbits observed |
| fly-self-driving, flyfear | constant drive | tanh, row-normalised weights (row sums below 1), leak |

Two warnings recur. First, the cure for silence takes over: in the DOOMFLY lineage black input out-scored live vision because the tonic lamina current drove the readout. Second, the operating point is narrow: gnat's authors found that scaling baselines by 0.55 silences whole populations.

### Learning, reward and internal state (none of which our prototype has)

- Reward as current into dopaminergic cells: PAM vs PPL1 clusters (FlyPong), PAM11 (fly-wirehead), [[PPL101]] (flyt3, inert), sugar [[LB3c]] (DOOMFLY). Plasticity sites: synapses onto descending neurons (FlyPong, failed), KC to MBON07/11 (fly-wirehead, no behavioural test), KC to MBON in a separate rate model (flyt3, weak). **No project shows learning that improves behaviour through connectome plasticity.**
- Internal state exists only in gnat: circadian activity, sleep with a sensory gate, thermal tempo, arousal bursts.
- Suggested consequence for us: provide an extension point (a modulatory input channel, per-synapse-group weight access, state checkpoint) and no built-in learning rule.

### Recurring patterns

1. Left-minus-right DN readouts carry a standing bias (fly-brain-drone and FlyPong on MaleCNS, gnat on FlyWire). Baseline removal with a multi-second time constant, or a pre-run calibration, is needed every time.
2. [[DNa02]] is not reachable from early vision through short paths; three projects moved off it or around it (HS/VS population, DNa10 via [[LC10a]], [[DNa01]]+[[DNa02]] pooled).
3. Injecting at photoreceptors fails under spiking dynamics (fly-brain-drone exhaustively; DOOMFLY review). The projects that get visual behaviour inject at LC cells (gnat, fly-flappy) or use FlyVis.
4. Selection by annotation is error-prone: a regex that silently dropped R1-R6, populations split by index, null `somaSide` for R1-R6 (use `instance` suffix or `rootSide`), `somaLocation` missing for most optic-lobe cells, relabelled types in third-party exports. Exact lists plus asserted counts are the defence.
5. Honest projects ship their own controls and negative results; the ones without controls (fly-flappy) have an interface that does the work.

### Disagreements between them

- Sign of modulatory and unknown cells: + (fly-brain-drone, flyt3, Shiu), 0 (flyfear), removed from fast transmission (stonkfly lineage), explicit ± parameter for the ambiguous remainder (stonkfly lineage). [[glutamate|Glutamate]]: inhibitory everywhere except flyt3. FlyPong and fly-self-driving ignore sign.
- Weight from contact count: linear x 0.275 mV (Shiu lineage), linear x 0.0008 of threshold (gnat), linear x 0.3 of threshold (FlyPong), `log1p / sqrt(outdeg)` (flyt3), divided by total input (flyfear, fly-self-driving).
- State between decisions: carried (gnat, fly-wirehead, fly-self-driving, flyfear, fly-brain-drone) versus reset each decision (flyt3, original flyhard). fly-self-driving measured the difference: 3/20 versus 17/20.
- Falling behind: slow the brain (gnat, cap 50 ms per frame), drop the tick (fly-flappy), ignore real time (fly-wirehead, fly-self-driving, fly-brain-drone).
- Which cells mean "sugar": 23 [[LB3c]] (stonkfly lineage) versus 34 in the Strandbeest write-up our prototype follows.
