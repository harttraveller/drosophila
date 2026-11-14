# Backlog

Features worth doing that nobody has started. Newest at the bottom.

## Resume interrupted downloads

`web.download` deletes the `.part` file on any failure, including Ctrl-C, so the 1 GB connectome weights file restarts from zero after a dropped connection.

- Keep the `.part` file on failure and, on the next attempt, request the rest with `Range: bytes=<size of .part>-`, appending to it.
- Only append if the server answers 206; on a 200, start the file again.
- Google's bucket honours range requests (checked 2026-11-12). `raw.githubusercontent.com` was not checked.
- `Dataset.download` in `drosophila/data.py` already verifies size and SHA-256 afterwards, which catches a bad splice.

## Kernel speed

From the phase 2 benchmarks (`benchmarks.md`). Under the published signs on MaleCNS the lazy kernel runs at 0.28 to 0.37 times real time, and the time goes to delivering 440 to 570 million edges per simulated second at about 6 ns each.

- **Pack an edge into one 32-bit word** (18 bits of target, 14 of signed count) in memory. Halves the two streams read per spike. Needs a fallback for a graph with more than 262,144 neurons or a count above 8,191; MaleCNS fits (166,700 and 2,591).
- **Deliver on several threads**. Contacts are summed as integers, so the result cannot depend on the split. Only worth it for one fly; a population already uses every core.
- **A persistent thread pool** in `advance_all`. It starts a thread per fly on every call, about 50 microseconds each, which matters once a caller advances a tick of 1 ms at a time.
- **Keep the awake list in neuron order**, so stepping awake neurons walks memory forwards.
- **A vectorised dense step** as a third kernel. With a neuron's fields in separate arrays the update of all 166,700 neurons should take about 0.5 s per simulated second, which would beat the lazy kernel whenever most of the brain is active. It would not be the readable reference.

## Remove built graph files with the data

`drosophila data delete` removes the downloaded tables and leaves `~/.drosophila/graphs/` and `~/.drosophila/runs/`. Version 1 graph files are refused by the loader with a clear message, but nothing removes them.

