---
kind: subject
type: quantity
aliases: [firing threshold]
---
The membrane voltage at which a neuron fires an action potential.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c13|c13]] *observation*. Weak odours that raise the projection neurons' rate by only 10 to 30 spikes a second raise their correlation as much as strong odours that raise it by over 150 spikes a second.
- [[Kazama 2009#^c14|c14]] *interpretation*. The authors read the rise of correlation at weak drive as a sign of a mechanism near spike threshold: correlation between two cells that share part of their input is low while threshold crossings are unreliable, rises as they become reliable, and saturates well above threshold.
- [[Kazama 2009#^c17|c17]] *observation*. In a fly with palps and antennae intact, a palp projection neuron shows large spontaneous excitatory potentials, some of which trigger spontaneous action potentials.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c05|c05]] *model*. A neuron spikes when its voltage exceeds −45 mV, and is then reset to −52 mV with its synaptic variable set to zero.
