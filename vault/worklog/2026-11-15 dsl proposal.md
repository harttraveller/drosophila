Asked by the user: review the repository and propose syntax and semantics for a DSL for interacting with, experimenting on and controlling the connectome.

- Wrote [[dsl proposal|meta/agent/docs/dsl-proposal.md]]. No code was changed and nothing was run.
- The proposal is a surface syntax that elaborates to the core's existing types (`Selector`, `Variant`, `Experiment`, `Screen`, `Scenario`, `Harness`, `Act`), with neuron expressions, quantities with units, queries and a session form for a running simulation.
- Read: `AGENTS.md`, [[bench|bench.md]], the experiment, scenario, screen and preset files, the type definitions in `bench/`, `harness/format.rs`, `data/table.rs`, `sim/scenario.rs`, `sim/live.rs`, `sim/world.rs`, the headings and rules of [[plan|plan.md]], [[backlog|backlog.md]], [[graph file format|graph-file-format.md]], the public surface of the Python package. Not read: [[fidelity|fidelity.md]], [[findings|findings.md]], [[app design|app-design.md]], the kernel, the body.
- Seven decisions are left with the user (section 11 of the proposal). The one that bears on the fidelity rule is whether an intervention triggered by the fly's state may be written at all; the proposal leaves it out.
- `uv run check` was not run: only two markdown files were added.
