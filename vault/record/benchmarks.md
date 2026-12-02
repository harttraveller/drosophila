A living record. Every figure names the hardware, the dataset, the condition and a hash of the result it timed, so a speed is tied to an output. Newest section at the bottom.

## Phase 1: building and opening graph files

Measured 2026-11-13 on an Apple M2 Max (12 cores, 96 GB) under macOS, with other work running (load average 6 to 9). Release build, one thread, source files already in the page cache. Three runs each; the range is given.

How to repeat: `cargo run --release -p drosophila-core --example build_graph -- ~/.drosophila <output directory>`.

| Dataset and policy | Neurons | Edges | Build | Open and verify | File size | File id (first 16 digits) |
|---|---|---|---|---|---|---|
| `malecns-v1.0`, `superclass-shiu-min1` | 166,700 | 25,582,938 | 3.6 to 4.5 s | 0.21 s | 208.8 MB | `48585d6ad8dfca74` |
| `flywire-v783`, `listed-published-min1` | 138,639 | 15,091,983 | 0.8 s | 0.09 s | 96.0 MB | `8a5358d3d9048621` |
| `flywire-v630`, `listed-published-min1` | 127,400 | 14,687,178 | 0.7 s | 0.08 s | 93.1 MB | `622b6ed91e7c04b1` |

The sizes and ids are those of file format version 2, which replaced version 1 the same day (the second edge set and the `effect` column). Version 1 files were 2 to 3 MB smaller and had other ids; the times did not change measurably.

- **Build** reads and hashes the sources, builds the graph and tables, and writes the file. For MaleCNS that is 151.9 million rows of a 1.05 GB compressed table.
- **Open and verify** reads the file, checks every hash and every structural rule, and resolves every unit's selector. It is what `GraphFile.open` does on every load.
- Peak memory for the three builds in one process was 1.2 GB.
- Of the MaleCNS file, 154.2 MB is the graph (32-bit targets, 16-bit counts, row offsets), 1.3 MB the neuron identifiers, 49.7 MB the neuron table and 0.6 MB the unit table.

Not measured: a cold page cache, other platforms, a machine with less memory.

## Phase 2: the kernel

Measured 2026-11-13 on an Apple M2 Max (8 performance and 4 efficiency cores, 96 GB) under macOS, release build (rustc 1.93.1), 32-bit state, step 0.1 ms, seed 2026. Other work was running on the machine (load average 6 to 8), as in phase 1, so these figures are on the slow side, and the rows with 8 and 12 flies most of all.

How to repeat: `cargo run --release -p drosophila-core --example bench_kernel -- <graph file>`. It prints these tables.

Method: a fly is given its input, settles for 0.5 simulated seconds, and then 1 simulated second is timed three times from the same settled state. The best and worst of the three are given. The result hash is the fly's state hash at the end; the same condition and kernel must give the same hash on every run and every machine.

Conditions, each with random input at 150 events per second per driven neuron (the published model's default):

- `silent`: no input.
- `sugar`: the 34 labellar sugar neurons.
- `hubs`: the 100 neurons with the most outgoing edges.
- `visual`: all 6,098 photoreceptors.

### One fly on MaleCNS under the published signs

Graph `malecns-v1.0`, `superclass-shiu-min1`, file id `48585d6ad8dfca74`.

| Condition | Kernel | Spikes per simulated second | Edges delivered per simulated second | Neurons stepped per step | Wall seconds per simulated second (best, worst) | Times real time | Result hash |
|---|---|---|---|---|---|---|---|
| silent | dense | 0 | 0 | 166,700 | 1.325, 1.376 | 0.75 | `0e8e65a1369443c8` |
| silent | lazy | 0 | 0 | 0 | 0.000, 0.000 | over 10,000 | `924029502370a05e` |
| sugar | dense | 1,225,630 | 438,792,152 | 166,700 | 3.125, 3.144 | 0.32 | `b0c5a3bece0342f1` |
| sugar | lazy | 1,226,319 | 438,619,127 | 9,732 | 2.724, 2.743 | 0.37 | `211d418be175a412` |
| hubs | dense | 1,395,185 | 571,907,498 | 166,700 | 3.644, 3.660 | 0.27 | `40c4f081b469e8cb` |
| hubs | lazy | 1,399,703 | 573,538,151 | 12,131 | 3.538, 3.564 | 0.28 | `201dbebd7430c757` |
| visual | dense | 2,344,273 | 478,660,331 | 166,700 | 3.515, 3.542 | 0.28 | `0ea6e2046b930400` |
| visual | lazy | 2,345,094 | 478,754,146 | 13,440 | 3.360, 3.402 | 0.30 | `042867f8965ac91f` |

What this shows:

- **Under the published signs the network does not stay sparse on MaleCNS.** Input to 34 neurons becomes 1.2 million spikes per second across the brain (a mean of 7 per neuron) within about 200 ms. The "sparse" condition is therefore not sparse, and its cost is that of a heavy one. Whether that activity is right is a question for phase 3; the kernel reproduces Brian2 on a 900-neuron piece of this same graph spike for spike.
- **The cost is spike delivery, not neuron updates.** In the busy conditions the lazy kernel steps under 10% of the neurons and is only 3% to 13% faster than the dense one, because both deliver the same 440 to 570 million edges per second. That is about 6 ns per delivered edge, all told.
- **Targets.** At least 0.25 times real time under heavy visual drive: met (0.30). At least 1.0 under sparse drive: not met under these signs (0.37), and met many times over when the network stays sparse (next table).

### The same conditions where the network stays sparse

Lazy kernel, one fly. Two repeats.

| Graph | Condition | Spikes per simulated second | Edges delivered per simulated second | Neurons stepped per step | Wall seconds per simulated second | Times real time | Result hash |
|---|---|---|---|---|---|---|---|
| MaleCNS, `superclass-cautious-min1` (`9962e6459954e5b1`) | sugar | 52,832 | 13,717,510 | 628 | 0.089 | 11.2 | `e1774e42efc0c03c` |
| | hubs | 45,635 | 76,372,324 | 693 | 0.374 | 2.7 | `2b19d36b025dc6fa` |
| | visual | 900,568 | 11,060,767 | 90 | 0.134 | 7.5 | `e8ba44101d2f55fe` |
| MaleCNS, `superclass-cautious-min5-noself` (`7b2987d3e48e7b82`) | sugar | 64,013 | 5,205,019 | 749 | 0.053 | 18.8 | `2bf349446506e5b2` |
| | hubs | 341,011 | 60,392,238 | 4,458 | 0.506 | 2.0 | `381c124457f9ad66` |
| | visual | 900,568 | 5,109,661 | 90 | 0.104 | 9.7 | `5205d453f2321dc1` |
| FlyWire v783, as published (`8a5358d3d9048621`) | hubs | 50,957 | 72,057,522 | 809 | 0.382 | 2.6 | `ffffbf301d2c6076` |

- The `cautious` policy differs from the published one in 11,609 neurons: [[histamine]] inhibits, and [[dopamine]], [[serotonin]], [[octopamine]] and unpredicted neurons do not act as fast excitation. With it the sugar condition gives 53 thousand spikes per second instead of 1.2 million.
- Under `cautious` the visual condition is the 6,098 photoreceptors firing and nothing else, since [[histamine]] then inhibits their targets.
- The dense kernel takes 1.3 to 1.6 s per simulated second on all of these: its cost is the 1.67 billion neuron updates, whatever the activity.
- FlyWire has no annotations in the published files, so only `hubs` can be run on it.

### Many flies

Lazy kernel, one thread per fly, each fly with its own seed. Fly-seconds per wall second is the number to plan a search by.

| Graph | Condition | Flies | Wall seconds per simulated second | Fly-seconds per wall second | Against one fly |
|---|---|---|---|---|---|
| MaleCNS, published signs | sugar | 1 | 2.706 | 0.37 | 1.00 |
| | | 2 | 2.776 | 0.72 | 1.95 |
| | | 4 | 2.630 | 1.52 | 4.12 |
| | | 8 | 3.587 | 2.23 | 6.03 |
| | | 12 | 4.784 | 2.51 | 6.79 |
| | visual | 1 | 3.180 | 0.31 | 1.00 |
| | | 2 | 3.071 | 0.65 | 2.07 |
| | | 4 | 3.197 | 1.25 | 3.98 |
| | | 8 | 4.202 | 1.90 | 6.05 |
| | | 12 | 5.043 | 2.38 | 7.57 |
| MaleCNS, `cautious` | sugar | 1 | 0.092 | 10.9 | 1.00 |
| | | 12 | 0.169 | 71.1 | 6.54 |
| | visual | 1 | 0.144 | 6.95 | 1.00 |
| | | 12 | 0.237 | 50.7 | 7.29 |

Scaling is linear to 4 flies and reaches 6 to 7.6 times at 12. Three things hold it back and were not separated: four of the 12 cores are efficiency cores, the machine was busy with other work, and every fly reads the same 147 MiB graph.

### Memory

| What | MiB |
|---|---|
| The graph, shared by every fly | 147.0 |
| One fly, either kernel, after a busy run | 4.6 |

A fly holds 24 bytes per neuron (voltage, synaptic variable, the step it is frozen until, the step its state was stored at, the contacts arriving, flags), a 4-byte slot per neuron for the list of neurons reached at a step, and its lists of spikes in transit. The plan expected 2 to 3 MB; the extra buys one trip to memory per neuron visited instead of six.

### What was tried

- **One record per neuron instead of one array per field**: the lazy kernel went from 5.4 to 3.1 s per simulated second on `sugar`. Before it, 60% of the time went to the neurons reached by spikes, at 13 ns each across six arrays.
- **A branch-free accumulation loop and counters kept in registers**: 3.1 to 2.7 s.
- Not tried yet, in the backlog: edges packed into one 32-bit word, delivery split across threads, a persistent thread pool for many short calls.

### Not measured

Other machines and operating systems; a run longer than 1.5 simulated seconds; more flies than cores; the 64-bit kernel's speed; the cost of the Python boundary (phase 4).

## Phase 4: the Python boundary, and the graph export

Measured 2026-11-13 on the same machine, under the same load.

**One tick across the boundary.** A tick is 20 ms of fly time (200 steps). Model `settled`, one fly.

| Path | What crosses the boundary per tick | Cost outside the kernel per tick | Share of a real-time tick |
|---|---|---|---|
| `rs.Rig.tick` (the data harness) | One call: 255 sensor values in, 89 actuator values out; the interpreter lock is released | 21 microseconds | 0.1% |
| `Fly.step` on `KernelBrain` (Python encoders and decoders) | Several calls: changed inputs, the advance, one read of every neuron's spike count | 0.41 to 0.76 ms | 2% to 4% |

- The plan's target was under 5% of the tick with one call per tick. The rig meets both. The `Fly` path meets the 5% and not the one call.
- When the brain is quiet the kernel needs about a microsecond per tick, so on the `Fly` path nearly all the time is Python: 49 times real time with nothing happening, 13 with a second of sugar. Under `shiu` the kernel dominates and the loop runs at 0.4 times real time.
- How to repeat: `uv run validate rover` prints the `Fly` path's figures.
- **After the `Fly` path was moved onto the Rust fly, 2026-11-14** (plan phase 5, stage 1): 0.38 ms per tick with the brain quiet, 0.45 ms while walking under the drive, 0.59 ms under `shiu`. The built-in senses and actions now cross the boundary in the one call of the tick. What remains outside it is Python's own bookkeeping and one read of every neuron's spike count per tick, which the body map (an action decoded in Python) asks for. The machine was under other load for part of this run, so these are upper figures.

**The graph as a `rustworkx` graph** (`drosophila.research.to_rustworkx`), MaleCNS under the published signs:

| Edges kept | Edges | Export | Peak memory of the process |
|---|---|---|---|
| 5 contacts or more | 6,242,118 | 2.0 s | 1.1 GiB |
| All | 25,582,938 | 16.0 s | 1.9 GiB |

Turning the 6.2 million edge graph back into a kernel graph takes 1.7 s. The process held 0.4 GiB before the export.

## Phase 5: the body, the world and several flies

2026-11-14. `cargo run --release -p drosophila-core --example scenarios -- <graph> <harness> --weight 0.2 --bench <scenario files>`. MaleCNS, `settled`, the literature harness, ticks of 20 ms, on the `turn` and `follow` scenarios (a striped drum round one fly).

| | Wall seconds per fly-second |
|---|---|
| Body, world and both eyes, with no brain | 0.0036 to 0.0037 |
| With the brain | 0.40 to 0.44 |

- **The body and the world cost under 1% of the brain's time** (0.8% to 0.9%; the plan's target was under 5%). That is 73 microseconds a tick, most of it the 1,762 rays of the two eyes.
- **The brain is slower in a world than alone**: 2.2 to 2.5 fly-seconds per second, because a fly that sees and walks has more of its brain active.

| Flies in one world | Fly-seconds per wall second |
|---|---|
| 1 | 2.2 to 2.5 |
| 12 | 5.9 to 7.1 |
| 100 | 6.3 to 7.2 |

- **Several flies in one world scale poorly**: 12 flies give under three times one fly's throughput. Each tick starts a thread per fly ([[backlog]], "Kernel speed", the persistent pool), and the flies see each other, which adds activity. Runs of one fly each on separate threads do better: the five scenarios of [[fidelity]], section [[fidelity#17. Phase 5: the fly in a world|17]], 420 runs and 4,704 fly-seconds, took 5.5 minutes.

## Phase 11: the experiment bench

2026-11-14. `flybench`, MaleCNS, on this machine's cores.

| | Wall time |
|---|---|
| The `settled` graph made from the published graph in memory (25.6 million edges read, 24.6 million kept) | 0.5 s, with opening both files |
| Ten arms, twelve seeds each, one simulated second of the bare brain | 6.5 s |
| Five arms, twelve seeds each, 1.5 simulated seconds of the bare brain, little activity | 1.6 s |
| Three arms, six seeds each, six simulated seconds in a world | 26 s |

The bare brain is fast because little of it is active. A world run is slow because the brain in a world fires sixty times as many spikes ([[findings]], entry [[findings#28. In a world the brain is sixty times busier|28]]).

**After phase 5, stage 5** (2026-11-14): the eyes have the animal's ommatidia (1,772 rays) and the sensor values number 3,064. Same command.

| | Wall seconds per fly-second |
|---|---|
| Body, world and both eyes, with no brain | 0.0042 to 0.0049 |
| With the brain, a tethered fly and a drum (`turn`, `follow`) | 0.39 to 0.43 |
| With the brain, a fly walking free (`feed`, `escape`, `floor-sugar`) | 1.26 to 1.38 |
| With the brain, a tethered fly and a drop (`drink`) | 0.032 |

- The body and the world are 0.3% to 1.3% of the brain's cost wherever the brain is busy, and 16% in `drink`, where it is nearly silent.
- **A fly walking free runs at 0.75 of real time.** Its own movement drives its motion cells, and the whole network fires over 700 thousand spikes a second ([[findings]], entry [[findings#28. In a world the brain is sixty times busier|28]]). The earlier table was taken on the two scenarios with a tethered fly only.

| Flies in one world | `drink` | `turn` | `feed` |
|---|---|---|---|
| 1 | 27 | 2.3 | 0.77 |
| 12 | 83 | 7.7 | 4.1 |
| 100 | 35 | 7.7 | 3.8 |

Fly-seconds per wall second.

## The physics for an articulated body (2026-11-14)

Three engines on one 24-degree-of-freedom test fly, one thread, Apple M2 Max. The whole measurement and what it means are in [[body physics]].

| Engine | Microseconds a step, one fly | Longest step that works | Milliseconds for a 20 ms tick |
|---|---|---|---|
| Our own, plain Rust | 3.9 to 4.0 | 0.2 ms | 0.39 |
| MuJoCo 4.0.1 | 15.8 to 17.6 | 1 ms | 0.35 |
| Rapier 0.36.1, single precision | 219 to 227 (67 with one iteration) | 0.5 ms | 9.0 (2.7) |
| Rapier 0.36.1, double precision | 232 to 239 (71 with one iteration) | 0.5 ms | 9.5 (2.8) |

The flybody model in MuJoCo (108 degrees of freedom): 77 to 98 microseconds a step at 0.1 ms, 15 to 20 ms for a tick.

## The physics engine in the core (2026-11-15)

`cargo run --release -p drosophila-core --example bench_body`. One thread, Apple M2 Max, the test fly walking.

| Body | Joints | Microseconds a step | 20 ms at 0.2 ms, ms | 20 ms at 0.1 ms, ms |
|---|---|---|---|---|
| test fly | 18 | 4.36 | 0.44 | 0.87 |
| test fly with tarsi | 42 | 9.93 | 0.99 | 1.99 |

A little more a step than the spike it came from (3.9), since the ground and the joints' stops are now taken at the end of the step. Beside the 29 ms a brain takes for the same 20 ms, the body is 2 to 7%.

**The fly's jointed body** (`JointedBody`: 48 joints, 28 pads, 200 steps of 0.1 ms to a 20 ms tick, standing with its muscles a little driven): 11.0 microseconds a step, **2.2 ms for a 20 ms tick**, 8% of what the brain takes.

**The same with the flybody model's eleven hinges to a leg** (2026-11-15; 66 joints, 28 pads, same command): 15.5 microseconds a step, **3.1 ms for a 20 ms tick**, about a tenth of what the brain takes. The test fly's rows are as they were (4.3 and 9.9 microseconds a step).

## Graded neurons in the kernel (2026-11-24)

`cargo run --release -p drosophila-core --example bench_kernel -- ~/.drosophila/graphs/malecns-v1.0.superclass-shiu-min1.graph`, run on the commit before the kernel had graded neurons and on the one that added them ([[graded neurons]]). Apple M2 Max, other work running on the machine. No neuron is graded in the benchmark.

| Condition | Kernel | Spikes per simulated second | Wall seconds per simulated second, before | After | Result hash, both |
|---|---|---|---|---|---|
| silent | dense | 0 | 1.52 | 1.88 | `67aac2566bc30e7b` |
| silent | lazy | 0 | 0.000 | 0.000 | `c999de8312e29f97` |
| sugar | dense | 1,225,630 | 3.39 | 3.44 | `5dec5a05592de115` |
| sugar | lazy | 1,226,319 | 2.78 | 2.71 | `69f198eaf6db8f4d` |
| hubs | dense | 1,395,185 | 3.97 | 3.86 | `df947ca2e9eacb44` |
| hubs | lazy | 1,399,703 | 3.68 | 3.52 | `ef8fca6ff48dd12a` |
| visual | dense | 2,344,273 | 4.05 | 3.69 | `8f94d8b16dc2dc53` |
| visual | lazy | 2,345,094 | 3.45 | 3.26 | `16dc3ac97b5dce3a` |

- **Every result hash is the same before and after**, with the same spikes and the same edges delivered: a fly with no graded neuron runs as it did.
- **The lazy kernel, which is what runs, is no slower.** The dense kernel with nothing happening took 1.52 s before and 1.88 s after; the two were run at different moments on a machine doing other work, the busy conditions go the other way, and it was not repeated, so whether that is the change or the machine is not known.
- **The hashes are not the ones in the table of phase 2 above** (2026-11-13), on either commit. The spike counts and the edges delivered are the same as there. The state a hash is taken of has changed since that table was made; which change it was has not been looked up.
- **With graded neurons**: the first experiment on the whole network, fourteen arms of two runs of one simulated second, ten of the arms with 95,501 graded neurons, took 140 s on twelve cores ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]). A timing of one fly with graded neurons, by condition, has not been made.

## Senders in the kernel (2026-11-24)

The same command on the commit that gave the kernel senders, graded cells that are not neurons of the graph ([[outer photoreceptors]]). No fly in the benchmark has one.

- **Every result hash is the one in the table above**, for all eight rows, with the same spikes and edges delivered: a fly with no sender runs as it did.
- **Times** (wall seconds per simulated second, best of the runs; the machine was doing other work, and the dense rows are slower than above by more than this change could explain): silent 2.31 dense and 0.000 lazy; sugar 4.07 and 3.15; hubs 4.60 and 4.19; visual 4.46 and 4.00. Not repeated on a quiet machine.
- **With the stand-in**: seven arms of two runs of one simulated second, every cell of the optic lobes graded, four of the arms with the stand-in's senders, took 79 s on twelve cores ([[fidelity]], section [[fidelity#33. The columns of the lamina, and the stand-in for their missing photoreceptors|33]]). One fly with senders against one without has not been timed ([[backlog]]).

## Adaptive graded release and field pools in the kernel (2026-11-30)

The same `bench_kernel` command after adding opt-in adaptive graded release (`release_adapt`) and extracellular field pools ([[adaptive graded release]]). No fly in the benchmark uses graded neurons, senders, adaptation or field pools.

- **Every result hash is bit-identical to the tables above**, for all eight rows (`67aac2566bc30e7b`, `c999de8312e29f97`, `5dec5a05592de115`, `69f198eaf6db8f4d`, `df947ca2e9eacb44`, `ef8fca6ff48dd12a`, `8f94d8b16dc2dc53`, `16dc3ac97b5dce3a`), with identical spike counts and edges delivered.
- **Times** (wall seconds per simulated second, best of 3): silent 2.284 dense and 0.000 lazy; sugar 3.749 dense and 2.905 lazy; hubs 4.174 dense and 3.981 lazy; visual 4.052 dense and 3.638 lazy. Lazy is slightly faster than on 2026-11-24.
- **With adaptive graded release and cartridge field pools**: seventeen arms × 2 seeds × 1.5 s (16 arms with 95,501 graded optic-lobe neurons and 1,531 stand-in senders) took 391.6 s on twelve cores ([[fidelity]], section [[fidelity#34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)|34]]). Adaptive runs cost more than fixed-release runs because cells remain inside their release range and active across the optic lobe instead of hitting the −20 mV floor and sleeping.

## Half-wave rectified graded release in the kernel (2026-11-30)

The same `bench_kernel` command after replacing `Graded::is: Vec<bool>` with `Graded::kind: Vec<GradedKind>` (`Spiking`/`Tonic`/`Rectified`, same 1 byte per neuron; [[rectified graded release]]). No fly in the benchmark uses graded neurons.

- **Every result hash is bit-identical to the tables above**, for all eight rows (`67aac2566bc30e7b`, `c999de8312e29f97`, `5dec5a05592de115`, `69f198eaf6db8f4d`, `df947ca2e9eacb44`, `ef8fca6ff48dd12a`, `8f94d8b16dc2dc53`, `16dc3ac97b5dce3a`), with identical spike counts and edges delivered.
- **Times** (wall seconds per simulated second, best of 3): silent 1.913 dense and 0.000 lazy; sugar 3.408 dense and 2.994 lazy; hubs 3.944 dense and 3.949 lazy; visual 3.750 dense and 3.671 lazy.
- **With rectified optic lobes**: sixteen arms × 2 seeds × 1.5 s (15 arms with 95,501 graded optic-lobe neurons and 1,531 stand-in senders) took 477.3 s on twelve cores ([[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]).

## Per-neuron membrane kinetics and conductance-based shunting (2026-12-01)

The same `bench_kernel` command after adding opt-in per-neuron `tau_membrane` (`MembraneKinetics<R>`) and conductance-based shunting (`Conductance<R>`, portable IEEE exponential Euler; [[shunting and cell kinetics]]). No fly in the benchmark uses custom `tau_membrane` or conductance synapses.

- **Every result hash is bit-identical to the tables above**, for all eight rows (`67aac2566bc30e7b`, `c999de8312e29f97`, `5dec5a05592de115`, `69f198eaf6db8f4d`, `df947ca2e9eacb44`, `ef8fca6ff48dd12a`, `8f94d8b16dc2dc53`, `16dc3ac97b5dce3a`), with identical spike counts and edges delivered.
- **Times** (wall seconds per simulated second, best of 3; measured after hoisting the `kinetics.is_none() && conductance.is_none()` fast path in `dense.rs`): silent 1.953 dense and 0.000 lazy; sugar 3.458 dense and 3.436 lazy; hubs 3.975 dense and 4.656 lazy; visual 3.932 dense and 4.334 lazy. (The same fast-path hoist was then added to `lazy.rs` as well, and `Conductance::step_neuron` switched from double-double `exact::exp` to a 12-term portable IEEE `exp_neg` polynomial.)
- **With `T4`/`T5` conductance shunting and slow flanking `tau_m`**: 3 arms × 1 seed × 2.0 s took 96–105 s (`feed`/`escape` check; [[fidelity]], section [[fidelity#37. Per-neuron membrane kinetics and conductance-based shunting on MaleCNS|37]]).

## Per-neuron release adaptation and graded stepping optimisation (2026-12-01)

The same `bench_kernel` command after adding opt-in per-neuron `release_adapt` (`PerNeuronAdapt<R>`), caching `Release::ceiling` and exact power-of-two reciprocal multiply (`0.25 -> * 4.0`) with branchless `fcsel`/`fmaxnm`/`fminnm`, adding L1-resident bitsets on `Overlay` and `Conductance`, hoisting loop-invariant scalars in `dense.rs` and `lazy.rs`, and selecting `Kernel::Dense` in `Bench::fly` for variants with graded neurons ([[shunting and cell kinetics]], section [[shunting and cell kinetics#9. Per-neuron release adaptation and graded stepping speed|9]]).

- **Every baseline result hash is bit-identical to the tables above**, for all eight rows (`67aac2566bc30e7b`, `c999de8312e29f97`, `5dec5a05592de115`, `69f198eaf6db8f4d`, `df947ca2e9eacb44`, `ef8fca6ff48dd12a`, `8f94d8b16dc2dc53`, `16dc3ac97b5dce3a`), with identical spike counts and edges delivered.
- **Baseline times** (`--seconds 1.0 --settle 0.5 --repeats 1`): silent 2.015 dense and 0.000 lazy; sugar 3.730 dense and 3.282 lazy; hubs 4.262 dense and 4.331 lazy; visual 4.082 dense and 3.963 lazy.
- **Graded vision (`bench_kernel --vision`, 0.2 s, 3.45 billion graded edges delivered/s, 98,404 neurons awake/step under Lazy):** Dense runs in **24.973 s/sim-s** (`c2c13545532838e4`) vs Lazy **46.448 s/sim-s** (`a698255539ee549c`) — Dense is **1.86× faster** with identical spike counts (`200,325/s`).
- **`vision` preset in `flybench` (`turn.json`, 1.0 s, seed 0):** dropped from **58.1 s** (Lazy, before optimisation) to **42.1 s** (Lazy, after release/overlay/hoist optimisations) to **22.1 s** (Dense, after `Bench::fly` selects Dense for graded variants) — **2.63× faster** end-to-end.

## Per-neuron leak reversal potential (`v_leak`, 2026-12-01)

The same `bench_kernel` command after adding opt-in per-neuron leak reversal potential offsets (`Fly::set_v_leak`, [[shunting and cell kinetics]], section [[shunting and cell kinetics#10. Per-neuron leak reversal potential|10]]). No fly in the benchmark sets `v_leak`.

- **Every baseline result hash is bit-identical to the tables above**, for all eight rows (`67aac2566bc30e7b`, `c999de8312e29f97`, `5dec5a05592de115`, `69f198eaf6db8f4d`, `df947ca2e9eacb44`, `ef8fca6ff48dd12a`, `8f94d8b16dc2dc53`, `16dc3ac97b5dce3a`), with identical spike counts, edges delivered, and memory (`4.63 MiB` dense, `4.66 MiB` lazy).
- **Times** (wall seconds per simulated second, best of 3): silent `2.132` dense and `0.000` lazy; sugar `3.737` dense and `3.170` lazy; hubs `4.350` dense and `4.278` lazy; visual `4.214` dense and `3.985` lazy.
- **With `v_leak` + whole-optic-lobe shunting:** `lamina-leak-potential.json` (10 arms × 1 seed × 2.0 s) took `135.4 s` on twelve cores ([[fidelity]], section [[fidelity#39. Per-neuron leak potential (Borst 2025) and wide-field optic-lobe fan-in on MaleCNS|39]]).
