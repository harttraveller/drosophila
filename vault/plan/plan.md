Written 2026-11-13. This is the living plan: update the status column in section 6 as phases finish, and record changed decisions in section 3.

Sections 1 to 3 are the part to read. Sections 4 to 9 are reference for whoever does the work.

## Contents

1. Summary
2. What the first version will and will not do
3. Decisions for you
4. Architecture
5. Rules that keep the evolutionary search possible
6. Phases
7. Testing, benchmarking and working method
8. Risks
9. First steps
10. Sources

---

## 1. Summary

The first version has four deliverables:

1. **A Rust kernel** that runs the Shiu spiking model on the MaleCNS connectome, tested spike for spike against Brian2 on small networks and against Shiu's published firing rates on the whole network, with measured speed.
2. **A Python package** built on it: the prototype's `Fly` API running on the real kernel, with the literature mapping of senses and actions to neurons, controls, and recording and replay.
3. **A simulated fly in a simulated world**, written in Rust so it runs without Python or a window: a body that walks, flies, feeds and escapes; an environment with objects, food, odour, light and other flies; and replay that reproduces a run exactly.
4. **A desktop app** (Tauri) that shows that simulation, lets you edit the world while it runs, and shows what the brain is doing.

The first version is phases 0 to 7 (section 6). Each ends with something that runs and a test that says whether to go on. Phases 8 (an articulated body), 9 (training), 10 (slow chemical modulation) and 11 (a library of published experiments to score the model against) are exploratory. Phases 8 to 10 follow the first version; phase 11 needs only phase 4 and can run beside the rest. Phase 12 (a library of environments a user can change while they run) follows the world of phase 5 and the app of phase 6.

Three things you should know before reading further:

- **The spiking model produces reflexes, not a whole animal.** Across 48 reference projects, the real wiring beats a control only on short pathways: sugar to proboscis extension, a looming object to the escape neuron, visual rotation to turning, leg touch. Nothing in the model generates a walking rhythm, and wing motor neurons fire the same on the ground as in flight. So the simulated fly's gait and flight stabilisation have to be supplied by the body and labelled as engineered. Section 2 says which behaviours come from where.
- **Speed depends on how active the model is, and that is not settled.** Measured in phase 2 on your M2 Max at the model's 0.1 ms step: under the published sign rule MaleCNS runs away to over a million spikes per second from 34 driven neurons, and one fly then runs at 0.3 to 0.4 times real time. Under the `cautious` sign rule the same input gives 53 thousand spikes per second and one fly runs at 11 times real time, 12 flies at 71 fly-seconds per second. Phase 3 decides which activity is right. The app is designed to run in slow motion if it has to.
- **The evolutionary search shapes the architecture now.** It needs hundreds of flies running at once with no Python and no window in the loop, and it needs the mapping from body to neurons to be a data file. That is why the simulation loop is in Rust and both Python and the app sit on top of it (section 4). The research also found direct evidence against the search's premise as stated; section 8 covers it and proposes cheap experiments that test the premise before much is spent on it.

---

## 2. What the first version will and will not do

"Realistic" in this version means realistic at the level of the body: real mass, speeds, gait timing, eye geometry and sensor placement. It does not mean muscles and joints driven by motor neurons. Two projects tried that and both failed; in the one that measured it, the fly stood upright 3% of the time.

What to expect from the fly in the app:

| Behaviour | Where it comes from | Confidence it will work |
|---|---|---|
| Extends its proboscis and feeds on sugar; rejects bitter | Connectome pathway (sugar neurons to [[MN9]]). Reproduced by Shiu and three projects against controls | High |
| Takes off when an object looms | Connectome pathway ([[LPLC2]] and [[LC4]] to the Giant Fiber). The loom measurement and jump direction are engineered | High for the trigger |
| Turns with visual rotation | Connectome pathway (HS cells to [[DNa02]]). The motion measurement is engineered | Medium |
| Reacts to touch on a leg | Connectome pathway. Survived a crossed-wiring control in one project | Medium |
| Leg rhythm and coordination | Engineered gait generator, driven by forward and turn commands read from descending neurons | Engineered |
| Staying airborne and upright | Engineered flight model and stabiliser | Engineered |
| Hunger | A number kept by the body, coupled to the brain through a declared gain | Engineered |
| Deciding to walk forward | Supplied. The model has no forward signal (measured in phase 4), so the body gives an urge to walk, `walk_drive`, as a declared input. What interrupts the walk comes from the connectome: sugar stops it, a loom turns it ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions\|16]]) | Engineered start; the interruptions are measured |
| Steering in flight | Unknown. No project has it from the connectome | Low |
| Finding food by smell, courtship, reacting to other flies | Unknown. The world supplies the signals; whether behaviour follows is an open result | Low |

Everything in the "engineered" rows is declared in the code, listed on screen in the app and can be switched off.

Not in the first version:

- A ROS 2 node or any hardware bridge. The Python API stays ready for robots, but no transport ships.
- A GPU backend.
- The female connectome, mating, and the evolutionary search itself.
- Learning or plasticity. Six projects tried it and none showed improvement through the connectome. It is phase 9, and the kernel is built so it stays possible (rule 15).
- Slow chemical modulation ([[dopamine]], [[serotonin]], [[octopamine]], neuropeptides). The Shiu model has only fast connections. It is phase 10, and the graph file and the kernel are built so it can be added without rework (rule 16).
- Vision from photoreceptors. It does not work in this model; visual signals are measured by the body and injected at motion and loom detecting cells.
- Muscle-level control of legs and wings.

---

## 3. Decisions for you

Each has my recommendation. I will proceed on the recommendations unless you change them. Decisions 1 to 3 are the ones that are expensive to reverse.

| # | Decision | Recommendation | Why | The alternative |
|---|---|---|---|---|
| 1 | Where the simulation loop runs | In Rust: brain, mapping, body and world advance together in one crate. Python and the app are two hosts of it | The search needs many flies with no Python or window in the loop. It also gives one clock, which one project needed before its results stopped depending on display rate | A Python loop with a Rust kernel only. Simpler now, but the body, world and mapping would have to be rewritten for the search |
| 2 | How detailed the body is | Reduced-order: a kinematic walker with a rule-based leg cycle, and a rigid body with stroke-averaged wing forces in flight | It costs almost nothing per fly, so hundreds are affordable. The detailed alternative is the whole cost of the simulation | The flybody or NeuroMechFly model in MuJoCo. One project runs it at 0.2 times real time per fly, and flight needs 20,000 physics steps per simulated second |
| 3 | What the app's fly runs by default | The library default is the plain Shiu model. The app's fly uses a named preset that adds a small set of declared parts (gait, flight stabiliser, hunger, and any resting-state fix phase 3 finds necessary), each listed on screen with an off switch | Under the plain model the fly on screen is expected to stand still between stimuli: the model has no source of spontaneous activity, so nothing starts a walk. That fails your goal of watching it move around. Declaring the added parts keeps the claim honest | Plain model in the app too. Faithful, but likely a fly that only twitches at stimuli |
| 4 | Repository layout | As reorganised on 2026-11-13: the Rust core in `crates/drosophila-core`; the Python package with its bindings crate in `python/`; the app in `tauri/`; Python tests in `python/tests/`. The root is a uv workspace for development. A root Cargo workspace joins the Rust crates. The Python module stays `drosophila.rs` | The core must build and test without Python, and the app must depend on it without PyO3 | Keep the single crate at the root. Works until the app needs it |
| 5 | Step size | 0.1 ms is the reference. 0.5 ms is offered only if phase 3 shows it reproduces the validation numbers | It is a fivefold saving, three MaleCNS projects use it, and none validated it | Fix 0.1 ms and accept the speed |
| 6 | Early tests of the search premise | Include the first one (an input-output atlas, phase 4) in this version. It also checks the literature mapping. Run two more (planted-mapping recovery and a noise floor) right after phase 4 if you want an early answer | They need only the kernel and the mapping format, take hours, and say whether the search can work before the multi-fly world is built for it | Leave all of it until the search layer |
| 7 | The prototype | Delete `python/drosophila/prototype/` when phase 4 passes the same behaviour checks on the real package | Two copies drift | Keep it as a reference |

Decided so far:

- **1, decided 2026-11-13:** the loop runs in Rust, with Python bindings as the user-facing way in. One `drosophila-core` crate holds the computation. The Python bindings depend on it, and the Tauri app depends on it separately and does not need the Python package. Decision 4's layout follows from this.
- **2, decided 2026-11-13:** both bodies are supported. The first version ships the reduced-order body. An articulated body, with the fine motor control a real fly has, is where the project is heading, and nothing in the first version may foreclose it. It is expected to fail at first; the point is to have something to refine. It may need a different brain model or interface. What this requires now is in section 5 (rules 12 to 14) and the work is phase 8.
- **7, decided 2026-11-13:** the prototype stays. It was never meant as working code; it is the expected system written down as code. Phase 4 ports its behaviour checks to the real package and leaves `python/drosophila/prototype/` in place.
- **4, decided 2026-11-13:** the layout in the table above, which is the one now in the repository. See "Repository layout" in section 4.
- **5, answered by phase 3, 2026-11-13:** 0.1 ms stays the reference and the default. At 0.5 ms the FlyWire figures are reproduced, but on MaleCNS the readouts move by 2% to 18%, so it is offered only as a declared approximation (the model constant `dt`). See [[fidelity]], section 9.
- **3, decided 2026-11-13:** the added parts are parameters. The app offers the plain Shiu model and the preset with declared additions, and each addition can be switched on its own.

---

## 4. Architecture

```
        Python package                    Desktop app (Tauri)
   robots, scripts, experiments          view, edit, inspect
              │                                   │
              └─────────────────┬─────────────────┘
                                ▼
  sim       flies and world advanced together; recording, replay, scores
  ├ world   arena, objects, food, odour, light, wind, other flies
  └ body    the simulated fly: sensor channels out, actuator channels in
  harness   channels to neurons and back; a data file
  kernel    the spiking network; many flies on one shared graph
  data      source files to a graph file and a unit table
```

A robot takes the place of `body` and `world`: Python supplies channel values and receives actuator values. The simulated fly is one more device that speaks the same channels.

### Crates

| Crate | Holds | Depends on |
|---|---|---|
| `crates/drosophila-core` | All the Rust that does the work, as the four modules below | an Arrow reader, a collision library |
| `python/` | The `drosophila` Python package and its PyO3 bindings crate, built by maturin as `drosophila.rs` | `drosophila-core` |
| `tauri/` | Tauri shell and web frontend | `drosophila-core` |

Modules inside `drosophila-core`, lowest first. Each uses only the ones above it in this table, so any of them can become its own crate later without untangling.

| Module | Holds |
|---|---|
| `kernel` | Graph in memory, per-fly state, the step, random numbers, checkpoints, spike counters. Uses nothing outside the standard library |
| `data` | Reads the Feather and Parquet sources, applies the graph and sign policy, writes and loads the graph file and unit table |
| `harness` | Channel list, mapping format, encoders, decoders, run conditions, warm-up and calibration |
| `sim` | Body, world, scenarios, the tick, populations of flies, recording and replay, scores |

### Repository layout

| Path | Holds |
|---|---|
| `crates/drosophila-core/` | The Rust core. Its tests and benchmarks live with it |
| `python/` | The published `drosophila` package: Python source, the bindings crate, `python/tests/` |
| `tauri/` | The desktop app, with its own tests |
| `tools/` | Extra Python packages, each a uv workspace member: maintenance tools and small standalone research packages (the Brian2 golden-file generator, benchmark runners, the model experiments of phase 3) |
| `scripts/` | Throwaway scripts in any language (the three short tests of phase 0, one-off checks) |
| `docs/` | The public documentation site |
| `meta/` | Plans, research, open questions, worklog |
| root `pyproject.toml` | `drosophila-project`: the development environment only, not published |

### Terms

- **Channel**: one named, typed signal of a body, with a unit and a range. `loom_expansion` (per eye, rad/s) is a sensor channel; `walk_turn` (-1 to 1) is an actuator channel. The list is fixed and each channel has a stable index.
- **Unit**: a named group of input or output neurons, by default one cell type on one side. MaleCNS has 743 sensory units, 367 motor units and 951 descending units at that grain.
- **Harness**: your word, used here for the data file that connects channels to units. A sense entry is (channel, unit, gain, input kind). An action entry is a decoder: units with weights, a full-scale rate, a time constant, and whether it is a level, a left-right difference or an event. The mapping taken from the literature is one harness file. A random mapping is another file with the same schema.
- **Tick**: one pass of sense, encode, brain, decode, body, world. Its length is a parameter. Results must not depend on how calls are split into ticks.
- **Fly-second**: one second of simulated time for one fly. Throughput is fly-seconds per second of wall-clock time.
- **Reduced-order body**: a body described by a few whole-body quantities (position, heading, speed, where each leg is in its stepping cycle) instead of by every joint and the forces on it. The brain's forward and turn commands set the body's speed and turn rate directly; the legs are then drawn stepping at the rate a real fly's would at that speed. In flight the body is one rigid object pushed by the average force of a wing stroke, not by each of 200 strokes a second. The opposite is an articulated body, where a physics engine solves the forces on about 40 joints every 0.1 ms and walking only happens if the joint commands are right.

### What is data, not code

| File | Contents | Identified by |
|---|---|---|
| Graph file | Neurons, fast edges as signed contact counts, modulatory edges as unsigned ones, body IDs, the neuron table, the unit table and the build manifest, in one file ([[graph file format]]) | Identity: a hash of the source files and the build policy. The file also has a content hash |
| Unit table | Units with selectors, enforced counts, side, class, cross-dataset type links, dimorphism flags. Stored inside the graph file | The graph file it is in |
| Channel list | Every sensor and actuator channel with shape, unit and range | Version number |
| Harness | Sense and action entries, each with its provenance (literature, hand-set, evolved) | Content hash |
| Scenario | Arena, objects, flies, seed, enabled engineered parts, score terms | Content hash and task version |
| Recording | Seed, the hashes above, the code version, then every input by tick, with a state hash every N ticks | |

Every result a run produces carries these hashes and its run condition.

### One rule for features

Measuring something from the world (how fast an object grows on the retina, how much sugar a leg touches) belongs to the body and is the same for every fly. Connecting that measurement to neurons belongs to the harness and is linear: a gain into a unit. This keeps the harness a sparse table that can be compared, mutated and searched, and keeps the hand-built measurement code out of the thing being evolved.

Python users can still write an encoder or decoder as a function for a robot. Those run between ticks through the brain handle and are marked as not searchable.

---

## 5. Rules that keep the evolutionary search possible

Each rule is checked in the phase named.

| # | Rule | Phase |
|---|---|---|
| 1 | The loop runs with no Python and no window in it | 4, 5 |
| 2 | The harness is data; the literature mapping and a random one share a schema; entries name units, never body IDs | 4 |
| 3 | The body has a fixed, enumerated channel list with stable indices, and offers more channels than the literature uses | 4, 5 |
| 4 | Supplied machinery (gait, flight stabiliser, hunger) is identical for every fly, declared, and can be switched off. Rule 18 says what may be supplied at all | 5 |
| 5 | Many flies share one read-only graph; each has private state and its own thread | 2 |
| 6 | A fly's random numbers depend on its own seed only, not on thread count or on which other flies are running | 2 |
| 7 | Results are bit-identical on a CPU for a seed; a warmed-up brain can be checkpointed and copied into many flies | 2 |
| 8 | Controls (shuffled graph, crossed sides, blank input and the rest) are run conditions available on any fly in a batch | 4 |
| 9 | Scenarios are data, seeded, and report each score term separately beside fixed baselines | 5 |
| 10 | A graph is a handle, so two datasets can be loaded at once (a male and a female graph in one world, later) | 1, 2 |
| 11 | Throughput in fly-seconds per wall-second is measured from the first kernel benchmark onward | 2 |

Three more rules keep the articulated body possible (decision 2):

| # | Rule | Phase |
|---|---|---|
| 12 | The body is an interface, not a type. The simulation, the harness and the app talk to "a body with these channels", and the reduced-order body is one implementation of it | 5 |
| 13 | The channel list has the fine-grained channels from the start, even though the reduced body leaves them unconnected: per-leg muscle commands (6 legs by 6 muscle groups, matching the motor neuron pools named by muscle), wing steering muscles, and per-leg joint angle, load and contact going back | 4 |
| 15 | Weights can differ per fly without copying the graph. Each fly may carry an overlay: a sparse list of edge changes applied on top of the shared read-only graph. This keeps training, and later a search that mutates weights, possible with hundreds of flies | 2 |
| 14 | The neuron model is replaceable. The harness and the simulation use the brain through a small interface (set input, advance, read spikes or rates), so a model with graded neurons or a rhythm generator can stand in for the Shiu kernel without changes above it | 2, 4 |

One rule keeps slow chemical signalling possible (asked for 2026-11-13; the goal is the most accurate simulation the data and the literature allow):

| # | Rule | Phase |
|---|---|---|
| 16 | A connection can be of more than one kind. The fast, signed connection of the Shiu model is one kind. A second kind acts slowly on how strongly its target responds, which is what [[dopamine]], [[serotonin]] and [[octopamine]] do. Two things follow now, before any such mechanism exists. The graph file keeps the connections of modulatory neurons as a separate set instead of discarding them when their fast sign is 0. The kernel gives every neuron of every fly a gain that something outside the fast network can drive. With nothing driving it the gain is neutral and results are bit-identical to the plain model | 2, 10 |

One rule keeps the Rust crate complete (asked for 2026-11-14):

| # | Rule | Phase |
|---|---|---|
| 17 | Everything the toolkit can do is in the Rust crate. The Python package is bindings to it and may add conveniences but not capabilities, so someone who uses Rust and not Python loses nothing. Phase 4 broke this: `Fly`, its senses and actions, and recording and replay exist only in Python. Phase 5 starts by repairing it | 5 onward |

One rule keeps the simulation honest (asked for 2026-11-14; in full in `AGENTS.md`, "Fidelity before expected behaviour"):

| # | Rule | Phase |
|---|---|---|
| 18 | Nothing outside the simulated nervous system starts, stops, chooses or times a behaviour. When the fly does something a real fly would not, that is a finding and a ticket, resolved by research, and not something to correct with an added mechanism. The body and the world may hold stand-ins, which carry out what the brain asks at a grain they do not resolve; each is declared, listed in [[deviations]] and can be switched off. An input an experimenter applies is a stated condition of a run. A goal that could only be met by engineering a behaviour is reported as not met | 5 onward |

Why rule 16 is a rule and not only a later phase: the limit is in the model, which we control, not in the connectome. The connectome says where a [[dopamine]] neuron connects and with how many contacts. It does not say which receptor the target has, how strong the effect is or how long it lasts. Those numbers have to come from published experiments (phase 10), and the model must have somewhere to put them.

---

## 6. Phases

Sizes are relative effort, not time.

| # | Phase | Delivers | Needs | Size | Status |
|---|---|---|---|---|---|
| 0 | Foundations | Workspace, test and benchmark scaffolding, three short technical tests | | S | done 2026-11-13 |
| 1 | Data | Graph file and unit table for MaleCNS and for FlyWire | 0 | M | done 2026-11-13 |
| 2 | Kernel | The Rust kernel, proven against Brian2, benchmarked | 1 | L | done 2026-11-13 |
| 3 | Model validation | Whole-network numbers, the open model questions answered, a default preset | 2 | M | done 2026-11-13 |
| 4 | Harness and Python | The real package; the literature harness; open-loop results against controls | 3 | L | done 2026-11-13, with the gaps listed in its section |
| 5 | Body and world | The headless simulation with scenarios and several flies | 4 for the brain side; the body and world can start after 0 against a scripted brain | XL | stages 1 to 5 built 2026-11-14; the gate is met for turning, in part for escape, not for feeding |
| 6 | Desktop app | The Tauri app | 5; the shell can start after 0 | XL | started 2026-11-14: the shell, the backend, the Experiment screen with playback and Simulate's World view are built; the Brain views and the editors are not ([[app design]], section [[app design#8. What is built\|8]]) |
| 7 | Release | Wheels, app bundle, reports, notices | 6 | M | put off by the user on 2026-11-14 until the project is stable and well tested; later phases do not wait for it |
| 8 | Articulated body | A second body with joints and muscles, driven from motor neurons; exploratory | 5; can run beside 6 and 7 | XL, open-ended | started 2026-11-14: the physics measured ([[body physics]]) and reviewed ([[body engine review]]); decided 2026-11-15: an engine of our own; its first version is in the core (`src/physics`). Step 2 done 2026-11-15: the jointed body (`sim/jointed.rs`), a scenario can choose it, and the app draws it and can open any simulation with it. Next: step 3, the motor neurons connected and the unmodified brain's baseline |
| 9 | Training | A pipeline that changes connection weights; after the first version | 7 | L, open-ended | not started |
| 10 | Modulation | Slow chemical signalling, with each mechanism taken from published experiments; exploratory | 4 for the mechanisms; the literature survey can start any time | L, open-ended | not started |
| 11 | Experiment library | Published fly experiments encoded as tests, with the tools to silence, activate and record; a score for any typing and model | 4 | L, open-ended | the tooling built 2026-11-14 ([[bench]]); four experiments; the library itself waits for the literature campaign |
| 12 | Environments | A library of varied environments, and things a user can put into them while they run: fruit, predators, other flies | 5; 6 for the app's side | L, open-ended | not started |

### Phase 0: foundations

Work:

- Add a root Cargo workspace over `crates/*`, `python` and the app's Rust side, so there is one lock file and one build; keep `maturin develop` working with the module name `drosophila.rs`.
- Add `python/tests/` and one command that runs every check (Rust tests, Python tests, pyright, ruff, clippy, rustfmt).
- Correct [[research and design]] where the review found it wrong (review section 3), so later work does not copy the errors.
- Three short tests of unknowns, each a throwaway program with a written answer:
  - **Tauri message throughput.** Binary snapshots at 30 to 60 Hz through Tauri channels against a local WebSocket. No reference project uses Tauri, so there is no evidence.
  - **The eye in Rust.** Cost of casting about 1,800 rays (two eyes) at 100 Hz against a simple scene, and of the motion and loom measurements on the result.
  - **Collision library.** Whether Rapier's results are identical across thread counts and between macOS and Linux, whether objects can be added and moved while it runs, and whether its articulated joints are stable at a fly's scale (for phase 8). One browser project could not add obstacles to a live physics world.

Done when: every check runs with one command, and the three answers are written into this plan.

Answers from the three tests (2026-11-13, M2 Max, a loaded machine, macOS only). The programs and their raw results are in `scripts/spike-*/`.

**Tauri message throughput: sufficient, with about 30 times headroom.**

- Raw-byte channels delivered every message in order with a median latency of about 1 ms. The planned traffic is about 280 messages per second. Channels stay reliable to about 4,000 per second and saturate at 8,000 to 10,000. The limit is the number of messages, not their size: 8 MB at 120 Hz was fine.
- A WebSocket carries three to four times the message rate but stalls for up to 100 ms when the window is hidden. It is not needed.
- Consequences for phase 6:
  - Send bytes as `InvokeResponseBody::Raw` on a channel, and large pulls as a command returning `tauri::ipc::Response` (8 MB in about 3 ms). A `Vec<u8>` is silently sent as a JSON array of numbers.
  - The content security policy must list `ipc:` in `connect-src`. Without it Tauri falls back, with only a console warning, to a path that turns raw bytes into JSON; a 1 MB pull went from 0.65 ms to 23 ms.
  - A channel has no backpressure: a sender that outruns the page fills memory silently. The simulation thread must drop or replace stale snapshots itself.
  - `thread::sleep` on macOS overshoots (about 4.7 ms on a 33 ms sleep), so the push timer needs a sleep-then-spin.
- Not tested: Windows, Linux, a minimised window, runs longer than 10 s.

**The eye in Rust: cheap.**

- Both eyes (1,772 rays) with luminance, a motion detector and loom measures cost 0.09 ms per frame against 10 objects, 0.13 ms against 100, 0.23 ms against 1,000 and 0.68 ms against 10,000. At 100 Hz that is 0.9% to 2.6% of real time per fly up to 1,000 objects. There is no cost reason to cut the ommatidia count or the rate.
- Consequences for phase 5:
  - Use parry3d's bounding-volume tree directly, with our own analytic ray tests for sphere, box, cylinder and capsule. Parry's cylinder ray cast is wrong at fly scale in metre units (463 phantom hits in 5,000 rays; hit points off by up to 5 mm) and nine times slower. With our own tests the hits are identical whatever the tree looks like.
  - For moving objects, reinsert them with a 1 mm margin and refit partially. Refitting alone is cheap per frame but degrades the tree: ray casts were 8 times slower at 10,000 objects after 11 simulated seconds.
  - Rapier's query pipeline is 1.1 to 3.7 times slower than the tree used directly, so vision should not go through it.
  - Bound the loom search range: at 10,000 objects it was a third of the eye's cost.
  - Results were identical run to run and across 1 to 8 threads. Switching the maths backend changed every hit hash, so replay that must hold across machines needs the maths pinned (software `sin`, `cos`, `atan2`; no SIMD-dependent paths). Other platforms were not tested.
  - Vision for 200 flies in a 1,000-object scene needs about 4.5 cores at 100 Hz.

**Collision library (Rapier 0.36.1): usable for exact replay, with conditions. Not a good base for many articulated flies.**

- Determinism, on a 300-body pile over 3,000 steps:
  - Every build was bit-identical across repeated runs, separate processes, 1 to 12 threads, and a snapshot and restore mid-run.
  - Only builds with the `enhanced-determinism` feature were identical between arm64 and x86-64. Its measured cost was negligible. x86-64 here means a macOS build under Rosetta; Linux was not tested.
  - The order bodies are inserted in changes the result from the first step, in every build. So does the feature set.
- Live edits all worked without rebuilding the world: inserting, teleporting and removing bodies and colliders while stepping. Edited runs replayed exactly.
- Queries (ray, shape cast, overlap) work without stepping the dynamics, after one `detect_collisions` call following any change.
- Consequences for phase 5:
  - Build with `enhanced-determinism`; never `simd8`. The exact Rapier version, the feature set and the order of inserts and edits are part of the recording format. Add a golden-hash test on Linux in CI before relying on replay across machines.
  - Use Rapier's dynamics for the objects a user can push around; the fly is a kinematic body moved by our own code, using queries. How a 1 mg fly pushes things needs its own rule: a Rapier kinematic body pushes with unlimited strength.
  - World units are millimetres, milligrams and seconds. In SI units the articulated solver returns NaN at fly scale, and resting contacts sink visibly unless contact stiffness is raised (300 Hz or more).
  - Store full handles, never slot indices: removed slots are reused. Wake nearby bodies by hand after inserting geometry. Never use a zero-length step to refresh queries; in this version it broke them.
  - Rapier's `parallel` feature changed nothing and sped nothing up at these sizes. Leave it off.
- For phase 8, an 18-joint toy fly (6 legs of 3 segments):
  - Rapier's reduced-coordinate joints stood and stepped stably in millimetre units, even at a 1 ms step, after overriding two defaults. Its other joint type never came to rest.
  - Cost is the problem: at best 66 microseconds per step per fly, so 100 flies at a 0.2 ms step run 32 times slower than real time on one core. Threads did not help, and the cost grows with joint count.
  - So Rapier is workable for one or a few articulated flies, and phase 8 should plan on MuJoCo for more. MuJoCo was not measured here.

### Phase 1: data

Work:

- Build the MaleCNS graph: the 166,700 neurons with a superclass, 25.6 million edges, stored by source neuron with targets sorted, as 32-bit targets and signed 16-bit contact counts (the largest count is 2,591; about 154 MB).
- Graph and sign policy as named, recorded choices (which neurons, minimum contacts, sign per transmitter including zero). A manifest records how many neurons and edges each choice removed.
- Graph file: versioned header, aligned sections that can be memory-mapped, a hash per section, checks on load.
- Unit table: every sensory, motor, descending and ascending unit with its selector and enforced count, plus the columns the search will want later (`dimorphism`, `fruDsx`, `flywireType`, `mancType`, entry and exit nerve).
- The same for FlyWire in Shiu's format, for validation only. Add the v630 files, because Shiu's published result files are for v630. This is where the backlog item "make the FlyWire files opt-in" gets done.
- A verifier that rebuilds the counts from the raw tables through separate code.

Tests: neuron, edge and contact totals match the known figures; every population in the prototype resolves to its recorded count; the build is byte-identical when repeated; a corrupted file is refused.

Done when: `drosophila data build` produces both graph files and the verifier passes.

What was built (2026-11-13). The format and every build rule are specified in [[graph file format]]; timings are in [[benchmarks]].

- **One file per graph**, not a graph file with tables beside it. The neuron table, the unit table and the manifest are sections of the graph file, so they cannot be mismatched, and one content hash covers all of it.
- **The neuron table is the whole MaleCNS annotation table** for the kept neurons (all 36 columns), plus `side`, `role`, `transmitter` and `sign`. Selectors written against the published column names work unchanged.
- **Units are one cell type on one side**: 751 sensory, 367 motor, 951 descending and 1,093 ascending. Neurons with a role and no cell type are in no unit (937 sensory, 10 motor, 6 descending, 5 ascending); the manifest counts them. The coarser units the search may start from (organ and nerve) are not built yet; the table's selector column already allows them.
- **Two sign policies are built in.** `shiu` is the published rule applied literally. `cautious` makes [[histamine]] inhibitory and gives [[dopamine]], [[serotonin]], [[octopamine]] and unpredicted neurons no fast effect. `data build` uses `shiu` because decision 3 makes the plain Shiu model the library default. Phase 3 chooses the default preset; the manifest already reports what each choice touches (for example, zeroing unpredicted neurons would remove 588,262 edges).
- **The loader reads the file into memory** and checks every hash and rule on each open (0.19 s for MaleCNS). The layout allows memory-mapping; nothing needs it yet.
- **FlyWire v783 and v630** are built from Shiu's files as published. The FlyWire downloads are now opt-in (`drosophila data download --flywire`).
- **The verifier** (`tools/verify/`, `uv run verify-graph`) was written by a separate agent from the specification alone. It re-derives the neurons, the graph arrays, every account and the unit table from the raw tables, and agrees exactly with the builder on nine graphs built from the real data: the three defaults, and six with other neuron rules, sign policies, thresholds and type overrides. On synthetic data the two also produce byte-identical graph arrays, in every run of `uv run check`.
- Changed the same day, ahead of phase 2 (rule 16): the file format is now version 2. A policy gives each transmitter one of four effects: fast excitation, fast inhibition, modulatory, or none. The connections of modulatory neurons are kept as a second edge set with unsigned counts, and `cautious` uses it for [[dopamine]], [[serotonin]] and [[octopamine]] (541 neurons, 435,541 connections). The verifier was updated from the specification alone by a separate agent and passes on nine graphs built from the real data, four of them with modulatory edges.
- Not done: annotations for FlyWire neurons (the published files have none; phase 3 uses Shiu's identifier lists), and graph positions for drawing (the annotation table's `somaLocation` is carried through for phase 6).

### Phase 2: kernel

This is the fidelity core. The step order is settled by three projects that tested against Brian2: exact update of voltage and synaptic variable, strict threshold, delivery of delayed spikes with input to refractory neurons dropped, external input with the same rule, then reset.

Work, in order:

1. **An oracle in Python**: about 80 lines of NumPy in 64-bit floats, written for clarity. Every later kernel is compared with it.
2. **Golden files from Brian2**, generated once by our own generator (a small package in `tools/`, so Brian2 never becomes a dependency of the library) and checked in: six two- or three-neuron cases (rest, delay and refractory boundary, mixed-sign convergence, silencing, input erased by a reset), a four-neuron network with a self-connection run at two call lengths, random 20-neuron networks over three seeds, and one connected piece of the real graph of 800 to 2,000 neurons. This also settles whether refractory input is dropped or held on our own evidence.
3. **The dense Rust kernel**: every neuron updated every step. 32-bit state. Integer accumulation of contact counts, scaled once, which makes the result independent of spike order. A delay ring of fired-neuron lists that cannot drop spikes. Kept short and readable: it is the reference, and the version to read first.
4. **Random numbers**: our own counter-based generator, a pure function of (fly seed, stream, neuron, step). No dependence on draw order, thread count or batch. Also an explicit event-list input, for the Brian2 tests and for replay.
5. **Many flies**: a population of fly states over one shared graph, one thread per fly, advanced by one call. Per-fly reset, checkpoint to bytes, and copying one warmed-up state into many flies.
   A fly may also carry a weight overlay (rule 15): edge changes held per fly and applied during delivery. A fly with an empty overlay must give the same state hash as one without the feature.
6. **The lazy kernel**: skip a neuron while it provably cannot reach threshold and bring it up to date in closed form when input arrives. No platform `exp` at run time. Results must not depend on how calls are split.
7. **Readout**: spike counts per registered group inside the kernel, and spike events on request, with overflow as an error.
   **Room for modulation** (rule 16). No modulation mechanism is built in this phase, only the two places it will attach:
   - The graph file gains an optional second edge set for the connections of modulatory neurons, with unsigned contact counts. The sign policy says per transmitter whether its connections are fast with a sign, kept as modulatory, or left out. [[graph file format]], the loader and the verifier are updated together.
   - Each fly has a gain per neuron, neutral by default, settable by unit through the brain interface. This is also the hook the body's hunger uses in phase 5. A fly whose gains are all neutral must give the same state hash as one built without the feature.
8. **`drosophila test <seconds>`**: a check that the downloaded data runs as a brain. It builds or loads the graph, runs the kernel for the given number of simulated seconds with input on the sensory neurons, and shows the activity live in the terminal (built with `textual`, already a dependency).
   - Input: random drive on random sensory neurons by default; `--stimulus <name>` for a named one such as `sugar`, so a known response ([[MN9]]) can be watched.
   - Display: firing-rate bars per region and per named population, a scrolling raster for a sample of neurons, spikes per second, the real-time factor.
   - Output: the spikes of the motor and descending neurons written to a file with the seed, so the run can be repeated.
   - Exit code is non-zero if the graph fails its checks or the run produces no spikes under drive, so it works as a test without the display too.

Tests:

- Oracle equals Brian2 spike for spike on every golden file. Rust dense kernel equals the oracle in per-neuron counts.
- Lazy against dense on small graphs with changing input.
- The same seed gives the same state hash at 1, 2 and 12 threads, for any set of companion flies, for any split of calls, and after checkpoint, perturb, restore, replay.
- Recording on or off does not change the result. A silenced neuron still fires but delivers nothing.
- A golden state hash for one fixed run, with an assertion that the run actually exercises firing, inhibition, refractory hits and waking.
- Random small graphs: Rust equals oracle (property test).

Benchmarks (each reports spikes and edges delivered per simulated second, wall time per simulated second, and a result hash, so a speed is tied to a result):

- Four fixed conditions on MaleCNS: silent, sparse sugar drive, a hub drive, heavy visual drive.
- Dense against lazy on each.
- Fly-seconds per wall-second at 1, 2, 4, 8 and 12 flies.
- Memory per fly (expected 2 to 3 MB) and for the graph.

Targets on the M2 Max, one fly: at least 1.0 times real time under sparse drive, at least 0.25 under heavy visual drive. These are targets, not promises; no reference project meets the first on MaleCNS at 0.1 ms.

Done when: all tests pass and the benchmark table is in [[benchmarks]].

If the targets are missed: the options, in order, are the lazy kernel's tuning, the 0.5 ms step if phase 3 allows it, a minimum-contact threshold on the graph, and a GPU backend brought into scope. The app works in slow motion in the meantime.

What was built (2026-11-13). Speeds and memory are in [[benchmarks]].

- **The oracle** is `python/drosophila/oracle.py`: the model in NumPy, 64-bit, written to be read.
- **Golden files** are in `crates/drosophila-core/tests/golden/`: eleven networks run in Brian2 2.11 by `tools/golden` (`uv run generate-golden`; `--check` regenerates and compares). The largest is 900 neurons of MaleCNS around the sugar neurons with all 55,455 edges between them.
- **What Brian2 settled**, each read off a golden file by a test:
  - Input to a frozen neuron is dropped, not held, for spikes and for external input alike.
  - A spike reaches its targets 18 steps later. A neuron is frozen for 21 steps after it fires and is updated again on the 22nd.
  - Input that reaches a neuron in the step it fires is erased by the reset.
  - With input at every step, a neuron without a refractory period fires every 2nd step and one with it every 23rd.
- **Agreement with Brian2**:
  - The oracle and both 64-bit Rust kernels give Brian2's spikes at Brian2's steps on all eleven files, with voltages within a billionth of a millivolt.
  - The dense 64-bit kernel equals the oracle bit for bit, on the golden files and on 60 random networks.
  - The 32-bit kernels give the same number of spikes for every neuron on all of them. On the 900-neuron piece one spike of 3,368 lands on a neighbouring step; on every other file the spikes are identical.
- **Two kernels behind one type** (`Fly`): `dense` updates every neuron every step and is the reference; `lazy` steps only neurons that could reach threshold and brings the rest up to date in closed form when input reaches them. Both are generic over 32-bit and 64-bit state, so phase 3 can compare the two widths directly.
- **Determinism**: a fly's result depends on its seed and input only. Tests cover 1, 2 and 12 threads, any companions, any split into calls, checkpoint and restore, and readout on or off. Random numbers are a function of (seed, stream, neuron, step). `exp` is computed without the platform's library, so coefficients have the same bits everywhere. One run has its state hash written into a test.
- **Per fly, without copying the graph**: silenced neurons, a weight overlay (rule 15), and a gain per neuron (rule 16). A fly whose overlay is empty or whose gains are all 1 has the same state hash as one that never used them.
- **Readout**: counts per group, counts per neuron, and a spike log that stops the fly at a step boundary when full and loses nothing.
- **`drosophila test <seconds>`** runs the real brain with a live terminal display, writes the spikes of the motor and descending neurons with the seed, and exits non-zero if the graph fails its checks or nothing fires. The display includes a 42 by 18 picture of activity by cell-body position (brain above, nerve cord below), from the positions MaleCNS records for 84% of the neurons. With no stimulus named it gives every stimulus in turn for equal shares of the run, putting the brain to rest before each, because of the next finding; `--no-rest` leaves it as it is.
- **Rule 14** is the `Brain` trait in `kernel/brain.rs`: set a rate, set a gain, advance, read out, checkpoint.

Findings for phase 3:

- **The published sign rule runs away on MaleCNS.** Driving the 34 sugar neurons at 150 events per second gives 1.2 million spikes per second across the brain within 200 ms, and it was still there at 1.5 s, where the runs ended. Under `cautious` the same input gives 53 thousand. The difference between the two policies is 11,609 neurons. This is the model, not the kernel: Brian2 gives the same spikes on a piece of the same graph. Phase 3's question about self-sustaining activity now has a concrete starting point.
- **Once started, that activity sustains itself.** With the sugar input switched off after 200 ms, the brain went on at 1.2 million spikes per second for the 300 ms that were watched, with no input at all. So under the published signs MaleCNS has two states, silent and saturated, and a brief input moves it from the first to the second for good. This answers the first half of phase 3's question about self-sustaining activity for one stimulus and one seed; per region and per stimulus is still to do.
- **Speed follows from that.** Targets: heavy visual drive at 0.25 times real time was met (0.30). Sparse drive at 1.0 was not met under the published signs (0.37), because that condition is not sparse there; it is 11.2 under `cautious`. The time goes to spike delivery, about 6 ns per edge, so the first two fallbacks listed above (kernel tuning, then anything that lowers activity) are the ones that matter.
- [[MN9]] fired at about 90 spikes per second over 0.3 s of the sugar drive with the published signs. That is one run with one seed, not a validation.

Not done:

- Benchmarks on an idle machine, or on any other machine. The machine was busy with other work during the runs.
- The golden state hash on Linux; phase 7 puts it in CI.
- The dense kernel is not vectorised. It takes 1.3 s per simulated second with no activity at all.

### Phase 3: model validation

Work:

- Reproduce Shiu on FlyWire. v630: sugar neurons at 100 Hz give [[MN9]] 67.0 ± 6.6 Hz with 404 active neurons; at 200 Hz, 93.3 ± 3.2 Hz with 448. v783: sugar with bitter gives [[MN9]] under 1 Hz; [[LC4]] at 200 Hz gives the Giant Fiber about 130 Hz.
- Compare with one independent MaleCNS figure: 17 right-side sweet neurons at 100 Hz give [[MN9]] 53 Hz on the left and 0.2 Hz on the right at 0.275 mV.
- Answer the open questions by experiment, each with a control:
  - Does the network settle into self-sustaining activity on MaleCNS, for which stimuli, after how long? Read per region, not only a global count.
  - Which weight scale, with which contact threshold? Projects disagree fourfold (0.075 to 0.32 mV). Sweep and look for a plateau on two pathways at once.
  - Which sign for [[histamine]], monoamines and unpredicted neurons, and how many neurons and edges each choice touches.
  - Is a 0.5 ms step acceptable against 0.1 ms on the numbers above?
  - Do 32-bit and 64-bit state agree in population statistics over 10 s?
- A Shiu-compatible entry point (`run_exp`), so the upstream validation runs on our kernel unchanged.

Done when: the FlyWire numbers fall inside Shiu's reported spread, and [[fidelity]] records each answer and the default model preset chosen from them.

If the network runs away at rest on MaleCNS: pick a fix, declare it as an addition with an off switch, and record what it changes. Do not start phase 4 on an unstable resting state.

What was found (2026-11-13). Everything is in [[fidelity]]; the experiments are `uv run validate <name>` (`tools/validate/`).

- **FlyWire**: all five experiments the authors ship results for are reproduced inside their own spread ([[MN9]] at 67.6 ± 5.3 Hz against 67.0 ± 6.6, and so on), with the mean rates of all neurons correlating at 0.9995 or better. [[LC4]] to the Giant Fiber on v783 gives 133 Hz.
- **MaleCNS, independent figure**: [[MN9]] left 50.6 ± 9.6 Hz against a reported 53.0, right 0.2 against 0.2, and total spikes within 0.3%.
- **Self-sustaining activity**: at rest the network is silent. Under the published signs any input tested takes it to over a million spikes per second within 100 to 200 ms, and it stays there without input.
- **Signs**: treating unpredicted neurons as excitatory is the largest single cause. [[histamine|Histamine]] decides whether light reaches anything beyond the photoreceptors. No sign choice alone removes the activity left after a smell.
- **Weight and threshold**: under the published signs no weight gives a sugar response without runaway. Under `cautious`, 0.2 mV is a working point between a dead pathway (0.15) and lasting activity (0.275). It is not a plateau. A contact threshold changes little.
- **Step**: see decision 5. **Width**: 32-bit and 64-bit state agree in every statistic over 10 s.
- **`run_exp`**: `drosophila.shiu.run_exp` has the authors' signature and result file.
- **Presets** (`python/drosophila/preset.py`): `shiu`, the published model, stays the library default as decided. `settled` adds five declared changes, each with an off switch, under which the sugar and looming pathways respond and the network falls silent after sugar, bitter, light and smell. It is a first working point, not a fit.
- **Not resolved**: after a loom the flight motor circuit keeps firing under every change tried. The resting state itself is stable, so phase 4 can start; its experiments run under both presets.
- **Added to the kernel for phase 4**: a held current per neuron, checked against Brian2 on its own golden file.

### Phase 4: harness and Python

Work:

- The channel list: one vocabulary for robots and for the simulated body, about 20 sensor groups and 26 actuator channels (proposed in [[R2 body world]], section 9b).
- The harness format and the literature harness for MaleCNS as a file, each entry with its source.
- The runtime in Rust: encode, advance, decode in one call per tick. Inputs from several senses add. Stateful decoders (level, left-right difference with baseline and silence gate, event with refractory period and veto, switch with hysteresis). The ten run conditions. Warm-up, calibration, reset, checkpoint, record and replay.
- The Python package: move the prototype's `Fly`, slots, decorators, pacing and wiring onto the runtime. Function-valued encoders and decoders stay available for robots. `ScriptedBrain` stays for tests.
- Port the prototype's 59 behaviour checks to `python/tests/`. The prototype stays (decision 7).
- **Graph research round trip**, as an optional extra (`rustworkx` is not a default dependency): `to_rustworkx()` exports the brain as a directed graph with contact counts on the edges and annotations on the nodes, for path, reachability and centrality queries. An edited graph is built back into a graph file, hashed as a derived graph, and simulated. The kernel keeps its own layout. Record the export's memory and build time in [[benchmarks]].

Experiments, all open loop, each against blank input, crossed sides and a shuffled graph:

- Sugar to [[MN9]]; looming to the Giant Fiber; HS cells to [[DNa02]]; leg touch.
- The remaining review questions: does any forward signal exist in [[DNg100]], [[DNg97]] or [[DNp09]] under our encoders; does tilt on the gravity cells produce anything except grooming; is the left-right bias in [[DNa02]] explained by unequal cell counts.
- **The input-output atlas**: pulse each sensory unit and record every motor and descending unit. For each literature pair this gives the rank of the literature input among all inputs to that output. It checks the literature harness, and it is the first measurement the search needs.
- A 60-second closed loop with the prototype's two-wheel rover, to see what the fly does after the first few seconds.

Benchmarks: Python overhead per tick (target: under 5% of the tick, one call across the boundary per tick, the interpreter lock released while Rust runs).

Done when: the ported checks pass, and at least three of the four short pathways beat all three controls on our kernel.

If fewer than three do: stop and find out why before building the world. Everything after this phase assumes those pathways work.

What was built (2026-11-13). Results are in [[fidelity]], sections [[fidelity#13. Phase 4: the literature harness against controls|13]] to [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]], and [[benchmarks]].

- **The channel list** (`crates/drosophila-core/src/harness/channels.rs`): 60 channels, 255 sensor values and 89 actuator values, version 1, with stable indices and the fine-grained channels of rule 13 (36 leg muscle commands, 24 wing steering muscles, joint angle, load and contact).
- **The harness format** (`harness/format.rs`): JSON. A sense entry is a channel element, a group of neurons named by unit or by selector with an enforced count, an input kind (rate or held current), a gain, an offset, a limit, a provenance and a source. An action entry is a channel element and a decoder.
- **The runtime** (`harness/rig.rs`, `harness/decoder.rs`): one call per tick. Inputs from several senses add. Five decoders: level (with a reverse rule), left-right difference with baseline and silence gate, event with refractory period and veto, switch with hysteresis, and plain rate. The ten run conditions: five on the input, five that make a control graph (`kernel/controls.rs`).
- **The literature harness** for MaleCNS (`python/drosophila/harnesses/literature-malecns-v1.0.json`): 152 sense entries and 6 action entries, each with its source. Assembled and counted against the graph by `uv run validate literature`.
- **The Python package**: `drosophila.vocabulary` and `drosophila.fly` are the prototype's vocabulary and `Fly`, and `drosophila.brain.KernelBrain` is its neuron-level handle on the kernel. `Fly(Model.settled())` runs on the real brain: it feeds on sugar, escapes a loom, and replays a recording exactly. `ScriptedBrain` and function-valued encoders and decoders are kept.
- **The prototype's checks**: all 40 test functions run against the real package (`python/tests/test_fly.py`) and pass. The prototype stays, with its own copy of them.
- **Graph research** (`drosophila.research`): the brain as a `rustworkx` graph, an edited copy back as a kernel graph, and a hash that identifies it.
- **The gate**: all four short pathways beat every control that applies, under both presets. Three beat all three; sugar has no side to cross and beats the other two.
- **The input-output atlas**: 751 sensory units by 1,318 output units. The literature's sweet input ranks eleventh among single inputs to [[MN9]].
- **The closed loop**: the fly stands still for a minute under both presets. No forward signal was found.

Gaps against the list above:

- **Two paths, not one** (closed 2026-11-14, see phase 5, stage 1). The data harness runs in Rust in one call per tick. `Fly` runs Python encoders and decoders on the kernel, with several calls per tick, and does not go through the rig. They agree on what the literature mapping is only because both were written from the prototype. Decided 2026-11-14 (rule 17): the Rust path is the one that stays, and `Fly` becomes bindings to it. It is the first work of phase 5.
- **Record and replay** exist in `Fly` (Python) and not in the Rust runtime. Same decision. (Closed 2026-11-14.)
- **An edited graph** goes back to the kernel as a graph in memory, not as a graph file. It can be simulated, and a harness resolved against the original file still fits it as long as no neuron was added or removed. What is missing: it cannot be saved and opened again, it carries no record of what it was derived from, and a graph with neurons added or removed has no neuron table for a harness to be resolved against.
- **`KernelBrain` refuses** the parts of a model the kernel cannot do: separate excitatory and inhibitory gains, gains by class, thresholds by cell type, and held refractory input. The prototype's `Model.strandbeest()` therefore does not run.
- **`rustworkx` is a hard dependency** of the package, as it was before this phase, not the optional extra the plan asks for.
- **Calibration**: every gain in the literature harness is hand-set. Nothing was fitted.

Added 2026-11-14, after the review of this phase. Results are in [[fidelity]], section 16.

- **Channel list 2** (since stage 5 of phase 5 the list is at version 3, with one more sensor channel, `ommatidium`): 67 channels, 256 sensor values and 96 actuator values. Seven channels were added at the end, so nothing earlier moved: the actuators `walk_sideways`, `flight_yaw`, `foreleg_reach`, `wing_threat`, `lunge` and `copulate`, and the sensor `walk_drive`. With them the actuator channels cover what a fly can be seen to do; the table is under phase 5.
- **A walking drive.** The literature harness turns `walk_drive` into a held current on the walking neurons [[DNg100]] and [[DNg97]]. It stands in for the urge to walk that the model has no source for, and is declared as this project's ([[deviations]], section [[deviations#3. The walking drive|3]]).
- **Eight more actions read** from the neurons the MaleCNS authors' table names for them: take-off, landing, turning in flight, head grooming, front leg rubbing, song, abdomen bending and ingestion. The literature harness now has 153 sense entries and 14 action entries.
- **`uv run validate actions`**: the walking drive, every action under every stimulus, a minute of walking, and four stimuli against a rewired graph.
- Not done: `Fly` in Python does not have the walking drive or the new actions. They are in the Rust path only, which is the one that stays (rule 17).

### Phase 5: body and world

All in Rust, with no window. The body and world parts can be built and tested against a scripted brain while phases 1 to 4 run.

Order of work, agreed 2026-11-14. Five stages, each ending in something that runs:

1. **One path** (rule 17), below.
2. **The body**, against a scripted brain, with its physical checks.
3. **The world**, scenarios and scores.
4. **The gate**: the "done when" of this phase.
5. **The photoreceptor path**: light on single photoreceptors, beside the measured features (asked for 2026-11-14; question [[Q023 photoreceptor columns|Q023]]).

Decided with the user on 2026-11-14, after stage 2:

- **Nothing engineered into behaviour** (rule 18). The body's hover, flight limit, walking urge and steered jump are off by default ([[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]).
- **Plain Rust shapes for the world.** No physics library yet. A fly has too little momentum to push anything that matters, so the dynamics of pushed objects are in the backlog and come back when the simulation is extended to robots. This covers momentum and collisions only: light, sight and ray casting are in scope now.
- **The eye has two paths.** Features measured by the body go to the cells that carry them, and light goes to single photoreceptors. The second is expected to work poorly at first and must not be foreclosed.
- **Python bindings for the body and the world come later.** The functionality is in Rust; Python binds it, adds a command line, and is where scientific computing libraries are used.

The scenarios run on the `settled` preset with the walking drive, which each scenario states as a condition of the experiment. Under the published model the fly cannot walk and the brain runs away ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]), so nothing in a world could be shown with it. A better typing and model is later research (`vault/question/`, and phases 10 and 11). Two flaws of the harness were fixed before starting, because they would have shown as behaviour in the world: the turn command's rebound after a long turn, and the halting entry reading a neuron that does not stop walking.

First, one path (rule 17). Before the body: `Fly`, its built-in senses and actions, warm-up, checkpoints, and recording and replay move into `drosophila-core` on top of the rig, and the Python `Fly` becomes bindings to that. Encoders and decoders written as Python functions stay possible for robots, as callbacks the Rust tick calls. The prototype's 40 checks must pass on the result.

Stage 1, first part, built 2026-11-14:

- **`drosophila_core::sim::Fly`**: a brain, a harness and a clock in one object. One call per tick takes every sensor value and returns every actuator value. Warm-up, calibration, veto, reset with or without a new seed, and a checkpoint that holds the brain's state, the decoders' and the clock's, and can be given to another fly.
- **Recording and replay in Rust.** A recording starts on a fresh fly and holds its seed, the ids of the graph and the harness, the model's constants, the condition, the sensor values at every tick where they changed, calibrations and vetoes, and the brain's state hash every so many ticks. It is JSON. A replay is refused on anything it was not made on, and stops with the tick number if the brain's state differs from the recording's.
- **Bound in Python** as `drosophila.rs.Fly`, with the lock released while Rust runs.
- Tests: 8 in Rust on a small graph, 3 in Python on MaleCNS.

Stage 1, second part, built 2026-11-14. There is now one path from a sense to a neuron:

- **`drosophila.fly.Fly` runs on the Rust fly.** `KernelBrain`, the neuron-level handle, holds an `rs.Fly` under the literature harness in place of a bare population.
- **The built-in senses write channel values and the built-in actions read actuator channels.** Their Python encoders, and the Python walking decoder, are gone: which neurons a sense reaches is said once, in the harness file.
- **Senses and actions written as functions still work**, beside the harness. For them the Rust fly gained three things: input set on neurons directly, which adds to the harness's and is recorded; spike counts for any group of neurons each tick; and replay one tick at a time, so that a Python decoder can read between ticks.
- **Recording and replay of a `Fly` are the kernel's.** A replay reproduces the run exactly, including what a sense written as a function put in.
- **The user's API is unchanged**: the decorators, `step`, `run`, `attach`, `wire`, the typed values. One sense was added, `walk_drive`.
- Tests: 41 for the loop and slots without a kernel, 9 on MaleCNS. Two of the prototype's 40 checks were retired with the Python walking decoder, whose behaviour is tested in the core.

Still in Python, and why it stays for now:

- **Slot options** (a sense's period, time-out and averaging; an action's limit, dead band and slew) and **pacing**. They are conveniences around the one call per tick and add no capability a Rust caller lacks, but a Rust robot would want them too.
- **The decoder classes** (`Level`, `Difference`, `Event`, `Switch`), kept as helpers for actions written as functions. The harness has the same decoders in Rust; these are a second implementation, used only when a user writes their own action over neurons.
- **The body map**, a display of motor pool rates, which is such an action.
- **What a model can ask for and the kernel refuses**: thresholds by cell type, separate gains, a class-majority sign. `Model.strandbeest()` still does not run.

Stage 2, built 2026-11-14: the body, against scripted actuator values.

- **`drosophila_core::sim::body`**: the `Body` interface (rule 12) and `ReducedBody`.
  - On the ground: forward, backward and sideways speed and turning follow their commands through short lags; the brake scales them down; the legs step as two tripods at the rate the cycle law gives; each leg reports contact, load and phase.
  - Leaving the ground: an escape jump (50 ms push, 0.6 m/s at 45 degrees, the way the body faces) and a gentler take-off.
  - In the air: stroke-averaged lift from the two wing amplitudes, yaw from the turn command and from unequal amplitudes, pitch and roll as attitude targets, linear drag. Landing on contact.
  - Postures that follow their commands: proboscis, ingestion, five grooming programs, wing extension, song, front leg reach, abdomen bend, mounting, wing threat, head and antennae; and counts of jumps, lunges and kicks.
  - Its own senses: leg contact, load and phase, wing state, rotation, felt acceleration, the direction of gravity, airspeed and energy.
- **Three stand-ins**, each declared and with an off switch (rules 4 and 18): the gait, the flight stabiliser and the energy reserve.
- **Four supplied behaviours, off by default** since 2026-11-14 (rule 18; [[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]): hover when no wing amplitude is commanded, a limit on the length of a flight, a walking urge reported by the body, and a jump steered by the turn command. As first built on 2026-11-14 the first three were on, with the flight limit at 2 s. With them off a jump is a hop, because nothing reads wing power from the brain ([[Q024 wing power|Q024]]).
- **`sim::Creature`** joins a fly and a body: the body's senses are laid over the world's, the brain ticks, the body acts. Leg contact is reported and switched off for the brain by default (question [[Q002 leg contact and flight|Q002]]).
- **Physical checks** (`crates/drosophila-core/tests/body.rs`): it hovers at amplitude 1 and holds its height; it walks at 30 mm/s and cruises in flight at 0.38 m/s at half pitch and 0.84 m/s at full; at 17.5 mm/s a leg steps 12.6 times a second and is down 62% of the time; a jump is a hop unless the wings are commanded; a run split into ticks of 5 ms ends where the same run in ticks of 20 ms does.
- **Not checked at a source**: the body's constants are the ones the reference projects quote (question [[Q021 body constants|Q021]]). The energy costs, drag and several lags are hand-set.
- **Not in this stage**: the eye, smell, taste and touch need a world to sense, which is stage 3. Wing power, pitch and roll in flight have no command from the brain ([[Q024 wing power|Q024]]), so the fly does not fly: a jump is a hop.

Stage 3, built 2026-11-14: the world, scenarios and scores. All in `drosophila_core::sim`.

- **`eye`**: two lattices of ommatidia, each casting one ray (881 to an eye, regular, as first built; since stage 5 the animal's own, 880 and 892). Both readings are always computed: the light on every ommatidium, and the measured features (six kinds of image motion per eye, the largest growing object, the largest small moving object).
- **`world`**: a round arena with a plain or striped wall that can turn, a floor, light, air, and things (balls, posts, patches on the floor) that can be solid, taste, smell, hold a finite amount of food, and move in straight lines. It fills every sensor channel it has something for: sight, smell at each antenna, taste at each foot and at the tip of the proboscis, touch by side and part of the body, wind, sound, temperature, humidity, time of day. It keeps bodies out of walls, solid things and each other, and moves food into the crop of a body that pumps.
- **`Mind`**: what turns sensor values into actuator values. A `Fly` is one; a `Clock`, which follows a schedule and senses nothing, is another, for comparison.
- **`Simulation`**: a world and several creatures, ticked in a fixed order, each creature on its own thread. A tally per creature of what it did. Inputs a run holds (the walking drive) and three ways to hold a fly (free, pivot, fixed) are stated conditions and are listed with the results.
- **`Scenario`**: a simulation as a JSON file, seeded, with the mirror image run on odd seeds where the file says so, events that change the world at set times, the clock it is compared with, and score terms reported one by one.
- **`WorldRecording`**: the scenario, the seed, every change to the world with its tick, and the hash of everything every so many ticks. A replay stops at the first hash that differs. Since phase 6 it also carries what else was done by hand in a live run (`acts`: inputs held or let go, parts of the body switched, the tether), each with its tick; a recording with none is written as before.
- **`Live`** (added in phase 6): a scenario taken a tick at a time, to be watched and acted on between ticks. `Scenario::play` is a live run that nothing is done to.
- **Seven scenario files** in `crates/drosophila-core/scenarios/`: `drink`, `feed`, `escape`, `turn`, `follow`, and `floor-sugar` with its comparison `floor-plain`, after a published experiment.
- **The runner**: `cargo run --release -p drosophila-core --example scenarios`, which prints each term for the fly beside the comparisons, over seeds.
- Tests: 5 for the eye, 5 for the world, 1 for the clock, 8 for scenarios with a small brain (drinking, turning, the ball, replay and its refusals, flies that see, hear and touch each other, several brains giving the same run twice).
- Not built: see [[backlog]], "The world: what the first version leaves out".

Stage 4, run 2026-11-14: the gate ([[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]]).

- **Turning with image motion: met.** Above every comparison; reversed with the eyes crossed.
- **Escape: met in part.** The fly leaves the ground when a ball comes, every time and at no other time. It ties with the crossed harness, since neither the score nor the leap has a side ([[Q008 escape direction|Q008]]). Seen in playback on 2026-11-14: the leap is the gentle take-off, half a millimetre for 20 ms, because the take-off neurons fire 40 ms before the Giant Fiber; and the fly is not struck because it walks on, not because it leaps ([[fidelity]], section [[fidelity#21. What playback showed about the escape|21]]).
- **Feeding: not met.** A walking fly crosses sugar and does not feed. At first taste on the legs was not connected ([[Q022 leg taste cells|Q022]], answered the same day from an article the user supplied). With it connected the fly still does not stop or feed: the signal reaches the first relays the literature traces and no further ([[Q026 leg sugar goes nowhere|Q026]]; [[fidelity]], section [[fidelity#18. Sugar on the legs|18]]). Given sugar at the proboscis it puts the proboscis out and drinks, slowly ([[Q025 pump rate|Q025]]).
- Nothing was engineered to meet it (rule 18).
- Costs: the body and the world take under 1% of the brain's time ([[benchmarks]]).

Stage 5, built 2026-11-14: the photoreceptor path. The eye now reaches the brain in two ways, and a run chooses.

- **The eye is the animal's.** Its ommatidia are the columns of the MaleCNS medullas, 880 on the left and 892 on the right, from the dataset authors' table. Where each looks is laid out by a rule ([[deviations]], section [[deviations#4. Visual input at motion and loom cells|4]]).
- **`eye_column`**: a column the core adds to the neuron table of a MaleCNS graph file when it opens it, naming the column of the medulla of each L1, R7 and R8 neuron the authors assigned ([[graph file format]], section [[graph file format#10. What is added in memory when a file is opened|10]]). No graph file was rebuilt.
- **Channel list 3**: one more sensor channel, `ommatidium`, with a value for each side and pair of hex coordinates (2,808 values; 3,064 sensor values in all).
- **Channel list 4** (2026-11-15, with the jointed body's hinges; phase 8): three more channels at the end, `leg_hinge_angle` and `leg_hinge_velocity` (18 values each) and `leg_hinge_muscle` (48 values), for the two more hinges where the coxa meets the body and the femur's twist. 71 channels, 3,100 sensor values and 144 actuator values in all.
- **The literature harness** has 1,332 more entries, one for each ommatidium with an inner photoreceptor: light becomes random events on its R7 and R8 cells, 2,628 neurons.
- **Off by default**: a creature's brain does not hear `ommatidium` unless a scenario switches it on (`"hear": {"ommatidium": true}`), as it does not hear leg contact.
- **Measured** ([[fidelity]], section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]): the photoreceptors fire, and nothing downstream of them does. The fly does not turn with a drum by this path.
- **Not done**: the outer photoreceptors, R1 to R6, which the dataset does not assign to columns; where each ommatidium really looks; and a model in which a photoreceptor's signal gets through ([[Q023 photoreceptor columns|Q023]], phase 10).

Body:

- **On the ground**: a kinematic walker at a 1 ms step. Forward and turn commands set speed and yaw rate through short lags. Leg phases follow a cycle law ([[stance duration|stance time]] falls with speed by the fit of [[DeAngelis 2019]]; a swing of 30 ms, which is in no article read so far: [[D001 the stepping law of the gait stand-in]]), which gives about 12.6 steps per second at 17.5 mm/s. Tripod coordination. Stance feet stay fixed on the ground.
- **In the air**: a rigid body of about 1 mg with stroke-averaged wing force (hover at amplitude 1, capped near 2.2 body weights), yaw torque from the left-right amplitude difference, linear drag, and an engineered roll and pitch stabiliser. Take-off as an impulse; landing on contact.
- **Other actions**: proboscis extension and ingestion, grooming as scripted programs with a strength, wing extension. The body carries out every behaviour-level actuator channel in the table below, so that whatever the brain or a user commands can be seen.
- **The urge to walk** (`walk_drive`) is not the body's to set (rule 18). A scenario sets it, as a condition of the experiment.

The actions of the reduced body, which are the behaviour-level actuator channels of channel list 2. "Read from" is what the literature harness reads today; a dash means the channel exists and nothing is connected to it yet.

| Behaviour | Channels | Read from | What the reduced body does |
|---|---|---|---|
| Walk forwards and backwards | `walk_forward` | [[DNg100]], [[DNg97]], [[DNp09]]; MDN for backwards | Sets speed; legs step at the rate a fly's would |
| Turn while walking | `walk_turn` | [[DNa02]], [[DNa01]], left against right | Sets yaw rate |
| Sidestep | `walk_sideways` | - | Sets sideways speed |
| Stop | `walk_halt` | The Brake neurons ([[AN19A018]]) | Brakes the walk |
| Escape jump | `jump` | The Giant Fiber | An impulse the way the body faces: a hop, unless the wings are commanded. The direction is [[Q008 escape direction\|Q008]] |
| Take off | `takeoff` | [[DNp02]], [[DNp04]], DNp11 | Wings raised, then a jump into flight |
| Land | `land` | DNp07, DNp10 | Legs extended; flight ends on contact |
| Flight power | `wing_amplitude` (left, right), `wing_frequency` | - ([[Q024 wing power\|Q024]]) | Lift and thrust; a difference between sides turns. With nothing read, the body does not fly |
| Turn in flight | `flight_yaw` | DNa15, DNb01, left against right | Yaw torque |
| Pitch and roll in flight | `flight_pitch`, `flight_roll` | - | Attitude targets for the stabiliser |
| Feed | `proboscis_extend`, `ingest` | [[MN9]]; the pump motor neurons of muscles 11 and 12 | Extends the proboscis; takes in food at the pump rate |
| Groom | `groom` (antenna, head, front legs, abdomen, wings) | DNg62 and DNge078; the DNg12 types; DNg11; -; - | Scripted program for each part |
| Court: sing | `wing_extend` (left, right), `song` (pulse, sine) | -; [[pIP10]] for pulse | Extends a wing and emits the sound other flies hear |
| Court: tap and reach | `foreleg_reach` (left, right) | - | Raises a front leg; taste on contact |
| Court: mount | `abdomen_bend`, `copulate` | [[aSP22]]; - | Bends the abdomen; mounts |
| Threaten and fight | `wing_threat`, `lunge`, `leg_kick` | - | Raises both wings; a strike; a kick |
| Look | `head` (yaw, pitch, roll), `antenna` (left, right) | - | Moves the gaze and the antennae |
- **Internal state**: energy, spent by time, walking and flight, restored by feeding. Coupled to the brain only through a declared gain.
- **Sensors, computed in Rust**: the eye as a lattice of ommatidia that sample the world by ray casting, read in two ways (the light on each ommatidium, for the photoreceptors; and motion, loom and small-target measurements, for the cells that carry those features); odour at two antenna points; taste at the legs and proboscis; touch; leg contact and load; airflow; rotation and gravity. Sensors that report the fly's own motion default to off or to a form with the self-generated part removed, because those loops ran away in several projects.
- **Every sense is to be connected in the end.** The body computes and reports every sensor channel from the start, whether or not the harness uses it. A sense the harness leaves unconnected is not dropped: it is in the table below with what it waits on, and connecting it is planned work.

| Sense the body reports | Connected in the literature harness | What full use waits on |
|---|---|---|
| Leg contact and load | Contact is connected and switched off in scenarios: as encoded it floods the brain | [[Q002 leg contact and flight\|Q002]]: which leg sensors carry standing, and how to encode a steady state |
| Leg joint angle and velocity, stepping phase | Femur velocity only | The same question for the joint sensors; then calibration against the walker. The loops through these ran away in reference projects |
| Wing state (flying or not) | No | [[Q009 image motion response\|Q009]]: how a flight state should gate landing and the other flight commands |
| Rotation, acceleration, gravity, airspeed | No | A gyroscope into the haltere cells produced a runaway spin in two reference projects; needs the self-generated part removed, and [[Q007 antennal mechanosensory subtypes\|Q007]] for the antennal cells |
| Antennal wind and gravity | Yes, as one population | [[Q007 antennal mechanosensory subtypes\|Q007]]: what each kind of cell does |
| Taste on the legs; water and low salt on the proboscis | Sugar and bitter on each leg; sugar, bitter, water, low salt and high salt on the proboscis | [[Q026 leg sugar goes nowhere\|Q026]]: sugar on the legs does not reach the feeding or the halting neurons in the model. Pheromone on the legs needs more than one element ([[backlog]]). [[Q004 high salt cells drive feeding\|Q004]] and [[Q017 water does nothing\|Q017]] for the proboscis |
| Image motion other than yaw and pitch; loom direction; small targets | Yaw, pitch, loom size and growth, target size | [[Q008 escape direction\|Q008]] for direction; a control experiment for each as it is added |
| Vision from the photoreceptors | The inner photoreceptors, R7 and R8, by ommatidium; off unless a run switches it on | [[Q023 photoreceptor columns\|Q023]]: the outer photoreceptors R1 to R6, and where each ommatidium looks. Then a model in which the eye works ([[fidelity]], sections [[fidelity#6. Sign choices\|6]] and [[fidelity#20. Seeing by photoreceptors, and the eye of the animal\|20]]; phase 10) |
| Sound, temperature, humidity, harmful heat and damage, carbon dioxide | No | A source for which cells carry each; the experiment library of phase 11 |
| Energy, water, crop, time of day | No | Slow modulation (phase 10): these act on state, not through fast connections |
| The walking drive | Yes, as an input a run sets | A source of the urge inside the model ([[Q016 resting state\|Q016]]), in place of a supplied one |

World:

- An arena with static obstacles; surfaces to stand on.
- Food with sugar, bitter and water content, a finite amount, and an odour source.
- An odour field with an optional wind-blown plume.
- A looming threat on a trajectory in simulated time, never wall-clock time.
- Light: a directional source plus an ambient level.
- Other flies, each a full body, sensed by sight, smell, contact taste and touch.
- Objects that can be added, moved and removed at tick boundaries, in a fixed order that the recording stores. Objects are plain shapes and do not push or get pushed: a physics library is deferred ([[backlog]], "Dynamics of pushed objects").
- Units: millimetres, milligrams, seconds (from phase 0's collision test).
- Scenario files, and scores reported per term (time to feed, escape distance, energy at the end) beside baselines: standing still, an open-loop clock, a random harness, the crossed harness, blank input.

Later within this phase or after it: walking on walls and ceilings, heat and humidity, sound, uneven terrain.

Tests:

- Physical checks: hover holds height at amplitude 1; cruise speed and [[walking speed]] fall in the real range; gait frequency matches the cycle law.
- One run split into different tick lengths gives the same result.
- Replay from a recording reproduces the state hash at every checkpoint.
- A run driven through the app's command path equals the same run headless.
- Each scenario is run over at least 12 seeds, and the same harness twice gives the noise floor for each score.

Benchmarks: body and world cost per fly-second (target: under 5% of the brain's); eye cost; throughput with 1, 12 and 100 flies in one world.

Done when: under the literature harness the fly feeds, escapes and turns with visual rotation in headless scenarios, each beating every baseline by more than the measured noise. As of 2026-11-14 this is met for turning only (stage 4, above). What stands between the fly and the rest is research, in [[Q026 leg sugar goes nowhere|Q026]] and [[Q008 escape direction|Q008]], not more engineering.

If it does not: the app still ships as a way to watch and probe the brain, and the claims in section 2 are cut to what was shown.

### Phase 6: desktop app

Order and purpose, agreed with the user on 2026-11-14. The app comes after the experiment bench (phase 11, the tooling) and the photoreceptor path (phase 5, stage 5). Its first purpose is to let the user see a test of a hypothesis in a way that makes sense to them: the same scenario played back for two or more arms of an experiment, side by side, with what each arm changes and what was measured. So the app plays back what the bench writes (a report's recordings and traces, [[bench]], section [[bench#6. What a report holds|6]]) before it does anything interactive. The agent does not need the app to do its work; the user needs it to follow and steer the work.

Architecture (traced to evidence in [[R3 app ui]], section [[R3 app ui#10. Recommendations for our Tauri app|10]]):

- The simulation runs on its own thread in the Rust side and owns the clock. The web view never steps it.
- Two pacing modes over one stepping function: interactive (run as close to real time as possible; when behind, the world slows and the factor is shown; neural steps are never dropped) and lockstep (exactly N ticks on request; used by tests, replay and video export).
- Commands from the view go into a queue, are applied at tick boundaries, are acknowledged with the tick they took effect, and are written to the recording. Dragging sends a target; the view draws the position the simulation returns.
- Snapshots to the view are small, binary and versioned, pushed at 30 to 60 Hz: poses, object changes, decoded outputs, per-unit rates, spikes per tick, the real-time factor. Heavy data (spike indices, the eye image, a raster) is sent only while its panel is open. A late snapshot is counted, never fatal.
- Rendering with three.js on WebGL. With the brain in Rust the view needs no GPU compute. Eleven reference projects use it, including for clouds of 127,000 to 165,000 neurons.
- The fly model is our own reduced mesh derived from the flybody meshes (Apache-2.0), with a notice file. (Done 2026-11-15: `bodies/fly-figure.json`, written by `uv run body-figure`; [[app design]], section 8.)

Panels, in the order the reference projects found them useful:

1. Transport and clocks: pause, single step, speed, simulated time, real-time factor, compute time per tick.
2. The 3D world: orbit and follow cameras; tools to place food, odour, light, obstacles and flies; drag to move.
3. Decoded outputs beside the raw left and right rates of the neurons each one reads, with silence shown as "no signal".
4. Meters for named populations.
5. Sensor views: the two eyes, odour, taste.
6. Engineered parts and run conditions as switches, with a visible tag for whichever layer is driving the body.
7. The neuron cloud with spike flashes; click to select or stimulate.
8. A raster for a fixed sample of neurons.
9. Recording, replay and the event log.

Tests: snapshot layout generated from the Rust definition, with fixtures checked on both sides; the headless-equals-app test from phase 5; a smoke test that opens a scenario, steps and closes.

Done when: you can open a scenario, watch the fly, add and move food, a light, an obstacle and a second fly while it runs, trigger a loom, switch a control on and see the output change, and replay the session exactly.

### Phase 7: release

Put off, with the user, on 2026-11-14. Nothing is released until the project is in a stable, working state with a good deal of testing behind it, so that a researcher who picks up the first release is not put off by it. The phases after this one go ahead without it; phase 9 is listed as needing it and does not.

- Wheels for macOS arm64 and Linux x86-64; the same golden state hash on both in CI.
- An app bundle for macOS.
- A notices file: data licences (MaleCNS is CC BY; FlyWire is stated as CC BY-NC by several projects and must be checked at the source before anything derived from it is redistributed), the fly mesh, and the eye column table, which has no stated licence.
- Final [[fidelity]] and [[benchmarks]].
- A README covering install, the first run and what the fly does and does not do. You said you intend to write the docs yourself, so this is a draft for you to replace.

### Phase 8: articulated body

Exploratory, and expected to fail at first. The aim is a body with the fine motor control a real fly has, as a second implementation of the body interface, so that there is something to refine.

Decided with the user on 2026-11-14:

- **Both bodies stay, and the app is to offer both.** The reduced body takes commands such as "walk forwards" and is what a robot or a drone is driven through; the articulated body is driven muscle by muscle and is for research on the nervous system. Neither replaces the other.
- **The order.** First the steps that are tooling (1 to 3 below: the physics, the leg at the grain of the motor pools, the unmodified brain's baseline). Then a review of the literature, at least one. Then step 4, the changes to the brain, which the review feeds. That the first part will not look like progress is accepted.
- **The physics is chosen by building the candidates and measuring them**, not by argument.

Decided with the user on 2026-11-15, after the measurement ([[body physics]]) and the review of what it implies ([[body engine review]]): **the physics is an engine of our own, written for an articulated animal, in the core, in plain Rust.** MuJoCo is not a dependency (it would bring C++ into the project); it is the reference the engine is checked against, run from Python by a tool, as Brian2 is for the kernel. Rapier is not used.

The engine's scope, which is not to grow without a body in the repository needing it:

- A tree of hinges on a free body. A body with no hinge is a loose rigid thing, so that the things of the world can later be bodies of the same engine.
- On a joint: a servo (a target, a stiffness, a damping, a limit on its torque), a spring, a damper, an added inertia, stops at the ends of its range, and a plain torque for what is not a servo.
- Contact of points on a body with the ground: soft, with friction that grips and slides. Adhesion, capsules and contact with shapes come with the leg model and the world.
- The force at each point of contact, read back.
- Every stiff force taken at the end of the step, so that the step need not shrink for it.
- The same bits on every machine: its own sine and cosine, fixed orders, a hash of its state.

When to think again is written in [[body engine review]], section 9.

**Built on 2026-11-15** (`crates/drosophila-core/src/physics`; tests in `tests/physics.rs`):

- `Mechanism`: a body as data (a free root, hinged links, pads), read from and written to JSON to the last bit. `Hexapod` makes the two test bodies.
- `Engine`: the articulated-body algorithm; servos, joint springs, dampers and stops, and the ground, all taken at the end of the step; the force at each pad; a hash of the state. Nothing is allocated in a step.
- Its own sine and cosine, the same on every machine.
- Tests against physics: a dropped ball falls by the integration's own rule and settles where the ground's spring carries it; energy and momentum errors halve with the step; the test fly stands at rest and walks the same at half the step; a fly with tarsal segments of 0.00005 mg does too, with no inertia added; stops and servo limits hold where they must; a run's hash is pinned.
- Tests against another engine: `uv run body-golden` runs the same bodies and commands in MuJoCo and stores what it did; the core compares (10% on the simple fly; 15% on the one with tarsi, where MuJoCo's own answer is not firm: [[body physics]], section [[body physics#7. MuJoCo on a fly with tarsal segments as light as a real one's|7]]).
- Not in it yet, of the scope above: adhesion, capsules, contact with anything but the floor, and a pad that slides taken at the end of the step.

**What the user wants of it later** (2026-11-15), which the design is to leave room for and which is not built now:

- **Things that obey physics at a fly's scale.** A looming object is now a sphere that travels in a straight line; it should be able to be a sphere that is dropped and falls, with a mass, and meets what it lands on. So a thing is to be a body of this engine, and contact is to be between bodies and not only with the ground.
- **Places that look like somewhere**, most of all once the photoreceptors are connected: a table top with the things found on one, a kitchen, something natural. If the fly is anything like a fly it should be put somewhere a fly would know and not in a grey grid. So the world's geometry is to serve both contact and sight (phase 12).

Starting facts:

- MaleCNS has 381 leg motor neurons whose types are muscle names, and 67 wing motor neurons. Those are the fly's actual degrees of control, and far fewer than "every joint".
- The Shiu model is the obstacle, not our code. It makes every neuron a spiking cell with one set of constants. The nerve cord circuits that produce stepping rely on non-spiking neurons, rhythm generation and feedback from the legs, none of which it has. Two projects drove legs from its motor neurons and the fly fell over; one drove wings and found the motor neurons do not distinguish flight from standing.
- So this phase is as much about the brain model as the body. Rule 14 exists for it.

Work, in rough order:

1. Choose the physics. **Measured on 2026-11-14 ([[body physics]]):** a solver of our own, Rapier and MuJoCo on one test fly. Ours and MuJoCo cost the same for a tick and agree; Rapier is 13 to 60 times slower, in single precision and in double. Recommended: our own in the core, checked against MuJoCo as the kernel is against Brian2. On 2026-11-15 the user ruled out MuJoCo as a dependency and asked what writing our own implies: [[body engine review]] (a walking fly needs about a tenth of a general engine; Rapier's slowness is its design; one idea taken from MuJoCo's documentation let our solver handle a real leg's mass ratios). Not yet decided. What was written before the measurement: Phase 0 measured Rapier's articulated joints: stable at fly scale in millimetre units, but too slow for more than a few flies. Start with Rapier for a single fly, since it is already in the world, and measure MuJoCo with the flybody or NeuroMechFly model before committing to either.
2. A leg model at the grain of the motor pools: six muscle groups per leg, joint angles, load and contact fed back through the proprioceptive and touch units. **Built on 2026-11-15**: `JointedBody` (`crates/drosophila-core/src/sim/jointed.rs`), the flybody model's legs (48 joints) on the project's engine, three joints to a leg driven by the six muscle groups of the channel list, reporting joint angles and speeds, contact and load on the channels there already were. A scenario chooses it with `"body": "jointed"`. Its stand-ins are in [[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]; what it costs in [[benchmarks]] (2.2 ms for a 20 ms tick). It has no brain connected yet: the harness has no entry for `leg_muscle`, and which motor neuron belongs to which group is [[Q028 leg motor neurons|Q028]]. **Changed 2026-11-15**: the legs have the flybody model's eleven hinges (66 joints), six of them driven, by twelve muscle groups to a leg; the channel list is at version 4 for the hinges it had no channel for (`leg_hinge_angle`, `leg_hinge_velocity`, `leg_hinge_muscle`); 3.1 ms for a 20 ms tick. With the three joints it had at first a front foot could hardly be lifted ([[findings]], entry [[findings#31. The jointed body can hardly lift a front foot behind where it stands|31]]).
3. Read the motor units directly and record what the unmodified model does. This is the baseline to improve on.
4. Then iterate on the brain side, each change declared: graded transmission for cord interneurons, a rhythm source, calibrated feedback gains. Compare each against the gait the reduced body produces and against real stepping data.

There is no "done when". After each iteration, record in [[fidelity]] what the fly can do with the articulated body and which additions it took.

### Phase 9: training

After the first version. A pipeline that modifies connections, in two forms:

- **Offline**: produce a changed graph file and simulate it. This reuses the derived-graph mechanism from the controls and the round trip in phase 4.
- **Online**: weights change while the fly runs, through the per-fly overlay (rule 15) and a learning rule in the kernel.

**Reward and punishment as a direct input** (decided 2026-11-14 to wait for this phase). Two sensor channels, `reward` and `punishment`, connected by the harness to the [[dopamine]] neurons of the mushroom body (316 in the PAM cluster, 16 in PPL1), with a one-line call in the Rust crate and in Python. It is built together with the first learning rule and not before: until a connection can change, the input has no effect that could be measured, and so nothing to check it against. Design notes are in [[backlog]].

Start with the mushroom body, where a real fly's associative learning happens and the synapses involved can be identified in MaleCNS. Every result is compared with the same training on a shuffled graph. Six reference projects tried plasticity and none showed behaviour improving through it, so this is exploratory and has no "done when".

### Phase 10: modulation

The Shiu model has one kind of connection: a fast push on the target's voltage. Real flies also signal slowly, through chemicals that change how strongly neurons respond over seconds to minutes. Phase 1 counted what is at stake in MaleCNS: 541 [[dopamine]], [[serotonin]] and [[octopamine]] neurons with 435,541 outgoing connections, which the `shiu` policy treats as fast excitation and the `cautious` policy leaves out. Neither is what the fly does.

The connectome cannot supply these mechanisms, so this phase is research first and code second.

Work, in order:

1. **A literature survey**, written to `vault/report/modulation research.md`. For each modulatory system, and for each cell type where it is known:
   - which receptors the target neurons carry, and whether the effect raises or lowers their responsiveness;
   - how strong the effect is and how fast it builds and fades;
   - which behaviour it is known to change, with the experiment that showed it;
   - what is established, what is disputed and what is unknown. Every entry carries its citation.

   The same survey covers three related gaps in the fast model:
   - fast transmitters whose sign depends on the receptor ([[glutamate]] excites some targets);
   - the 3,177 neurons with no usable transmitter prediction, where an experiment may have identified the transmitter;
   - neuropeptides, which the transmitter table does not cover at all.
2. **Sign overrides from the survey**, as a named sign policy with a source for each override. This needs no new mechanism and can be tested as soon as phase 3 is done.
3. **A modulation mechanism** in the kernel: a slow variable per target neuron, driven by spikes arriving over the modulatory edge set, acting on the neuron's gain (rule 16). Its parameters are per transmitter and receptor class and come from the survey. Where the survey has no number, the parameter is marked as fitted or guessed, never left looking measured.
4. **One system at a time**, starting where the published evidence is strongest. Each is a declared addition with an off switch, listed with its sources.

Tests: each mechanism must reproduce a published effect that the plain model does not, and is compared against two controls: the mechanism switched off, and the modulatory connections shuffled among targets. With every mechanism off, results are bit-identical to the plain model.

There is no "done when". After each system, [[fidelity]] records what was added, what it reproduces, and which of its numbers are measured, fitted or guessed.

What is not known yet: whether published data is detailed enough to set these parameters for more than a few well-studied circuits. The survey answers that before any mechanism is built.

### Phase 11: experiment library

Added 2026-11-14. The aim of the project is to move both the typing of neurons and the model towards the real fly, by designed experiment and by selection. Selection on behaviour alone cannot do that: with typing and model both free, many wrong combinations give the same behaviour, and a search finds the model's strongest paths, not the fly's (section 8). What tells a right combination from a wrong one is what told real neurons apart: silence one, activate one, record one, and compare with what the fly does. This phase makes that a tool and a score.

It needs only the kernel and the harness, so it can start after phase 4 and run beside phase 5.

Work:

1. **An experiment as data.** One file per published experiment:
   - the stimulus (channel values, or neurons driven directly);
   - the intervention (neurons, named by type and side, silenced or activated; or none);
   - the observation (neurons or actions read, and over what time);
   - the expected outcome and how sure the source is of it: a direction ("silencing X abolishes Y"), a size where the paper gives one;
   - the citation.

   An outcome a paper reports only in words is encoded as a direction with a threshold, and marked so.
2. **A runner in Rust**, bound in Python (rule 17). It runs an experiment over at least 12 seeds, with the intervention and without, and on a rewired graph; it returns the effect, its spread and whether the expectation is met. The kernel already has the interventions (silencing, a held current, driven input, per-fly weights) and the readouts (counts by group, a spike log).
3. **A score.** The share of experiments a given typing, sign rule, model preset and harness reproduces, reported per experiment and never only as one number. It is reported for `shiu` and for `settled` first.
4. **Tools for finding out, not only for checking:**
   - an ablation screen: silence each cell type between an input and an output in turn, and rank them by how much the output changes;
   - an activation screen: the input-output atlas of phase 4, for any set of neurons;
   - candidate paths from the graph (`drosophila.research`), to choose what to screen;
   - recordings of chosen neurons over time, for comparison with published traces.
5. **Two sets.** Experiments used while changing the typing or the model, and experiments held back to test the result. A model tuned on every experiment it is scored on shows nothing.
6. **The first entries**, where the outcome in the fly is published and the neurons are named in MaleCNS:
   - the three silencing experiments the model's authors ship with their sugar result (reproduced on FlyWire in phase 3);
   - bitter suppressing the sugar response;
   - the four pathways of phase 4;
   - from Sapkal et al. 2024, whose full text gives the outcome of each in the fly or in the authors' own model ([[references]]): feeding stops walking and silencing the neuron Foxglove restores it; activating [[DNg100]] or [[DNg97]] starts forward walking and silencing [[DNg100]] slows it; the Brake neurons stop all walking; sugar recruits the feeding halt neurons and not the grooming commands, and head bristles the reverse ([[findings]], entries [[findings#5. Wind and tilt give grooming and backing up, not balance|5]] and [[findings#6. Feeding stops walking|6]]);
   - activation of single descending types against their published behaviours, from the MaleCNS authors' function table (backwards walking, antennal grooming, landing, song);
   - leg contact stops flight, through inhibitory ascending neurons ([[Kuo 2026|Kuo et al. 2026]], a preprint), where the model currently does the opposite ([[findings]], entry [[findings#13. The flight motor loop after a loom|13]]).

   Full citations for every article used are kept in [[references]], with how far each was checked. Open questions that would become entries are tickets in `vault/question/`.

Each discrepancy the library finds goes into [[findings]] with a test that could separate its four possible causes: the typing, the model, the way the harness encodes the stimulus, and the reconstruction of this one animal.

For the search: this score is a fitness that a strong wrong path cannot satisfy, because the experiments say which neurons must matter and which must not. It does not replace behaviour in a world; it constrains it.

**The tooling, built 2026-11-14** ([[bench]]; `crates/drosophila-core/src/bench/`), ahead of the literature work, so that a hypothesis can be tested as soon as it is stated:

- A variant of the fly as data: model constants, signs, connections, a control condition, neurons silenced, muted, held or scaled, and sensor values held. Graph changes are made in memory in half a second. A preset is a variant, and `settled` made this way is the built graph file edge for edge.
- An experiment as data (item 1), the runner (item 2), expectations with sources judged against the noise, a share met (item 3), a silencing and an activation screen with candidates found in the graph (item 4), a `held_out` mark (item 5), traces, and recordings to play back.
- A command, `flybench`.
- Four experiments written, 12 of 16 expectations met under `settled` ([[fidelity]], section [[fidelity#19. The experiment bench: first runs|19]]).
- Not built: bindings in Python; the candidate paths of `drosophila.research` joined to the screen; expectations about a time course; the score recorded for `shiu`.

There is no "done when". A first milestone: twenty experiments encoded with sources, the runner, and the score for both presets recorded in [[fidelity]].

What is not known yet: how many published experiments are stated precisely enough to encode. The literature work is shared with phase 10's survey.

### Phase 12: environments

Added 2026-11-14 at the user's request. Out of scope for phase 5, which builds one arena and the machinery; this phase is what makes the world varied. It matters for two reasons: people will want to play with it, and, more important, varied environments are varied experiments.

Phase 5 already gives the pieces this needs: scenario files, objects that can be added, moved and removed at tick boundaries with every change recorded, food with taste and odour, a looming threat, other flies. Phase 6 gives the app's tools for placing things.

Work:

1. **An environment as data.** The scenario format of phase 5, extended to describe a whole place: surfaces and their orientation (floor, wall, ceiling, a leaf), light and its daily cycle, wind, temperature and humidity, and what is in it at the start.
2. **A library of environments**, each a file. The user's emphasis (2026-11-15): places that resemble somewhere a fly would know (a table top with common things on it, a kitchen, a natural setting), which matters most once the photoreceptor path carries sight, since a faithful fly in a grey void is being asked to behave where no fly has been. This needs surfaces and shapes that are both seen and touched, from one description.
   - an empty arena, as the control for all the others;
   - places a fly lives: a fruit bowl, a kitchen surface, a plant;
   - places built for experiments, modelled on the apparatus real fly experiments use, so that a result in one can be set beside a published one: a choice chamber for two odours, an open field, a flight arena with a moving surround, a wind tunnel with an odour plume, a chamber for two flies.
3. **Things to drop in while it runs**, each described as data: its shape, what it gives each sense (how it looks, its odour as a profile over glomeruli, its taste on contact, its heat), and how it behaves.
   - Food: fruit at stages of ripeness, a drop of water, food that is bitter or harmful.
   - Predators: something that stalks and strikes, something that swats. A predator is a scripted, seeded policy; what the fly sees of it is a small moving target and then a loom, which the body already measures.
   - Other flies, of either sex.
   - Sources: a light, a heat source, a fan, an odour.
   - Obstacles and surfaces.
4. **The same interaction everywhere.** Adding, moving and removing an object is one command with one meaning in the Rust crate, in Python and in the app, applied at a tick boundary and written to the recording, so that a session someone played with can be replayed exactly and used as an experiment.
5. **Environments as assays.** Where an environment copies a published experiment, it carries that experiment's expected outcome and citation, and becomes an entry of the experiment library (phase 11). This is how a whole-animal result, and not only a firing rate, gets compared with the fly.

What has to be looked up, not invented: which odours a ripe fruit gives off and which receptor neurons they excite; how real predators of flies approach; the dimensions and protocols of the apparatus copied. Each goes in [[references]].

There is no "done when". A first milestone: five environments, six things to drop in including one predator, each usable from the Rust crate and Python, and two assay environments with a published outcome to compare against.

---

## 7. Testing, benchmarking and working method

- **Three levels of fidelity test**, kept separate: the step against Brian2 on small networks (exact), the whole network against published firing rates (statistical), behaviour against controls (statistical, over seeds).
- **A test threshold is never loosened to make it pass.** A failing fidelity test changes the code or is recorded in [[fidelity]] as a known difference with its size.
- **Every benchmark figure carries the result hash of the run it timed**, the hardware, the dataset and the condition. One project retracted a 213-fold speed claim that came from extrapolating a short run.
- **Seeds**: every statistical test fixes its seeds, uses at least 12 for a comparison, and reports the spread.
- **Two living records** hold results: [[fidelity]] and [[benchmarks]]. No other write-ups unless you ask.
- **Each phase** starts by checking `vault/agent/`, ends with a worklog entry and an update to the status column here, and stops at its "done when" for you to look before the next begins.
- **Readability**: your roadmap has you reimplementing this to learn it. The dense kernel and the oracle are kept short and plain for that reason, and speed work goes in the lazy kernel beside them.

---

## 8. Risks

| Risk | Evidence | What the plan does |
|---|---|---|
| The kernel is slower than real time | Best comparable CPU kernel: 0.2 to 0.66 times real time on MaleCNS | Measured in phase 2, before anything depends on it. The app shows slow motion and the factor. Four fallbacks are listed in phase 2 |
| The model shows little beyond reflexes | No project shows the real wiring beating a control on a task longer than a short pathway | Section 2 sets the expectation. Phase 4 has a stop point before the world and app are built on it |
| Engineered layers end up doing the work | In one project a graph-only score was 0.12 against 0.62 with its helpers | Every such layer is declared, shown in the app and switchable. Scenario scores are always reported beside baselines |
| The MaleCNS weight scale is wrong | Fourfold disagreement between projects; MaleCNS has 1.9 times the input contacts per neuron of the graph the value was fitted on | Phase 3 sweeps it against two pathways with controls |
| Tauri or the eye in Rust costs more than expected | Measured in phase 0: Tauri channels have about 30 times headroom; the eye is under 3% of real time per fly | Closed on macOS. Windows and Linux are untested |
| Licences | FlyWire stated as non-commercial; eye column table unlicensed; Nern eye maps GPL | Ship MaleCNS only; FlyWire stays a validation download; check the column table before using it |
| The plan is large | | Each phase ends in something that runs. Phases 0 to 4 are a complete Python toolkit without the world or the app |

### The evolutionary search

You asked for design compatibility, not an assessment, but the research turned up evidence you should have before the search is built:

- **Nobody has searched over an input mapping.** The nearest attempt searched an output mapping (1,314 descending rates to two walking commands) with 64 flies for 40 generations. It learned nothing: 19 ± 101 against 37 ± 138 for standing still.
- **Many mappings may be equally fit.** Readouts chosen by how strongly they respond differ from the literature's. A fitted readout on a scrambled graph beat the real one fourfold in one project. If any strong path from a sensor to an output is a solution, the search can converge on the model's strongest paths and not the fly's.
- **The literature mapping may not be the fittest in our simulator.** The premise needs it to sit near a fitness peak. On whole-animal scores so far, shuffled wiring is not worse: survival of 164.9 shuffled against 154.8 intact in one project.
- **Fitness is noisy.** A change known to do nothing moved one project's score by 0.10 on a 0 to 1 scale.
- **Throughput.** A modest search is about 1.5 million fly-seconds. That is 43 hours at 10 fly-seconds per wall-second and 89 days at 0.2. On one 12-core machine at the model's full step we should expect the low end.
- **Mating.** Almost no sensory or motor neuron is annotated as dimorphic. The male data has 1,258 male-specific neurons that could be removed, but no female receptivity circuit to add. A female brain-and-cord dataset (BANC) exists; it is a sparser reconstruction and would need its own calibration.

None of this rules the idea out. It says a search needs a fitness that a strong wrong path cannot satisfy, which is what phase 11's library of published experiments is for. It also says the search should begin on the short pathways where the right mapping is known to win, with the answer hidden, before it is tried on survival in a world. Three experiments do that with only the kernel and the harness format: the atlas (in phase 4), planted-mapping recovery (hide which units carry sugar and see whether a search returns them, then repeat on a shuffled graph), and a noise floor. If recovery fails there, it will not succeed in the world. Details are in [[R4 search multifly]], section 9.7.

A practical point for the mapping's grain: a gene per neuron is about 20,000 genes. A gene per unit, with left and right tied, is a few hundred, and the MaleCNS authors themselves analyse sensorimotor flow at 9 modalities by 11 motor domains.

---

## 9. First steps

1. You answer the decisions in section 3, or let the recommendations stand.
2. Phase 0: the workspace, the check command and the three short tests.
3. Phase 1, then phase 2 up to the dense kernel passing the Brian2 files. That is the first point where the project has a brain that provably matches the reference model.

In parallel from the end of phase 0, if you want it: the body and world of phase 5 against a scripted brain, which has no dependency on the kernel.

---

## 10. Sources

- [[reference review]] and `reference-review/`: the first review of the 48 reference repositories, aimed at the prototype's API.
- `vault/report/plan-research/`: four further reports written for this plan, with file and line evidence.
  - [[R1 kernel]]: kernel internals, tests against Brian2, determinism, measured speeds, a proposed kernel design.
  - [[R2 body world]]: flight and walking models, sensor models, real-fly numbers, proposed channel lists and environment features.
  - [[R3 app ui]]: stacks, the simulation and view split, panels, replay, assets, a proposed app architecture.
  - [[R4 search multifly]]: search attempts, evidence on the premise, multi-fly throughput, dimorphism and female data, the size of the mapping, early experiments.
- [[research and design]]: the original research document. Parts are superseded; phase 0 corrects it.

Figures quoted from other projects are their own reports unless this plan says they were checked. Counts from the MaleCNS annotation file were computed from our local copy.
