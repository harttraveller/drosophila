# Desktop app: features and screens

Written 2026-11-14 with the user, before the UI is built (plan phase 6). The mock of the six screens is a Claude Design canvas: https://claude.ai/artifact/Vsegea4SULah2cT98HJwAi. This page is what the mock was drawn from. Architecture is in `plan.md` (phase 6) and `plan-research/R3-app-ui.md` (section 10) and is not repeated here.

## Contents

1. Screens
2. Features
3. Rules the interface follows
4. Look
5. What in the mock is real
6. Not decided

## 1. Screens

One window, six workspaces in a top bar. The top bar always shows what the run is on: graph, model preset, harness, run condition. Simulate, Playback, Brain and Rig have a transport bar at the bottom.

The app opens on Simulate the first time. After that it reopens where it was closed: the same screen, and on that screen the same scenario or report, selection, camera and open tabs.

| Screen | Purpose | Reads from |
|---|---|---|
| Simulate | One fly in a world, running. Edit the world, watch the body, see what the brain commands | `sim`, scenario files |
| Playback | The arms of one experiment played in step, side by side, with traces, measures and expectations | a bench report with `--recordings` and `--traces` |
| Brain | Every soma in 3D with spikes, a selected group, paths between groups, a raster | graph file, kernel readouts |
| Bench | The experiment library: arms, protocol, results, expectations, screens | `experiments/*.json`, `screens/*.json`, reports |
| Runs | Recordings and reports made before, to replay or reopen | recordings, reports |
| Rig | The brain connected to a robot through the same channels | harness channels; no transport exists yet |

Plan phase 6 builds Playback first: it plays back what the bench writes and needs no interaction with a running simulation.

## 2. Features

Marked **1** (first build), **2** (after it), **later** (needs something the core does not have).

### The window

- **1** Six screens in a top bar; the run's graph, model preset, harness and condition always shown.
- **1** Interface state kept between sessions: the screen, what is open on it, selections, cameras, open tabs. A file that no longer exists is reported, and the screen opens empty.

### Transport and clocks

- **1** Pause, single tick, restart; speed as a fraction of real time or as fast as it runs.
- **1** Simulated time, tick, real-time factor, compute time per tick, whole-brain spikes per second, snapshots dropped.
- **1** A timeline with every command and world event marked at the tick it took effect, and the scoring window shaded.
- **1** In replay, a statement of whether every state hash matched.

### Simulate

- **1** 3D world: arena, things, the fly. Cameras: follow, orbit, top. **2** Through the eyes.
- **1** Scenario picker (the files in `scenarios/`), seed, restart, save the present world as a scenario.
- **1** List of things in the world with their fields (form, position, luminance, taste, amount, odour).
- **1** Tools to place and drag: food patch, drop, post, ball that looms, another fly. **2** Odour, light, wind.
- **1** What the brain commands: each actuator channel with its decoded value beside the raw left and right rates of the neurons it reads. Silence is written "no signal", never 0.
- **1** What the body senses: each sensor channel, per leg or per eye where it has elements.
- **1** "Not the fly": every stand-in, supplied behaviour and experimenter input as a switch, grouped as in `deviations.md` section 7, and a line over the view saying what is moving the body.
- **1** Watched neurons: named groups with left and right rates over the last seconds.
- **1** The two eyes as the brain is given them.
- **1** Session log: every command with its tick.
- **1** The soma cloud as a panel beside the world, showing spikes while the fly runs, with a button that opens the Brain screen on the same run. The same panel can be shown on Playback.
- **2** Several flies.

### Playback

- **1** One viewport per arm on the same scenario, same seed, same camera, one playhead.
- **1** Per arm: its name, what it changes beyond the base, its measures.
- **1** Traces of the first run of each arm, overlaid, with events and the window.
- **1** Expectations: measure, claim, value obtained, met or not, what the fly does, source.
- **1** Measures table: mean and standard deviation over seeds, per arm.
- **1** Seed picker.
- **2** Links to the finding and the question a run led to; "add an arm to test this".
- **2** Video export, one frame at a time in lockstep.
- **2** Two recordings of the same scenario picked from Runs, compared the same way.

### Brain

- **1** Soma cloud from MaleCNS `somaLocation`, with a spike flash that covers every tick. Neurons without a soma position drawn at their type's mean and marked.
- **1** Selector box using the bench's selector text (`type`, `supertype`, `class`, `transmitter`, `side`, `entryNerve`); save a selection as a watched group.
- **1** Inspector for a type: class, side, transmitter and sign under the present preset, rate now, strongest inputs and outputs by contacts.
- **1** Raster of the watched groups.
- **2** Do to the selection: drive, hold a current, silence, mute, scale gain, flip sign. Each recorded and labelled, and "save what is applied as an arm" writes a variant.
- **2** Paths between two groups (hops, minimum contacts, restricted to a selector), drawn on the cloud, with "screen them".
- **2** Neuropil outline. **later** Skeletons of a selection, fetched per neuron.

### Bench

- **1** Library with expectations met per experiment and overall, per preset.
- **1** An experiment as a form and as its file: about, source, base, protocol, reads, seeds, arms, expectations.
- **1** Run with progress; results table; every run of every seed behind it.
- **1** Screens: candidates, the change made to each, ranking by the chosen measure.
- **2** Held-out experiments: run and scored, results closed while the model is being changed.
- **2** Write a finding or open a question from an expectation that is not met.
- **later** Expectations about a time course; the score for `shiu` beside `settled`.

### Runs

- **1** Table of sessions, reports and screens: what ran, model, simulated length, result, whether this build replays it exactly.
- **1** Detail: every hash, the model constants, what was not the fly, the inputs recorded.
- **1** Replay, open in Simulate, open in Playback.
- **2** Filters; video export.

### Rig

- **later** Bodies: the simulated body and connected devices.
- **later** Channel tables: each sensor channel with where it comes from on the device, its value and age; each actuator channel with where it goes, its value and limit.
- **later** What happens when the brain is slower than the device: slow the device, hold the last command, or send neutral.
- **later** Stop; neutral on stale senses; late commands counted.
- **later** A shadow body: the simulated body carrying out the same commands.
- **later** Record a session; the brain's side replays exactly.

### Not drawn yet

- Harness editor: sense and action entries with provenance, and a diff of two harnesses.
- Questions and findings as a browsable list linked to runs.
- The evolutionary search: populations, fitness, harness lineage.
- Training and modulation (plan phases 9 and 10).
- Environment library (plan phase 12).
- Command palette contents.

## 3. Rules the interface follows

- Anything that is not the fly is marked the same way everywhere: a stand-in or supplied behaviour with a yellow hatch, an experimenter input in violet. A result made with either carries the mark.
- An expectation that is not met is shown as a finding, in rose, never as an error.
- A decoded command is always beside the raw rates it was read from. No rate is "no signal".
- The view never steps the simulation and never draws activity the simulation did not compute.
- Real-time factor is shown apart from frame rate. Slow motion is a normal state.
- Everything the app makes is a file the bench or the core already reads: scenario, variant, experiment, recording.

## 4. Look

- Dark, near-black neutral ground; panels one step lighter; 1 px lines.
- IBM Plex Sans for labels, IBM Plex Mono for every number, hash, channel and neuron name.
- Lime `#C5F04A`: selection, primary action, met. Rose `#FF7D9C`: not met. Yellow hatch `#E9C544`: not the fly. Violet `#B9A2FF`: experimenter input. Cyan `#5CCBE6` and orange `#F4904A`: left and right. Warm yellow `#FFE08A`: spikes and active senses. Eye red `#C4513B`: the fly's eyes only.
- Ground `#090B0D`, panel `#0F1215`, raised `#161A1E`, selected `#1E2329`, lines `#232930` and `#2E363E`, text `#E7EBEE`, `#A7B1BA`, `#808C96`.

## 5. What in the mock is real

- From the repository: the Bench and Playback tables, expectations and counts (`fidelity.md`, section 19), experiment, scenario, channel and neuron names, the two hashes, findings 26, 27 and 29, questions Q002, Q008, Q014 and Q026.
- Sample values: every readout on Simulate, rates in the Brain inspector, times of day on Runs, everything on Rig. Values not known are written in square brackets.
- The fly is a wireframe drawn for the mock. The app's fly is the reduced flybody mesh (plan phase 6).
- Soma positions in the mock are generated on the surface of rough region shapes. The app uses the MaleCNS positions.

## 6. Decisions

Made with the user on 2026-11-14:

- The soma cloud is a screen of its own and also a panel on Simulate and Playback, so the brain can be watched while the fly runs.
- The two screens first called Live and Compare are named Simulate and Playback.
- The app opens on Simulate the first time and afterwards reopens in the state it was closed in.
- Panels are fixed as drawn. Panels the user can rearrange are in `backlog.md`.

Open:

- Whether hidden means paused.
- The frontend framework for the panels (the 3D layer needs none).
- The fly and the brain in the mock are stand-ins. The app needs the detailed fly mesh and the real MaleCNS geometry (soma positions, neuropil meshes).
