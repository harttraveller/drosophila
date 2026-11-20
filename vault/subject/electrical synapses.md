---
kind: subject
type: body-part
aliases: [gap junctions]
---
Connections through which current passes directly from one neuron to another, which a map of chemical synapses does not show.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c31|c31]] *observation*. Projection neurons of one glomerulus on the same side are electrically coupled and the coupling is always reciprocal: hyperpolarising current in one cell gives a small hyperpolarisation in the other.
- [[Kazama 2009#^c32|c32]] *observation*. Coupling between projection neurons of one glomerulus is stronger for depolarising steps than for hyperpolarising steps, and cadmium (100 µM) lowers but does not abolish the transmission of depolarising steps and does not change that of hyperpolarising steps.
- [[Kazama 2009#^c33|c33]] *interpretation*. The authors conclude that the connections between projection neurons of one glomerulus are mixed electrical and chemical synapses.
- [[Kazama 2009#^c34|c34]] *observation*. Coupling between projection neurons of different glomeruli is negligible, and injected dyes did not reveal coupling between a projection neuron and any other antennal lobe neuron.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.
- [[Minnick 2026#^c25|c25]] *interpretation*. The dense code and the self-sustained activity come from a loop between the antennal lobe's projection neurons and its cholinergic local neurons.
- [[Minnick 2026#^c26|c26]] *model*. The model has no electrical synapses and reads every chemical synapse of the cholinergic local neurons as full-strength excitation.
- [[Minnick 2026#^c35|c35]] *model*. The giant fibre's output onto the tergotrochanteral motor neuron is 13 chemical synapses, 0.5% of that neuron's input, and the pathway does not conduct.
- [[Minnick 2026#^c36|c36]] *model*. Adding one connection by hand, standing for the electrical part, makes the motor neuron follow the giant fibre from 104 synapse equivalents (7.9% of its input, 19 Hz) and one for one from 208.
- [[Minnick 2026#^c37|c37]] *anatomy*. The connectome holds only the chemical part of the giant-fibre-to-motor-neuron connection.
