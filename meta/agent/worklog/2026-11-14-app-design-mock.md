# 2026-11-14: desktop app feature list and mock

- Read `AGENTS.md`, `plan.md` (sections 1 to 4, phases 6, 11, 12), `plan-research/R3-app-ui.md`, `bench.md`, `deviations.md`, `findings.md` (26 to 29), `fidelity.md` (section 19), the scenario, experiment, screen and preset files, `sim/recording.rs` and `sim/world.rs`.
- Wrote `meta/agent/docs/app-design.md`: screens, features by build order, the rules the interface follows, colours and type, what in the mock is real.
- Drew six screens as a Claude Design canvas (Live, Compare, Brain, Bench, Runs, Rig): https://claude.ai/artifact/Vsegea4SULah2cT98HJwAi
- The canvas was not opened and checked after it was published.
- No code in the repository was changed.
- Later the same day, after the user saw the canvas: the soma cloud was added to Live as a panel that shares a tab with the session log; `app-design.md` section 6 now records two decisions (docked brain panel, fixed panels); rearrangeable panels were added to `backlog.md`.
- Later again: the Live and Compare screens were renamed Simulate and Playback in the canvas and in `app-design.md`; the app opens on Simulate the first time and afterwards reopens in the state it was closed in (`app-design.md`, sections 1, 2 and 6).
- Later again: the Bench screen was renamed Experiments. Added to the canvas and to `app-design.md`: a run queue, an arm editor, the library scored under `shiu` beside `settled` (no `shiu` score exists yet, so the canvas shows it as not run), and "save as an experiment" on Simulate.
- Later again, with the user: the app was restructured to two screens (Simulate, Experiment), each with a switch for its main area, and a History panel. The robot screen was dropped. Experiment results now show one dot per fly and a fly is played back by simulating it again. `app-design.md` was rewritten to this structure and the canvas redrawn as five artboards. The canvas was not opened and checked.
- Exported the five screens to `meta/agent/docs/app-design/` as `.html` and `.png`, with `tokens.css` and a `README.md`. The screens were rendered and looked at for the first time for this export; overflowing columns, a results table that lost a column, cropped views and overlapping labels were fixed in the canvas, and the screens were made 1000 high.
