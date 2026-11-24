---
kind: subject
type: behaviour
aliases: [tonic firing, basal inhibition]
---
Neurons that fire steadily and so hold their targets down, such that a target is driven by releasing it.

## What the sources say

*2026-11-20, from 26 sources.*

- **What was measured in the fly: blocking inhibition depolarises or excites the target.** Four sources removed synaptic inhibition and saw the target move. They differ in cell, route and size.

| | Cell type | What was done | Result | Claim |
|---|---|---|---|---|
| [[Liu 2015]] | warm projection neurons, in vivo whole-cell | synaptic inhibition blocked | depolarised by 6 ± 1 mV | [[Liu 2015#^c07]] |
| [[Liu 2015]] | warm-cool projection neurons | same | depolarised by 8 ± 4 mV, with oscillations of membrane potential | [[Liu 2015#^c08]], [[Liu 2015#^c09]] |
| [[Liu 2015]] | cool projection neurons | bath-applied antagonists | only slight disinhibition of cooling responses | [[Liu 2015#^c10]] |
| [[Groschner 2022]] | T4 neurons, in vivo whole-cell, in the dark | GluClα knocked down by RNAi in T4 | resting potential up by 11.94 mV; input resistance 5.28 ± 0.12 to 6.70 ± 0.16 GΩ | [[Groschner 2022#^c04]], [[Groschner 2022#^c05]] |
| [[McCarthy 2011]] | large ventrolateral clock neurons, brain explant | picrotoxin 100 µM (GABA-A blocker) | firing 5.94 ± 1.09 Hz, burst rate 0.9 ± 0.057 Hz, reversibly; trough more depolarised, no significant change in mean resting potential | [[McCarthy 2011#^c28]], [[McCarthy 2011#^c29]] |
| [[Rozenfeld 2019]] | antennal lobe projection neurons (ePNs) | atropine, or mAChR-A knock-down in GABAergic local neurons | odour responses rose, by glomerulus and odour; no number given in the claims | [[Rozenfeld 2019#^c03]], [[Rozenfeld 2019#^c09]] |

- **They differ in what the block shows.** Liu 2015 takes the 6 mV as showing that the warm cells are under tonic inhibition ([[Liu 2015#^c07]]). Groschner reads its 11.94 mV as persistent glutamate release onto T4 in the dark, which holds the cell near the chloride equilibrium potential ([[Groschner 2022#^c07]]); the rise in input resistance supports that ([[Groschner 2022#^c05]], [[Groschner 2022#^c28]]), and so does a peak in resistance before a preferred-direction ON edge ([[Groschner 2022#^c27]]). That is an inference: the release itself was not measured. McCarthy found more firing but no significant shift in mean resting potential ([[McCarthy 2011#^c29]]). Rozenfeld's reading, a standing inhibition of ePNs kept up by local neurons that the muscarinic receptor keeps excited, is the authors' conclusion ([[Rozenfeld 2019#^c04]]). Cool projection neurons gave little ([[Liu 2015#^c10]]): tonic inhibition is not shown for every cell type tested.
- **Withdrawal of tonic inhibition as a signal.** In the same Liu 2015 preparation, warming excites warm and warm-cool projection neurons partly by withdrawing tonic inhibition from the cool pathway ([[Liu 2015#^c24]]). Blocking inhibition abolished warming excitation in a Gr28b.d mutant, in flies with warm receptor cells silenced, and in warm-cool cells ([[Liu 2015#^c20]], [[Liu 2015#^c22]], [[Liu 2015#^c23]]); in wild-type warm cells it potentiated the response ([[Liu 2015#^c21]]). The authors say this route matters more the faster the warming ([[Liu 2015#^c25]]). Warm cells also hyperpolarise on cooling ([[Liu 2015#^c19]]). Where the cool projection neurons are held down by warming, that is by withdrawal of tonic excitation from cool receptor cells, not by inhibition ([[Liu 2015#^c11]], [[Liu 2015#^c12]]).
- **Who carries it, in the fly.** Of 17 inhibitory local neurons recorded in the proximal antennal protocerebrum, 14 were tonically active at room temperature, inhibited by warming and excited by cooling ([[Liu 2015#^c14]]); three had the opposite tuning ([[Liu 2015#^c15]]). Tonically active cool local neurons were GABAergic and glutamatergic ([[Liu 2015#^c16]]), and all six glutamatergic ones recorded were cool-type ([[Liu 2015#^c17]]). The proposed carriers lie in one region and are bilateral ([[Liu 2015#^c26]]). Glutamate released onto T4 is one more example ([[Groschner 2022#^c07]], [[Groschner 2022#^c08]]: the glutamatergic Mi9 neurons keep a degree of continuous activity in the dark, inferred from voltage).

- **Neurons that fire at rest, measured.**

| | Cell | Rate or behaviour | Preparation | Claim |
|---|---|---|---|---|
| [[Pool 2014]] | the four DSOG1 neurons | about 17 Hz at baseline, SD 6 Hz; unchanged by sucrose, denatonium or water, fed or deprived | live fly, cell-attached | [[Pool 2014#^c02]], [[Pool 2014#^c03]] |
| [[Azevedo 2020]] | slow tibia flexor motor neuron | about 30 Hz at rest; silent only when the tibia was extending or fully extended | dissected fly, whole-cell | [[Azevedo 2020#^c05]], [[Azevedo 2020#^c17]] |
| [[Liu 2015]] | inhibitory local neurons of the antennal protocerebrum | 14 of 17 tonically active at room temperature | in vivo whole-cell | [[Liu 2015#^c14]] |
| [[Hurkey 2023]] | flight motoneurons | slow tonic firing to a constant injected current | in vivo and dissected | [[Hurkey 2023#^c09]] |

- **DSOG1 is the clearest case of a tonic inhibitor held down by release.** Silencing the four neurons (Kir2.1) made flies consume water, sucrose and aversive compounds, fed or deprived ([[Pool 2014#^c10]]); fast silencing with shibire-ts did the same ([[Pool 2014#^c11]]); activating them with dTRPA1 cut sucrose intake by a third and water by half ([[Pool 2014#^c12]]). With them silenced, bitter stimulation gave strong calcium responses in feeding motor neurons ([[Pool 2014#^c13]]). Sensory responses and starvation-induced locomotion did not change ([[Pool 2014#^c14]]). DSOG1 does not contact those motor neurons directly ([[Pool 2014#^c15]]). The authors read the steady rate as a constant inhibitory tone on feeding ([[Pool 2014#^c09]]).
- **Tonic firing of motor neurons is set by excitation, with some inhibition.** The authors conclude the spontaneous firing of slow tibia flexor neurons is set by excitatory input ([[Azevedo 2020#^c12]]). Hyperpolarising them lowered the applied force ([[Azevedo 2020#^c13]]). In 110 of 3082 intermediate-neuron spikes the slow neuron had not fired first ([[Azevedo 2020#^c18]]); that happened when the leg was unloaded and waving, and the slow neuron's rate seemed held down by inhibition ([[Azevedo 2020#^c19]]). Hurkey: flight motoneurons are driven into tonic spiking by cholinergic input, as the authors read it ([[Hurkey 2023#^c59]]); knocking down GABA-A receptors or the glutamate-gated chloride channel raised their rates and left phase relationships similar ([[Hurkey 2023#^c21]]), so chemical lateral inhibition is not required for the splay pattern ([[Hurkey 2023#^c22]]).
- **Suggested, not shown.** Rest-encoding descending neurons might suppress other behaviours or drive tonic muscle tone ([[Aymanns 2022#^c08]]). Resting ascending neurons may be tonically active and inhibited by joint movement ([[Chen 2023#^c17]]). Fall of Roadrunner neuron activity in flight is read as inhibition ([[Dallmann 2026#^c05]]). At baseline, EPG neurons may receive broad inhibitory input ([[Ho 2022#^c24]]). Ambient glutamate in the hemolymph is hypothesised to hyperpolarise muscle tonically through extrasynaptic GluClα ([[Sustar 2026#^c17]]). Deep sleep may be a GABA-driven holding of the brain quiet ([[Tainton-Heap 2020#^c19]]), and a GABA-A strengthening overrides dFB-sleep LFP oscillations ([[Yap 2017#^c26]]; a field potential, not single cells). In the GluClα null, T4 calcium falls, which the authors take to be GABAergic inhibition masked in the intact fly ([[Molina-Obando 2019#^c41]], [[Molina-Obando 2019#^c40]]). Phantom is speculated to promote premotor activity by relieving an inhibition from Scapula ([[Shiu 2022#^c11]]).
- **Whole-brain imaging gives a mixed picture.** Dopamine neurons showed little activity while the fly rested or groomed, outside the mushroom body ([[Aimon 2019#^c07]]; fluorescence, not spikes). GABAergic and cholinergic lines both rose with walking ([[Aimon 2023#^c11]]), which the authors say is inconsistent with a global disinhibition ([[Aimon 2023#^c14]]).
- **What anatomy and predictions add (a transmitter is predicted, not measured).** GABAergic neurons hold more mitochondria per volume, which the authors take as a possible sign of higher activity; they suggest GABAergic neurons are more active and gate cholinergic output ([[Eckstein 2024#^c31]]). Highly reciprocal and high-degree neurons are mostly GABAergic ([[Lin 2024#^c23]]); 54 percent of 1,863 intrinsic, reciprocal neurons are GABAergic and 10 percent glutamatergic ([[Lin 2024#^c25]]). In an 827-neuron network, inhibitory neurons are about 23% of cells but give about 45% of synapses (our arithmetic from 77% and 55%; [[Ozdil 2026#^c19]]).

- **What models give.** Li 2026 fitted a rate network to one fly's neuropil-level calcium: silencing a few inhibitory cells runs it away, and silencing the excitatory partner restores baseline ([[Li 2026#^c35]], [[Li 2026#^c36]], [[Li 2026#^c32]], [[Li 2026#^c31]], [[Li 2026#^c30]], [[Li 2026#^c33]]). Ozdil 2026 silenced inhibitory clusters WED and c6 in its model and activity widened ([[Ozdil 2026#^c26]]); in flies, activating c23 neurons (inhibitory in the model) suppressed grooming ([[Ozdil 2026#^c29]], [[Ozdil 2026#^c30]]). An 2026 gave the Shiu et al. model membrane noise; removing weak edges then produced over-excitation and loss of inhibition ([[An 2026#^c21]], [[An 2026#^c22]], [[An 2026#^c24]]), while without noise the suppression index barely moved ([[An 2026#^c23]]) and a silent pathway was disinhibited ([[An 2026#^c25]], [[An 2026#^c28]]). Maesani 2015 gave each model neuron a bias input that constitutively drives it ([[Maesani 2015#^c18]]); that fits walking-bout lengths, not neurons.

- **Against the model's assumption of no ongoing activity.** Shiu 2024 states that, with basal firing zero, an inhibitory connection onto an inactive neuron has no effect and that activating an inhibitory neuron alone cannot change its targets ([[Shiu 2024#^c25]], [[Shiu 2024#^c26]]); it expects poor results for circuits with extensive basal inhibition ([[Shiu 2024#^c46]]). Its failures are on neurons predicted inhibitory (Tentacular, Phantom) or neuromodulatory ([[Shiu 2024#^c78]]); Phantom activating MN9 is the one it names, with suspected inhibition of an inhibitory neuron, which a silent model cannot do ([[Shiu 2024#^c60]]). Minnick 2026 saw the same in a BANC-based copy: inhibitory-signed pathways showed nothing, seven regions evoked no response, and adding 2 to 10 Hz Poisson input to every neuron let steering neurons act by suppression ([[Minnick 2026#^c41]], [[Minnick 2026#^c42]], [[Minnick 2026#^c43]]). Measured resting firing at 17 Hz and 30 Hz, and depolarisations of 6 to 12 mV on blocking inhibition, in cells of several types, show that real cells are not silent at rest ([[Pool 2014#^c02]], [[Azevedo 2020#^c05]], [[Liu 2015#^c07]], [[Groschner 2022#^c04]]).
- **For it.** The model still gets right a case where inhibition acts at once: the Ir94e taste neurons inhibit MN9, and optogenetic activation inhibited proboscis extension ([[Shiu 2024#^c67]]; the claim does not say through which route). The JO-CE and JO-F prediction held in imaging ([[Shiu 2024#^c76]]), with JO-F silent in the full model ([[An 2026#^c25]]).
- **Not settled by these.** Whether the connectome's inhibitory neurons are tonically active, apart from the few cell types listed above, is not measured here. Nearly all direct measurements are of cells of the antennal and optic lobes, a clock neuron explant and motor neurons; none is a whole-brain count. The runaway in the models (Q014) is called disinhibition by Li 2026 ([[Li 2026#^c36]]) and over-excitation in An 2026 ([[An 2026#^c21]]), on different connectomes, with different noise. Whether glutamate acts as the inhibitor in each case (Q031) is shown only for GluClα in T4 and in motor neurons ([[Groschner 2022#^c07]], [[Hurkey 2023#^c21]]); Liu 2015 finds tonic glutamatergic local neurons but not their sign at the target ([[Liu 2015#^c16]]).

## In the project

- The model cannot have it: a neuron that is silent cannot be held down, and nothing fires without input.
- [[limitations#^B8|limitation B8]]; [[saturation]], section [[saturation#5. What neither state tells us|5]]; [[Q016 resting state|Q016]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c07|c07]] *observation*. Dopamine neurons showed surprisingly little activity while the fly rested or groomed, apart from the mushroom body area.

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c11|c11]] *observation*. Lines for excitatory (cholinergic) and inhibitory (GABAergic) neurons both show an increase in global activity during walk.
- [[Aimon 2023#^c14|c14]] *interpretation*. That inhibitory neurons are also broadly active during walk is, in the authors' words, inconsistent with a global disinhibition as the cause of the broad rise in activity.

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c21|c21]] *observation*. In the noisy model, failure after removal of weak edges is over-excitation and loss of inhibition rather than loss of output.
- [[An 2026#^c22|c22]] *model*. In the noisy model the bitter suppression of the sugar response weakens step by step as weak edges are removed: the suppression index goes from 0.83 in the full model to 0.91, 0.72, 0.40 and -0.61 after removing edges of up to 2, 5, 10 and 31 synapses, where bitter then raises the output.
- [[An 2026#^c23|c23]] *model*. Without noise the same suppression index holds at 0.96, 0.87 and 0.93 after removing edges of up to 2, 5 and 10 synapses (0.96 in the full model).
- [[An 2026#^c24|c24]] *model*. In the noisy model the MN9 rate under sugar and bitter together rises from 5.9 ± 2.9 Hz in the full model to 3.5, 15.1, 31.0 and 48.1 Hz after removing edges of up to 2, 5, 10 and 31 synapses.
- [[An 2026#^c25|c25]] *model*. Grooming pathway specificity (aBN1 rate for JON-CE minus for JON-F) collapses when weak edges are removed because the JON-F pathway, silent in the full model (0.33 Hz), is disinhibited.
- [[An 2026#^c28|c28]] *anatomy*. The synapses from the intermediates of the JON-F pathway onto aBN1 are 222 excitatory and 671 inhibitory, and the 671 are spread over 78 connections.

### [[Aymanns 2022]]

Female D. melanogaster, 10 days after eclosion, starved overnight, raised at 25 °C (recording temperature not stated). Head-fixed on a spherical treadmill, thoracic cervical connective opened; two-photon imaging of GCaMP6s in the axons of descending neurons (DNs) from the brain, about 16 Hz, 5 animals.

- [[Aymanns 2022#^c08|c08]] *interpretation*. Rest-encoding descending neurons may suppress other behaviours, or may drive the tonic muscle tone that holds a posture.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c05|c05]] *measurement*. The slow tibia flexor motor neuron fired about 30 Hz at rest.
- [[Azevedo 2020#^c12|c12]] *interpretation*. The authors conclude that the spontaneous firing of slow motor neurons is set by excitatory synaptic input.
- [[Azevedo 2020#^c13|c13]] *observation*. Hyperpolarising slow motor neurons made the fly let go of the force probe, that is, lowered the applied force; zero spikes in the fast and the intermediate neurons did not move the probe.
- [[Azevedo 2020#^c17|c17]] *observation*. The slow motor neuron was silent only when the tibia was extending or fully extended; otherwise it was firing.
- [[Azevedo 2020#^c18|c18]] *measurement*. A small share of intermediate-neuron spikes were not preceded by a spike in the slow neuron: 110 of 3082 spikes.
- [[Azevedo 2020#^c19|c19]] *interpretation*. Where the order of recruitment was broken, it happened when the leg was unloaded and waving quickly, and the slow motor neuron's spike rate appeared to be held down by inhibition.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c18|c18]] *anatomy*. Within clusters of descending neurons found by the Louvain method, connections are predominantly excitatory, and between clusters they are dominated by inhibition.
- [[Braun 2024#^c19|c19]] *anatomy*. Four "web" descending neurons of cluster 2 (take-off and landing) inhibit large numbers of descending neurons of cluster 3 (walking): 96, 86, 45 and 41.
- [[Braun 2024#^c20|c20]] *observation*. Silencing a fraction of the gnathal-ganglion descending neurons with the light-gated chloride channel GtACR1 made flies groom even at low light intensities.

### [[Chen 2023]]

Female Drosophila melanogaster, 3 to 6 days after eclosion, kept at 25 °C and 70% humidity; head-fixed and tethered on a spherical treadmill under a two-photon microscope; calcium imaging (OpGCaMP6f, 3.7 to 4.3 frames a second) of ascending-neuron axons in the cervical connective; spontaneous behaviour plus puffs of air or CO2 to rouse sedentary animals.

- [[Chen 2023#^c17|c17]] *interpretation*. The authors suggest that the resting-state ascending neurons may be tonically active and inhibited by the sensing of joint movement.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c18|c18]] *interpretation*. The authors read the correlation between the innervation of a glomerulus by local neurons and its receptor neuron drive as consistent with the density of inhibitory innervation being adapted to the average afferent input to each glomerulus, if the odours are representative of natural ones.
    - supports [[Chou 2010#^c17]]
- [[Chou 2010#^c24|c24]] *observation*. Line7 local neurons are typically of high spontaneous firing rate, weak odour-evoked excitation and strong odour-evoked inhibition.
- [[Chou 2010#^c28|c28]] *measurement*. Pan-glomerular local neurons (28 percent of the cells recorded; 26 against 67 others) have significantly higher spontaneous firing rates than other local neurons (p < 0.01) and significantly weaker mean and maximum odour responses (p < 0.05, t-tests).
- [[Chou 2010#^c33|c33]] *interpretation*. The authors read the high spontaneous firing of pan-glomerular local neurons as a sign that they broadcast tonic inhibition across the lobe, and the inhibition of these cells by odours, because they are mainly GABAergic, as a disinhibition of the whole lobe in an odour.
- [[Chou 2010#^c34|c34]] *interpretation*. The authors suggest that local neurons that avoid pheromone glomeruli and fire an early burst may inhibit the first 100 ms of projection neuron responses, when projection neuron firing peaks, and that selected pheromone glomeruli are left out of that inhibition.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c05|c05]] *interpretation*. The fall in RRN activity in flight is read as inhibition of RRN during flight.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c31|c31]] *interpretation*. GABAergic neurons contain more mitochondria per volume than cholinergic or glutamatergic ones, and the authors take this as a possible sign of higher energy use and activity; they suggest that GABAergic neurons are more active and inhibit a wider array of targets, gating the output of cholinergic axons.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c04|c04]] *measurement*. In the dark, silencing GluClα in T4 depolarised the resting membrane potential by 11.94 mV on average.
    - supported by [[Groschner 2022#^c05]]
    - supported by [[Groschner 2022#^c07]]
- [[Groschner 2022#^c05|c05]] *measurement*. In the dark, silencing GluClα in T4 raised the input resistance from 5.28 ± 0.12 GΩ to 6.70 ± 0.16 GΩ (mean ± s.e.m.).
    - supports [[Groschner 2022#^c04]]
    - supported by [[Groschner 2022#^c28]]
- [[Groschner 2022#^c07|c07]] *interpretation*. Glutamate is released persistently in the dark onto T4, which keeps GluClα channels open and holds the cell's membrane potential near the chloride equilibrium potential, so that excitation is curtailed unless the glutamatergic Mi9 neurons are switched off first.
    - supports [[Groschner 2022#^c04]]
    - supported by [[Groschner 2022#^c27]]
- [[Groschner 2022#^c08|c08]] *interpretation*. Mi9 neurons kept a degree of continuous activity in darkness that stops abruptly when light falls on the centre of the receptive field.
- [[Groschner 2022#^c26|c26]] *model*. In a passive membrane two excitatory inputs combine sublinearly, while the coincidence of an excitatory input with the release from an inhibitory one will almost invariably combine supralinearly; the exception needs an excitatory reversal potential closer to the leak reversal than the inhibitory one.
- [[Groschner 2022#^c27|c27]] *measurement*. In T4 the input resistance reached a distinct peak, about 147% of the initial resistance, shortly before the depolarisation caused by an ON edge moving in the preferred direction; under all other conditions tested it showed, if anything, a dip.
    - supports [[Groschner 2022#^c07]]
- [[Groschner 2022#^c28|c28]] *measurement*. With GluClα silenced, the baseline input resistance of T4 was already equal to the peak values reached by wild-type cells.
    - supports [[Groschner 2022#^c05]]

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c24|c24]] *interpretation*. The authors propose that, at baseline, EPG neurons receive broad inhibitory inputs and weak, infrequent excitatory R5 input, and that sleep loss strengthens R5 input to more EPG neurons.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c09|c09]] *observation*. Flight motoneurons respond to a constant injected current with slow tonic firing.
- [[Hurkey 2023#^c21|c21]] *observation*. Knocking down GABA-A receptors or the glutamate-gated chloride channel in the motoneurons raises their firing rates and leaves the phase relationships similar.
- [[Hurkey 2023#^c22|c22]] *interpretation*. Chemical lateral inhibition among the motoneurons is not required for the splay pattern.
- [[Hurkey 2023#^c59|c59]] *interpretation*. The motoneurons are driven into tonic spiking by cholinergic input, which is the reason given for treating them as phase oscillators.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c30|c30]] *model*. Strengthening inhibition onto the P-EN or P-EG neurons, by reversing the excitatory input or by raising the inhibitory strength, silenced those neurons, while the opposite changes led to seizure.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c18|c18]] *observation*. The correlation between spikes of two projection neurons of one glomerulus is largely unaffected by 5 µM picrotoxin, a blocker of GABA-A receptors.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c30|c30]] *model*. Silencing the 3% of neurons whose time constants training shortened most does little up to a 2.5% block (loss near 0.1), then raises the loss about a thousandfold at 3%.
- [[Li 2026#^c31|c31]] *model*. Silencing excitatory neurons of the shortened-time-constant group changes the loss by orders of magnitude less than silencing the inhibitory ones, which reproduce the full effect.
- [[Li 2026#^c32|c32]] *model*. Silencing the top 5% of inhibitory neurons ranked by the size of their summed outgoing weight drives the loss to effectively unbounded values; no other 5% to 100% bin does.
- [[Li 2026#^c33|c33]] *model*. Blocking 20% to 100% of the excitatory-to-inhibitory or inhibitory-to-excitatory synapses inside S1 takes the rates out of the bounded regime and the correlation to zero or below; the same blockade inside S2 or S3 leaves both at baseline.
- [[Li 2026#^c35|c35]] *model*. Silencing the inhibitory cell types MBON06, LPi15 or ILN2F_b alone (two to four cells each) drives the loss to unbounded values; silencing the excitatory partner alone leaves it at baseline, and silencing both returns it to baseline.
- [[Li 2026#^c36|c36]] *interpretation*. The authors conclude that the runaway after silencing an essential inhibitory cell is disinhibition: the inhibition released one excitatory partner into runaway activity.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c23|c23]] *anatomy*. Neurons with a reciprocal degree above 100 are mostly GABAergic, and neurons of high total degree are mostly GABAergic; for many of these, over half their connections are reciprocal.
- [[Lin 2024#^c25|c25]] *anatomy*. 1,863 neurons are intrinsic, highly reciprocal and make most of their connections inside one neuropil; 54 percent of them are GABAergic and another 10 percent glutamatergic. The authors name the mushroom body APL neurons, the lobula CT1 neurons and the antennal lobe local neurons as known examples that give feedback inhibition.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c07|c07]] *measurement*. Blocking synaptic inhibition depolarised warm projection neurons by 6 ± 1 mV (mean ± s.e.m.), which the authors take to show that these cells are under tonic inhibition.
- [[Liu 2015#^c08|c08]] *measurement*. Blocking synaptic inhibition depolarised warm-cool projection neurons by 8 ± 4 mV (mean ± s.e.m.) with modest effects on their thermal responses.
- [[Liu 2015#^c09|c09]] *observation*. In warm-cool projection neurons, blocking synaptic inhibition tended to induce oscillations of the membrane potential.
- [[Liu 2015#^c10|c10]] *observation*. Bath-applied antagonists of inhibitory transmitter receptors produced only slight disinhibition of the cooling responses of the cool projection neurons, in contrast to the 6 mV depolarisation of warm projection neurons.
- [[Liu 2015#^c11|c11]] *observation*. Warming still suppressed the tonic activity of the cool projection neurons when synaptic inhibition was blocked.
    - supported by [[Liu 2015#^c12]]
- [[Liu 2015#^c12|c12]] *interpretation*. From that, the authors conclude that warming inhibits cool projection neurons by withdrawing tonic excitation from cool thermoreceptor cells.
    - supports [[Liu 2015#^c11]]
- [[Liu 2015#^c14|c14]] *measurement*. Most of the inhibitory local neurons recorded in the proximal antennal protocerebrum (14 of 17) were tonically active at room temperature, inhibited by warming and excited by cooling.
- [[Liu 2015#^c15|c15]] *observation*. The three remaining local neurons had the opposite tuning: one GABAergic local neuron was excited by warming and inhibited by cooling.
- [[Liu 2015#^c16|c16]] *observation*. Tonically active cool local neurons were found among both GABAergic and glutamatergic neurons.
- [[Liu 2015#^c17|c17]] *observation*. All six glutamatergic local neurons recorded were excited by cooling and inhibited by warming, like the cool local neurons.
- [[Liu 2015#^c19|c19]] *observation*. Warm projection neurons hyperpolarise on cooling, and cooling also evokes a barrage of excitatory postsynaptic potentials riding on the hyperpolarised potential.
- [[Liu 2015#^c20|c20]] *observation*. In a mutant of the warm receptor Gr28b.d, blocking inhibition abolished the warming-evoked excitation of warm projection neurons.
- [[Liu 2015#^c21|c21]] *observation*. In wild-type warm projection neurons, blocking inhibition potentiated the warming responses and did not eliminate them.
- [[Liu 2015#^c22|c22]] *observation*. When the warm thermoreceptor cells were silenced with histamine, blocking inhibition nearly abolished warming-evoked excitation of warm projection neurons, as in the mutant.
- [[Liu 2015#^c23|c23]] *observation*. The same held for warm-cool projection neurons: warming-evoked excitation persisted in the Gr28b.d mutant and was abolished by blocking synaptic inhibition.
- [[Liu 2015#^c24|c24]] *interpretation*. Warming-evoked excitation of the warm and warm-cool projection neurons arises partly from the withdrawal of tonic inhibition from the cool pathway, which sums with the excitation from warm receptor cells.
- [[Liu 2015#^c25|c25]] *interpretation*. The inhibition-driven route to warming-evoked excitation matters more the faster the warming: the warm pathway dominates at about 1 °C per s and the cool pathway at about 10 °C over 100 ms.
- [[Liu 2015#^c26|c26]] *anatomy*. The proposed local neurons that carry the tonic inhibition lie in one brain region and are bilateral; most arborise broadly in the posterior antennal protocerebrum.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c18|c18]] *model*. The networks were fully connected, with recurrent and reciprocal connections, and each neuron had a bias input that constitutively drives its activity.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c28|c28]] *measurement*. Picrotoxin (100 μM), a GABA-A receptor blocker, raised the lLNv firing rate to 5.94 ± 1.09 Hz and the burst rate to 0.9 ± 0.057 Hz, reversibly.
- [[McCarthy 2011#^c29|c29]] *observation*. Picrotoxin made the trough of the rhythmic membrane activity more depolarised and added action potentials to each burst, with no significant change in mean resting potential.
- [[McCarthy 2011#^c39|c39]] *observation*. Picrotoxin did not remove the synchrony of lLNv pairs (n = 5), and two tonically firing pairs began to burst and became more synchronous.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c41|c41]] *model*. With no background activity, a neuron cannot lower a rate that is already zero, so inhibitory-signed pathways show nothing: seven regions evoke no response elsewhere, three of them (noduli, protocerebral bridge, rest of the central complex) because 71 to 100% of their output synapses come from cells signed inhibitory.
- [[Minnick 2026#^c42|c42]] *interpretation*. The steering neurons act on a silent network only by excitation of the driven side, and the authors attribute the misses to the absence of ongoing activity.
- [[Minnick 2026#^c43|c43]] *model*. Adding independent Poisson input of 2 to 10 Hz to every neuron keeps LPLC2 driving the giant fibre (24.5, 14.2 and 5.2 Hz above control at 2, 5 and 10 Hz) and lets the steering neurons act by suppression.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c40|c40]] *observation*. In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF.
- [[Molina-Obando 2019#^c41|c41]] *interpretation*. The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c19|c19]] *anatomy*. By the predicted transmitter, about 77% of the neurons of the network are excitatory but they give about 55% of its synapses, so inhibitory neurons give more synapses each.
- [[Ozdil 2026#^c26|c26]] *model*. In the model, silencing the inhibitory clusters WED and c6 amplified network activity more widely, in all seeds.
- [[Ozdil 2026#^c29|c29]] *measurement*. Activating the c23 neurons (inhibitory in the model) with light for 3 s in flies already grooming made the antenna-foreleg distance rise and held it so, which means that grooming was suppressed, in some cases with a change to other behaviours such as foreleg rubbing.
- [[Ozdil 2026#^c30|c30]] *interpretation*. The authors take c23 ('asteroid') neurons to inhibit one another reciprocally, and to inhibit their ipsilateral excitatory circuit and the targeted antenna's aMN4.

### [[Pool 2014]]

Adult female D. melanogaster, 3 to 5 days old for recording, live fly with the brain exposed at the suboesophageal zone; loose-patch (cell-attached) extracellular recording of DSOG1 neurons identified by GFP, temperature of the recording not stated. Behaviour by silencing (Kir2.1, TNT, shibire-ts) and activating (dTRPA1) the neurons.

- [[Pool 2014#^c02|c02]] *measurement*. Cell-attached recordings in live flies found DSOG1 neurons firing at about 17 Hz at baseline, with a standard deviation of 6 Hz.
- [[Pool 2014#^c03|c03]] *observation*. DSOG1 firing did not change with 1 M sucrose, 1 mM denatonium or water on the proboscis, in fed flies or in deprived flies.
- [[Pool 2014#^c09|c09]] *interpretation*. A firing rate near 17 Hz that did not change with taste, hunger, thirst or gut distension is read by the authors as a constant inhibitory tone on the feeding circuit.
- [[Pool 2014#^c10|c10]] *measurement*. Silencing the four DSOG1 neurons (Kir2.1) made flies consume water, sucrose, and aversive compounds (denatonium, 6 M sodium chloride, 100% ethanol) for about 150 s and about one microlitre, in fed and in deprived flies; controls did not consume under fed conditions.
- [[Pool 2014#^c11|c11]] *observation*. Rapid silencing of DSOG1 output with shibire-ts, which acts within minutes, also led to overconsumption.
- [[Pool 2014#^c12|c12]] *measurement*. Activating DSOG1 neurons with dTRPA1 reduced sucrose consumption by a third and water consumption by half.
- [[Pool 2014#^c13|c13]] *observation*. With DSOG1 silenced, bitter stimulation of the proboscis produced strong calcium responses in the proboscis-extension motor neurons E49 and the ingestion motor neurons MN11, which controls did not show.
- [[Pool 2014#^c14|c14]] *observation*. Silencing DSOG1 did not touch the responses of the sugar-sensing (Gr5a) or bitter-sensing (Gr66a) sensory neurons, and did not change starvation-induced locomotion.
- [[Pool 2014#^c15|c15]] *anatomy*. DSOG1 does not contact the feeding motor neurons E49 or MN11 directly, so its inhibition works through circuits upstream of them.
- [[Pool 2014#^c16|c16]] *anatomy*. DSOG1 has dendrites in the suboesophageal zone and axons in the suboesophageal zone and the ventral nerve cord; each of the four has a similar morphology.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c27|c27]] *model*. The first eigenvector of the matrix, the one with the largest eigenvalue, is a set of mutually inhibiting neurons (VCH, DCH, LPi15 and Am1 of the lobula plate) with a negative real eigenvalue: the linear dynamics alternate in sign at each step, and with rectified activity the neurons inactivate rapidly after activation.
- [[Pospisil 2024#^c28|c28]] *model*. Eigenvector 45 is the mutually inhibiting set of GABAergic R4d ring neurons of the ellipsoid body (99% of its synapses there), with complete mutual inhibition; with uniform drive and one neuron given more, only that neuron stays active in the simulation.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c03|c03]] *observation*. Atropine raised ePN odour responses in the whole antennal lobe, and the change differed between glomeruli and odours: for apple cider vinegar some ePN types (VA2, VA3) rose markedly more than others.
- [[Rozenfeld 2019#^c04|c04]] *interpretation*. Blocking the muscarinic receptor therefore releases ePNs from a standing inhibition: the authors read the rise in ePN baseline and odour response as loss of inhibition by local neurons that the receptor keeps excited, and conclude the effect is a general ePN inhibition by mAChR-A.
- [[Rozenfeld 2019#^c09|c09]] *observation*. Knock-down of mAChR-A in GABAergic local neurons increased ePN odour responses, as atropine did; knock-down in ORNs or in ePNs had no significant effect on their own odour responses.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c29|c29]] *interpretation*. The authors suggest that Krasavietz class 1 and class 2 LNs, which code the input tonically in proportion to its strength and duration, might serve gain control of the receptor neurons' input, with the receptor neuron axon terminals as the proposed target of GABAergic inhibition.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c11|c11]] *interpretation*. Phantom, predicted to be inhibitory and synapsing onto Scapula, is speculated to promote premotor activity by relieving the inhibition that Scapula puts on premotor neurons.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c25|c25]] *model*. Because basal firing is zero, an inhibitory connection onto an inactive neuron has no effect.
- [[Shiu 2024#^c26|c26]] *model*. Because the basal firing rate is 0, activating an inhibitory neuron with no other input cannot change the firing of its targets.
- [[Shiu 2024#^c46|c46]] *interpretation*. The model is expected to simulate poorly circuits with extensive basal inhibition (because basal firing is zero) and circuits with extensive neuromodulation or extrasynaptic signalling.
- [[Shiu 2024#^c60|c60]] *observation*. The model fails to predict that the Phantom cell type activates MN9; Phantom is predicted inhibitory, and the authors suspect it acts by inhibiting an inhibitory neuron (Scapula), which cannot work in the model with zero basal firing.
- [[Shiu 2024#^c67|c67]] *observation*. The model predicts that Ir94e taste neurons inhibit MN9, and optogenetic activation of Ir94e neurons inhibited proboscis extension to 50 mM sucrose, as for bitter neurons.
- [[Shiu 2024#^c76|c76]] *observation*. The model predicts that JO-CE neurons drive aBN1 and JO-F neurons do not, despite 78 synapses onto it; calcium imaging in the fly agreed.
- [[Shiu 2024#^c78|c78]] *observation*. The model failed to predict behaviour for neurons predicted inhibitory (Tentacular, Phantom) or neuromodulatory (Usnea).

### [[Sustar 2026]]

Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.

- [[Sustar 2026#^c17|c17]] *interpretation*. Ambient glutamate in the hemolymph is hypothesised to activate extrasynaptic GluClα and so to hyperpolarise muscle tonically, raising the threshold for contraction.

### [[Tainton-Heap 2020]]

Female D. melanogaster, 3 to 5 days old, reared at 25 °C; pan-neuronal nuclear GCaMP6f (nlsGCaMP6f), two-photon imaging of 18 slices of the central brain at 3.3 Hz in tethered flies on an air-supported ball, brain bathed in extracellular fluid at room temperature; spontaneous sleep after 24 h of sleep deprivation (n=7 flies), and optogenetic activation of R23E10 (dorsal fan-shaped body) neurons; a neuron is "active" by a calcium-signal criterion, not by spikes.

- [[Tainton-Heap 2020#^c19|c19]] *interpretation*. Drug-induced deep sleep in flies shows decreased neural activity, which the authors take to suggest a GABA-driven mechanism holding the brain quiet.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c53|c53]] *observation*. A small amount of odour-evoked lateral inhibition remained in shakB2 PNs.
- [[Yaksi 2010#^c64|c64]] *measurement*. Other VC2 PN odour responses were significantly larger in shakB2 flies.
- [[Yaksi 2010#^c66|c66]] *observation*. Most responses of control VC2 PNs are disinhibited by GABA receptor antagonists (5 μM picrotoxin and 20 μM CGP54626).
- [[Yaksi 2010#^c65|c65]] *measurement*. The increase in VC2 PN odour responses by GABA antagonists was significantly smaller in shakB2 than in control flies.
    - supports [[Yaksi 2010#^c67]]
- [[Yaksi 2010#^c80|c80]] *interpretation*. Cd2+ may slightly increase eLN excitability, probably by blocking the spontaneous IPSPs that eLNs receive.

### [[Yap 2017]]

Adult female D. melanogaster under 7 days old (Canton-S for the overnight recordings); tethered on an air-supported ball; local field potentials with glass electrodes (two-channel overnight, 16-channel probe, or exposed-brain single electrode); 22 to 24 °C for overnight recordings, 22 to 23 °C bath for thermogenetic runs; no single-neuron recording.

- [[Yap 2017#^c26|c26]] *interpretation*. Inducing sleep by strengthening GABA-A circuits in the fly brain overrides the LFP oscillations associated with dFB-induced sleep.
