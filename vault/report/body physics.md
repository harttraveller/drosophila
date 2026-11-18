2026-11-14. Plan phase 8, step 1. The user asked for the candidates to be built and measured before one is chosen. This page has the measurement and a recommendation. **The choice is the user's and has not been made.**

**Followed up on 2026-11-15 in [[body engine review|body-engine-review.md]]**, after the user ruled MuJoCo out as a dependency (it would bring C++ into the project): the sources of MuJoCo and Rapier read, what a fly's body asks of an engine, our solver tested harder, and what writing our own implies. Read that page for the recommendation as it now stands.

## Contents

1. What was measured
2. Results
3. What each would mean for the project
4. Recommendation
5. What this does not tell us
6. How to run it again
7. MuJoCo on a fly with tarsal segments as light as a real one's

## 1. What was measured

One test fly, built three times from one description (`scripts/spike-articulated/spec.json`, `PROTOCOL.md`): a rigid body of 0.9 mg with six legs of three segments, 18 hinges, 24 degrees of freedom, in millimetres, milligrams and seconds. Each joint has a position servo. The fly is far simpler than a fly; it is light where a fly is light (a tibia of 0.004 mg on a body of 0.9 mg), which is what makes the problem hard for a solver.

Each engine ran the same tests at steps of 1, 0.5, 0.2 and 0.1 ms: stand for 2 s; walk for 3.5 s with a scripted tripod gait at 10 Hz; time a step; repeat a run and compare every bit.

| Candidate | What it is | Built by |
|---|---|---|
| Our own | Featherstone's articulated-body algorithm in plain Rust, about 500 lines, no dependency. The ground is a spring and damper with a grip that does not creep. The servo is taken at the end of the step, so that it is stable | this session |
| Rapier 0.36.1 | The Rust physics library measured in phase 0. Its reduced-coordinate multibody joints. In single precision (`rapier3d`) and in double (`rapier3d-f64`) | a sub-agent, checked by rerunning one setting; the double-precision build and both full reruns by this session |
| MuJoCo 4.0.1 | The C++ engine the published fly bodies (flybody, NeuroMechFly) are built on. Run from Python for this measurement | a sub-agent, checked by rerunning its quick mode |

The gait is a crude one and no result here is about the fly. With no slip the middle legs would carry the body at 15.0 mm/s and the front and hind legs at 11.5, so the legs disagree and about half a millimetre of slip in each stance is built in.

## 2. Results

Apple M2 Max, one thread. "At rest" means the standing fly's kinetic energy falls to nothing.

| | Our own | MuJoCo | Rapier, single precision | Rapier, double precision |
|---|---|---|---|---|
| Longest step at which it stands at rest and walks straight | 0.2 ms (at 0.5 ms it stands 0.11 mm low and walks a third slower; at 1 ms it is on its belly) | 1 ms | 0.5 ms with its usual settings (at 1 ms it does not come to rest and veers) | the same: 0.5 ms |
| Time for one step of one fly, microseconds | 3.9 to 4.0 | 15.8 to 17.6 in the engine; under 1 more from Python | 219 to 227 (66 to 67 with one solver iteration, which also passes) | 232 to 239 (71 with one iteration) |
| Time for 20 ms of body at that longest step, milliseconds | 0.39 (100 steps) | 0.35 (20 steps) | 9.0 (40 steps), or 2.7 with one iteration | 9.5, or 2.8 |
| The same for 100 flies | 100 times as much, on one thread | 100 times as much, as separate flies; 3.7 times more again if they share one model | 100 times as much | 100 times as much |
| [[walking speed\|Walking speed]] where it walks well, mm/s | 12.2 to 13.0 | 13.2 to 13.5 (12.3 to 12.5 with its other friction cone) | 13.4 to 13.6 | 13.3 to 13.6 |
| Slip per stance, mm | 0.58 to 0.70 | 0.50 to 0.52 | 0.51 to 0.54 | 0.52 to 0.54 |
| Standing height, mm (0.870 with rigid servos) | 0.837 to 0.854 | 0.836 | 0.860 | 0.860 |
| Kinetic energy left when standing (mg mm^2/s^2) | 1e-27 | 1e-16 or less | 1e-8 to 1e-10 | 1e-26 or less |
| Repeats bit for bit, same machine, across processes | yes | yes | yes | yes |
| The servo's torque limit | kept | kept, but a servo at its limit is integrated explicitly and can throw a light segment | not kept: the only stable servo cannot be limited (the torque asked for stayed under it in these tests) | the same |
| What it took to make it work | The ground's stiffness set from the [[step length]] | An integrator added two months ago (`discrete`); contact time constant a hundredth of its default | Contact stiffness 100 times its default; multibody joints; two other defaults | the same |

**Double precision changes nothing that matters for Rapier** (measured 2026-11-15 at the user's request, with `rapier3d-f64`, the same code and settings). It is 5 to 6% slower, the fly walks the same to three figures, and it comes fully to rest where single precision leaves a trace of motion. It does not help at 1 ms: the fly still does not come to rest there, and still veers, to the other side (heading change +0.27 rad against -0.19), which says the veer is noise and not a bias. A note on the words: "single precision" is about how many digits a number carries; both builds are ordinary 64-bit programs for this machine. (Found later by reading Rapier's source: its double-precision crate also switches on a `block-solver` feature by default that the single-precision one leaves off, so the two columns differ in that as well as in digits. Not measured apart.)

For scale: the brain of one fly in a world takes about 29 ms to compute a 20 ms tick ([[benchmarks|benchmarks.md]]). Our own solver and MuJoCo add about 1% to that. Rapier adds 10 to 30%, in either precision.

**The three agree.** [[walking speed|Walking speed]] is within 10% across them and standing height within 0.03 mm. The differences are of the size that MuJoCo's own choice of friction model makes (13.5 against 12.4 mm/s). The standing heights differ because how much of the weight the feet's grip carries is not determined by the statics; with its no-slip pass on, MuJoCo stands at 0.848 to 0.857, like the other two. (That reading is an inference.)

**A fly body in full detail is much dearer.** The flybody model (67 bodies, 108 degrees of freedom, 78 actuators) takes 77 to 98 microseconds a step in MuJoCo at its own 0.1 ms step: 15 to 20 ms for a 20 ms tick, about real time by itself.

## 3. What each would mean for the project

**Rapier is the weakest here.** It is 13 to 60 times slower than the others for the same fly, in single or double precision, cannot limit a servo's torque stably, hides numbers that have stopped being finite, and its heading was touchy to one setting. Phase 0 reached the same view on cost. Nothing in this measurement speaks for it.

**MuJoCo is the best solver.** It takes the longest step, holds the fly quietest, and brings what a fly body needs later: muscles and tendons as actuators, adhesion, and the two published fly bodies ready to load. A thing can be put into a running simulation and taken out (the model is compiled again in about 0.6 ms, with the state kept). Against it:

- It is a C++ library. The core would link it, the Python wheels and the app would carry it, and "the core is plain Rust" would end.
- There is no official Rust binding. The maintained third-party one (`mujoco-rs`) binds 3.17, not 4.0. No binding was built or run here.
- The result rests on the `discrete` integrator, two months old. With the older ones the step limit is about 0.25 ms, no better than ours.
- Whether it repeats bit for bit across machines was not tested, and a run with a thing added differs from one without it by rounding.

**Our own is the cheapest per step, the simplest to build and ship, and entirely the project's.** It costs the same as MuJoCo for a tick, since it needs five times as many steps and each is a fifth of the price. Against it:

- The ground's softness depends on the [[step length]], so results change with the step (12.2 mm/s at 0.2 ms, 13.0 at 0.1 ms). A fixed, physical stiffness with a step of 0.1 ms would remove that, at twice the cost.
- It solves no constraint. Joint limits, a foot's adhesion, things to bump into and other flies would each be written by hand, and each is a place to be wrong.
- Its sines and cosines come from the machine's library. For the same bits on another machine it needs the exact functions the kernel already has for the exponential.
- It has been checked against two other engines on one fly and one gait, and nothing more.

## 4. Recommendation

**Our own solver in the core, with MuJoCo as the reference it is checked against and not something the core links.** This is the arrangement the kernel already has: written in Rust, and proven against Brian2 through golden files that a Python tool regenerates. Here a tool would run the same body and the same commands in MuJoCo and store what it did, and the core's tests would compare.

Why:

- The cost is the same, and neither is a cost that matters beside the brain.
- It keeps the core plain Rust, the builds simple and the replay exact, all of which the project has paid for elsewhere.
- The search over many flies wants bodies that cost little and need no shared library.
- The agreement measured here says a solver of this kind is not far wrong. The reference keeps it honest as the body grows.

What would change this: if the body the research needs turns out to be the full flybody model with its tendons and its 108 degrees of freedom, MuJoCo behind the same body interface is the way, and nothing in the recommendation closes that door. It would be a second articulated body, not a replacement.

## 5. What this does not tell us

- Nothing about muscles. Every candidate drove its joints with a position servo. A muscle is a force that depends on activation, length and speed, and may be harder on a solver.
- Nothing about a brain driving the body. A scripted gait never saturates a servo; a brain might.
- Nothing about flight, about things to bump into, or about a second fly.
- One machine. No Linux, no x86.
- MuJoCo's timings were taken while the other arms were running on the same machine. Ours and both of Rapier's were taken again on 2026-11-15 with nothing else running, and are the ones in the table (Rapier's first, loaded, figures were 221 to 231). The differences between the engines are far larger than the load could account for.
- The Rapier and MuJoCo arms were built by sub-agents and checked by rerunning one configuration of each, not line by line.

## 6. How to run it again

From `scripts/spike-articulated/`:

- Ours: `cargo run --release --manifest-path own/Cargo.toml` (under a minute).
- Rapier: `cargo run --release --manifest-path rapier/Cargo.toml` (about 15 minutes). In double precision: the same with `--no-default-features --features f64`, which writes `results/rapier-f64.json`.
- MuJoCo: in `mujoco/`, `uv run --no-project --with mujoco --with numpy python -I run.py` (about 37 minutes; `--quick` for a few).

Each writes `results/<engine>.json`, which also holds the variants each arm tried and every setting it changed.

## 7. MuJoCo on a fly with tarsal segments as light as a real one's

2026-11-15, measured while making the reference for the engine in the core (`tools/bodyref`). The test fly with four tarsal segments of 0.00005 mg on each leg (42 joints; the body 18,000 times its lightest part), standing half a second and walking two with the same gait, in MuJoCo 4.0.1 with nothing changed but what the row says. No inertia added to any joint unless stated.

| MuJoCo's settings | Standing height, mm | [[walking speed\|Walking speed]], mm/s |
|---|---|---|
| `implicitfast`, step 0.1 ms, contact time constant 0.2 ms | 0.862 | 6.4 |
| the same, step 0.05 ms | 0.862 | 6.8 |
| the same, step 0.02 ms | 0.862 | 7.5 |
| the same, step 0.02 ms, contact time constant 0.05 ms | 0.880 | 10.7 |
| `discrete`, step 0.1 ms | 0.892 | 12.9 |
| `discrete`, step 0.05 ms | 0.886 | 13.2 |
| `discrete`, step 0.1 ms, contact time constant 0.05 ms | 0.901 | 13.2 |
| `implicitfast`, step 0.1 ms, added joint inertia 0.01 mg mm² | 0.879 | 11.6 |
| the same, added joint inertia 0.1 (the flybody model's) | 0.853 | 9.7 |
| `discrete`, step 0.1 ms, added joint inertia 0.01 | 0.876 | 12.0 |

- **MuJoCo's answer for this fly is between 6.4 and 13.2 mm/s, depending on its own settings.** With its recommended integrator it does not settle as the step shrinks. Its guide says mass ratios over 1,000 to 1 degrade its solver; this is 18,000 to 1.
- **The inertia the published bodies add changes the walk**: 11.6 mm/s with a little, 9.7 with the flybody model's amount.
- **Our engine gives 12.0 mm/s on this fly and the same to 0.2% across steps**, with nothing added.
- So on a leg with real masses MuJoCo is a weak reference. The golden file for this case uses `discrete`, which was steady across the settings tried, and the core's test allows it 15% where the simple fly is held to 10%. What holds our engine to account on this fly is its own convergence with the step.
- This does not say our engine is right and MuJoCo wrong. It says that at these mass ratios the two cannot be told apart by comparing them, and that a published result made with either depends on settings of this kind.
