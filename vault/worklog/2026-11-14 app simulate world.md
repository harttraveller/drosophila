2026-11-14. Plan phase 6, after the first part of the same day ([[2026-11-14 app first part|2026-11-14-app-first-part.md]]).

## Done

- **Core** (`crates/drosophila-core/src/sim/live.rs`): `Live`, a scenario taken a tick at a time; `Act`, what is done to it by hand; `Gauges`, the rates of the neurons each actuator value is read from and of any group named, by side. `Scenario::play` now runs on `Live`. `WorldRecording` carries `acts`, and its replay applies them. Small additions: `Parts::get`, `set` and `NAMES`; `Simulation::clear_input`, `inputs`, `tethered`; `Rig::action_neurons`; `Decoder::groups`.
- **Backend** (`tauri/backend/src/session.rs`): the simulation's thread, its paces, its queue of requests, its log, its description and its snapshots. Eleven commands more: `scenarios`, `open_session`, `session`, `close_session`, `pace`, `step`, `act`, `watch`, `save_session`, `save_scenario`, `check_recording`, and the snapshot as bytes.
- **Shell**: a `snapshot` command that returns bytes; the self-test opens a simulation and fetches one.
- **Frontend**: the Simulate screen (`screens/Simulate.tsx`, `screens/SimulatePanels.tsx`, `components/LiveViewport.tsx`, `snapshot.ts`), History for recorded simulations.
- **Checks**: `uv run check` gained `ui-test` (the page's decoder against the backend's fixture).

## Checked

- Core: a live run left alone equals `play`; one with things done by hand replays exactly from its recording, and not without them; the gauges change nothing and read what the decoders read.
- Backend, on the real brain: a live simulation through commands equals the same run made with the core alone (positions, commands, the recording); the saved recording replays exactly.
- The real window: `DROSOPHILA_SELFTEST=1` passed, with a snapshot fetched as bytes.
- A headless browser driven with real clicks: a post placed where clicked and dragged, the Hover switch, a ball sent at the fly, run, save, check. Each compared with what the backend reported.

## Found while building

- The test of things done by hand found that a change to the world made by hand was written to the log twice, once as done and once as if the scenario had made it. Fixed.
- On this machine the fly in a world computes a tick in 28 to 36 ms, so 1 times real time cannot be held: the app shows about 0.6 to 0.9 and says slow motion.

## Decisions

In [[app design|app-design.md]], section [[app design#6. Decisions|6]]: one live simulation at a time; snapshots fetched and not pushed; saved scenarios outside the repository; the paces; no "another fly" tool yet.

## Not done

[[app design|app-design.md]], section [[app design#8. What is built|8]], "Not built yet"; [[backlog|backlog.md]], "The app: what comes next".
