---
kind: subject
type: quantity
aliases: [excitatory or inhibitory, synaptic sign]
---
Whether a connection raises or lowers the receiving neuron's voltage, and what decides it: the transmitter released, the receptors of the receiving cell, or both.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c12|c12]] *model*. Glutamate is signed as inhibitory, on the grounds of the earlier brain model and a measurement in the fly's antennal lobe.
- [[Minnick 2026#^c13|c13]] *model*. The 7,213 simulated neurons without a transmitter prediction have their 10,000 connections (29,865 synapses) signed excitatory.
- [[Minnick 2026#^c14|c14]] *model*. 42.5% of all synapses of the network carry an inhibitory sign under this rule.
- [[Minnick 2026#^c16|c16]] *observation*. In the connectome's own annotation the verified transmitter disagrees in sign with the predicted one for 2,732 of the 60,448 neurons with a single verified transmitter, 1.5% of all synapses, most of them in the optic lobe.
- [[Minnick 2026#^c25|c25]] *interpretation*. The dense code and the self-sustained activity come from a loop between the antennal lobe's projection neurons and its cholinergic local neurons.
- [[Minnick 2026#^c26|c26]] *model*. The model has no electrical synapses and reads every chemical synapse of the cholinergic local neurons as full-strength excitation.
- [[Minnick 2026#^c29|c29]] *model*. Signing every antennal-lobe local neuron inhibitory instead gives 1.4% of the Kenyon cells active, below the fly's range.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c31|c31]] *model*. Both APL neurons are predicted cholinergic, so in the model they excite the Kenyon cells, while the connectome's own annotation lists GABA as verified for the APL.
- [[Minnick 2026#^c32|c32]] *model*. Silencing the labelled APL lowers the share of Kenyon cells active from 68% to 61%; signing both APL cells GABAergic lowers it from 68% to 42%, as does applying every verified sign.
- [[Minnick 2026#^c34|c34]] *model*. Bitter receptor drive lowers MN9's response to sugar in the model (0.76 and 0.02 Hz at 100 and 200 Hz), although the bitter path onto MN9 is mostly excitatory at one hop.
- [[Minnick 2026#^c41|c41]] *model*. With no background activity, a neuron cannot lower a rate that is already zero, so inhibitory-signed pathways show nothing: seven regions evoke no response elsewhere, three of them (noduli, protocerebral bridge, rest of the central complex) because 71 to 100% of their output synapses come from cells signed inhibitory.
- [[Minnick 2026#^c42|c42]] *interpretation*. The steering neurons act on a silent network only by excitation of the driven side, and the authors attribute the misses to the absence of ongoing activity.
- [[Minnick 2026#^c44|c44]] *model*. On a 2 Hz background, DNp09 and MDN act by suppression of leg drive, the opposite of the sign measured in the animal for DNp09.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c01|c01]] *observation*. In the medulla layers M1 and M5, the dendrites of Mi1 and Tm3 see glutamate rise when the light goes off and fall when it comes on.
- [[Molina-Obando 2019#^c02|c02]] *observation*. The glutamate signal on Mi1 and Tm3 dendrites in M1 and M5 has the same polarity as the calcium signal in the L1 axon terminals and the opposite polarity to the calcium signal in Mi1 and Tm3 in the same layers.
- [[Molina-Obando 2019#^c05|c05]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not reduce the light responses of Mi1.
- [[Molina-Obando 2019#^c06|c06]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not affect the light responses of Tm3.
- [[Molina-Obando 2019#^c07|c07]] *observation*. Picrotoxin at 100 µM abolishes all visual responses of Mi1.
- [[Molina-Obando 2019#^c08|c08]] *observation*. Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1.
- [[Molina-Obando 2019#^c09|c09]] *observation*. In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations.
- [[Molina-Obando 2019#^c10|c10]] *observation*. At the highest picrotoxin concentrations the dendritic regions of Mi1 and Tm3 show a small fall in calcium in response to light.
- [[Molina-Obando 2019#^c11|c11]] *observation*. L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished.
- [[Molina-Obando 2019#^c12|c12]] *observation*. In T4/T5 axon terminals, 2.5 µM picrotoxin turns a nearly absent response to full-field flashes into an increase in calcium to both light ON and OFF.
- [[Molina-Obando 2019#^c13|c13]] *observation*. In T4/T5, raising picrotoxin from 2.5 to 100 µM in the same fly abolishes all ON responses and leaves the OFF responses unchanged.
- [[Molina-Obando 2019#^c14|c14]] *interpretation*. T4/T5 still show ON responses at 2.5 µM picrotoxin when the responses of their main inputs Mi1 and Tm3 are gone, which the authors take to mean other neurons and a lack of local inhibition contribute to T4 responses.
- [[Molina-Obando 2019#^c17|c17]] *anatomy*. GluClα mRNA is strongly expressed in all the major ON-pathway medulla neurons Mi1, Tm3, Mi4 and Mi9, and also in the OFF-pathway neurons Tm1, Tm2, Tm4 and Tm9, more weakly in Tm9.
- [[Molina-Obando 2019#^c19|c19]] *anatomy*. Of the three GABA-A receptor genes, Rdl is strongly expressed in all major ON and OFF medulla interneurons, Lcch3 only weakly, and Grd is not detectable.
- [[Molina-Obando 2019#^c20|c20]] *observation*. With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present.
- [[Molina-Obando 2019#^c21|c21]] *observation*. The same picrotoxin-insensitive Rdl allele partially rescues Tm3 ON responses at 2.5 µM picrotoxin, most strongly in layer M1.
- [[Molina-Obando 2019#^c22|c22]] *interpretation*. The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl.
- [[Molina-Obando 2019#^c25|c25]] *interpretation*. The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3.
- [[Molina-Obando 2019#^c28|c28]] *observation*. With picrotoxin-insensitive GluClα as the only GluClα, the step response of Mi1 to light ON at 2.5 µM picrotoxin is partially rescued, specifically the step response, in all medulla layers.
- [[Molina-Obando 2019#^c29|c29]] *observation*. With picrotoxin-insensitive GluClα, the ON response of Tm3 is also partially rescued at 2.5 µM picrotoxin.
- [[Molina-Obando 2019#^c31|c31]] *observation*. At 100 µM picrotoxin the picrotoxin-insensitive GluClα does not rescue ON responses of Mi1 or Tm3, but does rescue T4/T5 ON responses to full-field flashes.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
- [[Molina-Obando 2019#^c33|c33]] *observation*. Removing GluClα from Mi1 alone by inverting a FlpStop exon leaves the Mi1 ON response present and not different from controls.
- [[Molina-Obando 2019#^c34|c34]] *observation*. Knocking down GluClα by RNAi in Mi1 or in Tm3 alone leaves the ON responses present and not significantly different from controls.
- [[Molina-Obando 2019#^c36|c36]] *observation*. In a full GluClα null, Mi1 and Tm3 light responses are dramatically affected: no increase in calcium is detectable and responses are largely absent in all layers.
- [[Molina-Obando 2019#^c37|c37]] *interpretation*. In the GluClα null Mi1 shows a small, transient fall in calcium on light ON, which the authors suggest could come from excitatory glutamate receptors or from OFF-pathway inputs.
- [[Molina-Obando 2019#^c39|c39]] *observation*. In the GluClα null all T4/T5 responses to moving ON edges are abolished in every direction, while responses to OFF edges remain, with amplitude and direction selectivity unchanged.
- [[Molina-Obando 2019#^c40|c40]] *observation*. In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF.
- [[Molina-Obando 2019#^c41|c41]] *interpretation*. The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly.
- [[Molina-Obando 2019#^c42|c42]] *interpretation*. ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses.
- [[Molina-Obando 2019#^c43|c43]] *interpretation*. Mi1 and Tm3 ON responses are lost whenever GluClα is disrupted in the whole visual system and kept when it is disrupted in one cell type.
