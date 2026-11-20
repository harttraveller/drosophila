---
kind: subject
type: quantity
aliases: [resting firing rate, baseline firing rate, basal rate]
---
How often an identified neuron, or a class of neurons, fires when nothing is done to the fly: no stimulus, or the steady input of a fly at rest. Sources differ on what the fly is doing meanwhile (held, walking, flying, asleep), which the claims say.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c01|c01]] *measurement*. Projection neurons fire spontaneously, typically 1 to 5 spikes a second, when there is no odour.
- [[Kazama 2009#^c02|c02]] *measurement*. Spontaneous spikes of DM4 olfactory receptor neurons come at a mean of 3.44 Hz (s.e.m. 0.16, 11 neurons).
- [[Kazama 2009#^c04|c04]] *measurement*. Spontaneous excitatory synaptic currents in DM4 projection neurons arrive at 74.9 Hz (s.e.m. 8.6, 8 neurons) with one antenna removed.
- [[Kazama 2009#^c07|c07]] *observation*. Olfactory receptor neurons fire spontaneously in an irregular way, with many short intervals between spikes.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.
