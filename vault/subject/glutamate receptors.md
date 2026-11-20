---
kind: subject
type: body-part
aliases: [GluClα, GluCl, glutamate-gated chloride channel]
---
The receptors through which glutamate acts on a neuron or a muscle: the chloride channel GluClα, which inhibits, and the receptors that excite (of the AMPA, kainate and NMDA kinds, and the metabotropic one). Which a cell carries decides the sign of glutamate at it.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c12|c12]] *model*. Glutamate is signed as inhibitory, on the grounds of the earlier brain model and a measurement in the fly's antennal lobe.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c05|c05]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not reduce the light responses of Mi1.
- [[Molina-Obando 2019#^c06|c06]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not affect the light responses of Tm3.
- [[Molina-Obando 2019#^c07|c07]] *observation*. Picrotoxin at 100 µM abolishes all visual responses of Mi1.
- [[Molina-Obando 2019#^c08|c08]] *observation*. Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1.
- [[Molina-Obando 2019#^c09|c09]] *observation*. In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations.
- [[Molina-Obando 2019#^c11|c11]] *observation*. L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished.
- [[Molina-Obando 2019#^c13|c13]] *observation*. In T4/T5, raising picrotoxin from 2.5 to 100 µM in the same fly abolishes all ON responses and leaves the OFF responses unchanged.
- [[Molina-Obando 2019#^c15|c15]] *anatomy*. The only glutamate-gated chloride channel in the fly genome is encoded by the gene GluClα.
- [[Molina-Obando 2019#^c16|c16]] *anatomy*. A GFP-tagged GluClα protein is widely expressed in the visual system, in the lamina, medulla, lobula and lobula plate, and more strongly in some proximal medulla layers.
- [[Molina-Obando 2019#^c17|c17]] *anatomy*. GluClα mRNA is strongly expressed in all the major ON-pathway medulla neurons Mi1, Tm3, Mi4 and Mi9, and also in the OFF-pathway neurons Tm1, Tm2, Tm4 and Tm9, more weakly in Tm9.
- [[Molina-Obando 2019#^c18|c18]] *anatomy*. The metabotropic glutamate receptor mGluR is not expressed in all ON-pathway medulla neurons.
- [[Molina-Obando 2019#^c22|c22]] *interpretation*. The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl.
- [[Molina-Obando 2019#^c26|c26]] *measurement*. In oocytes, wild-type GluClα gives fast activating, rapidly inactivating glutamate-induced currents that are sensitive to picrotoxin.
- [[Molina-Obando 2019#^c27|c27]] *measurement*. The GluClα S278T mutant gives glutamate-induced currents in oocytes that are less inactivating than wild type and not sensitive to picrotoxin.
- [[Molina-Obando 2019#^c28|c28]] *observation*. With picrotoxin-insensitive GluClα as the only GluClα, the step response of Mi1 to light ON at 2.5 µM picrotoxin is partially rescued, specifically the step response, in all medulla layers.
- [[Molina-Obando 2019#^c29|c29]] *observation*. With picrotoxin-insensitive GluClα, the ON response of Tm3 is also partially rescued at 2.5 µM picrotoxin.
- [[Molina-Obando 2019#^c30|c30]] *interpretation*. In vivo, GluClα is blocked by picrotoxin at lower concentrations than previously thought, so that no concentration blocks Rdl alone.
- [[Molina-Obando 2019#^c31|c31]] *observation*. At 100 µM picrotoxin the picrotoxin-insensitive GluClα does not rescue ON responses of Mi1 or Tm3, but does rescue T4/T5 ON responses to full-field flashes.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
- [[Molina-Obando 2019#^c33|c33]] *observation*. Removing GluClα from Mi1 alone by inverting a FlpStop exon leaves the Mi1 ON response present and not different from controls.
- [[Molina-Obando 2019#^c34|c34]] *observation*. Knocking down GluClα by RNAi in Mi1 or in Tm3 alone leaves the ON responses present and not significantly different from controls.
- [[Molina-Obando 2019#^c35|c35]] *measurement*. A GluClα FlpStop null mutant has 3.7 ± 0.6% of wild-type GluClα mRNA, and heterozygotes about half (40.1 ± 2.2%), the same as a deficiency (40.2 ± 8.2%).
- [[Molina-Obando 2019#^c36|c36]] *observation*. In a full GluClα null, Mi1 and Tm3 light responses are dramatically affected: no increase in calcium is detectable and responses are largely absent in all layers.
- [[Molina-Obando 2019#^c37|c37]] *interpretation*. In the GluClα null Mi1 shows a small, transient fall in calcium on light ON, which the authors suggest could come from excitatory glutamate receptors or from OFF-pathway inputs.
- [[Molina-Obando 2019#^c38|c38]] *observation*. GluClα null flies eclose but have locomotor deficits.
- [[Molina-Obando 2019#^c39|c39]] *observation*. In the GluClα null all T4/T5 responses to moving ON edges are abolished in every direction, while responses to OFF edges remain, with amplitude and direction selectivity unchanged.
- [[Molina-Obando 2019#^c40|c40]] *observation*. In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF.
- [[Molina-Obando 2019#^c42|c42]] *interpretation*. ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses.
- [[Molina-Obando 2019#^c43|c43]] *interpretation*. Mi1 and Tm3 ON responses are lost whenever GluClα is disrupted in the whole visual system and kept when it is disrupted in one cell type.
- [[Molina-Obando 2019#^c44|c44]] *interpretation*. GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present.
- [[Molina-Obando 2019#^c45|c45]] *interpretation*. Both GluClα and Rdl are ionotropic ligand-gated chloride channels, and the authors argue ionotropic inhibition suits fast processing in insects.
