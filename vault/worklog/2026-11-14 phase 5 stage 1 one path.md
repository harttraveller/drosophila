2026-11-14. Plan rule 17. Follows [[2026-11-14 phase 5 stage 1 rust fly|2026-11-14-phase-5-stage-1-rust-fly.md]].

## Done

- **Rust** (`crates/drosophila-core/src/sim/`, `harness/rig.rs`):
  - `Fly::drive` sets a held current or a rate on neurons beside the harness's input. It adds to it, is recorded as a mark, and a reset removes it. A current may be negative.
  - `Fly::watch` and `Fly::watched` count the spikes of any group of neurons each tick.
  - `Fly::start_replay` and `Fly::step_replay` run a recording one tick at a time; `replay` is built on them.
  - Bound in Python with `set_gain`, `count_neurons` and `neuron_counts`.
- **`python/drosophila/brain.py`**: `KernelBrain` holds an `rs.Fly` under the literature harness, in place of a population. Channel values held with `Brain.sense` go to the harness each tick; `Brain.actuators` holds what it read back. What is held on populations (`drive`, `fire`, `pulse`, `mute`) reaches the neurons through `Fly::drive`.
- **`python/drosophila/vocabulary.py`**: the built-in senses are functions from a value to channel values; the built-in actions read actuator channels. The Python encoders of the built-in senses and the Python walking decoder are removed. A new sense, `walk_drive`. `Brain` gained `sense`, `sensed`, `actuators`, `calibrate`, `veto`; `ScriptedBrain` gained `act`.
- **`python/drosophila/fly.py`**: actions are read through their slots; the kernel applies the input conditions to channel values; recording and replay on a kernel are the kernel's own. The range example writes loom channels.
- **Tests**: `test_fly.py` adapted to channels (41 tests); `test_brain.py` passes unchanged and gained two tests (9).
- **`tools/validate/drosophila_validate/rover.py`**: a run with the walking drive.

## Decisions

- **The Python decoder classes stay** as helpers for actions written as functions, although the user had agreed to retiring them. Removing them would have removed a capability (reading any population from Python), and binding the Rust decoders over watched groups is its own piece of work. It is in the backlog.
- **Two prototype checks were retired**, both of the Python walking decoder. The harness's decoder, with its reversal rule, is tested in the core.
- **A model's rule for the refractory period of driven neurons** is now fixed at "while driven", which is the harness's rule. The other two values raise `NotImplementedError`.
- **A recording on a kernel must start fresh**, as in the core. `Fly.record` raises if the fly has run.

## Not done

- Slot options, pacing, the Python decoder classes and the body map are still Python-only ([[backlog|backlog.md]], "What is left of the Python path").
- Gains and silencing set on the brain are not recorded.
- `Model.strandbeest()` still does not run.

## Found on the way

- **The rover experiment of phase 4 had never taken its sugar away.** Its rows called "sugar for the first second" held the sugar for the whole minute, because a sense keeps its last sample. Fixed in `rover.py`; [[fidelity|fidelity.md]], section [[fidelity#15. Phase 4: a closed loop, and three questions from the review|15]] has a dated correction and the corrected run.
- **With the walking drive the fly drives the rover for a minute**, at a forward command of about 0.37.
- **Reporting the fly's own leg speed back to it slows the walk** ([[findings|findings.md]], entry [[findings#19. The fly's own leg speed slows its walk|19]]; added to [[Q002 leg contact and flight|Q002]]).
- Python outside the kernel now costs 0.38 to 0.45 ms per tick ([[benchmarks|benchmarks.md]]).
