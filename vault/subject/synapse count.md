---
kind: subject
type: quantity
aliases: [number of synapses, synapse number]
---
How many synaptic contacts a connection, a neuron or a dataset has, and how far that number differs between animals, hemispheres, datasets and ways of detecting synapses.

## What the sources say

*2026-11-20, from 22 sources.*

- **They agree that the count differs between datasets, and that FIB-SEM finds more synapses than serial-section TEM.** [[Scheffer 2025#^c01]] puts it at typically more than 40%; across pairs of large reconstructions the ratio of estimated human-visible counts runs 0.89 to 1.95, mean 1.44 ([[Scheffer 2025#^c02]]). Mi1 output synapses per cell peak near 2300 (FAFB2), 2500 (FAFB) and 3300 (male CNS) ([[Scheffer 2025#^c07]]). [[Berg 2026#^c13]] and [[Berg 2026#^c14]] found the male CNS has generally more synapses than the female brain and scaled its edge weights by 0.79 to compare. [[Eckstein 2024#^c40]] finds median presynapses per neuron of 202 (FAFB-FlyWire) and 386 (HemiBrain).
- **They differ on the cause.** [[Berg 2026#^c15]] attributes it mostly to technical reasons. [[Scheffer 2025#^c19]] prefers fewer synapses found perpendicular to the cutting plane in SS-TEM, with angle bands of 78/19/2.3% in FAFB against 35/35/30% in the hemibrain ([[Scheffer 2025#^c17]], [[Scheffer 2025#^c18]]). It says sex does not explain it: Mi1 counts match between a female sample and the male CNS ([[Scheffer 2025#^c08]], [[Scheffer 2025#^c09]]). It also says sample size is not enough ([[Scheffer 2025#^c20]]). Fly-to-fly differences of up to 30% appear even among identically raised flies ([[Scheffer 2025#^c05]]).
- **Detected counts depend on the detector, less so after correction.** Two detectors on the same FAFB images differ by 46% in detected synapses ([[Scheffer 2025#^c15]]); for Mi1 by 34% raw and 8% corrected ([[Scheffer 2025#^c16]]). Of FlyWire presynapses, 32% were erroneous on human review of 4,306 ([[Eckstein 2024#^c39]]).

| Dataset | Detected synapses | Recall | Precision | Claim |
|---|---|---|---|---|
| FAFB (first set) | 130.1M | 0.65 | 0.95 | [[Scheffer 2025#^c12]] |
| FAFB2 | 187.9M | 0.95 | 0.82 | [[Scheffer 2025#^c12]] |
| hemibrain | 64.1M | 0.80 | 0.80 | [[Scheffer 2025#^c13]] |
| MANC | 74.5M | 0.80 | 0.80 | [[Scheffer 2025#^c13]] |
| male CNS | 311.8M | 0.80 | 0.80 | [[Scheffer 2025#^c13]] |
| FANC | 45.1M | 0.73 | 0.71 | [[Scheffer 2025#^c14]] |
| BANC | 213.8M | 0.95 | 0.68 | [[Scheffer 2025#^c14]] |

- The same male CNS is given there recall and precision of 0.80 each; [[Berg 2026#^c01]] reports 0.81 and 0.82, with 46 million presynapses and 312 million postsynapses. [[Minnick 2026#^c15]] gives 35.7 million synapses for BANC, against 213.8M detected in the table; the claims do not say why they differ.
- **Many synapses are not attached to proofread neurons.** Completion rate (both sides proofread) is 41.9% FAFB, 35.25% hemibrain, 40.10% male CNS, 44.43% MANC, 13.67% BANC ([[Scheffer 2025#^c24]]); [[Berg 2026#^c08]] gives 40.1% for the male CNS, and 94% of presynapses against 42% of postsynapses ([[Berg 2026#^c07]], [[Berg 2026#^c09]]). Synapses were not proofread ([[Berg 2026#^c05]]). [[Lin 2024#^c03]] notes unattached synapses and a rate that differs between regions.
- **Weak connections are unreliable between animals.** Around 60% of single-synapse connections in one hemisphere are absent from another ([[Berg 2026#^c18]]). A connection needs more than 10 synapses in the male for a 90% chance of being in the female, more than 7 the other way ([[Berg 2026#^c19]]). Edges under 11 (male) or 8 (FAFB) synapses are treated as noise, removing 80% of cross-matched connections and about 90% of synapses kept ([[Berg 2026#^c20]]). Left and right sides differ in counts for paired neurons ([[Ozdil 2026#^c17]], [[Berg 2026#^c16]], [[Tobin 2017#^c12]]). By a model, a 20-synapse connection is reported as strong (5 or more) in 1.9% of cases in BANC and 70.55% in MANC ([[Scheffer 2025#^c27]]); that is a model with an arbitrary 0.9 factor ([[Scheffer 2025#^c25]]).
- **Thresholds in use.** Five synapses: [[Lin 2024#^c02]] (2.6M of 14.7M connections kept), [[Braun 2024#^c15]], [[Dallmann 2026#^c11]], [[Pospisil 2024#^c01]]; two: [[Tastekin 2025#^c13]]. [[Lin 2024#^c06]] saw network statistics not change much with the threshold. [[An 2026#^c26]] says half of the model's connections are single synapses holding 14% of the count, and sugar output is unchanged without them; it holds to up to 5 removed and falls at up to 20 ([[An 2026#^c27]]); on v783 the plateau is lower ([[An 2026#^c33]]). That is a model result.

**Counts per connection, measured in the fly (anatomy):**

| Connection | Synapses | Animal and dataset | Claim |
|---|---|---|---|
| ORN to PN, DM6 | about 23 mean | one female, serial-section EM | [[Tobin 2017#^c01]] |
| PN to PN, DM6 | about 11 mean | same | [[Tobin 2017#^c02]] |
| one ORN onto one PN | 10 and 36 | same | [[Tobin 2017#^c08]] |
| thresholded whole-brain connection | 12.6 mean; 5 to 2358 | FlyWire v630 | [[Lin 2024#^c05]] |
| type-to-type connection (optic lobe) | half under 1.6 | FIB-25/FIB-19 derived | [[Lappalainen 2024#^c24]] |
| CB0041 left to right and back | 59 and 43 | FlyWire v783 | [[Tastekin 2025#^c04]] |

- Counts per connection span more than two orders of magnitude ([[Liu 2022#^c06]]). Reciprocal connections have more synapses than unidirectional ones ([[Lin 2024#^c21]]); GABAergic connections more than cholinergic ([[Eckstein 2024#^c30]]); the two directions of a pair are weakly correlated or not at all ([[Lin 2024#^c20]]). Inhibitory neurons give more synapses each ([[Ozdil 2026#^c19]]). Most first-hop connections of four pathways have 2 or fewer synapses in 55 to 79% ([[An 2026#^c30]]).
- **What a synapse is.** A hemibrain annotation is one contact site ([[Liu 2022#^c35]]); a T-bar faces several postsynaptic profiles ([[Tobin 2017#^c07]], [[Scheffer 2025#^c22]]); in FAFB each PSD is its own point ([[Scheffer 2025#^c22]]). Berg detects T-bars and partners only ([[Berg 2026#^c06]]).
- **For count as strength, in the fly.** In DM6 model units, EPSP size at the soma rose with count (r 0.993 to 0.999, [[Tobin 2017#^c21]]); Tobin concludes count is the dominant factor for ipsilateral against contralateral ([[Tobin 2017#^c28]]). In the lateral horn, synapse density (count over the receiving neuron's surface) predicts mean uEPSP, r² = 0.77 over 135 pairs ([[Liu 2022#^c09]]), falling to 0.42 with the zero points and the five strongest removed ([[Liu 2022#^c11]]); count alone is not density. 54% of pairs sit at zero synapses and zero response ([[Liu 2022#^c15]]). Per-synapse contact area did not vary with count ([[Tobin 2017#^c30]]).
- **Against count as strength.** In the same lateral-horn data one high-density connection had a smaller response than predicted ([[Liu 2022#^c12]]); location matters ([[Liu 2022#^c18]]). Tobin's right-side PNs have more synapses a connection but a smaller miniature EPSP, with the unitary EPSP the same ([[Tobin 2017#^c26]], [[Tobin 2017#^c27]]). A dendritic synapse's potential decays to 10% at the soma in one model ([[Gouwens 2009#^c29]]). [[Lappalainen 2024#^c08]], [[Lappalainen 2024#^c09]] and [[Lappalainen 2024#^c40]] make strength count times a per-cell-type-pair scale, and say counts give relative not absolute strength. [[Li 2026#^c05]] fits every connection freely and says individual magnitudes are not identified ([[Li 2026#^c17]]). [[Pospisil 2024#^c20]] says a linear effect is proportional to the connectome only in narrow situations ([[Pospisil 2024#^c19]]). Resting activity correlation between regions follows cell count, and synapse counts predict it no better ([[Turner 2021#^c06]], [[Turner 2021#^c18]]); this is calcium imaging of regions, not firing.
- **What models do with counts.** One weight times count: [[An 2026#^c07]], [[An 2026#^c09]], [[Minnick 2026#^c08]], [[Shiu 2024#^c18]], [[Lin 2024#^c01]] (a proxy), and [[Minnick 2026#^c10]] on the assumption it tracks contact area. Others use the log ([[Ozdil 2026#^c07]]), a tanh ([[Pospisil 2024#^c23]]), the sign alone ([[Pospisil 2024#^c32]]), or a trained scale ([[Lappalainen 2024#^c16]]). With shuffled weights MN9 fired in 1 of 100 runs against 100 of 100 ([[Shiu 2024#^c56]]); [[Shiu 2024#^c48]] says model accuracy is limited by synapse detection. [[Minnick 2026#^c38]]: pathways supplying 2% or more of a neuron's input conduct in the model; those supplying 0.03% or less do not. Both are model results. [[Gouwens 2009#^c34]] and [[Kazama 2009#^c29]] give release-site numbers for olfactory neurons, from models fitted to recordings.
- **Not settled by these:** which dataset's count is nearer the true count; whether any single weight per synapse holds across cell types; how many true synapses a connection of one to four has, since [[Berg 2026#^c18]] says most single ones differ between hemispheres.

**Against the model's assumption (strength is count times one weight):** [[Liu 2022#^c12]], [[Tobin 2017#^c26]], [[Lappalainen 2024#^c09]], [[Li 2026#^c17]], [[Pospisil 2024#^c20]], [[Turner 2021#^c06]], and the dataset differences above ([[Scheffer 2025#^c02]]).

**For it:** [[Tobin 2017#^c21]], [[Liu 2022#^c09]] (density, not count), [[Shiu 2024#^c56]] (a model result), [[Pospisil 2024#^c32]] on the dimensionality of dynamics.

## In the project

- A connection's strength is its count of contacts times the weight; the counts are the dataset's, unscaled ([[graph file format]]).
- MaleCNS has 1.9 times the input contacts per neuron of the FlyWire graph the weight was fitted on ([[plan]], section [[plan#8. Risks|8]]); what the sources give for the ratio, and what the model does at each, is in [[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]].
- [[limitations#^A1|limitation A1]], [[limitations#^B4|limitation B4]]; [[Q014 cause of runaway|Q014]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c07|c07]] *model*. A presynaptic spike raises the synaptic variable of the receiving neuron by the connection's weight times 0.275 mV.
- [[An 2026#^c09|c09]] *model*. A connection's weight is the number of synapses from one neuron to the other, multiplied by -1 if the sending neuron is predicted GABAergic or glutamatergic.
- [[An 2026#^c26|c26]] *model*. Half of the model's connections are single synapses, and they hold 14% of the synapse count; removing them leaves the sugar output unchanged.
- [[An 2026#^c27|c27]] *model*. Sugar output holds at 0.95 and 0.79 of the full model with edges of up to 5 and up to 10 synapses removed (14% and 6% of edges kept), then falls to 0.11, 0.09 and 0 at up to 20, 31 and 50.
- [[An 2026#^c28|c28]] *anatomy*. The synapses from the intermediates of the JON-F pathway onto aBN1 are 222 excitatory and 671 inhibitory, and the 671 are spread over 78 connections.
- [[An 2026#^c30|c30]] *anatomy*. Most first-hop connections of the four validated pathways are weak: 55% of those from sugar neurons to MN9, 68% from bitter neurons to MN9, 59% from JON-CE to aBN1 and 79% from JON-F to aBN1 have two synapses or fewer.
- [[An 2026#^c33|c33]] *model*. The sugar-evoked output on connectome version 783 has a lower plateau than on 630 (0.71 and 0.70 at up to 5 and 10 synapses removed, against 0.95 and 0.79) and falls at the same budget.
- [[An 2026#^c34|c34]] *interpretation*. Randomly placing the same strong edges, or giving the retained positions typical magnitudes (median 23), loses the sugar output; the author concludes that placement and strength are both needed.
- [[An 2026#^c35|c35]] *interpretation*. The sugar circuit survives removal of most weak edges because 21 sensory neurons converge on it and it has 286 intermediates.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c28|c28]] *anatomy*. Octopaminergic descending neurons of the VL and VMmd clusters make synapses inside the brain, onto mostly central interneurons, while VUMd neurons make few.
- [[Babski 2024#^c29|c29]] *observation*. Neurons of the same type and similar shape can receive quite different inputs: the two VUMd2 neurons receive highly different inputs, and VL1 and VL2 differ strikingly, whereas the two VUMd1 neurons share similar inputs.
- [[Babski 2024#^c30|c30]] *measurement*. The input partners of VL neurons are less than 2 % similar to those of the VMmd and VMlb neurons.
- [[Babski 2024#^c31|c31]] *measurement*. Both VL1 neurons receive about half of their input from ascending neurons, more than the other octopaminergic descending neurons.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c06|c06]] *model*. In the same teacher, the strength of each connection is proportional to its number of synapses.
- [[Beiran 2025#^c09|c09]] *model*. In the larval fly premotor-motor teacher, weights come from existing synapses, signed by transmitter identity where it is known, and normalised by the percent of input received by the receiving neuron.
- [[Beiran 2025#^c13|c13]] *model*. In the same teacher half of the weights are set to zero at random and are not trained (fraction p = 0.5), and the rest start as Gaussian draws.
- [[Beiran 2025#^c25|c25]] *model*. The predictive result held when Gaussian noise was added to the weights and spurious connections were added, the error rising smoothly with the noise.
- [[Beiran 2025#^c27|c27]] *interpretation*. A connectome gives the structure, the transmitter identities and a count-based or volume-based strength, but leaves unset the neuromodulatory environment, electrical synapses and the properties of single neurons and synapses.

### [[Berg 2025]]

The preprint of the MaleCNS article ([[Berg 2026]] is the published version). One adult male's central nervous system by FIB-SEM, compared with the female FlyWire brain counted from its newer synapse predictions (materialisation 783).

- [[Berg 2025#^c01|c01]] *measurement*. To compare with the female FlyWire brain, all male connection weights (synapse counts) were multiplied by 0.581, a factor from a principal component analysis of the systematic difference between the two datasets; there are more synapses in the male CNS.
    - qualifies [[Berg 2026#^c13]]

### [[Berg 2026]]

Adult male Drosophila melanogaster, 5 days old, one animal (sample Z0720-07m), whole CNS fixed and imaged by eFIB-SEM at 8 nm; synapses and transmitters predicted by networks; compared with the female FAFB/FlyWire brain (v783) and the hemibrain. Anatomy only: no physiology, no model.

- [[Berg 2026#^c01|c01]] *measurement*. The male CNS volume has 46 million presynapses connected to 312 million postsynapses, detected with a precision of 0.82 and a recall of 0.81.
- [[Berg 2026#^c02|c02]] *measurement*. Synapse prediction was validated on 114 cubes of 300 x 300 x 300 voxels spanning 81 regions, holding 2,303 annotated T-bars and 16,870 annotated postsynaptic partners.
- [[Berg 2026#^c03|c03]] *measurement*. Accuracy of synapse prediction varies between regions: it is generally above 0.8 recall for T-bars alone and 0.7 recall for synapses.
- [[Berg 2026#^c04|c04]] *observation*. In the lamina, recall of presynapse detection was initially poor, because some lamina presynapses have a morphology that was not in the training set; a separate T-bar detector was added there.
- [[Berg 2026#^c05|c05]] *definition*. Individual synapses were not proofread; only the neurons were.
- [[Berg 2026#^c06|c06]] *anatomy*. Detection is of presynaptic T-bars and of postsynaptic partners; the text names no other kind of synapse.
- [[Berg 2026#^c07|c07]] *measurement*. Of the synapses in the volume, 94% of presynapses and 42% of postsynapses belong to proofread neurons.
- [[Berg 2026#^c08|c08]] *measurement*. Of all predicted synaptic connections, 40.1% have a proofread neuron on both the presynaptic and the postsynaptic side.
- [[Berg 2026#^c09|c09]] *observation*. Connection completeness is approximately the product of presynaptic completeness and postsynaptic completeness.
- [[Berg 2026#^c10|c10]] *anatomy*. The proofread connectome has 124.2M synaptic connections in a graph of 25.6M edges between 166,483 neurons.
- [[Berg 2026#^c11|c11]] *anatomy*. Keeping only connections of at least 5 synapses leaves 6.24M edges between 165,536 neurons, of the 25.58M edges between 166,483 neurons.
- [[Berg 2026#^c12|c12]] *anatomy*. There are 84.6 million orphan fragments in the dataset not joined to a neuron, most with very few synapses; 5,207 have 100 or more synaptic partners.
- [[Berg 2026#^c13|c13]] *measurement*. To compare with the female FlyWire brain, male edge weights (synapse counts) were multiplied by 0.79, the slope of a principal-component fit to male against female weights of edges between isomorphic types; there are generally more synapses in the male CNS.
    - qualified by [[Berg 2025#^c01]]
- [[Berg 2026#^c14|c14]] *observation*. Synapse counts for the same connections differ systematically between datasets, and the male counts were scaled down to match the female before they were compared.
- [[Berg 2026#^c15|c15]] *interpretation*. The systematic difference in synapse counts between datasets is attributed mostly to technical reasons.
- [[Berg 2026#^c16|c16]] *measurement*. One connection, vpoEN to aSP10C_a, has 420 synapses in the male and 237 in the female, yet the difference is not significant (p = 0.55) once the variation between hemispheres is allowed for.
- [[Berg 2026#^c17|c17]] *interpretation*. Connectivity varies between individuals of the same sex, from both biological variability and technical noise in imaging, segmentation, proofreading and annotation.
- [[Berg 2026#^c18|c18]] *measurement*. Around 60% of single-synapse connections in one hemisphere are absent from another hemisphere, whether of the same brain or of another.
- [[Berg 2026#^c19|c19]] *measurement*. For an isomorphic edge in the male to have a 90% probability of being present in the female, it needs more than 10 synapses; in the other direction, more than 7.
- [[Berg 2026#^c20|c20]] *definition*. Edges weaker than 11 synapses in the male CNS (8 in FAFB/FlyWire) are treated as noise; this removes 80% of cross-matched connections but keeps about 90% of synapses.
- [[Berg 2026#^c21|c21]] *observation*. Of edges between two isomorphic cell types, 0.4% (12.9k) were flagged as significantly different between the sexes; most such differences were explained by segmentation issues or inconsistent cell type definitions across datasets.
- [[Berg 2026#^c22|c22]] *interpretation*. Edge-level statistics of connectivity are noisy and affected by artefacts of each dataset, so expert review of the neurons is needed for robust conclusions.
- [[Berg 2026#^c23|c23]] *definition*. Input normalization of a connection is the synapses from A to B divided by the total synapses received by B; output normalization divides by the total synapses given by A.
- [[Berg 2026#^c24|c24]] *model*. A probabilistic graph traversal from the sensory neurons treats a neuron as certain to be reached when its upstream neuron makes up 30% or more of its inputs, with a linear rise in probability below that.
- [[Berg 2026#^c39|c39]] *observation*. The cell type LHPV6q1 shows no wiring difference between male and female connectomes, although it is documented to differ between the sexes in electrophysiological properties including spontaneous firing rate.

### [[Borst 2025]]

A model, not an experiment. Five adjacent columns of the fly optic lobe, 65 cell types each, every cell a single-compartment conductance-based graded unit; wiring from the electron-microscopy connectome of Shinomiya 2019; fitted to calcium-imaging step responses of 13 cell types from Arenz 2017 and Drews 2020 (tethered flies, by those studies).

- [[Borst 2025#^c05|c05]] *model*. Connection strength is the number of synapses and its sign is that of the presynaptic cell's transmitter and the postsynaptic receptor; the same rule gives the connections between neighbouring columns.
- [[Borst 2025#^c08|c08]] *model*. Each cell type has an input gain, applied to all its input synapses, and an output gain, applied to all its output synapses, so the relative strengths set by synapse counts are kept.
- [[Borst 2025#^c47|c47]] *anatomy*. On average the 13 fitted cell types receive 67% of their synaptic input from cells within the group, photoreceptors included, and 33% from other optic-lobe neurons.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c08|c08]] *observation*. The imaged descending neurons responded in a spatially distinct way to the three command-like neurons and with different strength: DNp09 strongest, aDN2 slightly weaker, MDN weakest.
- [[Braun 2024#^c09|c09]] *anatomy*. In the female brain connectome, the command-like neurons DNp09, aDN2 and MDN have 32, 23 and 14 downstream descending neurons.
- [[Braun 2024#^c14|c14]] *model*. Between a pair of neurons the synapses of both directions are added, as positive numbers for excitatory and negative for inhibitory, and the number of synapses between two clusters is divided by the number of neurons in the receiving cluster.
- [[Braun 2024#^c15|c15]] *model*. Two neurons are counted as connected only if they share at least five synapses, the Codex default.
- [[Braun 2024#^c21|c21]] *observation*. Cluster 3 neurons of the right and the left hemisphere fall mostly into different clusters (3 and 9), because the two sides' connectivity differs, in bilateral symmetry and in the inputs from the posterior slope and lateral accessory lobe.

### [[Brezovec 2024]]

Female D. melanogaster, 3-4 days after eclosion, pan-neuronal GCaMP6f, head-fixed on an air-suspended ball in darkness, posterior head cuticle removed, saline at 30 °C, whole-brain two-photon volumes at 1.8 Hz for 30 min, 9 flies; calcium signal, not voltage.

- [[Brezovec 2024#^c23|c23]] *definition*. Connectivity between two regions of the connectome was defined as the number of pre-synapses of a neuron in one times its post-synapses in the other, summed over neurons and divided by the two regions' volumes.
- [[Brezovec 2024#^c24|c24]] *measurement*. Pairs of clusters 5 μm apart had an average normalised connection strength of 0.71 and pairs 100 μm apart 0.01.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c02|c02]] *anatomy*. Line5 labels about 56 cells per antennal lobe, all local neurons, and it includes all cells labelled by Lines 6 to 9.
- [[Chou 2010#^c03|c03]] *anatomy*. At least about 100 ipsilaterally projecting and about 100 bilaterally projecting local neurons per antennal lobe are labelled by the lines used; the ipsilateral ones have cell bodies in the lateral cluster and the bilateral ones in the cluster ventral to the lobe.
- [[Chou 2010#^c14|c14]] *anatomy*. Synaptotagmin-HA puncta, a marker of presynaptic terminals, lie throughout the processes of most local neurons, so a local neuron releases transmitter across its whole arbor without selecting glomeruli; some few-glomerular and bilateral local neurons are an exception and have a more selective distribution.
- [[Chou 2010#^c15|c15]] *measurement*. Among 1,532 scored local neurons, 1,489 project to the ipsilateral lobe only and 43 are bilateral; 847 distinct ipsilateral innervation patterns were found in the 1,489.
- [[Chou 2010#^c16|c16]] *observation*. Local neurons are distributed by how many glomeruli they enter; this number accounts for most of the variation in innervation patterns (principal component 1, 40 percent of variance), and local neurons are bimodal on component 2, a subcluster being mainly dumbbell cells that innervate the central lobe and skip the dorsal and ventral glomeruli.
- [[Chou 2010#^c19|c19]] *measurement*. Ipsilateral and contralateral innervation patterns of bilateral local neurons are significantly correlated (r = 0.46 ± 0.05 SEM, p < 0.01, 38 cells); the exceptions are cells with nearly pan-glomerular ipsilateral innervation.
- [[Chou 2010#^c20|c20]] *measurement*. Each Line6 local neuron innervates on average 51.1 of the 54 glomeruli (131 cells, SEM 0.22); some glomeruli are nearly always innervated and a subset, most often VA1d, is often missed.
- [[Chou 2010#^c21|c21]] *measurement*. The 161 patchy local neurons examined, from Lines 1, 3 and 5, innervate 161 different sets of glomeruli; each patchy cell takes about 13.1 ± 1.6 percent of the lobe volume (mean ± SD, 8 cells).

### [[Correig 2026]]

A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.

- [[Correig 2026#^c15|c15]] *model*. The input a neuron receives from a presynaptic neuron is taken to be proportional to the presynaptic activity and to the number of anatomical synapses between the two.

### [[Currier 2023]]

A review of the literature on the visual system of Drosophila melanogaster; no data of its own ("No data was generated as part of this manuscript"). Every statement is the review's account of work it cites; animal, sex, age, temperature and preparation are not given for any single result.

- [[Currier 2023#^c38|c38]] *anatomy*. R1 to R6 make strong synapses with L1, L2 and L3 and weaker ones with Lai and glia, through tetrad synapses in which one photoreceptor contacts four postsynaptic partners.
- [[Currier 2023#^c61|c61]] *anatomy*. The main postsynaptic partners of L1 are Mi1 and Tm3; of L2, Tm1, Tm2 and Tm4; of L3, Mi1, Mi9, Tm9 and Tm20.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c09|c09]] *anatomy*. Of the output synapses of the two RRNs, 15% are directly onto descending neurons and 85% onto intermediate neurons, of whose output 31% is onto descending neurons.
- [[Dallmann 2026#^c10|c10]] *anatomy*. In the public FlyWire release v783 one of the two RRNs lacked its contralateral branch and a fraction of its input synapses.
- [[Dallmann 2026#^c11|c11]] *model*. Connections of fewer than five synapses were left out of the connectome analyses, in FlyWire and in MANC.
- [[Dallmann 2026#^c12|c12]] *model*. The net excitation of a descending neuron from RRN was computed by normalising all synapse weights to input fractions, so that the inputs to each cell sum to 1, then multiplying the matrix by itself and adding it to the original matrix, giving a 2-hop effective connectivity.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c43|c43]] *anatomy*. The main GABAergic inputs to L1 and L2 are the neurons C2 and C3, by synapse counts and the article's transmitter calls.
- [[Davis 2020#^c55|c55]] *anatomy*. Dm9 is a major presynaptic and postsynaptic partner of both R7 and R8, and is the only identified R7 or R8 target with both properties; other known targets appear to form few or no feedback synapses onto them.
- [[Davis 2020#^c62|c62]] *anatomy*. L1 is the main input to both C2 and C3 cells, followed by the cholinergic L1 targets L5 and Mi1; the connections between L1 and C2 are strong and reciprocal.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c29|c29]] *observation*. GABAergic neurons have more input neurons and more downstream targets than cholinergic ones, are smaller by cable length, more local and less polarized.
- [[Eckstein 2024#^c30|c30]] *observation*. GABAergic connections show a greater synaptic count than cholinergic ones, and sit slightly closer to the target neuron's primary branch point.
- [[Eckstein 2024#^c32|c32]] *observation*. Cholinergic neurons often have large inhibitory inputs onto their axons (median excitation-inhibition balance of -0.16), while GABAergic neurons receive more excitatory than inhibitory drive onto their dendrites compared with cholinergic neurons.
- [[Eckstein 2024#^c34|c34]] *measurement*. Most presynapses are on the axon (median 76% in FlyWire, 70% in HemiBrain), but neurons place a large proportion of their output sites on their dendrites (median 23% and 30%).
- [[Eckstein 2024#^c35|c35]] *measurement*. Of the synaptic budget, axo-dendritic connections take 55% in FlyWire and 48% in HemiBrain, axo-axonic 22% and 20%, and dendro-dendritic 19% and 21%; putative inhibitory connections are two-thirds of the axo-axonic sub-budget.
- [[Eckstein 2024#^c39|c39]] *measurement*. Of automatically detected presynapses in FAFB-FlyWire, 32% were erroneous on human review of 4,306 sampled; the chosen cleft-score threshold removes about 13% of valid and about 60% of erroneous detections.
- [[Eckstein 2024#^c40|c40]] *measurement*. After filtering, the raw number of presynapses per neuron differs between datasets: median 202 in FAFB-FlyWire and median 386 in HemiBrain.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c05|c05]] *measurement*. A T4 dendrite carries on average 20.5 GluClα puncta (SD 4.98, n = 8 dendrites), against 23.0 glutamatergic input synapses from Mi9 per T4 cell in electron microscopy (SD 9.34, n = 20); the two do not differ (t-test, p = 0.37).
    - supported by [[Fendl 2020#^c06]]
- [[Fendl 2020#^c06|c06]] *interpretation*. The GluClα puncta are taken to be single postsynaptic receptor clusters, each at one Mi9 to T4 synapse.
    - supports [[Fendl 2020#^c05]]
- [[Fendl 2020#^c14|c14]] *measurement*. A T4 dendrite carries on average 40.4 Rdl puncta (SD 12.17, n = 18) and a T5 dendrite 42.2 (SD 8.88, n = 10), against 40.5 (SD 7.67) and 37.0 (SD 8.05) GABAergic input synapses per T4 and T5 cell in electron microscopy (n = 20 each); neither pair differs (t-test, p = 0.99 and p = 0.13).
- [[Fendl 2020#^c19|c19]] *measurement*. A T4 dendrite carries on average 92.67 Dα7 puncta (SD 18.67, n = 6) and a T5 dendrite 110.6 (SD 21.53, n = 5), against 86.45 (SD 14.37) and 160.50 (SD 26.93) cholinergic input synapses per T4 and T5 cell in electron microscopy (n = 20 each); the T4 pair does not differ (p = 0.46) and the T5 pair does (p = 2.1e-4, t-test).

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c10|c10]] *model*. The connections are stored as 25.6M neuron-pair connections, each with a signed 18-bit weight.
- [[FPGAFly 2026#^c14|c14]] *anatomy*. The largest fan-out of a neuron in the network is 11.2 thousand connections, and fan-out is heavy-tailed.

### [[Gao 2008]]

Drosophila melanogaster, sex, age and temperature of the anatomy not stated; light and serial-section electron microscopy of the medulla (672 sections of 60 nm), single-cell genetic labelling with ort-promoter drivers; no recording from any cell; behaviour by phototaxis in groups of flies (22 or 33 °C for shibire).

- [[Gao 2008#^c09|c09]] *anatomy*. Tm9 receives direct synaptic contacts from R8 and from L3.
- [[Gao 2008#^c10|c10]] *anatomy*. A Tm5 cell, resembling Tm5a, receives direct synaptic contacts from R7 and from L3.
- [[Gao 2008#^c11|c11]] *anatomy*. Tm2 receives synaptic contacts from L2 and L4 but not from R7 or R8, although it expresses Ort.
- [[Gao 2008#^c14|c14]] *definition*. A synapse's direction of transmission is read from the T-bar ribbon in the presynaptic element.
- [[Gao 2008#^c15|c15]] *anatomy*. Most R7 synapses are triads, and Dm8 supplies at least one of the three postsynaptic elements in essentially all R7 synapses.
- [[Gao 2008#^c16|c16]] *anatomy*. Dm8 supplies about 38% of the identified elements postsynaptic to R7 terminals: 18 of 47.
- [[Gao 2008#^c17|c17]] *measurement*. A single Dm8 cell overlaps 13 to 16 R7 terminals in stratum M6, 14.6 on average (SD 0.99, 15 cells).
- [[Gao 2008#^c18|c18]] *anatomy*. Dm8 processes tile stratum M6 with partial overlap, so that each R7 terminal is presynaptic to one or two Dm8 cells.
- [[Gao 2008#^c19|c19]] *anatomy*. Dm8 is presynaptic to Tm5 in stratum M6, and makes a few contacts onto a cell that resembles Tm9.
- [[Gao 2008#^c32|c32]] *observation*. A presynaptic marker, synaptotagmin-HA, was found in the lobula axon terminals of all Ort-expressing Tm neurons examined, and also in their dendrite-like processes in the medulla, especially strata M7 to M10.

### [[Garner 2024]]

Adult female D. melanogaster brain, FAFB electron-microscopy volume (FlyWire v783), both optic lobes (the left lamina is partly detached); calcium imaging of ER neurons in 7 to 9 day old females, blue 450 nm stimuli, 2-photon, head-fixed; no recording from a photoreceptor or an optic-lobe cell.

- [[Garner 2024#^c02|c02]] *anatomy*. The medulla has 782 Mi1 neurons on the left and 792 on the right in this brain.
    - qualified by [[Garner 2024#^c03]]
- [[Garner 2024#^c03|c03]] *anatomy*. A render of all Mi1 neurons of the right optic lobe is given as n = 796.
    - qualifies [[Garner 2024#^c02]]
- [[Garner 2024#^c14|c14]] *anatomy*. MeTu1 neurons receive their strongest input from Dm2 neurons that cover the whole visual field; on average 36 Dm2 neurons make 311 synapses onto one MeTu1 neuron.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c29|c29]] *model*. In the model, a unitary synaptic potential from a conductance at one dendritic branch decays to 10% of its size at the soma, and even a dendritic potential at the reversal potential gives a somatic potential only half the recorded unitary one.
- [[Gouwens 2009#^c30|c30]] *model*. A unitary connection from one olfactory receptor neuron to a projection neuron is best matched in the model by 25 equal conductances spread over 25 terminal dendritic branches, and the authors conclude a single axon spreads its release sites over many branches.
- [[Gouwens 2009#^c34|c34]] *interpretation*. With 25 dendritic events of about 15 mV each making a unitary EPSP, the model gives about 6 mV at the spike initiation zone; with rest at about −60 mV and a threshold at the zone near −40 mV (assumed), three nearly synchronous receptor neuron spikes would drive a projection neuron spike if unitary EPSPs summed linearly.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c25|c25]] *interpretation*. The differences between the model and the recordings could be due to selective synaptic delays or to the 15% of dendritic inputs from wide-field TmY15 and CT1 neurons that the model left out.

### [[Gruntman 2018]]

Female D. melanogaster, 1 to 2 days old, reared in constant light at 24 °C; in vivo whole-cell current-clamp recordings from T4 cell bodies (split-GAL4 SS02344 driving GFP), head-fixed, left side of the brain, green LED display; 17 cells. The model is a passive conductance-based T4 on an EM reconstruction (NEURON), fitted to the recordings.

- [[Gruntman 2018#^c25|c25]] *model*. The model T4 is a passive, conductance-based cell on an EM reconstruction, with 99 excitatory and 55 inhibitory graded synapses (154 in all) spread along the dendrite in 11 intervals, 9 excitatory and 5 inhibitory per interval.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c02|c02]] *model*. The model has 18,728 neurons and 344,861 synapses, an average of 36.8 synapses per neuron, with a fat-tailed distribution of synapses over neurons.
- [[Higuchi 2022#^c03|c03]] *model*. The number of output synapses of each neuron was set to about 10 to 100: each neuron's number of synapses was normalized into that range.
- [[Higuchi 2022#^c04|c04]] *model*. The existence and number of synapses between two neurons come from Peter's rule: more synapses where the output (axon) and input (dendrite) regions of two neurons are closer.
- [[Higuchi 2022#^c05|c05]] *model*. A synapse was allowed between compartments only up to a distance of 3.2 µm, chosen because the registration error of the standard brain is 1.1 µm on average (standard deviation 0.2 µm).

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c15|c15]] *measurement*. In paired recordings R5 spikes gave a response in the EPG neuron in a minority of control pairs (4 of 30) and in more after sleep deprivation (8 of 25).
- [[Ho 2022#^c21|c21]] *observation*. After sleep deprivation R5 neurons show more bouton-like puncta in single-cell dye fills, and a thicker ring; 12 h of recovery sleep reverses both.
- [[Ho 2022#^c22|c22]] *measurement*. The GRASP signal between R5 and EPG neurons, relative to a tdTomato label, is larger after sleep deprivation.

### [[Hoeller 2026]]

Connectome analysis, no recording. Male CNS connectome (male-cns:v1.0), right optic lobe, with the FlyWire female brain (v783b, left optic lobe) for one repeat. Eight visual-input cell types seeded a network model of information flow; its predictions were compared with published recordings (Table S2, not opened).

- [[Hoeller 2026#^c05|c05]] *observation*. Columnar neurons make more synapses near the equator of the eye, but the input-normalised counts are more even across columns.
- [[Hoeller 2026#^c07|c07]] *observation*. Large parts of both laminae, and with them many R1-R6 photoreceptors, are missing in the electron-microscopy dataset, and all lamina connectivity was left out of the analysis as less reliable.
- [[Hoeller 2026#^c08|c08]] *observation*. Some R7 and R8 cells are missing or incompletely reconstructed; synthetic cells were added for 130 R7 and 113 R8 cells in the right optic lobe.
- [[Hoeller 2026#^c09|c09]] *model*. Where an R7 or R8 cell was filled in, its connections between R7 and R8 were set to fixed synapse counts: 12 for R7 to R8 and 32 for R8 to R7.
- [[Hoeller 2026#^c10|c10]] *model*. The other connections of a filled-in R7 or R8 were predicted by lasso regression from the synapse counts of the target cells in the column, with R-squared between 0.5 and 0.9 on held-out columns.
- [[Hoeller 2026#^c11|c11]] *model*. Each connection's weight is its synapse count divided by the total postsynapses of the target cell.
- [[Hoeller 2026#^c16|c16]] *anatomy*. Individual Mi4 neurons have R8 input weights from 0.001 to 0.177, which place them in layer 2 or layer 1.
- [[Hoeller 2026#^c39|c39]] *observation*. The optic lobe dataset has about 53% average connection completion, with about 97% of presynaptic outputs and about 55% of postsynaptic inputs assigned to named neurons.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c19|c19]] *observation*. All five motoneurons share common synaptic input: paired recordings of two of them show highly similar patterns of postsynaptic potentials.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c11|c11]] *model*. All synapses between two classes of neurons are assumed to have the same strength, and the strengths and signs of these class-to-class connections are the free parameters of the model.
- [[Kakaria 2017#^c12|c12]] *model*. A model connection exists wherever an axonal arbor and a dendritic arbor overlap in one neuropil compartment, though the authors note that this is not necessarily a connection.
- [[Kakaria 2017#^c35|c35]] *interpretation*. The authors name three assumptions of the model that may not hold: the direction of information flow, that overlap means connection, and that a contact is a functional synapse.

### [[Karuppudurai 2014]]

Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.

- [[Karuppudurai 2014#^c01|c01]] *observation*. Single Dm8 neurons form clustered synaptic puncta with Tm5c in the centre of the Dm8 dendritic field, and only sparse puncta in the periphery.
- [[Karuppudurai 2014#^c02|c02]] *measurement*. The Dm8 dendritic field spans about 16 medulla columns, while the region with clustered synaptic puncta covers about one column.
- [[Karuppudurai 2014#^c03|c03]] *observation*. Most GRASP puncta between a single Dm8 and Tm5c neurons coincide with the active-zone marker of Dm8, and some active-zone puncta have no GRASP signal.
- [[Karuppudurai 2014#^c04|c04]] *interpretation*. Each Dm8 neuron has multiple synaptic contacts to one Tm5c neuron, or at most a few, in the centre of its dendritic field, and sparse contacts in the periphery.
- [[Karuppudurai 2014#^c05|c05]] *interpretation*. A Dm8 neuron receives input from about 16 R7 photoreceptors, and a single Tm5c is present in most medulla columns and receives retinotopic input from R8.
- [[Karuppudurai 2014#^c06|c06]] *interpretation*. Pooling 16 R7 inputs into one Tm5c could raise UV sensitivity up to 16-fold at some cost in spatial resolution.
- [[Karuppudurai 2014#^c18|c18]] *observation*. A GRASP signal is found at R8 terminals on Tm5c, and none at R7 terminals.
- [[Karuppudurai 2014#^c21|c21]] *interpretation*. Dm8 receives inhibitory histamine input from about 16 R7 photoreceptors and gives excitatory glutamate input to one Tm5c neuron, or at most a few.

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c03|c03]] *anatomy*. There are 17.4 DM4 olfactory receptor neurons per antenna (s.e.m. 0.9, 5 antennae).
- [[Kazama 2009#^c05|c05]] *observation*. The spontaneous synaptic current rate in a DM4 projection neuron is not substantially different from the mean ORN rate multiplied by the number of DM4 ORNs, as expected if every ORN contacts every PN.
- [[Kazama 2009#^c20|c20]] *measurement*. Between 96 and 99.6 per cent of the spontaneous synaptic currents of a projection neuron have a time-locked partner in another projection neuron of the same glomerulus: 99.6 per cent (s.e.m. 0.1) in DM4 (3 pairs, all on opposite sides) and 96.1 per cent in DM6 (2 pairs).
- [[Kazama 2009#^c21|c21]] *interpretation*. Each ORN axon is concluded to contact every projection neuron in its glomerulus.
- [[Kazama 2009#^c29|c29]] *model*. In the model the number of release sites differs from ORN axon to ORN axon (Gaussian, mean 51, standard deviation 11), and 22 ORN fibres were given to each projection neuron, the result not depending on that number.

### [[Kind 2021]]

Adult female Drosophila melanogaster, right optic lobe, FAFB serial-section electron microscopy volume (Zheng et al. 2018), manual reconstruction of seven seed columns (four central, three dorsal rim); light microscopy of split-GAL4 and rhodopsin-reporter lines for confirmation. Wiring only: no physiology, no voltages, no time courses.

- [[Kind 2021#^c01|c01]] *anatomy*. Over the seed columns (central and dorsal rim) 4043 synaptic connections from R7 and R8 were found, and 970 synaptic inputs to them.
- [[Kind 2021#^c02|c02]] *anatomy*. A central R7 has on average 297 presynapses (range 274 to 322) and a central R8 on average 380 (range 356 to 417).
- [[Kind 2021#^c03|c03]] *anatomy*. In the dorsal rim area an R7 has about as many presynapses as a central R7 (279 on average against 297), but an R8 has about 60% fewer (166 against 380).
- [[Kind 2021#^c04|c04]] *anatomy*. Many synapses of the inner photoreceptors lie not in the medulla but on the axon bundles between lamina and medulla: 14% of R7's and 12% of R8's output synapses, and 16% of R7's and 27% of R8's input synapses.
- [[Kind 2021#^c05|c05]] *anatomy*. The inner photoreceptors R7 and R8 of one ommatidium synapse onto each other: about 80% of the synaptic input to R8 from R7 was outside the medulla (mean 11.5 synapses per cell, range 9 to 17), and R8 gave R7 as many there (mean 10.3, range 5 to 13).
- [[Kind 2021#^c06|c06]] *anatomy*. Over the four central seed columns R8 cells made 160 synapses onto R7 cells and R7 cells made 58 onto R8 cells, so R7 receives much more from R8 than R8 from R7.
- [[Kind 2021#^c07|c07]] *anatomy*. Dm9 provided most of the synaptic input to R7 and R8 that did not come from other photoreceptors, 333 of 369 synapses (over 90%).
- [[Kind 2021#^c08|c08]] *anatomy*. Six Dm9 cells took 16% of all R7 and R8 output synapses and gave 57% of all synaptic input to the seed columns' photoreceptors; one Dm9 cell occupied the seed columns and had the bulk.
- [[Kind 2021#^c09|c09]] *anatomy*. The one Dm9 cell that occupied the seed columns received on average 92 synapses per seed column from R7 and R8 and gave 70 back; its input was biased to R8 (31% R7, 69% R8), its output was balanced (55% R7, 45% R8), and it contacted pale and yellow columns equally.
- [[Kind 2021#^c10|c10]] *anatomy*. Dm9 cells in the dorsal rim also gave strong feedback to R7-DRA and R8-DRA; the pattern between R7, R8 and Dm9 is the same in central and dorsal rim columns.
- [[Kind 2021#^c11|c11]] *anatomy*. Lamina cells L1 and L3 receive synapses from R7 and R8 in the medulla's distal layers and on the axons: 58% of the inner photoreceptor input to L1 and L3 was located in the optic chiasm.
- [[Kind 2021#^c12|c12]] *anatomy*. Of the lamina monopolar cells, L3 was the strongest target of R7 and R8, with 80% of its inner photoreceptor input outside the medulla, in central and dorsal rim columns alike.
- [[Kind 2021#^c13|c13]] *anatomy*. Over the four central seed columns L3 cells received 61 synapses from R7 and R8 (pale and yellow R7 19 and 17, pale and yellow R8 12 and 13), and L1 cells 38, mostly from pale R8 (21) and yellow R8 (14) with 3 from R7.
- [[Kind 2021#^c18|c18]] *anatomy*. The cell types Mi1, Mi4 and Mi9, columnar cells with a role in the ON motion pathway, receive significant input from R7 and R8.
- [[Kind 2021#^c19|c19]] *anatomy*. Over the four central seed columns Mi4 cells received 116 synapses, all from R8 (58 from pale and 58 from yellow R8), Mi1 cells 59, all from R8, and Mi9 cells 39.
- [[Kind 2021#^c20|c20]] *anatomy*. Mi9 cells have strong pale and yellow biases in their photoreceptor input: R7 input 3 pale to 9 yellow, R8 input 26 pale to 1 yellow; 68% of Mi9's input was from pale R8.
- [[Kind 2021#^c21|c21]] *anatomy*. In the dorsal rim, Mi1 and Mi9 receive markedly fewer synapses from R8-DRA than central Mi1 and Mi9 from R8, and Mi4 receives none (Mi1 3 per column on average, Mi9 4).
- [[Kind 2021#^c22|c22]] *anatomy*. The lamina centrifugal cells C2 and C3 also receive photoreceptor input: C2 cells receive 26 synapses from R7 and R8 (20 from R7) over the central seed columns and C3 cells 3, all from yellow R8.
- [[Kind 2021#^c23|c23]] *anatomy*. Lamina cells C2 and L3 also synapse back onto the inner photoreceptors, but very few synapses: C2 gave 5 to R7 and R8 and L3 gave 4 to pale R8.
- [[Kind 2021#^c24|c24]] *anatomy*. A cell with processes in the distal medulla and in the chiasm that matches the octopaminergic neuron OA-AL2i3 made 5 synapses onto R7 and R8, in one yellow column only; the text calls it one of the rare cell types that make synapses onto photoreceptors.
- [[Kind 2021#^c25|c25]] *anatomy*. The inner photoreceptors make infrequent synaptic contacts with glia as well as neurons.
- [[Kind 2021#^c26|c26]] *anatomy*. Of the cells with more than two synapses from the photoreceptors, 224 were identified to cell type and 16 to cell class (240 of 244); these 240 account for 94% (3803 of 4043) of the photoreceptors' output synapses.
- [[Kind 2021#^c27|c27]] *definition*. A pre-synapse was annotated wherever there was a T-bar on R7 or R8, and each had one annotated post-synaptic connection to every partner; synapse counts in the paper are numbers of these connections.
- [[Kind 2021#^c28|c28]] *definition*. A target cell is called selective for R7 or R8 (or pale or yellow) when more than 65% of its input is from that source.
- [[Kind 2021#^c29|c29]] *anatomy*. Dm8 cells are exclusively targets of R7 (no synapses from the seed column R8), and an individual R7 synapsed onto eight Dm8 cells on average (range 6 to 10).
- [[Kind 2021#^c30|c30]] *anatomy*. Dm8 cells receive their densest R7 input in their home column (23% to 26% of a yellow-home cell's R7 input and 52% of a pale-home cell's) and weaker input from pale and yellow R7 cells spread irregularly around it, not just the nearest columns.
- [[Kind 2021#^c31|c31]] *anatomy*. Dm11 was R7-selective (87% of its photoreceptor input from R7), covers about 9 columns, and two thirds of its seed-column input (44 of 63 synapses) was outside the medulla.
- [[Kind 2021#^c32|c32]] *anatomy*. Dm2 is a columnar cell of one to two columns that took 77% of its seed-column photoreceptor input from R8 and 81% from pale cells.
- [[Kind 2021#^c33|c33]] *anatomy*. Mi15 cells are R8-selective (91% of their seed-column input from R8) and 47% of their photoreceptor input was outside the medulla.
- [[Kind 2021#^c34|c34]] *anatomy*. Tm5a, Tm5b, Tm5c and Tm20 cells were all found and are highly connected with R7 and R8, with a mean of 35 seed-column photoreceptor inputs per cell for Tm20, 27 for Tm5a, 23 for Tm5c and 24 for Tm5b.
- [[Kind 2021#^c35|c35]] *anatomy*. Tm5a cells were innervated only by the R7 of their home yellow column, Tm5b by pale R7, Tm5c mostly by yellow R8, and Tm20, a columnar cell, selectively by R8.
- [[Kind 2021#^c36|c36]] *anatomy*. ML1, a cell with a dendrite over about 20 medulla columns and an axon to the deepest layer of the lobula and the central brain, gets input only from R8s, pale and yellow, on average 25 synapses per cell from the seed columns; about 45 ML1 cells per optic lobe.
- [[Kind 2021#^c37|c37]] *anatomy*. The seed columns' R7 cells gave 15% of their synapses to MeTu cells, which receive input only from R7 and project to the anterior optic tubercle; seven MeTu cells were found.
- [[Kind 2021#^c38|c38]] *anatomy*. Most synapses of R7 and R8 go to a few cell types: in the central columns, Dm9 (445), Dm8 (396), MeTu (175), R7 (160) and Tm5c and Tm20 (140 each) head the list of 2707 synapses on 211 cells.
- [[Kind 2021#^c39|c39]] *anatomy*. In the dorsal rim, R7-DRA and R8-DRA synapse onto each other as in the central columns: R7-DRA gave R8-DRA 13.7 synapses on average (4.9% of R7-DRA's output) and R8-DRA gave R7-DRA 36.0, with 48% and 15% of these outside the medulla.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c08|c08]] *model*. A connection's weight is proportional to its number of synapses, times a scale factor that stands for the strength of one synapse.
- [[Lappalainen 2024#^c09|c09]] *model*. The scale factor and the sign are the same for every pair of neurons with the same presynaptic and postsynaptic cell types, so the strength of one synapse varies between cell-type pairs but not within one.
- [[Lappalainen 2024#^c10|c10]] *model*. Five synapses from an Mi1 neuron to a T4 neuron are assumed to be exactly half as strong as ten synapses between another pair of the same two types.
- [[Lappalainen 2024#^c16|c16]] *model*. Synapse counts and signs were held fixed during training; the scale factor was trained and kept non-negative.
- [[Lappalainen 2024#^c23|c23]] *model*. The synapse count between two neurons is taken to be the same for all pairs with the same presynaptic and postsynaptic type and the same offset on the lattice, because the circuit is tiled periodically.
- [[Lappalainen 2024#^c24|c24]] *anatomy*. Half of the type-to-type connections in the derived connectome have fewer than 1.6 synapses and half have 1.6 up to hundreds.
- [[Lappalainen 2024#^c34|c34]] *model*. Accurate preferred contrast needs the connection signs to be known; with the signs given it does not need the synapse counts or strengths to be known.
- [[Lappalainen 2024#^c35|c35]] *model*. Direction selectivity (not the preferred direction) was predicted from cell connectivity alone, without synapse counts.
- [[Lappalainen 2024#^c39|c39]] *model*. In synthetic networks, when only which neurons connect is known, the median correlation with the true network falls from 0.85 at 10% connectivity to 0.38 at 80%; when a noisy estimate of connection strength is also known, it is above 0.9 at all connectivities.
- [[Lappalainen 2024#^c40|c40]] *interpretation*. Synapse counts give relative strengths between pairs of neurons of the same cell-type pair but not absolute strengths, so the fly model falls between the two synthetic cases.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c05|c05]] *model*. Every connection has its own learned strength: about 1.5 x 10^7 magnitudes, one for each synapse pair, are free parameters beside each neuron's time constant. Strength is not the number of contacts times one weight.
- [[Li 2026#^c17|c17]] *interpretation*. Individual synapse magnitudes are not separately identified by the fit; only relative weights are interpretable, and all fits come from one fly.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c01|c01]] *model*. The strength of a connection is taken to be the number of synapses from one neuron to the other; the authors call it a proxy.
- [[Lin 2024#^c02|c02]] *model*. Connections of fewer than five synapses were dropped for most analyses, which left 2.6 million connections out of 14.7 million with no threshold.
- [[Lin 2024#^c03|c03]] *interpretation*. Synapses were detected by an algorithm with a "non-negligible error rate", and not every synapse is attached to a neuron; the rate of attachment differs between brain regions.
- [[Lin 2024#^c04|c04]] *interpretation*. Some low-synapse connections may be spurious, but some probably persist across individuals; the authors say the fly brain is likely more strongly interconnected than their thresholded graph shows.
- [[Lin 2024#^c05|c05]] *measurement*. A connection in the thresholded graph has on average 12.6 synapses, and connection strengths run from 5 to 2358 synapses.
- [[Lin 2024#^c06|c06]] *observation*. Varying the synapse threshold did not substantially change the authors' network statistics (reciprocity, connection probability, clustering coefficient, connected components, sparsity).
- [[Lin 2024#^c07|c07]] *anatomy*. The snapshot used had 127,978 neurons and 2,613,129 thresholded connections; the later snapshot, with optic lobes completed, had 139,255 neurons and 2,701,601 thresholded connections.
- [[Lin 2024#^c20|c20]] *observation*. The strengths (synapse counts) of the two connections in an acetylcholine-GABA or acetylcholine-glutamate reciprocal pair are only weakly correlated; those of acetylcholine-acetylcholine pairs are uncorrelated.
- [[Lin 2024#^c21|c21]] *observation*. Reciprocal connections have more synapses on average than unidirectional ones, in the whole brain and in most neuropils; the protocerebral bridge, mushroom body calyces and bulbs are exceptions.
- [[Lin 2024#^c29|c29]] *model*. The information-flow model used to rank neurons by distance from sensory inputs ignores the sign of connections and takes the chance of a neuron joining the traversed set as rising linearly with the fraction of its synapses coming from neurons already in it.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c02|c02]] *measurement*. Of 135 PN-LHN type pairs with reliable physiology, 29 had uEPSPs reliably detected over multiple recordings and 106 showed no synaptic response and were counted as 0 mV.
- [[Liu 2022#^c04|c04]] *measurement*. Variability between the mean uEPSP amplitudes of different connection types was greater than between repeated recordings (different flies) of the same type (ANOVA, F = 8.8, p = 3.3 × 10^-13).
- [[Liu 2022#^c05|c05]] *interpretation*. Occasional differences between recordings of the same connection type in different flies may reflect fly-to-fly variability in synapse counts, long-term plasticity or neuromodulatory state.
- [[Liu 2022#^c06|c06]] *anatomy*. The number of synapses per connection in the hemibrain spans more than two orders of magnitude, and the surface areas of LHNs about one order of magnitude.
- [[Liu 2022#^c07|c07]] *anatomy*. The hemibrain annotates 100 PNs and 1,496 LHNs with 17,506 connections between them; most of the 149,600 PN-LHN pairs are not connected.
- [[Liu 2022#^c08|c08]] *observation*. Connections of the same PN-LHN type have similar synapse counts, and LHNs of the same type have similar surface areas, although there is some diversity.
- [[Liu 2022#^c09|c09]] *measurement*. Synapse density (synapse count divided by the surface area of the receiving LHN) predicts the average uEPSP amplitude of a connection across 135 PN-LHN pairs, r² = 0.77, p = 1.0 × 10^-43.
- [[Liu 2022#^c10|c10]] *measurement*. Excluding the axo-axonic VL2a to local5 connection, so that only dendritic connections are fitted, the correlation between synapse density and uEPSP amplitude rises to r² = 0.84.
- [[Liu 2022#^c11|c11]] *measurement*. The correlation between synapse density and uEPSP amplitude persists with fewer points: without the 5 strongest connections r² = 0.55, without the pairs of zero density and zero amplitude r² = 0.72, and without both sets r² = 0.42.
- [[Liu 2022#^c12|c12]] *observation*. One connection, VL2a PN onto local5 LHNs, had a smaller uEPSP than its high synapse density predicts, while VA6 PN onto the same local5 LHNs, with similar density, had a large one.
- [[Liu 2022#^c15|c15]] *measurement*. Points with uEPSP of 0 mV and synapse density 0 were 73 of 135 pairs (54%); points with a uEPSP and no synapses were 4 of 135 (2.9%).
- [[Liu 2022#^c16|c16]] *interpretation*. The authors take the points on the axes to be due to measurement limits and not to silent synapses or indirect connections.
- [[Liu 2022#^c18|c18]] *interpretation*. Synapse density and location both matter for the somatic uEPSP amplitude, but the role of location is not a simple linear function of distance.
- [[Liu 2022#^c32|c32]] *model*. A uEPSP in the model is made by opening the conductance at every synapse of the presynaptic PN at once, and single-synapse potentials (mEPSPs) by opening one.
- [[Liu 2022#^c35|c35]] *definition*. A hemibrain synapse annotation is one contact site; a connection is all the synapses between two neurons; connections consist of multiple contacts of fairly similar physical size.
- [[Liu 2022#^c36|c36]] *definition*. Synapse density is the ratio of synapse count to the surface area of the receiving neuron, with the area taken from the cylindrical approximation of each segment.
- [[Liu 2022#^c37|c37]] *model*. In the model LHN, with a spike threshold 15 mV above rest at the spike initiation zone (−40 mV), a strong dendritic input (0.03 synapses/μm²) driven at 100 Hz reaches threshold and a weaker one (0.0075 synapses/μm²) does not; only the strongest connections evoke spikes alone and weaker ones need coincident inputs.
- [[Liu 2022#^c40|c40]] *model*. The sequence of inputs matters to the model LHN: a spike on the axon followed by one on the dendrite gives a larger peak depolarization at the spike initiation zone than the opposite order.
- [[Liu 2022#^c45|c45]] *observation*. PN to Kenyon cell uEPSPs, from published recordings, were highly consistent with the PN-LHN relation between synapse density and amplitude, though modestly lower than predicted.
- [[Liu 2022#^c46|c46]] *interpretation*. The relationship between synapse density and uEPSP amplitude is broadly similar across cell classes (PN-LHN, ORN-PN, PN-KC), but short-term plasticity matters to it.

### [[Mansour 2026]]

Housefly (Musca domestica, not Drosophila), female, adult, age not stated; in vivo, head-fixed, sharp-electrode intracellular recording from R1-R6 photoreceptors and from L1-L3 lamina monopolar cells (mostly L1 or L2, not stained), at 25 ± 1 °C, with a 3° point light source on the cell's receptive field; a few comparison numbers for Drosophila Canton-S are from the authors' earlier work. A model of the photoreceptor to LMC circuit, with no free parameters, is checked against the recordings.

- [[Mansour 2026#^c43|c43]] *model*. In the model a single photoreceptor driving an LMC cannot transmit more information than the photoreceptor itself, and with tonic quantal release alone in one connection the background noise lowers the LMC's signal-to-noise ratio and prevents the jump to high frequency.

### [[Matsliah 2024]]

One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.

- [[Matsliah 2024#^c04|c04]] *observation*. The automatic synapse detector misses the output synapses of photoreceptors, so the connection from photoreceptors to other types is qualitative and not quantitative, and the input fractions of other connections may be affected.
- [[Matsliah 2024#^c09|c09]] *measurement*. The connection counts between the numerous types agree with an earlier reconstruction of seven medulla columns, with correlation 0.952 for the centre column and its six neighbours and 0.954 for the average of 100 columns and their neighbours.
- [[Matsliah 2024#^c10|c10]] *anatomy*. T1 cells lack output synapses; the few outgoing T1 synapses found in the data were taken as false positives and discarded.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c08|c08]] *model*. The size of a synaptic step is the number of synapses of the connection times a sign times 0.275 mV, the same weight for every synapse.
- [[Minnick 2026#^c10|c10]] *model*. Synapse counts are used as the strength of a connection on the assumption that they approximate synaptic contact area.
- [[Minnick 2026#^c15|c15]] *anatomy*. The network has 172,433 neurons, 11.75 million connections and 35.7 million synapses.
- [[Minnick 2026#^c19|c19]] *model*. About 160 synapses from a neuron onto itself would fire a neuron on its own in the model.
- [[Minnick 2026#^c33|c33]] *model*. Taste: sugar receptor neurons supply 7.6% of the proboscis motor neuron MN9's input synapses, and driving them fires MN9 at 1.9 Hz at 200 Hz drive and not at 100 Hz or below.
- [[Minnick 2026#^c34|c34]] *model*. Bitter receptor drive lowers MN9's response to sugar in the model (0.76 and 0.02 Hz at 100 and 200 Hz), although the bitter path onto MN9 is mostly excitatory at one hop.
- [[Minnick 2026#^c35|c35]] *model*. The giant fibre's output onto the tergotrochanteral motor neuron is 13 chemical synapses, 0.5% of that neuron's input, and the pathway does not conduct.
- [[Minnick 2026#^c38|c38]] *model*. Every pathway tested onto an identified neuron conducts at some drive if it supplies at least 2% of that neuron's input, and the seven supplying 0.03% or less do not.
- [[Minnick 2026#^c39|c39]] *model*. LC4 alone, supplying 2.2% of the giant fibre's input, is silent at 40 Hz drive and conducts from 80 Hz; LPLC2, supplying 6.5%, drives it at 44.7 Hz.
- [[Minnick 2026#^c40|c40]] *model*. Of the 15 pathways of known behavioural role, seven conduct, die under the shuffle and carry the sign measured in the animal; four fail.
- [[Minnick 2026#^c48|c48]] *model*. With the rewired network the mushroom body is silent under the same receptor drive (0.006 spikes per neuron, 2% active).

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c14|c14]] *interpretation*. T4/T5 still show ON responses at 2.5 µM picrotoxin when the responses of their main inputs Mi1 and Tm3 are gone, which the authors take to mean other neurons and a lack of local inhibition contribute to T4 responses.
- [[Molina-Obando 2019#^c42|c42]] *interpretation*. ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c26|c26]] *measurement*. Lamina cells and inner photoreceptors are undercounted in the volume: an estimated 2,777 lamina cells and 459 R7 and R8 photoreceptors are missing.
- [[Nern 2025#^c30|c30]] *measurement*. About 600 unresolved bodies are R7 or R8 photoreceptors that were too incomplete or in columns that could not be called pale or yellow.
- [[Nern 2025#^c34|c34]] *observation*. The lamina is the least complete neuropil of the optic lobe: the volume contains part of it, with stair-step edges, and the photoreceptor axons were hard to segment.
- [[Nern 2025#^c35|c35]] *measurement*. Across the dataset 52.7 per cent of connections have both the presynaptic and the postsynaptic partner in a traced neuron (54.2 per cent without the lamina).
- [[Nern 2025#^c36|c36]] *definition*. A connection is a presynapse paired with a postsynapse on another body, and presynapses are counted as T-bars.
- [[Nern 2025#^c37|c37]] *measurement*. About 97 per cent of outputs through presynapses are assigned to a named neuron, against about 55 per cent of postsynapses.
- [[Nern 2025#^c38|c38]] *measurement*. In the optic lobe the ratio of presynapses to postsynapses is about 1 to 6, kept across most layers.
- [[Nern 2025#^c39|c39]] *measurement*. Neurons predicted to release GABA take part in about 13 per cent fewer connections per presynapse than glutamatergic or cholinergic ones.
- [[Nern 2025#^c49|c49]] *measurement*. Most connections between optic lobe cells lie in the neuropils, but many lie in the chiasms: about 60 per cent of C2 to Mi15 connections are in the outer chiasm and about 30 per cent of Am1 to Tm3 connections in the inner chiasm.
- [[Nern 2025#^c51|c51]] *interpretation*. The need for fast, high-resolution motion signals may be why the motion pathway has so many cells and synapses.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c07|c07]] *model*. The weight of a connection is the sign of the sending neuron's transmitter, times a trained non-negative strength, times the natural logarithm of the average synapse count between the two cell types.
- [[Ozdil 2026#^c08|c08]] *model*. The strength starts at 0.1 divided by the log synapse count, so that each connection's weight starts at 0.1 times its sign, whatever its count.
- [[Ozdil 2026#^c16|c16]] *model*. Networks with the connection counts symmetrised to the larger of each left-right pair, or shuffled in their targets, had the smallest test errors; the network with the smaller count of each pair did worst; the unsymmetrised connectome was in between.
- [[Ozdil 2026#^c17|c17]] *anatomy*. The left and right brain hemispheres differ in synapse counts for neurons that are paired, which the authors attribute to biological variability and to imperfections of the dataset.
- [[Ozdil 2026#^c18|c18]] *anatomy*. The antennal grooming network has 827 neurons and 2195 connected pairs, a sparsity of 0.3%.
- [[Ozdil 2026#^c19|c19]] *anatomy*. By the predicted transmitter, about 77% of the neurons of the network are excitatory but they give about 55% of its synapses, so inhibitory neurons give more synapses each.

### [[Pool 2014]]

Adult female D. melanogaster, 3 to 5 days old for recording, live fly with the brain exposed at the suboesophageal zone; loose-patch (cell-attached) extracellular recording of DSOG1 neurons identified by GFP, temperature of the recording not stated. Behaviour by silencing (Kir2.1, TNT, shibire-ts) and activating (dTRPA1) the neurons.

- [[Pool 2014#^c15|c15]] *anatomy*. DSOG1 does not contact the feeding motor neurons E49 or MN11 directly, so its inhibition works through circuits upstream of them.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c01|c01]] *model*. The connectome matrix has, for each pair of neurons, the number of synapses from the sending to the receiving neuron times a sign, and any connection of fewer than five synapses is set to zero.
- [[Pospisil 2024#^c07|c07]] *model*. The prior on each weight is a Gaussian with mean proportional to the signed synapse count and variance equal to the absolute value of the mean plus a small constant, so that weights of neurons with no known synapse are held near zero and the weights of connected neurons are only weakly held to the scaled count.
- [[Pospisil 2024#^c08|c08]] *interpretation*. The linear estimate of a connection's effect "may have a weak relationship with the connectome" and "will probably depend on the state of the nervous system".
- [[Pospisil 2024#^c09|c09]] *model*. In the whole-brain dynamics analysis the weight matrix is the scaled, signed synaptic count matrix, and activity follows a linear recurrent rule, each step the matrix times the last.
- [[Pospisil 2024#^c19|c19]] *model*. In the toy conductance model, when the average voltages of neurons are similar the linear effect between neurons is close to proportional to the conductance (r² = 0.87); when the average voltages differ widely the two are not proportional.
- [[Pospisil 2024#^c20|c20]] *interpretation*. The best linear account of the nonlinear dynamics is proportional to the connectome only in a narrow set of situations; differences in voltage, reversal potential, conductance and membrane time constant between neurons can all break the proportionality.
- [[Pospisil 2024#^c23|c23]] *model*. Replacing the counts with a saturating function (tanh) of them, scaled by the largest count, degraded the dominant circuits of the matrix gradually, and early circuits were quite robust to noise added to the counts and later ones less so.
- [[Pospisil 2024#^c32|c32]] *model*. With every connection set to its sign alone (+1, 0 or -1) the dimensionality of the matrix's dynamics was similar to that with the counts.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c28|c28]] *model*. Model result: with the same depression rule, iLNs fed ORN input of differing and asynchronous rates depressed more than ePNs fed uniform input; matching the average input rate removed the difference, and raising onset asynchrony at equal rates greatly increased the depression.
- [[Rozenfeld 2019#^c29|c29]] *anatomy*. Model assumption stated about wiring: each ePN is usually uniglomerular and receives input from all or most ORNs of one class, while iLNs are multiglomerular and sample fewer ORNs of the same class, so ePNs receive a more homogeneous input.

### [[Scheffer 2025]]

Comparison of published raw synapse counts (not new measurements on animals) of the adult Drosophila EM reconstructions FAFB, FAFB2, hemibrain, MANC, male CNS, BANC, FANC and small optic-lobe samples; female and male, 1 to 7 days old; serial-section TEM against FIB-SEM; counts corrected to "human-visible" synapses with each data set's published recall and precision.

- [[Scheffer 2025#^c01|c01]] *measurement*. Isotropic FIB-SEM reconstructions show more human-visible synapses than microtome-sliced (SS-TEM) reconstructions of the same kind of volume, typically by more than 40%.
    - qualified by [[Scheffer 2025#^c19]]
- [[Scheffer 2025#^c02|c02]] *measurement*. Across the pairs of large reconstructions in which both imaging methods were used, the ratio of estimated human-visible synapse counts (FIB-SEM over SS-TEM) ran from 0.89 to 1.95, with a mean of 1.44 and a geometric mean of 1.49.
- [[Scheffer 2025#^c03|c03]] *measurement*. Over the compartments in common, the male CNS has 1.49 times the estimated human-visible synapses of FAFB2 (the new synapse set), with individual compartments scattered about that value.
- [[Scheffer 2025#^c04|c04]] *measurement*. Table 4 gives the ratio of estimated human-visible synapse counts over common compartments as 1.26 for FAFB (original synapses) against the male CNS, and 1.34 for the hemibrain (internal compartments) against the male CNS.
- [[Scheffer 2025#^c05|c05]] *measurement*. Flies of the hemibrain, male CNS and MANC data sets, raised and prepared identically by the same researcher, differ in synapse count by up to 30%.
- [[Scheffer 2025#^c06|c06]] *anatomy*. The number of Mi1 cells differs by about 12% between samples: 1580 in FAFB (both sides), 1773 in the male CNS (both sides) and 1654 in BANC (twice the 827 of one proofread side).
- [[Scheffer 2025#^c07|c07]] *measurement*. The estimated human-visible output synapse count of Mi1 cells is much higher in the male CNS (FIB-SEM) than in FAFB (SS-TEM) and FAFB2: the histograms in Figure 4 peak at about 2300 (FAFB2), 2500 (FAFB) and 3300 (CNS) estimated PSDs per cell.
- [[Scheffer 2025#^c08|c08]] *measurement*. Seven fully reconstructed Mi1 cells of the female FIB19 sample have 3398 plus or minus 256 estimated human-visible PSDs, and their counts are identical, within the limits of that small sample, to those of the 1773 Mi1 cells of the male CNS.
    - supported by [[Scheffer 2025#^c09]]
- [[Scheffer 2025#^c09|c09]] *interpretation*. Mi1 is not sexually dimorphic in synapse count, so the difference between FAFB and the male CNS cannot be put down to sex.
    - supports [[Scheffer 2025#^c08]]
- [[Scheffer 2025#^c10|c10]] *measurement*. Where one optic-lobe column was reconstructed by SS-TEM (1C) and seven by FIB-SEM (7C) from samples prepared identically, the FIB-SEM reconstruction showed roughly 1.5 times more synapses.
- [[Scheffer 2025#^c11|c11]] *definition*. The number of human-visible synapses is estimated as the number detected times precision over recall, where recall is the fraction of all human-visible synapses the software finds and precision the fraction of found synapses that are real, both measured on subvolumes annotated by humans.
- [[Scheffer 2025#^c12|c12]] *measurement*. The first synapse set for FAFB has 130.1 million detected synapses with recall 0.65 and precision 0.95, giving 190.1 million estimated human-visible synapses; the second set (FAFB2) has 187.9 million detected, recall 0.95, precision 0.82, giving 162.2 million.
- [[Scheffer 2025#^c13|c13]] *measurement*. The hemibrain (64.1 million detected), MANC (74.5 million) and male CNS (311.8 million) synapse sets are each given recall 0.80 and precision 0.80, so their detected and estimated human-visible counts are equal.
- [[Scheffer 2025#^c14|c14]] *measurement*. The FANC set has 45.1 million detected synapses (recall 0.73, precision 0.71, 43.9 million human-visible) and the BANC set 213.8 million (recall 0.95, precision 0.68, 153.0 million human-visible).
- [[Scheffer 2025#^c15|c15]] *observation*. The two FAFB synapse sets, run on the same images, differ by 46% in detected synapses but are much closer after the human-visible estimate, except for a few small compartments such as OCG and LA.
- [[Scheffer 2025#^c16|c16]] *measurement*. Over all Mi1 cells, the mean number of synapses from two detection algorithms on the same FAFB images differs by 34% in raw detected counts and by 8% in estimated human-visible counts.
- [[Scheffer 2025#^c17|c17]] *measurement*. Synapse counts are divided into three equal-area bands by angle between the pre-to-post vector and the cutting plane; in the ellipsoid body, FIB-SEM (hemibrain) gives 35%, 35% and 30% of 729298 synapses in the three bands, nearly isotropic.
- [[Scheffer 2025#^c18|c18]] *measurement*. In the ellipsoid body of FAFB (SS-TEM) 78%, 19% and 2.3% of 447892 detected synapses fall in the three angle bands, strongly concentrated in the cutting plane. The human-made ground truth used to train the FAFB detector gives 71.5%, 18.7% and 9.9%.
- [[Scheffer 2025#^c19|c19]] *interpretation*. Synapses are found less often perpendicular to the cutting plane in SS-TEM data, and this is the explanation preferred for the lower counts in SS-TEM reconstructions.
    - qualifies [[Scheffer 2025#^c01]]
- [[Scheffer 2025#^c20|c20]] *interpretation*. Sample size differences, measured with 2 micron cubes touched by synapses and CT-calibrated voxel sizes, are not enough to account for the differences in synapse count.
- [[Scheffer 2025#^c21|c21]] *interpretation*. The additional PSDs found with FIB-SEM are judged real and not machine-learning artefacts: they correlate with synapses already known, and in the hemibrain the nearest mitochondrion is closer and bigger as the putative PSD count rises.
- [[Scheffer 2025#^c22|c22]] *anatomy*. In FIB-SEM reconstructions one presynaptic T-bar is explicitly linked to several postsynaptic densities (PSDs), the number being its fanout; in FAFB each PSD is linked to its own point in the presynaptic neurite and the T-bars are not identified.
- [[Scheffer 2025#^c23|c23]] *interpretation*. The missing synapses of each method appear to be randomly selected from all synapses, so sufficiently strong paths in one reconstruction almost always appear in another, although their absolute strength is unknown.
- [[Scheffer 2025#^c24|c24]] *measurement*. The completion rate (share of synapses with both sides in proofread neurons) is 41.90% for FAFB, 40.95% for FAFB2, 35.25% for the hemibrain, 40.10% for the male CNS, 44.43% for MANC and 13.67% for BANC (16.02% for BANC without the optic lobes).
- [[Scheffer 2025#^c25|c25]] *model*. Model of reporting a connection: the visibility of each synapse is independent, giving a binomial distribution of reported counts; the best data set is assumed to find only 0.9 of all synapses (an arbitrary factor); a connection is built of N independent fragments (N from 1 to 5, mostly shown for N = 2) with a constant number of synapses each; and the completion rates of Table 6 give the chance each fragment is connected.
- [[Scheffer 2025#^c26|c26]] *model*. By that model a connection with 20 true synapses is seen at all in 48.69% of cases in BANC, 91.51% in FAFB, 95.31% in the hemibrain, 97.46% in the male CNS and 98.48% in MANC.
- [[Scheffer 2025#^c27|c27]] *model*. By that model a connection with 20 true synapses is reported as strong (5 or more synapses) in 1.90% of cases in BANC, 33.45% in FAFB, 48.52% in the hemibrain, 62.11% in the male CNS and 70.55% in MANC.
- [[Scheffer 2025#^c28|c28]] *interpretation*. Reconstructions with completion rates much below 40% are, by that model, quite likely to miss connections of biological strength 20 to 50 synapses.
- [[Scheffer 2025#^c29|c29]] *interpretation*. Differences in rearing between the FAFB and CNS flies (sex, light schedule, temperature, food, age) are all known to affect connectivity, but the author argues the temperature difference predicts more synapses in FAFB than in the CNS, the opposite of what is observed.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c15|c15]] *model*. The inflow to a population is the sum over sources of indegree times synaptic efficacy times rate, so a connection's strength is its count of connections times one efficacy.
- [[Schuecker 2017#^c16|c16]] *definition*. An area's indegree from a source area is defined as the number of synapses between them divided by the number of neurons in the receiving area.
- [[Schuecker 2017#^c29|c29]] *model*. To do this the average total indegrees were changed by 11.3%, and 35 of 603 inter-area connections were removed.
- [[Schuecker 2017#^c36|c36]] *measurement*. The size of the changes to the structure is within the spread between individuals: the inter-individual standard deviation of the logarithmic FLN is 2.17 against an average modification of 1.34; intra-areal connection probabilities vary by 30% across experiments and were modified by 9%.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c01|c01]] *anatomy*. The 15 sugar-taste second-order neurons that were traced by hand receive 21% of the synaptic outputs of the 17 candidate sugar GRNs.
- [[Shiu 2022#^c02|c02]] *observation*. The number of synapses per second-order target of the sugar GRNs falls off with a very long tail, which the authors put down in part to small neural fragments that are hard to reconstruct.
- [[Shiu 2022#^c03|c03]] *definition*. In the manual FAFB reconstruction a chemical synapse was called when at least three of its four elements were seen: a T-bar, a postsynaptic density, synaptic vesicles and a synaptic cleft.
- [[Shiu 2022#^c04|c04]] *definition*. In the Flywire (automatic) synapse table, synapses of "fairly high confidence" were taken as those with a cleft score of 100 or more.
- [[Shiu 2022#^c05|c05]] *anatomy*. The premotor neurons of the feeding circuit supply about 13% of the synaptic input onto the proboscis motor neuron MN9.
- [[Shiu 2022#^c07|c07]] *anatomy*. The bitter-taste second-order neuron Scapula receives over 150 synapses from bitter GRNs and synapses directly onto two premotor neurons, Roundup and Rounddown, but not onto second- or third-order appetitive taste neurons.
- [[Shiu 2022#^c13|c13]] *observation*. The second-order neurons Usnea and Phantom responded to water taste (Usnea only to water; Phantom equally to water and sugar), although they are connected to candidate sugar GRNs.
- [[Shiu 2022#^c14|c14]] *anatomy*. The second-order neurons that receive input from sugar GRNs also receive input from candidate water and high-salt GRNs, but not from candidate bitter or low-salt GRNs.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c18|c18]] *model*. A connection's weight is the FlyWire synaptic connectivity weight, times +1 if the sending neuron is excitatory or -1 if inhibitory, times W_syn. So strength is proportional to the count of synapses.
- [[Shiu 2024#^c48|c48]] *interpretation*. The accuracy of the model is limited by the accuracy of the synapse detection and the transmitter predictions.
- [[Shiu 2024#^c56|c56]] *observation*. Shuffling the connectivity weights, keeping their distribution, abolished MN9 activation: the true connectome activated MN9 in 100 percent of simulations with sugar neurons at 100 Hz, shuffled ones in 1 of 100.
- [[Shiu 2024#^c76|c76]] *observation*. The model predicts that JO-CE neurons drive aBN1 and JO-F neurons do not, despite 78 synapses onto it; calcium imaging in the fly agreed.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c04|c04]] *anatomy*. The two CB0041 cells are strongly connected to each other: 59 synapses from left to right and 43 from right to left.
- [[Tastekin 2025#^c13|c13]] *definition*. A neuron's synaptic weight is the number of synapses between a pair in FlyWire v783 as counted with a cleft threshold of 50; partners with fewer than two synapses were left out of the analysis.
- [[Tastekin 2025#^c14|c14]] *anatomy*. One cell type receives 8% (219 of 2678) of its total inputs from CB0041, and another 2.8% (184 of 6490).
- [[Tastekin 2025#^c15|c15]] *anatomy*. The tpGRN types were found to number 37 per hemisphere in the FlyWire brain, against 42 ± 4 per labial palp by light and transmission electron microscopy.
- [[Tastekin 2025#^c16|c16]] *anatomy*. The number of claw taste-peg gustatory neurons is higher in females than in males, by an accompanying study of the male CNS.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c06|c06]] *definition*. All the synapses between one presynaptic cell and one postsynaptic cell are counted as a unitary connection, and most such connections were made of several synapses, each a separate contact with its own presynaptic specialization.
- [[Tobin 2017#^c07|c07]] *anatomy*. One presynaptic T-bar of an ORN usually faces more than one postsynaptic profile, often one PN profile and one or two profiles of other cells; the size of a T-bar goes with the number of profiles it faces.
- [[Tobin 2017#^c01|c01]] *anatomy*. An ORN to PN connection in glomerulus DM6 had about 23 synapses on average.
- [[Tobin 2017#^c02|c02]] *anatomy*. A PN to PN connection in DM6 had about 11 synapses on average; ORN to ORN and PN to ORN connections typically had one or two.
- [[Tobin 2017#^c08|c08]] *anatomy*. The number of synapses an ORN makes onto one PN varies widely among ORNs of one antenna: one left PN received 10 synapses from one ipsilateral ORN and 36 from another.
- [[Tobin 2017#^c09|c09]] *measurement*. Each ORN's share of the ORN synapses a PN receives has a coefficient of variation of 0.31 across connections.
- [[Tobin 2017#^c10|c10]] *observation*. The number of synapses of a connection goes with how much of the ORN axon lies close to the PN dendrite (Pearson's r 0.67 to 0.74 for each PN).
- [[Tobin 2017#^c11|c11]] *anatomy*. PNs received more synapses from ipsilateral ORNs than from contralateral ORNs: 35% more per connection.
- [[Tobin 2017#^c12|c12]] *anatomy*. The number of ORN synapses received by a PN was 53% higher on the side with two PNs than on the side with three, while the total number of ORN to PN synapses was similar on the two sides.
- [[Tobin 2017#^c13|c13]] *observation*. The number of PNs in glomerulus DM6 varies between flies and between the two sides of one brain: usually three, sometimes two or four.
- [[Tobin 2017#^c14|c14]] *measurement*. Synapse-count correlation between PNs of the same glomerulus holds only on the same side of the brain: 7 of 8 same-side pairs correlated (r 0.44 to 0.78), none of the 12 pairs across the midline (r from −0.21 to 0.34).
- [[Tobin 2017#^c15|c15]] *measurement*. The percentage of profiles presynaptic to PNs that could not be joined to any neuron ("orphans") was 6.8 ± 1.5% (mean ± SEM), 4.4% for the left glomerulus and 10.4% for the right.
- [[Tobin 2017#^c16|c16]] *anatomy*. Most of the PN's input synapses (about 75%) come from ORNs and about 20% from multiglomerular neurons.
- [[Tobin 2017#^c17|c17]] *anatomy*. Almost all (about 90%) of the output synapses of PNs within DM6 go to multiglomerular neurons.
- [[Tobin 2017#^c18|c18]] *anatomy*. ORNs delivered about one-third of their output synapses to PNs and most of the rest to multiglomerular neurons.
- [[Tobin 2017#^c21|c21]] *model*. In a model with the same conductance at every synapse, the voltage at the PN's cell body for a spike in one ORN (the unitary EPSP) rose in step with the number of synapses of the connection: Pearson's r from 0.993 to 0.999 for each PN.
    - supported by [[Tobin 2017#^c24]]
- [[Tobin 2017#^c22|c22]] *model*. In the models, the unitary EPSPs of different ORNs onto the same PN ranged from 1.6 to 10 mV, so that the strongest ORNs outweigh the weakest by almost ten times.
- [[Tobin 2017#^c26|c26]] *model*. In the models a miniature EPSP at the soma was much smaller for the right PNs than for the left, but the unitary EPSP was almost the same on both sides, because the right PNs had more synapses a connection.
- [[Tobin 2017#^c27|c27]] *interpretation*. The differences in synapse number between the two sides are said to balance the differences in dendrite size, so that the response to one ORN spike is the same; whether this is homeostasis or a fixed allocation of synapses is not known.
- [[Tobin 2017#^c28|c28]] *interpretation*. The strength of a connection is said to depend on three things: the conductance of each synapse, the number of synapses, and the filtering by the dendrite. The text concludes that the number of synapses is the dominant one for the difference between ipsilateral and contralateral connections.
- [[Tobin 2017#^c29|c29]] *model*. In the models, ipsilateral unitary EPSPs were 27% stronger on average than contralateral ones, and there was no ipsilateral to contralateral difference in the miniature EPSP at the soma.
- [[Tobin 2017#^c30|c30]] *measurement*. The mean T-bar volume and the mean postsynaptic contact area of a connection were not correlated with the number of synapses of that connection; averaged over a connection, they vary far less than over single synapses.
- [[Tobin 2017#^c37|c37]] *interpretation*. A spike of an ORN is said to cause a quantal count of release that the average number of synapses (23) matches in earlier quantal analysis.
- [[Tobin 2017#^c40|c40]] *model*. In the simulations a classifier on the time-averaged PN voltage detected an increase of one spike over 12 in 200 ms poorly, and did markedly better when synapses were reassigned so that every ORN had equal counts.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c01|c01]] *observation*. The hemibrain connectome holds no information on neuromodulators, the sign of each synapse or electrical synapses.
- [[Turner 2021#^c03|c03]] *measurement*. The correlation of resting activity between two regions rises with the number of cells that connect them: Pearson r=0.74 between the functional correlation and the log-transformed cell count connectivity, over the 37 regions.
- [[Turner 2021#^c06|c06]] *measurement*. Connectivity metrics that include the number of synapses (T-bar count, weighted synapse count) predict the correlation of resting activity between regions no better than the cell count alone.
- [[Turner 2021#^c07|c07]] *measurement*. Across regions, synapse count connectivity is highly correlated with cell count connectivity (r=0.86), and the T-bar connectivity matrix is very similar to the cell count matrix (r=0.86).
- [[Turner 2021#^c10|c10]] *observation*. Connectome reconstruction completeness was unrelated to functional connectivity, and incompleteness did not lower cell count connectivity.
- [[Turner 2021#^c12|c12]] *measurement*. The outgoing connection strengths from every region follow a log-normal distribution, by cell count and by T-bar count, so that they span several orders of magnitude.
- [[Turner 2021#^c18|c18]] *interpretation*. The authors conclude that synapse-level connectivity does not much constrain functional connectivity at the mesoscale, though synapse count matters for smaller, functionally defined circuits.

### [[Weckstrom 2010]]

Blowfly (Calliphora vicina), intact restrained animals; sex, age, temperature not stated. Intracellular and extracellular recording (single-electrode current clamp and voltage clamp) from photoreceptor somata and axon terminals and from large monopolar cells (LMCs) L1 to L3, with a 555 nm LED stimulus of 0.8 degrees; light in photons absorbed per R1-6 photoreceptor per second. Potentials are relative to the retinal extracellular space unless the claim says the body cavity.

- [[Weckstrom 2010#^c04|c04]] *anatomy*. The ring of axon terminals of R1 to R6 forms about 1300 tetradic output synapses in a cartridge, with the LMCs L1, L2 and L3 as postsynaptic elements; R7 and R8, L4, L5, T1, C2 and the lamina amacrine cells are the smaller elements of the cartridge.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c07|c07]] *measurement*. Of 74 dual recordings from a PN and a krasavietz LN, 37 showed an excitatory LN-to-PN connection, 17 an inhibitory one, and the rest none.
- [[Yaksi 2010#^c13|c13]] *interpretation*. Each eLN is connected to most or all PNs.
- [[Yaksi 2010#^c30|c30]] *observation*. In every eLN-PN pair, stimulating the PN depolarised the eLN.
- [[Yaksi 2010#^c73|c73]] *anatomy*. Each eLN extends its neurites into most or all glomeruli.
- [[Yaksi 2010#^c74|c74]] *measurement*. The probability of finding a connection from a randomly chosen PN onto an eLN was 100%.
