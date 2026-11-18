2026-11-14. The user asked for the eye to have two paths to the brain: measured features into the cells that carry them, and light onto single photoreceptors, the second expected to work poorly at first and not to be foreclosed.

## Done

- **`tools/validate/drosophila_validate/columns.py`** (`uv run validate columns`): reads the dataset authors' spreadsheet of optic column assignments with the standard library and writes `crates/drosophila-core/annotations/eye-columns-malecns-v1.0.csv`: 892 right and 880 left columns with their L1, R7 and R8 neurons.
- **`crates/drosophila-core/src/data/annotations.rs`**: the core carries that table. Opening a MaleCNS graph file adds a text column, `eye_column`, to its neuron table in memory. `Table::with_text_column`. The graph files were not rebuilt and their identities did not change.
- **`harness/channels.rs`**: channel list 3. One sensor channel more, `ommatidium`, 2,808 values.
- **`sim/eye.rs`**: the eyes have the animal's ommatidia, named by their hex coordinates, in place of a regular lattice. The layout rule is in the code's documentation and in [[deviations|deviations.md]].
- **`sim/world.rs`**: fills `ommatidium` from the eye. **`sim/creature.rs`**: the brain does not hear it unless asked.
- **`tools/validate/drosophila_validate/literature.py`**: 1,332 entries from ommatidia to their R7 and R8 neurons. Harness id `f80da04ea32fd174`.
- **`experiments/seeing-by-photoreceptors.json`**: the two paths, each alone, both, neither, and the photoreceptors with [[histamine]] excitatory.
- Tests: the annotation table, the channel list's third version, the eye of the animal, the world filling the channel; the pinned counts in the Rust and Python tests.

## Decisions

- **An annotation set added on opening, not a new source in the graph file.** It needs no change to the file format, the builder or the independent verifier, and no rebuild. It is also where literature names for neurons can go later.
- **One eye for both paths.** The features are now measured over the animal's ommatidia too, so every result that depends on sight moved a little; all scenarios and experiments were run again ([[fidelity|fidelity.md]], section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]).
- **Light becomes random events, not a current.** A current would make every photoreceptor under the same light fire in step ([[Q015 currents in step|Q015]]).
- **Only R7 and R8.** The outer photoreceptors have no column in the source. They were not given one by inference.
- **Which end of the eye is the front is a guess**, said so in the code, in [[deviations|deviations.md]] and in [[Q023 photoreceptor columns|Q023]].

## Found

- The photoreceptor path carries nothing past the photoreceptors (finding 30).

## Places searched and changed

Searched for "881", "1,762", "256", "regular", "channel list 2", "[[Q023 photoreceptor columns|Q023]]", "photoreceptor", the old harness ids. Changed: [[plan|plan.md]] (stage 5, the table of senses, two dated remarks), [[deviations|deviations.md]] section [[deviations#4. Visual input at motion and loom cells|4]], [[graph file format|graph-file-format.md]] section [[graph file format#10. What is added in memory when a file is opened|10]], [[references|references.md]], [[Q023 photoreceptor columns|Q023]], [[bench|bench.md]], [[backlog|backlog.md]], `AGENTS.md`, the module documentation of `eye.rs`. Dated records ([[fidelity|fidelity.md]] sections [[fidelity#17. Phase 5: the fly in a world|17]] to [[fidelity#19. The experiment bench: first runs|19]], [[benchmarks|benchmarks.md]]) have a dated note.

## Still unverified

- Where each ommatidium looks, and which end is the front ([[Q023 photoreceptor columns|Q023]]).
- That motion vision needs R1 to R6: from memory.
- The licence of the source table ([[backlog|backlog.md]]).

## Stopped here

The user asked that work stop after this stage, while the app's design is done elsewhere.
