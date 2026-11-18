Date: 2026-11-13

## Request

"Can you do that and then move on and complete everything else in phase 2?" Where "that" was the file half of rule 16: keep the connections of modulatory neurons in the graph file as a second edge set, specification first, then builder, then the verifier from the specification alone.

Directive checked: [[python development|meta/agent/directives/python-development.md]], applied to all Python written here.

## Part 1: graph file version 2

- **Specification** ([[graph file format|graph-file-format.md]]) rewritten for version 2, with a section listing every change from version 1.
  - Header: the number of modulatory edges `M` at offset 40.
  - Three sections after `counts`: `mod_row_ptr`, `mod_targets`, `mod_counts` (unsigned). Always present; empty when no neuron is modulatory.
  - A policy gives each transmitter, and each `by_type` entry, one of four effects: `1`, `-1`, `"modulatory"` or `0`.
  - The neuron table has an `effect` column. The edge account has `modulatory` and balances with it. Sign groups carry `effect`.
  - One more check on load: each neuron's effect agrees with its sign and with the edges it has in each set.
- **Builder and loader** (`crates/drosophila-core/src/data/`): `Effect` replaces the `i8` sign in policies; the last edge rule routes modulatory edges to the second set; `GraphFile::modulatory()`; format version 2. `cautious` now marks [[dopamine]], [[serotonin]] and [[octopamine]] as modulatory.
- **Verifier** (`tools/verify/`): updated by a separate agent given the specification and told not to read the builder. 26 checks. It passes on nine graphs built from the real data, four of them with modulatory edges (up to 5,279,820 in a policy that makes [[glutamate]] modulatory). 186 tests.
- **What the verifier round found**: nine points where the specification was loose. None was a wrong file. Fixed in the specification: field order inside nested manifest objects is part of the format; check 9 reworded; `effect` is not summarised in the unit table; two leftover uses of "sign". One was a real gap: a fast count of -32,768 passed every loader check. The loader now refuses it and the specification says so.
- **Cross-test** (`tools/verify/tests/test_against_builder.py`, mine): builder and verifier's test writer produce byte-identical modulatory arrays on synthetic sources.
- All three default graphs were rebuilt in `~/.drosophila/graphs/`. Their ids changed.

## Part 2: the kernel

All in `crates/drosophila-core/src/kernel/`, standard library only.

| File | What |
|---|---|
| `model.rs` | The constants, and the coefficients and decay tables derived from them |
| `dense.rs` | The reference step: five parts, every neuron every step |
| `lazy.rs` | The same step, skipping neurons that cannot reach threshold |
| `fly.rs` | One fly: state, input, per-fly changes, checkpoint, state hash |
| `population.rs` | Many flies on one network, one thread each |
| `brain.rs` | The small interface the harness will use (rule 14) |
| `input.rs`, `readout.rs`, `overlay.rs` | External input, spike counters and log, per-fly weight changes |
| `rng.rs`, `exact.rs`, `real.rs`, `hash.rs`, `wire.rs` | Counter-based random numbers, a platform-independent `exp`, the `f32`/`f64` trait, the state hash, checkpoint bytes |

Outside the kernel:

- `python/drosophila/oracle.py`: the model in NumPy, 64-bit.
- `tools/golden/`: runs the cases in Brian2 2.11 and writes `crates/drosophila-core/tests/golden/*.json` (11 files, 1.3 MB). Brian2 is a dependency of this tool and of the development environment only.
- `python/src/brain.rs`, `rs.pyi`: bindings for `Graph` and `Population`.
- `python/drosophila/trial.py`, `trial_view.py`, `cli.py`: `drosophila test <seconds>`.
- `crates/drosophila-core/examples/bench_kernel.rs`: the benchmark.

## Results

- **Against Brian2**: the oracle, the dense 64-bit kernel and the lazy 64-bit kernel give Brian2's spikes at Brian2's steps on all eleven golden files, and voltages within 1e-9 mV. Both 32-bit kernels give the same number of spikes per neuron; one spike of 3,368 on the 900-neuron piece of MaleCNS lands one step away.
- **Dense 64-bit against the oracle**: bit-identical state on the golden files and on 60 random networks.
- **Determinism**: same state hash at 1, 2 and 12 threads, with any companions, any split into calls, and after checkpoint, perturb, restore, replay. Debug and release builds give the same pinned hash.
- **Speed** ([[benchmarks|benchmarks.md]]): on MaleCNS under the published signs, 0.37, 0.28 and 0.30 times real time for the sugar, hub and visual conditions. Under `cautious`, 11.2, 2.7 and 7.5. Twelve flies: 2.5 fly-seconds per wall second under the published signs, 71 under `cautious`.
- **Memory**: 4.6 MiB per fly; the graph is 147 MiB, shared.
- `uv run check` passes all eight steps: 117 Rust tests and 292 Python tests.

## What the work found

- **The published signs run away on MaleCNS.** 34 sugar neurons at 150 events per second become 1.2 million spikes per second across the brain within 200 ms. Under `cautious`: 53 thousand. Recorded in the plan as a starting point for phase 3. Not investigated further here.
- **The plan's sparse-drive speed target (1.0 times real time) is missed under the published signs** for that reason, and met many times over when activity stays sparse.
- **A first design cost 2 times too much.** With each neuron's fields in separate arrays, 60% of the lazy kernel's time went to the neurons reached by spikes. One record per neuron brought `sugar` from 5.4 to 3.1 s per simulated second; a branch-free accumulation loop to 2.7.
- Everything the plan took from other projects about step order held on our own Brian2 runs. Nothing needed changing after the first comparison.

## Choices made that the plan left open

- State is held as voltage above rest, not voltage. At threshold a 32-bit value is then 8 times finer (7 mV instead of -45 mV), and finer still near rest.
- The kernel is generic over `f32` and `f64`. Phase 3 asks whether the two agree; this answers it with the same code.
- A neuron's refractory exemption is set apart from its input rate (`set_exempt`). `drive` does both, as the published model does.
- A gain scales synaptic input only. External input events are not scaled.
- The spike log's limit is checked at step boundaries, so a step is never logged in part and the log can run over by one step's spikes.
- A checkpoint covers state, seed, step, input and per-fly changes, not the readout. The state hash is a hash of the checkpoint.
- The dense kernel shares the lazy kernel's record-per-neuron layout, which keeps it simple and makes it slower than it could be.
- `drosophila test` writes a NumPy `.npz` to `~/.drosophila/runs/` by default.

## Not done

- Benchmarks on an idle machine. The load average was 6 to 8 throughout.
- Anything on Linux or Windows, including the pinned state hash.
- A property-testing library: the "property test" is 60 seeded random networks.
- The speed ideas in [[backlog|backlog.md]] (packed edges, threaded delivery, a thread pool, a vectorised dense step).
- `drosophila data delete` still leaves graph and run files.

## Also changed

- `AGENTS.md`: two lines under Checks, for `generate-golden --check` and `bench_kernel`.
- [[sign policy explained|sign-policy-explained.md]]: updated for the fourth effect and the built gain.
- [[plan|plan.md]]: phase 2 marked done with what was built and the findings; the summary's speed paragraph replaced with the measured figures.
- [[backlog|backlog.md]]: kernel speed, and removing built files with the data.
