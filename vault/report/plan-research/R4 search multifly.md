Scope: what the 48 reference repositories and the local MaleCNS files say about the owner's long-term idea (evolve the sensor/actuator-to-neuron mapping in a survival-and-mating world and see whether it converges on the real fly's mapping), and what the earlier layers must provide for it.

Nothing in the reference repositories was run. Paths are relative to `.local/reference/` unless they start with `~` or `/`.

Evidence tags used on every claim:

- **[S]** read in source: I opened the code or data file that does or states it.
- **[P]** stated by the project in its own notes (a measured number nobody here re-ran).
- **[D]** computed from the data by my scripts (listed in section 10).
- **[I]** my inference.
- **[R]** taken from the earlier review (`meta/agent/docs/reference-review*.md`) without re-opening the source.

---

## 0. Bottom line

1. **Nobody has searched over a sensor-to-neuron mapping.** The closest experiment is `flyverse-core`'s evolution-strategies search over the *output* mapping (1,314 descending-neuron rates to two walking commands) in a batched food-finding room. It learned nothing in 40 generations of 64 flies. [S][P]
2. **The evidence on the hypothesis is split by pathway length.** Short direct pathways (sugar to [[MN9]], looming cells to Giant Fiber, leg touch to same-side legs) show a large advantage of the right mapping over a random or crossed one. Whole-animal fitness does not: in the two projects that scored embodied behaviour, a weight-shuffled or target-shuffled graph scored the same as the real one. [P]
3. **The largest identifiability risk is co-adaptation of the two maps.** Where projects picked readout neurons by response instead of by literature, the model preferred other neurons (DNge035 over [[DNa02]] by 3x; DNp20/DNpe017 over the "biological" set, which produced zero actions). A free search will find the model's strongest transfer paths, which need not be the animal's. [P][I]
4. **Embodied fitness is very noisy.** One project measured a noise floor of ±0.1 on a 0-to-1 score from a one-ulp arithmetic change, and a one-seed search winner that was optimistic by 0.17. [P]
5. **Throughput today is 5 to 12 fly-seconds per wall-second on a high-end GPU with a batch axis** (5.5 on an RTX 4090, 8 to 12 on a B200), and 0.1 to 0.4 without one. A search needs roughly ten times that, or reduced networks, or open-loop screening first. [P][I]
6. **A female nervous system exists (BANC: brain plus nerve cord) and one project already loads it**, but it is much sparser than MaleCNS and lacks the lamina and retina. MaleCNS annotates 1,258 male-specific neurons in 266 types; FlyWire annotates 270 female-specific neurons; the MaleCNS authors ship a per-type-pair male/female edge table. [P][D]
7. **A sensible genome is over typed, sided populations, not neurons**: about 743 sensory units, 367 motor units and 951 descending units, or far fewer if grouped by organ and nerve (190 sensory, 53 motor). [D]

---

## 1. Search and optimisation in the reference repositories

### 1.1 Summary table

| Project | What is searched (genome) | Objective | Budget and cost | Outcome | Degenerate behaviour recorded |
|---|---|---|---|---|---|
| `flyverse-core` | Linear decoder, 1,315 x 2 = 2,630 weights, from DN rates to (forward, yaw). Connectome frozen. OpenAI-ES, antithetic, rank-shaped, common random numbers (`scripts/train_decoder.py:1-12, 104-118`) [S] | Progress toward nearest fruit (cm) + 1 per tasting frame - 0.01 (`flyverse/env.py:8-12`) [S] | 64 flies x 40 generations x 5 s, about 40 min on an RTX 4090 (`docs/NOTES.md:3305`) [P] | No learning. Evaluation over 96 spawns: decoder 19 ± 101, random 23 ± 112, standing still 37 ± 138, oracle 123 ± 162 (`docs/NOTES.md:3305-3313`) [P] | Return dominated by spawn position: the only high generations were ones "whose common spawn point was already touching fruit" (`docs/NOTES.md:3306-3307`, `:291-292`) [P] |
| `flyverse-core`, second run | Same, on 142 projection-neuron features | Same | 64 x 40 x 5 s | Trained decoder 34 ± 124, worse than random 47; a 3-line hand-written klinotaxis rule on the same features gets 93 tasted frames against 47 (`docs/NOTES.md:280-293`) [P] | "DN rates are dominated by self-motion" (`docs/NOTES.md:276`) [P] |
| `Lulzx--fly-brain`, calibration | 9 global parameters (weight, size exponent, Kenyon threshold, inhibitory gain and reversal, minimum synapses, adaptation, refractory, lamina bias). Cross-entropy search (`docs/07-calibration.md:6-24`) [P] | Weighted sum of 17 physiological benchmark terms | 20 generations x 24, 12 parallel evaluators, 2 to 4 s per evaluation (`docs/07-calibration.md:7-9`) [P] | Score 0.780 on the selection seed, 0.794 ± 0.005 over 12 seeds; after the objective was repaired, 0.697 ± 0.009 with unchanged parameters (`:55, :92-96`) [P] | Three repairs to the odour terms and one to the feeding terms; two terms "were one number read with opposite signs"; two parameters are flat; two qualitatively different flies score the same: "The objective cannot tell the two flies apart, which is the finding" (`:62-72, :84-110, :26-31`) [P] |
| `Lulzx--fly-brain`, behaviour refit | Same 9 parameters, refitted against an embodied 5-scenario score | Section 5 below | 5 generations x 12, re-scored on 12 seeds: 72 evaluations per condition at about 335 s each; 864 evaluations, about 15 h on 12 workers (`docs/35-behaviour-ladder.md:112-122`) [P] | Used to test whether ablations can be compensated | The single-seed winner scored 0.981; the same point over 12 seeds scored 0.812: "CEM will happily climb" seed noise (`:125-131`) [P] |
| `Lulzx--fly-brain`, fitted readout | Per-neuron output gain on a frozen 21,843-neuron nerve-cord subgraph, by gradient (Adam, 500 iterations) (`docs/39-vnc-readout.md:10-32, 48-50`) [P] | Match a gait generator's joint commands | 8 seeds x 30 s recorded, 6 train / 2 held out | Real wiring: held-out error 0.285. Degree-matched scramble: 0.073, four times better (`:52-59`) [P] | "The readout is a random-projection problem, and any balanced wiring solves it" (`:59-61`) [P] |
| `Lulzx--fly-brain`, gradient fit | 165,122 per-neuron gains plus globals, adjoint method (`docs/33-differentiable-brain.md:23, 140-150`) [P] | One pathway target ([[MN9]] at 60 Hz) | Forward 0.60 s, backward 1.39 s per 100 ms window | Reaches 62.5 Hz | "Fitting 165,122 parameters against one scalar is radically underdetermined" (`:165-169`) [P] |
| `Fly-Brain-AI` | All weights of a 2,314-neuron recurrent policy masked by MANC topology (337k active). OpenAI-ES, population 32, sigma 0.02 (`plastic-fly/experiments/topology_learning/config.py:10-33`) [S] | Forward displacement minus falling and jitter penalties (`flygym_env.py:102-129`) [S] | 400 generations, 1,000 body steps of 0.1 ms per episode, 2 seeds per architecture | Real topology, Erdős-Rényi and degree-preserving shuffle all plateau at reward +10 to +15 (`plastic-fly/PAPER_DRAFT.md:247-262`) [P] | "Sparsity, not specific wiring, determines learning speed" (`:247`) [P] |
| `fly-craftax` | Linear readout of 1,314 DN rates to 7 actions, PPO | Craftax survival reward | 76,800 environment steps (8 environments), 58.6 min on an RTX 4090 (`tracker.md:105`) [P] | Held-out survival: trained 176.4; trained with black screen 204.4; open-loop forward/interact alternation 192.9; random 149.9 (`tracker.md:107`) [P] | "Best described as a clock with a small drive-dependent jitter, not a visually guided policy" (`tracker.md:107`) [P] |
| `doomfly` | Four readout cells chosen by hand "after visual-response calibration" (the "bci" decoder) (`docs/doom-status.md:25-28`) [P] | Doom kills | 6 s trials, 3 seeds | The literature readout ([[DNa02]], [[DNp09]], MDN, [[MN9]]) "produced zero actions"; the selected cells act | Black input out-scored live vision in all 3 seeds: 3, 3, 2 kills against 1, 1, 1 (`docs/doom-neuroscience-review.md:282-288`) [P] |
| `FlyPong` | 7 hyperparameters; uniform crossover, Gaussian mutation, Swiss tournament of fly-against-fly duels (`evolution/genome.py:15-64`, `evolution/evolve.py:332-334`) [S] | Legacy scalar: 10 x win + points + 0.5 x hits + 0.3 x rally + 2 x learning gain (`evolution/fitness.py:29-44`) [S] | Default population 8, 5 generations, 3 rounds | Champion files exist (`champions/top3.json`) [S]; no written analysis found | Four of the seven genes "have no corresponding mechanism ... they are inert" (`evolution/fly.py:8-15`) [S], yet all three champions carry the identical inert value `dopamine_baseline = 0.30638658993430334` (`champions/top3.json`) [S]. That is selection fixing a gene that cannot affect fitness. [I] |
| `fly-self-driving`, `flyhard` | 25.7 M edge gains and leaks inside the graph, by backpropagation; input and output maps are **frozen random** [R] | Imitate an expert | 1,200 updates, 5,788 s on Apple GPU [R] | Works: 19 to 20 of 20 drives; rewired graph 16 of 20; a 46k-parameter MLP 18 of 20 [R] | With trainable internals, a random mapping is as good as any. [I] |
| `fly-brain-drone` | Linear readout of R1-R6 activity [R] | Target visibility | | 94.4% in the training scene, 27.8% on a held-out background [R] | Overfits the scene |
| `webgpu-fly` | 8 gait-generator parameters, population 128, 60 generations, on the GPU (`src/evolution.ts:1-31`) [S] | Reward from a rollout in a shader | | Winner is written into the live body | The fitness "is a 1-D point-mass rollout ... no gravity, no ground contact, no body" (`LIMITATIONS.md:275`) [P] |
| `flyfear` | Linear contextual bandit outside the graph; the graph is a fixed rate reservoir [R] | Player flinch | | Reservoir features help a little (0.3708 against 0.2915 with features zeroed) [R] | No rewired-graph control |
| `flyt3` | Linear readout by REINFORCE on 1,024 high-out-degree neurons [R] | Win at tic-tac-toe | 1,000,448 games | 62% wins against a random player [R] | The graph appears to be run transposed [R] |

### 1.2 What the table says

- **Readout or gain fitting on a frozen connectome behaves like reservoir computing.** Three independent results: the scrambled graph fits better (`Lulzx`), the open-loop clock wins (`fly-craftax`), and topology does not matter under ES (`Fly-Brain-AI`). [P]
- **Search on a behavioural reward found nothing where the reward was dominated by initial conditions** (`flyverse-core`), and found the trivial solution where one existed (`fly-craftax`). [P]
- **Composite hand-weighted objectives were exploited and had to be repaired repeatedly** (`Lulzx`). [P]
- **No project reports a population-based search with more than 9 parameters converging on a behavioural objective.** The largest behavioural search run to completion is 2,630 parameters x 2,560 rollouts, and it failed. [P][I]

---

## 2. Evidence on the hypothesis itself

### 2.1 Where the right mapping beats a wrong one

| Pathway | Comparison | Result | Source |
|---|---|---|---|
| Sugar neurons to [[MN9]] (FlyWire v630) | Real graph against five degree-preserving shuffles, same input spikes | 67.30 Hz against 0 spikes on all five; 408 active neurons against 89 to 99 | `drosophila-brain-mlx/README.md:47-61` [P] |
| Looming cells ([[LC4]] + [[LPLC2]]) to Giant Fiber (MaleCNS) | Same current into the same number of **random visual projection neurons** | 70.2 ± 0.8 Hz against 0.0 at the lowest weight; ratio 14x to 70x across the weight plateau | `Jhongdlp--FlyBrain/fly/README.md:35-42` [R] |
| Leg touch to same-side legs (MaleCNS), closed loop | Touch as wired, touch crossed left-right, no touch; two fights each | Time against a wall 36% / 32%, 79% / 72%, 79% / 72% | `Jhongdlp--FlyBrain/fly/README.md:519-533` [P] |
| Same, open loop | Paired over 12 seeds | +0.98 Hz, t = 2.8; with 6 seeds it had failed (t = 1.1) | [R] |
| HS cells to [[DNa02]] (MaleCNS) | Drive three HS cells | [[DNa02]] from 3 / 7 Hz to 24 / 14 Hz | earlier review section 3.6; wiring at `closed-loop-fly/docs/phase3.md:102-104` [R] |
| Looming on one side (FlyWire) | Real against shuffled graph | Escape index 1.112 against 0.053 | `Fly-Brain-AI/plastic-fly/PAPER_DRAFT.md:88-104` [R] |
| Walking command through a supplied gait generator | Real against weight-shuffled ensemble members | Step cadence 6.8 to 8.7 Hz against 3.7 to 5.5 Hz, one seed | `Lulzx--fly-brain/docs/44-walking-compiler.md:143-148` [P] |

The looming and touch rows are true mapping controls (the same signal sent to other neurons). They are the direct evidence that a mapping search has a gradient on short pathways. [I]

Note the touch result: crossed is no worse than absent, because "being against the wall is already the ceiling" (`fly/README.md:535-537`) [P]. A fitness measure that saturates cannot rank wrong mappings against each other. [I]

### 2.2 Where it does not

| Task | Comparison | Result | Source |
|---|---|---|---|
| Embodied 5-scenario score (forage, feed, escape, heat, bitter), 12 seeds | Weights permuted over the real topology (`w_shuffle`) | +0.030 ± 0.040 (no loss) | `Lulzx--fly-brain/docs/35-behaviour-ladder.md:162` [P] |
| Same | Weights binarised | +0.019 ± 0.036 | `:161` [P] |
| Same | All neurons excitatory | -0.172 ± 0.052; still survives in 10 of 12 seeds and escapes more often; only feeding fails | `:148, :185-196` [P] |
| Craftax survival, 8 environments | Shuffled targets; inputs disconnected; black screen | 164.9; 168.0; 138.5 against 154.8 intact; per-environment spread on intact 42 to 407 | `fly-craftax/tracker.md:97` [P] |
| Standing in physics, motor neurons driving legs | Real against weight-shuffled | One real member stands; two shuffled members also stand | `Lulzx--fly-brain/docs/44-walking-compiler.md:117-124` [P] |
| Drone food reach, N = 6 | Connectome controller, rule, random | 0.167, 0.167, 0.167 | [R] |
| Photoreceptor-level vision | Black against live input | Black scores more kills (`doomfly`); vision "contributes nothing to behaviour" (`fly-craftax/tracker.md:98`) | [P] |

The summary from `Lulzx`: "The animal walks, finds food, feeds, escapes and survives whether or not the graph carries its weights" (`docs/35-behaviour-ladder.md:182-183`) [P]. In that project most visible behaviour comes from supplied machinery: the graph-only behaviour score is 0.12 against 0.62 with all additions on [R].

### 2.3 Identifiability: how many mappings are equally good

- **The model's best readout is often not the literature's.** `flyverse-core` drove every descending type in turn and read the motor pools: "DNge035 is the strongest lateralised leg driver ... three times [[DNa02]]'s", and [[DNp09]] gave only 0.6 Hz of leg drive; 37 of 473 descending types drive wing power above 15 Hz (`docs/NOTES.md:263-272`) [P].
- `doomfly`'s literature readout produced zero actions; the cells chosen by response work (section 1.1) [P].
- `Fly-Brain-AI` chose readout groups as the strongest direct downstream targets of its inputs; those groups match published descending-neuron phenotypes 33% of the time (`plastic-fly/PAPER_DRAFT.md:289`) [P].
- `Lulzx`'s fitted readout: no individual descending type matters (all |Δ| ≤ 0.001) and a scramble does better (`docs/39-vnc-readout.md:65-67`) [P].
- With trainable internals, frozen random input and output maps suffice (`flyhard`, `fly-self-driving`) [R]. Ours are frozen, so this is an upper bound on how little the mapping can matter, not a prediction. [I]
- `Lulzx` worked out the statistics of telling two fitted models apart: with 12 individuals and a threshold of 4 identified, power is 0.93 only if the true identification rate is 50%, and "animals that differ by less than about 40% of their observable's variance cannot be individuated" (`docs/34-individual-validation.md:42-57, 124-126`) [P]. The same arithmetic applies to telling two genomes apart by behaviour. [I]

**My reading** [I]: per-channel, with the other end fixed, the correct population is recoverable for short pathways. With both ends free, the problem has a large symmetry group: any sensory population that reliably drives any descending or motor population is a working reflex once that output is wired to the right actuator. Fitness then selects "strong transfer in this model", and the model's transfer strengths are distorted by the missing graded neurons, the weight scale and the left-right count asymmetries. Convergence on the real mapping is plausible for feeding and looming escape, doubtful for steering and walking, and untestable for anything needing early vision or gait.

---

## 3. Batch and multi-fly execution

### 3.1 Designs

| Project | Batch design | Per-fly state | Reset | Flies share a world? |
|---|---|---|---|---|
| `flyverse-core` | `Brain(c, batch=B)`: state `(B, N)`, one sparse product for all (`docs/NOTES.md:3292-3293`) [P] | Peak 1,092 MiB allocated at B = 64 (`docs/BATCH_SIM.md:170`) [P] | `reset(rows=[...])`; rows keep the shared clock and random generator (`docs/BATCH_SIM.md:67-72`) [P] | No. "Rays never intersect another row's scene" (`flyverse/batch_world.py:1-5`) [S] |
| `Lulzx--fly-brain` | One read-only graph in shared WebAssembly memory, one state block and one worker per fly, `MAX_FLIES = 12` (`src/brainsetup.js:8-20`) [S] | Graph about 86 MB once, about 12 MB per fly [R]; physics about 28 MB per agent (`docs/18-performance.md`) [P] | Fresh agent per scenario | Yes: up to 5 flies; others appear as kinematic proxies (`src/sim/world.js:1-3, 27`) [S] |
| `fly-brain-minecraft` | One immutable `Connectome`, one network and thread per fly, default cap 4 [R] | | | Yes |
| `fly-craftax` | JAX arrays `(B, N)`, delay ring `(18, B, N)` float32, `reset_envs(state, done)` [R] | About 10.5 MB of delay ring per fly at 146k neurons [I] | Per-environment mask | No (independent worlds) |
| `flybrain` | Batch axis in state, but all replicas share one drive vector and one Poisson mask [R] | | | Not usable for different flies |
| `FlyPong` | Two networks in one process; one cached network object reused across duels (`evolution/duel_runner.py:91-97`) [S] | | | Two flies share one Pong ball; they do not sense each other |
| `flyt3` | State `[N, B]`; noise drawn once and shared by the batch [R] | | | No |

### 3.2 Throughput (fly-seconds per wall-second)

| Project, setting | Hardware | Aggregate throughput | Source |
|---|---|---|---|
| `flyverse-core` RL environment, B = 32, vision at 1 ray per ommatidium, 0.5 ms step | RTX 4090 | 5.5 | `docs/NOTES.md:3297-3299` [P] |
| `flyverse-core` full room, B = 1 then 16 | B200 | 1.95 then 8.09 | `docs/PERFORMANCE.md:393-394` [P] |
| `flyverse-core` reduced room configuration, B = 1 then 64 | B200 | 0.54 then 11.68 | `:394-395` [P] |
| `flyverse-core` brain product alone | RTX 4090 | 0.58 ms at B = 1, 1.3 ms at B = 32, 1.7 ms at B = 64 | `docs/NOTES.md:3293` [P] |
| `fly-craftax`, dense product, 0.1 ms step | RTX 4090 | 0.38 at B = 1; 152 steps/s at B = 32 (0.49 aggregate); "batching scales poorly" | [R] |
| `fly-craftax` PPO run: 1,536 fly-seconds in 58.6 min | RTX 4090 | 0.44 | [P], arithmetic [I] |
| `Lulzx` embodied evaluation: 36 simulated seconds in about 335 s | one CPU worker | 0.11 per worker; "five flies ran together on a 12-core Mac" | `docs/35-behaviour-ladder.md:112`, `docs/18-performance.md` [P], arithmetic [I] |
| `doomfly` survival episodes, 0.1 ms step | shared host CPU | 0.163 | `docs/doom-learning-iteration-log.md:213-214` [P] |
| `fly-brain-minecraft`, 0.5 ms step, 5+ contacts | i9, 8 threads | 0.8 to 1.5 per fly | [R] |

- Batch gains on GPU are 4x to 20x, not Bx; individual flies get slower as the aggregate grows (`flyverse-core/docs/PERFORMANCE.md:399`) [P].
- **Budget arithmetic** [I]: a modest search of 64 genomes x 100 generations x 12 seeds x 20 simulated seconds is 1.5 million fly-seconds. At 10 fly-s per wall-s that is 43 hours; at 0.2 it is 89 days. `Lulzx` already cut its refit from 12 x 20 to 5 x 12 because the full size "would be about ninety hours" (`docs/35-behaviour-ladder.md:112-115`) [P].

### 3.3 How flies sense each other

| Channel | `Lulzx--fly-brain` | `fly-brain-minecraft` |
|---|---|---|
| Smell | Each fly is a Gaussian plume (strength 0.9, sigma 0.28 cm) driving the pheromone glomeruli through the normal odour path (`src/sim/senses.js:20, 73-77`) [S] | Males emit cVA to DA1, DL3; females VA1v 0.9, VA1d 0.8 (`docs/REFERENCE.md:233-234`) [P] |
| Sight | Geometric: angular size and bearing drive [[LC10a]] and [[LC10d]] on the near side, "the one deliberately injected stage" (`src/sim/fly.js:44-48, 180-182`; `docs/26-courtship.md:11-14`) [S][P] | Analytic [[LC10a]] drive for fly-like targets (`brain/SensoryEncoders.java:50, 323`) [S] |
| Contact taste | Leg pheromone cells at 120 Hz when a claw is within 0.18 cm of another fly (`src/sim/senses.js:108`) [S] | Tapping a female: LgLG5-8 at 1.0, [[LgLG1a]]/b at 0.9; a male: [[LgAG1]] 0.9, [[LgLG2]] 0.5 (`entity/TasteTable.java:49-53`) [S] |
| Hearing | None: "no female auditory pathway" (`docs/26-courtship.md:52-54`) [P] | A conspecific's song drives auditory Johnston's-organ cells at weight 0.3 (`brain/SensoryEncoders.java:45-46, 233-235`) [S] |
| Touch / collision | Other flies are included in antenna and leg clearance tests (`src/sim/fly.js:121-126`) [S] | Game collision |

`Jhongdlp--FlyBrain` drives 204 [[ORN_DA1]] cells with a "rival odour" [R].

---

## 4. Reduced networks

| Project | Subset | How chosen | Lost | Speed |
|---|---|---|---|---|
| `flyverse-core` | Any of 9 named modules, or `pare(sources, sinks, max_hops)` | Forward reachability from sources intersected with backward reachability from sinks, optional hop limit (`flyverse/regions.py:8-9, 52-77`) [S] | Everything off the kept paths | Not quantified for `pare` |
| `FlyPong` | 44,989 of MaleCNS, then causal pruning | Same reachability rule, I/O roles always kept (`docs copy/PERFORMANCE.md:8-12`) [P] | "Should be regression-tested against the full graph" (`:24-26`); never was [P] | "No fixed 1000x claim is made" |
| `gnat` | 668 FlyWire neurons, 18,968 synapses | 9 core populations plus their 330 strongest partners [R] | Needs five engineered additions to behave [R] | Real time on a desktop with ease |
| `desktop-fly` | 1,045 MaleCNS leg-circuit neurons | Edges of 5+ contacts; named descending types; interneurons within two hops; the N strongest inputs and targets per leg [R] | Weights renormalised by hand | |
| `fly-brain-drone` | 31,120 to 31,532 visual-motion neurons | By type list from neuPrint | The controller built on it was indistinguishable from random [R] | 792 to 1,126 steps/s at 1 ms [R] |
| `Lulzx--fly-brain` | 21,843-neuron nerve-cord ball (leg motor neurons plus two-hop ancestors) | Two hops upstream | "The two-hop ball cannot self-ignite — the live premotor layer is held near threshold by tonic drive from outside the ball" (`docs/39-vnc-readout.md:20-24`) [P] | |
| `fly-craftax` | Brain only, 5+ contacts: about 146k neurons, 5 M edges [R] | Superclass filter | No nerve cord | |

Lessons [I]:

- Reachability pruning is the only principled rule in use, and it depends on the mapping: a genome that changes which neurons are driven changes the pruned set. A search over mappings cannot use a subset pruned for one mapping.
- A subset loses the background drive that holds the rest near threshold (`Lulzx`). Results on a subset do not transfer without a check.
- What does transfer is cheap **open-loop screening on the full graph**: a 0.5 s pulse on FlyWire activates about 400 neurons [R], so cost per evaluation is small without pruning anything.

---

## 5. Tasks, scenarios and fitness

### 5.1 Definitions in use

| Project | Scenario and score | Episode | Statistics |
|---|---|---|---|
| `Lulzx--fly-brain` | Five scenarios: forage 20 s (start 0.6 m from food facing away), on-food 4 s, looming threat 4 s, hot patch 4 s, bitter patch 4 s. Terms: alive 2.0, flips 1.0, food approach 1.5, feeding latency 1.5, walk-bout length 1.0, escape yes/no 1.5 (`docs/35-behaviour-ladder.md:48-69`) [P] | 36 s total, fresh brain per scenario | 12 seeds, paired per-seed differences with standard error; "broken" = drop ≥ 0.1 and ≥ 3 standard errors (`:89-106`) [P] |
| `flyverse-core` | cm of progress to nearest fruit + 1 per tasting frame - 0.01 per step (`flyverse/env.py:8-12`) [S] | 5 to 8 s; rooms 60 s | 96 random spawns; runs of 16 flies, SD across runs |
| `fly-craftax` | Game survival time and achievements | Up to 2,000 actions of 20 ms | 8 environments; paired t; one seed |
| `doomfly` | Kills; survival on a damaging floor (death at 3.657 s if it stays) (`docs/doom-learning-iteration-log.md:168-169`) [P] | 6 to 12 s | 3 seeds; "no ... significance" claimed |
| `Fly-Brain-AI` | Forward distance (mm) - 0.1 if falling + contact bonus - 0.01 x joint-velocity energy (`flygym_env.py:108-129`) [S] | 0.1 s of body time after 300 warm-up steps (`config.py:23-25`) [S] | 2 seeds |
| `fly-brain-drone` | Food-reach rate | | N = 6 per condition [R] |
| `Jhongdlp--FlyBrain` | Damage taken; fraction of time against a wall | 900 ticks (15 s) | 2 fights; open-loop tests over 12 seeds with a criterion written first [R] |
| `gnat` | Behavioural invariants (Giant Fiber silent at rest, fires within 10 ms of a loom) | 4 s | 4 fixed seeds; stochastic tests over 40 seeds [R] |
| `closed-loop-fly` | Heading drift and collisions in a 20 s cruise | 20 s | 3 realisations per setting (`docs/followups.md:239-253`) [R] |

### 5.2 Internal state

| Project | State | Dynamics | How it gates behaviour |
|---|---|---|---|
| `Lulzx--fly-brain` | `energy` (start 0.6), `health`, `alive` | Drain per second: 1/240 at rest + walking/180 + 1/40 in flight ("about 4 min to starve at rest"); intake requires labellum on food, proboscis out and pump motor neurons active; heat above 0.5 and zero energy reduce health; death at zero health (`src/sim/fly.js:62, 231-246`) [S] | Sugar gain 0.6 + 0.9 x (1 - energy); bitter gain 0.6 + 0.8 x energy (`src/sim/fly.js:98`) [S]; arousal scales bout lengths [R] |
| `flyverse-core` | `Metabolism.energy` (start 0.6) | Drain 1/300 per s + 0.15 per metre walked; feeding +1/15 per s; satiety 0.95, resume below 0.7 (`flyverse/body.py:183-215`) [S] | Hunger scales odour-gated upwind drive; "the API does not automatically reset starving flies or terminate episodes" (`docs/BATCH_SIM.md:71-72`) [P] |
| `fly-brain-minecraft` | `hunger` 0 to 1, about 10 minutes to become hungry (`entity/FlyEntity.java:75, 365`) [S] | | |
| `fly-craftax` | Game hunger, thirst, fatigue | | Injected as Poisson input on NPFL1-I (2 cells), hygrosensory (66), [[ER5]] (21); fatigue "cannot propagate" [R] |

- Hunger as a circuit effect is a model gap: monoamine synapses are sign 0 in `flyverse-core`, so "neuromodulation has no route" (`docs/BENCHMARK_BATTERY.md`, row 7) [P]; in `Lulzx` "no postsynaptic operator makes starved flies walk more" [R].
- Every project keeps the state outside the network and couples it through a gain. [R]

### 5.3 What went wrong with scoring

- **Noise floor.** A change with provably zero effect scored +0.102 ± 0.042 on the 5-scenario composite, because a one-ulp difference flips a binary escape outcome in 6 of 12 seeds (`Lulzx--fly-brain/docs/35-behaviour-ladder.md:23-37`) [P].
- **Initial conditions dominate.** Return SD of 100 to 160 against a mean difference of 20 between policies (`flyverse-core/docs/NOTES.md:3308`) [P].
- **Doing nothing wins.** "Pure noop out-survives the wired fly" (`fly-craftax/tracker.md:99`) [P]; standing still beats the trained decoder in `flyverse-core` [P].
- **Deterministic death times.** All `doomfly` arms died at exactly 3.657 s on one start, so the score cannot rank them [P].
- **Periodic lock-in.** One `FlyPong` game seed fell into a degenerate orbit in three separate experiments and inflated averages (`README.md:1298-1300`) [P].
- **The environment manufactures the result.** `Jhongdlp`'s first closed-loop win was an opponent stuck behind a box [R].
- **Shared random streams.** Sharing one generator between game physics and a new mechanism made a no-plasticity control "improve" in 100% of seeds (`FlyPong`) [R].
- **Start-up transient.** The network needs 2 to 3 s to settle after reset, and can "switch itself on" seconds into a run [R]. Episodes of 4 s from a fresh brain measure the transient. [I]

---

## 6. Sex, mating and dimorphism

### 6.1 What the MaleCNS annotations contain [D]

Computed from `~/.drosophila/body-annotations-male-cns-v1.0-minconf-0.5.feather`, restricted to the 166,700 rows with a superclass.

| `dimorphism` value | Neurons | Types |
|---|---|---|
| male-specific | 1,258 | 266 |
| sexually dimorphic | 771 | 102 |
| potentially sexually dimorphic | 177 | 65 |
| potentially male-specific | 162 | 47 |
| (not annotated) | 164,332 | 11,290 |

| `fruDsx` value | Neurons |
|---|---|
| fru_high | 2,611 |
| fru_low | 1,989 |
| coexpress_high | 193 |
| dsx_high | 138 |
| coexpress_low | 65 |
| dsx_low | 16 |

- Male-specific neurons by superclass: cb_intrinsic 1,067; ol_intrinsic 118 (103 are [[Tm26]]); vnc_intrinsic 31; ascending 23; visual_projection 13; descending 6.
- **No sensory neuron and almost no motor neuron is annotated dimorphic** in the four sensory and two motor superclasses: the exceptions are 2 `hg1 MN` wing motor neurons (sexually dimorphic) and 2 [[GNG314]] head motor neurons (potentially). The input/output set is essentially sex-shared in the annotation; the dimorphism is central.
- Descending neurons: 6 male-specific ([[pIP1]], [[pIP10]], [[pMP2]], two each), 50 sexually dimorphic (including [[DNp13]], [[aSP22]], [[DNa08]], [[DNg13]]), 49 potentially dimorphic.
- Courtship cells present: [[pIP10]] 2 and [[pMP2]] 2 (male-specific, fru_high); `pC1*` 156 in 49 types (148 `pC1_*`: 126 male-specific, 22 potentially; 8 `pC1x_*`: sexually dimorphic); `mAL*` 102; [[vPR6]] 8; `vPR9_a-c` 9; [[dPR1]] 2; [[dMS2]] 20; [[LC10a]] 275 (all fru_high); [[DNp13]] 2 (dsx_high); [[aSP22]] 2. No type named `vpoDN` or `oviDN`.
- Pheromone inputs: 432 olfactory neurons are fru_high, all in [[ORN_DA1]], [[ORN_VA1v]], [[ORN_VL2a]]. The `receptorType` column has only three values and all are pheromone-related contact receptors: `putative_ppk23` 269, `putative_ppk25` 257, `putative_IR52b` 226, on leg bristles ([[LgLG1a]], [[LgLG1b]], [[LgLG2]], `LgLG5-8`) and wing bristles ([[WG1]], [[WG3]], [[WG4]]).
- The authors' function table (`2025malecns/supplemental_data/dnan_cluster_function_20260509.csv`, 3,201 rows, 320 with a function) includes: wing vibration 15, song 14, reproduction 8, pheromone 6, terminate mating 4, pulse song 2, "courtship: proboscis extension, front leg reaching, abdomen bending" 2.

### 6.2 Cross-dataset matching [D]

- `flywireType` is set for 143,154 of 166,700 neurons (85.9%), 8,199 distinct values. It is set for **no** nerve-cord neuron (vnc_intrinsic, vnc_motor, vnc_sensory all 0), because FlyWire has no nerve cord. `mancType` is set for 22,744 (MANC is also male).
- All 1,258 male-specific neurons have no `flywireType`; 758 of 771 sexually dimorphic neurons have one.
- The mapping is not one-to-one: 510 MaleCNS types map to more than one FlyWire type and 562 FlyWire types to more than one MaleCNS type; 4,638 type names are identical.
- The MaleCNS authors ship the bridge (`2025malecns/README.md:100-141`) [S]:
  - `mcns_fw_edge_comp_mappings.json`: 281,656 neurons (144,773 MaleCNS, 136,883 FlyWire) assigned to 8,586 cross-matched labels; 8,204 labels occur in both sexes, **312 are male-only (1,447 neurons)** and **70 are female-only (358 neurons)**, for example `FLA100f`, `SIP200f`, `aSP-g1`, `DNp37`.
  - `mcns_fw_edge_comp.feather`: 3,761,792 type-pair edges with male and female weights and a verdict. Verdicts: noise 3,034,980; isomorphic 679,283; **dimorphic 47,529**. Synapses on dimorphic edges: 2.56 M in the male against 0.25 M in the female. Nerve-cord connections are excluded.
- FlyWire's own table (`flywire_annotations/supplemental_files/Supplemental_file1_neuron_annotations.tsv`, 139,248 rows): `dimorphism` = isomorphic 138,072; sexually dimorphic 652; **female-specific 270**; potentially sexually dimorphic 161; potentially female-specific 93. Female-specific cells are 254 central and 16 descending. `fru_dsx` = fru 3,174; coexpress 80; dsx 54.

### 6.3 Female datasets

| Dataset | Extent | Notes | Source |
|---|---|---|---|
| FlyWire FAFB v783 | Female brain, no nerve cord. 139,255 neurons; 3.73 M pairs at 5+ contacts | Licence stated as CC BY-NC by several projects | `flyverse-core/docs/audits/connectome_backends.md:34` [P] |
| BANC v888 | Female brain **and** nerve cord. 157,789 neurons after exclusions; 3.04 M pairs at 3+ contacts; 23.6 M raw synapses | "Missing the first optic relay, the lamina, and the retina" (`fly_connectome_data_tutorial/README.md:52`) [S]; CC BY 4.0 per `fly-brain-minecraft/docs/REFERENCE.md:456` [P]. Carries `malecns_cell_type`, `fafb_cell_type`, `sexually_dimorphic` columns (`fly_connectome_data_tutorial/data/dataset_documentation/banc_data.md:78-81`) [S] | `flyverse-core/docs/audits/connectome_backends.md:35-40` [P] |
| FANC | Female nerve cord | Only referenced through match columns (`fanc_1116_cell_type`) | `fly_connectome_data_tutorial/data/meta_data_entries.csv` [S] |

- BANC's size is reported three ways: about 114,000 (`fly_connectome_data_tutorial/README.md:52`), 188,259 (`banc_data.md:9`), 158,262 source rows (`flyverse-core`). Unresolved. [S][P]
- `flyverse-core` already runs all three behind one loader. Type coverage of MaleCNS cells: FAFB 59.4%, rising to 79.1% with an alias table; BANC 72.1%, rising to 88.8% (`docs/audits/connectome_backends.md:60-63`) [P].
- BANC is far sparser: total input onto [[DNa02]] is 48,125 / 28,497 / 13,536 synapses in MaleCNS / FAFB / BANC, "1 : 0.59 : 0.28" (`:123`) [P]. Under the same parameters BANC's [[DNa02]] is silent where MaleCNS's fires (`:157`) [P]. A female graph needs its own weight calibration. [I]
- "A missing type match is not established sex specificity" (`:65`); "female sweet-taste input remains unavailable because the shipped taste table uses MaleCNS body IDs" (`:108`) [P]. Selectors keyed by body ID do not port; selectors keyed by type mostly do. [I]

### 6.4 What projects did about courtship and females

- `Lulzx--fly-brain` and `fly-brain-minecraft` both give "females" the male brain with a flag (`Lulzx--fly-brain/src/sim/fly.js:160-175`; `fly-brain-minecraft/README.md:159`) [S][P].
- `Lulzx`: male detection through the pheromone plume and injected LC10; readout of [[pIP10]] and [[DNp13]], which "roughly double their firing near another fly" (`docs/26-courtship.md:15-18`) [P]. Pursuit, song and female rejection are scripted: receptivity "is a scalar parameter, not a state of a circuit" (`:72-79`) [P]; "there is no copulation outcome" (`:80`) [P]. A two-fly test: the male enters `court` within 5 s and sustains it for 40 s (`:64-66`) [P].
- `fly-brain-minecraft`: channels for `pC1` (156 cells, which matches the annotation file), [[pIP10]], [[pMP2]] exist; "courtship is wired but not yet demonstrated" (`docs/REFERENCE.md:17`) [P].
- Small-object vision through an eye model does not reach [[LC10a]] or [[LC11]] in `flyverse-core` ("gap", `docs/BENCHMARK_BATTERY.md`) [P]. Visual pursuit therefore needs an injected LC10 channel, as `Lulzx` does. [I]

### 6.5 Ways to get a "female-ish" fly [I]

| Option | Needs | Limits |
|---|---|---|
| A. Male brain, sex flag | Nothing | Mating becomes "approach a conspecific"; both sexes court |
| B. Male graph minus male-specific cells | Remove 1,258 cells (266 types), optionally the 162 potential ones | Removes male circuits but adds no female ones; 771 dimorphic cells keep male wiring |
| C. B plus dimorphic edges rescaled to female weights | `mcns_fw_edge_comp.feather` (central brain only) | Type-level, not neuron-level; cannot add the 70 female-only labels (358 neurons) without grafting FlyWire cells, whose nerve-cord targets FlyWire lacks |
| D. BANC as the female | A second dataset with its own selectors, sign policy and weight scale; type matching through `malecns_cell_type` | Sparser reconstruction; no lamina or retina; different individual, lab and synapse detector, so male/female differences are confounded with dataset differences (`flyverse-core/docs/audits/connectome_backends.md:163`) [P] |

No reviewed project has a female receptivity circuit, a copulation event or a hearing female. Mating in the world will be a rule (proximity, duration, a receptivity gate) reading a courtship output such as [[pIP10]]. [I]

---

## 7. The input/output neuron set and genome granularity [D]

| Set | Neurons | Typed | Types | Type x side units | Coarser grouping |
|---|---|---|---|---|---|
| Sensory (`vnc_sensory`, `ol_sensory`, `cb_sensory`, `sensory_ascending`) | 17,873 | 16,987 | 364 | 743 | class x subclass: 42; x entry nerve: 105; x side: 190 |
| Motor (`vnc_motor`, `cb_motor`) | 815 | 805 | 185 | 367 | subclass: 11; subclass x exit nerve x side: 53 |
| Descending | 1,314 | 1,310 | 480 | 951 | subclass (target code): 12 |
| Ascending | 1,846 | 1,841 | 567 | 1,093 | |

- **Sensory sizes are very skewed.** `R1-R6` alone is 3,377 cells; 22 types cover half of all sensory neurons and 114 cover 80%; the median type has 14.5 cells. 886 sensory neurons are untyped and 414 have unknown side.
- **Sides are unequal**: 9,682 right against 7,763 left sensory neurons; `R1-R6` is 1,112 left and 2,265 right.
- **Motor and descending types are mostly one cell per side** (median type size 2). For these, "type x side" is the single neuron, so the unit question only matters for senses.
- Sensory `class` counts: visual 6,091; olfactory 2,639 (53 types); mechanosensory_tactile 2,558; mechanosensory 1,733; unknown_sensory 1,712; mechanosensory_proprioceptive 1,454; gustatory 1,428; hygrosensory 66; chemosensory 58; thermosensory 25.
- `entryNerve` (21 values) is set for 11,750 sensory neurons. Largest groups: antennal 3,315; labial 1,387; and within `vnc_sensory`, leg nerves 943 / 1,363 / 1,476 (front / middle / hind) and the wing nerve 917. `exitNerve` is set for 814 of 815 motor neurons.
- Motor `subclass`: abdomen 214, front leg 135, hind leg 130, middle leg 116, wing 67, proboscis 67, neck 44, haltere 16, antenna 13, `rm` 7, `xm` 6. Leg motor types are muscle names.
- The MaleCNS authors analyse sensorimotor flow at **9 sensory modalities x 11 motor domains** (`2025malecns/supplemental_data/maxflow_sensorimotor_edges.*.tar.gz`, partition names read from the archive index) [D]. That is the coarsest unit with published backing, and the max-flow values are a ready prior or comparison for a found mapping. [I]
- `Lulzx--fly-brain` groups motor neurons by (subclass, type, side) and reads 465 of the 815; the other 350 drive no muscle its body has [R].
- Body side for comparison: `flygym` has 42 joint actuators plus 6 adhesion; `flybody` has 78 actuators [R]. The harmonised vocabulary in `fly_connectome_data_tutorial/data/meta_data_entries.csv` names 99 peripheral targets (individual muscles and sensilla), 44 sensory body parts and 24 effector body parts [D].

**Suggested granularity** [I]: the gene is a (body channel, neural unit, gain) triple where a unit is a typed, sided population; `class x subclass x entryNerve x side` (190 units) is a usable first level for senses, refined to type x side (743) inside a modality once the coarse level works. Enforcing left-right mirror symmetry halves the genome and removes the count asymmetry as a thing to exploit. A dense channel-by-unit matrix at type level is tens of thousands of entries (for example 60 channels x 743 units), far beyond the 2,630 parameters that already failed under ES, so the genome must be sparse (a few units per channel) and searched in blocks.

---

## 8. Determinism and reproducibility facilities

| Facility | Where | Detail |
|---|---|---|
| Bit-exact engine and replay | `Jhongdlp--FlyBrain` | Own PCG32 generator, `libm` instead of platform `exp`/`sin`, fixed step, two bytes logged per tick, re-simulated before saving [R] |
| Checkpoint with identity hashes | `fly-wirehead`, `flyverse-core` | Every state array plus hashes of graph, kernel and parameters; restore refuses a mismatch; replay after restore reproduces the spike hash [R]. `flyverse-core` also saves the generator state, held inputs and pending pulses [R] |
| Input and spike hashes in every record | `doomfly`, `fly-wirehead` | "Matched inputs were hashed" (`doomfly/docs/doom-status.md:20`) [P] |
| Export, reset, import, verify every tick | `neuroterrarium` | Used as an acceptance test [R] |
| Integer accumulation of contact counts | `drosophila-brain-mlx` | The only scheme that is deterministic under a parallel scatter [R] |
| Seeded invariants over several seeds | `gnat` | xoshiro128++; 4 fixed seeds; 40-seed surveys [R] |
| Task versioning | `fly-self-driving` | `FLY_TASK_VERSION` keeps old scenes bit-reproducible [R] |

Failures to design against:

- **GPU float atomics are not repeatable.** In `flyverse-core`'s determinism gate the native CUDA path diverged within 4 to 30 frames of two identical runs, after which the runs "are as different as two seeds"; the cause named is a float `atomicAdd` in the scatter (`docs/REPRODUCIBILITY.md:303-316`) [P].
- **Batch layout changes the random draws.** "Batch rows are independent, but they are not bit-identical replays of separate single-seed processes ... Changing B changes the draw layout" (`flyverse-core/docs/BATCH_SIM.md:29-31`) [P].
- **Closed loops are chaotic.** "The network is chaotic after ~40 ms" (`closed-loop-fly/docs/phase1.md:76`) [P]; one run gave +9 degrees of drift and its replicates +175 (`docs/followups.md:246-253`) [P].
- **Library key streams are not stable across edits.** A one-line change to a JAX key split made a training run unreproducible (`fly-craftax/tracker.md:108`) [P].
- **Unseeded tests** fail 23% of the time (`desktop-fly-linux/docs/PARITY.md:51`) [P].
- **Aliased state.** Two networks sharing one memory made a benchmark compare a run with itself (`Lulzx--fly-brain/docs/07-calibration.md:115-118`) [P].

---

## 9. Implications for our design

### 9.1 Kernel

| # | Requirement | Evidence |
|---|---|---|
| K1 | One immutable shared graph, B private state blocks, per-row reset. Plan memory as graph + B x state (order of 10 MB per fly) | 3.1 |
| K2 | Per-fly random stream derived from (run seed, fly id), independent of batch size and thread count | `flyverse-core` batch-layout and atomics failures, section 8 |
| K3 | Bit-reproducible results on CPU: integer accumulation, fixed delivery order, own `exp` and generator | Section 8 |
| K4 | Checkpoint and **fork**: warm one brain up for several seconds, then copy that state into B rows so every genome starts from the same settled state | Start-up transient, 5.3; checkpoints, section 8 |
| K5 | Inputs and readouts addressable by arbitrary index sets that differ per row (each fly has its own mapping) at no per-row graph cost; spike counts per registered group computed in the kernel | The genome is the index sets; [I] |
| K6 | Driving a sensory neuron must have one defined meaning for every unit (rate, and whether its own inputs and refractory period are kept), so the mapping is the only thing that varies | Three incompatible conventions exist [R]; [I] |
| K7 | Graph variants as first-class run conditions on the same batch: real, degree-preserving shuffle, weight shuffle, recurrence off | 2.2; controls must run beside every search [I] |
| K8 | Throughput target stated in fly-seconds per wall-second; aim for at least 50 aggregate before attempting embodied search, and provide an open-loop pulse mode that costs only the active neurons | 3.2 budget arithmetic |
| K9 | Optional sub-network execution, but never assumed equivalent; an automatic full-graph cross-check | Section 4 |
| K10 | More than one dataset loadable at once with separate parameters (male and female graphs in one world) | 6.3 |

### 9.2 Mapping (harness) data format

| # | Requirement | Evidence |
|---|---|---|
| M1 | A mapping is data: a list of (channel, unit selector, side rule, gain, input kind) for senses and (unit selector, weight, full-scale rate, time constant) for actions. The literature harness and a random genome are two instances of the same schema | Needed to measure convergence at all [I]; decoders-as-data [R] |
| M2 | Units are named populations resolved against a pinned annotation version, with enforced counts; a genome refers to unit ids, never body IDs | Body-ID tables do not port to BANC, 6.3; silent empty selectors [R] |
| M3 | Per-unit normalisation by cell count, so a 3,377-cell unit and a 2-cell unit receive comparable drive and give comparable readout | Skewed sizes, section 7; group-size bias in `Fly-Brain-AI` (174 against 146 cells) [R] |
| M4 | A mirror-symmetry constraint as an option of the format (one gene sets left and right) and a "crossed" transform as a built-in control | Left-right count asymmetry; crossed control is the one that worked, 2.1 |
| M5 | A defined distance between two mappings (per channel: overlap of unit sets at unit, type and class level), plus the null distribution of that distance for random genomes | The hypothesis is a statement about this number [I] |
| M6 | Hierarchical genome: coarse units first (190 sensory, 53 motor, descending by type), refinement within a modality | Section 7; ES failure at 2,630 parameters, 1.1 |
| M7 | Each gene carries provenance (literature, hand-set, evolved) and the mapping carries a hash recorded in every result | Additions ledger [R] |
| M8 | Ability to freeze part of a mapping (inputs fixed, outputs free, and the reverse) | Co-adaptation risk, 2.3 |

### 9.3 Body sensor and actuator channel list

| # | Requirement | Evidence |
|---|---|---|
| B1 | Start with actions read from **descending** units into a fixed set of body commands (forward, turn, reverse, feed, escape, groom, court/song) through a supplied gait generator. Defer motor-neuron-level actuation | With motor neurons driving legs the fly is upright 3% of the time; no gait rhythm in the model (`Lulzx--fly-brain/docs/44-walking-compiler.md:82`) [R]; 350 motor neurons have no muscle in the body [R] |
| B2 | The supplied machinery (gait generator, any bout scheduler, reflex layers) must be identical for every genome, declared, and switchable off; no hidden controller | Graph-only score 0.12 against 0.62 [R] |
| B3 | Sense channels that have a short validated pathway first: labellar and leg taste (sugar, bitter, water), looming per side, leg touch per leg, yaw optic flow (HS), odour per glomerulus, conspecific pheromone (volatile and contact), conspecific small-object bearing | 2.1; 3.3 |
| B4 | Channels are per side or per leg, array-valued, with stable order; the body exposes more channels than the literature uses, so there is room for wrong assignments | Section 7; [I] |
| B5 | Do not offer photoreceptor-level vision as a search channel yet | Black input beats vision, 2.2 |
| B6 | A self-motion signal available to the harness (to scale or veto self-generated input) | DN rates "dominated by self-motion", 1.1; [R] |

### 9.4 World, scenario and fitness layer

| # | Requirement | Evidence |
|---|---|---|
| W1 | Fitness from several short scenarios, each isolating one behaviour, with randomised but seeded layouts; scores reported per term, never only as a composite | `Lulzx` scenarios and objective repairs, 5.1 and 1.1 |
| W2 | Common random numbers within a generation; every elite re-scored on fresh seeds before it is recorded | One-seed optimism of 0.17, 1.1 |
| W3 | A measured noise floor per term (same genome, many seeds; and a known-null change) published with every result; at least 12 seeds per comparison | 5.3 |
| W4 | Baselines evaluated on the same seeds as part of every run: standing still, open-loop clock, random mapping, crossed mapping, blank input, hand-written rule, and the literature mapping | 2.2, 5.3 |
| W5 | Scenarios in which doing nothing and walking blindly both lose (food not on the start position, threats with a direction, energy that runs out) | 5.3 |
| W6 | Graded outcomes instead of binary ones where possible (time to feed, distance of escape) | Binary escape term flips, 5.3 |
| W7 | Energy and health as world-side state with death, coupled to the brain only through declared gains | 5.2 |
| W8 | Several flies in one world with defined mutual senses (plume, bearing, contact, optional sound); mating as a world rule with an explicit receptivity gate | 3.3, 6.4 |
| W9 | Episodes start from a warmed-up brain; lock-in detection (periodic trajectories) on every episode | 5.3 |
| W10 | World geometry and sensing are deterministic and part of the replay; task versions pinned | Section 8 |

### 9.5 Data pipeline

| # | Requirement | Evidence |
|---|---|---|
| D1 | A unit table per dataset built from annotations: unit id, selector, count per side, class, organ, nerve, and cross-dataset type links (`flywireType`, `mancType`, BANC's `malecns_cell_type`) | 6.2, section 7 |
| D2 | Carry `dimorphism`, `fruDsx`, `receptorType` through to the neuron table | 6.1 |
| D3 | Ingest the authors' male/female bridge (`mcns_fw_edge_comp*.{json,feather}`) and the function table as optional data | 6.2 |
| D4 | A second-dataset loader (BANC first) with its own node policy, sign policy and weight calibration; an alias table for type names, with unmatched names reported, not guessed | 6.3 |
| D5 | Graph transforms as recorded, hashed derivations: remove a cell set, rescale type-pair edges, shuffle | 6.5, K7 |
| D6 | Check the licences of FlyWire (stated CC BY-NC) and BANC (stated CC BY 4.0) at the source before any redistribution | 6.3 |

### 9.6 Scientific risks, honestly

1. **Many mappings may be equally fit.** Readout fitting on this model is a reservoir problem, and the model's strongest input-output paths are often not the literature's (2.3). Convergence across independent runs could then be to the model's optimum, or to nothing.
2. **The literature mapping may not be fit in our simulator.** The hypothesis needs the real mapping to be near a fitness peak. Reported behaviour under literature mappings is weak: forward drive is absent, [[DNa02]] is biased or silent, photoreceptor vision is dead, hunger has no route (reference-review 3.6 to 3.8; 5.2 here). If the reference harness does not beat random harnesses on the task, the search cannot find it.
3. **Supplied machinery carries the behaviour.** If a gait generator and a scheduler do the walking and foraging, the mapping controls little of fitness and selection is weak.
4. **The model lacks what several real pathways need**: graded neurons (early vision, premotor cord), gait rhythm, neuromodulation, electrical synapses (Giant Fiber to the jump motor neuron). Mappings through those pathways cannot be recovered whatever the search does.
5. **Fitness noise and chaos** (5.3, section 8) make selection act on luck; inert genes fixed in `FlyPong`.
6. **Simulator exploitation**: spawn luck, a stuck opponent, deterministic death times, a surrogate physics, saturating measures.
7. **Data asymmetries become "adaptations"**: twice as many right-eye photoreceptors, unequal unit sizes, a poorly typed right Johnston's organ.
8. **Sex is the weakest part.** Female receptivity circuitry is absent from the male data, the female dataset is a different and sparser reconstruction, and no project has produced courtship from the model without scripts.
9. **Cost.** At present throughputs a full embodied search is weeks of GPU time (3.2).

### 9.7 Cheap experiments that test the premise early

| # | Experiment | What it settles | Cost |
|---|---|---|---|
| E1 | **Input-output atlas.** Open loop, no body: pulse each of the 743 sensory units (and the 190 coarse units) and record every motor and descending unit. `flyverse-core` did the descending half of this (981 populations) [P] | For each literature pair, the rank of the literature input among all inputs for that output. Directly measures identifiability before any search | About 743 x a few seconds x a few seeds; hours on one CPU |
| E2 | **Planted-mapping recovery.** Fix [[MN9]] as "feed"; hide which units carry "sugar"; fitness = [[MN9]] rate with sugar minus rate without, and minus rate with bitter. Search over units | Whether search returns [[LB3b]]/[[LB3c]] or something else that drives [[MN9]] harder | Open loop, minutes per generation |
| E3 | Same for looming (output fixed to Giant Fiber) and for leg touch (crossed against uncrossed, lateralised output) | Whether the two other validated pathways are recoverable; whether side is recoverable | As E2 |
| E4 | **Both ends free** on E2 and E3 | How much the solution set grows when the output is also searched | As E2 |
| E5 | **Same search on a shuffled graph** | If equally fit mappings are found, the fitness is not measuring the wiring | Doubles E2 to E4 |
| E6 | **Noise floor**: one mapping, 30 seeds, each scenario; plus a known-null change | The smallest fitness difference selection can see; the seeds needed per genome | Tens of fly-minutes |
| E7 | **Is the reference fit?** Literature harness against random harnesses, crossed harness, standing still and an open-loop clock in the first embodied scenario | Whether the premise holds in our simulator at all | One batch run |
| E8 | **Replicate convergence** on E2: ten independent searches, compare the answers with the mapping distance (M5) against its null | Whether "convergence" is distinguishable from drift | Ten times E2 |

E1, E2 and E6 need only the kernel, the unit table and the mapping format. They should be scheduled before the body and the world. [I]

---

## 10. Scripts and discrepancies

Scripts written for this report (read-only use of the data), with their outputs alongside:

- `r4_annot.py`, `r4_annot2.py` and `r4_pc1.py`: MaleCNS annotation counts (sections 6.1, 6.2, 7).
- `r4_supp.py`: the MaleCNS supplemental male/female files and archive indexes.
- `r4_fw.py` and `r4_meta.py`: FlyWire annotation table and the tutorial vocabulary.

Things I could not settle:

- BANC's neuron count (three figures, 6.3).
- `fly-brain-minecraft` calls `LgLG5-8` male-specific (`entity/TasteTable.java:49`); the MaleCNS `dimorphism` column marks no sensory neuron.
- The max-flow archives were indexed, not extracted; their values are unread.
- The supplemental file names in `2025malecns/README.md` carry 2025 dates while the files present carry 2026 dates; I assumed they are later versions of the same tables.
- Items tagged [R] rest on the earlier review's reading.
