2026-11-15. The user: the brain steps at 0.1 ms and the simulation at 20 ms; could the simulation's steps come down to 1 ms, so that at a tenth of real time the fly still looks smooth.

## How I read it

The 20 ms is the tick: how often brain and body exchange values, and so how often there is a new picture. The core has always taken any tick that is a whole number of model steps; the app pinned it at the experiments' 20 ms. There were two ways to a smooth picture: places within a tick, drawn more often, or a shorter tick. The user asked for the second, and it is also the one that is closer to the fly ([[limitations|limitations.md]], [[limitations#^K1|K1]]). It is another run, not the same one drawn more often.

## Done

- **Backend**: `open_session` takes `tick_ms` (0.5 to 100 ms; the core refuses one that is not a whole number of model steps). A session's description says its tick, as before. The hash of everything is taken every simulated second whatever the tick (it was every 50 ticks, which is the same at 20 ms).
- **Core**: a `WorldRecording` says its tick and refuses to be replayed with minds of another. One that does not say was made at 20 ms, and one at 20 ms is written as before, so saved runs still read and check.
- **Page**: a Tick switch (20, 5, 2, 1 ms) in the Scenario panel, beside the body. It opens the same scenario and seed again and stays chosen.
- **Default**: still 20 ms, so that what Simulate shows is by default what the experiments measure. One click changes it and it stays.
- **Test**: a session at 1 ms is the core's own run at 1 ms after 250 ticks (place, heading and all 49 drawn parts), bad ticks are refused, and its saved recording says 1 ms and replays exactly.
- **Looked at** in a headless browser: the switch clicked, a walking fly at a tenth of real time making 100 ticks a second, the choice kept over a reload.

## Measured

Two simulated seconds of a walking fly through the backend, on this machine: 2.65 s of wall time at a tick of 20 ms, 2.67 s at 5 ms, 2.87 s at 2 ms, 2.88 s at 1 ms. The brain is nearly all of the cost; the exchange and the world are little.

## Left

- At 1 ms the snapshots kept to look back at fill in 18 seconds (backlog).
- What the fly does at 1 ms against 20 ms is not measured (backlog; [[limitations|limitations.md]], [[limitations#^K1|K1]]). In the one look the [[walking speed]] was the same and the path another.
- Playback is at its experiment's tick.

## Found while doing it

- **The app's test that failed once in the last task failed again and was caught.** The live-simulation test read the session's description as soon as a tick's snapshot was there, and the description is made again a little after. It expected kept ticks `[63, 64]` and read `[63, 63]`. The test now waits for the description to tell of the tick, in three places. Three runs since have passed. The first commit of this work (`ec14801`) was made on a run where it had failed, which I saw only afterwards; the fix is the next commit.
- **The first timing loop I wrote for the measurement never ended** (it read a field the description does not have), and was stopped.

