Repositories reviewed (all under `.local/reference/`): `desktop-fly`, `desktop-fly-linux`, `snedea--flybrain`, `neuroterrarium`, `barfly`, `fault-lines`, `price-of-thought`.

Method: code was read, nothing was run. `[code]` means I read the code (or a data file the code produced and that is committed) that does it. `[claim]` means prose only; measured numbers quoted from a README or evaluation file are `[claim]` even when the code that would produce them was read, because I did not run it.

What each one turned out to be:

| Repository | What it really is | Dataset | Useful to us |
|---|---|---|---|
| desktop-fly | Desktop pet. 668-neuron FlyWire escape/steering circuit feeding a 1,045-neuron MaleCNS leg circuit that drives 6 articulated legs with feedback | FlyWire v783 + MaleCNS v1.0 subgraphs | High: the only project here that reads leg motor neurons per muscle |
| desktop-fly-linux | Python port of desktop-fly from before the MaleCNS release, plus a sugar/satiety feature | FlyWire v783 subgraph only | Low, except the satiety design and a flakiness measurement |
| snedea--flybrain | Browser pet with five hand-written drives and an LLM caretaker. The "139k LIF" is not Shiu and its motor groups are empty | FlyWire v783 | Medium: internal-state design, and a cautionary failure |
| neuroterrarium | 48-neuron synthetic toy in a 3D terrarium, plus a separate 51-neuron MaleCNS giant-fibre microcircuit that never drives the body | synthetic; MaleCNS v1.0 (51 bodies) | Medium: controls, replay, provenance labels, negative result |
| barfly | Full Shiu model in the browser (sugar to proboscis, looming to giant fibre) with an LLM persona on top | FlyWire v783, full | High: a clean, exact Shiu kernel with a lazy-update trick, and parameter-sensitivity numbers |
| fault-lines | Graph-theory study: how fast sensory-to-motor routing collapses when cell types are removed. No dynamics | MaleCNS v1.0 (neuPrint) | Medium: MaleCNS annotation vocabulary and counts, rewiring null, limits of structural claims |
| price-of-thought | Graph-theory study of wiring length and the neck connective. No dynamics, nothing about compute or energy cost of the model | MaleCNS v1.0 (neuPrint) | Low |

Neither `fault-lines` nor `price-of-thought` analyses the Shiu model, its failure modes or its compute cost. They analyse the wiring diagram as a static graph.

---

## desktop-fly

What it is: a macOS (Swift/SceneKit) desktop pet with an Electron port in `windows/`. Two separate small LIF simulations: a 668-neuron FlyWire v783 circuit (looming detectors, giant fibre, steering, walking, grooming, backward-walking descending neurons and their 330 strongest partners), and a 1,045-neuron MaleCNS v1.0 leg circuit (16 descending, 622 interneurons, 220 leg motor, 153 leg sensory, 34 ascending). Neither is the Shiu model: 1 ms step, dimensionless voltage, hand-set gains. Code MIT; FlyWire-derived data CC BY-NC 4.0; MaleCNS-derived data CC BY 4.0. One release commit, largely AI-written (the repo ships its own agent notes), with unusually careful provenance and limits.

### The questions asked

**Which motor neurons.** 220 MaleCNS leg motor neurons of ten named types, selected by this exact filter `[code etl_malecns.py:106-111]`:

```
superclass == "vnc_motor"  AND  subclass in {fl, ml, hl}  AND  somaSide in {L, R}  AND  type in MOTOR_CHANNEL
```

| MaleCNS `type` | Channel | Cells in extract |
|---|---|---|
| `Ti flexor MN` | tibia_flexor | 37 |
| `Acc. ti flexor MN` | tibia_flexor | 47 |
| `Ti extensor MN` | tibia_extensor | 12 |
| `Tr flexor MN` | trochanter_flexor | 35 |
| `Acc. tr flexor MN` | trochanter_flexor | 22 |
| `Tr extensor MN` | trochanter_extensor | 11 |
| `Tergopleural/Pleural promotor MN` | coxa_promotor | 8 (front legs only) |
| `Pleural remotor/abductor MN` | coxa_remotor | 14 |
| `Sternal anterior rotator MN` | coxa_anterior_rotator | 12 |
| `Sternal posterior rotator MN` | coxa_posterior_rotator | 22 |

Type-to-channel map: `[code etl_malecns.py:36-47]`. Counts: `[code data/locomotor_circuit.json, counted with jq]`. Per leg and channel the pools are small and uneven: 2 cells for most extensor and rotator channels (1 for left-hind trochanter extensor), 9 to 17 for flexors `[code data/locomotor_report.json motorCoverage]`. Leg motor types that exist in MaleCNS but are left out because no actuator was assigned: `Fe reductor MN`, `Ta depressor MN`, `Ta levator MN`, `Sternotrochanter MN`, `Tergotr. MN`, `Sternal adductor MN`, `ltm*` (these names appear in `fault-lines/results/sensory_motor_sets.md`).

**How they are grouped.**

- Leg: `subclass` `fl`/`ml`/`hl` gives front/middle/hind, `somaSide` gives the side. Leg index = `{fl:0, ml:2, hl:4}[subclass] + (somaSide == "L")`, so the order is RF, LF, RM, LM, RH, LH `[code etl_malecns.py:33-34, 110]`.
- Muscle: the literal `type` string, as in the table. The interpretation (sternal rotators move the coxa forward/back, trochanter flexor/extensor lift/lower the leg) is cited to the [[Azevedo 2024|Azevedo et al. 2024]] supplement `[claim data/LOCOMOTOR_PROVENANCE.md:41-52]`.
- Main and accessory motor neurons of one muscle are pooled with equal weight `[code Locomotor.swift:116-118]`; the author lists this as a limitation `[claim EVALUATION.md:184-186]`.
- The repo's rule, worth adopting: never infer side, leg or function from body-ID parity or connectivity `[claim CLAUDE.md, "MaleCNS data and model boundaries"]`.

**How activity becomes leg motion.**

1. Per-neuron rate: exponential trace with 10 ms time constant; each spike adds 95.16 (so the trace reads in Hz) `[code Locomotor.swift:176, 189]`.
2. Per leg and channel: mean rate over the pool, then a saturating map `activity = rate / (rate + 50)`, giving 0 to 1 with half-activation at 50 Hz `[code Locomotor.swift:203-207]`.
3. Six commands per leg: `protract = max(coxa_promotor, coxa_anterior_rotator)`, `retract = max(coxa_remotor, coxa_posterior_rotator)`, `lift = trochanter_flexor`, `depress = trochanter_extensor`, `flex = tibia_flexor`, `extend = tibia_extensor` `[code Locomotor.swift:208-212]`.
4. Three joints per leg, each a damped spring driven by the antagonist difference; co-contraction adds stiffness instead of motion `[code LegDynamics.swift:115-138]`:
   - hip yaw: `a = 300(p - r) - 26 v - (18 + 12 min(p,r)) angle`, limit ±0.65 rad
   - elevation: `a = 800(l - d) - 45 v - (800 + 120 min(l,d))(angle - rest) - 80 if grounded`, range -0.25 to 1.35 rad
   - knee: `a = 1140(f - e) - 36 v - (240 + 80 min(f,e))(angle - 0.95)`, range 0.15 to 1.80 rad
5. Ground: a foot below zero height is projected back up, and the correction gives a load estimate `[code LegDynamics.swift:140-153]`.
6. Body motion is not commanded. It is the rigid displacement and yaw that keeps the loaded feet still, load-weighted, with at least 2 supporting feet required, clamped to 150 units/s and 5 rad/s `[code LegDynamics.swift:197-238]`. A test asserts that zero motor commands give zero displacement even when the old speed and turn signals are non-zero `[code LocomotorTests.swift:160-168]`.
7. Rates: closed loop at a fixed 120 Hz, neurons at 1 ms, mechanics at 1/600 s `[code Sim.swift:58-69; LegDynamics.swift:163]`.

Feedback into the cord (per leg, sensory neurons pooled because MaleCNS gives no joint or direction tuning) `[code Locomotor.swift:150-166]`:

- campaniform: `min(1, 6 × load)` when the foot is in contact
- hair plate: `min(1, |hipAngle|/0.65 + |elevationVelocity|/20)`
- chordotonal and unspecified proprioceptive: `min(1, |kneeVel|/20 + |hipVel|/16 + 0.35 |kneeAngle - 0.95|)`
- each multiplied by 0.10 and added to the voltage every millisecond

**Behavioural states.** Five: `walking, idle, grooming, flying, sleeping` `[code FlyModel.swift:356]`. Selection is a hand-written state machine reading population rates `[code FlyModel.swift:652-714]`:

| Transition | Rule |
|---|---|
| any to flying (escape) | a giant-fibre spike was latched since the last tick, and a 2 s cooldown has expired |
| to sleeping | external flag: user idle > 600 s at night (22:00 to 06:00) or > 1800 s any time `[code main.swift:1003-1007]`. Not neural |
| sleeping to grooming | flag cleared |
| to "nervous dart" | looming-detector rate / 80 Hz > 0.40, 1.2 s cooldown |
| to grooming / out | DNg11 rate / 8 Hz > 0.5 and nervous < 0.3 and state age > 0.4 s; leaves at < 0.3 and age > 0.6 s |
| idle to walking / back | [[DNp09]] rate / 10 Hz > 0.22 and age > 0.4 s; leaves at < 0.08 and age > 0.5 s |
| backward walk | MDN rate > 8 Hz starts a 0.5 s backward timer |
| walking to flying (spontaneous) | per-second chance 0.6 when whole-population rate / 20 Hz > 0.5, else 0.005 |

Flight, grooming and sleep are scripted animations `[claim EVALUATION.md:188-190]`.

**"Smooth state transitions".** Pure animation engineering, no neural content `[claim EVALUATION.md:138-177]`:

- Scripted poses blend from the currently displayed pose over 0.18 s with a smoothstep, and a new transition restarts the blend from wherever the legs are `[code FlyModel.swift:832-842]`.
- When motor-neuron control resumes, the physics adopts the displayed joint angles and observed velocities and clears stale loads, instead of restoring its own old state `[code LegDynamics.swift:92-110, 183-195; FlyModel.swift:532-537]`.
- Heading changes go through a rate- and acceleration-limited turn: `desired = clamp(16 × error, ±8 rad/s)`, acceleration limit 60 rad/s² `[code FlyModel.swift:522-530]`.
- Landing settles by exponential decay of altitude and lands only below 0.003 `[code FlyModel.swift:786-799]`.
- Tested with per-tick continuity bounds: 0.35 rad per joint, 3 units per toe, 0.18 rad heading, 0.08 rad pitch `[code LocomotorTests.swift:201-304]`.

The lesson for us is the hand-over problem: when control of an actuator passes between the brain and a scripted or safety controller, the receiving side must start from the actuator's real state.

**Does any rhythm come from the connectome?** Partly, and only with engineered help.

- There is no oscillator, gait phase or target velocity in the MaleCNS path. The step function has a tonic baseline, synaptic input, descending drive, sensory drive and adaptation, nothing periodic `[code Locomotor.swift:143-200]`; comments say so at `:147, :182-183`.
- With constant bilateral [[DNp09]] drive it reports repeated stepping: contact onsets per leg over 5 s of RF/LF/RM/LM/RH/LH = 20/22/19/11/16/14, forward displacement 10.64 units in 8 s `[claim EVALUATION.md:73-74]`.
- What makes that possible is not in Shiu: 200 ms spike-frequency adaptation, input-normalised weights, a longer inhibitory time constant, and a mechanical body that returns contact and joint feedback.
- Feedback is not what generates it: opening the loop changes motor spikes only from 12,868 to 13,605 `[claim EVALUATION.md:79]`.
- It is not a gait. Leg step counts differ by a factor of two, tonic drive gives a yaw drift of -1.25 rad, and the author states that "a straight, symmetric, quantitatively accurate animal gait has not been established" `[claim EVALUATION.md:77, 88-90]`.
- The older FlyWire-only path is the opposite: legs follow a scripted tripod phase and that same phase is fed back to ascending neurons as a sinusoid `[code FlyModel.swift:843-860; Sim.swift:363-368]`.
- The extractor has an optional "upstream closure" switch described as adding real upstream cells "rather than inventing oscillator connections" `[code etl_malecns.py:190-211]`, which suggests the default subgraph was not enough on its own; no result is recorded.

### Sensory and motor channels

| Sense | Population (selector, count) | Signal | Evidence |
|---|---|---|---|
| Looming (cursor, new windows) | FlyWire `primary_type` [[LC4]] (104) + [[LPLC2]] (210), split left/right by `side` | `loom = clamp(6 × approach/dist, 0, 1) × clamp(1 - dist/800, 0, 1) + 0.5 × clamp((130 - dist)/130, 0, 1)`; per eye × `clamp(0.5 ± 0.5 × cross, 0.12, 1)`; added to voltage as `loom × 0.30` per ms (threshold 1) | `[code main.swift:811-852; Sim.swift:213, 360-361]` |
| Air puff / substrate tap (fast cursor, typing, click) | 16 strongest FlyWire `super_class == sensory` partners of the core cells (the Linux port says they are all mechanosensory) | `puff × 0.12` per ms; a click gives `0.15 + 0.35 × strength` for 130 ms | `[code Sim.swift:370; main.swift:797-806, 886]` |
| Gait proprioception (legacy path) | 24 to 27 strongest FlyWire `ascending` partners | `gaitDrive × 0.09 × (0.5 + 0.5 sin(phase + offset))` | `[code Sim.swift:363-368]` |
| [[leg proprioception\|Leg proprioception]] and load (MaleCNS path) | `superclass == vnc_sensory`, `class == mechanosensory_proprioceptive`, `entryNerve` in {ProLN, MesoLN, MetaLN}, `rootSide` in {L, R}, `subclass` in {chordotonal organ, campaniform sensilla, hair plate, leg}; top 10 per leg and kind by contacts onto the circuit; 153 kept (53 chordotonal, 41 hair plate, 9 campaniform, 50 unspecified) | formulas above × 0.10 per ms | `[code etl_malecns.py:112-118, 171-177; Locomotor.swift:150-166]` |
| Circadian level, sleep (not a sense) | all neurons | baseline and noise × `(1 - 0.35(1 - activity)) × (0.75 if sleepy)`; sensory input × 0.55 when sleepy | `[code main.swift:894-895; Environment.swift:72-80]` |
| "Temperature" (CPU thermal state) | none | scales mechanical time by 1.0 to 1.5 | `[code Environment.swift:91-98; FlyModel.swift:575-579]` |

| Action | Population | Decoder | Evidence |
|---|---|---|---|
| Escape (event) | [[DNp01]], 2 cells | latched if any spike in the tick; consumed once; 2 s cooldown in the body | `[code Sim.swift:329-331, 408; FlyModel.swift:654, 486]` |
| Turn | [[DNa01]] + [[DNa02]] pooled per side (2 + 2) | `turn = clamp(0.04 × ((L - R) - baseline), ±1)` rad/s, baseline follows `L - R` with an 8 s time constant; rates are 120 ms exponential averages | `[code main.swift:658-669; Sim.swift:214, 414-415]` |
| Walk drive | [[DNp09]] (2) | `clamp(rate / 10 Hz, 0, 1.3)`, hysteresis 0.22 / 0.08 | `[code main.swift:671; FlyModel.swift:688-694]` |
| Backward | MDN (4) | rate > 8 Hz | `[code main.swift:670]` |
| Groom | DNg11 (6) | rate / 8 Hz, hysteresis 0.5 / 0.3 | `[code main.swift:672; FlyModel.swift:680-686]` |
| Wing effort | [[DNp02]], [[DNp04]], DNp11 (6) | `clamp(rate / 10, 0, 1.3)` | `[code main.swift:673]` |
| Arousal | whole circuit | `clamp(rate / 20, 0, 1)` | `[code main.swift:674]` |
| Leg muscles ×6 legs | 220 MaleCNS leg motor neurons | see above | `[code Locomotor.swift:202-213]` |

Brain-to-cord bridge, since the two circuits come from different animals: each FlyWire descending group's rate (by exact type and side, [[DNa01]] and [[DNa02]] kept separate) is copied as current onto the same-named MaleCNS cells, `drive = min(0.35, 0.004 × rate)` per ms `[code Sim.swift:285-301, 422-431; Locomotor.swift:124-128]`.

### Missed

- **Per-leg muscle output and per-leg feedback.** Our `walk` is forward/turn and `body_map` is display only. This project has a typed pair we lack: `LegMotorCommand {protract, retract, lift, depress, flex, extend}` out and `LegFeedback {hipAngle, hipVelocity, kneeAngle, kneeVelocity, elevationAngle, elevationVelocity, contact, load}` in, six of each `[code LegDynamics.swift:6-27]`. A hexapod user would want a `legs` action and a `leg_state` sense of this shape. Our `leg_speed` (one scalar per side to "leg chordotonal") is much coarser.
- **Load/contact as its own sense** (campaniform sensilla), separate from joint motion (chordotonal, hair plate).
- **Grooming, backward walking as a discrete burst, wing/flight effort, arousal** as actions. We have no grooming or flight channel.
- **Touch/wind** as a sense.
- **Timed stimulation.** `stimulate(indices, strength, durationMs)` expires on its own and is thread-safe through a pending list merged at the next step `[code Sim.swift:222-233, 336-343]`. Our `drive` holds until replaced, so a pulse needs user bookkeeping.
- **Run-time lesion switches** kept as first-class diagnostics: `silenced` set, `synapsesEnabled`, `feedbackEnabled` `[code Locomotor.swift:71-74]`. Our `silence` exists; "cut all synapses" and "open the feedback loop" do not.
- **Falling behind real time.** Elapsed time per frame is capped (0.05 s, then 0.1 s in the clock) and at most 50 ms of neural time is run per tick; the rest is dropped `[code main.swift:871, 898; Sim.swift:63]`. A concrete answer to open question 7: drop time, never spiral.
- **Deterministic test mode.** Named seeds per test with the same generator on both platforms; normal runs stay random `[code Sim.swift:11-54]`.
- **Spike stream for display**, sampled to about 12 spikes per step under load and capped at 256 queued `[code Sim.swift:127-140, 434-441]`.
- **Several flies.** Only fly 1 has a brain; extra flies use scripted behaviour `[code main.swift:908-911]`. Nobody here runs several brains.

### Misunderstandings

- **`superclass = motor` is not a MaleCNS value.** Our `MOTOR = Population("motor neurons", "superclass = motor", 815)` needs `superclass in (vnc_motor, cb_motor)`; descending is `descending_neuron`; leg sensory is `vnc_sensory` `[code etl_malecns.py:104-119]`. See `fault-lines` below for the full vocabulary and counts.
- **Sensory neurons have no `somaSide`.** Side comes from `rootSide`, and leg from `entryNerve` (`ProLN`, `MesoLN`, `MetaLN`) `[code etl_malecns.py:112-117, 231]`. Our `side=` argument on `LEG_CHORDOTONAL` needs this.
- **"Femoral chordotonal organ afferents" cannot be selected as such.** MaleCNS annotates receptor class (`subclass == "chordotonal organ"`) but not which joint or direction a cell encodes; the extract sets `sensoryJoint` and `sensoryDirection` to null `[code etl_malecns.py:238; claim data/LOCOMOTOR_PROVENANCE.md:67-73]`. Any mapping from "wheel speed" to these cells is an assumption about tuning.
- **"The model produces no gait rhythm" (research doc 5.5, 7) is model-dependent.** True for plain Shiu on leg motor pools as Strandbeest reports. With adaptation and a body in the loop, this project gets sustained (irregular) stepping from a 1,045-neuron subgraph. The research doc's advice that legged robots get high-level commands only is still the safe default, but "no rhythm" should be stated as "no rhythm without adaptation and mechanical feedback, and no validated gait with them".
- **Turn baseline time constant.** Research doc 7 says 4 to 5 s. This project uses 8 s on the left-minus-right difference (not on each rate) `[code main.swift:662-665]`.
- **FlyWire licence.** Research doc 3.2 and 14 say "described as CC-BY by third parties". This repo, its Linux port and barfly all state CC BY-NC 4.0 for FlyWire-derived data `[claim data/DATA_LICENSE.md:6-10; barfly README]`. Still third-party, but three against two, and it matters for shipping a prebuilt FlyWire graph.
- **Modulatory and unknown transmitters.** The MaleCNS path gives them weight zero and keeps the edge; 113 edges / 1,448 contacts, 93 neurons "unclear" `[code etl_malecns.py:54-57, 250; data/locomotor_report.json]`. The FlyWire path gives [[dopamine]], [[serotonin]] and [[octopamine]] +0.5 and unknown +1 `[code etl.py:36, 128-131]`. Shiu's policy (all excitatory) is one of at least three in use; our `Model.sign_overrides` cannot express "zero".

### Details

- **MaleCNS weights table size.** The minconf-0.5 weights file has 151,856,684 body-pair rows and 311,833,243 contacts, most of them fragments; the annotation table has 211,577 rows `[code data/locomotor_report.json]`. The research doc's 25.6 M connections is what remains after filtering to annotated neurons. Column names: `body_pre`, `body_post`, `weight`; annotations keyed by `bodyId`; transmitters keyed by `body` with `consensus_nt` `[code etl_malecns.py:101-103, 129-133]`.
- **Streaming read.** The 1.1 GB Feather file is memory-mapped and read record batch by record batch, filtering with `pyarrow.compute.index_in`, so memory stays bounded `[code etl_malecns.py:125-140]`.
- **Subgraph selection** `[code etl_malecns.py:137-189]`: edges with ≥ 5 contacts; descending types `DNa01, DNa02, DNp09, MDN, DNg11` (2, 2, 2, 4, 6 cells); interneurons at most two hops from those; the 12 strongest inputs per leg and channel, the 6 strongest targets per descending cell; 10 sensors per leg and kind; 4 ascending cells per descending cell that close a real loop. Ties broken by body ID so the output is byte-reproducible.
- **Coverage is low.** The kept graph holds 20.9 to 44.8% of each motor channel's incoming contacts; 208 of 220 motor neurons are reachable from the kept descending neurons `[claim EVALUATION.md:30-33; code data/locomotor_report.json]`.
- **MaleCNS LIF** `[code Locomotor.swift:40-44, 106-108, 167-200]`, 1 ms step, threshold 1, reset 0:
  - `v = max(-1, 0.9512 v + exc + inh + 0.022 + drive + sensory - adaptation)` (20 ms membrane)
  - excitatory current decays with 5 ms, inhibitory with 10 ms; delivery is synchronous, one step later
  - refractory 2 ms
  - adaptation: +0.01 per spike, 200 ms decay
  - weight = `2.4 × signedCount / max(60, total |input contacts| of the target in the subgraph)`
- **FlyWire LIF** `[code Sim.swift:207-216, 272-284, 313-322, 348-396]`: instantaneous voltage kicks of `0.0008 × signedCount`; inhibition delayed 4 ms through a ring buffer; refractory 2 ms; floor -2; per-role constant baseline per ms (interneurons random 0.010 to 0.070, command neurons 0.036, [[DNp09]] 0.038, looming cells 0.004, giant fibre 0.002); Poisson-like noise with probability 0.0022 per ms and kick 0.42; a 400 ms "arousal burst" of 6× noise every 15 to 40 s; ×6 on [[LC4]]/[[LPLC2]]/sensory-to-giant-fibre weights to stand in for gap junctions.
- **Runaway and silence handling.** MaleCNS path: input normalisation (a neuron's total input is at most 2.4 thresholds), adaptation, voltage floor, and a baseline that leaves cells at 0.45 of threshold so the circuit is exactly silent without drive (test: zero motor spikes, zero drift) `[code LocomotorTests.swift:95-97]`. FlyWire path: tuned noise and baselines keep it at about 5 Hz per neuron `[claim desktop-fly-linux docs/PARITY.md, simtest output]`.
- **Recorded tuning failures** `[claim CLAUDE.md "Tuning gotchas"]`: scaling baselines linearly by a mood factor silenced whole populations ("siesta coma"), fixed by compressing toward 1; an unclamped walk drive once sent the body to 1,100 pt/s, hence "always clamp"; DNg11 once had only 6 in-circuit synapses and was driven by noise alone, hence the extractor's per-population in-degree report `[code etl.py:170-179]`; near-miss type matches (DNp71 as [[DNp09]], DNae001 as [[DNa01]]) came from matching secondary type columns, hence strict primary-type match `[code etl.py:52-54]`.
- **Escape is a race.** Looming drive reaches the giant fibre at once; about 1,200 synapses of feed-forward inhibition arrive 4 ms later. A slow ramp loses; only an abrupt step fires the giant fibre, first spike at 4 ms `[claim CLAUDE.md; desktop-fly-linux docs/PARITY.md]`. This is their model, not Shiu's (which has one 1.8 ms delay for everything), but it warns that our looming encoder's time course may matter as much as its amplitude.
- **Test flakiness with noise.** Unseeded, 100 runs gave 6 sim-test and 17 behaviour-test failures `[claim EVALUATION.md:122-124]`.

### Design ideas

- **One body contract.** Behaviour talks to the body through one struct, and a second body (a beetle) satisfies the same contract without behaviour changes; the body can be swapped in place while every behaviour variable is kept `[code FlyModel.swift:425-441; claim CLAUDE.md "Body forms"; BeetleModel.swift not read]`. Same idea as our `attach(body)`.
- **Causal test suite as the acceptance test** `[code LocomotorTests.swift:95-130]`: silent at rest; all six legs recruited; cutting all synapses abolishes the response; silencing motor neurons abolishes motion; left and right steering perturbations move yaw in opposite directions relative to a shared baseline; feedback changes activity; results identical at 60 and 120 Hz display rates. These transfer directly to a robot toolkit.
- **Fixed loop clock independent of the display or sensor rate**, with every part of the loop (sense, neurons, body, feedback) on it `[code Sim.swift:56-69]`.
- **Extraction report shipped beside the data**: source URLs, byte sizes and SHA-256, per-channel retained input fraction, a real example path from a descending neuron to each motor channel `[code etl_malecns.py:253-330]`.
- **Avoid**: two specimens joined by a rate copy. It works for a pet, but a toolkit on MaleCNS does not need it.

---

## desktop-fly-linux

What it is: a Python 3 / NumPy / GTK port of desktop-fly as it was before the MaleCNS release. Its `upstream/` snapshot has no `Locomotor.swift`, no `LegDynamics.swift` and no `locomotor_circuit.json`, so there are no leg motor neurons: legs are the scripted tripod. MIT code, CC BY-NC data. Only the differences from desktop-fly are listed.

### Details

- **Vectorised port of the same 668-neuron model**, same constants, same order of operations inside a millisecond `[code desktopfly/simcore/lif.py:1-18, 33-43]`. Spike propagation gathers the outgoing rows of all spiking neurons and accumulates with `np.bincount` `[code lif.py:250-267]`.
- **Sugar feature, not in upstream.** The author checked that the 668-neuron circuit has no taste pathway (its 16 sensory partners are all mechanosensory; the 334 FlyWire gustatory neurons make no synapses onto it), so:
  - Odour is a sum of Gaussians, sigma 450 px `[code desktopfly/world/sugar.py:39, 90-96]`.
  - Bearing to the odour is turned into current on the steering and walking **descending neurons**, bypassing all sensory neurons: left [[DNa01]]/[[DNa02]] `+= 0.11 × steer_left`, right likewise, [[DNp09]] `+= 0.075 × appetite` per ms `[code lif.py:46-47, 221-230]`. `steer = drive × sign(t)|t|^0.6` with `t = bearing/π`; `appetite = drive × (0.4 + 0.6 max(0, cos bearing))`; `drive = odour × (1 - satiety)` `[code sugar.py:153-189]`.
  - Feeding on contact (16 px) is fully scripted `[code desktopfly/body/fly.py:302-322]`.
- **Satiety**, the one internal state: rises 0.32 per second of feeding, decays 1/240 per second otherwise, feeding allowed below 0.75, stops at 0.98; multiplies the odour drive by `1 - satiety` `[code fly.py:22-26, 308, 456-457; sugar.py:169]`. It is a scalar outside the brain that gates a sensory gain.
- **Reported chemotaxis**: over 6 seeds and 45 s from 795 px away, the fly reached the drop in 4 of 6 runs with sugar and 0 of 6 without `[claim docs/PARITY.md]`. Drive below about 0.1 does not move the DNa rates at all (a response floor) `[claim sugar.py:36-38]`.
- **Flakiness measured.** 60 unseeded runs of the behaviour suite: all pass in 77%; so the port seeds both suites by default (`DEFAULT_SEED = 20260821`) `[claim docs/PARITY.md]`.
- **Negative result**: native Wayland windows are invisible to its window and tap senses `[claim README.md:160]`.

### Design ideas

- **Injecting a "sense" straight into descending neurons is a shortcut to avoid.** It makes the fly approach sugar, but the connectome contributes nothing between stimulus and command. The author labels it honestly; our catalog should refuse to call such a channel a sense, or mark it as the "arbitrary" mode of research doc 8.3.
- **A guard test that the drive still moves the network** ("odour on the left gives positive turn bias out of real rates"), so the feature cannot silently become scripted animation `[claim docs/PARITY.md "Sugar"]`.

---

## snedea--flybrain

What it is: a browser pet forked from a C. elegans toy (`heyseth/worm-sim`), built by an automated agent loop (`.buildloop/`, `TASKS.md`). A 2D fly with five hand-written drives, a hand-written behaviour state machine, an LLM "caretaker" that feeds it and logs incidents to SQLite, and a care calendar UI. It loads all 139,255 FlyWire v783 neurons and 2,698,236 aggregated connections into a web worker, but the model is not Shiu and, in the committed data, most of the groups the behaviour reads are empty. MIT. Treat the README's "behavior emerges from signal propagation" as untrue for the committed state.

### The questions asked

**Internal states and drives.** Five floats in 0 to 1, updated once per 500 ms brain tick by fixed rules `[code js/connectome.js:152-158, 171-218; js/main.js:683]`:

| Drive | Start | Rule per tick |
|---|---|---|
| hunger | 0.3 | +0.005; -0.3 while feeding |
| fear | 0 | +0.3 on touch; +0.2 × strength on wind > 0.5; +0.25 on danger odour; then × 0.85 |
| fatigue | 0 | +0.003 while moving (+0.006 in low light); -0.01 at rest |
| curiosity | 0.5 | random step of ±0.03 (±0.01 in low light) |
| groom | 0.1 | +0.008; +0.2 on touch; -0.5 while grooming |

There is no sleep state as such: "rest" is entered when fatigue > 0.7 (> 0.4 in darkness) `[code js/fly-logic.js:76-78]`.

**How they connect to neurons.** Each drive above a threshold becomes steady current on a named group, `0.15 × drive × pulses` per worker tick, with pulses 1 to 3 by drive level `[code js/brain-worker-bridge.js:425-447]`. The groups:

- `DRIVE_HUNGER` = FlyWire `super_class == endocrine` not in pars lateralis: 46 neurons.
- `DRIVE_FATIGUE` = endocrine, `class` containing `pars_lateralis`: 34 neurons `[code scripts/build_connectome.py:333-338; data/neuron_meta.json]`.
- `DRIVE_FEAR`, `DRIVE_CURIOSITY`, `DRIVE_GROOM` have zero neurons. Their values are written straight into the behaviour layer's activation table, bypassing the network `[code js/brain-worker-bridge.js:388-395]`.

Drives also act directly on behaviour selection without any neuron: feed if `hunger > 0.7` and food is near; rest on fatigue; explore if `curiosity > 0.4` `[code js/fly-logic.js:64-90]`. So in practice the drives are a classical needs model beside the network.

**Does our prototype need internal state?** Yes, as a small explicit mechanism, and labelled as engineered. Reasoning in "Across these repositories".

### Sensory and motor channels

| Sense | Population (FlyWire `classification.csv` rule, count in committed data) | Signal per worker tick (threshold 1, leak 0.95) |
|---|---|---|
| Light level | `VIS_R1R6`: photoreceptor `sub_class` (11,487); `VIS_R7R8`: 0 cells | 0.15 × level; R7/R8 × 0.7 |
| Self-motion vision | `VIS_LPTC` (1,907) | 0.045 while moving in light |
| Food odour | `OLF_ORN_FOOD`: `class` contains `olfact`, not pheromone/aversive (1,851) | 0.15 |
| Danger odour | `OLF_ORN_DANGER` (430) | 0.15 |
| Food contact | `GUS_GRN_SWEET`: gustatory, not bitter/water (214) | 0.15 |
| Touch | `MECH_BRISTLE` (1,927) | 0.15, doubled for head or thorax |
| Wind | `MECH_JO`: mechanosensory with wind/gravity/auditory `sub_class` (879) | 0.15 × strength |
| Warm / cool | `THERMO_WARM` (49, includes hygro "dry") / `THERMO_COOL` (54) | 0.15 × 2 × |temp - 0.5| beyond 0.65 / 0.35 |
| Pain | `NOCI`: 0 cells | one-shot 0.75 |
| Proprioception | `MECH_CHORD`: 0 cells | 0.15 while moving |
| Tonic background | `CX_FC`, `CX_EPG`, `CX_PFN` | 0.08 (0.03 in the dark) |

`[code js/brain-worker-bridge.js:449-493; scripts/build_connectome.py:146-345; data/neuron_meta.json]`

| Action | Population | Decoder |
|---|---|---|
| Walk L/R | `MN_LEG_*`: 0 cells | synthesised: `(descending + VNC_CPG) × 0.6 × (1 + 0.1 × walkIntent) / 3` per leg group, symmetric with ±2% jitter. Steering is done by the game, not by neurons |
| Flight | `MN_WING_*`: 0 cells | synthesised from fear and avoidance groups when `flightIntent > 1` |
| Startle | `DN_STARTLE`: 0 cells | `fear × 0.6` when fear activation > 3 |
| Feed | `MN_PROBOSCIS`: 24 cells | fraction of group firing × 100, boosted by feed intent |
| Groom | `MN_ABDOMEN` (8), `MN_HEAD` (40) | abdomen + head + min(front legs) |

`[code js/brain-worker-bridge.js:273-357, 551-580; js/connectome.js:435-508]`. Behaviour entry thresholds on these accumulators: startle 30, fly 15, feed 8, groom 8, walk 5 `[code js/fly-logic.js:18-27]`.

### Missed

- **Senses we have no channel for**: smell (food versus danger), wind, touch with a body location, temperature and humidity, ambient light level, pain. All crude here, but each is a named slot a user can reach.
- **A state feed for an outside supervisor.** Every few seconds the page sends `{drives, behavior, position, firingStats, food, environment}` as JSON over a WebSocket; a supervisor may reply with one of six typed actions; incidents such as "scared the fly" (fear rose > 0.2 within 5 s of an action) and "forgot to feed" are detected and stored `[code server/caretaker.js:21, 38-66; claim agent/caretaker-policy.md]`. For us: a telemetry snapshot type and an action log are a cheap lifecycle feature.
- **Pause and resume.** When the tab is hidden the worker is stopped, neural state cleared, and drive values snapshotted for restore `[code js/main.js:698-711; js/brain-worker-bridge.js:589-607]`. Our `Brain` has no reset, snapshot or restore.
- **Hard `reset` message** that zeroes voltage, refractory counters and stimulation `[code js/sim-worker.js:460-478]`.

### Misunderstandings

- **Not a Shiu model.** One step is one worker tick at 10 per second; leak 0.95 per tick; threshold 1; refractory 3 ticks; no synaptic variable, no delay `[code js/sim-worker.js:25-31, 264-327]`. This is the "at least one project uses a much larger step" case of research doc 11.6 taken to an extreme, and nothing was validated against it.
- **[[glutamate|Glutamate]] is excitatory here.** `NT_SIGN` has GLUT +1 and only [[GABA]] -1 `[code scripts/build_connectome.py:104-111]`. A third sign policy.
- **Sign is applied per connection row, not per presynaptic neuron.** FlyWire's `connections.csv` carries an `nt_type` per row; rows are summed with their own sign and pairs that cancel to zero are dropped `[code scripts/build_connectome.py:401-426]`. Our doc assumes one sign per presynaptic cell.

### Details

- **Weights are normalised by the single largest absolute weight in the whole brain**, then × 0.15 `[code js/sim-worker.js:121-136]`. Typical connections therefore deliver a tiny fraction of threshold, and activity barely leaves the directly stimulated groups. This is a silent-network failure produced by a normalisation choice.
- **Recorded regression** `[claim TASKS.md:14-20]`: "the fly is stuck in idle and never walks, flies, startles"; root cause "31 of 63 neuron groups have ZERO neurons", including every descending and leg/wing motor group and three of five drives; 21,955 neurons fall into a generic bucket. The committed `data/neuron_meta.json` still shows exactly that `[code, counted]`. The fix they chose was to synthesise the missing outputs in JavaScript, which is why walking does not depend on any neuron.
- **Why the groups are empty**: selection by substring guesses on `class`/`sub_class` (for example `"walk" in sub_class`) that do not match FlyWire's actual values `[code scripts/build_connectome.py:297-312]`.
- **Group-gated active set.** Neurons are reordered so each group is contiguous; a group is stepped only while "active" and is switched off, with its state cleared, after 20 quiet ticks `[code js/sim-worker.js:153-234, 264-346]`. A coarse version of the active-set idea in research doc 11.3; clearing state on deactivation is a behavioural change, not an optimisation.
- **Decoder smoothing**: group activation = `max(fraction firing × 100, 0.75 × previous)` `[code js/brain-worker-bridge.js:574-579]`.
- **Binary format**: header (two uint32), then `(uint32 pre, uint32 post, float32 weight)` per edge sorted by pre, then `(uint8 region, uint16 group)` per neuron, gzipped `[code scripts/build_connectome.py:429-436]`.

### Design ideas

- **Avoid free-text or substring population selectors.** This project is the failure case: selectors that match nothing produce empty populations and nobody notices until behaviour dies. Our `Population.select` is "free text until the data layer defines a real annotation query"; when it becomes real it must fail loudly on zero matches and print the count, and `describe()` should show counts.
- **Avoid filling missing outputs silently.** If FlyWire has no leg motor neurons, the channel should be unavailable on that dataset, not synthesised.
- **Copy**: a validation rule that every group the pipeline reads has a non-zero count or is explicitly declared virtual `[claim TASKS.md:48]`.

---

## neuroterrarium

What it is: a browser "laboratory" (TypeScript, React Three Fiber) with two separate instruments. (1) A 48-neuron, 192-edge **synthetic** network driving a toy fly in a 3D terrarium. (2) A real 51-body MaleCNS v1.0 giant-fibre input microcircuit (1,240 directed pairs, 28,373 contacts) that can be pulsed and compared with controls but never drives the body. Model is an invented dimensionless LIF with a 10 ms tick. MIT; bundled MaleCNS excerpts CC BY 4.0. AI-written, with rigorous self-limiting language and several recorded negative results. No Shiu model, no full connectome.

### The questions asked

**What the environment offers.** One source per tool, placed on the ground `[code src/sim/experiment.ts:19, 126-134, 147-175]`:

| Tool | Effect (`a = 1 / (1 + 0.12 d²)`, `side = sin(bearing)`) |
|---|---|
| light | Visual L `+= 0.9 a (0.65 + 0.45 side)`, Visual R `+= 0.9 a (0.65 - 0.45 side)` |
| odour (the "food") | same as light at 0.35, plus Olfactory `+= 0.9 a`; reward = `exp(-distance)` (reported only, never fed back) |
| loom | Threat `+= 0.5 + 0.009 × ticks since start`, both Visual `+= 0.2`; lasts 100 ticks |
| touch | Threat `+= 1.2`; lasts 20 ticks |
| obstacle | Threat `+= 0.8 (1.4 - d)` within 1.4 units; blocks movement within 0.72 |

Inputs are clamped to 1.5. There are no other flies. The three specimens (Biological, Adaptive, Control) are three networks given identical input computed from the first one's pose, so two of them run open-loop `[code experiment.ts:152-176; claim docs/SCIENCE.md]`.

**Which senses and behaviours are wired.** Six populations of 8 cells: Visual L, Visual R, Olfactory, Threat/touch, Premotor L, Premotor R `[code src/sim/network.ts:2-9, 38-68]`. One behaviour: differential steering.

| Sense | Population | Signal |
|---|---|---|
| light, odour, loom, touch, obstacle | synthetic populations 0 to 3 | per-tick current as above × `(0.94 + 0.018 k)` per cell `[code network.ts:183]` |

| Action | Population | Decoder |
|---|---|---|
| speed | Premotor L + R (synthetic) | `clamp(5 (L + R), 0, 1.8)`; L and R are mean spike traces (decay 0.92 per tick) |
| turn | Premotor L - R | `clamp(7 (L - R), ±2)`; `heading += 0.01 × turn` per 10 ms tick |

`[code experiment.ts:176-201; network.ts:197-199]`

**The "phase" verification evidence method.** Each phase ends with a `docs/PHASE*_VERIFICATION.md` that records, from a clean commit, a table of every command run and its result (format, type check, 63 unit tests, 11 Python tests, benchmark, circuit verify, smoke test, re-import, profile, build, browser tests on two Chromium builds) `[claim docs/PHASE3_VERIFICATION.md]`. The mechanisms behind it are real code:

- **Source evidence triplets.** For every remote query: the exact request, the raw response bytes, and an evidence file with SHA-256 and row counts, committed under `data/circuits/gf-v1/evidence/` `[code, files present]`. The compiler refuses to build if hashes, schemas, row counts or totals differ.
- **Overflow sentinels.** Queries use `LIMIT 257` or `LIMIT 16385` so that hitting the cap is detectable `[code data/circuits/gf-v1/evidence/inputs/request.json; claim docs/PHASE3.md:14-16]`.
- **Golden smoke run** with per-neuron spike rasters and graph fingerprints, compared exactly `[code src/sim/circuitExperiment.ts:53-182]`.
- **Replay.** An export holds seed, events with integer ticks, every tick's inputs, spikes and body state; import re-runs from scratch and rejects any mismatch; manifests are bounded (30,000 ticks, 2,000 events) and schema-checked before use `[code experiment.ts:278-379]`.
- **Build identity.** Commit hash and a dirty flag are embedded in every export `[code experiment.ts:246-275]`.
- **Component provenance classes**: Measured, Source annotation, Published, Inferred, Demo-only, Not used, Schematic, attached to every part of a run `[claim docs/PHASE3.md:44-54]`.

### Missed

- **Recording and exact replay** as a first-class feature. Our prototype has no recorder; this one treats "export, reset, import, verify every tick" as the acceptance test.
- **Obstacle/bump** as a sense (routed to a threat population).
- **Perturbation as a logged action**: silence or stimulate a population, recorded in the event log with a tick `[code experiment.ts:26-30, 136]`.
- **Bounded telemetry design** `[claim docs/FULL_SCALE_DESIGN.md]`: the visualisation receives windowed population counts with sequence numbers and dropped-window counts, "so 'quiet' cannot silently mean 'not transmitted'". Relevant to our per-port firing-rate topic.

### Misunderstandings

- **The rewiring control can be uninformative.** Research doc 5.4 and 8.7 present the degree-preserving rewire as a cheap control that shows "clearly different activity". Here, on the real 51-body circuit, the biological graph and all five rewired controls gave **identical** results (20 total spikes, 10 giant-fibre spikes, identical mean traces) even though 502 to 561 target slots changed `[claim docs/PHASE3.md:66; code circuitExperiment.ts:69-78]`. Reasons given: the response to a short pulse is essentially feed-forward, and swaps restricted to equal-sign, equal-weight edges cannot move strong unique-weight connections. On the synthetic benchmark the shuffled graph also ties the real one (test error 0.3837 against 0.3822 over 20 seeds) and removing all recurrence is slightly better (0.3713) `[claim docs/BENCHMARK.md]`. So a control must be paired with a task on which the two could differ, and the rewiring scheme must be checked for how much it actually mixes.
- **neuPrint without an account.** Research doc 3.1 says `neuprint-python` needs a free account and token. This project reports that bounded anonymous custom queries against `male-cns:v1.0` succeeded `[claim docs/PHASE3.md:7]`, and `fault-lines` does it in code with `token="anonymous"` (see below).
- **Giant-fibre transmitter prediction is nearly a coin flip**: body-level confidence about 0.50 and 0.56 for the two [[DNp01]] cells `[claim docs/PHASE3.md:58]`. The escape event's downstream sign rests on the consensus/type-level field, not on a confident per-cell prediction.

### Details

- **Giant fibre body IDs in MaleCNS**: 10001 (`DNp01(GF)_R`) and 10010 (`DNp01(GF)_L`) `[code data/circuits/gf-v1/evidence/inputs/request.json; claim docs/PHASE3.md:9]`.
- **Strong direct inputs to the giant fibre** (single cells with ≥ 100 contacts): 63 rows; after dropping six glutamatergic cells, 49 cells of types AN12B001, AVLP202, AVLP396, AVLP452, CB0307, CL367, DNp103, DNp11, DNp70, DNpe042, GNG300, LHAD1g1, PVLP062, PVLP122, PVLP123, PVLP151, SAD049/053/064/073/091/096/107/109. Of the 51 bodies including the two giant fibres, 32 are cholinergic and 19 GABAergic by `consensusNt` `[code data/circuits/gf-v1/circuit.json]`. No single [[LC4]] or [[LPLC2]] cell reaches 100 contacts: the looming input is many weak cells, the strong single inputs are other descending, ascending and auditory-region (SAD, AVLP, PVLP) cells.
- **Flat file facts** `[claim docs/INGESTION.md]`: annotations 14,483,314 bytes; transmitters 43,282,834 bytes with columns `body, cell_type, predicted_nt, predicted_nt_confidence, consensus_nt, ground_truth`; weights 1,051,241,946 bytes with `body_pre, body_post, weight` (all int64). The bucket supports HTTP range requests, so footers and single record batches can be read without downloading the file.
- **Sign policy**: [[acetylcholine]] +1, [[GABA]] -1, everything else rejected (not guessed). The earlier importer also required prediction confidence ≥ 0.8 `[claim docs/INGESTION.md; docs/PHASE3.md:58]`.
- **Shuffle control**: directed double-edge swaps between edges of equal weight whose sources have equal sign, 60 attempts per edge, no self-loops or duplicates; preserves in/out degree, signed degree and weight multisets `[code src/sim/network.ts:69-115]`.
- **Control set beyond rewiring** `[code circuitExperiment.ts:79-107]`: no recurrence (all weights zero), population labels permuted, all-excitatory, unit weights (count ignored), stimulated population silenced. Results: no recurrence, permuted and unit weights each give 10 spikes and 0 giant-fibre spikes; all-excitatory gives the same as intact, so in this microcircuit inhibition does nothing for the pulse and contact counts do matter `[claim docs/PHASE3.md:66]`.
- **Speed** `[claim docs/PHASE3_VERIFICATION.md]`: dense per-tick CPU LIF in Node on a Xeon E5-2680 v4: 61 ticks/s for a synthetic 166,700-neuron, 5.3 M-edge graph. At a 0.1 ms step that would be 0.006× real time, so a naive JavaScript loop is far from usable; consistent with research doc 11.4.
- **Runaway/silence**: voltage floor -1, clamp on inputs, refractory 2 ticks; nothing else. Empty arena is "silent and still" by design `[code network.ts:184-195; claim README]`.

### Design ideas

- **`SimulationBackend` interface**: `graph`, `spikes`, `trace`, `step(input, perturb)` `[code network.ts:137-142]`. Rendering can never advance neural state; the worker owns ticks `[claim README "Architecture"]`.
- **A `simulationReady: false` flag on imported graphs**: importing successfully does not make a graph fit to simulate `[claim docs/INGESTION.md]`.
- **Label names honestly.** Their "Biological" mode is a synthetic fixture and the docs spend many lines un-saying the name. Lesson: do not name a preset after a property it does not have.
- **Keep exact integer contact counts beside the derived float weights** `[claim docs/FULL_SCALE_DESIGN.md]`; agrees with research doc 11.3.
- **Publish negative results where the user sees them** (README top), not in a notes file.

---

## barfly

What it is: a browser scene (TypeScript, three.js, web worker) of a fly at a bar. Underneath is the **full Shiu et al. model on FlyWire v783**: 138,639 neurons, 15,091,983 connections, published parameters, 0.1 ms step, nothing tuned. Two inputs (sugar taste neurons, looming detectors) and two outputs (proboscis motor neurons, giant fibre). A made-up "buzz" scalar scales all [[GABA]] weights. An LLM writes the fly's lines from a note about what the body did; nothing the LLM says goes back into the brain. Code MIT; brain data CC BY-NC 4.0. The engine is inherited from another project ("doodle-fly", MIT, by dtecx), which also had LC10a-to-steering. Numbers are one run, one seed.

### Sensory and motor channels

| Sense | Population (FlyWire annotation rule, count) | Signal |
|---|---|---|
| Sugar | `cell_sub_class == "sugar"`, left + right, 32 cells | Poisson, 150 Hz while the mug has beer |
| Looming | `cell_type` [[LPLC2]] + [[LC4]], both sides, 314 cells | Poisson, 150 Hz for 350 ms |
| Small object (inherited, unused in the bar) | `cell_type == "LC10a"` per side | Poisson; 50 Hz in calibration |

`[code scripts/build_data.py:47-71; src/main.ts:10-14; src/brain/worker.ts:59-70]`. Annotation columns are from `flywire_annotations` `Supplemental_file1_neuron_annotations.tsv`: `cell_type`, `cell_sub_class`, `cell_class`, `super_class`, `side`, `top_nt` `[code build_data.py:40, 151-156]`.

| Action | Population | Decoder |
|---|---|---|
| Feed (proboscis) | `cell_sub_class == "proboscis_motor_neuron"`, 24 cells (not [[MN9]] alone) | per 16.7 ms frame: `rate = spikes × 60 / 24`; `level += (min(1, rate/14 Hz) - level)(1 - e^(-frame/140 ms))`; "drinking" starts above 0.5 and stops below 0.2 |
| Escape (flinch) | [[DNp01]] left + right | `level += (min(1, rate/120 Hz) - level)(1 - e^(-frame/90 ms))`; event when level > 0.5; re-armed below 0.15 |
| Steering (inherited, unused) | `DNa02, DNa01, DNae002, DNg111, DNb01, DNge043` per side | spike counts per side, each side scaled by a start-up calibration gain |

`[code src/main.ts:98-103, 124-136; src/brain/protocol.ts:4]`

### Missed

- **Global chemistry / state knob.** `setWeights(syn, scale)` multiplies every outgoing weight of chosen presynaptic neurons, here all 19,147 [[GABA]] neurons, by 1.0 to 1.7 while running `[code src/brain/engine.ts:133-141; src/brain/worker.ts:212-216; src/main.ts:56-58, 114-118]`. Our `Brain` has drive, fire and silence but no "scale the output of a population or transmitter class". This is the cleanest hook for internal state seen in these repositories.
- **Runaway guard with automatic reset**: if brain-wide spikes exceed 250,000 per second (about 1.8 Hz mean per neuron) for 5 consecutive frames, the state is reset and a reset counter is reported with each frame `[code src/brain/worker.ts:22, 182-189]`. Marked "never observed with the published parameters, but cheap insurance".
- **`reset()`** that returns all state to rest and keeps the stimulus list `[code engine.ts:220-230]`.
- **Start-up left/right calibration** as an alternative to slow baseline subtraction: stimulate each side once (50 Hz for 600 ms, then 300 ms of quiet), measure the steering population's response, set `gain = mean / own response` per side `[code worker.ts:82-103]`. This removes a fixed wiring asymmetry (research doc 7: "turns left more readily than right") without a drifting baseline.
- **Frame telemetry**: each step returns spike ids with times inside the frame, per-group counts, the number of neurons actually integrated, wall-clock cost and resets `[code worker.ts:191-209]`.

### Misunderstandings

- **Research doc 4.2 equations are incomplete.** The engine's stated Shiu dynamics `[code engine.ts:1-6, 361-371]`:
  - `dv/dt = (v_rest - v + g) / tau_m` unless refractory
  - `dg/dt = -g / tau_s` **also frozen while refractory**
  - on a spike: `v = v_reset` **and `g = 0`**
  - a presynaptic spike adds `signedCount × 0.275 mV` to `g` after 1.8 ms
  Our doc omits the `g = 0` reset and the freeze of `g`. Both change firing rates at high drive.
- **Input during the refractory period is not dropped here.** The doc says a reimplementation "drops" it. In this engine, input arriving at a refractory neuron is added to `g`, which does not decay until the refractory period ends `[code engine.ts:317-319, 361-363]`. Two reimplementations disagree; Shiu's `model.py` must settle it (in Brian2, `on_pre` runs regardless of the refractory flag unless written otherwise, which favours this engine's reading; I did not check the Shiu source here).
- **What "Poisson input at X Hz" means.** Each Poisson event adds `w_syn × f_poi = 0.275 × 250 = 68.75 mV` directly to `v`, not to `g`, and stimulated neurons have no refractory period `[code engine.ts:47, 347-350, 371]`. Since threshold is 7 mV above rest, every event forces a spike: `fire(population, hz)` makes the population itself spike at about `hz`. It is not "background synaptic input at hz". Our `Brain.fire` docstring ("Hold Poisson input at a rate") should say this, and `Taste` in "receptor firing rates in Hz" is then exactly right. The factor 250 is missing from research doc 4.1.
- **The self-sustaining state is not universal.** Research doc 5.2 and conclusion 5 say that after any brief input the network stays in a self-sustaining state. On FlyWire with unmodified Shiu parameters this project reports the opposite for its two stimuli: proboscis motor rate 28.0 Hz with sugar and 0.6 Hz after sugar is removed; "take either away and he goes quiet"; the runaway guard "never observed" `[claim README "The two reflexes"; code comment worker.ts:182]`. So the defect may be specific to MaleCNS, to the raised weight (0.31 mV), or to which populations were driven. This should be tested early on both datasets, because it decides whether the default needs engineered additions.
- **Feed readout population.** Our `FEED` reads [[MN9]] (2 cells). This project reads all 24 proboscis motor neurons and gets 28 Hz at 150 Hz sugar input, full extension set at 14 Hz `[code main.ts:98-102; claim README]`. Shiu's 68 Hz figure is for [[MN9]] specifically; the wider pool is a smoother signal.
- **Looming as Poisson rate, not millivolts.** We encode looming as a held depolarisation (0.2 mV per degree, capped at 30 mV, from Strandbeest). Here [[LPLC2]] and [[LC4]] are forced to spike at 150 Hz and the giant fibres answer at 248 and 285 Hz `[claim README]`, matching the doc's "about 300 Hz". Both signal types reach the same result; the catalog should allow either per channel.

### Details

- **Parameters** `[code engine.ts:37-50]`: dt 0.1 ms, rest -52, reset -52, threshold -45, tau_m 20, tau_s 5, refractory 2.2, delay 1.8, w 0.275 mV, Poisson weight 68.75 mV. An optional threshold adaptation (`adaptInc` mV per spike, `adaptTau` 200 ms) is built in and off.
- **Exact integration.** The pair (v, g) is linear between events, so one step is `u' = a u + c g`, `g' = b g` with `a = e^(-dt/tau_m)`, `b = e^(-dt/tau_s)`, `c = K(b - a)`, `K = tau_s/(tau_s - tau_m)` `[code engine.ts:150-160, 364-366]`. Same as Brian2's `method='linear'`; no Euler error.
- **Lazy update ("hot set").** A neuron is integrated every step only while it could still reach threshold from its current (u, g) with no further input, or is refractory, or is Poisson-driven. The test is a closed-form peak of the post-synaptic potential `[code engine.ts:296-303]`. All other neurons are left untouched; when a synaptic event reaches one, it is first brought up to date in one multiplication using precomputed tables of `a^k, b^k, c_k` (up to 30 tau_m, after which state is taken as rest) `[code engine.ts:52, 162-170, 253-267, 321-343]`. Neurons leave the hot set as soon as the test fails `[code engine.ts:396-402]`. The author states the result equals stepping all neurons. This is a precise form of the "active set" in research doc 11.3 and is directly portable to Rust.
- **Delay ring of index lists**: 18 slots (1.8 ms / 0.1 ms), each a growable array of the neurons that spiked in that step `[code engine.ts:126-128, 310-313, 372-377, 405]`.
- **Refractory counter** as `Uint16` steps (22) `[code engine.ts:69, 160]`.
- **Graph packing** `[code build_data.py:121-142]`: CSR by presynaptic index; targets delta-encoded then LEB128 varint; signed synapse counts zigzag varint; weights held as `Int16`. About 135 MB of source data packs to 34 MB gzipped `[claim README "Run it"]`. Source files are Shiu's own `Completeness_783.csv` and `Connectivity_783.parquet` (columns `Presynaptic_Index`, `Postsynaptic_Index`, `Excitatory x Connectivity`) `[code build_data.py:37-41, 122-124]`.
- **Loop**: one request per 60 Hz frame for 16.67 ms of brain time (167 substeps); a new request is sent only when the previous frame has returned, and the time budget is capped at 4 frames, so a slow machine slows the fly instead of queueing `[code src/main.ts:9, 80-81, 138, 151-152]`. Inputs are sent only when they change `[code worker.ts:59-70]`.
- **No measured speed** is given in the repository.
- **Sensitivity to inhibition** `[claim README "What the beer does"; code scripts/drunk-probe.ts]`: scaling all [[GABA]] output weights:

  | [[GABA]] gain | Proboscis MNs with sugar | Giant fibre with looming |
  |---|---|---|
  | 1.00 | 26.8 Hz | 266 Hz |
  | 1.25 | 17.5 | 240 |
  | 1.50 | 9.1 | 213 |
  | 2.00 | 0.3 | 147 |
  | 3.00 | 0.1 | 98 |

  A 25% change in inhibitory strength removes a third of the feeding response; doubling it abolishes feeding. The page caps the gain at 1.7. This supports research doc 5.3 (fragile parameters) with numbers, on the validated pathway.
- **Cross-talk**: sugar alone 26.8 Hz; sugar and looming together 4.2 Hz; looming alone drives the mouth at 3.5 Hz `[claim README]`. Channels are not independent, which matters for our "any subset of features can be used alone" promise: alone yes, together they interact.
- **Dead end with neuromodulators**: driving all [[dopamine]] neurons at 5 to 60 Hz in the background cut feeding from 28.0 to 2.5 Hz. The author's reading: "the model treats neuromodulators as plain fast synapses, so that result says more about the model than about [[dopamine]]" `[claim README; code drunk-probe.ts]`. An argument for a "modulatory = zero" sign option.
- **Caveats the author lists** `[claim README]`: FlyWire is female; nothing compared with real animals; one run and one seed; "the door is not seen" (no eye); grooming not implemented.

### Design ideas

- **Three-tier labelling shown next to every meter**: real wiring, bolted-on interface, made up `[claim README]`. Maps onto our `Evidence` enum, but as provenance of the component rather than strength of evidence. We may want both.
- **Group counting inside the kernel**: `defineGroups` assigns each neuron a group id and the step loop increments a per-group counter on each spike, so read-out costs nothing extra and Python never sees per-neuron spikes unless asked `[code engine.ts:173-179, 388-389]`. This is the right shape for `Brain.rate(population)` behind a Rust kernel.
- **One-way boundary to the LLM**: body events are logged as short strings and handed to the language model; nothing returns to the brain. A clean way to add narration or telemetry without contaminating the simulation.

---

## fault-lines

What it is: a pre-registered graph-theory study by one author. MaleCNS v1.0 from neuPrint, collapsed to 11,751 cell types and 243,439 directed connections (a connection is kept if it supplies ≥ 1% of the target type's input). It measures sensory-to-motor routing as the maximum number of edge-disjoint paths from 368 sensory types to 665 descending and motor types (10,647 when intact), and how fast that falls when cell types are removed. No neuron model, no signs, no dynamics. MIT. Careful and self-critical; results are in committed result files.

It is not an analysis of the Shiu model's failure modes. What follows is what bears on our project.

### Misunderstandings

- **neuPrint needs no account for MaleCNS.** `Client(server, dataset="male-cns:v1.0", token="anonymous")` is the code path when no token is set `[code pipeline/common.py:29-39]`. Research doc 3.1 says a free account and token are required. The bulk files remain the better default, but live annotation queries can be in the default path.
- **`JO-CE` is not a MaleCNS type name.** The Johnston's organ types present are `JO-A1..A4`, `JO-B*`, `JO-CA1`, `JO-CA2`, `JO-CL`, `JO-CM`, `JO-DA`, `JO-DP`, `JO-ED1`, `JO-ED2_a..c`, `JO-EV1..EV6`, `JO-FD1`, `JO-FD2`, `JO-FV`, `JO-mz` `[code results/sensory_motor_sets.md, generated from a neuPrint query]`. Our `JO_CE` population must be a prefix selection over the C and E zones (`JO-C*`, `JO-E*`), and the count needs measuring. I did not find `JO-CE` as a literal type in any repository reviewed here.
- **There are no types called "sugar GRN", "water GRN" and so on in MaleCNS.** Central-brain gustatory neurons are 273 cells in 36 types with names such as `LB1a..LB4b`, `PhG1a..PhG16`, `aPhM*`, [[claw_tpGRN]], [[dorsal_tpGRN]]; leg taste neurons are `LgLG*`, `LgAG*` `[code results/schema.md; results/sensory_motor_sets.md]`. The Strandbeest counts (34 sugar, 17 water, 26 salt, 38 bitter) must come from a mapping of these types to tastants that our prototype does not record. Until that mapping is written down with a source, `SUGAR`, `WATER`, `SALT`, `BITTER` cannot be resolved on MaleCNS.
- **`superclass` values.** As in desktop-fly: there is no `motor` or `sensory` superclass.

### Details

- **MaleCNS annotation vocabulary and counts** (typed neurons only) `[code results/schema.md]`:

  | `superclass` | `class` | Neurons | Types |
  |---|---|---|---|
  | `ol_intrinsic` | | 89,241 | 259 |
  | `cb_intrinsic` | (incl. `Kenyon_Cell` 4,064; `CX` 2,950; `ALPN` 682; `ALLN` 399; `DAN` 340; `MBON` 97) | about 31,280 | about 6,605 |
  | `vnc_intrinsic` | | 12,967 | 2,799 |
  | `visual_projection` | | 9,201 | 346 |
  | `ol_sensory` | `visual` | 6,091 | 10 |
  | `cb_sensory` | `olfactory` | 2,635 | 53 |
  | `cb_sensory` | `mechanosensory` | 1,705 | 51 |
  | `cb_sensory` | `gustatory` | 273 | 36 |
  | `cb_sensory` | `hygrosensory` / `thermosensory` | 66 / 25 | 4 / 4 |
  | `vnc_sensory` | `mechanosensory_tactile` | 2,503 | 56 |
  | `vnc_sensory` | `gustatory` | 1,067 | 15 |
  | `vnc_sensory` | `mechanosensory_proprioceptive` | 959 | 72 |
  | `vnc_sensory` | `unknown_sensory` / `chemosensory` | 958 / 48 | 42 / 2 |
  | `sensory_ascending` | proprioceptive / gustatory | 423 / 76 | 16 / 9 |
  | `ascending_neuron` | | 1,841 | 567 |
  | `descending_neuron` | | 1,310 | 480 |
  | `vnc_motor` | | 699 | 142 |
  | `cb_motor` | | 106 | 43 |
  | `visual_centrifugal` | | 562 | 108 |
  | `vnc_efferent`, `cb_endocrine`, `vnc_endocrine` | | 78, 65, 22 | |

  Typed motor neurons are 699 + 106 = 805; the research doc's 815 and 1,314 descending presumably include untyped cells.
- **Totals**: 176,422 neuron records; 166,700 have a `superclass` (matches our neuron count, so the build rule "has a superclass" is confirmed); 164,506 have a `type`; 11,751 distinct types `[code results/schema.md]`.
- **Useful neuron properties and how often they are filled** `[code results/schema.md]`: `consensusNt` and `predictedNt` (174,165), `predictedNtConfidence` (173,308), `somaSide` (150,726), `rootSide` (17,939), `flywireType` (143,156, cross-dataset matching), `class` (26,513), `subclass` (21,930), `somaNeuromere` (21,820), `entryNerve` (11,835), `exitNerve` (1,005), `receptorType` (752), `assignedOlHex1`/`assignedOlHex2` (23,720: hexagonal column coordinates for optic-lobe cells, which is what a retinotopic vision encoder needs), `fruDsx` and `dimorphism` (sex-specific cells).
- **Side encoding**: `somaSide` for cells with a soma in the CNS (R 72,990, L 72,805, M 357); `rootSide` for sensory cells; 4,557 cells have a side but no suffix in `instance`; 411 are `unknown` `[code results/schema.md]`. A `side=` selector must use `somaSide` falling back to `rootSide` `[code paper/report.md:51]`.
- **Rewiring null, as implemented**: `igraph.Graph.rewire` with 10 × |E| swaps on simple graphs (exact in- and out-degree kept), then each source's set of outgoing counts is shuffled onto its new edges, so out-strength is kept and in-strength is not `[code pipeline/null_model.py:45-54; price-of-thought/pipeline/rewiring.py:11-34]`. 200 null graphs. The real graph differs from all 200 under all six removal orders, but by small amounts in some (flow AUC 0.570 against 0.575 ± 0.0005 for random removal) and large in others (0.370 against 0.593 for in-degree order) `[claim paper/report.md:458-467]`. Whether a rewired graph "looks different" depends strongly on the measure.
- **Structural findings that bear on using the connectome as a controller** `[claim paper/report.md]`:
  - Routing is extremely redundant at the level of single types: removing any one of 11,751 types reduces flow for only 4,166, by at most 2.9% (a sensory type); only two interneuron types disconnect any sensory-motor pair when removed alone ([[AMMC029]], [[ANXXX264]]) (lines 277-279). Structural reachability therefore says almost nothing about which neurons matter; activity must be simulated.
  - Removing all visual-projection types costs 0.4% of flow and all optic-lobe intrinsic types 0.6% (lines 383-398), because the 6,098 visual sensory neurons are only 11 types. This is an artefact of type-level counting, flagged by the author (line 540).
  - Descending neurons carry 66.4% of flow; ascending neurons, which are neither source nor sink, carry 34.7% against 9.7% for random sets (lines 383-391). Ascending feedback from the cord is a large share of routes; a brain-only dataset omits it.
  - Left and right copies of a type almost never back each other up: 4,235 of 4,449 informative types are exactly additive (line 407).
  - Fourteen behaviourally validated types ([[DNp01]], MDN, [[LPLC2]], [[LC4]], DNp07, DNp10, [[DNp09]], [[pIP10]], [[aSP22]], [[DNa02]], EPG, PFL3, [[MBON11]], [[PPL101]]) rank above average on sensory-motor betweenness, weakly (p = 0.045, and 0.10 if [[MN9]] is included). [[MN9]] scores zero on every routing measure (lines 471-510). A structural score would not have found the model's own validation neuron.
- **Stated limits** (lines 532-550): no sign, no dynamics, unit capacities, a 1% input threshold never varied, one animal.

### Design ideas

- **Pre-registration by commit order** and a `verify/` directory with one checker per committed result `[code verify/*.py]`. For us: a `verify` step that re-derives every count quoted in the port catalog from the data.
- **A curated list of validated cell types with citations** (paper lines 475-491) is a ready-made starting set for `Evidence.VALIDATED` ports: landing (DNp07, DNp10), courtship song ([[pIP10]]), courtship sequence ([[aSP22]]), object-directed walking ([[DNp09]]), compass (EPG), goal steering (PFL3).
- **Note [[DNp09]] ambiguity**: DNp71 also carries the hemibrain label [[DNp09]] `[claim paper/report.md:170]`; desktop-fly hit the same near-miss. Selection must be by the dataset's primary `type`.

---

## price-of-thought

What it is: the same author's third study of MaleCNS v1.0. A static graph of 23,073 cell types resolved by hemisphere (490,884 connections at the 1% input threshold), each placed at its somata's centroid. It asks whether placement minimises wiring length and what the neck connective (descending and ascending neurons) "buys". The title's "price" is micrometres of wire. There is nothing about the compute cost, energy cost or failure modes of a simulation. MIT.

Nothing useful for the toolkit's design. Three facts worth keeping:

### Details

- **Descending and ascending cells are 8.9% of cell types but their neck-crossing connections are 24.0% of wiring length**; descending 480 types, ascending 563 types pooled across sides `[claim paper/report.md:21-27, 88-90]`. Cutting the neck removes 1.83 times the brain-to-cord flow of a length-matched random cut, but less than random overall (line 27).
- **Results flip with the edge threshold.** A "rich-club" excess significant at the 1% threshold (ratio 1.103, p = 0.001) vanishes at 0.5% (1.002, p = 0.42), and its split between ascending and descending routes reverses `[claim results/threshold_robustness.md; paper/report.md:610]`. Edge counts go 942,400 / 490,884 / 216,862 / 52,217 at 0.5 / 1 / 2 / 5%. A general warning for any minimum-contacts cut-off we apply when building the graph (research doc 3.1 notes one project dropping connections below 3 contacts, desktop-fly uses 5): conclusions can depend on it.
- **Connection length and synapse count are uncorrelated** (ρ = -0.054 over 490,884 connections) `[claim paper/report.md:31, 620]`. No support for scaling weights or delays by distance from this graph.

### Design ideas

- **Report all nulls when they disagree** (three different "matched random" comparisons give 0.36, 1.49 and 1.00) and state which hypotheses failed (4 of 13) `[claim paper/report.md:613, 664]`.

---

## Across these repositories

**Patterns that recur**

1. **Internal state always lives outside the connectome and enters through one of four hooks.** The LIF network has no memory beyond tens of milliseconds, so every project that wants hunger, sleep, arousal or intoxication adds a scalar and an update rule, then couples it by:
   - a gain on a sensory encoder (`1 - satiety` on odour, desktop-fly-linux; sensory gate 0.55 when asleep, desktop-fly);
   - a global excitability scale on baseline and noise (circadian 0.84 to 1.0, desktop-fly), which must be compressed toward 1 or populations go silent;
   - a scale on all output weights of a transmitter class ([[GABA]] × 1.0 to 1.7, barfly);
   - steady drive on a named neuroendocrine or command population (46 pars intercerebralis cells for hunger, snedea--flybrain), or, when no such cells are found, a direct write into the behaviour layer.

   **Recommendation for the prototype:** add a small, explicit state concept. Named scalars (`fly.state.hunger`, `arousal`, `sleep`) that the user sets or that integrate from actions (`feed` raises satiety), each declaring which hook it uses, each marked `Evidence.PROPOSED`. Add `Brain.scale(population_or_transmitter, factor)` beside `drive`, `fire`, `silence`. Do not hide state inside encoders. Without this, a robot fed "sugar" will try to feed forever, and users will write their own gating in callbacks where `describe()` cannot see it.

2. **Decoders are never a raw rate.** Every project uses: an exponential average (90 to 140 ms for reflexes, 120 ms for descending rates), division by a hand-set full-scale rate (14 Hz proboscis, 120 Hz giant fibre, 10 Hz [[DNp09]], 8 Hz DNg11 and MDN), a clamp, and for discrete states two thresholds (0.5/0.2, 0.5/0.15, 0.22/0.08) plus a minimum dwell (0.4 to 0.6 s) or cooldown (1.2 to 2 s). Our `Action` has `limit` and `deadband` only; it needs `full_scale_hz`, smoothing time, on/off thresholds, dwell and cooldown, and the event channel needs a latch-and-consume rule.

3. **Population selection by exact annotation columns, with counts printed.** The projects that work (desktop-fly, barfly, fault-lines) select on exact `type`/`superclass`/`subclass`/`cell_sub_class` values and record counts; the one that guessed with substrings (snedea--flybrain) ended with 31 empty groups and a dead fly. Our selectors are placeholders and at least four of them (`superclass = motor`, `JO-CE`, the four taste populations, "femoral chordotonal") do not match MaleCNS values as written.

4. **Seeded tests and a causal test list.** Noise makes behaviour tests flaky (17% and 23% failure rates measured). Tests that survive are causal: silent at rest, response to drive, response abolished by cutting synapses or silencing the read-out population, opposite responses to left and right input, identical results at different outer loop rates.

5. **Provenance labels per component** (measured / annotation / inferred / engineered / made up) appear in desktop-fly, neuroterrarium and barfly, displayed where the user looks. Our `Evidence` enum covers the strength of evidence for a pathway but not which parts of a channel are engineered.

6. **Falling behind real time is handled by dropping time**, with a cap per outer tick (50 ms in desktop-fly, 4 frames in barfly), never by queueing.

**Disagreements**

| Topic | Positions |
|---|---|
| Sign of [[glutamate]] | inhibitory (desktop-fly, barfly via Shiu's file); excluded as unknown (neuroterrarium); excitatory (snedea--flybrain) |
| Modulatory and unknown transmitters | excitatory at full weight (Shiu, barfly); +0.5 (desktop-fly FlyWire path); zero, edge kept (desktop-fly MaleCNS path); rejected (neuroterrarium). Barfly's [[dopamine]] experiment argues against "excitatory" |
| Weight scale | fixed mV per contact (barfly, 0.275); normalised by each target's total input (desktop-fly MaleCNS); normalised by the global maximum (snedea--flybrain, which silences the network) |
| Step | 0.1 ms exact (barfly); 1 ms (desktop-fly); 10 ms (neuroterrarium toy); 100 ms (snedea--flybrain) |
| Input signal | forced Poisson spiking in Hz (barfly, as Shiu); current added to voltage every step (the other three) |
| Does activity die when input stops? | yes on FlyWire with Shiu parameters for sugar and looming (barfly claim); research doc reports no on MaleCNS (Strandbeest). Unresolved and important |
| Rhythm from motor neurons | none in plain Shiu (Strandbeest, per research doc); irregular stepping with adaptation and body feedback (desktop-fly) |
| Is rewiring a good control? | "clearly different" (research doc, annel0); identical to the real graph on a short pulse and tied on a decoding task (neuroterrarium); different under graph measures by anything from 1% to 40% (fault-lines) |
| FlyWire licence | CC BY-NC 4.0 (desktop-fly, desktop-fly-linux, barfly); CC-BY (the research doc's two third-party sources) |
| Motor read-out point | descending neurons only (FlyWire projects, by necessity); leg motor neurons per muscle (desktop-fly); proboscis motor pool of 24 (barfly) against [[MN9]] alone (our prototype) |

**Things nobody here does**: smell through real olfactory receptor types with an odour-to-receptor table, hearing, flight control, courtship, several simulated brains at once, checkpoint/restore of neural state, or any comparison with recorded fly behaviour.
