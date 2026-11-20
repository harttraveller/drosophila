---
kind: transmitter
---
A modulator: its effect in the fly is slow and depends on the receptor (from memory). The model has no slow effects.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 396 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 55.
- The types with most such neurons: `PAM08` (50), `PAM01` (44), `PAM04` (32), `PAM06` (28), `PAM12` (22), `PAM05` (20), `PAM14` (18), `PAM02` (17), `PAM13` (16), `PAM10` (15).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Excitatory under `shiu`, the published rule applied as written, which treats every neuron that is not [[GABA]] or [[glutamate]] as fast excitation: [policy.rs:205](../../crates/drosophila-core/src/data/policy.rs#L205) `dopamine: Effect::Excitatory,`
- Under `cautious` its connections are kept as modulatory edges with no fast effect: [policy.rs:220](../../crates/drosophila-core/src/data/policy.rs#L220) `dopamine: Effect::Modulatory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- The model has nothing slow, so no modulation at all: [[limitations#^B6|limitation B6]]. [[limitations#^A3|limitation A3]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c06|c06]] *observation*. In dopamine neurons (TH-Gal4) activity rose strongly over a large part of the brain, tightly locked with walking.
- [[Aimon 2019#^c07|c07]] *observation*. Dopamine neurons showed surprisingly little activity while the fly rested or groomed, apart from the mushroom body area.
- [[Aimon 2019#^c08|c08]] *observation*. With a driver for both dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4) the walking-locked rise was also seen, along with more background activity unrelated to behaviour.
- [[Aimon 2019#^c09|c09]] *interpretation*. The global increase with walking may be mediated by neuromodulators.
- [[Aimon 2019#^c18|c18]] *observation*. Spike-like signals were particularly clear with the more restricted driver for dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4).

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c15|c15]] *observation*. Serotonergic (Trh-Gal4) neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic neurons.
- [[Aimon 2023#^c16|c16]] *measurement*. Maps of walk-related activity of the aminergic lines are distinctly patterned, unlike the pan-neuronal and the GABA, glutamate and acetylcholine lines.
- [[Aimon 2023#^c23|c23]] *observation*. Some components rose significantly before walk onset: regions around the oesophagus (posterior slope IPS-Y and SPS), the dopaminergic M-Omega component and the WED-DA-like component.
- [[Aimon 2023#^c25|c25]] *observation*. Some dopaminergic neurons (WE-DA, the M-Omega pattern, MB gamma 1 to 3) are activated hundreds of milliseconds before walk onset in some trials.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c13|c13]] *model*. In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity.

### [[Brezovec 2024]]

Female D. melanogaster, 3-4 days after eclosion, pan-neuronal GCaMP6f, head-fixed on an air-suspended ball in darkness, posterior head cuticle removed, saline at 30 °C, whole-brain two-photon volumes at 1.8 Hz for 30 min, 9 flies; calcium signal, not voltage.

- [[Brezovec 2024#^c20|c20]] *anatomy*. The network picked out for forward velocity contained thirteen mushroom body output neurons, four dopaminergic neurons, five crepine, five SMP and three lateral horn neurons, and no descending neurons.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c07|c07]] *observation*. Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence.

### [[Ichinose 2017]]

A review, no new measurements. It reports mainly work on adult Drosophila dopamine neurons (calcium imaging in head-fixed flies, behaviour, some electrophysiology) and some work in rodents; the conditions are those of the studies it cites and are not given here.

- [[Ichinose 2017#^c02|c02]] *interpretation*. Spontaneous activity of the dopamine neurons that drive wakefulness is said to regulate present and future sleep/wake balance, depending on the animal's sleep need.
- [[Ichinose 2017#^c03|c03]] *interpretation*. Different internal states (hunger, sleep need, sexual drive) are said to be represented by different but partly overlapping types of dopamine neurons, and the activity pattern of the types together to bias which behaviour is chosen.
- [[Ichinose 2017#^c04|c04]] *interpretation*. One major function of spontaneous dopamine-neuron activity is said to be to represent motivational states and to shape behaviour by changing the excitability of key behaviour-executing neurons, such as P1 (courtship) or the dorsal fan-shaped body (sleep).
- [[Ichinose 2017#^c05|c05]] *interpretation*. Dopamine's sign at a receiving cell is said to depend on the cell: the receptor DopR2 can be excitatory or inhibitory depending on cell type, probably by engaging different G proteins.
- [[Ichinose 2017#^c06|c06]] *observation*. The affinities of the four fly dopamine receptors have been measured in vitro in different cell lines and never compared directly, so the threshold at which each detects dopamine is not known.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c53|c53]] *model*. Dopamine-gated depression of the Kenyon-cell to MBON synapses of the aversive compartments takes their mean weight from 0.513 to 0.138 mV after six paired episodes.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c02|c02]] *model*. Neurons with acetylcholine or dopamine as transmitter are given positive weights on their downstream neurons.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c29|c29]] *model*. Neurons predicted dopaminergic, octopaminergic or serotonergic are counted as excitatory.
- [[Shiu 2024#^c30|c30]] *anatomy*. Across the FlyWire volume about 55 percent of neurons are predicted cholinergic, 24 percent glutamatergic, 14 percent GABAergic and 7 percent dopaminergic, octopaminergic or serotonergic.
- [[Shiu 2024#^c31|c31]] *anatomy*. Among 613 neurons that respond in the taste experiments, 52 percent are predicted cholinergic, 25.9 percent GABAergic, 17 percent glutamatergic, 2.9 percent serotonergic, 2.0 percent dopaminergic and 0.2 percent octopaminergic.
- [[Shiu 2024#^c45|c45]] *interpretation*. Dopaminergic and serotonergic neurons will be modelled less well by an excitatory or inhibitory spiking neuron than GABAergic and cholinergic ones.
