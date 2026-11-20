Date: 2026-11-13, updated the same day for version 2 of the graph file, which keeps the connections of modulatory neurons. A question-and-answer introduction for someone who knows roughly how an artificial neural network works and is new to this project. It follows a conversation in which these questions were asked in this order. The exact rules are in [[graph file format]].

## What does `drosophila data build` produce?

A **graph file**: one file holding the wiring of the fly's nervous system in the form the simulation loads.

- Each node is a neuron. The MaleCNS graph has 166,700.
- Each edge is a connection from one neuron to another. There are 25.6 million.
- Each edge carries a signed whole number. Its size is the number of synaptic contacts the first neuron makes onto the second. Its sign says whether the connection excites (+) or inhibits (-).

The file also holds a table describing every neuron (cell type, side, transmitter and so on) and a manifest recording how the file was built.

The format is our own. It is a short header followed by plain arrays, each with a checksum, so a damaged file is refused when it is opened.

## Is the sign policy like an activation function in a neural network?

No. It is closer to choosing the **sign of the weights**.

| Artificial neural network | Here |
|---|---|
| Weight matrix | The graph: one entry per connected pair of neurons |
| Size of a weight | The number of synaptic contacts between the pair. The connectome measures this directly |
| Sign of a weight | Not in the connectome. The sign policy supplies it |
| Activation function | The neuron model: each neuron sums its input, leaks back towards rest, and fires a spike when it crosses a threshold |

The connectome is a map made from electron microscope images. It shows that neuron A makes 40 contacts onto neuron B. It does not show whether A excites B or inhibits it.

That depends on which chemical, or **neurotransmitter**, neuron A releases. A separate published table predicts the transmitter of each neuron. The sign policy is a lookup from transmitter to sign.

Two things differ from an artificial network:

- **The sign belongs to the neuron, not to the connection.** A neuron releases the same transmitter at all its outputs, so every connection leaving it has the same sign. A trained weight matrix has no such constraint.
- **Nothing is learned.** The sizes come from the microscope images and the signs from the policy.

## Why is the sign policy chosen when the graph is built?

Because the file stores each connection as one signed number, so the signs are part of the file.

Changing the policy means building again, which takes about 4 seconds. The two graphs get different file names, and the manifest inside each records the policy, so they cannot be confused.

## What is a sign policy, exactly? Is it a set of weights per transmitter?

No, only effects. A policy is a table with one entry per transmitter, and each entry is one of four values:

- **+1**: connections from these neurons excite their targets.
- **-1**: they inhibit their targets.
- **modulatory**: they act slowly on how strongly the target responds. Their connections are kept in the file as a second set of edges, apart from the graph the model runs on. The file records where they go and with how many contacts, not what they do.
- **0**: nothing is claimed. Their connections are left out of the file.

The strength of a connection still comes from its contact count. One constant in the neuron model turns a contact into a change in voltage (0.275 millivolts per contact in the published model).

## What is `shiu`, and how does it differ from `cautious`?

`shiu` is the rule from the paper this model comes from (Shiu and colleagues, on the FlyWire connectome): [[GABA]] and [[glutamate]] inhibit, and every other neuron excites. `cautious` is the alternative built into this project.

| Transmitter | `shiu` | `cautious` | Neurons in MaleCNS | Their outgoing connections |
|---|---|---|---|---|
| [[acetylcholine\|Acetylcholine]] | +1 | +1 | 103,720 | 14,745,137 |
| [[GABA]] | -1 | -1 | 22,069 | 4,925,557 |
| [[glutamate\|Glutamate]] | -1 | -1 | 29,302 | 4,798,718 |
| [[histamine\|Histamine]] | +1 | -1 | 7,891 | 89,723 |
| [[dopamine\|Dopamine]] | +1 | modulatory | 392 | 241,694 |
| [[serotonin\|Serotonin]] | +1 | modulatory | 48 | 45,328 |
| [[octopamine\|Octopamine]] | +1 | modulatory | 101 | 148,519 |
| No usable prediction | +1 | 0 | 3,177 | 588,262 |

The two agree on 93% of neurons. They differ on three groups:

- **[[histamine|Histamine]].** The FlyWire data the paper used had no [[histamine]] class, so "every other neuron excites" makes it excitatory by default. In the fly it is inhibitory, and it is mainly the transmitter of the photoreceptors. `cautious` makes those 89,723 connections inhibitory.
- **[[dopamine|Dopamine]], [[serotonin]] and [[octopamine]].** These are modulators (next question). `shiu` treats them as fast excitation. `cautious` gives them no fast effect and keeps their connections as modulatory edges.
- **Neurons with no usable prediction.** `shiu` assumes they excite. `cautious` makes no claim and leaves their outputs out.

Under `cautious` about 1.02 million connections, 4% of the total, are not in the graph the model runs on: 435,541 are kept as modulatory edges and 588,262 are left out.

## Why does `cautious` give dopamine and the other modulators no fast effect?

Because the model has no way yet to represent what they do, and no fast effect is the less harmful of two wrong answers.

In this model a connection can do one thing: push the target neuron's voltage up or down within a few milliseconds. [[dopamine|Dopamine]], [[serotonin]] and [[octopamine]] mostly do something else. They change how strongly other neurons respond, over seconds, through slower receptors.

So there are two approximations to choose from:

- **+1** treats a [[dopamine]] neuron as an ordinary fast excitatory neuron. That adds drive the fly does not have.
- **No fast effect** leaves it out. The neuron still receives input and fires, but its output moves no voltage. The connections stay on record as modulatory edges for a later mechanism to use.

Other projects that run this model on the same connectome report that the choice matters:

- Driving [[dopamine]] neurons as fast excitation cut a feeding response from 28 to 2.5 spikes per second (`barfly`).
- Treating neurons with no prediction as excitatory produced runaway activity (`flyverse-core`).
- Setting the modulators to zero changed the resting rate of a steering neuron sixfold (`closed-loop-fly`).

These are those projects' own figures, collected in [[reference review]] section 3.5. We have not reproduced them.

Our own first measurement points the same way. Driving the 34 sugar neurons of MaleCNS at 150 events per second gives 1.2 million spikes per second across the brain under `shiu` and 53 thousand under `cautious` ([[benchmarks]], phase 2). Which of the two is closer to a fly is for phase 3 to establish.

## Are the signs for the other transmitters certain?

Mostly, but they are a simplification too.

Whether a transmitter excites or inhibits is really a property of the **receptor** on the receiving neuron, not of the transmitter. [[glutamate|Glutamate]] is the clearest case. Where it has been put on a fly neuron and the cell recorded (two cell types), it inhibited, through a chloride channel. It is concluded to be the transmitter at the adult's muscles, where the receptors are of the excitatory kind, and about four in five central brain neurons carry the message for both an inhibitory and an excitatory [[glutamate]] receptor. No recording of [[glutamate]] exciting a fly neuron has been read into the vault ([[glutamate]], as of 2026-11-20; [[Q031 where glutamate excites|Q031]]).

Giving each transmitter one sign is the standard approximation, and every model of the fly's brain read so far makes it ([[sign of transmission]]). How often it is right is not known for [[glutamate]]: the model's own authors call it an assumption.

## Which policy is the default, and can I change it?

`drosophila data build` uses `shiu`, because the project's default is the published model unchanged. Which policy reproduces known behaviour best is an open question that phase 3 of the plan answers by experiment.

To build with the other one:

```sh
drosophila data build malecns-v1.0 --sign cautious
```

A policy can also set every sign itself and override the sign of a particular cell type. That is available from Python and Rust by passing a policy as JSON to the build function; the command line offers only the two built-in names.

The manifest in every graph file lists, per transmitter, the sign that was used and how many neurons and connections it applied to. The table above is taken from it.

## Is that a limit of the dataset, or of the model?

Both exist, and they are different limits.

**The model, which we control.** The published model gives a connection exactly one behaviour: a fast push on the target's voltage. Nothing in the data forces that. A second kind of connection, one that slowly changes how strongly its target responds, can be added.

**The dataset, which we do not control.** The connectome says where each [[dopamine]] neuron connects and with how many contacts. It does not say:

- which receptor the receiving neuron has, which decides whether the effect raises or lowers its responsiveness;
- how strong the effect is per contact;
- how quickly it builds up and fades.

So the mechanism can be built, but the numbers that go into it have to come from outside the connectome: from published experiments on particular cell types where they exist, or from fitting to behaviour.

The neurons with no usable transmitter prediction are a different case. There the gap is only in the dataset. The model could handle them if their transmitter were known.

## How will modulators be modelled?

Not as fast connections. The project's aim is the most accurate simulation the data and the published literature allow, so the plan handles this in two steps.

**Now (plan rule 16, built 2026-11-13).** Two places are ready before any mechanism exists:

- The graph file keeps the connections of modulatory neurons as a separate set, instead of discarding them.
- Every neuron of every fly has a gain: a factor on the input it receives from other neurons, which something outside the fast network can set. With every gain at 1, results are identical to the published model, bit for bit.

**Later (plan phase 10).** A survey of the published literature comes first: for each modulatory system, which receptors its targets carry, the direction, strength and time course of the effect, and the behaviour it changes. Mechanisms are then added one system at a time, starting where the evidence is strongest.

Each mechanism is a declared addition with an off switch and its sources listed, so it stays clear what comes from the connectome, what comes from other experiments, and what was fitted or guessed. Each must reproduce a published effect that the plain model does not.

The same survey covers the related gaps: transmitters whose sign depends on the receptor, neurons with no prediction where an experiment has identified the transmitter, and neuropeptides, which the transmitter table does not cover.
