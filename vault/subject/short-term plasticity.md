---
kind: subject
type: behaviour
aliases: [synaptic depression, synaptic facilitation, short-term depression]
---
A connection's strength changing with its own recent use, over milliseconds to seconds: depression and facilitation.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c11|c11]] *model*. The model omits neuromodulation, electrical synapses, plasticity and morphology, and assumes no firing at rest.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c14|c14]] *model*. A standard spike-timing dependent plasticity rule was implemented in the mushroom body lobes, and the synaptic weights between Kenyon cells and MBON6 rose during training with a reward signal on dopamine neurons.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c23|c23]] *interpretation*. The authors conclude that sleep loss strengthens the R5 to EPG synapses, mainly by a change on the R5 (presynaptic) side.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c41|c41]] *interpretation*. The model cannot account for electrical synapses, nonlinear chemical synapses or neuromodulation.

### [[Li 2016]]

Two Drosophila central-nervous-system ionotropic glutamate receptors (the kainate receptor DKaiR1D and the AMPA receptor DGluR1A) made in HEK293 cells and Xenopus oocytes; outside-out patches and two-electrode voltage clamp at -60 mV, temperature not stated; no fly neuron was recorded.

- [[Li 2016#^c03|c03]] *measurement*. DKaiR1D desensitizes by 94 ± 1.5 % (n = 9) during a long glutamate application, the decay fitting two exponentials with rate constants of 1317 ± 105 s<sup>-1</sup> (fast, 90 ± 2.5 % of the amplitude) and 107 ± 22 s<sup>-1</sup> (slow).
- [[Li 2016#^c04|c04]] *measurement*. Recovery of DKaiR1D from desensitization was complete within a second, described by two exponentials with rate constants of 122 s<sup>-1</sup> (fast, 88 % of the amplitude) and 9.9 ± 22 s<sup>-1</sup> (slow).

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c03|c03]] *measurement*. The size of single uEPSPs within one recording varied with a coefficient of variation of 0.35 ± 0.09, a value consistent across connections.
- [[Liu 2022#^c41|c41]] *interpretation*. The increasing uEPSP sizes along a train in an example recording likely reflect modest short-term facilitation of that connection.
- [[Liu 2022#^c42|c42]] *interpretation*. Consistent variability of single uEPSPs across connections suggests that short-term plasticity or stochastic release are similar across connections.
- [[Liu 2022#^c43|c43]] *observation*. ORN to PN uEPSPs, measured after long quiescence, are much larger than PN-LHN uEPSPs of the same synapse density; the authors link this to profound short-term depression at ORN-PN synapses.
- [[Liu 2022#^c44|c44]] *model*. With a short-term depression model fitted to ORN-PN synapses, running each ORN at 10 Hz or 50 Hz brings the ORN-PN uEPSP amplitudes closer to those predicted from the PN-LHN relation.
- [[Liu 2022#^c46|c46]] *interpretation*. The relationship between synapse density and uEPSP amplitude is broadly similar across cell classes (PN-LHN, ORN-PN, PN-KC), but short-term plasticity matters to it.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c11|c11]] *observation*. Several DGRP strains (RAL371, RAL642) showed little or no rise in walking during the odor, yet walked less after it than before.
- [[Maesani 2015#^c33|c33]] *model*. In the model, the odor turned the multistable network into one with a single subthreshold stable point; after the odor, activity stayed near that point and returned slowly to the original equilibria, which gave the lowered walking after the odor.
- [[Maesani 2015#^c34|c34]] *interpretation*. The authors propose that the lowered walking after an odor may be explained by the changed trajectories of a fixed network, with no change in synaptic strength and no physiological depression.

### [[Mamiya 2018]]

Female Drosophila melanogaster, 1 to 5 days old, raised at 25 °C, recorded at room temperature (no number given). Head-fixed, right front leg's femur glued, tibia moved by a magnet; two-photon calcium imaging (GCaMP6f, 8.01 Hz) of leg proprioceptor axons in the ventral nerve cord. Calcium signal, not voltage or spikes.

- [[Mamiya 2018#^c10|c10]] *observation*. A swing of the tibia repeated three times, 5 s apart, gave responses that were similar from one repetition to the next in the five kinds of axon in the broad line (*iav-Gal4*) and in the three specific lines.
    - qualified by [[Mamiya 2018#^c11]]
- [[Mamiya 2018#^c11|c11]] *measurement*. The extension-selective tonic responses grew over the three repeated swings, to 1.099 of the first and 1.176 of the second; the flexion-selective tonic responses in the same line fell to 0.927 and then rose to 1.016 (given as ratios of each response to the one before).
    - qualifies [[Mamiya 2018#^c10]]

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c15|c15]] *observation*. Stimulating the antennal nerve at 2 Hz for 20 s produced a depression of the iLN calcium response, and atropine made it larger; at 1 Hz the depression was only slightly changed.
- [[Rozenfeld 2019#^c16|c16]] *observation*. The depression of the iLN response over a train needed two exponentials to fit, and atropine changed only the slower component.
- [[Rozenfeld 2019#^c17|c17]] *observation*. Atropine at 3 Hz acted like at 2 Hz, and knock-down of mAChR-A in iLNs deepened the depression at 2 Hz.
- [[Rozenfeld 2019#^c18|c18]] *observation*. Muscarine made the ORN to iLN response more stable at 2 and 3 Hz; at 1 Hz it had only a slight effect.
- [[Rozenfeld 2019#^c19|c19]] *observation*. Knock-down of mAChR-A reduced the iLN response to a single antennal-nerve shock at high stimulus intensities and not at a low one.
- [[Rozenfeld 2019#^c20|c20]] *observation*. The drug effects on depression run opposite at the ORN to ePN synapse: atropine increased the depression of the ORN to iLN response and decreased that of the ORN to PN response; muscarine did the reverse.
- [[Rozenfeld 2019#^c24|c24]] *interpretation*. The authors conclude that muscarinic activation raises iLN excitability, which may counter the depression of the synapse from ORNs, and that the receptor acts in the iLN itself and not through the circuit.
- [[Rozenfeld 2019#^c25|c25]] *interpretation*. A slower effect of the receptor, on the scale of seconds, is distinguished by the authors from the faster intrinsic transience of iLNs (hundreds of milliseconds); a slow presynaptic depression over tens of seconds in ORNs is also described.
- [[Rozenfeld 2019#^c26|c26]] *model*. Model: ORN firing rates are passed through the depression function of Nagel 2015, summed over 20 simulated ORNs into one input, and fed into a leaky integrate-and-fire neuron; the same depression rule is used for ePNs and iLNs, which differ only in their input.
- [[Rozenfeld 2019#^c27|c27]] *model*. Model input values: the ePN received ORN input at 140 Hz with a maximal jitter of onset of 10 ms; the iLN received ORN input at rates from 45 to 140 Hz, jitter 10 ms; in a second case rates for iLN ranged 85 to 180 Hz (mean 132.5); in a third case both at 140 Hz with jitter 10 ms or 30 ms.
- [[Rozenfeld 2019#^c28|c28]] *model*. Model result: with the same depression rule, iLNs fed ORN input of differing and asynchronous rates depressed more than ePNs fed uniform input; matching the average input rate removed the difference, and raising onset asynchrony at equal rates greatly increased the depression.
- [[Rozenfeld 2019#^c29|c29]] *anatomy*. Model assumption stated about wiring: each ePN is usually uniglomerular and receives input from all or most ORNs of one class, while iLNs are multiglomerular and sample fewer ORNs of the same class, so ePNs receive a more homogeneous input.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c37|c37]] *interpretation*. The model has no short-term synaptic plasticity, synaptic scaling or spike-frequency adaptation, and the authors suggest these may prevent a real network entering the high-activity state.
