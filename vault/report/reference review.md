Date: 2026-11-13. Working document. It compares the 48 repositories in `.local/reference/` with the API prototype (`drosophila/prototype/core.py`, `registration.py`) and with [[research and design|research-and-design.md]] (called "the research doc" below).

## Contents

1. [How this was done and how far to trust it](#1-how-this-was-done-and-how-far-to-trust-it)
2. [Summary: the findings that change the design](#2-summary-the-findings-that-change-the-design)
3. [Misunderstandings to correct](#3-misunderstandings-to-correct)
4. [What the prototype is missing](#4-what-the-prototype-is-missing)
5. [Reference details](#5-reference-details)
6. [Design improvements](#6-design-improvements)
7. [Questions to settle by experiment](#7-questions-to-settle-by-experiment)
8. [Repository index](#8-repository-index)

---

## 1. How this was done and how far to trust it

- Eight reviewers each read the code of one batch of repositories. Nothing in the repositories was built or run.
- Their full reports, with `path:line` evidence for every finding, are in [reference-review/](reference-review/) (files A to H, about 80,000 words). This document is the synthesis.
- Evidence levels used below:
  - **Checked**: I confirmed it myself in the source, or a reviewer computed it from our own cached MaleCNS files in `~/.drosophila/`.
  - **Code**: a reviewer read the code that does it.
  - **Reported**: a number the project measured and wrote down. Nobody here reran it. Most of these projects are hobby projects and many are largely AI-written.
- I confirmed these directly: the Shiu equations in `Drosophila_brain_model/model.py`, the readout gate in `closed-loop-fly`, the forward and turn neuron sets in `Lulzx--fly-brain`, the sign table in `flyverse-core`, the Brian2 probe notes in `fly-craftax`, the refractory rule in `doomfly`, and the [[DNp09]] function label in `2025malecns`.

---

## 2. Summary: the findings that change the design

1. **The model equations in the research doc are incomplete.** The synaptic variable is also frozen while a neuron is refractory and is reset to zero on every spike. Poisson input is a 68.75 mV jump in voltage, not a rate applied to the synapse. Silencing cuts outgoing connections only. (Checked. Section 3.1.)
2. **Three of the prototype's population selectors match nothing in MaleCNS** (`LC10c`, `JO-CE`, `superclass = motor`), and [[LLPC1]] has 285 cells, not 72. Exact selectors and counts for every population, including the ones that were free text, are in section 3.3. (Checked against the annotation file.)
3. **`Brain.inputs` holds one value per population, so channels that share a population overwrite each other.** `camera`, `looming` and the example `RANGE` channel all write [[LPLC2]] and [[LC4]]. (Checked in our code. Section 3.2.)
4. **Throttle from leg motor pools reads the nerve cord's own background activity, not a walking command.** Three projects measured this independently. Forward drive should come from descending neurons. (Section 3.6.)
5. **[[DNp09]] is a poor forward neuron.** It stayed silent in two MaleCNS projects, the MaleCNS authors label it "defensive responses, forwards turning, halting", and the Eon project uses it as an input. The neurons labelled plain "walking" are [[DNg100]] and [[DNg97]]. (Section 3.6.)
6. **A rest-subtracted left-minus-right turn readout turns silence into a turn command.** One project retracted two headline results because of it. The decoder must fade its output when the neurons it reads go quiet. (Checked. Section 3.6.)
7. **Driving Johnston's organ cells, which is how the prototype encodes tilt, drives the antennal grooming circuit.** This is the pathway Shiu validated those cells on. (Section 3.7.)
8. **The escape event needs a real detector.** The Giant Fiber is not silent outside escapes in every model, sustained 300 Hz firing is an artefact of a strong encoder, and every project that works adds a threshold, a refractory period and a lock-out. (Section 3.6.)
9. **The weight scale for MaleCNS is unresolved, with a fourfold spread** (0.075 to 0.32 mV) between projects that each refitted it. MaleCNS has 1.9 times as many input contacts per neuron as the graph the 0.275 mV value was fitted on. A single `weight_mv` is not enough. (Section 3.5.)
10. **No project shows the real wiring beating a control on a task that needs more than a short direct pathway.** Sugar to [[MN9]], looming cells to the Giant Fiber, HS cells to [[DNa02]] and leg touch to same-side legs survive controls. Photoreceptor-level vision, gait rhythm and learned behaviour do not. (Sections 3.8 and 3.9.)
11. **One existing project, `flyverse-core`, has the same goal as this one** (MaleCNS brain and nerve cord, typed senses, motor readouts, MIT) and was not in the research doc. It is the main comparison project. (Section 6.)
12. **The prototype has no reset, warm-up, checkpoint, recording, timed stimulus, or policy for a slow brain.** Nearly every closed-loop project has these. (Section 4.)

---

## 3. Misunderstandings to correct

### 3.1 The model equations (research doc section 4.2)

The Shiu source (checked, `Drosophila_brain_model/model.py:15-55, 85-105, 160-185`):

```
dv/dt = (v_0 - v + g) / t_mbr     (unless refractory)
dg/dt = -g / tau                  (unless refractory)
threshold: v > v_th               (strict)
reset:     v = v_rst; g = 0 mV
synapse:   on_pre 'g += w', delay 1.8 ms, w = signed contact count * 0.275 mV
Poisson:   PoissonInput(target_var='v', weight = 0.275 mV * 250 = 68.75 mV); target's refractory period set to 0
silence:   weights of all synapses FROM the neuron set to 0
integration: exact ('linear'), not Euler
```

What the research doc got wrong or left out:

| Research doc says | The source has |
|---|---|
| Only `v` is held while refractory | `g` is frozen too: it does not decay |
| A spike resets `v` | A spike resets `v` and sets `g` to 0 |
| Poisson input at a rate, or a steady current | Each Poisson event adds 68.75 mV to `v`, enough to force a spike. There is no current injection in Shiu at all |
| Silencing zeroes connections to and from a neuron | Outgoing only. The neuron still integrates and spikes (the Shiu README says "to and from"; the code produced the published results) |
| Weight 0.275 mV per contact | Correct, but it is a jump in `g`, not a voltage. One contact peaks at 0.043 mV at the membrane, 9 ms after arrival |

One point is disputed and needs a test:

- **Input that arrives at a refractory neuron.** Three projects tested their kernels against Brian2 and found the input is dropped: `doomfly` (a 4-neuron oracle test), `fly-craftax` (a direct probe) and `drosophila-brain-mlx` (spike-for-spike identity on an 800-neuron network). Two reviewers read the source the other way (held, then released) without running Brian2. I am treating "dropped" as correct because it is the measured result.
- It matters: `drosophila-brain-mlx` measured 13,594 spikes with the input dropped and 16,382 with it accumulated, on the same stimulus.
- Kernels that accumulate instead: `flybrain` (annel0), `barfly`, `fly-brain-minecraft`, `Lulzx--fly-brain`, `flyverse-core`. Their rates are not Shiu's.

The shortest correct statement of one step is `drosophila-brain-mlx/src/lif/engine_ref64.py` (76 lines): decrement the refractory counter; update non-refractory cells exactly; test threshold; deliver spikes from 18 steps ago and Poisson events to non-refractory cells only; reset cells that spiked. The counts are 22 steps refractory and 18 steps delay.

Two consequences for our API:

- **A Poisson target loses its refractory period even at 0 Hz.** In Shiu's code, registering a population as an input changes its dynamics whether or not it is being driven. A sense that is attached but silent should not alter its neurons. Reimplementations handle this three ways; we must pick one deliberately.
- **A requested rate is not always the delivered rate.** With the refractory period left on, a requested 100 Hz delivers 82 Hz. This is the "17% low" remark in the research doc.

### 3.2 What `drive` and `fire` mean

- **`fire(population, hz)`** corresponds to Shiu's Poisson input: the population itself spikes at about `hz`. The docstring ("hold Poisson input at a rate") should say so.
- **`drive(population, mv)`** has no Shiu counterpart. It comes from `doomfly`, where it is a constant term inside the leak, so `mv` is the steady depolarisation the cell would settle at.
  - Under that definition nothing fires at 7 mV or below, because threshold is exactly 7 mV above rest and there is no noise.
  - Above it, an isolated cell fires at `1 / (2.2 ms + 20 ms * ln(I / (I - 7)))`: 15 mV gives about 68 Hz, 30 mV about 133 Hz.
  - The prototype's `UNCALIBRATED = 1.0` gains would produce no spikes at all.
  - The looming gain copied from Strandbeest, 0.2 mV per degree, gives nothing below 35 degrees of angular size.
  - `fly-craftax` hit the trap of adding a bias per step: the same number means a different current at a different step size. `drive` must be defined in steady-state millivolts.
- **Two channels on one population** (checked in our code): `Brain.inputs[(population, side)]` is overwritten by the last writer. In `demo_decorators` the `RANGE` channel resets the camera's looming drive to zero on every tick. `flyverse-core`'s rule: injected currents add, Poisson rates combine by maximum, and two modules writing the same cells is an error when they are attached.
- **Which to prefer.** `closed-loop-fly` argues for current in a closed loop: Poisson forcing is a rate clamp, while a current leaves the cell free to respond to the network, and input-on against input-off is a clean comparison. Shiu's validation needs Poisson. The catalog should allow either per channel.

### 3.3 Population selectors

All counts are from the MaleCNS v1.0 annotation file (checked). Counts in brackets are left / right.

| Prototype population | As written | Correct MaleCNS selector | Count |
|---|---|---|---|
| T4a-d, T5a-d | `type in (T4a, T5a)` etc. | same | T4: 1,684 / 1,690 / 1,778 / 1,709. T5: 1,664 / 1,715 / 1,720 / 1,620 |
| [[LLPC1]] | count 72 | `type == 'LLPC1'` | **285** (143 / 142) |
| [[LPLC2]] | | `type == 'LPLC2'` | 185 (94 / 91) |
| [[LC4]] | | `type == 'LC4'` | 126 (**71 / 55**) |
| LC9 | | `type == 'LC9'` | 219 (104 / 115) |
| LC10c/d | `type in (LC10c, LC10d)` | **`LC10c` does not exist.** `type in ('LC10c-1', 'LC10c-2', 'LC10d')` | 130 + 125 + 214 |
| JO-CE | free text | **No such type.** `class == 'mechanosensory' and subclass == 'wind_gravity'` | 475 (by type name `^JO-(C\|E)`: 335) |
| leg chordotonal | "femoral chordotonal organ afferents" | `class == 'mechanosensory_proprioceptive' and subclass == 'chordotonal organ' and entryNerve in ('ProLN', 'MesoLN', 'MetaLN')` | 392 (front 36, middle 163, hind 193) |
| sugar GRN | free text, 34 | `subclass == 'labellar bristle' and type in ('LB3b', 'LB3c')` | 11 + 23 = 34 |
| water GRN | free text, 17 | `type == 'LB3a'` | 17 |
| high-salt GRN | free text, 26 | `type == 'LB3d'` | 26 |
| bitter GRN | free text, 38 | `type in ('LB1a', 'LB1b', 'LB1c', 'LB1d')` | 38 |
| [[DNa02]], [[DNp09]], [[MN9]], Giant Fiber | `type = ...` | same ([[DNp01]] for the Giant Fiber) | 2 each |
| MDN | | `type == 'MDN'` | **4** (2 / 2) |
| leg motor pools | free text | `superclass == 'vnc_motor' and subclass in ('fl', 'ml', 'hl')` | 135 + 116 + 130 = 381 |
| motor neurons | `superclass = motor` | **No such superclass.** `superclass in ('vnc_motor', 'cb_motor')` | 708 + 107 = 815 |

Notes on selection:

- **[[LLPC1]].** The Strandbeest write-up says "72 [[LLPC1]] cells here". The type has 285; 72 may be a subset with a direct connection to [[DNa02]], which I could not confirm.
- **Side.** Use `somaSide`, and fall back to `rootSide` for sensory cells, whose somata are outside the volume. [[LC4]] has `somaSide` only; sensory afferents have `rootSide` only. Only 136 of the 166,700 neurons have neither. The `instance` column (`DNa02_L`) is a practical shortcut.
- **Left and right populations are unequal.** [[LC4]] is 71 / 55. Mapped R1-R6 photoreceptors are 1,107 / 2,228 (reported by `doomfly`). Johnston's organ is poorly typed on the right (92 of 96 `JO-unclear` cells). Front-leg chordotonal cells are few. Driving "all cells on a side" at one rate injects unequal input, which is a candidate cause of the turn bias several projects report.
- **Taste modality is not annotated in MaleCNS.** The type-to-tastant mapping comes from FlyWire's `cell_sub_class` (sugar = [[LB3c]], sugar/low salt = [[LB3b]], water = [[LB3a]], high salt = [[LB3d]], bitter = LB1a-d). It is an approximation: Shiu's own 21 "sugar" neurons are, by today's typing, 9 sugar, 5 high-salt, 4 "putative attractive" and 2 sugar/low-salt cells. The `doomfly` lineage uses [[LB3c]] alone (23 cells).
- **"Femoral chordotonal" mixes three kinds of cell**: position (claw), movement (hook) and vibration (club). MaleCNS marks these only in `synonyms`, for 33 cells. For a "leg speed" signal the movement types ([[SNpp39]], [[SNpp41]]) are the faithful choice.
- **Names differ between datasets.** [[MN9]] is `CB0701` in FlyWire. A motor neuron's superclass is `motor` in FlyWire and `vnc_motor` / `cb_motor` in MaleCNS. Side values are `left` / `right` against `L` / `R`. A population needs one selector per dataset and a pinned annotation version.
- **FlyWire left and right are inverted in older labels.** Every left/right-labelled neuron in the Shiu and Eon notebooks has the opposite `side` in `flywire_annotations` (the volume was imaged mirror-flipped). Any published left-minus-right result on FlyWire must be checked for its convention.
- **Selectors that match nothing fail silently unless we make them fail loudly.** `snedea--flybrain` ended with 31 of 63 groups empty and a fly that never moved. `FlyPong`'s regex dropped all R1-R6 photoreceptors and nobody noticed. `Lulzx--fly-brain` lists `DNg12`, which is split into `DNg12_a..h`, and gets zero cells.

### 3.4 Graph build policy (research doc section 3.1)

"MaleCNS v1.0" is at least five different node sets:

| Rule | Neurons | Used by |
|---|---|---|
| `superclass` set (glia never have one) | 166,700 | `doomfly`, `flybrain`, `drosophila-brain-mlx`, `neurocraft-fly-public`, Strandbeest |
| `status == 'Traced'` | 165,122 | `Lulzx--fly-brain`, `flyhard`, `fly-self-driving` |
| Traced plus all photoreceptors | 167,106 | `flyverse-core` |
| `type` set | 164,506 | `Jhongdlp--FlyBrain` |
| neuPrint `:Neuron` | 176,422 | `fly-brain-minecraft`, `fly-brain-drone` |

- The 166,700 / 25,582,938 / 124,177,617 graph is: both ends have a superclass, every edge kept, self-connections kept (checked from the flat files).
- The research doc's guess about the 165,122-neuron graph is confirmed: Traced neurons, edges of 3 or more contacts, 10.5 million edges.
- 40% of connections are a single contact. Keeping 5 or more keeps 24% of connections and 72% of contacts. The MaleCNS authors' own analysis notebook thresholds at 5.
- `price-of-thought` shows graph conclusions flipping with the threshold. The threshold is part of the model and `Brain(dataset=...)` must name it.
- Dropping the outputs of neurons with no fast transmitter leaves 24,469,412 edges, which is why some projects quote that number.

### 3.5 Sign and weight

**Sign policy** (research doc section 4.3 presents one policy; at least five are in use):

| Transmitter | Shiu (reconstructed from the file) | Others |
|---|---|---|
| [[acetylcholine\|Acetylcholine]] | +1 | +1 everywhere |
| [[GABA]], [[glutamate]] | -1 | -1 nearly everywhere |
| [[histamine\|Histamine]] | no such class in FlyWire predictions, so +1 | -1 in every MaleCNS project that names it |
| [[dopamine\|Dopamine]], [[serotonin]], [[octopamine]] | +1 | 0 in `flyverse-core`, `Jhongdlp--FlyBrain`, `flyfear`, `desktop-fly`; a slow trace with no fast effect in `fly-wirehead` |
| No prediction | +1 (but those FlyWire neurons have no outputs) | +1, 0, edge dropped, or a class-based guess |

- **On MaleCNS these choices are real.** 3,177 kept neurons have no usable prediction, including 477 [[TmY14]] cells and 390 motor neurons. 7,891 are histaminergic (mainly photoreceptors) and would be excitatory under Shiu's literal rule, which is the wrong sign.
- **Reported effects.** Unknown-as-excitatory gave `flyverse-core` "a 300 Hz runaway" of the central brain and spread odour activity across the antennal lobe in `Lulzx--fly-brain`. Setting monoamines to 0 changed [[DNa02]]'s resting rate sixfold in `closed-loop-fly`. Driving [[dopamine]] neurons as fast excitation cut feeding from 28 to 2.5 Hz in `barfly`.
- **Use `consensus_nt`, not `predicted_nt`.** They differ for 20,126 neurons. Kenyon cells are predicted [[dopamine]] but consensus [[acetylcholine]].
- **The `Model.strandbeest()` overrides are deviations from the published consensus.** [[lLN1_bc]] (30 cells) is [[acetylcholine]] in `consensus_nt`. `Lulzx--fly-brain` keeps it excitatory and says it is cholinergic by ground truth. The override may still be useful, but it must be labelled as an override.
- `Model.sign_overrides` cannot express "0", a transmitter-level table, or an override keyed by a pre- and post-type pair (`fly-wirehead` needs one).

**Weight scale** (research doc section 5.3 gives 0.30 to 0.32 mV for MaleCNS):

| Project | Value on MaleCNS | Criterion |
|---|---|---|
| Strandbeest | 0.30 to 0.32 mV | [[MN9]] at 80% of its maximum under sugar |
| `doomfly`, `drosophila-brain-mlx` | 0.275 mV | not refitted |
| `fly-brain-minecraft` | 0.179 mV; runaway at 0.206 | Kenyon cells quiet, no runaway (graph thresholded at 5) |
| `Jhongdlp--FlyBrain` | plateau at 0.07 to 0.21 mV; response already falling at 0.35 | Giant Fiber response against a matched control (graph thresholded at 5) |
| `flybrain` (annel0) | 0.075 mV, later disowned | Kenyon cell sparseness |

- MaleCNS has 745 input contacts per neuron; Shiu's FlyWire graph has 393 (checked from the files). The same weight delivers nearly twice the charge. That points toward lowering or normalising the weight, so the Strandbeest increase is the outlier.
- `flybrain` ran two parameter fits and found no single setting that serves two circuits. Its 5 by 5 sweep of time constants never satisfied the escape pathway and the mushroom body together.
- `barfly` measured how fragile the validated pathway is on FlyWire: scaling inhibitory weights by 1.25 cut the feeding response by a third, and by 2.0 abolished it.
- The minimum the evidence supports in `Model` is separate excitatory and inhibitory gains and a per-class output gain.

### 3.6 Motor readouts

**Throttle from leg motor pools.** The prototype's `WALK` reads "throttle from the leg motor pools".

- `Lulzx--fly-brain`: the 350 motor neurons that drive no muscle in its body fire as fast (21.4 Hz) as the ones that do (21.9 Hz); one motor pool takes 90% of its drive from cord interneurons; a whole-leg mean cancels flexors against extensors. (Reported.)
- `Jhongdlp--FlyBrain`: switching the walking neuron [[DNg100]] on or off left leg motor activity unchanged at 46 spikes per tick. (Reported.)
- `drosophila-brain-mlx`: on MaleCNS at Shiu's values, activity after a sweet stimulus concentrates in abdominal nerve-cord segments and persists in 25 of 30 trials. A pooled motor readout inherits that. (Reported.)
- If motor neurons are read at all, the wiring-specific quantity is the flexor-minus-extensor difference at one joint, each side divided by its own cell count, integrated over at least 50 ms. `Lulzx--fly-brain` and `webgpu-fly` reached this independently.

**Forward.**

- [[DNp09]] never fired under visual input in `doomfly` or `fly-craftax`.
- The MaleCNS authors' function table labels [[DNp09]] "defensive responses, forwards turning, halting" and labels [[DNg100]] and [[DNg97]] "walking" (checked).
- Sets in use: [[DNg100]], [[DNg97]], [[DNp09]] at weight 1 with visually driven neurons down-weighted (`Lulzx--fly-brain`); [[DNp09]], [[DNg100]], [[DNg97]] (Xenova's controller); [[DNp09]], [[DNa01]], DNa03, DNb01, DNa04 (`flyverse-core`); oDN1, which is [[DNg97]] (Eon).
- `fly-brain-minecraft` found no clear forward or steering signal on MaleCNS ("a diffuse ~9 Hz mean" across descending neurons) and supplies approach to food by a hand-built reflex layer.

**Turn.**

- [[DNa02]] left minus right is the common choice, often with [[DNa01]] added (several projects) and DNa11 or [[DNg13]].
- **Standing bias.** [[DNa02]] fires unequally at rest or under symmetric input in at least six reports, on both datasets: 17.5 / 6.5 Hz under symmetric input on FlyWire with Shiu's own code; 9.4 / 5.7 Hz at rest (`gnat`); 13.2 / 12.3 Hz (`closed-loop-fly`); a right bias in `Lulzx--fly-brain` and a left bias in Strandbeest. Every working project removes it with a slow baseline (4 to 8 s) or a start-up calibration.
- **The silent-pair artefact** (checked, `closed-loop-fly/src/motor/readout.js:98-115`). After rest is subtracted, two silent neurons read as `-(restL - restR)`, a fixed turn command. That project's "halteres cut drift 30 times" and "vision matters" results both rode on it. Its fix scales the command by `min(1, (L + R) / (restL + restR))`.
- **What drives [[DNa02]].** There is no direct T4/T5 to [[DNa02]] connection (`fly-brain-drone`, `FlyPong`). The lobula-plate tangential cells HSE, HSN and HSS (6 cells) reach it directly; driving three of them moved [[DNa02]] from 3 / 7 Hz to 24 / 14 Hz in `closed-loop-fly`. HS is not in our catalog.
- **Sign.** All projects agree the right-side neuron turns the fly right, which matches the prototype. But `fly-brain-drone` ran four phases of demos with the yaw sign wrong, and `Fly-Brain-AI` is inconsistent internally. The convention needs an executable test, not a comment.
- With two cells and a 20 ms window, one spike is 25 Hz. A per-tick rate is a decision on single spikes.

**Reverse.** MDN fires at a diffuse 13 Hz under strong sensory input (`fly-brain-minecraft`), spuriously on one side (`Jhongdlp--FlyBrain`), and is driven by [[LC4]] alone on FlyWire (Shiu's code via the Eon notebook). Thresholds in use are 15 to 25 Hz with a persistence window, which supports the research doc's rule.

**Escape.**

- In `flyverse-core` the smoothed Giant Fiber rate reaches 13 to 22 Hz in ordinary walking, so the threshold is 33 Hz plus a 1 s refractory period.
- In `Lulzx--fly-brain` a loom gives about 2 spikes per cell; the detector is "at least 4 spikes in 50 ms".
- `xhoxe2--fly-brain` notes that a real loom evokes one or two Giant Fiber spikes, so the 300 Hz the research doc lists under "what does work" is a sign of an over-strong encoder.
- With a real eye model in front, `Jhongdlp--FlyBrain` found the Giant Fiber fired for receding objects and stayed silent for looming ones. The clean response is a property of injecting [[LC4]] and [[LPLC2]] directly while the rest of the optic lobe is silent.
- The Giant Fiber carries no direction. Projects that give escape a direction take it from [[LPLC2]] or [[LC4]], left against right.
- Giant Fiber to the jump motor neuron [[TTMn]] cannot fire under Shiu's parameters (`flybrain`: 3.0 mV peak against a 7 mV gap; the real connection is largely electrical). Reading [[DNp01]] itself is right; `body_map` will not show the jump.
- `rate()` over the last `advance` cannot express "4 spikes in 50 ms" at a 20 ms tick.

**Feed.** [[MN9]] works on both datasets but is one-sided on MaleCNS (53 Hz left, 0.2 Hz right in `drosophila-brain-mlx`; 142 and 37 Hz in Strandbeest). `barfly` reads all 24 proboscis motor neurons instead. The scale depends on the preset: `flyverse-core` gets 123.5 Hz under plain Shiu rules and 4.6 Hz under its own stabilised defaults.

### 3.7 Senses

**Tilt on Johnston's organ.**

- Shiu's paper drives these cells (JON-CE) to trigger antennal grooming. `fly-brain-minecraft` measured the grooming descending neurons at 130 to 210 Hz when they are driven and hard-wired its own tilt input to zero.
- `Lulzx--fly-brain` reports that wind on the antennae drives the backward-walking neuron.
- JO-C and JO-E are separate populations with opposite preferred directions in `flyverse-core`; the prototype merges them and loses the sign of pitch.
- No reviewed project feeds tilt into these cells successfully. Keep the channel as "proposed" and expect grooming as a side effect.

**Leg speed on chordotonal cells.**

- `flyverse-core`: driving proprioceptors moved unrelated checks by 37 to 81% ([[MN9]] from 10.9 to 4.2 Hz).
- `Lulzx--fly-brain`: before it scaled self-generated touch down by 85% during stepping, "walking became self-sustaining at full speed with constant turning".
- Feeding a gyroscope into haltere cells produced a runaway spin in `closed-loop-fly`, as it did for Strandbeest. Two reports now.
- The prototype has no place for "subtract what my own movement predicts". See section 4.

**Looming.**

- The prototype's `_encode_looming` sends size to [[LPLC2]] without checking for expansion. Through the camera encoder that is safe, because size is measured on an expanding patch. Through a direct `looming` push or the `RANGE` channel, a large stationary object drives [[LPLC2]] indefinitely.
- `neurocraft-fly-public` hit exactly this: its fly ended "wedged in a top corner" facing a wall. Its fix drives only on the rise above a leaky mean, initialised to the first sample.
- `xhoxe2--fly-brain` gates [[LPLC2]] by expansion: `rate = 100 Hz * min(1, size / 0.8 rad) * min(1, expansion / 0.08 rad/s)`.
- [[LPLC2]] is the cleaner port. Self-motion leaks in through [[LC4]] (`Lulzx--fly-brain`), and [[LC4]] was not looming-selective behind an eye model (`Jhongdlp--FlyBrain`).
- A linear model to cancel self-motion from the loom pathway failed in `Lulzx--fly-brain`; it still needs an escape veto.

**Optic flow.**

- T4 and T5 are graded cells in the fly. Injecting there is an engineering choice, which the catalog should say.
- The optic-flow-to-turn loop is contaminated by the robot's own forward motion. `flyverse-core` ships its stabilising term at gain zero for that reason.
- A banked eye locked `closed-loop-fly` into a spin. De-rotate the camera in roll before computing flow.

**Photoreceptor-level vision** (research doc section 5.1) is confirmed dead by six more projects. `fly-brain-minecraft` gives the mechanism: L1 is glutamatergic, so under the sign policy it can only inhibit, and a silent cell cannot be inhibited further. The tonic lamina current that projects add to compensate then becomes the main source of downstream activity: in `doomfly` a black screen scored more kills than live vision.

- The MaleCNS retina is also incomplete: 3,377 R1-R6 cells against 8,452 in FlyWire, and only 561 usable columns by `Jhongdlp--FlyBrain`'s count.
- The eye has 892 right and 879 left columns in MaleCNS. The "721 per eye" in the research doc is the lattice size of FlyGym and flyvis, not the animal's.
- MaleCNS gives column indices (`assignedOlHex1`, `assignedOlHex2`) for 12 to 15 medulla cell types only. T4, T5, photoreceptors, [[LPLC2]] and [[LC4]] have none. No repository maps a column to a viewing direction.

**Small target.** Agreement, and worse than the prototype says: `flyverse-core` measures essentially no response.

**Taste.** Sugar and bitter together silence [[MN9]] (two projects). `fly-craftax` failed the sugar validation by driving all 165 labellar cells. Our `Taste` has no place for the low-salt and amino-acid classes FlyWire now annotates.

### 3.8 Resting state and runaway (research doc section 5.2)

- **The self-sustaining state is specific to dataset and stimulus.** On FlyWire with unmodified Shiu parameters, activity dies within a second of a sugar stimulus (`barfly`, `rootcastleco--fly-brain`, `xhoxe2--fly-brain`). On MaleCNS it persists, per trial, in particular places: abdominal nerve cord after sweet taste, the brain after an odour, nowhere after water taste, [[LC4]] or Giant Fiber drive (`drosophila-brain-mlx`).
- **It can take seconds to appear.** `Jhongdlp--FlyBrain`'s network "switches itself on" a few seconds into a run. `flybrain` finds the network needs 2 to 3 s to settle after reset. Tests on a newly reset network do not show steady operation.
- **Adaptation is not a fix.** Four projects found that it either leaves the storms or kills the response: `Lulzx--fly-brain` (kills sugar to [[MN9]]; its fit turned it off), `closed-loop-fly` ("no strength that does both jobs"), `fly-brain-minecraft` (kills the projection-neuron response), and Strandbeest's own factor of three. `Model.adaptation` should not be presented as a remedy.
- **Other fixes tried and rejected**: global short-term depression (blocked every descending command), in-degree normalisation (silenced [[MN9]] and the Giant Fiber), graded local neurons (abolished odour selectivity), a sub-threshold background bias (does nothing in a noiseless model).
- **Fixes in use, all with a cost**: conductance-based synapses and a 6-contact minimum (`Lulzx--fly-brain`); a lower weight; a per-type Kenyon cell correction (three other projects, with thresholds 14 to 28 mV above rest against Strandbeest's 21.5 mV); `flyverse-core`'s ten additions, which cut the sugar response by a factor of 27.
- **`Lulzx--fly-brain`'s behaviour module** is not a resting-state fix. It is a scripted state machine that decides when to walk and injects conductance into descending neurons. With all such additions off, that project's own behaviour score falls from 0.62 to 0.12.

### 3.9 Controls (research doc sections 5.4 and 8.7)

- **A rewired graph at the same weight proves little.** On MaleCNS it is simply dead (`flybrain`), so the real graph trivially "does more". Matching activity needs a different weight and is fragile.
- **A rewired graph can also tie.** `neuroterrarium` got identical results from the real circuit and five rewirings on a short pulse. `fly-craftax` and `fly-self-driving` found shuffled graphs matching the real one on their tasks.
- **The pathway-specific version works.** Does [[MN9]] fire under sugar? Yes on the real graph, zero on five shuffles (`drosophila-brain-mlx`), matching Shiu's published control.
- **Cheaper and more diagnostic controls** that the research doc does not list:
  - Input ablations: blank input, frozen input, inputs disconnected (`doomfly`, `fly-craftax`).
  - Recurrence off: spikes are counted but never delivered (`closed-loop-fly`).
  - All edges removed, same drive: motor output must be zero (`xhoxe2--fly-brain`).
  - Actuator detached: the body must stay still.
  - Crossed sides: left sensor into right neurons (`Jhongdlp--FlyBrain`).
  - Same number of events at random times (`Jhongdlp--FlyBrain`).
  - An open-loop baseline matched to the action mix (`fly-craftax`, where it beat the trained readout).
  - The trivial rule, such as `if looming > threshold`. Nobody has run this comparison.
- **Hollow controls exist.** `Fly-Brain-AI`'s "causal ablation" zeroes the decoder's input, which removes the command by construction.
- **One run is one sample.** The closed loop is chaotic: `closed-loop-fly` got +9 degrees of drift once and +175 in replicates. Unseeded behaviour tests fail 17 to 23% of the time (`desktop-fly`, `desktop-fly-linux`).

### 3.10 Smaller corrections to the research doc

| Section | Says | Correction |
|---|---|---|
| 4.5 | A project reproduced the published rates on FlyWire v783 ([[MN9]] 67.8 against 68.0 Hz) | That run used 20 of 21 sugar neurons on v783; the published rates are for v630; the kernel differs from Shiu's in four ways. A cleaner reference is `drosophila-brain-mlx` on v630. The Shiu repository ships result files to test against: [[MN9]] at 67.0 Hz with sugar at 100 Hz, 93.3 Hz at 200 Hz |
| 5.3 | "Below about 0.25 mV the model changes regime" | Not general. Behaviour depends on the excitatory and inhibitory gains together |
| 5.5, 7 | The model produces no gait rhythm | Confirmed with much stronger evidence: `Lulzx--fly-brain` on two connectomes with scramble controls. `desktop-fly` gets irregular stepping from a small subgraph with adaptation and body feedback, which it does not call a gait |
| 8.4 | Hold the most recent sample between updates | One of three options. `flybody` averages fast sensors over the control step; holding the last sample of a contact sensor reports 0 or 1 by luck |
| 11.3 | Integer weights and an 8-bit refractory counter, attributed to the DOOMFLY lineage | `doomfly` uses float32 weights and a 16-bit counter. Integer counts appear in `fly-brain-minecraft` and `drosophila-brain-mlx` |
| 11.3 | The active set is a listed technique | Only the exact forms are safe: `xhoxe2--fly-brain` and `doomfly` drop a cell only when it provably cannot reach threshold. An approximate version diverged by 0.5% in spike count (`Connectome-OS` README). With vision connected about 120,000 cells stay awake anyway (`Lulzx--fly-brain`) |
| 11.4 | `flybrain`: 2.4 times real time, 8.9 at batch 4 | Both are for a kernel without synaptic delay; 8.9 also needs half-precision state with a rate bias. With delays: 1.42 |
| 11.5 | No measured figures for a spiking kernel on Metal | `drosophila-brain-mlx` on an M4 Pro: 3.4 times real time on FlyWire with a sparse drive, 0.86 on MaleCNS under a heavy drive. `flyverse-core`: 0.29 on MaleCNS |
| 11.5 | Encode all substeps of a tick in one GPU submission | One 200-step command buffer was 27% slower than ten of 20 steps (`closed-loop-fly`) |
| 12 | `gymnasium` adapter alongside `flygym` | FlyGym 2.x dropped the Gymnasium interface and has no olfaction in code |
| 13.1 | Connectome OS: a Rust LIF runtime | The repository contains a README and two screenshots, no code |
| 3, 13 | BANC has about 158,000 neurons | The tutorial repository describes about 114,000, without lamina or retina |
| 3.1 | neuPrint needs an account and token | `fault-lines` uses `token="anonymous"` for `male-cns:v1.0` |
| 3.2, 14 | FlyWire data is described as CC-BY | Five repositories state CC BY-NC 4.0 (`desktop-fly`, `desktop-fly-linux`, `barfly`, `gnat`, and `drosophila-brain-mlx` as unverified). This needs checking at the source. It affects the FlyWire files that `drosophila/data.py` downloads if they are ever redistributed |

---

## 4. What the prototype is missing

### 4.1 On the `Brain` handle

| Missing | Seen in | Why it matters |
|---|---|---|
| `reset()`, with a seed | nearly all | Every body framework has it; needed for tests |
| Warm-up and rest calibration as explicit steps | `flygym`, `Fly-Brain-AI`, `closed-loop-fly` | Decoder baselines built in the first seconds are built on a transient. Capture rest with actuators off |
| Checkpoint and restore | `flyverse-core`, `doomfly`, `fly-wirehead` | Must include delay buffers, random state, held inputs and decoder filter state, and refuse a mismatched graph |
| A timed stimulus that expires by itself | `flyverse-core`, `desktop-fly`, `gnat` | `drive` holds until replaced, so a pulse needs user bookkeeping |
| Inputs that add | `doomfly`, `flyverse-core` | See section 3.2 |
| Cumulative spike counts, with the window chosen by the reader | `Lulzx--fly-brain`, `barfly` | `rate()` over the last `advance` forces one window on every decoder and cannot detect events |
| Spike events as (tick, neuron), with overflow as an error | `drosophila-brain-mlx` | Recording and replay |
| A second stimulus group at its own rate | Shiu | Sugar plus bitter experiments |
| A per-population gain: scale the outputs of a population or transmitter class | `barfly`, `fly-brain-minecraft` | The cleanest hook for internal state |
| A per-neuron threshold offset | `Lulzx--fly-brain` | Kenyon cells, neuromodulation |
| "This population is driven externally; ignore its inputs" | `Jhongdlp--FlyBrain`, `Lulzx--fly-brain` | Needed when an encoder replaces the early visual system |
| Muting that stops spikes | `Lulzx--fly-brain`, `closed-loop-fly` | Shiu's silencing leaves the neuron spiking and readable. `Lulzx--fly-brain`'s "headless" fly kept walking until it fixed this |
| Several flies on one graph | `flyverse-core`, `Lulzx--fly-brain`, `fly-craftax` | Shared read-only graph (about 86 MB), private state (about 12 MB each), per-fly reset |
| Running part of the nervous system | `flyverse-core`, `FlyPong` | Keep only neurons on paths between driven and read populations |

### 4.2 On decoders

No project decodes a raw rate. The common parts:

- An exponential average, 20 to 150 ms for commands.
- Division by a full-scale rate per population (10 to 120 Hz), then a clamp.
- For discrete states: separate on and off thresholds, a minimum dwell (0.25 to 0.6 s) and a cooldown (1 to 2 s).
- For events: a latch that one consumer clears, and a refractory period. In the prototype `ActionSlot.emit` fans an event out to every sink with no memory.
- For left-minus-right: baseline removal, plus the evidence gate from section 3.6.
- Arbitration between actions. The prototype's actions are independent, so `feed` and `walk` can both be non-zero. `fly-brain-minecraft` uses a priority ladder with hysteresis.
- A rate-of-change limit on outputs (`flyhard`, `Fly-Brain-AI`). The prototype has a magnitude limit and a dead band only.
- A budget on discrete actions (`flyfear`: at most 5 per minute).

The prototype's `Action.decode` is a stub with no way for a user to define a decoder over a population. `flyverse-core` and `neurocraft-fly-public` both let users declare one.

### 4.3 On timing and real time

- **A policy for a brain slower than real time.** Options seen: run slower and report the factor, with a cap on owed time (`Lulzx--fly-brain`, `gnat`, `desktop-fly`, `barfly`, `xhoxe2--fly-brain`); drop the tick (`fly-flappy`); run the brain on its own thread with latest-value mailboxes (`flyverse-core`). Nobody queues. This answers open question 7 in the research doc.
- **Carry the sub-step remainder** across calls so any call length is honoured over time.
- **Encoder filters must not depend on call length.** `doomfly` records that long single calls and many short calls give different results because its sensory low-pass updates once per call.
- **A polling period on actions.** `every_ms` exists on senses only; a display or logger sink at 25 Hz has no way to say so.
- **Averaging a fast sensor over the tick**, as an option on a sense slot. `push()` keeps only the latest sample, so a 100 Hz IMU into a 50 Hz tick drops half its readings.
- **The 20 ms tick may be too slow for events.** `xhoxe2--fly-brain` uses 10 ms and judged that too coarse for Giant Fiber timing. A 20 ms tick is also about one synaptic stage (1.8 ms delay plus a 9 ms rise).
- **Unnoticed time-base mismatches** are common: `erojasoficial-byte--fly-brain` runs the brain 100 times slower than the body; `fly-brain-drone` 5 times.

### 4.4 For a robot bridge

From `neurocraft-fly-public`, which has the most developed process boundary, and others:

- A receipt from the body: what was requested, what was applied, what was clamped. The prototype's sinks return nothing.
- A validity window on each command (computed from tick T, valid until tick T + n). A late command is replaced by a neutral one. A watchdog covers silence but not staleness.
- A defined fault state that applies neutral outputs.
- Missing and clamped sensor fields reported, not zero-filled. `SenseSlot.take` cannot tell "no new sample" from "sensor failed".
- A way for the body to tell the fly it has fallen over or diverged (`flybody`, `fly-brain-drone`), and a guard against non-finite values.
- Handing control back and forth: when control passes between the brain and a scripted or safety controller, the receiver must start from the actuator's real state (`desktop-fly`).
- Telemetry with sequence numbers and dropped counts, so quiet cannot mean "not transmitted" (`neuroterrarium`). Spikes per tick works as a storm alarm (`closed-loop-fly`).

### 4.5 Channels

Senses with ready MaleCNS selectors (counts checked):

| Sense | Selector | Count | Notes |
|---|---|---|---|
| Smell | `class == 'olfactory'`, by `type` (`ORN_<glomerulus>`) | 2,639 in 54 types | Needs an odour-to-glomerulus table. Three projects carry rough ones; the tutorial repository uses the DoOR database |
| Leg touch | `class == 'mechanosensory_tactile'`, `entryNerve` in the leg nerves | about 900 per side | The one body sense that survived a crossed-wiring control (`Jhongdlp--FlyBrain`). Natural target for a bump switch |
| Load / ground contact | `subclass == 'campaniform sensilla'` | 426 | Separate from joint movement |
| Wind | Johnston's organ `wind_gravity` | 475 | Shares cells with tilt |
| Sound | `subclass == 'auditory'` | 114 | |
| Temperature, humidity | `class == 'thermosensory'`, `'hygrosensory'` | 25, 66 | |
| Yaw optic flow | `type in ('HSE', 'HSN', 'HSS')` | 6 | The best-supported input to [[DNa02]] |
| Heading | central-complex compass cells | | Complete in MaleCNS but unusable in the unmodified model (`closed-loop-fly`) |

Actions, from the MaleCNS authors' function table (`2025malecns/supplemental_data/dnan_cluster_function_20260509.csv`, 320 neurons with a function and a literature reference; checked):

| Action | Neurons |
|---|---|
| Walking | [[DNg100]], [[DNg97]] |
| Turning | [[DNa01]], [[DNa02]], [[DNg13]]; steering: DNa03, DNa11 |
| Backward | MDN |
| Halting | DNg60, [[AN19A018]] |
| Escape takeoff | [[DNp01]] (electrical); [[DNp02]], [[DNp04]], DNp11 and others |
| Landing | DNp07, DNp10 |
| Grooming | DNg62 and DNge078 (antenna), DNg12_a-h (head and front legs), DNg11 |
| Courtship song | [[pIP10]], [[pMP2]] |

Also missing:

- **A steer-only action.** `fly-brain-drone` looked for forward and altitude pathways for a drone and found none it could justify.
- **Per-leg types.** `desktop-fly` has a clean pair: six muscle commands out per leg, and joint angles, contact and load back per leg. Our `leg_speed` is one number per side.
- **Array-valued senses** with a declared shape (an eye is `(columns, channels)`).
- **`body_map` as an array with a stable order list**, grouped by the motor domain codes (`fl`, `ml`, `hl`, `wm`, `hm`, `nm`, `ad`, `pm`, `am`).

### 4.6 Internal state and reward

- Every project with hunger, sleep or arousal keeps a number outside the network and couples it through one of four hooks: a gain on a sensory encoder, a global excitability scale, a scale on one transmitter class's outputs, or drive on named cells.
- Without it a robot fed "sugar" will try to feed forever.
- Reward inputs and plasticity were tried by six projects (`doomfly`, `FlyPong`, `flyt3`, `fly-wirehead`, `Jhongdlp--FlyBrain`, `erojasoficial-byte--fly-brain`). None shows learning that improves behaviour through connectome plasticity.
- Suggested: named state values the user sets, each declaring its hook and marked as engineered, plus the per-population gain from 4.1. No built-in learning rule.

---

## 5. Reference details

### 5.1 MaleCNS annotation vocabulary (checked)

- File: 211,577 rows, 36 columns. 166,700 have a `superclass`; 164,506 a `type` (11,751 types).
- `superclass`: ol_intrinsic 89,403; cb_intrinsic 32,164; vnc_intrinsic 13,161; visual_projection 9,201; vnc_sensory 6,370; ol_sensory 6,098; cb_sensory 4,868; ascending_neuron 1,846; descending_neuron 1,314; vnc_motor 708; visual_centrifugal 563; sensory_ascending 537; cb_motor 107; plus small classes.
- `class` is set for 26,513 neurons, mostly sensory: visual, olfactory, gustatory, mechanosensory, mechanosensory_tactile, mechanosensory_proprioceptive, hygrosensory, thermosensory, Kenyon_Cell, and others.
- `subclass` is overloaded: sense organ (`chordotonal organ`, `campaniform sensilla`, `hair plate`, `haltere`, `labellar bristle`, `wind_gravity`, `auditory`), body part, and motor or descending target codes.
- Other useful columns: `instance`, `somaSide`, `rootSide`, `entryNerve`, `exitNerve`, `somaNeuromere`, `synonyms` (carries names such as oDN1, BDN2, aDN1), `flywireType` (filled for 86%, the bridge to FlyWire), `assignedOlHex1/2`, `statusLabel`.
- Transmitter file: use `consensus_nt`. Counts among the 166,700: [[acetylcholine]] 103,720; [[glutamate]] 29,302; [[GABA]] 22,069; [[histamine]] 7,891; unclear 2,999; [[dopamine]] 392; [[octopamine]] 101; [[serotonin]] 48. The file also has per-neuron confidence and a `ground_truth` column that no project uses.
- Motor neurons by `subclass`: front, middle, hind leg (`fl`, `ml`, `hl`) 135 / 116 / 130; abdomen `ad` 214; wing `wm` 67; proboscis `pm` 67; neck `nm` 44; haltere `hm` 16; antenna `am` 13.
- Leg motor neurons are typed by muscle (`Ti flexor MN`, `Tr extensor MN`, and so on). Pools are small and uneven: tibia flexors about 15 per leg, extensors 2 to 4. A muscle-to-joint table is in report D.

### 5.2 Decoder formulas in use

| Project | Formula |
|---|---|
| `Lulzx--fly-brain` speed | `net = forward - 2 * MDN`; `v = 1 - exp(-(net - 4 Hz) / 12)` when `net > 4 Hz` |
| `Lulzx--fly-brain` turn | weighted left minus right of [[DNa02]] (1.0), [[DNa01]] (0.6), [[DNp09]] (0.5); 150 ms filter; minus a 4 s baseline; divided by 25 Hz; clamped to 0.6 |
| Xenova's controller | `speed = 8 * tanh(walking / 30) - 4 * tanh(reverse / 90)` mm/s; `yaw = 3.8 * tanh(turn / 45)` rad/s; thresholds 6, 25 and 15 Hz; 80 ms average |
| `flyverse-core` | `yaw = -(200 deg/s / 40 Hz) * (DNa02_R - DNa02_L)`; 80 ms low-pass; `feed = clip(MN9 / 30 Hz)` |
| `fly-brain-minecraft` | per channel: sum of `weight * min(1, rate / full_scale)` over populations, then a low-pass |
| `gnat` | `turn = clamp(((L - R) - baseline) * 0.04)`, 8 s baseline; walk starts above 0.22 and stops below 0.08 |
| `xhoxe2--fly-brain` feed | 120 ms average of [[MN9]]; `activation = m / (m + 20 Hz)` |
| `closed-loop-fly` gate | `min(1, (L + R) / (restL + restR))` |

For a legged body, `flygym`'s example turning controller takes two signed numbers, left and right drive, into six coupled oscillators. That is exactly `Walk.wheels()`. `flybody`'s walking policy instead wants a 128 ms preview of the path.

### 5.3 Kernel techniques and measured speed

Techniques:

- Every fast kernel stores the graph by source neuron and propagates only from neurons that spiked. A kernel that sums over all incoming edges every step is 10 or more times slower: `webgpu-fly` measured 250 steps/s on WebGPU and 450 in multithreaded Rust for that design.
- The remaining cost is the per-neuron update. `flybrain` measured it at 59% of the step with 82% of cells never firing.
- Exact lazy update: `doomfly` and `barfly` leave a cell untouched while it cannot reach threshold and bring it up to date in closed form when input arrives. `doomfly`'s sleep test is exact: `v <= threshold and drive <= 7 and drive + g <= 7`.
- Accumulate integer contact counts and scale once. It is the only approach that is deterministic under a parallel scatter (`drosophila-brain-mlx`). Float accumulation made backends diverge after about 36 ms (`closed-loop-fly`).
- Bit-identical results across backends also need the same coefficient expressions and no fused multiply-add (`drosophila-brain-mlx`); across machines, no platform `exp` and an own random generator (`Jhongdlp--FlyBrain`).
- Sort the list of fired neurons before queueing so accumulation order is fixed (`xhoxe2--fly-brain`).
- Count spikes per named group inside the kernel so a readout costs nothing extra (`barfly`).
- Compact zero-weight edges at build time (3 times faster in one case).
- Vectorising the membrane update gave 1.01 times, because the cost is spike delivery (`Connectome-OS` README, unverified).
- One foreign-function call per tick, never per substep, and a batch dimension (`Jhongdlp--FlyBrain`).
- WGSL has integer atomics only: `Lulzx--fly-brain` uses fixed point (scale 1,024), `webgpu-fly` a spike bitset.

Speed at a 0.1 ms step unless noted, all reported by the projects:

| Kernel | Dataset, drive | Hardware | Real-time factor |
|---|---|---|---|
| Brian2 C++ (Eon benchmark) | FlyWire, sugar | desktop CPU | 0.34 |
| GeNN (Eon benchmark) | FlyWire, sugar | RTX 4070 | 1.9 |
| NEST GPU (Eon benchmark) | FlyWire, sugar | RTX 4070 | 0.94 |
| `xhoxe2--fly-brain`, single-thread JavaScript | FlyWire, sparse | not stated | about 0.8 |
| `drosophila-brain-mlx`, Metal | FlyWire, sugar | M4 Pro | 3.4 |
| `drosophila-brain-mlx`, Metal | MaleCNS, heavy | M4 Pro | 0.86 |
| `doomfly`, single-thread C++ | MaleCNS, vision | M1 Pro | 0.2 to 0.66 |
| `flybrain`, CUDA with delays | MaleCNS | RTX 3060 | 1.4 |
| `closed-loop-fly`, WebGPU | MaleCNS | RTX 3070 | 0.24 to 0.30 |
| `fly-brain-minecraft`, 8 threads, 0.5 ms step | MaleCNS (5+ contacts) | i9-14900KF | 0.8 to 1.5 |
| `Lulzx--fly-brain`, single-thread WebAssembly, 0.5 ms step | MaleCNS (3+ contacts) | not stated | about 2.8, kernel alone |
| `flyverse-core`, Metal, 0.5 ms step | MaleCNS | M-series | 0.29 |

- The FlyWire sugar figures are for about 400 active neurons out of 138,639. Cost scales with spikes, so they are an upper bound for a loop with vision.
- No single-brain CPU kernel runs MaleCNS in real time at 0.1 ms. The research doc's estimate that a Rust CPU kernel would is unsupported so far; the nearest evidence is at 0.5 ms.
- On step size: `flybrain` measured rates 3.7% lower and Kenyon cell recruitment 8.8% lower at 0.2 ms than at 0.1 ms. Three MaleCNS projects run at 0.5 ms, where the delay becomes 2.0 ms. None validated that against 0.1 ms.

### 5.4 Validation targets

- **Kernel against Brian2**: a 4-neuron graph with a self-connection and mixed-sign convergence, run at two call lengths (`doomfly/tests/test_doom_reference.py`), or an 800-neuron subnetwork with a fixed spike train (`drosophila-brain-mlx`).
- **Whole network on FlyWire v630**, from result files in the Shiu repository (30 trials of 1 s, Shiu's own neuron list): sugar at 100 Hz gives [[MN9]] 67.0 ± 6.6 Hz and 404 active neurons; at 200 Hz, 93.3 ± 3.2 Hz and 448.
- **On FlyWire v783**, from Shiu's code via the Eon notebook: sugar plus bitter gives [[MN9]] under 1 Hz; [[LC4]] at 200 Hz gives the Giant Fiber about 130 Hz.
- **On MaleCNS at 0.275 mV** (`drosophila-brain-mlx`): 17 right-side sweet neurons at 100 Hz give [[MN9]] left 53 Hz, right 0.2 Hz.
- **Behavioural invariants over fixed seeds** (`gnat`): Giant Fiber silent over 4 s of rest; fires within about 10 ms of an abrupt loom.
- **Causal tests** (`desktop-fly`): silent at rest; response to drive; cutting synapses abolishes it; silencing the readout abolishes motion; left and right perturbations move the output in opposite directions; the same result at different outer loop rates.
- **Cross-talk** (`xhoxe2--fly-brain`): feeding must not recruit the Giant Fiber; looming must not recruit [[MN9]]. Channels do interact: in `barfly` sugar alone gives 26.8 Hz and sugar with looming 4.2 Hz.

---

## 6. Design improvements

Ordered by how much each changes the prototype.

1. **Give `Population` a real selector, an enforced count and a side rule.**
   - A small grammar, as in `fly-brain-minecraft` and `Lulzx--fly-brain`: `type:DNa02`, `subclass:wind_gravity`, `superclass:vnc_motor`, intersections, `@left`.
   - One selector per dataset, with the annotation version pinned.
   - Construction fails if nothing matches or the count has drifted (`neurocraft-fly-public`, `fly-brain-drone`, `flyverse-core`).
   - Carry a source and the date it was checked against the data.
   - Forbid, or flag, a population that is both driven and read.

2. **Split `Model` into the parts that actually vary.**
   - Graph policy: node rule and minimum contact count, by name.
   - Sign table by transmitter, including 0, plus the count of neurons each choice affects.
   - Separate excitatory and inhibitory gain; per-class gain; per-type threshold.
   - The refractory rule for driven cells.
   - Name presets for what they contain. `Model.shiu()` is good. `Model.strandbeest()` bundles five deviations under one name.

3. **Make every engineered addition a declared, switchable object.**
   - `Lulzx--fly-brain` and `flyverse-core` both do this: each addition has a name, a one-sentence claim of what breaks without it, a source or the word "unverified", parameters, and an off switch. Construction fails if a field is missing.
   - Our decoder baselines, dead bands, the camera encoder and any resting-state fix are such additions.
   - `Evidence` currently grades the pathway. A second axis is needed for the component: wiring, hand-set interface, or invented. Several projects display this next to every number.
   - `fly.describe()` should print the list, and saved results should carry it (`flybrain` writes an `engineered_not_measured` list into every result).
   - This answers open question 1 in the research doc: the default is the plain model, and anything else is visibly attached.

4. **Define decoders as data, with state.**
   - A channel is a list of (population, weight, full-scale rate), a time constant and an event flag (`fly-brain-minecraft`'s `MotorMap`).
   - Add the parts from section 4.2, the evidence gate, and a rest-calibration phase.
   - A decoder's only input is spike counts. `xhoxe2--fly-brain` asserts in tests that the actuator never sees environment values.
   - Return what the encoders actually applied and the smoothed rates alongside the decoded values, so a run can be debugged.

5. **Change `WALK`.**
   - Forward from [[DNg100]] and [[DNg97]], with [[DNp09]] optional.
   - Turn from [[DNa02]] and [[DNa01]] with baseline and gate.
   - Leg motor pools for display only.
   - Add HS cells as the optic-flow input that reaches [[DNa02]] directly, beside T4/T5 and [[LLPC1]].

6. **Add a place for self-generated sensation.** A per-sense gain driven by the fly's own action (as `Lulzx--fly-brain` scales touch by stepping), an escape veto input, and a warning on any sense that feeds the fly's own motion back (leg speed, halteres, optic flow).

7. **Add lifecycle and recording** (sections 4.1 and 4.3): reset, warm-up, calibration, checkpoint, timed stimuli, and a recorder of (tick, stimulus) events plus seed. With a deterministic kernel and lockstep that gives exact replay, which `neuroterrarium`, `flyhard` and `Jhongdlp--FlyBrain` all use as an acceptance test.

8. **Ship controls as run conditions, not only graph variants.** One switch: intact, blank input, frozen input, inputs disconnected, recurrence off, edges removed, sides crossed, rewired, weights shuffled, signs shuffled. Label every output with the condition (`doomfly`). Provide a fake brain that produces non-rest output so decoders and limits can be tested without the kernel (`Fly-Brain-AI`).

9. **Offer a Shiu-compatible open-loop entry point** on `Brain` (neuron IDs to excite, a second group, IDs to silence, rate, trials), so the upstream validation notebook runs on our kernel unchanged (`drosophila-brain-mlx`'s choice).

10. **Keep the layering the prototype already has.** It matches the projects that work: plain value structs filled by the world, encoders, brain, decoders, body (`fly-brain-minecraft`, `xhoxe2--fly-brain`, `gnat`, `flyverse-core`). `gnat` shows the same split as Rust crates. Pull-based sensing is what FlyGym 2 moved to for speed.

**On `flyverse-core`.** It could serve as a backend behind our `Brain` (MIT), at the cost of a PyTorch dependency and no real-time CPU path. It has things we lack: a batch axis, keyed and array-valued senses, timed pulses, checkpoints, partial reset, subsets of the nervous system, and a ledger of expected responses with citations. The prototype has things it lacks: a polling period per sense, pushing from another thread, per-sink limits, event callbacks, `stop()` returning actions to rest, and a wiring file. Its default preset is Shiu plus ten additions under the name "raw", which is the naming problem in item 2.

**Things to avoid**, each seen in at least one project:

- A hidden fallback controller that is on by default and produces most of the visible motion (`fly-brain-minecraft`, `erojasoficial-byte--fly-brain`).
- Choosing readout neurons after looking at which ones respond, then describing the result as fly behaviour. `doomfly` labels that decoder "bci" for this reason.
- A "sense" that injects into descending neurons directly (`desktop-fly-linux`'s sugar).
- Synthesising outputs a dataset lacks. The channel should be unavailable instead.
- Fitting global parameters to a composite hand-weighted score (`Lulzx--fly-brain` records three repairs to its own objective).
- Loosening a test threshold to make it pass.

**Licences to note before borrowing code.** GPL: `eonsystemspbc--fly-brain`, `male-drosophila-visual-system-connectome-code`. No licence file: `xhoxe2--fly-brain`, `FlyPong`, `fly-flappy`, `flyt3`, `NeuroFly`, `mps-malecns-model`. `lixiang1076--fly-brain` says MIT but its structure matches the GPL Eon repository; do not copy from it.

---

## 7. Questions to settle by experiment

1. **Refractory input: dropped or held?** A minimal Brian2 script settles it. It decides about 20% of spikes.
2. **Does the self-sustaining state appear on our graph at 0.275 mV, for which stimuli, and after how long?** Run for several seconds and read per region, not only a global count.
3. **Which weight, and with what graph threshold?** Sweep and look for a plateau on two pathways at once (sugar to [[MN9]], looming to Giant Fiber), each against a matched control.
4. **Which sign policy for [[histamine]], monoamines and unpredicted neurons?** Report how many neurons and edges each choice touches.
5. **Does any forward signal exist under our encoders?** Read [[DNg100]], [[DNg97]] and [[DNp09]] under optic-flow and small-target drive.
6. **Does tilt on the `wind_gravity` cells produce anything except grooming?**
7. **Is the left-right bias in [[DNa02]] explained by unequal population sizes?** Normalise per side and compare.
8. **Is the FlyWire data licence CC-BY or CC BY-NC?** Check at the source.
9. **Is 0.5 ms acceptable?** Compare against 0.1 ms on the validation targets; it is a fivefold saving.

---

## 8. Repository index

Usefulness is for this project's design, not a judgement of the project.

| Repository | What it is | Use | Report |
|---|---|---|---|
| `Drosophila_brain_model` | The Shiu model. Brian2, FlyWire v630 and v783 files, result files | High: the reference | A |
| `eonsystemspbc--fly-brain` | Benchmark harness for the Shiu model on six backends. No closed loop. GPL | Medium: speeds, backend differences | A |
| `2025malecns` | Supplemental data for the MaleCNS paper | High: function table for descending neurons, column assignments | A |
| `flywire_annotations` | FlyWire annotation table v3.2 | High: taste modality, known transmitters, side | A |
| `ol_annotations` | Optic-lobe type matching between datasets | Low | A |
| `fly_connectome_data_tutorial` | Teaching notebooks over five datasets | Medium: function vocabulary, odour table | A |
| `male-drosophila-visual-system-connectome-code` | Figure code for the male optic lobe. GPL | Medium: column coordinates | A |
| `flygym` | NeuroMechFly body in MuJoCo, v2.1.1. No brain | High: body contract | B |
| `flybody` | Detailed MuJoCo body with trained policies. No brain | Medium: sensors, flight | B |
| `FlyBrainLab` | Installer scripts only | None | B |
| `Connectome-OS` | README and screenshots, no code | Low: three negative results | B |
| `flyverse-core` | MaleCNS brain-to-body toolkit, PyTorch, MIT | Very high: closest project | B |
| `flybrain` (annel0) | MaleCNS simulator on CUDA with a lab notebook | High: weight, rewiring, limits | C |
| `mps-malecns-model` | Small leaky-integrator on Apple MPS. Not Shiu | Low | C |
| `drosophila-brain-mlx` | Shiu model on Metal, verified against Brian2 | Very high: exact step, MaleCNS runaway | C |
| `NullLabTests--flybrain` | Toy integrator with a 3D display | Low | C |
| `rootcastleco--fly-brain` | Console around Shiu's Brian2 model | Low | C |
| `boltzmann-fly` | Boltzmann machine on mushroom-body wiring | None | C |
| `lixiang1076--fly-brain` | Chat front end over Shiu's model | Low; do not copy code | C |
| `xhoxe2--fly-brain` | Full Shiu model in the browser, closed loop through two bodies | High: exact active set, encoders, controls | C |
| `Lulzx--fly-brain` | MaleCNS in the browser with body, flyvis and a long record of negative results | Very high: readouts, nerve cord, additions ledger | D |
| `webgpu-fly` | FlyWire and MANC on WebGPU | Medium: what a slow kernel design costs | D |
| `Fly-Brain-AI` | FlyWire in Brian2 with FlyGym; hexapod interface | Medium: fake brain, safety fields, hollow controls | E |
| `erojasoficial-byte--fly-brain` | FlyWire with FlyGym and many scripted behaviours | Low: cautionary | E |
| `closed-loop-fly` | MaleCNS on WebGPU with a flying body | Very high: readout artefact, HS cells | E |
| `NeuroFly` | FlyWire in Brian2 with FlyGym; brain nearly decorative | Low | E |
| `flywire-neuro` | Web application selecting recorded motions from descending rates | Low: calibration table | E |
| `Jhongdlp--FlyBrain` | MaleCNS driving a game boss, Rust engine | High: controls, leg touch, determinism | E |
| `doomfly` | MaleCNS playing Doom. Source of the Strandbeest kernel | Very high: kernel, Brian2 test, vision failure | F |
| `fly-brain-minecraft` | MaleCNS per fly in Minecraft, widest channel catalogue | Very high: selectors, motor map, arbitration | F |
| `neurocraft-fly-public` | MaleCNS rate model with a Minecraft bridge | High: bridge protocol; not a Shiu model | F |
| `flyhard` | Trained rate network on MaleCNS wiring turning a wheel | Low: slew limits, output-path check | F |
| `fly-craftax` | Shiu model in JAX playing Craftax | High: Brian2 probes, controls | F |
| `fly-brain-drone` | MaleCNS subnetwork for a simulated drone; ships flyvis plus rules | High: [[DNa02]] bias, negative result | G |
| `fly-self-driving` | Trained network on MaleCNS wiring steering a car | Low: recording, rollout interface | G |
| `FlyPong` | MaleCNS subgraph playing Pong | Medium: pitfalls list | G |
| `fly-flappy` | MaleCNS at a 20 ms step playing Flappy Bird | Low: event decoder parameters | G |
| `flyt3` | MaleCNS threshold network playing tic-tac-toe | Low: graph may be transposed | G |
| `gnat` | Rust desktop pet on 668 FlyWire neurons | High: Rust layering, tests, latch | G |
| `fly-wirehead` | DOOMFLY-lineage kernel watching videos | High: checkpoint, kernel | G |
| `flyfear` | Rate reservoir and bandit in a horror game | Low: action budget, deadlines | G |
| `desktop-fly` | Desktop pet reading MaleCNS leg motor neurons per muscle | High: leg types, causal tests | H |
| `desktop-fly-linux` | Port from before the MaleCNS release | Low: satiety | H |
| `snedea--flybrain` | Browser pet with empty neuron groups | Low: cautionary | H |
| `neuroterrarium` | Toy network plus a 51-neuron Giant Fiber circuit | Medium: replay, controls that tie | H |
| `barfly` | Exact Shiu model in the browser on FlyWire | High: kernel, sensitivity numbers | H |
| `fault-lines` | Graph study of MaleCNS routing | Medium: vocabulary and counts | H |
| `price-of-thought` | Graph study of MaleCNS wiring length | Low | H |
