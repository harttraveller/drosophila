---
kind: subject
type: behaviour
aliases: [tonic firing, basal inhibition]
---
Neurons that fire steadily and so hold their targets down, such that a target is driven by releasing it.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c18|c18]] *observation*. The correlation between spikes of two projection neurons of one glomerulus is largely unaffected by 5 µM picrotoxin, a blocker of GABA-A receptors.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c41|c41]] *model*. With no background activity, a neuron cannot lower a rate that is already zero, so inhibitory-signed pathways show nothing: seven regions evoke no response elsewhere, three of them (noduli, protocerebral bridge, rest of the central complex) because 71 to 100% of their output synapses come from cells signed inhibitory.
- [[Minnick 2026#^c42|c42]] *interpretation*. The steering neurons act on a silent network only by excitation of the driven side, and the authors attribute the misses to the absence of ongoing activity.
- [[Minnick 2026#^c43|c43]] *model*. Adding independent Poisson input of 2 to 10 Hz to every neuron keeps LPLC2 driving the giant fibre (24.5, 14.2 and 5.2 Hz above control at 2, 5 and 10 Hz) and lets the steering neurons act by suppression.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c40|c40]] *observation*. In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF.
- [[Molina-Obando 2019#^c41|c41]] *interpretation*. The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly.
