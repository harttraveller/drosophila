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

## A GPU kernel, portable from the start

Asked about 2026-11-13. Not started, and not worth starting before phase 3 says how active the model is.

What the reference projects found (`plan-research/R1-kernel.md`, sections 2 to 4; their own figures):

- **A GPU pays a fixed cost per step.** The Metal kernel in `drosophila-brain-mlx` reaches 0.86 times real time on MaleCNS with almost no activity, because one dispatch takes 0.117 ms and a step is 0.1 ms. It gets under that only by running 32 steps per dispatch, which means input cannot change inside those 32 steps.
- **Batching many flies scales poorly** when delivery is a sparse gather: 1.3 times the throughput at 32 flies on an RTX 4090 (`fly-craftax`). `flyverse-core` reports 11.7 fly-seconds per second at 64 flies on a datacentre GPU, at a 0.5 ms step.
- **Exact results are possible** if contacts are summed as integers, as ours are: two projects get the same bits on CPU and GPU that way.

Against our CPU figures (`benchmarks.md`): 12 flies give 71 fly-seconds per second when activity is sparse and 2.5 when the brain is saturated. So a GPU could only help in the saturated case, where the work is dense, and would be slower in the sparse one.

If it is built:

- Write it against `wgpu` (WebGPU from Rust), which runs on Metal, Vulkan and DirectX 12, not against Metal or MLX. One kernel then covers macOS, Linux, Windows and the common GPU makers. CUDA-only and Metal-only kernels are what most of the reference projects ended up with.
- Keep it behind the `Brain` interface as a third kernel, checked against the dense CPU kernel by state hash where the arithmetic allows and by spikes per neuron otherwise.
- Decide first how input reaches a fly when several steps run per dispatch; that is the part that conflicts with a closed loop at 1 ms ticks.

The CPU kernel has no platform-specific code (standard library only), but it has only ever been run on macOS on Apple silicon. Linux and Windows on x86-64 are untested; the plan puts that in phase 7.

## Remove built graph files with the data

`drosophila data delete` removes the downloaded tables and leaves `~/.drosophila/graphs/` and `~/.drosophila/runs/`. Version 1 graph files are refused by the loader with a clear message, but nothing removes them.

## One path from `Fly` to the kernel, in Rust

After phase 4 there are two ways to connect senses and actions to neurons: the data harness run by the Rust rig (one call per tick, 21 microseconds), and `drosophila.fly.Fly` with Python encoders and decoders on `KernelBrain` (several calls, 0.4 to 0.8 ms). Decided 2026-11-14 (plan rule 17): everything is in the Rust crate and Python is bindings, so that a Rust user loses nothing. It is the first work of plan phase 5.

- A `Fly` in `drosophila-core`: a graph, a model, a rig, warm-up, calibration, checkpoints, and recording and replay.
- The Python `Fly` becomes bindings to it. Its built-in senses and actions are the literature harness; encoders and decoders written as Python functions are callbacks the Rust tick calls.
- Until then the two have drifted: the walking drive and the eight actions added on 2026-11-14 are in the Rust path only.
- `vocabulary.py` and `fly.py` are near-copies of the prototype, with its uses of `typing.Any`. Most of both goes away with this; what stays is reviewed then.

## What the kernel cannot express

Refused today by `KernelBrain` with a clear error, and by the presets for lack of a way to say them:

- a threshold per cell type (one reference project raises the Kenyon cells');
- separate gains for excitation and inhibition, and a gain per class of source neuron;
- anything that stops a loop of mutually exciting neurons: adaptation, synaptic depression (`fidelity.md`, section 7).

## A graph file for an edited graph

`drosophila.research.from_rustworkx` gives a kernel graph and a hash. It does not write a graph file, so an edited graph has no neuron table, no units and no manifest, and a harness cannot be resolved against it.

## Record and replay in the Rust runtime

`Fly.record` and `Fly.replay` work in Python. The rig has no recording of its own, which the simulation loop of phase 5 will need. Part of "One path" above.

## Harness: what the first look at the actions showed

From `findings.md`, 2026-11-14. Each is a flaw in the literature harness or its decoders, not in the brain.

- **The turn decoder rebounds.** After a long turn its baseline, which follows the raw left-right difference over 8 s, gives a turn the other way for 25 s (`findings.md`, entry 14). Let the baseline follow only a small difference, or limit how far it moves.
- **Leg contact is encoded as a steady rate.** Six legs on the ground give half a million spikes per second (entry 12). Encode the moment of touch, and load as a separate small signal.
- **The walking drive is a switch, not a dial.** A tenth of it gives a third of top speed, because a neuron held by a steady current cannot fire slowly (`fidelity.md`, section 16). A current with some randomness in it would allow low rates; the kernel has none.
- **Neurons under one current fire in step** (`deviations.md`, section 2). A spread in each neuron's current, drawn from the fly's seed, would remove that and give such results an error bar.
- **The halting entry reads the wrong neuron for a full stop.** `walk_halt` reads DNg60, the article's Bluebell, which mainly suppresses turning. The neurons that stop all walking are the Brake neurons (AN19A018, six per side), and the one that stops forward walking, Foxglove, is not identified in MaleCNS (Sapkal et al. 2024; `references.md`). Read the Brake neurons for `walk_halt`, find Foxglove, and re-run `uv run validate actions`.
- **The walking drive treats the two walking types alike.** In the fly DNg100 (BDN2) is the stronger and the one that matters in spontaneous walking (same article). Consider driving it alone or more strongly.
- **The decoder for turns in flight may have the wrong sign.** It adds DNa15 and DNb01 of a side; DNb01 is inhibitory (Ros et al. 2024; `findings.md`, entry 18). Read the article for which neurons make a left turn, then fix or split the decoder.
- **Take-off has a direction the harness discards.** Two take-off neurons promote opposite directions (Dombrovski et al. 2023). Read them separately.
- **No flight state.** In the fly the landing neurons answer vision only in flight (Ache et al. 2019). The harness lets them fire in a standing fly. `wing_state` is the channel a body would report it on; nothing is connected to it.
- **Channels with nothing connected**: flight power, pitch and roll, wing extension, sine song, sidestepping, the aggression channels, head and antenna movement, and grooming of abdomen and wings. Candidates for some are in the MaleCNS authors' table of descending neurons.
- **Actions read but never seen** in any stimulus tried: front leg rubbing, abdomen bending, ingestion.
- **`Fly` in Python lacks all of the above additions** until "One path" is done.


## Reward and punishment as a direct input

Asked for 2026-11-14. An interface in the Rust crate, bound in Python, for giving a fly positive or negative reinforcement directly, without going through taste or pain.

- **What it connects to.** The dopamine neurons of the mushroom body, which are in MaleCNS: 316 in the PAM cluster (reward) and 16 in PPL1 (punishment) (`findings.md`, entry 15). In the fly, activating dopamine neurons directly is enough to write a memory (Claridge-Chang et al. 2009; Aso and Rubin 2016); PAM neurons signal sugar reward (Liu et al. 2012) and PPL1 neurons punishment (Claridge-Chang et al. 2009). Full citations are in `references.md`.
- **Shape.** Two sensor channels, `reward` and `punishment`, added to the end of the channel list, and two sense entries in the literature harness, as the walking drive was done. A call such as `fly.reward(0.5)` is then a convenience over setting a channel. Being harness data, which neurons count as "reward" stays open to experiment and to the search.
- **Decided 2026-11-14: wait.** It is built with the first learning rule, in plan phase 9, where it is now listed.
- **It does nothing until something can learn.** No connection in the model changes, so today the input would only make those neurons fire: fast excitation under `shiu`, nothing downstream under `settled`. It needs the learning rule of plan phase 9 (dopamine weakening the connections from active Kenyon cells to output neurons, through the per-fly weight overlay).
- **One number is an abstraction.** The dopamine neurons are of 20 types that each teach their own compartment of the mushroom body, and the memories they write differ in how much training they need, how fast they fade and how easily they are overwritten (Aso and Rubin 2016). Timing matters too: the same neuron can write or weaken a memory depending on whether it fires before or after the odour. Keep the per-type level reachable under the two-channel surface.
- **Test when built:** pair one odour with reward and another with nothing; the response of the output neurons, and the fly's approach in the world, should change for the first odour only, and not on a shuffled graph.

## Leg contact: load against touch

From `findings.md`, entries 12 and 13. All six legs "touching" gave half a million spikes per second and raised the flight motor neurons' firing instead of ending it. The stimulus was every touch bristle of the legs at 150 Hz, which is nearer to a hand brushing the legs than to standing. The user's hypothesis: plain contact reads as something outside touching the fly, which it would try to escape; contact may end flight only together with a circuit that signals an intended landing.

The experiment:

- Drive separately the touch bristles (1,665 neurons by the leg nerves), the load sensors (campaniform sensilla; only 12 are labelled so, so check the 180 unspecified proprioceptive leg neurons) and the joint sensors (chordotonal organs, hair plates).
- Each at several strengths, with and without a loom half a second before.
- Read the flight power motor neurons, the jump motor neuron, the landing neurons and the walking neurons.
- Against a rewired graph and crossed sides.
- Then the same with the landing neurons (DNp07, DNp10) activated at the moment of contact, to see whether contact and a landing command together end the loop where neither does alone.

It is a natural first entry for the experiment library of plan phase 11, and it decides how the body of phase 5 should report standing.

The fly's answer is published, in a preprint: contact on the ends of the legs reliably stops flight, through inhibitory ascending neurons that gather the legs' touch signals (Kuo et al. 2026; `references.md`). So the experiment has an expected outcome, and a second part: find those ascending neurons in MaleCNS, check their predicted transmitter, and see whether silencing or re-signing them changes what contact does to the flight motor neurons.
