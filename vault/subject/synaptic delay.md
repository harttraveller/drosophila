---
kind: subject
type: quantity
aliases: [transmission delay, conduction delay]
---
The time between an action potential in one neuron and the start of its effect in the next, with the time the spike takes to travel where the source counts it.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c22|c22]] *measurement*. A synaptic current in one projection neuron arrives 0.3 ms (s.e.m. 0.10, 3 recordings) before or after its twin in the projection neuron on the other side, measured with one antenna removed.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c07|c07]] *model*. A presynaptic spike reaches the postsynaptic neuron 1.8 ms later, for every connection.
- [[Minnick 2026#^c45|c45]] *model*. Spikes cross the silent network from the receptor neurons to the leg motor pools within 24 ms of a 60 ms odour pulse (lateral horn and descending neurons within 12 ms, mushroom body within 18 ms).
