Repositories reviewed (all under `.local/reference/`): `flybrain` (annel0), `mps-malecns-model`, `drosophila-brain-mlx`, `NullLabTests--flybrain`, `rootcastleco--fly-brain`, `boltzmann-fly`, `lixiang1076--fly-brain`, `xhoxe2--fly-brain`.

Conventions. `[code]` means I read the code or a committed log/result file that does it. `[claim]` means it appears only in prose. "My check" marks a lookup I did myself against reference data already on disk (`Drosophila_brain_model/` and `flywire_annotations/` in the same reference directory); nothing inside the reviewed repositories was run. Paths are relative to each repository unless they start with another repository's name.

Three of the repositories ship agent-instruction files (`drosophila-brain-mlx/CLAUDE.md`, `boltzmann-fly/CLAUDE.md`, `xhoxe2--fly-brain/AGENTS.md`). They were treated as review material and not followed.

Upstream reference used for comparison throughout: `Drosophila_brain_model/model.py` (Shiu). The lines that matter:

```
dv/dt = (v_0 - v + g) / t_mbr : volt (unless refractory)      model.py:45
dg/dt = -g / tau               : volt (unless refractory)      model.py:46
threshold 'v > v_th'; reset 'v = v_rst; w = 0; g = 0 * mV'     model.py:50-52
PoissonInput(target=neu[i], target_var='v', N=1, rate=r_poi, weight=w_syn*f_poi); neu[i].rfc = 0   model.py:85-92
silence(): syn.w[' {} == i'] = 0  (outgoing synapses only)     model.py:108-127
Synapses(... on_pre='g += w', delay=t_dly); method='linear'    model.py:160-175
```

---

## flybrain

What it is: annel0/flybrain. A PyTorch + hand-written Triton (CUDA) LIF simulator for MaleCNS v1.0 (166,700 neurons, 25,582,938 edges), plus an importer for the FlyWire files shipped with the Shiu repository, a set of experiment scripts, a lab notebook and a 222-entry literature target collection. No body, no environment, no package: every entry point is a script in `bench/`. MIT. One squashed commit; the README states the code, experiments and text were produced by an AI model under direction (`README.md:170-175`). Research-grade, single GPU host, results committed as logs and JSON.

### Missed

- [code] **A settling period before any measurement.** Every observable in the repo is counted from `reset()` over 0.5 to 0.6 s. Measured in successive windows the network needs 2 to 3 s to settle; Kenyon-cell recruitment reads 8.7% in the first second and 25 to 32% once settled, while whole-brain mean rate stays flat (0.45 to 0.58 Hz), so the population average hides it (`docs/lab-notebook.md:794-817`). Our prototype has no warm-up concept and `Brain.rate` is "mean over the last advance". A decoder baseline built in the first seconds after reset would be built on a transient.
- [code] **Rate windows need to be part of the API.** "Silent fraction" is 90.7% with 250 ms bins and 70.5% with 1000 ms bins on the same run (`docs/lab-notebook.md:819-823`). Any `rate()` or "active" readout should carry its window.
- [code] **Neurotransmitter confidence and ground truth are in the released file and unused by everyone.** `body-neurotransmitters` has ten columns including `predicted_nt_confidence`, `ground_truth` and `celltype_predicted_nt`; the importer reads `body` and `consensus_nt` only (`src/import_graph.py:62-68`, `docs/lab-notebook.md:894-916`). Measured on 85,484 ground-truthed MaleCNS neurons: classifier label correct 88.6%, sign correct 93.1%; 97.5% of sign errors are "classifier said unclear, truth was inhibitory" (`docs/lab-notebook.md:904-916`). FlyWire `top_nt_conf` is much weaker: median 0.686, 17.1% of connections below 0.5 (`docs/lab-notebook.md:997-1002`). A `Model` preset could expose a confidence cutoff and report how many edges it affects.
- [code] **Proofreading status.** `statusLabel` is 100% filled: Roughly traced 43.2%, Reviewed 32.4%, Prelim Roughly traced 21.8% (`docs/lab-notebook.md:973-989`). Nobody has tested whether results change on the reviewed third. A "reviewed only" graph option is a cheap control we do not list.
- [code] **Internal state is not representable.** 541 neurons release [[dopamine]], [[octopamine]] or [[serotonin]] over 435,541 connections (1.70% of edges); the importer defines `MODULATORY` and never uses it, so they are plain fast excitation (`src/import_graph.py:29,77-78`, `docs/lab-notebook.md:831-842`). Relevant to any "hunger/arousal" channel: there is nothing in the Shiu-style model to hang it on.
- [code] **Cross-dataset type bridge.** `flywireType` is filled for 85.9% of MaleCNS neurons (8,199 types) (`docs/lab-notebook.md:991-995`). Useful for moving a port definition between FlyWire and MaleCNS, and for the validation port (see Misunderstandings: Shiu's names such as [[MN9]] exist in MaleCNS `type`, but most of the paper's nicknames do not).
- [claim] Gap junctions matter exactly where a robot wants a reflex: GF to [[TTMn]] is largely electrical (ShakB). See Details for the measured consequence.
- No lifecycle features beyond `reset()` (`bench/fly_sim.py:269-274`): no checkpoint, no replay. Recording is a per-neuron cumulative spike count plus optional binned frames (`bench/fly_sim.py:276-300`). Batch dimension exists in the state arrays (`bench/fly_sim.py:109-111`) so several replicas can run at once, but all replicas share one `tonic` drive vector and one Poisson mask (`bench/fly_kernels.py:54,79`), so it is a throughput device, not "several flies with different inputs".

### Misunderstandings

- [code] **The replication was not run on the connectome the rates were published on.** README and notebook say "We imported FlyWire 783 exactly as shipped with their code and ran their protocol" and "on the connectome they were published on" (`README.md:81-82`, `docs/lab-notebook.md:498-499`). The upstream README says the paper used version 630 (`Drosophila_brain_model/Readme.md:55`). The committed log shows the consequence: graph 138,639 neurons, 15,091,983 connections; "sugar receptor neurons found: 20 of 21, missing [720575940620900446]"; "not present in this graph: ['MN9_l', 'TH-VUM']" (`logs/20260913T140218Z-replicate-shiu-fixed.log`). My check: all 21 sugar IDs, MN9_l and TH-VUM are present in the v630 completeness table and absent from v783. So the headline "[[MN9]] 67.8 vs 68.0 Hz" compares a v783 run with 20 driven cells against v630 numbers with 21. It is still good evidence that the kernel is roughly right; it is not an exact replication. Section 4.5 of our research doc repeats the claim ("on FlyWire v783 ... correlation 0.97 across thirteen neurons") and should say this. A cleaner reference exists in `drosophila-brain-mlx` (v630, [[MN9]] 67.30 Hz against upstream's own Brian2 result file at 67.03 Hz).
- [code] **The replication kernel is not Shiu's update rule**, yet lands within a few percent. Differences, all in `bench/fly_kernels.py`: forward Euler `u += (dt/tau)*(-u + g + drive)` after decaying `g` (lines 60, 76) instead of Brian2's exact linear update; threshold `u >= u_th` (line 90) instead of strict `>`; `g` keeps decaying and keeps receiving input while the cell is refractory (lines 60, 129; only `u` is frozen), where Brian2 freezes both and drops the input (see drosophila-brain-mlx); Poisson drive is a forced spike with probability `rate*dt` (lines 79-90, `bench/fly_sim.py:257-263`) rather than a 68.75 mV kick to `v`. Matching kept: reset to rest, `g` cleared on spike (line 92), 22-step refractory, driven cells exempt from refractoriness (lines 89-90), fixed 18-step delay. Result per neuron: ratio 0.49 to 1.13, Clavicle 0.64 unexplained, 10 runs instead of 30 (`docs/lab-notebook.md:480-509`).
- [code] **"Input that arrives while refractory is dropped" (our doc 4.2) is true of Brian2 but not of this simulator**, and this simulator is the source of our 17% remark. So the two facts in section 4.2 come from kernels that disagree with each other.
- [code] **The 17% story is right and useful.** With a 2.2 ms refractory period on a Poisson-forced cell, a requested 100 Hz delivers 10000/122 = 82 Hz; first pass median ratio 0.83, after exempting driven cells 1.01 (`docs/lab-notebook.md:468-496`, both logs committed). Our `Brain.fire(population, hz)` must define whether the delivered rate is the requested rate.
- [code] **Weight scale on MaleCNS: this project says 0.075 mV, not 0.30 to 0.32.** At the published 0.275 mV with [[ORN_DA1]] driven at 150 Hz, 100% of Kenyon cells fire at about 188 Hz and the network mean is 10.9 Hz; 0.100 gives 21.4%, 0.075 gives 5.6%, 0.050 gives 0.2% (`docs/benchmarks.md:379-387`, `src/params.py:29-42`). Stated reason: MaleCNS at confidence 0.5 has mean out-degree 153.5 "against roughly 72" (their own FlyWire import log says 108.9, `docs/lab-notebook.md:463`). The same 0.075 comes out with a 5-synapse minimum applied (5.2%), so density alone is not the cause (`docs/benchmarks.md:386-387`). Our doc's 0.30 to 0.32 (Strandbeest) and 0.075 (annel0) are both "refits on MaleCNS" against different criteria ([[MN9]] saturation versus Kenyon-cell sparseness), a fourfold disagreement. The Strandbeest route to quiet Kenyon cells was a 21.5 mV threshold instead; annel0 tried the per-type route with the membrane time constant (220 ms) and it failed (95% recruitment), because a slow membrane integrates longer (`docs/lab-notebook.md:669-675`).
- [code] **The authors later disown 0.075 as well.** At 0.075 and inhibitory gain 1 the APL neuron fires at 249.5 Hz and membranes sit 4 fluctuation widths from threshold; "the 0.075 / gain 1 point should not be defended on its 5.6% alone" (`docs/lab-notebook.md:189-222`). Their preferred point is w = 1.0 mV with inhibition scaled 8x, which gives 16 to 31% Kenyon-cell recruitment. Then two fits (400 and 450 evaluations, 8 parameters) found no parameter set that meets all targets, and fitting actively damaged held-out targets (`docs/lab-notebook.md:523-573, 718-766`). Our `Model` has one `weight_mv`; this project's evidence is that excitation and inhibition need separate gains (`inh_gain`, `bench/fly_sim.py:74-77`) and even then no single operating point serves two circuits.
- [code] **"Below about 0.25 mV the model changes regime" (our doc 5.3) does not hold here.** They ran at 0.05 to 0.275 and at 1 to 2 mV with scaled inhibition; behaviour depends on the E/I gain pair, not on one threshold in w.
- [code] **Rewiring control: the degree-preserved null is not simply "different activity"; at the real graph's weight it is dead, and at matched activity it is diffuse.** At w = 0.075 both nulls give 0.01 Hz and every measure is zero (`logs/20260913T133639Z-rewire-control.log`), which the authors correctly call uninformative. Bisection on w finds a match at 0.307 mV: 0.905 Hz with 14.5% of cells active against 1.7% for the real graph, Kenyon cells 1.3% against 5.6%, glomerular selectivity undefined (`logs/20260913T133821Z-rewire-bisect.log`). **The README's strongest sentence, that under matched activity the APL neuron is "completely silent" and the APL-block effect "falls from +83.5 to +0.0 pp" (`README.md:106-111`), is not backed by a committed log or script**: `bench/rewire_matched.py:57-78` never measures APL, `out/rewire_matched.json` has no APL field, and the only APL = 0 rows are from the unmatched dead-network run. The matched comparison used one rewiring seed. The superclass-preserving null could not be matched at all (0.1797 mV gives 0.386 Hz, 0.1798 gives 9.7 Hz, and repeats at one weight gave 9.694, 8.340, 7.956 Hz) (`docs/lab-notebook.md:266-278`).
- [code] Consequence for our `Model.control = "rewired"`: a rewired graph needs its own weight to be alive, so a one-line control at the same `weight_mv` will show "the real graph does more" trivially. The control needs an activity-matching step, and that step is itself fragile (razor-thin transition).
- [code] **Escape reflex on MaleCNS cannot be read from the motor neuron.** GF ([[DNp01]]) to [[TTMn]] is the giant fibre's strongest chemical target (70 synapses one side, 20 the other). At 0.275 mV the conductance at [[TTMn]] jumps to 19.25 mV and the membrane peaks at 3.01 mV against a 7 mV threshold, because tau_m = 20 ms chases a 5 ms synapse: peak = g*tau_s/(tau_m - tau_s)*(e^(-t/tau_m) - e^(-t/tau_s)). No weight tested fired [[TTMn]] (`docs/lab-notebook.md:577-642`). "A single synaptic event reaches 16% of its conductance amplitude at the membrane" is a general property of the Shiu parameters. Our `ESCAPE` channel reads [[DNp01]] itself, which is the right call; `body_map` will not show the jump, and anything "one strong synapse should fire the target" will fail.
- [code] **One parameter set cannot serve escape and mushroom body.** 5x5 sweep of tau_m and tau_s at 0.275 mV: escape fires at 14 of 25 settings, Kenyon cells are in range at 1, never both (`docs/lab-notebook.md:646-667`). Their workaround: base weight 0.075, descending-neuron output gain x4 to x24, [[TTMn]] tau_m 2 to 5 ms; labelled as a stand-in for missing gap junctions (`docs/lab-notebook.md:677-689`). This is an argument for per-class gains in `Model` (they key gain on presynaptic `superclass`, `bench/fly_sim.py:78-88`).
- [code] **Driving photoreceptors is darkness, not light.** All 6,098 photoreceptors (`superclass == "ol_sensory"`) are histaminergic and the importer signs [[histamine]] inhibitory (`src/import_graph.py:22-27`, `bench/fly_sim.py:1-17`). Under Shiu's policy "everything not [[GABA]]/[[glutamate]] is excitatory", photoreceptors would be excitatory, which is the wrong sign. Our doc 4.3 mentions [[histamine]] in passing; it matters for any "inject at photoreceptors" mode. Their result with the corrected protocol: lamina +0.06 Hz, medulla +0.016 Hz, T4/T5 about 0; the signal dies within one or two synapses (`docs/benchmarks.md:299-325`).
- [claim] T4 and T5 themselves are graded, not spiking (cited to Mishra et al. 2023 in `docs/lab-notebook.md:351-356`). Our prototype's `optic_flow` channel injects at T4/T5 as if they spiked. It works as an engineering injection point; it is not "the cells that carry that signal as spikes in the fly".
- [code] Research doc 11.4 lists "2.4x for one fly, 8.9x aggregate at batch 4" for this project. Both figures are from `bench/final.py`, a kernel **without synaptic delay**, driven by constant per-cell background at about 5 Hz mean (`bench/run_fly.py:8`, `docs/benchmarks.md:236-252`); 8.9x additionally needs fp16 state with a 1.4 to 2.5% systematic downward rate bias (`docs/benchmarks.md:89-118, 179`, `out/final_full.json`). With the delay ring and spike tally the same card ran 1.42x (`docs/benchmarks.md:287-288`), and the live `FlySim` with frame recording logged 0.93x (`out/fly_sim.json`).

### Details

Graph build (`src/import_graph.py`):
- [code] Files: the three flat-connectome feathers, renamed locally to `annotations.feather`, `neurotransmitters.feather`, `edges.feather` (lines 41, 62, 113). The importer does not download despite `DATA-LICENSES.md:21-22`.
- [code] Node filter: `superclass` non-empty AND `status != "Glia"` (lines 58-60). Result 166,700 neurons.
- [code] Edge filter: both endpoints retained; no minimum count; self-loops kept (lines 124-135). Result 25,582,938 edges, mean out-degree 153.5, 30.8% of cells inhibitory (`docs/benchmarks.md:14-19`). The raw edge file has 151,856,684 rows; 62.0% of edges are a single synapse and 84.8% are two or fewer (`docs/lab-notebook.md:1045-1049`). `min_synapses` is a constructor option applied at load (`bench/fly_sim.py:65-71`).
- [code] Sign: `consensus_nt` lower-cased; `{gaba, glutamate, histamine}` gives -1, everything else including [[dopamine]]/[[octopamine]]/[[serotonin]]/`unclear`/missing gives +1 (lines 27-29, 76-78). Weight stored as float32 count x sign (line 134); scale applied at simulator construction.
- [code] Unpredicted neurons: 2,999 `unclear` cells, 588,262 connections (2.30% of edges), all +1. A blanket flip to -1 was considered and rejected: ground-truthed `unclear` cells are 62.9% inhibitory, but 92.4% of them are optic lobe (photoreceptors); reweighted by superclass the estimate for their actual `unclear` cells is 25.2% inhibitory, ranging from 0% (cb_sensory) to 77.9% (vnc_intrinsic) (`docs/lab-notebook.md:918-951`). This is the careful version of our doc's "class-majority sign for unpredicted cells".
- [code] Annotation columns carried into the graph file: `superclass`, `type`, `class`, `subclass`, `somaSide`, `somaNeuromere`, `receptorType`, `assignedOlHex1/2`, `somaLocation` (lines 47-52, 93-108). `receptorType` is reported empty (`docs/lab-notebook.md:1027-1031`); NullLabTests parses the same column for `ppk25/ppk23/IR52b` (see that section), so one of the two is wrong.
- [code] Side: 6,062 of 6,098 photoreceptors have neither soma coordinates nor a side label; side is inferred from the mean x of their targets (`bench/fly_sim.py:155-182`). Any `side=` selector of ours needs a fallback for sensory cells whose somata are outside the volume.
- [code] FlyWire import: positional `Presynaptic_Index`/`Postsynaptic_Index` into the completeness table row order, weights from `Excitatory x Connectivity` (`src/import_flywire_shiu.py:32-45`).

Population selectors used (all on MaleCNS `type`, prefix match): `ORN_<glomerulus>`, [[KC]], [[APL]], `lLN`/`vLN` (177 local interneurons), types ending `_lPN`/`_vPN`, [[DNp01]], `DLMn`, [[L1]]..[[L5]], `Mi`/`Tm`/`Dm`, `T4`/`T5` (`bench/observables.py:16-24`, `bench/latency.py:109-112`, `bench/fly_sim.py:406-414`). Kenyon cells: 4,064 (`docs/lab-notebook.md:781`).

Region counts in their graph: optic lobes 95,501 (57.3%), central brain 37,229, VNC 20,429, other 13,541 (`docs/lab-notebook.md:360-365`). These differ from the Strandbeest composition in our doc 3.1 (central brain about 32,000, VNC about 13,000) for the same 166,700, so the two projects bin superclasses differently.

Step (`bench/fly_kernels.py:41-104`, `bench/fly_sim.py:204-236`), state relative to rest:
```
g <- g * exp(-dt/tau_s)
u <- u + (dt/tau_m[i]) * (-u + g + tonic[i]) + sigma * randn        (only if r == 0)
spike = (u >= 7 mV or rand < rate*dt/1000) and (r == 0 or driven) and not graded
on spike: u <- 0, g <- 0, r <- 22; else r <- max(r-1, 0)
spike index appended to ring slot (t + delay[i]) mod D; slot t mod D is delivered: g[target] += w
```
- [code] Parameters: Shiu's (`src/params.py:15-27`) except weight. dt 0.1 ms default, configurable per instance with every derived constant recomputed (`bench/fly_sim.py:91-99, 127-131`).
- [code] Extras not in Shiu: per-cell tau_m (`tau_mem_by_type` prefix map), `inh_gain`, `gain_by_class`, optional conductance-based synapse with reversals +52 mV and -18 mV relative to rest (`bench/fly_kernels.py:63-74`), Gaussian background noise, graded cells, per-source geometric delay.
- [code] Delay: default one fixed 1.8 ms. Optional per-source-neuron delay = 0.8 ms + mean soma-to-target distance / 0.5 m/s, clamped 0.5 to 3.1 ms, median 1.01 ms (`src/delays.py:25-49`). The fit bounds delay to 0.8 to 2.0 ms because measured GF latencies are 0.93 to 1.46 ms over one synapse and 1.44 to 1.85 over two, so "a hop costs far less than 1.8 ms" (`src/fit_targets.py:116-120`).
- [code] Timestep convergence on MaleCNS at w = 0.075: relative to 0.1 ms, dt 0.2 ms changes self-sustained rate by -3.7% and Kenyon recruitment by -8.8%; 0.05 ms by +3.1% and +7.9%; the sequence converges, and coarser steps always under-report activity (`logs/20260913T104538Z-timestep.log`, `docs/lab-notebook.md:105-139`). Note the noise amplitude was deliberately not rescaled with dt (`bench/timestep.py:13-17`).

Kernel data structures:
- [code] CSR by source (`crow` int32, `col` int32, `val` float32, 240 MiB file). State `u`, `g` float32 `[batch, n]`, refractory int8. Spikes are compacted inside the membrane kernel with an atomic counter into a ring of spike-index lists (`ring_slots x cap` int32, cap 16,384 per slot); overflow beyond `cap` is silently discarded in this kernel (`bench/fly_kernels.py:102-104`). Delivery strides over the due list with `GRID=1024` programs x 4 lanes x 128-edge blocks using float `atomic_add` (`bench/fly_kernels.py:107-131`).
- [code] Float atomics are order-dependent: the superclass null gave three different rates at one weight (`docs/lab-notebook.md:268-272`), though two unperturbed runs of the real graph were bit-identical (`docs/lab-notebook.md:29-31`). Supports integer accumulation (see drosophila-brain-mlx).
- [code] Things that made it slower and were reverted: Triton on the uniform fp32 path (Inductor wins), lane-split scatter (2.9x slower; the real waste was a grid sized to the buffer, 54 of 55 programs exiting), CUDA graphs (no gain). bf16 state is unusable (42.66% rate error). (`docs/benchmarks.md:201-213, 89-109`)

Measured speed, all at dt 0.1 ms, full MaleCNS, self-reported:

| Configuration | Hardware | Speed |
|---|---|---|
| torch CPU, dense mask | Ryzen 7 5700G, 16 threads / 1 thread | 0.41x / 0.27x (`out/bench_cpu16.json`, `docs/benchmarks.md:31-33`) |
| torch.compile + torch scatter, 1 replica | RTX 3060 12 GB | 0.255x (`docs/benchmarks.md:245`) |
| Triton kernels, no delay, 1 replica fp32 | RTX 3060 | 2.37x (`out/run_fly.json`) |
| same, batch 4, fp32 / fp16 | RTX 3060 | 6.28x / 8.93x aggregate (`out/final_full.json`) |
| with delay ring + tally, 1 replica | RTX 3060 | 1.42x (`docs/benchmarks.md:287-288`) |

Profile at batch 64: membrane update 59% of the step at 250 GB/s (86% of the card's copy ceiling), scatter 23% (`docs/benchmarks.md:188-199`). Their conclusion: the dense per-neuron update is the cost; 82% of cells never fire; event-driven integration would be a roughly 65-fold reduction in work (1.67 billion membrane updates versus about 25 million events per simulated second at 1 Hz) (`docs/lab-notebook.md:141-148`, `docs/benchmarks.md:228-233`). Not implemented here; xhoxe2 implements an exact version of it on CPU.

Section-5 problems, measured on MaleCNS:
- [code] Silent at rest without input; with a constant per-cell background 81% of cells never fire and the rest sit at a median 23.5 Hz (`docs/benchmarks.md:254-265`). Replaced with per-step Gaussian noise calibrated by bisection to about 1 Hz mean (`bench/fly_sim.py:321-345`, `bench/fly_kernels.py:27-32, 62`). With that noise at w = 0.075 the mean membrane sits at rest with sd 1.75 mV, 4.0 sd from threshold (`docs/lab-notebook.md:46-54`).
- [code] Self-sustaining state confirmed independently of Strandbeest: no noise, 2% of cells kicked at 100 Hz for 50 ms, then activity persists at 1.00 Hz (w = 0.075, 1.7% of cells) or 11.4 Hz (w = 0.275, 11.3% of cells at about 100 Hz each) for the rest of the run (`docs/lab-notebook.md:56-63, 72`, `bench/rewire_matched.py:44-54`). "A reverberating minority, not a distributed state."
- [code] One forced spike has zero first-generation descendants at every weight from 0.05 to 0.275 (two runs identical including noise seed, one neuron forced once) (`docs/lab-notebook.md:27-44`). The first branching-ratio estimate (regression of consecutive counts) was worthless: 0.943 to 0.995 regardless of regime (`docs/lab-notebook.md:19-25`).
- [code] Response to a stimulus is strongly state-dependent in the self-sustained regime: Kenyon recruitment across 5 seeds at w = 1.0, gain 8 ranges 14 to 90% even with 2 s windows (`docs/lab-notebook.md:170-187`).
- [code] Graded neurons: `set_graded(mask, reference_hz)` makes cells never spike or reset; each step they deliver `max(u,0) * (reference_hz/u_th) * dt/1000` times the edge weight (`bench/fly_sim.py:238-255`, `bench/graded.py:58-91`). Applied to 177 antennal-lobe local interneurons it abolished glomerular selectivity (2.32x to 1.03-1.05x across a forty-fold gain range) and raised Kenyon recruitment from 5.6% to 61-78% (`docs/lab-notebook.md:289-345`). Negative result, with the caveat that the transfer is rectified-linear without saturation. Implementation note: the graded ring is written and read at the same slot in the same step (`bench/fly_sim.py:221-230`), so the documented axonal delay is not applied to graded release.
- [code] Adaptation: none. Plasticity: none.

"What this could not establish", in full (`README.md:115-137`), with where each rests:
1. 57% of the network does not spike (optic lobe 95,501 of 166,700, including T4/T5). Count is [code]; the physiology is [claim] from their literature notes.
2. Under 1% of cell types have measured physiology (20 to 40 of about 5,000). [claim]
3. The mechanism that sets Kenyon-cell sparseness cannot be represented: APL inhibition is local and per-cell; a point-neuron APL is one global inhibition. [claim], supported by the non-converging sparseness fits [code].
4. Parameters are degenerate: fitting one observable constrains but does not identify. [code]: two fits, none satisfying held-out targets (`docs/lab-notebook.md:523-573, 718-766`).
5. Their better-looking result (2 to 6x glomerular selectivity) depends on local interneurons spiking at 227 to 350 Hz, the cells with the best evidence they should not spike. [code]
Recorded in the notebook but not in the README list: the fits were scored on a settling transient; the receptor-kinetics data needed do not exist per neuron; no gap junctions; the Shiu cell names cannot be transferred to MaleCNS.

Stimulation and readout API (scripts only; `bench/fly_sim.py`):
```
FlySim(graph, delays, device="cuda", scale=0.075, cap=1<<14, batch=1, delay_mode="published",
       min_synapses=1, inh_gain=1.0, dt=0.1, tau_mem=None, tau_syn=None, v_th=None,
       tau_mem_by_type=None, delay_ms=None, gain_by_class=None, conductance=False, e_exc=52.0, e_inh=-18.0)
sim.set_poisson(mask: bool[n], rate_hz)        # forced spikes, refractory-exempt
sim.build_drive(dark_drive, light_drop)        # tonic mV vectors: "left"/"right"/"dark"/"off"
sim.step(tonic, record=False)                  # tonic: float[n] mV equilibrium offset
sim.set_graded(mask, reference_hz=50.0)
sim.run(ms, phase_ms=None, record_bin_ms=None) -> (rates[n] Hz, frames[bins, n] Hz or None, labels, wall_s)
sim.sigma = <noise>; sim.seed = <int>; sim.reset()
```
Silencing is done ad hoc by zeroing `sim.val` over the CSR rows of a population and restoring it afterwards (`bench/observables.py:113-126`): outgoing only, as in Shiu's code.

- [code] The tonic drive enters inside the leak term, so `drive` in mV is the equilibrium depolarisation. It follows (my derivation, not theirs) that a held drive below 7 mV never fires a cell without other input, and above it the rate is 1 / (2.2 ms + 20 ms * ln(I/(I - 7))): 14 mV gives about 62 Hz, 30 mV about 133 Hz. If the Strandbeest kernel injects current the same way, its "0.2 mV per degree, capped at 30 mV" means no response at all below 35 degrees of angular size. Worth checking against the Strandbeest source before copying those gains into `_encode_looming`.

### Design ideas

- [code] **Held-out targets.** `src/fit_targets.py` splits measured targets into `fit` and `holdout`, each with value or direction (`at_least`/`at_most`), tolerance, and the id of the literature entry it came from; `score()` returns misses in units of tolerance (lines 20-90). The holdout split is the only reason the dead-network fits were caught (fitted score 0.097, held-out 1.856; correlation between them +0.025). If we ever tune gains or `Model` presets, the same split applies.
- [code] **Causal direction targets** ("blocking APL raises recruitment by at least 20 points") cannot be satisfied by global rescaling, unlike a rate target (`src/fit_targets.py:14-18, 25-28`). Our port catalog's `Evidence` enum could carry one such test per channel.
- [code] **Every run reports what was engineered.** `FlySim.protocol()` returns an `engineered_not_measured` list that is written into each result JSON (`bench/fly_sim.py:302-318`, `out/fly_sim.json`). This is the same idea as our `fly.describe()` and worth carrying into recorded outputs.
- [code] **Experiment wrapper that keeps failures.** `run_experiment.sh` stamps name, UTC time, host, command and git revision into a log and keeps the verbatim output including failures.
- [code] **Bit-identical paired runs as a causal probe**: same seed, one neuron forced once, difference is causal (`bench/one_spike.py`, `docs/lab-notebook.md:29-31`). Requires a deterministic kernel; an argument for integer accumulation.
- [code] Two nulls of different strictness (`bench/rewire.py:31-48`): global permutation of the target column (keeps in- and out-degree and each source's weight profile and sign), and permutation within target superclass (also keeps the superclass-by-superclass matrix). Simple, exact, no parallel-edge repair (duplicates may arise; compare drosophila-brain-mlx).
- Avoid: comparing conditions without matching the confound. They did it twice (rewired graph at the real graph's weight; graded cells five times weaker than the spiking version) and recorded both (`docs/lab-notebook.md:238-249, 302-309`).
- Avoid: counting driven cells inside the response group (their first "optic lobe +1.76 Hz" was the photoreceptors themselves) (`docs/benchmarks.md:327-334`). Our decoders should exclude populations that a sense is currently driving.

---

## mps-malecns-model

What it is: seohyunjun/mps-malecns-model. A small (about 600 lines) PyTorch package and CLI that downloads MaleCNS v1.0, compiles an edge list, and runs a dimensionless leaky-integrator on Apple MPS or CPU; plus a toy A2C readout on a 5x5 grid. Not the Shiu model. No licence file. README in Korean, explicit that nothing is biologically validated. Early, tested (6 unit tests).

### Misunderstandings

- [code] Not a Shiu implementation: `v <- exp(-dt/tau)*v + gain*W*spikes_prev + drive; spike if v >= 1; v <- 0` with dt 1 ms, tau 20 ms, no synaptic variable, no refractory period, one-step delay (`malecns/model.py:17-23, 70-78`). Our doc 11.6 "at least one project uses 1 ms steps" is this one; it is a different model, not Shiu at a coarser step.
- [code] Weights are input-normalised: count / total retained incoming count of the target, times presynaptic sign (`malecns/data.py:103-104`). With `gain=1` a cell needs most of its inputs active at once; the README's own run confirms only the two stimulated [[DNp01]] cells fired (32 spikes, 2 active neurons) (`README.md:112-114`). Normalising by in-degree is one way to prevent runaway; it also prevents propagation.

### Details

- [code] Files and columns: `body-annotations-...-minconf-0.5.feather` (`bodyId`, `superclass`, `type`), `body-neurotransmitters-...feather` (`body`, `consensus_nt`), `connectome-weights-...-minconf-0.5.feather` (`body_pre`, `body_post`, `weight`) (`malecns/data.py:13-16, 64, 75, 86-88`). Sizes and SHA-256 pinned in `sources.lock.json` (14,483,314 / 43,282,834 / 1,051,241,946 bytes).
- [code] Node filter: `superclass` non-empty and "glia" not in the superclass string, sorted by `bodyId` (`malecns/data.py:66-67`). Edges: both endpoints kept, all counts, self-loops kept; streamed by Arrow record batch because the raw table has about 151 million rows (`malecns/data.py:81-98`).
- [claim, numbers produced by their `prepare`] 166,700 neurons, 25,582,938 directed edges, 124,177,617 synaptic contacts (`README.md:73`). Same three numbers as our doc 3.1.
- [code] Sign: `{acetylcholine: +1, gaba: -1, glutamate: -1}`, **everything else 0** (`malecns/data.py:18, 78`). [claim] 11,609 neurons have output sign 0 and 1,113,526 edges have zero weight (`README.md:75`). This is a third policy for unpredicted and modulatory neurons (Shiu: +1; annel0: +1 with [[histamine]] -1; here and in flyBrain/mlx: no output).
- [code] Stimulation: `--stimulus-type <exact type>` adds `--stimulus` (default 0.2) per step on top of a uniform `--drive` (default 0.02) (`malecns/cli.py:27-32, 97-99`). Readout: per-neuron spike counts, per-step population count, a bounded recorder of 256 neurons (stimulated first, then a seed-0 random sample), refusing more than 20 million samples (`malecns/recording.py`).
- [claim] Speed: 100 steps of 1 ms in 2.24 s on MPS, 44.56 steps/s, i.e. 0.045x real time at 1 ms steps; Mac model not stated (`README.md:112`). The kernel gathers and `index_add_`s all 25.6 million edges every step in 1M-edge chunks (`malecns/model.py:60-67`). This supports our doc's note that framework-level dense stepping is too slow.

### Design ideas

- [code] Checksummed download with `.part` files and a lock file of URL, bytes and SHA-256 (`malecns/data.py:29-49`, `sources.lock.json`); the compiled graph embeds the source hashes and the selection/normalisation policy as metadata (`malecns/data.py:105-115`).
- [code] `--max-neurons N` builds a debug subgraph from the smallest body IDs, labelled "not representative" (`malecns/cli.py:89`). A small deterministic graph for tests is worth having; ours should pick a connected circuit instead.
- [code] The RL demo trains only a readout on frozen activity and reports the random-policy baseline (71.5% success) next to the trained one (100%) (`README.md:164`, `malecns/rl.py:153-171`). Cue channels are [[DNp01]]/DNp10/[[DNa02]]/DNge104, declared artificial (`malecns/rl.py:15`). This is "arbitrary mode" in our section 8.3, honestly labelled.

---

## drosophila-brain-mlx

What it is: Kiyan Doguc's MLX/Metal reimplementation of the Shiu model for Apple silicon. FlyWire v630 (127,400 neurons, 14,687,178 edges) and MaleCNS v1.0 (166,700 neurons, 24,469,412 edges). No body. MIT. The most carefully verified kernel in this batch: float64 oracle against Brian2 spike by spike, four engines gated on a SHA-256 of spike counts, upstream's notebook rerun unchanged. Apple-only by design.

### Missed

- [code] **A numerical reference procedure we can copy for step 2 of our build order.** (a) a float64 NumPy oracle with the exact tick order (`src/lif/engine_ref64.py`, 76 lines); (b) Brian2 against oracle on a connected 800-neuron subnetwork with a fixed spike train so RNG cannot interfere, every `(neuron, time)` pair identical in four configurations up to 24,700 spikes (`README.md:515-540`, `src/lif/validate_brian2.py`); (c) statistical comparison against the result files upstream publishes for its example notebook, per-neuron z scores over 30 trials (`README.md:542-575`). The third gate caught that upstream's `sugarR` result file was written at 200 Hz while `default_params` now says 150 Hz.
- [code] **Spike-event recording as (tick, neuron) pairs**, extracted on the GPU once per chunk into a buffer of 262,144 events; overflow raises `RecordOverflow` naming the ticks instead of dropping spikes (`README.md:413-425`, `src/lif/spike_record.py`). Cost +12.3% on the sparse sugar drive (`README.md:479-483`). Our prototype only has `rate()`.
- [code] **Second stimulus population at its own rate** (`targets2`, `rate2_hz`), needed for sugar+bitter style experiments (`src/lif/core.py:208-254`).
- [code] A drive can be **switched off mid-trial** to test persistence (`src/lif/stimulus_survey.py:62-71`); the result is the cleanest description of the self-sustaining state I found (see Details).

### Misunderstandings

- [code] **The exact Brian2 tick, confirmed against Brian2 2.10.1.** Order per tick (`src/lif/engine_ref64.py:38-69`, `src/lif/engine_fused.py:47-86`):
  1. `rfc <- max(rfc-1, 0)`; for non-refractory cells apply the exact linear update `v <- V0_TERM + (g*COUPLE_G + v*DECAY_V)`, `g <- g*DECAY_G`. Both `v` **and `g`** are frozen while refractory (g does not decay).
  2. `spike = not_refractory and v > -45` (strict).
  3. Take spikes emitted 18 ticks ago.
  4. `g += contrib * 0.275` and `v += 68.75` for Poisson events, **both only if not refractory**; arrivals at a refractory cell are dropped, not queued.
  5. For spiking cells: `v <- -52`, `g <- 0` (which also discards same-tick input), `rfc <- reload` (22, or 0 for every Poisson target).
  This is what section 4.2 of our doc needs: the equations there are right in form; the missing details are that `g` is frozen too, that the threshold is strict, that the Poisson input is a 68.75 mV voltage kick (`w_syn * f_poi`, `src/lif/core.py:37-38`) that makes the cell spike on the next tick, and that reset clears `g`.
- [code] **Tick counts are the plain quotients: 22 and 18.** They were briefly "corrected" to 23 and 19 from a `StateMonitor` trace; that monitor records before the state update, so row t holds the end of tick t-1 (`src/lif/core.py:40-48`, `README.md:753-757`). A trap for anyone validating against Brian2.
- [code] **The refractory input gate changes results by about 20%.** Same stimulus (21 sugar GRNs, 150 Hz, 10,000 ticks): 13,594 spikes as shipped, 16,382 with the gate removed, against the Rust engine flyBrain's 16,796, whose README says conductance accumulates during refractoriness "matching the upstream Brian2 equations" (`README.md:677-705`, `tools/refractory_gate.py`). So independent reimplementations of "the Shiu model" disagree on this point; annel0's kernel is on the accumulate side. Anything we port needs this decided and tested.
- [code] **Algebraically equivalent update forms give different spike trains.** Re-deriving the closed form instead of transcribing Brian2's generated coefficients gave 2,951 spikes against Brian2's 2,973 on the validation subnetwork (`src/lif/core.py:50-70`). float32 moves individual spike times relative to float64 after 18 to 35 ms although per-neuron counts match in three of four configurations (`README.md:522-537`). FMA contraction in a fused kernel changes the train from tick 6,729; `mx.compile` printing constants to 7 digits changes it from tick 120 (`README.md:630-643`, `src/lif/engine_fused.py:18-27`). Implication for the Rust kernel and for our "deterministic for a given seed" requirement: bit-identity across backends needs pinned coefficient expressions, no FMA, and integer accumulation; otherwise compare distributions.
- [code] **Silencing is outgoing only.** "Silencing sets every synapse from a neuron to zero weight, which is what `silence` in the published model's code does. That repository's README says 'to and from'; its code produced the published results" (`src/lif/core.py:258-266`, `README.md:391-395`). Our `Brain.silence` docstring says "to and from" (`drosophila/prototype/core.py:144-145`) and doc 4.4 says the same. A silenced neuron still integrates, spikes and is counted.
- [code] **Zero-rate Poisson targets still lose their refractory period.** Upstream's `poi()` sets `rfc = 0` for every listed neuron regardless of rate, so a population registered as an input changes the dynamics even while it is driven at 0 Hz (`src/lif/core.py:214-218, 284-293`). For a closed-loop toolkit this is a real design question: a sense that is attached but currently silent should not alter its neurons. xhoxe2 handles it by omitting zero-rate groups (but not for its taste groups).
- [code] **MaleCNS edge count depends on the sign policy: 24,469,412, not 25,582,938.** This pack drops every edge whose presynaptic `consensus_nt` is not [[acetylcholine]], [[GABA]] or [[glutamate]] (`src/lif/compile_pack_malecns.py:15-22, 64-66, 207-212`). 25,582,938 - 24,469,412 = 1,113,526, exactly the "zero-weight edges" reported by mps-malecns. [claim] The same count is published by flyBrain for its materialisation `male-cns-v1.0-superclass-non-null-known-nt` (`README.md:286-289`). So two sign policies are in circulation for MaleCNS and they differ by 1.1 million edges and 11,609 neurons' outputs.
- [code] **Unmodified Shiu constants on MaleCNS run away in the abdominal VNC.** See Details. This is our section 5.2 seen by an independent kernel at w = 0.275, without any Strandbeest changes.
- [claim] FlyWire's licence is described as carrying a non-commercial restriction, unverified by the author (`ATTRIBUTION.md`, `README.md:266`). Our doc 3.2 records "described as CC-BY by third parties". The two third-party readings conflict; this needs checking at the source before FlyWire data are redistributed.
- [code] Research doc 11.3 recommends "compact the list of spiking neurons inside the update loop". On Metal that was measured slower than a dense dispatch with early exit: 0.0572 ms against 0.0550 ms per tick (`README.md:743-746`). It was a clear win on CUDA for annel0. Backend-specific.

### Details

Graph build:
- [code] FlyWire: upstream's completeness CSV and connectivity parquet for v630 (`tools/fetch_upstream.sh`, `src/lif/compile_pack.py`), 127,400 neurons, 14,687,178 edges; signed counts taken from upstream's `Excitatory x Connectivity`.
- [code] MaleCNS: the same three feathers and columns as above. Nodes: `superclass` non-null, ascending `bodyId` (no glia test; still 166,700) (`src/lif/compile_pack_malecns.py:103-104`). Edges: both endpoints selected, presynaptic sign non-zero, weight > 0; the filter accounting is checked to be exhaustive (lines 204-243). No contact-count minimum. Sign aliases `ach`, `glu` handled (line 67).
- [claim] MaleCNS has 708 VNC + 107 brain motor neurons = 815 (`README.md:265`).
- [code] Weight scale 0.275 mV on both datasets, explicitly "not refitted to this dataset" and recorded as a caveat in the pack manifest (`src/lif/compile_pack_malecns.py:266-268`).
- [code] Pack format: `row_ptr int32[N+1]`, `destinations int32[E]` ascending within a row, `signed_counts int32[E]`, `neuron_ids int64[N]`, each `.npy` with SHA-256 in `manifest.json`, plus a `names.parquet` sidecar; FlyWire pack about 114 MB (`src/lif/core.py:93-146`, `README.md:15`). A separate verifier re-derives selection and signs from the raw tables through different code (`src/lif/verify_pack.py`).

Kernel:
- [code] Two Metal dispatches per tick. Propagation: one thread per (neuron, k) pair, exits unless the neuron spiked 18 ticks ago, strides its CSR row with `atomic_fetch_add` of **int32 signed contact counts** into `contrib` (`src/lif/engine_metal.py:84-95`). State kernel: everything else, multiplying `contrib` by 0.275 once (`src/lif/engine_fused.py:67-73`). Integer accumulation makes the result independent of thread order (`README.md:584-587`).
- [code] Delay ring: 18 dense uint8 spike masks of length N (`src/lif/engine_fused.py:136, 143-155`), not index lists.
- [code] Refractory: int32 countdown with a per-neuron reload value (22, or 0 for Poisson targets) (`src/lif/core.py:284-302`).
- [code] `edge_split` K threads share one neuron's edge list because out-degree runs 0 to 9,615 (mean 115). Best K depends on the drive: 1 for the fused lane on a sparse sensory drive (1.36 spikes per tick network-wide), 8 on a hub drive; the wrong value costs 2.2 to 2.5x (`README.md:348-378`).
- [code] Silencing implemented by emptying the neuron's CSR range for the run; testing a mask in the kernel's early exit cost +36% at K = 8 (`src/lif/engine_metal.py:63-83`).
- [code] Chunks of 32 ticks per `async_eval`; the stimulus is fully pre-drawn on the host as a `bool[T, K]` matrix so every engine consumes identical input (`src/lif/core.py:150-162, 245-254`). That design cannot take input that depends on output inside a chunk, which is why the author lists "a per-tick output port for a body" as deliberately absent (`README.md:778-784`).

Measured speed, M4 Pro 24 GB, dt 0.1 ms, self-reported with repeat counts:

| Run | s per biological s | Real-time factor |
|---|---|---|
| FlyWire v630, 21 sugar GRNs at 150 Hz, fused | 0.2933 (n=3) | 3.4x (`README.md:152-160`) |
| same, with spike recording | 0.3313 | 3.0x |
| same under CPU load | 0.3341 | (`README.md:239-242`) |
| flyBrain Rust/Metal, same run | 0.3769 (n=5), 94 MB | 2.65x |
| Brian2 2.10.1 cython / numpy, same run | 2.07 / 8.38 | 0.48x / 0.12x |
| dense MLX, chunked | 19.55 | 0.05x |
| MaleCNS, 100 hubs at 150 Hz, fused | 1.1676 (n=3) | 0.86x (`README.md:268-278`, `bench/results_malecns.json`) |

Our doc 11.5 says "No measured figures were found for a spiking kernel on Metal". These are such figures. Note the MaleCNS number is under an artificial hub drive (7,346 edges per tick) and is below real time; no MaleCNS figure for a sparse sensory drive is given. The author also retracted an earlier "213x faster than Brian2" that came from extrapolating a 200-tick Brian2 run (`README.md:174-186`).

Stimulation, readout, names:
```
core.make_stimulus_for(pack, targets, rate_hz, n_ticks, seed, targets2=(), rate2_hz=0.0) -> Stimulus
engine_fused.run(pack, stim, silenced=None, chunk=32, edge_split=8, record=False, cap=262144) -> RunResult
    # RunResult: spike_counts[N], v_final, g_final, events[E,2] (tick, neuron), seconds, peak_bytes
experiment.run_exp(exp_name, neu_exc, path_res, path_comp=None, path_con=None, params=None,
                   neu_slnc=(), neu_exc2=(), n_proc=-1, force_overwrite=False, *,
                   pack=None, names=None, seed=0, engine="fused", edge_split=1, cap=...) -> Path
experiment.rates(path, names=None) -> table(flywire_id, name, rate_hz, std_hz)
```
- [code] `run_exp` keeps upstream's positional signature and parquet schema so upstream's notebook and `get_rate` work unchanged; only `t_run`, `n_run`, `r_poi`, `r_poi2` may differ from the compiled constants, anything else raises (`src/lif/experiment.py:60-66, 227-243`). Trial n uses `seed + n`.
- [code] **Name resolution on MaleCNS**: a string selects every neuron whose `instance` equals it, else every neuron whose `type` equals it. `"MN9_R"` is one neuron, `"MN9"` is both (`src/lif/names.py:114-116`). The sidecar carries `type`, `instance`, `class`, `flywireType`. Unknown names are collected and reported together (`src/lif/experiment.py:289-333`). A stimulus helper raises if any expected ID is missing "rather than skipping it" (`src/lif/stimulus_flybrain.py:58-69`); annel0's replication silently dropped a missing GRN.
- [code] MaleCNS populations used, with counts from their run: `LB3b_R` + `LB3c_R` 17 cells (sweet, per Tastekin et al. 2025 matching both types to Gr64f), `LB3a_R` 8 (water, ppk28), `ORN_DM1_R` 39, `JO-CM_R` 14, `LC4_R` 55, [[DNp01]] 2, `LgLG1a_R` 68 (VNC taste), [[SNpp50]] 62 (VNC proprioceptors) (`src/lif/stimulus_survey.py:142-151`, `README.md:102-111`, `ATTRIBUTION.md`). Doubling the per-side counts gives 34 sweet and about 16 water, matching the 34 and 17 in our prototype, so those prototype populations are probably `type in (LB3b, LB3c)` and `type = LB3a`.
- My check on the FlyWire side: Shiu's own 21 "sugar" GRNs carry FlyWire types [[LB3c]] (9), [[LB3d]] (5), LB4b (4), [[LB3b]] (2), and its 18 "water" GRNs are [[LB3a]] (11) and [[LB3c]] (7). [[LB3c]] is in both lists. Cell type does not cleanly separate taste modality, so a type-based taste port is an approximation in either dataset.
- [code] Regions from `superclass`: prefix `vnc_` is VNC; `cb_`, `ol_`, `visual_` are brain; substring `ascending` / `descending` (`src/lif/stimulus_survey.py:42-54`). Abdominal means `somaNeuromere` A1 to A10 (lines 57-59); 2,156 abdominal VNC neurons.

Section-5 problems, measured on MaleCNS at unmodified Shiu constants (`README.md:82-127`, script `src/lif/stimulus_survey.py`; numbers are [claim] in the sense that they are quoted from prose, the script that produces them is [code]):
- 17 sweet GRNs at 100 Hz, 30 trials of 1 s: 1,036,265 spikes from 5,021 neurons; MN9_L 52.97 Hz, MN9_R 0.20 Hz. The feeding pathway works on MaleCNS at 0.275 mV and is strongly one-sided.
- Total spikes per trial per 100 ms rise from 1,629 to 4,137 over the second; the VNC's share rises from 28.6% to 66.9%. Of 85 neurons above 100 Hz at the end, 69 are abdominal, 55 in A7 to A10. Silencing the outputs of all 2,156 abdominal VNC neurons keeps the VNC share at 25 to 30%.
- Persistence after input removal: off after 500 ms, 25 of 30 trials keep the VNC state (2,518 to 3,514 spikes in the last 100 ms), four decay to 477 to 877, one falls silent. Off after 200 ms: 10 keep it, 16 hold a lower level, 4 fall silent. The brain does not hold (853 down to 189 spikes per 100 ms). The trial mean (a steady 1,209 to 1,296) describes none of the trials.
- Stimulus dependence: water taste, [[LC4]] and [[DNp01]] produce no abdominal neuron above 100 Hz; ORN_DM1 leaves 1,170 brain neurons above 100 Hz; [[SNpp50]] puts 89% of spikes in the VNC from the start.
- So the "self-sustaining state" is bistable per trial, located in specific neuromeres for a given stimulus, and reachable from a 200 ms sweet stimulus in a third of trials. For a robot this means the throttle read from VNC motor pools will depend on trial history; a per-neuromere or per-pool readout with outlier rejection would be more robust than a pooled mean.
- No spontaneous activity, graded neurons or adaptation: "Not a new model" (`README.md:135`).

Wiring control (`src/lif/shuffle_pack.py`, `src/lif/control_demo.py`):
- [code] Each source keeps its CSR row (out-degree, signed counts, sign, total output); destinations are permuted across all edges (in-degree kept); a destination repeated within a row is swapped with a random edge's until no row has parallel edges (lines 56-75). The shuffled pack's manifest says `connectome: false`, records the seed and method, and drops its source hashes so `run_exp` refuses to treat it as the dataset (lines 109-131).
- [claim] Result on v630: [[MN9]] 67.30 Hz on the real wiring, zero spikes on five shuffles (seeds 0 to 4); 408 neurons fire at all on the real wiring against 89 to 99; the driven GRNs fire at 99.4 Hz in both (`README.md:47-61`). Same weight for both graphs, i.e. the unmatched comparison annel0 warned about, though here the readout is a specific pathway and matches Shiu's own published control ([[MN9]] fired in 1 of 100 shuffles).

### Design ideas

- [code] **Parity gate before a benchmark number is reported**: every lane must reproduce the naive lane's spike-count SHA-256 or its row is marked FAIL (`src/lif/benchmark.py`, `README.md:168-170`). Bench results are JSON with device, seed, stimulus, hash and per-run seconds (`bench/results_malecns.json`).
- [code] **Compile-time checks that refuse to write** a pack if any fails, plus an independent verifier that shares no code with the compiler (`README.md:324-328`).
- [code] **Derived graphs are self-describing**: dataset string, semantics, caveat, source hashes, licence in the manifest (`src/lif/compile_pack_malecns.py:257-269, 349-359`).
- [code] **Strict argument validation with the failure mode named**: a boolean mask of the wrong length would broadcast silently; a neuron listed twice would be double-driven in three lanes and single-driven in the fourth; `edge_split = 0` would return a complete result for a network in which no synapse fired (`src/lif/core.py:165-187, 268-279`, `src/lif/engine_metal.py:103-110`).
- [code] The author rejected a tidier native API in favour of upstream's `run_exp` signature because "a researcher's existing notebook running unchanged is worth more" (`README.md:774-777`). For us the equivalent is offering a Shiu-compatible open-loop entry point on `Brain` alongside the channel API, so the validation notebook runs on our kernel unchanged.
- [code] Dated corrections kept in the README (wrong Brian2 baseline, mistuned default, wrong blame on FMA). A good habit for our worklog.
- Avoid: a design in which input for the next 32 ticks is fixed before the chunk is submitted, if the loop must close faster than the chunk. At our 20 ms tick (200 substeps) pre-drawing a tick's input and reading back once per tick is compatible with this structure.

---

## NullLabTests--flybrain

What it is: "FLYBOARD", a pygame arcade window on MaleCNS v1.0: six buttons inject current into named populations and a 3D soma cloud lights up. Toy leaky integrator at 20 ms per step, NumPy + numba on CPU. MIT. Explicit that the dynamics are a toy. Polished UI, one commit.

### Missed

- [code] A **DEATH/RESET pair** as first-class runtime states (`flyboard/sim.py:208-237`), and a **bounded drive** primitive: an injection may touch at most 1% of the network (`ORGASM_ACTIVE_FRACTION_CAP = 0.01`, `flyboard/sim.py:172-180`). Our safety list has actuator limits but no limit on how much of the network a sense may drive; a custom channel pointed at a large population can ignite the whole model.
- [code] **Automatic fallback when the simulation falls behind**: if the real-time factor drops below 0.25 the UI switches to STEP mode (burst on demand, then frozen) (`flyboard/ui.py:172-174`, `README.md:190-191`). One concrete answer to open question 7.
- [code] **"Who lit up" leaderboard**: per-cell spikes during hold + 300 ms minus a rolling 1 s baseline scaled to the window, counting only cells at least 1 spike above baseline, aggregated by `type` and by `superclass`, with driven ("seed") cells separated from downstream cells (`flyboard/stats.py:14-79`, `flyboard/sim.py:193-199`). This is a ready-made telemetry view for `fly.describe()`-style debugging: after a stimulus, which types responded that I did not drive.
- [code] Courtship/sexual-dimorphism selectors exist in the annotation table: `fruDsx` values `fru_high`, `fru_low`, `coexpress_high`, `coexpress_low`, `dsx_high`, `dsx_low`; `dimorphism` values `male-specific`, `potentially male-specific`, `sexually dimorphic`, `potentially sexually dimorphic` (`flyboard/build.py:267-295`). Also `exitNerve` (for example `PhN`, `MxLbN` for proboscis motor neurons) and `somaNeuromere` as selector keys (`presets.yaml:46-49`). None of these columns appears in our selector vocabulary.

### Misunderstandings

- [code] **No inhibition at all.** Weights are unsigned synapse counts normalised by each target's total input; the neurotransmitter table is loaded only for colouring and selection (`flyboard/build.py:236-244, 255-256`). The reported bistability is therefore of an all-excitatory network and says nothing about the signed model.
- [code] **`SNta*` is not taste.** The FOOD button's first tier is `type_glob: "SNta*"` and the README calls these "taste cells ... 2799 cells, 57 types" (`presets.yaml:24`, `README.md:74`). In the VNC nomenclature `SNta` is the tactile sensory-neuron family (my knowledge of MANC naming, not something this repo states). The second-tier names `tpGRN*` and `SNch*` are the chemosensory ones. A free-text selector that looks plausible and is wrong: the hazard our `Population.select` placeholder has until it is backed by a checked catalog.
- [code] The preset comment says selectors are "combined with AND inside one tier list", but the code ORs the selector dicts in a tier and ANDs only keys within one dict (`presets.yaml:8`, `flyboard/resolve.py:116-126`). So FOOD is `SNta*` OR `receptor == IR52b`.
- [code] `receptorType` is parsed for `ppk25`/`ppk23`/`IR52b` (`flyboard/build.py:282-289`) and the README reports 257 "nociceptor" cells; annel0 reports the column empty. Unresolved; if the README counts are real they came from a fallback tier.
- [code] Dopaminergic population: `predicted_nt` matching `*dop*` with `predicted_nt_confidence >= 0.35` gives 4,443 cells (`flyboard/build.py:105-106, 129-131`, `README.md:78`), against 541 neurons for [[dopamine]] + [[octopamine]] + [[serotonin]] by `consensus_nt` in annel0. The per-neuron prediction and the consensus column disagree by an order of magnitude for monoamines. Any "reward" or state channel must say which column it uses.

### Details

- [code] Node filter: `superclass` is a string (no glia test); 166,700 (`flyboard/build.py:73, 89`). Edges: both endpoints, weight > 0; 25,582,938 [claim, `README.md:24`].
- [code] Step, dt 20 ms, tau 100 ms (`flyboard/sim.py:107-131`, `flyboard/__init__.py:17-22`):
  `v <- 0.8187*v + 0.110 + N(0, 0.06) + retina + I_button; v += 1.0 * W * spikes_prev; v <- min(v, 4.0); spike if v >= 1; v <- 0`. No refractory period, one-step (20 ms) delay, hard clamp at 4.0.
- [code] Runaway handling by parameter choice: at gain 1.5 and background 0.180 the rest level is 0.180/(1 - 0.8187) = 0.993, 0.007 below threshold, and "any single spike snowballs into a permanent whole-CNS strobe (166k cells/tick)"; shipped values gain 1.0, background 0.110 give under 0.1% active at idle and 1 to 15% peak under a button (`flyboard/__init__.py:24-31`). Constant background plus noise is the spontaneous-activity mechanism.
- [code] Kernel: CSR by source, numba loop over spiking sources only (`flyboard/sim.py:26-31`). [claim] about 4x real time on "a mid-range laptop" for the full graph at 20 ms steps, i.e. about 200 steps per wall second (`README.md:187-189`).
- [code] Vision input ("retina"): a 72x72 grey image written as `0.20 * brightness` onto the **first 5,184 cells of the optic region in array order** (`ol_*`, `visual*`, `ENS`), not onto photoreceptors and with no retinotopy (`flyboard/source.py:8-11, 23-43, 118-131`, `flyboard/graph.py:43-44`). Nothing to reuse.
- [code] Config surface: `presets.yaml` with ordered `tiers` per button, a `proxy` fallback (`super`, `take`), `hold_ms`, `extra_noise`, `bounded_extra_drive`; selector keys `type_glob`, `super`, `receptor`, `fru`, `dimorphism`, `nt`, `nt_glob`, `exit_nerve`, `neuromere` (`presets.yaml`, `flyboard/resolve.py:40-113`). CLI flags in `flyboard/config.py:137-150`.
- [code] `Sim.inject(indices, amp, hold_ms, extra_noise=False, bounded_extra=False, button=None)` holds a constant current for `hold_ms` (default 250) then clears it (`flyboard/sim.py:166-205`).
- [code] MaleCNS superclass strings as listed in the colour table (hand-typed, not checked against the data): `ol_intrinsic`, `visual_projection`, `visual_centrifugal`, `cb_intrinsic`, `cb_sensory`, `cb_motor`, `cb_endocrine`, `cb_efferent`, `vnc_intrinsic`, `vnc_sensory`, `vnc_motor`, `vnc_efferent`, `vnc_tbc`, `vnc_sensory_tbc`, `vnc_endocrine`, `sensory_ascending`, `ascending_neuron`, `descending_neuron`, `sensory_descending`, `efferent_descending`, `efferent_ascending`, `ENS`, and `_tbc` variants (`flyboard/config.py:106-133`); annel0 additionally uses `ol_sensory`.
- [code] Soma positions come from the `malecns-v1.0-soma-points` neuroglancer annotation shards under the same bucket; cells without a soma get the mean position of their type, else a seeded procedural position, and are flagged (`flyboard/config.py:35-60`, `flyboard/build.py:195-223`).

### Design ideas

- [code] **Resolution report written after every load**: `hits.json` with `requested_types`, `found_count`, `missing_types`, `proxy_used`, sample of found types, per button (`flyboard/resolve.py:155-221`). Our `fly.describe()` should likewise say how many cells each population resolved to and which selectors matched nothing.
- [code] **Tiered selectors with a visible proxy state**: if no tier matches, the button still works on a superclass subset but the banner turns orange "PROXY". The idea of a degraded, loudly labelled fallback is reasonable for a reduced graph; silently substituting neurons is not.
- [code] A permanent on-screen disclaimer defined as a constant and embedded in the graph manifest (`flyboard/__init__.py:5-8`). Cheap honesty.
- Avoid: selecting cells by position in an array (`source.py`), and normalising weights so that the stability problem disappears along with the signs.

---

## rootcastleco--fly-brain

What it is: a command console (English/Turkish) around a persistent Brian2 network of the Shiu model on FlyWire v630 (127,400 neurons, 14,687,178 connections, 52,793,639 synapses). No body. MIT. Thin wrapper around upstream, carefully bounded and tested; the README is unusually precise about what is not claimed.

### Missed

- [code] **Session lifecycle done properly on a persistent network**: state carries across commands; `reset(seed)` restores a stored Brian2 snapshot including queued delayed spikes, clears interventions and reseeds (`flybrain/engine.py:41-42, 95-105`); a failed or interrupted run detaches its monitor, restores the initial state and emits no partial result (`flybrain/engine.py:157-169`); non-finite `v` or `g` raises and forces reset (lines 160-161). Our `Fly.stop()` puts actions at rest but nothing defines what state the brain is left in after an exception inside `step`.
- [code] **Session export**: bounded history (100 entries) of commands and results written as JSON with schema version, source revision, dataset SHA-256, seed, and exclusive-create so an export never overwrites (`flybrain/session.py:100-120`).
- [code] **Hard limits on requests**: rate 0 to 260 Hz, duration 10 to 1000 ms and a multiple of 0.1 ms, at most 8 simultaneous stimulus groups, a neuron may not be in two groups, 10,000 commands per session (`flybrain/config.py:6-15`, `flybrain/engine.py:119-138`). We have actuator limits; we have no input limits.
- [code] **Mechanosensory populations beyond gravity**: JO-CE (70 cells), JO-F (60), JO-D_m (16), and Ir94e GRNs (18), taken from upstream's `figures.ipynb` (`tools/prepare_data.py:20-24`; counts from `flybrain/data/source_manifest.json`). Readouts include two antennal-grooming descending neurons (DN1 = 720575940616185531, DN2 = 720575940629806974) (`tools/prepare_data.py:86-87`). Grooming is a validated Shiu pathway (JON to aBN1 to aDN) with no channel in our prototype.

### Misunderstandings

- [code] **JO-CE in the validated model is a grooming input.** Upstream's own JO-CE list is what this console calls `antenna`, and its monitored outputs are grooming descending neurons; annel0's notes record Shiu's result that JO-CE and JO-F differentially activate aBN1 (`flybrain/session.py:44-45`; the annel0 repository's `docs/targets/shiu-predictions.md:833`). Our `tilt` sense drives "JO-CE" from an IMU. On FlyWire at least, holding drive on those cells is the published recipe for evoking antennal grooming output, so a tilted robot may be driving the grooming circuit continuously. My check: upstream's 70 `neu_JON_CE` IDs carry FlyWire types JO-EV1 (11), JO-EV3 (9), JO-ED2_a/b/c (18), JO-EV2 (6), JO-ED1 (5), JO-CL (5) and others; there is no literal type "JO-CE" in the FlyWire annotations, and drosophila-brain-mlx shows MaleCNS uses names such as `JO-CM`. The `JO_CE` selector in `drosophila/prototype/core.py:63` needs a list of subtypes, per dataset.
- [code] Silencing follows upstream's code (outgoing only) and the console says so: "Disconnect outgoing transmission; internal firing may continue" (`flybrain/session.py:23, 92`, `docs/ARCHITECTURE.md` "The upstream README describes silencing more broadly than its implementation").
- [code] The upstream reset string contains `w = 0`, a meaningless local assignment (there is no neuron variable `w`); this adapter drops it and proves equivalence by trace (`docs/ARCHITECTURE.md`, `flybrain/engine.py:58`). Our doc need not carry it.

### Details

- [code] Graph: upstream's v630 CSV and parquet at pinned revision `91bdd1e7...`, columns `Presynaptic_Index`, `Postsynaptic_Index`, `Excitatory x Connectivity` (asserted equal to `Excitatory * Connectivity`), all rows kept, order kept, stored as `ids int64`, `pre/post/weights int32` in an `.npz` with SHA-256 (`tools/prepare_data.py:55-69, 91-98`). Stimulus groups are extracted from literal assignments in the notebook with `ast.literal_eval`, never by executing it (lines 32-52). Loading refuses pickles and checks size, hash and that every group and readout ID exists (`flybrain/data.py:29-69`).
- [code] Group sizes: sugar 21, bitter 21, water 18, Ir94e 18, sugar_left 10, JO-CE 70, JO-F 60, JO-D_m 16, antenna (union) 146. Readouts: MN9_a 720575940660219265, MN9_b 720575940645521262.
- [code] Step: Brian2 with upstream's equations, `method="linear"`, explicit 0.1 ms clock (`flybrain/engine.py:37, 49-64`, `flybrain/config.py:18-37`). Two changes: one `PoissonGroup` over all N neurons with a per-neuron rate vector and one-to-one synapses `v_post += 68.75 mV`, so rates can change between commands without rebuilding (lines 75-83, 149); and silencing as a per-neuron `transmit` gate in `on_pre="g_post += w * transmit_pre"` instead of rewriting 14.7 million weights (lines 66-73, 107-117). Because the gate is read at delivery, it also blocks spikes already in the delay queue.
- [code] Refractory handling per command: all cells reset to 2.2 ms, then the cells of the current stimulus groups set to 0 (`flybrain/engine.py:150-153`). So the "zero-rate target" problem does not arise here: only currently requested groups are exempt.
- [code] Equivalence test: identical deterministic spike input replayed through upstream's `create_model` and the adapter, with an inhibitory edge and with/without silencing; `v` and `g` traces agree within 1e-11 mV and spike indices and times exactly (`tests/test_upstream_equivalence.py:17-53`). It is skipped unless `FLYBRAIN_UPSTREAM` points at a checkout.
- [code] Full-graph acceptance run, one seed (`validation/full_results.json`, `docs/VALIDATION.md`): no spikes without input; 200 ms of sugar at 150 Hz gives 2,431 spikes in 307 neurons (589 from the 21 driven cells); a following 500 ms without input gives 343 residual spikes and the next 200 ms none. So on FlyWire v630 at 0.275 mV, after a 200 ms sugar stimulus, activity **dies out within 0.7 s**. That contrasts with the persistent state on MaleCNS and is worth stating in section 5.2: the self-sustaining state is not a universal property of the model.
- [code] Bitter co-stimulation reduces [[MN9]] relative to sugar alone; disconnecting the sugar group's outputs blocks propagation while the sensory neurons still spike (checks 9 to 11).
- [code] Speed: Brian2 NumPy backend, 200 ms of model time in 4.2 to 4.3 s wall, about 0.047x real time; build 5.4 s; Linux x86_64, host otherwise unspecified (`validation/full_results.json`, `docs/VALIDATION.md` "Performance observations").
- [code] API: `Brain(graph, seed=42, backend="numpy"|"cython", parameters=None)`; `brain.simulate(stimuli: dict[str, float], duration_ms=500.0) -> dict` (counts, per-readout spikes and Hz, top 12 neurons flagged `stimulated`, `downstream_spikes`); `brain.disconnect(target, disconnected=True)`; `brain.reset(seed=None)`; `brain.resolve(target)` accepts a group name, a readout name or a decimal FlyWire ID (`flybrain/engine.py:85-93`). CLI grammar in `flybrain/commands.py:82-115`, for example `mix sugar=100 bitter=200 duration=500`.

### Design ideas

- [code] **Result separates driven from downstream spikes** (`stimulated_spikes`, `downstream_spikes`, `top_neurons[].stimulated`) (`flybrain/engine.py:180-198`). The cheapest guard against the "response was the driven cells themselves" error annel0 made.
- [code] **A disconnected-graph control as an acceptance test**: sensory cells still spike, nothing downstream does (`docs/VALIDATION.md` checks 10 and 11). xhoxe2 uses the same control for its body.
- [code] **Readouts are named "circuit readout", never behaviour**: "[[MN9]]/DN rates are circuit readouts, not simulated physical movement" in the help text (`flybrain/session.py:31`). Our `feed: float 0..1 "Proboscis extension drive"` and `Evidence.VALIDATED` wording should keep that distinction.
- [code] One process owns one network because Brian2's RNG and codegen preferences are process-global; multi-brain use must be separate processes (`docs/ARCHITECTURE.md`). A constraint on any Brian2-backed reference backend of ours.
- [code] Every deviation from upstream is in one table with its reason ("Intentional adapter changes"). The format suits our `Model` presets.

---

## boltzmann-fly

What it is: a Deep Boltzmann Machine whose coupling mask is the MaleCNS mushroom-body wiring (PN 343, KC about 1,900, MBON 49, right hemisphere), trained on a simulated consumer-behaviour dataset. Not a simulator and not a controller. MIT. One seed, written up carefully.

Nothing for the simulation kernel or the API. Three reusable items:

### Details

- [code] **A second released edge file exists**: `connectome-weights-male-cns-v1.0-minconf-0.5-traced-only.feather` (`scripts/step0_extract_mb.py:35`). Its statistics: 25,563,197 rows, 124,025,046 synapses; annotation rows 211,577 of which `status == 'Traced'` 165,122 (`docs/step0_mb_stats.md:14-17`). **This explains the "165,122 neurons" in our doc 3.1**: it is the Traced-status count, not the effect of a contact-count cutoff. (The "10.5 million connections" figure in that sentence is not explained by anything here.)
- [code] Annotation values for the mushroom body: `class` in {`ALPN`, `Kenyon_Cell`, `MBON`, `DAN`}, `type` in {[[APL]], [[DPM]]}; APL and DPM have `class` NaN and `superclass` `cb_intrinsic` (`scripts/step0_extract_mb.py:4-8, 44-45`, `docs/step0_mb_stats.md:15`). Counts by `somaSide`: PN 343 L / 343 R, KC 2,019 / 2,045, MBON 48 / 49, DAN 170 / 170, APL 1 / 1, DPM 1 / 1 (`docs/step0_mb_stats.md:31-38`).
- [code] Sign with a fallback: `consensus_nt`, and when that is `unclear`, `celltype_predicted_nt`; [[acetylcholine]] +1, [[GABA]] and [[glutamate]] -1, else 0 (`scripts/step0_extract_mb.py:7-8, 167-172`). A fourth policy for unpredicted neurons, and a principled one: use the cell-type-level prediction before giving up.
- [code] At a 5-synapse threshold only 136 of 343 PNs (68 of 177 PN types) contact any Kenyon cell (`README.md:44`). A contact-count cutoff can disconnect an input population entirely; relevant if we ever offer a `min_contacts` option.

### Design ideas

- [code] **A degree-preserving control can pass for the wrong reason.** Their first feature assignment connected only 20 of 72 inputs; the degree-preserving rewiring preserved those zero out-degrees and so matched the real wiring exactly, while the Erdős–Rényi control did better than both (`README.md:44`). Controls should be run in pairs (degree-preserving and density-matched random), and input coverage should be reported for each.
- [code] With trained weights on top of a connectome mask, the real wiring and its degree-preserving rewiring are indistinguishable on prediction (visit AUC 0.712 both; raw-feature MLP 0.713) (`README.md:33-38`). One more instance of our section 5.4.

---

## lixiang1076--fly-brain

What it is: "Chat with a Fruit Fly Brain". A keyword-matching chat front end (Chinese/English) over the unmodified Shiu Brian2 model on FlyWire v783 (138,639 neurons), plus a hand-made neuron atlas and a manual "[[dopamine]] learning" weight editor. The `code/`, `main.py` and benchmark files have the same names and structure as eonsystemspbc/fly-brain and the README does not mention that origin; the repository's LICENSE says MIT while our doc records the Eon repository as GPL-2.0-or-later. Do not copy from it. One commit. Hobby quality.

### Missed

- [code] **Behaviours with no channel in our prototype, each mapped to named descending neurons**: mating acceptance (vpoDN), oviposition (oviDNa, oviDNa_b, oviDNb), mating rejection ([[DNp13]]), antennal grooming (aDN1), and smell (ORN population) and hearing/wind (Johnston's organ) as inputs (`neuron_atlas.json:51-122`). These are female-brain FlyWire readouts; MaleCNS will not have the female-specific ones, but the male courtship side (for example [[pIP1]], used by NullLabTests) is the analogous gap.
- [code] **Static path tracing as an explanation tool.** After each run a breadth-first search over the connectivity table reports, per hop up to 4, how many neurons are reachable and the five most common cell types; for each output group whether it is reachable, at which hop and with what summed weight; and for vpoDN the three strongest 3-hop paths ranked by bottleneck weight `min(w1, w2, w3)` (`fly_chat.py:194-397`). It distinguishes "not reachable" from "reachable but did not fire". Useful for `describe()` and for diagnosing a silent channel. (Implemented with `DataFrame.iterrows` over 15 million rows twice per query, so it is very slow as written.)
- [code] A persistent "memory" file of weight multipliers that survives sessions, with reset (`dopamine_learning.py:74-86, 188-196`). Engineered, not biological; but it is the only project in this batch with any state that outlives a run.

### Misunderstandings

- [code] **Left/right labels are inconsistent within one atlas.** My check against `flywire_annotations` (v783 `side` column): the IDs this repo calls `DNa01_right`, `DNa02_right` are annotated left and `DNa01_left`, `DNa02_left` are annotated right; `MN9_left` (720575940660219265) is annotated right and is the neuron Shiu's table calls MN9_r; while `vpoDN`, `oviDN`, [[DNp13]], `aDN1` and `P9_oDN1` labels agree with the annotation. FlyWire's historical left-right inversion (noted in the annel0 repository's `docs/targets/shiu-predictions.md:92-98`) makes this easy to get wrong. Our turn decoder is "[[DNa02]] left minus right": the side must come from one authoritative column per dataset, and the sign of the turn must be tested, not assumed.
- [code] **The "sweet" population is not Shiu's.** 23 IDs, of which 19 are in Shiu's 21 (my check); default drive 200 Hz against the paper's 100 Hz calibration point (`neuron_atlas.json:3-10`). [[MN9]] 80 and 60 Hz in the README example are 8 and 6 spikes in a 100 ms window.
- [code] **Behaviour "prediction" is a threshold on summed rates** with no baseline: score = sum of rates of the output neurons in a group; above 50 "strong", above 10 "moderate", else "weak" (`chat_with_fly.py:93-133`). The default run is a single 0.1 s trial from rest (`fly_chat.py:585-590`), so one spike reads as 10 Hz and as "moderate".
- [code] **Several "stimuli" drive the readout neurons directly**: `walk_forward` drives the two [[DNp09]] cells, `walk_backward` the four MDN, `turn` [[DNa01]]+[[DNa02]], `escape` the giant fibres, `groom` aDN1 (`neuron_atlas.json:19-58`), and those same IDs are the outputs (lines 96-111). "Let the fly walk" therefore reports the cells it just forced. (The `P9_oDN1` outputs are different cells, FlyWire type [[DNg97]], so forward walking is the one case that is a genuine one-hop readout.)
- [code] The learning claim in the README ("The fly has a mushroom body with dopamine-modulated plasticity ... it remembers") is a manual edit: `reward` multiplies and `punishment` scales by 0.3 a multiplier for **every pair (active KC, any MBON)**, clamped to [0.01, 10], applied to synapses that exist (`dopamine_learning.py:127-146, 199-226`). No [[dopamine]] neuron is simulated. The avoidance text shown in the README comes from `fast_learning.py`, which nothing imports.

### Details: the reproductive outputs and the courtship-song stimulus (the last commit)

- [code] Output neurons added, FlyWire v783 root IDs (`neuron_atlas.json:112-121`); FlyWire annotation types from my check in brackets:
  - vpoDN right 720575940613170498, left 720575940627496829 [cell_type DNp37, hemibrain_type vpoDN]: vaginal plate opening, "mating acceptance".
  - oviDNa right 720575940642312136, left 720575940627921182 [oviDNa_a]; oviDNa_b right 720575940646173748, left 720575940621257340 [oviDNa_b]; oviDNb right 720575940603980256, left 720575940641518733 [oviDNb]: oviposition.
  - [[DNp13]] left 720575940619486891, right 720575940625295339 [`DNp13`]: ovipositor extrusion, "mating rejection".
  All ten are present in the v783 completeness table and are annotated as cholinergic descending neurons (my check).
- [code] Stimulus `courtship_song`: 60 Johnston's-organ neuron IDs labelled "JO-C", default 250 Hz Poisson (`neuron_atlas.json:78-85`). My check of their FlyWire types: JO-CL 21, JO-CA1 11, JO-CA2 8, JO-CM 6, JO-B4_b 9, JO-B1_a 2, JO-EV1 2, one unclear; so 46 are JO-C subtypes and 11 are JO-B. 42 are left-side cells and 18 right, so the stimulus is lopsided. All 60 are in the v783 completeness table. 17 of the 60 are the same cells as the `hearing` stimulus's `JO_CA` group; 9 are in Shiu's JO-CE grooming list. The repo cites Wang et al. 2020/2021 for the output neurons (commit message) and gives no source for choosing JO-C as the song channel. Published work on fly hearing generally assigns sound and song to the JO-A and JO-B subgroups and wind/gravity to JO-C and JO-E (my knowledge, not from this repo), so this input is doubtful as a "song" channel; only its 11 JO-B cells belong to the subgroup usually associated with sound.
- [code] How driven: exactly as every other stimulus. The IDs become `exc` (or `exc2` if second in a combo) for upstream's `run_trial`: independent Poisson voltage kicks at `r_poi`, refractory period zero (`chat_with_fly.py:188-199, 217-226, 264-271`). There is no song waveform, pulse/sine structure or frequency content; "courtship song" is a constant-rate Poisson drive on 60 cells for 0.1 s.
- [code] How read: spikes of each output neuron over the run divided by duration; summed per behaviour (`vpoDN` to `mating_acceptance`, `oviDN*` to `oviposition`, [[DNp13]] to `mating_rejection`) and thresholded at 10 and 50 Hz (`chat_with_fly.py:107-133`).
- [code] Whether it works: no result is committed. The path tracer's own output strings anticipate failure: when vpoDN is reachable but silent it prints that the bottleneck weight is "not enough to drive vpoDN firing in the LIF model" and "this is exactly the problem connectome-constrained optimization is meant to solve", and the commit message gives the path as JO-C to SAD015 to vpoEN to vpoDN (`fly_chat.py:385-394`). So the evidence in the repository is that the pathway exists anatomically at 3 hops and the unmodified model does not carry activity along it.
- [code] Other populations in the atlas, with my type lookup: `vision_looming` 104 [[LC4]] (both sides), `smell_danger` 39 cells labelled "Or56a/geosmin", FlyWire type ORN_DA2 (38) + ORN_VA1d (1), `hearing` JO_EV 22 + JO_CA 17 (all left side), `taste_bitter` 42 IDs of types [[LB1a]] to [[LB1d]] (21 left, 21 right), `walk_forward` = [[DNp09]] pair, `groom` = aDN1 = FlyWire type DNg62.
- [code] Mushroom-body lists from annotations: KCg 2,490, KCab 1,643 (4,133), 96 MBON in 35 type entries, PAM 307, PPL 24 (`data/mushroom_body_neurons.json`, counted).
- [code] Speed: Brian2 CPU, 0.1 s of model time in 2.16 s simulation, 19.1 s including setup and build, real-time ratio 0.046 (`data/benchmark-results.csv`); hardware not stated (author's MacBook Air per the git author field).

### Design ideas

- [code] A single JSON catalog with `stimuli` (label, description, keywords, neuron IDs or named sub-groups, default frequency, expected behaviour) and `output_neurons` (id, function) (`neuron_atlas.json`). The shape is close to our port catalog; what it lacks is exactly what ours must have: dataset version, a source for each population, side taken from annotations, and a rule that a population may not be both driven and read.
- Avoid: hard-coded root IDs with no dataset version attached. One of its "sweet" IDs is absent from v630; several upstream IDs are absent from v783.
- Avoid: single short trial from rest with absolute-rate thresholds as a behaviour decoder.

---

## xhoxe2--fly-brain

What it is: "FLY//BRAIN", a static browser application (TypeScript, Vite, Three.js) that runs the full Shiu model on FlyWire v630 (127,400 neurons, 14,687,178 edges) on the CPU in a Web Worker, closed-loop with two authored body adapters: a proboscis that touches food, and a vertical "jump" body driven by the giant fibres in response to an approaching finger. No licence file at the top level (data notices only). One commit; careful about what is authored versus measured. Legacy MaleCNS material in the tree is a retired event-arrival animation, not a simulation (`docs/architecture.md:198-203`).

This is the only repository in this batch that closes a loop through a body, and the closest in shape to our prototype.

### Missed

- [code] **Body state feeding back into more than one sense.** Body height (from the escape body) moves both the mouth probe (taste contact) and the eyes (looming geometry), so a stationary finger produces looming input while the body falls (`src/embodiment.ts:109-131, 152-154`, `src/finger.ts:32-40, 94-100`). Our channels are independent; coupling through a shared body state is the user's job in our design, which is fine, but our SimRover examples do not exercise it.
- [code] **Deterministic input replay.** `advance(durationMs, drives, silenced, explicitInputs)` accepts a sorted list of `{step, index}` events that replaces Poisson sampling, on the absolute 0.1 ms grid (`src/neural.ts:15-19, 107-144, 200-217`). It is what makes exact comparison with Brian2 possible and is also a replay mechanism: record input events, replay them later. Our `Brain` has `drive` and `fire` only.
- [code] **Sub-tick remainder handling.** Both the kernel and the body adapter keep a fractional remainder across calls so any call duration is honoured exactly over time (`src/neural.ts:123-130`, `src/embodiment.ts:100-105`). Our `advance(ms)` just adds.
- [code] **Pause is a first-class state** distinct from reset; environment changes never reset the brain; reset reseeds (`README.md:17-29`, `src/embodiment.ts:71-79`).
- [code] **A disconnected-graph control for the body**: same sensory drive, all edges removed, assert zero motor output and zero movement; and a detached-actuator control: brain computes spikes, an isolated body receiving none must stay still (`tools/check-feeding.ts:183-200`, `tools/check-finger.ts` `motionPhase`). These are the embodied analogue of the rewiring control and are missing from our section 8.7.
- [code] **Contact as a sense gate**: taste rate is `concentration * contact * 200 Hz`, where contact is a 0..1 geometric overlap that depends on the actuator state (`src/embodiment.ts:109-112`, `src/feeding-geometry.ts:69-79`). Our `Taste` signal is a bare rate; a "contact" notion is what lets extension change the next input.

### Misunderstandings

- [code] **Tick 10 ms, not 20.** Feedback tick `FEEDBACK_MS = 10`, 100 kernel steps per tick; the body's mechanics are substepped at 1 ms inside the tick (`src/embodiment.ts:27`, `src/body.ts:46-48`). The worker is asked for 20 ms at a time (`src/main.ts:429-435`). For an escape reflex they judged even 10 ms bins too coarse to reproduce GF timing (`README.md:58-62`). Our single 20 ms tick may be too slow for event channels; consider letting event channels be evaluated per substep batch or at a shorter tick.
- [code] **Looming is driven as a Poisson rate, with a different formula and populations than ours.** Per eye, angular size `theta = 2*asin(r/d)`, expansion `e = max(0, d theta/dt)` in rad/s; [[LC4]] rate = `100 * min(1, e/0.8) * w` Hz; [[LPLC2]] rate = `100 * min(1, theta/0.8) * min(1, e/0.08) * w` Hz; `w` is a broad per-eye direction weight (`src/finger.ts:32-40, 94-100`). So here [[LC4]] codes expansion velocity and [[LPLC2]] codes size gated by expansion, citing Ache et al. 2019 (`public/dynamics/finger.json` `scientificSources`, `src/main.ts:91`). Our prototype (from Strandbeest) has [[LPLC2]] = 0.2 mV per degree of size, ungated, and [[LC4]] = 0.35 mV per deg/s. The [[LC4]] assignment agrees; **[[LPLC2]] differs: ungated size means a large stationary object drives [[LPLC2]] forever in our encoder**, whereas here a stationary object gives zero. Units differ too (Hz of Poisson input capped at 100 against mV capped at 30). For scale: 0.8 rad is 46 degrees, 0.8 rad/s is 46 deg/s, 0.08 rad/s is 4.6 deg/s.
- [code] **GF output is integrated, not treated as a single event**, and they note that "natural looming can evoke only one or two GF spikes, unlike the longer trains our approximate visual encoder can produce" (`src/main.ts:91`). Our doc 5.6 records "a looming stimulus drives the Giant Fiber to about 300 Hz" as something that works. In the animal the giant fibre fires once or twice; a sustained 300 Hz is a sign of an over-strong encoder or of the missing refractory/adaptation, not of success. An `escape` event should fire on the first spike or two and then be refractory at the channel level.
- [code] **Poisson targets at rate 0.** The looming groups are omitted from the drive list when their rate is 0 "preserving normal refractoriness" (`src/finger.ts:102-103`), but the 21 sugar and 21 bitter GRNs are always in the list, so they never have a refractory period even with no food (`src/embodiment.ts:60-66, 114`; kernel rule at `src/neural.ts:239-244`). Same upstream quirk as noted under drosophila-brain-mlx; here it is handled two different ways in one program.
- [code] FlyWire v630 has **104 [[LC4]] (54 left, 50 right) and 210 [[LPLC2]] (108, 102)** selected by exact `cell_type` or `hemibrain_type` and `side` (`public/dynamics/finger.json`, confirmed by my lookup). GF/[[DNp01]]: 720575940622838154 (left), 720575940632499757 (right).
- [code] After input stops, "residual neural and muscle activity also persists" (`README.md:55-56`), but the feeding check asserts [[MN9]] is silent in the last 500 ms of a second without contact (`tools/check-feeding.ts:167-176`). Consistent with rootcastleco: on FlyWire v630 the taste pathway shuts off.

### Details

Graph and kernel (`src/neural.ts`, `docs/architecture.md:28-80`):
- [code] Graph: upstream v630 files at a pinned revision, every row kept, packed losslessly as `LIF1`: `uint32 N, uint32 E, uint32[N+1] row offsets (by presynaptic cell), uint32[E] targets, float32[E] signed counts`; 118 MB uncompressed, 50.3 MB as 15 gzip chunks each with a SHA-256 of the decompressed bytes. 8,800,532 excitatory and 5,886,646 inhibitory connections (`README.md:105-111`).
- [code] Step: a port of the Brian2 schedule with the same semantics as drosophila-brain-mlx, including `g` frozen during refractoriness and synaptic and Poisson writes dropped at refractory targets (`src/neural.ts:149-223`, comment at 178-181). Coupling coefficient written as `(exp(-dt/20) - exp(-dt/5)) / 3` (line 39). Float64 state. Threshold strict. Reset last, discarding same-step input.
- [code] **Exact active set.** Only cells in an active list are updated. A cell leaves the list immediately if after the step `v == rest` and `g == 0` exactly (lines 224-232), and every 100 steps a scan removes cells for which one more update would leave both stored values bit-for-bit unchanged, provided they are not refractory or above threshold (lines 252-270). Any non-zero incoming write or input re-activates the cell (lines 192-195, 272-276). No epsilon and no pruning, so results are identical to the dense update; a test compares against an always-updated reference (`README.md:216-220`). This is the "lazy update" annel0 wanted and could not justify, done exactly. It is the technique in our doc 11.3 with a correctness argument attached.
- [code] Delays: a ring of 19 arrays of source indices; fired sources are sorted by index before queueing so accumulation order is deterministic (lines 60-63, 171-176). Refractory: last-spike step per neuron, `step - lastSpike < 22`, skipped for driven cells (lines 239-244). Silencing is checked at delivery, so it also removes already-queued spikes (lines 110, 183).
- [code] RNG: xorshift32, one Bernoulli draw per target per step with `p = rate * dt / 1000`; rates up to 10,000 Hz accepted (lines 208-216, 278-285, 293-298).
- [claim] Speed: a 60 s full-network CPU run took 71.96 s wall, about 0.83x real time, measured before the fixed-point skipping was added; in-browser throughput 0.1x to 0.5x with 0.5x requested; hardware not stated (`README.md:189-198`). Single-threaded JavaScript, float64. A useful lower bound for what a compiled single-thread kernel should beat on FlyWire with a sparse sensory drive.
- [code] Pacing when behind: the main thread accumulates a model-time budget `elapsed * rate` capped at 40 ms and sends a 20 ms `advance` only when the worker is idle and the budget is at least 20 ms (`src/main.ts:429-435`). Excess wall time is discarded, so the brain slows relative to the world, and the UI shows the actual speed. Requested speeds are 0.25x, 0.5x, 1x.

Encoders and decoders, all labelled "authored approximations":
- [code] Taste in: `sugar_rate = sugar * contact * 200 Hz` on Shiu's 21 sugar GRNs; `bitter_rate = bitter * contact * 200 Hz` on 21 bitter GRNs; `sugar`, `bitter` in 0..1 (`src/embodiment.ts:97-112`).
- [code] Feeding out: per [[MN9]] cell, `rate = spikes_in_tick * 1000/10`, exponential moving average with tau 120 ms; `m` = mean of the two; `activation = m / (m + 20)`; `extension` follows activation with tau 60 ms; joints `rostrum = -ext * pi/2`, `tip = ext * 2pi/3` (`src/embodiment.ts:28-29, 120-128`, `src/feeding-geometry.ts:27-30`). A saturating map with half-activation at 20 Hz: a concrete decoder for our `feed: float 0..1`.
- [code] Escape out: each side adds raw GF spike counts per 10 ms tick to an excitation reservoir decaying with tau 200 ms; `activation = 1 - exp(-3 * excitation)`; leg stroke follows `0.3 * activation` with an 8 ms lag; spring-damper ground contact with gravity 20, stiffness 1200, damping 140 descending and 28 ascending, in scene units; a takeoff is counted when the body leaves the ground with upward velocity (`src/body.ts:38-76`). The HUD shows a 120 ms smoothed rate, but the actuator uses raw counts (`src/finger.ts:106-113`).
- [code] Readout neurons are asserted never to be in any input list (`src/finger.ts:59-62`).
- [code] Worker protocol: `init{seed}`, `reset{seed}`, `advance{id, durationMs, environment}`; reply `frame{id, state, indices (transferable Uint32Array of neurons that spiked), computeMs}` (`src/brain.worker.ts:14-75`). State and sparse activity only; the graph never leaves the worker.

Section-5 problems: no noise, adaptation or graded cells are added ("No baseline noise, behavioral policy, or extra connections are introduced", `src/neural.ts:44-48`). The network is silent without input (asserted, `tools/check-finger.ts` baseline phase). Runaway is not observed in their checks on v630; they assert finite state and [[MN9]] silence after contact loss.

### Design ideas

- [code] **Three-way separation that matches ours and is enforced by tests**: environment (`FeedingEnvironment {sugar, bitter, foodDistance, finger}`), encoder (`FingerStimulus.advance(env, dtMs, bodyHeight) -> Drive[]`), brain (`SpikingBrain.advance(ms, drives) -> {counts}`), decoder/body (`EscapeBody.advance(spikes, ms) -> BodyState`), composed in `FeedingWorld.advance(durationMs, environment) -> FeedingState` (`src/embodiment.ts:40-155`). "The actuator receives neural output alone, never environment labels" is a comment at line 119 and an assertion in the checks. Worth adopting as a stated invariant of our decoders: a decoder's only input is spike counts.
- [code] **The returned state includes what the encoders actually applied** (`sensoryRates`, `contact`) and the smoothed motor rates next to the actuator value (`src/embodiment.ts:135-149`). Our `Actions` returns decoded values only; adding the applied drives per channel would make runs debuggable.
- [code] **Protocol files as data**: `feeding.json` and `finger.json` carry dataset version, exact IDs and dense indices, labels, the model parameters, provenance (repository, commit, licence, annotation release, file hash), the selection rule in words, the scientific sources with what each supports, and an `encoder.status` and `limits` list (`public/dynamics/finger.json`, `feeding.json`). This is a more complete version of our `Sense`/`Action` metadata and of the per-robot wiring file: a channel definition that can be verified offline (`prepare_finger.py --check` re-derives the IDs from pinned sources).
- [code] **Acceptance scripts that run the production adapters on the full graph through a scripted scenario without resets**: sugar, add bitter, remove bitter, move away; assert ordering of responses, continuity of the model clock, finiteness, and no cross-talk (feeding must not recruit GF; looming must not recruit [[MN9]]) (`tools/check-feeding.ts:140-176`, `tools/check-finger.ts`). The cross-talk assertions are a good pattern for a multi-channel toolkit.
- [code] Small-graph numerical parity against Brian2 (six fixtures, exact spike counts, 2e-10 mV) kept separate from behavioural checks, and both kept separate from rendering (`README.md:237-248`).
- Avoid: bypassing absent motor circuitry with an authored muscle model and presenting it as the connectome's output. They label it clearly; on MaleCNS the VNC is present but, per annel0, the GF to [[TTMn]] step does not transmit, so we would face the same choice.

---

## Across these repositories

**The Shiu tick is now pinned down, and reimplementations disagree on one point that moves results by about 20%.** Three kernels verified against Brian2 (drosophila-brain-mlx, xhoxe2, rootcastleco by construction) agree: exact linear update; `v` and `g` both frozen during the 2.2 ms refractory period; synaptic and Poisson input arriving at a refractory cell is dropped; strict `>` threshold; reset clears `g`; Poisson input is a 68.75 mV kick with zero refractory period for every listed target; 22 and 18 ticks. annel0's kernel and (by report) the Rust flyBrain engine instead let `g` accumulate during refractoriness. Section 4.2 of our doc should be rewritten from `engine_ref64.py`, which is the shortest correct statement of the model.

**Silencing is outgoing-only in every implementation that read the code**; the upstream README and our prototype docstring say "to and from".

**"Zero-rate input still removes refractoriness" is an upstream quirk every faithful port inherits**, handled three ways (always exempt listed targets; exempt only currently driven groups; omit zero-rate groups). A closed-loop toolkit must pick one deliberately, because attaching a sense should not change its neurons while it is silent.

**MaleCNS graph: one node set, at least four sign policies.** All three MaleCNS builders get 166,700 neurons from "superclass assigned" (with or without an explicit glia test) and 25,582,938 edges with no contact-count cutoff. They then differ: unpredicted and monoamine neurons excitatory (annel0, Shiu policy) with [[histamine]] inhibitory; outputs removed entirely, leaving 24,469,412 edges (drosophila-brain-mlx, flyBrain, mps-malecns); cell-type-level prediction as a fallback (boltzmann-fly); no signs at all (NullLabTests). The 165,122 figure in our doc is the `status == 'Traced'` count and there is a separate traced-only edge file (25,563,197 rows).

**Weight scale on MaleCNS is unresolved, and the disagreement is about the criterion.** 0.275 unmodified (drosophila-brain-mlx: feeding pathway works, VNC runs away); 0.30 to 0.32 (Strandbeest, [[MN9]] criterion); 0.075 (annel0, Kenyon-cell sparseness, later disowned by its authors in favour of 1.0 mV with inhibition x8, which also fails held-out targets). No project found one operating point that serves two circuits. A single `weight_mv` in `Model` is not enough; separate excitatory and inhibitory gain and per-class output gain are the minimum the evidence supports.

**The self-sustaining state is dataset- and stimulus-specific.** On FlyWire v630 at 0.275 mV, activity after a sugar stimulus dies within 0.7 s (rootcastleco, xhoxe2). On MaleCNS it persists: per trial and bistably, in abdominal VNC neuromeres after sweet taste, in the brain after an olfactory stimulus, not at all after water taste, [[LC4]] or giant-fibre drive (drosophila-brain-mlx); and as a "reverberating minority" of 1.7 to 11% of cells after a random kick (annel0). Readouts pooled over VNC motor neurons will inherit it; readouts on brain descending neurons after visual input may not.

**Nobody in this batch has adaptation, and only annel0 tried spontaneous activity (Gaussian noise) and graded neurons; both were negative or inconclusive.** NullLabTests gets a quiet idle by removing inhibition and normalising inputs, which is not transferable.

**Controls recur and so do their failure modes.** Degree-preserving rewiring appears in annel0, drosophila-brain-mlx and boltzmann-fly. Lessons: at an unchanged weight the null is simply dead on MaleCNS (annel0); matching activity is fragile; a degree-preserving null can tie for a trivial reason (boltzmann-fly); the pathway-specific version (does [[MN9]] fire?) is robust and matches Shiu's own published control. The disconnected-graph control (rootcastleco, xhoxe2) and the detached-actuator control (xhoxe2) are cheaper and directly relevant to a robot.

**Driven cells counted as response** is an error made or guarded against in four repositories (annel0 made it; lixiang's design has it built in; rootcastleco and xhoxe2 separate or forbid it). Our channel catalog should forbid a population being both driven and read, or at least flag it.

**Population naming.** MaleCNS selection works on `type` (exact or prefix), `instance` (`<type>_<L|R>`, the practical way to get a side), `superclass`, `class`, `somaNeuromere`, `exitNerve`, `fruDsx`, `dimorphism`; sensory cells often lack `somaSide` and coordinates. FlyWire projects use hard-coded root IDs, which silently go stale between v630 and v783 (one of Shiu's 21 sugar GRNs, MN9_l and TH-VUM are absent from v783). Type names do not separate taste modalities cleanly, "JO-CE" is not a literal type in either dataset, and one repository's left/right labels contradict the annotation table for [[DNa01]], [[DNa02]] and [[MN9]].

**Speed, same model at 0.1 ms.** FlyWire, sparse sensory drive: Brian2 0.05x (NumPy) to 0.48x (Cython, M4 Pro); single-thread JavaScript about 0.8x; Metal 2.65x (Rust) to 3.4x (MLX fused), M4 Pro. MaleCNS: RTX 3060 2.4x without delays and 1.4x with; M4 Pro Metal 0.86x under a hub drive; CPU torch 0.27 to 0.41x on a Ryzen 5700G. Every fast kernel is CSR by source with spike-driven propagation; the remaining cost is the dense per-neuron state update, and xhoxe2's exact active set is the only implementation that removes it without changing results. Integer contact-count accumulation (drosophila-brain-mlx) is the only approach that is deterministic under parallel scatter.

**Disagreements worth resolving before we build:** refractory input gate (drop versus accumulate); sign policy for unpredicted neurons; whether [[LPLC2]] should be gated by expansion; whether the FlyWire licence is CC-BY or non-commercial; whether `receptorType` in MaleCNS is empty; and whether the published Shiu rates are a v630 or v783 target (they are v630).
