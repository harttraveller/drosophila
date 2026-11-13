# R3: application and UI architecture in the reference repositories

Date: 2026-11-13. Read-only research for the Tauri app plan. Nothing in the reference repositories was run, built or imported.

## 0. How to read this

**Evidence tags**

| Tag | Meaning |
|---|---|
| **[S]** | Read in source by one of five sub-readers I dispatched |
| **[S✓]** | Read in source and re-checked by me at the cited lines |
| **[P]** | Stated by the project in a README, note or ADR. Unverified |
| **[P✓]** | Stated by the project; I confirmed the text is there, not that it is true |
| **[I]** | My inference. Where it rests on general knowledge and not on the repositories, I say so |

Paths are relative to `.local/reference/`.

**Limits of this review**

- I re-checked about 40 of the sub-readers' claims at the cited lines and all held. The rest are [S] or [P] on their word.
- Every priority repository has a single squashed commit, so commit history holds no UI regrets. Regrets below come from decision logs, ADRs and docs.
- **No repository uses Tauri.** The only hit for "tauri" is a Draco decoder file. Nothing here tests WKWebView, Tauri IPC or a Rust-to-webview stream. Those items are marked "needs a spike".
- I could not count soma-position coverage in our cached MaleCNS file (no `pyarrow` available). The coverage figure below is a project's code comment.

**Corrections to the brief and to the earlier review**

- `Jhongdlp--FlyBrain`'s Rust engine is a 2D arena game world, not the brain. The brain is offline Python (`fly/red.py:17-18`, `fly/cerebro.py:31`) and the browser only replays recordings [S]. Its value to us is the engine boundary and replay discipline.
- `Connectome-OS` contains a README and screenshots only. It claims a Rust `ui_server` streaming Server-Sent Events to a Vite page (`README.md:139,234-235`) [P].
- `neuroterrarium`'s telemetry sequence numbers and dropped counts are a design note, not code (`docs/FULL_SCALE_DESIGN.md:21`) [S✓]. `reference-review.md` section 4.4 reads as if they were implemented.
- flybody's meshes are Apache-2.0 in the repository. I found no CC-BY wording anywhere in `flybody/` [S✓].

---

## 1. Stacks

| Project | Shell | Renderer | Framework | Brain kernel host | Body physics host |
|---|---|---|---|---|---|
| `Lulzx--fly-brain` | browser | three.js `WebGLRenderer` (`src/arena.js:103,150`) | none | one Web Worker per fly, WASM SIMD or WebGPU compute; connectome in a shared `WebAssembly.Memory` (`src/brainsetup.js:15`) [S] | MuJoCo WASM in the same worker [S] |
| `webgpu-fly` | browser | two `WebGLRenderer`s (`src/viewer.ts:80`, `src/room.ts:107`) | none | WebGPU compute driven from the main thread (`src/sim.ts:48`) [S] | MuJoCo WASM on the main thread inside `requestAnimationFrame` (`room.ts:625-668`) [S] |
| `closed-loop-fly` | browser | `WebGLRenderer` (`src/loop.js:32`) | none | one Web Worker, WebGPU with a JavaScript fallback (`src/worker.js:111-131`) [S] | cartoon rigid body on the main thread [S] |
| `xhoxe2--fly-brain` | browser | `WebGPURenderer` with forced-WebGL fallback (`src/scene.ts:196-201`) | none | CPU TypeScript in a Web Worker [S] | same worker [S] |
| `barfly` | browser | `WebGLRenderer` (`src/bar.ts:215`) | none | CPU in a Web Worker [S] | none (procedural rig) |
| `neuroterrarium` | browser | react-three-fiber on WebGL (`src/Scene.tsx:326-343`) | React 19 | 48-neuron toy in a Web Worker [S] | toy body in the worker |
| `Jhongdlp--FlyBrain` | browser | three.js, orthographic | none | none live; recorded spikes replayed | Rust game engine as raw `extern "C"` WASM on the main thread (`engine/src/wasm.rs`) [S✓] |
| `gnat` | native Wayland layer-shell | software ARGB canvas, no GPU (`gnat-overlay/src/layer.rs:264-296`) | none | in-process, on the overlay thread [S] | same |
| `desktop-fly` | native AppKit + SceneKit; Electron port | SceneKit; three.js in Electron | none | inside the SceneKit render delegate (`main.swift:854-873`) [S] | same |
| `desktop-fly-linux` | GTK3 + cairo | analytic 2D | none | single GLib loop (`app.py:440-442`) [S] | same |
| `neurocraft-fly-public` | Minecraft Fabric mod | game | none | separate Python process, WebSocket on loopback, JSON (`docs/adr/0003`) [S] | the game |
| `fly-brain-minecraft` | Minecraft mod | game | none | in-JVM daemon thread per fly (`BrainRunner.java:12-45`) [S] | the game |
| `flyverse-core` | pygame console | pygame | none | optional own thread with mailboxes (`flyverse/async_brain.py:31-149`) [S✓] | Python |
| `doomfly` | browser, React 19 | canvas 2D, SVG, three.js | React | Python + C++ server; HTTP polling of 1 s segments (`doom/broadcast.py:10-13`) [S✓] | ViZDoom |
| `flywire-neuro/web` | browser | three.js r128 from a CDN | none | FastAPI + WebSocket (`web/backend/main.py:22,30`) [S] | MuJoCo in Python |
| `snedea--flybrain` | browser; iOS WKWebView loading local files | canvas 2D + three.js | none | Web Worker at 10 Hz (`js/sim-worker.js:29`) [S] | none |
| `NullLabTests--flybrain` | pygame | pygame | none | same thread [S] | none |
| `flygym/wasm` | browser | three.js 0.169 | none | none | MuJoCo WASM (`wasm/shared/scene.js`) [S✓] |
| `Fly-Brain-AI/FlyBrainViz` | Unity 6 | Unity | none | replayed JSON | replay |

Pattern: three.js on WebGL is the renderer in 11 projects (10 browser pages and the Electron port). Only `xhoxe2--fly-brain` uses three's WebGPU renderer, and it keeps a WebGL fallback. `Lulzx--fly-brain` considered the WebGPU renderer and declined because its custom shaders would need porting (`docs/fly-browser-performance.md:136-143`) [P].

---

## 2. Simulation and view split

### 2.1 Pacing and the slow-brain policy

| Project | Who owns the clock | Owed-time rule | Shows real-time factor |
|---|---|---|---|
| `Lulzx--fly-brain` | worker loop on `setTimeout(0)` | adds `min(100 ms, elapsed) * speed`; at most 8 ticks or 8 ms per turn; debt capped at 50 ms; awaits the GPU queue before continuing (`src/sim/fly.worker.js:60-74`) [S✓] | yes, sim seconds per wall second over 1 s (`src/arena.js:443`) [S✓] |
| `xhoxe2--fly-brain` | view requests 20 ms advances | budget capped at 40 ms; one request in flight (`src/main.ts:419-441`) [S✓] | yes, "x.xx× actual speed" plus compute ms per 20 ms [S] |
| `barfly` | view requests steps | budget capped at 4 frames; one in flight (`src/main.ts:147-152`) [S] | no |
| `closed-loop-fly` | **lockstep**: the scene advances one fixed 1/60 s frame only when the worker's reply arrives (`src/loop.js:113-145`) [S✓] | none needed | yes |
| `desktop-fly` | fixed 1/120 s tick for the whole loop; accumulator capped at 0.1 s (`Sim.swift:56-69`) [S✓] | drops beyond the cap | no |
| `gnat` | compositor frame callback; `dt` clamped to 50 ms; at most 50 one-ms steps (`gnat/src/app.rs:234-235,484-488`) [S✓] | silently drops | no |
| `Jhongdlp--FlyBrain` | fixed 60 Hz tick; at most 5 ticks per frame, then debt set to 0 (`web/src/main.ts:790-803`) [S✓] | drops | no |
| `fly-brain-minecraft` | brain thread phase-locked to 50 ms; drops backlog when more than 10 ticks behind (`BrainRunner.java:107-113`) [S✓] | drops | yes, `RT x.xx`, red below 0.9 [P✓] |
| `doomfly` | sim thread; "Never silently skip steps when the host is slow" (`doom/server.py:123`) [S✓] | world slows | yes, `clocks.speed` |
| `NullLabTests--flybrain` | accumulator capped at 0.25 s, 8 steps per frame; switches itself to STEP mode when the factor stays below 0.25 (`flyboard/ui.py:162-174`) [S] | world slows | yes |
| `neurocraft-fly-public` | the game never waits; late commands are replaced by neutral ones | see 2.3 | in status |

- Nobody queues unbounded work. Everybody caps debt, then either slows the world or drops time.
- `closed-loop-fly` records why it chose lockstep: at 0.17 times real time "a free-running renderer would only show stale frames, and gating makes every bench deterministic" (`DECISIONS.md:229-235`) [P✓].
- `desktop-fly` records why the tick must cover the whole loop: holding sensory feedback per display frame "changes the model at 60 vs 120 Hz". After the fix, 60 and 120 Hz displays gave identical contact counts, 12,868 motor spikes and displacement 10.643657 (`EVALUATION.md:80`) [P✓].
- `xhoxe2--fly-brain` tests that 60 calls of 1000/60 ms equal one 1000 ms call, voltages included (`src/embodiment.test.ts:100-121`) [S✓].
- `webgpu-fly` runs a fixed number of physics steps per display frame, so body speed depends on refresh rate. Its README admits this [P]. Avoid.

### 2.2 What crosses the boundary

| Project | State message | Encoding | Rate | Sequence / back-pressure |
|---|---|---|---|---|
| `Lulzx--fly-brain` | `pose`: per-body `xpos`, `xquat`, sim time `t`, decoded commands, energy, feeding, behaviour label, position, yaw (`fly.worker.js:53-58`) [S✓] | typed arrays transferred; the rest structured clone | 30 Hz wall | none; sim time only |
| same, heavy data | full membrane trace (165,122 floats, about 660 KB), group rates, 2 × 721 eye values (`fly.worker.js:40-43`) [S] | copied | **pulled** every 120 ms, only for the selected fly with the panel open (`arena.js:269`) [S] | pull is its own back-pressure |
| `closed-loop-fly` | `frame`: `generation, frame, tick, substeps, spikes, rates` (about 40 named means), `firing: Uint32Array`, `counts: Uint16Array`, timing (`src/worker.js:260-267`) [S] | sparse spike list, transferred | one per sim frame | `generation` discards stale replies after reset |
| `xhoxe2--fly-brain` | `frame`: `id, state, indices: Uint32Array, computeMs` (`src/brain.worker.ts:56-72`) [S] | sparse, transferred | per 20 ms advance | `id` must match the last request |
| `barfly` | `FrameResult`: `id, simMs, wallMs, spikes, spikeT, counts` per tracked group (`src/brain/protocol.ts:60-84`) [S] | transferred | per step | `id` |
| `neuroterrarium` | whole `Frame` including the full path history (`src/sim/protocol.ts`) [S✓] | structured clone | every 50 ms | none |
| `fly-brain-minecraft` | `BrainTelemetryPayload`: mode, reflex flag, spikes per tick, real-time factor, channel values, population rates, retina bytes, spike sample (`net/BrainTelemetryPayload.java:5-50`) [S] | binary varints | every n ticks | none |
| `doomfly` | `schema, run_id, sequence, generated_at_ms, clocks{wall, neural, game, speed}, action, readouts, retina, raster{128 fixed ids, bins}, audit` [S] | JSON, 1 s immutable segments | 8 Hz | player sorts by `sequence`, plays out 2.5 s late, never fills gaps (`doom-ui/lib/broadcast-player.ts:20-37`) [S] |
| `neurocraft-fly-public` | see 2.3 | JSON, at most 64 KiB per frame | 20 Hz | full |

- **Interpolation.** Only `Lulzx--fly-brain` interpolates: position lerp and quaternion slerp between the last two poses, one pose interval late, never extrapolating (`arena.js:420-434`) [S✓]. `doomfly` states the same rule (`docs/doomfly-3d-spectator.md:35`) [P]. Everyone else draws the latest tick.
- **Zero-copy state.** `Jhongdlp--FlyBrain` exposes one fixed-stride `f32` buffer through `state_ptr` / `state_len` and JavaScript views it in place (`engine/src/wasm.rs:255,263`) [S✓]. Two lessons recorded in that file: the TypeScript side duplicates the layout constants by hand (`web/src/engine.ts:22-37`), and a helper once wrote into the state buffer and overwrote the tick (`wasm.rs:63-66,390-405`) [S].
- **Designed but not built.** `neuroterrarium`'s full-scale note asks for bounded tick-stamped windows of population counts and a small chosen neuron sample, with "window length, sequence, dropped-window counts and normalization, so 'quiet' cannot silently mean 'not transmitted'", a bounded ring, newest complete window under back-pressure, and recording as a separate sink [S✓].

### 2.3 The most developed protocol: `neurocraft-fly-public`

- Every frame carries `type`, `protocol` and an `identity` block with `run_id`, `session_epoch`, `entity_id` and hashes of the graph, adapter, dynamics, decoder and observation schema (`packages/protocol/golden/action.json`) [S✓].
- Observation: `observation_seq`, `game_tick`, `sent_monotonic_ns`, `bridge_observations_coalesced`, sensors, `missing_fields`, `clamped_fields` [S].
- Action: `command_seq`, `observation_seq`, `observation_tick`, `target_tick`, `valid_through_tick`, `neural_step_start`, `neural_step_end`, `state_digest`, `motors`, `neutral` [S✓].
- Receipt: requested and applied motors, `validation` (APPLIED, CLAMPED, NEUTRAL_FAULT, REJECTED), `clamp_fields` [S✓ for the enum].
- Operator control: PAUSE, RESUME, SINGLE_STEP, RESET, RECORD_START/STOP, REPLAY_START/STOP, LESION_APPLY/CLEAR, STIMULATION_APPLY/CLEAR, acknowledged with a state and an `effective_tick` (`messages.py:158-204`) [S✓].
- Queues: a one-slot latest-value observation slot that counts overwrites and reports the count; a bounded command window that fails closed [S].
- 21 golden JSON fixtures shared by the Java and Python implementations (`packages/protocol/golden/`) [S✓].
- **Regrets.** Strict rules killed live sessions three times:
  - an accepted RESET was terminated by a stale frame from before the reset (ADR 0006) [P];
  - "326 whole-brain commands applied with real flight, then one stale-ARRIVING frame latched `STALE_COMMAND` and killed the session" (`docs/adr/0011:29-30`) [P✓];
  - a one-tick budget against a 39 ms median step meant "roughly half of all frames" arrived late (`docs/adr/0022:28-31`) [P✓].
  - The fix each time: late frames are retired, counted and replaced by neutral output, not treated as fatal.
- The brain display is deliberately a separate, rate-limited channel that only shows samples matching applied commands (`docs/adr/0024`) [P].

### 2.4 How user commands enter the sim

- Applied between ticks or batches, never mid-step: a promise chain in `closed-loop-fly` (`src/worker.js:73-78`) [S]; a locked closure queue drained once per frame in `desktop-fly` (`main.swift:688-689,865-869`) [S]; a queue of mutations in `fly-brain-minecraft` (`BrainRunner.java:76`) [S]; a `StimQueue` applied on the sim-owning thread in `gnat` [S].
- Logged with the tick they took effect: `neuroterrarium` logs `{tick, action}` (`src/sim/experiment.ts:124-144`) [S]; `neurocraft-fly-public` acknowledges with `effective_tick`.
- Environment sent with each advance, so state is preserved and only Reset starts over: `xhoxe2--fly-brain` [S✓].
- `flyverse-core`'s async brain: sensor values coalesce, stimulus pulses queue and never coalesce (capacity 256, error when full), reads return the latest snapshot with its sim time (`flyverse/async_brain.py:34-37`) [S✓].

---

## 3. What they show

| View | Who has it | Notes |
|---|---|---|
| Soma point cloud with spike flash | `Lulzx--fly-brain`, `xhoxe2--fly-brain`, `webgpu-fly`, `Jhongdlp--FlyBrain`, `gnat`, `desktop-fly`, `fly-brain-minecraft`, `flyverse-core`, `NullLabTests--flybrain` | see 3.1 |
| Named population meters, left and right, with sparklines | `Lulzx--fly-brain` (about 13 groups, 150 samples, hover highlights the group in the cloud, `src/arena.js:327-365`) [S]; `fly-brain-minecraft` (peak hold); `barfly` (4 meters) | rates computed sim-side from cumulative spike counts (`src/sim/groups.js:48-58`) [S] |
| Raster | `doomfly` (128 fixed sampled cells), `neuroterrarium` (48 cells), `Connectome-OS` (screenshot) | `neuroterrarium`'s raster is "sampled at display snapshots", so it omits ticks (`src/App.tsx:70-93`) [S] |
| Eye view | `Lulzx--fly-brain` (721 dots per eye), `closed-loop-fly` (879 + 892), `flyverse-core`, `doomfly`, `Jhongdlp--FlyBrain`, `fly-brain-minecraft` | all draw ommatidia as dots at their viewing direction |
| Decoded outputs | all | text or bars |
| Engineered-part switches | `Lulzx--fly-brain` (one checkbox per scaffold plugin, live, `arena.js:277-290`) [S]; `webgpu-fly` ("honest mode", 3 flags; its own `LIMITATIONS.md` lists 14 shortcuts) [S/P]; `closed-loop-fly` (`mute` by class) | |
| "Who is driving" tag | `fly-brain-minecraft` `[REFLEX]` and `[NO BRAIN]` (`docs/notes/neuroscope-hud.md:43-44`) [P✓]; `doomfly` neuron-to-button labels | |
| Click to stimulate | `gnat`, `desktop-fly` (about 60 nearest neurons for 400 ms, region label), `webgpu-fly` (single neuron) | |
| Pathway or route view | `neuroterrarium` (routes light only for real source spikes), `neurocraft-fly-public` (128-neuron 2D layout), `price-of-thought` (neuropil shell + 37k wires) | none at whole-brain scale |
| Body or motor map | `webgpu-fly` text bars per leg; none graphical | |

### 3.1 Neuron coordinates

| Source | Coverage | Size as shipped | Evidence |
|---|---|---|---|
| MaleCNS `somaLocation` (8 nm voxels) in the body-annotations file we already cache | 141,781 of 176,422 neuPrint neurons; the missing ~24,000 are "disproportionately optic-lobe cells" (`fly-brain-drone/src/brain/connectome.py:59-66`) [P✓, a code comment] | `Lulzx--fly-brain` `public/data/neurons.flyn`: 1,006,198 bytes for 165,122 rows, delta-coded [S✓ size] | `scripts/prep_graph.py:25` [S] |
| MaleCNS soma-point annotation shards | falls back to type mean, flagged | `data/out/soma.npz` | `NullLabTests--flybrain/flyboard/soma.py` [S] |
| FlyWire `pos_x/y/z` (anchor) and `soma_x/y/z`, 4×4×40 nm | 139,248 with anchor; 118,104 (84.8%) with soma | `xhoxe2--fly-brain` `positions.bin.gz`: 1,076,515 bytes, float32 XYZ + validity byte [S✓ size] | `flywire_annotations/supplemental_files/README.md:7-10` [S] |
| MaleCNS skeletons and neuropil meshes | all neurons | fetched per body from `storage.googleapis.com/flyem-male-cns/v1.0/...`; `price-of-thought` packs a neuropil shell (97,936 triangles) plus 36,943 wires into 2.07 MB as uint16 | `flyhard/scripts/acquire_cns_geometry.py:64-120`; `price-of-thought/export/build_static_json.py:65-99` [S] |

- About 1 MB compressed for every soma. This is small enough to ship.
- Fake layouts exist and should be avoided: random points in an ellipsoid (`Fly-Brain-AI/plastic-fly/export_connectome_viz.py:247-257`), hand-placed regions (`erojasoficial-byte--fly-brain/brain_monitor.py:58-64`, `snedea--flybrain/js/brain3d.js`), and `Math.random()` flashes in y-range "zones" presented as live stimulation (`Jhongdlp--FlyBrain/web/src/cerebro.ts:283-425`) [S✓].
- Spike display at scale: a per-point `spikeTime` attribute with `exp(-7·(t − spikeTime))` decay in the shader, written only for spiking indices (`xhoxe2--fly-brain/src/scene.ts:650-673`) [S✓]. `Lulzx--fly-brain`'s connectome viewer puts activity in a texture indexed by neuron id, one draw call for 5.3 M skeleton vertices (`docs/04-connectome-viewer.md:16-19`) [P].
- When frames drop, apply every skipped tick's spikes "or whole giant-fibre bursts would be lost" (`Jhongdlp--FlyBrain/web/src/cerebro.ts:244-262`) [S].

### 3.2 What authors said helped

- **Real-time factor, separate from frame rate.** "Rendering FPS is not neural simulation throughput" (`Lulzx--fly-brain/art/fly/README.md`) [P]. That project reached 60 FPS with 12 flies while the simulation ran at 0.04 to 0.06 times real time (`docs/arena-performance.md`) [P].
- **Raw rates beside the decoded command.** `closed-loop-fly` retracted two headline results caused by a readout that turned silence into a command (`HANDOFF.md:16-20`) [P]. `webgpu-fly` prints silence as "—" because "A ratio of 0 is ambiguous" (`src/main.ts:854-856`) [S✓]. The link from the retraction to a display requirement is [I].
- **Sparse spikes need help to be seen.** A 3,000-point sample gets about 4 direct hits per payload, so `fly-brain-minecraft` added a regional glow (`docs/notes/neuroscope-hud.md:74-76`) [P✓].
- **Animation must follow the motor output.** `neurocraft-fly-public`'s first wings were "a function of `ageInTicks` alone", so nothing on screen changed when the connectome did something (`docs/adr/0016:34`) [P✓].
- **An offscreen snapshot caught what tests did not**: a fly drawn like a spider, and segments drawn broadside-on (`gnat/README.md:270-277`) [P✓]. `gnat` also keeps all screen-to-scene conversion in one file because "a sign error... looks exactly like a behaviour bug" [P].
- **Spikes per tick as a storm alarm** (`closed-loop-fly`, from the earlier review; `barfly` resets the brain after 5 frames above 250,000 spikes/s) [S].

---

## 4. Fly and world rendering

### 4.1 Body assets

| Asset | Where | Size | Licence | Notes |
|---|---|---|---|---|
| flybody MJCF + 85 OBJ | `flybody/flybody/fruitfly/assets/` | 154 MB including a 20 MB `.blend`; one head mesh is 31 MB [S✓ count and size] | Apache-2.0 (`flybody/LICENSE`); no separate asset licence [S✓] | 67 bodies, 102 joints, 70 actuators + 8 adhesion; 6 wing joints; flight uses ellipsoid fluid geoms and a 218 Hz wingbeat generator [S] |
| NeuroMechFly simplified STL | `flygym/src/flygym/assets/model/neuromechfly/meshes/simplified_max2000faces/` | 3.5 MB, 45 meshes, left side only and mirrored [S✓] | Apache-2.0 | walking only: flygym drops the fluid geoms, "We do not care about flight" (`flybody/parse_flybody.py:241`) [S] |
| NeuroMechFly GLB, hand-finished | `xhoxe2--fly-brain/public/fly/fly.glb` | 2,464,636 bytes [S✓]; 103,369 triangles, 30 meshes [P] | derived from Apache-2.0 flygym with a NOTICE listing changes [S✓]. **The repository itself has no licence file** [S✓], so the derivative work is not ours to reuse |
| flybody packed mesh | `Lulzx--fly-brain/public/body/blender/fly.mesh` | 8,224,812 bytes [S✓]; tiers of 1,169,030 / 105,589 / 21,332 triangles [P] | repository MIT; body Apache-2.0 (`docs/guide/sources.md`) [P✓] | meshoptimizer streams, 16-bit positions, baked lighting (`scripts/pack_fly_realtime.mjs:23-48`) [S] |
| flybody / NeuroMechFly GLB | `flywire-neuro/web/frontend/assets/` | 15.0 MB and 9.7 MB [S✓] | upstream licences retained [P] | |
| NeuroMechFly GLB | `barfly/public/art/fruit-fly.glb` | 1.2 MB | Apache-2.0 [P] | built by `scripts/build-visual-assets.mjs` [S] |

`webgpu-fly/NOTICE` is the clearest statement of obligations: flybody is Apache-2.0, redistributed unmodified, "any modifications carry the Apache 2.0 license", and its MIT licence "does NOT relicense" upstream data [S✓].

### 4.2 Animation

- **Physics poses.** `Lulzx--fly-brain`, `webgpu-fly`, `flygym/wasm` and `flywire-neuro/web` build geometry once and then copy per-body or per-geom position and rotation each frame (`flygym/wasm/shared/scene.js:126-150`) [S✓]. This is the same stream a Rust backend would send.
- **Procedural.** Tripod gait driven by body displacement so feet do not slide (`Jhongdlp--FlyBrain/web/src/mosca.ts:584-625`), two-bone leg inverse kinematics (`barfly/src/fly3d/fly.ts:78-102`), phase oscillator (`gnat-body/src/fly.rs:667-698`) [S].
- **Wings.** Swap to an instanced blur of sampled stroke poses in flight (`Lulzx--fly-brain/src/arena.js:201-219`) [S]; hand-written 218 Hz stroke (`webgpu-fly`); motor-driven amplitude and differential stroke (`neurocraft-fly-public` ADR 0016) [P].
- `desktop-fly` records that state transitions snapped joint poses until it added 0.18 s blends [P].

### 4.3 Cameras, picking, world editing

- Cameras: orbit with a follow toggle is universal. Heading-smoothed follow in `flygym/wasm/game/game.js:484-501` [S]. flygym tracking camera modes `track`, `trackcom`, `fixed` [S].
- **Fly-eye rendering.**
  - `closed-loop-fly`: six 90° cameras at 48×48 on the head, a precomputed (face, pixel) lookup per ommatidium, about 1 ms per frame on hardware WebGL (`src/eye/eye.js:21-95`) [S/P].
  - flygym: a 512×450 render per eye binned into 721 ommatidia by an id map (`vision.yaml:1-7`, `vision/retina.py`) [S].
  - flybody: two 32×32 pinhole cameras [S].
  - Cost of putting the eye in the view: `closed-loop-fly`'s closed-loop benches must run headed under Xvfb, because one headless page could not hold WebGL and hardware WebGPU together (`DECISIONS.md:176-183`) [P✓].
- Picking: raycast a click onto the floor and add the current tool's item (`Lulzx--fly-brain/src/arena.js:291-304`) [S✓]; raycast-drag onto a plane, with the renderer showing the position the sim returned, not the mouse target (`xhoxe2--fly-brain/src/scene.ts:793-806`) [S]. No project has transform gizmos.
- **Live editing limit.** In `Lulzx--fly-brain`, food and odours can be added live, but obstacles "apply to flies added after this point" because the compiled physics world cannot be changed (`arena.js:302`) [S✓].

### 4.4 Scenario formats

| Project | Format | Fields |
|---|---|---|
| `flywire-neuro/web` | JSON, `schema_version: "flywire-world-v1"` | `units: "mm"`, `coordinate_system`, `arena`, `entities[{id, type, position_mm, geometry, sensory{taste_sugar{contact_radius_mm, max_intensity}, odor_food{range_mm, ...}}}]` (`web/backend/worlds/microhabitat_v1.json`) [S✓] |
| `neurocraft-fly-public` | JSON | `arena_id, version, bounds, spawn, required_sensors[], metrics[], geometry` [S] |
| `Jhongdlp--FlyBrain` | JSON, embedded at compile time | `id, seed, size, spawn_*, statics[[cx,cy,hx,hy]], dynamics[[...,mass]]` (`engine/src/arena.rs:1-49`) [S] |
| `NullLabTests--flybrain` | YAML | stimulus buttons with tiered population selectors [S] |
| `Lulzx--fly-brain`, `webgpu-fly`, flygym, flybody | code only | |

Save and load of a running sim exists only in `flyverse-core` (`torch.save` of controller state, body, random state, pulses; `scripts/room_demo.py:207-231`) [S].

---

## 5. Recording and replay

| Project | What is stored | Exactness claim and test |
|---|---|---|
| `Jhongdlp--FlyBrain` | 40-byte header (format version, seeds, arena id, brain version, ticks) + records only where the input changes, about 400 per 60 s (`engine/src/log.rs:7-9,22-34`) [S✓] | FNV-1a hash over the bits of all world state including the random generator; a golden hash asserted in `engine/tests/determinism.rs:14-31` [S✓]; a per-tick trace test; native-versus-WASM hash compared in CI (`scripts/wasm-determinism.sh`) [S]. Uses `libm` and its own PCG32 because platform maths and the `rand` crate are not stable [S✓ Cargo comment]. One scripted fixture only [I] |
| same, brain activity | spikes per tick as `ticks, offsets[ticks+1], indices[]` (`fly/piloto.py:423-431`) [S✓] | a recording, not a re-simulation |
| `neuroterrarium` | manifest `neuroterrarium-experiment/1`: seed, code commit, graph fingerprints, `{tick, action}` events, per-tick outputs, final frame (`src/sim/experiment.ts:67-92`) [S✓] | replay must be JSON-identical; unit and Playwright tests; strict import validation with size caps [S] |
| `webgpu-fly` | URL hash: roster fingerprint, seed, `(u24 step, key)` events (`src/game.ts:710-731`) [S✓] | "identical cascade" claimed, but the test checks only event count and target position [S] |
| `neurocraft-fly-public` | hash-chained NDJSON trace with observation, stimulation, state digests, action, receipt, queue counters, compute time (`trace.py:434-474`) [S] | same-build neural replay must be exact; world replay has a tolerance (ADR 0004) [P] |
| `doomfly` | JSONL audit per tick with SHA-256 of input, frame and spike counts (`doom/server.py:89,150`) [S] | none |
| flygym | `qpos` at the video frame rate, compressed npz; render later (`recording.py:35-77`) [S] | n/a |
| `flywire-neuro/web` | `manifest.json` + `frames.jsonl.gz` with a timing schema separating wall and simulation clocks (`simulation_recorder.py:80-100`) [S✓] | none |
| `flyverse-core` | JSON run log with argv, git commit, seed, source hashes, events (`games/common.py:423-452`) [S]; golden-hash test on a 19-cell scenario [S] | not guaranteed across devices [P] |

**Video export.** `flygym`: one mp4 per camera at `output_fps` with an explicit `playback_speed` (`rendering.py:138-139,360`) [S]. `Jhongdlp--FlyBrain` and `closed-loop-fly`: drive a virtual clock one frame at a time and screenshot, then ffmpeg, because real-time capture stutters (`web/video.mjs:3-7`, `bench/video-capture.mjs`) [S]. `webgpu-fly`: `canvas.captureStream(30)` to WebM [S].

---

## 6. Performance facts

All [P] unless tagged.

| Fact | Source |
|---|---|
| Motor-rate transfer cut from 668,424 bytes to 728 bytes per frame by sending group totals, not per-neuron values | `flyverse-core/docs/PERFORMANCE.md:72` [P✓] |
| Full trace pull is about 660 KB per poll; mitigated by pulling at 8 Hz for one fly only | `Lulzx--fly-brain` [S/I] |
| One GPU readback fence per frame: 95 ms per frame, against 213 ms with four | `closed-loop-fly/docs/phase3.md:110-113` |
| Reading back all counts each batch is 667 KB | `closed-loop-fly/docs/recon.md:131` |
| 12 flies: 16.8 to 60 FPS and 1,971 to 113 draw calls through batching, with sim at 0.04 to 0.06 times real time | `Lulzx--fly-brain/docs/arena-performance.md` |
| About 120 display FPS with a 127k point cloud; neural 0.1 to 0.5 times real time | `xhoxe2--fly-brain/README.md:189-196` |
| Per-call foreign-function stepping about 50k steps/s; batched about 1M | `Jhongdlp--FlyBrain` CLAUDE.md; floor test in `training/env_smoke.py:18-19` [S] |
| Median frame age 258 ms with HTTP-polled segments | `doomfly/docs/doom-performance-review.md` |
| Brain step 39 ms median, 57 to 63 ms tail, against a 50 ms tick | `neurocraft-fly-public/docs/adr/0022` [P✓] |
| Software-rendered brain view at 67 fps; sim 9.4 times real time on a 668-neuron circuit | `desktop-fly-linux/docs/PORT_PLAN.md` |
| 28 MB leaked per agent without dispose; slots never reclaimed | `Lulzx--fly-brain/docs/18-performance.md`, `arena.js:31-32` |

Tricks seen: typed-array transfer, sparse spike lists, pull-on-demand for hidden panels, activity texture indexed by neuron id, instancing, shadow updates on demand, adaptive pixel ratio, detail tiers chosen by projected size, one boundary call per tick.

---

## 7. Headless and tests

- **Sim crates with no OS dependencies.** `gnat-sim` and `gnat-body` depend only on serde and anyhow, so invariant suites run in-process across seeds (`gnat/crates/*/Cargo.toml`) [S✓]. Counter-example in the same project: `--snapshot` still needs a live compositor (`app.rs:91-98`) [S].
- **Same engine, three hosts.** `Jhongdlp--FlyBrain` builds one crate as WASM for the page, as an `rlib` for tests and as a Python extension with a batched, rayon-parallel `VecEnv` (`engine/src/python.rs:335-372`) [S].
- **Node runners for the same sim class.** `Lulzx--fly-brain/scripts/run_fly.mjs`, `xhoxe2--fly-brain/tools/check-*.ts`, `barfly/scripts/drunk-probe.ts`, `closed-loop-fly/bench/*.mjs` [S].
- **Lockstep bench mode.** `closed-loop-fly` `loop.html?bench=1` has no animation loop and is driven by `run(n)` [P].
- **A minimal body interface.** `neurocraft-fly-public` `seam.py`: observe, apply and advance, identity; with a reference body and a FlyGym body [S].
- **UI-layer tests.**
  - `neuroterrarium` (Playwright): paused canvas is byte-identical over 200 ms; draw calls below 600 and triangles below 250k, read from `data-*` attributes; tick does not advance while paused; no console errors; no external requests (`tests/browser/visual.spec.ts:69-81`) [S].
  - `Lulzx--fly-brain`: all workers advance, buffers shared, GPU resources released, optional FPS target (`scripts/check_rendering.mjs:145-172`) [S].
  - `webgpu-fly`: needs headed Chromium because "WebGPU needs a real surface" [S].
  - `doomfly`: playout-buffer unit tests [S].
- **Flaky without seeds.** `desktop-fly` saw 6 and 17 failures per 100 runs before seeding its fixtures (`EVALUATION.md:122-136`) [P].

---

## 8. Regrets and bugs about UI architecture

| Regret | Project |
|---|---|
| Unbounded GPU compute queue "stalls WebGL and leaves the motor reading increasingly old brain state" | `Lulzx--fly-brain/src/sim/fly.worker.js:65-66` [S✓] |
| Sim on the UI or render thread; body speed tied to refresh rate | `webgpu-fly` [P], `gnat`, `desktop-fly-linux` [S] |
| Feedback held per display frame changed the model between 60 and 120 Hz | `desktop-fly` [P] |
| Strict staleness faults killed live sessions | `neurocraft-fly-public` ADRs 0006, 0011, 0022 [P✓ for 0011 and 0022] |
| Hand-mirrored sim in two languages drifts silently | `desktop-fly` Swift and JavaScript [P] |
| Layout constants duplicated across the boundary | `Jhongdlp--FlyBrain` [S] |
| Timers that kept running while the tab was hidden drove internal state to its limits | `snedea--flybrain/js/main.js:683-700` [S] |
| Physics world cannot be edited after start | `Lulzx--fly-brain` [S✓] |
| Eye rendered in the view forces headed benches | `closed-loop-fly` [P✓] |
| WebGPU adapter selection: blocklisted GPUs expose the API but return null; first request can lock in a software adapter | `webgpu-fly/src/main.ts:158-176` [S✓], `closed-loop-fly/src/worker.js:55-72` [S] |
| Cross-origin isolation headers required for shared memory | `Lulzx--fly-brain/vite.config.js:13-20` [S✓] |
| Whole state posted every tick; unused payloads transferred | `neuroterrarium`, `snedea--flybrain`, `barfly` [S] |
| UI effects not computed by the sim, presented as brain activity | `Jhongdlp--FlyBrain` [S✓] |

---

## 9. Licences

| Item | Licence | Usable? |
|---|---|---|
| Code: `Lulzx--fly-brain`, `webgpu-fly`, `closed-loop-fly`, `barfly`, `neuroterrarium`, `gnat`, `desktop-fly`, `Jhongdlp--FlyBrain`, `neurocraft-fly-public`, `flyverse-core`, `doomfly`, `fly-brain-minecraft` | MIT | yes, with notice |
| Code: `xhoxe2--fly-brain` | **none** | ideas only; do not copy code or its edited GLB |
| flybody model and meshes; flygym / NeuroMechFly model and meshes; MuJoCo | Apache-2.0 | yes: keep licence and notice, state changes |
| MaleCNS connectome, soma positions, skeletons, neuropil meshes | CC BY 4.0 | yes, with attribution |
| FlyWire-derived circuit and soma files in `gnat`, `desktop-fly`, `desktop-fly-linux`, `barfly` | stated as CC BY-NC 4.0 | not for commercial use; other projects state CC BY 4.0 for FlyWire. Unresolved, as the earlier review notes |
| Props: Sketchfab CC BY (`barfly`), MakeHuman CC0 finger (`xhoxe2`), Freedoom BSD-3 (`doomfly`) | mixed | not needed |
| `Jhongdlp--FlyBrain/web/public/baile.mp3` | no provenance | no |

---

## 10. Recommendations for our Tauri app

### 10.1 Architecture

1. **Three Rust crates: `sim` (brain + body + world, no OS or UI dependencies), `app` (Tauri shell), `cli` (headless).** The Python frontend binds `sim` directly.
   - Evidence: `gnat`'s OS-free crates; `Jhongdlp--FlyBrain`'s one engine built for three hosts.
2. **The sim runs on its own thread and owns the clock. One fixed tick covers sense, brain, decode, body and world.**
   - Evidence: `desktop-fly`'s 60 versus 120 Hz finding; `xhoxe2--fly-brain`'s chunking test, which we should copy as a test.
3. **Two pacing modes behind one stepping function.**
   - *Interactive:* owed-time accumulator with a per-turn burst cap and a debt cap; when behind, the world slows and the factor is shown. Never drop neural steps. (`Lulzx--fly-brain`, `doomfly`, `NullLabTests--flybrain`.)
   - *Lockstep / batch:* advance exactly N ticks on request, no wall clock. Used by the CLI, tests, replay and video export. (`closed-loop-fly`, `flyverse-core`.)
4. **Sensors are computed in Rust, including the eye.** The webview displays the eye image the sim produced. Otherwise headless runs differ from UI runs or need a display.
   - Evidence: `closed-loop-fly`'s Xvfb requirement. flygym's 721-ommatidia id map is a small portable table.
   - **Needs a spike:** how the Rust side renders or ray-casts the eye, and its cost.
5. **Command queue, applied at tick boundaries, each acknowledged with its effective tick and appended to the event log.** Coalesce continuous inputs such as a drag target; never coalesce discrete ones such as add, remove or stimulate.
   - Evidence: `neurocraft-fly-public` control operations; `flyverse-core` submit versus stimulate; `neuroterrarium` event log.
   - Dragging: the view sends a target and draws the position the sim returns (`xhoxe2--fly-brain`).
6. **Snapshot protocol: small, binary, versioned, pushed; heavy data subscribed.**
   - *Header on every snapshot:* schema version, run generation, sequence number, tick, sim time, real-time factor, compute time per tick, count of snapshots dropped since the last one.
   - *Always (30 to 60 Hz wall):* per-body position and quaternion for each fly (67 bodies × 7 floats is under 2 KB for flybody [I]), object changes, decoded outputs, per-group left and right rates, spikes per tick.
   - *Subscribed per open panel:* sparse spike indices in windows that cover every tick; eye luminance; raster for a chosen neuron sample.
   - *Never:* per-neuron dense arrays every tick.
   - *Back-pressure:* a one-slot latest-value mailbox for pose snapshots with an overwrite counter. Late or stale is counted, never fatal.
   - Evidence: `Lulzx--fly-brain` pose and pull split; `closed-loop-fly` sparse spikes and `generation`; `flyverse-core` 668 KB to 728 B; `neurocraft-fly-public` coalescing counter and ADR 0011; `neuroterrarium` design note.
   - Generate the TypeScript layout from the Rust definition and keep golden fixtures for both sides (`Jhongdlp--FlyBrain` regret; `neurocraft-fly-public` fixtures).
7. **View-side interpolation between the last two snapshots, one interval late, no extrapolation** (`Lulzx--fly-brain`).

### 10.2 Renderer

**three.js with the WebGL renderer, no framework requirement for the 3D layer.**

- It is what almost every reference project uses, including for 127k to 165k point clouds and physics-posed fly meshes.
- With the brain in Rust, the webview needs no WebGPU compute, no SharedArrayBuffer and no cross-origin isolation, which removes the three failure classes the browser projects fought.
- WebGL2 in WKWebView is long-standing [I, general knowledge, not from the repositories].
- Keep the door open to three's WebGPU renderer the way `xhoxe2--fly-brain` does (one flag, WebGL fallback).

### 10.3 Panels, in priority order

1. Transport and clocks: pause, single step, speed; sim time, real-time factor (coloured when low), compute ms per tick, dropped snapshots.
2. 3D world: fly, orbit and follow cameras, click-to-place tools (food, odour, light, obstacle, another fly), drag.
3. Decoded outputs with the raw left and right rates of the neurons each decoder reads, silence shown as "no signal".
4. Named population meters with left and right sparklines.
5. Sensor views: eye mosaics, odour and taste inputs.
6. Engineered-part switches and ablation, with a visible tag for whichever layer is driving.
7. Soma cloud with spike flash, group highlight, click to select or stimulate.
8. Raster for a fixed neuron sample.
9. Recording controls and event log.
10. Body motor map; pathway view with strict node budgets. Later.

Order follows what authors reported as useful in section 3.2; items 1 and 3 are the ones tied to recorded mistakes.

### 10.4 Fly model assets

- **Start from flybody** (Apache-2.0): it is the only model with wings, flight aerodynamics and adhesion, and both `Lulzx--fly-brain` and `webgpu-fly` render it from physics poses.
- Do not ship the 154 MB OBJ set. Build our own decimated GLB with two or three detail tiers from the upstream meshes (`Lulzx--fly-brain` shows 21k to 1.17M triangle tiers in 8 MB; flygym shows 2,000-face parts in 3.5 MB).
- Keep a NOTICE listing changes; record source URL and hash per asset (`flyhard` manifest pattern).
- Do not reuse `xhoxe2--fly-brain`'s GLB (no licence on the repository).
- Soma positions: one small binary derived from MaleCNS `somaLocation`, with a validity flag and a labelled fallback for cells without a soma.

### 10.5 Scenario file

JSON (or TOML) with: `schema_version`, explicit `units` and axis convention, arena, `entities[]` with id, type, pose, geometry and a `sensory` block per modality, flies with spawn pose and brain preset, seed, and the engineered parts enabled. Modelled on `flywire-neuro`'s `microhabitat_v1.json`. Keep the sim's frame as the only truth and convert to the view's frame in one module (`gnat`).

### 10.6 Record and replay

- **Primary record: an input log.** Header with format version, seed, scenario hash, graph, model and decoder hashes, code commit; then `{tick, command}` events. Replay re-simulates.
- **Proof of exactness:** a state hash (including random state and delay buffers) every N ticks in the log; a golden-hash test, a per-tick trace test to locate divergence, and a comparison of the UI path against the headless path in CI. (`Jhongdlp--FlyBrain`, `neuroterrarium`.)
- **Derived streams, optional:** pose track at display rate (flygym), spikes as offsets plus indices (`Jhongdlp--FlyBrain`). These let the view scrub without re-simulating.
- **Video:** lockstep one frame at a time, capture, encode; never real-time capture.
- Use `libm`-style portable maths and our own random generator if replay must hold across machines.

### 10.7 Risks

| Risk | Evidence in the repositories | Action |
|---|---|---|
| Tauri IPC throughput for 30 to 60 Hz binary snapshots plus spike windows | none | **Spike.** Measure Tauri channels with raw bytes against a loopback WebSocket. A WebSocket would also let the Python frontend and a browser attach to a headless sim [I] |
| WebGPU in the macOS WKWebView | `webgpu-fly` says browsers need "Safari 26+"; nothing on WKWebView | Not needed for the WebGL plan. Spike only if we want the WebGPU renderer |
| The brain is slower than real time on MaleCNS | earlier review: 0.2 to 0.9 times real time for most kernels | Design for slow motion as the normal case: lockstep, displayed factor, interpolation |
| Live world edits against a compiled physics model | `Lulzx--fly-brain` could not add obstacles live | **Spike** once the physics engine is chosen: pre-allocated object pool or rebuild at a tick boundary |
| Eye rendering in Rust | flygym uses 2 × 512×450 renders; `closed-loop-fly` 6 × 48×48 | **Spike** cost and method |
| Several flies | `Lulzx--fly-brain`: 12 flies at 0.04 to 0.06 times real time, 28 MB leak per agent | Budget per-fly state; share the graph |
| Webview throttling when the window is hidden | `snedea--flybrain` timer bug | Sim thread must not depend on view timers; decide whether hidden means paused |
| FlyWire data licence | conflicting statements across projects | Ship MaleCNS only until checked at source |
