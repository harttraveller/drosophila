2026-11-14. Plan phase 11, the tooling. Agreed with the user: build the research tools before more experiments, so that nothing about a particular hypothesis gets baked into the tools; order of work is bench, photoreceptor path, app.

## Done

- **`crates/drosophila-core/src/bench/`**
  - `variant.rs`: a variant of the fly as data, graph changes in memory, presets as variants, `extends` with shared bases taken once.
  - `experiment.rs`: experiments as data, the two protocols, measures, expectations judged against the noise, traces, recordings, the report as Markdown and JSON.
  - `screen.rs`: silencing and activation screens, candidates listed or found on paths in the graph.
- **`src/bin/flybench.rs`**: `run`, `screen`, `preset`.
- **`presets/`**: `shiu` and `settled` as variants.
- **`experiments/`**: sugar at the proboscis; sugar on the legs, with the hypotheses of [[Q026 leg sugar goes nowhere|Q026]] as arms; numb legs on sugar; escape without the Giant Fiber.
- **`sim::Fly::on_graph`**: a fly on a graph made from the file's. **`Model::set`**: a constant by name.
- **Tests**: `tests/bench.rs`, 6, on the nine-neuron graph.
- **Docs**: [[bench|bench.md]] (how to use it), [[fidelity|fidelity.md]] section [[fidelity#19. The experiment bench: first runs|19]], [[findings|findings.md]] entries 27 to [[findings#29. The take-off neurons beat the Giant Fiber, and the escape is a half-millimetre hop|29]], [[benchmarks|benchmarks.md]], the plan, `AGENTS.md`.

## Checked

- `settled` made in memory from the published graph is the built `settled` graph file, edge for edge.

## Found while building it

- **A bug the bench caught in itself.** Combining two variants that share a base let the base undo the first one's change. Seen as two arms with identical numbers; fixed, with a test.
- **Silencing left a neuron firing.** The kernel's silencing stops a neuron's output only, so a decoder still read it. Seen as an escape that did not change when the neuron the jump is read from was silenced. The bench's `silence` now takes a neuron out both ways, and `mute` is the old meaning.
- **An expectation of mine was wrong**: that silencing the Giant Fiber would stop the fly leaving the ground. The take-off neurons do it in the same tick (finding 29).
- **Which hypothesis of [[Q026 leg sugar goes nowhere|Q026]] holds** (finding 27). Recorded in the ticket and left there: the questions are parked.

## Decisions

- **The bench runs on the published graph and presets are changes to it**, so that any part of a preset can be undone in an arm without a graph build.
- **A stimulus can be an arm** (`sensors`, `hold`), so that "with sugar" and "without" are compared by the same machinery as two models.
- **An expectation needs more than its `by`**: also twice the standard error over seeds.
- **A selector that picks nothing is an error**, also in a preset.

## Not done

- [[backlog|backlog.md]], "The bench: what the first version leaves out".

## Later the same day: two gaps closed

Asked for by the user before the photoreceptor path.

- **An arm can change the harness** (`harness`: remove, scale, aim, add a sense, add an action) **and the world** (`things`, and `scenario` as a JSON merge patch).
- **A screen makes any change** (`change`, with `"$candidate"`), from any arm (`on`), over candidates grouped by any column (`by`), listed, picked by a selector, or found on paths and kept to `among`.
- **Arms run a few at a time**, so that a large screen does not hold a graph for every candidate.
- Tests: three more in `tests/bench.rs` (9 in all).
- Worked examples: `numb-legs-on-sugar` with a world arm and two harness arms; `screens/unpredicted-relays-of-leg-sugar.json`. Results in [[fidelity|fidelity.md]], section [[fidelity#19. The experiment bench: first runs|19]], last part.
