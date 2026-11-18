2026-11-15. The user agreed that the reduced body should stay the default, and asked for its legs to step: drawn standing and sliding, it "looks pretty unnatural".

## How I read it

The reduced body has no legs. It has a gait stand-in that keeps one number, where the first tripod is in its cycle, and says which feet are down. The page may not make up a pose ([[app design|app-design.md]], section [[app design#3. Rules the interface follows|3]]), which is why the stepping the first drawing showed was taken out. So the stepping had to come from the core, and had to be a picture of what the stand-in already says and of nothing more: nothing new decides anything, and nothing in a run changes.

## Done

- **Core, `sim/stepping.rs`**: where the jointed body's legs are for a reduced body, from its state. A foot the stand-in has down stays where it is on the ground while the body goes over it at its speed and turning rate; a foot that is up goes forward along the same line, lifted by half a sine of 0.1 mm (hand-set); the leg's three driven joints are turned, within their ranges, to put the foot there (damped least squares from the standing pose, a joint at its stop held). `ReducedBody` gives it through `Body::poses`, so the snapshot and the film carry it as they carry the jointed body's parts. With the gait switched off, standing, and in the air the legs are as the jointed body stands.
- **`Mechanism::placed`**: where every body of a mechanism is for given angles. The engine's own placing now goes through it, so there is one account of the kinematics. `ReducedBody::stepping` says whether the stand-in is stepping, and the [[stance duration|stance time]] and duty it steps with.
- **Nothing in a run reads the picture.** The sensors, the feet the world uses (`Anatomy::feet`), the state and its hash are untouched; the core's and the app's tests of runs pass unchanged.
- **Page**: no new drawing code. The text under the body's name says the legs are a picture of the stand-in and not the fly's own leg movements.
- **Tests**: in the core, that a standing reduced body's 49 places are the jointed body's as made; that walking straight a foot that is down moves less than a millionth of a millimetre over the ground (measured: under a billionth) and on a curve less than 0.02 mm (measured: 0.006); that a foot that is up is off the ground; that no foot goes under the floor; that with the gait off nothing steps. In the module, that a step's whole line is reached on the ground, how short a lifted front foot falls, and that the angles stay in their ranges whatever is asked. Backend: a reduced fly's snapshot has 49 parts.
- **Looked at** in a headless browser: Simulate with a held walking drive, eight ticks one at a time from the side, and Playback of the escape experiment. The legs step; no page errors.

## Found while doing it

- **A front foot of the jointed body can hardly be lifted behind where it stands** with the three joints it drives: [[findings|findings.md]], entry [[findings#31. The jointed body can hardly lift a front foot behind where it stands|31]]; [[limitations|limitations.md]], [[limitations#^H14|H14]]; [[Q028 leg motor neurons|Q028]]. The femur stands 0.15 rad from the top of its range (so it does in the flybody model's file) and the one joint at the body is upright. It bears on step 3 and is in the backlog as a choice for the user.
- **The gait stand-in does not step when the body turns on the spot**, and makes a step about 0.9 mm long at any speed: [[limitations|limitations.md]], [[limitations#^G7|G7]]. Not changed: it is the stand-in's behaviour, and changing it changes what the legs report to the brain.
- **A step's cycle is three or four ticks at a fast walk** (3.6 at 21 mm/s). One picture a tick is then coarse in slow motion. Smooth stepping needs places within a tick from the core: backlog.
- **Every film now carries 343 numbers a tick**: the escape experiment's six seconds are 1.2 MB where they were a few tens of kilobytes. Backlog, with the film as binary.

## Decisions that are mine, for the user to change

- The swing's height, 0.1 mm, and its shape. No source was read for how high a fly lifts a foot.
- The middle of a step is where the foot stands in the flybody model's default pose.
- No step is drawn longer than 1.2 mm; beyond it the feet slide.
- The picture goes with the gait's switch and has none of its own.

## Checks

`uv run check`: all 14 steps pass. On the first run four failed: formatting in the core and the app, a clippy line in the new module's test, and the backend's live-simulation test, which worked out where a snapshot ends as if its last section, `parts`, were one number wide. That was right only while a reduced body had no parts; the test now uses the section's width.

Not run: the window's self-test (the shell is unchanged), `body-golden --check` and `bench_body` (no test body and nothing in the engine's step changed; its placing of bodies goes through `Mechanism::placed` with the same arithmetic, and the engine's pinned-hash and MuJoCo comparisons pass in the core's tests).
