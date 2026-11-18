Repositories: `flygym`, `flybody`, `FlyBrainLab`, `Connectome-OS`, `flyverse-core` (all under `.local/reference/`). Read-only review; nothing was run, built or installed.

Evidence is given as `path:line` relative to each repository root. `[code]` means I read the code that does it. `[claim]` means it appears only in prose. "Prototype" means `drosophila/prototype/core.py` and `registration.py`; "research doc" means [[research and design|meta/agent/docs/research-and-design.md]].

Headline for the reader in a hurry:

1. `flyverse-core` is not a body simulator. It is a complete MaleCNS brain-to-body toolkit with almost the same goal as ours, and it should be treated as the main comparison project. It contradicts several things the prototype inherited from the Strandbeest write-up.
2. `flygym` in this checkout is version 2.1.1, a full rewrite. It is no longer a Gymnasium environment, and it has no olfaction in code.
3. `Connectome-OS` contains no source code: one README and two screenshots.
4. `FlyBrainLab` is an installer repository only.

---

## flygym

What it is: FlyGym 2.1.1, the Python library for the NeuroMechFly v2 body in MuJoCo (`pyproject.toml:22` Apache-2.0; last commit 2026-10-24). No connectome and no neuron model: it is a body, a world and example locomotion controllers. Mature and tested (about 9,000 lines of tests), but version 2 is a complete rewrite from March 2026 that is "not backward compatible, and not all features from FlyGym 1.x.x are available" (`README.md:13`). The 1.x Gymnasium API lives in a separate package, `flygym-gymnasium`, which is not in this checkout.

### Missed

- **Reset, warm-up and close.** `Simulation.reset()` restores a named keyframe and resets the renderer and recorder (`src/flygym/simulation.py:74-102`), `warmup(duration_s=0.05)` steps physics so the fly settles before the loop starts (`:566-577`), `close()` is idempotent (`:870-888`). The prototype has no `Fly.reset()`, no settle period and no close. Every example controller also has `reset(seed=...)` (`src/flygym_demo/complex_terrain/hybrid_controller.py:133-148`). `[code]`
- **Per-leg feedback.** The body offers ground contact per leg, contact forces per body segment and end-effector positions (table below). The prototype's only body feedback is `LegSpeed(left, right)`. There is no channel for ground contact, load or leg position, although MaleCNS has the afferents (see flyverse-core, campaniform and hair plate). `[code]`
- **Leg adhesion as an actuator.** `set_leg_adhesion_states(fly, (6,))` in `[0, 1]` (`simulation.py:439-455`); controllers switch it off during swing (`hybrid_controller.py:250-253`). Any legged body adapter needs this output and the prototype has no place for it. `[code]`
- **Several flies and batched worlds.** A world holds named flies (`src/flygym/compose/world/base_world.py:81-84`), every getter takes `fly_name`, and `GPUSimulation(world, n_worlds)` runs N copies with `(n_worlds, ...)` arrays (`src/flygym/warp/simulation.py:30-63`). The prototype's `Fly` is one fly with no batch axis. `[code]`
- **Recording decoupled from rendering.** `TrajectoryRecorder` stores only `qpos` (plus mocap poses) at the video frame rate, saves to `.npz`, and renders later on CPU or GPU (`src/flygym/recording.py:1-19`, `:34-91`). The prototype has no recording or replay. `[code]`
- **Compound-eye signal type.** The fly's view is an array, `(2, 721, 2)`, not a camera frame. The prototype's senses are small dataclasses of scalars; it has no array-valued sense type with a declared shape. `[code]`
- **Profiling built into the loop.** `step_with_profile()`, `render_as_needed_with_profile()`, `print_performance_report()` (`simulation.py:118-124`, `:172-180`, `:843-863`). `[code]`

### Misunderstandings

- **flygym is no longer a Gymnasium environment.** Research doc section 12 lists "`gymnasium` for a lockstep environment adapter" next to "`mujoco` with `flygym`". In 2.x there is no `env.step(action) -> obs`; the user writes the loop and calls getters. The authors dropped Gymnasium deliberately: "strict compliance with the Gymnasium interface also introduces computational overhead ... lazy-loading of simulated states instead of exposing all pre-configured states as 'observation'" and credit this for part of a 10x CPU speed-up (`docs/migration.md:21`). `[claim]` for the speed-up, `[code]` for the API shape.
- **Olfaction is not in the code.** The README still advertises it (`README.md:30`), but a search for `odor|olfact` in `src/**/*.py` returns nothing. The only trace is the legacy 1.x config listing four odor sensor positions: two maxillary palps on the rostrum and two antennae on the funiculus (`src/flygym/assets/model/neuromechfly/legacy/flygym1_config.yaml:175-192`). The "hierarchical control" brain/VNC split (`README.md:31`) is likewise only present as the example turning controller. `[code]`, negative.
- **"One project samples 721 per eye"** (research doc 6.3): the number is flygym's (`src/flygym/assets/model/neuromechfly/vision.yaml:4`). It is a modelling choice of this body, not a property of MaleCNS. flyverse-core derives 1,466 columns for both eyes from the MaleCNS annotations instead.
- **Tick size.** The example controllers run once per physics step, 0.1 ms (`tutorials/4d_turning_controller.ipynb`, loop cell: `controller.step(...)` then `sim.step_with_profile()` each iteration; timestep `1e-4` in `src/flygym/assets/model/neuromechfly/mujoco_globals.yaml:11`). The prototype's 20 ms tick is 200 physics steps. That is workable only because the rhythm generator runs on the body side; a brain-side tick cannot drive joints directly. `[code]`

### Details

**Observation interface** (CPU `Simulation`; all are lazy getters, computed when called, no fixed rate) `[code]`:

| Modality | Call | Shape | Units | Evidence |
|---|---|---|---|---|
| Joint angles | `get_joint_angles(fly)` | `(n_jointdofs,)` | rad | `simulation.py:212-223` |
| Joint velocities | `get_joint_velocities(fly)` | `(n_jointdofs,)` | rad/s | `:225-236` |
| Body segment positions | `get_body_positions(fly)` | `(n_bodies, 3)` | mm, world frame | `:238-257` |
| Body segment orientations | `get_body_rotations(fly)` | `(n_bodies, 4)` | quaternion w,x,y,z | `:259-279` |
| Actuator forces | `get_actuator_forces(fly, type)` | `(n_actuators,)` | MuJoCo units with length in mm | `:281-295` |
| Ground contact per leg | `get_ground_contact_info(fly)` | 6-tuple: found `(6,)`, force `(6,3)`, torque `(6,3)` in contact frame; position, normal, tangent `(6,3)` in world frame | | `:297-333` |
| Contact force per segment | `get_bodysegment_contact_forces(fly, segs, ground_only=True)` | `(n_segs, 3)` | world frame | `:335-402` |
| Joint-site positions | `get_site_positions(fly)` | `(n_sites, 3)` | mm | `:404-415` |
| Raw vision | `get_raw_vision(fly)` | `(2, 512, 450, 3)` | RGB, fisheye-corrected, left then right | `:482-502`, `vision.yaml:2-3` |
| Ommatidia | `get_ommatidia_readouts(fly)` | `(2, 721, 2)` float32 | 0 to 1 | `:542-564` |
| Base velocity (GPU only) | `get_base_linear_velocity`, `get_base_angular_velocity` | `(n_worlds, 3)` | mm/s world; rad/s body | `warp/simulation.py:219-277` |

Not offered: heading, gyro, accelerometer, odor, taste, antennal deflection. The examples compute heading themselves as the x column of the thorax rotation matrix, reaching into a private field to do it (`hybrid_controller.py:91-92`).

**Eye.** Per eye: one MuJoCo camera with vertical field of view 157 degrees, raw image 512 x 450 pixels, 721 ommatidia on a hexagonal lattice, fisheye distortion coefficient 3.8, zoom 2.72 (`vision.yaml:1-8`). Body parts that would block the view are placed in a geom group the eye renderer ignores (`vision.yaml:9-23`, `simulation.py:526-532`). Each ommatidium is one of two types: "yellow" reads the green image channel and "pale" reads the blue channel; the value is the mean over the pixels of that ommatidium divided by 255, and the other type's slot is zero (`src/flygym/vision/retina.py:205-217`). Vision is CPU only: "Addition of vision to GPU-based simulation will be deferred" (`docs/changelog.md:109`).

**Actuation.** `set_actuator_inputs(fly, actuator_type, array)` writes MuJoCo `ctrl` in the fly's own DoF order (`simulation.py:417-437`). Actuator types: motor, position, velocity, intvelocity, damper, cylinder, muscle, adhesion, tendon (`src/flygym/compose/fly/base_fly.py:68-81`). The standard locomotion fly has 42 position actuators (7 per leg: coxa pitch/roll/yaw, femur pitch/roll, tibia pitch, tarsus1 pitch; `src/flygym_demo/complex_terrain/preprogrammed.py:29-37`), gain 45, force range plus or minus 65, adhesion gain 40 (`src/flygym_demo/complex_terrain/common.py:48-58`). Tarsus 2 to 5 are passive (`src/flygym/anatomy.py:228`).

**Different sensor rates.** There is no observation dict and no sensor clock. Vision costs a render, so it is computed only when the user asks (the retina and eye renderer are even constructed lazily: `simulation.py:514-525`). The one built-in decimator is `FrameClock`: `interval = playback_speed / output_fps` (default 0.2 / 25 = 8 ms of simulated time), `tick(time)` returns True when a frame is due, with half a timestep of tolerance against float drift (`src/flygym/rendering.py:74-90`). The renderer and recorder share one clock so they sample the same instants.

**Step, reset, render.** One iteration of the user's loop (`tutorials/4d_turning_controller.ipynb`):

```
obs = HybridControllerObservation.from_sim(sim, fly.name)
action = controller.step(descending_signal, obs)
apply_locomotion_action(sim, fly.name, action)   # writes ctrl only
sim.step_with_profile()                          # one mj_step
sim.render_as_needed_with_profile()
```

`reset()` does not recompute derived quantities; reading positions straight after it gives stale values until `forward()` or `step()` (`simulation.py:77-86`).

**The descending contract.** This is the nearest thing in any reviewed body to a "descending neuron to body" interface `[code]`:

- `HybridTurningController.step(descending_signal, obs) -> LocomotionAction` where `descending_signal` has shape `(2,)`, left then right (`src/flygym_demo/complex_terrain/turning_controller.py:18-36`).
- The absolute value sets the target amplitude of the three leg oscillators on that side; a negative sign reverses that side's oscillator frequency, so the legs step backward (`:27-34`).
- The tutorial drives it with `[1.2, 0.4]` then `[0.4, 1.2]` to turn (`tutorials/4d_turning_controller.ipynb`).
- Output: `LocomotionAction(joint_angles (42,), adhesion_onoff (6,))` (`common.py:21-26`).

This is exactly the shape of the prototype's `Walk.wheels()` (`core.py:228-231`): a left and a right signed drive. A flygym body adapter is `descending_signal = gain * walk.wheels()`.

**CPG behind it.** Six coupled phase oscillators, one per leg: `dtheta_i/dt = 2 pi nu_i + sum_j r_j w_ij sin(theta_j - theta_i - phi_ij)`, `dr_i/dt = alpha_i (R_i - r_i)`, Euler at the physics timestep (`src/flygym_demo/complex_terrain/cpg_controller.py:12-27`, `:82-94`). Defaults: frequency 12 Hz, amplitude 1, coupling 10, convergence 20, tripod phase biases of pi (`:167-186`). Phase and amplitude index a cubic spline of joint angles from one recorded step per leg (`preprogrammed.py:76-96`).

**Sensory rules on top.** The hybrid controller needs `thorax_z` (mm), `tarsus5_z (6,)`, `stumbling_contact_forces (6, 3, 3)` and `fly_heading (3,)` (`hybrid_controller.py:29-51`). Retraction fires when one leg hangs more than 0.05 mm below the third-lowest (`:230-236`); stumbling when the contact force on tibia, tarsus1 or tarsus2 projected on heading is below -1.0 (`:238-240`, `:26`).

**Units.** Lengths in mm "for numerical reasons" (`base_fly.py:166-168`), gravity -9810 mm/s^2 (`mujoco_globals.yaml:10`).

**Speed.** About 2x real time on CPU and 50x on GPU (`README.md:4-5`). `[claim]`

### Design ideas

- **Copy: order arrays by the user's object, not the engine.** Every getter and setter is "ordered as in `fly.get_jointdofs_order()`" and the simulation precomputes the index maps once (`simulation.py:51-63`). Our `body_map: dict[str, float]` for 815 motor neurons would be better as an array plus a stable order list.
- **Copy: pull-based sensing.** flygym 2 moved from "compute everything every step" to "compute what is asked for". The prototype's sense slots already work this way (a slot with nothing registered costs nothing); this is independent support for that choice.
- **Copy: one clock object for every decimated consumer** (`FrameClock`). The prototype has `every_ms` on senses but nothing on actions. A display or logger callback that should run at 25 Hz has no way to say so.
- **Copy: observation as a named dataclass with a `from_sim` constructor** (`hybrid_controller.py:29-99`). The controller is then testable without a simulator.
- **Avoid: private field access in examples** (`hybrid_controller.py:91`). If our examples need something, it belongs in the public surface.
- **How our API sits on it.** Beside, with the caller owning the loop: 200 `sim.step()` calls per `fly.step()`. A `FlygymBody` class for `fly.attach(body)` would provide `walk(command)` (stores the two-value descending signal for the CPG), `camera()` or a new `ommatidia()` sense from `get_ommatidia_readouts`, `leg_speed()` from joint velocities or CPG amplitudes, and `tilt()` from the thorax quaternion. `escape` and `feed` have no actuator in the locomotion preset.
- **What it expresses that ours cannot:** array-valued senses with a shape; per-leg (six-way) signals where ours are left/right; several named flies; actuator type selection; reset and warm-up.

---

## flybody

What it is: an anatomically detailed fly body for MuJoCo built on `dm_control` composer, from Google DeepMind and Janelia (Apache-2.0; last commit 2025-07-30). No connectome. Controllers are reinforcement-learning policies (DMPO, TensorFlow and acme) trained to imitate recorded walking and flight. Research-grade, small test suite, depends on an ageing TensorFlow stack. flygym 2.1 also ships this body as `FlyBody` (`flygym/docs/changelog.md:77`), so one framework can load both.

### Missed

- **Flight.** A full flight interface exists: six wing actuators, a wingbeat pattern generator, aerodynamics. The prototype has no flight, wing or takeoff action. `[code]`
- **Vestibular sense.** Gyro, accelerometer and velocimeter at the thorax plus the gravity direction in the body frame (`flybody/fruitfly/fruitfly.py:641-665`, `:610-613`; sensors declared in `flybody/fruitfly/assets/fruitfly.xml:901-903`). The prototype has tilt only. `[code]`
- **Mouth, antennae, head, abdomen as actuated parts.** Counted from the actuator block of `fruitfly.xml`: head 3, mouth 5 (rostrum, haustellum, labrum), antennae 6, wings 6, abdomen 2, legs 48 (8 per leg), plus 6 claw and 2 labrum adhesion actuators, 78 in all. Proboscis extension can be shown physically; the prototype's `feed` is a bare scalar. `[code]`
- **Termination and guard rails.** Episodes end when linear speed exceeds 50 cm/s, angular speed exceeds 200 rad/s, or joint acceleration exceeds 1e14 (`flybody/tasks/constants.py:12-13`, `:21`; `flybody/tasks/walk_imitation.py:179-192`). NaN actions are zeroed before use (`walk_imitation.py:147-148`). The prototype has limits on outputs but no check for non-finite values or for a body that has blown up. `[code]`
- **Action noise hook.** `action_corruptor(action, random_state)` (`flybody/tasks/template_task.py:27-34`, `:70-71`), useful for robustness tests. `[code]`

### Misunderstandings

- **Hold-last is not the only way to bridge rates.** Research doc 8.4 says "Hold the most recent sample between updates." flybody instead averages fast sensors over the control step: force, touch, accelerometer, gyro, velocimeter and self-contact are observables with `buffer_size = control_timestep / physics_timestep` and `aggregator='mean'` (`fruitfly.py:179`, `:626-665`, `:705-707`). For a contact sensor that is on for 3 of 10 physics steps, hold-last reports 0 or 1 by luck; the mean reports 0.3. The prototype's `push()` keeps only the latest sample (`registration.py:100-103`), so a 100 Hz IMU feeding a 50 Hz tick silently drops every other reading.
- **The walking contract is a path preview, not a velocity.** The trained walking policy is steered by showing it where the body should be over the next 64 control steps (128 ms): observables `ref_displacement` and `ref_root_quat` in the fly's own frame (`flybody/tasks/base.py:245-268`; `future_steps=64` at `flybody/fly_envs.py:149`, 5 for flight at `:37`). A `Walk(forward, turn)` command must be integrated into a short future trajectory first; `constant_speed_trajectory(n_steps, speed cm/s, yaw_speed rad/s)` does exactly that (`flybody/tasks/synthetic_trajectories.py:10-70`).

### Details

**Observation interface** (walk-on-ball environment, shapes from the printed spec in `docs/getting-started.ipynb:852-875`) `[code]`:

| Observable | Shape | Notes |
|---|---|---|
| `accelerometer`, `gyro`, `velocimeter` | 3 each | thorax site; mean over the control step |
| `world_zaxis` | 3 | gravity direction in the thorax frame; also for abdomen and head |
| `joints_pos`, `joints_vel` | 85 each | |
| `actuator_activation` | 59 | filtered actuator state |
| `appendages_pos` | 21 | six claws plus head, relative to thorax, in the thorax frame (`fruitfly.py:673-684`) |
| `force` | 18 | six tarsus force sensors x 3 |
| `touch` | 6 | claw touch sensors |
| `right_eye`, `left_eye` | 32 x 32 x 3 | plain RGB cameras, field of view 150 degrees (`fruitfly.py:140-141`); no ommatidia model |
| task extras | | `ref_displacement`, `ref_root_quat`, `ball_qvel (3)`, `task_input (2)` |

**Timing.** Walking: physics 0.2 ms, control 2 ms (10 substeps). Flight: physics 0.05 ms, control 0.2 ms (4 substeps) (`constants.py:10-17`). Units are centimetre-gram-second: gravity -981, air density 0.00128, viscosity 0.000185 (`fruitfly.xml:4`).

**Actuation.** One flat action vector, laid out by class in a fixed order: adhesion, head, mouth, antennae, wings, abdomen, legs, user (`fruitfly.py:25-32`, `:369-379`). Walking uses 59 values (`README.md:37`): 6 adhesion + 3 head + 2 abdomen + 48 legs. Position actuators by default, or force actuators with range -1 to 1 (`fruitfly.py:308-327`). Commands pass through a first-order low-pass inside the actuator: 10 ms for joints, 7 ms for adhesion (`fruitfly.py:132-133`, `:329-340`).

**"User actions".** `num_user_actions` adds abstract slots in `[-1, 1]` that drive no actuator and are consumed by task code (`fruitfly.py:166-167`, `:567-573`). Flight uses one as the wingbeat frequency command.

**Wingbeat pattern generator.** Base frequency 218 Hz, commanded range plus or minus 5 %, 201 precomputed frequencies (`constants.py:23-31`). The command maps as `ctrl_freq = 218 * (1 + 0.05 * a)` (`flybody/tasks/vision_flight.py:149-153`), low-passed with time constant `0.5 / 218` s (`flybody/tasks/pattern_generators.py:26`, `:183-184`), and switching frequency preserves phase (`:186-201`). The generator returns six wing joint angles; the policy's wing outputs are added as residuals: `action[wings] += (ctrl - qpos)` (`vision_flight.py:155-157`). So the flight contract is one scalar plus small corrections on top of a fixed rhythm.

**Steering the walking policy.** `env.task._traj_generator.set_next_trajectory(qpos (T,7), qvel (T,6))` (`flybody/tasks/trajectory_loaders.py:267-303`). The snippet is read when an episode is initialised (`walk_imitation.py:92-102`), so there is no public way to change the target mid-episode; a closed-loop adapter would have to write `task._ref_qpos` directly.

**Lifecycle.** Standard `dm_env`: `env.reset()` and `env.step(action)` return a `TimeStep(step_type, reward, discount, observation)`. Time limits: walking 10 s, flight 0.6 s, ball 2 s, vision flight 0.4 s (`fly_envs.py:81`, `:138`, `:179`, `:232`). Rendering: `env.physics.render(camera_id=...)`.

### Design ideas

- **Copy: mean aggregation as an option on a sense slot.** Something like `@fly.sense.tilt(aggregate="mean")` or a `push` that accumulates until the next tick.
- **Copy: a declared action layout with names and bounds** (`get_action_spec`, `fruitfly.py:548-579`). Our actions are typed dataclasses, which is better for small commands, but `body_map` needs names and an order.
- **Consider: actuator-side filtering.** flybody smooths at the actuator (10 ms), flyverse-core at the body (80 ms), Strandbeest in the decoder (about 4.5 s baseline). The prototype puts `limit` and `deadband` on the sink but has no smoothing option.
- **Avoid as a first body target.** Useful control needs the trained policy files (a separate download) and TensorFlow. flygym's CPG controller needs neither.
- **How our API sits on it.** Beside, wrapping the environment: `fly.step()` once per N control steps; `walk` becomes a rolling 64-step reference; `tilt` from `world_zaxis`; `camera` from the two 32 x 32 eyes.
- **What it expresses that ours cannot:** sensor averaging over a tick; a preview-of-the-future command; flight; residual commands on top of a pattern generator; termination signals from the body to the controller (our bodies cannot tell the fly "I fell over").

---

## FlyBrainLab

What it is: the entry-point repository for the FlyBrainLab platform (Columbia, BSD-3-Clause, last commit 2025-09-28). It contains 13 files: a README, installer scripts, two Dockerfiles and two images. No simulation or interface code.

Nothing useful for us in this repository. One line on why: the platform it installs is a client-server stack (JupyterLab front end, an OrientDB graph database with an 8 GB Java heap, a WAMP router, and Neurokernel for GPU execution, which requires CUDA: `README.md:180`, `:211-214`, `:243`) pinned to Python 3.9 (`README.md:89`). That is the opposite of a pip-installable library for a robot computer. `[claim]` throughout; none of the components' code is here.

### Design ideas

- **Avoid: a database server as a prerequisite for reading the connectome.** The research doc's plan (flat Feather files, a cached sparse matrix) is the right call.

---

## Connectome-OS

What it is: a README (47 KB) and two screenshots; four tracked files in total. The research doc (13.1) lists it as "Rust LIF runtime and debugging interface for FlyWire graphs". **There is no Rust in this repository.** The README says the source lives on a branch of another repository, `ruvnet/RuVector @ research/connectome-ruvector`, under `examples/connectome-fly/` (`README.md:15-17`, `:192-194`). Everything below is therefore `[claim]`. No licence file; the README defers to the parent repository.

### Misunderstandings

- **It is not evidence for a real-time Rust kernel.** The only whole-brain figure is "about 50 ticks per 5 s wall" on 115,151 neurons with its analysis switched off (`README.md:245-249`). The tick length in simulated time is not stated. The fast figure, "about 7.6 M spikes/sec", is for a 1,024-neuron synthetic graph (`README.md:170-174`). The comparison against Brian2, Auryn and NEST uses "published ranges" that were not re-run (`README.md:177`). Research doc section 11.4's estimate that a Rust CPU kernel reaches real time gets no support from here.
- **The graph is small.** 115,151 neurons and 2,676,592 synapses from "the Princeton codex.flywire.ai dump" (`README.md:9`, `:145`). MaleCNS has 25.6 million connections. Timings do not transfer.
- **No interface work at all.** Stimulus is a pulse train into `conn.sensory_neurons()` (`README.md:271`); a body is "Phase 3", not built (`README.md:367`, `:411-412`). No population selection, encoders or decoders.

### Details

Kernel techniques named, unverified: timing-wheel dispatch for delayed spikes, structure-of-arrays layout, 8-wide SIMD for the subthreshold update, and an opt-in "delay-sorted CSR" (`README.md:133`, `:149`, `:337`).

Three recorded negative results are relevant to the research doc's kernel list (11.3):

- SIMD on the membrane update gave 1.013x, not the 2x hoped for: "Adding lanes to a loop that rarely executes gives nothing" (`README.md:428`). In the sparse regime the cost is spike delivery, not the membrane update.
- The optimised path with active-set pruning diverged from the dense path by 0.5 % in spike count; the authors call it "a correctness deviation" and relaxed their cross-path test to a 10 % envelope (`README.md:441`). Research doc 11.3 lists the active set as a technique without this caveat.
- Reusing an output buffer was 3 % slower than a fresh zeroed allocation (`README.md:429`).

### Design ideas

- **Copy the idea of a paired control:** cut chosen edges, then cut a degree-matched random set, and compare the divergence (`README.md:105`). This is the same family as the research doc's rewiring control (8.7) but targeted at one pathway.
- **Copy the rule "do not weaken a test threshold to make it pass"; record the gap instead** (`README.md:486`).

---

## flyverse-core

What it is: "Simulations, games and other strange places to put a fly connectome." MaleCNS v1.0 by default (167,106 neurons, 25,578,600 stored connections, brain and nerve cord), with FlyWire FAFB v783 and BANC v888 loadable through the same call. Shiu-style LIF for 71,618 neurons plus a graded rate model for 89,390 optic-lobe neurons, in PyTorch with optional CUDA and Metal kernels. It ships its own kinematic body, ray-traced room, wind and odor plumes, and ten games. MIT, version 0.2.0, "Alpha" (`pyproject.toml:10`, `:14`, `:32`). About 22,000 lines of Python in the package, 143 audit documents. Largely AI-written and says so indirectly (a branch named `opus/release-fixes`, "skeptic" review passes); the code is nonetheless real and read here.

**This is the closest existing project to ours and was not in the research doc.** It has the same three-layer split, the same primary dataset, and a far more developed catalogue of what the model can and cannot do.

### How it separates brain, body and world

`docs/ARCHITECTURE.md:9-37` `[code]` (each layer checked against its module):

- **Environment** (`flyverse/world.py`, `flyverse/air.py`, or any game) produces physical values at the sensors: light per eye column, odor concentration per glomerulus at each antenna, antennal deflection, sugar contact. "Nothing here knows a neuron exists."
- **Brain** (`flyverse/fly.py`, class `FlyBrain`) turns those into neural drive and returns named firing rates.
- **Body** (`flyverse/body.py`) turns rates into motion. "A physical readout with no decisions in it."
- **Programs** (`flyverse/programs.py`), off by default, sit between rates and body as hand-written stand-ins for circuits the model lacks.

### Interface types

Inputs, all held until replaced (`docs/CONTROL_SURFACE.md:127-134`) `[code]`:

| Call | Value | Evidence |
|---|---|---|
| `fb.vision(radiance)` | `(columns, 4)` or `(B, columns, 4)`, non-negative, channels UV, blue, green, red | `flyverse/fly.py:298-310` |
| `fb.smell(cL, cR)` | two dicts, glomerulus name to concentration, left and right antenna | `fly.py:326-333` |
| `fb.wind(dL, dR)` | antennal deflection per side, -1 (forward) to +1 (backward) | `fly.py:335-342` |
| `fb.taste(sugar)` | contact 0 to 1 | `fly.py:357-359` |
| `fb.proprioception(leg_L, leg_R, haltere, airborne, yaw_rate)` | opt-in | `fly.py:361-373` |
| `fb.interoception(energy, sated, airborne, feeding)` | only reaches named instruments | `fly.py:344-355` |
| `fb.stimulate(selection, hz, ms)` | timed Poisson pulse on any selection, expires by itself | `fly.py:375-385` |

Loop and lifecycle: `fb.step(ms=10.0)` returns the simulated time actually advanced and carries fractional kernel steps forward (`fly.py:398-404`, `:448-475`); `fb.motor()` returns `MotorRates` (`fly.py:662-664`); `fb.reset(rows=None)` resets all or chosen batch members (`fly.py:682-707`); `fb.state_dict()` / `load_state_dict()` checkpoint voltages, delay buffers, the random generator state, held inputs, pending pulses and clocks, and refuse to load into a different neuron ordering or parameter set (`fly.py:721-792`); `fb.available_senses` lists what this build has (`fly.py:262-273`).

Output, one frozen dataclass of mean rates in Hz (`flyverse/motor.py:159-184`): `fwd_dn`, `back_dn`, `turn_L`, `turn_R`, `opto_L/R`, `wind_ipsi_L/R`, `wind_contra_L/R`, `leg_L/R`, `proboscis`, `gf`, `ttm`, `power`, `steer_L/R`, `haltere`, `lh_odour` (dict), `pn_glomeruli` (dict), `time_ms`.

### Missed

- **Smell.** Input keyed by glomerulus, two antennae 1 mm apart (`flyverse/air.py:112-119`). ORNs are `class == "olfactory"` with type `ORN_<glomerulus>` (`flyverse/senses.py:29-30`); 2,639 cells in 53 glomeruli (`README.md:62`, `[claim]` for the counts). A rough odor-to-glomerulus table for seven food odors is in `flyverse/olfaction.py:27-35`, described by its author as "rough". `[code]`
- **Wind.** Antennal deflection drives Johnston's organ types `JO-C` and `JO-E` (`senses.py:55-74`). The prototype uses the same organ for tilt only. `[code]`
- **Leg and haltere proprioception** with per-leg resolution (`senses.py:90-484`). `[code]`
- **Internal state.** A `Metabolism` class: energy drains at 1/300 per second plus 0.15 per metre walked, refills at 1/15 per second while feeding, with hysteresis between "sated" (above 0.95) and "hungry again" (below 0.7) (`flyverse/body.py:182-220`). The prototype has no hunger or energy. `[code]`
- **Flight and takeoff outputs.** Giant fibre, jump motor neuron ([[TTMn]]), wing power motor neurons (types matching `^(DLMn|DVMn)`), wing steering motor neurons left and right, haltere motor neurons (`motor.py:74-126`). `[code]`
- **Checkpointing, partial reset, batching.** See lifecycle above. One `FlyBrain(batch=B)` simulates B flies on one weight matrix. `[code]`
- **Timed pulses.** `stimulate(selection, hz, ms)` expires on a kernel step boundary and combines with sensory input by maximum (`fly.py:375-396`). The prototype's `drive` and `fire` only hold until replaced. `[code]`
- **Running part of the nervous system.** `FlyBrain(modules=[...])` with nine named modules (`flyverse/regions.py:8-9`, `:15-32`), and `regions.pare(c, sources, sinks, max_hops)` keeps only neurons on directed paths between two selections (`regions.py:52-77`). The research doc's untested idea of dropping the early visual system (11.3) is implemented here as "freeze and prune" (`flyverse/brain.py:97-99`). `[code]`
- **Real-time helpers.** `step_budget(wall_ms)` runs as many kernel steps as fit a wall-clock budget and reports time dilation (`fly.py:618-660`). `AsyncFlyBrain` runs the brain on its own thread with latest-value mailboxes: sensor submissions overwrite each other, pulses queue up to 256, and `motor()` returns the last published snapshot without waiting (`flyverse/async_brain.py:31-37`, `:62-91`). This answers research doc open question 7 ("falling behind real time") with two concrete designs. `[code]`
- **Provenance in every result.** Dataset, release, parameters, attached modules and their kind (`docs/CONTROL_SURFACE.md:234-238`). `[claim]` for completeness of coverage.
- **An expectations ledger.** `flyverse/data/expected_responses.csv`: one row per "population X should respond to stimulus Y", each with a literature citation, a criterion and the file that measured it. Plus a 29-check benchmark (`README.md:144-176`). The prototype's `Evidence` enum is a label; this is a test.
- **Camera to eye.** `Eyes.from_pinhole(image, hfov_deg)` and `from_equirect(image)` resample an ordinary camera frame onto the eye columns, 7 rays per column (`games/common.py:184-250`). RGB is mapped to the four light channels with ultraviolet approximated as half of blue, "a declared assumption" (`games/common.py:168-176`). `[code]`

### Misunderstandings

These are places where the prototype or research doc, following the Strandbeest write-up, is wrong or is contradicted.

1. **Two channels writing one population overwrite each other.** In the prototype `Brain.inputs[(population, side)]` holds one value (`core.py:130-142`), and `camera`, `looming` and any custom looming-like channel all write [[LPLC2]] and [[LC4]]. In `demo_decorators` the custom `RANGE` channel calls `LOOMING.encode(brain, Looming())` after the camera slot has run, so on any tick where the camera delivered a frame its looming drive is reset to zero (`registration.py:363-365`; slot order at `:277-280`). The encoder is a stub, but the overwrite comes from the handle, not the stub. flyverse defines the combination rule: injected current adds, Poisson rates combine by maximum, and two modules writing the same channel on the same cell is an error at attach time (`docs/CONTROL_SURFACE.md:221-225`; `fly.py:392-396`). `[code]`
2. **`side="left"` cannot be resolved from the annotations for several sensory populations.** Johnston's organ neurons "have no soma side in the annotations" and are sided by which side's targets they contact (`air.py:17-19`; `senses.py:58-64`). ORNs are sided the same way against projection neurons, with threshold 0.2 on `(L - R) / (L + R)` (`senses.py:9-13`, `:32-36`). Nerve-cord sensory cells "carry no somaSide and no instance suffix" (`senses.py:118-121`); 85 chordotonal cells come out as "both" (`docs/CONTROL_SURFACE.md:85`). The prototype's `brain.drive(JO_CE, ..., side="left")` and `brain.drive(LEG_CHORDOTONAL, ..., side=...)` (`core.py:308-320`) assume a side column that is not there. `[code]`
3. **JO-C and JO-E are two populations with opposite preferred directions, not one "JO-CE".** E cells respond to backward deflection and C cells to forward deflection: `rE = rate(+d)`, `rC = rate(-d)` (`senses.py:66-74`). The prototype drives one merged population with a magnitude (`core.py:63`, `:308-315`), which discards the sign of pitch. `[code]`
4. **The sign policy differs, with a stated reason.** Shiu and Strandbeest treat unpredicted and monoamine neurons as excitatory. flyverse sets them to zero: "treating them as excitatory turned the whole central brain into a 300 Hz runaway (KCs, PAM DANs, PEN) from any sustained input" (`flyverse/connectome.py:38-50`). 3,312 neurons end up with sign 0 (`README.md:222`). Unpredicted antennal-lobe local neurons (type prefixes `lLN`, `v2LN`, `v3LN`, `il3LN`, `l2LN`, `vLN`, `LN`) are set to [[GABA]] (`connectome.py:53`). The prototype's `Model.sign_overrides` (`core.py:89-91`) can express per-type overrides but not "sign 0", and not the default for unpredicted cells.
5. **"Raw" Shiu on MaleCNS has two regimes with sensory input: silence or seizure** (`README.md:256-257`, `[claim]`; the remedies are `[code]`). This agrees with research doc 5.2 but flyverse's fix list is different and larger than `Model.adaptation`: see Details. The prototype's `Model` cannot express a per-connection cap, fan-in normalisation, same-type damping, pathway gains or short-term depression.
6. **The cost of those fixes is large and measured.** Sugar to [[MN9]] on MaleCNS: 123.5 Hz under plain Shiu rules, 4.6 Hz under flyverse's defaults; with bitter added, 2.1 and 0.0 (`docs/NOTES.md:913-924`). `[claim]` (numbers from their notes). Research doc 5.2 says adaptation cuts feeding "to about a third"; here it is a factor of 27. A `feed` decoder scaled for one preset is useless under the other; flyverse normalises by 30 Hz (`body.py:397`).
7. **The model does not turn by itself.** Research doc 5.6 lists "directional visual motion drives [[DNa02]] asymmetrically" as something that works. With light delivered at the photoreceptors and the optic lobe simulated, flyverse finds [[DNa02]] held below threshold, most of [[LLPC1]] never firing, yaw standard deviation 2.56 deg/s against a real fly's 200 to 450 deg/s saccades (`README.md:127-133`). `[claim]` The two are compatible only because Strandbeest injects millivolts directly into T4/T5 and [[LLPC1]], bypassing everything upstream. So the prototype's `walk.turn` works to the extent the encoder does the steering.
8. **The giant fibre is not silent outside escapes.** The prototype's `ESCAPE` is "The Giant Fiber fired" (`core.py:414-422`). flyverse measures the smoothed giant-fibre rate during ordinary walking at 13.5 to 22.5 Hz (99th percentile) and real looms at 34 to 56 Hz, sets the threshold at 33 Hz, and adds a 1 s refractory period after landing (`body.py:465-469`, `:478-486`). Walking over a table edge used to trigger it until the body rotation was spread over 20 mm of travel (`body.py:54-61`). An event channel needs a smoothed-rate threshold, a refractory period and a way to calibrate both. `[code]` for the mechanism, `[claim]` for the percentiles.
9. **Small objects: agreement, stronger.** The prototype notes small targets give "only an onset burst". flyverse finds the small-object channel never responds at all: [[LC10a]] response 0.0007 to 0.0098 Hz against a 1.0 Hz criterion, marked a known gap (`README.md:134`, `:165`). `[claim]`
10. **Optomotor cells also respond to the fly's own forward motion.** The stabilising term is shipped at gain zero because "the plain readout has no way to separate rotation from translation, so the term injects noise rather than stabilising" (`body.py:346-352`). Relevant to any `optic_flow` to turning loop on a moving robot. `[code]`
11. **Sugar neuron counts disagree.** Prototype: 34 sugar, 38 bitter (from annotation types, via Strandbeest). flyverse: 165 sweet and 47 bitter body IDs in `flyverse/data/taste_grns.csv`, found by scoring every gustatory neuron's synapses onto known second-order sweet neurons versus bitter ones (`docs/NOTES.md:121-129`). Only 3 leg taste neurons qualified. Same function, different population definition; the choice changes the drive by nearly five times at equal rate.
12. **Body feedback is not safe by default.** Driving 941 proprioceptors from leg and haltere motor rates moved unrelated checks by 37 to 81 %: taste [[MN9]] 10.93 to 4.15 Hz, PN rate 7.86 to 2.82 Hz, active Kenyon cells 816 to 511, walking giant-fibre maximum 4.63 to 8.39 Hz (`docs/NOTES.md:1633-1636`, `:1860-1863`). `[claim]` The prototype's `leg_speed` channel is labelled `REPORTED` with an uncalibrated gain; this says it will shift other channels' operating points.
13. **Short-term depression "globally ... blocked every descending command"**, so it is on only for ORN and antennal-lobe local-neuron terminals (`README.md:266`; `brain.py:53`, `:249-251`). A negative result for a fix the research doc does not list but others may propose.
14. **Input during the refractory period is not dropped here.** Research doc 4.2: "Input that arrives while the target neuron is refractory is dropped." In this kernel the synaptic variable `g` keeps decaying and accumulating while voltage is clamped at reset (`brain.py:832-843`). I have not checked which behaviour Shiu's Brian2 code has; the two reimplementations disagree, so the claim needs checking at the source.
15. **Step size.** Research doc 11.6: "All projects that follow Shiu use 0.1 ms." flyverse defaults to 0.5 ms (`brain.py:39`), with 1 ms as a fast mode and per-module clocks such as 1.0 ms for the nerve cord (`brain.py:92-96`). At 0.5 ms the 1.8 ms delay becomes 4 steps, 2.0 ms (`brain.py:485`).

### Details

**Node and edge policy.** Neurons: every body with status "Traced", plus every photoreceptor regardless of status (`connectome.py:7-8`), giving 167,106. (The research doc's 166,700 uses a different rule: has a superclass, not glia.) Edges: all with weight at least 1 (`connectome.py:634-640`, `:671`). Matrix rows are postsynaptic, columns presynaptic, values signed contact counts (`connectome.py:3-5`). Annotation columns used across the code: `type`, `instance`, `superclass`, `class`, `subclass`, `somaSide`, `entryNerve`, `nt`, `status`. Selection grammar: `c.select(type="~^DNa0[12]", somaSide="L")`, scalar, list, or regex with a `~` prefix (`connectome.py:604-616`).

**Output populations** (`motor.py:45-65`, `:112-126`) `[code]`:

| Readout | Selection |
|---|---|
| forward | types [[DNp09]], [[DNa01]], DNa03, DNb01, DNa04 |
| backward | type MDN |
| turn L / R | type [[DNa02]] by `somaSide` |
| optomotor L / R | types DNp20, HSN, HSE by side ([[DNp04]] and LPT27/30 were tried and "do not flip") |
| wind, same side | DNp18, DNge016, DNge175, DNg05_a, DNp19 |
| wind, opposite side | DNp33, DNg99 |
| leg motor L / R | `superclass == "vnc_motor"`, `subclass in (fl, ml, hl)`, by side |
| proboscis | type [[MN9]] |
| giant fibre | type [[DNp01]] |
| jump | type [[TTMn]] |
| wing power | type matches `^(DLMn\|DVMn)` |
| wing steering L / R | `subclass == "wm"`, type matches `^(b[123]\|i[12]\|iii[13]\|hg[1-4]\|ps[12]\|tp[12]\|tpn) MN$` |
| haltere | `superclass == "vnc_motor"`, `subclass == "hm"`; 16 cells, 8 per side (`motor.py:129-137`) |

**Encoders** `[code]`:

- Smell: `rate = 1 + 150 * c / (c + 0.5)` Hz, Poisson (`senses.py:26`, `:52`). Base rate 1 Hz, not the 8 to 20 Hz of real ORNs, because "with Shiu-strength ORN to PN synapses PNs must rest below threshold" (`olfaction.py:42`).
- Wind: `rate = 2 + 50 * clip(d, 0, 1)` Hz (`senses.py:56`, `:70-71`). Deflection from wind: antennae at plus and minus 45 degrees, `dL = -(wx + wy) cos45 / 0.5`, `dR = -(wx - wy) cos45 / 0.5` with wind in the body frame in m/s (`air.py:121-126`).
- Taste: `120 Hz * contact` on the 165 sweet cells (`senses.py:83-87`).
- Chordotonal (leg position and movement): `class == "mechanosensory_proprioceptive"`, `subclass in ("chordotonal organ", "leg")`; `rate = 10 + 140 * clip(legMN / 30, 0, 1)` Hz on the ground, 10 Hz airborne (`senses.py:192-196`, `:228`, `:461-466`).
- Hair plate: `subclass == "hair plate"`; 5 to 100 Hz, same law.
- Campaniform (load): `subclass == "campaniform sensilla"` with `entryNerve` in the leg nerves (ProLN, MesoLN, MetaLN, ProAN, VProN, DProN, ProCN); 12 cells; 50 Hz on the ground, 0 airborne (`senses.py:188`, `:230`, `:467-471`).
- Haltere: `subclass == "haltere"`, 201 cells; rate equals the haltere motor-neuron rate, cap 250 Hz (`senses.py:231`, `:477-483`).
- Leg cells map to legs by entry nerve: ProLN and four others to front, MesoLN to middle, MetaLN to hind (`senses.py:190`).
- With the opt-in leg cycle, each leg's afferents follow stance and swing from a kinematic gait: [[stance duration]] `0.9328 s * (v / 1 mm/s)^-1.025`, swing 30 ms, tripod (`body.py:267-291`).

**Vision.** 5,895 photoreceptors on 1,466 columns (`README.md:59`, `[claim]`). Photoreceptors have no column annotation; each takes the column of its strongest column-annotated postsynaptic partner, and the top three partners agree 94 to 99 % of the time (`connectome.py:10-13`). Column spacing 4.6 degrees, eye centre 55 degrees to the side, acceptance 4.5 degrees, 7 rays per column (`flyverse/retina.py:50-56`). Spectral sensitivity per photoreceptor type over UV, blue, green, red, e.g. R1-R6 `[0.50, 0.70, 1.00, 0.05]` (`retina.py:35-46`). The optic lobe up to T4/T5 is a rate model: time constant 10 ms, step 1 ms, operating point 0.5, photoreceptor gain 3.0, output `drive_mV = 100 * sum(W * (r - 0.5))` clipped at 35 mV, injected as current into the spiking visual projection neurons (`flyverse/optic.py:10-24`, `:70-90`). This is a fourth route beside the three in research doc 6.3: simulate the early visual system as graded units from the connectome itself, without flyvis.

**Kernel.** Exponential Euler: `g *= exp(-dt/5)`, `g += W @ delayed_spikes`, `target = v_rest + g + drive - adapt`, `v = target + (v - target) * exp(-dt/20)`, spike when `v >= -45` (`brain.py:572`, `:832-851`). This matches the equations in research doc 4.2 (as another reimplementation, not as a check against Shiu's file). Poisson forcing is a direct forced spike with probability `rate * dt / 1000` per step, OR-ed with threshold spikes and not blocked by the refractory period (`brain.py:847-849`). Firing rate is an exponential running estimate with a 100 ms time constant, updated every step (`brain.py:40`, `:868`); every readout is a mean of that over a group.

**What "raw" adds to Shiu** (`brain.py:30-99`, `:231-251`; summarised at `README.md:262-271`) `[code]`:

| Addition | Value |
|---|---|
| Spike-frequency adaptation | 1.5 mV per spike, decay 200 ms |
| Per-connection cap | 60 contacts |
| Fan-in normalisation | neurons with more than 5,000 input contacts scaled by `5000 / total`, floor 0.02 |
| Same-type damping | x 0.1 on connections within one cell type |
| Short-term depression | use 0.2, recovery 300 ms, ORN and antennal-lobe local neurons only |
| Pathway gains | descending to nerve cord x 3; visual projection to descending x 2; [[LC4]] and [[LPLC2]] to [[DNp01]] x 3 more |
| Receptor-based signs | 48,295 connections changed from a receptor expression table |
| Unpredicted and monoamine transmitters | sign 0 |

Tried and rejected: a slow monoamine term, and per-transmitter weight scales (`README.md:274-276`). `[claim]`

**Decoders** (`body.py:342-399`) `[code]`:

- `speed = 0.008 + (0.02/40) * fwd + (0.02/60) * mean(legL, legR) - (0.02/40) * max(MDN - 15, 0)` m/s, clipped to plus or minus 0.03. The 0.008 is a constant "intrinsic walking drive". MDN counts only above 15 Hz because "it fires a few Hz from self-motion optic flow".
- `yaw = -(200 deg/s / 40) * (DNa02_R - DNa02_L) + (100 deg/s / 30) * (legL - legR)`, clipped to plus or minus 400 deg/s; positive is left.
- Commands are low-passed at 80 ms (walking) or 40 ms (flight) (`body.py:358`, `:470`).
- Proboscis: `clip(MN9 / 30, 0, 1)`.
- Escape: smoothed giant-fibre rate at or above 33 Hz and at least 1 s since landing; jump at 0.6 m/s, 45 degrees (`body.py:449-450`, `:484-486`).
- Voluntary takeoff: wing power motor neurons at or above 50 Hz for 0.3 s (`body.py:463-464`, `:488-491`).

**Timing and different rates.** One frame is 10 ms: 20 kernel steps at 0.5 ms and 10 optic steps at 1 ms (`docs/ARCHITECTURE.md:103`). Sensors are set once per frame and held (`flyverse/batch_sim.py:203-231`). The optic model keeps its own leftover-milliseconds counter so short `step()` calls do not run it faster than the kernel (`fly.py:516-518`, `:606-608`). A module that writes into the brain forces frames of at most 10 ms; a read-only module does not, so observing never changes results (`fly.py:406-417`).

**Speed** `[claim]`: full brain about 8 ms of wall time per 10 ms simulated on an RTX 4090 (`games/README.md:44`); 11.75 ms with CUDA graphs in a separate measurement (`docs/CONTROL_SURFACE.md:299`). On an M-series Mac: 66.5 ms per 10 ms frame with stock PyTorch, 34.3 ms with hand-written Metal kernels, which is 0.29x real time (`docs/PERFORMANCE.md:316-319`). This is the only Apple-GPU figure found; the research doc (11.5) notes none existed. GPU runs are not bit-reproducible across devices (`games/README.md:46`).

### Design ideas

- **Copy: `raw` and `instrumented` presets.** The default is the plain model; every engineered addition is a named "instrument" that must declare `name`, `kind`, `law` (with a source, or the literal word `unverified`), `gap`, `removal` (what result would retire it), `audits` and `replaces`, and construction fails if any is missing (`flyverse/instruments.py:108-127`; rules in `docs/PRESETS_SPEC.md` sections 1-2). `preset="raw"` with an instrument raises (`fly.py:57-58`). This is a worked answer to research doc open question 1 (plain model or engaging additions) and is stricter than the prototype's `Model.strandbeest()` preset, which bundles five deviations under one name.
- **Copy: a `kind` on everything attached** (`stop-gap`, `mechanism`, `sensor`, `decoder`, `analysis`; `flyverse/modules.py:17`), and on-screen tags CONNECTOME, DECODER, GAME for every number shown (`games/README.md:13-19`). It tells the user which part of a behaviour came from the wiring. The prototype's `Evidence` enum is the same instinct applied to channels; this extends it to runtime additions.
- **Copy: a module contract at the neural boundary.** A module declares which cells it reads (`rate_hz`, `drive_mv`, `spike_count`) and which it writes (`poisson_hz`, `drive_mv`), sees the previous frame's values, never touches weights, and carries `state_dict` for checkpoints (`modules.py:17-19`, `:62-73`). A read-only decoder over any selection is ten lines (`games/common.py:110-155`). The prototype has `fly.sense.add` for custom inputs but its `Action.decode` is a stub with no way for a user to define a decoder over a population.
- **Copy: fail loudly on an empty population.** `_no_silent_empty_wing_group` raises when a group is empty because of a naming mismatch instead of returning 0 Hz (`motor.py:88-109`), and absent senses raise with the reason (`fly.py:294-296`). In the prototype a `Population` that matches no neurons would be silently inert.
- **Copy: capability flags per dataset** (`has_vnc`, `has_optic_columns`) with a `NotAvailable` error, so a FlyWire brain refuses `motor()` instead of returning zeros (`docs/CONTROL_SURFACE.md:28-45`).
- **Copy: latest-value mailbox for hardware** (`AsyncFlyBrain`). The prototype makes `push` thread-safe per slot; flyverse moves the whole brain to a worker so the host never blocks. Both are useful; the second is what a robot control loop wants when the brain is slower than real time.
- **Consider: read rates as a running estimate in the kernel**, not "mean over the last advance" (`core.py:151-153`). With two [[DNa02]] cells and a 20 ms window, one spike is 25 Hz of quantisation noise.
- **Avoid: a default that nobody can state.** flyverse's "raw" is Shiu plus ten additions. The name hides that. Our presets should be named for what they contain (`Model.shiu()` is good).
- **Avoid: the process overhead.** 143 audit files and a 3,600-line notes file are the "text throughput" problem that this project's own `CLAUDE.md` warns about.
- **How our API sits on it.** It could sit on top with `FlyBrain` as a backend behind the prototype's `Brain` handle: `drive` to `set_drive`, `fire` to `set_poisson`, `advance` to `step`, `rate` to group means. The channel layer would then be ours and the kernel theirs. MIT licence permits it. The cost is a PyTorch dependency and no CPU real-time path.
- **What it expresses that ours cannot:** a batch axis; dict-keyed senses (glomeruli); a per-column, four-channel eye; timed pulses; arbitrary selections for stimulation and readout; subsets of the nervous system; checkpoints; partial reset; modules that run inside the tick and feed back; several datasets behind one loader.
- **What ours expresses that theirs cannot:** a per-sense polling period (`every_ms`); pushing one sense from its own thread; per-sink limit and dead band; discrete event callbacks; `stop()` that returns every action to rest; a wiring config; evidence labels on built-in channels.

---

## Across these repositories

**Patterns that recur**

- **No body lets the brain generate the leg rhythm.** flygym: two signed scalars into a coupled-oscillator controller. flybody: a 128 ms path preview into a learned policy, and for flight one frequency scalar into a pattern generator with learned residuals. flyverse-core: named descending rates into a kinematic body, with a gait model used only as a readout. This is independent support for research doc section 7's last paragraph, and it fixes the contract: the brain emits a low-dimensional drive (left and right, signed), the body owns the rhythm.
- **The prototype's `Walk.wheels()` is already that contract.** It is the same two numbers flygym's turning controller takes.
- **Three separate clocks everywhere:** physics at 0.05 to 0.2 ms, control at 0.1 to 10 ms, display at 8 to 40 ms. Each project has one explicit mechanism for consumers slower than the loop (flygym `FrameClock`, flyverse display cadence, flybody control substeps). The prototype has it for senses only.
- **Units are never shared.** flygym uses millimetres, flybody centimetre-gram-second, flyverse metres and hertz. Our signal dataclasses already put units in field names (`roll_rad`, `size_deg`); keep doing that and convert in adapters.
- **Reset is universal** and the prototype lacks it.
- **Honest negative results are where the value is.** flyverse's list of what the raw model does not do, and Connectome-OS's list of disproven optimisations, are more reusable than either project's positive claims.

**Disagreements**

- **Bridging sensor rates:** flygym computes on demand, flybody averages over the control step, flyverse holds the last value. The research doc chose hold-last without noting the alternative.
- **Tick length:** 0.1 ms (flygym examples), 2 ms (flybody walking), 10 ms (flyverse), 20 ms (prototype).
- **Eye:** 721 two-channel ommatidia per eye on an idealised lattice (flygym); 32 x 32 RGB per eye (flybody); 1,466 four-channel columns from the animal's own annotations (flyverse).
- **Does the model steer?** Strandbeest (via the research doc): yes, [[DNa02]] left minus right. flyverse-core: no, [[DNa02]] is silent unless something outside the connectome drives it. The difference is where visual input is injected.
- **Sign of unpredicted and monoamine neurons:** excitatory (Shiu, Strandbeest) or zero (flyverse-core).
- **Step size:** 0.1 ms (Shiu lineage) or 0.5 ms (flyverse-core default).
- **Real-time claims:** Connectome-OS's README implies a fast CPU kernel but gives no whole-brain real-time figure and ships no code; flyverse-core gives measured figures and is below real time on a Mac and near it on an RTX 4090.
