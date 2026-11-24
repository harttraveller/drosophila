---
kind: subject
type: behaviour
aliases: [synaptic depression, synaptic facilitation, short-term depression]
---
A connection's strength changing with its own recent use, over milliseconds to seconds: depression and facilitation.

## What the sources say

*2026-11-20, from 10 sources.*

- **Measured in the fly, depression:** two olfactory synapses show it, both from sources that did not set out to measure it. At ORN to PN synapses, uEPSPs measured after long quiet are much larger than PN-LHN uEPSPs of the same synapse density, which the authors link to "profound" short-term depression ([[Liu 2022#^c43]]). That is a comparison with recordings of Kazama and Wilson 2008, three connections, and the link to depression is the authors' reading, not a test. At the ORN to iLN synapse, a 20 s train of antennal-nerve stimulation at 2 Hz gave a falling iLN calcium response, fitted by two exponentials ([[Rozenfeld 2019#^c15]], [[Rozenfeld 2019#^c16]]). That is a calcium signal, not a postsynaptic potential.
- **Measured in the fly, facilitation:** the evidence is thin. One example recording of PN-LHN uEPSPs gave sizes that rose along a train, which the authors call "likely" modest facilitation, with no number ([[Liu 2022#^c41]]). In leg proprioceptor axons (calcium imaging, ventral nerve cord), extension-selective tonic responses grew over three repeated tibia swings 5 s apart, by 1.099 times and then 1.176 times the one before; flexion-selective ones fell to 0.927 and rose to 1.016 ([[Mamiya 2018#^c11]]). By our arithmetic the third extension response is about 29 per cent above the first. The paper does not comment on these ratios, and the responses were called similar from one swing to the next in all kinds of axon ([[Mamiya 2018#^c10]]). A calcium signal in axons does not say which synapse changed.
- **It depends on the synapse.** Depression is profound at ORN to PN ([[Liu 2022#^c43]]) and visible at ORN to iLN ([[Rozenfeld 2019#^c15]]). PN-LHN uEPSPs vary with a coefficient of variation of 0.35 ± 0.09 within a recording, consistent across connections ([[Liu 2022#^c03]]), and the authors suggest short-term plasticity or stochastic release are similar across those connections ([[Liu 2022#^c42]]). They add that short-term plasticity matters to the link between synapse density and uEPSP size across cell classes (PN-LHN, ORN-PN, PN-KC) ([[Liu 2022#^c46]]).
- **It can be tuned by a transmitter receptor.** The depression of the ORN to iLN response grew with atropine at 2 and 3 Hz and was little changed at 1 Hz ([[Rozenfeld 2019#^c15]], [[Rozenfeld 2019#^c17]]). Knock-down of mAChR-A in iLNs deepened it at 2 Hz ([[Rozenfeld 2019#^c17]]). Muscarine steadied the response at 2 and 3 Hz ([[Rozenfeld 2019#^c18]]). At the ORN to ePN side the drug effects run the other way ([[Rozenfeld 2019#^c20]]). The authors conclude that muscarinic activation raises iLN excitability, which may counter the depression, and that the receptor acts in the iLN itself ([[Rozenfeld 2019#^c24]]). They separate a seconds-scale effect of the receptor from faster iLN transience of hundreds of milliseconds, and mention a slow presynaptic depression in ORNs over tens of seconds ([[Rozenfeld 2019#^c25]]).
- **Models of depression (what a model gives, not the fly):**
    - A model with the depression function of Nagel 2015 and a leaky integrate-and-fire neuron, fed 20 simulated ORNs, gave more depression in iLNs than in ePNs when the iLN input differed in rate and onset between ORNs. Matching the average rate removed the difference, and more onset asynchrony at equal rates greatly raised it ([[Rozenfeld 2019#^c26]], [[Rozenfeld 2019#^c27]], [[Rozenfeld 2019#^c28]]). It rests on a stated wiring assumption ([[Rozenfeld 2019#^c29]]).
    - A depression model fitted to ORN-PN synapses, with each ORN at 10 or 50 Hz, brings ORN-PN uEPSP sizes closer to those predicted from the PN-LHN relation ([[Liu 2022#^c44]]).
- **Receptor desensitization, in a reduced preparation (not a synapse):** the kainate receptor DKaiR1D, made in HEK293 cells and Xenopus oocytes, desensitizes by 94 ± 1.5 % (n = 9) in a long glutamate application, with rate constants of 1317 ± 105 s<sup>-1</sup> (90 ± 2.5 % of the amplitude) and 107 ± 22 s<sup>-1</sup> ([[Li 2016#^c03]]). It recovers within a second ([[Li 2016#^c04]]). The source notes that the text and the figure legend disagree on the fast recovery rate (122 against 388 s<sup>-1</sup>). No fly neuron was recorded, so what this does at a fly synapse is not shown.
- **Long-term change, not short-term:** after 12 h of sleep deprivation, R5 to EPG synapses are concluded to be strengthened, mainly on the R5 side ([[Ho 2022#^c23]]). That is an interpretation, in an ex vivo brain, and lasts hours, not seconds. A spike-timing rule in mushroom body lobes of a model raised KC to MBON6 weights during training ([[Higuchi 2022#^c14]]). That is a model, and a long-term rule.
- **A model's reading of a behaviour:** a recurrent rate network fitted to walking bouts gave lowered walking after an odor from changed trajectories of a fixed network ([[Maesani 2015#^c33]]). The authors propose no change in synaptic strength and no physiological depression is needed ([[Maesani 2015#^c34]]). No neuron was recorded.
- **What models leave out:** the whole-brain integrate-and-fire model of An 2026 omits plasticity and assumes no firing at rest ([[An 2026#^c11]]). The optic-lobe model of Lappalainen 2024 cannot account for nonlinear chemical synapses ([[Lappalainen 2024#^c41]]). The macaque model of Schuecker 2017 has no short-term plasticity, and the authors suggest this may let it enter a high-activity state a real network would not ([[Schuecker 2017#^c37]]). That last is a macaque model.
- **Not settled by these:** the size and time course of depression at any synapse in terms of a postsynaptic potential; whether depression is general or particular to ORN synapses; whether facilitation exists at any fly synapse (one example and one calcium ratio); and how depression and facilitation vary between cell types in the brain generally.
- **Against the model's assumption of no plasticity:** depression at ORN to PN is strong enough that a strength per contact does not carry over between synapse classes and depends on recent use ([[Liu 2022#^c43]], [[Liu 2022#^c46]]), and the ORN to iLN response falls over seconds of stimulation at 2 Hz ([[Rozenfeld 2019#^c15]]). Both are olfactory, at one stage of the pathway. Stimulation rates were 1 to 3 Hz for the nerve ([[Rozenfeld 2019#^c15]], [[Rozenfeld 2019#^c17]]) and 10 or 50 Hz in the depression model ([[Liu 2022#^c44]]).
- **For it:** the PN-LHN uEPSPs, measured in a quiet preparation with single spikes, showed consistent variability across connections ([[Liu 2022#^c03]], [[Liu 2022#^c42]]), and the authors read that as similar plasticity or release across them. Facilitation is shown by one example without a number ([[Liu 2022#^c41]]). The Maesani model needs no depression for its behaviour ([[Maesani 2015#^c34]]), though that shows only that none is required there.
- **For Q014 (runaway):** Schuecker 2017, a macaque model, suggests that missing short-term plasticity may let a network enter a high-activity state ([[Schuecker 2017#^c37]]). In the fly, the ORN to PN depression ([[Liu 2022#^c43]]) is the measurement the source itself ties to Q014, as a reason a single weight per contact does not hold across synapse classes. No source here tests whether depression stops a runaway. Nothing here bears directly on Q016 or Q031.

## In the project

- The model has none: a connection's strength is fixed.
- [[limitations#^B6|limitation B6]]; hypothesis H7 of [[saturation]]; [[Q014 cause of runaway|Q014]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c11|c11]] *model*. The model omits neuromodulation, electrical synapses, plasticity and morphology, and assumes no firing at rest.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c41|c41]] *interpretation*. Short-term depression of release and desensitisation of the receptor could each give L1 and L2 a sag but not a rebound; neither was modelled.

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

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c36|c36]] *interpretation*. Synaptic depletion of glutamatergic input is not the origin of Mi1 contrast adaptation; it arises downstream of L1 calcium signals.
    - supports [[Matulis 2020#^c35]]

### [[Nikolaev 2009]]

Drosophila melanogaster, females 4 days after eclosion, Oregon-R, Canton-S, ort6 and L2-shi(TS1) lines with controls; in vivo intracellular recordings from photoreceptors (R1 to R6) and large monopolar cells (LMCs, L1 to L3 not told apart) with the fly held in a brass holder, head at 19, 25 or 30 °C; naturalistic light series from a LED, 5 degrees across, at three mean levels.

- [[Nikolaev 2009#^c19|c19]] *interpretation*. A slow desensitisation of the postsynaptic histamine receptor is proposed to explain the ort6 result: reduced histamine sensitivity leaves the receptor less able to remove desensitisation.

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
