# Departures from the published model

Every place where this project does something the model of Shiu et al. (2024) does not. Articles are cited as (Author Year) and listed in full in `references.md`. Each entry says what was added, why, whether it is on by default, and what it is expected to do to how closely the simulated fly matches a real one. "Expected" is a hypothesis unless a measurement is cited.

With every entry here left unused, the kernel is the published model: it matches Brian2 spike for spike and its state is bit for bit the plain model's (`fidelity.md`, section 2). Add an entry when a departure is added.

## Contents

1. Summary table
2. A held current
3. The walking drive
4. Visual input at motion and loom cells
5. The `settled` preset
6. Parts that change nothing until used

---

## 1. Summary table

| Departure | Where | On by default | Expected effect on fidelity to the fly |
|---|---|---|---|
| A held current per neuron | Kernel | No. Used by harness entries of kind `current` | Mixed: closer for one neuron, further for a group. Section 2 |
| The walking drive | Literature harness, channel `walk_drive` | No. The body or the user sets it; 0 is off | Closer in behaviour, by a stand-in for something the model lacks. Section 3 |
| Visual input at motion and loom cells | Literature harness | Yes, in that harness | Further at the eye, closer downstream. Section 4 |
| The `settled` preset: five changes to signs and weight | Model preset | No. The default is the published model | Unknown. Section 5 |
| Per-fly gain, weight overlay, silencing; modulatory edges kept in the graph file | Kernel and graph file | Neutral until used | None until used. Section 6 |
| A step of 0.5 ms | Model constant | No | Further: readouts move by 2% to 18% on MaleCNS (`fidelity.md`, section 9) |
| 32-bit state; the lazy kernel | Kernel | Yes | None measurable: same spike counts (`fidelity.md`, sections 2 and 10) |

## 2. A held current

Decided 2026-11-13, during plan phase 4. Recorded here 2026-11-14.

**What the published model does.** A stimulus is random input events to chosen neurons at a given rate. Each event adds 68.75 mV to the neuron's voltage, about ten times the 7 mV between rest and threshold, so each event is a spike. A driven neuron loses its refractory period. In effect a driven neuron is replaced by a random spike train of the chosen rate, and nothing the network sends it changes that.

**What was added.** A neuron of a fly can be given a current, stated as the voltage above rest it would settle at with no other input. The equation gains one term: `dv/dt = (v_rest - v + g + i) / tau_membrane`. Below 7 mV the neuron does not fire from the current alone. Above it the neuron fires regularly, at a rate the equation sets (every 14.7 ms at 15 mV). The neuron keeps its threshold, reset and refractory period, and synaptic input adds to the current or works against it.

**Why.** Three uses needed it:

- **Signals that have a size, not a rate.** The harness connects a measurement (how fast a patch grows on the retina, in rad/s) to neurons through a gain. A current gives a graded response with a threshold. Reference projects that inject looming and image motion do it this way, and their gains are in millivolts.
- **Input the network can still shape.** A neuron under a current still listens. A neuron under random events does not. The walking drive (section 3) depends on this: sugar stops the walking neurons only because they are held by a current and not replaced by a spike train.
- **The prototype's encoders** were written against a current, and plan phase 4 ported them.

**How it was checked.** Brian2 runs the same equation, and the kernel matches it spike for spike (`crates/drosophila-core/tests/golden/held-current.json`). A fly that sets no current has the same state hash as before the term existed.

**Expected effect on fidelity.**

- **For one neuron: closer to the fly.** A sensory neuron in a fly is driven by a receptor current, which depolarises it by an amount that grows with the stimulus. A current is that. A forced spike train is further from it.
- **For a group of neurons: further from the fly, and in a known direction.** Every neuron given the same current fires at the same instants. Real neurons differ and are noisy, so their spikes are spread in time. Spikes that arrive together add up to more than spikes that arrive apart, so a group under a common current should drive its targets harder than the same group firing at the same rate in a fly. I expect downstream responses to be overstated. The Giant Fiber's 274 Hz under a loom (`fidelity.md`, section 13) is a candidate.
- **No variation between trials.** Flies given only currents are identical whatever their seed, so such results have no spread and cannot be given an error bar (`fidelity.md`, section 13).
- **No adaptation.** A real receptor's response decays under a constant stimulus: a fly's bristle neuron fires a burst and then slows while the bristle is held (Corfas and Dudai 1990). A held current does not decay.

**How to test the group effect.** Drive the loom cells once by current and once by random events at the rate the current produces, and compare the Giant Fiber. If the current gives more, add a small spread to each neuron's current and see whether the two agree. Not done.

## 3. The walking drive

Added 2026-11-14.

**What was added.** A sensor value, `walk_drive`, from 0 to 1. The literature harness turns it into a held current on two pairs of descending neurons, DNg100 and DNg97: 7 mV plus 4 mV times the value.

**Why.** The model is silent without input. Nothing in it fires by itself, so nothing starts a walk, and in a one-minute closed loop the fly stood still under both presets (`fidelity.md`, section 15). A real fly starts walking from inside: arousal, hunger, the time of day. The model has none of these. The drive stands in for them.

**Why these neurons.** In the fly, activating either pair starts forward walking, DNg100 (the article's BDN2) much more strongly, and it does so even in flies with the head removed. Only silencing BDN2 slows a walking fly, and its activity follows forward speed (Sapkal et al. 2024, full text read). The drive is the same intervention as that experiment, held instead of pulsed. The same article notes that flies without a head have no inherent drive to walk as intact flies do, which is the thing this drive stands in for. That the article's names are these MaleCNS types is taken from the MaleCNS neuron table.

**What is ours and not the literature's.** That the urge to walk arrives at these neurons at all (in a fly it arrives from neurons upstream of them), that it is a current, and its size.

**Expected effect on fidelity.**

- **Closer in what the fly does:** it walks, and the connectome then decides what interrupts the walk. Measured: sugar stops it and a loom turns it (`fidelity.md`, section 16).
- **Not closer in why it walks.** The decision to walk is supplied, and the result must be labelled so. Anything that depends on when a fly chooses to walk or stop by itself is outside what this can show.
- **Skips a stage.** Whatever the fly's brain does upstream of these neurons to gate walking is bypassed.

## 4. Visual input at motion and loom cells

The literature harness does not drive the photoreceptors. Image motion is measured by the body and injected at the motion-sensitive cells (T4, T5 and others), and a looming object at LC4 and LPLC2. Vision from the photoreceptors does not work in this model (`fidelity.md`, section 6: light produces the photoreceptors' own spikes and nothing downstream once histamine inhibits, as it does in the fly).

- **Expected effect:** further from the fly at the eye, since the body does the eye's computation by hand. Closer downstream than the alternative, which is no visual behaviour at all.

## 5. The `settled` preset

Five changes to the published model, each of which can be left out on its own. They and their measurements are in `fidelity.md`, section 11, and the reasoning is in `saturation.md`.

- **Expected effect: unknown.** The preset stops the network running away, which the published model on MaleCNS does not. But it also makes the network silent between stimuli, and a fly's brain is not silent. Two of the five changes (two cell types made inhibitory, and the weight of 0.2 mV) were chosen because they work and have no source in the literature. For the cell types the literature gives a reason for doubt: excitatory cholinergic local neurons do exist in the antennal lobe (Shang et al. 2007), so the prediction that `settled` overrides may be correct. It is not the default.

## 6. Parts that change nothing until used

- **A gain per neuron per fly**, which scales the synaptic input a neuron receives. Neutral by default. It is where slow chemical modulation will act (plan rule 16).
- **A weight overlay per fly**: a sparse list of edge changes on top of the shared graph. Empty by default. It is where learning will act (plan rule 15).
- **Silencing**: a neuron whose spikes reach no one. The published model has this too, for its silencing experiments.
- **Modulatory edges** are stored in the graph file as their own set under sign rules that say a transmitter is not fast. The kernel does not read them yet.
