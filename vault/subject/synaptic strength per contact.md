---
kind: subject
type: quantity
aliases: [weight per synapse, unitary synaptic potential, weight per contact]
---
How much one anatomical synaptic contact changes the receiving neuron's voltage or current, and how the strength of a connection grows with the number of contacts.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c23|c23]] *observation*. Each spontaneous ORN spike gives an excitatory current in the projection neuron whose size shrinks when the ORN has spiked a moment before: the synapse depresses when ORNs spike rapidly.
- [[Kazama 2009#^c24|c24]] *measurement*. The unitary current of a single ORN axon onto a DM4 projection neuron depressed smoothly and rapidly during 4 Hz stimulation (3 cells).
- [[Kazama 2009#^c25|c25]] *observation*. The amplitudes of synchronous spontaneous currents in two projection neurons of one glomerulus are correlated (Pearson's r = 0.64 in the example pair).
- [[Kazama 2009#^c26|c26]] *model*. In the model of the ORN-to-PN synapse the size of each current is B(N,p) times q times A(t): release sites drawn from a binomial, times the quantal size, times a depression factor that falls to a fraction α of its value at each ORN spike and recovers with time constant τ.
- [[Kazama 2009#^c27|c27]] *model*. The model's release parameters are N = 51 release sites per ORN axon, release probability p = 0.79 and quantal size q = 1.05 pA, taken from an earlier study.
- [[Kazama 2009#^c28|c28]] *model*. The model's depression parameters are α = 0.72 (the fraction left after each spike) and τ = 2.4 s (the recovery time constant), from a least-squares fit to stimulation at the ORNs' mean spontaneous rate.
- [[Kazama 2009#^c29|c29]] *model*. In the model the number of release sites differs from ORN axon to ORN axon (Gaussian, mean 51, standard deviation 11), and 22 ORN fibres were given to each projection neuron, the result not depending on that number.
- [[Kazama 2009#^c30|c30]] *model*. The model, fed with recorded spontaneous ORN spike trains, gives a degree of correlation between simultaneous synaptic current sizes similar to that recorded, and the correlation goes if depression is switched off or if the spike trains are made perfectly regular.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c08|c08]] *model*. The size of a synaptic step is the number of synapses of the connection times a sign times 0.275 mV, the same weight for every synapse.
- [[Minnick 2026#^c09|c09]] *model*. The one parameter of the original brain model that was fitted is the synaptic weight, set so that sugar input drives the proboscis motor neuron.
- [[Minnick 2026#^c10|c10]] *model*. Synapse counts are used as the strength of a connection on the assumption that they approximate synaptic contact area.
- [[Minnick 2026#^c19|c19]] *model*. About 160 synapses from a neuron onto itself would fire a neuron on its own in the model.
- [[Minnick 2026#^c27|c27]] *model*. Scaling the output of the cholinergic local neurons to 0.15 of its value brings the Kenyon-cell activity into the range measured in the fly.
- [[Minnick 2026#^c33|c33]] *model*. Taste: sugar receptor neurons supply 7.6% of the proboscis motor neuron MN9's input synapses, and driving them fires MN9 at 1.9 Hz at 200 Hz drive and not at 100 Hz or below.
- [[Minnick 2026#^c36|c36]] *model*. Adding one connection by hand, standing for the electrical part, makes the motor neuron follow the giant fibre from 104 synapse equivalents (7.9% of its input, 19 Hz) and one for one from 208.
- [[Minnick 2026#^c38|c38]] *model*. Every pathway tested onto an identified neuron conducts at some drive if it supplies at least 2% of that neuron's input, and the seven supplying 0.03% or less do not.
- [[Minnick 2026#^c39|c39]] *model*. LC4 alone, supplying 2.2% of the giant fibre's input, is silent at 40 Hz drive and conducts from 80 Hz; LPLC2, supplying 6.5%, drives it at 44.7 Hz.
- [[Minnick 2026#^c53|c53]] *model*. Dopamine-gated depression of the Kenyon-cell to MBON synapses of the aversive compartments takes their mean weight from 0.513 to 0.138 mV after six paired episodes.
