Read-only research over the reference repositories in `.local/reference/`. Nothing was run, built or imported from them. Paths are relative to `.local/reference/` unless they start with `meta/`.

## 0. How to read this

Evidence labels on every claim:

| Label | Meaning |
|---|---|
| **[S]** | Read in source by me |
| **[S*]** | Read in source by a delegated read-only sub-agent; I did not re-open the line myself |
| **[P]** | Stated by the project (README, docs, comments); not verified |
| **[I]** | My inference |

I re-read the files behind the load-bearing claims myself: flybody flight and wingbeat generator, `closed-loop-fly` body, `Lulzx--fly-brain` flight, world and odour model, `flyverse-core` flight, metabolism and leg cycle, `desktop-fly` leg mechanics, and the MaleCNS column spreadsheet.

Three corrections to the brief:

- **`xhoxe2--fly-brain` has one fly, not two.** No social, courtship or pheromone code exists in it [S*]. Two-fly interaction is in `Lulzx--fly-brain` (male and female, up to 12 flies) and `erojasoficial-byte--fly-brain` (`two_flies.py`).
- **No repository contains a measured column-to-viewing-direction eye map.** Every azimuth/elevation in use is engineered from the hex index or a sphere fit (section 3.1).
- **No repository uses Rapier or any Rust physics engine** (grep over `Cargo.toml`, `package.json`, `*.rs`) [S]. The two Rust bodies (`gnat`, `Jhongdlp--FlyBrain`) are hand-written 2D kinematics.

---

## 1. Flight

### 1.1 Who flies, and how

| Project | Dynamics | Controller input | Engineered or connectome |
|---|---|---|---|
| flybody | Wingbeat-resolved. Articulated MuJoCo body, 3 joints per wing, MuJoCo ellipsoid fluid model on each wing | 6 wing torques (residuals) + 1 wingbeat-frequency scalar + head 3 + abdomen 2, from a trained RL policy | No brain. Policy trained to imitate real flight trajectories |
| Lulzx--fly-brain | Stroke-averaged force on a full articulated flybody body in MuJoCo | One scalar `turn` from the brain; everything else from an engineered velocity/height/attitude controller | Flight start, duration, speed, altitude, landing all engineered; only yaw steering is read from descending neurons |
| flyverse-core | Point mass with first-order drag, kinematic attitude | `power` (Hz), `steer_L`, `steer_R` (Hz) from motor-neuron rates; `gf` for take-off | Motor rates from the connectome; all gains hand-set |
| closed-loop-fly | Planar cartoon: yaw, forward speed, sideslip; altitude fixed | left and right wing amplitude 0 to 1 | Turn read from [[DNa02]] (labelled deviation); thrust constant |
| erojasoficial-byte--fly-brain | External force on the FlyGym thorax, orientation locked | Giant Fiber for take-off, P9 for thrust | Engineered; orientation torques "cause spinning" so attitude is frozen |
| fly-brain-minecraft, neurocraft, gnat, desktop-fly | Scripted hover or smoothstep path | mode switch | Engineered animation |
| fly-brain-drone | MuJoCo quadrotor, not a fly | yaw rate; forward on/off | "FORWARD/UP are NOT grounded in any verified pathway" (`src/control/motor_decoder.py:16-20`, via `meta/agent/docs/reference-review/G-games-small.md:46`) |

### 1.2 flybody (the only wingbeat-resolved model)

- **Units and fluid.** Centimetre-gram-second. `timestep 0.0001`, `gravity 0 0 -981`, air `density 0.00128`, `viscosity 0.000185` (`flybody/fruitfly/assets/fruitfly.xml:4`) [S].
- **Flight timing.** Physics 0.05 ms, control 0.2 ms, 4 substeps (`flybody/tasks/constants.py:16-17`) [S]. That is 20,000 physics steps per simulated second.
- **Wing.** Each wing has yaw, roll and pitch hinge joints with ranges -1.5..1.5, -1..1.5 and -1.27..2.92 rad (`fruitfly.xml:59-70`) [S]. The aerodynamic surface is one ellipsoid geom per wing with semi-axes `0.0005 0.0551 0.114` cm (`fruitfly.xml:388`), so the blade is about 2.3 mm long and 1.1 mm wide [I]. The wing's inertial mass is `8e-06` g (`fruitfly.xml:72`) [S].
- **Fluid model.** MuJoCo's ellipsoid model, switched on per wing geom with `fluidcoef = [1.0, 0.5, 1.5, 1.7, 1.0]` (`flybody/tasks/constants.py:28`, `flybody/tasks/base.py:318-322`) [S]. The five coefficients are blunt drag, slender drag, angular drag, Kutta lift and Magnus lift (`flybody/ellipsoid_fluid_model.py:29-38`, `:113-115`) [S]. Force terms: added mass, viscous drag (linear Stokes term plus quadratic term on projected area), Magnus `cross(omega, v)`, Kutta lift from circulation, viscous torque (`:88-195`) [S].
- **Wing actuation.** Gains `[18, 18, 18]`, joint damping 0.007769, stiffness 0.01 (`constants.py:25-27`) [S].
- **Wingbeat pattern generator.** One recorded wing cycle is resampled at 201 frequencies spanning 218 Hz plus or minus 5% (`constants.py:24-30`, `flybody/tasks/pattern_generators.py:74-77`). The policy's one "user action" in [-1, 1] sets `ctrl_freq = 218 * (1 + 0.05 * act)` (`flybody/tasks/flight_imitation.py:150-152`), low-passed with time constant `0.5 / 218` s (`pattern_generators.py:26`, `:183-184`), and a frequency switch preserves phase (`:189-201`) [S]. The policy's six wing outputs are added on top: `action[wings] += (ctrl - qpos)` (`flight_imitation.py:156-158`) [S]. A built-in fallback pattern exists: `yaw = 1.1 sin(x - pi/2) + 0.3`, `roll = 0.25 sin(1.5x) - 0.1`, `pitch = 1.35 sin(x) + 0.8`, described as "not a substitute for a realistic base wing pattern" (`pattern_generators.py:53-58`, `:34-36`) [S].
- **Body in flight.** Legs retracted to spring reference angles and disabled, floor contacts off by default, mouth and antennae off (`base.py:296-312`, `:348-355`) [S]. Body pitch for hover is 47.5 degrees (`constants.py:18`) [S].
- **Tasks.** Imitation of recorded real trajectories with a 5-step preview (`flybody/fly_envs.py:37`); vision-guided flight over sine bumps or through a sine trench with target height 0.5 to 0.8 cm and target speed 20 to 40 cm/s (`flybody/tasks/vision_flight.py:25-26`); episode limits 0.6 s and 0.4 s (`fly_envs.py`, via `meta/.../B-bodies-and-frameworks.md:147`) [S].
- **Guard rails.** Episode ends below 0.2 cm height, above 50 cm/s, above 200 rad/s, or more than 2 cm from the reference (`constants.py:12-13`, `:19`; `flight_imitation.py:203-212`) [S].
- **Observations for flight.** Gyro, accelerometer, velocimeter, gravity direction in body frame, joint positions and velocities, two 32 x 32 RGB eye cameras at 150 degree field of view, plus the task reference (`base.py:45-46`; `meta/.../B-bodies-and-frameworks.md:123-135`) [S].
- **Cost.** No number is given, but 20,000 physics steps per second with an 85-DoF body and a neural policy rules this out for hundreds of flies [I].

### 1.3 Lulzx--fly-brain (stroke-averaged force on an articulated body)

All from `src/sim/flight.js`, which I read in full [S].

- **Lift calibration.** A 50-sample real wing cycle (`WING_CYCLE`, `:8`) is stepped kinematically once; blade-point velocity at 0.6 of the span feeds a quasi-steady blade-element formula; the cycle-mean force at unit amplitude becomes `liftUnit` (`:100-117`).
- **Aerodynamic coefficients** (`:27-35`), angles in degrees:
  - `CL = 0.225 + 1.58 sin(2.13 a - 7.2)`
  - `CD = 1.92 - 1.55 cos(2.04 a - 9.82)`
  - force `= 0.5 * rho * V^2 * area * C`, `rho = 0.00128` g/cm^3, `area = pi * 0.0551 * 0.114` cm^2
  - lift multiplied by 1.6 as a "lumped stand-in" for rotational circulation and added mass, attributed to Dickinson 1999 [P].
- **Force demand** (`:181-184`): `F = m * [kv (vt_x - v_x), kv (vt_y - v_y), g + kv (vt_z - v_z)]`, `kv = 14` 1/s, magnitude capped at `fmax = 2.2` body weights, amplitude `= sqrt(F / liftUnit)` clamped to 0.25..1.8.
- **Velocity target** (`:165-178`): yaw rate `r = 14 * turn`, limit 12 rad/s; cruise speed 9 cm/s with 30% jitter; height target sampled in 0.35..0.75 cm with `kz = 5` 1/s; wind added to ground velocity; a wall closer than 0.45 cm pushes the path away.
- **Attitude** (`:185-195`): bank `= -atan(speed * r / g)` limited to 0.6 rad; cruise pitch 0.35 rad nose-up; PD torque with `kp = 4000` 1/s^2, `kd = 120` 1/s, yaw-rate gain 80 1/s, scaled by the composite inertia tensor. Called a "lumped haltere/steering-muscle attitude moment".
- **Phases** (`:159-162`): climb 250 ms, cruise for a lognormal time (median 1.5 s, log-sd 0.6), land (sink up to 4 cm/s, forward 2 cm/s tapering), touchdown 80 ms of weight transfer, then end.
- **Guards**: speed capped at 40 cm/s and angular speed at 3000 rad/s every step (`:156-157`).
- **Determinism hazard**: the constructor defaults to `rand = Math.random` (`:41`) [S].
- **Take-off triggers** (`src/sim/motor.js:19`, `:30`) [S]: escape = [[DNp01]], at least 4 spikes in 50 ms; loom take-off = [[DNp02]] + [[DNp04]] above 70 Hz and above 3 times a 3 s slow baseline; voluntary take-off from the engineered bout scheduler. Jump program: 30 ms crouch then 20 ms push with the middle legs [S*] (`src/sim/scaffold/plugins/escapeJump.js:13,40-55`).

**What failed here** (`docs/24-flight.md`) [P, read by me]:

- Resolving the stroke inside each physics step "produced violent tumbling"; a degree/radian bug and a reversed drag sign were also present (`:117-123`).
- **Wing motor neurons carry nothing useful.** Power pool 101.7 Hz on the ground, 107.3 Hz in flight; left-right asymmetry against commanded turn `|r| <= 0.14` in every pool (`:62-76`).
- A search over all 480 descending types found [[DNa08]] and DNg02_a as the best wing-biased commands, but in the embodied model those 27 cells fire 2.35 Hz on the ground and 1.98 Hz in flight; 90.4% of drive onto the power pool is nerve-cord interneurons (IN19B043, IN19B067, IN19B040) (`:94-106`).

### 1.4 flyverse-core (the cheapest model that still reads motor neurons)

`flyverse/body.py:442-572`, read in full [S].

- Take-off: smoothed Giant Fiber rate at or above 33 Hz and at least 1 s since landing gives an escape launch at 0.6 m/s pitched 45 degrees; power motor-neuron rate at or above 50 Hz held 0.3 s gives a voluntary launch at 0.2 m/s pitched 30 degrees (constants at `body.py:449-450`, `:463-464`, `:469`, `:478`; logic at `:480-502`).
- In the air: `a_xy = k_thrust * power * forward - 2.5 * v`, `a_z = k_lift * (power - 20) - 3.0 - 2.5 * v_z`, with `k_thrust = 0.8/60` and `k_lift = 1.5/40`. Gravity is deliberately 3 m/s^2 "reduced: a fly's terminal velocity is low".
- Yaw rate `= -k_yaw * (steer_R - steer_L)`, 600 deg/s per 30 Hz, cap 900 deg/s, lag 40 ms. Roll `= -0.12 * yaw_rate + k_roll * (steer_L - steer_R)` clipped at 60 degrees; pitch follows half the flight-path angle; both settle with 120 ms.
- Landing: on the first surface the path crosses; 20% of momentum kept on a flat plane.
- Neuron selectors (`flyverse/motor.py:84-85`, `:116-125`) [S]: power = types matching `^(DLMn|DVMn)`; steering = `superclass vnc_motor`, `subclass wm`, type matching `^(b[123]|i[12]|iii[13]|hg[1-4]|ps[12]|tp[12]|tpn) MN$`, split by side; Giant Fiber = [[DNp01]]; jump muscle = [[TTMn]]; haltere motor = `subclass hm` (16 cells).

### 1.5 closed-loop-fly

`src/world/fly.js:7-33` and `src/motor/wings.js:6-12`, read in full [S].

- `yawRate += (yawTorque - 4 * yawRate) dt`; `speed += (thrust - 1.5 * speed) dt`, clamped 0..6; `sideSpeed += (sideForce - 1.5 * sideSpeed) dt`; roll follows `bank` at rate 8; altitude pinned at 2. Scene units, 1 ms substeps.
- Wings to forces: `thrust = 6 (mean - 0.5)`, `yawTorque = -16 (left - right)`, `bank = -(left - right)`, `sideForce = 8 (left - right)`. The file calls itself "Deliberately a cartoon ... No aerodynamics, no wingbeat CPG".
- Optional wingbeat clock: 200 Hz pulses onto wing steering motor neurons with phases b1 0.0, b2 0.05, b3 0.1, i1 0.5, iii3 0.5, and haltere afferents modulated by `0.1 * yawRate` (`src/motor/wingbeat.js:24-58`, `:77-83`) [S]. Header: "FITTED STAGE: every constant here is hand-set".
- Results already in the earlier review: DNg02 never lateralises; haltere afferents driven by yaw rate produce a spin; a banked eye locks the loop (`meta/.../E-embodied.md:156`, `:171`, `:267`).

### 1.6 Sensors that feed flight

| Sensor | What exists | Verdict |
|---|---|---|
| Halteres | `closed-loop-fly`: yaw rate to 205 afferents, runaway spin. `Lulzx`: `10 * abs(omega)` above 2 rad/s [S*]. `flyverse`: haltere channel proportional to haltere motor rate, Coriolis term "a stop-gap" [S*] | No working haltere loop in any repository |
| Optic flow | HS cells to [[DNa02]] is the one pathway shown to steer (`meta/agent/docs/reference-review.md:205`) | Usable for yaw only |
| Antennae / wind | `Lulzx`: `20 * abs(wind - v)` [S*]; `flyverse`: signed deflection per antenna [S*] | Body-side signal is easy; brain-side effect unproven |
| Ocelli | No sensor model anywhere. `flyverse-core/docs/audits/receptor_sources_central.md:555`: "ocellar photoreceptors are not in the MaleCNS node set" [S] | Cannot be connected |

---

## 2. Walking

### 2.1 How each project turns brain output into leg motion

| Project | Mechanism | Interface | Key parameters |
|---|---|---|---|
| flygym | Six coupled phase oscillators index a spline of one recorded step; position actuators; adhesion off in swing | `descending_signal (2,)` left, right; sign reverses stepping | 12 Hz, coupling 10, convergence 20; 0.1 ms physics (`meta/.../B-bodies-and-frameworks.md:75-88`) |
| Lulzx | Two-harmonic joint oscillator per joint, tripod, on flybody in MuJoCo | `v` in [-0.35, 1], `turn` in [-0.6, 0.6] | 10 Hz, duty 0.676; `freq = 10 * (0.5 + 0.5 min(1, abs(v)))`; stride scaled `1 +/- turn`; pivot mode below `abs(v) = 0.1` [S*] (`src/sim/scaffold/plugins/cpg.js:13-45`, `public/body/gait.json`) |
| webgpu-fly | Sine tripod plus a "kinematic assist" that writes body velocity directly | `walk`, `turn` in [-1, 1] | Without the assist the gait gives 0.07 cm/s and pirouettes [P] (`LIMITATIONS.md:319-344`) |
| flyverse-core | Kinematic body; leg cycle is a read-out only | speed (m/s), yaw rate (rad/s) | baseline 8 mm/s, max 30 mm/s, max yaw 400 deg/s, smoothing 80 ms [S*] (`flyverse/body.py:342-359`) |
| Fly-Brain-AI | flygym CPG | `forward_drive`, `turn_drive`, `step_frequency`, `stance_gain` | amplitude `0.6 + 0.4 fwd` because "no net thrust below" 0.6 [S*] (`bridge/locomotion_bridge.py:65`) |
| erojas, NeuroFly | flygym `HybridTurningController` | left, right drive | NeuroFly steering is mostly hand-coded from the odour field [S*] |
| desktop-fly | Per-leg antagonist muscles, 3 joints per leg, body moved by a rigid fit to stance feet | 6 muscle activations per leg in [0, 1] | 600 Hz substeps (section 2.3) |
| flybody | Trained policy tracking a path preview | 64-step future trajectory | 0.2 ms physics, 2 ms control |
| gnat, minecraft, neurocraft, snedea, neuroterrarium | Point agent with speed and turn rate | forward, turn | section 5 |

Per-muscle driving of an articulated body from leg motor neurons failed where tried: Lulzx's `'connectome'` mode "cannot hold posture" [P] (`docs/19-limitations.md:36`), and desktop-fly states "A straight, symmetric, quantitatively accurate gait has not been established" [P] (`EVALUATION.md:90-91`).

### 2.2 flyverse's leg-cycle laws (best-sourced cheap gait)

`flyverse/body.py:224-300`, read by me [S]:

- Tripod: L1, R2, L3 at phase 0; R1, L2, R3 at phase 0.5.
- [[stance duration|Stance duration]] `tau_st = 0.9328 s * (v / 1 mm/s)^-1.025` (cited to [[DeAngelis 2019]] Fig 1E, R^2 0.59).
- [[swing duration|Swing duration]] constant 30 ms (cited to [[Mendes 2013]]; bracket 30 to 50 ms).
- *Note, 2026-11-17: the two lines above were set against the articles ([[D001 the stepping law of the gait stand-in|vault/decision/D001 the stepping law of the gait stand-in.md]]). The stance law is [[DeAngelis 2019]]'s, for females at 34 °C. The 30 ms swing is not in [[Mendes 2013]], whose fit is 36 ms less 0.13 ms for each mm/s.*
- Step frequency `f = 1 / (tau_st + tau_sw)`; stance fraction floored at 0.5; standing below 0.5 mm/s.
- Stance path `v * tau_st` is about 0.93 mm at every speed.
- Turning: per-leg ground speed `v_i = v +/- yaw_rate * half_width`, `half_width = 1.0 mm`, flagged "APPROXIMATE, not measured".
- Load: body weight shared by stance legs, 2/3 against 1/3 alternating between sides.

Check [I]: at 17.5 mm/s the law gives stance about 50 ms and a step frequency of about 12.6 Hz, which agrees with flygym's 12 Hz default.

### 2.3 desktop-fly's leg mechanics (cheapest model with real per-leg signals)

`desktop-fly/LegDynamics.swift:113-153`, read by me [S]. Header: "reduced articulated-body mechanics, NOT measured fly physics".

- Three joints per leg, each a damped second-order system driven by an antagonist pair:
  - hip: `acc = 300 (protract - retract) - 26 vel - (18 + 12 min(p, r)) angle`
  - elevation: `acc = 800 (lift - depress) - 45 vel - (800 + 120 min(l, d)) (angle - rest) - 80 if grounded`
  - knee: `acc = 1140 (flex - extend) - 36 vel - (240 + 80 min(f, e)) (angle - rest)`
- Ground is a one-sided constraint; the removed acceleration is reported as load.
- Feedback per leg: hip angle and velocity, knee angle and velocity, elevation, contact, load, foot position (`:15-27`).
- Motor mapping from MaleCNS pools: `rate / (rate + 50)` for `coxa_promotor`, `coxa_remotor`, `coxa_anterior_rotator`, `coxa_posterior_rotator`, `trochanter_flexor`, `trochanter_extensor`, `tibia_flexor`, `tibia_extensor` (`desktop-fly/Locomotor.swift:202-213`) [S].
- Body displacement is a weighted rigid fit that keeps stance feet fixed, capped per substep [S*] (`LegDynamics.swift:197-237`).

### 2.4 What a cheap kinematic walker needs to look right [I, from the above]

- Body speed and yaw rate as the authoritative state; feet follow.
- Tripod phases with constant [[swing duration|swing time]] and speed-dependent [[stance duration|stance time]] (2.2).
- Stance feet pinned to the ground in world space, swing feet interpolated to the next footfall; outer legs take longer steps in a turn.
- A pivot-turn mode at near-zero [[walking speed|forward speed]] (Lulzx).
- Response lag of 80 to 150 ms between command and motion.
- Saccade-like turns: 5 to 25 degrees over about 90 ms (section 7).
- Adhesion reduced to a rule: the fly stays on whatever surface it stands on unless it takes off. flyverse does this with axis-aligned faces and had to blend orientation over edges, because "a sudden 90 degree swing over an edge fired the giant fibre" [S*] (`flyverse/body.py:54-61`).

---

## 3. Body sensor models

### 3.1 Compound eye

| Project | Sampling | Count | Field of view | Channels |
|---|---|---|---|---|
| flygym | Render one fisheye camera per eye, pool pixels by an ID map | 721 per eye (lattice of this body, not the animal) | 157 degrees vertical per eye; 512 x 450 px | yellow reads green, pale reads blue [S*] (`src/flygym/assets/model/neuromechfly/vision.yaml:1-8`, `src/flygym/vision/retina.py:205-217`) |
| flybody | Plain RGB camera | 32 x 32 px per eye | 150 degrees | RGB |
| Lulzx | One ray per photoreceptor (`mj_multiRay`), every 10 ms | 4,107 directions | azimuth -10..165, elevation -60..70 degrees | log-luminance, 300 ms adaptation [S*] (`src/sim/senses.js:138-181`) |
| flyverse-core | Ray-traced, 7 rays per ommatidium, Gaussian weights | 875 L + 892 R columns [P] | about 154 x 120 degrees [P] | UV, blue, green, red reflectance [S*] (`flyverse/retina.py:35-56`, `:85-99`) |
| closed-loop-fly | Six 48 x 48 cube faces sampled at column directions | 879 L + 892 R | azimuth 6..159, elevation plus or minus 80 degrees [P] | luminance |
| fly-brain-minecraft | 150 rays per eye, half refreshed per tick; entities painted on | 1,767 columns [P] | fallback -10..155 by -70..80 degrees | luminance [S*] |
| Jhongdlp | Analytic: dark spheres through a Gaussian acceptance function | 721 per eye, 5 degree spacing | | luminance [S*] (`fly/ojo_flyvis.py:39-118`) |

**Column data for retinotopic mapping to MaleCNS:**

- `2025malecns/supplemental_data/optic-column-type-assignments-v1.0.xlsx` has sheets "Right OL" and "Left OL" [S]. I counted 892 right and 880 left column rows, named `ME_R_col_HH_HH` and `ME_L_col_HH_HH`, with columns `column, L1, R7, R7_type, R8, R8_type, aMe12_branch, Tm5a_branch, column_type, Notes` and types pale, yellow, edge, DRA, unclear [S]. This is the only both-eyes column table in the references. It has no viewing directions and nothing for T4/T5, [[LC4]] or [[LPLC2]] [I].
- `male-drosophila-visual-system-connectome-code/results/eyemap/ME_pindata.csv`: 892 right-eye medulla columns as 3D pins in tissue space, hex1 1..36, hex2 1..39; `results/exchange/ME_assigned_columns.csv`: 13,267 rows assigning 15 cell types (L1, L2, L3, L5, C2, C3, [[Mi1]], Mi4, Mi9, T1, Tm1, Tm2, Tm4, Tm9, Tm20) to columns; `params/Pale-Yellow_column-assignment.xlsx` [S*]. Right side only. No hex-to-angle function, no lens or micro-CT eye data [S*].
- neuPrint annotation columns `assignedOlHex1`, `assignedOlHex2` cover both sides for about 12 to 15 medulla types (`meta/agent/docs/reference-review.md:257`).
- Engineered direction rules in use: flyverse `X = h1 - h2/2`, `Y = h2 * sqrt(3)/2`, 4.6 degrees per column, azimuth `+/-(55 - ap)` [S*] (`flyverse/retina.py:141-160`); closed-loop-fly `src/eye/columns.json` with az/el "calibrated from the wiring (T4 Mi9 to Mi4 offsets)" [P]; Lulzx sphere fit to lamina entry points [S*] (`scripts/prep_bodymap.py:103-152`).
- Columns for non-columnar cells: flyverse gives each photoreceptor the column of its strongest hexed partner [S*] (`flyverse/connectome.py:709-742`); Jhongdlp derives T4/T5 columns by averaging synaptic neighbours over 4 rounds [S*] (`fly/ojo.py:108-141`).

**Feature extraction (body-side, before any neuron):**

| Feature | Formula | Source |
|---|---|---|
| Loom, geometric | angular size `theta = 2 atan(r/d)`; expansion by finite difference | minecraft `WorldSenses.java:233-245` [S*] |
| Loom rate | `d theta/dt = 2 r v / d^2` summed over approaching objects | Jhongdlp `engine/src/vision.rs:13-61` [S*] |
| Loom to [[LPLC2]] | `100 Hz * min(1, theta/0.8) * min(1, (d theta/dt)/0.08)` | xhoxe2 `src/finger.ts:94-100` [S*] |
| Loom, temporal contrast | drive only on the rise above a leaky mean: `m = 7/8 m + 1/8 raw` | neurocraft [P] |
| Optic flow | T4/T5 population differences from a fitted network (flyvis) | fly-brain-drone (`meta/.../G-games-small.md:32`) |
| Target bearing | angle and area of a coloured blob | webgpu-fly `src/room.ts:223-258` [S*] |

No repository computes optic flow directly from scene geometry and body velocity, which is the cheap option for a simulator that knows both [I].

### 3.2 Olfaction

| Project | Field | Antenna geometry | Glomeruli |
|---|---|---|---|
| Lulzx | `c = s * exp(-d^2 / 2 sigma^2)`, shifted by `0.5 * wind`; fly odour sigma 0.28 cm, strength 0.9 | actual antenna positions on the body | vinegar: DM1, DM4, VA2, DP1m, DM2, VM2, DL1; banana; CO2: V; geosmin: DA2; pheromone: DA1, VA1v, VA1d (`src/sim/senses.js:5-12`, `:65-83`) [S] |
| flyverse | `1/(1 + (d/0.03 m)^2)` near term plus a downwind Gaussian plume, width `sigma0 + 0.12 x`, puffing at 1.5 s period | 1 mm apart, 0.5 mm forward of the eye | 7 food odours over DM1, DM2, DM3, DM4, VA2, VM2, DC1, DL5, DA4m, VC4, VM7d, DP1m, VM4 (`flyverse/olfaction.py:27-35`, `flyverse/air.py:87-117`) [S] |
| minecraft | `strength * exp(-d / 6 blocks)`; one bearing, sides split later by `1 -/+ 0.3 sin(bearing)` | none | cVA on DA1/DL3 (male), VA1v/VA1d (female) [S*] |
| erojas | `A / (1 + (d / 25 mm)^2)` | plus or minus 2 mm, "deliberately exaggerated" | DM1 attractive, DA2 repulsive [S*] |
| NeuroFly | path-distance field on a 0.5 mm grid, routed around walls | plus or minus 0.5 mm | [S*] |

Receptor-side transfer: Hill function `150 Hz * c^n / (K^n + c^n)` with K 0.25, n 1.4, baseline 6 Hz, divisive normalisation over 600 Hz per antenna (Lulzx `senses.js:13-16`, `:78-82`) [S]; `1 + 150 c / (c + 0.5)` Hz (flyverse parameters at `olfaction.py:38-42` [S], formula at `senses.py:52` [S*]). The DoOR response table (31 odours by 47 glomeruli, normalised 0 to 1) is referenced by `fly_connectome_data_tutorial` but is not in the checkout [S*].

### 3.3 Taste, touch, proprioception, wind, gravity, temperature, sound

| Sense | Body-side definition in use | Source |
|---|---|---|
| Labellar taste | contact when the labellum is within 0.65 mm of the surface over food; sugar, bitter, water concentrations 0..1 | Lulzx `senses.js:87-91` [S*] |
| Leg taste | tarsal tips within 0.5 mm of the ground inside a food disc; scales with number of legs | erojas `gustatory.py:60-140` [S*] |
| Taste classes | sugar, fruit, water, bitter, salty, protein, rotten, male and female pheromone, separate leg and labellum maps | minecraft `entity/TasteTable.java:28-53` [S*] |
| Contact chemistry between flies | pheromone if a claw is within 1.8 mm of another fly | Lulzx `senses.js:108` [S*] |
| Leg touch | onset/offset burst, 15 ms, 180 Hz; self-generated footfall scaled down 85% | Lulzx `senses.js:93-102` [S*]; `meta/agent/docs/reference-review.md:235` |
| Body bristles | per-side contact flag, checked every 10 ms | Lulzx `fly.js:105-114` [S*] |
| Joint angle | Gaussian population code over tibia (-1.35..1.3 rad) and coxa (-0.3..1.7 rad) | Lulzx `senses.js:111-135` [S*] |
| Leg load | `min(200, 3000 * abs(F))` per leg; or 50 Hz per stance leg | Lulzx; flyverse `senses.py:185-233` [S*] |
| Ground contact | 6 flags, force and torque per leg | flygym (`meta/.../B-bodies-and-frameworks.md:48`) |
| Wind | antenna deflection `-(w . fwd + w . left) cos45 / 0.5`; ambient 0.3 m/s meandering plus or minus 20 degrees over 8 s | flyverse `air.py:31-35`, `:121-126` [S*] |
| Angular velocity | gyro, accelerometer, velocimeter at the thorax, mean over the control step | flybody (`meta/.../B-bodies-and-frameworks.md:111`) |
| Gravity | gravity direction in thorax frame, 3-vector | flybody `world_zaxis` |
| Heat | `200 * h` per antenna, fading over 4 mm from a hot patch | Lulzx `senses.js:127` [S*] |
| Sound | `amplitude / (1 + (d / 40 mm)^2)`, Gaussian tuning 200 plus or minus 80 Hz | erojas `somatosensory.py:95-97` [S*] |
| Light level | sky `0.85 * day + 0.05`; block light 0..15 | minecraft, neurocraft [S*] |

Two rate-bridging rules exist: hold last sample, or average over the tick. flybody averages force, touch, gyro and accelerometer over the control step (`meta/.../B-bodies-and-frameworks.md:118`).

---

## 4. Actuator interfaces found

| Actuator | Interface | Neurons read | Source |
|---|---|---|---|
| Walk forward | scalar; mm/s after gain | [[DNg100]], [[DNg97]], [[DNp09]] (weight 1) plus down-weighted others | Lulzx `src/sim/motor.js:14` [S] |
| Turn | scalar, left minus right | [[DNa02]] 1.0, [[DNa01]] 0.6, [[DNp09]] 0.5 | `motor.js:16` [S] |
| Backward | scalar | MDN | `motor.js:15` [S] |
| Halt | mode | DNg60, [[AN19A018]] | function table (`meta/agent/docs/reference-review.md:390`) |
| Escape jump | event; "4 spikes in 50 ms" or 33 Hz smoothed | [[DNp01]] | `motor.js:18,30`; flyverse `body.py:469` [S] |
| Loom take-off | event | [[DNp02]], [[DNp04]] | `motor.js:19` [S] |
| Landing | (no project reads it) | DNp07, DNp10 | function table |
| Flight power | scalar Hz | DLMn, DVMn | flyverse `motor.py:85` [S] |
| Flight steering | left/right Hz | b1-b3, i1-i2, iii1/iii3, hg1-4, ps, tp MNs; or DNg02, [[DNa08]] | flyverse `motor.py:84`; Lulzx `motor.js:28` [S] |
| Wingbeat frequency | [-1, 1], plus or minus 5% of 218 Hz | none (policy) | flybody [S] |
| Proboscis | 0..1 extension | [[MN9]]; or [[MN9]] rostrum, [[MN11D]]/V + MN12D haustellum, MN6-8 labella, MN1-5 retraction | xhoxe2 `src/embodiment.ts:120-128` [S*]; Lulzx `docs/09-bodymap.md:21-24` [S] |
| Ingestion (pump) | 0..1 | pharyngeal pump MNs "grouped separately" | Lulzx `docs/09-bodymap.md:26`; `fly.js:236-246` [S*] |
| Grooming | scalar plus target | DNg07, DNg08, DNg12 (Lulzx); DNg62, DNge078, DNg12_a-h, DNg11 (function table) | `motor.js:17` [S] |
| Courtship song | wing extension side, pulse or sine | [[pIP10]]; [[pMP2]] | `motor.js:20`; `src/sim/song.js:17-26` [S*] |
| Courtship pursuit | scalar | [[DNp13]] | `motor.js:21` [S] |
| Rejection kick (female) | 45 ms hind-leg program | | Lulzx `motor.js:184-191` [S*] |
| Per-leg muscles | 6 x 6 activations in [0, 1] | leg MN pools by muscle name | desktop-fly `Locomotor.swift:202-213` [S] |
| Per-joint muscles | 7 to 8 joints per leg | 439 MNs in 170 muscle groups | Lulzx `docs/09-bodymap.md:6-24` [S] |
| Leg adhesion | 6 x [0, 1] | none (gait phase) | flygym, flybody |
| Head | 3 DoF | none mapped; neck MNs unannotated | flybody; Lulzx `docs/09-bodymap.md:26-27` |
| Abdomen | 2 DoF | none mapped | same |
| Antennae | 6 DoF | antennal MNs | flybody; Lulzx `motor.js:133` [S*] |

Nobody drives head, abdomen or haltere from neurons: MaleCNS v1.0 "does not annotate their muscles" (`Lulzx--fly-brain/docs/09-bodymap.md:26-27`) [S]. 350 of 815 motor neurons have no route to an actuator in the flybody model, 42.4% of motor spikes (`:29-33`) [P].

---

## 5. Environment, timing and performance

### 5.1 Worlds

| Project | Arena | Objects | Food | Threat | Other flies |
|---|---|---|---|---|---|
| Lulzx | circular, radius 2.5 cm, wall 1.2 cm; presets foraging, open field, predator, maze, social, courtship (`src/sim/world.js:4-31`) [S] | box obstacles, hot patch, bitter patch | disc r 0.25 cm, `sugar`, `water`, `amount 5`; vinegar odour sigma 0.9 cm | dark sphere r 0.35 cm; animated on wall-clock time [S*] (`src/arena.js:381-394`) | ellipsoid proxies; seen (albedo 0.08), smelt, touched, tasted by legs; song is produced but "the female does not hear the song" [P] |
| flyverse | room 4 x 4 x 2.6 m, table, lamp | fruit of several sizes, landmarks | fruit spheres; contact within 15 mm | black sphere r 3 cm at 1 m/s | none [S*] (`flyverse/world.py:320-361`) |
| flygym | flat, gapped (1.0 mm blocks, 0.3 mm gaps), blocks (1.3 mm, 0.35 mm high), mixed, tethered (`src/flygym/compose/world/complex_terrain.py:85-157`) [S] | | none in 2.x | none | several named flies per world |
| flybody | flat floor, ball, sine bumps, sine trench | | none | none | none |
| closed-loop-fly | striped drum (30 degree period) re-centred on the fly, checker floor, 46 pillars (`src/world/scene.js`) [S] | | none | sphere r 0.6 at speed 6 from 12 units (`src/world/loom.js:8`) [S] | none |
| erojas | looming arena (sphere r 6 mm at 15 mm/s from 80 mm); procedural 60 mm chunks | visual-only obstacles | sugar and bitter discs | "shadow" sphere | two full MuJoCo flies that render each other [S*] |
| minecraft | open voxel world | blocks | items and blocks with nutrition values | any entity by looming | seen, smelt (cVA), tasted, heard within 3 blocks [S*] |
| gnat, desktop-fly | the desktop; window edges are ledges | | sugar world in the Linux port | cursor | none |

Day/night: only minecraft (sky light) and the desktop pets (circadian table: 1.0 at 8 to 10 h and 17 to 20 h, 0.55 siesta, 0.25 night; `gnat/crates/gnat-body/src/circadian.rs:5-16`) [S*]. Wind fields: only flyverse. No repository has movable objects that the fly pushes, and none has deterministic multi-fly physics [I].

### 5.2 Timing, lockstep and measured speed

| Project | Engine | Physics step | Brain step | Lockstep | Speed |
|---|---|---|---|---|---|
| flygym | MuJoCo; MJWarp on GPU | 0.1 ms | controller every step | caller's loop | about 2x real time CPU, 50x GPU [P] |
| flybody | MuJoCo | 0.2 ms walk, 0.05 ms flight | 2 ms, 0.2 ms | dm_env | not stated |
| Lulzx | MuJoCo-wasm 3.13 | 0.2 ms (rewritten from 0.1) | 2 x 0.5 ms per 1 ms tick; eye every 10 ms | one tick = sense, brain, read-out, 5 physics substeps [S*] (`src/sim/fly.js:140-228`) | 0.2x real time per fly; 12 flies 0.04 to 0.06x [P] |
| flyverse | none (kinematic) | 10 ms | 0.5 ms x 20 | sense, brain, motors, body [S*] | B=16: 8.09 fly-seconds per wall second on one B200 GPU [P] |
| closed-loop-fly | none | 1 ms | 0.1 ms x 160 per 1/60 s frame | scene waits for the worker | 0.16 to 0.20x [P] |
| minecraft | Minecraft | 50 ms | 0.5 ms x 100 | not strict; brain thread phase-locked to wall clock [S*] | 0.8 to 1.5x for up to 4 brains [P] |
| gnat | none | frame, max 50 ms | 1 ms, remainder carried | single thread, seeded RNG [S*] | real time |
| Jhongdlp | none (Rust, `libm` only "la libm de la plataforma difiere entre wasm y x86 y rompe el replay") [S] | 1/60 s | 16.7 ms | | |

The body is never the bottleneck when it is kinematic; it is the whole cost when it is articulated MuJoCo [I]. Each un-disposed Lulzx agent holds about 28 MB of heap [S*].

---

## 6. Internal state

| Project | Variable | Update | Coupling to brain |
|---|---|---|---|
| Lulzx | energy 0..1 | `dE/dt = -(1/240 + abs(v)/180 + 1/40 if flying)`; intake `0.15 * sugar * (0.3 + 0.7 pump)`; heat and zero energy drain health [S*] (`src/sim/fly.js:236-246`) | sugar gain `0.6 + 0.9 (1 - E)`, bitter gain `0.6 + 0.8 E`; hunger `(0.7 - E)/0.6`; AKH (5 s) and insulin (10 s) variables feed [[octopamine]] arousal [S*] |
| flyverse | energy 0..1, start 0.6 | `-(1/300 + 0.15 per metre walked)`; `+1/15` per second feeding; stop at 0.95, resume below 0.7 (`flyverse/body.py:183-216`) [S] | scales an odour-gated upwind program that is off by default |
| minecraft | hunger 0..1 | empties in about 10 minutes; `+0.02 * nutrition` per contact tick | **none**; a design exists: sugar receptor rate `(40 + 160 hunger)` Hz [P] |
| desktop-fly-linux | satiety | `+0.32/s` feeding, `-1/240` per second; stop at 0.75 [S*] | steering gain |
| snedea | hunger, fear, fatigue, curiosity, groom | per 500 ms tick | pulses into a "drive group" of endocrine neurons [S*] |
| gnat | circadian activity, sleep | piecewise table; idle timers | `activity_scale = (1 - 0.35 (1 - circ)) * 0.75 if sleepy`; a raw multiplier "silences the network" [P] |
| barfly | intoxication | `+0.3` per drink, decays over 600 s | scales every [[GABA]] synapse up to 1.7x [S*] |

No repository has a calibrated energy budget, meal size, water balance or starvation death [S*]. Every time constant above is demo-scale; flyverse says so: "a full tank lasts ~4 min of walking, a meal takes ~15 s" [S].

---

## 7. Real-fly numbers quoted with a source

All are [P]: quoted by a repository with a citation; I did not check the papers.

| Quantity | Value | Cited to | Where |
|---|---|---|---|
| Body mass | 0.98 mg | flybody model (Vaxenburg 2024) | `Lulzx--fly-brain/docs/08-body-physics.md:4-5`; minecraft `docs/research/embodied-precedents.md:56-60` |
| Body length, wingspan | 2.97 mm, 6.04 mm | flybody | same |
| Wingbeat frequency | 218 Hz; about 200 Hz | flybody data; Dickinson 1999 | `flybody/tasks/constants.py:24` [S]; `closed-loop-fly/src/motor/wingbeat.js:5` [S] |
| Hover body pitch | 47.5 degrees | flybody | `constants.py:18` [S] |
| Free-flight speed | 30 to 100 cm/s; model targets 20 to 40 cm/s | none given; flybody task | `Lulzx .../flight.js:11`; `vision_flight.py:26` [S] |
| Flight saccade rate | about 500 deg/s | none given | `flight.js:15` [S] |
| Unsteady share of lift | 30 to 40% | Dickinson 1999 | `flight.js:33-34` [S] |
| Jump speed | 0.5 to 1 m/s | none given | `flyverse/body.py:449` [S] |
| Escape jump duration | about 30 ms | Cande 2018 | `fly-brain-minecraft/docs/research/dn-behavior.md:380` [S] |
| [[walking speed\|Walking speed]] | -1.3 to 30.4 mm/s (2.5 to 97.5 percentile), peaks at 0 and about 17.5 mm/s | [[DeAngelis 2019]] | `dn-behavior.md:376` [S] |
| Walking, another data set | median 9.5 Hz stepping, 1.7 cm/s | FlySuite recordings | `Lulzx .../docs/13-gait.md:24` [S] |
| Rotational velocity range | plus or minus 800 deg/s | Rayshubskiy | `dn-behavior.md:377` [S] |
| Descending neuron to behaviour lag | 150 ms | Yang 2024; Rayshubskiy | `dn-behavior.md:378` [S] |
| Walking saccade | mean 15 degrees, 40 to 120 ms (median 90), detection threshold 200 deg/s | Geurten 2014 | `desktop-fly/FlyModel.swift:30-41` [S] |
| [[swing duration\|Swing duration]] | about 30 to 35 ms, constant with speed | [[Mendes 2013]] | `FlyModel.swift:43-46`; `flyverse/body.py:238-242` [S] |
| [[stance duration\|Stance duration]] law | `932.8 ms * (v / 1 mm/s)^-1.025` | [[DeAngelis 2019]] | `flyverse/body.py:237` [S] |
| Song | pulse interval about 35 ms; sine 150 to 160 Hz | von Philipsborn 2011; Arthur 2013 | `dn-behavior.md:381-382` [S] |
| ORN rates | spontaneous 8 to 20 Hz; up to about 250 Hz | Hallem and Carlson | `flyverse/olfaction.py:41-42` [S] |
| Inter-ommatidial angle | 4.6 degrees; "4.5 to 5" | none given | `flyverse/retina.py:16`; `Jhongdlp .../fly/ojo.py:31` [S*] |
| Acceptance angle | 4.5 degrees | none given | `flyverse/retina.py:55` [S*] |
| Medulla columns | 892 right, 880 left (my row count) | MaleCNS supplement | section 3.1 [S] |
| Pale fraction | 0.28 | [[Nern 2025]] code | `male-drosophila-visual-system-connectome-code/src/pale_yellow/plot_pale_yellow.py:59-66` [S*] |

Not found with a citation anywhere: flicker fusion frequency, binocular overlap, male/female ommatidia counts, olfactory detection range, starvation time, meal size.

---

## 8. Licences

| Item | Licence | Evidence |
|---|---|---|
| flybody code and meshes | Apache-2.0, no separate asset licence | `flybody/LICENSE` [S*]; `webgpu-fly/LICENSE-FLYBODY` [S*] |
| flygym / NeuroMechFly code and meshes | Apache-2.0; bundles `assets/model/flybody/` without a notice | `flygym/LICENSE`, `pyproject.toml:22` [S*] |
| flybody wing cycle as used by Lulzx | embedded in MIT code, derived from flybody data | `Lulzx--fly-brain/src/sim/flight.js:7-8` [S]; origin licence [I] |
| MaleCNS-derived data | CC BY 4.0 | `closed-loop-fly/DATA-LICENSE.md` [P] |
| `2025malecns` supplement (column spreadsheet) | **no licence file and none stated** | [S*]; I confirmed no LICENSE in the directory listing [S] |
| Nern optic-lobe code and eye-map CSVs | **GPL-3.0** | `male-drosophila-visual-system-connectome-code/LICENSE` [S*] |
| `fly_connectome_data_tutorial` | MIT code; data CC BY by its creators | [S*] |
| Lulzx, flyverse-core, closed-loop-fly, desktop-fly, gnat, erojas, Jhongdlp, minecraft, neurocraft, neuroterrarium, fly-brain-drone, barfly | MIT code | [S*] |
| xhoxe2, NeuroFly | no licence for own code | [S*] |
| Fly-Brain-AI | README says MIT, no licence file | [S*] |
| FlyWire-derived data | repositories disagree: CC BY-NC 4.0 (desktop-fly, gnat, barfly) against CC BY 4.0 (webgpu-fly, xhoxe2) | [P]; needs checking upstream |

Consequences [I]: the flybody mesh and its wing cycle can be shipped with attribution. Equations and constants from MIT projects can be reused with attribution. Copying the Nern eye-map CSVs or code into the project would bring GPL-3.0 terms; the same column identities are available from the CC BY annotation columns. The column spreadsheet's status should be confirmed before redistribution.

---

## 9. Recommendations

Everything in this section is [I] unless a source is given.

### (a) Reduced-order body model

**State per fly** (about 40 floats): position (3), orientation quaternion, linear velocity (3), angular velocity (3), mode (ground, airborne), surface normal, six leg phases, six stance flags, proboscis extension, wing extension L/R, groom timer, energy.

**Fixed step.** Body step 1 ms (the value both Lulzx and closed-loop-fly settled on); brain steps nested inside it; sensors decimated by integer divisors (eye every 10 ms). All randomness from a per-fly seeded counter-based generator, never wall-clock time. Use `libm`-style software transcendentals if bit-identical replay across machines matters (Jhongdlp's reason).

**Ground mode (kinematic, no rigid-body solver needed):**

1. Targets: `v* = v_max * forward`, `omega* = omega_max * turn`. Start with `v_max = 30 mm/s`, backward limit 0.35 of that, `omega_max = 400 deg/s` (flyverse), real range plus or minus 800 deg/s.
2. Lag: `v += (v* - v) dt / tau`, `tau = 80 ms` for speed and 150 ms for turn.
3. Pose: `heading += omega dt`; `pos += v * forward dt` in the plane of the current surface; collision by capsule against static geometry (this is where Rapier's query pipeline is useful without its solver).
4. Leg cycle from section 2.2: `tau_st = 0.9328 * (v / 1 mm/s)^-1.025` s, swing 30 ms, `f = 1 / (tau_st + tau_sw)`, tripod offsets 0 and 0.5, standing below 0.5 mm/s. Outputs: phase, stance flag, load share per leg.
5. Feet for display and contact: stance feet pinned in world space; swing feet interpolated; per-leg stance speed `v +/- omega * 1 mm`.

**Take-off.** Escape: impulse of 0.6 m/s at 45 degrees elevation, away from the loom side, after a 30 + 20 ms crouch-and-push; refractory 1 s after landing. Voluntary: 0.2 m/s at 30 degrees.

**Airborne mode (stroke-averaged 6-DoF rigid body; this part can sit on Rapier or be integrated by hand):**

- Mass 0.98 mg; weight about 0.96 dyn.
- Wing force along the body's stroke-plane normal: `F = F_hover * (A_L^2 + A_R^2) / 2`, with `A` the stroke amplitude command scaled so `A = 1` is hover, capped at 2.2 body weights (Lulzx).
- Yaw torque proportional to `A_L^2 - A_R^2`; roll and pitch torques from two further commands or from an engineered stabiliser.
- Body drag linear in velocity. Lulzx's velocity loop gain of 14 1/s and flyverse's 2.5 1/s bracket the choice; pick by matching a 20 to 40 cm/s cruise at the 47.5 degree hover pitch tilting forward.
- Stabiliser (explicitly engineered "haltere reflex"): PD on roll and pitch toward a bank target `-atan(v * r / g)`, limit 0.6 rad.
- Landing: automatic on contact with speed below a threshold; 80 ms weight transfer.
- Guards: speed and angular speed caps, non-finite check, reset signal to the controller.

If a physically derived `F_hover` is wanted, the blade-element formulas in section 1.3 with the flybody wing geometry give it once, offline. A wingbeat-resolved model is not affordable: 20,000 steps per second per fly.

### (b) Proposed channel lists

**Sensor channels**

| Channel | Shape | Unit, range | Rate |
|---|---|---|---|
| `eye_radiance` | 2 eyes x columns (892 R, 880 L) x 3 (UV, blue, green) | relative radiance 0..1 | 100 Hz |
| `eye_mean_luminance` | 2 | 0..1 | 100 Hz |
| `flow_yaw`, `flow_pitch`, `flow_roll`, `flow_forward`, `flow_side`, `flow_lift` | 2 each (per eye) | rad/s of image motion | 100 Hz |
| `loom_size`, `loom_expansion`, `loom_azimuth`, `loom_elevation` | 2 each | rad, rad/s, rad, rad | 100 Hz |
| `target_azimuth`, `target_elevation`, `target_size`, `target_speed` | 2 each | rad, rad, rad, rad/s | 100 Hz |
| `odor` | 2 antennae x glomeruli (54 types) | concentration 0..1 | 100 Hz |
| `co2` | 2 | 0..1 | 100 Hz |
| `taste_labellum` | 5 (sugar, bitter, water, low salt, high salt) | 0..1 | 1 kHz, mean over tick |
| `taste_leg` | 6 legs x 4 (sugar, bitter, water, pheromone) | 0..1 | 1 kHz, mean |
| `leg_contact` | 6 | fraction of tick in contact, 0..1 | 1 kHz, mean |
| `leg_load` | 6 | body weights, 0..1 | 1 kHz, mean |
| `leg_phase` | 6 | cycle fraction 0..1 | 1 kHz |
| `leg_joint_angle`, `leg_joint_velocity` | 6 x 3 each | rad, rad/s | 1 kHz |
| `body_touch` | 8 (head L/R, thorax L/R, abdomen L/R, wing L/R) | 0..1 | 1 kHz, mean |
| `antenna_deflection` | 2 | signed, -1..1 (from relative airflow, m/s) | 1 kHz |
| `sound` | 2 antennae x 2 bands (pulse about 200 to 250 Hz, sine about 150 Hz) | 0..1 | 100 Hz |
| `angular_velocity` | 3 (body frame) | rad/s | 1 kHz, mean |
| `linear_acceleration` | 3 | m/s^2 | 1 kHz, mean |
| `gravity_direction` | 3 | unit vector, body frame | 1 kHz |
| `airspeed` | 1 | m/s | 1 kHz |
| `temperature` | 2 antennae | degrees C | 100 Hz |
| `humidity` | 1 | 0..1 | 100 Hz |
| `noxious` | 2 | 0..1 (heat, damage) | 1 kHz |
| `wing_state` | 1 | 0 folded, 1 beating | 1 kHz |
| `energy`, `water`, `crop_fill` | 1 each | 0..1 | 10 Hz |
| `time_of_day` | 1 | 0..1 | 1 Hz |

**Actuator channels**

| Channel | Range | Meaning | Candidate neurons (from sources above) |
|---|---|---|---|
| `walk_forward` | -1..1 | fraction of 30 mm/s | [[DNg100]], [[DNg97]], [[DNp09]]; MDN for negative |
| `walk_turn` | -1..1 | fraction of max yaw rate | [[DNa02]], [[DNa01]], [[DNg13]] |
| `walk_halt` | 0..1 | brake | DNg60, [[AN19A018]] |
| `jump` | event | escape launch | [[DNp01]] |
| `takeoff` | event | voluntary or loom take-off | [[DNp02]], [[DNp04]] |
| `land` | event | begin descent | DNp07, DNp10 |
| `wing_amplitude_l`, `wing_amplitude_r` | 0..1.8 | stroke amplitude, 1 = hover | DNg02 types, [[DNa08]]; or steering MNs |
| `wing_frequency` | -1..1 | plus or minus 5% of 218 Hz | power MNs (DLMn, DVMn) |
| `flight_pitch`, `flight_roll` | -1..1 | attitude targets | none established |
| `proboscis_extend` | 0..1 | | [[MN9]] (and MN11, MN12 groups) |
| `ingest` | 0..1 | pump rate | pharyngeal pump MNs |
| `groom_antenna`, `groom_head`, `groom_front_legs`, `groom_abdomen`, `groom_wings` | 0..1 each | scripted program strength | DNg62, DNge078, DNg12 types, DNg11 |
| `wing_extend_l`, `wing_extend_r` | 0..1 | courtship posture | [[pIP10]], [[pMP2]] |
| `song_pulse`, `song_sine` | 0..1 | sound emitted | same |
| `abdomen_bend` | -1..1 | | none mapped |
| `head_yaw`, `head_pitch`, `head_roll` | -1..1 | gaze | none mapped (DNp20 noted for head roll/pitch) |
| `antenna_l`, `antenna_r` | -1..1 | active positioning | antennal MNs |
| `leg_kick` | event | rejection | none mapped |
| optional `leg_muscle` | 6 x 6, 0..1 | protract, retract, lift, depress, flex, extend | leg MN pools by muscle name |

That is about 26 scalar actuator channels plus the optional 36, and about 20 sensor groups. For the evolutionary search, each channel needs a stable integer index and declared shape; the earlier review asked for the same thing (`meta/agent/docs/reference-review.md:400-401`).

### (c) Environment features, ordered by value

1. Flat arena with walls and static box/cylinder obstacles; capsule collision; seeded layout.
2. Looming object on a scripted, simulation-time trajectory (the single best-validated stimulus-response pair).
3. Food patches with sugar, bitter and water content, a finite amount that depletes, and an odour source attached.
4. Odour field: Gaussian or inverse-square near term plus an optional downwind plume; sampled at two antenna points 1 mm apart.
5. Energy state and feeding that refills it.
6. Other flies as capsule bodies: visible as dark targets, pheromone odour, contact chemistry, touch. Each is the same body model, so hundreds are cheap.
7. Light: one directional sun plus ambient level, with day/night as a slow scalar.
8. Surfaces to stand on at any orientation (walls, ceiling, object tops) with take-off and landing between them.
9. Wind: uniform vector with slow meander; it advects the plume, deflects antennae and adds to flight ground velocity.
10. Movable objects (user drags or drops; light objects pushed by contact).
11. Heat and humidity fields; hot patches that cause damage.
12. Sound: song from other flies with distance fall-off.
13. Uneven terrain (blocks and gaps at the 0.3 to 1.3 mm scale used by flygym).

### (d) What must be labelled as engineered

- Gait rhythm, leg coordination and [[foot placement]] (no rhythm generator in the model).
- All flight: force law, attitude stabiliser, flight duration, cruise speed and altitude, landing sequence. The wing motor pools do not distinguish flight from standing.
- The viewing direction of every eye column.
- Optic flow, loom and small-target features, and their injection at motion or loom cells rather than photoreceptors.
- Reafference suppression (footfall touch scaled down during stepping; self-motion removed from flow).
- The odour-to-glomerulus table and receptor transfer functions.
- Hunger coupling (a gain on sugar receptors or a bias on named cells).
- Every gain, threshold and time constant between a firing rate and a body command, including the baseline subtraction and left/right bias removal.
- Jump direction (the Giant Fiber carries none).
- Head, abdomen and haltere movement (no annotated muscles).

### (e) Risks and open questions

- **The body may be driven mostly by engineered layers.** Lulzx measured that descending walking and flight commands barely change with behaviour. An evolutionary search over wiring could exploit standing background activity instead of sensory-driven signals; controls with shuffled wiring are needed.
- **Positive feedback from body senses.** Haltere and proprioceptor loops ran away in several projects. Body sensors that report self-motion should default to off or to a reafference-cancelled form.
- **Eye geometry is unvalidated.** Three engineered mappings exist and they disagree on field of view (154 x 120, 175 x 130, 153 x 160 degrees). Left column counts also disagree: 880 (spreadsheet), 879 (closed-loop-fly), 875 (flyverse).
- **Rapier's role.** A kinematic ground mode needs only collision queries. Whether Rapier's solver is deterministic across platforms and thread counts in the configuration chosen needs a test before hundreds of flies depend on it.
- **Scale of the world.** Repositories use cm-g-s (flybody), mm (flygym), metres (flyverse). Millimetre-scale bodies in SI units give very small masses and inertias; pick units so numbers stay near 1.
- **Flight parameter choice.** Two drag regimes exist (2.5 and 14 1/s) and neither is fitted to data. Which real-flight data to match (speed, saccade rate, bank angle) is open.
- **Demo-scale internal state.** Every energy time constant is minutes; real starvation is far slower. Decide whether simulated time is compressed.
- **Song has no receiver.** No project closes the loop from emitted song to the auditory cells of another fly.
- **Licence checks.** The column spreadsheet has no stated licence; the Nern eye-map files are GPL-3.0.
- **Channel count against search space.** About 2,600 eye columns by 3 channels dominate the sensor list. The search probably needs the derived visual features rather than raw columns.
