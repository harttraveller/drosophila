2026-11-14. After the user's review of phase 5, stage 2.

## What the user said

The body's "a flight ends after 2 seconds" was a behaviour engineered in because the simulated fly acted in an unexpected way. The project is a true simulation of a fly, not a fly-like agent made of heuristics on a connectome. Odd behaviour means the model or the simulation is wrong and is resolved by research. Switch it off, discourage such additions, and put the point in `AGENTS.md`.

## Done

- **`AGENTS.md`**: a section, "Fidelity before expected behaviour". It separates an engineered behaviour (not allowed), a stand-in (allowed when declared, listed and switchable), and an input an experimenter applies (a stated condition of a run).
- **[[plan|plan.md]]**: rule 18; the decisions of this review in phase 5; the action and sense tables.
- **`crates/drosophila-core/src/sim/body.rs`**: `Parts` now has two kinds.
  - Stand-ins, on: gait, flight stabiliser, energy account.
  - Supplied behaviours, off: hover, the flight limit, the walking urge, and a new switch for the steered jump. `Parts::supplied()` lists the ones that are on.
- **[[deviations|deviations.md]]**: section 7 lists every part of the body with what it stands for or decides, and what replaces it; section 3 says what kind of thing the walking drive is.
- **Tests**: a jump is a hop unless the wings are commanded; the supplied behaviours still do what they say when switched on; the body reports no urge to walk.

## Decisions that went beyond what the user named

The user named the flight limit. I applied the same rule to three more, and say so here so that it can be reversed:

- **Hover is off.** It decided that the wings go on beating. With it on and the limit off, a fly would fly for ever, and that would be the body's doing and not the model's.
- **The body reports no walking urge.** A scenario sets the walking drive itself and says so.
- **A jump goes the way the body faces.** Steering it by the turn command chose the escape's direction for the fly.

## Consequences

- The simulated fly does not fly. Nothing reads wing power from the brain ([[Q024 wing power|Q024]], opened).
- The simulated fly does not walk unless a run drives it ([[Q016 resting state|Q016]]).

## Also in this task

- Opened [[Q022 leg taste cells|Q022]] (which leg taste cells carry sugar), [[Q023 photoreceptor columns|Q023]] (photoreceptors and ommatidia; raised by the user's request for a photoreceptor path) and [[Q024 wing power|Q024]] (wing power).
- [[references|references.md]]: Thoma et al. 2016, Kohatsu et al. 2022 and Tastekin et al. 2026, abstracts only. The full text of the last was not obtained.
- [[backlog|backlog.md]]: the dynamics of pushed objects, deferred.

## Searched

For the old statements ("flight limit", "walking urge", "six engineered", "side the fly is turning", "hover"): the agent docs, the questions, the core, the Python package and the tools. Changed: [[plan|plan.md]], [[deviations|deviations.md]], `body.rs` and its tests. The stage 2 worklog has a dated note.
