2026-11-15. The user asked for the app to use "the more accurate fly body" in place of the plain drawn one (three ellipsoids, two eyes, lines for legs).

## How I read it

Two things were meant by "the accurate body": what is drawn, and what is simulated. I did both, and kept them apart:

- **What is drawn** is now the flybody model's own surface, for every fly in every view, whichever body it has.
- **What is simulated** is the user's choice on Simulate: Reduced or Jointed. I did not make the jointed body the default. No motor neuron is connected to its muscles yet (plan phase 8, step 3), so with it every scenario shows a fly lying on its joints' stops, and the user decided earlier that both bodies stay. The default is what the scenario names, which is the reduced body.

## Done

- **`uv run body-figure`** (`tools/bodyref/drosophila_bodyref/figure.py`): reads the flybody model's meshes as data and writes `crates/drosophila-core/bodies/fly-figure.json`: 63 surfaces, 45,005 triangles thinned from 272,550, 0.86 MB, each in the frame of the link of `fly-legs.json` that carries it. The wings and the proboscis parts are in their own frames, with places to be drawn in. `model.py` now shares the frames (`frames`), and `body-model --check` still says "same".
- **Core**: `sim::Figure` and `FLY_FIGURE`; `Body::poses` (the root and each link, a place and a turn; nothing for a body in one piece); `JointedBody::stance` (how it stands when made); `FlyBody::switched` and `fixed` (which switches act on a body, and its stand-ins that have none); a film's frame carries `parts` for a body that has them; `physics::quaternion_of`.
- **Backend**: the command `figure`; `open_session` takes `body`; the description says `body`, `bodies` and `fixed`; the snapshot has a sixth section, `parts`. Its version is 2 and the fixture was written again as `snapshot-v2`.
- **Page**: `components/FlyFigure.ts` builds the fly from the figure and puts it where it is said to be; both views use it; Simulate has the body choice, and lists the jointed body's stand-ins.
- **Tests**: core, that the figure is on this body's parts and its lowest point is at the floor when the body stands (within 0.03 mm), and that poses are the stance when made, turn with the body and change when a muscle is driven; the film of a jointed fly; backend, the jointed fly through commands equals the run without the app, part for part; page, five tests of the placing.
- **The window's self-test** (`DROSOPHILA_SELFTEST=1`) now also fetches the figure and opens its simulation with the jointed body, and passes in the real window: 49 parts in the snapshot.
- **Looked at** in a headless browser, driven with real clicks: both bodies on Simulate, the proboscis out under sugar, the limp fly from the side, and Playback of the escape experiment.

## Found while doing it

- **The limp fly can now be seen**: tail down, the tip of the abdomen on the floor, the legs sagged. It is what [[deviations|deviations.md]], section [[deviations#8. The jointed body: stand-ins|8]], says in numbers.
- **The ring under a fly was hidden** once a jointed fly had sunk, since it was drawn at the body's height. It stays on the floor now.
- **"Moving the body" listed the gait and the flight stabiliser for the jointed body**, which does not use them. It lists what acts.

- **One run of the app's tests failed, once, and I did not see where.** It was the backend's command tests, in the first run after this work's new test joined them; I had kept only the end of that run's output. Nine runs since have passed. The older live-simulation test slept a fixed 400 to 500 ms in two places and then asserted on the log, and there are now four tests side by side with a brain each where there were three, so I made those two waits wait for the thing itself. That is a likely cause, not a confirmed one. If it fails again, the log to keep is `cargo test --manifest-path tauri/Cargo.toml -p drosophila-app-backend --test commands`.

## Decisions that are mine, for the user to change

- The reduced body is drawn standing, with legs that do not move. The old picture stepped its line legs from `leg_phase`, which was the page's own drawing; a fly's legs drawn stepping when the body has no legs seemed the wrong side of "never draw what the core did not compute". The cost: the gait stand-in's stepping is no longer shown.
- The fly's colours are the flybody materials'; the eyes are the app's eye red.
- The body chosen stays chosen for what is opened next, and overrides a scenario file's own.

## Not done

- What is in [[backlog|backlog.md]], "The jointed body: what is left", first item.

**Note, 2026-11-15, later.** The test failure that was seen once here and not caught was seen again and caught, while adding the tick choice ([[2026-11-15 a shorter tick in the app|2026-11-15-a-shorter-tick-in-the-app.md]]). It is `a_live_simulation_through_commands_is_the_one_made_without_the_app`, at the place where it reads which ticks are kept: `[63, 63]` where it expected `[63, 64]`. The session's description is made again a little after the tick it tells of, and the test read it as soon as the snapshot of that tick was there. It is a race in the test and not in the app. The test now waits for the description at the three places it read it that way. The fixed waits replaced earlier were not the cause.

