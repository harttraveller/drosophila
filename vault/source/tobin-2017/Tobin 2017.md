---
kind: source
key: tobin-2017
title: "Wiring variations that enable and constrain neural computation in a sensory microcircuit"
authors: Tobin WF, Wilson RI, Lee W-CA
year: 2017
journal: eLife 6:e24838
doi: 10.7554/eLife.24838
stage: partial
text: paper/PMC5440167.md
conditions: Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.
read: 2026-11-20, for the model's footing; the abstract, introduction, results, discussion, methods and the figure legends of the transcription, and the reviewers' letters only by search for the matter; from the publisher's XML.
---
One adult female fly brain was reconstructed by serial-section electron microscopy, every olfactory receptor neuron (ORN) axon and every projection neuron (PN) of glomerulus DM6 on each side, with each synapse marked. The number of synapses of each ORN to PN connection was counted, and passive models of the five PNs, with measured membrane constants, turned the counts into voltage responses to an ORN spike.

Read here for what it gives on how the count of synapses goes with the strength of a connection, how counts differ between cells and sides, and the constants and assumptions of its compartmental model. What it says of PN pathways beyond that (odour lateralisation as behaviour) was left out.

## Conditions

- Animal: one adult *Drosophila melanogaster* female, 8 to 10 days after eclosion, genotype GH146-GAL4/+; UAS-CD2::HRP/+. Anterior part of the brain, 1917 sections, both antennal lobes.
- Temperature: not stated (a fixed brain, and models with no temperature given).
- Preparation: fixed and stained brain, serial-section transmission electron microscopy at 4 nm a pixel, sections under 50 nm. Cells traced by hand in CATMAID; a synapse was annotated when most of these were seen over several sections: a presynaptic T-bar, vesicles, a cleft and postsynaptic densities.
- Cells: 53 ORNs innervated DM6 (27 from the left antenna, 26 from the right; two of them only ipsilateral); 3 PNs on the left and 2 on the right. 260 ORN to PN connections.
- Neurotransmitter and sign were not measured, and the EM gives none. Glomerulus DM6 is an antennal lobe glomerulus; the text says ORN to PN connections are excitatory from earlier work.
- The compartmental models: passive, uniform membrane, 14,510 to 23,502 compartments for each PN, built from the reconstructions in neuroConstruct and run in NEURON. Only ORN to PN synapses were put in. Constants were taken from an earlier study of DM1 PNs (Gouwens 2009, under Leads), and the size of one synaptic event was set so that a unitary EPSP was about 5 mV. Nothing in the models was fitted to a response measured in the same fly.
- Limits the text itself states: the conductance at a single synapse cannot be measured, so it is assumed equal at every ORN to PN synapse; PN dendrites may have active properties not known; fixation may shrink dendrites; inhibitory local neuron synapses are not in the models.
- A synapse here is one presynaptic specialization (T-bar) with its postsynaptic contact; one T-bar usually faces several profiles ([[Tobin 2017#^c07]]); a unitary connection is all the synapses between two cells ([[Tobin 2017#^c06]]).

## Claims

- All the synapses between one presynaptic cell and one postsynaptic cell are counted as a unitary connection, and most such connections were made of several synapses, each a separate contact with its own presynaptic specialization. ^c06
    - kind:: definition
    - where:: Results, "The structure of excitatory connections"
    - quote:: "We will use the term ‘unitary connection’ to refer to all the synapses between one presynaptic cell and one postsynaptic cell."
    - quote:: "multiple contacts at distinct locations, each with its own presynaptic specialization"
    - about:: [[synapse count]]
- One presynaptic T-bar of an ORN usually faces more than one postsynaptic profile, often one PN profile and one or two profiles of other cells; the size of a T-bar goes with the number of profiles it faces. ^c07
    - kind:: anatomy
    - where:: Results, "The structure of excitatory connections"; Figure 1, supplements 5 and 6
    - quote:: "each ORN presynaptic element (i.e., each ‘T-bar’) is presynaptic to multiple postsynaptic profiles, often one PN profile and one or two non-PN profiles"
    - quote:: "The size of a T-bar was strongly correlated with the number of postsynaptic profiles"
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: A synapse count that counts T-bars and one that counts postsynaptic profiles give different numbers for the same connection.
- An ORN to PN connection in glomerulus DM6 had about 23 synapses on average. ^c01
    - kind:: anatomy
    - where:: Results, "The structure of excitatory connections"; Figure 1G
    - quote:: "On average, unitary ORN→PN connections were composed of about 23 synapses (Figure 1G)."
    - about:: [[synapse count]]
    - note:: 260 connections in one brain; one glomerulus.
- A PN to PN connection in DM6 had about 11 synapses on average; ORN to ORN and PN to ORN connections typically had one or two. ^c02
    - kind:: anatomy
    - where:: Results, "The structure of excitatory connections"; Figure 1G
    - quote:: "Unitary PN→PN connections were composed of about 11 synapses, on average (Figure 1G)."
    - quote:: "ORN→ORN connections and PN→ORN connections typically consisted of just one or two synapses."
    - about:: [[synapse count]]
- The number of synapses an ORN makes onto one PN varies widely among ORNs of one antenna: one left PN received 10 synapses from one ipsilateral ORN and 36 from another. ^c08
    - kind:: anatomy
    - where:: Results, "Inequalities among olfactory receptor neurons in the same antenna"; Figure 5B
    - quote:: "a typical PN received only 10 synapses from one ipsilateral ORN, but 36 synapses from another ipsilateral ORN (left PN1, Figure 5B)"
    - about:: [[synapse count]]
- Each ORN's share of the ORN synapses a PN receives has a coefficient of variation of 0.31 across connections. ^c09
    - kind:: measurement
    - where:: Results, "Inequalities among olfactory receptor neurons in the same antenna"; Figure 5C
    - quote:: "Across all connections, the coefficient of variation (CV) in this value was 0.31"
    - about:: [[synapse count]]
    - note:: Each connection's count is divided by the PN's total from ORNs, so differences between PNs are removed. Ipsilateral ORNs only.
- The number of synapses of a connection goes with how much of the ORN axon lies close to the PN dendrite (Pearson's r 0.67 to 0.74 for each PN). ^c10
    - kind:: observation
    - where:: Results, "Inequalities among olfactory receptor neurons in the same antenna"; Figure 5 supplement 1
    - quote:: "this estimate of proximity was strongly correlated with the number of synapses per connection (Pearson’s r ranges from 0.67 to 0.74"
    - about:: [[synapse count]]
- PNs received more synapses from ipsilateral ORNs than from contralateral ORNs: 35% more per connection. ^c11
    - kind:: anatomy
    - where:: Results, "A basis for odor lateralization"; Discussion, "Structural correlates of connection strength"; Figure 4C
    - quote:: "ipsilateral connections contain 35% more synapses per connection (Figure 4C)"
    - about:: [[synapse count]]
    - note:: Five PNs, 133 ipsilateral and 132 contralateral connections; paired t-test p = 0.0032.
- The number of ORN synapses received by a PN was 53% higher on the side with two PNs than on the side with three, while the total number of ORN to PN synapses was similar on the two sides. ^c12
    - kind:: anatomy
    - where:: Results, "Compensatory variations in dendrite size and synapse number"; Figure 2B
    - quote:: "the total number of ORN→PN synapses was similar in the left and right glomerulus"
    - quote:: "the number of ORN synapses received by an individual PN was 53% higher on the right than on the left"
    - about:: [[synapse count]]
- The number of PNs in glomerulus DM6 varies between flies and between the two sides of one brain: usually three, sometimes two or four. ^c13
    - kind:: observation
    - where:: Results, "Compensatory variations in dendrite size and synapse number"; Figure 1 supplement 2; Discussion
    - quote:: "the number of PNs in glomerulus DM6 varies between two and four, and PN counts are often different on the right and left"
    - quote:: "with the ‘typical’ situation (three PNs) occurring only 67% of the time"
    - about:: [[synapse count]]
    - note:: By counting Gal4-expressing PNs in five other flies (3.1 ± 0.57 mean ± SD a side); the brain used for EM had three PNs on the left and two on the right.
- Synapse-count correlation between PNs of the same glomerulus holds only on the same side of the brain: 7 of 8 same-side pairs correlated (r 0.44 to 0.78), none of the 12 pairs across the midline (r from −0.21 to 0.34). ^c14
    - kind:: measurement
    - where:: Results, "Connection noise in olfactory receptor neuron projections"; Figure 6
    - quote:: "7 of the 8 ipsilateral comparisons produced a significant correlation (Pearson’s *r* ranged from 0.44 to 0.78, p&lt;0.05"
    - quote:: "for the 12 contralateral comparisons *r* ranged from −0.21 to 0.34, p&gt;0.09"
    - about:: [[synapse count]]
    - note:: Counts are normalised to each antenna's total on that PN.
- The percentage of profiles presynaptic to PNs that could not be joined to any neuron ("orphans") was 6.8 ± 1.5% (mean ± SEM), 4.4% for the left glomerulus and 10.4% for the right. ^c15
    - kind:: measurement
    - where:: Results, "Cells comprising the glomerular micro-circuit"
    - quote:: "Overall, the percentage of orphans was relatively small (6.8 ± 1.5%, mean ± SEM)."
    - quote:: "This value was lower for the left glomerulus (4.4 ± 0.8%) than for the right glomerulus (10.4 ± 0.4%)."
    - about:: [[synapse count]]
    - note:: A measure of reconstruction error, so of how far the counts in this dataset may be short.
- Most of the PN's input synapses (about 75%) come from ORNs and about 20% from multiglomerular neurons. ^c16
    - kind:: anatomy
    - where:: Results, "Relative abundance of connection types"; Figure 1F
    - quote:: "PNs received most of their input (~75%) from ORNs, as expected (Figure 1F). PNs also received a sizeable input (~20%) from multiglomerular neurons."
    - about:: [[synapse count]]
- Almost all (about 90%) of the output synapses of PNs within DM6 go to multiglomerular neurons. ^c17
    - kind:: anatomy
    - where:: Results, "Relative abundance of connection types"; Figure 1F
    - quote:: "PNs devoted almost all of their output synapses (~90%) to multiglomerular neurons (Figure 1F)."
    - about:: [[synapse count]]
- ORNs delivered about one-third of their output synapses to PNs and most of the rest to multiglomerular neurons. ^c18
    - kind:: anatomy
    - where:: Results, "Relative abundance of connection types"; Figure 1E
    - quote:: "ORNs delivered about one-third of their synaptic output to PNs (Figure 1E). Most of the remainder was delivered to multiglomerular neurons (Figure 1E)."
    - about:: [[synapse count]]
- The sign of what PNs and ORNs do to ORN axon terminals is not known from the anatomy. ^c19
    - kind:: observation
    - where:: Results, "Relative abundance of connection types"
    - quote:: "It is not known how PN and ORN inputs might affect ORN axon terminals; in principle, they might either facilitate or suppress neurotransmitter release."
    - about:: [[sign of transmission]]
    - note:: About the synapses onto ORN axons, a third of all those the ORN axons receive.
- Most multiglomerular profiles in DM6 are probably inhibitory local neurons, so it is said, because that type is the most numerous of the multiglomerular cells. ^c20
    - kind:: interpretation
    - where:: Results, "Cells comprising the glomerular micro-circuit"
    - quote:: "Most of these profiles are probably inhibitory local neurons, because this cell type is the most numerous and broadly-arborizing of the multiglomerular cell types in the antennal lobe"
    - about:: [[sign of transmission]]
    - note:: Not a measurement of the neurotransmitter of these synapses; the profiles were not identified as cells.
- In a model with the same conductance at every synapse, the voltage at the PN's cell body for a spike in one ORN (the unitary EPSP) rose in step with the number of synapses of the connection: Pearson's r from 0.993 to 0.999 for each PN. ^c21
    - kind:: model
    - where:: Figure 5H legend
    - quote:: "For each PN, there is a strong and significant correlation (Pearson’s r ranges from 0.993 to 0.999"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: Not a measurement of the fly. The model gives every synapse the same conductance, so a near-linear relation is expected; the result shows that where the synapses lie on the dendrite adds little. Passive cell, ORN to PN only.
- In the models, the unitary EPSPs of different ORNs onto the same PN ranged from 1.6 to 10 mV, so that the strongest ORNs outweigh the weakest by almost ten times. ^c22
    - kind:: model
    - where:: Results, "Inequalities among olfactory receptor neurons in the same antenna"; Discussion, "Developmental noise in wiring"
    - quote:: "the strongest ORNs outweighing the weakest ORNs by almost 10-fold"
    - quote:: "ORN→PN connections gave rise to simulated uEPSP amplitudes ranging from 1.6 to 10 mV (Figure 5H)"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: Follows from a spread of 10 to 36 synapses with the one 0.1 nS per synapse. The peak conductance was set so the average was about 5 mV.
- In the models the mean mEPSP of the synapses of a connection, and the efficacy with which the miniature events add, are alike across connections: summation efficacy near 0.9, weakly less than linear. ^c23
    - kind:: model
    - where:: Results, "Inequalities among olfactory receptor neurons in the same antenna"; Figure 5D to G
    - quote:: "Most connections had summation efficacies near 0.9, indicating weakly sublinear summation."
    - about:: [[synaptic strength per contact]]
    - note:: Summation efficacy is the unitary EPSP divided by the sum of the miniature EPSPs of the connection. A model of a passive dendrite; a real dendrite with active conductances may sum differently.
- Where the synapses of a connection lie on the dendritic tree is close to random, so the average effect of dendritic filtering is similar for every ORN to PN connection of one PN. ^c24
    - kind:: interpretation
    - where:: Discussion, "Structural correlates of connection strength"
    - quote:: "each connection is composed of many quasi-random ‘samples’ of dendritic filtering properties, and so the average effect of dendritic filtering is similar across connections"
    - about:: [[synaptic strength per contact]]
    - supports:: [[Tobin 2017#^c21]]
- Right PNs (two a side) had longer dendrites, a lower dendritic input resistance and larger attenuation of a miniature EPSP from synapse to cell body than left PNs (three a side). ^c25
    - kind:: model
    - where:: Results, "Compensatory variations in dendrite size and synapse number"; Figure 3F, G
    - quote:: "reflecting a lower dendritic input resistance in right PNs (Figure 3F)"
    - quote:: "in right PNs, mEPSPs also decayed significantly more as they propagated from the dendrite to the cell body (Figure 3G)"
    - about:: [[input resistance]], [[synaptic strength per contact]]
    - note:: Input resistance here is of the model cables, from the reconstructed size and the membrane resistivity taken from DM1 PNs; no recording of these cells.
- In the models a miniature EPSP at the soma was much smaller for the right PNs than for the left, but the unitary EPSP was almost the same on both sides, because the right PNs had more synapses a connection. ^c26
    - kind:: model
    - where:: Results, "Compensatory variations in dendrite size and synapse number"; Figure 3C, D
    - quote:: "When we measured mEPSPs at the soma, they were much smaller in right PNs than in left PNs (Figure 3D)."
    - quote:: "Surprisingly, the simulated somatic uEPSP amplitudes were almost identical in right and left PNs (Figure 3C)."
    - about:: [[synaptic strength per contact]], [[synapse count]], [[input resistance]]
    - note:: What a given number of synapses does to the receiving cell depends on the size of that cell; the same count gives different strengths in cells of different input resistance. n = 156 left and 104 right connections, p > 0.7.
- The differences in synapse number between the two sides are said to balance the differences in dendrite size, so that the response to one ORN spike is the same; whether this is homeostasis or a fixed allocation of synapses is not known. ^c27
    - kind:: interpretation
    - where:: Results, "Compensatory variations in dendrite size and synapse number"; Discussion
    - quote:: "the measured differences in synapse number precisely counterbalance the measured differences in dendrite size"
    - quote:: "we cannot be sure that this is a case of homeostasis; perhaps there is just a fixed allocation of ORN synapses per glomerulus"
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The strength of a connection is said to depend on three things: the conductance of each synapse, the number of synapses, and the filtering by the dendrite. The text concludes that the number of synapses is the dominant one for the difference between ipsilateral and contralateral connections. ^c28
    - kind:: interpretation
    - where:: Discussion, "Structural correlates of connection strength"
    - quote:: "We can think of connection strength as being determined by three major factors. The first is the conductance at each synapse within the connection. The second is the total number of synapses in the connection. The third is the filtering of those conductances by the postsynaptic dendrite."
    - quote:: "the number of synapses per connection is the dominant mechanism underlying the systematic functional difference between ipsi- and contralateral connections"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: Rests on the electrophysiological figure of 30 to 40% from another study ([[Tobin 2017#^c36]]) and on the model.
- In the models, ipsilateral unitary EPSPs were 27% stronger on average than contralateral ones, and there was no ipsilateral to contralateral difference in the miniature EPSP at the soma. ^c29
    - kind:: model
    - where:: Results, "A basis for odor lateralization"; Figure 4D, E
    - quote:: "our compartmental models predicted that ipsilateral uEPSPs are 27% stronger than contralateral uEPSPs, on average (Figure 4D)"
    - quote:: "There was no systematic ipsi-contra difference in the placement of synapses onto the PN’s dendritic tree"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: The text notes some ipsilateral connections were weaker than contralateral ones onto the same PN.
- The mean T-bar volume and the mean postsynaptic contact area of a connection were not correlated with the number of synapses of that connection; averaged over a connection, they vary far less than over single synapses. ^c30
    - kind:: measurement
    - where:: Figure 1 supplement 6 legend; Results, "The structure of excitatory connections"
    - quote:: "Mean postsynaptic PN contact area (averaged across synapses in the same connection) is not correlated with the number of synapses per connection."
    - quote:: "Mean T-bar volume (averaged across synapses in the same connection) is not correlated with the number of synapses per connection."
    - quote:: "Averaging across the synapses contributing to a given connection substantially decreases CVs."
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: 10 ORNs, 683 T-bars, 1106 PN profiles. T-bar size is not a measure of conductance; the text names these as proxies only.
- Synapse sizes vary a good deal from one synapse to the next, but little across connections, because the many synapses of a connection average out. ^c31
    - kind:: interpretation
    - where:: Results, "The structure of excitatory connections"
    - quote:: "On a synapse-by-synapse basis, these synapse size variations are relatively large; however, because each ORN→PN connection comprises multiple synapses"
    - about:: [[synaptic strength per contact]]
- The model gives every synapse the same conductance event, as if a presynaptic spike always opened a fixed number of receptors; this is a simplification chosen for convenience. ^c32
    - kind:: model
    - where:: Results, "Compensatory variations in dendrite size and synapse number"; Discussion, "Strengths and limitations of our data"
    - quote:: "All synaptic conductance events had the same size and shape, as if a presynaptic spike always opened a fixed number of postsynaptic neurotransmitter receptors with fixed properties"
    - quote:: "Our models assume that conductance is identical at every ORN→PN synapse."
    - about:: [[synaptic strength per contact]], [[whole-brain model]]
    - note:: Supported only by the T-bar and contact-area proxies ([[Tobin 2017#^c30]]), not by a conductance measurement.
- Model membrane: uniform, passive, with specific membrane resistance 20.8 kΩ cm², specific capacitance 0.8 µF/cm² and axial resistivity 266.1 Ω cm, all taken from whole-cell recordings of DM1 PNs in another study. ^c33
    - kind:: model
    - where:: Materials and methods, "Compartmental models"
    - quote:: "specific membrane resistance (20.8 kΩ cm<sup>2</sup>)"
    - quote:: "specific axial resistivity (266.1 Ω cm)"
    - quote:: "specific membrane capacitance (0.8 "
    - about:: [[membrane capacitance]], [[input resistance]], [[membrane time constant]]
    - note:: The text gives "µf/cm²" in lower case. DM6 PNs are assumed to have the same size-independent properties as DM1 PNs. Our arithmetic: resistivity times capacitance gives a membrane time constant of 16.6 ms.
- Model synaptic conductance: a sum of two exponentials with a rise time constant of 0.2 ms and a decay time constant of 1.1 ms, adapted from an earlier study. ^c34
    - kind:: model
    - where:: Materials and methods, "Compartmental models"
    - quote:: "This was modeled as the sum of two exponentials, with a rising time constant of 0.2 ms and a decay time constant of 1.1 ms."
    - about:: [[synaptic time constant]]
- Model peak conductance of one ORN to PN synapse: 0.1 nS, chosen because it gave unitary EPSPs of about 5 mV; the earlier study had used 0.27 nS. ^c35
    - kind:: model
    - where:: Materials and methods, "Compartmental models"
    - quote:: "we used a value of 0.1 nS here because this produced more realistic uEPSP amplitudes (on average roughly 5 mV"
    - quote:: "[Gouwens and Wilson (2009)] modeled the maximum synaptic conductance as having a value of 0.27 nS"
    - about:: [[synaptic strength per contact]]
    - note:: With synapse numbers equalised across ORNs the value was lowered to 0.0958 nS to keep the mean unitary EPSP.
- Ipsilateral ORN to PN connections are 30 to 40% stronger than contralateral ones by earlier recordings (Gaudry 2013), and a spike of an ORN typically depolarises a PN by about 5 mV (Kazama 2008); the text uses both as its reference. ^c36
    - kind:: observation
    - where:: Results, "A basis for odor lateralization"; "The structure of excitatory connections"
    - quote:: "Electrophysiological recordings have shown that unitary ORN→PN connections are 30–40% stronger on the side of the brain ipsilateral to the ORN’s cell body"
    - quote:: "An isolated ORN spike typically depolarizes a PN by about 5 mV"
    - about:: [[synaptic strength per contact]]
    - note:: Reported from other studies, so a lead more than a claim; kept here because the model's 0.1 nS and the 35% comparison rest on them.
- A spike of an ORN is said to cause a quantal count of release that the average number of synapses (23) matches in earlier quantal analysis. ^c37
    - kind:: interpretation
    - where:: Results, "The structure of excitatory connections"
    - quote:: "The average number of synapses that we detected per unitary ORN→PN connection is similar to that predicted by quantal analysis in whole-cell recordings"
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The mean spontaneous rate of DM6 ORNs is 2.2 spikes a second for each ORN, from a rate of 58 Hz of large spontaneous EPSCs in DM6 PNs with the contralateral antenna removed, divided by 26.5 ORNs. ^c38
    - kind:: measurement
    - where:: Materials and methods, "Classifier performing an ‘odor detection’ task"
    - quote:: "The rate of these events was 58 Hz, and so dividing by 26.5 ORNs, we obtain 2.2 spikes/s/ORN."
    - about:: [[spontaneous firing rate]]
    - note:: Re-analysis of voltage-clamp recordings from an earlier study (Gaudry 2013); an inference from EPSC rate, not a recording of the ORN. Our arithmetic: 58 / 26.5 = 2.19.
- The model's ORNs were independent Poisson spike generators at 2.2 spikes a second each (12 spikes in 200 ms in a whole antenna's ORNs), with a spike rejected if it came less than 4 ms after the last one of that ORN. ^c39
    - kind:: model
    - where:: Materials and methods, "Classifier performing an ‘odor detection’ task"
    - quote:: "Spike trains in which two spikes in the same neuron occurred at an interval &lt;4 ms were rejected, in order to simulate a refractory period."
    - quote:: "yields a basal ‘no odor’ value of 12 spikes"
    - about:: [[refractory period]], [[spontaneous firing rate]]
    - note:: The 4 ms figure is a modelling choice; no source is given.
- In the simulations a classifier on the time-averaged PN voltage detected an increase of one spike over 12 in 200 ms poorly, and did markedly better when synapses were reassigned so that every ORN had equal counts. ^c40
    - kind:: model
    - where:: Results, "Functional implications of connection noise"; Figure 7B
    - quote:: "Average performance was poor when the number of ‘odor-evoked’ spikes was small, and performance improved as the number of odor-evoked spikes was increased"
    - quote:: "Now performance was markedly improved (Figure 7B, green lines)."
    - about:: [[synapse count]], [[whole-brain model]]
    - note:: What this says of the model is only that the spread of counts from one ORN to another costs accuracy in a passive PN with independent ORNs.
- The conclusions of the models held when the constants of two other recorded PNs from the earlier study were used, apart from a small left to right difference in unitary EPSP with one of them. ^c41
    - kind:: model
    - where:: Materials and methods, "Compartmental models"
    - quote:: "When we used these alternate PNs, we obtained results that were overall the same as the results we obtained with the PNs fit to Cell 3 values."
    - about:: [[input resistance]], [[membrane capacitance]]
- The current-voltage relationships of PNs are said to be fairly linear in the earlier study, so a passive model is taken as a first approximation; whether PN dendrites have voltage-gated conductances is not known. ^c42
    - kind:: interpretation
    - where:: Discussion, "Strengths and limitations of our data"
    - quote:: "active properties are unlikely to play an especially large role in PN synaptic integration, because the current-voltage relationships in PNs are fairly linear"
    - quote:: "A second limitation we faced was our lack of knowledge about the active properties of PN dendrites, if any."
    - about:: [[spike threshold]], [[input resistance]]

## Leads

- Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. J Neurosci 2009;29:6239–6249 (doi 10.1523/JNEUROSCI.0764-09.2009): the membrane resistance, capacitance, axial resistivity and the synaptic conductance of antennal lobe PNs, measured in recordings; the model constants of [[Tobin 2017#^c33]] and [[Tobin 2017#^c34]]. It is also where the text says the maximum conductance was misprinted (2.7 × 10⁻⁴ nS for 0.27 nS).
- Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. Neuron 2008;58:401–413 (doi 10.1016/j.neuron.2008.02.030): the 5 mV unitary EPSP, the quantal analysis, and a case where a PN's input resistance was lowered and its unitary synaptic currents rose to match.
- Kazama H, Wilson RI. Origins of correlated activity in an olfactory circuit. Nature Neurosci 2009;12:1136–1144 (doi 10.1038/nn.2376): ORN spikes give synchronous events in all sister PNs; reciprocal synaptic interaction between sister PNs.
- Gaudry Q, Hong EJ, Kain J, de Bivort BL, Wilson RI. Asymmetric neurotransmitter release enables rapid odour lateralization in Drosophila. Nature 2013;493:424–428 (doi 10.1038/nature11747): ipsilateral connections 30 to 40% stronger; the recordings in which the ORN rate was derived.
- Takemura SY et al. Synaptic circuits and their variations within different columns in the visual system of Drosophila. PNAS 2015;112:13711–13716 (doi 10.1073/pnas.1509820112): the text says the coefficient of variation of the number of synapses per connection in the medulla ranges from 0.08 to 0.87, by connection type, and that cells are missing from some columns.
- Berck ME et al. The wiring diagram of a glomerular olfactory system. eLife 2016;5:e14859 (doi 10.7554/eLife.14859): the text says the larval ORN to PN connection has about 70 synapses, against 23 in the adult.
- Liu WW, Wilson RI. Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system. PNAS 2013;110:10294–10299 (doi 10.1073/pnas.1220560110): cited for functional inhibitory synapses from local neurons onto PN dendrites; bears on the sign of glutamate ([[Q031 where glutamate excites|Q031]]).
- de Bruyne M, Foster K, Carlson JR. Odor coding in the Drosophila antenna. Neuron 2001;30:537–552 (doi 10.1016/S0896-6273(01)00289-6): cited for all ORNs firing spontaneously without odour.
- Olsen SR, Wilson RI 2008, Root CM et al 2008: cited for inhibitory local neurons controlling the release of ORN axon terminals; not read here.
- Mosca TJ, Luo L. eLife 2014;3:e03726 (doi 10.7554/eLife.03726): cited for a synapse count per connection from light microscopy that agrees with this one.
- Not given here: the source data files of the connectivity matrix (Figure 1 supplement 4 source data 1) and the model files at https://neurodata.io/data/tobin17; the reviewers' letters were not read in full.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.24838
- By Europe PMC's record: Wiring variations that enable and constrain neural computation in a sensory microcircuit. *eLife*, 2017. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5440167.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5440167.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 8
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC5440167.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `elife-24838-v1.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/24838/elife-24838-v1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 35 files, 126.5 MB. 30 are images (the article's figures among them).
- The other files: `elife-24838-fig1-figsupp4-data1.csv`, `elife-24838-media1-pmcvs_normal.mp4`, `elife-24838-media1.mp4`, `elife-24838-media2-pmcvs_normal.mp4`, `elife-24838-media2.mp4`.

### Data and code

- The article's own statement, as the file has it: "Code and data availabilityThe aligned EM data set and model files can be accessed as resources at: https://neurodata.io/data/tobin17. Custom code is available at: https://github.com/htem/tobin17 (Tobin, 2017); a copy is archived at https://github.com/elifesciences-publications/tobin17."
- https://neurodata.io/data/tobin17: named in the statement; not fetched.
- https://github.com/htem/tobin17: cloned into `repo/tobin17/` at ef3f13ce7cf27a7a2b4f74bf9511cc620da83e00 (2017-05-23), 39 MB, licence file `LICENSE`. Not run.
- https://github.com/elifesciences-publications/tobin17: cloned into `repo/tobin17/` at ef3f13ce7cf27a7a2b4f74bf9511cc620da83e00 (2017-05-23), 39 MB, licence file `LICENSE`. Not run.

### Still wanted

- supplementary files the article lists that are in neither Europe PMC's archive nor PubMed Central's data set: eLife.24838.007
