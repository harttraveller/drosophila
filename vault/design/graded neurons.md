How a neuron that does not spike is simulated: one that holds a voltage about its resting level and releases transmitter all the time, more or less of it as the voltage moves. Designed and built on 2026-11-24 for the eye ([[Q023 photoreceptor columns|Q023]], limitations [[limitations#^B2|B2]] and [[limitations#^E3|E3]]); the code is [graded.rs:105](../../crates/drosophila-core/src/kernel/graded.rs#L105) `pub struct Release {`. It is something a run switches on, off in every preset, and the published model is untouched. **The first run showed that its one rule of release does not leave the cells in their working range** (section 10); that is open as [[Q032 where a graded cell rests|Q032]], and nothing was changed to hide it.

## Contents

1. What the fly has and the model lacks
2. What it is, in short
3. The cell
4. Its release, and what is not known about it
5. What a receiving cell does with it
6. Three ways for the kernel to carry it, and the one taken
7. The lazy kernel
8. How it is checked
9. In a variant and in the bench
10. The first experiment, written before the code, and what it gave
11. What it does not do, and what comes after

## 1. What the fly has and the model lacks

- **The first cells of the fly's eye do not spike.** The outer photoreceptors rest at −60 to −80 mV, depolarise smoothly by up to 40 to 75 mV with light, and settle 25 to 40 mV above the dark level under steady bright light ([[Juusola 2001#^c01]], [[Juusola 2001#^c05]]; the table in [[photoreceptor response]]). The cells of the lamina answer with a graded hyperpolarisation ([[Zheng 2006#^c05]]). Mi1 and Tm3 of the medulla depolarise to light and Tm1 and Tm2 hyperpolarise, in graded voltages recorded at the cell body ([[Behnia 2014#^c01]], [[Behnia 2014#^c05]]), and T4 shows no verified spike ([[Gruntman 2018#^c02]]). What the sources say cell by cell is in [[visual interneuron responses]] and [[graded transmission]].
- **These cells pass on both directions of a change.** L1 and L2 fall with light and rise with dark; the sign is turned over between L1 and Mi1 or Tm3 and kept between L2 and Tm1 or Tm2 ([[Yang 2016#^c21]]). A cell can only signal a fall if it was releasing before the fall. That release at rest is taken for granted by the sources and measured by none of them: no source read gives release against voltage for any of these cells ([[graded transmission]]; [[photoreceptor response]], "Release at rest").
- **In the model every neuron is the same spiking unit, silent unless driven.** Light on a photoreceptor makes it fire; its spikes inhibit the lamina cells, which were silent already; nothing follows ([[findings#30. Light on the inner photoreceptors goes nowhere|finding 30]]). Of 166,700 neurons, 95,501 are of the optic lobes ([[fidelity#31. What MaleCNS holds of the eye's first cells|fidelity, section 31]]).
- **Every model of the fly's early visual system that was read uses cells that do not spike**, each with its own rule for release: the voltage above a fixed −50 mV ([[Borst 2025#^c09]]), a sigmoid about −55 mV with a slope of 2 mV ([[Vieira 2026#^c22]], [[Vieira 2026#^c23]]), a threshold fitted for each cell type ([[Groschner 2022#^c20]]). These are the models' choices ([[visual system model]]).

## 2. What it is, in short

- **A set of neurons is marked graded.** A graded neuron has the same two equations as any other and never fires: no threshold, no reset, no refractory period.
- **It releases all the time, by its voltage.** Its release is a number of whole steps between zero and a ceiling, and it is above zero at rest.
- **A receiving neuron's synaptic variable is drawn towards the sum of its graded inputs' release**, each times its contacts and its sign, in place of towards zero. A spiking neuron and a graded one receive in the same way, and both still receive spikes as before.
- **Only changes travel.** When a graded neuron's release moves by a step, that change goes to its targets with the model's delay, as a spike does. A network in which nothing moves costs nothing.
- **Four constants are added to the model**, the same for every graded neuron. With no neuron marked graded a run is, bit for bit, what it is today.

## 3. The cell

The published model's neuron has a voltage `v` and a synaptic variable `g`:

```text
dv/dt = (v_rest - v + g) / tau_membrane
dg/dt = -g / tau_synapse
```

A graded neuron keeps both equations and the same constants. What is left out is the threshold, the reset and the refractory period: it is never frozen, and its voltage may stand above the threshold that would fire a spiking neuron.

- **Its rest and its time constant are the model's**, −52 mV and 20 ms, as for every neuron. The fly's are not those: a photoreceptor rests 8 to 25 mV lower, and its membrane's time constant is about 20 ms in the dark and 1 to 3 ms in bright light ([[Juusola 2001#^c41]]); the medulla cells were held near −60 mV by the experimenter ([[Behnia 2014#^c22]]). The kernel works in millivolts above rest, so a different rest changes nothing until something depends on the absolute voltage; a time constant for each kind of cell is a later change ([[membrane time constant]], the addition of 2026-11-24).
- **It has no conductances.** The fly's graded cells are held between reversal potentials, rectify, and some have currents that make a step response sag; one model, fitted to calcium signals, had about twice the error without such a current in the lamina's cells, about 7% against about 3% ([[Borst 2025#^c22]], [[Borst 2025#^c28]]). Here a voltage is a sum, as everywhere in the published model. What that costs is to be seen in the experiments and written down, not patched.

## 4. Its release, and what is not known about it

A graded neuron's release is its voltage above the point where release stops, cut off below at zero and above at a ceiling, in whole steps:

```text
release = clamp( nearest whole number to (v - v_rest + release_rest) / release_step, 0, release_span / release_step )
```

The nearest step and not the one below, so that a neuron exactly at rest is in the middle of a step and not on the edge of one, where the last digit of a voltage would decide.

| Constant | Unit | What it is | Proposed |
|---|---|---|---|
| `release_rest` | mV | How far above the point where its release stops a graded neuron is at rest. Zero means no release at rest | 20 |
| `release_span` | mV | The range of voltage over which release grows. Above it release is at its ceiling | 40 |
| `release_rate` | Hz/mV | What one millivolt of release is worth to a receiving neuron, as the rate of a spiking neuron with the same contacts | 10 |
| `release_step` | mV | The grain of the steps. A number for the arithmetic, not for the fly | 0.25 |

- **None of the first three is measured.** They are this project's, are the same for every graded neuron, and are departures, listed in [[deviations]], section [[deviations#10. Neurons that do not spike|10]]. Each has a stated reason and each is an arm of the first experiment:
    - **The span, 40 mV**: the working range of the graded cells that were recorded. A photoreceptor's steady response is 25 to 40 mV ([[Juusola 2001#^c05]]) and a lamina cell's hyperpolarisation up to 45 mV ([[Zheng 2006#^c06]]).
    - **The level at rest, 20 mV**: the middle of the span, so that a cell at rest can signal a rise and a fall equally. It is the assumption that takes no side. The sources say only that a fall is signalled ([[Yang 2016#^c21]]), and that release in the dark is supposed ([[Dau 2016#^c28]], [[Fendl 2020#^c29]], both interpretations).
    - **The rate, 10 Hz/mV**: chosen as the published weight was chosen, from one pathway, and then held for all. Under the preset `lineage` it makes a photoreceptor's steady depolarisation move an L1 cell, one with the median 123 contacts from outer photoreceptors and with nothing else acting on it, by the same number of millivolts the other way (our arithmetic: 0.16748 mV × 5 ms × 0.010 per ms and mV × 123 = 1.03). The one graded synapse measured on both sides in the sources read is that one, and the two responses are of like size: over 40 mV in the photoreceptor and up to 45 mV in the lamina cell, to a bright pulse ([[Zheng 2006#^c02]], [[Zheng 2006#^c06]]). It says nothing of how the gain depends on contrast or on time.
- **At rest a graded neuron then acts on its targets as a spiking neuron at 200 Hz would** (20 mV × 10 Hz/mV), and at its ceiling as one at 400 Hz. Whether that is too much is a question for the runs.
- **The rule is one line and has no knowledge of any cell type.** A cell type's own gain, as the fitted models use ([[Borst 2025#^c08]]), can be written in a variant today with `edges`, which scales the connections out of a group ([[bench]], section 2); nothing in the kernel is needed for it.

## 5. What a receiving cell does with it

Each neuron holds one whole number, its **pull**: the sum, over its graded senders, of signed contacts times the sender's release as it last arrived. The synaptic variable is drawn to the level the pull sets:

```text
dg/dt = (level - g) / tau_synapse
level = pull × release_step × release_rate × tau_synapse × weight
```

- **This is what a spike train of that rate would do, with the ripple left out.** A sender firing at rate `r` holds a target's `g` at a mean of `r × tau_synapse × weight × contacts`. `release_rate` turns a millivolt of release into that rate.
- **The weight per contact and the sign of a connection are the model's**, so a preset's correction of the contact counts and its sign rules reach graded connections as they reach spiking ones.
- **While the pull does not change, the equations have the same exact solution as before**, shifted: `v - level` and `g - level` decay as `v` and `g` do today. The kernel's exact step and its catch-up over many steps are used as they are, on the shifted pair.
- **The pull is a sum of whole numbers**, so it does not depend on the order in which changes arrive and cannot drift.
- A neuron that fires is reset as now, with `g` at zero; its pull stays, and `g` is drawn back to the level. A frozen neuron ignores spikes, as now, and keeps receiving changes of pull, since they are a state and not an event.

## 6. Three ways for the kernel to carry it, and the one taken

The cost is set by 10.9 million connections leaving the neurons of the optic lobes ([[fidelity#31. What MaleCNS holds of the eye's first cells|fidelity, section 31]]).

| Way | What it does | Deliveries over a connection, for each simulated second |
|---|---|---|
| Every step | Each graded neuron's release is added to each target at every step | 110,000 million, whatever the eye sees |
| Pulses | A graded neuron emits events at a rate that follows its voltage, each delivered as a spike | About 2,200 million at the release proposed for rest (95,501 neurons × 200 a second × 115 connections), whatever the eye sees, and the target's voltage ripples |
| Changes | A graded neuron sends only the change of its release, a step at a time | None while nothing changes. A neuron whose voltage moves 10 mV in 50 ms sends 800 changes a second at a step of 0.25 mV |

- **Taken: changes.** It is exact for the release as defined (a staircase), it has no ripple and no randomness, and a fly in the dark or before a still scene pays nothing for its eyes, which is what the lazy kernel is built on.
- **Its worst case is not cheap.** If every neuron of the optic lobes moved at the rate of the example, it would be about 8,800 million deliveries a second (our arithmetic), several times what the saturated published model costs. `release_step` is the dial between cost and grain. If that is not enough, the next step is to let a neuron send at most once in a set number of steps; it is not designed here.
- For scale, the published model on MaleCNS in its runaway fires 1.2 million spikes a second ([[saturation]]).

## 7. The lazy kernel

The lazy kernel skips a neuron that cannot fire without new input and brings it up to date in one go when something reaches it ([lazy.rs:49](../../crates/drosophila-core/src/kernel/lazy.rs#L49) `fn can_sleep(`). With a pull:

- **A spiking neuron may sleep** when its voltage, its synaptic variable and its level are all at or below the threshold. The voltage moves towards the synaptic variable and that towards the level, so none of them can carry it over. A level above the threshold keeps the neuron awake: it fires for as long as its graded inputs hold it there.
- **A graded neuron may sleep** when its voltage, its synaptic variable and its level all give the release it last sent. Its voltage stays between those three, and release never falls as voltage rises, so its release cannot change without new input.
- **What wakes either**: a spike arriving, an input event, or a change of pull. The neuron is first brought up to date under its old level, then the change is made.
- A neuron holding a current is always awake, as now.

The dense kernel does the same by going through every neuron at every step: it is the definition, and the lazy one must agree with it.

One step, with what is added in **bold**:

1. Update each neuron by the exact solution, **about its level**.
2. A spiking neuron above threshold fires. **A graded neuron works out its release; if it differs from what it last sent, the difference is put in transit.**
3. Spikes fired `delay` steps ago arrive. **Changes of release sent `delay` steps ago arrive and are added to their targets' pulls.**
4. External input events.
5. Reset of the neurons that fired.

A silenced graded neuron releases nothing: its targets' pulls lose what it was sending.

## 8. How it is checked

- **Against Brian2**, as the spiking kernel is ([[fidelity#2. The kernel against Brian2|fidelity, section 2]]): five small networks run there and stored as golden files, replayed here; the dense kernel in 64 bits gives the same spikes and the same voltages to a billionth of a millivolt at every step. Brian2 integrates the two equations with the level as a variable; the release, its transit and the pulls are a few lines of NumPy run inside each Brian2 step, because Brian2's synapses cannot carry the size of a change through a delay. That part is therefore written twice, in two languages, and not taken from Brian2 itself. The cases: a graded neuron releasing onto a spiking one that it holds above threshold; a chain of two graded neurons and a spiking one, where a rise in the first lets the third fire through a fall in the second; spikes arriving at a graded neuron that is carried past the threshold and does not fire; release cut off at zero and at the ceiling; a silenced graded neuron.
- **Dense against lazy**: the same spikes, the same releases and the same voltages to a millionth of a millivolt, on those cases and on a random network of both kinds of neuron (`crates/drosophila-core/tests/graded.rs`). A piece of the real graph with its optic lobe cells graded is not among the golden files yet.
- **Off means absent.** With no neuron graded the result hashes of `bench_kernel` are those of the commit before ([[benchmarks]]), and a checkpoint is byte for byte what it was. A fly with graded neurons writes them after everything else in its checkpoint.
- **The grain.** The same small network at `release_step` 0.25, 0.05 and 0.01 mV: a target's voltage differs from the finest by less than one and a half steps' worth. On the whole network it has not been varied.

## 9. In a variant and in the bench

- **`graded`** in a variant: a list of groups of neurons, chosen as everywhere in the bench by columns of the neuron table. Empty in every preset.
- **The four constants** are set under `model`, by name, like the others.
- **A measure of voltage.** The bench measures spikes. For cells that do not spike an experiment names groups under `read_voltage`, and the measure `v:<name>` is the group's mean voltage over the window, in millivolts above rest ([[bench]], section 3).
- **Which neurons a run marks** is the run's statement, and two are proposed as arms, since the sources do not settle it:
    - *recorded*: the types with a recording that shows a graded voltage, and the photoreceptors: R1 to R6, R7 and R8, L1, L2, Mi1, Tm3, Tm1, Tm2, T4. The inner photoreceptors are there by kind; no recording of them is among the sources read ([[photoreceptor types]]).
    - *optic lobe*: every intrinsic neuron of the optic lobes and every photoreceptor, as the models do ([[visual system model]]). That marks cells for which there is only a calcium signal or nothing, and one type that a review reports as spiking (Lawf2, [[Currier 2023#^c53]]).

## 10. The first experiment, written before the code, and what it gave

`crates/drosophila-core/experiments/light-through-graded-cells.json`, written with the hypotheses as arms before the kernel was changed ([[bench]], section 7). The brain alone; a current held on the photoreceptors that are in the dataset, standing for a step of light, as one of the models does ([[Borst 2025#^c14]]). It is an experimenter's input and every result from it is labelled so.

| Arm | What it tests |
|---|---|
| The preset as it is | Light reaches nothing ([[findings#30. Light on the inner photoreceptors goes nowhere|finding 30]]) |
| Graded, *recorded* set | Whether the recorded cells move the way they do in the fly |
| Graded, *optic lobe* set | The same with every cell between them graded |
| Graded, no release at rest (`release_rest` 0) | That a fall can only be passed on by a cell that was releasing: Mi1 and Tm3 should not rise |
| Graded, L1 excitatory | The sign a model gave L1 ([[Hoeller 2026#^c26]]) against the transmitter's: Mi1 and Tm3 should fall |
| Graded, `release_rate` halved and doubled | How much rests on the one number that was fitted |

Expectations, from recordings in the fly: L1 and L2 fall ([[Yang 2016#^c21]], [[Pang 2024#^c01]]); Mi1 and Tm3 rise ([[Behnia 2014#^c01]]); Tm1 and Tm2 fall ([[Behnia 2014#^c05]]). An expectation that is not met is a result about the model and is recorded as one.

**What it gave** ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]; [[findings#45. With cells that do not spike, light reaches the medulla, and the lamina moves as the fly's does; one rule of release for every cell leaves most of them below where their release stops|finding 45]]):

- Light reaches the cells after the photoreceptors for the first time. L1 and L2 fall and Tm3 rises, as in the fly. Mi1 does not rise and Tm1 does not fall.
- The two predictions of the mechanism hold: nothing rises without release at rest, and Mi1 and Tm3 fall with light if L1 is made excitatory.
- **The constants of section 4 contradict each other.** A sender releasing at the middle of its range, through a connection that moves its target by as much as it moves itself, holds the target 20 mV down at rest, which is the floor of the target's own release. The L1 cells that have photoreceptors are there in the dark, and so on average are L2, Mi1, Tm1 and Tm2. This could have been worked out from section 4 before the run and was not.
- Marking only the recorded cell types is worse than marking none: their release at rest drives the spiking cells between them.

## 11. What it does not do, and what comes after

- **It does not make the eye see.** More than half of the lamina's columns have no outer photoreceptor in the dataset ([[fidelity#31. What MaleCNS holds of the eye's first cells|fidelity, section 31]]), so light cannot enter the motion pathway where the fly's does. What stands in for the missing photoreceptors is a separate piece with its own statement in [[deviations]]: the light at the point a column looks at, put on the column's lamina cells as the outer photoreceptors would put it. Designed and built later the same day: [[outer photoreceptors]].
- **It does not turn light into a photoreceptor's voltage.** The fly's photoreceptor answers over nine decades of light within a range of 60 mV ([[Song 2017#^c22]]) and adapts within seconds ([[sensory adaptation]]). What the eye of the simulation puts on a photoreceptor, and how, is the next design; limitation [[limitations#^B10|B10]] stands until then.
- **It does not settle the sign of glutamate** ([[Q031 where glutamate excites|Q031]]). It makes the question testable in the eye for the first time: with release at rest, the sign of L1's glutamate decides whether Mi1 rises or falls with light.
- **No time course is promised.** The lamina cells' responses in the fly are transient and the medulla cells' are band-pass with peaks at 43 to 71 ms ([[Behnia 2014#^c15]], [[Behnia 2014#^c18]]). A unit with one time constant and no adaptation will get a time course only from the wiring. What it gets is to be measured.
- **It has one ground.** A graded cell releases by its voltage against a fixed level. In the blowfly the photoreceptor's terminal releases by its voltage against the space around it, whose potential moves with the light ([[Weckstrom 2010]]; [[limitations#^B13|B13]]). The span of 40 mV in section 4 was taken from voltages recorded against the body; by that article the synapse itself works over about 10 mV, a number it gives from an article that is not read ([[Q032 where a graded cell rests|Q032]]). Added 2026-11-24, after the first run; no constant was changed for it.
- **Where each column looks** is untouched ([[retinotopic map]], [[ommatidial optics]]).
- **Cells outside the eye that do not spike** (the mushroom body's APL, [[limitations#^B2|B2]]) can be marked by a run in the same way. No run does so yet.

**Order of work.** Done on 2026-11-24: the experiment file; the kernel, dense first, with its golden files; the lazy kernel; the bench's field and measure; the first run, recorded in [[fidelity]] and [[findings]]. Then, the same day: the stand-in for the outer photoreceptors ([[outer photoreceptors]]), so that single columns can be read. Next: [[Q032 where a graded cell rests|Q032]]. A decision note for a variant that marks cells graded, with every claim on [[graded transmission]] weighed, waits for that question: there is nothing yet that could be proposed as a preset.
