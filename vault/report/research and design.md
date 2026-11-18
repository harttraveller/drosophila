This document records the research and design discussion that preceded any code. It is background for people and coding agents working in this repository. It describes what exists, what was proposed, and what is still undecided. It is not a specification, and nothing in it has been implemented or tested by this project.

> **Corrected 2026-11-13** against [[reference review|meta/agent/docs/reference-review.md]], which was written after the reference repositories were read.
> - Corrected places are marked "(Corrected 2026-11-13; see [[reference review|reference-review.md]] section N.)".
> - [[plan|meta/agent/docs/plan.md]] is the current plan. It supersedes the build order, the architecture proposals and the open questions here; those sections carry a note under their heading.
> - The review remains the detailed source for every correction.

Research date: November 2026.

## Contents

1. Project goal
2. Summary of conclusions
3. Connectome data sources
4. The simulation model
5. Known defects of the model
6. How sensory input is wired
7. How motor output is read
8. Proposed architecture
9. Starting port catalog
10. ROS 2 integration
11. Simulation engine
12. Dependencies
13. Prior art and reference projects
14. Licensing
15. Suggested build order
16. Open questions
17. Sources and how far each was checked

---

## 1. Project goal

Build a Python toolkit that makes it easy to connect a simulated fruit fly (*Drosophila melanogaster*) nervous system to robotics projects.

Ideas stated by the project owner:

- Sensory input and behavioral output are handled by passing Python objects that conform to known protocols into a simulation class.
- The simulation core may be written in Rust with PyO3 bindings for speed.
- The primary audience is people who want to connect the fly brain to their own robots. ROS integration is worth exploring.
- The work will be done in multiple steps.

Terms used in this document:

- **Connectome**: a dataset listing neurons and the synaptic connections between them. It contains wiring only.
- **Simulation**: a connectome plus assumptions about how each neuron behaves over time, how sensory input enters, and how output is read.
- **Descending neuron (DN)**: a neuron that carries commands from the brain to the ventral nerve cord.
- **Ventral nerve cord (VNC)**: the insect equivalent of a spinal cord. It contains the motor neurons for legs and wings.

---

## 2. Summary of conclusions

Note (2026-11-13): items 3, 4 and 6 are proposals superseded by [[plan|plan.md]] sections [[plan#1. Summary|1]] to 4.

1. The simulation kernel is the easy part. Nearly every project uses the same neuron model (Shiu et al., section 4), and several fast implementations exist. Several of those implementations differ from Shiu's kernel in ways that change firing rates, and no single-brain CPU kernel in the references runs MaleCNS in real time at 0.1 ms. (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.1 and 5.3.)
2. The hard parts are (a) mapping external signals to the correct neurons in the correct format, and (b) three known defects of the model (section 5). The library should be designed around those.
3. The proposed product is a fly-brain controller that speaks standard robot interfaces. A robot that publishes a camera and IMU and accepts velocity commands should work without its owner writing code or knowing neuron names.
4. The proposed structure is a ROS-free core library, a small ROS 2 adapter package, and a shareable wiring file per robot.
5. The largest risk is the model's behavior, not ROS or Rust. On MaleCNS, projects report that the network can enter a self-sustaining state after a stimulus and stay there. This depends on dataset and stimulus: on FlyWire with unmodified parameters activity dies within a second of a sugar stimulus, and on MaleCNS the state appears after some stimuli and not others. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.8.) A robot wired to the unmodified model may respond once and then stop responding meaningfully.
6. The cheapest test of the whole idea is to run a slow Python kernel in lockstep with a simulated two-wheel robot for 60 seconds, before writing Rust or ROS code.

---

## 3. Connectome data sources

| Dataset | Animal and coverage | Size | Access | Suggested role |
|---|---|---|---|---|
| MaleCNS v1.0 | Adult male, brain and ventral nerve cord, including motor neurons | About 166,700 neurons after filtering | Public bucket, no login, CC-BY 4.0 | Primary |
| FlyWire FAFB v783 | Adult female, brain only | About 139,000 neurons | Codex portal, Zenodo, and a ready-made copy in the Eon repository | Validation |
| BANC | Adult female, brain and nerve cord | Reported inconsistently: about 158,000 neurons, or about 114,000 without lamina or retina | Harvard Dataverse | Later |
| Hemibrain, MANC, FANC | Partial datasets | | neuPrint, CAVE | Not needed at first |

Note on BANC: this table first gave about 158,000 neurons, from search-result excerpts of the project description. The tutorial repository describes about 114,000, without lamina or retina. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)

### 3.1 MaleCNS v1.0

- Project site: https://male-cns.janelia.org/
- Download page: https://male-cns.janelia.org/download/
- Released June 2026. The accompanying paper is dated September 2026 (per the awesome-fly list).
- License: CC-BY 4.0.
- Bulk files are under `gs://flyem-male-cns/v1.0/connectome-data/flat-connectome/` and are also reachable over HTTPS. All are Apache Arrow Feather files.

Files needed for a simulation:

| File | Contents | Size |
|---|---|---|
| [connectome-weights-male-cns-v1.0-minconf-0.5.feather](https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/connectome-weights-male-cns-v1.0-minconf-0.5.feather) | Segment-to-segment connection strengths. The full connection graph. | 1.1 GB |
| [body-annotations-male-cns-v1.0-minconf-0.5.feather](https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/body-annotations-male-cns-v1.0-minconf-0.5.feather) | Curated annotations: classes, types, sides. | 13 MB |
| [body-neurotransmitters-male-cns-v1.0.feather](https://storage.googleapis.com/flyem-male-cns/v1.0/connectome-data/flat-connectome/body-neurotransmitters-male-cns-v1.0.feather) | Neurotransmitter prediction per neuron. | 42 MB |

Files not needed at first: per-synapse locations (12.7 GB), synaptic partner pairs (6.8 GB), per-synapse transmitter probabilities (2.7 GB), skeletons, and the EM volume.

Programmatic access is also available through `neuprint-python` and `navis`. `neuprint-python` was recorded here as requiring a free account and token; one reviewed project (`fault-lines`) uses `token="anonymous"` for `male-cns:v1.0`. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.) The bulk files avoid the token requirement.

Graph statistics reported by projects that built a simulation graph from these files:

- 166,700 neurons, 25,582,938 directed connections, 124,177,617 synaptic contacts. Build policy: keep neurons with an assigned superclass, exclude glia, keep all edges including self-connections. (Reported by the Strandbeest project as matching the DOOMFLY project's counts.) The review checked these counts from the flat files: both ends of an edge have a superclass (glia never have one), every edge is kept, and self-connections are kept. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.4.)
- Stored as a compressed sparse row matrix, the weights take about 205 MB.
- Approximate composition (Strandbeest project): optic lobes about 95,500 cells, central brain about 32,000, ventral nerve cord about 13,000, 1,314 descending neurons, 815 motor neurons.
- Other projects keep 165,122 neurons and 10.5 million connections. The rule is confirmed: neurons with `status == 'Traced'`, and connections of 3 or more contacts. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.4.)
- "MaleCNS v1.0" is at least five different node sets across projects: `superclass` set (166,700), `status == 'Traced'` (165,122), Traced plus all photoreceptors (167,106), `type` set (164,506) and neuPrint `:Neuron` (176,422). 40% of connections are a single contact; keeping 5 or more contacts keeps 24% of connections and 72% of contacts. Graph conclusions can flip with the threshold, so the node rule and the minimum contact count are part of the model and must be named. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.4.)

MaleCNS is the suggested primary dataset because it includes motor neurons and body sensory neurons, and because the download needs no account.

### 3.2 FlyWire FAFB v783

- Project site: https://flywire.ai/
- Data explorer and downloads: https://codex.flywire.ai/
- Synapse-level release on Zenodo (10.6 GB): https://zenodo.org/records/10676866
- Annotations: https://github.com/flyconnectome/flywire_annotations
- The Eon repository ships the two files the Shiu model needs: `2025_Completeness_783.csv` (neuron list, 3.2 MB) and `2025_Connectivity_783.parquet` (connectivity, 97 MB). https://github.com/eonsystemspbc/fly-brain
- The original Shiu model repository: https://github.com/philshiu/Drosophila_brain_model

FlyWire covers the brain only, so its outputs stop at descending neurons and the motor neurons located in the brain (for example the proboscis motor neurons). It matters because the only peer-reviewed validation targets for this model are on FlyWire.

The FlyWire license was not checked at the source. Two third-party projects describe it as CC-BY, but five reviewed repositories state CC BY-NC 4.0 (one of them as unverified). It still needs checking at the source. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)

### 3.3 Supporting data and tools

- Cross-dataset neurotransmitter ground truth: https://github.com/flyconnectome/drosophila_neurotransmitters
- Prepared connectivity matrices for several datasets: https://github.com/YijieYin/connectome_data_prep
- Tutorial on accessing the major datasets: https://github.com/sjcabs/fly_connectome_data_tutorial
- Virtual Fly Brain, used by other projects for curated cell-type facts: https://www.virtualflybrain.org/
- BANC: https://github.com/htem/BANC-project

---

## 4. The simulation model

The standard is the leaky integrate-and-fire model from Shiu et al. (Nature 2024): https://www.nature.com/articles/s41586-024-07763-9

Every neuron is the same simple unit. Neurons differ only in their connections, the connection strengths, and the sign of their output.

### 4.1 Parameters

| Parameter | Value |
|---|---|
| Resting potential | −52 mV |
| Reset potential | −52 mV |
| Spike threshold | −45 mV |
| Membrane time constant | 20 ms |
| Synaptic time constant | 5 ms |
| Refractory period | 2.2 ms |
| Synaptic delay | 1.8 ms |
| Simulation step | 0.1 ms |
| Weight per synaptic contact | 0.275 mV (fitted on FlyWire) |

### 4.2 Dynamics

Each neuron has a membrane voltage `v` and a synaptic variable `g`. The equations below were first written from memory of the Shiu code. They now follow `model.py` in the Shiu repository, as checked in the review. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)

```
dv/dt = (v_rest - v + g) / tau_membrane      (not updated while refractory)
dg/dt = -g / tau_synapse                     (not updated while refractory: g is frozen and does not decay)
if v > v_threshold (strict): emit a spike, set v = v_reset and g = 0, start the refractory period
on a presynaptic spike, after the delay: g += sign(pre) * contact_count * weight_per_contact
Poisson input: each event adds 250 * weight_per_contact = 68.75 mV to v; the target's refractory period is set to 0
silencing: the weights of all connections FROM the neuron are set to 0
integration: exact ('linear'), not Euler
```

Changes to the block above: `g` is also frozen while refractory; a spike also sets `g` to 0; the threshold is marked strict; the Poisson, silencing and integration lines were added. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)

Details reported by projects that reimplemented the model:

- Input that arrives while the target neuron is refractory is dropped. The review records this as disputed: three projects tested their kernels against Brian2 and found the input is dropped (`doomfly`, `fly-craftax`, `drosophila-brain-mlx`), while two reviewers read the source the other way (held, then released) without running Brian2. The review treats "dropped" as correct because it is the measured result. A later research pass found three projects whose kernels were tested against Brian2 and agree that the input is dropped ([[R1 kernel|plan-research/R1-kernel.md]], section [[R1 kernel#2. Step algorithm|2]] and section 9 item 1). It matters: one project measured 13,594 spikes with the input dropped and 16,382 with it accumulated, on the same stimulus. Several reimplementations accumulate instead, and their rates are not Shiu's. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)
- In the Shiu source, neurons driven by Poisson input have their refractory period set to zero. This applies as soon as a population is registered as an input, even at 0 Hz. With the refractory period left on, a requested 100 Hz delivers 82 Hz; this is the effect behind one project's replication being 17% low until it matched this. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)
- Each Poisson event is a 68.75 mV jump in `v`, enough to force a spike. It is not a rate applied to the synaptic variable. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)
- The 0.275 mV weight per contact is a jump in `g`, not in voltage. One contact peaks at 0.043 mV at the membrane, 9 ms after arrival. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)

### 4.3 Sign of each connection

The sign comes from the predicted neurotransmitter of the presynaptic neuron. The list below is one policy; at least five are in use across projects. On MaleCNS the column to use is `consensus_nt`, which differs from `predicted_nt` for 20,126 neurons. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.5.)

- [[acetylcholine|Acetylcholine]]: excitatory.
- [[GABA]] and [[glutamate]]: inhibitory. [[histamine|Histamine]] is inhibitory in every MaleCNS project that names it. FlyWire's predictions have no [[histamine]] class, so Shiu's literal rule makes it excitatory, which is the wrong sign for the 7,891 histaminergic MaleCNS neurons (mainly photoreceptors). (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.5.)
- [[dopamine|Dopamine]], [[serotonin]], [[octopamine]], and neurons with no prediction: treated as excitatory under the Shiu policy, as described by the Strandbeest project. Several other projects set the three monoamines to 0, and treat unpredicted neurons as +1, 0, a dropped edge or a class-based guess. In FlyWire the unpredicted neurons have no outputs, so the choice has no effect there; in MaleCNS 3,177 kept neurons have no usable prediction. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.5.)

These transmitter identities are machine predictions, not measurements. Section 5 covers how sensitive the model is to them.

### 4.4 Input and output

- **Input**: chosen neurons are forced to fire by Poisson events at a set rate. Each event adds 68.75 mV to `v`, enough to force a spike. Shiu has no current injection at all; a steady current is an addition made by other projects (`doomfly`). (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.1 and 3.2.)
- **Silencing**: outgoing connections from chosen neurons are set to zero. The neuron still integrates and spikes. The Shiu README says "to and from", but the code that produced the published results cuts outgoing connections only. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)
- **Output**: spike times or spike counts of chosen neurons.

### 4.5 Validation target

The Shiu paper's main test is that activating sugar-sensing taste neurons drives the proboscis motor neuron [[MN9]]. One project reproduced the published firing rates on FlyWire v783 closely ([[MN9]] at 67.8 Hz against a published 68.0 Hz; correlation 0.97 across thirteen neurons). That run used 20 of 21 sugar neurons on v783, the published rates are for v630, and its kernel differs from Shiu's in four ways. A cleaner reference is `drosophila-brain-mlx` on v630. The Shiu repository ships result files to test against: [[MN9]] at 67.0 Hz with sugar at 100 Hz, and 93.3 Hz at 200 Hz. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.) Reproducing this should be the first correctness check for any new kernel.

---

## 5. Known defects of the model

Most of these findings come from self-reported hobby projects, two of which were largely written by AI models. Treat them as leads to reproduce, not established facts. The exception is item 5.4, which rests on a preprint by academic authors.

### 5.1 Many neurons do not spike in a real fly

The early visual system (photoreceptors, lamina, medulla) signals with graded voltages, not spikes. One MaleCNS project counts 95,501 of 166,700 neurons (57%) as modelled incorrectly for this reason. In a spiking model these stages go silent: the Strandbeest project measured that visual projection neurons stayed at 0.9 Hz regardless of the image when photoreceptors were driven.

Consequence: camera input cannot simply be fed to photoreceptors. See section 6.3.

### 5.2 There is no stable resting state

Without input the model is silent at 0 Hz. Real neurons have spontaneous activity. The Strandbeest project reports:

- After any brief input, the network settles into a self-sustaining state in which a few small groups of mutually connected neurons fire at their maximum rate. It did not release within runs of 4 to 8 seconds.
- Adding background input at rates from the literature gives either silence or that self-sustaining state. No setting produced a calm idle state.
- Most of the forward drive read by the robot's throttle came from this state, not from the stimulus.

The self-sustaining state is specific to dataset and stimulus. On FlyWire with unmodified Shiu parameters, activity dies within a second of a sugar stimulus (three projects). On MaleCNS it persists in particular places: the abdominal nerve cord after sweet taste and the brain after an odour, and nowhere after water taste, [[LC4]] or Giant Fiber drive (`drosophila-brain-mlx`). It can take seconds to appear, so tests on a newly reset network do not show steady operation. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.8.)

Reported partial fixes, all engineered additions:

- Per-cell-class spike-frequency adaptation. It releases the state after a sugar stimulus but reduces the feeding response to about a third. Four projects found that adaptation either leaves the self-sustaining activity in place or kills the response, so it should not be presented as a remedy. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.8.)
- An "endogenous activity" module (a different project) that supplies spontaneous drive deciding when to walk, pause, groom or turn, delivered as input to descending neurons. This is not a resting-state fix. It is a scripted state machine that decides when to walk and injects conductance into descending neurons; with all such additions off, that project's own behaviour score falls from 0.62 to 0.12. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.8.)

### 5.3 Parameters are fragile

- **Weight scale.** The 0.275 mV value was fitted on FlyWire. The Strandbeest project repeated the same criterion on MaleCNS and got 0.30 to 0.32 mV. The MaleCNS scale is unresolved: projects that each refitted it span 0.075 to 0.32 mV. MaleCNS has 745 input contacts per neuron against 393 in Shiu's FlyWire graph, which points toward lowering or normalising the weight, so the Strandbeest increase is the outlier. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.5.) The earlier statement here that the model changes regime below about 0.25 mV is not general; behaviour depends on the excitatory and inhibitory gains together. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.) Another project instead divides the weight by a synapse-density factor because male neurons carry more synapses.
- **Transmitter sign.** The sign assigned to thirty antennal-lobe local neurons (type [[lLN1_bc]]) decides whether the olfactory circuit enters a self-sustaining state. A group of 67 local neurons with no transmitter prediction has a similar effect. [[lLN1_bc]] is [[acetylcholine]] in the published `consensus_nt`, so changing its sign is a deviation from the consensus and must be labelled as an override. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.5.)
- **Per-type thresholds.** Kenyon cells in the mushroom body need a much larger voltage gap to fire (21.5 mV measured against the model's 7 mV). Using the measured value keeps the mushroom body quiet.
- **Degenerate parameters.** Several parameter combinations give the same output, so fitting one observable does not identify the model.

### 5.4 The interface can do all the work

- Brunton et al. (2026) connected a *C. elegans* worm connectome to a fly body model with a trained decoder and obtained realistic fly walking. Their point: realistic behavior does not show that the connectome contributes anything. https://elifesciences.org/reviewed-preprints/111516
- Eon Systems' widely shared embodied-fly demo reads a few hand-picked descending neurons and passes high-level commands to controllers that were already trained to walk and groom. https://eon.systems/updates/embodied-brain-emulation
- Several projects on the awesome-fly list train only a readout on top of a frozen connectome and report that a plain neural network control performs as well or better.

A cheap control exists: one project compared the real graph with a degree-preserving rewiring of the same graph and found clearly different activity. This proves little by itself. On MaleCNS a rewired graph at the same weight is simply dead, so the real graph trivially does more, and in three other projects rewired or shuffled graphs matched the real one. The pathway-specific version works: [[MN9]] fires under sugar on the real graph and not on five shuffles. Cheaper and more diagnostic controls are input ablations (blank, frozen, disconnected), recurrence off, all edges removed, crossed sides, and the trivial rule as a baseline. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.9.)

### 5.5 Missing biology

The model has no plasticity or learning, no neuromodulation, no gap junctions, and no gait rhythm. The Strandbeest project saw no walking rhythm from the leg motor neurons. The review confirms this with much stronger evidence: `Lulzx--fly-brain` on two connectomes with scramble controls. `desktop-fly` gets irregular stepping from a small subgraph with adaptation and body feedback, which it does not call a gait. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.) Fewer than 1% of cell types have measured electrical properties.

### 5.6 What does work

Specific reflex-like pathways respond as expected in the reports read:

- Sugar taste neurons drive the feeding motor neuron [[MN9]].
- A looming stimulus drives the Giant Fiber escape neuron to about 300 Hz. A real loom evokes one or two Giant Fiber spikes, so sustained 300 Hz is a sign of an over-strong encoder. The clean response comes from injecting [[LC4]] and [[LPLC2]] directly while the rest of the optic lobe is silent. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)
- Directional visual motion drives the steering descending neuron [[DNa02]] asymmetrically (left versus right). [[DNa02]] also fires unequally at rest or under symmetric input in at least six reports, so an asymmetry alone is not evidence of steering. There is no direct T4/T5 to [[DNa02]] connection; the pathway that survives controls is HS cells (HSE, HSN, HSS) to [[DNa02]]. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)

---

## 6. How sensory input is wired

Feeding arbitrary data into arbitrary neurons produces meaningless activity. Projects avoid that by answering two questions for each input: which neurons, and what signal.

### 6.1 Which neurons

The datasets ship annotation tables giving each neuron's class, cell type, and side. These labels were assigned by neuroscientists from anatomy and from decades of experiments linking cell types to functions. Wiring an input means querying the table for a cell type and collecting the neuron IDs.

Example from the Strandbeest project: labellar taste neurons in MaleCNS are typed as 34 sugar, 17 water, 26 high-salt and 38 bitter cells. MaleCNS does not annotate taste modality. These counts come from mapping MaleCNS types to tastants through FlyWire's `cell_sub_class` (sugar [[LB3b]] and [[LB3c]], water [[LB3a]], high salt [[LB3d]], bitter [[LB1a]] to [[LB1d]]), which is an approximation. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.3.)

### 6.2 What signal

For most senses the native signal is a firing rate that rises with stimulus strength. Taste, smell, touch and body-position inputs are therefore fairly direct: choose the cell type and set a rate, implemented as Poisson spikes or an equivalent current. Calibration values come from the electrophysiology literature (for example, a resting rate of about 8 Hz for olfactory receptor neurons).

Smell needs one extra table: which receptor neuron types respond to which odors. Published odor-response datasets exist for this. None was checked during this research.

### 6.3 Vision

A fly eye is a low-resolution image sensor of several hundred lenses. MaleCNS has 892 columns in the right eye and 879 in the left; the 721 per eye that one project samples is the lattice size of FlyGym and flyvis, not the animal's. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.7.) Each lens maps to one column in the optic lobe. The native input format is a wide-angle brightness image resampled to that hexagonal grid, with each sample driving the photoreceptors of that column. Column positions can be recovered from the annotations: one project inferred receptor positions from the column-annotated cells they connect to. MaleCNS gives column indices for 12 to 15 medulla cell types only; T4, T5, photoreceptors, [[LPLC2]] and [[LC4]] have none, and no reviewed repository maps a column to a viewing direction. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.7.)

Driving photoreceptors is comparable to showing an image to a retina and needs little translation. It fails for the reason in section 5.1: the stages after the photoreceptors do not spike. Projects handle this in three ways.

| Approach | How it works | Trade-off |
|---|---|---|
| Inject at photoreceptors | Brightness per column drives photoreceptors. Some projects add extra tonic current or noise to compensate. | Downstream responses are weak or silent. |
| Process in ordinary code, inject later | Compute the features that the early visual system would compute, then drive the cell types that carry those features. | Works in the reports read. Gains are hand-set and it bypasses the connectome's early visual wiring. |
| Use flyvis for the early stages | flyvis is a trained, connectome-constrained model of the optic lobe. Its per-cell-type, per-column output drives the matching connectome neurons. | Most principled. Adds a PyTorch dependency. Converting its graded output to spiking drive is still an assumption. |

Details of the second approach, from the Strandbeest project:

- The camera frame is split into a left and right eye, each about 150° wide with 15° overlap.
- Optic flow is computed with the Farnebäck algorithm at low resolution. Each eye's flow drives the matching direction-selective T4/T5 subtype (four directions).
- Looming is measured as robust radial expansion of the flow (median, a coherence requirement, 120 ms persistence). The expanding patch's angular size drives [[LPLC2]] at 0.2 mV per degree. Its growth rate drives [[LC4]] at 0.35 mV per degree per second. Both are capped at 30 mV.
- Small dark moving objects drive LC9 and LC10 cell types.
- Flow also drives lobula-plate cells ([[LLPC1]], LPC1) that connect directly to the steering neuron [[DNa02]]. The review adds the HS cells (HSE, HSN, HSS; 6 cells), which reach [[DNa02]] directly and are missing from this list. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)

Details of the third approach, from another project: 2 × 721 rays feed flyvis at 50 Hz, and its output drives about 62,000 optic-lobe neurons matched by cell type and retinotopic column.

Limits: none of the vision encoders read is validated end to end, and cameras lack the ultraviolet channel that fly eyes use.

### 6.4 Body senses used for closed-loop feedback

From the Strandbeest project:

- IMU tilt drives the gravity-sensing cells of Johnston's organ (type JO-CE) in the antennae. Roll is split between the two antennae and pitch goes to both. MaleCNS has no type `JO-CE`; the cells are selected by `class == 'mechanosensory' and subclass == 'wind_gravity'` (475 cells). Driving them drives the antennal grooming circuit, which is the pathway Shiu validated these cells on. JO-C and JO-E have opposite preferred directions, so merging them loses the sign of pitch. No reviewed project feeds tilt into these cells successfully. (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.3 and 3.7.)
- Each side's actual wheel speed drives that side's leg chordotonal (joint position and movement) neurons. This feedback has side effects: in one project driving proprioceptors moved unrelated readouts by 37 to 81%, and in another self-generated touch made walking self-sustaining until it was scaled down by 85% during stepping. "Chordotonal" also mixes position, movement and vibration cells; the movement types are the faithful choice for a speed signal. (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.3 and 3.7.)
- The gyroscope is logged but not fed in. A fly's halteres work as gyroscopes only in flight, and in the graph the haltere neurons connect mainly to wing motor neurons. An earlier version that fed the gyroscope into haltere cells created a positive feedback loop that never settled.

---

## 7. How motor output is read

Two readout points are in use.

**Descending neurons.** Most projects read a few named neurons with hand-set gains:

| Neuron | Used for |
|---|---|
| [[DNa02]] (left minus right) | Turning |
| [[DNa01]] | Turning (some projects) |
| [[DNg100]], [[DNg97]] (oDN1) | Forward walking |
| [[DNp09]] | Used for forward walking by several projects; a poor forward neuron (see note) |
| MDN | Backward walking |
| Giant Fiber ([[DNp01]]) | Escape |

Note on the table: the forward row first read "[[DNp09]], [[DNg100]], oDN1". oDN1 is [[DNg97]]. The MaleCNS authors label [[DNg100]] and [[DNg97]] "walking" and [[DNp09]] "defensive responses, forwards turning, halting", and [[DNp09]] stayed silent under visual input in two MaleCNS projects. The Giant Fiber needs a real event detector (a threshold, a refractory period and a lock-out): it is not silent outside escapes in every model, and it carries no direction. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)

**Motor neurons.** MaleCNS includes 815 motor neurons. The Strandbeest project pools them by body part and muscle group. It reads throttle from the leg motor pools and steering from [[DNa02]], because the left-right difference is clear at [[DNa02]] and washed out in the leg pools. Three projects have since measured that throttle from leg motor pools reads the nerve cord's own background activity, not a walking command. Forward drive should come from descending neurons. If motor neurons are read at all, the wiring-specific quantity is the flexor-minus-extensor difference at one joint. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)

Decoding practices reported:

- Subtract a slow-moving baseline from each rate (time constant about 4 to 5 seconds), so the output reflects changes and not the persistent background firing. For a left-minus-right readout this is not enough: after rest is subtracted, two silent neurons read as a fixed turn command. The decoder must fade its output when the neurons it reads go quiet, for example by scaling with `min(1, (L + R) / (restL + restR))`. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)
- Apply a dead band before mapping to actuator commands.
- Require a reverse command to persist for a whole window. A two-tick burst of MDN during a looming stimulus had caused a third of a second of full reverse.
- The model turns left more readily than right when driven through T4/T5. The asymmetry disappears when driven through [[LLPC1]]. This is one case of a wider standing bias: [[DNa02]] fires unequally at rest or under symmetric input in at least six reports, on both datasets, to the right in one project and to the left in another. Working projects remove it with a slow baseline (4 to 8 s) or a start-up calibration. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.6.)

Hexapods and other legged robots should receive high-level commands only (turn, forward, stop, escape) that feed the robot's own gait controller, because the model produces no gait rhythm.

---

## 8. Proposed architecture

Note (2026-11-13): superseded. The architecture now in force is in [[plan|plan.md]] section [[plan#4. Architecture|4]], with the decisions behind it in section 3. The corrections marked below are to facts only.

### 8.1 Layers

1. **Core library** (pip-installable, no ROS dependency): the simulation kernel, the port catalog, encoders and decoders, and the device protocols.
2. **ROS 2 adapter package**: a small node that subscribes to sensor topics, steps the brain on a timer, and publishes commands.
3. **Wiring file**: a YAML file that maps a robot's signals to ports with gains. People can share one per robot model.

Reasons to keep ROS out of the core: many hobby robots are a microcontroller with no ROS (the Strandbeest rig uses plain UDP to an ESP32-class controller), and ROS installs are tied to specific operating system and Python versions.

### 8.2 Device, port, encoder

A device object should not touch neurons directly. The proposal separates three things:

- **Device**: a user object conforming to a protocol. It reads or writes plain arrays (an image, a tilt angle, a pair of wheel speeds) and knows nothing about neurons.
- **Port**: a named neuron population selected by an annotation query, with the literature source for its function and a definition of its native signal (for example "front-to-back visual motion, degrees per second, per eye").
- **Encoder or decoder**: converts device values into drive on a port, or spike counts from a port into device values. Decoders include baseline subtraction and dead bands.

The port catalog and the encoders are where most of the library's value would be.

### 8.3 Anatomical and arbitrary modes

When a signal has an anatomical counterpart (camera, tilt, touch), the port should be the neurons that carry that signal in the fly. When it has none (for example a stock price), the connectome acts as a fixed recurrent network and a trained readout does the work. The library should label these two modes separately so users know which one they are in.

### 8.4 Timing

Use a fixed tick. The Strandbeest rig runs 20 ms of fly time per tick: read sensors, step the brain 200 times at 0.1 ms, send outputs. (That is where the project's 20 ms comes from. It is the rig's number and not the fly's: what should stand in its place is [[Q030 the tick|Q030]], opened 2026-11-15.)

Two modes are needed:

- **Lockstep**: for simulated environments. The environment and the brain advance together and wall-clock time does not matter.
- **Wall clock**: for hardware. If the brain runs faster than real time the loop sleeps. The behavior when it runs slower needs a decision (section 16).

Sensors arrive at different rates (a camera may deliver 5 frames per second while the tick is 50 Hz). Holding the most recent sample between updates is one of three options seen. `flybody` averages fast sensors over the control step, and holding the last sample of a contact sensor reports 0 or 1 by luck. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)

Python callbacks should run once per tick, never once per 0.1 ms substep.

### 8.5 Safety defaults

- Limits on every actuator output.
- A watchdog: the Strandbeest robot stops its motors after 500 ms without a command.
- An emergency stop input.
- The escape reflex can command full speed, so it needs its own limit.

### 8.6 Visualization

Publish per-port firing rates so users can watch brain activity in standard tools. The Strandbeest project displays all 815 motor neurons on a 16 × 16 LED panel laid out as the fly's body.

### 8.7 Built-in controls

Include a degree-preserving rewired version of the graph, and possibly a shuffled-sign version, as one-line options. They let a user test whether the real wiring contributes to the behavior they observe (section 5.4). A rewired graph at the same weight proves little by itself, and can also tie with the real graph. The review lists cheaper and more diagnostic controls that this section omits: blank input, frozen input, inputs disconnected, recurrence off, all edges removed, actuator detached, crossed sides, and the trivial rule as a baseline. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.9.)

---

## 9. Starting port catalog

Note (2026-11-13): superseded by the channel list and literature harness in [[plan|plan.md]] section [[plan#6. Phases|6]], phase 4. Checked MaleCNS selectors and counts are in [[reference review|reference-review.md]] section 3.3.

| Robot side | Fly side | Evidence |
|---|---|---|
| Camera | T4/T5 motion detectors and [[LC4]]/[[LPLC2]] looming detectors, via optic flow | Used in the Strandbeest rig |
| Camera | Small-object cells LC9, LC10 | Used in the Strandbeest rig; produces only a brief response |
| IMU tilt | Johnston's organ gravity cells (JO-CE) | Used in the Strandbeest rig. Treat as proposed; expect antennal grooming as a side effect (see note) |
| Wheel or joint speeds | Leg chordotonal neurons | Used in the Strandbeest rig |
| Turn rate command | [[DNa02]], left minus right | Used in the Strandbeest rig and several others |
| [[walking speed\|Forward speed]] command | [[DNg100]] and [[DNg97]], with [[DNp09]] optional. Not leg motor pools (see note) | Weak in the Strandbeest rig |
| Reverse command | MDN | Used in several projects |
| Discrete "startle" event | Giant Fiber | Responds strongly in the Strandbeest rig. Needs an event detector (see note) |
| Discrete "feed" event | [[MN9]] proboscis motor neuron | The Shiu validation pathway |
| "Food" sensor (any scalar: light, gas, color patch) | Sugar taste neurons or olfactory receptor neurons | Sugar pathway validated by Shiu; mapping a robot sensor to it is a proposal |
| Bump switch | Touch (bristle or tarsal) neurons | Proposal, untested |
| Microphone | Auditory neurons of Johnston's organ | Proposal, untested |
| Temperature sensor | Thermosensory neurons | Proposal, untested |
| Range sensor (ultrasonic, lidar) | Looming detectors, by converting range rate into apparent angular expansion | Proposal, untested. Flies have no ranging sense. |

Note on the table: three rows were corrected. (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.3, 3.6 and 3.7.)

- Tilt: MaleCNS has no `JO-CE` type (the selector is `subclass == 'wind_gravity'`), and driving these cells drives the antennal grooming circuit.
- [[walking speed|Forward speed]]: the row first read "[[DNp09]] and related descending neurons, or leg motor pools". [[DNp09]] is a poor forward neuron, and leg motor pools read the nerve cord's own background activity.
- Startle: a sustained strong Giant Fiber response is a sign of an over-strong encoder. Working projects add a threshold, a refractory period and a lock-out.
- The turn row is unchanged but needs the baseline and silence gate described in section 7.

Suggested robot profiles:

1. Two-wheel rover with camera and IMU, controlled through velocity commands. This is the first target.
2. Legged robot, receiving high-level commands only.
3. Custom, through the Python protocols.

---

## 10. ROS 2 integration

Note (2026-11-13): superseded for the first version. No ROS 2 node or hardware bridge ships in it; see [[plan|plan.md]] section 2.

ROS 2 is suggested as an adapter, not as the core.

What ROS 2 provides:

- Standard message types that replace custom protocols: `sensor_msgs/Image`, `sensor_msgs/Imu`, `sensor_msgs/Range`, `sensor_msgs/LaserScan`, `sensor_msgs/JointState` and `nav_msgs/Odometry` as inputs, and `geometry_msgs/Twist` on `cmd_vel` as the main output.
- Networking between a computer that runs the brain and a robot that is a separate computer.
- Existing simulators and visualization tools.

Sketch of the node:

- Subscribes to the configured sensor topics using sensor-data quality-of-service settings.
- Steps the brain on a timer (for example 50 Hz).
- Publishes `cmd_vel`, discrete event topics (startle, feed), and a per-port firing-rate topic for visualization.
- Supports simulated time so it can run against a robot simulator.
- Loads the connectome at startup, which takes seconds, so a lifecycle node may be appropriate.

A robot that already uses a standard differential-drive controller needs nothing else, because that controller consumes `cmd_vel`.

Distributions as of this research (https://docs.ros.org/en/humble/Releases.html):

| Distribution | Released | Supported until | Notes |
|---|---|---|---|
| Lyrical Luth | May 2026 | May 2031 | Long-term support. Requires Python 3.12 to 3.14. |
| Kilted Kaiju | May 2025 | December 2026 | |
| Jazzy Jalisco | May 2024 | May 2029 | Long-term support. |
| Humble Hawksbill | May 2022 | May 2027 | Long-term support. |

Suggested targets: Jazzy and Lyrical. ROS 1 is past end of life.

A known friction point: ROS nodes run on the system Python that the distribution was built for, so the pip-installed core library must be available to that interpreter.

---

## 11. Simulation engine

Note (2026-11-13): the kernel design, tests and speed targets now in force are in [[plan|plan.md]] section [[plan#6. Phases|6]], phase 2. The proposals in 11.1, 11.2 and 11.5 are superseded where they differ.

### 11.1 Requirements

- A stepping interface: advance by one tick, accept input drive, return spike counts. Batch-oriented simulators are a poor fit for closed-loop control.
- For hardware use, at least real-time speed at the chosen step size. Real time at 0.1 ms steps means 10,000 steps per second.
- Installable with pip, without a GPU toolchain.
- Deterministic results for a given seed.

### 11.2 Why Rust with PyO3 is reasonable

The kernel is small. The main advantages over existing simulators are distribution (prebuilt wheels with no compiler or CUDA requirement) and a stepping interface designed for closed loops.

Binding guidance:

- Release the Python GIL while the Rust step runs.
- Exchange NumPy arrays without copying (`rust-numpy`).
- Call into Python once per tick at most.
- Build with `maturin`.

### 11.3 Kernel techniques reported by other projects

- Store weights once in compressed sparse row form. Weights are integer contact counts multiplied by one scalar, so they can be stored as small integers.
- Propagate spikes event by event. Only neurons that fired touch their outgoing connections.
- Store delayed spikes as lists of neuron indices in a ring buffer, not as dense per-neuron arrays. This works because the delay is the same for all connections.
- Keep the refractory counter as an 8-bit step counter. The review did not find this in `doomfly`, which uses a 16-bit counter and float32 weights; integer contact counts appear in `fly-brain-minecraft` and `drosophila-brain-mlx`. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)
- Compact the list of spiking neurons inside the update loop instead of building a dense mask.
- Maintain an "active set" and skip neurons that are at rest with no pending input. Only the exact forms are safe: a cell is dropped only when it provably cannot reach threshold. An approximate version diverged by 0.5% in spike count in one report, and with vision connected about 120,000 cells stay awake anyway. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)
- Use integer weights where bit-identical results across backends matter.

One further reduction is an inference from this research and has not been tested: if a camera encoder replaces the early visual stages (section 6.3), the neurons of those stages can be left out of the kernel. The injection populations and everything downstream must be kept. This could remove a large share of the network.

### 11.4 Performance reported by other projects

All figures are for the full network at 0.1 ms steps and are self-reported.

| Implementation | Hardware | Speed relative to real time | Source |
|---|---|---|---|
| numba, CPU | Desktop PC | 0.23× | Strandbeest project |
| GeNN (PyGeNN) | RTX 3070 Ti | 1.46× | Strandbeest project |
| GeNN | RTX 4070 | 2.0× | Eon benchmarks, as cited by the Strandbeest project |
| Brian2CUDA | RTX 4070 | 0.27× | Same |
| PyTorch | RTX 4070 | 0.10× | Same |
| Hand-written Triton kernels | RTX 3060 | 1.42× with synaptic delays. 2.4× for one fly and 8.9× aggregate at batch 4 without them (see note) | annel0/flybrain |

Note on the table (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.10 and 5.3.):

- The `flybrain` figures of 2.4× and 8.9× are for a kernel without synaptic delay, and 8.9× also needs half-precision state with a rate bias.
- The Eon benchmark figures are on FlyWire under a sugar drive, with about 400 active neurons of 138,639. Cost scales with spikes, so they are an upper bound for a loop with vision. The review records the Eon GeNN figure as 1.9×.

The estimate first given here, that a vectorized, multithreaded Rust CPU kernel should reach real time for one fly on a current desktop or laptop processor, is unsupported so far. No single-brain CPU kernel in the references runs MaleCNS in real time at 0.1 ms. Figures reported by the projects: `doomfly` (single-thread C++, M1 Pro, MaleCNS with vision) 0.2 to 0.66×; `fly-brain-minecraft` (8 threads, 0.5 ms step, graph of 5 or more contacts) 0.8 to 1.5×; `Lulzx--fly-brain` (single-thread WebAssembly, 0.5 ms step, graph of 3 or more contacts) about 2.8× for the kernel alone. The nearest evidence for real time is at 0.5 ms. [[plan|plan.md]] section [[plan#6. Phases|6]], phase 2 sets real time under sparse drive as a target to measure, not a promise. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 5.3.)

### 11.5 Backend options

The kernel should sit behind an interface so backends can be swapped and compared.

| Backend | Platforms | Notes |
|---|---|---|
| Python reference (NumPy, numba or PyTorch) | All | Slow. Used as the correctness reference. |
| Rust CPU | All | Suggested main backend. |
| wgpu compute shaders from Rust | Metal, Vulkan, DirectX 12 | One GPU backend for most robot computers. |
| GeNN or other CUDA simulators | NVIDIA only | Fast and proven, but needs a CUDA toolchain. |
| PyTorch (including MPS) or MLX | Varies | Easiest to write. Likely too slow at 0.1 ms steps because each step pays framework overhead. |

GPU notes:

- A GPU mainly helps when running several brains at once or doing parameter sweeps. For a single brain, per-step dispatch overhead is large compared with the work in a step.
- In a compute shader, many spikes add to the same target neuron in parallel. The WGSL shader language has integer atomics only. Integer contact-count weights make that workable: accumulate integer contacts atomically and scale to millivolts in the neuron update.
- Encode all substeps of a tick in one GPU submission and read results back once per tick. One project measured the opposite for a long buffer: one 200-step command buffer was 27% slower than ten of 20 steps (`closed-loop-fly`). (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)
- Measured figures for a spiking kernel on Metal now exist. `drosophila-brain-mlx` on an M4 Pro: 3.4× real time on FlyWire with a sparse drive, 0.86× on MaleCNS under a heavy drive. `flyverse-core`: 0.29× on MaleCNS at a 0.5 ms step. (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections 3.10 and 5.3.)

### 11.6 Step size

Most projects that follow Shiu use 0.1 ms. Three MaleCNS projects run at 0.5 ms, where the delay becomes 2.0 ms; none validated that against 0.1 ms. One project measured rates 3.7% lower and Kenyon cell recruitment 8.8% lower at 0.2 ms than at 0.1 ms. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 5.3.) At least one project uses 1 ms steps, and one uses 20 ms, which turns the network into a rate model. A larger step is cheaper but changes spike timing relative to the 1.8 ms delay and 2.2 ms refractory period. Any change needs to be checked against the validation target.

---

## 12. Dependencies

Note (2026-11-13): superseded where it differs. The crates and what each depends on are set in [[plan|plan.md]] section 4.

**Data preparation**

- `pyarrow` to read Feather and Parquet files.
- `numpy`, `scipy` for sparse matrices.
- `pandas` or `polars` for annotation tables.
- A checksummed download cache (for example `pooch` with `platformdirs`).

**Core**

- Rust crates: `pyo3`, `numpy` (rust-numpy), `rayon`, a SIMD approach, `memmap2` for loading the prebuilt graph, `rand`.
- Build: `maturin`.
- Python runtime: `numpy`.

**Optional extras**

- `gymnasium` for a lockstep environment adapter.
- `mujoco` with `flygym` or `flybody` for simulated fly bodies. FlyGym 2.x dropped the Gymnasium interface and has no olfaction in code. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)
- `flyvis` (PyTorch) as a visual front end.
- `opencv-python` for camera encoders and optic flow.
- `neuprint-python`, `caveclient`, `fafbseg` for live queries. These need accounts and tokens and should stay out of the default path. One reviewed project uses `neuprint-python` with `token="anonymous"` for `male-cns:v1.0`. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)
- `navis` for neuron morphology and visualization.
- `rclpy` and ROS message packages, in the ROS adapter only.
- `wgpu` (Rust crate) for the GPU backend.

**Prebuilt graph**

Building the graph from the 1.1 GB weights file takes time. A cached binary (row pointers, target indices, integer weights, neuron table) of roughly 200 MB can be produced once per dataset version. CC-BY permits redistributing derived data with attribution, and other projects host such derived files. This holds for MaleCNS. FlyWire data may be CC BY-NC (section 14), which matters if files derived from FlyWire are ever redistributed. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)

---

## 13. Prior art and reference projects

A curated list of community projects: https://github.com/cobanov/awesome-fly

### 13.1 Closest in scope

| Project | What it is | Relevance |
|---|---|---|
| [flyconn](https://pypi.org/project/flyconn/) ([source](https://github.com/moiz-lakkadkutta/flyconn)) | Pre-alpha Python toolkit, Apache-2.0. Harmonized offline data layer for MaleCNS, FlyWire, hemibrain, MANC and BANC, signed graphs, a LIF simulator, and declarative experiments. | Overlaps with the data layer and simulator. Its PyPI page does not mention closed-loop input and output. Review before writing a data layer. Only the PyPI page was read. |
| [Strandbeest rig](https://boat.horse/fly/) | MaleCNS simulation driving a physical walking robot with camera, IMU and wheel-speed feedback. | The closest existing example of the target use. Source of many findings in this document. |
| [AxonWeave](https://github.com/dhakalnirajan/axonweave) | Python library exposing MaleCNS as a sparse substrate for NumPy, PyTorch and TensorFlow. | Listing description only. |
| [Connectome OS](https://github.com/ruvnet/Connectome-OS) | Listed as a Rust LIF runtime and debugging interface for FlyWire graphs. The repository contains a README and two screenshots, no code. | Low. |
| `flyverse-core` | MaleCNS brain and nerve cord toolkit with typed senses and motor readouts. PyTorch, MIT. | Same goal as this project; the main comparison project. |

Note on the table: the Connectome OS row was corrected, and `flyverse-core` was added because it was not found during the original research. (Corrected 2026-11-13; see [[reference review|reference-review.md]] sections [[reference review#2. Summary: the findings that change the design|2]] and 3.10.)

### 13.2 Models and simulators

| Project | Notes |
|---|---|
| [Shiu et al. model](https://github.com/philshiu/Drosophila_brain_model) | Original research code, Brian2, MIT license. |
| [eonsystemspbc/fly-brain](https://github.com/eonsystemspbc/fly-brain) | The Shiu model on Brian2, Brian2CUDA, PyTorch, NEST GPU and GeNN, with benchmarks and comparison scripts. GPL-2.0-or-later. Ships FlyWire v783 model inputs. |
| [annel0/flybrain](https://github.com/annel0/flybrain) | Fast GPU simulator for MaleCNS, a replication of Shiu's published rates, a rewiring control, and a documented list of what the model cannot establish. MIT. |
| [Lulzx/fly-brain](https://github.com/Lulzx/fly-brain) | Browser simulation: MaleCNS LIF in WebAssembly, flybody physics, flyvis vision, an endogenous-activity module, and a neuromodulation module. MIT. |
| [FastFly](https://github.com/eonfathom/FastFly) | CUDA and CuPy simulator for FlyWire v783. Listing description only. |
| [MaleCNS on Apple MPS](https://github.com/seohyunjun/mps-malecns-model) | Experimental PyTorch MPS simulator. Listing description only. |
| [DOOMFLY](https://github.com/nftechie/doomfly) | MaleCNS connected to ViZDoom. The Strandbeest kernel is adapted from it. Listing description only. |
| [Fly64](https://github.com/ornata/fly) | MaleCNS connected to Super Mario 64. Listing description only. |
| [DesktopFly](https://github.com/DenisSergeevitch/desktop-fly) | Reads MaleCNS motor neurons for leg animation. Listing description only. |

### 13.3 Bodies and vision

| Project | Notes |
|---|---|
| [FlyGym / NeuroMechFly](https://github.com/NeLy-EPFL/flygym) | Biomechanical fly in MuJoCo with sensory interfaces. |
| [flybody](https://github.com/TuragaLab/flybody) | Anatomically detailed MuJoCo fly body with walking and flight environments. |
| [flyvis](https://github.com/TuragaLab/flyvis) | Connectome-constrained PyTorch models of the fly visual system, with pretrained models. |

### 13.4 Analysis and data access

| Project | Notes |
|---|---|
| [neuprint-python](https://github.com/connectome-neuprint/neuprint-python) | Client for neuPrint, which hosts MaleCNS. |
| [NAVis](https://github.com/navis-org/navis) | Neuron morphology analysis and visualization. |
| [connectome-interpreter](https://github.com/YijieYin/connectome_interpreter) | Effective connectivity, path finding, and differentiable models at whole-brain scale. |
| [CAVEclient](https://github.com/CAVEconnectome/CAVEclient) | Client for versioned FlyWire data. |
| [Codex](https://github.com/murthylab/codex) | Source of the FlyWire data explorer. |

### 13.5 Commentary on interpretation

- Brunton et al., "The digital sphinx: Can a worm brain control a fly body?" https://elifesciences.org/reviewed-preprints/111516
- Eon Systems, "How the Eon Team Produced a Virtual Embodied Fly." https://eon.systems/updates/embodied-brain-emulation
- "No, we haven't uploaded a fly yet." https://www.lesswrong.com/posts/ybwcxBRrsKavJB9Wz/no-we-haven-t-uploaded-a-fly-yet

---

## 14. Licensing

- MaleCNS data: CC-BY 4.0. Attribution is required. Derived graph files may be redistributed with attribution.
- FlyWire data: described as CC-BY by two third parties, but five reviewed repositories state CC BY-NC 4.0. Not checked at the source; check before redistributing anything derived from FlyWire. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.10.)
- Eon repository code: GPL-2.0-or-later. Do not copy from it if this project is to carry a permissive license.
- Shiu et al. original code: MIT. Port from this if needed.
- Strandbeest kernel: adapted from DOOMFLY, which is MIT.
- Good practice seen elsewhere: have result objects carry the citations of the datasets they depend on, and keep a separate data-licenses file.

This section is not legal advice.

---

## 15. Suggested build order

Note (2026-11-13): superseded by the phases in [[plan|plan.md]] section [[plan#6. Phases|6]] and the first steps in section 9.

1. **Data pipeline.** Convert the MaleCNS flat files, and the FlyWire files in Shiu format, into a cached sparse matrix and a neuron table with annotations.
2. **Reference kernel in Python.** Reproduce the published FlyWire firing rates (section 4.5). This is the correctness check for everything after it.
3. **Premise test.** Run the reference kernel in lockstep with a simulated two-wheel robot for 60 seconds. If the robot does nothing interesting after the first few seconds, the next task is the resting-state problem (section 5.2), before any Rust or ROS work.
4. **Port catalog, protocols and controls.** Implement device protocols, ports, encoders, decoders, and the rewiring control, with one open-loop demonstration.
5. **Rust kernel.** Match the reference kernel's output and benchmark it.
6. **Closed-loop adapters.** Wall-clock pacing, the ROS 2 node, a lockstep environment adapter, and one hardware example.
7. **Optional.** A flyvis front end or a graded-neuron model, and a wgpu backend.

Steps 1 to 4 need no Rust and test whether the port abstraction works.

---

## 16. Open questions

Note (2026-11-13): superseded. Questions 1 to 8 are answered or scheduled in [[plan|plan.md]] (decisions in section 3, scope in section 2, model experiments in section 6, phase 3) and in [[reference review|reference-review.md]] sections 4.3, 6 and 7. Questions 9 and 10 are not addressed there.

1. **Default behavior.** Should the default configuration be the unmodified connectome model, or should it include labeled engineered additions (adaptation, endogenous drive) so the robot behaves in an engaging way? This was asked and not yet answered.
2. **Resting state.** Which fix for the self-sustaining state is acceptable, and how will it be evaluated?
3. **Primary dataset.** MaleCNS is suggested. Confirm, and decide whether FlyWire is supported for more than validation.
4. **Weight and sign policy.** Adopt Shiu's values, the MaleCNS recalibration (0.30 to 0.32 mV), or make these configurable with named presets?
5. **Vision.** Start with encoder-based injection, flyvis, or both?
6. **Step size.** Keep 0.1 ms or allow larger steps?
7. **Falling behind real time.** In wall-clock mode, should the brain slow down relative to the world, skip substeps, or report an error?
8. **Transports beyond ROS.** Should the core ship serial, UDP or MQTT device helpers for microcontroller robots?
9. **Prebuilt graph hosting.** Where to host derived graph files, if at all.
10. **Relationship to flyconn.** Depend on it, borrow from it, or stay independent?

---

## 17. Sources and how far each was checked

### Read in full during this research

- awesome-fly list: https://github.com/cobanov/awesome-fly
- Eon fly-brain repository README: https://github.com/eonsystemspbc/fly-brain
- MaleCNS download page: https://male-cns.janelia.org/download/
- annel0/flybrain README: https://github.com/annel0/flybrain
- Lulzx/fly-brain README: https://github.com/Lulzx/fly-brain
- flyconn PyPI page: https://pypi.org/project/flyconn/
- Strandbeest write-up: https://boat.horse/fly/ (the page was cut off partway through its findings section)

### Known from search-result excerpts only

- Brunton et al., "The digital sphinx."
- Eon Systems blog post on the embodied fly, and the critiques of it.
- FlyWire v783 Zenodo record.
- BANC project description.
- ROS 2 distribution dates.

### Not read

These links were supplied at the start and were either blocked or not opened:

- https://www.reddit.com/r/SideProject/comments/1we8y3s/i_put_the_fly_brain_into_a_robot_strandbeest/ (blocked; the write-up at boat.horse appears to be the same project)
- https://www.reddit.com/r/neuro/comments/1rtb94j/flyputer_lightweight_bridge_for_the_eon_systems/ (blocked)
- https://research.google/blog/a-connectomics-milestone-mapping-the-complete-male-fruit-fly-brain/
- https://github.com/virtualflybrain and https://www.virtualflybrain.org/
- https://github.com/snedea/flybrain
- https://github.com/rootcastleco/fly-brain
- https://github.com/neilt93/Fly-Brain-AI
- https://github.com/lixiang1076/fly-brain
- https://neurokernel.github.io/
- https://github.com/FlyBrainLab/FlyBrainLab
- https://dev.to/kiranbasnal/comment/3f4e4
- https://github.com/xhoxe2/fly-brain
- https://github.com/topics/drosophila
- https://github.com/sjcabs/fly_connectome_data_tutorial
- https://github.com/blendi-remade/fly-brain-minecraft
- https://github.com/erojasoficial-byte/fly-brain
- https://github.com/abbosaliboev/fly-brain-drone
- https://flywire.ai/

### Reliability notes

- The Shiu model is peer reviewed. The Brunton et al. paper is a reviewed preprint.
- The Strandbeest write-up and annel0/flybrain are self-reported hobby projects. Both state that much of their text or code was produced by AI models. Their measurements have not been reproduced here.
- Entries marked "listing description only" were not opened. Their descriptions come from the awesome-fly list.
- Statements marked as estimates or inferences in sections 11.3 and 11.4, and the untested rows in section 9, originate from this research discussion and have no external source. The LIF equations in section 4.2 were in that group until they were corrected against the Shiu source. (Corrected 2026-11-13; see [[reference review|reference-review.md]] section 3.1.)