Written 2026-11-14 with the user, before the UI is built (plan phase 6). The mock is a Claude Design canvas: https://claude.ai/artifact/Vsegea4SULah2cT98HJwAi. The five screens are also in `app-design/` beside this page, each as a static `.html` file and a `.png`, with the colours and sizes in `app-design/tokens.css`. This page is what the mock was drawn from and is the handoff for building it. Architecture is in [[plan]] (phase 6) and [[R3 app ui]] (section 10) and is not repeated here.

## Contents

1. Structure
2. Features
3. Rules the interface follows
4. Look
5. What in the mock is real
6. Decisions
7. A robot
8. What is built

## 1. Structure

One window. Two screens in the top bar, each with a switch for what its main area shows, and a History panel that opens over either.

| Screen | What it is | Main area shows |
|---|---|---|
| Simulate | One fly, running now, drawn as it runs. Interactive pacing | **World**: the fly in its world. **Brain**: every soma, and the tools to find, inspect and act on neurons |
| Experiment | Many flies run as a batch: every arm of an experiment over its seeds, in parallel, with no clock and nothing drawn while it runs | **Results**: the library, one experiment, its results. **Playback**: chosen flies simulated again and played side by side. **Brain**: the brain of one chosen fly |
| History (panel) | Everything saved to disk: simulations recorded, experiment runs, screens | Opening an item goes to the screen it belongs to |

- The top bar always shows what the run is on: graph, model preset, harness, run condition.
- Simulate, and Experiment while it plays flies back, have a transport bar at the bottom.
- Playback is not a screen. It is the world view fed by a recording in place of a running simulation: on Simulate, a session scrubbed back or an old one reopened; on Experiment, flies picked from the results.
- On Simulate's World view a small soma cloud shows spikes while the fly runs. On the Brain view a small world view does the same for the body.
- The app opens on Simulate the first time. After that it reopens where it was closed: the same screen and main-area view, and on it the same scenario or experiment, selection, camera and open tabs. A simulation is reloaded from its start, not resumed at its tick. A file that no longer exists is reported and the screen opens empty.
- Layout is fixed. The main-area switch is the only thing that changes what is where.
- The mock is drawn for a window 1440 wide and 1000 high (Experiment's Results view is drawn 1180 high and would scroll).

The five artboards of the mock: Simulate with the world, Simulate with the brain, History open, Experiment results, Experiment playback. Experiment's Brain view is not drawn; it is Simulate's Brain view for one fly of an experiment.

Plan phase 6 builds playback of a bench report first, which is Experiment's Playback view.

## 2. Features

Marked **1** (first build), **2** (after it), **later** (needs something the core does not have).

### Transport and clocks

- **1** Pause, single tick, restart; speed as a fraction of real time or as fast as it runs.
- **1** Simulated time, tick, real-time factor, compute time per tick, whole-brain spikes per second, snapshots dropped.
- **1** A timeline with every command and world event marked at the tick it took effect, and the scoring window shaded.
- **1** In replay, a statement of whether every state hash matched.

### Simulate: World

- **1** 3D world: arena, things, the fly. Cameras: follow, orbit, top. **2** Through the eyes.
- **1** Scenario picker (the files in `scenarios/`), seed, restart, save the present world as a scenario.
- **1** List of things in the world with their fields (form, position, luminance, taste, amount, odour).
- **1** Tools to place and drag: food patch, drop, post, ball that looms, another fly. **2** Odour, light, wind.
- **1** What the brain commands: each actuator channel with its decoded value beside the raw left and right rates of the neurons it reads. Silence is written "no signal", never 0.
- **1** What the body senses: each sensor channel, per leg or per eye where it has elements.
- **1** "Not the fly": every stand-in, supplied behaviour and experimenter input as a switch, grouped as in [[deviations]] section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]], and a line over the view saying what is moving the body.
- **1** Watched neurons: named groups with left and right rates over the last seconds.
- **1** The two eyes as the brain is given them.
- **1** The small soma cloud, sharing a tab with the session log (every command with its tick).
- **2** Scrub back through the session; reopen a recorded one from History.
- **2** Save the session as an experiment: the scenario becomes the protocol, and what was done by hand (things placed, neurons driven or silenced, inputs held) becomes an arm beside `intact`.
- **2** Several flies.

### Simulate: Brain

- **1** Soma cloud from MaleCNS `somaLocation`, with a spike flash that covers every tick. Neurons without a soma position drawn at their type's mean and marked.
- **1** Selector box using the bench's selector text (`type`, `supertype`, `class`, `transmitter`, `side`, `entryNerve`); save a selection as a watched group.
- **1** Inspector for a type: class, side, transmitter and sign under the present preset, rate now, strongest inputs and outputs by contacts.
- **1** Raster of the watched groups.
- **1** A scenario with no body and no world: the brain alone under the harness.
- **2** Do to the selection: drive, hold a current, silence, mute, scale gain, flip sign. Each recorded and labelled, and "save what is applied as an arm" writes a variant.
- **2** Paths between two groups (hops, minimum contacts, restricted to a selector), drawn on the cloud, with "screen them".
- **2** Neuropil outline. **later** Skeletons of a selection, fetched per neuron.

### Experiment: Results

- **1** Library with expectations met per experiment and overall.
- **1** An experiment as a form and as its file: about, source, base, protocol, reads, seeds, arms, expectations.
- **1** A queue: what is running (flies done of the total, fly-seconds per second, time left), what is waiting, and cancel.
- **1** Results table: every measure for every arm, as mean and standard deviation and as one dot for each fly.
- **1** Pick a fly by its dot. Nothing is stored for a fly but its seed and its inputs; picking one simulates it again.
- **1** Expectations: measure, claim, value obtained, met or not, what the fly does, source.
- **1** An editor for an arm: name, what it starts from, and its changes, each a kind (`silence`, `mute`, `hold`, `gain`, `signs`, `edges`, `model`, `sensors`, `harness`, `things`, `scenario`) with a selector and a value. The editor shows how many neurons a selector matches and refuses one that matches nothing. The same form edits an expectation.
- **1** Screens: candidates, the change made to each, ranking by the chosen measure.
- **2** Past runs of the same experiment, from History, to set two beside each other.
- **2** The library scored under two presets at once (`settled` and `shiu`), per experiment and per expectation, to show which expectations a change to the model gained or lost.
- **2** Held-out experiments: run and scored, results closed while the model is being changed.
- **2** Write a finding or open a question from an expectation that is not met.
- **later** Expectations about a time course. Experiments of thousands of flies: the dots become a histogram.

### Experiment: Playback

- **1** One viewport per arm on the same scenario, same seed, same camera, one playhead.
- **1** Per arm: its name, what it changes beyond the base, its measures.
- **1** Traces of the flies shown, overlaid, with events and the window.
- **1** Expectations and the measures table beside them.
- **1** Choose which fly of each arm is shown, by seed.
- **2** Links to the finding and the question a run led to; "add an arm to test this".
- **2** Video export, one frame at a time in lockstep.

### History

- **1** One list of simulations recorded, experiment runs and screens: what ran, model, result, time, and for a recording whether this build replays it exactly.
- **1** For the selected item: every hash, the model constants, what was not the fly.
- **1** Open in Simulate (a recording) or in Experiment (a run or a screen).
- **2** Search and filters; video export.

### Not drawn yet

- Experiment's Brain view.
- The expectation editor.
- Harness editor: sense and action entries with provenance, and a diff of two harnesses.
- Questions and findings as a browsable list linked to runs.
- The evolutionary search: populations, fitness, harness lineage. It is a third activity beside Simulate and Experiment.
- Training and modulation (plan phases 9 and 10).
- Environment library (plan phase 12).

## 3. Rules the interface follows

- Anything that is not the fly is marked the same way everywhere: a stand-in or supplied behaviour with a yellow hatch, an experimenter input in violet. A result made with either carries the mark.
- An expectation that is not met is shown as a finding, in rose, never as an error.
- A decoded command is always beside the raw rates it was read from. No rate is "no signal".
- The view never steps the simulation and never draws activity the simulation did not compute.
- Real-time factor is shown apart from frame rate. Slow motion is a normal state.
- An experiment draws nothing while it runs. A fly is drawn only when it is picked, by simulating it again.
- Everything the app makes is a file the bench or the core already reads: scenario, variant, experiment, recording.

## 4. Look

- Dark, near-black neutral ground; panels one step lighter; 1 px lines.
- IBM Plex Sans for labels, IBM Plex Mono for every number, hash, channel and neuron name.
- Lime `#C5F04A`: selection, primary action, met. Rose `#FF7D9C`: not met. Yellow hatch `#E9C544`: not the fly. Violet `#B9A2FF`: experimenter input. Cyan `#5CCBE6` and orange `#F4904A`: left and right. Warm yellow `#FFE08A`: spikes and active senses. Eye red `#C4513B`: the fly's eyes only.
- Ground `#090B0D`, panel `#0F1215`, raised `#161A1E`, selected `#1E2329`, lines `#232930` and `#2E363E`, text `#E7EBEE`, `#A7B1BA`, `#808C96`.

## 5. What in the mock is real

- From the repository: the Experiment tables, expectations and counts ([[fidelity]], section [[fidelity#19. The experiment bench: first runs|19]]), experiment, scenario, channel and neuron names, the two hashes, findings 26, 27 and 29, questions [[Q002 leg contact and flight|Q002]], [[Q008 escape direction|Q008]], [[Q014 cause of runaway|Q014]] and [[Q026 leg sugar goes nowhere|Q026]].
- Sample values: every readout on Simulate, rates in the Brain inspector, the dots for single flies, times of day in History. Values not known are written in square brackets.
- No score under `shiu` exists yet; the mock shows it as not run.
- The fly is a wireframe drawn for the mock, and the soma positions are generated on rough region shapes. The app needs the detailed fly mesh and the real MaleCNS geometry (soma positions, neuropil meshes).

## 6. Decisions

Made with the user on 2026-11-14:

- Two screens, Simulate and Experiment, and a History panel, as in section 1. An earlier draft had six tabs (Live, Compare, Brain, Bench, Runs, Rig).
- The soma cloud is available on both screens, small beside the world or filling the main area.
- The app opens on Simulate the first time and afterwards reopens in the state it was closed in.
- Panels are fixed as drawn. Panels the user can rearrange are in [[backlog]].
- No robot screen for now (section 7).

Made when building started, 2026-11-14:

- **The frontend is React with TypeScript, built by Vite; the 3D views are three.js.** Chosen as the most widely known. What changes every frame (the 3D views, the traces, the playhead) is drawn straight to a canvas from one shared clock and does not pass through React's rendering.
- **Hidden means paused for a live simulation**, and not for a batch of an experiment, which has no clock.
- **The app is a workspace of its own in `tauri/`**: a backend with no window, the Tauri shell, and the frontend (section 8).
- **A fly is played back by simulating it again**, as section 2 says, and what comes back is a film: where every body and thing was at every tick. It is JSON for now. The binary snapshots of [[plan]] are for the live stream of Simulate.

Made when Simulate was built, 2026-11-14:

- **One live simulation at a time.** Opening a scenario ends the one that was open. Leaving the Simulate screen, or hiding the window, pauses it and does not end it.
- **Snapshots are fetched, not pushed.** The simulation thread keeps its latest snapshot and the page asks for it every frame. The simulation never waits for the page, and a snapshot that is replaced before it was fetched is counted as dropped. [[plan]] says pushed; fetching does the same job through one command and works the same in a browser.
- **A scenario saved from the app goes to `~/.drosophila/scenarios/`**, not into the repository, and never over a file that is there.
- **The pace is 0.1, 0.25 or 1 times real time, or as fast as it runs.** On this machine the fly's brain in a world runs at about 0.7 times real time, so 1 times is shown as slow motion.
- **A simulation need not be of a scenario.** The app opens with none: one fly in an empty arena, with nothing supplied and nothing planned. A scenario is chosen from the same picker. With no scenario the fly stands still unless its brain moves it; the walking drive is an experimenter's input and is held by hand under "Not the fly", as the rule for such inputs says.
- **How long it runs is set apart from the scenario**: a number of simulated seconds, or with no end. A scenario starts with its own length and no scenario with a minute. It stops once when the time is up and can be run on. A restart keeps the length set.
- **Looking back does not rewind.** The timeline can be dragged over what has been simulated; the view and every panel then show that tick, and the simulation stays where it is, paused. Nothing can be changed from there, and running goes on from now. Going back to a tick and running on from it differently would be a second run, and is not built.
- **Recording is a switch, on at first.** While it is on, the snapshot of every tick is kept in memory to look back at, up to 256 MB, about six and a half minutes of simulated time; the oldest go first and the panel says how much is kept. Switched off, what was kept goes, and the timeline is greyed: there is nothing to look back at. Before a run with no end is recorded the app asks, once for each simulation, with what it costs. What makes the run again exactly (the scenario, the seed, what was done by hand, the hashes) is a few bytes a second and is always kept: "Save session" writes it whether recording is on or not.
- **Choosing a pace does not start the simulation.** The Run button does.
- **The camera** follows a fly, or is free and stays where it is put, or looks straight down. In all of them scroll zooms and a drag with Cmd or Ctrl held, or with the middle button, slides the view over the floor. A drag with Alt held turns it: about the fly when following, about the point of the floor under the pointer when free; from above it changes to the free camera. A double click centres on the fly. A drag with nothing held moves a selected thing and nothing else. (An earlier "orbit" camera that turned with a plain drag was replaced by this on the user's review.)
- **The eyes are drawn as the fly's field of view**, the front between the two, so the right eye is the left one's mirror image.
- **Flies are listed apart from objects**, since a fly is an animal with a brain and not a thing. Clicking one follows it. "Fly" is a place tool, marked as such, and for now answers that several flies in one simulation are not supported: a brain cannot be added to a running world. When a scenario has more than one fly the panels still show the first one's brain, senses and eyes.
- **Nothing on the page is selected by dragging over it**, but what is typed in.

Open:

- How Simulate's World view is laid out when a recording is being played back in it. It can wait for scrubbing back, which is in the second build.

## 7. A robot

Not designed. The fly has to be in a better state before the way a robot connects, and so its interface, can be settled. What is known: a robot takes the place of the body and the world, supplying sensor channels and receiving actuator channels ([[plan]], section [[plan#4. Architecture|4]]), and the first version ships no transport. The earlier draft drew a screen with a table of each channel, where it comes from or goes to on the device, what to do when the brain is slower than the device, and a stop button.

## 8. What is built

Kept up to date as the app is built. First part, 2026-11-14.

**How it is put together** (`tauri/`):

| Part | What it is |
|---|---|
| `backend/` | Everything the app does, with no window: a command as JSON in, a reply as JSON out. The library of experiments and screens, a queue that runs them with progress and cancelling, the history on disk, films, and the live simulation (`session.rs`: its thread, its queue of requests, its snapshots). It has its own tests, on the real brain |
| `backend/src/bin/serve.rs` | The backend over HTTP on this machine, so that the frontend can be worked on, photographed and driven with real clicks in a browser |
| `shell/` | The Tauri window. Two Tauri commands, called from the page with `invoke`: `command` passes a request to the backend as JSON, and `snapshot` returns the live simulation's latest snapshot as bytes. It adds nothing of its own |
| `ui/` | The frontend |

To run it: `pnpm --dir tauri/ui install`, `pnpm --dir tauri/ui build`, then `cargo run --release --manifest-path tauri/Cargo.toml -p drosophila-app` from the repository's root. Runs are saved under `~/.drosophila/history/`.

**Built**, against section 2:

- The window: top bar with what the run is on, the two screens, the main-area switch, History. It reopens where it was closed.
- **Experiment, Results**: the library with expectations met per experiment and overall; an experiment's description, arms and what each changes; run, with a queue, progress, speed, time left and cancel; "run all"; the results table with mean, standard deviation and one dot for each fly; picking a fly by its dot; expectations with what was found, met or not, what the fly does and the source; screens listed and run.
- **Experiment, Playback**: one view for each arm on one clock (up to four), the same camera (follow or top), the world drawn from the film (arena, striped wall turning, things, the fly as the core's figure, its path); per arm its name, its change and its measures beside the arm's mean; traces of every reading and of the commands that act, overlaid, with the scoring window; expectations and the measures table; the fly chosen by seed; a check that each fly simulated again is the one the report counted.
- **Transport**: play, pause, one tick, back to the start, speed, a timeline with what happened marked and the window shaded, simulated time and tick.
- **History**: every saved run, newest first, with what it ran on and how fast; opening one goes to its experiment. A recorded simulation is listed with whether it replays exactly, or a button that checks; opening one opens its scenario and seed in Simulate.
- **Simulate, World** (second part, the same day):
  - the scenario picker (none, the core's files and the ones saved from the app), the body (reduced or jointed), how long it runs or with no end, the record switch, seed, restart, "save as scenario";
  - the world in 3D with the following, free and top cameras; the fly as the core's figure with either body, its path, the things, a striped wall turning;
  - the flies, and the objects with their fields; place tools for food, a drop, a post and a ball that looms at the fly; a click on the floor places, a drag moves, and what is drawn is where the simulation then says the thing is;
  - what the brain commands: every value the harness reads, with its range, beside the rates of the neurons it is read from, left and right; "no signal" where none of them fired; for an event, the tick it last fired at;
  - what the body senses: every sensor channel with a value that is not zero, with what is held by the experimenter and what is not sent to the brain marked;
  - "Not the fly": the stand-ins, the supplied behaviours, the experimenter's inputs (held, changed, let go) and the tether as switches, and the line over the view that says what is moving the body;
  - the two eyes, ommatidium by ommatidium; watched groups of neurons with their rates over the last seconds, added by a selector;
  - the session log: everything done by hand and everything that happened, with its tick;
  - the transport: run, pause, one tick, restart, pace; simulated time, tick, real-time factor, compute time per tick, whole-brain spikes, snapshots dropped; the timeline across the whole width with every act and event, which can be dragged to look back at any tick that has been simulated (a click ahead of now says it has not been simulated yet);
  - "save session", and a check that makes the saved run again on a new brain and says whether every hash was met.

**Not built yet**, of what section 2 marks for the first build:

- Simulate's Brain view and the small soma cloud on the World view. The tab says so.
- On Simulate's World view: the camera through the eyes; running on from an earlier tick; the switches and inputs as they were at a tick being looked back at (they are shown as they are now); "save as an experiment"; a second fly; odour, light and wind as place tools (the world has them, the tools do not); labels in the view at the legs that taste; taking a watched group away.
- Experiment's Brain view; an experiment as an editable form; the arm editor and the expectation editor; export; the results of a screen (a screen can be run and its report is saved, and nothing shows its ranking).
- History's detail of one item (every hash, the model constants), and reopening an old run in place of the latest.
- The camera through the eyes on Playback; the jointed body's own switches (its muscles are a stand-in with no switch in the app yet).

**The fly as it is drawn** (2026-11-15). The fly in every view is the core's figure, `crates/drosophila-core/bodies/fly-figure.json`: the surfaces of the flybody model ([[Vaxenburg 2025|Vaxenburg et al. 2025]]), thinned from 272,550 triangles to 45,005 by `uv run body-figure`, each in the frame of the part of the jointed body that carries it. The page gets it once, with how the jointed body stands, from the command `figure`. It works out no pose of its own:

- **A fly with jointed legs** is drawn where the core says its 67 parts are (`Body::poses`): the root and each of 66 links, as a place and a turn (49 until 2026-11-15, when the legs got the flybody model's hinges; the 18 links that are only joints carry nothing to draw). A snapshot carries them in its section `parts`, and a film in each frame's `parts`. A leg is drawn bent as the physics has it, so a fly that no neuron holds up is seen resting on its joints' stops and the tip of its abdomen.
- **A fly with the reduced body** is drawn from the same 67 places, which for this body are a picture: it has no legs, and the core places the jointed body's legs from its gait stand-in's cycle (`sim/stepping.rs`; 2026-11-15, at the user's request, since a fly sliding on still legs read as wrong). A foot the stand-in has down stays where it is on the ground; a foot it has up goes forward, lifted 0.1 mm; the leg's six driven hinges are turned to put it there. With the gait switched off, standing, and in the air, the legs are drawn as the jointed body stands when it is made. The page says under the body's name that the legs are a picture of the stand-in. What the picture is not: [[limitations]], [[limitations#^M7|M7]]. A body that gave no places would be drawn standing at the place and heading of its state.
- **Two values of the body's state are drawn with parts of the figure**: the wings are spread while the body is in the air and folded otherwise, and the proboscis is as far out as the state says, between five places the figure gives for it (the flybody model's two proboscis joints from one end of their ranges to the other). Neither body has those joints. The drawn tip of the proboscis is not the point the core tastes with, which the reduced body's geometry places ([[limitations]], [[limitations#^H11|H11]]).
- **The body is chosen on Simulate** (Reduced or Jointed, in the Scenario panel). The choice opens the same scenario and seed again with that body, stays for what is opened next, and takes the place of the body a scenario file names. "Not the fly" and the line over the view list only the switches that act on the body in use, and the jointed body's own stand-ins (its muscles, its leg joints) as always on.
- **The tick is chosen on Simulate** (20, 5, 2 or 1 ms, in the Scenario panel; 2026-11-15, asked for so that a fly slowed to a tenth of real time still moves smoothly). `open_session` takes `tick_ms`, from 0.5 to 100 ms and a whole number of the model's steps; without it a session has the experiments' 20 ms. The choice opens the same scenario and seed again and stays for what is opened next. A picture is made every tick, so at 1 ms and a tenth of real time there are a hundred a second. It is another run and not the same one drawn more often: brain and body exchange values twenty times as often. A saved recording says its tick (`WorldRecording::tick_ms`) and is checked at it. The hash of everything is taken every simulated second whatever the tick. Kept snapshots are 15 kB a tick, so at 1 ms the 256 MB kept to look back at is 18 seconds.
- **The model is chosen on Simulate** (2026-11-15, asked for by the user): a switch of the presets the core carries (`shiu`, the published model, and `settled`), and under it the model's ten constants, any of which can be set by hand over the preset. `open_session` takes `base` (as before) and `model`, a map of constants by name; the session's description says `base`, `set` (what was set by hand) and `model` (each constant's name, unit, meaning, value, published value and the value the presets give). Nothing is changed in a running simulation: a choice opens the same scenario and seed again. A preset chosen clears what was set by hand. The header says `model shiu + 1 by hand`. A saved run keeps what was set by hand in its `meta.json` and is checked with it. What cannot be a model is refused by the core with its reason (a time constant of nothing, a step the tick is not a whole number of). The presets are listed by `status`.
- **A third preset and a pointer to the most recent** (2026-11-24, the pointer asked for by the user): the switch now also offers `lineage` ([[D002 the lineage preset|D002]]) and, after the presets, `latest`, which is not a preset: it opens the simulation under the most recent preset the core carries and the simulation is kept under that preset's own name, so that a recording made under `latest` today is not another model once `latest` moves. The status command says which preset that is. The switch goes onto a second line where it is wider than its panel. Looked at in a headless browser: `latest` clicked, the simulation opened again under `lineage`, both lit, and the line under the switch says "latest is lineage". With no choice made the screen opens under `latest` (the user, 2026-11-24, later the same day); before that it opened under `settled`.

**The live simulation, in short.** The core's `Live` (`sim/live.rs`) is a scenario taken a tick at a time; `Scenario::play` is a `Live` run that nothing is done to. Everything done by hand is an `Act` (a change to the world, an input held or let go, a part of the body switched, the tether), kept with the tick it came before; the recording carries them and makes the run again. The backend's thread steps the `Live` run at the pace asked for, takes requests between ticks, and leaves a snapshot: a 64-byte header and six sections of 32-bit floats (flies, things, actuator values, gauge rates, sensor values, and where each part of a body that has parts is), whose places the session's description gives. The description also carries everything that changes rarely, with a `structure` number that goes up when the snapshot's shape does.

**How it is checked:**

- The backend's tests run a real experiment through the commands and compare the report with the bench's own, bit for bit.
- They run a live simulation through the commands (ticks, things done by hand, a refusal, a pace, saving) beside the same run made with the core alone, and compare positions, commands and the recordings, which must be equal; the saved recording made again on a new brain meets its hash.
- The snapshot's layout is pinned by a file (`backend/tests/fixtures/snapshot-v2.bin` with its description) that the backend's test writes and compares, and that the page's own decoder reads in its test (`ui/src/snapshot.test.ts`).
- `DROSOPHILA_SELFTEST=1` opens the real window, asks the backend for its status through the window's own channel, opens a simulation and fetches a snapshot of its second tick as bytes, checks the page drew, and closes.
- The screens were photographed in a headless browser against the mock, and Simulate was driven there with real clicks on a screen of two device pixels a pixel (a post placed and dragged, a switch, a ball sent at the fly, run, looking back and to now, sliding the view, save, check), each compared with what the backend then reported.
