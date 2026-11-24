Features worth doing that nobody has started. Newest at the bottom. Work whose answer is not known yet is not here: it is an open question, a ticket in `vault/question/`.

## Resume interrupted downloads

`web.download` deletes the `.part` file on any failure, including Ctrl-C, so the 1 GB connectome weights file restarts from zero after a dropped connection.

- Keep the `.part` file on failure and, on the next attempt, request the rest with `Range: bytes=<size of .part>-`, appending to it.
- Only append if the server answers 206; on a 200, start the file again.
- Google's bucket honours range requests (checked 2026-11-12). `raw.githubusercontent.com` was not checked.
- `Dataset.download` in `drosophila/data.py` already verifies size and SHA-256 afterwards, which catches a bad splice.

## Kernel speed

From the phase 2 benchmarks ([[benchmarks]]). Under the published signs on MaleCNS the lazy kernel runs at 0.28 to 0.37 times real time, and the time goes to delivering 440 to 570 million edges per simulated second at about 6 ns each.

- **Pack an edge into one 32-bit word** (18 bits of target, 14 of signed count) in memory. Halves the two streams read per spike. Needs a fallback for a graph with more than 262,144 neurons or a count above 8,191; MaleCNS fits (166,700 and 2,591).
- **Deliver on several threads**. Contacts are summed as integers, so the result cannot depend on the split. Only worth it for one fly; a population already uses every core.
- **A persistent thread pool** in `advance_all`. It starts a thread per fly on every call, about 50 microseconds each, which matters once a caller advances a tick of 1 ms at a time.
- **Keep the awake list in neuron order**, so stepping awake neurons walks memory forwards.
- **A vectorised dense step** as a third kernel. With a neuron's fields in separate arrays the update of all 166,700 neurons should take about 0.5 s per simulated second, which would beat the lazy kernel whenever most of the brain is active. It would not be the readable reference.

## A GPU kernel, portable from the start

Asked about 2026-11-13. Not started, and not worth starting before phase 3 says how active the model is.

What the reference projects found ([[R1 kernel]], sections [[R1 kernel#2. Step algorithm|2]] to [[R1 kernel#4. Determinism|4]]; their own figures):

- **A GPU pays a fixed cost per step.** The Metal kernel in `drosophila-brain-mlx` reaches 0.86 times real time on MaleCNS with almost no activity, because one dispatch takes 0.117 ms and a step is 0.1 ms. It gets under that only by running 32 steps per dispatch, which means input cannot change inside those 32 steps.
- **Batching many flies scales poorly** when delivery is a sparse gather: 1.3 times the throughput at 32 flies on an RTX 4090 (`fly-craftax`). `flyverse-core` reports 11.7 fly-seconds per second at 64 flies on a datacentre GPU, at a 0.5 ms step.
- **Exact results are possible** if contacts are summed as integers, as ours are: two projects get the same bits on CPU and GPU that way.

Against our CPU figures ([[benchmarks]]): 12 flies give 71 fly-seconds per second when activity is sparse and 2.5 when the brain is saturated. So a GPU could only help in the saturated case, where the work is dense, and would be slower in the sparse one.

If it is built:

- Write it against `wgpu` (WebGPU from Rust), which runs on Metal, Vulkan and DirectX 12, not against Metal or MLX. One kernel then covers macOS, Linux, Windows and the common GPU makers. CUDA-only and Metal-only kernels are what most of the reference projects ended up with.
- Keep it behind the `Brain` interface as a third kernel, checked against the dense CPU kernel by state hash where the arithmetic allows and by spikes per neuron otherwise.
- Decide first how input reaches a fly when several steps run per dispatch; that is the part that conflicts with a closed loop at 1 ms ticks.

The CPU kernel has no platform-specific code (standard library only), but it has only ever been run on macOS on Apple silicon. Linux and Windows on x86-64 are untested; the plan puts that in phase 7.

## Remove built graph files with the data

`drosophila data delete` removes the downloaded tables and leaves `~/.drosophila/graphs/` and `~/.drosophila/runs/`. Version 1 graph files are refused by the loader with a clear message, but nothing removes them.

## What is left of the Python path

Since 2026-11-14 `drosophila.fly.Fly` runs on the Rust fly and the built-in senses and actions go through the harness (plan phase 5, stage 1). What remains in Python, for plan rule 17:

- **Slot options and pacing** (a sense's period, time-out and averaging; an action's limit, dead band and slew; real-time pacing). A robot written in Rust has to write its own. Move them into `drosophila-core` beside `sim::Fly`.
- **Decoder classes in Python** (`Level`, `Difference`, `Event`, `Switch`), a second implementation of what the harness has in Rust, used for actions written as functions. Bind the Rust decoders over watched groups and drop the Python ones.
- **The body map** (`BODY_MAP`): motor pool rates for display, decoded in Python. The `leg_muscle` channels are where it belongs, once something is connected to them.
- **The Strandbeest rig's model as a preset.** The app offers the presets the core carries, `shiu` and `settled` (2026-11-15). The prototype's third, `strandbeest` (`python/drosophila/vocabulary.py`, `Model.strandbeest`), cannot be stated as a variant: it gives the Kenyon cells a threshold of their own (21.5 mV above rest), and the kernel has one threshold for every neuron; and it gives each neuron with no transmitter prediction the sign most of its class has, which no sign rule says. The Python package refuses it for the same reasons. Two of its five parts can be had today (a weight of 0.31 mV set by hand; the two cell types made inhibitory are in `settled`). A threshold by cell type is a change to the kernel's step, with its golden files and benchmarks; the user is to say whether it is wanted.
- **More of a variant from the app.** Simulate sets presets and constants. Sign rules, edge rules, silencing and the control conditions are in the core's `Variant` and can be written in an experiment file, not chosen on Simulate.
- **`vocabulary.py` and `fly.py` keep the prototype's uses of `typing.Any`.** Not a blocker; for the code quality pass.
- **Gains set on the brain directly are not recorded** (`KernelBrain.gain`, silencing): a replay of a run that used them stops with "diverged". Record them as marks.

## What the kernel cannot express

Refused today by `KernelBrain` with a clear error, and by the presets for lack of a way to say them:

- a threshold per cell type (one reference project raises the Kenyon cells');
- separate gains for excitation and inhibition, and a gain per class of source neuron;
- anything that stops a loop of mutually exciting neurons: adaptation, synaptic depression ([[fidelity]], section [[fidelity#7. Activity that outlasts its input|7]]).

## A graph file for an edited graph

`drosophila.research.from_rustworkx` gives a kernel graph and a hash. It does not write a graph file, so an edited graph has no neuron table, no units and no manifest, and a harness cannot be resolved against it.

## Harness: what the first look at the actions showed

From [[findings]], 2026-11-14. Each is a flaw in the literature harness or its decoders, not in the brain.

- **Leg contact is encoded as a steady rate.** Six legs on the ground give half a million spikes per second. What the encoding should be waits on [[Q002 leg contact and flight|Q002]].
- **The walking drive is a switch, not a dial.** A tenth of it gives a third of top speed, because a neuron held by a steady current cannot fire slowly ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]). A current with some randomness in it would allow low rates; the kernel has none.
- **Neurons under one current fire in step** ([[deviations]], section [[deviations#2. A held current|2]]). A spread in each neuron's current, drawn from the fly's seed, would remove that and give such results an error bar. Whether it matters is [[Q015 currents in step|Q015]].
- **The forward entry cannot be completed until Foxglove is found** ([[Q001 find foxglove|Q001]]): the neuron that stops forward walking during feeding is not identified in MaleCNS, so its effect can be seen only through the walking neurons.
- **The walking drive treats the two walking types alike.** In the fly [[DNg100]] (BDN2) is the stronger and the one that matters in spontaneous walking (same article). Consider driving it alone or more strongly, after [[Q011 walking pathways coupled|Q011]].
- **The decoder for turns in flight may have the wrong sign.** It adds DNa15 and DNb01 of a side; DNb01 is inhibitory (Ros et al. 2024). Fix or split the decoder once [[Q013 flight turn neurons|Q013]] says which neurons make which turn.
- **Take-off has a direction the harness discards.** Two take-off neurons promote opposite directions (Dombrovski et al. 2023). Read them separately, after [[Q008 escape direction|Q008]].
- **No flight state.** In the fly the landing neurons answer vision only in flight (Ache et al. 2019). The harness lets them fire in a standing fly. `wing_state` is the channel a body would report it on; nothing is connected to it. See [[Q009 image motion response|Q009]].
- **Channels with nothing connected**: flight power, pitch and roll, wing extension, sine song, sidestepping, the aggression channels, head and antenna movement, and grooming of abdomen and wings. Candidates for some are in the MaleCNS authors' table of descending neurons.
- **Actions read but never seen** in any stimulus tried: front leg rubbing, abdomen bending, ingestion.
- **`Fly` in Python lacks all of the above additions** until "One path" is done.


## Reward and punishment as a direct input

Asked for 2026-11-14. An interface in the Rust crate, bound in Python, for giving a fly positive or negative reinforcement directly, without going through taste or pain.

- **What it connects to.** The [[dopamine]] neurons of the mushroom body, which are in MaleCNS: 316 in the PAM cluster (reward) and 16 in PPL1 (punishment) ([[findings]], entry [[findings#15. The fly's reward system is in the graph and does nothing|15]]). In the fly, activating [[dopamine]] neurons directly is enough to write a memory (Claridge-Chang et al. 2009; Aso and Rubin 2016); PAM neurons signal sugar reward (Liu et al. 2012) and PPL1 neurons punishment (Claridge-Chang et al. 2009). Full citations are in [[references]].
- **Shape.** Two sensor channels, `reward` and `punishment`, added to the end of the channel list, and two sense entries in the literature harness, as the walking drive was done. A call such as `fly.reward(0.5)` is then a convenience over setting a channel. Being harness data, which neurons count as "reward" stays open to experiment and to the search.
- **Decided 2026-11-14: wait.** It is built with the first learning rule, in plan phase 9, where it is now listed.
- **It does nothing until something can learn.** No connection in the model changes, so today the input would only make those neurons fire: fast excitation under `shiu`, nothing downstream under `settled`. It needs the learning rule of plan phase 9 ([[dopamine]] weakening the connections from active Kenyon cells to output neurons, through the per-fly weight overlay).
- **One number is an abstraction.** The [[dopamine]] neurons are of 20 types that each teach their own compartment of the mushroom body, and the memories they write differ in how much training they need, how fast they fade and how easily they are overwritten (Aso and Rubin 2016). Timing matters too: the same neuron can write or weaken a memory depending on whether it fires before or after the odour. Keep the per-type level reachable under the two-channel surface.
- **Test when built:** pair one odour with reward and another with nothing; the response of the output neurons, and the fly's approach in the world, should change for the first odour only, and not on a shuffled graph.

## Dynamics of pushed objects

Deferred 2026-11-14, with the user. The world of plan phase 5 is plain shapes in Rust: a fly cannot walk through an obstacle, and nothing is pushed.

**Since 2026-11-15 this has a home.** The physics for the articulated body is an engine of our own ([[plan]], phase 8), and the user wants the world's things to obey it too in time: a looming sphere that is dropped and falls under gravity with a mass, and meets what it lands on, in place of one that travels a set line. A thing is then a body of that engine with no joint, and what is missing is contact between bodies (sphere on sphere, sphere and capsule on box and cylinder; `parry` is the mature crate for exact contact between shapes if ours are not enough: [[body engine review]], section [[body engine review#5. Why Rapier is slow, and what is in it|5]]). What follows was written before that decision.

- A fly weighs a milligram and moves at centimetres a second. It has too little momentum to move anything a scenario would hold, so a physics library would buy nothing for the fly.
- It becomes important when the simulation is extended to a robot, which can push things, and for the articulated body of phase 8.
- Phase 0 measured Rapier 0.36.1 for this ([[plan]], phase 0): exact replay is possible with conditions, and a kinematic body pushes with unlimited strength, so how a small body pushes needs a rule of its own.
- This is about momentum and collisions only. Light, sight and ray casting are part of the world now.

## The world: what the first version leaves out

From plan phase 5, stage 3 (2026-11-14). None of these has an unknown answer; they are work.

- **A random harness as a comparison.** The plan names it. The scenario runner uses a rewired graph in its place.
- **A persistent thread pool for several flies in one world.** A thread is started per fly per tick ([[benchmarks]], phase 5).
- **Python bindings for the body, the world, scenarios and the runner**, and a command for the runner. Deferred with the user on 2026-11-14.
- **The supplied behaviours cannot be switched on from a scenario file.** They can from code (`Parts`). Add it only if a demonstration needs it.
- **Wind as a plume**: an odour thins with distance only, and wind does not carry it.
- **Taste between flies**: a fly that touches another tastes nothing. The channel has a `pheromone` element.
- **The floor is flat and the arena round.** Walls to walk on, ceilings and uneven ground are later (plan phase 12).
- **A thing that runs into a fly pushes it along** for as long as it keeps coming, since nothing has momentum (see "Dynamics of pushed objects").
- **Food does not restore energy.** The crop fills and the energy account does not draw on it ([[Q021 body constants|Q021]] for the numbers).
- **The head does not move.** The eyes are fixed to the body; the `head` channel is carried out as a posture and does not turn the gaze.
- **A run through the app's command path against the same run headless**: a test the plan asks for, which waits for the app (phase 6).

## The preset `lineage`: what is left

From [[D002 the lineage preset|D002]] (2026-11-24).

- **The Python package does not know the preset.** `python/drosophila/preset.py` and `PresetName` list `shiu` and `settled`, written out a second time in Python. `lineage` is in the core only: the bench and the app have it, `Model` in Python has not. It goes with "What is left of the Python path": bind the core's presets and drop the Python copy.
- **No graph file is built for it.** `drosophila data build` builds the published graph and `settled`'s; the bench and the app make `lineage`'s graph in memory from the published one. A built file would need the lineage rule in the graph builder and in `verify-graph`.
- **The comparison of signs between the two connectomes has no kept tool.** The lists in `signs-carried-from-the-other-connectome.json` and `candidates-*.json` came from a scratch script. If the comparison is wanted again it belongs in `tools/validate` beside `counts`.
- **The count tables by pair of cell types take pairs with 20 contacts in the female whatever the male has**, which lets in pairs that are small in the male only. The experiments of 2026-11-21 name those tables by digest, so the rule was left as it is; a table by pair with the criterion on both sides is not written.

## The stand-in for the outer photoreceptors: what is left

Built 2026-11-24 as something a run switches on ([[outer photoreceptors]]). Left out or still to do:

- **The simulated eye does not light the outer photoreceptors or the senders.** The harness's `ommatidium` entries reach R7 and R8 by `eye_column`, as firing rates. Light on a column is so far an experiment's `light` ([[Q023 photoreceptor columns|Q023]], step 6).
- **The Python package and the app have none of it**: no senders, no `stand_ins`, no `light`, no `optic_column` in a selector made from Python.
- **A recording does not hold the senders or the current on them.** A run with the stand-in made through `Live::act` is not reproduced from its recording alone.
- **Cells it does not reach**: the amacrine cells, L4, and L3 on the left side, because the dataset places none of them in a column. L3's column could be inferred from its partners that have one and checked on the right side, where the dataset gives it.
- **Nothing reaches a sender.** The contacts back onto a photoreceptor (9 on average) could be stood in for from the whole columns in the same way.
- **Why some columns have seven to eleven outer photoreceptors** was not looked into; they get no sender.
- **A sender is stepped at every step.** At most 1,771 of them; not timed against a fly without ([[benchmarks]]).

## Graded neurons: what is left

Built 2026-11-24 as something a run switches on ([[graded neurons]]). Left out or still to do:

- **The Python package has none of it**: no `set_graded`, no `Release`, no `graded` in a variant read from Python. The same gap as for the preset `lineage` (above).
- **The app cannot mark a neuron graded or show a voltage.** Nothing in a preset uses it, so nothing is missing from what the app does now.
- **A recording does not hold which neurons are graded.** A run with graded neurons made through `Live::act` is not reproduced from its recording alone; the bench's reports carry the variant.
- **No timing of one fly with graded neurons** by condition ([[benchmarks]]), and no piece of the real graph among the golden files.
- **If the cost needs it**: let a graded neuron send at most once in a set number of steps ([[graded neurons]], section 6).
- **A neuron holding a current is always awake** in the lazy kernel, so 6,098 lit photoreceptors are stepped at every step. With a level this could be made to sleep.
- **The stand-in for the outer photoreceptors** is built (2026-11-24; what is left of it is the next section). Still to do: **the photoreceptor's response to light** ([[Q023 photoreceptor columns|Q023]], steps 4 and 5).
- **The receptors' own spontaneous firing as a declared stand-in** ([[Q016 resting state|Q016]]): decided on 2026-11-24 to be built switchable and on in no preset; not built.

## A mirror in the world

Asked for by the user on 2026-11-20: a mirror in the simulation, to see how the fly reacts to its own reflection.

- **What it needs in the world:** a thing whose surface sends the eye's ray on, reflected, to whatever it then meets (the eye already sees by casting a ray for each ommatidium into the world: `crates/drosophila-core/src/sim/eye.rs`, `Scene::cast`). One bounce is enough for a flat mirror. A scenario file should be able to place it, as it places any thing.
- **What it needs of the fly:** the fly's own body has to be something a ray can hit, with its shape, its shade and its motion, so that the reflection moves as the fly moves. Whether the eye's rays meet the fly's own body now has not been looked at.
- **What the brain will get of it:** only what the eye gives the brain today: image motion, looming, the size of a small target, and the light on the R7 and R8 photoreceptors, which goes nowhere under the present model ([[findings#30. Light on the inner photoreceptors goes nowhere|finding 30]]; [[Q023 photoreceptor columns|Q023]]). So until the eye is worked on, a reflection can reach the brain as a moving target or a looming thing and as nothing finer. The mirror is more use after the eye than before it.
- **What a real fly does at a mirror is not known to the project.** No source for it is in the index. Before an experiment is written with an expectation, search for one and read it; an expectation without a source is a guess ([[bench]]).
- **Nothing is to be added that makes the fly respond to a mirror.** The mirror is a thing in the world; what the fly does with it is a result, whatever it is.

## Pheromone taste on the legs needs more than one element

The channel `taste_leg` has one `pheromone` element per leg. The cells are of several kinds with different effects (Tastekin et al. 2026, text read): the ppk23 cells ([[LgLG1a]], [[LgLG1b]], and [[LgLG5]] to [[LgLG8]] in the male's front legs), the Ir52a and Ir52b cells that promote courtship ([[LgLG2]]), and the Gr32a cells that inhibit it ([[LgAG1]], which the harness already drives as bitter). Split the element when another fly's body is given a taste (see "The world: what the first version leaves out"), and add the entries then.

## Resolving the open questions: a literature campaign first

Decided with the user on 2026-11-14, and step 5 begun on 2026-11-20 at the user's word, on the sources that have a text so far (`vault/question/README.md` has the order). The tickets in `vault/question/` were parked: unexpected behaviour is welcome, since it is what improves the model, and the questions are better answered together than one at a time. When the time comes, in this order:

1. **The agent finds the sources**: papers, articles, blog posts, datasets, for every open ticket and for the experiment library of plan phase 11. Among them, asked for by the user on 2026-11-15: the measured delays from sense to muscle, path by path, which are what should stand where the tick stands ([[Q030 the tick|Q030]]). It produces a list with what each is wanted for. It does not download them.
2. **The user downloads them** into `meta/research/`.
3. **The PDFs are converted to Markdown** with a tool such as docling with the granite model, so that fewer errors come in at transcription than with plain text extraction. (`pypdf` is in the dev dependencies and was used for the first four articles; its text loses equations and figure content.)
4. **A detailed literature review**, recorded as the research directive says.
5. **Then the tickets**: hypotheses drawn from the review, each tested on the simulation and kept or dropped.

**Begun 2026-11-16**, at the user's word, ahead of step 3 of plan phase 8 (which needs [[Q028 leg motor neurons|Q028]], itself a literature question). Changes to the steps above, from the user:

- The list of step 1 is `vault/source/index.md`. The agent fills it, by topic, with a link for each source and what it is wanted for.
- It is to hold datasets and code as well as articles: repositories, Zenodo records and the like. The user fetches whatever is asked for ("the more the better").
- The user puts each source in a folder of its own under `meta/research/`: a dataset as it is, an article as a PDF and its transcription to Markdown by docling.
- The measure of the review, in the user's words: a fly "as virtually indistinguishable from a real fly (to the extent modern tech and research allows) such that real connectomics research could be conducted with the tool, and interpretability inferences drawn from the simulated fly carry over to the real thing."

**Step 1 done on 2026-11-16.** 600 sources are in `vault/source/index.md`, every DOI checked; the searches' notes are in `literature-sources/` (its `README.md` says how they were made) and, for the topic of whole-brain models, in `vault/source/whole-brain.md`, which the user had a separate session write after the search here was stopped by the model's safety filter. Still to do:

- **Datasets** that go with articles of sections 5 and 6 were not all looked for (the index's last section lists them).
- Each search left out sources it had found and read the abstract of, to keep its list short: about 250 in all, named at the end of each file of notes. A second pass can take them.

What must exist before step 5 is worth doing: a simulation general enough that testing a hypothesis is quick. That is the reason to move on with the plan first.

## The gait stand-in after its sources were read

On 2026-11-17 the two articles behind the stand-in's stepping law were read ([[D001 the stepping law of the gait stand-in]]; [[limitations]], [[limitations#^G8|G8]]). The code was left as it is, and it now disagrees with its sources in three places. Each is a change to a stand-in, the same for every fly, and none was made because which way to go is a choice:

- **Swing.** `swing: 0.03` in `crates/drosophila-core/src/sim/body.rs` is in neither article. [[Mendes 2013]] fits 36 ms less 0.13 ms for each mm/s; [[DeAngelis 2019]] gives no number and has swing rising slightly with speed.
- **Stance.** The law in `Body::stance` is [[DeAngelis 2019]]'s, from females at 34 °C with stance decided by a leg's speed. [[Mendes 2013]]'s law, from feet seen on glass at room temperature, meets it at about 7 mm/s and is longer above that (46 ms against 29 ms at 30 mm/s). Taking stance and swing from one study would at least make the period a sum of two things measured alike.
- **Coordination.** `TRIPOD` puts the legs in two exact tripods at every speed. In both articles the legs of one side reach a tripod's timing only in fast walking.

What it needs first: a decision on [[D001 the stepping law of the gait stand-in|D001]]'s open claims (all but two were not yet weighed on 2026-11-17; `uv run vault check` gives the present count). What to re-run after any change: `cargo test -p drosophila-core --test body` (the ranges its checks use), the stepping picture of the reduced body, and the scenarios that walk.

## A jump commanded during a take-off

From 2026-11-16 ([[limitations]], [[limitations#^F6|F6]]). The reduced body ignores a jump that the Giant Fiber commands while it is already pushing off for the gentle take-off (`crates/drosophila-core/src/sim/body.rs`). By the abstract of [[von Reyn 2014|von Reyn et al. 2014]], in the fly the Giant Fiber's spike overrides a take-off under way and forces the short one. Before changing anything: read the article (it is on the review's list), and decide with the user whether an override in the body is a stand-in for mechanics or a decision taken for the fly. Then re-run `escape-without-the-giant-fiber.json` and the escape scenario.

## The bench: what the first version leaves out

From 2026-11-14 ([[bench]]).

- **Bindings in Python**, and the command under `uv run`. The bench is Rust only.
- **One home for presets.** `settled` is now stated twice: as a variant in `crates/drosophila-core/presets/` and as a build policy in `python/drosophila/preset.py`. `flybench preset` checks that they agree. The Python one should be made from the Rust one.
- **Expectations about a time course**: a latency, an order of events, a rate that outlasts its input. Today an expectation is about a mean over a window.
- **The scenario runner under `flybench`**: `examples/scenarios.rs` does the same job as an experiment with control arms and should become one.
- **A score across every experiment for a named model**, recorded for `shiu` and `settled`, with the held-out ones kept apart.
- **Experiments on FlyWire.** Presets and selectors are written for MaleCNS's tables.
- **A screen over pairs or sets.** A screen changes one candidate at a time. The first sign screen found that no single type restores a path that all of them together do ([[fidelity]], section [[fidelity#19. The experiment bench: first runs|19]]).
- **`floor-plain.json` is now redundant**: it is the `plain floor` arm of `numb-legs-on-sugar`. Remove it with the scenario runner.

## Before a release: the licence of the eye column table

`crates/drosophila-core/annotations/eye-columns-malecns-v1.0.csv` is made from a supplementary table of the MaleCNS release (`flyconnectome/2025malecns`). That repository states no licence. The table is carried in the crate, so before the crate is published (plan phase 7): find the licence of the release's supplementary data, add the notice it asks for, or have the table downloaded like the other source files instead of carried.

## Desktop app: panels the user can rearrange

The first build has fixed panels ([[app design]], section [[app design#6. Decisions|6]]; decided 2026-11-14, to keep the first build small). Later: drag a panel to another place, hide one, and keep the layout between sessions.

## A firing-rate model on sparse matrices, for many flies at once

Raised by the user on 2026-11-14, as a deferred task. Not started.

**The idea.** Replace spikes with a graded activation for each neuron, and compute what each neuron receives as a sparse matrix product: the connection matrix (which the graph already is, stored by source) times the activations. For many flies the activations are a matrix, one row for each fly, and the connection matrix is shared. That is the operation a GPU does best.

**Why it could be faster, and where.**

- A rate changes on the time scale of the synapse and the membrane (5 and 20 ms), so a step can be 1 ms or more in place of 0.1 ms: ten times fewer steps or better.
- Its cost does not depend on activity. One step touches all 25 million connections: at a 1 ms step that is 25 billion multiply-adds for each fly-second.
- So on a CPU it is slower than the spiking kernel when the brain is quiet (the lazy kernel only follows neurons that fired) and about level when it is busy. It is only a gain on a GPU, with many flies in one batch. It is a tool for populations, not for one fly.

**What it is not.** It is not the same model. It loses spike timing, and with it whatever depends on neurons firing together ([[Q015 currents in step|Q015]]). It needs a rule for turning input into a rate, which should be derived from the spiking neuron's own response so that the two models are two views of one set of constants.

**How it would be accepted.** As a second model behind the brain interface (plan rule 14), run through the bench on the same experiment files as the spiking kernel. Where the two agree it can stand in; where they differ is itself a finding. The likely use is the search of plan phase 9 onward: screen hundreds of flies with the rate model, confirm the survivors with the spiking one.

**Before building it:** measure a sparse product of this graph on the GPUs we have, for 1, 32 and 256 flies, against the kernel's figures in [[benchmarks]]. The reference projects' batched spiking kernels scaled poorly (see "A GPU kernel, portable from the start"); a rate model avoids their scatter of spikes, so it may do better, and that is the thing to find out first.

## The app: what comes next

From [[app design]], section [[app design#8. What is built|8]] (2026-11-14). In the order they would be built:

- **Several flies in one simulation, from the app.** The "Fly" place tool answers that it is not supported. It needs the core to add a creature to a running simulation, the snapshot to carry each fly's commands, senses and gauges (it carries the first's), and the panels to follow the fly that is selected. Clicking a fly already follows it in the view.
- **Simulate, World, what is left**: the camera through the eyes; "save as an experiment" (the scenario as the protocol, what was done by hand as an arm); playing a recorded simulation back in the view; running on from an earlier tick (looking back is built, and does not rewind); the switches as they were at a tick looked back at; a second fly while it runs, which needs the core to add a creature to a running simulation; odour, light and wind tools; taking a watched group away; labels in the view.
- **A session's parts are not in a scenario file.** "Save as scenario" keeps the world, the flies, the inputs and the tether; a stand-in or supplied behaviour that was switched is not something a scenario file can say.
- **Snapshots only of what is shown.** Every snapshot carries all 3,064 sensor values (12 kB). [[plan]] asks for heavy data only while its panel is open.
- **A check of a long recording blocks its command** for as long as the run took. It should be a job in the queue.
- **Simulate, Brain**: the soma cloud needs the soma positions as a small binary from MaleCNS `somaLocation`.
- **The Brain view as a place to work, not a picture** (the user, 2026-11-14). It should be larger than the mock has it and be where neurons are worked on: search for neurons and populations; statistics of a population; ablate (silence) a selection and run the simulation or the experiment again to see what the behaviour does. The bench already has the selector, silencing and the rest as changes of a variant; the view needs to write them. The user is content for the first version to be a mock.
- **A debugger for the brain** (the user, 2026-11-14): a design plan first. The watched-neurons panel is already like a debugger's watch list; the plan is to go through what a code debugger offers (the one in VS Code is the model) and say what each would be for a fly's brain:
  - breakpoints, with conditions, on groups of neurons: stop the simulation at the tick a population's rate crosses a level, or an actuator value does, or an event fires;
  - step over a tick, and run to a condition;
  - the watch list with autocomplete for types, classes and the other selector columns as they are typed;
  - in the Brain view, "watched only": every neuron that is not watched made invisible;
  - what a call stack and variables would be here (the path a signal took; the state of a neuron at a tick) is for the plan to say, with what the kernel would have to expose.
  Looking back over kept ticks is the piece of this that exists.
- **Experiment**: the arm editor and the expectation editor (the form that writes an experiment file), the results of a screen, export, past runs of one experiment side by side.
- **History**: the detail of one run, and opening an old run in place of the latest.
- **A film as binary.** A film of a long run is large as JSON: 300 frames are a few hundred kilobytes, an hour would not be workable.
- **A second fly in a film's view.** A film holds every fly; the view draws the first.
- **A self-test in the checks.** `DROSOPHILA_SELFTEST=1` opens a real window, so it is run by hand and not by `uv run check`. The same goes for driving Simulate with real clicks in a headless browser, which was done by a script that is not in the repository.
- **Packaging**: icons in every size, a bundle, signing (plan phase 7).

## The physics engine: what is left

From building its first version (2026-11-15; [[plan]], phase 8). None of it blocks the leg model.

- **A sliding pad is taken at the start of the step.** It is the one force that is. In the spike it is why the simple fly's walk failed at steps of 0.5 and 1 ms while it stood at rest at both. Not run down. The engine is used at 0.1 to 0.2 ms, where it does not show.
- **The ground's damping is one number, not scaled by what presses on it.** It is set for a fly's foot. A ball of 5 mg dropped on it rings for a second before it rests. MuJoCo scales its contact by the inertia at the contact; ours should when loose things arrive.
- **Adhesion** at a pad, which both published fly bodies rely on: with the leg model.
- **Capsules, and contact with things and with other bodies**: with the world's things becoming bodies of this engine.
- **The pinned hash has been checked on one machine.** The engine uses only operations that give the same bits everywhere, by design; that it does so is to be shown on a second machine (Linux, x86) before it is relied on.
- **The integration is of first order.** Limbs swinging freely at 80 rad/s lose or gain a fifth of their energy in a tenth of a second at a step of 0.1 ms. Damped and held joints are far from that, but a better integrator is a known improvement.
- **Each body's inertia is carried back to its parent as a full six by six product**, the largest cost of a step. A spatial inertia has structure that would make it cheaper. Not needed at 4 microseconds.

## The jointed body: what is left

From building it (2026-11-15; [[plan]], phase 8, step 2; [[deviations]], section [[deviations#8. The jointed body: stand-ins|8]]).

- **A run of the jointed fly against MuJoCo.** The golden files are of the test fly, whose joints are single hinges. The jointed fly has joints of two and three hinges with links of no mass between them ([[limitations]], [[limitations#^H16|H16]]). The reference tool writes one MuJoCo body for each link and MuJoCo wants a mass on each; it would have to put the hinges of one joint on one body, as the flybody model does.
- **Muscles that pull across a joint.** Each driven hinge has a pair of groups of its own ([[limitations]], [[limitations#^H5|H5]]). A muscle of the fly turns some share of each hinge of its joint, and the share differs between the pairs of legs ([[Q028 leg motor neurons|Q028]]).
- **Drawn since 2026-11-15** ([[app design]], section [[app design#8. What is built|8]], "The fly as it is drawn"). What is left of it:
  - The reduced body's gait is drawn since 2026-11-15 ([[limitations]], [[limitations#^M7|M7]]), one picture a tick. At a fast walk a step's cycle is three or four ticks, so slowed down the legs jump from pose to pose on Simulate, and on Playback a swing is a pose or two joined by straight lines. Smooth stepping needs the core to give places within a tick (the reduced body steps every millisecond inside one); the page must not work them out. Since the same day a simulation can be opened at a tick of 1 ms, which is the plain way to a smooth picture on Simulate; Playback is at its experiment's tick.
  - At a tick of 1 ms the snapshots kept to look back at fill their 256 MB in 18 seconds of the simulation. Keeping every tick's is what the timeline assumes; keeping fewer of the older ones would lengthen it.
  - What the fly does at a tick of 1 ms has not been compared with what it does at 20 ms. In one look a walking fly went as fast (20 to 22 mm/s under a held walking drive) and along another path. The bench can run an experiment at any tick (its `tick_ms`); the same experiment run at 20 ms and at 1 ms would say.
  - The legs are drawn as they stand in the air and while grooming, reaching or kicking: the reduced body keeps numbers for those and the picture does not use them.
  - The wings have two places (folded, spread) and are not drawn beating; the head, antennae, abdomen and halteres are fixed to the root.
  - A film carries 469 numbers (343 until the legs got the model's hinges) a tick as text for each fly, whichever body it has (the reduced body's since its gait is drawn): the six seconds of the escape experiment are 1.7 MB, a minute about 17 MB. See "A film as binary" under the app.
  - The jointed body's muscles are a stand-in with no switch. `Muscles` can be set in code (a strength of nothing is off); a scenario and the app cannot say it.
  - The page's first figure is 0.9 MB of JSON, sent once. Fine on one machine; a binary form if it is ever sent further.
- **A tether is not supported**: a fly held in place is put back each tick with its legs hanging. It needs the root held by the engine.
- **Adhesion at the feet**, which a fly walking on anything but a level floor needs, and which both published bodies have.
- **The bench has no measure of a leg**: joint angles, which feet are down, the load on each. An experiment on stepping needs them as measures and traces.
- **Python**: the jointed body and the engine have no bindings.
- **The head and the mouth are placed by the reduced body's geometry**, on the root's pose. The jointed body's own description has a head; its eyes and mouth should come from that.
- **The reserve of energy falls with time only**, since the reduced body's account of walking does not apply. A cost of muscle work would replace it.
