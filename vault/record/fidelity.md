A living record of how the simulation compares with published results and with the fly, and of what was decided from it. Newest section at the bottom. Every table can be regenerated with `uv run validate <experiment>` (`tools/validate/`); the experiment's name is given with each.

Throughout: "spikes/s" is spikes per second over the whole network; "Hz" is spikes per second per neuron; a value such as 67.6 ± 5.3 is a mean and standard deviation over flies with different seeds. Input is the published model's: random events at a given rate to each driven neuron.

## Contents

1. Summary
2. The kernel against Brian2
3. The published results on FlyWire
4. An independent result on MaleCNS
5. MaleCNS under the published signs does not come back to rest
6. Sign choices
7. Activity that outlasts its input
8. Weight per contact and contact threshold
9. Step size
10. 32-bit against 64-bit state
11. The model presets
12. Not done, and open
13. Phase 4: the literature harness against controls
14. Phase 4: the input-output atlas
15. Phase 4: a closed loop, and three questions from the review
16. The walking drive and the fly's actions
17. Phase 5: the fly in a world
18. Sugar on the legs
19. The experiment bench: first runs
20. Seeing by photoreceptors, and the eye of the animal
21. What playback showed about the escape

---

## 1. Summary

Phase 3 of the plan, 2026-11-13.

- **The kernel reproduces the published model.** Brian2 spike for spike on twelve small networks; the published FlyWire results inside their own trial-to-trial spread on all five experiments the authors ship; an independent MaleCNS result to within its noise.
- **On MaleCNS the published model has two states, silent and saturated.** Under the published sign rule any input tested moves it from the first to the second, and it stays there without input. This is the model on this connectome, not an error in the kernel.
- **Three causes were found**, each removable on its own: neurons with no transmitter prediction treated as excitatory (the largest), two cell types of the antennal lobe predicted to be excitatory, and a weight per contact fitted to a smaller graph.
- **A preset, `settled`, is defined**: the published model with five declared additions. Under it the sugar and looming pathways respond and the network falls silent after sugar, bitter, light and smell. It is a first working point, not a fit.
- **32-bit state is safe. A 0.5 ms step is not a drop-in replacement** for 0.1 ms.
- **Decision for you**: the library default remains the published model, as you decided (plan decision 3). Phase 4's experiments run under both presets. Whether `settled` should become the default is yours to say.

## 2. The kernel against Brian2

Test suite, not an experiment: `crates/drosophila-core/tests/golden.rs`, `python/tests/test_kernel.py`. The networks and Brian2's results are in `crates/drosophila-core/tests/golden/`, made by `tools/golden` with Brian2 2.11.

| Kernel | Requirement | Result on the 12 files |
|---|---|---|
| Python oracle, 64-bit | Brian2's spikes at Brian2's steps; voltages within 1e-9 mV | Met. Largest voltage difference 1e-12 mV |
| Rust dense, 64-bit | The same, and the oracle's state bit for bit | Met |
| Rust lazy, 64-bit | Brian2's spikes at Brian2's steps | Met |
| Rust dense and lazy, 32-bit | The same number of spikes for every neuron | Met. On the 900-neuron piece of MaleCNS one spike of 3,368 lands on a neighbouring step |

What the files settle about the model, each read off a file by a test:

- Input to a neuron in its refractory period is dropped, not held.
- A spike reaches its targets 18 steps later. A neuron is frozen for 21 steps after firing.
- Input in the step a neuron fires is erased by the reset.
- A held current (a term this project adds, section 12) fires a neuron at the rate the equations give: every 147 steps at 15 mV.

## 3. The published results on FlyWire

`uv run validate flywire`. Graph: `flywire-v630`, file id `622b6ed91e7c04b1`. The authors' repository ships the spikes of five experiments, 30 trials of 1 s each: the 21 sugar neurons driven at 100 or 200 Hz, and three with one sugar neuron silenced. Ours: the same neurons, rates and silencing, 30 flies with seeds 0 to 29.

| Experiment | [[MN9]], Hz (theirs) | [[MN9]], Hz (ours) | Within their spread | Neurons active in any trial (theirs, ours) | Correlation of mean rates over all neurons | Neurons more than 3 standard errors apart |
|---|---|---|---|---|---|---|
| Sugar at 100 Hz | 67.0 ± 6.6 | 67.6 ± 5.3 | yes | 404, 395 | 0.99970 | 1 of 409 |
| Sugar at 200 Hz | 93.3 ± 3.2 | 92.8 ± 5.3 | yes | 448, 451 | 0.99983 | 2 of 455 |
| 100 Hz, neuron ...37543 silenced | 63.3 ± 4.7 | 64.9 ± 5.5 | yes | 414, 412 | 0.99953 | 2 of 420 |
| 100 Hz, neuron ...54367 silenced | 66.9 ± 6.1 | 67.5 ± 4.3 | yes | 402, 412 | 0.99960 | 1 of 415 |
| 100 Hz, neuron ...95448 silenced | 71.2 ± 4.4 | 71.9 ± 4.2 | yes | 413, 407 | 0.99967 | 1 of 417 |

- The plan's criterion (our [[MN9]] rate within one standard deviation of theirs) holds for all five.
- About 1 neuron in 400 is expected beyond 3 standard errors by chance; 1 or 2 are.
- The published file `sugarR.parquet` was made at 200 Hz, not at the model's default of 150: its driven neurons fire at 197 Hz.
- Sugar at 100 Hz with the 21 bitter neurons at a second rate (no published file to compare with; 12 flies): [[MN9]] is 67.0 ± 4.7 Hz without bitter, 41.2 ± 5.4 at 50 Hz, 2.3 ± 2.1 at 100 Hz and 0 at 200 Hz. The paper reports that bitter suppresses the sugar response.
- FlyWire v783 (`8a5358d3d9048621`), the 104 [[LC4]] neurons at 200 Hz, 12 flies: the Giant Fiber fires at 133.2 ± 1.8 Hz. One reference project reports about 130 Hz from the authors' code; that figure was not checked at its source. (Open question [[Q018 giant fiber 130 hz|Q018]].) Cell types are from the annotation table of Schlegel et al.

`drosophila.shiu.run_exp` has the signature and the result file of the authors' function, so their notebooks run on this kernel with the import changed.

## 4. An independent result on MaleCNS

`uv run validate reference`. The project `drosophila-brain-mlx` drives the 17 sweet neurons of the right labellum ([[LB3b]] and [[LB3c]]) at 100 Hz for 30 trials of 1 s, on a MaleCNS graph in which only [[acetylcholine]], [[GABA]] and [[glutamate]] have an effect. Its figures are its own; we built the same graph (24,469,412 edges) and ran 30 flies.

| | Reported | Ours |
|---|---|---|
| [[MN9]] left, Hz | 52.97 | 50.6 ± 9.6 |
| [[MN9]] right, Hz | 0.20 | 0.2 ± 0.4 |
| Spikes over the 30 trials | 1,036,265 | 1,038,828 |
| Neurons active in any trial | 5,021 | 4,937 |

The standard error of our mean [[MN9]] rate is 1.8 Hz, so the difference of 2.4 Hz is within noise. The response is one-sided: right-side input drives the left motor neuron.

## 5. MaleCNS under the published signs does not come back to rest

`uv run validate onset`. Graph `malecns-v1.0`, `superclass-shiu-min1`, weight 0.275 mV. 12 flies. Firing rate per neuron in each part of the nervous system, in 50 ms windows; the input is removed at 300 ms.

Sugar: 34 neurons at 150 Hz.

| Window, ms | All spikes/s, thousands | Central brain | Nerve cord | Descending | Motor | Optic lobe |
|---|---|---|---|---|---|---|
| 0 to 50 | 100 | 2.4 | 0.5 | 3.8 | 3.5 | 0.0 |
| 50 to 100 | 1,081 | 29.3 | 3.0 | 12.8 | 17.6 | 0.2 |
| 100 to 150 | 1,223 | 33.1 | 3.2 | 11.9 | 18.3 | 0.2 |
| 250 to 300 | 1,227 | 33.2 | 3.3 | 11.7 | 18.4 | 0.2 |
| 300 to 350, no input | 1,208 | 32.9 | 3.2 | 10.6 | 17.8 | 0.2 |
| 450 to 500, no input | 1,214 | 32.9 | 3.4 | 9.6 | 15.9 | 0.2 |

- The brain goes from silent to 1.2 million spikes per second in about 100 ms and stays there after the input is removed, in all 12 flies.
- The saturated state is mostly the central brain, at 33 Hz per neuron. The optic lobe stays almost silent.
- Light (all 6,098 photoreceptors) does the same through the central brain within 200 ms, and 1.0 million spikes per second remain after the input ends.
- At rest, with no input at all, the network is silent under every policy tested: there is nothing to start it.

## 6. Sign choices

`uv run validate signs`. The published rule names three transmitters. MaleCNS has three groups it says nothing useful about: [[histamine]] (7,891 neurons, 89,723 connections), the monoamines [[dopamine]], [[serotonin]] and [[octopamine]] (541 neurons, 435,541 connections), and neurons with no usable prediction (3,177 neurons, 588,262 connections). Every combination was built and driven for 0.5 s, then left for 0.5 s. Weight 0.275 mV, 12 flies. "During" is the second half of the input; "after" is from 0.25 s to 0.5 s after it ended. Thousands of spikes per second.

| [[histamine\|Histamine]] | Monoamines | Unpredicted | Sugar: during | Sugar: after | Light: during | Light: after | Smell: during | Smell: after | Sugar: [[MN9]], Hz |
|---|---|---|---|---|---|---|---|---|---|
| excites | excite | excite (the published rule) | 1,228 ± 4 | 1,214 ± 5 | 2,164 ± 367 | 1,034 ± 373 | 1,808 ± 4 | 1,197 ± 3 | 88.3 ± 5.5 |
| excites | excite | none | 207 ± 299 | 187 ± 312 | 1,651 ± 387 | 526 ± 413 | 1,589 ± 3 | 886 ± 4 | 38.8 ± 6.6 |
| excites | none | excite | 881 ± 6 | 858 ± 7 | 1,293 ± 210 | 196 ± 263 | 1,526 ± 4 | 859 ± 4 | 82.7 ± 8.1 |
| excites | none | none | 58 ± 3 | 35 ± 4 | 1,161 ± 3 | 8 ± 0 | 1,305 ± 2 | 489 ± 6 | 37.8 ± 6.5 |
| inhibits | excite | excite | 1,220 ± 8 | 1,210 ± 8 | 901 ± 2 | 0 | 1,808 ± 5 | 1,196 ± 5 | 77.3 ± 8.8 |
| inhibits | excite | none | 60 ± 9 | 39 ± 8 | 901 ± 2 | 0 | 1,589 ± 3 | 886 ± 4 | 25.7 ± 7.7 |
| inhibits | none | excite | 875 ± 7 | 853 ± 8 | 901 ± 2 | 0 | 1,524 ± 2 | 859 ± 4 | 62.5 ± 9.1 |
| inhibits | none | none (`cautious`) | 53 ± 4 | 35 ± 3 | 901 ± 2 | 0 | 1,305 ± 2 | 489 ± 6 | 20.7 ± 7.3 |
| none | none | none (section 4's graph) | 57 ± 3 | 34 ± 4 | 901 ± 2 | 0 | 1,305 ± 2 | 489 ± 6 | 33.7 ± 6.8 |

- **Unpredicted neurons are the largest single factor for sugar.** Treating them as excitatory takes the sugar response from about 55 thousand to about 900 thousand or more.
- **[[histamine|Histamine]] decides what light does.** Inhibitory or without effect, driving the photoreceptors produces their own 901 thousand spikes per second and nothing downstream. This matches the earlier report that vision from photoreceptors does not work in this model.
- **No sign choice removes the activity after a smell**, and none removes the smaller activity after sugar. Sections 7 and 8 take those up.
- Where a cell shows a large spread (207 ± 299), some flies saturated and others did not.

## 7. Activity that outlasts its input

`uv run validate sustainers`. Under `cautious` at 0.275 mV, from 0.25 s to 0.5 s after 0.5 s of input, 12 flies.

| After | Spikes/s | Neurons above 1 Hz | Where it is |
|---|---|---|---|
| Sugar | 34,563 | 986 | The nerve cord: abdominal motor neurons (`MNad`) and interneurons (`INXXX`) at 60 to 150 Hz each |
| Loom | 8,737 | 172 | The flight motor circuit: `DLMn` and `DVMn` motor neurons with [[AN09A005]], [[AN27X013]], [[IN09A005]], at 75 to 190 Hz. 12 cell types carry 77% |
| Smell | 489,117 | 8,441 | The mushroom body (Kenyon cells: `KCg-m` at 76 Hz) and the antennal lobe ([[lLN1_bc]] at 323 Hz) |

- These are loops of neurons that excite each other strongly enough to keep going. The model has nothing that would stop them: no adaptation, no synaptic depression, no graded neurons.
- **The smell loop has a known handle.** [[lLN1_bc]] (30 local neurons of the antennal lobe) is predicted to be cholinergic. Making it and [[GLNO]] inhibitory, as one reference project (Strandbeest) did, removes the activity after smell at 0.2 mV and leaves 31 ± 31 thousand at 0.275 mV. Making all twenty cholinergic-predicted local-neuron types inhibitory does no better. Whether these cells are in fact inhibitory was not checked against the literature. (Checked 2026-11-14: excitatory cholinergic local neurons exist in the antennal lobe, so they may not be. [[findings]], entry 18.)
- **The loop after a loom is the flight motor circuit**, and it survives every change tried, at about 4 thousand spikes per second in every fly. A real fly's flight, once started, also sustains itself; that is an observation, not a claim that the model is right about it.

## 8. Weight per contact and contact threshold

`uv run validate weights`. Two pathways are read at once, sugar to [[MN9]] and looming ([[LC4]] and [[LPLC2]]) to the Giant Fiber, and smell is added as the input that most easily starts lasting activity. "After" gives the lasting activity in thousands of spikes per second, with the number of flies of 12 still firing.

Published signs, every edge:

| Weight, mV | Sugar: [[MN9]], Hz | Sugar: after | Loom: Giant Fiber, Hz | Loom: after | Smell: after |
|---|---|---|---|---|---|
| 0.05 | 0 | 0 (0) | 201 | 0 (0) | 53 (12) |
| 0.1 | 0 | 0 (0) | 247 | 1 (12) | 146 (12) |
| 0.125 | 4.5 ± 3.1 | 0 (0) | 262 | 2 (12) | 212 (12) |
| 0.15 | 29.7 ± 8.2 | 410 (12) | 275 | 31 (12) | 419 (12) |
| 0.2 | 49.3 ± 8.4 | 727 (12) | 294 | 77 (12) | 780 (12) |
| 0.275 | 88.3 ± 5.5 | 1,214 (12) | 311 | 1,114 (12) | 1,197 (12) |

`cautious`, every edge:

| Weight, mV | Sugar: [[MN9]], Hz | Sugar: after | Loom: Giant Fiber, Hz | Loom: after | Smell: after |
|---|---|---|---|---|---|
| 0.1 | 0 | 0 (0) | 247 | 1 (12) | 99 (12) |
| 0.15 | 3.0 ± 2.6 | 0 (0) | 276 | 3 (12) | 174 (12) |
| 0.2 | 22.0 ± 4.2 | 0 (0) | 294 | 4 (12) | 255 (12) |
| 0.275 | 20.7 ± 7.3 | 35 (12) | 318 | 9 (12) | 489 (12) |
| 0.32 | 32.2 ± 7.7 | 51 (12) | 328 | 23 (12) | 646 (12) |

- **Under the published signs no weight works.** The sugar pathway reaches [[MN9]] from 0.15 mV, and from the same 0.15 mV the network runs away. There is no value at which one happens without the other.
- **Under `cautious`, 0.2 mV is a working point**: [[MN9]] responds at 22 Hz and the network is silent after sugar. At 0.15 mV the pathway is nearly dead, at 0.275 mV the nerve cord keeps firing.
- **It is not a plateau.** The plan asked for one. The window between "no response" and "lasting activity" is from about 0.15 to about 0.25 mV, and [[MN9]]'s rate changes across it. Finer steps were not run.
- **The Giant Fiber responds at every weight**, at 200 to 330 Hz. [[LC4]] and [[LPLC2]] connect to it strongly and directly.
- **A contact threshold changes little.** Keeping only edges of 3 or 5 contacts (10.2 and 6.1 million edges of 24.6) moves these figures by a few percent, and under `cautious` the [[MN9]] response at 0.275 mV rises from 21 to 32 and 42 Hz. It does not remove any lasting activity.
- The activity after a smell is there at every weight down to 0.05 mV under both sign rules. Weight alone does not remove it; section 7's change does.

## 9. Step size

`uv run validate step`. 2 s of input, 12 flies per step size. Plan decision 5 asked whether 0.5 ms can stand in for 0.1 ms.

| Graph and stimulus | Readout, Hz at 0.1 ms | At 0.5 ms | All spikes/s (0.1, 0.5) | Correlation of mean rates |
|---|---|---|---|---|
| FlyWire v630, sugar at 100 Hz, [[MN9]] | 68.5 ± 2.1 | 69.8 ± 3.9 | 9,722, 9,690 | 0.99868 |
| MaleCNS `cautious`, sugar at 150 Hz, [[MN9]] | 23.5 ± 2.0 | 19.2 ± 2.7 | 52,354, 53,300 | 0.99564 |
| MaleCNS `cautious`, loom at 150 Hz, Giant Fiber | 317.5 ± 0.6 | 324.5 ± 0.6 | 317,111, 289,889 | 0.98908 |

- On FlyWire the published figure is reproduced at either step.
- On MaleCNS the readouts move by 2% to 18% and the total activity by up to 9%, well outside the spread between flies. At 0.5 ms the delay rounds from 1.8 to 2.0 ms and the refractory period from 2.2 to 2.0 ms, so it is a slightly different model.
- **Answer to decision 5**: 0.1 ms stays the reference and the default. 0.5 ms is available as a model constant (`dt`) and is a declared approximation with these differences, not a faster way to the same result.

## 10. 32-bit against 64-bit state

`uv run validate width`. 10 s of input, 12 flies each, the same seeds.

| Graph and stimulus | Readout, Hz (32-bit) | (64-bit) | All spikes/s (32, 64) | Correlation of mean rates |
|---|---|---|---|---|
| FlyWire v630, sugar at 100 Hz, [[MN9]] | 68.8 ± 0.7 | 68.6 ± 1.8 | 9,803, 9,800 | 0.99998 |
| MaleCNS `cautious`, sugar at 150 Hz, [[MN9]] | 22.6 ± 1.1 | 22.9 ± 0.9 | 53,536, 53,483 | 0.99998 |
| MaleCNS `cautious`, loom at 150 Hz, Giant Fiber | 317.6 ± 0.3 | 317.7 ± 0.3 | 318,878, 319,097 | 0.99994 |

The two agree in every statistic to within the spread between flies. 32-bit state stays the default.

## 11. The model presets

`uv run validate presets`. Defined in `python/drosophila/preset.py`.

- **`shiu`**: the published model, unchanged. The library's default, by plan decision 3.
- **`settled`**: the published model with five additions. Each records what it changes, what goes wrong without it and where that was measured, and each can be left out on its own (`preset.SETTLED.without(name)`).

| Addition | What it changes |
|---|---|
| [[histamine\|Histamine]] inhibits | 7,891 neurons, mostly photoreceptors, from exciting to inhibiting |
| Monoamines are not fast | 541 [[dopamine]], [[serotonin]] and [[octopamine]] neurons: no fast effect; their connections are kept as modulatory edges |
| Unpredicted neurons have no effect | 3,177 neurons: their connections are left out |
| Antennal lobe local neurons inhibit | The cell types [[lLN1_bc]] and [[GLNO]], predicted cholinergic, made inhibitory |
| Weight 0.2 mV | The weight per contact, from 0.275 mV |

Each stimulus for 0.5 s, 12 flies. Thousands of spikes per second during the second half of the input, and from 0.25 s to 0.5 s after it, with the number of flies still firing then.

| Model | Sugar: during | Sugar: after | Bitter: after | Light: after | Smell: during | Smell: after | Loom: after | Sugar: [[MN9]], Hz | Sugar with bitter: [[MN9]], Hz | Loom: Giant Fiber, Hz |
|---|---|---|---|---|---|---|---|---|---|---|
| `shiu` | 1,228 | 1,214 (12) | 1,198 (12) | 1,034 (12) | 1,808 | 1,197 (12) | 1,114 (12) | 88.3 ± 5.5 | 0 | 311 |
| `settled` | 19 | 0 (0) | 0 (1) | 0 (0) | 862 | 0 (2) | 4 (12) | 22.0 ± 4.2 | 0 | 296 |
| without: [[histamine]] inhibits | 23 | 0 (0) | 0 (1) | 0 (0) | 862 | 0 (2) | 4 (12) | 31.3 ± 3.5 | 0 | 294 |
| without: monoamines are not fast | 19 | 0 (0) | 1 (3) | 0 (0) | 1,059 | 8 (12) | 9 (12) | 20.2 ± 5.3 | 0 | 294 |
| without: unpredicted neurons have no effect | 164 | 141 (12) | 21 (12) | 0 (0) | 1,019 | 141 (12) | 9 (12) | 55.5 ± 6.3 | 0 | 294 |
| without: antennal lobe local neurons inhibit | 19 | 0 (0) | 0 (1) | 0 (0) | 1,039 | 255 (12) | 4 (12) | 22.0 ± 4.2 | 0 | 294 |
| without: weight 0.2 mV | 53 | 35 (12) | 16 (12) | 0 (0) | 1,120 | 31 (12) | 9 (12) | 20.7 ± 7.3 | 0 | 317 |

- Under `settled` the sugar and looming pathways respond, bitter abolishes the sugar response at [[MN9]] as the paper reports for FlyWire, and the network is silent after sugar, bitter, light and smell.
- Three additions are needed for that: without any one of "unpredicted neurons", "antennal lobe local neurons" or "weight 0.2 mV", activity outlasts some input in every fly.
- Two are not needed for it and are there for other reasons. "[[histamine|Histamine]] inhibits" is what [[histamine]] does in the fly's eye; without it light adds 174 thousand spikes per second downstream but nothing lasts. "Monoamines are not fast" avoids treating modulators as fast excitation; without it a little activity lasts after smell.
- **What `settled` does not fix**: after a loom the flight motor circuit keeps firing at about 4 thousand spikes per second in every fly. In 1 or 2 flies of 12 a few neurons keep firing after bitter or smell.
- **What it costs**: [[MN9]]'s response to sugar is 22 Hz where the published signs give 88 Hz. No measurement from a fly on this connectome says which is nearer.

## 12. Not done, and open

- **The preset is a first working point.** Its weight was chosen from a sweep in steps of 0.05 mV on one seed set. Finer steps, more stimuli and a search over the sign choices together were not run.
- **The two antennal lobe cell types** were made inhibitory because it works and one project did the same. The literature was not consulted. (Consulted 2026-11-14: excitatory cholinergic local neurons exist there, so the override may be wrong. [[findings]], entry 18.) Plan phase 10's survey covers transmitter identity.
- **Per-type thresholds** (one project raises the Kenyon cells' threshold) cannot be expressed: the kernel has one threshold for all neurons.
- **Nothing stops a loop of mutually exciting neurons** in this model. Adaptation or synaptic depression would be a change to the neuron model (plan rule 14).
- **[[LC4]] to the Giant Fiber on FlyWire v783** was compared with a figure taken from a reference project's description, not from the authors' own output.
- **A held current** is a term this project adds to the published equations, for phase 4's encoders. It is checked against Brian2 on its own golden file and is off unless used.
- **Longer runs** than 1 s after the input ended were not made, so "silent" means silent for that long.
- All runs were on one machine (Apple M2 Max, macOS).

---

## 13. Phase 4: the literature harness against controls

`uv run validate pathways`. The harness is `python/drosophila/harnesses/literature-malecns-v1.0.json` (152 sense entries, 6 action entries, id `14e30e73faf97a19`), run through the Rust rig. Each pathway gets its stimulus for 0.5 s, on the left where the stimulus has a side, and is read at the neurons its action reads. 12 flies per condition; the rewired control is three rewirings with four flies each.

Model `settled` (graph file `acf7c1df3ff7b8c7`). Hz per neuron; in brackets, the difference from the intact run in standard errors.

| Pathway | Readout, left | Readout, right | Blank input, both sides | Left minus right, intact | Left minus right, sides crossed | Rewired graph, both sides |
|---|---|---|---|---|---|---|
| Sugar to [[MN9]] | 43.3 ± 6.6 | 0 | 0 (22) | 43.3 ± 6.6 | no side to cross | 0 (22) |
| Looming to the Giant Fiber | 274 | 80 | 0 | 194 | -160 | 0 |
| Image motion to [[DNa02]] | 158 | 0 | 0 | 158 | -184 | 0 |
| Leg touch to front leg motor neurons | 7.6 ± 0.3 | 1.2 ± 0.1 | 0 (85) | 6.3 ± 0.3 | -2.5 ± 0.1 (91) | 0 (85) |

Model `shiu` (graph file `48585d6ad8dfca74`):

| Pathway | Readout, left | Readout, right | Blank input, both sides | Left minus right, intact | Left minus right, sides crossed | Rewired graph, both sides |
|---|---|---|---|---|---|---|
| Sugar to [[MN9]] | 139.3 ± 9.7 | 28.2 ± 3.1 | 0 (63) | 111.2 ± 11.4 | no side to cross | 0 (63) |
| Looming to the Giant Fiber | 266 | 4 | 0 | 262 | -224 | 0 |
| Image motion to [[DNa02]] | 180 | 0 | 0 | 180 | -178 | 5.7 ± 4.2 (67) |
| Leg touch to front leg motor neurons | 10.2 ± 0.6 | 2.4 ± 0.7 | 0 (37) | 7.8 ± 0.7 | -3.6 ± 0.2 (52) | 0 (37) |

- **All four pathways beat every control that applies, under both models.** With nothing sensed the readout is silent; with the sides of the input exchanged the response moves to the other side; on a graph with the same degrees, weights and signs but random connections there is no response.
- **The plan's gate** was at least three of four pathways beating all three controls. Three do. The fourth, sugar, has no side in the channel list (`taste_labellum.sugar` is one value), so crossing changes nothing by construction; it beats the two controls that mean something for it.
- **Two rows have no spread.** Looming and image motion are injected as held currents, which are not random, so every fly is identical and the standard error is zero. Their result is a yes or no, not a statistic.
- **The sugar response is one-sided.** Sweet neurons on both sides drive the left [[MN9]] and not the right, as in section 4.
- The response of [[DNa02]] to image motion is on the side of the stimulated eye. Whether that is the direction a fly would turn was not checked.

## 14. Phase 4: the input-output atlas

`uv run validate atlas`. Model `settled`. Each of the 751 sensory units (one cell type on one side) is driven alone at 150 Hz for 100 ms from rest, and each of the 1,318 motor and descending units is read. The table is saved to `~/.drosophila/atlas/`.

- 448 of the 751 sensory units make at least one output unit fire; 112 reach more than 50.
- 989 of the 1,318 output units fire for at least one sensory unit.
- 1.8% of all input-output pairs show any response.

The pair the literature is surest of, sweet taste to [[MN9]]:

| Output | Sweet unit | Response, Hz | Rank among the sensory units that reach it |
|---|---|---|---|
| [[MN9]] left | [[LB3c]] right | 20 | 11 of 23 |
| [[MN9]] left | [[LB3c]] left, [[LB3b]] left, [[LB3b]] right | 0 | no response alone |
| [[MN9]] right | any | 0 | nothing reaches it from one unit |

The five strongest single inputs to the left [[MN9]] are [[LB3d]] right (the high-salt taste neurons, 90 Hz), LN-DN1 left (70), BM right (60), [[ORN_DA1]] right (60) and JO-FV right (50).

- **The literature's input is not the strongest input to its own output.** One sweet unit alone reaches [[MN9]] and ranks eleventh. All 34 sweet neurons together give 43 Hz (section 13); a unit alone is a part of them.
- This bears on the search the plan is built to allow (plan section 8): a search rewarded for making [[MN9]] fire would find the high-salt unit before the sweet ones. It is one output and one preset, and 100 ms from rest.

## 15. Phase 4: a closed loop, and three questions from the review

**A fly driving a rover for a minute** (`uv run validate rover`). The prototype's two-wheel rover reports its wheel speed and a level tilt and takes the fly's walking command. Ticks of 20 ms, seed 1.

| Model | Forward command, any 10 s | Turn command, by 10 s | Spikes of the walking and steering neurons in 60 s |
|---|---|---|---|
| `settled` | 0 | 0 | 0 |
| `settled`, sugar for the first second | 0 | 0 | 6 |
| `shiu`, sugar for the first second | 0 | between -0.05 and +0.12 | 663 |

- **Correction, 2026-11-14.** In the two rows called "sugar for the first second" the sugar was on for the whole minute: a sense holds its last sample until it is given another, and the experiment stopped giving one instead of taking the sugar away. The conclusion below stands, since a fly with no urge to walk stands still with or without sugar; the corrected run is at the end of this section.
- **The fly stands still.** Under `settled` nothing starts it, and a second of sugar does not. Under `shiu` the brain is saturated at over a million spikes per second for the whole minute and the walking neurons ([[DNg100]], [[DNg97]], [[DNp09]]) still do not fire; only a small turn signal wanders.
- This is the plan's expectation for the plain model (section 2: "Deciding to walk forward: unknown"), now measured on our kernel under both presets.

**Does any forward signal exist in [[DNg100]], [[DNg97]] or [[DNp09]]?** Not in anything run here (section 16 supplies one): none of the three fires in the closed loop, under tilt, or (with the others) in the pathway runs.

**Does tilt on the gravity cells produce anything except grooming?** The 475 wind and gravity cells of both antennae at 25 mV for 0.5 s:

| Model | DNg62 | DNge078 | MDN | [[DNa02]] left, right | Giant Fiber | [[DNg100]], [[DNg97]], [[DNp09]] |
|---|---|---|---|---|---|---|
| `settled` | 127 Hz | 105 Hz | 28.5 Hz | 0, 0 | 0 | 0 |
| `shiu` | 120 Hz | 97 Hz | 3 Hz | 0, 10 | 0 | 0 |

It produces the antennal grooming command strongly, as the published model reports, and under `settled` also the backwards-walking neurons (MDN) above the 20 Hz the walking decoder takes as "reverse". Nothing that would correct a tilt.

**Is the left-right bias of [[DNa02]] explained by unequal cell counts?** No. With the same current on the motion-sensitive cells of both sides, [[DNa02]] fires at 100 Hz on the left and 82 on the right under `settled` (90 and 56 under `shiu`). The driven cells are almost equal in number and, where they differ, more numerous on the right (T4a/T5a 1,661 left and 1,687 right; [[LLPC1]] 143 and 142; HS 3 and 3). The bias is in the wiring. The turn decoder's baseline exists for this.

**The same loop, corrected and with a walking drive**, 2026-11-14 (`uv run validate rover`). The sugar is now taken away after the first second. The fly is the Python `Fly` on the Rust core's fly, with the harness of section 16's last part. The rover still reports its wheel speed as the fly's leg speed.

| Model | Forward command by 10 s | Turn command by 10 s | Spikes of the walking and steering neurons in 60 s |
|---|---|---|---|
| `settled` | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0 |
| `settled`, sugar for the first second | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 1 |
| `settled`, sugar for the first second, walking drive 0.5 | 0.33, 0.38, 0.36, 0.37, 0.36, 0.37 | 0.01, 0.01, -0.02, 0.01, 0.00, 0.01 | 4,028 |
| `shiu`, sugar for the first second | 0.00, 0.00, 0.00, 0.00, 0.00, 0.00 | 0.12, 0.04, -0.01, 0.03, -0.03, -0.02 | 506 |

- **With the walking drive the fly drives the rover for the whole minute**, at a forward command of about 0.37 and almost no turn.
- **Its own leg speed slows it.** The same drive with no leg speed reported gives 0.45 ([[findings]], entry [[findings#19. The fly's own leg speed slows its walk|19]]).
- Under `shiu` the brain is saturated as before and the rover does not move.

## 16. The walking drive and the fly's actions

`uv run validate actions`, 2026-11-14. The literature harness after channel list 2: 153 sense entries, 14 action entries, id `bb5c4a477c1f3897` when these were run. (The wording of four entries' sources was brought up to date with the literature later the same day, which changes the id to `7f6a07ea4c645081` and nothing that is computed.) Two things that are computed were then changed, and the results that differ are at the end of this section. 6 flies, ticks of 20 ms. Level actions are from 0 to 1 (turns from -1 to 1, positive to the left) and are means over the last 0.3 s of a 0.5 s stimulus; the three events are counts per fly.

**The walking drive.** Section 15 found that nothing in the model starts a walk. The harness now has a sensor value, `walk_drive`, which holds a current on the walking neurons [[DNg100]] and [[DNg97]] ([[deviations]], section [[deviations#3. The walking drive|3]]). Model `settled`, the drive held for 1 s:

| `walk_drive` | Forward command | Turn command | All spikes/s | Forward command, the second after | All spikes/s, the second after |
|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 |
| 0.1 | 0.34 | 0 | 5,774 | 0 | 0 |
| 0.25 | 0.42 | 0 | 7,069 | 0 | 758 |
| 0.5 | 0.52 | 0.04 | 9,452 | 0 | 0 |
| 0.75 | 0.56 | 0 | 8,677 | 0 | 40 |
| 1 | 0.63 | 0 | 9,213 | 0 | 303 |

- **The fly walks.** The forward command follows the drive, and falls to zero within a second of the drive ending.
- **The drive is closer to a switch than a dial.** A tenth of the drive already gives a third of top speed. A neuron of this model held by a steady current cannot fire slowly: just above threshold it already fires at about 16 Hz.
- **The network holds the walking neurons back.** Alone, the four neurons would give a forward command of 0.78 at a drive of 0.5 (the rewired graph below). On the real wiring it is 0.52. Under a current of 8 mV each, [[DNg100]] fired at 22 Hz, which is what the current alone gives, and [[DNg97]] at 12 to 14 Hz.
- **Four driven neurons recruit several thousand spikes per second** elsewhere, and almost none of it lasts.

**Every action under every stimulus**, the fly walking (`walk_drive` 0.5), model `settled`:

| Stimulus | walk_forward | walk_turn | walk_halt | flight_yaw | proboscis_extend | ingest | groom.antenna | groom.head | groom.front_legs | song.pulse | abdomen_bend | jump | takeoff | land | All spikes/s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| nothing | 0.51 | 0.03 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 11,506 |
| sugar | 0.03 | 0 | 0.11 | 0 | 0.76 | 0.02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 19,726 |
| bitter | 0.24 | -0.08 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 25,991 |
| high salt | 0.07 | 0 | 0.42 | 0 | 0.94 | 0.02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 15,703 |
| water | 0.49 | 0.02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 14,495 |
| loom, left eye | 0.05 | -0.72 | 0 | -1.00 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1.00 | 1.00 | 0 | 97,038 |
| image motion, left eye | 0.80 | 1.00 | 0 | 0.62 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 1.00 | 341,662 |
| touch, left front leg | 0.05 | 0.95 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 38,365 |
| all six legs touching | 0.02 | 0.02 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 513,575 |
| wind on both antennae | -0.15 | 0 | 0 | 0 | 0.02 | 0 | 1.00 | 1.00 | 0 | 0 | 0 | 0 | 0 | 1.00 | 166,440 |
| smell, every glomerulus | 0.02 | -0.01 | 0 | 0 | 0.98 | 0 | 0 | 0 | 0 | 0.53 | 0.06 | 0 | 0 | 0.83 | 768,338 |

- **Sugar stops the walk and extends the proboscis.** So does high salt, more strongly.
- **Bitter halves the walk** and extends nothing. The backwards-walking neurons (MDN) fire at 12 to 15 Hz under it.
- **Water does nothing**, walking or standing.
- **A loom on the left stops the walk, turns the fly to the right and fires both escape actions.** The turn in flight goes the same way.
- **Image motion from front to back on the left eye turns the fly left and speeds it up.** That is the direction that would hold the image still.
- **Touch on the left front leg stops the walk and turns the fly left.**
- **All six legs touching, held, is half a million spikes per second** and the walk stops. A steady touch on every leg is not a usable signal for "standing" as the harness has it.
- **Wind on the antennae starts antennal and head grooming and backs the fly up.**
- **Every glomerulus at once** extends the proboscis and drives the song neuron. It is not a natural stimulus.
- **Standing**, the same stimuli give the same actions without the walk; the table is printed by the experiment.
- **Three of the fourteen actions never appear** under any of these: front leg rubbing, abdomen bending (0.06 at most) and ingestion (0.08 at most).

**Against a rewired graph.** A second of walking, then a second of the stimulus, on the real graph and on two graphs in which every neuron keeps its numbers of inputs and outputs, its weights and its sign but is connected at random. Model `settled`:

| Stimulus | Forward before, real graph | Forward during, real graph | Turn during, real graph | Forward before, rewired graph | Forward during, rewired graph | Turn during, rewired graph |
|---|---|---|---|---|---|---|
| sugar | 0.52 ± 0.00 | 0.01 ± 0.01 | -0.01 ± 0.01 | 0.78 ± 0.00 | 0.79 ± 0.00 | 0.00 ± 0.00 |
| bitter | 0.52 ± 0.00 | 0.20 ± 0.04 | -0.05 ± 0.06 | 0.78 ± 0.00 | 0.79 ± 0.00 | 0.03 ± 0.03 |
| loom, left eye | 0.52 ± 0.00 | 0.02 ± 0.00 | -0.84 ± 0.00 | 0.78 ± 0.00 | 0.77 ± 0.01 | 0.00 ± 0.00 |
| image motion, left eye | 0.52 ± 0.00 | 0.80 ± 0.00 | 1.00 ± 0.00 | 0.78 ± 0.00 | 0.79 ± 0.01 | 0.00 ± 0.00 |

- **All four effects are in the wiring.** On the rewired graphs the walking neurons fire at the rate their current sets and no stimulus changes it.
- The flies on the real graph before the stimulus are identical, because a current is not random, so "0.52 ± 0.00" is one result and not six.
- Only the rewired graph was used. Blank input and crossed sides (section 13) were not run for these.

**A minute.** `walk_drive` 0.5 throughout, and a body that takes a forward command of 1 as 30 mm/s and a turn command of 1 as 300 degrees per second. Model `settled`:

| Seconds | Given | Forward command | Turn command | Proboscis | Jumps | Distance from the start, mm | Heading, degrees to the left | All spikes/s |
|---|---|---|---|---|---|---|---|---|
| 0 to 5 |  | 0.50 | 0 | 0 | 0 | 75 | +4 | 11,175 |
| 5 to 10 |  | 0.49 | 0 | 0 | 0 | 148 | +2 | 12,584 |
| 10 to 15 |  | 0.49 | 0.01 | 0 | 0 | 221 | +13 | 12,911 |
| 15 to 20 | sugar | 0.02 | -0.01 | 0.76 | 0 | 223 | +1 | 23,193 |
| 20 to 25 |  | 0.49 | 0 | 0.02 | 0 | 296 | +1 | 12,631 |
| 25 to 30 |  | 0.49 | 0 | 0 | 0 | 369 | +3 | 12,612 |
| 30 to 35 | image motion, left eye | 0.79 | 0.99 | 0 | 0 | 373 | +1495 | 344,748 |
| 35 to 40 |  | 0.50 | -0.95 | 0 | 0 | 374 | +64 | 12,801 |
| 40 to 45 |  | 0.49 | -0.76 | 0 | 0 | 377 | -1084 | 12,645 |
| 45 to 50 | loom, left eye | 0.44 | -0.44 | 0 | 1.00 | 374 | -1743 | 54,529 |
| 50 to 55 |  | 0.49 | -0.20 | 0 | 0 | 363 | -2039 | 12,732 |
| 55 to 60 |  | 0.49 | -0.11 | 0 | 0 | 407 | -2199 | 12,677 |

- **It walks at about 15 mm/s in a straight line, stops for sugar and sets off again when the sugar is gone.**
- **After 5 s of image motion the turn command swings the other way for 25 s.** This is the decoder and not the brain: the turn decoder subtracts a baseline that follows the left-right difference over 8 s, the baseline follows the unclipped rate ([[DNa02]] fires at six times the decoder's full scale), and it takes that long to come back. See [[findings]].
- The loom at 45 s fires the jump in every fly.

**Under `shiu`** the drive starts the runaway and the fly does not walk:

| `walk_drive` | Forward command | Turn command | All spikes/s | Forward command, the second after | All spikes/s, the second after |
|---|---|---|---|---|---|
| 0 | 0 | 0 | 0 | 0 | 0 |
| 0.1 | 0 | 0.06 | 1,005,284 | 0 | 1,196,882 |
| 0.25 | 0 | 0.32 | 1,023,898 | 0 | 1,196,077 |
| 0.5 | 0 | 0.14 | 1,037,789 | 0 | 1,191,726 |
| 0.75 | 0 | 0.13 | 1,006,093 | 0 | 1,194,795 |
| 1 | 0 | 0.12 | 1,065,173 | 0 | 1,198,968 |

- A tenth of the drive, on four neurons, takes the network to a million spikes per second, and it stays there.
- The forward command is zero throughout: in that state the walking neurons are held silent although their current is still on.
- In that state front leg rubbing and song read as on whatever is sensed. The tables are printed by the experiment.

**Against a published account of halting.** Sapkal et al. (2024; [[references]]) report which neurons stop a walking fly in two situations, from experiments and from the same kind of model run on the FlyWire brain. The same neurons here, by the names the MaleCNS neuron table gives them. Model `settled`, `walk_drive` 0.5, each stimulus for 0.5 s, 6 flies, Hz per neuron. A short run, not part of `uv run validate actions`.

| Stimulus | Walking: [[DNg100]] (BDN2) | Walking: [[DNg97]] (oDN1) | Feeding halt: DNg60 (Bluebell) | Brake: [[AN19A018]] | Head grooming command: DNg12 types | Feeding: [[MN9]] |
|---|---|---|---|---|---|---|
| Nothing | 24.0 | 15.0 | 0 | 3.0 | 0 | 0 |
| Sugar | 0 | 0.3 | 4.0 | 0.3 | 0 | 23.8 |
| Wind on both antennae | 0 | 0 | 0 | 9.7 | 60.0 | 2.0 |
| Bitter | 6.8 | 9.8 | 0 | 4.8 | 0 | 0 |

| What the article reports | Here |
|---|---|
| Sugar taste suppresses both walking types (their model) | Yes: both fall silent |
| Sugar recruits the feeding halt neurons and not the grooming commands (their model) | Yes for Bluebell; Foxglove is not identified in MaleCNS |
| A grooming stimulus recruits the grooming commands and not the feeding halt neurons (their model; they used head bristles) | Yes, with wind on the antennae as the stimulus |
| Grooming recruits the Brake neurons, which stop walking (their experiments) | The Brake neurons rise from 3 to 10 Hz and walking stops; that one causes the other was not tested |

- The agreement is on a different connectome from the one the article used, and with a nerve cord, which theirs did not have.
- Nothing here was tuned to produce it. But it is one preset and one short run, and the decisive test, silencing each halt neuron in turn, has not been done.

**After two fixes to the harness**, 2026-11-14. `uv run validate actions` again; harness id `13f17357e6b2fa09`. Everything above is as it was run before them; only what follows differs.

- **The turn decoder's baseline now holds still while the turn command is at full scale.** A long hard turn is no longer followed by a turn the other way. The same minute:

| Seconds | Given | Forward command | Turn command | Proboscis | Jumps | Distance from the start, mm | Heading, degrees to the left | All spikes/s |
|---|---|---|---|---|---|---|---|---|
| 0 to 5 |  | 0.50 | 0 | 0 | 0 | 70 | +4 | 11,175 |
| 5 to 10 |  | 0.49 | 0 | 0 | 0 | 138 | +2 | 12,584 |
| 10 to 15 |  | 0.49 | 0.01 | 0 | 0 | 204 | +13 | 12,911 |
| 15 to 20 | sugar | 0.02 | -0.01 | 0.76 | 0 | 207 | +1 | 23,193 |
| 20 to 25 |  | 0.49 | 0 | 0.02 | 0 | 274 | +1 | 12,631 |
| 25 to 30 |  | 0.49 | 0 | 0 | 0 | 342 | +3 | 12,612 |
| 30 to 35 | image motion, left eye | 0.79 | 0.99 | 0 | 0 | 345 | +1495 | 344,748 |
| 35 to 40 |  | 0.50 | 0.06 | 0 | 0 | 298 | +1578 | 12,801 |
| 40 to 45 |  | 0.49 | -0.01 | 0 | 0 | 276 | +1562 | 12,645 |
| 45 to 50 | loom, left eye | 0.44 | -0.05 | 0 | 1.00 | 333 | +1491 | 54,529 |
| 50 to 55 |  | 0.49 | 0.02 | 0 | 0 | 385 | +1520 | 12,732 |
| 55 to 60 |  | 0.49 | 0.01 | 0 | 0 | 428 | +1533 | 12,677 |

- After the 5 s of image motion the turn command is 0.06 and then zero, where it had been -0.95 falling to -0.11 over 25 s. A turn inside full scale is still absorbed over 8 s and leaves a rebound no larger than itself.
- **`walk_halt` now reads the Brake neurons** ([[AN19A018]]) and no longer Bluebell (DNg60), following Sapkal et al. (2024): the Brake neurons stop all walking, while Bluebell and Foxglove act by silencing the walking neurons, which the forward command already shows.

| Stimulus, the fly walking | `walk_halt` |
|---|---|
| nothing | 0.09 |
| sugar | 0 |
| bitter | 0.14 |
| high salt | 0.01 |
| water | 0.08 |
| loom, left eye | 0 |
| image motion, left eye | 0.18 |
| touch, left front leg | 0.02 |
| all six legs touching | 0.86 |
| wind on both antennae | 0.32 |
| smell, every glomerulus | 0.02 |

- **Sugar no longer reads as a brake**, and the walk still stops: with sugar the stop is in the walking neurons themselves. That is the article's split between its two halting mechanisms.
- **Grooming does read as a brake** (wind on the antennae, 0.32), as the article reports for the fly.
- **The Brake neurons fire a little whenever the fly walks** (0.09 with nothing else sensed), so the walk is 9% slower than its forward command says: 14 mm/s in the minute above.
- **All six legs touching gives a brake of 0.86.** That stimulus is not to be trusted (question [[Q002 leg contact and flight|Q002]]).
- No other column of the tables above changed.

## 17. Phase 5: the fly in a world

2026-11-14. The first runs of the whole fly (MaleCNS, the `settled` preset, the literature harness `13f17357e6b2fa09`) in a body in a world, in Rust with no Python in the loop. Five scenario files in `crates/drosophila-core/scenarios/`. To repeat:

```
cargo run --release -p drosophila-core --example scenarios -- \
    ~/.drosophila/graphs/malecns-v1.0.superclass-settled-min1.graph \
    python/drosophila/harnesses/literature-malecns-v1.0.json --weight 0.2 --seeds 12 \
    crates/drosophila-core/scenarios/*.json
```

`--trace` prints what the fly did twice a second for seeds 0 and 1, and `--bench` the costs.

**What is not the fly's own in these runs.** The body's stand-ins (gait, flight stabiliser, energy account); leg contact switched off for the brain ([[Q002 leg contact and flight|Q002]]); the walking drive at 0.5 where a scenario says so; a tether where a scenario says so. No supplied behaviour is on ([[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]). The runner prints this list with every table.

**What the fly is compared with.** `still`: no brain, nothing is done. `clock`: no brain, a schedule written in the scenario that knows nothing of what is sensed. `blank input`, `sides crossed`, `rewired`: the brain under a control condition. A random harness, which the plan also names, is not built; `rewired` (the same harness on a graph connected at random) stands in its place. 12 seeds each; a seed sets the brain's random numbers and the fly's starting place and heading, and in three scenarios odd seeds run the mirror image. "Other seeds" is the fly on seeds 12 to 23: the difference from the first row is the noise floor.

The primary term of each scenario, mean ± standard deviation:

| Scenario | Primary term | Fly | Other seeds | Still | Clock | Blank input | Sides crossed | Rewired |
|---|---|---|---|---|---|---|---|---|
| `drink`: a drop of sugar held to a tethered fly's proboscis for 5 s | `responds` | 0.904 ± 0.040 | 0.903 ± 0.037 | 0 | -0.100 | 0 | 0.904 ± 0.040 | 0 |
| `feed`: a walking fly crosses a patch of sugar | `ingested`, microlitres | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| `escape`: a ball comes at a walking fly from the side | `answered` | 1.000 ± 0 | 1.000 ± 0 | 0 | 0 | 0 | 1.000 ± 0 | 0 |
| `turn`: a striped drum turns round a tethered fly, open loop | `turn_gain` | 6.165 ± 0.230 | 6.165 ± 0.230 | 0 | 0 | 0 | -6.165 ± 0.230 | 0 |
| `follow`: the same drum, the fly free to turn, closed loop | `turn_gain` | 0.471 ± 0.028 | 0.471 ± 0.028 | 0 | 0 | 0 | -5.516 ± 0.141 | 0 |

- `responds` is the share of the time the proboscis is out while food is in reach, less the share while it is not. `answered` is 1 if the fly left the ground while the ball was coming and at no other time. `turn_gain` is the fly's mean turning rate the way the stripes go, divided by the stripes' rate. Each is built so that something that does not sense scores nothing.

**Drinking works; finding food does not.**

- **`drink`.** The proboscis goes out 0.3 s after the drop arrives, stays out while it is there (command 0.6 to 0.95) and is back within a second of its removal. On a rewired graph, nothing.
- **It drinks slowly.** 0.026 ± 0.018 microlitres in five seconds, about 5% of what the pump would take at full rate. The clock, pumping at full rate for a quarter of the time, takes 0.100. So the fly beats the clock on responding and loses to it on amount ([[Q025 pump rate|Q025]]).
- **`feed`.** The fly walks over the sugar, 0.69 ± 0.24 s on it, and its proboscis never moves. Its feet taste the sugar and nothing carries that to the brain: the harness has no entry for taste on the legs, because it is not known which typed leg cells taste sugar ([[Q022 leg taste cells|Q022]]). The fly has to stop and put its proboscis out before the proboscis can taste anything, and it has no reason to.
- Crossing the sides changes nothing in either: taste has no side in the harness.

**Escape works, without a direction.**

- The fly leaps 0.220 ± 0.021 s after the ball appears, 0.33 s before it would arrive, on all 24 runs, and at no other time. It is never struck. A fly that stands, and one with blank input, is struck every time.
- The leap is a hop the way the body faces ([[deviations]], section [[deviations#7. The reduced body: stand-ins and supplied behaviours|7]]), about 27 mm, which here takes it out of the ball's path because the ball comes from the side. (Wrong: see section 21. The leap is the gentle take-off, half a millimetre, and the fly is clear of the ball by walking. Note of 2026-11-14.)
- With the sides crossed it leaps as well (1.5 ± 0.5 leaps, none outside the window): nothing in the score has a side. Whether the escape has a direction is [[Q008 escape direction|Q008]].
- The rewired graph leaps six times in six seconds, one of them in the window: at random.

**Turning with image motion works, and is very strong.**

- **Open loop (`turn`)**: the turn command is at its limit, 1.0, for the whole run. The gain of 6.2 is that limit (400 degrees per second) over the drum's 57 degrees per second, not a measured sensitivity. 5.945 with the drum turning left, 6.385 turning right.
- **Closed loop (`follow`)**: held in place and free to turn, the fly follows the drum at about half its rate: 0.498 to the left and 0.444 to the right. Its turn command settles near 0.08.
- **Crossing the eyes reverses it**: -6.2 open loop, and -5.5 closed loop, where the reversed sign makes the fly spin away from the stripes as fast as it can.
- Image motion alone makes the legs walk: with no walking drive the forward command is about 0.3 in `follow`.
- The fly leaps during these runs: once in `turn` and three times in `follow` when the drum turns left, never when it turns right, and 9.0 ± 8.4 times with the eyes crossed.

**Walking in the open.**

- With the walking drive at 0.5 the forward command in a world is 0.80, where it was 0.45 with nothing to see (section 16). The fly's own movement puts image motion on both eyes, and image motion raises the walking command ([[findings]], entry [[findings#24. Walking in a world is faster than walking in the dark|24]]).
- The fly wanders, turning both ways, and spends much of a run going round the wall.

**Variation.** Where every input is a held current, a run does not depend on the seed: `escape`, `turn` and `follow` give two values, one for each mirror image, and the two sets of seeds agree exactly. `drink` varies, because taste is delivered as random events.

**The plan's gate** ("the fly feeds, escapes and turns with visual rotation, each beating every baseline by more than the measured noise"):

| | Met? | |
|---|---|---|
| Turns with visual rotation | Yes | Above every comparison, by far more than the noise |
| Escapes | In part | Above still, clock, blank input and rewired. Equal to sides crossed, because the score has no side in it and the leap has no direction ([[Q008 escape direction\|Q008]]) |
| Feeds | No | A walking fly does not feed ([[Q022 leg taste cells\|Q022]]). A fly given sugar at the proboscis responds, above every comparison but sides crossed, which taste cannot tell apart; and it drinks less than the clock |

Costs are in [[benchmarks]].

**Note, later on 2026-11-14.** Taste on the legs was connected the same day, after the user supplied the article that names the cells. The harness is now `4ae10c88e332ddfa`. The four other scenarios were run again under it and every figure above is unchanged. `feed` is unchanged too, for another reason: section 18.

## 18. Sugar on the legs

2026-11-14. The literature harness gained taste on each leg: sugar to that leg's [[LgLG3]], [[LgLG4]] and [[LgAG2]] cells and bitter to its [[LgAG1]] cells, at up to 150 events per second, and low salt at the proboscis to [[LB3b]] (Tastekin et al. 2026, text read). 166 senses, 20,200 neurons driven, id `4ae10c88e332ddfa`.

**In a world.** `cargo run --release -p drosophila-core --example scenarios`, as in section 17, 12 seeds, `settled`.

| Scenario | Fly | Other seeds | Clock | Sides crossed | Rewired |
|---|---|---|---|---|---|
| `feed`: `ingested`, microlitres | 0 | 0 | 0 | 0 | 0 |
| `feed`: seconds with the proboscis out | 0 | 0 | 5.0 | 0 | 0 |
| `floor-sugar`: path in 10 s, mm | 198.3 ± 6.0 | 195.5 ± 6.1 | 40.0 ± 3.1 | 128.1 ± 28.8 | 69.6 ± 5.4 |
| `floor-plain`: path in 10 s, mm | 194.3 ± 10.6 | 201.7 ± 4.8 | 40.0 ± 3.1 | 138.6 ± 24.1 | 70.3 ± 5.8 |

- **The fly does not stop for sugar and does not feed.** It walks as far on a floor of sugar as on a plain one. In the fly, walking on a floor of sugar is greatly reduced (Thoma et al. 2016, text read).
- **A fly that is not driven to walk starts walking on sugar.** On a floor of sugar with no walking drive, the forward command is 0.77 within a second and the fly covers 156 mm in 8 s (2 seeds). Each of the three sugar types alone does the same; [[LgAG2]] alone also brings a leap.

**In the bare brain.** `uv run validate legs`: each group driven at 150 events per second for 1 s, the last 0.5 s read, 12 flies, Hz per neuron.

| Driven | Cells | [[AN01B004]] | [[AN05B106]] | Dandelion | [[DNg103]] | [[MN9]] | [[MN11D]] | BDN2 | oDN1 | Bluebell | P9 | Whole network, spikes/s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Proboscis: [[LB3b]], [[LB3c]] | 34 | 0 | 0 | 86.8 ± 2.6 | 62.2 ± 1.3 | 21.7 ± 4.5 | 15.8 ± 33.7 | 0 | 0 | 4.7 ± 1.6 | 0 | 18,347 ± 869 |
| Legs: [[LgLG3]] | 162 | 0 | 0 | 265.3 ± 0.7 | 0 | 0 | 0 | 0.2 ± 0.6 | 0.4 ± 1.0 | 0 | 0 | 46,195 ± 490 |
| Legs: [[LgLG4]] | 43 | 49.4 ± 0.7 | 80.0 ± 1.4 | 63.2 ± 1.9 | 120.9 ± 2.7 | 2.1 ± 1.1 | 0 | 0.2 ± 0.6 | 0.1 ± 0.3 | 0 | 0 | 14,735 ± 628 |
| Legs: [[LgAG2]] | 11 | 3.1 ± 0.7 | 9.5 ± 1.0 | 0 | 91.8 ± 3.2 | 0 | 0 | 0 | 0 | 0 | 0 | 3,657 ± 105 |
| Legs: all three | 216 | 59.2 ± 1.2 | 82.1 ± 1.0 | 266.6 ± 0.9 | 148.2 ± 1.8 | 0 | 0 | 0 | 0 | 0 | 0 | 64,330 ± 925 |

- **The first relays are the ones the article traces.** [[LgLG4]] reaches [[AN01B004]], [[AN05B106]], Dandelion and [[DNg103]]; [[LgLG3]] reaches Dandelion; [[LgAG2]] reaches [[DNg103]] (Tastekin et al. 2026, text read). The typing and the wiring agree at this step.
- **The signal goes no further.** [[MN9]] fires at 2 Hz from [[LgLG4]] alone and not at all from the three together. The pump does not fire. From the proboscis, the same model gives [[MN9]] 22 Hz.
- **The walking neurons do not fire in the bare brain.** So the walking seen in the world is not driven through BDN2, oDN1 or P9 directly; a spike or two there, and then the fly's own image motion ([[findings]], entry [[findings#24. Walking in a world is faster than walking in the dark|24]]), is the likeliest route. Not tested.
- Why the signal stops is [[Q026 leg sugar goes nowhere|Q026]].

## 19. The experiment bench: first runs

2026-11-14. `cargo run --release -p drosophila-core --bin flybench -- run crates/drosophila-core/experiments/*.json`. The published MaleCNS graph (`48585d6ad8dfca74`) with `settled` as the base of every arm, the literature harness `4ae10c88e332ddfa`. Brain experiments 12 seeds, world experiments 6. How the bench works is in [[bench]].

**The preset made in memory is the built graph.** `flybench preset settled --against` the graph file built with that preset: 24,559,348 edges and 120,963,081 contacts in both, the same graph, in 0.5 s.

**Sugar at the proboscis** (Shiu et al. 2024; Sapkal et al. 2024): 6 of 6 expectations met.

| Measure | Walking | Walking, sugar | Sugar | Sugar, rewired |
|---|---|---|---|---|
| [[MN9]], Hz | 0 | 23.0 ± 3.1 | 22.1 ± 3.7 | 0 |
| BDN2, Hz | 23.5 | 0 | 0 | 0 |
| oDN1, Hz | 13.5 | 0.8 ± 0.9 | 0 | 0 |
| Forward command | 0.508 | 0.011 ± 0.011 | 0 | 0 |

**Sugar on the legs** (Tastekin et al. 2026; Thoma et al. 2016): 4 of 6 met. The arms from the fourth on are the hypotheses of [[Q026 leg sugar goes nowhere|Q026]], each with the [[leg sugar cells]] driven at 150 events per second.

| Measure | Sugar | H1: unpredicted neurons excite | H1: monoamines excite | H2: 0.275 mV | H3: [[DNg103]] silenced | H2 and H3 | The published model |
|---|---|---|---|---|---|---|---|
| [[AN01B004]], Hz | 59.2 ± 1.3 | 58.9 ± 1.4 | 59.9 ± 1.2 | 64.1 ± 1.9 | 66.8 ± 1.3 | 75.2 ± 2.0 | 53.4 ± 2.5 |
| [[MN9]], Hz | 0 | 64.2 ± 5.1 | 0.1 ± 0.3 | 4.3 ± 2.5 | 0.2 ± 0.4 | 6.3 ± 2.7 | 63.7 ± 35.2 |
| [[MN11D]], Hz | 0 | 127 ± 15 | 0 | 0.1 ± 0.2 | 0 | 0.1 ± 0.4 | 130 ± 61 |
| Proboscis command | 0 | 1.00 | 0.002 | 0.126 | 0.005 | 0.219 | 0.884 |
| Whole network, thousand spikes/s | 64 | 101 ± 13 | 65 | 106 | 65 | 106 | 742 ± 464 |

- **The path from leg sugar to the proboscis and the pump runs through neurons with no usable transmitter prediction.** Give those neurons back their excitation, with everything else of `settled` kept, and [[MN9]] fires at 64 Hz and the pump at 127 Hz. That one addition of `settled` is what cuts the path.
- The weight explains a little (4 Hz at 0.275 mV). The monoamines and [[DNg103]] explain nothing.
- With the whole published model the path carries too, and the network runs away in some flies (742 ± 464 thousand spikes per second), with song and grooming commanded.
- **Sugar on the legs does hold walking back in the bare brain**: BDN2 falls from 24.0 to 2.3 ± 2.1 Hz and the forward command from 0.53 to 0.19. oDN1 barely moves (15.0 to 12.9).

**Numb legs on sugar** (Thoma et al. 2016), in a world: 0 of 1 met.

| Measure | Intact | [[leg sugar cells\|Leg sugar cells]] silenced |
|---|---|---|
| Path in 10 s, mm | 199 ± 3 | 194 ± 10 |
| BDN2, Hz | 55.4 ± 0.9 | 59.1 ± 1.2 |
| Whole network, thousand spikes/s | 676 ± 4 | 642 ± 29 |

- In a world the fly walks as far on sugar with its [[leg sugar cells]] as without them.
- **In a world the brain fires 676 thousand spikes per second**, against 11.5 thousand for a walking brain alone. BDN2 fires at 55 Hz where the walking drive alone gives 24.

**Escape without the Giant Fiber**, in a world: 3 of 3 met.

| Measure | Intact | Giant Fiber silenced | Rewired |
|---|---|---|---|
| Giant Fiber, Hz | 5.3 ± 0.9 | 0 | 0.3 ± 0.2 |
| Jumps per second | 0.167 | 0 | 0 |
| Take-offs per second | 0.167 | 0.167 | 0.417 ± 0.091 |
| `answered` | 1.00 | 1.00 | 0 |
| Latency, s | 0.220 ± 0.022 | 0.220 ± 0.022 | 0.320 ± 0.307 |

- **The fly leaves the ground as quickly without the Giant Fiber.** The take-off neurons fire in the same tick as the Giant Fiber does, so the body leaps either way. (Not quite: they fire two ticks before it; section 21. Note of 2026-11-14.)
- This experiment first expected `answered` to fall, and that expectation was wrong, not the run. It also showed that the bench's first form of silencing left the silenced neuron firing; silencing now takes a neuron out both ways.

**Speed.** Ten arms of twelve seeds of one simulated second of the bare brain: 6.5 s. A world experiment of three arms of six seeds of six seconds: 26 s. All four files: 59 s.

**Later on 2026-11-14: arms that change the world and the harness, and a screen over signs.**

*Numb legs on sugar*, with three more arms. 6 seeds, 10 s in a world. 0 of 3 expectations met.

| Measure | Intact | [[leg sugar cells\|Leg sugar cells]] silenced | Plain floor | Faint eyes | Faint eyes, [[leg sugar cells]] silenced |
|---|---|---|---|---|---|
| Path in 10 s, mm | 199 ± 3 | 194 ± 10 | 194 ± 10 | 183 ± 2 | 199 ± 4 |
| BDN2, Hz | 55.4 ± 0.9 | 59.1 ± 1.2 | 59.1 ± 1.2 | 27.1 ± 1.0 | 34.9 ± 1.0 |
| oDN1, Hz | 82.8 ± 0.7 | 84.6 ± 1.7 | 84.6 ± 1.7 | 24.6 ± 0.3 | 24.5 ± 0.7 |
| Whole network, thousand spikes/s | 676 ± 4 | 642 ± 29 | 623 ± 29 | 114 ± 1 | 108 ± 1 |

- "Faint eyes" is the harness with image motion (`flow_yaw`, `flow_pitch`) at a tenth of its gain. "Plain floor" is the same world with the sugar taken out.
- **The eyes are what makes the brain busy in a world**: at a tenth of the gain the whole network falls from 676 to 114 thousand spikes per second, and the walking neurons to about the rate the drive alone gives.
- **With faint eyes the sugar does slow the fly, a little**: 183 mm against 199 mm, and BDN2 at 27 against 35 Hz. The direction is the fly's; the size is far from it.
- Silencing the [[leg sugar cells]] and taking the sugar away give the same walk, as they should.

*Which unpredicted neurons carry sugar from the legs.* `flybench screen crates/drosophila-core/screens/unpredicted-relays-of-leg-sugar.json`: from the `sugar` arm, each of 60 cell types with no transmitter prediction given its excitation back in turn; the types are those with the most neurons on paths of at most five connections of five contacts or more from the [[leg sugar cells]] to [[MN9]]. 2 seeds, 9 s.

- **No single type restores the path.** The most any gives [[MN9]] is 0.5 Hz ([[GNG141]], [[GNG157]]), against 64 Hz when all the unpredicted neurons excite. So the path needs several of these types at once, or types outside the 60.

## 20. Seeing by photoreceptors, and the eye of the animal

2026-11-14. Plan phase 5, stage 5. The simulated eye now has the ommatidia of the MaleCNS animal (880 left, 892 right), and the literature harness has a second path from the eye: the light on each ommatidium, as random events at up to 100 a second on its R7 and R8 photoreceptors (1,332 ommatidia, 2,628 neurons). The harness is 1,498 senses, 22,828 neurons driven, id `f80da04ea32fd174`. The brain does not hear the new channel unless a run switches it on.

**The two paths compared.** `flybench run crates/drosophila-core/experiments/seeing-by-photoreceptors.json`: the `turn` scenario (a striped drum at 1 rad/s round a tethered, walking fly, 10 s), `settled`, 4 seeds. 3 of 4 expectations met.

| Measure | Features (as before) | Photoreceptors only | Both | Blind | Photoreceptors only, [[histamine]] excites |
|---|---|---|---|---|---|
| Turn gain | 6.08 ± 0.23 | 0.004 ± 0.016 | 6.11 ± 0.28 | 0 ± 0.005 | -0.003 ± 0.042 |
| R7 and R8, Hz | 0 | 46.4 | 46.4 | 0 | 46.4 |
| T4a, Hz | 4.67 ± 0.54 | 0 | 4.70 ± 0.57 | 0 | 0 |
| HS cells, Hz | 55.3 ± 8.0 | 0 | 55.3 ± 8.0 | 0 | 0 |
| [[DNa02]], Hz | 28.3 ± 1.7 | 0.21 ± 0.17 | 29.4 ± 2.0 | 0.05 | 0.14 ± 0.08 |
| Whole network, thousand spikes/s | 60.5 ± 3.7 | 132 ± 2 | 183 ± 4 | 11.9 | 144 ± 2 |

- **The photoreceptors fire and nothing after them does.** Light on R7 and R8 adds 120 thousand spikes per second, all of it theirs. No motion cell fires and the fly does not turn. It is no different from a blind fly.
- **Their sign is not the reason.** With [[histamine]] excitatory, as in the published rule, the result is the same.
- **The likely reasons**, none tested: R7 and R8 are the colour photoreceptors, and motion vision runs through R1 to R6 (from memory), which the dataset does not assign to ommatidia and the harness does not drive; and a spiking model has no way for a photoreceptor's steady signal to release its targets ([[Q023 photoreceptor columns|Q023]], [[Q016 resting state|Q016]]).
- Adding the photoreceptors to the features changes nothing the features do.

**Everything that depends on sight, run again.** The measured features are now taken over the animal's ommatidia in place of a regular lattice, so sections 17 to 19 were run again under the new harness with the commands given there. Nothing changed in kind. The figures that moved:

| | Sections 17 to 19 | Now |
|---|---|---|
| `turn`: turn gain | 6.165 ± 0.230 | 6.083 ± 0.212 |
| `turn`: turn gain, sides crossed | -6.165 ± 0.230 | -6.047 ± 0.368 |
| `follow`: turn gain | 0.471 ± 0.028 | 0.455 ± 0.010 |
| `follow`: turn gain, sides crossed | -5.516 ± 0.141 | -5.487 ± 0.147 |
| `escape`: latency, s | 0.220 ± 0.021 | 0.230 ± 0.031 |
| `escape`: `answered` | 1.000 | 1.000 |
| `feed`: path in 20 s, mm | 388 ± 25 | 393 ± 9 |
| `floor-sugar`: path in 10 s, mm | 198.3 ± 6.0 | 196.6 ± 3.8 |
| Numb legs on sugar: path, intact and numb | 199 ± 3 and 194 ± 10 | 197 ± 4 and 199 ± 10 |
| The same with faint eyes | 183 ± 2 and 199 ± 4 | 182 ± 7 and 202 ± 3 |
| Whole network of a walking fly in a world, thousand spikes/s | 676 ± 4 | 735 ± 10 |

- `drink` and the two experiments on the bare brain are unchanged to the last digit: nothing in them is seen.
- With the two eyes no longer mirror images of each other, the sides-crossed runs are no longer the exact negative of the intact ones.
- Expectations met, all four experiments of section 19: 13 of 18, as before (16 of them were counted there, before two were added to *numb legs on sugar*).

## 21. What playback showed about the escape

2026-11-14. The first time a fly of the escape experiment was played back in the app, tick by tick (`escape-without-the-giant-fiber`, seed 0; the film is the backend's `film` command). It corrects two statements made from tables alone.

| Tick | Time, s | What happens |
|---|---|---|
| 150 | 3.00 | The ball appears, 58 mm from the fly |
| 154 | 3.08 | The proboscis starts to come out. It reaches 0.22 of full extension at tick 160 and is back by about tick 175 |
| 160 | 3.20 | The take-off command fires. The body starts the gentle take-off: a push of 100 ms |
| 162 | 3.24 | The jump command fires (the Giant Fiber). The body is already pushing off and ignores it |
| 164 | 3.28 | The body is off the ground at this tick and no other. By the body's constants the hop is about half a millimetre and 20 ms; the film, which has one frame a tick, shows no height at all |
| 178 | 3.56 | The ball passes where the fly was at tick 150. The fly is 13 mm away, having walked there |

- **The leap the score counts is the gentle take-off, not the jump.** The take-off neurons fire two ticks before the Giant Fiber, and the body carries out whichever comes first. With hover off a take-off is a hop of half a millimetre.
- **The fly is not struck because it walks on**, at 25 mm/s, not because it leaves the ground. The clock that walks and never leaps in time is not struck either.
- **The landing command fires once a second throughout**, at ticks 6, 56, 106 and so on, on the ground. That is the landing neurons answering image motion while the fly walks ([[Q009 image motion response|Q009]]).
- **The proboscis comes part of the way out when the ball looms**, for about 0.4 s, with nothing to taste ([[Q027 proboscis on looming|Q027]]).
- With the Giant Fiber silenced the run is the same but for the jump command, which never fires.

**Corrections to dated statements.** Section 17 said that the leap is a hop of about 27 mm that takes the fly out of the ball's path: that is the length of a jump, which is not what the fly does here, and the fly is clear of the ball by walking. Section 19 said that the take-off neurons fire in the same tick as the Giant Fiber: they fire two ticks, 40 ms, before it. The figures of both sections stand.

## 22. The tick: the five experiments at 20 ms and at 1 ms

2026-11-15, for [[Q030 the tick|Q030]]. The five experiments of `crates/drosophila-core/experiments/` as they are (a tick of 20 ms) and again with `tick_ms` 1 and nothing else changed: the same graph (`48585d6a`), harness (`f80da04e`), presets and seeds. `flybench run`, 13 arms in a world and 15 on the brain alone. The copies with the other tick were made for this and not kept.

- **Every expectation has the same verdict at both ticks**: 22 of 22 (16 met and 6 not met, the same ones).
- **The two experiments on the brain alone do not depend on the tick at all**: sugar at the proboscis and sugar on the legs, 15 arms, every measure the same to the last digit. There the input is held and nothing comes back from a body, so the brain makes the same steps however they are cut into ticks.
- **The three experiments in a world differ**, in 98 of their 244 measures. Firing rates of the neurons read differ by about a hundredth, within their spread over seeds (BDN2 52.4 against 53.0 Hz; R7 and R8 46.41 against 46.41; the whole brain's spikes by under 1%). The turn to a drum is the same (a gain of 6.08 against 6.07).
- **What moves is where the fly ends up and when things happen.** In the escape, how far the fly is from where it began after six seconds: 62 mm against 40 mm intact, 80 against 21 with the Giant Fiber silenced (spreads over seeds of 36 and 13). How far it turned: -3.8 against -6.7 rad. The path walked is the same to 3%: it is the heading that wanders, and a small difference early grows.
- **A latency is in whole ticks.** The escape's latency from the ball's appearing to the leap is 0.20 and 0.26 s at a tick of 20 ms, and 0.199 and 0.230 s at 1 ms (two flies: where every input is a held current the seeds give two runs, mirror images, as section 17 says). So the second fly leaps 30 ms sooner at the short tick, which is more than a tick's rounding and is the loop being quicker.
- **One count changes**: the rewired brain leaps at random ([[findings]], entry [[findings#25. A rewired brain leaps at random|25]]), and one of its two flies has a leap inside the window at 1 ms that it does not have at 20 ms. It still does not answer the ball by the experiment's measure.

What this does not show: that a tick of 1 ms is right. It shows that these experiments' conclusions do not hang on the tick, and which of their numbers do.

## 23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group

2026-11-20, for [[Q014 cause of runaway|Q014]], [[Q016 resting state|Q016]] and [[Q031 where glutamate excites|Q031]], after the sources of the model's footing were read into the vault. Five experiments written before they were run, in `crates/drosophila-core/experiments/`; the brain alone, graph `48585d6a`, harness `f80da04e`, 6 seeds each but for the two of the weight (12), `flybench run`. No model was changed. Rates are spikes per second per neuron; `spikes` is the whole network's spikes per second.

**The weight carried to another connectome** (`the-weight-carried-to-another-connectome.json`, `the-weight-carried-and-the-sugar-pathway.json`). The published signs; sugar on the labellum for 300 ms; the weight per contact scaled by four ratios between MaleCNS's contact counts and FlyWire's.

| Weight per contact | Where the ratio is from | `spikes` 200 to 700 ms after the sugar ended | [[MN9]] while the sugar is on |
|---|---|---|---|
| 0.275 mV | the published value | 1,212,944 ± 3,713 | 85.8 ± 6.2 |
| 0.217 mV (× 0.79) | the factor the dataset's authors apply to compare with FlyWire v783 ([[Berg 2026#^c13]]) | 838,737 ± 2,992 | 60.8 ± 7.6 |
| 0.185 mV (÷ 1.49) | the male CNS has 1.49 times the synapses of FAFB's newer synapse set ([[Scheffer 2025#^c03]]) | 628,786 ± 1,384 | 45.0 ± 8.1 |
| 0.160 mV (× 0.581) | the factor the same authors' preprint gives for the same step ([[Berg 2025#^c01]]) | 486,630 ± 1,750 | 41.0 ± 6.1 |
| 0.145 mV (÷ 1.9) | this project's count against the FlyWire v630 graph the weight was fitted on ([[plan]], section [[plan#8. Risks|8]]) | 151,996 ± 187,844 | 29.4 ± 5.7 |

- These two experiments were run with 12 seeds. At the three published ratios the network still fires without end after the input is gone. At the project's own ratio the spread is larger than the mean: some flies run away and some fall silent.
- The sugar pathway works at every one of these weights.
- The Kenyon cells fire at 122, 79.8, 56.5, 39.8 and 11.0 Hz in the five arms after the input has ended, and the projection neurons of the antennal lobe at 128, 109, 97.9, 88.8 and 34.6 Hz.

**The nose's own firing** (`the-noses-own-firing-settled.json`, `the-noses-own-firing-shiu.json`). Nothing is done to the fly. Every olfactory receptor neuron (2,639) is given random spikes at a spontaneous rate measured in the fly: 3.44 Hz ([[Kazama 2009#^c02]], DM4 receptor neurons) or 2.2 Hz ([[Tobin 2017#^c38]], DM6, inferred). Two further arms force random spikes on every neuron at 2 or 5 Hz, as [[Minnick 2026#^c43]] did: an experimenter's input. Measured over the second second of two.

| | Receptor neurons | Projection neurons | Local neurons of the antennal lobe | Kenyon cells | Descending neurons | `spikes` |
|---|---|---|---|---|---|---|
| `settled`, nothing | 0 | 0 | 0 | 0 | 0 | 0 |
| `settled`, receptor neurons at 3.44 Hz | 3.44 | 0.63 ± 0.32 | 4.70 ± 1.26 | 0.000 | 0.044 | 12,254 ± 1,625 |
| `settled`, receptor neurons at 2.2 Hz | 2.21 | 0.26 ± 0.02 | 2.11 ± 0.06 | 0 | 0.008 | 7,096 ± 57 |
| `settled`, 2 Hz forced on every neuron | 2.01 | 2.48 ± 0.39 | 6.75 ± 1.09 | 1.99 | 4.24 | 433,736 ± 3,921 |
| `settled`, 5 Hz forced on every neuron | 5.01 | 12.1 ± 1.5 | 27.4 ± 2.7 | 5.00 | 9.70 | 1,030,973 ± 5,045 |
| `shiu`, receptor neurons at 3.44 Hz | 14.3 | 132 | 184 | 124 | 9.65 | 1,231,188 ± 1,818 |
| `shiu`, receptor neurons at 2.2 Hz | 12.8 | 131 | 183 | 123 | 9.57 | 1,223,075 ± 1,726 |
| `shiu`, 2 Hz forced on every neuron | 39.3 | 559 | 955 | 133 | 36.4 | 3,659,327 ± 4,518 |
| `shiu`, 5 Hz forced on every neuron | 41.4 | 561 | 957 | 135 | 38.9 | 4,210,219 ± 4,358 |

- In the fly the projection neurons fire at 1 to 5 spikes a second with no odour ([[Kazama 2009#^c01]]). Under `settled` they fire at 0.63 and 0.26: below it. Under `shiu` at 131 and 132: the runaway.
- Under `settled` the network stays where the input puts it. With the receptor neurons at 3.44 Hz, 9,078 of the 12,254 spikes a second are the receptor neurons' own (our arithmetic: 2,639 × 3.44) and about 3,200 are everything else. Forced spikes at 2 Hz on 166,700 neurons are 333 thousand a second, and the network adds about 100 thousand; at 5 Hz, 834 thousand and about 200 thousand.
- Under `shiu` the receptor neurons' own firing is enough to start the runaway, and the receptor neurons themselves are then driven to 13 to 14 Hz by what comes back to them.

**What one sign of glutamate costs** (`what-one-sign-of-glutamate-costs.json`). `settled`; sugar, or sugar and bitter, on the labellum; the glutamate neurons of one group at a time made excitatory, the rest left inhibitory. The result looked for is the one the published article ties to the sign of glutamate: bitter lowers [[MN9]]'s answer to sugar ([[Shiu 2024#^c66]], [[Shiu 2024#^c34]]).

| Glutamate excites | Neurons | [[MN9]], sugar | [[MN9]], sugar and bitter | `spikes`, sugar |
|---|---|---|---|---|
| nowhere (the model as it is) | 0 | 22.8 ± 2.7 | 0 | 18,382 ± 1,151 |
| everywhere | 29,443 | 0.5 ± 0.6 | 22.2 ± 2.5 | 3,116,821 ± 12,160 |
| in the central brain (`cb_intrinsic`) | 6,705 | 0.8 ± 1.8 | 39.8 ± 12.7 | 2,011,117 ± 79,028 |
| in the optic lobes (`ol_intrinsic`, `visual_projection`, `visual_centrifugal`) | 19,921 | 15.2 ± 5.5 | 0 | 140,413 ± 10,983 |
| in the nerve cord (`vnc_intrinsic`) | 2,104 | 24.6 ± 1.3 | 0 | 19,145 ± 1,167 |
| in ascending and descending neurons | 231 | 23.4 ± 2.5 | 0 | 18,718 ± 826 |
| in motor neurons | 306 | 24.7 ± 6.7 | 0 | 21,412 ± 7,799 |

- The counts of neurons are from the dataset's table (`consensus_nt` glutamate, by `superclass`); the graph file has 29,302 glutamate neurons ([[sign policy explained]]), so a few of each group are not in it.
- Bitter abolishes the answer to sugar unless the glutamate neurons of the central brain excite. With those excitatory the network runs away (2 to 3 million spikes a second) and what [[MN9]] then does is not a response to taste.
- The sign of glutamate in the nerve cord, in ascending and descending neurons and in motor neurons makes no difference to this result. In the optic lobes it lowers the answer to sugar (15.2 against 22.8) and raises the whole network's firing eightfold with no light on the eye, and bitter still abolishes the answer.

What this does not show: what the sign of glutamate is in the fly, anywhere. It shows which groups this one result depends on.

Twenty-five expectations were written and fifteen were met. The ten not met: the four of the weight (the network does not fall quiet at any of the four ratios), the two lower bounds on the projection neurons under `settled` (they fire below the fly's 1 to 5 spikes a second), the two upper bounds under `shiu` (they fire at 130), and the two glutamate arms in which the network runs away.

## 24. The runaway: the loop through the nerve cord, and the authors' rule for the weight

2026-11-20, for [[Q014 cause of runaway|Q014]]. Two experiments written before they were run (`the-loop-through-the-nerve-cord.json`, 6 seeds; `the-authors-rule-for-the-weight.json`, 12 seeds); the brain alone, the published signs, graph `48585d6a`, harness `f80da04e`.

**The loop through the nerve cord** (hypothesis H5 of [[saturation]]). Sugar on the labellum for 300 ms at the published weight; measures from 200 to 700 ms after it ended.

| | `spikes` | Central brain, Hz per neuron | Nerve cord, Hz per neuron | Kenyon cells, Hz |
|---|---|---|---|---|
| Nothing silenced | 1,211,819 ± 4,318 | 32.9 | 3.44 | 122 |
| Ascending neurons silenced | 1,197,614 ± 6,525 | 32.7 | 3.67 | 122 |
| Descending neurons silenced | 1,144,404 ± 4,741 | 33.3 | 0.03 | 123 |
| The whole nerve cord and the ascending neurons silenced | 1,133,655 ± 3,737 | 32.8 | 0 | 122 |

- The central brain fires at 33 Hz a neuron whether or not the cord is there. What the cord adds is its own 3 Hz.

**The authors' rule for the weight.** The published weight was chosen so that sugar-sensing neurons at 100 Hz gave about 80% of the proboscis motor neuron's greatest firing ([[Shiu 2024#^c16]]); on FlyWire with that weight [[MN9]] fires at 67.0 ± 4.7 Hz in this project's run (section [[fidelity#3. The published results on FlyWire|3]]) and at 68.3 ± 3.6 in another group's ([[An 2026#^c13]]). Here sugar is held at 100 Hz on MaleCNS for a second and the measures are taken over its second half.

| Weight per contact | [[MN9]], Hz | `spikes` |
|---|---|---|
| 0.275 mV | 79.2 ± 7.2 | 1,219,272 ± 4,136 |
| 0.25 mV | 61.4 ± 9.7 | 1,086,984 ± 6,645 |
| 0.225 mV | 49.6 ± 5.1 | 944,288 ± 4,389 |
| 0.2 mV | 37.5 ± 6.3 | 738,160 ± 4,612 |
| 0.175 mV | 35.3 ± 8.7 | 367,728 ± 272,615 |
| 0.15 mV | 14.4 ± 4.1 | 43,819 ± 112,277 |

- [[MN9]] reaches FlyWire's 67 Hz between 0.25 and 0.275 mV: by the authors' own rule the weight for MaleCNS is the published one to within a tenth.
- At every weight from 0.2 mV up the network is in its saturated state while the sugar is on; at 0.175 and 0.15 mV some flies are and some are not.
- The inputs are not the same on the two connectomes: 34 sugar cells of the labellum here against the 21 the published model drives on FlyWire. And [[MN9]]'s rate here is read in a saturated network, which FlyWire's is not.

## 25. Where MaleCNS's extra contacts are, and a correction class by class

2026-11-20, for [[Q014 cause of runaway|Q014]], hypothesis H2.

**The comparison** (`uv run python scripts/contact-counts/compare.py ~/.drosophila <FlyWire's table of neuron annotations>`). The tables of connections the two graphs are built from: MaleCNS v1.0, the neurons of the brain, against FlyWire materialisation 783 as the published model's files give it. A cell type is matched by name (a male neuron's `flywireType`, its `type` where that is empty). Kept: pairs of types with the same number of cells in both animals and at least 20 contacts in the female; 99,810 pairs. The figure is male contacts over female, summed over the pairs, with the median pair after it.

| Connections | Pairs of types | Male over female, summed | Median pair |
|---|---|---|---|
| All | 99,810 | 1.54 | 1.39 |
| Central brain onto central brain | 67,213 | 1.53 | 1.38 |
| of those, where each type also contacts the other | 12,344 | 1.69 | 1.52 |
| of those, a type onto itself | 502 | 2.39 | 1.74 |
| Onto descending neurons | 13,719 | 1.62 | 1.49 |
| Onto the motor neurons of the brain | 1,123 | 1.37 | 1.11 |
| Visual projection neurons onto central brain | 3,761 | 1.25 | 1.14 |
| Optic lobe onto optic lobe | 245 | 1.23 | 1.07 |
| From the local neurons of the antennal lobe | 1,593 | 1.93 | 1.84 |
| Onto the local neurons of the antennal lobe | 1,310 | 2.07 | 2.02 |
| From Kenyon cells | 18 | 2.49 | 2.17 |
| From dopamine neurons | 116 | 2.53 | 2.25 |
| From mushroom body output neurons | 1,123 | 1.20 | 1.09 |
| From projection neurons of the antennal lobe | 3,511 | 1.44 | 1.18 |
| Onto projection neurons of the antennal lobe | 1,757 | 1.68 | 1.59 |

- With only connections of at least 5 contacts counted in both, the figures move by a few hundredths (1.55 overall; a type onto itself 2.53).
- The two animals differ in sex as well as in how they were imaged and how their synapses were found; this comparison cannot tell those apart. Most optic lobe types do not pass the test of equal cell numbers, so the optic lobe's rows rest on few pairs.
- The 1.9 of [[plan]], section [[plan#8. Risks|8]], is input contacts per neuron over the whole graph, a different measure.

**The correction as an experiment** (`contacts-brought-to-the-other-connectomes-class-by-class.json`, `contacts-class-by-class-and-the-sugar-pathway.json`; the published signs; 12 seeds; sugar on the labellum for 300 ms). A scale for all the outputs of a class is coarse beside a comparison by pair of types.

| | `spikes` 200 to 700 ms after the sugar ended | Central brain, Hz | Kenyon cells, Hz | Local neurons of the antennal lobe, Hz | [[MN9]] while the sugar is on |
|---|---|---|---|---|---|
| The published model | 1,212,944 ± 3,713 | 32.9 | 122 | 180 | 85.8 ± 6.2 |
| Weight divided by 1.54 (0.179 mV) | 598,109 ± 1,838 | 17.2 | 53.1 | 145 | 46.5 ± 4.9 |
| The same, and the outputs of the antennal lobe's local neurons, the Kenyon cells and the dopamine neurons scaled by the rest of their excess (0.80, 0.62, 0.61) | 417,428 ± 1,916 | 11.7 | 21.0 | 138 | 45.8 ± 6.2 |
| The published weight, and only those three classes' outputs brought to FlyWire's counts (0.52, 0.40, 0.40) | 635,753 ± 6,073 | 15.5 | 16.7 | 163 | 88.8 ± 11.3 |

- Bringing three classes' outputs to FlyWire's counts halves what remains and leaves the sugar pathway as strong as in the published model. No arm brings the network to rest: the antennal lobe's local neurons still fire at 138 to 163 Hz and its projection neurons at 88 to 103.

## 26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing

2026-11-21, for [[Q014 cause of runaway|Q014]]. The published model throughout. Experiments written before they were run; the brain alone, graph `48585d6a`, harness `f80da04e`, 12 seeds unless said. The bench was given a rule for this, a scale for each connection looked up in a table by the two neurons' cell types ([[bench]]), and `uv run validate counts` writes the tables.

**The tables.** For each pair of MaleCNS cell types matched by name to FlyWire types with at least 20 contacts in the female, the number that brings the male's count to the female's.

| Table | Pairs of matched types | Pairs of MaleCNS types | Share of the contacts of the male's brain | Male over female, summed |
|---|---|---|---|---|
| Types with the same number of cells in both animals | 99,810 | 104,739 | 13% | 1.54 |
| Any matched types, compared by the contacts onto one receiving cell | 210,155 | 236,504 | 76% | 1.74 |

- The first leaves out most of the brain, and the types the runaway lives in: Kenyon cells and most of the antennal lobe differ in cell number between the two animals.
- 1.74 is the preprint's factor to within a hundredth (1/0.581 = 1.72; [[Berg 2025#^c01]]).

**Counts pair by pair** (`contacts-brought-to-the-other-connectomes-pair-by-pair.json`, `contacts-pair-by-pair-and-the-sugar-pathway.json`). Sugar on the labellum for 300 ms. Counts are kept to a tenth of a contact, with the weight a tenth of the published one.

| | `spikes` 200 to 700 ms after the sugar ended | Central brain, Hz | [[MN9]] while the sugar is on |
|---|---|---|---|
| The published model | 1,212,944 ± 3,713 | 32.9 | 85.8 ± 6.2 |
| Every count times 0.651 | 600,107 ± 1,940 | 17.2 | 45.0 ± 5.5 |
| Counts by pair, equal cell numbers; the rest times 0.651 | 624,006 ± 1,621 | 17.8 | 70.0 ± 10.3 |
| The same; the rest left alone | 1,095,167 ± 5,474 | 30.8 | 105 ± 2.6 |
| Every count times 0.575 | 475,622 ± 1,823 | 13.7 | 39.4 ± 4.9 |
| Counts per receiving cell; the rest times 0.575 | 406,962 ± 128,613 | 11.8 | 69.2 ± 10.1 |

- With three quarters of the brain's contacts brought to FlyWire's, type by type, the network still fires without end. The correction by pair helps the sugar pathway (69 Hz against 39) and hardly helps stability.

**Signs carried from FlyWire** (`signs-carried-from-the-other-connectome.json`, `signs-carried-and-the-sugar-pathway.json`). For each matched name, the sign the published model's own FlyWire files give its neurons against the sign the published rule gives it on MaleCNS, each weighed by output contacts. 7,319 names are matched; 174 differ, holding 1.7% of the matched types' output contacts: 119 excite here and inhibit there (122 MaleCNS types), 55 the other way (62 types). By the male's predicted transmitter, the largest group of the first kind has no usable prediction here ("unclear": 1.05 million contacts onto types FlyWire has as glutamate or GABA); then types predicted cholinergic here and GABA or glutamate there; and R7, histamine here and glutamate there.

| | `spikes` after the sugar ended | Central brain, Hz | Kenyon cells, Hz | [[MN9]] while the sugar is on | `spikes` while it is on |
|---|---|---|---|---|---|
| The published model | 1,212,944 ± 3,713 | 32.9 | 122 | 85.8 ± 6.2 | 1,226,522 |
| The 122 types FlyWire has as inhibitory made inhibitory | 44,813 ± 7,252 | 0.08 | 0 | 43.5 ± 10.8 | 63,663 |
| Those, and the 62 it has as excitatory made excitatory | 1,494,847 ± 6,265 | 35.9 | 127 | 80.0 ± 26.2 | 1,007,069 |
| Counts per receiving cell | 406,962 ± 128,613 | 11.8 | 25.5 | 69.2 ± 10.1 | 316,248 |
| FlyWire's signs both ways and counts per receiving cell | 0 | 0 | 0 | 56.9 ± 5.7 | 14,730 ± 904 |

- With FlyWire's signs and FlyWire's counts on the matched types, MaleCNS answers sugar and falls silent when it ends, as FlyWire does (there: [[MN9]] at 67 Hz and about 9,700 spikes a second at 100 Hz of sugar, section [[fidelity#3. The published results on FlyWire|3]]).
- The inhibitory signs alone, at the published weight and counts, take the network after sugar from 1.2 million spikes a second to 45 thousand.

**Which of the 122 the quiet state needs** (the screen `which-inhibitory-signs-the-quiet-state-needs.json`, 2 seeds): from the arm with the 122 made inhibitory (37,956 spikes a second after sugar), one type at a time is given its MaleCNS sign back.

| Type given back its excitation | Neurons | `spikes` after the sugar ended | Predicted here | Sign in the published model's FlyWire files | FlyWire's later annotation |
|---|---|---|---|---|---|
| [[GLNO]] | 4 | 1,050,903 | unclear | inhibitory | GABA |
| ALBN1 | 2 | 1,021,238 | unclear | inhibitory | GABA |
| AN07B004 | 2 | 1,020,569 | acetylcholine | inhibitory | GABA |
| GNG572 | 3 | 1,010,701 | unclear | inhibitory | dopamine |
| WEDPN16_d | 6 | 537,384 ± 677,117 | acetylcholine | inhibitory | GABA |
| MN11D | 3 | 534,250 ± 682,169 | acetylcholine | inhibitory | acetylcholine |
| GNG578 | 2 | 530,032 ± 694,161 | unclear | inhibitory | GABA |
| MN7 | 4 | 439,793 ± 568,114 | unclear | inhibitory | acetylcholine |

- The sign compared is the one in the files the published model was run from. FlyWire's later table of annotations gives a predicted transmitter of its own, and for three of the eight it would not make the type inhibitory under the published rule: the two motor neurons and GNG572.
- Each of the first four alone brings the whole runaway back; the next four in one fly of two. For the other 114 types the figure does not move by more than 15 thousand.
- [[lLN1_bc]] is not among the 174: both datasets' labels make it excitatory under the published rule.
- The reverse screen (`which-single-sign-calms-the-runaway.json`, 2 seeds): on the published model, no one of the 122 made inhibitory alone calms it. The largest change is 50 thousand spikes a second of 1.2 million (lLN2T_d), then [[GLNO]] (36 thousand) and GNG572 (27 thousand). The quiet state needs all of the first four at once.

**After every sense in turn** (`quiet-after-every-sense-in-turn.json`, 6 seeds): sugar, bitter, eight glomeruli of smell, a looming object, image motion and the walking drive, 200 ms each, then nothing; measured from 200 to 700 ms after the last.

| | `spikes` | Central brain, Hz | Local neurons of the antennal lobe, Hz | Projection neurons, Hz | Kenyon cells, Hz |
|---|---|---|---|---|---|
| The published model | 1,212,901 ± 4,665 | 32.9 | 180 | 128 | 123 |
| FlyWire's inhibitory signs | 1,019,164 ± 2,501 | 28.0 | 153 | 103 | 117 |
| FlyWire's inhibitory signs and counts per receiving cell | 341,977 ± 1,101 | 9.95 | 111 | 67.9 | 20.9 |
| FlyWire's signs both ways and counts per receiving cell | 474,640 ± 28,787 | 13.2 | 134 | 90.0 | 32.0 |
| `settled` | 4,496 ± 22 | 0 | 0 | 0 | 0 |

- What ends the runaway after sugar does not end it after these. What is left is in the antennal lobe and the mushroom body.

**The published model on FlyWire with its nose firing** (`uv run validate flywire-smell`): FlyWire v783 (file `8a5358d3`), the published signs and weight, the 2,279 olfactory receptor neurons driven for one second, 4 trials.

| Drive, Hz | Whole network, spikes per second | Neurons active | Receptor neurons, Hz | Projection neurons, Hz | Local neurons of the antennal lobe, Hz | Kenyon cells, Hz |
|---|---|---|---|---|---|---|
| 2.2 | 473,567 ± 1,468 | 10,539 | 7.5 | 83.1 | 129.0 | 31.2 |
| 3.44 | 479,017 ± 675 | 10,554 | 8.7 | 83.5 | 129.5 | 31.4 |
| 20 | 542,911 ± 262 | 10,741 | 24.5 | 87.8 | 133.6 | 34.3 |
| 100 | 801,668 ± 812 | 11,309 | 101.4 | 101.9 | 145.5 | 42.7 |

- At the receptor neurons' resting rate the published model, on the connectome it was made for, drives the projection neurons to 83 Hz (in the fly: 1 to 5, [[Kazama 2009#^c01]]) and hardly changes when the drive is raised ninefold. About 10,500 of 138,639 neurons take part; the rest of the brain stays out of it, which is the difference from MaleCNS.
- The drive was held for the whole second; whether the activity outlasts it on FlyWire was not run.

## 27. The unpredicted neurons signed by their lineage, and what is then left

2026-11-24, for [[Q014 cause of runaway|Q014]] and [[Q012 lln1 bc sign|Q012]]. The published model on MaleCNS, the brain alone, graph `48585d6a`, harness `f80da04e`; experiments written before they were run. No preset was changed.

**What the datasets' own tables say of the eight cell types of section 26.** From the MaleCNS tables and the ground-truth table they use ([[Neurotransmitter ground truth]], read as data; the articles it cites were not read).

| Type | Lineage | What its lineage's other neurons are | Ground truth |
|---|---|---|---|
| [[GLNO]] | LALv1_dorsal | 167 of 171 glutamate; the other 4 are [[GLNO]] | 84 neurons of the lineage glutamate, by a study the table cites as Wolff et al. 2024 |
| WEDPN16_d | LALa1_posterior | all 173 acetylcholine by the dataset's consensus; both datasets' predictors call two neurons of it GABA | none |
| AN07B004 | 07B | | acetylcholine, by a study the table cites as Lacin et al. 2019; both datasets' predictors call its two neurons GABA, at a confidence above 0.8 |
| ALBN1, GNG572, GNG578, MN11D, MN7 | none assigned | | none |

- For [[GLNO]] the lineage says glutamate, which the published rule makes inhibitory: the same sign as FlyWire's label and as `settled`, now with a reason.
- For AN07B004 and WEDPN16_d the lineage says acetylcholine, against FlyWire's label.

**Unpredicted neurons and lineage.** Of the 3,177 neurons with no usable prediction, 1,003 have a brain lineage and 846 a nerve cord lineage in the dataset's table. A lineage is taken to have a clear transmitter when at least 90% of its predicted neurons, ten or more, share one: 163 of 199 brain lineages and 53 of 73 cord lineages.

| | Unpredicted neurons in a lineage with a clear transmitter | GABA | Glutamate | Acetylcholine | Other |
|---|---|---|---|---|---|
| Brain lineages | 365 | 199 | 46 | 116 | 4 |
| Nerve cord lineages | 204 | 132 | 15 | 34 | 23 |

- Of all predicted neurons about one in eight is GABA (22,069 of 163,523). Among the unpredicted neurons that a lineage can speak for, more than half are. Of the 1,396 unpredicted neurons whose cell type is matched to FlyWire, 794 are inhibitory in the published model's FlyWire files and 602 excitatory.

**The lineage rule after sugar** (`unpredicted-neurons-signed-by-their-lineage.json`, `signed-by-lineage-and-the-sugar-pathway.json`, 12 seeds; sugar on the labellum for 300 ms).

| | `spikes` 200 to 700 ms after | [[MN9]] while the sugar is on | `spikes` while it is on |
|---|---|---|---|
| The published model | 1,212,944 ± 3,713 | 85.8 ± 6.2 | 1,226,522 |
| Unpredicted neurons of GABA and glutamate lineages inhibit | 1,159,121 ± 4,447 | 86.0 ± 3.8 | 1,172,128 |
| The same, and unpredicted motor neurons inhibit | 1,159,168 ± 2,142 | 85.2 ± 7.7 | 1,169,518 |
| By lineage; the unpredicted neurons with no such lineage have no effect | 254,400 ± 381,077 | 37.5 ± 10.9 | 168,790 ± 201,966 |
| The same, with counts per receiving cell | 0 | 53.8 ± 12.4 | 14,211 ± 1,045 |

- The lineage rule alone does not calm the network: three of the four types that each bring the runaway back have no lineage. With the unpredicted neurons that nothing speaks for given no effect, and FlyWire's counts, MaleCNS answers sugar and falls silent, with AN07B004 left excitatory as its ground truth has it.

**Candidates beside `settled`** (`candidates-and-sugar-on-the-legs.json`, `candidates-and-sugar-with-bitter.json`, `candidates-quiet-after-every-sense.json`, 6 seeds). "By lineage": unpredicted neurons take their lineage's sign, the rest of them have no effect, counts per receiving cell. "Then FlyWire": an unpredicted neuron with no lineage takes the sign of the FlyWire type it is matched to.

| | `settled` | By lineage | By lineage, then FlyWire | The same signs, published counts |
|---|---|---|---|---|
| Sugar at the labellum: [[MN9]], Hz | 22.8 ± 2.7 | 52.6 ± 4.0 | 56.9 ± 3.8 | 33.4 ± 10.4 |
| Sugar and bitter: [[MN9]], Hz | 0 | 0 | 0.08 | 0.17 |
| Sugar at the labellum: `spikes` | 18,382 | 14,303 | 15,082 | 740,163 ± 394,636 |
| Sugar on the legs: [[MN9]], Hz | 0 | 0 | 0 | 20.2 ± 10.3 |
| Sugar on the legs: DNg103, AN01B004, AN05B106, Hz | 148, 59.5, 81.8 | 134, 56.7, 67.6 | 135, 57.6, 68.6 | 167, 56.6, 85.3 |
| Sugar on the legs: `spikes` | 64,272 | 49,770 | 50,330 | 795,565 ± 441,609 |
| After every sense in turn: `spikes` | 4,496 ± 22 | 281,111 ± 2,376 | 364,924 ± 1,843 | 1,024,352 ± 6,983 |
| After every sense: local neurons of the antennal lobe, Hz | 0 | 105 | 114 | 156 |
| After every sense, with [[lLN1_bc]] made inhibitory as well: `spikes` | | 545 ± 1,335 | | |

- At the labellum the lineage rule gives the proboscis motor neuron 53 Hz to sugar, nearer FlyWire's 67 than `settled`'s 23, and bitter still stops it.
- Sugar on the legs reaches its relays under every candidate and the proboscis motor neuron under none that is stable. It gets there only in the arm that is saturated.
- After the other senses the antennal lobe keeps firing under every candidate. With the 30 neurons of [[lLN1_bc]] made inhibitory as well, which is the one change of `settled` that has no source, the lineage rule leaves 545 spikes a second.

## 28. Glutamate by the receiving cell, in the eye

2026-11-24, for [[Q031 where glutamate excites|Q031]], hypothesis H2. `glutamate-by-the-receiving-cell-in-the-eye.json`; a world (the striped drum of section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]), `settled`, 4 seeds, the light on each ommatidium put on its R7 and R8 and no measured feature of the image given to the brain.

**Where the sign can be read from receptors.** By the data of [[Davis 2020]] ([[glutamate receptor calls by cell type]]) the chloride channel is called off in [[L1]], Dm9, Tm9, T1 and the photoreceptors. What glutamate neurons give those types in MaleCNS:

| Receiving type | Input contacts | From glutamate neurons | Mostly from |
|---|---|---|---|
| R8 | 104,828 | 72,258 (69%) | Dm9 68,542 |
| R7 | 133,378 | 76,991 (58%) | Dm9 72,334 |
| Dm9 | 156,951 | 25,541 (16%) | Dm8b 10,322, Dm8a 8,129, Dm9 4,457 |
| T1 | 406,118 | 62,514 (15%) | Dm6 25,476, Dm19 18,018 |
| Tm9 | 208,247 | 22,511 (11%) | Dm12 12,144, Mi13 5,037 |
| [[L1]] | 368,682 | 2,660 (1%) | Dm9 1,026, Dm1 781 |
| Tm5c ([[Karuppudurai 2014#^c13]]) | 207,280 | 38,695 (19%) | aMe17e 7,179, Dm9 5,861 |

- These are 0.5% of the 53 million contacts glutamate neurons make, and more than half of everything the inner photoreceptors receive.

**The arms.** The model's sign for glutamate reversed onto those receiving types; and onto Tm5c as well.

| | R7 and R8, Hz | Dm8, Dm9, Tm5c, Tm9, T1, [[L1]], Mi1, T4a | Optic lobe, Hz per neuron | Turn with the drum |
|---|---|---|---|---|
| The model's signs | 46.4 | 0 | 0.002 | 0.004 ± 0.016 |
| Glutamate excites the cells without the channel | 46.4 | 0 | 0.002 | 0.004 ± 0.016 |
| The same, and onto Tm5c | 46.4 | 0 | 0.002 | 0.004 ± 0.016 |

- Every measure is the same in the three arms to the last digit. The cells whose glutamate would now excite do not fire: the photoreceptors' histamine inhibits their targets, and a silent cell sends nothing, whatever its sign.

## 29. The antennal lobe: its local neurons' signs, on FlyWire and on MaleCNS

2026-11-24, for [[Q012 lln1 bc sign|Q012]] and [[Q014 cause of runaway|Q014]]. No preset was changed.

**What the two datasets predict of the local neurons.** FlyWire v783, the signs of the published model's files: of 429 local neurons of the antennal lobe 166 excite, with 494,901 of the local neurons' 758,902 output contacts; the 30 of the type [[lLN1_bc]] alone have 112,184. MaleCNS, the dataset's consensus: of 420, 137 acetylcholine, 115 GABA, 99 glutamate, 67 with no usable prediction, 2 octopamine. By staining in the fly, one to four local neurons in a hundred of those counted are cholinergic ([[Chou 2010#^c08]], [[Chou 2010#^c09]], [[Seki 2010#^c03]]).

**FlyWire with its nose firing** (`uv run validate flywire-smell`; the published model, the olfactory receptor neurons driven for one second, 4 trials).

| Signs | Drive, Hz | Whole network, spikes per second | Projection neurons, Hz | Local neurons, Hz | Kenyon cells, Hz |
|---|---|---|---|---|---|
| As published | 2.2 | 473,567 | 83.1 | 129.0 | 31.2 |
| As published | 20 | 542,911 | 87.8 | 133.6 | 34.3 |
| As published | 100 | 801,668 | 101.9 | 145.5 | 42.7 |
| [[lLN1_bc]] inhibitory | 2.2 | 187,674 | 42.7 | 91.1 | 4.5 |
| [[lLN1_bc]] inhibitory | 20 | 267,768 | 50.6 | 98.8 | 7.3 |
| [[lLN1_bc]] inhibitory | 100 | 624,768 | 75.4 | 118.7 | 25.3 |
| Every local neuron inhibitory | 2.2 | 7,540 | 0.1 | 0.6 | 0.0 |
| Every local neuron inhibitory | 20 | 60,483 | 2.2 | 7.3 | 0.0 |
| Every local neuron inhibitory | 100 | 290,528 | 17.6 | 30.8 | 0.9 |

- With the published signs the lobe is saturated at the receptor neurons' resting rate. With every local neuron inhibitory the projection neurons' rate follows the drive. One type made inhibitory is not enough on FlyWire.

**MaleCNS at rest** (`the-antennal-lobe-at-rest.json`, 6 seeds). Every arm is the lineage rule of section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]] with counts per receiving cell, and gives the olfactory receptor neurons their resting 3.44 Hz and nothing else. In the fly the projection neurons then fire at 1 to 5 spikes a second ([[Kazama 2009#^c01]]).

| | Projection neurons, Hz | Local neurons, Hz | Kenyon cells, Hz | `spikes` | After every sense in turn: `spikes` |
|---|---|---|---|---|---|
| The lineage rule; cholinergic local neurons excite all they contact | 56.7 | 107 | 13.8 | 298,075 | 281,111 |
| Their chemical contacts onto projection neurons removed ([[Yaksi 2010#^c37]]) | 0.002 | 67.6 | 0 | 40,105 | 32,116 |
| Every local neuron predicted cholinergic made inhibitory ([[Chou 2010#^c04]]) | 0.17 | 1.6 | 0 | 12,274 | 3,361 |
| Only [[lLN1_bc]] made inhibitory, as `settled` has it | 0.34 | 4.0 | 0 | 15,620 | 545 |

- The last column is `the-antennal-lobe-after-every-sense.json`: the same arms with no resting input, six senses for 200 ms each and then nothing.
- Taking away only the cholinergic local neurons' contacts onto projection neurons silences the projection neurons and leaves the local neurons exciting each other at 68 Hz.
- In the two arms that are stable the projection neurons fire at 0.2 to 0.3 spikes a second, below the fly's 1 to 5.

## 30. The preset lineage

2026-11-24. The preset `lineage` ([[D002 the lineage preset|D002]]; [[deviations#9. The lineage preset|deviations, section 9]]): the published model with six rules for its signs and its weight. MaleCNS, the brain alone unless said, graph `48585d6a`, harness `f80da04e`. It is not the default.

**What the preset changes.** By `uv run validate lineage`: 163 of 203 brain lineages and 53 of 76 nerve cord lineages have one fast transmitter for at least 90% of their predicted neurons (ten or more). Of the 3,177 neurons with no usable prediction a lineage speaks for 569: 331 GABA, 61 glutamate, 150 acetylcholine, 27 of monoamine lineages. The weight is 0.275 mV × 0.609 = 0.167 mV. *(Note, 2026-11-30: `lineage.py` double-counted 30 unpredicted neurons appearing in both `itoleeHl` and `trumanHl`; the deduplicated count is 539 unique neurons: 329 GABA, 57 glutamate, 126 acetylcholine, 26 monoamine, and 1 conflict `DNg66` [`LB0` GABA / `00B` octopamine], now given no fast effect in `lineage.json`. Likewise, the 0.575 ratio in the second row of the table below came from summing raw rather than per-receiving-cell scaled female contacts in `counts.py`; fixed on 2026-11-30 to 0.616, while the 0.609 ratio used by `lineage` stays 0.609.)*

**The ratio of the two connectomes' counts, by how it is taken** (`uv run validate counts`; female contacts over male, over matched pairs of cell types).

| Which pairs | How compared | Ratio |
|---|---|---|
| Both types have the same number of cells in both animals; at least 20 contacts in the female | the pair's contacts | 0.651 |
| Any matched types; at least 20 contacts in the female | the contacts onto one receiving cell | 0.575 |
| Any matched types; at least 20 contacts in both | the contacts onto one receiving cell | 0.609 |

- The second leaves in pairs that are small in the male and not those that are small in the female, which pulls it down; the third is the one the preset uses. By pair of superclasses the third runs from 0.15 (sensory neurons of the brain onto each other) to 0.83 (central brain onto the brain's motor neurons), with central brain onto central brain at 0.59 and sensory onto central brain at 0.37.
- The table by pair of cell types has scales from 0.004 to 378; five connections of 152 million would exceed what an edge can store.

**The preset, with its weight varied, beside `settled`** (`the-lineage-preset-after-every-sense.json`, `the-lineage-preset-at-rest.json`, `the-lineage-preset-and-sugar-with-bitter.json`; 6 seeds).

| | After every sense in turn: `spikes` | Nose at rest: projection neurons, Hz | Sugar: [[MN9]], Hz | Sugar and bitter: [[MN9]], Hz | Sugar: `spikes` |
|---|---|---|---|---|---|
| The published model | 1,212,901 | 131 | 85.8 | | 1,226,522 |
| `lineage` (0.167 mV) | 2,969 ± 4 | 0.30 ± 0.04 | 11.2 ± 2.6 | 0 | 11,020 |
| Its signs at the published 0.275 mV | 41,529 ± 8,327 | 0.55 ± 0.05 | 18.9 ± 4.0 | 0 | 51,000 |
| Its signs at `settled`'s 0.2 mV | 5,304 ± 801 | 0.38 ± 0.04 | 22.2 ± 1.0 | 0 | 18,660 |
| Its signs, counts by pair of cell types | 3,362 ± 60 | 0.19 ± 0.02 | 44.3 ± 5.7 | 0 | 12,684 |
| Its signs, counts by pair of superclasses | 2,022 ± 24 | 0.07 ± 0.01 | 6.1 ± 2.3 | 0 | 8,404 |
| `settled` | 4,496 ± 22 | 0.63 ± 0.32 | 22.8 ± 2.7 | 0 | 18,382 |

- The published model's figures are from sections [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]] and 26, under their protocols.
- With the preset's signs the network comes back to rest at every weight but the published one, where the nerve cord keeps 1.2 Hz a neuron.
- In the fly the projection neurons rest at 1 to 5 spikes a second ([[Kazama 2009#^c01]]); every arm is below it.
- The answer to sugar depends on how the counts are corrected more than on anything else here: 6 to 44 Hz across the arms. On FlyWire the published model gives 67 Hz (section [[fidelity#3. The published results on FlyWire|3]]); the sugar cells driven are not the same set.

**The five standing experiments under the preset** (sugar at the proboscis, sugar on the legs, numb legs on sugar, the escape without the Giant Fiber, seeing by photoreceptors; the files as they are with their base changed, copies not kept).

- **The same verdict on all 22 expectations as `settled`**: 16 met and 6 not met, the same six.

| | `settled` | `lineage` |
|---|---|---|
| Sugar at the proboscis: [[MN9]], Hz | 22.1 ± 3.7 | 10.8 ± 2.0 |
| The proboscis out, share of the time | 0.72 | 0.35 |
| Walking drive: BDN2, Hz | 23.5 | 35.5 |
| Walking with sugar at the proboscis: walking forwards | 0.011 | 0.141 |
| Walking with sugar on the legs: walking forwards (without: 0.53 and 0.66) | 0.19 | 0.55 |
| Sugar on the legs: [[MN9]], Hz | 0 | 0 |
| The escape: answered | 1.00 | 1.00 |
| The drum, measured features: turn gain | 6.08 ± 0.23 | 6.47 ± 0.12 |
| The drum, photoreceptors only: turn gain | 0.004 | 0.000 |

- Under `lineage` the fly halts less at food: it still slows with sugar at the proboscis and hardly slows with sugar on the legs.


## 31. What MaleCNS holds of the eye's first cells

2026-11-24, for [[Q023 photoreceptor columns|Q023]] and the design of the graded neuron ([[graded neurons]]). Counted from the published model's graph file by [survey.py](../../scripts/eye-cells/survey.py); no simulation. The signs in the third table are the ones the presets `settled` and `lineage` give (histamine, GABA and glutamate inhibit).

**How many neurons, and how many connections leave them.**

| | |
|---|---|
| Neurons of the optic lobes (intrinsic 89,403, photoreceptors 6,098) | 95,501 of 166,700 |
| Connections out of them | 10,941,710 of 25,582,938 |
| Contacts on those connections | 44,636,121 of 124,177,617 |
| Of those connections, onto one another | 8,890,719 |
| Connections out of one such neuron, mean (the other neurons: 206) | 115 |

**The outer photoreceptors are half missing.** The dataset has 3,377 neurons of type `R1-R6`, none with a column. An eye of about 890 columns with six each would have about 5,300 a side, about 10,600 in all (our arithmetic, from the 892 and 880 columns of [[Q023 photoreceptor columns|Q023]]).

| Cell of the lamina | Cells | With any contact from `R1-R6` | Median contacts where any | Share of the type's input contacts |
|---|---|---|---|---|
| [[L1]] | 1,776 | 809 | 123 | 35% |
| L2 | 1,779 | 814 | 126 | 23% |
| L3 | 1,772 | 782 | 23 | 12% |
| L4 | 1,770 | 653 | 2 | 2% |
| Lai (the amacrine cell) | 86 | 75 | 46 | 68% |
| T1 | 1,777 | 641 | 4 | 1% |

- **More than half of the L1 and L2 cells have no outer photoreceptor at all** (967 of 1,776 and 965 of 1,779). Light on the `R1-R6` neurons that are there reaches under half of the columns, and those through an incomplete set of cells. The authors of the connectome of a male fly's right optic lobe (from memory the same animal as MaleCNS, its optic lobe published first) say why: the lamina is the least complete part, cut at its edges, with the photoreceptors' axons hard to segment ([[Nern 2025#^c34]]), and they estimate the number of R1 to R6 as six to a column because they cannot count them ([[Nern 2025#^c25]]).
- **Only L1 and the inner photoreceptors carry the column the project added** (`eye_column`: 1,764 L1, 2,628 R7 and R8). The dataset's own two coordinates of a column (`assignedOlHex1`, `assignedOlHex2`) are in the neuron table as numbers and are not yet read by the core.

**What each early cell type receives**, contacts per receiving cell summed over the senders of one type, with the sign the presets give; the largest few.

| Receiving type | Input |
|---|---|
| L1 | R1-R6 −58, L5 +31, C2 −26, Mi1 +19, Tm3 +16 |
| L2 | C3 −69, R1-R6 −61, Dm15 −22, Dm6 −22, C2 −20 |
| L3 | Dm12 −62, R1-R6 −13, C2 −11 |
| L5 | L1 −76, L2 +48, Tm2 +25, C2 −21 |
| Mi1 | L1 −80, L5 +43, Pm2b −36, Mi13 −22, L3 +20 |
| Tm3 | L1 −74, Mi1 +61, L5 +50, Tm3 +28 |
| Tm1 | L2 +116, Pm2b −37, Pm2a −32, Mi13 −22 |
| Tm2 | L2 +125, Dm13 −25, L4 +25, Mi13 −22 |
| Mi4 | L5 +40, TmY16 −24, Dm4 −22, Mi9 −20, Mi1 +17 |
| Mi9 | L3 +54, Mi4 −47, Tm2 +20, Dm12 −16 |
| Tm9 | L3 +28, Mi4 −18, CT1 −10 |
| T4a | Mi1 +68, Tm3 +30, Mi9 −22, T4a +19, CT1 −14, Mi4 −13 |
| T5a | Tm2 +35, Tm9 +33, Tm1 +25, CT1 −24, Tm4 +20 |
| R7y | Dm9 −56, R8y −27 |
| R8y | Dm9 −51, R7y −7 |

- **The wiring with these signs predicts which way each cell moves to light, if its senders release at rest.** A photoreceptor that depolarises inhibits L1, L2 and L3 more. L1 then releases less glutamate onto Mi1 and Tm3, its largest input and an inhibitory one, so they would rise; L2 releases less acetylcholine onto Tm1 and Tm2, so they would fall; L3 less onto Mi9 and Tm9, so they would fall. Those are the directions recorded in the fly for the six cells that were recorded ([[visual interneuron responses]]). In the model as it is none of this happens: a silent spiking cell has no release to withdraw. Whether the simulated network does it is for the experiment the design names; this is a reading of a table.

## 32. Light through graded cells: the first run

2026-11-24, for [[Q023 photoreceptor columns|Q023]] and [[Q032 where a graded cell rests|Q032]]. `crates/drosophila-core/experiments/light-through-graded-cells.json`, written before the kernel had graded neurons ([[graded neurons]], section 10). The brain alone under `lineage`, 1 s, measures over the last 0.2 s, by which every arm had been steady for 0.4 s or more; nothing in a run is random, so the two seeds are identical. **Light is an experimenter's input**: a current of 20 mV held on every photoreceptor in the dataset, and every "light" figure below is with it. Each arm is run dark and lit. Voltages are the mean over every cell of the type, in millivolts above the model's rest; a graded cell 20 mV below rest releases nothing.

**The dataset limits what a mean can show**: under half of the L1 and L2 cells have any outer photoreceptor (section [[fidelity#31. What MaleCNS holds of the eye's first cells|31]]), so a mean over a type is over cells of which most cannot be reached by light.

**Which way the recorded cell types move.**

| Cell type | In the fly, to light | Recorded cells graded: dark, lit | Every optic lobe cell graded: dark, lit | Moves as the fly's? |
|---|---|---|---|---|
| [[L1]] | falls | −9.1, −19.8 | −12.9, −23.5 | yes, yes |
| L2 | falls | −16.4, −26.4 | −32.3, −44.4 | yes, yes |
| Mi1 | rises | −19.9, −19.8 | −22.9, −23.6 | no, no |
| Tm3 | rises | −9.6, −8.3 | −13.0, −12.2 | yes, yes |
| Tm1 | falls | −9.4, −9.8 | −21.5, −21.5 | no, no |
| Tm2 | falls | −8.6, −9.0 | −23.9, −25.4 | no, yes |

- A change counts if it is 0.5 mV or more. In the fly: [[Yang 2016#^c21]], [[Pang 2024#^c01]], [[Behnia 2014#^c01]], [[Behnia 2014#^c05]].
- **Seven of the twelve expectations about the fly are met**: the four for the lamina, Tm3 twice, Tm2 once. Mi1 does not rise in either arm and Tm1 does not fall in either.
- Types with no expectation, every optic lobe cell graded, dark then lit: L3 −16.2, −18.6; L4 −4.2, −5.0; L5 −14.5, −14.2; Mi4 −14.0, −15.9; Mi9 −7.5, −7.5; Tm9 −5.3, −5.4; T4 −12.2, −11.9; T5 −11.2, −11.5. The outer photoreceptors rest 0.45 mV above rest in the dark, raised by the lamina cells that reach them.
- **Under the preset as it is**, the current makes the photoreceptors fire (548,190 spikes a second, all theirs) and nothing after them: Mi1 moves by −0.6 mV and no cell of the brain fires.

**Where the cells sit in the dark.** With every optic lobe cell graded, L2, Mi1, Tm1 and Tm2 are on average more than 20 mV below rest before any light: below the point where their release stops. The L1 cells that have photoreceptors are held there too. A photoreceptor at rest releases at half its range, and its 123 contacts then hold an L1 20.6 mV down (our arithmetic: 123 × 80 steps × 0.25 mV × 0.010 per ms and mV × 5 ms × 0.16748 mV); lit, the same L1 cells go about as far down again (with only the recorded cells graded the mean over all L1 falls by 10.7 mV, which is 45.6% of them falling by 23.6; our arithmetic). So the L1 cells that light reaches have nothing left to withdraw from Mi1 and Tm3 when it comes.

**The mechanism's own predictions.**

| Arm | Mi1, dark then lit | Tm3, dark then lit | |
|---|---|---|---|
| No release at rest (`release_rest` 0) | 0, −1.1 | 0, 0.0 | Nothing rises. Mi1 falls a little: the inner photoreceptors reach it directly. The expectation written for this arm, that Mi1 would not move, is not met for that reason |
| L1 excitatory | −15.0, −16.5 | +11.2, +9.0 | Both fall with light, where the fly's rise |
| `release_rate` halved (5 Hz/mV) | −16.7, −16.5 | −7.9, −6.9 | As at 10: Tm3 rises by 1 mV, Mi1 does not |
| `release_rate` doubled (20 Hz/mV) | −34.6, −35.6 | −22.7, −21.7 | The same, and L2 is 82 mV below rest when lit |

**The brain in the dark.** A graded cell that releases at rest drives the spiking cells after it without any stimulus:

| Arm, dark | Spikes a second, whole network | Central brain, Hz a neuron | Visual projection neurons, Hz a neuron |
|---|---|---|---|
| The preset as it is | 0 | 0 | 0 |
| Recorded cells graded | 590,810 | 1.48 | 7.8 |
| Every optic lobe cell graded | 102,520 | 1.51 | 3.2 |
| The same, `release_rate` halved | 145,210 | 2.07 | 5.1 |
| The same, `release_rate` doubled | 67,815 | 0.97 | 1.9 |

- With only the recorded types graded, their release at rest falls on cells that still spike, and the optic lobes fire at 590,000 spikes a second in the dark.
- Light changes the central brain's rate by less than 0.05 Hz a neuron in every arm.

**Cost.** Fourteen arms of two runs each took 140 s on twelve cores, each run one simulated second of the whole network.

**Expectations: 8 of 15 met.** The seven not met are the five in the first table, that light moves Mi1 under the preset as it is, and that Mi1 stays put with no release at rest.

## 33. The columns of the lamina, and the stand-in for their missing photoreceptors

2026-11-24, for [[Q023 photoreceptor columns|Q023]], steps 2 and 4 ([[outer photoreceptors]] is the design).

**What the dataset holds, column by column.** Counted on the published MaleCNS graph file by [cartridges.py](../../scripts/eye-cells/cartridges.py); no simulation.

- **A column for 23,720 neurons of fifteen cell types**, in the dataset's own annotation table: L1, L2, L5, T1, C3, Mi1, Mi4, Mi9, Tm1, Tm2, Tm9 and Tm20 on both sides (1,732 to 1,773 neurons each), and L3 (892), C2 (874) and Tm4 (833) on the right only. One L1 is placed differently by the authors' spreadsheet; the annotation table is followed.
- **An outer photoreceptor's column, read from its contacts**: the column that most of its contacts onto L1, L2, L3 and T1 go to. 3,343 of the 3,377 can be placed, none on the other side from its own. For at least nine in ten every such contact goes to the one column; for 19 less than 80% does, and for none less than half. Of 103,258 contacts from these photoreceptors onto L1, 357 go to an L1 of another column.

| Outer photoreceptors in a column | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 to 11 |
|---|---|---|---|---|---|---|---|---|
| Right (892 columns) | 367 | 64 | 64 | 64 | 63 | 79 | 164 | 27 |
| Left (879 columns) | 579 | 67 | 41 | 44 | 25 | 35 | 76 | 12 |

- **What one photoreceptor puts on its column's cells** (where it has any): 30 contacts onto L1 (quartiles 23 to 39), 31 onto L2 (24 to 42), 6 onto L3 (3 to 10), 2 onto T1.
- **What six put on them together**, in the 240 columns with exactly six: 212 onto L1 (quartiles 175 to 247), 221 onto L2 (184 to 259), 38 onto L3 (21 to 60; 164 columns, the right side's), 6 onto T1 (3 to 10). These medians are the stand-in's contacts.
- **Where else a photoreceptor's contacts go**: the amacrine cells (5,111 in all, 1.5 a photoreceptor), L4 (1,942), other outer photoreceptors (1,106), C3 (652). None of these is placed in a column by the dataset but C3.
- **What comes back onto a photoreceptor**: 9 contacts on average, from L4 (14,834 in all), L2 (6,487), the amacrine cells (2,422), Lawf1 (1,825) and L1 (1,636).

**The stand-in's first run.** `crates/drosophila-core/experiments/light-on-every-column.json`, written before the stand-in was built. The brain alone under `lineage`, every cell of the optic lobes graded, 1 s, measured over the last 0.2 s; nothing in a run is random. Light is a current of 20 mV held on the photoreceptors of the lit columns and on their senders: an experimenter's input. "Six" is the cells of the columns with exactly six outer photoreceptors of their own, "none" of those with none. Millivolts above rest, dark then lit.

| Cell | The dataset's photoreceptors only: six | none | With the stand-in: six | none |
|---|---|---|---|---|
| [[L1]] | −38.7, −74.8 | −3.3, −4.3 | −39.2, −75.2 | −36.8, −73.2 |
| L2 | −66.6, −103 | −18.9, −21.9 | −68.1, −104 | −65.2, −102 |
| L3 (right side) | −21.4, −28.5 | −13.5, −13.8 | −20.5, −27.1 | −17.7, −23.4 |
| Mi1 | −19.0, −20.1 | −25.5, −26.7 | −20.1, −20.8 | −19.0, −19.6 |
| Tm1 | −23.0, −22.1 | −20.6, −20.8 | −22.9, −22.0 | −24.5, −24.1 |
| Tm2 | −29.0, −29.9 | −21.7, −23.8 | −31.7, −31.7 | −30.3, −30.4 |
| Mi4 | −15.8, −18.3 | −13.5, −15.6 | −17.3, −19.5 | −14.5, −16.0 |
| Mi9 | −8.4, −8.6 | −7.5, −7.0 | −8.0, −8.4 | −7.7, −7.9 |
| Tm9 | −6.0, −6.1 | −5.2, −5.2 | −5.7, −5.7 | −5.7, −5.8 |

- **The stand-in does what it is declared to do.** With it, L1 and L2 of a column that has no photoreceptor sit within 3 mV of those of a whole column, dark and lit, where without it they were 35 and 48 mV apart in the dark and did not answer light.
- **L3 is brought less far**: 2.8 mV short in the dark, 3.7 mV lit. Not looked into.
- **One column lit, with the stand-in.** Light on column 18_19 of the right eye, which has no photoreceptor, takes its L1 from −42.7 to −80.6 mV and its L2 from −79.3 to −117; the L1 and L2 of the other columns without photoreceptors move by 0.2 mV or less. Light on column 13_16, which has six, takes its L1 from −25.5 to −48.3 and its L2 from −55.9 to −77.6. In the lamina the answer stays in the lit column.
- **The medulla, one column lit**: Mi1 of 18_19 goes from −24.0 to −26.1 mV and Mi1 of 13_16 from −19.9 to −22.1. Both fall, where the fly's Mi1 rises to light ([[Behnia 2014#^c01]]).
- **With every column lit, Mi1 does not rise and Tm1 does not fall anywhere**, as in section [[fidelity#32. Light through graded cells: the first run|32]]. L1 and L2 are then more than 35 mV below rest in every column before any light, which is below where their release stops (20 mV below rest).
- **The outer photoreceptors** rest 0.45 mV above rest in the dark and at 20.2 mV lit, in every arm.
- **The rest of the brain**: 1.47 spikes a second for a neuron of the central brain in the dark with the stand-in, 1.51 without.

**Expectations: 11 of 14 met.** The three not met:

- **Without the stand-in, light was to leave the cells of a column without photoreceptors where they were.** L1 moves by 1.0 mV and L2 by 3.0 mV. The inner photoreceptors of those columns are lit, and a few contacts of the outer ones go to other columns; which of the two it is was not looked into.
- **With the stand-in, the L2 of a whole column was to stay where it was in the dark.** It sits 1.5 mV lower (L1 0.5 mV lower). Something reaches a column from its neighbours once they are no longer empty.

**Cost.** Seven arms of two runs each took 79 s on twelve cores.

## 34. Adaptive graded release (H2) and blowfly cartridge field potential (H5)

2026-11-30, for [[Q032 where a graded cell rests|Q032]], Next Step 3 ([[adaptive graded release]] is the design). `crates/drosophila-core/experiments/adaptive-graded-release.json`, written before any code for H2 or H5 existed, run via `cargo run --release -p drosophila-core --bin flybench -- run --traces crates/drosophila-core/experiments/adaptive-graded-release.json` on MaleCNS graph `48585d6a`, harness `f80da04e`, under preset `lineage`. Every arm except `intact` marks all optic-lobe cells (`ol_intrinsic`, `ol_sensory`) graded and installs `"outer photoreceptors"`. **Light is an experimenter's input**: `+20 mV` held on lit photoreceptors and their stand-in senders from `0.6 s` to `1.1 s`, after `0.6 s` of dark settling, followed by `0.4 s` back in the dark (1.5 s total, `tick_ms = 20.0`, 2 deterministic seeds). Summary window: onset `[0.62, 0.72] s`.

**Onset window `[0.62, 0.72] s`: light minus dark (dark baseline in parentheses), in millivolts above rest.**

| Cell type | In the fly, to light | Fixed release | H2, 50 ms | H2, 100 ms | H2, 250 ms | H5 (blowfly) | H5 + H2 100 ms |
|---|---|---|---|---|---|---|---|
| [[L1]] | falls | −28.5 (−36.2) | −12.8 (−28.2) | −17.8 (−27.6) | −22.1 (−31.1) | −9.3 (−36.0) | −8.8 (−27.6) |
| L2 | falls | −28.6 (−63.9) | −10.4 (−63.4) | −14.1 (−68.8) | −19.2 (−70.5) | −8.7 (−63.7) | −6.4 (−68.8) |
| L3 | falls | −3.6 (−17.3) | −2.2 (−18.2) | −3.1 (−16.1) | −3.4 (−18.8) | −1.5 (−17.3) | −2.0 (−16.0) |
| Mi1 | rises | −0.65 (−19.1) | +2.27 (−31.7) | +5.86 (−43.2) | +9.93 (−43.3) | −0.61 (−19.1) | +2.72 (−43.2) |
| Tm3 | rises | −0.07 (−5.8) | +3.61 (−1.4) | +8.22 (−7.0) | +14.42 (−16.0) | −0.09 (−5.8) | +4.32 (−7.1) |
| Tm1 | falls | +0.52 (−23.9) | −1.65 (−23.0) | −3.01 (−36.2) | −4.38 (−48.9) | +0.49 (−23.9) | −0.98 (−36.3) |
| Tm2 | falls | +0.05 (−29.9) | −1.24 (−8.4) | −1.74 (−22.1) | −2.64 (−33.9) | +0.05 (−29.8) | −0.73 (−22.1) |
| Mi4 | rises (ON) | −1.23 (−15.0) | +0.44 (−2.8) | +2.39 (−3.5) | +3.40 (−12.8) | −1.28 (−15.0) | +1.01 (−3.3) |
| Mi9 | falls (OFF) | −0.43 (−7.6) | −0.85 (+1.4) | −1.03 (+0.7) | −1.15 (−4.7) | −0.33 (−7.6) | −0.96 (+0.9) |
| Tm9 | falls (OFF) | −0.19 (−5.5) | −0.40 (+1.1) | −1.04 (−0.7) | −1.27 (−1.8) | −0.13 (−5.5) | −0.55 (−0.7) |
| T4 | rises (ON) | +0.05 (−10.9) | +0.71 (+2.5) | +2.46 (−3.9) | +5.22 (−14.0) | +0.02 (−10.9) | +1.36 (−3.9) |
| T5 | falls (OFF) | −0.04 (−11.8) | −0.58 (+13.4) | −1.90 (+6.3) | −2.00 (−1.7) | −0.03 (−11.8) | −0.83 (+6.2) |

- **Under H2, all six recorded cell types and all five downstream ON/OFF types move in the fly's direction at all three time constants (50, 100 and 250 ms).** At `tau_adapt = 100 ms`, matched-tick `light − dark` traces show crisp ON transients, adaptation in sustained light (`0.9–1.1 s`), and opposite-sign OFF rebounds after `1.1 s`:
  - `L1`: ON peak −19.9 mV at 80 ms, late −1.5 mV, OFF peak +20.1 mV at 80 ms.
  - `L2`: ON peak −15.3 mV at 120 ms, late −1.9 mV, OFF peak +17.8 mV at 80 ms.
  - `Mi1`: ON peak +8.7 mV at 80 ms, late +1.5 mV, OFF peak −6.1 mV at 100 ms.
  - `Tm3`: ON peak +11.3 mV at 80 ms, late −0.15 mV, OFF peak −12.3 mV at 100 ms.
  - `Tm1`: ON peak −3.8 mV at 120 ms, late +3.1 mV, OFF peak +16.1 mV at 80 ms.
  - `Tm2`: ON peak −4.7 mV at 120 ms, late +2.6 mV, OFF peak +11.1 mV at 80 ms.
  - `T4`: ON peak +4.0 mV at 140 ms, late −0.03 mV, OFF peak −4.1 mV at 120 ms.
  - `T5`: ON peak −3.1 mV at 120 ms, late +1.6 mV, OFF peak +4.2 mV at 100 ms.
- **Blowfly cartridge potential (H5, [[Weckstrom 2010]], *Calliphora*, 30 ms, radius 4 hex steps ≈ 45°):**
  - Pure H5 (`release_adapt = 0`): wide-field light gives transient `L1` (−12.4 mV at 60 ms, back to −1.2 mV late, OFF rebound +11.2 mV) and `L2` (−12.0 mV, late −0.1 mV, OFF +11.8 mV). Lighting only column `18_19` barely moves the 45° pool, so `L1 of 18_19` drops −36.9 mV sustained (vs −13.7 mV peak wide-field). Because L1 and L2 remain below −20 mV in the dark, medulla responses remain absent (`Mi1` −0.61 mV, `Tm1` +0.49 mV).
  - H5 + H2 (`100 ms`): single-column light on `18_19` produces strong, locally enhanced medulla ON/OFF responses (`L1 of 18_19` −35.4 mV, `L2` −41.8 mV, `Mi1` +13.8 mV ON / −15.4 mV OFF, `Tm1` −24.7 mV ON / +25.2 mV OFF, `Tm2` −24.4 mV ON / +23.5 mV OFF) — 2.6× larger in `Mi1` and >10× larger in `Tm1` than wide-field light (`Mi1` +5.3 mV, `Tm1` −2.2 mV at `[0.62, 0.72]`).
- **Mechanism controls (`adapt 100 ms`, pre-light `0.50–0.60 s` to onset `0.62–0.72 s`):**
  - `L1 excitatory`: `Mi1` moves from −13.05 to −13.83 mV (−0.78 mV) and `Tm3` from +20.16 to +12.90 mV (−7.26 mV), reversing the ON response as predicted.
  - `no release at rest` (`release_rest = 0`): `Mi1` moves from 0.00 to −0.60 mV (direct inner-photoreceptor inhibition), `Tm3` −0.01 mV, `Tm1`/`Tm2`/`T4`/`T5` 0.00 mV, abolishing disinhibition as predicted.
- **Spiking brain in the dark (new problem uncovered by H2):**

| Arm (dark, `[0.62, 0.72] s`) | Whole network, spikes/s | Visual projection neurons, Hz | Central brain, Hz |
|---|---|---|---|
| `dark, fixed release` | 102,370 | 3.29 | 1.45 |
| `dark, blowfly cartridge potential` | 102,740 | 3.30 | 1.45 |
| `dark, adapt 50 ms` | 996,860 | 58.8 | 9.78 |
| `dark, adapt 100 ms` | 930,480 | 54.6 | 9.18 |
| `dark, adapt 250 ms` | 559,540 | 29.9 | 5.74 |

  - Restoring tonic `release_rest = 20 mV` (200 Hz spiking equivalent) to all 95,501 optic-lobe cells drives `visual_projection` neurons 17× harder in total darkness and drives spontaneous motor commands (`act:flight_yaw` 1.00, `act:walk_forward` 0.55), swamping wide-field light changes in the central brain (`9.18` to `9.16 Hz`).
  - **Slow dark settling:** under `dark, adapt 100 ms`, multi-hop recurrent medulla voltages are still drifting upward through 1.4 s (`Mi1` −44.9 at 0.4 s to −28.2 at 1.4 s; `Tm2` −30.0 to −4.4 mV); `adapt 50 ms` finishes settling around 1.0 to 1.2 s.

**Expectations: 10 of 13 met.** All 6 fly ON/OFF expectations for H2 (`L1`, `L2`, `Mi1`, `Tm3`, `Tm1`, `Tm2`) and all 4 H5 / H5+H2 expectations are met. The 3 not met are the two `L1 excitatory` controls and the `no release at rest` control: the experiment compared their lit absolute voltages against `light, adapt 100 ms` rather than against their own dark arms, and both manipulations shifted dark `Mi1`/`Tm3` upward by 30 to 43 mV even though the light-evoked changes reversed/vanished in the traces above. Left as written rather than altered after running.

**Verification & cost.** Dense `f64` matches Brian2 (`method="exact"` on `dv/dt`, `dg/dt`, `da/dt`) to `< 1e-9` mV on two new golden files (`graded-adapt-chain`, `graded-adapt-events`; 19/19 golden files pass `uv run generate-golden --check`). All eight `bench_kernel` hashes are bit-identical ([[benchmarks]]). Seventeen arms × 2 seeds × 1.5 s took 391.6 s on twelve cores.

## 35. Rectified graded release in the optic lobe and Q031 excitatory glutamate

2026-11-30, for [[Q032 where a graded cell rests|Q032]] (Next Step 4) and [[Q031 where glutamate excites|Q031]] ([[rectified graded release]] is the design). `crates/drosophila-core/experiments/rectified-optic-lobe.json`, written before any code for rectified graded release existed, run via `target/release/flybench run --traces crates/drosophila-core/experiments/rectified-optic-lobe.json` on MaleCNS graph `48585d6a`, harness `f80da04e`, under preset `lineage` with `"outer photoreceptors"` and `release_adapt = 100 ms` in every non-intact arm. **Light is an experimenter's input**: `+20 mV` from `0.6 s` to `1.1 s`, after `0.6 s` of dark settling, followed by `0.4 s` back in the dark (1.5 s total, `tick_ms = 20.0`, 2 deterministic seeds). Every condition has its own paired dark arm. Summary window: ON onset `[0.62, 0.72] s`.

**Dark baseline quietness (`[0.62, 0.72] s`, no light): Hypothesis A1/A2 vs all-tonic baseline and Hypothesis B (`release_rest = 5 mV`).**

| Dark arm (`release_adapt = 100 ms`) | Whole network, spikes/s | `visual_projection`, Hz | `visual_centrifugal`, Hz | `cb_intrinsic`, Hz | `HSN` / `H2` / `VS` / `LPLC2` / `LC4`, Hz |
|---|---:|---:|---:|---:|---|
| `all tonic adapt 100 ms` (Finding 47) | 930,480 | 54.6 | 45.7 | 9.18 | 335 / 355 / 297 / 183 / 172 |
| `all tonic rest 5 mV` (Hypothesis B) | 175,120 | 6.66 | 12.3 | 2.12 | 235 / 205 / 205 / 95.2 / 33.5 |
| `minimal tonic (PR+L1-L3+Mi9)` (A1) | **11,400** | **0.442** | **2.88** | **0.113** | 0 / 10 / 8.9 / 0 / 0 |
| `lamina tonic (PR+lamina+Mi9)` (A2) | 15,360 | 0.628 | 3.04 | 0.190 | 0 / 15 / 10 / 0 / 0.95 |
| `minimal tonic + H5` (A1 + blowfly FP) | 11,450 | 0.449 | 2.82 | 0.111 | 0 / 10 / 8.9 / 0 / 0 |
| `minimal tonic + Q031 glutamate` | **8,400** | **0.337** | **2.49** | **0.093** | 0 / 25 / 10 / 0 / 0 |

- **Half-wave rectifying deeper medulla and lobula cells (`minimal tonic`, A1) cuts dark `visual_projection` firing by 123.6× (54.6 to 0.442 Hz), `cb_intrinsic` by 81.2× (9.18 to 0.113 Hz), and whole-brain firing by 81.6× (930,480 to 11,400 spikes/s).** Uniformly lowering `release_rest` to 5 mV (Hypothesis B) leaves motion and looming VPNs firing at 33 to 235 Hz in total darkness while shrinking medulla ON/OFF amplitudes 2 to 3×.

**ON onset window `[0.62, 0.72] s`: light minus paired dark (dark baseline in parentheses), in millivolts above rest.**

| Cell type | In the fly, to light | All tonic 100 ms | All tonic rest 5 mV | Minimal tonic (A1) | Lamina tonic (A2) | A1 + Q031 Glu | A1, L1 excitatory |
|---|---|---|---|---|---|---|---|
| [[L1]] | falls | −17.8 (−27.6) | −18.4 (−7.0) | −18.1 (−35.1) | −18.1 (−33.9) | −18.1 (−35.0) | −18.8 (−34.7) |
| L2 | falls | −14.1 (−68.8) | −14.4 (−21.0) | −13.3 (−47.3) | −13.3 (−60.3) | −13.2 (−47.3) | −11.7 (−46.4) |
| L3 | falls | −3.11 (−16.1) | −2.56 (−4.36) | −2.85 (−5.40) | −2.80 (−7.02) | −2.86 (−5.37) | −2.73 (−5.20) |
| L5 | rises | +1.80 (−9.76) | +0.49 (−3.48) | +1.73 (−4.78) | +1.64 (−10.4) | +1.68 (−4.78) | **−9.23** (+21.6) |
| Mi1 | rises | +5.86 (−43.2) | +2.01 (−15.7) | +4.09 (−17.2) | +4.29 (−12.2) | +4.01 (−17.2) | **−6.20** (+9.02) |
| Tm3 | rises | +8.22 (−6.99) | +3.30 (−5.76) | +5.96 (−16.5) | +6.05 (−8.48) | +5.66 (−16.5) | **−7.69** (+8.86) |
| Mi4 | rises (ON) | +2.39 (−3.51) | +0.83 (−2.52) | +1.97 (−8.86) | +1.93 (−1.87) | +1.98 (−8.83) | +1.42 (−8.70) |
| Mi9 | falls (OFF) | −1.03 (+0.71) | −0.68 (−0.74) | −1.08 (+8.04) | −1.02 (+7.04) | −1.07 (+8.07) | −0.59 (+8.42) |
| T4 | rises (ON) | +2.46 (−3.85) | +1.01 (−6.02) | +1.22 (−7.63) | +1.22 (−8.44) | +0.70 (−6.44) | **−0.09** (−7.20) |
| Tm1 | falls | −3.01 (−36.2) | −1.62 (−16.1) | −5.29 (+10.2) | −4.66 (+6.49) | −5.27 (+10.2) | −1.01 (+8.73) |
| Tm2 | falls | −1.74 (−22.1) | −0.51 (−15.5) | −2.06 (+3.60) | −1.47 (+4.32) | −2.35 (+3.52) | +0.16 (+3.90) |
| Tm9 | falls (OFF) | −1.04 (−0.71) | −0.31 (−2.48) | −0.88 (+3.36) | −0.91 (+2.96) | **−1.23** (+4.35) | −0.19 (+3.51) |
| T5 | falls (OFF) | −1.90 (+6.29) | −0.07 (−5.87) | −1.05 (−4.14) | −1.35 (−3.83) | **−1.60** (−2.43) | +0.31 (−3.57) |
| Dm9 | falls | −27.9 (−25.3) | −23.0 (−7.21) | −21.7 (−18.2) | −21.7 (−20.8) | −22.0 (−16.6) | −21.2 (−18.6) |
| Tm5c | falls | −1.32 (+11.7) | −1.69 (+2.50) | −1.94 (+8.14) | −1.87 (+8.10) | −1.98 (+8.97) | −1.85 (+8.33) |

- **Single-column blowfly cartridge potential (A1 + H5, `18_19` vs wide-field, `[0.62, 0.72] s`):** `L1 of 18_19` falls −29.0 mV (vs −9.70 mV wide-field), `Mi1 of 18_19` rises +10.25 mV (vs +1.32 mV wide-field, 7.8× larger), `Tm1 of 18_19` falls −19.15 mV (vs −3.51 mV, 5.5× larger), and `Tm2 of 18_19` falls −18.61 mV (vs −3.15 mV, 5.9× larger), while dark VPN firing remains at 0.449 Hz.
- **Paired `L1 excitatory` control:** compared against its own dark arm, flipping `L1` cleanly inverts `Mi1` (−6.20 mV), `Tm3` (−7.69 mV), and `L5` (−9.23 mV), and abolishes `T4` ON depolarisation (−0.09 mV).
- **Q031 optic-lobe excitatory glutamate ([[Davis 2020]], [[Karuppudurai 2014#^c13]]):** reversing glutamate onto `L1`, `Dm9`, `Tm9`, `T1`, `R1-R6`, `R7*`, `R8*`, and `Tm5c` on live ON/OFF pathways reduces dark spiking by another 26% (`8,400` vs `11,400 spikes/s`; VPNs `0.337` vs `0.442 Hz`), strengthens ON hyperpolarisation in `Tm9` (mean −1.23 vs −0.88 mV; peak matched-tick delta −2.38 vs −1.50 mV at 0.70 s) and `T5` (mean −1.60 vs −1.05 mV; peak −3.31 vs −1.76 mV at 0.70 s), boosts `Tm5c` OFF rebound 2.9× (+3.13 vs +1.08 mV at 1.16 s), sustains `Dm9` OFF depolarisation (+14 to +21 mV from 1.14 to 1.36 s instead of rebounding to −7.2 mV), and leaves `L1`/`Mi1`/`Tm3` intact.
- **Latency of spiking VPN responses & residual dark oscillation:** inside `[0.62, 0.72] s`, `visual_projection` rose only `+0.049 Hz` (`0.442` to `0.491 Hz`) in A1. In the full 75-tick traces, the multi-layer graded cascade reaches spiking VPNs at `0.80–0.88 s` (200–280 ms after onset), where `visual_projection` rises `+0.51 Hz` above dark (`LC4` +18.3 Hz in A1, +31.3 Hz in Q031, +84.1 Hz in A2; `LPLC2` +1.9 Hz in A1, +4.1 Hz in A2). In darkness, `L1` settles flat by `0.10 s`, while `L2`/`Tm1`/`Tm2` drift slowly through `1.4 s` and a mild ~12–15 Hz dark ripple (±1.5 mV in `T4`/`T5`, brief bursts in `VS`/`H2`/`HSN`) persists from the ~20 tonic-driven VPNs and recurrent loops.

**Expectations: 14 of 15 met.** Every dark-quietness expectation, all six fly ON/OFF expectations (`L1`, `L2`, `Mi1`, `Tm3`, `Tm1`, `Tm2`), `T4`, both paired `L1 excitatory` controls, and both single-column H5 expectations are met. The 1 not met is `visual_projection` rising by > 0.5 Hz in `[0.62, 0.72] s` (it rose +0.049 Hz in `[0.62, 0.72] s` and peaked +0.51 Hz later at `0.80–0.84 s`).

**Verification & cost.** Dense `f64` matches Brian2 (`method="exact"`) to `< 1e-9` mV on the new golden file `graded-rectified-adapt` (20/20 golden files pass `uv run generate-golden --check`). All eight `bench_kernel` hashes remain bit-identical ([[benchmarks]]). Sixteen arms (intact + 15 variants) × 2 seeds × 1.5 s took 477.3 s on twelve cores.

## 36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum

2026-11-30, for [[Q023 photoreceptor columns|Q023]] steps 1, 5 and 6 ([[eye geometry and phototransduction]] is the design). `crates/drosophila-core/experiments/seeing-through-the-eye.json`, written before any code for `EyeOptics` or `Phototransduction` existed, run via `target/release/flybench run --traces crates/drosophila-core/experiments/seeing-through-the-eye.json` on MaleCNS graph `48585d6a`, harness `f80da04e`, under preset `settled`. Tethered walking fly (`walk_drive = 0.5`, `tether = fixed`, `flip = false`, `2.0 s`, `tick_ms = 20.0`, 2 seeds with `swing = pi` so stripe phase varies across seeds) in the 12-stripe-pair drum of `turn.json` (`turn_rate = ±1.0 rad/s` or `0.0`), with all geometry-measured visual features (`flow_yaw`, `flow_pitch`, `loom_*`, `target_size`) switched **off** and `ommatidium` switched **on**. All non-intact arms use `graded_rectified` on `ol_intrinsic`, tonic `graded` on `ol_sensory`, `L1`–`L3`, and `Mi9`, `release_adapt = 100 ms`, `"outer photoreceptors"`, and `"phototransduction"`.

**Eye map calibration (`uv run validate eye-map`).** MaleCNS `T4a`–`T4d` `Mi9 -> Mi4` synaptic centroids verify on both eyes that `+(hex1 + hex2)` points dorsal (`T4c` `+2.68` L / `+2.84` R, `T4d` `−3.08` L / `−3.15` R) and `+(hex1 - hex2)` points anterior (`T4a` front-to-back `−1.72` L / `−1.80` R, `T4b` back-to-front `+1.89` L / `+1.94` R), confirming the earlier sign guess in `Eyes::new` and the first optic chiasm reflection relative to [[Zhao 2025]]'s lens coordinates ([[Zhao 2025#^c16]]). The thin-plate spline from `Zhao 2025`'s 778 female right-eye ommatidia achieves `0.221°` mean (`0.554°` 95th percentile) 5-fold CV angular error, giving MaleCNS azimuth `[-153.4°, +5.6°]` (R) / `[-5.6°, +153.4°]` (L), elevation `[-69.8°, +84.4°]`, 31 R / 27 L binocular overlap columns, and dorsal rim elevation mean `+57°` to `+59°`.

**Whole-run means across arms (`0–2.0 s`, 2 seeds).** Voltages (`v:*`) are millivolts above rest; rates (`HS_*`, `H2_*`, `VS_*`, `DNa02_*`, `visual_projection`, `central_brain`) are Hz per neuron; `spikes` is whole-network spikes/s.

| Measure | `intact` (spiking) | `graded_dark` | `still` (0 rad/s) | `measured_left` (+1 rad/s) | `measured_right` (−1 rad/s) | `uniform_left` (5°, 0°) | `pinhole_left` (meas., 0°) | `q031_left` (+1 rad/s) | `q031_right` (−1 rad/s) | `h5_left` (+1 rad/s) |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `v:R1-R6` | −0.00 | +0.23 | +17.40 | +17.45 | +17.44 | +17.05 | +16.59 | +17.64 | +17.63 | +17.45 |
| `v:L1` | −0.37 | −41.51 | −43.28 | −43.16 | −43.16 | −43.12 | −43.02 | −43.03 | −43.02 | −41.95 |
| `v:L2` | −0.12 | −50.87 | −52.06 | −52.28 | −52.23 | −52.23 | −52.39 | −51.85 | −51.79 | −51.81 |
| `v:Mi1` | −0.35 | −19.49 | −19.98 | −20.29 | −20.37 | −20.47 | −20.73 | +13.56 | +13.58 | −20.50 |
| `v:Tm3` | −0.04 | −18.26 | −18.58 | −18.30 | −18.40 | −18.25 | −18.42 | −18.12 | −18.13 | −18.03 |
| `v:Tm1` | −0.04 | +8.75 | +9.49 | +8.98 | +8.94 | +8.74 | +8.41 | +7.49 | +7.66 | +7.90 |
| `v:Tm2` | −0.15 | +5.94 | +7.28 | +6.97 | +6.96 | +6.95 | +6.43 | +26.85 | +26.82 | +5.58 |
| `v:T4a_L` | −0.02 | −6.44 | −6.41 | −6.24 | −6.22 | −6.15 | −6.18 | +2.19 | +2.18 | −6.11 |
| `v:T4b_L` | −0.02 | −8.14 | −8.42 | −8.32 | −8.21 | −8.18 | −8.19 | +1.65 | +1.60 | −8.05 |
| `v:T4a_R` | −0.03 | −9.27 | −9.14 | −8.94 | −8.94 | −8.85 | −8.92 | +4.00 | +3.87 | −8.94 |
| `v:T4b_R` | −0.03 | −11.59 | −11.47 | −11.48 | −11.48 | −11.35 | −11.43 | +3.07 | +3.00 | −11.38 |
| `v:T5a_L` | −0.03 | −3.64 | −3.78 | −3.56 | −3.51 | −3.46 | −3.42 | −2.65 | −2.72 | −3.29 |
| `v:T5b_L` | −0.03 | −4.77 | −5.15 | −4.99 | −4.84 | −4.84 | −4.77 | −3.64 | −3.75 | −4.58 |
| `v:T5a_R` | −0.06 | −4.92 | −4.93 | −4.49 | −4.50 | −4.38 | −4.43 | −2.58 | −2.80 | −4.29 |
| `v:T5b_R` | −0.05 | −6.57 | −6.57 | −6.32 | −6.33 | −6.18 | −6.27 | −3.86 | −4.06 | −6.04 |
| `HS_L` | 0.00 | 8.33 | 5.92 | 7.33 | 9.75 | 9.75 | 10.42 | 11.92 | 11.33 | 9.58 |
| `HS_R` | 0.00 | 8.50 | 6.42 | 9.92 | 10.08 | 11.50 | 13.33 | 23.17 | 20.08 | 15.25 |
| `H2_L` | 0.00 | 15.50 | 19.50 | 20.00 | 19.75 | 22.00 | 21.75 | 31.75 | 32.25 | 21.50 |
| `H2_R` | 0.00 | 18.00 | 21.75 | 27.00 | 23.75 | 23.25 | 26.50 | 31.75 | 36.25 | 22.50 |
| `VS_L` | 0.00 | 19.83 | 23.14 | 27.08 | 26.39 | 28.89 | 29.78 | 34.00 | 35.03 | 30.28 |
| `VS_R` | 0.00 | 28.39 | 30.47 | 36.39 | 35.31 | 38.83 | 39.28 | 39.56 | 42.44 | 39.28 |
| `DNa02_L` | 0.50 | 6.00 | 4.75 | 4.25 | 4.50 | 4.50 | 5.00 | 4.50 | 4.25 | 4.25 |
| `DNa02_R` | 0.00 | 5.00 | 3.50 | 4.75 | 3.75 | 3.50 | 3.25 | 4.50 | 3.00 | 3.75 |
| `visual_projection` | 0.016 | 0.407 | 0.436 | 0.509 | 0.513 | 0.541 | 0.603 | 0.622 | 0.627 | 0.601 |
| `central_brain` | 0.05 | 0.20 | 0.23 | 0.28 | 0.25 | 0.30 | 0.31 | 0.39 | 0.40 | 0.32 |
| `spikes` | 130,583 | 20,218 | 21,218 | 24,857 | 23,774 | 25,364 | 27,833 | 30,418 | 32,272 | 28,273 |
| `turn_gain` | +0.068 | +0.070 | — | −0.021 | +0.028 | +0.067 | +0.221 | +0.046 | −0.220 | +0.105 |

- **World light reaches the whole visual cascade cleanly without runaway:** spiking `intact` leaves `HS = H2 = VS = 0.00 Hz` (`visual_projection = 0.016 Hz`, reproducing section [[fidelity#20. Seeing by photoreceptors, and the eye of the animal|20]]). Under graded/rectified optic lobes + phototransduction, `R1-R6` depolarise to `+17.45 mV` (`Dau 2016#^c07`), `L1` and `L2` hyperpolarise, and rotating stripes raise `HS` (`5.9 -> 7.3–9.8 Hz` L, `6.4 -> 9.9–10.1 Hz` R), `H2_R` (`21.8 -> 27.0 Hz`), `VS` (`23.1 -> 27.1 Hz` L, `30.5 -> 36.4 Hz` R), and `visual_projection` (`0.436 -> 0.509 Hz`) above the stationary drum while keeping whole-network firing at `24,857 spikes/s`.
- **Optical filtering:** `5.7°` Gaussian acceptance blur (`Behnia 2014#^c50`) softens edge steps relative to 1-ray pinhole (`pinhole_left`: `visual_projection` `0.603` vs `0.509 Hz`, `spikes` `27,833` vs `24,857`), and `Zhao 2025` measured geometry differs cleanly from the uniform `5°` sphere (`uniform_left`: `HS_R` `11.50` vs `9.92 Hz`, `visual_projection` `0.541` vs `0.509 Hz`).
- **Direction selectivity and optomotor turning do not yet emerge cleanly:** only `v:T4b_L` meets its directional expectation (`−8.21` right vs `−8.32` left, `+0.11 mV`); `T4a_L/R` and `T4b_R` show `≤ 0.02 mV` mean difference between opposite drum rotations; `H2_R` leans in the predicted direction (`27.0` left vs `23.8 Hz` right; `+6.25 Hz` in the post-transient `t >= 0.4 s` trace), within 2-seed variance, while `HS_L` is inverted (`7.33` left vs `9.75 Hz` right) and `turn_gain` is `−0.021 ± 0.051`.
- **Glutamate sign caution (`q031_left/right`):** reversing glutamate onto `Mi1`, `Tm2`, `T4`, and `T5` depolarises `Mi1` (`−20.3 -> +13.6 mV`), `Tm2` (`+7.0 -> +26.8 mV`), and `T4` (`−6…−11 -> +1.6…+4.0 mV`) and doubles `HS_R` (`9.9 -> 23.2 Hz`), but degrades directional asymmetry (`H2_R` inverts to `31.8` left vs `36.3 Hz` right), confirming that `L1 -> Mi1` and `Mi9 -> T4` inhibition must be preserved.

**Expectations: 3 of 9 met** (`v:R1-R6 > 5`, `v:L1 < −1`, `v:T4b_L` higher for right than left drum). The 6 not met are `v:T4a_L`, `v:T4a_R`, `v:T4b_R`, `HS_L`, `H2_R`, and `turn_gain > 0.05`.

**Cost.** Ten arms × 2 seeds × 2.0 s took 404.4 s on eight cores.

## 37. Per-neuron membrane kinetics and conductance-based shunting on MaleCNS

2026-12-01, for [[Q023 photoreceptor columns|Q023]] and [[Q032 where a graded cell rests|Q032]] H4 ([[shunting and cell kinetics]] is the design). `crates/drosophila-core/experiments/emergent-direction-selectivity.json`, written before any kernel code for `tau_membrane` or `conductance` existed, run via `target/release/flybench run --seeds 1 --traces crates/drosophila-core/experiments/emergent-direction-selectivity.json` on MaleCNS graph `48585d6a`, harness `f80da04e`, under preset `settled`. Same tethered striped-drum protocol as section [[fidelity#36. Seeing through the eye: Zhao 2025 optics and graded phototransduction in a striped drum|36]] (`turn.json`, `2.0 s`, `flip = false`, `walk_drive = 0.5`, all geometry-measured visual features off, `ommatidium: true`, `Zhao 2025` measured optics, `5.7°` Gaussian blur, `"outer photoreceptors"`, `"phototransduction"`, `release_adapt = 100 ms`, graded/rectified optic lobe).

**Whole-run means (`0–2.0 s`, seed 0) and post-transient means (`[0.6, 2.0] s` in parentheses for `T4`/`HS`/`H2`).** Voltages are mV above rest; rates are Hz per neuron; `spikes` is whole-network spikes/s.

| Measure | `intact` (L) | `base_R` | `tau_L` | `tau_R` | `shunt_L` | `shunt_R` | `tau+shunt_L` | `tau+shunt_R` | `ol_shunt_L` | `ol_shunt_R` | `ol_still` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `v:L1` | −43.2 | −43.2 | −43.2 | −43.2 | −43.2 | −43.2 | −43.2 | −43.2 | **−13.4** | **−13.4** | **−13.4** |
| `v:L2` | −52.3 | −52.2 | −52.1 | −52.1 | −52.3 | −52.2 | −52.1 | −52.1 | **−13.6** | **−13.6** | **−13.7** |
| `v:Mi1` | −20.4 | −20.3 | −20.2 | −20.2 | −20.1 | −20.2 | −20.4 | −20.3 | **−6.79** | **−6.78** | **−6.78** |
| `v:Mi4` | −9.69 | −9.64 | −9.25 | −9.25 | −9.65 | −9.68 | −9.46 | −9.45 | −4.31 | −4.32 | −4.31 |
| `v:Mi9` | +8.25 | +8.24 | +8.00 | +8.00 | +8.23 | +8.18 | +7.87 | +7.88 | +7.15 | +7.15 | +7.15 |
| `v:T4a_L` | −6.26 (−6.46) | −6.20 (−6.43) | −5.26 (−5.39) | −5.13 (−5.23) | −2.66 (−2.64) | −2.65 (−2.63) | −2.29 (−2.210) | −2.30 (−2.224) | −2.20 (−2.165) | −2.19 (−2.155) | −2.20 (−2.166) |
| `v:T4b_L` | −8.37 (−8.78) | −8.25 (−8.66) | −7.35 (−7.77) | −7.33 (−7.80) | −3.07 (−3.08) | −3.06 (−3.07) | −2.80 (−2.792) | −2.79 (−2.774) | −2.46 (−2.419) | −2.46 (−2.415) | −2.48 (−2.431) |
| `v:T4a_R` | −8.86 (−8.96) | −9.00 (−9.16) | −8.72 (−9.06) | −8.82 (−9.20) | −3.19 (−3.14) | −3.22 (−3.19) | −2.99 (−2.910) | −2.99 (−2.910) | −2.83 (−2.786) | −2.83 (−2.787) | −2.83 (−2.794) |
| `v:T4b_R` | −11.4 (−11.75) | −11.6 (−11.92) | −11.3 (−11.78) | −11.4 (−11.92) | −3.52 (−3.50) | −3.55 (−3.55) | −3.35 (−3.283) | −3.40 (−3.360) | −3.01 (−2.964) | −3.02 (−2.973) | −3.02 (−2.983) |
| `v:T5a_L` | −3.56 | −3.51 | −1.88 | −1.74 | −1.49 | −1.48 | −0.511 | −0.480 | +0.248 | +0.271 | +0.258 |
| `v:T5b_L` | −5.00 | −4.88 | −3.26 | −3.18 | −1.89 | −1.88 | −1.10 | −1.07 | +0.137 | +0.152 | +0.124 |
| `HS_L` | 7.17 (6.90) | 8.50 (8.10) | 14.2 (15.2) | 16.5 (18.3) | 6.00 (5.95) | 7.00 (7.14) | 6.17 (7.14) | 6.17 (7.14) | 3.83 (0.00) | 4.00 (0.00) | 4.00 (0.00) |
| `HS_R` | 10.3 (10.7) | 9.67 (9.76) | 14.0 (12.6) | 12.7 (10.7) | 6.33 (7.62) | 8.50 (10.7) | 10.2 (8.33) | 9.33 (6.43) | 4.33 (0.00) | 4.50 (0.00) | 4.00 (0.00) |
| `H2_L` | 19.5 (26.4) | 19.5 (27.1) | 11.0 (15.7) | 16.5 (23.6) | 1.00 (0.71) | 1.50 (1.43) | 1.50 (2.14) | 3.00 (4.29) | 2.00 (0.00) | 3.00 (0.00) | 3.00 (0.00) |
| `H2_R` | 27.0 (37.9) | 22.0 (30.7) | 24.5 (30.7) | 24.5 (30.7) | 1.50 (2.14) | 1.50 (2.14) | 2.00 (2.86) | 2.00 (2.86) | 4.00 (0.00) | 4.50 (0.00) | 5.50 (0.00) |
| `VS_L` / `VS_R` | 26.7 / 36.2 | 26.4 / 34.7 | 22.5 / 35.0 | 22.8 / 33.4 | 11.2 / 10.4 | 11.2 / 10.4 | 7.72 / 8.83 | 7.67 / 7.67 | 3.72 / 4.78 | 3.72 / 4.50 | 3.50 / 4.50 |
| `visual_projection` | 0.510 | 0.523 | 0.472 | 0.500 | 0.392 | 0.406 | 0.387 | 0.378 | **0.154** | **0.145** | **0.154** |
| `central_brain` | 0.266 | 0.254 | 0.271 | 0.267 | 0.256 | 0.266 | 0.244 | 0.228 | **0.093** | **0.087** | **0.094** |
| `spikes` | 25,326 | 23,609 | 28,040 | 24,588 | 23,900 | 22,408 | 25,040 | 24,546 | **11,878** | **11,698** | **12,466** |
| `turn_gain` | −0.057 | +0.242 | −0.151 | −0.375 | +0.435 | −0.307 | +0.372 | +0.094 | −0.260 | +0.219 | — |

- **Whole-optic-lobe conductance shunting (`ol_shunt_*`) eliminates the ~12–15 Hz dark oscillation ([[Q032 where a graded cell rests|Q032]] H4) and bounds every voltage ([[limitations#^B12|B12]]):** `L1` and `L2` move from unphysiological `−43.2` / `−52.3 mV` to `−13.4` / `−13.6 mV`, `L2`'s post-transient temporal SD collapses `450×` (`±4.43 mV` to `±0.0098 mV`), `Mi1` drops from `±1.39` to `±0.016 mV`, `T4a_L` from `±1.28` to `±0.031 mV`, and whole-brain firing drops `2.1×` (`25,326` to `11,878 spikes/s`). However, at the additive-calibrated `release_rate = 10 Hz/mV`, tonic resting photoreceptor conductance (`~42 mV` vs `e_inh = −20 mV`) gives `G_tot ≈ 3.1` on `L1`/`L2`, compressing their contrast gain by `1/G_tot² ≈ 1/10` and leaving post-transient `HS`/`H2` at `0.00 Hz`.
- **`T4`/`T5` conductance shunting + slow flanking `tau_m` (`tau_and_shunt_*`):** bounds `T4`/`T5` cleanly inside `[−6, +44] mV`, cuts `H2` background firing `9–13×` (`19.5–27.0` to `1.5–3.0 Hz`) and `VS` `3–4×` (`26.7–36.2` to `7.7–8.8 Hz`), and nudges 3 of 4 `T4` populations (`T4a_L`, `T4b_L`, `T4b_R`) in the preferred direction (`+0.014`, `+0.018`, `+0.077 mV` post-transient) with `H2_L` `2.0×` higher in its preferred direction (`4.29` vs `2.14 Hz`), but misses all 5 quantitative `0.1 mV` / `0.5 Hz` expectations (**0 of 5 met**). One direct cause: global `release_adapt = 100 ms` applies `+40°` high-pass phase lead to the slow flanking cells (`Mi9`, `Mi4`, `L3`, `Tm9`) too, cancelling most of the `−50°` low-pass lag of `tau_m = 100 ms` at the drum's `1.91 Hz` stripe frequency.
- **Scenario sanity check under `lineage` (seed 0, `2.0 s`, `escape.json` and `feed.json`):** comparing `lineage` (geometry-measured visual features) vs `vision` (`lineage` + `tau_and_shunt`, photoreceptors only) vs `vision_ol_shunt`:
  - `escape`: whole-brain firing drops `56×` from `715,134 spikes/s` (`lineage` with fake optic flow; `act:land = 1.00`) to `12,794 spikes/s` (`vision`; `act:land = 0`, `leaps_outside = 0`, `LC4 = 0.123 Hz`, `DNp01 = 1.00 Hz`), vs `8,212 spikes/s` (`vision_ol_shunt`, 1 spurious leap).
  - `feed`: whole-brain firing drops `39×` from `717,690 spikes/s` (`lineage`, `MN9 = 0`, `time_on_food = 0.52 s`) to `18,319 spikes/s` (`vision`, `MN9 = 2.00 Hz`, `time_on_food = 0.84 s`, `leaps = 0`), vs `8,440 spikes/s` (`vision_ol_shunt`, 2 spurious leaps, `time_on_food = 0`).

**Verification & cost.** `graded-tau-membrane` (`method="exact"`) and `graded-conductance-shunting` (`method="exponential_euler"`) match Brian2 spike-for-spike and within `< 1e-9 mV` at every step (22/22 golden files passing). All 8 baseline `bench_kernel` hashes remain bit-identical ([[benchmarks]]). Eleven arms × 1 seed × 2.0 s took 554.6 s (with an orphaned process competing for CPU during the first 5 min).

## 38. Per-neuron release adaptation, sustained flankers, and graded cascade gain

2026-12-01, for [[Q023 photoreceptor columns|Q023]] and [[Q032 where a graded cell rests|Q032]] ([[shunting and cell kinetics]], section [[shunting and cell kinetics#9. Per-neuron release adaptation and graded stepping speed|9]]). `crates/drosophila-core/experiments/sustained-flankers-motion.json`, run via `target/release/flybench run --seeds 1 --traces crates/drosophila-core/experiments/sustained-flankers-motion.json` on MaleCNS graph `48585d6a`, harness `f80da04e`, starting from the `vision` preset (`lineage`, `Zhao 2025` measured optics, `5.7°` blur, `"outer photoreceptors"`, `"phototransduction"`, `tau_m = 100 ms` on `L3`/`Mi4`/`Mi9`/`Tm9`/`CT1`/`C3`, `Groschner 2022` `T4`/`T5` shunting `+44 / −6 mV`, `turn.json` `2.0 s`, `flip = false`, `walk_drive = 0.5`).

**Main experiment (`sustained-flankers-motion.json`, 10 arms × 1 seed × 2.0 s, 115.1 s on 12 cores).** Left = `+1 rad/s` (front-to-back on left eye), Right = `−1 rad/s` (back-to-front on left eye).

| Measure | `vision` L | `vision` R | `sust_flank` L | `sust_flank` R | `lam100` L | `lam100` R | `lam50` L | `lam50` R | `ol_shunt+3x` L | `ol_shunt+3x` R |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `v:L1_L` | −37.0 | −36.9 | −65.1 | −65.1 | −65.3 | −65.4 | −65.3 | −65.4 | **−17.9** | **−17.9** |
| `v:L2_L` | −43.1 | −43.1 | −72.3 | −72.3 | −80.1 | −80.2 | −81.0 | −81.0 | **−18.2** | **−18.2** |
| `v:L3_L` | −4.64 | −4.63 | −6.29 | −6.29 | −12.7 | −12.7 | −12.7 | −12.7 | −11.4 | −11.4 |
| `v:Mi1_L` | −14.1 | −14.3 | −15.0 | −15.3 | −19.0 | −19.0 | −19.9 | −19.9 | −8.78 | −8.78 |
| `v:Mi4_L` | −6.82 | −6.78 | −8.89 | −8.83 | −10.7 | −10.7 | −11.0 | −11.0 | −5.92 | −5.92 |
| `v:Mi9_L` | +6.81 | +6.82 | +4.59 | +4.62 | −1.84 | −1.84 | −1.97 | −1.97 | −0.216 | −0.215 |
| `v:Tm1_L` | +9.31 | +9.18 | +7.67 | +7.44 | −0.939 | −0.918 | −0.082 | −0.065 | +1.75 | +1.75 |
| `v:Tm9_L` | +3.83 | +3.86 | +2.01 | +2.01 | +0.891 | +0.892 | +0.885 | +0.885 | +1.12 | +1.12 |
| `v:T4a_L` | −2.06 | −2.05 | −2.53 | −2.53 | −2.08 | −2.08 | −2.09 | −2.10 | −2.23 | −2.23 |
| `v:T4b_L` | −2.51 | −2.44 | −2.80 | −2.81 | −2.38 | −2.39 | −2.36 | −2.37 | −2.47 | −2.47 |
| `v:T5a_L` | −0.264 | −0.235 | −0.902 | −0.917 | +0.472 | +0.472 | +0.486 | +0.484 | +0.767 | +0.763 |
| `v:T5b_L` | −0.784 | −0.657 | −1.13 | −1.17 | −0.161 | −0.165 | −0.117 | −0.124 | +0.360 | +0.361 |
| `HS_L` | 4.50 | 4.83 | 2.00 | 2.17 | **85.5** | 85.2 | **86.3** | 85.8 | 104 | 104 |
| `HS_R` | 8.00 | 7.33 | 7.00 | 7.00 | 94.7 | **95.3** | 94.3 | **94.8** | 117 | **118** |
| `H2_L` | 2.50 | 0.500 | 0.500 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| `leaps` | 2.00 | 1.00 | 2.00 | 2.00 | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** |
| `act:takeoff` | 0.500 | 0.500 | 1.00 | 0.500 | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** |
| `spikes` | 14,050 | 13,520 | 13,722 | 14,280 | **9,656** | **9,868** | 10,062 | 9,758 | 12,178 | 12,497 |

- **Expectations: 0 of 6 met.**
- **What `lamina_adapt` (`Borst 2025` lamina-only high-pass) showed:** restricting `release_adapt` to `L1`/`L2`/`L4`/`L5` (100 or 50 ms) while leaving photoreceptors, `L3`, and all medulla/lobula cells sustained (`0 ms`) eliminated every spurious motor burst (`leaps`, `act:takeoff`, `act:jump`, `act:abdomen_bend`, `act:song.pulse`, `act:proboscis_extend` all `0.000` across all 6 arms), cut whole-brain spiking from `14,050` to `9,656 spikes/s`, raised `T5` above rest (`+0.47` to `+0.96 mV`), and moved both `HS_L` and `HS_R` slightly in their preferred front-to-back direction (`+0.3` to `+0.6 Hz`). However, tonic inhibitory `L1` (`80` resting steps of glutamate) held non-adapting rectified `Mi1` (`−19.0 mV`) and `Mi4` (`−10.7 mV`) far below `0 mV`, leaving both silent (`release = 0`).

**Follow-up diagnostics (same `turn.json`, `2.0 s`, seed 0; scratch runs):**

1. **Keeping `Mi4`/`CT1`/`C3` alive above `L1` inhibition (`sustained-alive-mi4`, 8 arms, 77.0 s):** making `Mi4`/`CT1`/`C3` tonic and sustained (`release_adapt = 0 ms`, `tau_m = 100 ms`) while giving `L1`/`L2`/`Mi1`/`Tm3`/`Tm1`/`Tm2`/`Tm4` `release_adapt = 50 ms` (`tonic_mi4_50ms`) eliminated all spurious `leaps`/`takeoff`/`jump` (`0.00`), held spikes at `11,346–12,015/s`, and leaned all four left-eye motion detectors plus `HS_L` in the preferred direction (`v:T4a_L` `−2.65` vs `−2.67 mV`, `v:T4b_L` `−2.95` vs `−2.96 mV`, `v:T5a_L` `−0.125` vs `−0.199 mV` [`+0.074 mV`], `v:T5b_L` `−0.605` vs `−0.620 mV`, `HS_L` `6.17` vs `6.00 Hz`), still below `0.1 mV` because at `lineage`'s `weight = 0.16748 mV` and placeholder `release_rate = 10 Hz/mV` the 3-synapse graded voltage gain is `~0.04 mV/mV`.
2. **Raising the unmeasured global `release_rate` (`graded-gain-shunt`, 6 arms, 119.3 s):**
   - `tonic_mi4_50ms` at `release_rate = 25 Hz/mV` (`T4`/`T5` shunting only): **all four horizontal LPTC groups fired higher in their biological preferred direction** (`HS_L` `16.8` vs `16.2 Hz`; `HS_R` `30.2` vs `15.7 Hz` [`+14.5 Hz`]; `H2_L` `10.5` vs `8.00 Hz` [`+2.5 Hz`]; `H2_R` `5.00` vs `2.00 Hz` [`+3.0 Hz`]), and `v:T5a_R` (`−2.36` vs `−2.50 mV`, `+0.14 mV`) and `v:T5b_R` (`−2.73` vs `−2.85 mV`, `+0.12 mV`) exceeded `0.1 mV` — at the cost of additive `L1` blowing up to `−158 mV` and whole-brain spikes jumping to `183,716–194,016 spikes/s`.
   - Adding whole-`ol_intrinsic` shunting (`+44 / −20 mV`, `−6 mV` on `T4`/`T5`) at `release_rate = 25 Hz/mV` kept `L1` bounded at `−17.6 mV` and spikes quiet at `12,248–12,885 spikes/s` while keeping both `HS_L` (`1.50` vs `1.33 Hz`) and `HS_R` (`2.50` vs `1.83 Hz`) preferring front-to-back motion — but tonic `release_rest = 20 mV` (`80` resting steps) on inhibitory `Mi4`/`CT1`/`C3`/`Mi9` against rectified `0`-step `Mi1`/`Tm3` pinned `T4` near `e_inh = −6 mV` (`−4.18` to `−4.44 mV`; `−4.68` to `−4.87 mV` at `release_rate = 40 Hz/mV`).

## 39. Per-neuron leak potential (Borst 2025) and wide-field optic-lobe fan-in on MaleCNS

2026-12-01, for [[Q023 photoreceptor columns|Q023]] and [[Q032 where a graded cell rests|Q032]] ([[shunting and cell kinetics]], section [[shunting and cell kinetics#10. Per-neuron leak reversal potential|10]]). `crates/drosophila-core/experiments/lamina-leak-potential.json`, run via `target/release/flybench run crates/drosophila-core/experiments/lamina-leak-potential.json --seeds 1` on MaleCNS graph `48585d6a`, harness `f80da04e`, base `lineage` (`turn.json`, `2.0 s`, `flip = false`, `walk_drive = 0.5`, photoreceptors only, `Zhao 2025` measured optics, `5.7°` blur, `"outer photoreceptors"`, `"phototransduction"`). Compares `vision` baseline against pure [[Borst 2025]] (`release_adapt = 0 ms`, `release_rest = 0 mV`, all `ol_intrinsic` half-wave rectified, `v_leak = +30 mV` on `L1`–`L3`, whole-`ol_intrinsic` conductance shunting `+44 / −20 mV` with `−6 mV` on `T4`/`T5`, slow `tau_m = 100 ms` on `L3`/`Mi4`/`Mi9`/`Tm9`/`CT1`/`C3`) at `release_rate = 10, 25, 40 Hz/mV`, plus a tonic-adapting `L1`/`L2` arm (`release_rest = 20 mV`, `release_adapt = 100 ms` on `L1`/`L2` only, `release_rate = 25 Hz/mV`).

**Main experiment (`lamina-leak-potential.json`, 10 arms × 1 seed × 2.0 s, 135.4 s).** Left = `+1 rad/s`, Right = `−1 rad/s`.

| Measure | `vision` L | `vision` R | `pure10` L | `pure10` R | `pure25` L | `pure25` R | `pure40` L | `pure40` R | `adaptL1L2` L | `adaptL1L2` R |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `v:L1_L` | −37.0 | −36.9 | **+0.906** | **+0.890** | −8.31 | −8.32 | −11.8 | −11.8 | −14.1 | −14.1 |
| `v:L2_L` | −43.1 | −43.1 | **+0.085** | **+0.069** | −8.53 | −8.54 | −11.9 | −11.9 | −14.9 | −14.9 |
| `v:L3_L` | −4.64 | −4.63 | **+13.0** | **+13.0** | **+4.97** | **+4.98** | **+2.09** | **+2.09** | +3.82 | +3.82 |
| `v:L5_L` | −4.30 | −4.31 | −0.696 | −0.688 | −0.782 | −0.782 | −1.11 | −1.11 | −3.94 | −3.94 |
| `v:Mi1_L` | −14.1 | −14.3 | −1.50 | −1.49 | −2.64 | −2.64 | −4.20 | −4.20 | −13.4 | −13.4 |
| `v:Tm3_L` | −13.2 | −13.4 | −1.99 | −1.98 | −2.13 | −2.12 | −2.49 | −2.49 | −12.5 | −12.5 |
| `v:Mi4_L` | −6.82 | −6.78 | −3.07 | −3.07 | −5.29 | −5.30 | −6.67 | −6.67 | −8.74 | −8.74 |
| `v:Mi9_L` | +6.81 | +6.82 | **+1.78** | **+1.79** | −0.533 | −0.530 | −2.08 | −2.08 | −3.04 | −3.04 |
| `v:Tm1_L` | +9.31 | +9.18 | −2.15 | −2.16 | −4.02 | −4.02 | −4.75 | −4.74 | +1.63 | +1.63 |
| `v:Tm9_L` | +3.83 | +3.86 | **+0.634** | **+0.634** | −0.981 | −0.996 | −2.15 | −2.14 | −2.74 | −2.74 |
| `v:T4a_L` | −2.06 | −2.05 | −1.43 | −1.43 | −2.20 | −2.21 | −2.61 | −2.61 | −3.16 | −3.16 |
| `v:T4b_L` | −2.51 | −2.44 | −1.38 | −1.38 | −2.13 | −2.13 | −2.55 | −2.54 | −3.05 | −3.05 |
| `v:T5a_L` | −0.264 | −0.235 | −1.68 | −1.68 | −2.70 | −2.71 | −3.17 | −3.16 | −2.79 | −2.79 |
| `v:T5b_L` | −0.784 | −0.657 | −1.68 | −1.68 | −2.73 | −2.74 | −3.22 | −3.21 | −2.86 | −2.86 |
| `HS_L` | 4.50 | 4.83 | 0.00 | 0.00 | 0.00 | 0.00 | 0.333 | 0.333 | 0.833 | 0.833 |
| `HS_R` | 8.00 | 7.33 | 0.00 | 0.00 | 0.00 | 0.00 | 0.333 | 0.333 | 0.833 | 0.833 |
| `H2_L` / `H2_R` | 2.50 / 0.00 | 0.500 / 0.00 | 0 / 0 | 0 / 0 | 0.50 / 0.50 | 0.50 / 0.50 | 0.50 / 0.50 | 0.50 / 0.50 | 0.50 / 0.50 | 0.50 / 0.50 |
| `leaps` | 2.00 | 1.00 | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** | 1.00 | 1.00 |
| `act:takeoff` | 0.500 | 0.500 | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** | **0.00** | 0.500 | 0.500 |
| `spikes` | 14,050 | 13,520 | **7,592** | **7,805** | 8,959 | 9,074 | 8,641 | 8,550 | 19,831 | 19,836 |

- **Expectations: 0 of 6 met.** Every `borst_pure_*` arm had `0` spurious motor bursts (`leaps`, `takeoff`, `jump`, `abdomen_bend`, `proboscis_extend`, `song.pulse` all `0.000`) and quiet whole-brain spiking (`7,592–9,074 spikes/s`), and at `release_rate = 10` `L1`–`L3` rested positive (`+0.91 / +0.085 / +13.0 mV`) and naturally drove `Mi9` (`+1.78 mV`) and `Tm9` (`+0.634 mV`). Yet `Mi1`, `Tm3`, `Mi4`, `Tm1`, `T4`, and `T5` sat negative (`−1.38` to `−6.67 mV`) and `HS` was silent (`0–0.33 Hz`).

**Follow-up diagnostics (MaleCNS connectome fan-in + scratch runs on `turn.json`, seed 0):**

1. **Operating-point check (`diag-borst-operating-point`, 4 arms × 1.5 s, 47.0 s):** applying input gain `0.25` to `L1`/`L2` under `borst_pure_rate25` lifted `L1`/`L2`/`L3` to `+6.46 / +4.62 / +5.05 mV` (preventing uniform-weight `R1-R6`'s ~`135–145` contacts from pinning `L1`/`L2` negative), yet `L5` (`−3.47 mV`), `Mi1` (`−7.57 mV`), `Tm3` (`−7.15 mV`), `Tm1` (`−2.87 mV`), `Tm2` (`−3.67 mV`), `T4a_L` (`−2.49 mV`), and `T5a_L` (`−2.84 mV`) remained negative (even with `+10 mV` `v_leak` added on `Mi1`/`Tm3`, `Mi1` was `−3.38 mV` and `Tm3` `−1.54 mV`).
2. **Wide-field inhibitor fan-in and voltage check (`diag-widefield-voltages`, 1.0 s, 29.4 s):** inspecting MaleCNS incoming contact counts and measuring cell voltages under the same `L1`/`L2` gain `0.25` run revealed why columnar medulla and `T4`/`T5` cells were pinned below `0 mV`:

| Cell type (L side) | Cells (`n_L`) | Exc contacts/cell | Inh contacts/cell | `L2+L3` contacts/cell | Mean voltage (mV) |
|---|---:|---:|---:|---:|---:|
| `CT1` (GABA) | 1 | **77,156** | 4,162 | 0 | **+17.7** |
| `Dm4` (Glu) | 51 | 354 | 193 | 237 | **+11.2** |
| `Dm12` (Glu) | 139 | 335 | 256 | 256 | **+10.9** |
| `Dm17` (Glu) | 4 | **6,430** | 2,308 | **3,640** | **+9.92** |
| `Dm6` (Glu) | 33 | **2,456** | 637 | **2,022** | **+6.47** |
| `Dm15` (Glu) | 243 | 124 | 62 | 115 | **+5.24** |
| `Pm2b` (GABA) | 59 | **3,567** | 643 | 0 | **+3.45** |
| `Pm2a` (GABA) | 110 | **2,452** | 636 | 0 | **+2.95** |
| `Tm1` (ACh, columnar) | 887 | 130 | 231 | 108 | −2.82 |
| `Mi1` (ACh, columnar) | 886 | 124 | 254 | 21 | −7.61 |
| `T4a` (ACh, columnar) | 835 | 122 | 105 | 0 | −2.48 |
| `T5a` (ACh, columnar) | 826 | 122 | 77 | 0 | −2.82 |

**Verification.** `graded-v-leak` matches Brian2 `method="exponential_euler"` spike-for-spike and within `< 1e-9 mV` at every step (24/24 golden files passing). All 8 baseline `bench_kernel` hashes remain bit-identical ([[benchmarks]]).
