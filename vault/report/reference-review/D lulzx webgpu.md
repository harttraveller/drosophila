Reviewed against `drosophila/prototype/core.py`, `drosophila/prototype/registration.py` and [[research and design|meta/agent/docs/research-and-design.md]] (called "the research doc" below).

Tags: `[code]` means I read the code that does it. `[data]` means I counted it from a data file shipped in the repository (read with a throwaway script, nothing from the repository was run). `[claim]` means it appears only in the project's prose; this includes every measured result quoted from the numbered docs, because I ran nothing.

Paths are relative to each repository root.

---

## Lulzx--fly-brain

What it is: a browser and Node simulation of one or more male flies. MaleCNS v1.0 (165,122 traced neurons) as a modified Shiu LIF network in JavaScript, WebAssembly and WebGPU kernels; the flybody MuJoCo body; flyvis as the optic lobe; a rule-based endogenous-activity module; an [[octopamine]] module. MIT. About 54 numbered design docs, many recording negative results. Mature as a research notebook, not as a library: there is no public API, the "user" is the arena page and a set of Node scripts. Not a wrapper around another project. The prose is long and largely AI-written, but in the parts I checked the code matches it; the mismatches I found are listed under Details.

### Missed

1. **Self-generated sensation is the main closed-loop failure, and we have nothing for it.** Before a reafference gain was added, each footfall's touch burst drove the forward and steering descending neurons, so "walking became self-sustaining at full speed with constant turning" `[claim] docs/10-senses.md:43-45`, `docs/23-behaviour.md:9-13`. The fix is a scalar: tarsal touch burst × (1 − 0.85 × stepping amplitude) `[code] src/sim/scaffold/plugins/reafference.js:24-29`, applied at `src/sim/senses.js:102`. The same problem on the visual side: self-motion and walls loom on the eye and fire escapes; with the gate off, 8 of 10 runs facing a wall jump `[claim] docs/38-reafference.md:47`. Our `leg_speed` channel feeds actual wheel speed into leg proprioceptors and our camera feeds self-motion flow into looming cells with no efference-copy handling. The Strandbeest gyro-into-halteres loop (research doc 6.4) is the same class of failure. A robot toolkit needs a named place for "subtract what my own command predicts".
2. **An escape veto.** Escapes are suppressed for 500 ms after any front, antennal or body contact, a surface within 1.7 mm ahead, avoidance or grooming, and for 300 ms after a pivot `[code] src/sim/scaffold/plugins/escapeGate.js:19-27`, `src/sim/fly.js:205-208`. Also no escapes in the first 1500 ms while vision settles, and a 1 s refractory after a jump `[code] src/sim/motor.js:30` (`startupMs`), `src/sim/scaffold/plugins/escapeJump.js` (`dtj > 1000`). Our `escape` event has no lockout, refractory or veto input. A learned linear cancel was tried as a replacement and failed (see Details, reafference).
3. **Senses we have no channel for** (all `[code] src/sim/senses.js`, population selection in `scripts/prep_bodymap.py:61-93`):
   - Smell: 53 receptor types per antenna, an odour-to-glomerulus table, 6 Hz spontaneous rate, divisive normalisation.
   - Leg taste (sugar, bitter, pheromone), taste pegs, pharyngeal taste.
   - Phasic tarsal touch, leg and body bristles, antennal touch.
   - Wind (air speed relative to the fly) on Johnston's organ.
   - Heat (thermosensory, 25 cells). Humidity (65) and auditory Johnston's organ (114) are mapped but never driven.
   - Halteres (396 cells), campaniform load sensors, hair plates.
   - Photoreceptors (4,107).
4. **Actions we have no channel for** `[code] src/sim/motor.js:10-29`: grooming (DNg07, DNg08, DNg12), looming takeoff distinct from the Giant Fiber ([[DNp02]], [[DNp04]]), courtship state ([[pIP10]], [[DNp13]]), the proboscis as several muscles ([[MN9]] rostrum; [[MN11D]]/[[MN11V]]/MN12D haustellum; MN6-8 labella; MN1-5 retractors; 26 pharyngeal pump cells), antennal motor neurons, the jump motor neuron [[TTMn]]. A flight readout ([[DNa08]], DNg02) is computed but deliberately not acted on.
5. **Internal state.** An `energy` variable sets taste gains: sugar gain = 0.6 + 0.9 × (1 − energy), bitter gain = 0.6 + 0.8 × energy `[code] src/sim/fly.js:98`. Energy also drives the hormone chain in the neuromodulation module. Our API has no slot for hunger or arousal.
6. **Neuron-level operations our `Brain` lacks.** Their brain interface is `step`, `setDrive(ix, Hz)`, `setDriveOne`, `setBias(ix, mV)`, `setThr(i, mV)`, `addG(i, gE, gI)`, `pulse(ix, mV)`, `setBackground(rateHz, ampMv)`, `reset`, plus a cumulative `spikeCount` array `[code] src/lifwasm.js:69-78`. We have `drive`, `fire`, `silence`, `advance`, `rate`. Missing on our side:
   - Conductance injection, excitatory and inhibitory, on top of synaptic input. This is how the endogenous module and the hormone drives act.
   - A per-neuron threshold offset. Used for Kenyon cells, neuromodulation and ablation.
   - A cumulative spike counter. Each reader keeps its own last count, so several readers with different windows (40 ms motor filter, 150 ms telemetry, 2 s [[octopamine]] filter, single-spike event detection) share one array. Our `rate()` is "mean over the last `advance`", which cannot detect "4 spikes in 50 ms" at a 20 ms tick and forces one window on everyone.
   - `reset`, a seed, and background events.
7. **`silence` must stop spikes, not only synapses.** Their first ablation zeroed outgoing synapses; a "headless" fly kept walking because the readout reads descending-neuron rates directly and something was still driving them. Ablation now raises the threshold to 1e6 `[claim] docs/44-walking-compiler.md:57, 212`, `docs/46-cord-ir.md:122`. Our `Brain.silence` docstring says "zero every connection to and from a population"; a silenced population that is also externally driven would still be read.
8. **Lifecycle.** Several flies share one read-only graph (about 86 MB) with a private state block each (about 12 MB), up to 12 `[code] src/brainsetup.js:8-28`, `src/lifwasm.js:8-9`. `FlyAgent.dispose()` exists because 76 undisposed agents exhausted the heap `[code] src/sim/fly.js:67-76`. Worker messages: `run`, `pause`, `speed`, `env`, `mode`, `scaffolds`, `stimulate` (arbitrary indices at a rate) `[code] src/sim/fly.worker.js:31-43`. Knockouts as options (`neuromod.block: 'OA' | 'AKHR' | 'InR'`). No checkpointing or replay.
9. **Telemetry.** Named neuron groups with left and right rates, smoothed with a 150 ms time constant, shared by the worker and the page so both agree on membership `[code] src/sim/groups.js:6-58`. A behaviour label per tick (`walking`, `grooming`, `escape jump`, ...) `[code] src/sim/fly.js:248-261`.
10. **A ledger of everything that is not the connectome.** See Design ideas. For a toolkit that must "stay faithful to fly biology", this is the most transferable idea in the repository.

### Misunderstandings

1. **Throttle from leg motor pools is probably reading the cord's own idle, not a command.** Our `WALK` action reads `LEG_MOTOR` for throttle (`core.py:405-413`, research doc section 7). Lulzx's measurements say motor-neuron activity in this model class is dominated by intrinsic cord activity:
   - The wing power pool takes 90.4% of its drive from cord interneurons and 8.6% from all descending neurons together; it sits at about 100 Hz walking or flying `[claim] docs/20-roadmap.md:63-124`.
   - The 350 motor neurons with no muscle fire at 21.4 Hz, the 465 the body can read at 21.9 Hz `[claim] docs/20-roadmap.md:355-372`.
   - Driving the legs from their motor neurons, the fly is upright 3% of the assay `[claim] docs/44-walking-compiler.md:82`.
   - In the middle and hind legs one antagonist of each pair is held silent, so a pool mean reports a posture, not a drive `[claim] docs/50-cord-cell-types.md:82-89`.
   - Averaging a whole leg cancels flexors against extensors (webgpu-fly makes the same point in a code comment, `webgpu-fly/src/main.ts`, "`legs` above averages a leg's ~60 MNs into one number, which cancels every flexor against its extensor").
   
   Lulzx reads forward drive from descending neurons only. The Strandbeest observation that "most of the forward drive read by the robot's throttle came from [the self-sustaining] state" (research doc 5.2) fits the same picture. Recommendation: make descending neurons the default throttle readout and keep leg pools for display.
2. **Forward walking is a weighted set, and visually driven descending neurons must be down-weighted.** Forward = [[DNg100]], [[DNg97]], [[DNp09]] at weight 1; DNa05, DNa07, DNp26, DNg25 at 0.2; [[DNa01]], [[DNa02]] at 0.1 `[code] src/sim/motor.js:14`. Reason given: DNa05, DNp26 and DNa07 fire at 15 to 55 Hz from vision alone, and at weight 0.7 "kept the fly walking during every pause" `[claim] docs/12-motor.md:37-38`. Our prototype lists only [[DNp09]] for forward.
3. **[[DNp09]] is also a steering neuron and is left-right unbalanced.** It is in the turn set at weight 0.5 `[code] src/sim/motor.js:16`, and the endogenous module refuses to drive it because the left [[DNp09]] gets about twice the inhibitory conductance of the right, so driving it made the fly circle `[claim] docs/23-behaviour.md:41-42`.
4. **Standing left-right asymmetry: same remedy as Strandbeest, opposite sign.** Lulzx: the right [[DNa02]] and [[DNp09]] get more tonic excitation, the fly circled right, fixed by subtracting a 4 s running mean of the turn signal `[code] src/sim/scaffold/plugins/steeringAdapt.js:23`, `[claim] docs/12-motor.md:40-41`. The research doc (section 7) records a left bias through T4/T5. Both converge on a 4 to 5 s baseline for turn. Lulzx applies a slow baseline only to turn and to the takeoff trigger; forward uses an absolute 4 Hz threshold.
5. **The Giant Fiber is not a rate channel here.** In the fitted model the Giant Fiber fires 1.9 spikes per neuron to a loom and 0 to translation, against a literature target of 1 to 3 `[claim] docs/07-calibration.md:48, 58-60`. Research doc 5.6 quotes about 300 Hz from Strandbeest, which injects up to 30 mV straight into [[LPLC2]] and [[LC4]]; Lulzx drives the optic lobe through flyvis. The detector is a spike count, not a rate threshold (see Details). Escape is also unreliable: 2 of 10 looms `[claim] docs/19-limitations.md:72-74`.
6. **Unknown transmitter as excitatory is reported as harmful.** Sign table: unknown 0, [[acetylcholine]] +1, [[GABA]] −1, [[glutamate]] −1, [[dopamine]] +1, [[serotonin]] +1, [[octopamine]] +1, [[histamine]] −1 `[code] src/lif.js:5`. The 3,602 neurons without a consensus call get a graded sign, P(ACh + monoamines) − P([[GABA]] + Glu + [[histamine]]), from per-synapse predictions `[claim] docs/05-brain-model.md:21`; the array is loaded from `public/data/ntsign.bin` and passed as `preSign` `[code] src/brainmodel.js:42-43`. "Unknown transmitter treated as excitatory: spread odour activity to every antennal lobe glomerulus" is listed under tried and dropped `[claim] docs/05-brain-model.md:34`. Research doc 4.3 treats "no prediction → excitatory" as the Shiu policy.
7. **[[lLN1_bc]]: the two projects disagree.** Strandbeest flips [[lLN1_bc]] to inhibitory (`core.py:108-111`). Lulzx states it is cholinergic by ground truth, about 200,000 synapses onto projection neurons, and accepts the resulting bleed `[claim] PLAN.md:104-106`. Its fixes are elsewhere: antennal-lobe local-neuron output gain ×8 (`classGain {ALLN: 8}`) and presynaptic inhibition of receptor terminals `[claim] docs/20-roadmap.md:159-290`. I cannot settle this from these repositories; it needs the neurotransmitter ground-truth table (research doc 3.3).
8. **Adaptation as the resting-state fix is contradicted, in the same direction Strandbeest saw.** "Spike-frequency adaptation and short-term depression: stabilised activity but killed the sugar-to-proboscis pathway" `[claim] docs/05-brain-model.md:32-33`. The fit drove adaptation to 0.072 mV per spike (effectively off); forcing it on costs 0.216 of the benchmark score and refitting recovers 9% of that `[claim] docs/31-ablation-ladder.md:64, 170`. Our `Model.adaptation` option should not be presented as a remedy.
9. **Research doc 5.2 ("silent at 0 Hz without input") does not describe this model.** Lulzx never runs with zero input: receptor neurons get 6 Hz spontaneous drive and lamina cells a tonic bias. Its problem is the opposite one, parts of the network idling too hot. See Details, resting state.
10. **Population selectors in `core.py` that would select nothing or the wrong thing** `[data] public/data/meta.json`, `[code] scripts/prep_bodymap.py`:
    - `JO-CE` is not a cell type. Johnston's organ types are `JO-CA1`, `JO-CA2`, `JO-CL`, `JO-CM` (68 cells), `JO-ED1`, `JO-ED2_a/b/c`, `JO-EV1..6` (267 cells), `JO-A*`, `JO-B*`, `JO-F*` and others. Lulzx selects wind and gravity cells as type starting `JO-` with `subclass` containing `wind_gravity`: 228 left, 247 right.
    - `LC10c` has 0 cells; the types are `LC10c-1` (130) and `LC10c-2` (125). [[LC10d]] has 214, [[LC10a]] 275.
    - [[LLPC1]] has 285 cells in this build; `core.py:58` says 72.
    - `superclass = motor` does not exist. The values are `vnc_motor` (708) and `cb_motor` (107), total 815.
    - [[MDN]] is 4 cells. [[DNp01]], [[DNa02]], [[DNp09]], [[MN9]] are 2 each, as assumed.
    - Lulzx has the same bug in its own code: `DN_ROLES` lists `DNg25` and `DNg12`, which match 0 cells by exact name (`DNg12` is split into `DNg12_a..h`, 42 cells), and `Motor.byType` does not complain `[code] src/sim/motor.js:14, 17, 93`. Their later selector code throws on an empty match for exactly this reason (Design ideas).
11. **Sensory drive as millivolts versus rate.** Every sense in Lulzx is a Poisson rate on sensory neurons, and the neuron itself is the Poisson source (forced spike with probability rate × dt, refractory respected) `[code] src/wasm/lif.c:50-52`. Synapses onto sensory neurons are deleted `[code] src/lifwasm.js:25-31`. Our prototype drives vision, tilt and leg speed in mV. In their conductance-based model a held bias is state dependent: 9 mV on a descending neuron moved it about 2 mV `[claim] docs/23-behaviour.md:28-29`, and 10, 20, 40 mV on [[DNg100]] gave 2.5, 4.5, 28 Hz on the real wiring against 100 to 150 Hz on a shuffled one `[claim] docs/44-walking-compiler.md:214`. Under plain Shiu (current-based) mV is better behaved, but the lesson is to report the achieved rate of any driven population.
12. **Tick size.** Lulzx's control tick is 1 ms: senses, two 0.5 ms brain steps, motor decode, five 0.2 ms physics steps. Vision is the only slow input (20 ms). Our 20 ms tick with 0.1 ms substeps is a different point; nothing here validates 0.5 ms against 0.1 ms. I found no comparison in the repository.
13. **Research doc 3.1 guess confirmed.** "165,122 neurons and 10.5 million connections, appears to drop connections below 3 contacts": the neuron filter is `status == 'Traced'`, the edge filter is weight ≥ 3, giving 10,511,038 edges `[code] scripts/prep_graph.py:4, 8, 34`, `[data] public/data/meta.json`. The model then zeroes edges below `minSyn` (6 in the shipped parameters) at graph-build time.

### Details

#### Graph build and annotation columns

- Files: `body-annotations-male-cns-v1.0-minconf-0.5.feather`, `body-neurotransmitters-male-cns-v1.0.feather` (columns `body`, `consensus_nt`), `connectome-weights-...feather` (columns `body_pre`, `body_post`, `weight`) `[code] scripts/prep_graph.py:7-33`. Also the per-synapse transmitter file for graded signs and the neuPrint neuron table for volume (`size`) `[claim] docs/03-data-pipeline.md:12-13`.
- Annotation columns used: `status`, `bodyId`, `superclass`, `class`, `subclass`, `type`, `instance`, `somaSide`, `rootSide`, `entryNerve`, `somaLocation` `[code] scripts/prep_graph.py`, `scripts/prep_bodymap.py:7-10`.
- Side: `somaSide` if L or R, else `rootSide` `[code] scripts/prep_bodymap.py:9`. 16,080 of 165,122 neurons have no L/R `somaSide`, 392 are midline `[data] public/data/neurons.bin`. Sensory neurons mostly need the `rootSide` fallback.
- Superclass counts `[data]`: `ol_intrinsic` 89,390; `cb_intrinsic` 32,160; `vnc_intrinsic` 13,151; `visual_projection` 9,201; `vnc_sensory` 6,365; `cb_sensory` 4,868; `ol_sensory` 4,114; `ascending_neuron` 1,846; `descending_neuron` 1,314; `vnc_motor` 708; `visual_centrifugal` 563; `sensory_ascending` 537; `unknown` 516; `cb_motor` 107.
- Transmitter counts `[data]`: [[acetylcholine]] 103,718; [[glutamate]] 29,296; [[GABA]] 22,055; [[histamine]] 5,910; unknown 3,602; [[dopamine]] 392; [[octopamine]] 101; [[serotonin]] 48.

#### Model and parameters (differences from Shiu)

- Kernel defaults: dt 0.5 ms, rest −52, threshold −45, reset −52, tau_m 20 ms, tau_syn 5 ms, refractory 2.2 ms, delay 1.8 ms, weight 0.275 `[code] src/lif.js:7-8`.
- Shipped overrides `[code] public/data/brain_params.json:2-12`: conductance-based synapses on; `wSyn` 0.562; size exponent 0.572; Kenyon-cell threshold +7.319 mV (so 14.3 mV above rest, against Strandbeest's 21.5); inhibitory weight gain 0.577; inhibitory reversal −69.08 mV; `minSyn` 6; adaptation 0.072 mV per spike (tau 100 ms); refractory 3.682 ms; lamina bias 2.86 mV; depression off.
- Current-based update: `v += (vRest − v + gE + gI + bias) × dt/tau_m`; `g *= exp(−dt/tau_syn)`; a spike adds `count × scale × sign × wSyn` to g `[code] src/wasm/lif.c:64-71, 36-43`. This matches the form in research doc 4.2. Conductance-based update: `v += (vRest − v + gE × (E_exc − v)/(E_exc − vRest) + gI × (v − E_inh)/(vRest − E_inh) + bias) × dt/tau_m`, with E_exc 0 mV, so a weight still means "PSP at rest" `[code] src/wasm/lif.c:55-63`, `src/lif.js:13, 64`.
- Input during the refractory period is not dropped: g keeps accumulating and decaying, only v is clamped `[code] src/wasm/lif.c:57-62`. Research doc 4.2 says some reimplementations drop it.
- Threshold test is `v >= vThresh + adapt + thr` `[code] src/wasm/lif.c:75`.
- Delay: ring of `round(delay/dt) + 1` = 5 slots, so 4 steps = 2.0 ms at dt 0.5 `[code] src/lifwasm.js:39`, `src/wasm/lif.c:45, 78`.
- Per-neuron input scale: `min(boostCap = 1, (volume / regional median volume)^−alpha)` with the ratio clamped to [1/20, 20]; regions are optic lobe, central brain, nerve cord `[code] src/brainmodel.js:13-16`. Because of `boostCap: 1`, large neurons are weakened and small ones are not boosted.
- Sensory neurons (superclass contains "sensory", plus every flyvis-mapped neuron) receive no synapses `[code] src/brainmodel.js:16`, `src/brainsetup.js:17`, `src/lifwasm.js:30`. This deletes 51,958 connections onto olfactory receptor neurons, 97.8% of the inhibitory ones being local-neuron to receptor, and 1.5 M synapses overall `[claim] docs/20-roadmap.md` (M3).
- Lamina cells L1 to L5 get a constant bias; Kenyon cells (class `Kenyon_Cell`) a raised threshold `[code] src/brainmodel.js:22-29`.
- Optional per-type and per-class output gains (`typeGain`, `classGain`), and a per-neuron lognormal gain to make "individuals" `[code] src/brainmodel.js:55-99`.
- Calibration: cross-entropy search, 20 generations × 24, over nine global parameters against 17 weighted benchmark terms `[claim] docs/07-calibration.md:6-24`, weights at `[code] scripts/calib_eval.mjs:226`. The authors document three occasions when the objective was scoring an artefact; after the last repair the quoted 0.794 became 0.697, and the shipped parameters were not refitted `[claim] docs/07-calibration.md:84-110`. Treat the fitted values as one point in a degenerate space, which the docs say themselves ("the objective cannot tell the two flies apart").
- Ablation ladder, score change on their benchmark `[claim] docs/31-ablation-ladder.md:52-72`: binarised weights −0.459; depression on −0.410; shuffled weights −0.392; no size scaling −0.327; current-based synapses −0.325 (79% recovered by refit); all-excitatory −0.272; no refractory −0.243; adaptation on −0.216; no delay −0.091; no neuromodulation −0.070 (100% recovered by refit); minSyn 1 −0.037.

#### The sensorimotor loop and timing

Order within one 1 ms tick `[code] src/sim/fly.js:140-230`:

1. Read body state from MuJoCo (positions, joint angles and velocities, gyro, velocimeter, claw touch and load sensors). Body contacts are scanned every 10 ms.
2. `senses.update` recomputes every sensory rate (1 ms).
3. Vision: flyvis every 20 ms; the simple photoreceptor eye every 10 ms if flyvis is absent. Eye rates are held between updates.
4. Clear last tick's drive, update neuromodulation, run the endogenous module (which injects conductance), then set the new Poisson rates.
5. Two brain steps of 0.5 ms.
6. Giant Fiber to [[TTMn]] electrical synapse (20 units of excitatory conductance on [[TTMn]] per new Giant Fiber spike) `[code] src/sim/scaffold/plugins/gfGap.js:18-23`.
7. `motor.readBrain`: per-neuron rate filter, time constant 40 ms `[code] src/sim/motor.js:108-112`.
8. Reafference cancel, escape gate, `motor.apply` writes actuator controls.
9. Physics: `round(0.001 / timestep)` MuJoCo steps. The timestep is rewritten from 0.1 to 0.2 ms, so five steps `[code] src/sim/world.js:66`, `src/sim/fly.js:22, 227`. (The header comment at `src/sim/fly.js:4` still says ten 0.1 ms steps.)

Synchronisation is strict lockstep inside one worker per fly. Wall-clock pacing is outside: the worker accumulates owed simulated milliseconds (`simAhead += min(100, elapsed) × speed`), runs at most 8 ticks or 8 ms of wall time per loop turn, and caps the debt at 50 ms, so a slow machine runs slower than real time instead of skipping `[code] src/sim/fly.worker.js:60-74`. This is one answer to research doc open question 7.

Sensory encoders. All rates in Hz, all Poisson. `H(c, k, n) = c^n / (c^n + k^n)`, default k 0.3, n 1.5. `[code] src/sim/senses.js` unless noted; selection in `scripts/prep_bodymap.py:61-93`; counts `[data] public/data/bodymap.json`.

| Sense | Neurons (selection; count) | Signal |
|---|---|---|
| Smell | `class == olfactory`, grouped by `type` (`ORN_<glomerulus>`), per antenna; unknown side goes to both; 53 types, 106 channels | 6 + 150 × H(c × sensitivity, 0.25, 1.4) × gain, gain = 600 / (600 + sum of evoked rates on that antenna). Odour table at `senses.js:5-12`, e.g. vinegar: DM1 1.0, DP1m 0.9, DM4 0.8, VA2 0.7; CO2: V; geosmin: DA2; pheromone: DA1, VA1v, VA1d |
| Labellar taste | types [[LB3b]], [[LB3c]] sugar (11 + 23 = 34); [[LB3a]] water (17); [[LB3d]] salt (26); LB1a-d bitter (38) | sugar 180 × H(sugar × sugarGain, 0.2); water 120 × H; bitter 180 × H(bitter × bitterGain, 0.2); only when the labellum is within 0.65 mm of the floor. Salt is never driven |
| Taste pegs | [[dorsal_tpGRN]] (10), [[claw_tpGRN]] (50) | sugar 150 × H, only with the proboscis out |
| Leg taste | `class == gustatory`, `entryNerve` ProLN/MesoLN/MetaLN; [[LgLG3]], [[LgLG4]], [[LgAG2]] sugar; [[LgAG1]] bitter; [[LgLG1a]]/1b/2/5-8 pheromone | 150 × H(...) on claw contact; pheromone 120 within 1.8 mm of another fly |
| Tarsal touch | `class == mechanosensory_tactile` per leg nerve (115 to 428 per leg); every 4th cell counts as tarsal | burst variable set to 1 on contact onset or offset, decays with 15 ms; rate 180 × burst × (1 − 0.85 × stepping) |
| [[leg proprioception\|Leg proprioception]] | `class == mechanosensory_proprioceptive`, `subclass` contains `chordotonal` (13 to 100 per leg, 392 total), `hair plate` (0 to 18), `campaniform` (2 per leg) | Gaussian population code over joint angle: cell k of n prefers (k + 0.5)/n of the range, rate 120 × exp(−(x − pref)² / (2 × 0.25²)), cells below 5 Hz off. Chordotonal codes the tibia angle over [−1.35, 1.3] rad, hair plates the coxa over [−0.3, 1.7]. Campaniform: min(200, 3000 × tarsal load) |
| Body bristles | tactile, `entryNerve` in ADMN, PDMN, DMetaN (329 L, 326 R) | 150 on body contact with anything but the floor |
| Obstacle touch | Johnston's organ wind/gravity cells (228 L, 247 R) and the non-tarsal 3/4 of front-leg bristles | 120 and 150 when an antenna tip or front claw is within reach of a wall |
| Wind | same Johnston's organ cells | min(150, 20 × air speed relative to the fly, cm/s) above 0.5 |
| Halteres | proprioceptive with `entryNerve == DMetaN` (197 L, 199 R) | min(200, 10 × angular speed, rad/s) above 2, same on both sides, unsigned |
| Heat | `class == thermosensory` (12 L, 13 R) | 200 × heat (0 to 1) |
| Photoreceptors | type matches `^R[1-8]` (1,733 L, 2,374 R) | max(0, min(250, 40 + 90 × (ln(1e-3 + L) − adapt))), adapt follows log luminance with a 300 ms time constant |
| Small object (other fly) | [[LC10a]] and [[LC10d]] by side | min(140, 200 × angular radius in rad) on every 4th cell, if the object is within ±2.2 rad of straight ahead `[code] src/sim/scaffold/plugins/lc10Channel.js:18-30` |

Notes on the table:
- No sense encodes gravity or tilt. The Johnston's organ wind/gravity cells are used for wind and for antennal touch only.
- The proprioceptive population code is by cell index within the selected list, not by any anatomical tuning. It is a placeholder.
- The left-right counts of chordotonal cells in T1 are 23 and 13, and hair plates are missing on T1 right, so the annotation is not symmetric.
- Their sensory screen reports: "wind on the antennae and hind-leg touch drive the moonwalker neuron"; "many odours drive steering neurons [[DNa01]] and [[DNa02]]"; "forward-walking neurons are driven mostly through visual inputs" `[claim] docs/17-experiments.md` (Sensory screen findings). If that holds, our tilt channel, which drives Johnston's organ cells, may command reverse through MDN.

Motor decoders `[code] src/sim/motor.js:108-156`:

- Rate per neuron: exponential filter of spike-count differences, tau 40 ms.
- `fwd` = weighted mean rate of the forward set; `back` = mean rate of MDN; `net = fwd − 2 × back`.
- Speed: if `net > 4 Hz`, `v = 1 − exp(−(net − 4)/12)`; else if `back > 4 Hz`, `v = −0.35 × (1 − exp(−(back − 4)/12))`; else 0. Grooming forces v to 0.
- Turn: left weighted mean minus right weighted mean of [[DNa02]] (1.0), [[DNa01]] (0.6), [[DNp09]] (0.5); filtered with tau 150 ms (50 ms in flight); minus a 4 s running baseline; divided by 25 Hz; clamped to ±0.6. Positive turn means the left-side neurons fire more and the fly turns left (ipsilateral steering).
- Grooming: mean rate / 40 > 0.5 and greater than 1.5 × forward.
- Courtship level: 0.5 × max(0, [[pIP10]] − 5)/4 + 0.5 × max(0, [[DNp13]] − 12)/8, clamped to [0, 1].
- Escape event `[code] src/sim/scaffold/plugins/escapeJump.js:32-34`: at least 4 Giant Fiber spikes (both cells pooled) within 50 ms; or takeoff rate (mean of [[DNp02]], [[DNp04]]) above 70 Hz and above 3 × its own baseline (tau 3000 ms, initialised at 20 Hz). (`PLAN.md:88` says 3 spikes; the code says 4.)
- Feeding: 1 − exp(−rate × ln 2 / 17 Hz) on the pump pool `[code] src/sim/motor.js:202`.
- Baseline rates worth knowing: forward set idles at 7.5 Hz and drops to 4.3 Hz with leg sugar; [[MN9]] idles at 26.6 Hz with no tastant `[code/claim] public/data/brain_params.json` (`_benchmarks`), `docs/07-calibration.md:41, 79-80`.
- What the readout is worth: the scheduler decides on walk bouts with a 2370 ms median; read off the motor command the same runs walk in 240 ms bouts `[claim] docs/19-limitations.md:85-89`.

#### flyvis to connectome neurons

- Model: flyvis `flow/0000/000`, 45,669 nodes, 65 cell types, 721 hex columns per eye, 1.5 M synapses; update `v += dt/max(tau, dt) × (−v + bias + Σ w × relu(v_pre) + input)` at dt 20 ms `[code] src/wasm/lif.c:86-93`, `src/flyvis.js:13, 30`. Ported weights match PyTorch to 2e-6 `[claim] docs/11-vision.md:10`.
- Input: 721 rays per eye from the head, luminance 0 to 1 from surface albedo, the same value written to R1 to R8 of each column `[code] src/sim/vision.js:46-59`, `src/flyvis.js:21`. The model is settled for 50 steps on the first scene, and resting activity is measured after 150 steps of uniform grey (0.5) `[code] src/sim/vision.js:32-45`.
- Column matching `[code] scripts/prep_flyvis_map.py`:
  1. Photoreceptor viewing directions: fit a sphere to each eye's lamina entry points (most lateral skeleton point), take the outward normal, rescale to azimuth −10° to 165°, elevation −60° to 70° `[code] scripts/prep_bodymap.py:103-143`.
  2. Propagate directions for 8 passes as the synapse-weighted mean of partners' directions, in both edge directions, over same-side edges with weight ≥ 3 between neurons of flyvis types.
  3. Rescale each type to the lattice field (percentiles 1 to 99), convert to hex coordinates with azimuth = ±(77.5 − 5.83 × v) degrees and elevation = 5.0 − 4.3 × (u + v/2), and match to the flyvis node of the same type at that (u, v). Types with fewer than 100 directed cells per side are skipped (CT1, for example).
- Result `[data] public/vision/flyvis_map.json`: 30,946 neurons left and 31,211 right, 47 and 48 types, including L1-L5, [[Mi1]]/4/9, Tm1/2/3/4/9, T4a-d, T5a-d (about 830 to 890 each per side), C2, C3, T1, T2, T3, TmY. About 410 of 721 columns are used `[claim] docs/11-vision.md:22-23`.
- Graded to spiking `[code] src/sim/vision.js:61-73`: `a = v − v_rest`; if `a > 0.02`, Poisson rate = min(200, gain × a) Hz, else 0. Gain 150 Hz per unit of flyvis activity `[code] src/sim/fly.worker.js:23`. Only positive deviations from the grey-field rest are transmitted; hyperpolarisation is discarded. Mapped neurons are marked sensory, so their connectome inputs are cut and "the optic lobe is not computed twice".
- Gain 250 made looming escape reliable but gave frequent false escapes while walking `[claim] docs/11-vision.md:35`.
- What flyvis does not cover: visual projection neurons (LC, LPLC, LPTC) and everything downstream are the spiking connectome. Small objects are not resolved, hence the separate LC10 channel. With a photoreceptor-only eye the lamina relay is "silent by construction" `[claim] docs/25-neuromodulation.md:83-87`, which agrees with research doc 5.1.
- A differentiable version of the coupling exists (`src/visdiff.js`, soft rectifier) but the shipped one is the hard threshold.

#### Endogenous-activity module

- What it is: a rule-based state machine that injects synaptic conductance into named descending neurons every millisecond. It never writes actuators, so its commands pass through the same readout as everything else and sensory inhibition can still veto them `[code] src/sim/intrinsic.js:1-18, 103-118`.
- Why conductance: "the embodied brain holds these DNs in a high-conductance state (inhibition about 3 × the leak) where an injected current is shunted" `[code comment] src/sim/intrinsic.js:9-10`.
- Targets `[code] src/sim/intrinsic.js:21, 52`: forward [[DNg100]], [[DNg97]]; turn [[DNa02]], [[DNa01]] on one side; groom DNg07, DNg08, DNg12; back MDN; brake (inhibitory) on the whole forward set; takeoff [[DNp02]], [[DNp04]]; feed [[MN9]] plus pump motor neurons.
- Units: `brain.pulse(ix, B × dt)` adds B per ms to gE; with a 5 ms synaptic decay the steady state is about 5.5 × B `[code] src/sim/intrinsic.js:26, 115`.
- Parameters `[code] src/sim/intrinsic.js:22-46`: walk bouts lognormal, median 2.2 s, log-sd 0.9; stop bouts 1.4 s, 0.9; groom bouts 2.5 s, 0.4, probability 0.2 per pause; forward drive 12 with a slow Ornstein-Uhlenbeck jitter (fraction 0.25, tau 800 ms); saccades 0.7/s walking, 0.3/s standing, 120 to 260 ms, turn drive 10, direction alternates with probability 0.65; stop brake 6, feed brake 16, feed drive 10; back-off 350 ms at drive 14; takeoff probability 0.1 per bout end at drive 20; local search 12 s with 3 × saccade rate.
- Arousal (0 to 1, from [[octopamine]] or energy deficit) scales walk bouts × (1 + 1.5a), stop bouts × (1 − 0.6a), forward drive + 0.25a `[code] src/sim/scaffold/plugins/boutScheduler.js:30-32`, `src/sim/intrinsic.js:106`.
- Stated biological basis: it "stands in for those unmodelled central inputs (octopaminergic arousal, action selection)"; bout statistics from Maye et al. 2007, Geurten et al. 2014, Brembs 2011; it is called supplied machinery throughout `[claim] src/sim/intrinsic.js:1-8`, `docs/23-behaviour.md`. The authors do not claim a circuit basis. Each rule is a named plugin with an off switch.
- Its measured weight: with every plugin off the composite behaviour score is 0.12 against 0.62 with all on `[claim] docs/37-scaffold-ledger.md:96`. The scheduler's bout lengths carry no information about the individual brain (correlation 0.00 across simulated individuals) `[claim] docs/20-roadmap.md:410-482`.
- Relevance to research doc 5.2: this module is not a resting-state fix. It does not change network dynamics; it decides when to walk and overrides the network's idle with strong drive and an active brake.

#### Neuromodulation module

`[code] src/sim/neuromod.js` throughout.

- Transmitters: [[octopamine]] only. [[dopamine|Dopamine]] and [[serotonin]] remain fast excitatory. [[octopamine|Octopamine]] cells are selected by type name `^OA-` (37 cells `[data]`), not by predicted transmitter (101 cells have an [[octopamine]] consensus call).
- Chain: energy (0 to 1) → AKH = sigmoid(−energy; half 0.4, width 0.15), tau 5 s → excitatory conductance 3 per ms on OA-VUMa and OA-VPM cells (17 cells; the choice of types is an assumption). The 16 insulin-producing cells (type [[IPC]]) get conductance 4 × sigmoid(energy); insulin level follows their rate (tau 10 s) and inhibits the same [[octopamine]] cells with conductance 1 per ms. Walking or flying adds conductance 6 to OA-AL2i and OA-ASM cells (optic lobe).
- [[octopamine|Octopamine]] cells' fast synapses are removed from the graph (sign set to 0) `[code] src/brainmodel.js:33-41`.
- Release per cell = its firing rate low-passed with tau 2 s, updated every 10 ms. Every 50 ms, exposure per target x = Σ (synapse count × release) over [[octopamine]] inputs with count ≥ `minSyn`; threshold shift = −2 mV × x / (x + 400). 37 [[octopamine]] neurons, 12,851 targets `[claim] docs/25-neuromodulation.md:20-21`.
- The [[octopamine]] cells and insulin cells get a slow after-hyperpolarisation (threshold +0.5 mV per Hz of their own 2 s rate) and individually calibrated resting thresholds, because otherwise they "switch between silence and 100 Hz" and ran at 100 to 200 Hz in the embodied network `[code comment] src/sim/neuromod.js:18-23`.
- Timescales: 2 s (release), 5 s (AKH), 10 s (insulin), threshold update every 50 ms.
- Alternatives implemented as `oaMode`: `thrField` (shipped), `synFast` (keep fast synapses), `gainField` (multiply outgoing gain of typed sets by up to 3), `thrTyped` (threshold shift on a listed set).
- Results `[claim] docs/25-neuromodulation.md:47-68`, `docs/40-oa-operators.md:59-73`: starvation raises [[octopamine]] cell rates from about 3 to 13 Hz. No postsynaptic operator makes starved flies walk more with the behavioural rule off (starved/fed walk fraction 0.85 to 1.09). The effect on behaviour comes from the bout rules reading the [[octopamine]] level. [[octopamine|Octopamine]] synapses land more on steering and backward neurons ([[DNa01]], [[DNa02]], MDN) than on [[DNg97]] and [[DNg100]]. Removing the module costs 0.070 on the benchmark and a refit recovers all of it.
- For us: a slow state variable that shifts thresholds of typed target sets is a cheap, well-defined kernel feature. Its measured behavioural effect in this model is close to nil.

#### The stable resting state (research doc 5.2)

- Lulzx's baseline is not silent. Benchmarks run with 6 Hz on all olfactory receptor neurons; at that baseline about 12,100 neurons are active, and activity after a 100 Hz sugar pulse returns below baseline (10,086) `[code] scripts/calib_eval.mjs:112-115, 220`, `[data] public/data/brain_params.json` (`baseActive`, `afterSugar`). The objective has explicit terms for this: `baseline = 1 − active/20000` and `offset = 1 − (after − base)/3000`. So with conductance-based synapses, `minSyn` 6, size scaling and weakened inhibition, they do not report the "stays lit after one stimulus" state.
- What they report instead is subsystems idling too hot:
  - Antennal lobe: 77 Hz per projection neuron at rest, against a few to twenty in the literature; "the lobe sustains itself once ignited"; cutting receptor input from the start silences it, throttling it afterwards does not `[claim] docs/20-roadmap.md:159-290`, `docs/19-limitations.md:9-18`.
  - [[MN9]] idles at 26.6 Hz, entirely olfactory in origin; 85% of its drive at rest arrives through one GNG120 neuron `[claim]` same.
  - Nerve cord: wing motor pools at about 100 Hz with nothing commanding them `[claim] docs/20-roadmap.md:63-124`.
  - [[octopamine|Octopamine]] neurons at 100 to 200 Hz until individually re-thresholded.
- Remedies tried:
  - Conductance-based synapses (kept; removing them costs 0.325).
  - Adaptation and depression (dropped; they kill sugar to [[MN9]]).
  - A firing-rate model of the whole nervous system after Pugliese et al.: "ignited to about 25,000 active neurons" `[claim] docs/05-brain-model.md:30-31`.
  - Presynaptic inhibition of receptor terminals (`preInh`: release divided by 1 + preInh × |gI|): lobe 77 → 67 Hz, 53 in the limit, because 605 of 2,639 receptor neurons get no local-neuron inhibition in v1.0 `[code] src/wasm/lif.c:19-24, 38`, `[claim]` roadmap M3.
  - Local-neuron output gain ×8 plus re-gained gustatory relay: [[MN9]] idle 0.52 Hz and a real tarsal response, but the odour-code terms fall by the same amount, so the composite score is unchanged `[claim]` roadmap M3.
  - Background synaptic events are implemented (N × rate × dt random excitatory kicks of fixed amplitude per step) but off by default `[code] src/wasm/lif.c:46-48`, `src/lifwasm.js:67-69`.
- Takeaway for our premise test: check per-subsystem idle rates (projection neurons, [[MN9]], motor pools, descending neurons), not only the global active count. And note which synapses a "sensory neurons are sources" rule deletes; it removes the antennal lobe's gain control.

#### Ventral nerve cord: what was tried and what it means for reading motor output

Chronology (all `[claim]`; kernels and instruments exist as code, I did not run them):

1. **Motor neurons drive the legs directly ("connectome" mode).** The fly falls: upright 3% of the time, 1.1 Hz lift rate, tripod index 0.04, against 8.2 Hz and 0.75 for the supplied generator `docs/44-walking-compiler.md:82`. One real-wiring member with stronger inhibition stands but shuffles; two weight-shuffled members also stand, so standing is not evidence of the wiring `:117`.
2. **Fitted readout on a frozen subgraph** (21,843 neurons: leg motor neurons plus two-hop ancestors; premotor spikes replayed). Per-neuron gains were fitted to reproduce the generator's joint commands. A degree-matched scramble fits 4 × better (held-out error 0.073 against 0.285). "The readout is a reservoir task" `docs/39-vnc-readout.md:46-63`.
3. **Cord-only ensembles, MaleCNS** (64 members × 6 perturbations): no leg rhythm; best periodicity 0.404 against 0.5 for a synthetic tripod `docs/46-cord-ir.md:172-176`. Silencing the descending command halves pool rates; ablating GABAergic hemilineages raises them.
4. **Second cord (BANC), 33,004 cells**: a left-right in-phase population oscillation at about 9 to 15 Hz, no gait. A claimed anti-phase state was retracted after an FFT bug was found `docs/47-cord-external.md`, `docs/48-cord-mechanisms.md:1-17`.
5. **Scramble control**: the in-phase oscillation survives degree-preserving scrambles at the same frequency, so it is "an excitatory-inhibitory population resonance of LIF cells with a 5 ms synapse, a 20 ms membrane and a 2 ms delay", not a pattern generator `docs/49-cord-scramble-alternation.md:76-82`.
6. **What the real wiring does add**: flexor and extensor pools of the coxa-trochanter joint are anticorrelated on the real cord and co-active on scrambles; this replicated five times `docs/49:84-90`, `docs/54-cord-within-half.md:44-45`. Inhibitory hemilineage 19A (with 16B) holds flexors down, 13A (with 13B, 21A) holds extensors down, and the two inhibit each other, 1.57 × denser than chance `docs/51-cord-drive.md:42-76`.
7. **Attempts to turn that into a rhythm, all failed** a pre-registered 10 s, two-seed test: uniform adaptation and rebound (doc 49); mechanisms restricted to excitatory premotor cells, graded release, tonic depolarisation (doc 50); adaptation and rebound in the inhibitory premotor cells (doc 51); slow adaptation with tau 100 to 1000 ms (doc 52); removing within-half inhibition (doc 54).
8. **Current conclusion** `docs/54-cord-within-half.md:139-161`: "The cord's flexor and extensor pools receive strongly opposed fluctuations whose memory is under about 50 ms." It is a fast switch, not a clock. The remaining untested route is correlated or tonic drive instead of independent Poisson drive per cell. Graded release as implemented silences the legs and needs recalibration. The positive control (the front-leg rhythm of Pugliese et al.) has not been reproduced.

What this means for a robot:

- No rhythm, phase or gait should be read from motor neurons in this model class. The research doc's advice (section 7, "high-level commands only") is confirmed with much stronger evidence, on two connectomes.
- A whole-leg or whole-side motor pool mean is not a clean drive signal: it mixes antagonists, and in middle and hind legs one antagonist is pinned off.
- If motor neurons are read at all, the wiring-specific quantity is the flexor-minus-extensor difference at one joint, and it must be integrated over at least 50 ms; 10 ms bins of a 5 to 11 cell pool are counting noise ("the dwell measure's counting-noise floor") `docs/54:63-79`.
- Descending command reaches mainly the front legs: under [[DNg100]] drive, both antagonists are live in T1 and rarely in T2 or T3 `docs/49:113-116`, `docs/50:82-89`.
- The one embodied observable that separated real from shuffled wiring was the descending walking command itself, read through the generator's cadence: 6.8 to 8.7 Hz on real members, 3.7 to 5.5 Hz on shuffled `docs/44-walking-compiler.md:143`.
- Timescales in use: 40 ms rate filter for commands, 150 ms for turn, 3 to 4 s for baselines.
- Descending-neuron dose response is not monotonic through their readout: [[DNg100]] at 28, 45, 125 Hz gave speed 0.38, 0.60, 0.48 cm/s `docs/44:219`.

#### Motor pools and joint commands

- Selection `[code] scripts/prep_bodymap.py:17-59`: motor neurons are `superclass in (vnc_motor, cb_motor)`. Group by (`subclass`, `type`, side). `subclass`: `fl`, `ml`, `hl` = front, middle, hind leg; `pm` proboscis; `am` antenna; `wm` wing; `nm` neck; `ad` abdominal; `hm` haltere; also `rm`, `xm`. For leg motor neurons the `type` is the muscle name.
- Muscle to joint table (direction +1 moves the flybody joint positive):

| `type` | Joint | Direction |
|---|---|---|
| `Tr extensor MN`, `Sternotrochanter MN`, `Tergotr. MN` | femur (trochanter) | +1 depression |
| `Tr flexor MN`, `Acc. tr flexor MN` | femur | −1 |
| `Ti extensor MN` | tibia | +1 |
| `Ti flexor MN`, `Acc. ti flexor MN` | tibia | −1 |
| `Tergopleural/Pleural promotor MN` | coxa | +1 promotion |
| `Pleural remotor/abductor MN` | coxa and coxa_abduct | −1, −1 |
| `Sternal adductor MN` | coxa_abduct | +1 |
| `Sternal anterior rotator MN` / `Sternal posterior rotator MN` | coxa_twist | +1 / −1 |
| `Fe reductor MN` | femur_twist | +1 |
| `Ta levator MN` / `Ta depressor MN` | tarsus | +1 / −1 |
| `ltm MN`, `ltm1-tibia MN`, `ltm2-femur MN` | tarsus2 (−1) and claw adhesion (+1) | grip |

- Pool sizes are small and uneven, e.g. front left: tibia flexor 5 + accessory 10 against tibia extensor 2; trochanter flexor 8 + 3 against extensor 2 + 2 + 4 `[data] public/data/bodymap.json`.
- Other pools: wing power = types matching `^(DLMn|DVMn)` (24); wing steering by `subclass == wm` and type lists (`b1 MN`, `b3 MN`, `iii3 MN` up; `i1 MN`, `i2 MN`, `b2 MN`, `iii1 MN` down); jump = [[TTMn]] (2); feeding pump = [[CEM]], `MNx01-05`, [[MN10]], [[MN11V]], [[MN13]] (26).
- Coverage: 170 muscle groups; 383 distinct neurons in them by my count from the file (the docs say 439), 465 reachable including wing, jump and pump per the docs; 350 motor neurons have no route to any actuator, mostly abdominal 214, neck 44, haltere 16 `[data]`, `[claim] docs/09-bodymap.md:29-35`.
- Rate to joint command, used only in "connectome" mode and for proboscis, labrum and antennae `[code] src/sim/motor.js:52-72, 127-133, 157-161`: per muscle group, mean filtered rate r; activation a = 1 − exp(−ln 2 × (r / f50)^n), with f50 = 25 Hz (main leg units), 60 Hz (accessory), 12 Hz (long tendon muscle), 17 Hz (proboscis and other), n = 1. Joint position target = rest + Σ over agonists a × (hi − rest) − Σ over antagonists a × (rest − lo), clamped to the actuator range. Claw adhesion = 0.6 + 0.4 × min(1, Σ a). The f50 values are stated to be estimates of ordering, not measurements.
- In the default mode the legs are driven by a fitted generator, not by motor neurons `[code] src/sim/scaffold/plugins/cpg.js`: each joint follows `amp × (off + a1 cos(φ + p1) + a2 cos(2φ + p2))`, tripod phases 0 and π, `amp = min(1, 1.5 |v|)`, frequency = base × (0.5 + 0.5 min(1, |v|)), coxa stride scaled by `1 ∓ turn` per side, pivot on the spot when |v| < 0.1 and |turn| > 0.25 (amplitude 0.55, inner legs at −0.7). Parameters fitted by CMA-ES to 100 FlySuite trajectories (9.5 Hz, 1.7 cm/s median in real flies) `[claim] docs/13-gait.md`. This is a usable reference for a "turn + speed → hexapod gait" adapter.

#### Reafference cancel (negative result)

A linear forward model predicts the loom pathway's drive ([[LC4]], [[LPLC2]], [[DNp02]], [[DNp04]], [[DNp01]]; 317 cells) from five filtered descending readouts and leg joint velocities, and subtracts it as a negative bias `[code] src/vision/cancel.js`. It explains a median 0.6% of per-target variance; wall false alarms fall from 8/10 to 2/10 but the gate could not be removed. "The reafferent drive is scene-dominated, not command-dominated"; self-motion noise rides [[LC4]], not [[LPLC2]] (correlation with takeoff rate 0.59 against −0.05) `[claim] docs/38-reafference.md:52-77`. For us: if looming is encoded from a camera, [[LPLC2]] is the cleaner channel and [[LC4]] is where self-motion leaks in.

#### Kernel design and speed

- Push design: only neurons that fired touch their outgoing rows; delayed spikes are stored as index lists in a ring of 5 slots × N ints; excitatory and inhibitory conductances are separate arrays; Poisson-driven neurons are a compact list; the membrane update is a branch-free loop over all N meant for SIMD; threshold detection is a separate scalar pass `[code] src/wasm/lif.c:30-80`. Built with `zig cc --target=wasm32-freestanding -O3 -msimd128`, about 10 KB `[claim] docs/06-wasm-kernel.md:6-10`.
- Weights are float32, pre-multiplied at build time by count × input scale × output gain × inhibitory gain; `wSyn × sign` is a per-presynaptic-neuron float read at delivery `[code] src/lifwasm.js:14-33`. Not the integer-weight scheme of research doc 11.3.
- Edges below `minSyn` or onto sensory neurons stay in the CSR with weight 0. In the cord work, dropping zero-weight edges (2.23 M of 3.18 M) gave byte-identical output and about 3 × speed `[claim] docs/49-cord-scramble-alternation.md:26-30`. Compact them at build time.
- The "active set" idea gave little: the JS kernel has an awake list with sleep conditions `[code] src/lif.js:41-45, 96-98`, but "about 120,000 neurons stay awake" in the embodied fly `[claim] docs/18-performance.md:11`. The WASM kernel dropped it. This weakens the corresponding item in research doc 11.3 once vision is connected.
- Measured `[claim]`: WASM is 2.5 × the JS kernel; kernel alone about 5,600 steps/s in WASM against 1,800 steps/s in WebGPU, but the GPU figure is on SwiftShader (software Vulkan), "not a real GPU" `docs/27-webgpu.md:94-97`. At 0.5 ms steps 5,600 steps/s is 2.8 × real time for the kernel alone, single thread. One embodied fly with vision and physics: about 0.2 × real time in the browser `docs/18-performance.md:4`; twelve flies: 0.04 to 0.07 × `docs/arena-performance.md:37-38`. flyvis costs 0.53 ms per 20 ms step. No measurement on a real GPU is recorded.
- WebGPU kernel `[code] src/lifgpu.js`, `[claim] docs/27-webgpu.md`. Points that transfer to wgpu:
  - WGSL has no float atomics, so conductances are `atomic<i32>` fixed point × 1024 and scattered with `atomicAdd`; decay writes back a truncated value each step. For flyvis they needed × 65,536 with rounding: at 1/4096 with truncation the error reached 0.027, "the kind of error that looks like a modelling difference and is not".
  - Default limit of 8 storage buffers per stage, so everything is packed into five bindings.
  - Seven dispatches per step; a single-thread `tick` dispatch advances ring head, RNG and background accumulator on the device, so 8 steps are encoded into one pass and submitted together.
  - Two race bugs they hit: clearing the ring count inside the scatter pass drops spikes when a late workgroup reads after an early one clears; a delta-apply stride not equal to the total thread count applied non-idempotent adds twice.
  - Host-to-device writes go through a delta list (index, kind, value), capacity 65,536, applied by the first dispatch of the next batch. Reads come back through a rotating staging buffer and lag by about one batch (a few ms); the 40 ms readout filter hides it, but spike-triggered host logic gains 1 to 4 ms of delay.
  - One read-only graph buffer (84 MB) shared by all brains on a device; per-brain state private.
  - Equivalence is only statistical: 10,298 WASM against 9,580 GPU spikes in the same 1000-step test, described as within RNG.
- Determinism lessons: the JS kernel uses `Math.random` (unseeded) `[code] src/lif.js:57, 88`; WASM uses a seeded xorshift per brain. A port in another language was held bit-identical to the WASM kernel, and that gate caught a one-step delay error that "cost 2% of the spikes and was invisible in every summary statistic" `[claim] docs/46-cord-ir.md:98-100`. In the embodied loop, a 1-ulp difference in a formula moved the behaviour score by 0.1; "±0.1 in score is the behavioural ladder's numerical noise floor" `[claim] docs/20-roadmap.md:336-346`.
- A known sharp edge: every WASM brain view sits in one shared memory, so two networks built in one expression exposed the same `spikeCount` array and a benchmark compared a run with itself `[claim] docs/07-calibration.md:112-118`.
- A differentiable version of the kernel with an adjoint over 165,122 per-neuron gains exists (`src/lifdiff.js`, `src/lifdiff_gpu.js`); I did not review it.

### Design ideas

1. **Scaffold registry and ledger** `[code] src/sim/scaffold/index.js`, `ledger.js`, `types.d.ts`. Every mechanism that is not the connectome is a plugin with `id`, `title`, a one-sentence falsifiable `claim` ("Without it, ..."), `files`, `defaultOn`, `params`, and a kill switch. Unknown ids throw at start-up. A manifest lists them all with live parameter values. A kill matrix (all on, all off, each off alone) produces a table: behaviour, graph-only score, with-scaffolds score, which scaffolds are required. Our decoders (baseline subtraction, dead band, reverse persistence), the camera encoder and any resting-state fix are scaffolds in this sense. `fly.describe()` could print this manifest, and `Evidence` could gain a "supplied, not connectome" value.
2. **Selectors as strings that fail loudly** `[code] src/exp/select.js`: `type:IN19B012`, `hemilineage:19B`, `superclass:vnc_intrinsic`, `class:...`, `regex:^IN13[AB]`, `muscle:T3`, `group:brain`, with `@left` / `@right`; "a selector that matches nothing throws, because an ablation of an empty set is the silent-zero failure this file exists to stop". Hemilineage is parsed from the type name with `^IN((?:\d{2}[AB]|XXX)(?:\.\d{2}[AB])*)\d+(?:_[a-z])?$`. Our `Population.select` is free text; adopt this grammar and the throw, and store the expected count so a dataset update that changes it is noticed.
3. **Edge rules**: (pre selector, post selector, `contra` | `ipsi` | `any`, factor), composed multiplicatively, throw if no edge matches `[code] src/exp/select.js:95-124`.
4. **Controls as a wiring axis**: `real`, `weightShuffle` (counts permuted over the real topology), `signFree` (all excitatory), plus degree-preserving and side-preserving target scrambles in the cord work. Their rule after being burned: a null arm always runs beside the real one under identical treatment. This is research doc 8.7 with more variants; add weight shuffle and a side-preserving scramble.
5. **Experiment spec as data** `[code] src/exp/specs/walk-from-cord.js`: ensemble axes over unmeasured parameters, named perturbations (`ablateType`, `scaleEdges`, `offPlugin`, `driveType`), observables, and a split rule. Perturbations are ranked by how they split the ensemble instead of fitting one parameter set.
6. **Report the achieved rate of driven populations** (`driveHz`), so a drive that never reaches threshold is visible `[claim] docs/44-walking-compiler.md:214-216`.
7. **Endogenous drive enters as conductance on descending neurons, never as actuator commands**, so it shares the readout path and can be vetoed by the network. If we add an "engagement" default (research doc open question 1), this is the least intrusive way.
8. **Instruments are unit-tested on synthetic signals with known answers** (synthetic tripod, hop, wave, tonic pool, counting noise), and every "found a rhythm" candidate is rerun for 10 s on two seeds against a rotated-trace surrogate before being believed. Two of their retractions (FFT without bit reversal; a 20 ms "dwell" that was the bin-noise floor) came from skipping this.
9. **Behavioural response battery graded by evidence** `[claim] docs/44-walking-compiler.md` (section S9; the code is `src/exp/responses.js`, which I did not open): rows marked `measured`, `qualitative`, `prediction`, `pending`, each with a comparator and a source; predictions are never counted as agreement. A model for our `Evidence` enum and for a validation suite beyond sugar → [[MN9]].
10. **Avoid**: scoring a composite of hand-weighted terms and fitting globals to it. Their own record is three repairs to the objective and a final statement that it cannot distinguish two qualitatively different flies. Also avoid letting a scripted module's own random draws count as a behavioural result.
11. **Avoid** exact-name type lookups without a non-empty check (their `DNg12` and `DNg25`).

---

## webgpu-fly

What it is: a browser game and demo. FlyWire FAFB brain (139,255 neurons, about 15.1 M aggregated edges) and Janelia MANC cord (23,188 neurons, 5.2 M edges) as two WebGPU LIF networks, joined by descending-neuron type name; flybody in MuJoCo/WASM; a hand-written tripod. Not MaleCNS. MIT. v0.1.0, with an unusually candid [[limitations|LIMITATIONS.md]]. Largely AI-assisted (it ships a `CLAUDE.md`). The neural simulation is real; almost everything that moves the body is scripted.

### Missed

1. **Replay as data**: a run is the list of (simulation step, key) stimulus events plus a seed, shareable as a URL; the neural cascade replays exactly, the body does not because physics substeps depend on display refresh `[claim] README.md` (Play section). For us: record stimulus events against tick numbers; exact replay then needs lockstep and a deterministic kernel.
2. **A shortcut inventory with an "honest mode" switch** `[claim] LIMITATIONS.md` section 8: fourteen rows, each naming what the shortcut substitutes for and where in the code. Same idea as Lulzx's ledger, as a document.

### Misunderstandings

1. **A gather (pull) kernel is the wrong design, and a naive Rust port does not rescue it.** Each neuron sums over all its incoming edges every step by testing a spike bit `[code] src/shaders/lif.wgsl:61-69`. Measured on an M2 Pro at dt = 1 ms: WebGPU 0.25 kHz, multicore Rust (rayon, same gather) 0.45 kHz, NEST 3.10 0.67 kHz `[claim] README.md` (How fast), [[limitations|LIMITATIONS.md]] section 1; bench code at `[code] tools/cpu-bench/src/main.rs`, `src/bench.ts`. That is 250 to 670 steps per second for 139 k neurons. Lulzx's push kernel reports about 5,600 steps per second single-threaded on a comparable-size graph. Research doc 11.4's estimate that "a vectorized, multithreaded Rust CPU kernel should reach real time" at 10,000 steps/s holds only for an event-driven design; this repository is the evidence for what the other design costs ("memory-bandwidth-bound, not compute-bound").
2. The Rust benchmark is itself a weak baseline: it allocates a spike-word vector per chunk per step and reduces them serially `[code] tools/cpu-bench/src/main.rs:114-172`. Do not read 0.45 kHz as a ceiling for Rust.
3. **Weight is not 0.275 mV.** With a two-state alpha synapse and no dt/tau factor on the input, they ship `wSyn = 0.005`, tuned until Kenyon-cell sparsity fell in the 5 to 15% band; "peak-matching gives way too hot a brain (73% KC)" `[code] src/simParams.ts:21-37`. Synapse shape and weight scale are coupled; a kernel that changes one must recalibrate the other.

### Details

- Update `[code] src/shaders/lif.wgsl:71-103`: `g_y = g_y × a + g_x; g_x = g_x × a + Σ w × spike_prev`, a = exp(−1/5) hard-coded for dt = 1 ms; `v = v_rest + exp(−dt/tau_m) × (v − v_rest) + g_y × w_syn + ext × ext_gain`; threshold `>=`; refractory round(2.2/1) = 2 steps; no synaptic delay beyond the one-step ping-pong; no Poisson input (external drive is a per-neuron value added to v each step, gain 2.0).
- Spikes are a packed bitset written with `atomicOr`; two buffers ping-pong; a second pipeline accumulates per-neuron counts on the GPU so a 20-step rate window needs one submit and one readback `[code] src/sim.ts` (`captureRollingRate`), `src/shaders/accumulate.wgsl`. Plain `step()` submits one command buffer and rewrites the uniform every step.
- Sign policy: [[acetylcholine]] +1, [[GABA]] and [[glutamate]] −1, [[dopamine]], [[serotonin]], [[octopamine]] and any prediction below 0.5 confidence → weight 0 `[code] tools/build_csr.py:67-70, 201-203`. In the cord, glutamatergic motor neurons are made excitatory `[code comment] tools/build_vnc.py:84-87`.
- MANC motor pools `[code] tools/build_vnc.py:159-224`: class contains "motor"; `subclass` `fl`/`ml`/`hl` → T1/T2/T3; side from `somaSide`; muscle from the `target` column, normalised (`ti_flexor`, `tr_extensor`, ...). 369 leg motor neurons. Same `fl`/`ml`/`hl` subclass convention as MaleCNS; in MaleCNS the muscle name is in `type`, in MANC it is in `target`.
- Antagonist readout `[code] src/main.ts` (`ANTAGONISTS`, `runRealSpine`): per leg and joint, (ext − flex)/(ext + flex), each side divided by its own cell count ("T1 has 14-15 tibia flexor MNs against 2 extensors ... otherwise the difference just reports pool size"). Pairs: tibia = `ti_extensor` vs `ti_flexor` + `acc_ti_flexor`; femur = `tr_extensor` + `sternotrochanter` vs `tr_flexor` + `acc_tr_flexor`; coxa twist = anterior vs posterior rotator. The jump muscle (`tergotr`) is excluded from walking pools on purpose. Lulzx's body map does include `Tergotr. MN` as a trochanter extensor.
- Brain to cord: mean rate of each of 7 descending types in the brain × 30 is written as external drive to the same-named cord neurons, 16 of 23,188 `[code] src/main.ts` (`runRealSpine`), `[claim] LIMITATIONS.md` section 8.
- What reaches the body: 369 leg motor neurons → six leg means → one magnitude and one turn bias; the forward/backward sign comes from a separate hand-wired 200-neuron "spine" `[code] src/vnc.ts`. Leg phase is `sin(t × 10 Hz)` `[claim] LIMITATIONS.md` section 8.
- The cord receives no sensory input (6,282 sensory neurons at zero), and the authors scope their own rhythm script accordingly: "Read such a result as 'this model does not oscillate,' never as 'MANC has no CPG.'" `[claim] LIMITATIONS.md` section 8.
- Vision: a 64 × 16 render drives all optic-lobe neurons of one hemisphere according to target side; the resulting descending asymmetry had the wrong sign for tracking within a 50 ms window, so the default is a hand-written `turn ∝ retinal angle` law `[code] src/vnc.ts:316-384`. A negative result for "drive the whole optic lobe and read left minus right".
- Body-port bugs worth knowing if we ever drive flybody `[claim] LIMITATIONS.md` section 4.1: flybody's actuator filter dynamics are applied in Python and are absent from the shipped MJCF; `world_zaxis` is the third row of `xmat`, not the third column; spawn height assumes a floor at z = 0.

### Design ideas

- Benchmark against a reference on the same machine and publish the loss (`tools/nest_bench.py`, `tools/cpu-bench/`). Their regression test asserts a permissive floor instead of the aspirational target `[code] tests/bench.spec.ts`.
- Guard compiled-in constants: `assertValidDt` throws if dt ≠ 1 ms because the shader hard-codes the synaptic decay `[code] src/simParams.ts:39-53`.
- Avoid: two connectomes from different animals joined by name through 16 neurons, and a readout that collapses to two scalars. The authors say so themselves.

---

## Across these repositories

Patterns in both:

- **Descending neurons carry the usable command; motor neurons do not.** Both projects end with a few named descending types setting speed and turn for a scripted tripod. Both tried or considered reading leg motor neurons and found a posture or an idle, not a gait. Lulzx's cord series (two connectomes, scramble controls, five mechanism screens) is the strongest evidence available to us that this model class produces no rhythm; webgpu-fly reaches the same place and warns that its own null is a property of the reduction.
- **If motor neurons are read, read antagonist differences per joint, normalised by pool size**, and integrate over 50 ms or more. Both projects arrived at this independently.
- **Supplied machinery dominates behaviour, and both projects inventory it.** Lulzx: graph-only score 0.12 against 0.62. webgpu-fly: fourteen shortcuts, ten outside the "honest" switch. A toolkit that claims biological fidelity should ship the inventory mechanism, not leave it to a README.
- **Left-right readouts are fragile.** Lulzx needs a 4 s baseline on turn because of standing asymmetry; webgpu-fly's optic-to-descending asymmetry had the wrong sign. Together with the Strandbeest left bias, three projects now report a steering sign or bias problem.
- **WGSL constraints shape the kernel**: integer atomics only (fixed-point conductances in Lulzx, bitset spikes in webgpu-fly), per-step submission overhead, lagged readback. Neither project shows a GPU kernel beating a good CPU kernel for one brain; Lulzx's only GPU number is on a software adapter.
- **MaleCNS and MANC share the leg motor subclass convention** (`fl`, `ml`, `hl`), with muscle identity in `type` (MaleCNS) or `target` (MANC).

Disagreements:

- **Kernel design**: push with index-list delay ring (Lulzx) against dense gather (webgpu-fly); roughly an order of magnitude apart in steps per second on reported figures, on different machines and step sizes.
- **Step and delay**: 0.5 ms with a 2.0 ms delay ring (Lulzx) against 1 ms with no delay (webgpu-fly); neither validates against 0.1 ms. Lulzx's ladder says removing the delay costs 0.091 of its benchmark.
- **Synapse and weight**: conductance-based, exponential, 0.562 with size scaling (Lulzx); current-based alpha, 0.005 (webgpu-fly); Shiu 0.275; Strandbeest 0.31. Each is tuned to a different target. The weight is not a transferable constant, and our `Model.weight_mv` only means something together with the synapse model.
- **Monoamine and unknown signs**: Lulzx keeps [[dopamine]] and [[serotonin]] excitatory, removes [[octopamine]]'s fast synapses, and gives unknowns 0 or a graded sign; webgpu-fly zeroes all modulatory and low-confidence neurons; the research doc records "excitatory" as the Shiu policy. Lulzx reports that "unknown → excitatory" spreads odour activity.
- **Sensory input**: Poisson-forced sensory neurons with their inputs deleted (Lulzx) against a per-neuron additive voltage drive (webgpu-fly) against our mixed `drive` (mV) and `fire` (Hz).
- **Adaptation**: Lulzx's fit turns it off and reports it kills feeding; webgpu-fly has none; Strandbeest uses it per class as a partial fix. The cord work suggests it helps only when confined to specific inhibitory premotor cells, and even there gives switching, not rhythm.
