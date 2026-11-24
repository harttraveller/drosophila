---
kind: subject
type: body-part
aliases: [gap junctions]
---
Connections through which current passes directly from one neuron to another, which a map of chemical synapses does not show.

## What the sources say

*2026-11-20, from 14 sources.*

- **Measured in the fly, three cases, three different answers.** Only three sources recorded from fly neurons for electrical coupling. They looked at different cells and found different things.

| | [[Hurkey 2023]] | [[Kazama 2009]] | [[McCarthy 2011]] |
|---|---|---|---|
| Cells | the five dorsal longitudinal flight motoneurons (MN1-5), adult male | antennal lobe projection neurons of one glomerulus (DM6), adult female | large ventrolateral clock neurons (lLNv), adult female |
| Preparation | paired whole-cell patch of somata in the dissected nerve cord | in vivo whole-cell, antennae removed | brain explant at 22 °C, whole-cell, 20 pA for 30 s |
| Result | weak, bidirectional, non-rectifying coupling ([[Hurkey 2023#^c25]]); coupling coefficient 0.023 ± 0.003 for MN1-MN2 and MN3-MN4, 0.01 ± 0.0027 for other MN1-4 pairs ([[Hurkey 2023#^c27]]) | coupled and always reciprocal ([[Kazama 2009#^c31]]); no coefficient given in the text | no effect of current in one cell on the other, 9 of 9 pairs ([[McCarthy 2011#^c17]]), and no response to a spike ([[McCarthy 2011#^c18]]) |

- **Where they differ.** Electrical coupling is found between flight motoneurons and between projection neurons of one glomerulus, and not between lLNv pairs ([[McCarthy 2011#^c17]]). Its presence is a property of the cell type, not of the fly. The lLNv note records that 8 lLNv per brain make a perturbation of one cell small, and that the legend gives n = 6 for the same experiment ([[McCarthy 2011#^c17]]).
- **Strength and form depend on the pair and on the signal.** Among flight motoneurons the coupling coefficient is twice as high for two pairs ([[Hurkey 2023#^c27]]). The note on that claim gives the spread as s.e.m. on one side and s.d. on the other. The slow afterhyperpolarization crosses better (0.042 ± 0.04) than the brief spike overshoot (0.01 ± 0.004) ([[Hurkey 2023#^c29]]), so an electrical synapse passes slow changes more than spikes. The coefficient is defined as a ratio of peak voltages in the legend and of charges in the text ([[Hurkey 2023#^c28]]), so values are not comparable across definitions. Charge passed is linear in charge injected ([[Hurkey 2023#^c26]]).
- **Projection neurons: mixed synapses, and confined to one glomerulus.** Coupling is stronger for depolarising than hyperpolarising steps. Cadmium (100 µM) lowers depolarising transmission without abolishing it and leaves hyperpolarising transmission unchanged ([[Kazama 2009#^c32]]). The authors conclude the connections are mixed electrical and chemical ([[Kazama 2009#^c33]]). Cadmium blocks chemical transmission only indirectly, and the transmitter of the chemical part is not named (note to [[Kazama 2009#^c32]]). Coupling between projection neurons of different glomeruli is negligible, and dyes showed no coupling to other antennal lobe neurons ([[Kazama 2009#^c34]]).
- **Coupling changes what a neuron does (flight motoneurons, adult male).** Knocking down the gap-junction protein ShakB lowers coupling below the detection limit ([[Hurkey 2023#^c24]]). It destroys the splay state without changing firing rates ([[Hurkey 2023#^c32]]). Over-expressing ShakB makes the neurons fire together ([[Hurkey 2023#^c33]]): the MN4-MN5 synchronization index is 0.56 (median, 11 animals) in controls and 0.84 (7 animals) with over-expression ([[Hurkey 2023#^c34]]). The firing of one cell can be depressed during and after the other's afterhyperpolarization ([[Hurkey 2023#^c30]]). Chemical lateral inhibition is not required for the splay ([[Hurkey 2023#^c22]]), and no output synapses from these motoneurons were found in the nerve cord, by two methods that do not exclude them ([[Hurkey 2023#^c20]]). Dye coupling showed only after FMRP knockdown raised dye uptake ([[Hurkey 2023#^c31]]).
- **What the authors conclude beyond the data.** Weak electrical synapses desynchronize and stronger ones synchronize ([[Hurkey 2023#^c35]]); an electrical synapse can reverse the sign of an input and desynchronize an ensemble ([[Hurkey 2023#^c36]]). These are conclusions about flight motoneurons.
- **What a model gives (not a fly measurement).** In the Hurkey conductance-based model a gap junction is a linear, non-rectifying conductance ([[Hurkey 2023#^c48]]), 43.5 pS per pair in the homogeneous case, 86.59 pS for MN1-MN2 and MN3-MN4 in the heterogeneous case, 3 nS for strong coupling ([[Hurkey 2023#^c49]]). Coupling coefficient under 0.05 gives splay, 0.05 to 0.21 gives several stable states, above 0.21 gives synchrony ([[Hurkey 2023#^c51]]). Over 60 s of simulation the MN4-MN5 index was 0.54 at 0.005 and 1.0 at 0.258 ([[Hurkey 2023#^c52]]). The model splays without a pronounced afterhyperpolarization ([[Hurkey 2023#^c53]]). Raising Shab conductance moves the spike onset type and the model then synchronizes ([[Hurkey 2023#^c54]]). Pair-specific coupling reproduces the preferred firing orders ([[Hurkey 2023#^c55]]). Gap junctions act as extra leak and capacitance and so change firing rates ([[Hurkey 2023#^c56]]); that differs from the measured unchanged rates after knockdown ([[Hurkey 2023#^c32]]).
- **A model result for a fast, strong electrical synapse.** In a whole-brain model with chemical synapses only, the giant fibre's 13 chemical synapses are 0.5% of the tergotrochanteral motor neuron's input and the pathway does not conduct ([[Minnick 2026#^c35]]). One hand-added connection standing for the electrical part makes the motor neuron follow from 104 synapse equivalents (7.9% of input, 19 Hz) and one for one from 208 ([[Minnick 2026#^c36]]). The connectome holds only the chemical part ([[Minnick 2026#^c37]]). This is a model run, not a recording.
- **Not in the connectomes.** The electron-microscopy datasets do not hold electrical synapses: not in the hemibrain ([[Turner 2021#^c01]]); gap junctions cannot be identified in the FlyWire dataset ([[Shiu 2024#^c43]]); the synaptic connectome gives no map of them ([[Lin 2024#^c10]]); one source's text names detection of T-bars and postsynaptic partners and no other kind ([[Berg 2026#^c06]]). A connectome gives no electrical synapses ([[Beiran 2025#^c27]]); gap junctions are listed as outstanding before connection signs are accurate ([[Eckstein 2024#^c42]]).
- **Models that leave them out.** [[An 2026#^c11]], [[Shiu 2024#^c42]], [[Li 2026#^c09]], [[Minnick 2026#^c20]], [[Kakaria 2017#^c19]] (the authors say it is common in insect neurons) and [[Lappalainen 2024#^c41]]. In the optic lobe model a multi-compartment cell joined by bidirectional electrical synapses often oscillated in earlier attempts, so CT1 was split in two ([[Lappalainen 2024#^c03]]). Li 2026 names the omission as shaping whole-brain computation and calls its mechanisms hypotheses ([[Li 2026#^c10]]); Beiran 2025 says systems driven largely by gap-junction coupling may be too far from its model ([[Beiran 2025#^c28]]).
- **Not settled by these:** how many electrical synapses the fly has, where, and how strong; whether the lLNv result (explant, 9 pairs) holds in vivo; the strength of any pair outside these three cell types; the transmitter of the chemical part of the projection-neuron connection.

**Against the model's assumption of no electrical synapses**

- Measured in the fly, electrical coupling exists between projection neurons of one glomerulus ([[Kazama 2009#^c31]]) and between flight motoneurons ([[Hurkey 2023#^c25]]), and in the motoneurons removing it changes the firing pattern ([[Hurkey 2023#^c32]]). A model with chemical synapses only lacks it, and one added connection changes whether the giant fibre drives its motor neuron ([[Minnick 2026#^c36]]).
- The coupling in the flight motoneurons is weak (coefficients 0.01 to 0.023, [[Hurkey 2023#^c27]]), which is the range where the Hurkey model gives splay ([[Hurkey 2023#^c51]]).

**For it**

- Coupling was not found between lLNv pairs ([[McCarthy 2011#^c17]]) or between projection neurons of different glomeruli ([[Kazama 2009#^c34]]), so it is not general. No source here measures how much a brain-wide model loses by leaving it out; several name the omission without measuring it ([[Li 2026#^c10]], [[Beiran 2025#^c28]]).

*Added 2026-11-24, from [[Yaksi 2010]]:* the excitatory local neurons of the antennal lobe are electrically coupled to projection neurons, and this is the main way they depolarise them: blocking chemical transmission leaves the response and a gap-junction mutant abolishes it ([[Yaksi 2010#^c21]], [[Yaksi 2010#^c27]], [[Yaksi 2010#^c28]]). Without the coupling, projection neurons' odour responses change, mostly downward ([[Yaksi 2010#^c60]], [[Yaksi 2010#^c63]]), and inhibition is recruited less ([[Yaksi 2010#^c65]], [[Yaksi 2010#^c67]]). **Against the model's assumption:** a connection the model would sign from its chemical contacts is in the fly an electrical one. [[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]].

## In the project

- The model has none: the graph holds chemical contacts only.
- [[limitations#^B6|limitation B6]]; the flight motor neurons' firing that outlasts its input ([[limitations#^C5|limitation C5]]) is where the sources say they matter. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c11|c11]] *model*. The model omits neuromodulation, electrical synapses, plasticity and morphology, and assumes no firing at rest.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c27|c27]] *interpretation*. A connectome gives the structure, the transmitter identities and a count-based or volume-based strength, but leaves unset the neuromodulatory environment, electrical synapses and the properties of single neurons and synapses.
- [[Beiran 2025#^c28|c28]] *interpretation*. Systems driven largely by neuropeptides or gap-junction coupling may be too far from the model for it to work.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c06|c06]] *anatomy*. Detection is of presynaptic T-bars and of postsynaptic partners; the text names no other kind of synapse.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c26|c26]] *interpretation*. Flies without R1 to R6 have severe defects in the optomotor response under most conditions, yet can respond to optomotor stimuli without direct light on R1 to R6, likely through gap junctions between R7 or R8 and R6.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c42|c42]] *interpretation*. Before connection signs are accurate, the authors list as outstanding the transmitter mispredictions, other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic co-transmission, postsynaptic receptor expression and gap junctions.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c14|c14]] *observation*. The pairs of flight motoneurons all show a gap in their phase histogram around phase zero, that is, they avoid firing together.
- [[Hurkey 2023#^c20|c20]] *observation*. Trans-synaptic labelling and a presynaptic active-zone marker give no sign of output synapses from the five motoneurons in the ventral nerve cord.
- [[Hurkey 2023#^c22|c22]] *interpretation*. Chemical lateral inhibition among the motoneurons is not required for the splay pattern.
- [[Hurkey 2023#^c24|c24]] *measurement*. Knocking down the gap-junction protein ShakB in the five motoneurons reduces electrical coupling below the detection limit of paired patch recordings.
- [[Hurkey 2023#^c25|c25]] *observation*. Electrical synapses between the flight motoneurons are weak, work in both directions and do not rectify.
- [[Hurkey 2023#^c26|c26]] *observation*. The charge passed through the electrical synapses is linear in the charge injected.
- [[Hurkey 2023#^c27|c27]] *measurement*. The coupling coefficient between flight motoneurons is 0.023 ± 0.003 for the pairs MN1-MN2 and MN3-MN4 and 0.01 ± 0.0027 for the other pairs among MN1-4, twice as strong in the first group.
- [[Hurkey 2023#^c28|c28]] *definition*. The coupling coefficient is measured as the postsynaptic peak voltage divided by the presynaptic peak voltage (Fig. 2f legend); the text defines it as the postsynaptic charge over the presynaptic charge.
- [[Hurkey 2023#^c29|c29]] *measurement*. The afterhyperpolarization of a motoneuron spike crosses the electrical synapse better (coupling coefficient 0.042 ± 0.04) than the brief spike overshoot (0.01 ± 0.004).
- [[Hurkey 2023#^c30|c30]] *observation*. In tonically firing coupled motoneurons the firing of one can be depressed during and shortly after the afterhyperpolarization of the other.
- [[Hurkey 2023#^c31|c31]] *observation*. Dye coupling between the flight motoneurons is seen only when the fragile-X protein (FMRP) is knocked down to increase dye uptake; it was not seen before.
- [[Hurkey 2023#^c32|c32]] *observation*. Removing ShakB electrical synapses from the motoneurons destroys the splay state without changing their firing rates.
- [[Hurkey 2023#^c33|c33]] *observation*. Strengthening the electrical coupling by over-expressing ShakB in the motoneurons makes them fire together.
- [[Hurkey 2023#^c34|c34]] *measurement*. In flight the MN4-MN5 synchronization index is 0.56 (median, 11 animals) in controls and 0.84 (7 animals) with ShakB over-expressed.
    - supported by [[Hurkey 2023#^c52]]
- [[Hurkey 2023#^c35|c35]] *interpretation*. The authors conclude that weak electrical synapses desynchronize firing and stronger ones synchronize it.
- [[Hurkey 2023#^c36|c36]] *interpretation*. The authors conclude that an electrical synapse can reverse the sign of an input and desynchronize an ensemble.
- [[Hurkey 2023#^c48|c48]] *model*. A gap junction in the model is a linear, non-rectifying conductance between two cells: current proportional to the voltage difference.
- [[Hurkey 2023#^c49|c49]] *model*. The model's gap-junction conductance is 43.5 pS for every pair in the homogeneous case, 86.59 pS for MN1-MN2 and MN3-MN4 in the heterogeneous case, and 3 nS for strong coupling.
- [[Hurkey 2023#^c50|c50]] *model*. In the model the coupling coefficient of a pair at hyperpolarized voltage is g_gap / (g_gap + g_L); in the simulated measurement it is the voltage change of the coupled cell over that of the uncoupled one.
- [[Hurkey 2023#^c51|c51]] *model*. In the model, weak coupling (coupling coefficient under 0.05) gives splayed firing, intermediate coupling (0.05 to 0.21) lowers the splay and gives several stable states, and coupling above 0.21 gives synchrony.
- [[Hurkey 2023#^c52|c52]] *model*. In the model, 60 s of simulation gave an MN4-MN5 synchronization index of 0.54 (median) at a coupling coefficient of 0.005 and 1.0 at 0.258.
    - supports [[Hurkey 2023#^c34]]
- [[Hurkey 2023#^c53|c53]] *model*. In the model, spike shape has no pronounced afterhyperpolarization, yet the model splays, so the afterhyperpolarization is not necessary for the splay state.
- [[Hurkey 2023#^c54|c54]] *model*. Increasing the Shab conductance in the model moves spike onset from the homoclinic type through SNIC to Hopf, and the coupled model then synchronizes instead of splaying.
- [[Hurkey 2023#^c55|c55]] *model*. In the model with the same coupling for every pair, no preferred firing order appears; with the pair-to-pair coupling measured in situ the model gives the preferred orders seen in the animals.
    - supports [[Hurkey 2023#^c15]]
- [[Hurkey 2023#^c56|c56]] *model*. In the model, gap junctions act as an effective extra leak and capacitance, so they change the firing rates of the coupled cells.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c19|c19]] *model*. Electrical coupling is not included in the model, although the authors say it is common in insect neurons.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c31|c31]] *observation*. Projection neurons of one glomerulus on the same side are electrically coupled and the coupling is always reciprocal: hyperpolarising current in one cell gives a small hyperpolarisation in the other.
- [[Kazama 2009#^c32|c32]] *observation*. Coupling between projection neurons of one glomerulus is stronger for depolarising steps than for hyperpolarising steps, and cadmium (100 µM) lowers but does not abolish the transmission of depolarising steps and does not change that of hyperpolarising steps.
- [[Kazama 2009#^c33|c33]] *interpretation*. The authors conclude that the connections between projection neurons of one glomerulus are mixed electrical and chemical synapses.
- [[Kazama 2009#^c34|c34]] *observation*. Coupling between projection neurons of different glomeruli is negligible, and injected dyes did not reveal coupling between a projection neuron and any other antennal lobe neuron.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c03|c03]] *model*. The one large cell, CT1, was split into two cell types (CT1(Lo1) and CT1(M10)) because a multi-compartment model joined by bidirectional electrical synapses often oscillated in earlier modelling attempts, and because its terminals act as independent units.
- [[Lappalainen 2024#^c41|c41]] *interpretation*. The model cannot account for electrical synapses, nonlinear chemical synapses or neuromodulation.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c09|c09]] *model*. The model leaves out gap junctions, graded transmission and neuropeptide signalling, which FlyWire v783 does not give, and has no variable for neuromodulatory state, which is folded into the fixed effective weights.
- [[Li 2026#^c10|c10]] *interpretation*. The authors name the omissions of gap junctions, graded transmission and neuromodulation as shaping whole-brain computation, and say the mechanisms found are hypotheses for in vivo testing.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c10|c10]] *interpretation*. The synaptic connectome gives no map of gap junctions or of neuropeptide signalling.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c17|c17]] *observation*. Injecting negative or positive current into one lLNv of a pair changed that cell's membrane potential and did not change the other's, in all 9 pairs (5 ipsilateral, 4 contralateral).
- [[McCarthy 2011#^c18|c18]] *observation*. Action potentials fired by one lLNv were not followed by a postsynaptic response in the other lLNv of the pair.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.
- [[Minnick 2026#^c25|c25]] *interpretation*. The dense code and the self-sustained activity come from a loop between the antennal lobe's projection neurons and its cholinergic local neurons.
- [[Minnick 2026#^c26|c26]] *model*. The model has no electrical synapses and reads every chemical synapse of the cholinergic local neurons as full-strength excitation.
- [[Minnick 2026#^c35|c35]] *model*. The giant fibre's output onto the tergotrochanteral motor neuron is 13 chemical synapses, 0.5% of that neuron's input, and the pathway does not conduct.
- [[Minnick 2026#^c36|c36]] *model*. Adding one connection by hand, standing for the electrical part, makes the motor neuron follow the giant fibre from 104 synapse equivalents (7.9% of its input, 19 Hz) and one for one from 208.
- [[Minnick 2026#^c37|c37]] *anatomy*. The connectome holds only the chemical part of the giant-fibre-to-motor-neuron connection.

### [[Pang 2024]]

Female D. melanogaster, 5 to 8 days after eclosion, raised at 25 °C; head fixed, left optic lobe exposed, room-temperature saline; in vivo two-photon imaging of the voltage indicator ASAP2f in the axon terminals of L1 (medulla layer M1) and L2 (layer M2); 20 ms full-field flashes of 482 nm light from gray; model fitted to those responses.

- [[Pang 2024#^c18|c18]] *interpretation*. A possible cause of the second phase of the L2 dark response is a cell-intrinsic depolarization-activated hyperpolarization (voltage-gated potassium channels, a calcium-activated potassium channel or a calcium-activated chloride channel), or electrical coupling between L1 and L2; none was tested.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c42|c42]] *model*. The model does not include gap junctions, non-spiking neurons, internal state or long-range neuropeptides.
- [[Shiu 2024#^c43|c43]] *model*. Gap junctions cannot be identified in the electron microscopy dataset and are ignored.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c01|c01]] *observation*. The hemibrain connectome holds no information on neuromodulators, the sign of each synapse or electrical synapses.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c03|c03]] *observation*. With chemical transmission blocked by Cd2+ (100 μM), the excitation that krasavietz LN stimulation produced in PNs was larger and only the inhibition was abolished.
- [[Yaksi 2010#^c04|c04]] *observation*. The part of the PN response to krasavietz LN stimulation that Cd2+ removes is hyperpolarising and slow; the part it leaves is depolarising and fast.
- [[Yaksi 2010#^c20|c20]] *observation*. Depolarising an eLN depolarised a recorded PN, and hyperpolarising the eLN hyperpolarised the PN.
- [[Yaksi 2010#^c21|c21]] *observation*. Cd2+ did not weaken the PN response to an eLN.
- [[Yaksi 2010#^c22|c22]] *observation*. Two nicotinic antagonists had no effect on the eLN-to-PN response and a third had weak effects in some experiments.
- [[Yaksi 2010#^c23|c23]] *observation*. α-bungarotoxin slightly inhibited eLN-to-PN coupling.
- [[Yaksi 2010#^c24|c24]] *observation*. Depolarising signals cross the eLN-to-PN connection more effectively than hyperpolarising ones.
- [[Yaksi 2010#^c25|c25]] *definition*. The coupling coefficient is the change in the postsynaptic cell's membrane potential divided by the change in the presynaptic cell's, with the presynaptic cell driven by about ± 40 mV for 500 ms.
- [[Yaksi 2010#^c26|c26]] *interpretation*. The eLN-to-PN coupling coefficients are small, but almost certainly understate the strength at the synapse, because both electrodes are at the soma.
- [[Yaksi 2010#^c27|c27]] *interpretation*. eLNs are electrically coupled to PNs, and this is the main way eLNs depolarise PNs.
- [[Yaksi 2010#^c28|c28]] *measurement*. In the shakB2 mutant the connections from eLNs to PNs were completely abolished.
- [[Yaksi 2010#^c29|c29]] *observation*. The gap-junction subunit shakB is probably expressed in antennal lobe PNs, by RT-PCR on 10 to 15 pooled PN somata.
- [[Yaksi 2010#^c31|c31]] *observation*. PN-to-eLN synapses transmit both depolarising and hyperpolarising signals.
- [[Yaksi 2010#^c32|c32]] *observation*. Cd2+ did not change PN-to-eLN transmission of hyperpolarising steps but significantly reduced transmission of depolarising steps.
- [[Yaksi 2010#^c33|c33]] *observation*. The shakB2 mutation abolishes PN-to-eLN transmission of hyperpolarising steps but not of depolarising steps.
- [[Yaksi 2010#^c34|c34]] *interpretation*. PNs excite eLNs through acetylcholine, in addition to coupling to them electrically.
- [[Yaksi 2010#^c37|c37]] *interpretation*. eLN-to-iLN synapses are largely cholinergic, whereas eLN-to-PN synapses are mainly or purely electrical.
- [[Yaksi 2010#^c38|c38]] *observation*. Hyperpolarising an eLN generally hyperpolarised the iLN, which the authors take to show an electrical component of the eLN-to-iLN synapse.
- [[Yaksi 2010#^c39|c39]] *measurement*. In shakB2 flies the connections from eLNs onto iLNs were completely gone.
- [[Yaksi 2010#^c40|c40]] *interpretation*. The electrical component of the eLN-to-iLN synapse is required for the chemical component to develop properly.
- [[Yaksi 2010#^c41|c41]] *observation*. In some pairs, iLNs show weak electrical transmission of both depolarising and hyperpolarising pulses to the eLN.
- [[Yaksi 2010#^c43|c43]] *observation*. Neither Cd2+ nor the shakB2 mutation had a significant effect on iLN-to-eLN synapses in the group data.
- [[Yaksi 2010#^c46|c46]] *observation*. iLN-PN connections are normal in the shakB2 mutant.
- [[Yaksi 2010#^c49|c49]] *interpretation*. eLN output synapses depend on the target: onto PNs largely or purely electrical, onto iLNs largely chemical with a smaller electrical component.
- [[Yaksi 2010#^c50|c50]] *observation*. Sister PNs in glomerulus DA1 are always reciprocally connected in control flies, with both depolarising and hyperpolarising steps transmitted.
- [[Yaksi 2010#^c51|c51]] *observation*. In the shakB2 mutant the connections between sister DA1 PNs were completely abolished.
- [[Yaksi 2010#^c52|c52]] *measurement*. Odour-evoked lateral excitation was seen in wild-type PNs of VC1, VC2 and DM1 with their own ORNs removed, and in none of the shakB2 PNs.
- [[Yaksi 2010#^c54|c54]] *observation*. Wild-type DM1 PNs consistently showed smaller lateral excitation than VC1 and VC2 PNs.
- [[Yaksi 2010#^c55|c55]] *interpretation*. The difference in lateral excitation between glomeruli probably reflects stronger electrical coupling to the eLN network in some glomeruli and weaker in others.
- [[Yaksi 2010#^c57|c57]] *observation*. Expressing a shakB.neural transgene rescues odour-evoked lateral excitation in shakB2 flies.
- [[Yaksi 2010#^c58|c58]] *observation*. Apart from three types of synapses with an electrical component, the antennal lobe is essentially normal in the shakB2 mutant: eLN-to-PN, eLN-to-iLN and PN-PN reciprocal synapses are abolished.
- [[Yaksi 2010#^c59|c59]] *observation*. ORN odour responses are normal in the shakB2 mutant.
- [[Yaksi 2010#^c60|c60]] *measurement*. VC1 PN spiking responses to all test odours were weaker in shakB2 flies than in controls, significantly so for many.
- [[Yaksi 2010#^c61|c61]] *measurement*. With the antennae removed, so that fenchone drives only VC1's own ORNs, VC1 PN responses did not differ between control and shakB2.
- [[Yaksi 2010#^c62|c62]] *measurement*. The response of DA1 PNs to cis-vaccenyl acetate was significantly smaller in shakB2 flies.
- [[Yaksi 2010#^c63|c63]] *measurement*. Some VC2 PN spiking responses to odours were significantly diminished in shakB2.
- [[Yaksi 2010#^c64|c64]] *measurement*. Other VC2 PN odour responses were significantly larger in shakB2 flies.
- [[Yaksi 2010#^c65|c65]] *measurement*. The increase in VC2 PN odour responses by GABA antagonists was significantly smaller in shakB2 than in control flies.
    - supports [[Yaksi 2010#^c67]]
- [[Yaksi 2010#^c68|c68]] *observation*. The shakB2 mutation had no significant effect on DM1 PN odour responses.
- [[Yaksi 2010#^c69|c69]] *observation*. Differences between control and shakB2 PNs were often seen in the earliest epoch of the PN response.
- [[Yaksi 2010#^c71|c71]] *measurement*. The shakB2 mutation significantly raised PN input resistance in PNs that normally receive relatively strong lateral excitation (VC1 and VC2) and not in DA1 and DM1.
- [[Yaksi 2010#^c72|c72]] *observation*. The shakB2 mutation did not increase the spiking responses of VC1 PNs to their direct ORN input, although PN input resistance rose.
- [[Yaksi 2010#^c56|c56]] *interpretation*. Figure S1's summary: eLN-to-PN synapses are largely electrical, PN-to-eLN and eLN-to-iLN synapses are largely nicotinic cholinergic with an added electrical component.
