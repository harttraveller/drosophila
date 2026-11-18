2026-11-14. Plan phase 6, from the design in [[app design|app-design.md]] (written by the design session and committed as handed over).

## Done

- **Core** (`crates/drosophila-core/src/bench/`): `Bench::film`, one fly of one arm simulated again with where everything was at every tick; `Watch`, progress and cancelling for a run.
- **`tauri/backend`**: the library, the queue, history on disk, films; ten commands. `serve` puts it on HTTP on this machine.
- **`tauri/shell`**: the Tauri window, and a self-test that opens it, checks the page drew and the backend answered through the window, and closes.
- **`tauri/ui`**: React, TypeScript, Vite, three.js, the IBM Plex fonts carried in the app. The window, Experiment's Results and Playback, the transport bar, History. Simulate is a placeholder that says it is not built.
- **Checks**: `uv run check` gained the app's steps (`ui-install`, `ui`, `app-fmt`, `app-clippy`, `app-test`).
- **Docs**: [[app design|app-design.md]] sections [[app design#6. Decisions|6]] and [[app design#8. What is built|8]], the plan, `AGENTS.md`, the backlog.

## Checked

- Backend tests on the real brain: the library, a run with progress, its history, and that the report equals the bench's own bit for bit; refusals.
- The real window: `DROSOPHILA_SELFTEST=1` passed.
- The two screens photographed in a headless browser against the mock, with real results.

## Decisions

- React, TypeScript and Vite for the panels; what moves every frame is drawn to a canvas from one clock.
- The app is its own Cargo workspace, since the shell needs the built frontend and several hundred crates nothing else needs. The backend is a separate crate so that it is tested without either.
- A film is JSON for now.
- The address can say which screen to open, for screenshots and tests.

## Found

- **Looking at the escape corrected two statements made from tables** ([[fidelity|fidelity.md]], section [[fidelity#21. What playback showed about the escape|21]]; finding 29 rewritten): the leap is the half-millimetre take-off, commanded 40 ms before the Giant Fiber fires, and the fly dodges the ball by walking. Also seen there and new: the proboscis comes part of the way out when the ball looms ([[Q027 proboscis on looming|Q027]]), and the landing command fires once a second while the fly walks (noted in [[Q009 image motion response|Q009]]).

## Places changed for that correction

[[fidelity|fidelity.md]] (section 21, dated notes in 17 and 19), [[findings|findings.md]] (29 and its contents line), [[plan|plan.md]] (phase 5, stage 4), [[Q008 escape direction|Q008]], [[Q009 image motion response|Q009]], [[Q027 proboscis on looming|Q027]] (new).

## Not done

- [[app design|app-design.md]], section [[app design#8. What is built|8]], "Not built yet"; [[backlog|backlog.md]], "The app: what comes next".
- The self-test is not in `uv run check`, since it opens a window.
