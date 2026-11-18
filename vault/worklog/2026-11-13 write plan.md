Date: 2026-11-13

## Request

Move the prototype to a first, full working version: a Rust kernel, the Python frontend on top of it, and a Tauri app with a simulated environment and a realistic fly, including flight. Keep every design decision compatible with a later evolutionary search over the mapping from body sensors and actuators to neurons. Write a formal plan in [[plan|meta/agent/docs/plan.md]], after researching the repositories in `.local/reference`.

## What was done

- Checked `meta/agent/directives/` (empty).
- Read the current state: the repository layout, `Cargo.toml`, `pyproject.toml`, the Rust stub, `meta/human/roadmap.md` and `ideas.md`, and the relevant sections of [[reference review|reference-review.md]] and [[research and design|research-and-design.md]].
- Ran four research agents over the reference repositories on topics the first review did not cover. Their reports are in `meta/agent/docs/plan-research/` with absolute paths stripped:
  - [[R1 kernel|R1-kernel.md]]: kernel internals, Brian2 tests, determinism, speeds.
  - [[R2 body world|R2-body-world.md]]: flight, walking, sensors, environment, channel lists.
  - [[R3 app ui|R3-app-ui.md]]: app stacks, simulation and view split, panels, replay, assets.
  - [[R4 search multifly|R4-search-multifly.md]]: search attempts, evidence on the premise, multi-fly throughput, dimorphism, mapping size.
- Computed from our local data: superclass and sensory class counts in the annotation file; the weights file has 151.9 million raw rows, a largest contact count of 2,591 and 31,489 edges above 127, so counts need 16 bits.
- Wrote [[plan|meta/agent/docs/plan.md]]: summary, what the first version will and will not do, seven decisions with recommendations, architecture, eleven rules for search compatibility, eight phases with tests, benchmarks and exit conditions, risks, first steps.
- Saved the evolutionary-search direction to agent memory as a standing design constraint.

## Main choices in the plan

- The simulation loop (brain, harness, body, world) is in Rust; Python and the app are hosts of it.
- The harness is a data file with one schema for the literature mapping and a random one.
- The body is reduced-order, with gait and flight stabilisation supplied and declared as engineered.
- Stop points after the kernel benchmark (phase 2) and after the open-loop pathway tests (phase 4).

## Not done

- No code was written and nothing was built. Phase 0 has not started.
- The plan's decisions (section 3) have not been answered by the user.
- [[research and design|research-and-design.md]] is still uncorrected; the plan schedules that in phase 0.
- The research reports quote other projects' own figures. Only the claims marked as read in source or computed from data were checked.
- Nothing in the reference repositories was run.

## Follow-up: decisions and additions from discussion

- Decisions 1, 2, 3 and 7 recorded as decided in section 3 of the plan: one `drosophila-core` crate with Python bindings and the app each depending on it; both a reduced-order and an articulated body supported, reduced first; engineered additions are parameters and the plain model is selectable in the app; the prototype is kept.
- Added rules 12 to 15 (body as an interface, fine-grained channels from the start, replaceable neuron model, per-fly weight overlay).
- Added `drosophila test <seconds>` (terminal display with `textual`, random or named stimulus) to phase 2.
- Added the optional rustworkx round trip to phase 4.
- Added phase 8 (articulated body) and phase 9 (training), both exploratory.
- After the user reorganised the repository (root uv workspace, `python/`, `crates/drosophila-core/`, `tauri/`, `tools/`, `scripts/`), renamed the plan's layout references to match, added a "Repository layout" table to section 4, and recorded decision 4 as decided. Python tests go in `python/tests/`.
