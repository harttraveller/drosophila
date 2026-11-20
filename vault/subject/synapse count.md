---
kind: subject
type: quantity
aliases: [number of synapses, synapse number]
---
How many synaptic contacts a connection, a neuron or a dataset has, and how far that number differs between animals, hemispheres, datasets and ways of detecting synapses.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c03|c03]] *anatomy*. There are 17.4 DM4 olfactory receptor neurons per antenna (s.e.m. 0.9, 5 antennae).
- [[Kazama 2009#^c05|c05]] *observation*. The spontaneous synaptic current rate in a DM4 projection neuron is not substantially different from the mean ORN rate multiplied by the number of DM4 ORNs, as expected if every ORN contacts every PN.
- [[Kazama 2009#^c20|c20]] *measurement*. Between 96 and 99.6 per cent of the spontaneous synaptic currents of a projection neuron have a time-locked partner in another projection neuron of the same glomerulus: 99.6 per cent (s.e.m. 0.1) in DM4 (3 pairs, all on opposite sides) and 96.1 per cent in DM6 (2 pairs).
- [[Kazama 2009#^c21|c21]] *interpretation*. Each ORN axon is concluded to contact every projection neuron in its glomerulus.
- [[Kazama 2009#^c29|c29]] *model*. In the model the number of release sites differs from ORN axon to ORN axon (Gaussian, mean 51, standard deviation 11), and 22 ORN fibres were given to each projection neuron, the result not depending on that number.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c08|c08]] *model*. The size of a synaptic step is the number of synapses of the connection times a sign times 0.275 mV, the same weight for every synapse.
- [[Minnick 2026#^c10|c10]] *model*. Synapse counts are used as the strength of a connection on the assumption that they approximate synaptic contact area.
- [[Minnick 2026#^c15|c15]] *anatomy*. The network has 172,433 neurons, 11.75 million connections and 35.7 million synapses.
- [[Minnick 2026#^c19|c19]] *model*. About 160 synapses from a neuron onto itself would fire a neuron on its own in the model.
- [[Minnick 2026#^c33|c33]] *model*. Taste: sugar receptor neurons supply 7.6% of the proboscis motor neuron MN9's input synapses, and driving them fires MN9 at 1.9 Hz at 200 Hz drive and not at 100 Hz or below.
- [[Minnick 2026#^c34|c34]] *model*. Bitter receptor drive lowers MN9's response to sugar in the model (0.76 and 0.02 Hz at 100 and 200 Hz), although the bitter path onto MN9 is mostly excitatory at one hop.
- [[Minnick 2026#^c35|c35]] *model*. The giant fibre's output onto the tergotrochanteral motor neuron is 13 chemical synapses, 0.5% of that neuron's input, and the pathway does not conduct.
- [[Minnick 2026#^c38|c38]] *model*. Every pathway tested onto an identified neuron conducts at some drive if it supplies at least 2% of that neuron's input, and the seven supplying 0.03% or less do not.
- [[Minnick 2026#^c39|c39]] *model*. LC4 alone, supplying 2.2% of the giant fibre's input, is silent at 40 Hz drive and conducts from 80 Hz; LPLC2, supplying 6.5%, drives it at 44.7 Hz.
- [[Minnick 2026#^c40|c40]] *model*. Of the 15 pathways of known behavioural role, seven conduct, die under the shuffle and carry the sign measured in the animal; four fail.
- [[Minnick 2026#^c48|c48]] *model*. With the rewired network the mushroom body is silent under the same receptor drive (0.006 spikes per neuron, 2% active).

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c14|c14]] *interpretation*. T4/T5 still show ON responses at 2.5 µM picrotoxin when the responses of their main inputs Mi1 and Tm3 are gone, which the authors take to mean other neurons and a lack of local inhibition contribute to T4 responses.
- [[Molina-Obando 2019#^c42|c42]] *interpretation*. ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses.
