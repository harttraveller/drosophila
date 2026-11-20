---
kind: subject
type: behaviour
aliases: [runaway activity, balance of excitation and inhibition]
---
Whether activity in a model of the nervous system, or in the nervous system, stays bounded: what makes it run away or fall silent, and what holds it between the two.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c22|c22]] *model*. The network with no input is silent: the as-read network fires none of its Kenyon cells when started from silence.
- [[Minnick 2026#^c23|c23]] *model*. With no receptor input, after a warm-up, the as-read network still fires 67% of its Kenyon cells, and 5 Hz of receptor input switches the activity on so that it stays on once the input is removed.
- [[Minnick 2026#^c24|c24]] *model*. The as-read network fires 68% of its Kenyon cells to either of two odours of five glomeruli each, and 74% of the projection neurons.
- [[Minnick 2026#^c25|c25]] *interpretation*. The dense code and the self-sustained activity come from a loop between the antennal lobe's projection neurons and its cholinergic local neurons.
- [[Minnick 2026#^c27|c27]] *model*. Scaling the output of the cholinergic local neurons to 0.15 of its value brings the Kenyon-cell activity into the range measured in the fly.
- [[Minnick 2026#^c28|c28]] *model*. Scaled by gains 1, 0.5, 0.25, 0.15, 0.1, 0.075, 0.05 and 0, the share of Kenyon cells active falls from 43% to 1.8%, and below the gain of 1 the matched code follows its input (4.2% at 0 Hz, 8.3% at 5 Hz, 43% at 40 Hz, 68% at 120 Hz).
- [[Minnick 2026#^c29|c29]] *model*. Signing every antennal-lobe local neuron inhibitory instead gives 1.4% of the Kenyon cells active, below the fly's range.
- [[Minnick 2026#^c32|c32]] *model*. Silencing the labelled APL lowers the share of Kenyon cells active from 68% to 61%; signing both APL cells GABAergic lowers it from 68% to 42%, as does applying every verified sign.
- [[Minnick 2026#^c48|c48]] *model*. With the rewired network the mushroom body is silent under the same receptor drive (0.006 spikes per neuron, 2% active).
- [[Minnick 2026#^c54|c54]] *model*. In the network as read the depression is not associative, because the as-read Kenyon cells fire without the odour (67% at 0 Hz receptor input).
