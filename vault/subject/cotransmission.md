---
kind: subject
type: behaviour
aliases: [co-transmission, co-release]
---
One neuron releasing more than one transmitter, or a transmitter and a peptide.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c27|c27]] *model*. Cell types with evidence of cotransmission, or with both positive and negative evidence for one transmitter, were removed from the transmitter training data.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c16|c16]] *model*. The transmitter of a connection from one neuron to another is the one chosen by a majority vote over the synapses.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c07|c07]] *observation*. Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence.
- [[Eckstein 2024#^c14|c14]] *observation*. Of 183 secondary hemilineages per hemisphere in FlyWire, 163 were predicted to express a single fast transmitter, 19 two and 3 three, and 88% were strongly biased toward one transmitter.
- [[Eckstein 2024#^c15|c15]] *model*. Every neuron is assumed to use a single transmitter (Dale's law) and is labelled with it; a neuron is called uncertain if its top two synapse-level predictions differ by under 10%.
- [[Eckstein 2024#^c16|c16]] *interpretation*. Acetylcholine, glutamate and GABA are taken as mutually exclusive in a neuron, but co-transmission of monoamines and of neuropeptides with them is expected to be common.
- [[Eckstein 2024#^c17|c17]] *interpretation*. Co-transmission of fast transmitters with neuropeptides and other neuromodulators is expected to be common in the brain, though examples at the resolution of individual cell types are sparse.
- [[Eckstein 2024#^c18|c18]] *observation*. Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type.
- [[Eckstein 2024#^c36|c36]] *model*. All presynapses of a ground-truth neuron were assumed to use the one small-molecule transmitter reported for the cell type in the literature.
- [[Eckstein 2024#^c42|c42]] *interpretation*. Before connection signs are accurate, the authors list as outstanding the transmitter mispredictions, other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic co-transmission, postsynaptic receptor expression and gap junctions.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c12|c12]] *observation*. GABA and ChAT signal were both found on R5 axons in the ellipsoid body ring.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c32|c32]] *observation*. Coupling between projection neurons of one glomerulus is stronger for depolarising steps than for hyperpolarising steps, and cadmium (100 µM) lowers but does not abolish the transmission of depolarising steps and does not change that of hyperpolarising steps.
- [[Kazama 2009#^c33|c33]] *interpretation*. The authors conclude that the connections between projection neurons of one glomerulus are mixed electrical and chemical synapses.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c15|c15]] *model*. R8 photoreceptors are predicted to release both acetylcholine and histamine; their output is made depolarizing or hyperpolarizing according to whether the target cell type is known to express the histamine receptor gene ort, which encodes a histamine-gated chloride channel.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c09|c09]] *model*. Each neuron is assumed to release one transmitter (Dale's law), and the authors say there are known examples of cotransmission in the fly and that it is unclear how widespread it is.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c23|c23]] *anatomy*. L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive.
    - supported by [[Molina-Obando 2019#^c24]]
- [[Molina-Obando 2019#^c24|c24]] *interpretation*. There is no evidence that L1 releases GABA together with glutamate.
    - supports [[Molina-Obando 2019#^c23]]

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c10|c10]] *model*. The transmitter of a neuron is the one most often predicted for it, and is used for all its connections.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c27|c27]] *model*. GABAergic and glutamatergic neurons are assumed inhibitory and each neuron is assumed exclusively inhibitory or exclusively excitatory.
- [[Shiu 2024#^c44|c44]] *model*. The model does not account for neuropeptides or neuromodulation.
- [[Shiu 2024#^c61|c61]] *observation*. The model does not predict the strong activation and silencing phenotype of the Usnea cell type; knockdown of a neuropeptide-processing gene copied its silencing phenotype, so Usnea may be neuropeptidergic.
