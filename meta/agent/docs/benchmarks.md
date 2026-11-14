# Benchmarks

A living record. Every figure names the hardware, the dataset, the condition and a hash of the result it timed, so a speed is tied to an output. Newest section at the bottom.

## Phase 1: building and opening graph files

Measured 2026-11-13 on an Apple M2 Max (12 cores, 96 GB) under macOS, with other work running (load average 6 to 9). Release build, one thread, source files already in the page cache. Three runs each; the range is given.

How to repeat: `cargo run --release -p drosophila-core --example build_graph -- ~/.drosophila <output directory>`.

| Dataset and policy | Neurons | Edges | Build | Open and verify | File size | File id (first 16 digits) |
|---|---|---|---|---|---|---|
| `malecns-v1.0`, `superclass-shiu-min1` | 166,700 | 25,582,938 | 3.7 to 4.5 s | 0.19 s | 205.8 MB | `65fcc7859e8023fd` |
| `flywire-v783`, `listed-published-min1` | 138,639 | 15,091,983 | 0.8 s | 0.08 s | 93.5 MB | `4c2b9711b6d57517` |
| `flywire-v630`, `listed-published-min1` | 127,400 | 14,687,178 | 0.7 s | 0.08 s | 90.8 MB | `6500a8433f365f1b` |

- **Build** reads and hashes the sources, builds the graph and tables, and writes the file. For MaleCNS that is 151.9 million rows of a 1.05 GB compressed table.
- **Open and verify** reads the file, checks every hash and every structural rule, and resolves every unit's selector. It is what `GraphFile.open` does on every load.
- Peak memory for the three builds in one process was 1.2 GB.
- Of the MaleCNS file, 154.2 MB is the graph (32-bit targets, 16-bit counts, row offsets), 1.3 MB the neuron identifiers, 49.7 MB the neuron table and 0.6 MB the unit table.

Not measured: a cold page cache, other platforms, a machine with less memory.
