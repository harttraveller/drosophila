---
kind: subject
type: quantity
aliases: [firing threshold]
---
The membrane voltage at which a neuron fires an action potential.

## What the sources say

*2026-11-20, from 14 sources.*

- **No source measured a spike threshold in a fly.** The one fly measurement that names it gives no value: the threshold of EPG (compass) neurons, recorded from the cell body in an ex vivo brain, did not change after sleep deprivation ([[Ho 2022#^c03]]). Every number below is a model's setting or an assumption.
- **The models agree on a value close to the project's.** Four leaky integrate-and-fire models of the fly use −45 mV, 7 mV above a rest of −52 mV, and say it is the Shiu et al. setting ([[Shiu 2024#^c08]], [[An 2026#^c02]], [[Minnick 2026#^c05]], [[Kakaria 2017#^c05]]). Two of these are the same model on other connectomes, so they are not independent checks. Shiu et al. say they did not test robustness to rest or threshold, because scaling the synaptic weight is the same as scaling the distance between them ([[Shiu 2024#^c52]]).

| Source | Threshold | Reset or rest | What it is | Claim |
|---|---|---|---|---|
| Shiu 2024 | −45 mV | reset −52 mV | LIF, FlyWire female brain | [[Shiu 2024#^c07]], [[Shiu 2024#^c08]] |
| An 2026 | −45 mV | rest and reset −52 mV | same model, run again | [[An 2026#^c02]] |
| Minnick 2026 | −45 mV | reset −52 mV | LIF, BANC connectome | [[Minnick 2026#^c05]] |
| Kakaria 2017 | −45 mV | 7 mV below threshold | LIF, 60 compass-circuit neurons | [[Kakaria 2017#^c05]] |
| FPGAFly 2026 | 896 in fixed-point units (7 in drive units, our arithmetic from the source's note) | reset to 0 | fixed-point LIF, MaleCNS | [[FPGAFly 2026#^c05]] |
| Gouwens 2009 | about −40 mV at the spike initiation zone, assumed | rest about −60 mV | passive model of an antennal lobe projection neuron | [[Gouwens 2009#^c34]] |
| Liu 2022 | −40 mV at the spike initiation zone (15 mV above rest) | rest implied about −55 mV (our arithmetic) | passive compartment model of a lateral horn neuron | [[Liu 2022#^c37]] |
| Schuecker 2017 | −50 mV | held at reset for the refractory period | LIF, macaque cortex, not the fly | [[Schuecker 2017#^c08]], [[Schuecker 2017#^c09]] |

- **Where the compartment models differ from the point models.** Gouwens and Liu put the threshold at the spike initiation zone, away from the cell body, near −40 mV, and say the −40 mV is assumed or taken from earlier work, not measured here ([[Gouwens 2009#^c34]], [[Liu 2022#^c37]]). In the same models a step at the cell body is seen at 40 to 70% of its size at the zone ([[Gouwens 2009#^c28]]), and the spike starts near the beginning of the axon ([[Gouwens 2009#^c27]]). The point models use one value for the whole cell.
- **What a threshold does in those models.** In Gouwens's arithmetic, about 6 mV of summed input at the zone and a −40 mV threshold mean three nearly synchronous receptor spikes would fire a projection neuron, if inputs summed linearly; nothing tests that ([[Gouwens 2009#^c34]]). In the Liu model only the strongest connections fire the cell alone, and weaker ones need coincident input ([[Liu 2022#^c37]]). Input to the axon arbor alone does not bring the zone to threshold ([[Liu 2022#^c38]]).
- **Recorded neurons often do not reach spikes from synaptic input.** Fast and intermediate leg motor neurons did not reliably spike when current was injected at the cell body, and sensory-evoked potentials usually did not make them spike ([[Azevedo 2020#^c07]], [[Azevedo 2020#^c24]]). The authors attribute it to electrical isolation of the cell body from the spike zone ([[Azevedo 2020#^c08]]); that is their reading. Light on the dendrites did evoke spikes ([[Azevedo 2020#^c09]]). Lateral horn neurons were usually not driven to spike by stimulating one projection neuron ([[Liu 2022#^c50]]). These are single cell types, one a motor neuron.
- **Where a threshold shows in a fly.** A projection neuron of a palp glomerulus has large spontaneous potentials, some of which trigger spikes ([[Kazama 2009#^c17]]). Weak odours that add 10 to 30 spikes a second raise correlation between projection neurons as much as strong ones that add over 150 ([[Kazama 2009#^c13]]); the authors read this as a mechanism near threshold ([[Kazama 2009#^c14]]), an argument from another study, not a threshold measurement.
- **Spikes seen at the cell body can be small.** In projection neurons of the antennal lobe they are 5 to 15 mV, against over 40 mV in local neurons ([[Gouwens 2009#^c13]]). So a voltage at the cell body does not stand for the voltage at the zone.
- **Not every model has a threshold.** The optic lobe model uses passive non-spiking cells, because many early visual neurons do not spike ([[Lappalainen 2024#^c01]]). Ozdil's network releases the voltage rectified at zero, with no spike ([[Ozdil 2026#^c04]]). Li's rate network has a rectifier, so output is zero when summed input is zero or below ([[Li 2026#^c02]]). These are models; no source here measures a graded fly neuron.
- **Not settled by these:** the real threshold of any central neuron in volts; whether one value suits every cell type; and how far the cell body's voltage tells the voltage at the spike zone.

**Against the model's assumption** (one threshold of −45 mV for every neuron): the compartment models put the threshold elsewhere in the cell and near −40 mV ([[Gouwens 2009#^c34]], [[Liu 2022#^c37]]); the cell-body recordings show cells where current at the cell body does not fire them ([[Azevedo 2020#^c07]]); spike size at the cell body differs by cell type ([[Gouwens 2009#^c13]]). All are in cell types other than most of the brain, and the −40 mV values are assumed.

**For it:** four fly models use the same value ([[Shiu 2024#^c08]], [[An 2026#^c02]], [[Minnick 2026#^c05]], [[Kakaria 2017#^c05]]), and it is 7 mV from rest. That is agreement of settings, not evidence from a fly. Ho 2022 found one threshold for EPG neurons stable across sleep states, with no value given ([[Ho 2022#^c03]]).

**On Q014 and Q016:** a silent resting brain is not contradicted here, but one projection neuron kept spontaneous firing with the cell body held below −70 mV ([[Gouwens 2009#^c12]]), and palp projection neurons fire spontaneously ([[Kazama 2009#^c17]]). Both are olfactory projection neurons recorded in living flies (Gouwens removed the antennae in most experiments).

## In the project

- One value for every neuron, 7 mV above rest: [model.rs:70](../../crates/drosophila-core/src/kernel/model.rs#L70) `v_threshold: -45.0,`
- Every neuron spikes: [[limitations#^B1|limitation B1]], [[limitations#^B2|limitation B2]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c02|c02]] *model*. Resting potential and reset potential are both -52 mV, and the spike threshold is -45 mV, so a neuron is 7 mV from threshold at rest.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c07|c07]] *observation*. Current injected at the cell body of the fast and the intermediate motor neuron failed to reliably trigger action potentials, whether the spikes were looked for at the cell body or at the axon.
- [[Azevedo 2020#^c08|c08]] *interpretation*. The authors attribute the failure of current to fire the fast and intermediate neurons to intrinsic features that electrically isolate the cell body from the spike initiation zone.
- [[Azevedo 2020#^c09|c09]] *observation*. Light on Chrimson in the dendrites of the fast and intermediate motor neurons, in 10 to 20 ms flashes of increasing intensity, produced increasing numbers of spikes.
- [[Azevedo 2020#^c20|c20]] *observation*. Spikes in the slow motor neuron became very small and hard to identify during large current injections and the depolarisation they caused; the authors do not think the neurons entered depolarisation block.
- [[Azevedo 2020#^c24|c24]] *observation*. In the fast and the intermediate neurons the sensory-evoked PSPs typically did not make them spike, while the firing rate of slow motor neurons was significantly modulated; feedback-evoked spikes were never seen in fast motor neurons.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c13|c13]] *observation*. The four VUMd types have different average spike shapes; VUMd3 and VUMd4 have smaller and wider spikes than VUMd1 and VUMd2.

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c16|c16]] *model*. The activation function of every neuron in the main experiments is tanh, applied to the weighted sum of inputs less a threshold.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c35|c35]] *observation*. The voltage-gated sodium channel para is strongly present in the axonal fibres joining dendrite and axon terminal of T4 and T5.
- [[Fendl 2020#^c36|c36]] *observation*. Pan-neuronally, para is sparse in the optic lobe: some bundles across the serpentine layer of the medulla and fibres in the chiasm between medulla, lobula and lobula plate.
- [[Fendl 2020#^c37|c37]] *interpretation*. Whether T4 and T5 fire action potentials is left open: para, needed for sodium action potentials, lies in their axonal fibres, and functional studies are called for.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c05|c05]] *model*. A neuron spikes when its membrane state u' exceeds 896 (a fixed-point number with seven fractional bits), and is then reset to u = g = 0.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c12|c12]] *observation*. Holding the soma below −70 mV typically does not completely stop spontaneous firing of a projection neuron.
- [[Gouwens 2009#^c13|c13]] *measurement*. Action potentials recorded at the soma of a projection neuron are only 5 to 15 mV in amplitude, while somatic spikes of antennal lobe local neurons are over 40 mV.
- [[Gouwens 2009#^c27|c27]] *model*. In the passive model, the best fit to the shape of the somatic action potential was found when the spike starts near the beginning of the axon, just beyond where the primary neurite divides into dendrite and axon.
- [[Gouwens 2009#^c28|c28]] *model*. In the model, a voltage step at the soma falls to about 40 to 70% of its size at the predicted spike initiation zone, and the dendritic tuft sees 50 to 80% of it.
- [[Gouwens 2009#^c34|c34]] *interpretation*. With 25 dendritic events of about 15 mV each making a unitary EPSP, the model gives about 6 mV at the spike initiation zone; with rest at about −60 mV and a threshold at the zone near −40 mV (assumed), three nearly synchronous receptor neuron spikes would drive a projection neuron spike if unitary EPSPs summed linearly.
- [[Gouwens 2009#^c35|c35]] *model*. Synaptic potentials arriving at the dendrites do not change the voltage at the axon terminals substantially, so action potentials are needed for output, and spikes are called a good measure of projection neuron output.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c03|c03]] *observation*. The resting membrane potential and the spike threshold of EPG neurons did not change after sleep deprivation.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c03|c03]] *measurement*. The Methods give the firing range of the motoneurons during normal flight as 3 to 15 Hz, and the range of their current-to-rate curves as 0 to 40 Hz.
    - qualifies [[Hurkey 2023#^c02]]
- [[Hurkey 2023#^c09|c09]] *observation*. Flight motoneurons respond to a constant injected current with slow tonic firing.
- [[Hurkey 2023#^c10|c10]] *measurement*. The firing rate of flight motoneurons rises nearly linearly with injected current over 3 to 30 Hz, a range that includes the rates seen in flight.
- [[Hurkey 2023#^c11|c11]] *interpretation*. A flight motoneuron model whose spike onset is through a high-frequency (Hopf-type) route is ruled out for the real motoneurons because it would start firing at about 47 Hz, above the measured range of the motoneurons.
- [[Hurkey 2023#^c38|c38]] *measurement*. Shab channels carry about half of the delayed-rectifier current of the flight motoneurons.
- [[Hurkey 2023#^c39|c39]] *measurement*. Over-expressing Shab nearly doubles the Shab current and leaves the other delayed-rectifier current unchanged.
- [[Hurkey 2023#^c43|c43]] *model*. The reversal potentials of the model are 55 mV for sodium and -72 mV for potassium.
- [[Hurkey 2023#^c44|c44]] *model*. The maximal sodium conductance of the model is 0.4312 µS and the maximal Shab potassium conductance is varied between 0.13768216 µS and 0.34496 µS.
- [[Hurkey 2023#^c45|c45]] *model*. The half-activation voltages of the model's sodium channel are -33 mV (activation gate) and -39.14 mV (inactivation gate); that of the potassium channel is -42.14 mV.
- [[Hurkey 2023#^c46|c46]] *model*. The model neuron is driven by a constant input current, set near spike onset: 330 pA (Hopf type), 175 pA (SNIC) or 108.75 pA (homoclinic, near saddle-node loop), with the potassium conductance 0.34496, 0.2156 or 0.13768216 µS.
- [[Hurkey 2023#^c53|c53]] *model*. In the model, spike shape has no pronounced afterhyperpolarization, yet the model splays, so the afterhyperpolarization is not necessary for the splay state.
- [[Hurkey 2023#^c54|c54]] *model*. Increasing the Shab conductance in the model moves spike onset from the homoclinic type through SNIC to Hopf, and the coupled model then synchronizes instead of splaying.
- [[Hurkey 2023#^c58|c58]] *model*. The model's parameters come from a published motoneuron model, corrected from its authors' code, and were then checked against current-clamp and voltage-clamp recordings made in the authors' laboratory.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c01|c01]] *model*. The model neurons are leaky integrate-and-fire units, integrated by Euler's method with a step of 0.1 ms.
- [[Kakaria 2017#^c05|c05]] *model*. A model neuron fires when its voltage reaches −45 mV, 7 mV above rest.
- [[Kakaria 2017#^c06|c06]] *model*. When a model neuron fires, a templated spike of 2 ms is inserted in its voltage trace, with a peak of 20 mV that is cosmetic and an undershoot to −72 mV.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c13|c13]] *observation*. Weak odours that raise the projection neurons' rate by only 10 to 30 spikes a second raise their correlation as much as strong odours that raise it by over 150 spikes a second.
- [[Kazama 2009#^c14|c14]] *interpretation*. The authors read the rise of correlation at weak drive as a sign of a mechanism near spike threshold: correlation between two cells that share part of their input is low while threshold crossings are unreliable, rises as they become reliable, and saturates well above threshold.
- [[Kazama 2009#^c17|c17]] *observation*. In a fly with palps and antennae intact, a palp projection neuron shows large spontaneous excitatory potentials, some of which trigger spontaneous action potentials.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c01|c01]] *model*. Every neuron is a passive, leaky, linear, non-spiking cell; the choice is made because many neurons in the early visual system do not spike.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c02|c02]] *model*. The activation is a rectifier, so a neuron's rate cannot be negative and is zero when its summed input is zero or below.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c31|c31]] *observation*. Prolonged depolarisation of a slow-cool projection neuron can elicit complex spikes.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c37|c37]] *model*. In the model LHN, with a spike threshold 15 mV above rest at the spike initiation zone (−40 mV), a strong dendritic input (0.03 synapses/μm²) driven at 100 Hz reaches threshold and a weaker one (0.0075 synapses/μm²) does not; only the strongest connections evoke spikes alone and weaker ones need coincident inputs.
- [[Liu 2022#^c38|c38]] *model*. Input only to the axon arbor of the model LHN, even all PN inputs at high rates, cannot depolarize the spike initiation zone to threshold but strongly depolarizes the axon.
- [[Liu 2022#^c50|c50]] *observation*. PN photostimulation usually did not drive LHN spikes in the recordings.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c05|c05]] *model*. A neuron spikes when its voltage exceeds −45 mV, and is then reset to −52 mV with its synaptic variable set to zero.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c04|c04]] *model*. A neuron's release is its voltage rectified at zero, f(x) = max(0, x): a graded output, with no spike.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c08|c08]] *model*. The firing threshold is fixed at -50 mV.
- [[Schuecker 2017#^c09|c09]] *model*. A spike resets the potential to the reset value, where it is held for the refractory period.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c08|c08]] *definition*. Threshold, input resistance and the other spike measures were defined as follows: threshold is the mean potential of the trace in which a spike is first induced, and input resistance is the slope of the linear part of the current-voltage plot around -50 mV.
- [[Seki 2010#^c09|c09]] *measurement*. Krasavietz class 1 LNs (n = 5) have a firing threshold of -39.0 ± 4.1 mV (mean ± SD) and fire tonically during a current pulse.
- [[Seki 2010#^c10|c10]] *measurement*. Krasavietz class 2 LNs (n = 6) have a firing threshold of -28.4 ± 8.4 mV (mean ± SD) and fire tonically during a current pulse.
- [[Seki 2010#^c11|c11]] *measurement*. NP1227 class 1 LNs (n = 8) have a firing threshold of -39.1 ± 3.8 mV (mean ± SD); a burst is first evoked at that level.
- [[Seki 2010#^c12|c12]] *measurement*. NP2426 class 1 LNs (4 used for the table, 6 in the class) have a high firing threshold, -22.2 ± 7.9 mV (mean ± SD), against which the others are -28 to -39 mV.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c07|c07]] *model*. The reset potential after a spike is set to -52 mV, equal to the resting potential.
- [[Shiu 2024#^c08|c08]] *model*. The spike threshold is set to -45 mV, 7 mV above rest.
- [[Shiu 2024#^c21|c21]] *model*. After a spike the neuron's potential is reset to rest and cannot change during the refractory period.
- [[Shiu 2024#^c52|c52]] *interpretation*. The robustness to resting potential and threshold was not tested, because scaling W_syn is the same as scaling the distance between rest and threshold.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c42|c42]] *interpretation*. The current-voltage relationships of PNs are said to be fairly linear in the earlier study, so a passive model is taken as a first approximation; whether PN dendrites have voltage-gated conductances is not known.

### [[Vieira 2026]]

Ion channels tagged in vivo in adult Drosophila optic lobes (confocal); channel gating measured in Drosophila S2R+ cells at 22 to 23 °C (whole-cell voltage clamp); T5 and T4 neurons then modelled as multicompartment Hodgkin-Huxley-type cells on electron-microscopy skeletons (Jaxley), with a three-input motion-detector circuit. No recording from a photoreceptor or lamina cell.

- [[Vieira 2026#^c02|c02]] *model*. In a model T5 neuron with a conventional sodium channel confined to the axon, action potentials evoked by depolarising dendritic current were readily detectable at the soma, even at extreme axial resistivity and soma diameter.
- [[Vieira 2026#^c04|c04]] *model*. A model T5 neuron whose axonal sodium conductance matches the measured Para current does not produce repeated action potentials in response to depolarising current injection.
- [[Vieira 2026#^c05|c05]] *model*. Spiking in the model T5 neuron was restored only when the Para inactivation curve was shifted leftward by at least 15 mV.
- [[Vieira 2026#^c06|c06]] *measurement*. The Para sodium channel (isoform BG), coexpressed with tipE in S2R+ cells, has half-maximal activation at -41.1 ± 1.3 mV and half-maximal inactivation at -42.8 ± 2.2 mV, so the two voltages are almost the same.
- [[Vieira 2026#^c07|c07]] *measurement*. Para gives a persistent current at membrane potentials between about -60 and -30 mV.
- [[Vieira 2026#^c08|c08]] *observation*. Half-maximal activation and inactivation voltages of different splice variants of Para differ by 20 mV on average in other work; here the two are almost equal.
- [[Vieira 2026#^c39|c39]] *model*. The leak conductance of the Hodgkin-Huxley-type thought experiment is 25 µS/cm² and its axonal sodium conductance 30 mS/cm².
- [[Vieira 2026#^c40|c40]] *model*. With sodium channels moved from the axon to the whole cell at the same total conductance, the model T5 neuron stays silent for dendritic input that made it spike before, and a refit of the uniform conductance fails to restore the spike pattern.
