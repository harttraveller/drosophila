---
kind: subject
type: quantity
aliases: [resting firing rate, baseline firing rate, basal rate]
---
How often an identified neuron, or a class of neurons, fires when nothing is done to the fly: no stimulus, or the steady input of a fly at rest. Sources differ on what the fly is doing meanwhile (held, walking, flying, asleep), which the claims say.

## What the sources say

*2026-11-20, from 20 sources.*

- **They agree** that many identified fly neurons fire with nothing done to the fly. Antennal lobe projection neurons ([[Kazama 2009#^c01]], [[Gouwens 2009#^c10]]), olfactory receptor neurons ([[Kazama 2009#^c02]]), octopaminergic descending neurons ([[Babski 2024#^c07]]), one motor neuron ([[Azevedo 2020#^c05]]), clock neurons ([[McCarthy 2011#^c11]]), a descending cell type ([[Dallmann 2026#^c01]]) and a taste-circuit interneuron ([[Pool 2014#^c02]]) all do. All of these are whole-cell or cell-attached recordings of single cells.
- **They agree that the rates are low to moderate in most cells**, with a wide spread between cell types (table). Neurons that are silent at rest exist as well: see below.
- **Measured in the fly (spikes of one named cell type each):**

| Cell type | Rate | Preparation | Claim |
|---|---|---|---|
| Antennal lobe projection neurons (glomeruli DM6, DM4, DL5, VM7) | typically 1 to 5 spikes/s, no number of cells | in vivo, no odour | [[Kazama 2009#^c01]] |
| DM4 olfactory receptor neurons | mean 3.44 Hz (s.e.m. 0.16, 11 neurons) | in vivo, extracellular | [[Kazama 2009#^c02]] |
| DM6 olfactory receptor neurons | 2.2 spikes/s each (our arithmetic: 58 Hz of EPSCs in a projection neuron over 26.5 receptor neurons); an inference, not a recording | re-analysis of earlier voltage clamp, contralateral antenna removed | [[Tobin 2017#^c38]] |
| Octopaminergic descending neurons, VUMd (VMlb cluster) | 4.12 ± 3.12 Hz (n = 11); spread not named | in vivo, head-fixed, whole recordings that include locomotor bouts | [[Babski 2024#^c08]] |
| Octopaminergic descending neurons, VL1 and VL2 | about 10 and 8 spikes/s, read from the autocorrelation of one example each | in vivo, head-fixed | [[Babski 2024#^c18]] |
| Roadrunner neurons (descending) | about 6 Hz stationary, about 12 Hz walking on a ball (13 cells) | in vivo, head-fixed female | [[Dallmann 2026#^c01]] |
| DSOG1 interneurons (GABAergic) | about 17 Hz, standard deviation 6 Hz across recordings | in vivo, cell-attached, no stimulus | [[Pool 2014#^c02]] |
| Slow tibia flexor motor neuron | about 30 Hz at rest | in vivo, fixed fly, not moving | [[Azevedo 2020#^c05]] |
| Other flexor motor neurons, one cell each | 0 Hz (at -55 mV); 12 Hz (about -53 mV); 28 Hz (about -51 mV) | same | [[Azevedo 2020#^c29]] |
| Large ventrolateral clock neurons (lLNv) | 1.925 ± 0.248 Hz and 1.7 ± 0.474 Hz in two groups of cells | brain explant at 22 °C, not a whole fly | [[McCarthy 2011#^c08]], [[McCarthy 2011#^c09]] |

- **Some neurons are silent at rest.** The fast and the intermediate tibia flexor motor neurons were silent at rest ([[Azevedo 2020#^c04]]), and one flexor cell with the same lack of spikes had a resting potential of -55 mV ([[Azevedo 2020#^c29]]). Their membrane potential still followed the leg's movement, so a neuron that does not spike can still receive synaptic input ([[Azevedo 2020#^c15]]). In a calcium study, nearly all imaged descending neurons sat at their lowest level when the fly rested, with a few exceptions ([[Braun 2024#^c02]]); that is fluorescence, a statement in the Methods, not a firing rate.
- **The rate depends on what the fly is doing.** The slow motor neuron was silent only when the tibia was extending or fully extended ([[Azevedo 2020#^c17]]). Roadrunner neurons fire about twice as fast when walking ([[Dallmann 2026#^c01]]), fire more in the fastest fifth of walking ([[Dallmann 2026#^c03]]), and fall strongly and stay low in flight ([[Dallmann 2026#^c04]]). Flight motoneurons fire about 3 to 12 Hz in tethered flight ([[Hurkey 2023#^c02]]); the Methods give 3 to 15 Hz ([[Hurkey 2023#^c03]]). That is activity during flight, not a resting rate. "At rest" therefore means different things in the table: stationary head-fixed, not moving in a dissection, an explant, or an average over whole recordings.
- **They differ on whether a cell's firing is its own or comes from input.** Projection neuron firing is driven by spontaneous input from receptor neurons ([[Gouwens 2009#^c11]], an interpretation); holding the soma below -70 mV typically did not stop it ([[Gouwens 2009#^c12]]), and removing the antenna's input lowered the firing of slow-cool thermosensory projection neurons ([[Liu 2015#^c13]]). The slow motor neuron's rate fell with a nicotinic blocker ([[Azevedo 2020#^c11]]), which the authors read as excitatory synaptic drive ([[Azevedo 2020#^c12]]). Lateral clock neurons stopped firing with curare ([[McCarthy 2011#^c22]]) and with alpha-bungarotoxin ([[McCarthy 2011#^c23]]), and fired faster with picrotoxin, a GABA-A blocker ([[McCarthy 2011#^c28]]), so both excitation and inhibition set their rate in the explant. Sleep deprivation doubled the spontaneous firing of EPG neurons ex vivo ([[Ho 2022#^c01]]); the authors attribute this to more excitatory input rather than a change in the cell ([[Ho 2022#^c08]]).
- **Inhibitory tone is reported in some cells.** Most of the inhibitory local neurons recorded near the antennal protocerebrum (14 of 17) were tonically active at room temperature ([[Liu 2015#^c14]]). DSOG1 firing did not change with taste, hunger, thirst or gut distension ([[Pool 2014#^c04]], [[Pool 2014#^c05]]), which the authors read as a constant inhibitory tone ([[Pool 2014#^c09]]).
- **Regularity.** Most VUMd cells fire more regularly than a Poisson process ([[Babski 2024#^c11]]), with a coefficient of variation of the intervals of 0.43 ± 0.23 ([[Babski 2024#^c09]]); VL neurons are clock-like ([[Babski 2024#^c17]]). Receptor neurons fire irregularly with many short intervals ([[Kazama 2009#^c07]]). Flight motoneurons in flight have a coefficient of variation of 0.22 ± 0.07 ([[Hurkey 2023#^c05]]).
- **What models assume or give (not fly measurements).** The leaky integrate-and-fire models give a resting rate of 0 Hz for every neuron ([[Shiu 2024#^c24]]); the authors of that model say its absolute rates are unlikely to be accurate ([[Shiu 2024#^c40]]). [[Minnick 2026#^c20]] and [[An 2026#^c11]] state the same assumption for their runs. With added membrane noise of 3.5 mV, the same kind of model gave a mean of 4.3 Hz with 25.5% of neurons active and a median of 0; 2.5 mV gave almost no spikes ([[An 2026#^c15]], [[An 2026#^c14]]). A multi-compartment Hodgkin-Huxley model of 18,728 neurons driven by noise gave 3.2 ± 8.6 Hz ([[Higuchi 2022#^c10]]); its authors judge this in line with 4 ± 0.7 Hz in projection neurons and 4.0 to 16.8 Hz in local interneurons ([[Higuchi 2022#^c11]]). One circuit model gives its upstream neurons a Poisson background of 5 Hz ([[Kakaria 2017#^c16]]), and an analysis assumes private white-noise input to each neuron, which its authors say may correspond to a resting state ([[Pospisil 2024#^c31]]). A rate network fitted to calcium imaging has its unit set by a convention of a 1 Hz mean, not measured ([[Li 2026#^c12]]).
- **Not settled by these.** There is no recording of a rate for most neurons, and none that samples the whole brain; the only whole-brain activity here is calcium fluorescence, which does not give rates ([[Aimon 2019#^c13]] says projection-neuron components were active without odour, no rate). Where a rate was measured, it is one cell type, in a fixed or explant preparation, with temperature often not stated. Whether the fraction of neurons silent at rest is large or small in the fly is not given. The rate of a given neuron in the model's connectome is not given by any of these. Recording itself can change the rate: projection neuron firing generally rose just after the patch was ruptured ([[Gouwens 2009#^c15]]).

**Against the model's assumption** (that there is no ongoing activity): single-cell recordings show spontaneous firing in antennal lobe projection neurons and receptor neurons ([[Kazama 2009#^c01]], [[Kazama 2009#^c02]]), descending neurons ([[Babski 2024#^c07]], [[Dallmann 2026#^c01]]), a motor neuron ([[Azevedo 2020#^c05]]), an interneuron ([[Pool 2014#^c02]]) and, in an explant, clock neurons ([[McCarthy 2011#^c11]]). Spontaneous input arrives at a projection neuron at 74.9 Hz with one antenna removed ([[Kazama 2009#^c04]]). Because the model's baseline is zero, an inhibitory connection onto an inactive neuron does nothing ([[Shiu 2024#^c25]], [[Shiu 2024#^c26]]); the sources above include cells under tonic inhibition ([[Liu 2015#^c14]], [[Pool 2014#^c09]]), where that would not hold.

**For it** (some cells are silent at rest): the fast and the intermediate tibia flexor motor neurons ([[Azevedo 2020#^c04]]), and the lowest calcium level of nearly all imaged descending neurons in a resting fly ([[Braun 2024#^c02]], fluorescence only). These cover a few cell types, not the brain.


## In the project

- The model has none: with no input every neuron is silent, the sensory neurons included.
- Measured with the olfactory receptor neurons given their spontaneous rate: [[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings#35. Given only the nose's own spontaneous firing, the settled preset rests at a low, steady rate and the published model runs away|finding 35]]. The experiments are `crates/drosophila-core/experiments/the-noses-own-firing-settled.json` and `the-noses-own-firing-shiu.json`.
- [[limitations#^B8|limitation B8]], [[limitations#^C4|limitation C4]]; [[Q016 resting state|Q016]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c13|c13]] *observation*. Components likely from antennal lobe projection neurons were spontaneously active with no odour, and some became more active with odour.

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c11|c11]] *model*. The model omits neuromodulation, electrical synapses, plasticity and morphology, and assumes no firing at rest.
- [[An 2026#^c12|c12]] *model*. In the model every neuron is silent at rest, so weak synapses onto silent neurons do nothing.
- [[An 2026#^c14|c14]] *model*. Adding white noise to the membrane makes the model spontaneously active: noise of 2.5 mV gives almost no spikes (0.7% of neurons active).
- [[An 2026#^c15|c15]] *model*. With noise of 3.5 mV the full model, over 300 ms with no stimulus, has a mean rate of 4.3 Hz and 25.5% of neurons active; the median rate is 0, the 90th percentile 6.7 Hz and the 99th percentile 77 Hz.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c02|c02]] *definition*. The intrinsic properties of the three motor neurons (resting potential, spontaneous firing rate, input resistance) were calculated from periods when the fly was not moving.
- [[Azevedo 2020#^c04|c04]] *observation*. The fast and the intermediate tibia flexor motor neurons were silent at rest.
- [[Azevedo 2020#^c05|c05]] *measurement*. The slow tibia flexor motor neuron fired about 30 Hz at rest.
- [[Azevedo 2020#^c10|c10]] *observation*. Injected current in the slow motor neuron effectively modulated its spike rate.
- [[Azevedo 2020#^c11|c11]] *measurement*. Bath-applied 1 μM MLA, an antagonist of nicotinic acetylcholine receptors, lowered the spontaneous firing rate of slow motor neurons and reduced the resting force on the probe by about 1.5 μN, about 15% of the fly's weight.
- [[Azevedo 2020#^c12|c12]] *interpretation*. The authors conclude that the spontaneous firing of slow motor neurons is set by excitatory synaptic input.
- [[Azevedo 2020#^c13|c13]] *observation*. Hyperpolarising slow motor neurons made the fly let go of the force probe, that is, lowered the applied force; zero spikes in the fast and the intermediate neurons did not move the probe.
- [[Azevedo 2020#^c14|c14]] *observation*. No fly kept a resting force on the probe for longer than 5 s that would need sustained firing of the fast or the intermediate neurons.
- [[Azevedo 2020#^c15|c15]] *observation*. The membrane potential of each tibia flexor motor neuron followed the probe's movement, including in periods with no spikes, so neurons that are not spiking still receive synaptic input.
- [[Azevedo 2020#^c17|c17]] *observation*. The slow motor neuron was silent only when the tibia was extending or fully extended; otherwise it was firing.
- [[Azevedo 2020#^c18|c18]] *measurement*. A small share of intermediate-neuron spikes were not preceded by a spike in the slow neuron: 110 of 3082 spikes.
- [[Azevedo 2020#^c19|c19]] *interpretation*. Where the order of recruitment was broken, it happened when the leg was unloaded and waving quickly, and the slow motor neuron's spike rate appeared to be held down by inhibition.
- [[Azevedo 2020#^c24|c24]] *observation*. In the fast and the intermediate neurons the sensory-evoked PSPs typically did not make them spike, while the firing rate of slow motor neurons was significantly modulated; feedback-evoked spikes were never seen in fast motor neurons.
- [[Azevedo 2020#^c25|c25]] *measurement*. The slow motor neuron's firing rate changed significantly for a 1° change in tibia angle.
- [[Azevedo 2020#^c29|c29]] *measurement*. Other flexor motor neurons, one example each, rested at −55 mV and did not spike at rest; at about −53 mV with a spontaneous rate of 12 Hz; at about −51 mV with 28 Hz and an input resistance of 486 MΩ.
- [[Azevedo 2020#^c30|c30]] *observation*. The other tibia flexor neurons recorded had no more extreme properties than the fast and the slow neurons shown, and showed the same relation of morphology, intrinsic properties and force.
- [[Azevedo 2020#^c31|c31]] *observation*. Each of the three motor neurons was stereotyped across flies in its anatomy, physiology and function.
- [[Azevedo 2020#^c32|c32]] *interpretation*. The authors conclude that a systematic relationship holds between a motor neuron's anatomy, input resistance, resting potential and spontaneous firing rate.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c01|c01]] *observation*. Two cell types of octopaminergic descending neurons, VPM1 and VPM2, fire tonically as single spikes with no bursts.
- [[Babski 2024#^c07|c07]] *observation*. All octopaminergic VUMd descending neurons recorded spiked spontaneously, as single spikes with no bursts.
- [[Babski 2024#^c08|c08]] *measurement*. Octopaminergic descending neurons of the VMlb cluster (VUMd) fire at 4.12 ± 3.12 Hz (n = 11 cells).
- [[Babski 2024#^c09|c09]] *measurement*. The coefficient of variation of the interspike intervals of VUMd neurons is 0.43 ± 0.23 (n = 11 cells).
- [[Babski 2024#^c10|c10]] *observation*. The spontaneous rate and the regularity of spiking differ from one VUMd cell to another.
- [[Babski 2024#^c11|c11]] *observation*. Most VUMd cells have an interspike-interval coefficient of variation below 1, so are more regular than a random (Poisson) process, whose value is 1.
- [[Babski 2024#^c12|c12]] *observation*. VUMd neurons are less regular than VL neurons: their voltage autocorrelation lacks the multiple peaks that VL neurons show.
- [[Babski 2024#^c17|c17]] *observation*. The two octopaminergic descending neurons of the VL cluster, VL1 and VL2, fire rhythmically with clock-like regularity, shown by a low interspike-interval coefficient of variation.
- [[Babski 2024#^c18|c18]] *measurement*. In the example recordings the autocorrelation of VL voltage implies a spike every 100 ms for VL1 and every 125 ms for VL2 (about 10 and 8 spikes per second).
- [[Babski 2024#^c19|c19]] *observation*. No VUMd or VPM neuron shows the oscillatory autocorrelation seen in VL neurons.
- [[Babski 2024#^c24|c24]] *observation*. VL neurons recorded in starved flies did not fire less than in fed flies.

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c39|c39]] *observation*. The cell type LHPV6q1 shows no wiring difference between male and female connectomes, although it is documented to differ between the sexes in electrophysiological properties including spontaneous firing rate.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c02|c02]] *observation*. When the fly is resting, nearly all the imaged neurons sit at their lowest calcium level, except a few.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c22|c22]] *observation*. All 93 recorded local neurons, from Lines 5 to 9, fired spontaneous action potentials, and their spiking was always modulated by odours.
- [[Chou 2010#^c23|c23]] *observation*. Odour responses of local neurons are diverse and vary more across cells than across odours within one cell; some cells of one Gal4 line respond alike (Line7 and Line8 are fairly stereotyped), others differ greatly (Line5 and Line9).
- [[Chou 2010#^c24|c24]] *observation*. Line7 local neurons are typically of high spontaneous firing rate, weak odour-evoked excitation and strong odour-evoked inhibition.
- [[Chou 2010#^c25|c25]] *observation*. Two Line9 local neurons responded in opposite ways: one that innervated 52 of 54 glomeruli was mainly inhibited by all odours, and one that innervated a smaller subset was excited by all odours.
- [[Chou 2010#^c26|c26]] *measurement*. Spontaneous firing rate, mean odour response, maximum odour response and the share of spikes in the first 100 ms of the response each depend significantly on the Gal4 line of the recorded local neuron (one-way ANOVA, p < 0.0001).
- [[Chou 2010#^c27|c27]] *measurement*. The number of glomeruli a local neuron innervates is weakly anticorrelated with the average strength of its odour responses (Pearson r = -0.2, p < 0.05): cells that innervate many glomeruli have lower odour-evoked rates.
- [[Chou 2010#^c28|c28]] *measurement*. Pan-glomerular local neurons (28 percent of the cells recorded; 26 against 67 others) have significantly higher spontaneous firing rates than other local neurons (p < 0.01) and significantly weaker mean and maximum odour responses (p < 0.05, t-tests).
- [[Chou 2010#^c29|c29]] *observation*. In an odour, spontaneous spiking in many pan-glomerular local neurons shut down completely, sometimes after a brief burst at odour onset, while others modestly increased their firing.
- [[Chou 2010#^c30|c30]] *observation*. Local neurons that avoid the pheromone glomerulus VA1d and often DL3 and enter all others (about 15 percent of the cells of Lines 1 to 7 in the collection; 9 of 93 cells recorded) have a transient burst of excitation at odour onset and fire a higher share of their spikes in the first 100 ms of the response than other local neurons (p < 0.01, t-test).
- [[Chou 2010#^c31|c31]] *observation*. Some Line6 local neurons showed a transient burst at the onset of almost every odour, followed by inhibition; others showed sustained excitation, off-excitation and more odour-specific tuning.
- [[Chou 2010#^c32|c32]] *measurement*. Mean and maximum odour-evoked rates, and spontaneous rates, are less variable within Line6 (16 cells) than across all recorded local neurons (92 cells).

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c53|c53]] *observation*. Lawf2 depolarises and spikes to full-field ON flashes and responds selectively to low-frequency changes in luminance; its tuning is altered by flight and octopamine.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c01|c01]] *measurement*. Roadrunner neurons (RRN) fired at about 6 Hz in stationary head-fixed female flies and at about 12 Hz while the flies walked on a ball.
- [[Dallmann 2026#^c03|c03]] *measurement*. RRN fired more during the fastest fifth of a fly's walking than during the slowest fifth.
- [[Dallmann 2026#^c04|c04]] *measurement*. At the start of tethered flight the spike rate and the membrane potential of RRN fell strongly and stayed low throughout flight.
- [[Dallmann 2026#^c06|c06]] *measurement*. When flies pushed against a held ball (walking attempts), the spike rate and membrane potential of RRN rose, to a spike rate of 16.4 ± 1.3 Hz against 11.8 ± 0.7 Hz in actual walking.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c10|c10]] *observation*. Antennal lobe projection neurons typically fire spontaneously in vivo when their olfactory receptor neuron input is intact.
- [[Gouwens 2009#^c11|c11]] *interpretation*. The spontaneous excitatory input from olfactory receptor neurons onto the dendritic tuft drives the spontaneous spikes of projection neurons.
- [[Gouwens 2009#^c12|c12]] *observation*. Holding the soma below −70 mV typically does not completely stop spontaneous firing of a projection neuron.
- [[Gouwens 2009#^c15|c15]] *observation*. Firing rates of projection neurons generally rose immediately after the membrane patch was ruptured to go from cell-attached to whole-cell recording.
- [[Gouwens 2009#^c16|c16]] *measurement*. In current-clamp whole-cell mode, projection neurons with no injected current had a resting potential of −47.8 ± 1.6 mV (mean ± s.e.m.), and had to be held at −57.8 ± 1.5 mV to fire at the rate they had cell-attached (n = 12 cells).
- [[Gouwens 2009#^c37|c37]] *definition*. The cell-attached membrane potential was estimated as the whole-cell potential at which the cell's firing rate equalled its cell-attached rate.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c10|c10]] *model*. In the Resting State simulation the average spike firing rate was 3.2 Hz with a spread of 8.6 Hz.
    - supported by [[Higuchi 2022#^c11]]
- [[Higuchi 2022#^c11|c11]] *interpretation*. The model's resting rate is judged to reproduce the overall behaviour of resting neurons in the fly brain, by comparison with a reported mean rate of 4 ± 0.7 Hz for antennal lobe projection neurons and 4.0 to 16.8 Hz for antennal lobe local interneurons.
    - supports [[Higuchi 2022#^c10]]

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c01|c01]] *measurement*. EPG neurons fire spontaneously at about twice the rate after 12 h of sleep deprivation as after undisturbed sleep.
- [[Ho 2022#^c02|c02]] *observation*. After sleep deprivation EPG neurons show a shorter interval between spikes and a higher instantaneous firing rate.
- [[Ho 2022#^c04|c04]] *observation*. The spiking evoked by injected current in EPG neurons did not rise overall after sleep deprivation, but was higher at 100 pA.
    - qualified by [[Ho 2022#^c08]]
- [[Ho 2022#^c08|c08]] *interpretation*. The authors conclude that the rise in EPG firing after sleep deprivation is largely caused by more excitatory synaptic input and not by a change in the cell's own excitability.
    - qualifies [[Ho 2022#^c04]]
- [[Ho 2022#^c18|c18]] *measurement*. After sleep deprivation less current was needed in R5 neurons to produce a similar amount of firing: in the example, 70 pA after sleep deprivation and 140 pA in controls.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c01|c01]] *measurement*. Each of the five flight motoneurons fires once in about every 20th to 40th wingbeat in tethered flight.
- [[Hurkey 2023#^c02|c02]] *measurement*. The average firing rate of the flight motoneurons in tethered flight is about 3 to 12 Hz.
    - qualified by [[Hurkey 2023#^c03]]
- [[Hurkey 2023#^c03|c03]] *measurement*. The Methods give the firing range of the motoneurons during normal flight as 3 to 15 Hz, and the range of their current-to-rate curves as 0 to 40 Hz.
    - qualifies [[Hurkey 2023#^c02]]
- [[Hurkey 2023#^c04|c04]] *observation*. Within one animal and one power demand, all five motoneurons fire at the same rate.
- [[Hurkey 2023#^c05|c05]] *measurement*. The interspike intervals of each flight motoneuron in flight vary little: a coefficient of variation of 0.22 ± 0.07 (mean ± s.d.).
- [[Hurkey 2023#^c06|c06]] *observation*. In one animal, the firing rate of the motoneurons rises and falls in proportion to the wingbeat frequency as the fly's power demand changes.
- [[Hurkey 2023#^c08|c08]] *observation*. At the start of a flight bout the motoneurons fire faster and most irregularly; at the end of a bout their rate falls.
- [[Hurkey 2023#^c10|c10]] *measurement*. The firing rate of flight motoneurons rises nearly linearly with injected current over 3 to 30 Hz, a range that includes the rates seen in flight.
- [[Hurkey 2023#^c46|c46]] *model*. The model neuron is driven by a constant input current, set near spike onset: 330 pA (Hopf type), 175 pA (SNIC) or 108.75 pA (homoclinic, near saddle-node loop), with the potassium conductance 0.34496, 0.2156 or 0.13768216 µS.
- [[Hurkey 2023#^c57|c57]] *model*. The model has no mechanism that keeps the firing rate steady, and at intermediate coupling it gives firing rates the authors call biologically implausible.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c16|c16]] *model*. All neurons upstream of the E-PGs are given background firing as a Poisson process at a mean rate of 5 Hz.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c01|c01]] *measurement*. Projection neurons fire spontaneously, typically 1 to 5 spikes a second, when there is no odour.
- [[Kazama 2009#^c02|c02]] *measurement*. Spontaneous spikes of DM4 olfactory receptor neurons come at a mean of 3.44 Hz (s.e.m. 0.16, 11 neurons).
- [[Kazama 2009#^c04|c04]] *measurement*. Spontaneous excitatory synaptic currents in DM4 projection neurons arrive at 74.9 Hz (s.e.m. 8.6, 8 neurons) with one antenna removed.
- [[Kazama 2009#^c07|c07]] *observation*. Olfactory receptor neurons fire spontaneously in an irregular way, with many short intervals between spikes.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c12|c12]] *model*. The deconvolved target is rescaled so that its mean over all neuropils and times is 1 Hz; the unit of the model's rates is therefore set by convention, not measured.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c02|c02]] *measurement*. The native resting potential of the thermosensory projection neurons and local neurons was estimated at about -40 mV, from the spontaneous spike rate in cell-attached mode matched by the spike rate in whole-cell mode.
- [[Liu 2015#^c03|c03]] *model*. For warm projection neurons, whose spontaneous spikes were typically not visible in cell-attached recordings, the resting potential was assumed to be about -40 mV and not measured.
- [[Liu 2015#^c06|c06]] *observation*. The baseline firing rate of every projection neuron type adapted almost completely, within a few minutes, to a change of the bath temperature within 23 to 25 °C.
- [[Liu 2015#^c11|c11]] *observation*. Warming still suppressed the tonic activity of the cool projection neurons when synaptic inhibition was blocked.
    - supported by [[Liu 2015#^c12]]
- [[Liu 2015#^c13|c13]] *observation*. Clipping the arista reduced the tonic firing of slow-cool projection neurons at room temperature, so part of their resting firing depends on input from the antenna.
- [[Liu 2015#^c14|c14]] *measurement*. Most of the inhibitory local neurons recorded in the proximal antennal protocerebrum (14 of 17) were tonically active at room temperature, inhibited by warming and excited by cooling.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c39|c39]] *model*. The model's simulated PN spike rates ranged 0 to 200 Hz, which the authors say approximates the known dynamic range of these neurons.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c03|c03]] *measurement*. The membrane activity of lLNv in the explant rises and falls with a period of about 5 to 10 seconds.
- [[McCarthy 2011#^c04|c04]] *measurement*. One representative lLNv oscillated in resting potential between -55 and -40 mV, with a burst of six to eight action potentials in the depolarised phase.
- [[McCarthy 2011#^c08|c08]] *measurement*. In the cells later given muscarine, the baseline firing rate was 1.925 ± 0.248 Hz (n = 4 by the legend).
- [[McCarthy 2011#^c09|c09]] *measurement*. In the cells later given picrotoxin, the baseline firing rate was 1.7 ± 0.474 Hz and the baseline burst rate 0.346 ± 0.114 Hz.
- [[McCarthy 2011#^c11|c11]] *observation*. In normal saline lLNv fire spontaneously, tonically or in bursts, and often oscillate in resting potential.
- [[McCarthy 2011#^c22|c22]] *observation*. Curare (200 μM) stopped lLNv action potentials almost at once without changing membrane potential, fully reversible in 4 of 6 cells.
- [[McCarthy 2011#^c23|c23]] *observation*. Alpha-bungarotoxin (0.5 μM) stopped action potentials in ten of fourteen lLNv and partly blocked them in the other four, without changing membrane potential, and was not reversible in six of fourteen.
- [[McCarthy 2011#^c28|c28]] *measurement*. Picrotoxin (100 μM), a GABA-A receptor blocker, raised the lLNv firing rate to 5.94 ± 1.09 Hz and the burst rate to 0.9 ± 0.057 Hz, reversibly.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.

### [[Pool 2014]]

Adult female D. melanogaster, 3 to 5 days old for recording, live fly with the brain exposed at the suboesophageal zone; loose-patch (cell-attached) extracellular recording of DSOG1 neurons identified by GFP, temperature of the recording not stated. Behaviour by silencing (Kir2.1, TNT, shibire-ts) and activating (dTRPA1) the neurons.

- [[Pool 2014#^c02|c02]] *measurement*. Cell-attached recordings in live flies found DSOG1 neurons firing at about 17 Hz at baseline, with a standard deviation of 6 Hz.
- [[Pool 2014#^c04|c04]] *observation*. Baseline DSOG1 activity was not significantly different in flies that were water-deprived, food-deprived or fed.
- [[Pool 2014#^c05|c05]] *observation*. DSOG1 steady-state activity did not differ significantly between flies whose abdomens were distended with water and flies with non-distended abdomens (recorded in flies with TNT in the 98-Gal4 neurons).
- [[Pool 2014#^c06|c06]] *interpretation*. Tetanus toxin blocks synaptic vesicle release without altering action potential firing.
- [[Pool 2014#^c09|c09]] *interpretation*. A firing rate near 17 Hz that did not change with taste, hunger, thirst or gut distension is read by the authors as a constant inhibitory tone on the feeding circuit.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c31|c31]] *interpretation*. The analysis that gives the high dimension of the dynamics assumes private white-noise input to each neuron, which the authors say may correspond to a resting state with each neuron firing stochastically at a similar rate.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c22|c22]] *measurement*. In whole-cell current clamp recordings of iLNs, muscarine raised the baseline firing and the firing in response to injected current; the maximum firing rate was not changed.
- [[Rozenfeld 2019#^c23|c23]] *observation*. Application of saline in place of muscarine did not change iLN firing rates.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c26|c26]] *model*. The targeted aim was for every population to fire at 0.05 spikes/s or more while avoiding a state of 30 spikes/s or more.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c24|c24]] *model*. The baseline firing of each neuron in the model is 0 Hz.
- [[Shiu 2024#^c25|c25]] *model*. Because basal firing is zero, an inhibitory connection onto an inactive neuron has no effect.
- [[Shiu 2024#^c26|c26]] *model*. Because the basal firing rate is 0, activating an inhibitory neuron with no other input cannot change the firing of its targets.
- [[Shiu 2024#^c39|c39]] *definition*. A neuron counts as activated if it fires at more than 0 Hz.
- [[Shiu 2024#^c40|c40]] *interpretation*. Absolute firing rates of the model are unlikely to be accurate; the authors read differences between conditions across a range of input rates instead.

### [[Tainton-Heap 2020]]

Female D. melanogaster, 3 to 5 days old, reared at 25 °C; pan-neuronal nuclear GCaMP6f (nlsGCaMP6f), two-photon imaging of 18 slices of the central brain at 3.3 Hz in tethered flies on an air-supported ball, brain bathed in extracellular fluid at room temperature; spontaneous sleep after 24 h of sleep deprivation (n=7 flies), and optogenetic activation of R23E10 (dorsal fan-shaped body) neurons; a neuron is "active" by a calcium-signal criterion, not by spikes.

- [[Tainton-Heap 2020#^c20|c20]] *model*. A kernel of the nuclear GCaMP6f response was built from 70 activity events in 10 flies and convolved with trains of action potentials at 1, 0.5, 0.2 and 0.1 Hz, giving the calcium signal a neuron firing at those rates might produce, for comparison with the recorded traces.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c38|c38]] *measurement*. The mean spontaneous rate of DM6 ORNs is 2.2 spikes a second for each ORN, from a rate of 58 Hz of large spontaneous EPSCs in DM6 PNs with the contralateral antenna removed, divided by 26.5 ORNs.
- [[Tobin 2017#^c39|c39]] *model*. The model's ORNs were independent Poisson spike generators at 2.2 spikes a second each (12 spikes in 200 ms in a whole antenna's ORNs), with a spike rejected if it came less than 4 ms after the last one of that ORN.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c81|c81]] *observation*. Blue light on ChR2-expressing krasavietz LNs depolarised them and evoked a train of spikes.
- [[Yaksi 2010#^c11|c11]] *measurement*. eLNs show small spike-like events of about 10 mV in addition to full spikes of about 40 mV.
- [[Yaksi 2010#^c16|c16]] *observation*. The odours evoked similar spike rates as well as similar depolarisation in eLNs, so eLNs spike in response to odour.
