---
kind: subject
type: quantity
aliases: [resting potential]
---
The voltage across a neuron's membrane when it is not being driven.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c02|c02]] *model*. Resting potential and reset potential are both -52 mV, and the spike threshold is -45 mV, so a neuron is 7 mV from threshold at rest.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c01|c01]] *definition*. Liquid junction potential: the membrane voltages are corrected by subtracting 13 mV, so the reported resting potentials are 13 mV more negative than the raw record.
- [[Azevedo 2020#^c02|c02]] *definition*. The intrinsic properties of the three motor neurons (resting potential, spontaneous firing rate, input resistance) were calculated from periods when the fly was not moving.
- [[Azevedo 2020#^c03|c03]] *measurement*. Resting membrane potential differs between the three tibia flexor motor neurons: −68 mV for the fast one, −60 mV for the intermediate one and −48 mV for the slow one.
- [[Azevedo 2020#^c28|c28]] *measurement*. A recording from a motor neuron in the R81A06-Gal4 line rested at −67 mV; passive flexion hyperpolarised it and extension caused an 8 mV EPSP.
- [[Azevedo 2020#^c29|c29]] *measurement*. Other flexor motor neurons, one example each, rested at −55 mV and did not spike at rest; at about −53 mV with a spontaneous rate of 12 Hz; at about −51 mV with 28 Hz and an input resistance of 486 MΩ.
- [[Azevedo 2020#^c30|c30]] *observation*. The other tibia flexor neurons recorded had no more extreme properties than the fast and the slow neurons shown, and showed the same relation of morphology, intrinsic properties and force.
- [[Azevedo 2020#^c31|c31]] *observation*. Each of the three motor neurons was stereotyped across flies in its anatomy, physiology and function.
- [[Azevedo 2020#^c32|c32]] *interpretation*. The authors conclude that a systematic relationship holds between a motor neuron's anatomy, input resistance, resting potential and spontaneous firing rate.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c22|c22]] *measurement*. Cells were accepted only if their membrane potential was between −40 and −20 mV.
- [[Babski 2024#^c23|c23]] *interpretation*. Fly neurons typically have membrane potential in the range of −40 to −20 mV, which the authors attribute to a persistent sodium conductance.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c04|c04]] *measurement*. At the start of tethered flight the spike rate and the membrane potential of RRN fell strongly and stayed low throughout flight.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c15|c15]] *observation*. Firing rates of projection neurons generally rose immediately after the membrane patch was ruptured to go from cell-attached to whole-cell recording.
- [[Gouwens 2009#^c16|c16]] *measurement*. In current-clamp whole-cell mode, projection neurons with no injected current had a resting potential of −47.8 ± 1.6 mV (mean ± s.e.m.), and had to be held at −57.8 ± 1.5 mV to fire at the rate they had cell-attached (n = 12 cells).
- [[Gouwens 2009#^c17|c17]] *measurement*. The resting potential of projection neurons, after correcting for the seal conductance, is estimated at about −55 to −60 mV with spontaneous input from olfactory receptor neurons intact and about −65 mV with that input removed.
- [[Gouwens 2009#^c18|c18]] *measurement*. A junction potential of +13 mV was measured between the potassium aspartate internal solution and the saline, and subtracted from all membrane potentials.
- [[Gouwens 2009#^c19|c19]] *model*. An equivalent-circuit model predicts that going from cell-attached to whole-cell recording depolarizes a projection neuron by several millivolts through the seal conductance, by an amount that depends on the input resistance, the seal resistance and the ongoing synaptic current.
- [[Gouwens 2009#^c20|c20]] *interpretation*. The difference between whole-cell and cell-attached firing is attributed to the seal conductance, and the authors say this partly accounts for the depolarized resting potentials consistently reported for Drosophila neurons.
- [[Gouwens 2009#^c21|c21]] *observation*. Projection neurons rest well above the potassium reversal potential, which is −97 mV in the solutions used, even after correction for the seal conductance.
- [[Gouwens 2009#^c22|c22]] *measurement*. Lowering external sodium hyperpolarized the resting potential of projection neurons by about 10 mV (voltage-clamp ramp estimate).
- [[Gouwens 2009#^c23|c23]] *observation*. The hyperpolarization produced by lowering external sodium was partially blocked by tetrodotoxin and so is carried partly by TTX-sensitive and partly by TTX-insensitive channels.
- [[Gouwens 2009#^c24|c24]] *observation*. Lowering external chloride did not change the resting potential, and the authors conclude there is little chloride current at rest.
- [[Gouwens 2009#^c25|c25]] *observation*. Lowering external sodium still hyperpolarized the membrane when the sodium-potassium pump was blocked with digoxin, so the effect is unlikely to come from a change in pump current.
- [[Gouwens 2009#^c26|c26]] *interpretation*. Assuming that only sodium and potassium are permeant, the sodium-to-potassium permeability ratio of projection neurons at rest is estimated at 0.080, and a candidate for the sodium leak is the Drosophila homolog of the NALCN channel.
- [[Gouwens 2009#^c36|c36]] *definition*. In recordings with the pipette in place, a membrane potential for the sweeps of Figure 7 is defined as the trace low-pass filtered at 20 Hz to remove spikes and averaged over the four-second sweep.
- [[Gouwens 2009#^c37|c37]] *definition*. The cell-attached membrane potential was estimated as the whole-cell potential at which the cell's firing rate equalled its cell-attached rate.
- [[Gouwens 2009#^c38|c38]] *definition*. The resting potential from voltage ramps is the potential at which a straight-line fit of the current-voltage curve crosses zero, fitted below the range where large inward currents and escaping spikes begin.
- [[Gouwens 2009#^c39|c39]] *definition*. Resting potentials estimated from the zero-current point of voltage ramps were used to test ion dependence, and the antennae were removed in those experiments.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c04|c04]] *measurement*. In the dark, silencing GluClα in T4 depolarised the resting membrane potential by 11.94 mV on average.
    - supported by [[Groschner 2022#^c05]]
    - supported by [[Groschner 2022#^c07]]
- [[Groschner 2022#^c10|c10]] *definition*. The resting potential was taken as the most negative membrane potential in the first 2 minutes after break-in, in darkness and with no holding current, and only cells more negative than −25 mV were characterised further.
- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.
- [[Groschner 2022#^c29|c29]] *measurement*. The peak voltage response of T4 to the ON edge was 18.10 ± 0.77 mV in wild type (53 cells) and 13.63 ± 1.05 mV with GluClα silenced (30 cells, P = 0.0008).

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c03|c03]] *observation*. The resting membrane potential and the spike threshold of EPG neurons did not change after sleep deprivation.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c12|c12]] *measurement*. Resting membrane potential of the flight motoneurons in the dissected preparation is about -60 mV.
- [[Hurkey 2023#^c42|c42]] *model*. The leak conductance of a model motoneuron is 0.008624 µS, and its leak reversal potential is -60 mV.
- [[Hurkey 2023#^c43|c43]] *model*. The reversal potentials of the model are 55 mV for sodium and -72 mV for potassium.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c03|c03]] *model*. Every model neuron has a resting potential of −52 mV.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c19|c19]] *definition*. In current clamp the projection neurons were held at about −50 or −60 mV by injected current of −10 to −40 pA, and the voltages were not corrected for a 13 mV liquid junction potential.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c04|c04]] *model*. Each neuron's voltage follows a first-order equation: the time constant times the rate of change of voltage equals minus the voltage plus the summed synaptic input, plus a resting potential, plus an external input. The authors call it mathematically equivalent to common firing-rate models.
- [[Lappalainen 2024#^c05|c05]] *model*. All neurons of one cell type share one time constant and one resting potential.
- [[Lappalainen 2024#^c18|c18]] *model*. Resting potentials start as draws from a Gaussian with mean 0.5 and variance 0.05, in arbitrary units.
- [[Lappalainen 2024#^c25|c25]] *model*. Resting potentials were additionally trained, for 150,000 iterations, with a penalty on the time-averaged response of the central cell of every type, so as to give configurations with activity that is neither zero nor exploding in any neuron.
- [[Lappalainen 2024#^c36|c36]] *model*. Merging all 37 excitatory, 22 inhibitory and 4 mixed cell types into three types, with shared time constants, resting potentials and unitary synapse strengths, gave predictions as poor as those of random parameters.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c02|c02]] *measurement*. The native resting potential of the thermosensory projection neurons and local neurons was estimated at about -40 mV, from the spontaneous spike rate in cell-attached mode matched by the spike rate in whole-cell mode.
- [[Liu 2015#^c03|c03]] *model*. For warm projection neurons, whose spontaneous spikes were typically not visible in cell-attached recordings, the resting potential was assumed to be about -40 mV and not measured.
- [[Liu 2015#^c04|c04]] *definition*. All membrane potentials reported are uncorrected for a liquid junction potential of -13 mV.
- [[Liu 2015#^c05|c05]] *observation*. In small neurons the seal conductance of a whole-cell recording can depolarise the cell a little, so a constant hyperpolarising current was often injected to bring the cell back to its native resting potential.
- [[Liu 2015#^c07|c07]] *measurement*. Blocking synaptic inhibition depolarised warm projection neurons by 6 ± 1 mV (mean ± s.e.m.), which the authors take to show that these cells are under tonic inhibition.
- [[Liu 2015#^c08|c08]] *measurement*. Blocking synaptic inhibition depolarised warm-cool projection neurons by 8 ± 4 mV (mean ± s.e.m.) with modest effects on their thermal responses.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c20|c20]] *model*. The synaptic reversal potential of the PN to LHN synapse is estimated to be about 45 mV above rest, so the uEPSPs (0.4 to 6.6 mV) are small beside the driving force.
- [[Liu 2022#^c30|c30]] *model*. The model's resting membrane potential is set to −55 mV.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c04|c04]] *measurement*. One representative lLNv oscillated in resting potential between -55 and -40 mV, with a burst of six to eight action potentials in the depolarised phase.
- [[McCarthy 2011#^c07|c07]] *measurement*. The mean resting potential of lLNv before glutamate was added was -57.0 ± 2.43 mV (n = 5).

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c02|c02]] *model*. The resting potential of every neuron is −52 mV.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c05|c05]] *model*. Resting potentials are first drawn from a normal distribution with mean 40 mV and standard deviation 5 mV, with a floor of 0 mV, and are then trained; neurons of the same cluster share one.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c20|c20]] *interpretation*. The best linear account of the nonlinear dynamics is proportional to the connectome only in a narrow set of situations; differences in voltage, reversal potential, conductance and membrane time constant between neurons can all break the proportionality.
- [[Pospisil 2024#^c21|c21]] *interpretation*. The parameters needed to evaluate the fly's dynamics, including average voltage, membrane time constants and postsynaptic currents of the synapse types, are not available.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c07|c07]] *model*. The reset potential is -65 mV and the leak potential is -65 mV.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c06|c06]] *model*. The resting potential is set to -52 mV.
- [[Shiu 2024#^c07|c07]] *model*. The reset potential after a spike is set to -52 mV, equal to the resting potential.
- [[Shiu 2024#^c52|c52]] *interpretation*. The robustness to resting potential and threshold was not tested, because scaling W_syn is the same as scaling the distance between rest and threshold.
