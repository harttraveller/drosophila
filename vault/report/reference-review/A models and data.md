Reviewed against `drosophila/prototype/core.py`, `drosophila/prototype/registration.py` and [[research and design|meta/agent/docs/research-and-design.md]] (called "the doc" below).

Evidence labels:

- `[code]`: I read the code that does it.
- `[claim]`: prose only, or a statement that rests on knowledge from outside the repository (marked as such).
- `[data]`: I computed it by reading a data file with a small read-only script (pyarrow / stdlib). Nothing in the reference repositories was run, built or modified. Scripts are in the scratchpad `review/` folder (`shiu_data.py`, `sign_x.py`, `fw_ann.py`, `fw_q.py`, `fw_q2.py`, `mc_ann.py`, `mc_q.py`, `mc_q2.py`, `mc_nt.py`, `mc_w.py`, `bench.py`, `shiu_res.py`).
- `[derived]`: arithmetic of mine on top of code or data facts.

Two sources outside the assigned repositories were used because the assigned repositories do not ship the MaleCNS tables themselves:

- The project's own download cache `~/.drosophila/` (MaleCNS **v1.0** `body-annotations`, `body-neurotransmitters`, `connectome-weights`). All MaleCNS column names, vocabularies and counts below come from these files, not from `2025malecns` (whose READMEs still describe v0.9).
- No Brian2 source is available offline, so two statements about Brian2 semantics are `[claim]` and should be confirmed with a five-line Brian2 test.

Repository paths are relative to `.local/reference/<repo>/`.

---

## Drosophila_brain_model

What it is: the original Shiu et al. research code. One 373-line Brian2 file (`model.py`), an 84-line analysis helper (`utils.py`), two notebooks, and the prepared FlyWire inputs for v630 (paper) and v783 (public). FlyWire only, brain only, no body or environment. MIT. Mature as a paper artefact, not a library: one experiment = build network, run 30 trials of 1 s, write spikes.

### The model exactly as the code has it

Parameters `[code]` `model.py:15-53`:

| Name in code | Value | Meaning |
|---|---|---|
| `v_0` | −52 mV | resting potential |
| `v_rst` | −52 mV | reset potential |
| `v_th` | −45 mV | threshold |
| `t_mbr` | 20 ms | membrane time constant (comment: C·R = 0.002 µF × 10 MΩ) |
| `tau` | 5 ms | synaptic time constant |
| `t_rfc` | 2.2 ms | refractory period |
| `t_dly` | 1.8 ms | delay |
| `w_syn` | 0.275 mV | "weight per synapse (note: modulated by exponential decay)"; comment says "Free parameter" |
| `r_poi` | 150 Hz | default Poisson rate |
| `r_poi2` | 0 Hz | rate of a second Poisson group |
| `f_poi` | 250 | "scaling factor for Poisson synapse; 250 is sufficient to cause spiking" |
| `t_run` | 1000 ms | trial length |
| `n_run` | 30 | trials |

The step size is not set anywhere in `model.py`; it is Brian2's default clock (0.1 ms). Eon states this explicitly: `eonsystemspbc--fly-brain/code/run_pytorch.py:49`.

Equations `[code]` `model.py:44-52`:

```
dv/dt = (v_0 - v + g) / t_mbr : volt (unless refractory)
dg/dt = -g / tau               : volt (unless refractory)
rfc                            : second          # per-neuron refractory period
threshold: v > v_th
reset:     v = v_rst; w = 0; g = 0 * mV
```

- `g` has units of **volts**, not conductance or current. `[code]` `model.py:46`
- Integration is `method='linear'` (Brian2's exact integrator for linear systems), not forward Euler. `[code]` `model.py:163`
- Refractory period is a per-neuron state variable `rfc`, initialised to `t_rfc`. `[code]` `model.py:166,172`
- Initial state `v = v_0`, `g = 0`. `[code]` `model.py:170-171`
- Synapses: `Synapses(neu, neu, 'w : volt', on_pre='g += w', delay=params['t_dly'])`, one homogeneous delay for every connection. `[code]` `model.py:175`
- Weight: `syn.w = df_con['Excitatory x Connectivity'].values * params['w_syn']`. `[code]` `model.py:183`
- The `w = 0` in the reset string refers to no neuron variable (the neuron has only `v`, `g`, `rfc`). In Brian2 an assignment to an undeclared name in abstract code creates a temporary, so it does nothing. `[claim]` (Brian2 semantics)

Poisson input `[code]` `model.py:83-104`:

```
PoissonInput(target=neu[i], target_var='v', N=1, rate=params['r_poi'],
             weight=params['w_syn']*params['f_poi'])
neu[i].rfc = 0 * ms   # no refractory period for Poisson targets
```

- Target variable is **`v`**, not `g`. Each event adds 0.275 × 250 = **68.75 mV** straight onto the membrane (−52 → +16.75 mV), so each event forces one spike. It bypasses the synaptic filter.
- `N=1`: one Bernoulli draw per neuron per 0.1 ms step with p = rate × dt (0.015 at 150 Hz, 0.02 at 200 Hz). At most one event per step.
- The stimulated neuron's refractory period is set to 0 for the whole run, for all of its spikes including those caused by network input.
- So "activate at r Hz" means "replace this neuron's output with a Poisson train of about r Hz, and remove its refractory period". Measured in the shipped results: 21 GRNs driven at 200 Hz fire at 191–202 Hz. `[data]` `results/example/sugarR.parquet`
- One PoissonInput object is created per stimulated neuron (a Python loop). `[code]` `model.py:84-104`

Silencing `[code]` `model.py:124-125`: `syn.w[' {} == i'.format(i)] = 0*mV` zeros the weights of synapses whose **presynaptic** index is the silenced neuron. Only outgoing connections are cut. The silenced neuron still receives input and still spikes in the output. The README says "sets all synaptic connections to and from those neurons to zero" (`Readme.md:28`); the code does not do the "to" half.

Output `[code]`:
- One `SpikeMonitor` on all neurons; only neurons with at least one spike are kept. `model.py:186,210`
- Result table: one row per spike, columns `t` (seconds), `trial`, `flywire_id`, `exp_name`, saved as brotli parquet. `model.py:240-246,373`
- Rate = spike count in a trial / `t_run`, then mean and standard deviation over the 30 trials. Neurons that never spiked are absent and become NaN (the notebooks `fillna(0)`). `utils.py:60-65,77-78`
- Trials are independent processes (joblib `loky`), each rebuilding the whole network. No seed is set. `model.py:356-362`

### Missed

- **No current injection exists in the Shiu model.** The only inputs are Poisson spikes onto `v` and silencing (`model.py:58-127`). The doc's section 4.4 ("or by injecting a steady current") and the prototype's `Brain.drive(population, mv)` have no counterpart here, so `drive` is a Strandbeest invention whose meaning has to be defined by us (constant term in `dv/dt`? clamp of `g`?). If it means a constant added to `(v_0 − v + g)`, nothing fires below 7 mV, and the rate is f = 1 / (2.2 ms + 20 ms · ln(I / (I − 7))): 15 mV → 68 Hz, 30 mV → 133 Hz. With the prototype's looming gain of 0.2 mV per degree, [[LPLC2]] would stay silent below 35° of angular size. `[derived]`
- **A second, independent input group** (`neu_exc2`, `r_poi2`) is part of the public interface, used for sugar + bitter and sugar + water interaction experiments. `[code]` `model.py:95-104,296-298`; `figures.ipynb` cells 24, 27, 45
- **Validation targets shipped in the repository** that we can test a kernel against without the paper (all on the v630 files, 30 trials × 1 s) `[data]` `results/example/*.parquet`:
  - 21 "sugar" GRNs at 200 Hz: [[MN9]] (`720575940660219265`) = **93.3 ± 3.2 Hz**; the other [[MN9]] (`720575940645521262`) = 61.8 Hz; 448 active neurons; 17,052 spikes per trial.
  - Same at 100 Hz: [[MN9]] = **67.0 ± 6.6 Hz** (other [[MN9]] 48.6 Hz); 404 active neurons; 9,636 spikes per trial. This is probably what the doc's "67.8 Hz against 68.0" refers to; the stimulation rate must be stated with it.
  - Same at 100 Hz with GRN `720575940617937543` silenced: [[MN9]] = 63.3 Hz.
- **Other senses and actions already exercised by Shiu** `[code]` `figures.ipynb`: water GRNs (cell 32, 18 IDs), bitter GRNs and Ir94e GRNs (cell 23, 21 and 18 IDs), Johnston's organ neurons JON-CE (70 IDs), JON-F (60), JON-D_m (16) (cell 50), read out on antennal-grooming descending neurons aDN1 `720575940616185531`, aDN2 `720575940629806974` (cell 54) and aBN1 `720575940630907434` (cell 62). The prototype has no grooming action.
- `sez_neurons.pickle` is a dict of 106 named SEZ cell types → FlyWire IDs (372 IDs), used to activate each type and read [[MN9]] (`figures.ipynb` cells 17-19). `[data]` (disassembled, not unpickled)

### Misunderstandings (doc section 4, line by line)

| Doc statement | What the code has | Verdict |
|---|---|---|
| 4.1 parameter table | all eight values identical | correct |
| 4.1 "0.275 mV (fitted on FlyWire)" | comment says only "Free parameter" (`model.py:36-37`) | the fitting is not in the repo |
| 4.1 "Simulation step 0.1 ms" | not set; Brian2 default clock | correct by default |
| 4.2 `dv/dt = (v_rest − v + g)/tau_m`, not updated while refractory | identical (`model.py:45`) | correct |
| 4.2 `dg/dt = −g/tau_s` | has `(unless refractory)` too (`model.py:46`): **`g` is frozen, it does not decay, while the neuron is refractory** | incomplete |
| 4.2 "if v > v_threshold: spike, v = v_reset" | reset is `v = v_rst; g = 0 mV` (`model.py:52`): **`g` is zeroed on every spike** | missing |
| 4.2 "g += sign · contacts · weight after the delay" | `g += w`, `w = (Excitatory x Connectivity) · w_syn`, delay 1.8 ms (`model.py:175,183`) | correct |
| 4.2 "Input that arrives while the target neuron is refractory is dropped" | `on_pre='g += w'` is a synaptic statement. Brian2's `(unless refractory)` flag applies to differential equations only, so the increment is applied, held without decay, and acts when the refractory period ends | **wrong for Shiu** `[claim]` (Brian2 semantics); true of the Eon reimplementations (see next section) |
| 4.2 "Poisson-driven neurons have refractory set to zero" | `model.py:92,103` | correct |
| 4.3 sign from transmitter columns | the repo contains **no transmitter column and no derivation**. It ships a precomputed `Excitatory` ∈ {+1, −1} | see below |
| 4.4 input "Poisson or steady current" | Poisson onto `v` only | current injection is not Shiu |
| 4.4 "Silencing: connections to and from set to zero" | outgoing only (`model.py:124-125`) | README says both, code does one |
| 4.4 output "spike times or counts" | spike times; rate = count / 1 s, mean of 30 trials | correct |

Further points the doc and prototype do not have:

- **`weight_mv = 0.275` is a jump in `g`, not a postsynaptic potential.** With τ_m = 20 ms and τ_s = 5 ms the voltage response to one contact peaks at 0.1575 × 0.275 = **0.043 mV**, 9.2 ms after arrival. One synchronous volley needs about 162 contacts to reach threshold from rest. The docstring "per synaptic contact" in `core.py:88` is right, but anyone reading it as a PSP size will be off by a factor of 6. `[derived]` from `model.py:45-46`
- **The 1.8 ms delay plus the 9 ms rise** means the fastest disynaptic effect takes well over 10 ms. A 20 ms tick is about one synaptic stage. `[derived]`
- **The weight column** `[data]` `Connectivity_783.parquet`: columns `Presynaptic_ID`, `Postsynaptic_ID`, `Presynaptic_Index`, `Postsynaptic_Index`, `Connectivity`, `Excitatory`, `Excitatory x Connectivity` (all int64).
  - `Connectivity` is an **unsigned contact count**, 1 to 2,405. `Excitatory` is +1 or −1, never 0. `Excitatory x Connectivity` is exactly their product (−2,405 to +1,897); this signed count is what the model reads.
  - 138,639 neurons (`Completeness_783.csv`: an ID index and one column `Completed`, all True), 15,091,983 connections, 54,492,922 contacts.
  - **No minimum-contact threshold is applied**: 7,496,016 connections (50%) have 1 contact and 12,391,470 (82%) have fewer than 5. The Eon README's "~5M synapses" (`README.md:4`) does not describe this file.
  - **No self-connections** (0) and no duplicate pairs. The doc's MaleCNS build policy "keep all edges including self-connections" differs from Shiu's graph (MaleCNS has 101 self-connections, 474 contacts, among kept neurons).
  - Sign is constant per presynaptic neuron: 96,672 excitatory, 41,333 inhibitory, 634 with no outgoing connection. 1,549 neurons have no input.
  - v630 file for comparison: 127,400 neurons, 14,687,178 connections, 52,793,639 contacts.
- **How the sign was derived, reconstructed empirically** `[data]` (joined `Excitatory` to `flywire_annotations` `top_nt` by `root_id`; 138,625 of 138,639 IDs match):

  | `top_nt` (annotations v3.2) | sign +1 | sign −1 | no outgoing edge |
  |---|---|---|---|
  | [[acetylcholine]] | 84,162 | 1,719 | 144 |
  | [[glutamate]] | 2,941 | 21,863 | 54 |
  | [[GABA\|gaba]] | 1,348 | 17,731 | 68 |
  | [[dopamine]] | 5,897 | 3 | 5 |
  | [[serotonin]] | 2,127 | 9 | 65 |
  | [[octopamine]] | 192 | 1 | 17 |
  | none | 0 | 0 | 279 |

  So the rule is "[[GABA]] and [[glutamate]] → −1, everything else → +1", applied to an older prediction table (6,021 neurons, 4.4%, disagree with today's `top_nt`).
- **"Neurons with no prediction are excitatory" is vacuous on FlyWire.** All 279 Shiu neurons without a `top_nt` have no outgoing connection, because the prediction is made from a neuron's own presynapses. The question only becomes real on MaleCNS, where 3,177 kept neurons have no usable prediction (see `2025malecns`).
- **Photoreceptors are mostly excitatory in Shiu's graph, which is biologically wrong.** They are histaminergic (inhibitory onto lamina cells). The classifier has no [[histamine]] class, so R1-6 are predicted ACh / Glu / 5-HT / [[GABA]]; in the Shiu file about 6,400 R1-6 are +1 and about 1,100 are −1. The annotation column `known_nt` carries `histamine` for 9,795 neurons and can be used to correct this. `[data]` This adds to the doc's section 5.1 reasons not to drive photoreceptors.
- **Kenyon cells** are predicted [[dopamine]] (4,130 + 1,042) but `known_nt` says [[acetylcholine]]; the sign is +1 either way. `[data]`
- **Shiu's "sugar" input is not a pure sugar population by today's typing.** Of the 21 IDs (`figures.ipynb` cell 4): 9 are [[LB3c]] `sugar`, 5 are [[LB3d]] `high_salt/heavy_metal`, 4 are LB4b `putative_attractive`, 2 are [[LB3b]] `sugar/low_salt`, 1 is not in the v783 table (Eon replaced `720575940620900446` with `720575940639259967`, `eonsystemspbc--fly-brain/code/benchmark.py:75`). The "water" list is 11 [[LB3a]] `water` + 7 [[LB3c]] `sugar`. The bitter list is all `bitter` (LB1a-d). The Ir94e list is [[LB1e]] `glutamate` + LB2 `putative_aversive`. `[data]` A kernel check must use Shiu's ID list, not an annotation query for "sugar", or the numbers will not match.
- **The stimulated populations are unilateral**, and Shiu's side labels are the opposite of the annotation table's `side`. The "right hemisphere" sugar GRNs (`figures.ipynb` cell 4 comment) are all `side = left` in `flywire_annotations`; "[[MN9]] left" `720575940660219265` is `side = right`. `[data]` See the `flywire_annotations` section; this matters for anything that computes left minus right.
- **Stale prose**: `example.ipynb` cell 6 says "By default, the neurons are excited at 200 Hz"; the code default is 150 Hz (`model.py:39`). The shipped `sugarR.parquet` was run at 200 Hz (GRN rates 191–202 Hz). `[data]`
- **JON-CE in Shiu drives antennal grooming, not a tilt response.** `figures.ipynb` cells 50-72 activate JON-CE/F/D and read aDN1, aDN2 and aBN1. The prototype feeds IMU tilt into the same cells (`core.py:308-315`). Whatever else it does, tilt input will drive the grooming circuit.

### Details

- A Poisson-driven neuron also keeps integrating network input, with no refractory limit. Stimulating an interneuron population (the prototype's `Brain.fire` on anything that is not a first-order sensory cell) removes that population's refractory period. `[code]` `model.py:92`
- Because Poisson increments land on `v` after the threshold check and before the reset, an event in the step where the neuron is already spiking is erased by the reset. Expected loss ≈ rate × dt (2% at 200 Hz), consistent with the 191–202 Hz measured. `[claim]` (Brian2 schedule order) + `[data]`
- Activity is very sparse in the validation regime: 448 of 127,400 neurons fire at all with 21 GRNs at 200 Hz; 34 exceed 100 Hz, 296 exceed 10 Hz. `[data]` `results/example/sugarR.parquet` Speed figures measured in this regime say little about a closed loop with vision input.
- Neuron index = row order of the completeness CSV (`flyid2i`), the same index used in the parquet `*_Index` columns. `[code]` `model.py:342-344`

### Design ideas

- The whole public surface is one function: `run_exp(exp_name, neu_exc, path_res, path_comp, path_con, params, neu_slnc, neu_exc2, n_proc, force_overwrite)` with IDs, not indices (`model.py:296-298`). Our `Brain.fire` / `Brain.silence` map onto it directly, which makes a Shiu-compatibility test cheap to write.
- Parameters travel as one dict including the equation strings; changing a rate is `params['r_poi'] = 100 * Hz` (`example.ipynb` cell 13). Avoid: it is a mutable module-level default shared by every call.
- Avoid: the network is rebuilt from the parquet file for every trial (`model.py:279`), about 50 s per 30 trials on a workstation and 1,101 s on Colab (`fly_connectome_data_tutorial/python/fly_connectome_06_LIF_model.ipynb` cell 8 output).

---

## eonsystemspbc--fly-brain

What it is: a benchmark harness, not an embodiment project. The Shiu model on FlyWire v783, reimplemented on Brian2 C++ standalone, Brian2CUDA, PyTorch, NEST GPU (custom neuron), GeNN and Brian2GeNN, with timing tables and spike-parity scripts for a paper. One experiment is hard-coded (sugar GRNs at 200 Hz), a second is defined (P9 at 100 Hz). GPL-2.0-or-later; the vendored Shiu files stay MIT (`README.md:417-424`). The repository has a single commit ("add LICENSE").

### Missed

- **Nothing about closed-loop or embodied use is in this repository.** No body, no sensor encoder, no decoder, no stepping interface: every backend runs a fixed stimulus for a fixed duration and writes spikes. `[code]` (searched all tracked text files for closed-loop, embodied, flygym, MuJoCo, sensor; only hits are the P9 experiment and the vendored notebook)
- The only trace of the embodied demo is the modified vendored notebook `code/paper-phil-drosophila/example.ipynb`, which lists "the descending neurons that we care about. These descending neurons may be used to control the body of the fly" (cell 2) `[code]`:

  | Name in notebook | FlyWire ID | Annotation `cell_type` | Stated use |
  |---|---|---|---|
  | P9_oDN1 left / right | `720575940626730883` / `720575940620300308` | [[DNg97]] (MaleCNS synonym "Sapkal 2024: oDN1") | [[walking speed\|forward velocity]] |
  | P9 left / right | `720575940627652358` / `720575940635872101` | [[DNp09]] | driven at 100 Hz as the "walking" baseline |
  | [[DNa01]] right / left | `720575940627787609` / `720575940644438551` | [[DNa01]] | turning |
  | [[DNa02]] right / left | `720575940629327659` / `720575940604737708` | [[DNa02]] | turning |
  | MDN_1..4 | `720575940616026939`, `720575940631082808`, `720575940640331472`, `720575940610236514` | MDN | backward walking / startle |
  | Giant_Fiber_1, 2 | `720575940622838154`, `720575940632499757` | [[DNp01]] | escape |
  | [[MN9]] left / right | `720575940660219265` / `720575940618238523` | CB0701 | feeding |
  | aDN1 right / left | `720575940616185531` / `720575940624319124` | DNg62 | antennal grooming |

  Note that [[walking speed|forward velocity]] is read from **oDN1 ([[DNg97]])**, while **P9 ([[DNp09]]) is an input**, not an output. The prototype reads [[DNp09]] as part of `walk` (`core.py:405-413`).
- Stimulus sets in that notebook that the prototype has no channel for `[code]`: 39 Or56a olfactory receptor neurons at 250 Hz, "Olfaction: Aversive → Repulsion" (cells 33-35); 42 bitter GRNs at 200 Hz (cell 15); Johnston's organ JO-E and JO-C subgroups at 300 Hz with the note "JO-CEs are vibration/touch sensitive neurons that trigger grooming when moved" (cells 26-29).
- Lifecycle features present here that the prototype lacks `[code]`: a fixed spike-file schema (`time_ms`, `trial`, `neuron_index`, `flywire_id`, `exp_name`; `README.md:93-95`), a per-run manifest plus SHA-256 checksums (`code/benchmark.py:158-163`, `data/results/nature_2026_07/checksums.sha256`), batching of independent trials on one GPU (`code/run_genn.py:228`, `code/run_pytorch.py:337`), and a switch that disables spike recording for timing runs (`code/benchmark.py:33-39`).

### Misunderstandings

- **The doc's "input arriving while refractory is dropped" comes from these reimplementations, not from Shiu.** Three of them drop it, each differently `[code]`:
  - PyTorch multiplies the delayed input by a not-refractory mask before adding it to the conductance: `conductance * (1 - time_factor) + delay_buffer[:, 0, :] * refrac` (`code/run_pytorch.py:86-92,198-200`).
  - GeNN only reads `Isyn` inside `if(RefracTime <= 0.0)`; with a `DeltaCurr` postsynaptic model the input of a refractory step is discarded (`code/run_genn.py:192-201,268`).
  - NEST GPU sets `g_m = 0` on every refractory step (`scripts/nestgpu_source_files/src/user_m1.cu:77-82`).
  - The Brian2 runners keep Shiu's `on_pre='g += w'` unchanged (`code/run_brian2_cuda.py:51-57,87-88`), which by Brian2's rules holds the input instead. `[claim]`
  The repo calls Brian2 CPU the "ground truth" (`README.md:114-117`) and accepts a backend as `MATCH` at Pearson > 0.99 on firing rates and Jaccard > 0.90 on the active set (`code/compare_ground_truth.py:248-256`), which this difference passes in the sparse sugar regime. The comparison output files are not in the repository. In high-rate or self-sustaining states (the regime of the doc's section 5.2) the two rules will diverge more. We should decide which rule our kernel implements and say so.
- **Doc 11.4 speed table.** The repo's own numbers `[data]` `data/benchmark-results.csv` (720 successful rows; RTX 4070 per `README.md:410` and `data/results/nature_2026_07/no_io/logs/pytorch_nest_fixed.log:22`; sugar experiment only; `realtime_ratio` = simulated seconds × trials / wall seconds of the simulation phase, `code/run_pytorch.py:518-522`). Medians over 6 runs:

  | Backend | 1 trial, 1 s | 1 trial, 100 s | 4 trials, 100 s | 32 trials, 100 s | build + setup, 1 trial |
  |---|---|---|---|---|---|
  | Brian2 C++ (CPU) | 0.34× | 0.35× | 0.78× | 0.77× | 2.1 s + 0.7 s |
  | Brian2CUDA | 0.084× | 0.275× | 0.275× | 0.26× | 18 s + 0.8 s |
  | PyTorch CUDA | 0.10× | 0.10× | 0.12× | 0.17× | 0 + 0.9 s |
  | NEST GPU | 0.94× | 0.94× | 0.94× | 0.95× | 0 + 3.5 s |
  | GeNN | 1.85× | 1.96× | 5.4× | 1.5× | 4.2 s + 10.6 s |
  | Brian2GeNN | 0.52× | 0.52× | 0.52× | 0.52× | 30–35 s + 0.7 s |

  - The doc's "GeNN 2.0×" is right for one trial (range 1.3–2.2× for runs of 1 s or longer). GeNN's best aggregate is 5.2–5.6× at batch 4 and falls to about 1.5× at batch 32.
  - The doc's "Brian2CUDA 0.27×" is the 100 s figure; at 1 s it is 0.084× because of fixed overhead.
  - Missing from the doc: Brian2 on CPU (0.34–0.40× single trial, compiled C++) and NEST GPU (0.94×).
  - **All of this is for about 400 active neurons out of 138,639** (median 387–455 active, about 17,000 spikes per simulated second). Event-driven cost scales with spikes, so these ratios are an upper bound for a closed loop with visual input.
- **README overclaims / errors** `[claim]` vs `[data]`: "~5M synapses" (`README.md:4`) against 15.09M connections / 54.5M contacts in the shipped file; the project tree names `code/paper-brian2/` (`README.md:365`) but the directory is `code/paper-phil-drosophila/`; "all six frameworks share the same model" (`README.md:295`) but silencing and the second input group are not implemented uniformly (below).

### Details: what differs between backends

| Aspect | Brian2 / Brian2CUDA / Brian2GeNN | PyTorch | GeNN | NEST GPU |
|---|---|---|---|---|
| Integration | exact (`method='linear'`) | forward Euler: `v += dt/τm·(g − (v − v_rest))`, `g ·= (1 − dt/τs)` | forward Euler, same form | forward Euler `v_m += (v_0 − v_m + g_m)·h/τm; g_m −= g_m·h/τs` |
| Threshold | `v > v_th` | `v − v_th > 0` | `RefracTime <= 0 && V > Vthresh` | **`v_m >= v_th`** |
| `g` on spike | reset to 0 | reset to 0 | reset to 0 | reset to 0 |
| Input during refractory | held `[claim]` | dropped | dropped | dropped |
| `g` during refractory | frozen | decays (but is 0) | frozen (is 0) | forced to 0 |
| Poisson | `PoissonInput` onto `v`, 68.75 mV | Bernoulli(rate·dt) × 250 × 0.275 added to `v` | separate Bernoulli source population → `Vstim` via `DeltaCurr`, 68.75 mV | `poisson_generator` onto receptor 1 (= `v_m`), weight 68.75, delay 0.1 ms |
| Refractory of stimulated neurons | 0 | 0 | 0 | off (`ref_on = 0`) |
| Delay | 1.8 ms | 19-slot ring buffer per neuron (dense `batch × 19 × N`) | `axonal_delay_steps = 18` | 1.8 ms |
| Silencing | outgoing weights zeroed | **not implemented** | edges removed where pre **or** post is silenced | neuron integrates but emits no spike (`slnc_on`) |
| Second input group (`exc2`) | yes | **no** | refractory zeroed but **not stimulated** | generator created with rate hard-coded 0 |
| Trials | sequential re-runs (GPU) or joblib processes (CPU, cores − 4) | batched | batched | one subprocess per trial |
| Seed | none (Brian2GeNN: `srand(12345 + trial + 100000·round)`) | none | `GENN_SEED`, default 12345 | fixed (identical spike counts in all rounds) |

Evidence `[code]`: `code/run_brian2_cuda.py:39-58,87-110,184-187,306-307`; `code/run_brian2_genn.py:105-150,215-220`; `code/run_pytorch.py:36-47,55-65,68-92,117-130,163-210,247-271,303-310` (no `slnc` or `exc2` anywhere in the file); `code/run_genn.py:34-45,138-146,165-208,224-236,243-244,258-303`; `code/run_nestgpu.py:155-203`; `scripts/nestgpu_source_files/src/user_m1.cu:77-95,122-136,147`.

Other reusable facts:

- GeNN is the fastest because spike propagation is sparse and event-driven on the GPU, with the 18-step delay handled by the simulator (`code/run_genn.py:258-271`). PyTorch is slowest because every step does a full sparse matrix product over all 15M weights regardless of activity (`code/run_pytorch.py:255-258`) plus a dense delay-buffer roll.
- Weights are stored as float contact counts in the matrix and scaled by 0.275 at run time (`code/run_pytorch.py:307-310,253,260`), supporting the doc's "store integer counts, scale once" idea.
- Sparse matrix orientation in PyTorch is `[post, pre]` (`code/run_pytorch.py:303-306`).
- Whole-network outputs on v783 with these stimulus sets (Shiu's own code, 30 trials × 1 s; identical notebook with outputs kept in `fly_connectome_data_tutorial/python/fly_connectome_06_LIF_model.ipynb`) `[data]`:

  | Stimulus | Result (Hz) |
  |---|---|
  | 23 sugar GRNs at 200 Hz | [[MN9]] 91.7 and 62.2 |
  | + 42 bitter GRNs at 200 Hz | [[MN9]] 0.63 and 0.03 |
  | P9 pair at 100 Hz | oDN1 14.9 / 11.9; [[DNa02]] **17.5 / 6.5** |
  | P9 at 100 Hz + 104 [[LC4]] at 200 Hz | Giant Fiber 127.8 / 137.0; MDN 7.5–21.2; [[DNa01]] 10.0 / 9.6; oDN1 0.33 / 0.30; [[DNa02]] 2.0 / 0.2 |
  | P9 at 100 Hz + 39 Or56a ORNs at 250 Hz | [[DNa02]] 49.0 / 0.87; [[DNa01]] 18.0 / 7.2; oDN1 0.37 / 1.23 |

  Points for us: a bilaterally symmetric P9 input gives a 2.7:1 [[DNa02]] asymmetry on FlyWire, so the left-turn bias the Strandbeest write-up reported for MaleCNS is not specific to MaleCNS or to T4/T5 input. [[LC4]] alone drives MDN (the doc's "two-tick MDN burst during looming") and suppresses the forward neuron. Giant Fiber reaches about 130 Hz from [[LC4]] alone, not 300 Hz.

### Design ideas

- One spike-output schema and one results CSV across all backends, with a parity script that reports active-set Jaccard, per-neuron rate correlation and spike-count ratio (`code/compare_ground_truth.py:74-150`) and a pairwise spike-time match within a 1 ms tolerance (`code/compare_spike_outputs.py:117-135,254`). Worth copying for our Python-reference versus Rust check, with a stricter criterion than rate correlation.
- An experiment is a small dict: `neu_exc`, `neu_exc2`, `neu_slnc`, `stim_rate` (`code/benchmark.py:57-99`).
- Avoid: backend-specific copies of the parameter table (five dicts with different key names, e.g. `code/run_pytorch.py:36-47` versus `code/run_nestgpu.py:49-52`). This is how the silencing and second-group gaps crept in.
- Avoid: "ground truth" by rate correlation only. It hid a real semantic difference (refractory input handling).

---

## 2025malecns

What it is: supplemental data for Berg et al. (the MaleCNS paper): one notebook, eleven data files, two READMEs. No model, no simulation. The READMEs describe **v0.9** (`README_RELEASE_BUCKET.md:4`); the primary tables are not in the repository. Data CC-BY per the download page (not restated here). Authoritative.

### Missed

- **A curated function table for descending and ascending neurons**, with literature references: `supplemental_data/dnan_cluster_function_20260509.csv`, columns `bodyId, type, type_lab, cluster, function, reference`; 3,201 neurons, 320 with a function, 42 distinct function labels. `[data]` It is a ready source for an action catalog with citations. Labels and example types:
  - `walking`: [[DNg100]] (BDN2), [[DNg97]] (oDN1), DNg75, DNge050, DNge053, AN06B011
  - `turning during forwards walking`: [[DNa01]], [[DNa02]], [[DNg13]]; `steering`: DNa03, DNa11, DNae003, DNb02, DNb06, DNg55
  - `backwards walking`: MDN, AN17A026; `halting`: DNg60, [[AN19A018]]
  - `escape takeoff`: [[DNp04]], DNp05, DNp06, DNp35, [[DNp02]], DNp11; `escape takeoff, electrical`: [[DNp01]]
  - `flight` (53 neurons, e.g. DNa05, DNa15, DNb01, DNg02_a…g, DNg07, DNp03); `landing`: DNp07, DNp10
  - `ventral head grooming and front leg rubbing`: DNg12_a…h (42 neurons); `front leg rubbing`: DNg11; `antennal grooming`: DNg62 (aDN1), DNge078 (aDN2)
  - `song` / `wing vibration` / `pulse song`: [[pIP10]], [[pMP2]], [[DNp13]], DNp36, dMS9, AN08B*; `proboscis extension`: AN08B113; `feeding/hunger`: DNp29, DNp30, DNp62; `neuromodulatory`, `octopamine`, `reproduction`, `terminate mating`.
- **[[DNp09]]'s function label is "defensive responses, forwards turning, halting"** (references Zacarias 2018, Bidaye 2020). `[data]` same file. The prototype uses [[DNp09]] for forward throttle (`core.py:71,408`). The authors' label says it is at least as much a freezing / turning neuron. The neurons labelled plain `walking` are [[DNg100]] and [[DNg97]].
- **Motor domains** are a first-class vocabulary: the max-flow tables are partitioned by `sensory=` (chemosensory, gustatory, hygrosensory, mechanosensory, mechanosensory_proprioceptive, mechanosensory_tactile, olfactory, thermosensory, visual) and `motor=` (ad, am, fl, hl, hm, ml, nm, pm, rm, wm, xm). `[data]` archive member names of `supplemental_data/maxflow_sensorimotor_edges.20260509T1103.parquet.tar.gz`. These are the same codes as the `subclass` of motor neurons (below). The prototype's `body_map` could use them directly, and the nine sensory modalities show what the prototype has no channel for: olfactory, hygrosensory, thermosensory, tactile, chemosensory (non-taste).
- `sensory_network_traversal_model_layers.feather` gives each neuron's distance from the sensory periphery (`layer_min/max/mean/median`, `README.md:59-75`). Useful for the doc's untested idea in 11.3 (which neurons can be dropped if early stages are bypassed) and for ordering a display.
- `mcns_fw_edge_comp_mappings.json` maps every central-brain MaleCNS body and FlyWire root to a shared cross-matched type label (`README.md:129-141`); with `mcns_fw_edge_comp.feather` (per type-pair male and female weights) it is the tool for porting a population from one dataset to the other.

### Misunderstandings

- **"superclass = motor" does not exist** (`core.py:76`). MaleCNS v1.0 has `superclass` values `vnc_motor` (708) and `cb_motor` (107), total 815. `[data]` v1.0 annotations
- **The doc's "A different project keeps 165,122 neurons and 10.5 million connections. It appears to drop connections below 3 contacts"**: confirmed and completed. 165,122 is exactly `status == 'Traced'`, and Traced-to-Traced connections with weight ≥ 3 number 10,511,038. `[data]`
- **The authors' own filter is different from both** `[code]` `supplemental_data/quantify-neuron-connections.ipynb` cell 2: valid superclasses are those that are non-null **and do not contain `tbc`**; valid types exclude names containing `unclear` and the type [[Pm7_Li28]]; a "connection" is thresholded at **weight ≥ 5**. Printed output (v0.9): 20 valid superclasses, 11,691 valid types, 25,563,426 edges among 166,391 neurons; after ≥ 5: 6,237,402 edges among 165,752 neurons; 929,735 type-to-type edges among 11,687 types.
- **Total synaptic drive per neuron is about 1.9 times FlyWire's.** MaleCNS kept graph: 124,177,617 contacts / 166,700 neurons = 745 input contacts per neuron. Shiu's FlyWire graph: 54,492,922 / 138,639 = 393. `[data]` `[derived]` The same 0.275 mV therefore delivers nearly twice the charge per neuron on MaleCNS. This is the strongest reason not to treat `weight_mv` as dataset-independent, and it makes the Strandbeest recalibration **upwards** (0.30–0.32 mV, doc 5.3) surprising; the other project's "divide by a synapse-density factor" is the direction the data suggests. Worth understanding before adopting either preset in `Model`.

### Details

MaleCNS v1.0 graph, computed from the flat files `[data]`:

- `connectome-weights-…feather`: columns `body_pre`, `body_post`, `weight` (int64, **unsigned contact count**, 1 to 2,591); 151,856,684 rows, 311,833,243 contacts, covering every segment including fragments and glia. Sign is not in this file.
- Keeping rows where both ends have a non-null `superclass`: **166,700 neurons, 25,582,938 connections, 124,177,617 contacts** (matches the doc's 3.1 figures exactly). 101 self-connections (474 contacts).
- 112,633,588 rows leave a kept neuron for a non-kept segment; they are dropped by this filter.
- Connection-weight distribution among kept neurons: weight 1: 10,299,701 (40%); 2: 4,762,806; 3: 2,621,228; 4: 1,657,085; ≥ 5: 6,242,118 (24% of connections, 72% of contacts: 89,860,280).
  - ≥ 2: 15,283,237 connections, 113,877,916 contacts. ≥ 3: 10,520,431 connections, 104,352,304 contacts.
- 94 of the 166,700 have a `…_tbc` superclass (`vnc_tbc` 38, `vnc_sensory_tbc` 36, `cb_sensory_tbc` 14, and three pairs).
- `status` of the 166,700: Traced 164,606; null 2,002; Anchor 60; Orphan 32. Glia (11,864) never have a superclass.

Neurotransmitter table `body-neurotransmitters-male-cns-v1.0.feather` `[data]`: columns `body`, `cell_type`, `total_nt_predictions`, `predicted_nt_confidence`, `predicted_nt`, `ground_truth`, `celltype_total_nt_predictions`, `celltype_predicted_nt`, `celltype_predicted_nt_confidence`, `consensus_nt`. Vocabulary: `acetylcholine`, `glutamate`, `gaba`, `histamine`, `dopamine`, `serotonin`, `octopamine`, `unclear`.

- **Use `consensus_nt`, not `predicted_nt`.** They differ for 20,126 of the kept neurons. Example: Kenyon cells are `predicted_nt = dopamine` (4,058) but `consensus_nt = acetylcholine`; photoreceptors are `predicted_nt = unclear` for 4,044 but `consensus_nt = histamine`.
- `consensus_nt` among the 166,700: [[acetylcholine]] 103,720; [[glutamate]] 29,302; [[GABA|gaba]] 22,069; **[[histamine]] 7,891**; **unclear 2,999**; absent from table 178; [[dopamine]] 392; [[octopamine]] 101; [[serotonin]] 48.
- **Neurons with no usable prediction: 3,177**, and unlike FlyWire they have outputs. By superclass: cb_intrinsic 799, vnc_sensory 579, visual_projection 482 (477 of them type [[TmY14]]), vnc_motor 390, vnc_intrinsic 193, cb_sensory 188, cb_motor 80. So the "unpredicted → excitatory" policy is a real choice on MaleCNS and touches a whole visual cell type.
- **[[histamine|Histamine]] must be given a sign explicitly.** Under the rule recovered from Shiu's file (only [[GABA]] and [[glutamate]] are negative) 7,891 histaminergic neurons, mainly photoreceptors, become excitatory. [[histamine|Histamine]] is inhibitory in the fly.
- Motor neurons (815): 469 `unclear`, 1 absent, about 303 `glutamate`, about 37 `acetylcholine`. Their sign barely matters inside the network (they have few central outputs), but glutamatergic motor neurons would be treated as inhibitory wherever they do synapse centrally.
- [[lLN1_bc]] (30 cells, the doc's 5.3 sign-sensitive type): `consensus_nt = acetylcholine`, so excitatory under the default rule. [[GLNO]]: 4 cells, `unclear`. The prototype's `strandbeest()` override of both to −1 (`core.py:108-111`) is a deviation from the published consensus and should be labelled as such.

### Design ideas

- The authors publish their filter as a runnable notebook next to the data. A `build_graph(policy=…)` in our data layer should name its policies after the sources: `superclass` (166,700 / 25.58M), `superclass_no_tbc`, `traced` (165,122), each with an optional `min_weight` of 1, 3 or 5, and report neurons / connections / contacts so a user can check against the numbers above.

---

## MaleCNS v1.0 annotation table (project cache, relevant to `2025malecns`)

Source: `~/.drosophila/body-annotations-male-cns-v1.0-minconf-0.5.feather`, 211,577 rows, 36 columns. Everything here is `[data]`.

Columns: `bodyId`, `type`, `instance` (type plus `_L` / `_R`, e.g. `DNp01(GF)_R`), `superclass`, `class`, `subclass`, `supertype`, `group`, `somaSide` (L 75,215 / R 75,119 / M 392), `rootSide` (R 9,723 / L 7,802 / unknown 414; nerve-entry side of sensory neurons), `somaNeuromere` (T1, T2, T3, A1–A10, CG, LB, MX, MD, TC, DC, GNG), `entryNerve`, `exitNerve`, `flywireType`, `hemibrainType`, `mancType`, `mancBodyid`, `mancGroup`, `mancSerial`, `mcnsSerial`, `serialMotif`, `itoleeHl`, `trumanHl`, `birthtime`, `synonyms`, `dimorphism`, `matchingNotes`, `fruDsx`, `receptorType`, `assignedOlHex1`, `assignedOlHex2`, `somaLocation`, `tosomaLocation`, `status`, `statusLabel`, `vfbId`.

- `superclass` (27 values): ol_intrinsic 89,403; cb_intrinsic 32,164; vnc_intrinsic 13,161; visual_projection 9,201; vnc_sensory 6,370; ol_sensory 6,098; cb_sensory 4,868; ascending_neuron 1,846; descending_neuron 1,314; vnc_motor 708; visual_centrifugal 563; sensory_ascending 537; cb_motor 107; vnc_efferent 94; cb_endocrine 72; ENS 50; vnc_endocrine 22; sensory_descending 12; efferent_ascending 8; efferent_descending 4; cb_efferent 4; plus six `…_tbc`.
- `class` (21 values, set for 26,513 neurons, mostly sensory): visual, Kenyon_Cell, CX, olfactory, mechanosensory_tactile, mechanosensory, unknown_sensory, mechanosensory_proprioceptive, gustatory, ALPN, ALLN, DAN, ol_bilateral, MBON, hygrosensory, chemosensory, SEZPN, thermosensory, ALIN, ALON, mechanosensory_tbc.
- `subclass` (49 values) is overloaded: sensory organ (`chordotonal organ`, `campaniform sensilla`, `hair plate`, `haltere`, `mechanosensory bristle`, `leg bristle`, `wing bristle`, `labellar bristle`, `taste peg`, `pharyngeal sensillum`, `wind_gravity`, `auditory`, `grooming`), body part (`leg`, `wing`, `notum`, `abdomen`, `neck`), motor / descending target codes (`fl`, `ml`, `hl` = fore, mid, hind leg; `wm` wing; `hm` haltere; `nm` neck; `ad` abdomen; `pm` proboscis; `am` antenna; `rm`; `xm`; for descending neurons also `xl`, `xn`, `ut`, `lt`, `it`, `nt`, `ht`, `wt`), and VNC interneuron codes (`BI`, `IR`, `BR`, `CR`, `II`, `BA`, `CA`, `CI`, `IA`, `XA`).
- Side: use `somaSide` and fall back to `rootSide`. Only 136 of the 166,700 have neither.
- 164,506 neurons are typed (11,751 types); 2,194 kept neurons have no `type`.

How each prototype population is selected, with counts (L / R):

| Prototype population (`core.py`) | MaleCNS v1.0 selector | Count | FlyWire selector (annotations v3.2) | Count |
|---|---|---|---|---|
| T4a / T4b / T4c / T4d | `type` | 1,684 / 1,690 / 1,778 / 1,709 (e.g. T4a 835 / 849) | `cell_type` | 1,462 / 1,500 / 1,706 / 1,573 |
| T5a / T5b / T5c / T5d | `type` | 1,664 / 1,715 / 1,720 / 1,620 | `cell_type` | 1,484 / 1,513 / 1,541 / 1,467 |
| [[LLPC1]] | `type == 'LLPC1'` | **285** (143 / 142) | same | 219 (106 / 113) |
| [[LPLC2]] | `type == 'LPLC2'` | 185 (94 / 91) | same | 210 (108 / 102) |
| [[LC4]] | `type == 'LC4'` | 126 (**71 / 55**) | same | 104 (54 / 50) |
| LC9 | `type == 'LC9'` | 219 (104 / 115) | same | 179 (87 / 92) |
| LC10c | `type in ('LC10c-1','LC10c-2')` | 130 + 125 | same two names | 102 + 101 |
| [[LC10d]] | `type == 'LC10d'` | 214 (108 / 106) | same | 188 (93 / 95) |
| JO-CE | no such type. `class == 'mechanosensory' and subclass == 'wind_gravity'`, or `type` matching `^JO-(C\|E)` | 475 by subclass; 335 by type (JO-C* 68, JO-E* 267) | `cell_sub_class == 'wind_gravity'` or same regex | 484; 433 (JO-C* 96, JO-E* 337) |
| leg chordotonal | `class == 'mechanosensory_proprioceptive' and subclass == 'chordotonal organ' and entryNerve in ('ProLN','MesoLN','MetaLN')` | 392 (ProLN 36, MesoLN 163, MetaLN 193) | not in dataset (no VNC) | 0 |
| sugar GRN | `subclass == 'labellar bristle' and type in ('LB3c','LB3b')` | 23 + 11 = **34** | `cell_sub_class in ('sugar','sugar/low_salt')` | 32 + 25 |
| water GRN | `type == 'LB3a'` | **17** | `cell_sub_class == 'water'` | 30 |
| high-salt GRN | `type == 'LB3d'` | **26** | `cell_sub_class == 'high_salt/heavy_metal'` | 29 |
| bitter GRN | `type in ('LB1a','LB1b','LB1c','LB1d')` | 11 + 6 + 16 + 5 = **38** | `cell_sub_class == 'bitter'` | 42 |
| [[DNa02]] | `type == 'DNa02'` (subclass `xl`) | 2 | same | 2 |
| [[DNp09]] | `type == 'DNp09'` (subclass `xl`) | 2 | same | 2 |
| MDN | `type == 'MDN'` (synonym "Carreira-Rosario 2018: DNp50"; subclass `xn`) | 4 (2 / 2) | same | 4 |
| Giant Fiber | `type == 'DNp01'` (instance `DNp01(GF)_L/R`; subclass `lt`) | 2 | `cell_type == 'DNp01'` (`hemibrain_type == 'Giant Fiber'`) | 2 |
| [[MN9]] | `type == 'MN9'` (superclass `cb_motor`, subclass `pm`, exit nerve PhN, `flywireType == 'CB0701'`) | 2 | **`cell_type == 'CB0701'`**; the name [[MN9]] does not occur | 2 |
| leg motor pools | `superclass == 'vnc_motor' and subclass in ('fl','ml','hl')` | 135 + 116 + 130 = 381 | not in dataset | 0 |
| motor neurons | `superclass in ('vnc_motor','cb_motor')` | 708 + 107 = 815 (409 / 406) | `super_class == 'motor'` | 110 |

Checks on the prototype's stated counts: 815, the four taste counts (34 / 17 / 26 / 38), and the pairs are all confirmed. **`LLPC1 = 72` (`core.py:58`) is wrong**; it is 285. The taste counts confirm that the Strandbeest project took sugar = [[LB3b]] + [[LB3c]].

More detail per population:

- **Taste modality is not annotated in MaleCNS at all.** `subclass` gives the organ (`labellar bristle` 163, `taste peg` 60, `pharyngeal sensillum` 48 + 39, `leg bristle` 768, `wing bristle` 385) and `type` gives [[LB1a]]–e, LB2a–d, [[LB3a]]–d, LB4a–b. The modality mapping exists only in FlyWire's `cell_sub_class` (see `flywire_annotations`): sugar = [[LB3c]], sugar/low_salt = [[LB3b]], water = [[LB3a]], high_salt/heavy_metal = [[LB3d]], bitter = [[LB1a]]–d, [[glutamate]] = [[LB1e]], putative_aversive = LB2a–c, putative_attractive = LB4a–b. LB2d (4 cells) and [[LB3]] (1) exist only in MaleCNS.
- **Johnston's organ on the right side is poorly typed in MaleCNS**: 92 of the 96 `JO-unclear` cells with `subclass = wind_gravity` are on the right. Per type, e.g. JO-EV1 31 L / 19 R, JO-ED1 13 / 5, JO-CL 13 / 6, JO-CA2 3 / 0. A tilt encoder that splits roll between the two antennae (`core.py:308-315`) drives unequal populations unless it normalises per side or includes the unclear cells. 34 wind_gravity cells are also missing from the transmitter table.
- **Leg chordotonal cells are not one functional population.** The femoral chordotonal organ has position-coding (claw), movement-coding (hook) and vibration-coding (club) afferents. MaleCNS marks this only through `synonyms`, and only for 33 cells: `FeCO claw` ([[SNpp50]] ×12, SNpp51 ×1), `FeCO club` (SNpp40 ×5, SNpp60 ×5, SNpp47 ×3, SNpp56 ×1, SNpp57 ×1), `FeCO hook` ([[SNpp41]] ×3, [[SNpp39]] ×2). The types themselves are larger ([[SNpp50]] 49, [[SNpp39]] 37, SNpp47 37, SNpp60 36, SNpp51 29, SNpp40 25, [[SNpp41]] 18). For a "leg speed" signal the hook types ([[SNpp39]], [[SNpp41]]) are the faithful choice; the prototype's "femoral chordotonal organ afferents" (`core.py:64`) mixes all three. Front-leg coverage is thin: ProLN 36 against MesoLN 163 and MetaLN 193. A further 33 chordotonal cells enter through `ProCN` (types SNpp17, SNpp18, SNpp22) and are not leg afferents.
- **Leg motor neurons are typed by muscle**, which supports flexor / extensor readouts instead of one pool. Front leg (`fl`): Acc. ti flexor MN 19, Tr flexor MN 15, Ti flexor MN 10, Fe reductor MN 10, Ta depressor MN 9, Tergopleural/Pleural promotor MN 8, Tergotr. MN 8, ltm MN 8, Acc. tr flexor MN 6, Sternal posterior rotator MN 6, Ta levator MN 5, Ti extensor MN 4, Tr extensor MN 4, Sternotrochanter MN 4, Sternal anterior rotator MN 4, Pleural remotor/abductor MN 4, ltm2-femur MN 4, ltm1-tibia MN 3, Sternal adductor MN 2. Exit nerves and neuromeres are given (`exitNerve` ProLN / ProAN / VProN / DProN, `somaNeuromere` T1, and so on for T2, T3).
- Other motor groups for a `body_map`: abdomen `ad` 214, wing `wm` 67 (DLMn, DVMn, b1–b3, i1–i2, iii1, iii3, hg1–hg4, tp1, tp2, tpn, ps1, ps2, [[TTMn]]), haltere `hm` 16, neck `nm` 24 + 20, proboscis `pm` 67 (MN1 … [[MN13]] named), antenna `am` 13, `rm` 7, `xm` 6.
- **Photoreceptors are incomplete in MaleCNS**: `class == 'visual'` has 6,091 cells, R1-R6 only 3,377 (FlyWire has 8,452 R1-6). Types: R1-R6, [[R7y]] / [[R7p]] / [[R7d]], [[R8y]] / [[R8p]] / [[R8d]] and `_unclear` variants.
- Populations available for channels the prototype lacks: `olfactory` 2,639 (54 `ORN_<glomerulus>` types, e.g. [[ORN_DA1]] 204); `hygrosensory` 66 ([[HRN_VP4]], VP1d, VP5, VP1l); `thermosensory` 25 (TRN_VP1m, VP2, VP3a, VP3b); `mechanosensory_tactile` 2,558 (`mechanosensory bristle` 2,130; SNta* types); JO `auditory` 114 and `grooming` 65 (JO-FV, JO-FD1); haltere afferents 148 + 53; campaniform sensilla 426; hair plates 113; wing bristle taste ([[WG1]]–[[WG4]], 385) and leg taste (LgLG*, 688) with `receptorType` putative_ppk23 269 / putative_ppk25 257 / putative_IR52b 226 (pheromone receptors).

---

## flywire_annotations

What it is: the systematic neuron annotation table for FlyWire FAFB v783 (Schlegel et al.), now at v3.2.0, cross-checked against MaleCNS and retyped for taste and Johnston's organ. One 31 MB TSV, 139,248 neurons, 31 columns. No code beyond a counting notebook. Authoritative; the README warns that Codex "presents a mix of annotations from different sources which likely diverge" (`README.md:22`).

### Missed

- **`known_nt` and `known_nt_source` columns**: literature-based transmitter per neuron, including classes the classifier cannot predict. Values include `histamine` (9,795 neurons), `gaba, nitric oxide`, `acetylcholine; sNPF`, `gaba-negative`. `[data]` `supplemental_files/Supplemental_file1_neuron_annotations.tsv` A sign policy should prefer `known_nt` over `top_nt`; the prototype's `sign_overrides` (`core.py:89-91`) is keyed by cell type only and has no notion of a ground-truth source.
- **Taste modality per neuron** (new in v3.2.0, `README.md:168-172`): `cell_sub_class` of labellar bristle GRNs is one of `bitter`, `glutamate`, `water`, `sugar`, `sugar/low_salt`, `high_salt/heavy_metal`, `putative_aversive`, `putative_attractive`. The prototype's `Taste` has four fields and no place for [[glutamate]] (amino-acid, [[LB1e]], 23 cells) or the low-salt overlap ([[LB3b]], 25 cells, which respond to both sugar and low salt).
- **Sensory modalities with ready selectors** `[data]`: `cell_class` olfactory 2,282 (54 ORN types; `cell_sub_class == 'pheromone'` 429), hygrosensory 74 (`dry` 29, `moist` 16, `evaporative_cooling` 16, `cooling` 13), thermosensory 29 (`humid` 13, `cold` 9, `heating` 7), mechanosensory 2,667 (`eye bristle` 1,112, `wind_gravity` 484, `auditory` 390, `head bristle` 305, `grooming` 192, `taste peg` 75), gustatory 410, visual 11,391 (R1-6 8,452, R7 1,342, R8 1,324, ocellar 273, `DRA` polarised-light columns 157).
- **Head motor neurons by function** `[data]`: `super_class == 'motor'` 110, with `cell_sub_class` ingestion_motor_neuron 28, neck_motor_neuron 26, proboscis_motor_neuron 24, antennal_motor_neuron 10, crop_motor_neuron 8, eye_motor_neuron 4, haustellum_motor_neuron 4, salivary_motor_neuron 2. Neck and antennal motor output are candidate actions with no channel.
- `dimorphism` (isomorphic 138,072; sexually dimorphic 652; female-specific 270) and `fru_dsx` flag neurons that will not transfer between the male and female datasets.

### Misunderstandings

- **Left and right are opposite between Shiu / Eon labels and this table.** Every left/right-labelled ID in the Shiu and Eon notebooks has the other `side` here `[data]`: "MN9_left" `720575940660219265` → `right`; "P9_left" `720575940627652358` → `right`; "DNa02_right" `720575940629327659` → `left`; "DNa01_right" → `left`; Shiu's "right hemisphere" sugar, water, bitter and Ir94e GRNs → all `left`. (FAFB was imaged mirror-flipped; this table records the corrected side, the older labels the apparent one. `[claim]`) `side` is defined as soma side for intrinsic neurons and nerve-entry side for sensory and ascending neurons (`supplemental_files/README.md:16`). Any published "left minus right" result on FlyWire must be checked for which convention it used before it is compared with MaleCNS or used to set the sign of `Walk.turn`.
- **[[MN9]] is not called [[MN9]] in FlyWire.** It is `cell_type = CB0701`, `cell_sub_class = ingestion_motor_neuron`, nerve PhN. The prototype's "type = [[MN9]]" (`core.py:74`) only resolves on MaleCNS.
- **`LC10c` does not exist as a type** in either dataset: it is `LC10c-1` and `LC10c-2` (`core.py:62`). The MaleCNS `flywireType` column still says `LC10c` for both, so that column lags behind this table.
- **The FlyWire superclass vocabulary differs from MaleCNS's**: `optic` 77,541, `central` 32,383, `sensory` 16,907, `visual_projection` 8,038, `ascending` 1,750, `descending` 1,303, `sensory_ascending` 612, `visual_centrifugal` 524, `motor` 110, `endocrine` 80. A single selector string cannot serve both datasets.

### Details

Columns `[data]` (explained in `supplemental_files/README.md:6-24`): `supervoxel_id`, `root_id` (v783), `pos_x/y/z`, `soma_x/y/z`, `nucleus_id`, `flow` (intrinsic 118,497 / afferent 19,262 / efferent 1,489), `super_class`, `cell_class` (50 values), `cell_sub_class` (105 values), `supertype` (the MaleCNS supertype, set for 33,845), `cell_type` (137,720 typed, 8,846 types), `hemibrain_type`, `ito_lee_hemilineage`, `hartenstein_hemilineage`, `top_nt`, `top_nt_conf`, `known_nt`, `known_nt_source`, `side` (left 69,956 / right 69,088 / center 174 / na 30), `nerve` (CV 3,687; AN 3,458; MxLbN 1,890; OCN 273; PhN 131; aPhN 85; NCC 79; ON 42), `vfb_id`, `fbbt_id`, `status`, `dimorphism`, `matching_notes`, `fru_dsx`, `synonyms`.

- `top_nt`: [[acetylcholine]] 86,193; [[glutamate]] 24,875; [[GABA|gaba]] 19,171; [[dopamine]] 5,909; [[serotonin]] 2,282; [[octopamine]] 216; none 602. It is "calculated by averaging confidences over the transmitter predictions for all presynapses … and choosing the most confident" (`supplemental_files/README.md:14`). `top_nt_conf` median 0.69, 5th percentile 0.40.
- Naming differences for the same cells:

  | Cell | MaleCNS `type` | FlyWire `cell_type` |
  |---|---|---|
  | proboscis motor neuron 9 | [[MN9]] | CB0701 |
  | other proboscis MNs | MN1 … [[MN13]], MNx01–05, CEM | CB07xx / CB08xx / CB09xx ([[MN10]], MNx01, MNx03, CEM keep their names) |
  | photoreceptors | R1-R6; [[R7y]] / [[R7p]] / [[R7d]]; [[R8y]] / [[R8p]] / [[R8d]] | R1-6; R7; R8 (`cell_sub_class = DRA` for dorsal rim) |
  | oDN1 | [[DNg97]] (synonym "Sapkal 2024: oDN1") | [[DNg97]] (no synonym) |
  | aDN1, aDN2 | DNg62, DNge078 (synonym "Hampel 2015") | DNg62, DNge078 |
  | Giant Fiber | [[DNp01]], instance `DNp01(GF)_R` | [[DNp01]], `hemibrain_type = Giant Fiber` |
  | JO subtypes, T4/T5, LC, LPLC, LLPC, DNa/DNp, MDN, LB GRNs | same names | same names |
  | superclass of a motor neuron | `vnc_motor` / `cb_motor` | `motor` |
  | superclass of a descending neuron | `descending_neuron` | `descending` |
  | columns | `type`, `superclass`, `class`, `subclass`, `somaSide` / `rootSide`, `entryNerve` / `exitNerve`, `itoleeHl` / `trumanHl` | `cell_type`, `super_class`, `cell_class`, `cell_sub_class`, `side`, `nerve`, `ito_lee_hemilineage` / `hartenstein_hemilineage` |
  | side values | `L`, `R`, `M` | `left`, `right`, `center` |

- Shiu's neuron list (138,639) omits 623 neurons of this table, 536 of them photoreceptors, and contains 14 IDs that are not in this table. `[data]`

### Design ideas

- A versioned annotation release with a changelog that states which names were retired (`README.md:164-181`). Our catalog should pin the annotation version per dataset and store selectors per dataset, because type names move between releases (JO retyped in 3.1.0, GRNs in 3.2.0).
- A population in the catalog should carry several keys: MaleCNS selector, FlyWire selector, synonyms, and the literature function. `core.Population.select` being one free-text string (`core.py:45`) cannot express this.

---

## ol_annotations

What it is: a cell-type matching table between the male optic lobe (Nern et al.) and FlyWire optic-lobe typings (Matsliah et al., Schlegel et al.). One TSV (728 rows) and an R snippet that pulls it from a spreadsheet. No model. Version 1.0, tied to optic-lobe:v1.0 and flywire_annotations v2.0, so older than the two tables above.

### Details

- Columns `[data]` `data/olmatching.tsv`: `group` (VPN 351, OL_intrinsic 148, VCN 108, OL_connecting 95, other 26), `OL_type`, `Matsliah_type`, `Schlegel_type`, `hemibrain_type`, `OL` (count in the male right optic lobe), `Matsliah`, `Schlegel_L`, `Schlegel_R` (FlyWire counts), `matched as`, `URL`, `OL_transmitter_pred`, `FW_transmitter_pred`, `Notes`.
- `matched as`: 633 one-to-one, 34 two-to-one, 19 three-to-one, 15 unmatched, plus a few many-to-many. So about 13% of optic-lobe types do not map one-to-one between the datasets.
- Rows for the prototype's types `[data]`: T4a–d and T5a–d, [[LLPC1]], [[LPLC2]], [[LC4]], LC9, [[LC10a]], LC10b, [[LC10d]], LPC1 are one-to-one with identical names. LC10c-1 and LC10c-2 are "2-to-1" onto Schlegel `LC10c` (the old FlyWire name). Per-eye counts in the male right optic lobe: T4a 849, T4b 846, T4c 883, T4d 860, T5a 838, T5b 852, T5c 858, T5d 808, [[LLPC1]] 142, [[LPLC2]] 91, [[LC4]] 55, LC9 115, [[LC10d]] 106, LPC1 109, [[Mi1]] 887.
- Transmitter predictions per type for both datasets side by side; the male column has 168 types `unclear` against 9 in FlyWire, e.g. LC10c-2 is `unclear` in the male and `acetylcholine` in FlyWire. This is a ready source for filling MaleCNS `unclear` types from the FlyWire prediction of the matched type.

### Design ideas

- Nothing else for us. It is a lookup table; use it as a fallback for sign and for name translation in the optic lobe only.

---

## fly_connectome_data_tutorial

What it is: teaching material (Dorkenwald, Bates) for a connectomics winter school: seven Python notebooks and R equivalents over BANC, FAFB, MaleCNS v0.9, MANC and hemibrain, all re-exported into one harmonised metadata schema. Includes a Shiu-model notebook and a linear-influence notebook. Code MIT, data CC-BY (`README.md:470-471`). The data live in a cloud bucket, not in the repository.

### Missed

- **A function-oriented annotation schema** `[data]` `data/meta_data_entries.csv` (the permitted values of each column in the harmonised tables). Beyond `flow`, `super_class`, `cell_class`, `cell_sub_class`, `cell_type`, `region`, `side`, `nerve`, `hemilineage` it has:
  - `cell_function` (e.g. `leg_motor`, `wing_power`, `wing_steering`, `haltere_steering`, `neck_motor`, `proboscis_motor`, `pharynx_motor`, `antenna_motor`, `retina_motor`, `jump_escape`, `proprioception`, `tactile`, `gustatory`, `olfactory`, `thermosensory`, `hygrosensory`, `visual_chromatic`, `visual_achromatic`, `visual_polarized_light`, `visual_ocellar`, `putative_nociception`),
  - `cell_function_detailed` (e.g. `flex_femur_tibia_joint`, `extend_tibia_tarsus_joint`, `move_coxa_anterior`, `neck_yaw`, `neck_pitch`, `neck_roll`, `joint_angle`, `mechanical_strain`, `bitter`, `low_salt`, `cooling`, `heating`, `dry`, `humid`, `auditory_low_frequency`, `auditory_high_frequency`, `aversive_volatile`, `carbon_dioxide_volatile`),
  - `peripheral_target_type` (muscle or sensillum, e.g. `accessory_tibia_flexor_muscle`, `chordotonal_organ`, `campaniform_sensillum`, `hair_plate`, `photoreceptor`),
  - `body_part_sensory` / `body_part_effector` (`front_leg`, `middle_leg`, `hind_leg`, `wing`, `haltere`, `antenna`, `proboscis`, `neck`, `eye`, …),
  - `neurotransmitter_verified` separate from `neurotransmitter_predicted`, and `neuropeptide_verified`.
  This is the vocabulary a robot-facing port catalog wants ("the neurons that flex the femur–tibia joint of the front leg"). `cell_sub_class` here already separates `front_leg_hook_chordotonal_organ_neuron`, `…_claw_…`, `…_club_…`. The harmonised MaleCNS table is described in `data/dataset_documentation/malecns_data.md:34-58` (`malecns_09_meta.feather`, 165,114 rows × 22 columns, v0.9).
- **An odour-response source for a smell channel**: notebook 07 stimulates ORNs "based on DoOR data" (`door_database_orn_responses_normalised.csv`) and validates predicted lateral-horn responses against Frechter et al. 2019 recordings by ROC analysis (`python/fly_connectome_07_weighted_linear_model.ipynb`, markdown cell 16). `[code]` (read the markdown and parameter cells, not every code cell) This is the "which receptor responds to which odour" table the doc's section 6.2 said was unchecked, and a second validation target that is independent of taste.
- **A non-spiking alternative**: the same notebook computes influence as V = x + g·xJ + g²·xJ² + … over a signed, input-normalised adjacency matrix, with a parameter sweep over gain g ∈ {0.5 … 1.5}, hops ∈ {2 … 6} and E:I weight ratio ∈ {1:5, 1:10, 1:15, 1:20} (cells 8, 21). `[code]` A cheap sanity model for checking that a sensory port reaches a motor port before spending simulation time.

### Misunderstandings

- **A different sign policy from Shiu's**: "[[acetylcholine]] = excitatory, others = inhibitory", with inhibitory weights scaled 10× ("Weight E:I ratio as 1:10") (`python/fly_connectome_07_weighted_linear_model.ipynb` cell 16; JSON lines 5887-5888, 6470). `[code]` So among the dataset authors' own teaching material there are two policies for the monoamines and for unknown transmitters: excitatory (Shiu) and inhibitory (here). The doc's 4.3 presents the Shiu policy as the only one.
- The tutorial's MaleCNS edge list has a `norm` column (count divided by the target's `total_input`) next to `count` (`data/dataset_documentation/malecns_data.md:80-88`). Input-normalised weights are the analysis community's default; Shiu uses raw counts. Normalising by total input is also the obvious answer to the 1.9× contact-density gap between the datasets.

### Details

- `python/fly_connectome_06_LIF_model.ipynb` is the Eon-modified Shiu notebook with outputs preserved; the measured rates are tabulated in the Eon section above. It clones the Shiu repository and runs unmodified `model.py` on v783 (cells 1-2). Elapsed times on Colab: 1,101 s (23 neurons stimulated), 2,141 s (65), 586 s (2), 3,560 s (106) for 30 trials × 1 s each. `[data]`
- Region subsets are defined as filters, e.g. `front_leg`: neuropil matches `^LegNp\(T1\)|T1|^ProNM-T1|^LNp_T1`, `side == "right"`, ≥ 100 synapses; `optic_lobe_hex_08`: `optic_lobe_hex_1 == "8" & optic_lobe_hex_2 == "8"` plus downstream partners with count > 5 (`data/dataset_documentation/malecns_data.md:163-172`). `[claim]` (documentation; the function `subset_by_region()` is in an R package outside this repository)
- BANC is described as about 114,000 neurons, female, brain plus nerve cord, "Missing the first optic relay, the lamina, and the retina" (`README.md`, BANC section). `[claim]` The doc's 3 lists BANC as 158,000.

### Design ideas

- One schema for five datasets, with dataset-specific ID columns (`malecns_09_id`, `fafb_cell_type`, `manc_cell_type`, `hemibrain_cell_type`). Copy the idea for the neuron table of our data layer: harmonised columns for selection, original columns kept for provenance.
- Keep `verified` and `predicted` transmitter in separate columns and let the sign policy state which it trusts.

---

## male-drosophila-visual-system-connectome-code

What it is: the analysis and figure code for Nern et al. (male optic lobe, one eye, `optic-lobe:v1.x` in neuPrint). Snakemake + notebooks + a `utils` package; most code queries neuPrint live. GPL-3.0. No simulation and no stimulus model; relevant only for how visual columns are represented.

### Details: columns and hexagonal eye coordinates

- **A column is an integer pair `(hex1_id, hex2_id)`**, defined on the medulla and reused in the lobula and lobula plate ("all (hex1, hex2) in the ME, which is used as a reference in all neuropils", `src/utils/hex_hex.py:22-24`). `[code]` Ranges are 1–36 and 1–39. `[data]` `results/eyemap/ME_pindata.csv`
- **The two axes are oblique hexagonal axes.** The repository's own plotting transform is `x = −(hex1 − hex2)`, `y = hex1 + hex2` (`src/utils/column_plotting_functions.py:217-218`, repeated throughout the file). `[code]` Neighbouring columns differ by 1 in one or both indices; in the plotted grid horizontal neighbours are 2 apart in x and diagonal neighbours 1 in x and 1 in y.
- **Number of columns** `[data]`: 892 in the medulla, 875 in the lobula, 817 in the lobula plate (right eye, this repo's `results/eyemap/*_pindata.csv`); MaleCNS v1.0 has 892 right and 879 left (`2025malecns/supplemental_data/optic-column-type-assignments-v1.0.xlsx`, sheets "Right OL" and "Left OL"). The doc's "one project samples 721 per eye" is the FlyVis hexagonal array size, not the animal's column count.
- **Column geometry in the neuropil** is stored as "pins": for each column a polyline through depth, columns `hex1_id, hex2_id, bin_depth, x, y, z, roi` (`results/eyemap/ME_pindata.csv`: 107,932 rows = 892 columns × 121 depth bins; LO 76 bins; LOP 51 bins). Coordinates are EM voxels (8 nm). `[data]`
- **Which cell belongs to which column**:
  - Twelve to fifteen columnar types are assigned one cell per column: L1, L2, L3, L5, [[Mi1]], Mi4, Mi9, C2, C3, Tm1, Tm2, Tm4, Tm9, Tm20, T1 (`src/utils/hex_hex.py:36-37`). `[code]`
  - **MaleCNS v1.0 ships this directly** as annotation columns `assignedOlHex1` (1–36) and `assignedOlHex2` (1–39): 23,720 neurons; left eye 12 types (L1, L2, L5, C3, Tm1, T1, [[Mi1]], Mi9, Tm2, Mi4, Tm9, Tm20), right eye those plus L3, C2, Tm4; 825 of 879 left columns have all 12 cells. `[data]` v1.0 annotations
  - **T4, T5, photoreceptors, [[LPLC2]], [[LC4]] and all other types have no assigned column** (0 of 1,684 T4a have `assignedOlHex1`). `[data]`
  - T4 are placed by matching to [[Mi1]]: for each T4 subtype, an optimal one-to-one assignment (`scipy.optimize.linear_sum_assignment`, maximising the fraction of each [[Mi1]]'s T4-directed synapses that go to that T4), accepted only if all four subtypes are matched and the largest [[Mi1]]–T4 centroid distance is under 1,000 voxels (8 µm) (`src/utils/align_mi1_t4.py:227-230,272-278`). `[code]` So one T4a, T4b, T4c, T4d per column is an approximation the authors make themselves.
  - For any other neuron, `OLNeuron.get_hex_id(roi_str, method)` offers `assigned`, `synapse_count` (the column ROI holding most of the neuron's synapses) or `centroid` (`src/utils/ol_neuron.py:233-276`). `[code]` Needs neuPrint column ROIs (named like `ME_R_col_10_06`), which are not in the flat-file download.
  - Per column the spreadsheet in `2025malecns` also gives the L1, R7 and R8 body IDs and the column's colour type (right eye: yellow1 333, pale 212, yellow2 204, edge 79, DRA 42, unclear 22). 201 of 892 right columns have no R7 (`-99`). `[data]`
- **There is no mapping from `(hex1, hex2)` to a viewing direction in this repository.** The only angular code is generic sphere-to-Mollweide / Mercator projection helpers (`src/utils/geometry.py:35-76`) used by tutorial notebooks. `[code]` (searched `src/utils`, `src/eyemap`, `src/queries`, `docs` for azimuth, elevation, optical axis, ommatidia) The optical axis of each column, which a camera encoder needs to map pixels to columns, has to come from elsewhere (the paper's eye map from micro-CT, or a model such as an equal-solid-angle hexagonal lattice fitted to the 36 × 39 index range).

### Misunderstandings

- The doc's 6.3 says "Column positions can be recovered from the annotations: one project inferred receptor positions from the column-annotated cells they connect to." For MaleCNS v1.0 the column indices are given outright for the columnar medulla types, but only as lattice indices, and not for photoreceptors or T4/T5. Recovering T4/T5 columns takes the [[Mi1]] matching above; recovering angles takes data that is not in any of these repositories.
- The prototype's `OpticFlow` drives a whole T4/T5 subtype per eye with one value (`core.py:289-293`), about 800–890 cells at once. T4/T5 are retinotopic with one cell of each subtype per column; a uniform drive is a full-field motion stimulus, which is the adequate stimulus for the wide-field cells downstream but discards everything local. If a per-column drive is ever wanted, the index to use is `(eye, hex1, hex2)`.

### Design ideas

- Represent an eye as a table `column_id → (hex1, hex2, side, viewing direction, {type: bodyId})` and let encoders write per-column values that are then gathered onto the cells of a type through that table. The medulla columnar types ([[Mi1]], Tm1, Tm2, Tm9, Mi4, Mi9, L1–L3) can use the shipped assignment; T4/T5 need a derived one.
- Avoid: this code base cannot run without a neuPrint token and live queries; the doc already recommends keeping such clients out of the default path.

---

## Across these repositories

Patterns that recur:

- **Selection is always "annotation query → ID list", but the query is dataset-specific.** Column names, side values, superclass vocabulary and several type names differ between MaleCNS and FlyWire ([[MN9]] vs CB0701, `vnc_motor` / `cb_motor` vs `motor`, `L` vs `left`). Of the prototype's selectors, `superclass = motor`, `type = MN9` (on FlyWire), `LC10c`, `JO-CE` and "femoral chordotonal organ afferents" resolve to nothing as written. A population needs one selector per dataset plus a pinned annotation version.
- **Functional meaning lives in secondary columns** (`synonyms`, `cell_sub_class`, `known_nt`, `receptorType`, the DN function CSV, the tutorial's `cell_function*`), not in `type`. Taste modality exists only on the FlyWire side; FeCO claw / hook / club only in MaleCNS `synonyms` for 33 cells; DN functions only in a supplemental CSV.
- **Contact counts are unsigned integers everywhere**; sign is always a separate, policy-dependent step. Three policies are in use among authoritative sources: Shiu's file ([[GABA]] and [[glutamate]] negative, everything else positive, no [[histamine]] class), the tutorial's linear model (only [[acetylcholine]] positive, inhibition weighted 10×), and the tables' own `known_nt` / `consensus_nt` / `ground_truth` columns that override predictions. None of them handles [[histamine]] correctly by default.
- **Thresholding by contact count is the analysts' norm (≥ 5) and absent from the simulation graph** (Shiu's file keeps single-contact connections, which are half of all connections but a small share of contacts). MaleCNS: ≥ 5 keeps 24% of connections and 72% of contacts.
- **Left/right asymmetries are in the data, not only in the model**: JO typing (92 untyped cells on the right in MaleCNS), [[LC4]] 71 / 55, front-leg afferents under-represented, [[DNa02]] responding 2.7:1 to symmetric input on FlyWire. A steering readout built on left minus right needs a per-dataset symmetry check and probably per-side normalisation.

Disagreements between them:

- **Refractory input**: Shiu's Brian2 code holds it (by Brian2's rules), Eon's PyTorch, GeNN and NEST GPU code drops it, and Eon's parity test does not distinguish them.
- **Silencing**: Shiu's README and Eon's GeNN code cut both directions; Shiu's code cuts outgoing only; Eon's NEST code mutes the neuron's spikes; Eon's PyTorch code does nothing.
- **Integration**: exact in Brian2, forward Euler in every reimplementation; `v > v_th` everywhere except NEST GPU (`>=`).
- **Left and right on FlyWire**: Shiu / Eon names and the annotation table's `side` are opposite.
- **What "sugar neurons" are**: Shiu's 21 IDs are 9 sugar, 5 high-salt, 4 putative-attractive, 2 sugar/low-salt cells by the current typing; Eon's list has 23 IDs; the Strandbeest MaleCNS set is [[LB3b]] + [[LB3c]] (34).
- **Forward walking**: Eon and the tutorial read oDN1 ([[DNg97]]) and treat P9 ([[DNp09]]) as an input; the MaleCNS authors label [[DNp09]] "defensive responses, forwards turning, halting" and label [[DNg97]] and [[DNg100]] "walking"; the prototype reads [[DNp09]].
- **JO-C/E**: `wind_gravity` in both annotation tables; "vibration/touch sensitive neurons that trigger grooming" in Eon's notebook, and Shiu's figures use them to drive the antennal grooming circuit. Both can be true; a tilt channel on these cells will also be a grooming trigger.
- **Synapse density**: 393 input contacts per neuron in Shiu's FlyWire graph against 745 in MaleCNS, with one shared weight constant fitted on the former.

Open items I could not settle offline:

- The two Brian2 semantics claims (synaptic `g += w` is applied during refractoriness; an undeclared `w = 0` in a reset is a no-op). A minimal Brian2 script settles both.
- Which convention the Strandbeest project's "left" follows on MaleCNS (MaleCNS has no known mirror flip, but it was not checked here).
- The viewing direction of each optic-lobe column.
