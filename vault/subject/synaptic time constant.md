---
kind: subject
type: quantity
aliases: [synaptic decay time]
---
How long the current or the voltage change of one synaptic event lasts.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c26|c26]] *model*. In the model of the ORN-to-PN synapse the size of each current is B(N,p) times q times A(t): release sites drawn from a binomial, times the quantal size, times a depression factor that falls to a fraction α of its value at each ORN spike and recovers with time constant τ.
- [[Kazama 2009#^c28|c28]] *model*. The model's depression parameters are α = 0.72 (the fraction left after each spike) and τ = 2.4 s (the recovery time constant), from a least-squares fit to stimulation at the ORNs' mean spontaneous rate.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c04|c04]] *model*. The time constant of the synaptic variable of every neuron is 5 ms.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c20|c20]] *observation*. With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present.
- [[Molina-Obando 2019#^c26|c26]] *measurement*. In oocytes, wild-type GluClα gives fast activating, rapidly inactivating glutamate-induced currents that are sensitive to picrotoxin.
- [[Molina-Obando 2019#^c27|c27]] *measurement*. The GluClα S278T mutant gives glutamate-induced currents in oocytes that are less inactivating than wild type and not sensitive to picrotoxin.
- [[Molina-Obando 2019#^c44|c44]] *interpretation*. GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present.
- [[Molina-Obando 2019#^c45|c45]] *interpretation*. Both GluClα and Rdl are ionotropic ligand-gated chloride channels, and the authors argue ionotropic inhibition suits fast processing in insects.
