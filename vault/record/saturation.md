On the MaleCNS connectome the published model (Shiu et al. 2024) has two states: silent, and firing everywhere without end. Any input tested moves it from the first to the second, and it stays there after the input is removed. This page says what was measured, what is known about the cause, and what is still a hypothesis. It is the context for open question [[Q014 cause of runaway|Q014]] (`vault/question/`). Written 2026-11-14 from the measurements of 2026-11-13; the hypotheses were brought up to date on 2026-11-20, after the sources of the model's footing were read into the vault.

The measurements are in [[fidelity]], sections [[fidelity#5. MaleCNS under the published signs does not come back to rest|5]] to [[fidelity#8. Weight per contact and contact threshold|8]] and [[fidelity#11. The model presets|11]], and each can be re-run with `uv run validate <experiment>`. The experiment's name is given in brackets. Articles are cited as (Author Year) and listed in full in [[references]]; the statements about the fly were checked there on 2026-11-14, abstracts only.

## Contents

1. What happens
2. What it is not
3. What is known about the cause
4. Hypotheses
5. What neither state tells us
6. Next tests, in order of cost

---

## 1. What happens

Sugar is given to 34 taste neurons at 150 Hz for 300 ms, on a brain at rest (`onset`, 12 flies, published signs, weight 0.275 mV).

| Time | Spikes per second, whole network | Central brain, Hz per neuron | Optic lobe, Hz per neuron |
|---|---|---|---|
| 0 to 50 ms | 100 thousand | 2.4 | 0.0 |
| 50 to 100 ms | 1.08 million | 29.3 | 0.2 |
| 100 to 150 ms | 1.22 million | 33.1 | 0.2 |
| 300 to 350 ms, input removed | 1.21 million | 32.9 | 0.2 |
| 450 to 500 ms | 1.21 million | 32.9 | 0.2 |

- **It takes about 100 ms** to go from 34 driven neurons to 1.2 million spikes per second, in all 12 flies.
- **It does not stop.** The rate is the same 200 ms after the input ended. Runs longer than 1 s after the input were not made.
- **It does not depend on the input.** Bitter, light, smell and a looming object all end in the same state, at 1.0 to 1.2 million spikes per second (`presets`).
- **It is the central brain.** Neurons there fire at 33 Hz on average. The nerve cord is at 3 Hz and the optic lobe is almost silent.
- **It is not every neuron at its limit.** The network has 166,700 neurons, so 1.2 million spikes per second is 7 Hz per neuron on average. A neuron of this model can fire at up to about 450 Hz. "Saturated" here means the state has a ceiling that no further input raises, not that neurons fire as fast as they can.
- **At rest it is silent.** With no input no neuron fires, under every sign rule tested. The model has nothing that fires by itself.

Why this matters: a brain in this state carries no information about what it senses. Sugar and bitter give the same activity. And one fly then runs at 0.3 to 0.4 times real time, against 11 times when the network stays quiet ([[benchmarks]]).

## 2. What it is not

- **Not an error in our kernel.** The kernel matches Brian2 spike for spike on twelve small networks, and reproduces the authors' published results on FlyWire inside their own spread on all five experiments ([[fidelity]], sections [[fidelity#2. The kernel against Brian2|2]] and [[fidelity#3. The published results on FlyWire|3]]).
- **For sugar, not a property of the published model on the connectome it was built for.** On FlyWire v630 sugar at 100 Hz gives about 9,700 spikes per second and around 400 active neurons. **For smell it is** (found 2026-11-21): on FlyWire v783 the olfactory receptor neurons at their resting 2.2 Hz give 474 thousand spikes a second, in the antennal lobe and the mushroom body, and no more of the brain ([[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]; [[findings#39. The published model runs away on FlyWire too, when the nose fires at its resting rate|finding 39]]).
- **Not the build of our graph file.** An independent project's MaleCNS figures are reproduced on a graph built the same way as theirs ([[fidelity]], section [[fidelity#4. An independent result on MaleCNS|4]]). Other projects report the same runaway on MaleCNS and each works around it in its own way ([[reference review]], section 3.8).

So it has two parts. One is the published model's own, on any connectome: the antennal lobe and the mushroom body saturate as soon as the nose is not silent. The other is the published model's rules applied to this connectome: here the saturation takes the whole central brain, from any input.

## 3. What is known about the cause

Three changes each reduce it, and all three together remove it for sugar, bitter, light and smell. These are measured, not guessed.

| Change | What it does to the activity that remains after sugar | Experiment |
|---|---|---|
| Neurons with no usable transmitter prediction (3,177 neurons, 588,262 connections) have no effect, where the published rule makes them excitatory | From 1,214 thousand spikes per second to 187 thousand on average; some flies still run away and some do not | `signs` |
| The monoamine neurons (541 neurons, 435,541 connections) have no fast effect, where the published rule makes them excitatory | To 858 thousand alone; to 35 thousand together with the change above | `signs` |
| Weight per contact 0.2 mV in place of 0.275 mV, with the two changes above | To 0 | `weights` |
| The antennal lobe cell types [[lLN1_bc]] and [[GLNO]] made inhibitory, where the transmitter prediction says excitatory | Removes what remains after a smell, which no other change does | `sustainers`, `presets` |

Two more facts frame these:

- **Under the published signs no weight works.** At 0.125 mV the sugar pathway barely reaches the motor neuron (4.5 Hz) and nothing lasts. At 0.15 mV the pathway works (30 Hz) and the network runs away in every fly. There is no value between at which one happens without the other (`weights`).
- **A loop of mutually exciting neurons, once started, has nothing to stop it.** The model has no adaptation, no synaptic depression and no graded neurons. Where activity lasts, it is in identifiable loops: abdominal motor circuits after sugar, the flight motor circuit after a loom, Kenyon cells and antennal lobe local neurons after a smell (`sustainers`).

## 4. Hypotheses

Ordered by how much of the effect I expect each to explain. "Status" says whether anything has been measured.

### H1. The published sign rule fails towards excitation

The rule makes a neuron inhibitory if it is predicted to release [[GABA]] or [[glutamate]], and excitatory otherwise. "Otherwise" covers [[acetylcholine]], but also every neuron the prediction could not classify and every neuron that releases a modulator. Each of those is treated as fast excitation. An inhibitory neuron whose prediction failed therefore becomes an excitatory one.

- **Why it could matter more on MaleCNS:** MaleCNS has 588 thousand connections from unclassified neurons and 436 thousand from neurons that release a modulator. How that compares with FlyWire has not been counted.
- **Status: measured, and it is the largest single factor.** Section 3, first two rows. **With names, 2026-11-21:** of the cell types matched to FlyWire, 122 excite under the published rule where FlyWire's files have the type as inhibitory, most of them for want of a prediction here. Made inhibitory, they take the network after sugar from 1.2 million spikes a second to 45 thousand; four of them, eleven neurons, each bring the runaway back alone ([[GLNO]], ALBN1, AN07B004, GNG572; [[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]; [[findings#40. On MaleCNS the spread of the runaway hangs on the sign of a handful of cell types, most of them without a transmitter prediction|finding 40]]).
- **By lineage, 2026-11-24:** the unpredicted neurons that a lineage can speak for are mostly of GABA lineages (329 of 539 unique neurons, with 57 of glutamate lineages; corrected 2026-11-30 from 331/569/61 which double-counted 30 neurons present in both `itoleeHl` and `trumanHl`), so the rule's default errs towards excitation for most of them. Signed by lineage, with the rest of the unpredicted given no effect and the counts brought to FlyWire's, the network answers sugar and falls silent with no label taken from FlyWire ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]).
- **Not yet done:** the unpredicted neurons with no lineage, about 2,600.

### H2. The weight was fitted to a different graph

The weight of 0.275 mV per contact is the model's one free parameter, and the authors set it on FlyWire. MaleCNS records 1.9 times as many input contacts per neuron ([[plan]], section [[plan#8. Risks|8]]). The same weight then gives every neuron about twice the input, and a recurrent network has a sharp boundary between activity that dies out and activity that grows.

- **What the sources give for the ratio (read 2026-11-20):** the dataset's authors scale male connection weights by 0.79 to compare them with FlyWire's newer synapse set ([[Berg 2026#^c13]]), and by 0.581 in the preprint of the same article ([[Berg 2025#^c01]]); the male CNS has 1.49 times the synapses of FAFB's newer set ([[Scheffer 2025#^c03]]); identically raised flies differ by up to 30% ([[Scheffer 2025#^c05]]). None of these compares MaleCNS with the older FlyWire synapse set the weight was fitted on.
- **Status: measured.** With the weight scaled by each of those ratios the network still fires 490 to 840 thousand spikes a second after the input has ended; at this project's 1/1.9 it is at its boundary, some flies running away and some not ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]). The boundary on MaleCNS under the published signs lies between 0.125 and 0.15 mV, about half the published value, which is what a doubling of contacts predicts. But by the rule the authors chose the weight with, one motor neuron's rate at 100 Hz of sugar, MaleCNS wants the published weight to within a tenth ([[fidelity]], section [[fidelity#24. The runaway: the loop through the nerve cord, and the authors' rule for the weight|24]]): the path to the motor neuron and the brain's loops do not scale alike between the two connectomes. Counted directly, MaleCNS has 1.54 times FlyWire's contacts over matched pairs of cell types, 1.2 to 1.4 times on the paths to motor neurons and from the eye, and 2 to 2.5 times from the antennal lobe's local neurons, the Kenyon cells and the dopamine neurons and from a type onto itself; bringing those three classes to FlyWire's counts halves the saturated firing and does not end it ([[fidelity]], section [[fidelity#25. Where MaleCNS's extra contacts are, and a correction class by class|25]]). Brought to FlyWire's counts pair of cell types by pair, over three quarters of the brain's contacts, the network still fires at 407 thousand spikes a second after sugar; with FlyWire's signs for the 174 types that differ as well, it answers sugar and falls silent ([[fidelity]], section [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]]). The counts matter and are not the cause by themselves. But lowering the weight alone gives no working point (section 3), so this is not the whole cause.

### H3. Single neurons with a wrong sign

A transmitter prediction is made per neuron. When it is wrong for a neuron with many strong outputs, a whole inhibitory circuit turns excitatory. [[lLN1_bc]] is the measured example: 30 local neurons of the antennal lobe, predicted cholinergic, firing at 323 Hz in the loop that follows a smell. In the fly many local neurons of the antennal lobe release [[GABA]] and inhibit (Wilson and Laurent 2005).

- **What it comes down to, 2026-11-24:** with H1 and H2 dealt with, [[lLN1_bc]] is the one thing left: the antennal lobe saturates after a smell unless it inhibits ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]).
- **Read and run, 2026-11-24, later:** it is the class and not the type. By staining nearly all local neurons of the antennal lobe are GABAergic and one to four in a hundred cholinergic ([[Chou 2010#^c08]], [[Seki 2010#^c03]]), where both connectomes predict a third cholinergic; and the excitatory ones excite projection neurons electrically ([[Yaksi 2010#^c27]]). With every local neuron inhibitory the lobe follows its input on FlyWire ([[fidelity]], section [[fidelity#29. The antennal lobe: its local neurons' signs, on FlyWire and on MaleCNS|29]]; [[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]]).
- **Against it for this cell type:** a population of cholinergic, excitatory local neurons does exist in the antennal lobe (Shang et al. 2007). [[lLN1_bc]] may be that population, in which case its predicted sign is right and making it inhibitory, as `settled` does, is a fix that works for the wrong reason. Not resolved: [[Q012 lln1 bc sign|Q012]].

- **Status: measured for two cell types, by trial and not from the literature.** Making all twenty local-neuron types that are predicted cholinergic inhibitory does no better than the two.
- **Not yet done:** a list of large neurons whose predicted transmitter contradicts a published identification. Plan phase 10's survey covers it. The list of types whose sign differs between the two connectomes (174 names) is a first one, made on 2026-11-21 ([[fidelity]], section 26).

### H4. The fly's brakes are neurons this model cannot represent

Several of the fly's main sources of inhibition do not fire spikes. They release transmitter in proportion to their voltage. The clearest case is the mushroom body. One GABAergic neuron per side, APL, is excited by the Kenyon cells and inhibits them, and that loop keeps their odour responses sparse ([[Lin 2014|Lin et al. 2014]]). APL does not fire spikes, and its inhibition is local within the neuron (Amin et al. 2020). In this model a neuron has no effect until it crosses threshold, and then has its full effect. A graded brake becomes either absent or all-or-nothing.

- **What points to it:** in the runaway state the Kenyon cells fire at 76 Hz each. In a fly most Kenyon cells are silent most of the time.
- **From the fly (read 2026-11-20):** graded signalling is recorded in the optic lobe ([[graded transmission]]); for the mushroom body no source has been read into the vault, and the two cited above were read as abstracts.
- **Status: not tested.** A test needs either a graded neuron in the kernel (plan rule 14 allows a different neuron model) or a stand-in, such as a per-type gain. Since APL's inhibition is local, one gain for all Kenyon cells would be a coarse stand-in. MaleCNS has the two APL neurons, predicted GABAergic, so the sign is right and what is missing is the graded release.

### H5. The loop through the nerve cord

FlyWire is a brain. MaleCNS is a brain and a nerve cord, with the ascending neurons that carry signals back up. That closes loops (brain, descending neurons, cord, ascending neurons, brain) that do not exist in the graph the model was tuned on.

- **Against it:** the runaway state sits in the central brain at 33 Hz while the cord is at 3 Hz.
- **Status: tested 2026-11-20 and not the cause.** With the ascending neurons silenced, or the whole nerve cord, the central brain still runs away to the same 33 Hz a neuron ([[fidelity]], section [[fidelity#24. The runaway: the loop through the nerve cord, and the authors' rule for the weight|24]]; [[findings#37. The runaway is the brain's own: taking away the nerve cord does not end it, and the authors' rule for the weight gives the published weight again|finding 37]]).

### H6. A connection's strength grows without limit with its contact count

The model's connection strength is the contact count times the weight. A connection of 100 contacts delivers 27.5 mV, four times the 7 mV between rest and threshold, so one spike in the first neuron guarantees one in the second. Real synapses do not add up this way: release is unreliable and weakens with use.

- **From the fly (read 2026-11-20):** within one receiving cell, in a model built from its reconstruction with the same conductance at every synapse, the potential a connection gives rises in step with its count ([[Tobin 2017#^c21]]). Between receiving cells it does not: one synapse's effect is smaller in the larger cell, and the larger cells have more synapses to a connection, so that the connection's effect comes out alike ([[Tobin 2017#^c26]]). Across 135 recorded pairs of another circuit, the count divided by the receiving cell's surface predicts the measured potential ([[Liu 2022#^c09]]). A count times one weight therefore overstates connections onto large cells. Nothing read measures a connection of a hundred contacts.
- **Status: not tested.** The test is a graph policy that compresses counts (a cap, or a square root) and a repeat of `weights`.

### H7. Nothing in the model ends activity once it starts

This is less a cause than the reason the other causes are fatal. With adaptation or synaptic depression a burst of activity would tire and stop, and the network could sit near the boundary of H2 without crossing it for good.

- **From the fly (read 2026-11-20):** the synapse from olfactory receptor neurons onto projection neurons depresses with use, each spike leaving 0.72 of the strength, which recovers with a time constant of 2.4 s ([[Kazama 2009#^c23]], [[Kazama 2009#^c28]]); [[short-term plasticity]] has the rest. No source measured a fly neuron's own adaptation to a steady current ([[spike-frequency adaptation]]). A model of macaque cortex names the lack of adaptation and plasticity as what lets its high-activity state stand ([[Schuecker 2017#^c37]]).
- **Status: not tested.** It is a change to the neuron model (plan rule 14) and would have to be checked against Brian2 like the rest of the kernel.

## 5. What neither state tells us

- **Silence is not the fly's resting state either.** A real brain is active without stimulation: many neurons fire at a few spikes per second, some are pacemakers, and a fly that is awake is always sensing something. Its legs touch the ground, gravity pulls on its antennae, light reaches its eyes. A fly held in a void would not be quiet; losing contact with the ground is itself the signal that starts flight (from memory; [[Q003 loss of contact starts flight|Q003]]).
- **So the `settled` preset is a working point, not a claim of realism.** It shows that the published pathways still function when the network does not run away, and it runs fast. That it falls silent between stimuli says the model has no source of resting activity, which was already known.
- **The right target is in between:** low firing rates that depend on the input. No measurement from a fly has been compared with either preset on this connectome. Candidates are recorded firing rates of identified neurons (olfactory projection neurons, descending neurons during walking), and the fraction of Kenyon cells that answer an odour.
- **A first resting input has been run (2026-11-20).** With the olfactory receptor neurons firing at the spontaneous rate measured in the fly and nothing else, `settled` rests at a low steady rate, its projection neurons at 0.3 to 0.6 Hz against the fly's 1 to 5, and the published model runs away ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings#35. Given only the nose's own spontaneous firing, the settled preset rests at a low, steady rate and the published model runs away|finding 35]]). The table of rates to compare with is in [[spontaneous firing rate]].
- **Resting input from the rest of the body is untested.** Whether the standing fly's own senses (leg contact, load, gravity) give the model a resting state other than silence is a question for the body of plan phase 5. [[findings]] records what a first look showed. What a realistic resting state would be is [[Q016 resting state|Q016]].

## 6. Next tests, in order of cost

| Test | Hypothesis | Cost |
|---|---|---|
| Whether the antennal lobe's activity outlasts its input on FlyWire, and which connections carry it there | the model's own part | An hour |
| The transmitter of [[GLNO]], ALBN1, AN07B004, GNG572 and the four after them, at a source | H1, H3 | Reading |
| Record which cell classes fire in the first 100 ms, in order, to find where growth starts | H1, H3, H4 | An hour |
| A graph policy that compresses contact counts; repeat `weights` | H6 | Hours |
| Sign overrides from published transmitter identities | H3 | The literature survey of plan phase 10 |
| A graded neuron for APL and the local neurons | H4 | A change to the neuron model |
| Adaptation or synaptic depression | H7 | A change to the neuron model |
