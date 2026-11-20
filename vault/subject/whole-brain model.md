---
kind: subject
type: model
aliases: [connectome-constrained model, whole-nervous-system model]
---
A published simulation of all or most of the adult fly's brain or nerve cord built on a connectome: its neuron model, its constants, how it turns synapse counts into weights and signs, what it was driven with, and what it was checked against. One subject for all of them, so that their choices stand side by side.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c01|c01]] *model*. The neuron is a leaky integrate-and-fire unit whose voltage and synaptic variable obey two first-order equations, with the synaptic variable added to the voltage and no other current.
- [[Minnick 2026#^c02|c02]] *model*. The resting potential of every neuron is −52 mV.
- [[Minnick 2026#^c03|c03]] *model*. The membrane time constant of every neuron is 20 ms.
- [[Minnick 2026#^c04|c04]] *model*. The time constant of the synaptic variable of every neuron is 5 ms.
- [[Minnick 2026#^c05|c05]] *model*. A neuron spikes when its voltage exceeds −45 mV, and is then reset to −52 mV with its synaptic variable set to zero.
- [[Minnick 2026#^c06|c06]] *model*. After a spike a neuron is refractory for 2.2 ms, and synaptic input in that time is discarded.
- [[Minnick 2026#^c07|c07]] *model*. A presynaptic spike reaches the postsynaptic neuron 1.8 ms later, for every connection.
- [[Minnick 2026#^c08|c08]] *model*. The size of a synaptic step is the number of synapses of the connection times a sign times 0.275 mV, the same weight for every synapse.
- [[Minnick 2026#^c09|c09]] *model*. The one parameter of the original brain model that was fitted is the synaptic weight, set so that sugar input drives the proboscis motor neuron.
- [[Minnick 2026#^c14|c14]] *model*. 42.5% of all synapses of the network carry an inhibitory sign under this rule.
- [[Minnick 2026#^c15|c15]] *anatomy*. The network has 172,433 neurons, 11.75 million connections and 35.7 million synapses.
- [[Minnick 2026#^c17|c17]] *model*. Sensory and visual-projection neurons are driven spike for spike with no refractory period, and each Poisson event raises a driven neuron by 68.75 mV, so that it fires at every event outside its refractory period.
- [[Minnick 2026#^c18|c18]] *model*. With the refractory period, a drive of rate r gives r/(1 + 0.0022 r) spikes per second, 259 spikes per second at 600 Hz.
- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.
- [[Minnick 2026#^c21|c21]] *interpretation*. Each of these omissions is known to matter, by the authors' account.
- [[Minnick 2026#^c22|c22]] *model*. The network with no input is silent: the as-read network fires none of its Kenyon cells when started from silence.
- [[Minnick 2026#^c23|c23]] *model*. With no receptor input, after a warm-up, the as-read network still fires 67% of its Kenyon cells, and 5 Hz of receptor input switches the activity on so that it stays on once the input is removed.
- [[Minnick 2026#^c24|c24]] *model*. The as-read network fires 68% of its Kenyon cells to either of two odours of five glomeruli each, and 74% of the projection neurons.
- [[Minnick 2026#^c27|c27]] *model*. Scaling the output of the cholinergic local neurons to 0.15 of its value brings the Kenyon-cell activity into the range measured in the fly.
- [[Minnick 2026#^c28|c28]] *model*. Scaled by gains 1, 0.5, 0.25, 0.15, 0.1, 0.075, 0.05 and 0, the share of Kenyon cells active falls from 43% to 1.8%, and below the gain of 1 the matched code follows its input (4.2% at 0 Hz, 8.3% at 5 Hz, 43% at 40 Hz, 68% at 120 Hz).
- [[Minnick 2026#^c33|c33]] *model*. Taste: sugar receptor neurons supply 7.6% of the proboscis motor neuron MN9's input synapses, and driving them fires MN9 at 1.9 Hz at 200 Hz drive and not at 100 Hz or below.
- [[Minnick 2026#^c38|c38]] *model*. Every pathway tested onto an identified neuron conducts at some drive if it supplies at least 2% of that neuron's input, and the seven supplying 0.03% or less do not.
- [[Minnick 2026#^c40|c40]] *model*. Of the 15 pathways of known behavioural role, seven conduct, die under the shuffle and carry the sign measured in the animal; four fail.
- [[Minnick 2026#^c43|c43]] *model*. Adding independent Poisson input of 2 to 10 Hz to every neuron keeps LPLC2 driving the giant fibre (24.5, 14.2 and 5.2 Hz above control at 2, 5 and 10 Hz) and lets the steering neurons act by suppression.
- [[Minnick 2026#^c45|c45]] *model*. Spikes cross the silent network from the receptor neurons to the leg motor pools within 24 ms of a 60 ms odour pulse (lateral horn and descending neurons within 12 ms, mushroom body within 18 ms).
- [[Minnick 2026#^c46|c46]] *model*. Driving each region alone at 40 Hz makes 139 of the 552 region pairs respond at 0.1 Hz per neuron or more, a sparser map than the 358 pairs joined by synapses.
- [[Minnick 2026#^c47|c47]] *model*. In the body, the intact network's mushroom body fires 1.93 spikes per neuron per 50 ms step with 77% of its neurons active, and the lateral horn 1.30, while the receptor neurons are driven at about 5.9 spikes per step.
- [[Minnick 2026#^c48|c48]] *model*. With the rewired network the mushroom body is silent under the same receptor drive (0.006 spikes per neuron, 2% active).
- [[Minnick 2026#^c49|c49]] *model*. The model fly keeps walking in all conditions: 97.2%, 99.6% and 99.2% of time moving (intact, rewired, lesioned), at median speeds of 8.9, 12.8 and 11.8 mm/s.
- [[Minnick 2026#^c50|c50]] *model*. The body is driven through hand-written rules: receptor rate 120 ± 80a Hz with a the left-right odour asymmetry, looming input 250 times the dark fraction capped at 150 Hz, and a loop of 50 ms.
- [[Minnick 2026#^c51|c51]] *model*. The body is coupled to the network by two hand-written rules with fixed constants, so that the embodied claims test only what the connectome supplies to them.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.
