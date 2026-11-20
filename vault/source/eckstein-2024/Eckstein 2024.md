---
kind: source
key: eckstein-2024
title: "Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster"
authors: Eckstein N, Bates AS, Champion A, Du M, Yin Y, Schlegel P, Lu AK-Y, Rymer T, Finley-May S, Paterson T, Parekh R, Dorkenwald S, Matsliah A, Yu S-C, McKellar C, Sterling A, Eichler K, Costa M, Seung S, Murthy M, Hartenstein V, Jefferis GSXE, Funke J
year: 2024
journal: Cell 187
doi: 10.1016/j.cell.2024.03.016
stage: partial
text: paper/PMC11106717.md
conditions: Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.
read: 2026-11-20, for the model's footing; Summary, Introduction, Results, Discussion, Limitations and the Method details on ground truth, prediction confidence, misprediction, the fan-shaped body, antennal lobe local neurons, hemilineages and advice for users (the Bayes-factor mathematics and the key resources table not read for claims). From the publisher's XML.
---
A three-dimensional convolutional network was trained on electron-microscopy volumes around presynaptic sites of neurons whose transmitter was known from the literature, and then predicted the transmitter (acetylcholine, glutamate, GABA, dopamine, serotonin or octopamine) for every presynapse and neuron of the FAFB-FlyWire and HemiBrain connectomes. The predictions were checked against the literature, between hemispheres and datasets, and within hemilineages, and the transmitter classes were compared in their connectivity.

It gives a transmitter label per neuron, not a sign: the sign of a connection follows from the label only by a rule, which the authors discuss for glutamate. It does not measure any electrical property or any activity.

## Conditions

- Animal: adult *Drosophila melanogaster*. FAFB (a female brain, full, and the FlyWire proofread version of it, 630 materialization), HemiBrain (about a third of the central brain, a different animal), MANC (male ventral nerve cord). Strain, age and temperature: not stated here.
- Ground truth: 356 cell types from 21 studies whose transmitter came from RNA expression (minority) or immunohistochemistry (majority). Each presynapse of a neuron was given the one small-molecule transmitter reported for it ([[Eckstein 2024#^c36]]). Cell types with known co-transmission of small-molecule transmitters were left out, except octopaminergic neurons, which were labelled octopamine alone; Kenyon cells were left out.
- Method: a 3D VGG-style network on cubes of 640 nm edge centred on a presynaptic site; a neuron's label is the most common label of its presynapses ([[Eckstein 2024#^c37]]).
- All figures about connectivity (synapse counts, compartments, excitation-inhibition balance) are for subsets of well-reconstructed neurons (FAFB-FlyWire 88,115; HemiBrain 11,277), and they use the predicted labels, not measured ones.
- Nothing in the article is a physiological measurement: no voltages, rates or responses.

## Claims

- A network trained to predict six transmitters from electron micrographs of presynaptic sites reaches 87% accuracy for individual synapses, 94% for neurons and 91% for known cell types across the FlyWire brain. ^c01
    - kind:: measurement
    - where:: Summary
    - quote:: "achieves an accuracy of 87% for individual synapses, 94% for neurons, and 91% for known cell types across a *D. melanogaster* whole brain"
    - about:: [[sign of transmission]]
    - note:: Accuracy of the transmitter label against the literature's, not of a sign. The six are acetylcholine, glutamate, GABA, serotonin, dopamine and octopamine.
- Per-synapse accuracy on held-out neurons is 87% on FAFB and 78% on HemiBrain; per-neuron accuracy, by majority vote for neurons with over 30 test presynapses, is 94% on FAFB-Catmaid and 91% on HemiBrain. ^c02
    - kind:: measurement
    - where:: Results, "Network architecture, training, testing, and validation datasets"
    - quote:: "The network achieved an average per-transmitter accuracy of 87% on FAFB and 78% on HemiBrain."
    - quote:: "yielding an average accuracy of 94% for transmitter prediction per neuron on FAFB-Catmaid and 91% on HemiBrain"
    - about:: [[sign of transmission]]
- Known cholinergic, glutamatergic, GABAergic, dopaminergic and octopaminergic cell types were predicted correctly in 85% to 100% of cases, in both FlyWire and HemiBrain. ^c03
    - kind:: measurement
    - where:: Results, "Network architecture, training, testing, and validation datasets"
    - quote:: "We predicted most known cholinergic cell types correctly (FAFB-FlyWire, 91%; HemiBrain, 91%), as well as most glutamatergic (FAFB-FlyWire, 91%; HemiBrain, 95%), GABAergic (FAFB-FlyWire, 96%; HemiBrain, 97%), dopaminergic (FAFB-FlyWire, 90%; HemiBrain, 85%), and octopaminergic (FAFB-FlyWire, 85%; HemiBrain, 100%) cell types"
    - about:: [[sign of transmission]], [[acetylcholine]], [[glutamate]], [[GABA]]
    - note:: Per cell type, against the transmitters reported in the literature. The least reliable class was serotonin ([[Eckstein 2024#^c04]]).
- Serotonin was the least reliable prediction: 33% of known cell types correct in FlyWire and 38% in HemiBrain. ^c04
    - kind:: measurement
    - where:: Results, "Network architecture, training, testing, and validation datasets"
    - quote:: "Overall, serotonin was our least reliable prediction (FAFB-FlyWire, 33%; HemiBrain, 38%)"
    - about:: [[serotonin]], [[sign of transmission]]
    - note:: The authors suppose the cause is how little serotonin there was in the ground truth.
- Of 5,700 optic-lobe neurons from known glutamatergic types (L1, Dm1, Dm3, Dm4, Dm11, Dm12), only 61% were predicted glutamate and 30% GABA, though all were put in a putative inhibitory class; only 3% of Dm9 neurons were predicted glutamate. ^c05
    - kind:: observation
    - where:: Method details, "Correlating misprediction with reported unlearned transmsison types"
    - quote:: "$\sim$ 5,700 neurons from the known glutamatergic cell types (L1, Dm1, Dm3, Dm4, Dm11, Dm12) are correctly predicted a putative inhibitory class, but only 61% were predicted glutamate and 30% GABA."
    - quote:: "just 3% of Dm9 neurons were predicted glutamate as expected"
    - about:: [[glutamate]], [[sign of transmission]]
    - note:: Two results in one place in the text; the second is kept here because it is the same confusion. The authors name the many autapses of Dm9 as a possible confound.
- Glutamate and GABA are the classifier's most common confusion, and the HemiBrain network is more likely than the FAFB one to call glutamate GABA. ^c06
    - kind:: observation
    - where:: Results, "The distribution of neurotransmitter predictions within developmental units"; Discussion, "Machine learning reveals key molecular descriptors of neuronal function"
    - quote:: "Often, glutamatergic and GABAergic neurons are mixed—our network’s most common confusion (Figure 2A)."
    - quote:: "in particular, HemiBrain is more likely to confuse glutamate for GABA (Figure 2A)"
    - about:: [[glutamate]], [[GABA]], [[sign of transmission]]
    - note:: The two transmitters whose sign is the question for glutamate are the pair the network confuses most, so a label of glutamate or GABA from it is least safe exactly where the sign matters.
- Kenyon cells, known from other work to express the machinery for acetylcholine, were predicted dopaminergic in 99.9% of cases in both datasets, with high confidence. ^c07
    - kind:: observation
    - where:: Method details, "Correlating misprediction with reported unlearned transmsison types"
    - quote:: "our neuron-level transmitter predictions guessed dopamine across all Kenyon cell types (FlyWire: 99.9%, HemiBrain: 99.9%) with high confidence"
    - about:: [[cotransmission]], [[acetylcholine]], [[dopamine]], [[sign of transmission]]
    - note:: Kenyon cells were not in the ground truth because they are thought to co-transmit a neuropeptide; they are the largest misprediction the authors report. A label from this network alone would make them dopaminergic.
- About 20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic. ^c08
    - kind:: observation
    - where:: Method details, "Correlating misprediction with reported unlearned transmsison types"
    - quote:: "20% of olfactory sensory neurons in HemiBrain and 25% in FlyWire are likely mispredicted as serotonergic instead of cholinergic."
    - about:: [[serotonin]], [[acetylcholine]], [[sign of transmission]]
- 114 photoreceptor neurons R1-8, which may express histamine and possibly acetylcholine, are predicted octopamine in FlyWire. ^c09
    - kind:: observation
    - where:: Method details, "Correlating misprediction with reported unlearned transmsison types"
    - quote:: "114 photoreceptor neurons, R1-8, which may express histamine and possibly acetylcholine,[39] are incorrectly predicted for octopamine in FAFB-FlyWire."
    - about:: [[histamine]], [[sign of transmission]]
    - note:: Histamine is not among the six transmitters the network can predict, so it cannot give it. The text says "114 photoreceptor neurons" and does not say all.
- Neurons that use a transmitter outside the six are given one of the six: glycinergic neurons were mostly predicted acetylcholine, and several peptidergic classes were mostly predicted GABA, octopamine, acetylcholine, serotonin or glutamate, with mean confidence 0.3 to 0.7. ^c10
    - kind:: observation
    - where:: Method details, "Correlating misprediction with reported unlearned transmsison types"
    - quote:: "glycinergic neurons[143] were mostly predicted to use acetylcholine (mean confidence 0.66)"
    - quote:: "Our model is forced to select one of the six classes, even if there is no evidence for any of them."
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: A glycinergic neuron would be inhibitory, and here it is labelled excitatory.
- Of 2,626 cell types matched between FAFB-FlyWire and HemiBrain, 95% agree in their neuron-level transmitter prediction. ^c11
    - kind:: measurement
    - where:: Results, "Comparing neurotransmitter predictions for neuron homologs across datasets"
    - quote:: "we matched 2,626 neuronal cell types between FAFB-FlyWire and the HemiBrain datasets and found that 95% agree in their neuron-level transmitter prediction between the two datasets"
    - about:: [[sign of transmission]]
    - note:: Agreement of labels between two animals, from a classifier; not a measurement of the sign.
- Between matched right and left hemisphere neurons of FAFB-FlyWire, 2.5% (40) of neuron-level predictions disagree; between FAFB-FlyWire and HemiBrain 7.7% (94) disagree. ^c12
    - kind:: measurement
    - where:: Figure S2, legend, (A)
    - quote:: "Only 40 (2.5%) disagree with the FAFB-FlyWire left side prediction and 94 (7.7%) disagree HemiBrain."
    - about:: [[sign of transmission]]
    - note:: Singleton neurons (one per hemisphere). Disagreement was more common for predicted dopamine, serotonin and octopamine than for acetylcholine, glutamate and GABA.
- Of cell types with more than one member per hemisphere in HemiBrain, 14% did not have the same prediction for every member. ^c13
    - kind:: measurement
    - where:: Results, "Comparing neurotransmitter predictions for neuron homologs across datasets"
    - quote:: "Only 14% of cell types with more than one member per hemisphere did not have the same neuron-level transmitter prediction for each member."
    - about:: [[sign of transmission]]
- Of 183 secondary hemilineages per hemisphere in FlyWire, 163 were predicted to express a single fast transmitter, 19 two and 3 three, and 88% were strongly biased toward one transmitter. ^c14
    - kind:: observation
    - where:: Results, "The distribution of neurotransmitter predictions within developmental units"
    - quote:: "We found only 19 of 183 hemilineages with evidence of expressing two transmitters (*n* = 19 decisive) and 3 hemilineages with evidence of expressing three fast-acting transmitters (*n* = 1 decisive, *n* = 2 good)."
    - quote:: "Therefore, 88% of our hemilineages’ predictions were strongly biased toward a singular transmitter identity"
    - about:: [[sign of transmission]], [[cotransmission]]
    - note:: By a Bayes-factor test on predicted labels, which carry the classifier's error rate. 163 is the text's own figure for the rest. The authors read the exceptions partly as real switches during development and partly as mispredictions or annotation faults.
- Every neuron is assumed to use a single transmitter (Dale's law) and is labelled with it; a neuron is called uncertain if its top two synapse-level predictions differ by under 10%. ^c15
    - kind:: model
    - where:: Method details, "Neuron level transmitter prediction confidence"
    - quote:: "Assuming Dale’s law holds for all neurons, we labeled each neuron with a single transmitter and provided a confidence score for this assignment."
    - quote:: "If the difference between the top and second highest transmitter was $<10\%$, a neuron’s neuron-level transmitter prediction was designated *uncertain*."
    - about:: [[sign of transmission]], [[cotransmission]]
- Acetylcholine, glutamate and GABA are taken as mutually exclusive in a neuron, but co-transmission of monoamines and of neuropeptides with them is expected to be common. ^c16
    - kind:: interpretation
    - where:: Method details, "Advice for resource users"
    - quote:: "Dale’s law in the insect should be taken as mutually exclusive between acetylcholine, glutamate and GABA usage but we expect co-transmission with both monoamines and neuropeptides to be common."
    - about:: [[cotransmission]], [[sign of transmission]]
- Co-transmission of fast transmitters with neuropeptides and other neuromodulators is expected to be common in the brain, though examples at the resolution of individual cell types are sparse. ^c17
    - kind:: interpretation
    - where:: Method details, "Correlating misprediction with reported unlearned transmsison types"
    - quote:: "Co-transmission of especially fast-acting transmitters alongside neuropeptides and other neuromodulators is expected to be common in the brain, although examples at the resolution of individual cell types are sparse."
    - about:: [[cotransmission]]
- Antennal lobe local neurons of the hemilineage ALl1 dorsal were predicted GABAergic (143), cholinergic (48), dopaminergic (13), glutamatergic (14) and serotonergic (37), which breaks the expectation of one transmitter per type. ^c18
    - kind:: observation
    - where:: Method details, "Working through antennal lobe local neuron expression"
    - quote:: "We found that 143 (left: 74, right: 69) are predicted GABAergic, 48 (left: 20, right: 28) cholinergic, 13 (left: 9, right: 4) dopaminergic, 14 (left: 7, right: 7) glutamatergic and 37 (left: 18, right: 19) serotonergic."
    - about:: [[cotransmission]], [[sign of transmission]], [[GABA]], [[acetylcholine]]
    - note:: The same text says about 126 local neurons per hemisphere, which does not match these counts (they sum to 255 over two hemispheres, our arithmetic: 143+48+13+14+37). The authors think the dopamine and serotonin labels are probably mispredictions.
- The hemilineage ALv2 of antennal lobe local neurons was predicted to contain 133 glutamatergic neurons and 28 potentially cholinergic ones, and one GABAergic neuron on each side. ^c19
    - kind:: observation
    - where:: Method details, "Working through antennal lobe local neuron expression"
    - quote:: "This too, appears to be a split hemilineage containing 133 (left: 67, right: 66) glutamatergic neurons alongside a newly identified sub-population of 28 (left: 14, right: 16) potential cholinergic neurons."
    - about:: [[glutamate]], [[acetylcholine]], [[sign of transmission]]
- Between 18% and 27% of antennal lobe local neurons may be cholinergic, which the authors take to mean lateral excitation is more prominent in the antennal lobe than thought. ^c20
    - kind:: interpretation
    - where:: Results, "The distribution of neurotransmitter predictions within developmental units"
    - quote:: "Surprisingly, 18%–27% of antennal lobe local neurons may be cholinergic, suggesting that lateral excitation is a more prominent feature of antennal lobe processing than previously thought."
    - about:: [[sign of transmission]], [[acetylcholine]]
- Most neurons in the central brain were predicted cholinergic, with smaller fractions glutamatergic and GABAergic; putative excitatory neurons predominate. ^c21
    - kind:: observation
    - where:: Results, "An overview of neurotransmitter usage in the nervous system"; "Comparing putative inhibitory and excitatory neurons"
    - quote:: "In the central brain, the largest fraction of neurons were predicted to be cholinergic with smaller fractions for glutamatergic and GABAergic neurons (Figure 6A)."
    - quote:: "Putative excitatory neurons predominate in the brain (Figure 5A)."
    - about:: [[sign of transmission]], [[acetylcholine]], [[GABA]], [[glutamate]]
    - note:: Counts are in Figure 5B and not given in the text.
- About 80% of central brain neurons express RNA for GluClAlpha and for at least one excitatory ionotropic glutamate receptor, by the authors' calculation from single-cell RNA sequencing. ^c22
    - kind:: measurement
    - where:: Discussion, "Sign labeling across a whole-insect central nervous system"
    - quote:: "We calculated from single-cell RNA sequencing[118] that ∼80% of neurons in the central brain express RNA transcripts for *GluClAlpha* as well as at least one excitatory ionotropic glutamate receptor."
    - about:: [[glutamate receptors]], [[glutamate]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: RNA transcripts are not channels at the synapse. The data are those of the reference the article numbers 118.
- In the fly glutamate can excite or inhibit, whereas acetylcholine excites and GABA inhibits; the sign of a glutamatergic connection may depend on the position and ratio of receptors at the receiving site. ^c23
    - kind:: interpretation
    - where:: Discussion, "Sign labeling across a whole-insect central nervous system"
    - quote:: "Most importantly, while acetylcholine excites and GABA inhibits, glutamate can perform either function in the fly."
    - quote:: "The sign of a glutamatergic connection may depend on the sub-localization and ratio of receptors at recipient sites.[119]"
    - about:: [[glutamate]], [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A statement of the authors' reading of the literature; the evidence is in the references they cite (see Leads).
- Glutamate may be used for specific long-range feedforward inhibition and GABA for local divisive inhibition. ^c24
    - kind:: interpretation
    - where:: Discussion, "Sign labeling across a whole-insect central nervous system"
    - quote:: "Indeed, glutamate may be used more for specific long-range feedforward inhibition and GABA for local divisive inhibition (Figure 6A)."
    - about:: [[glutamate]], [[GABA]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- In the early olfactory system a greater share of neurons is GABAergic, with glutamatergic neurons rising later, so neurons in deeper layers are likely to be inhibited by glutamate. ^c25
    - kind:: interpretation
    - where:: Results, "Comparing putative inhibitory and excitatory neurons"
    - quote:: "there is a greater proportion of GABAergic neurons in the early olfactory system, with glutamatergic neurons rising later. This switch also suggests that neurons in deeper layers are likely to be inhibited by glutamate because GABA is scarce."
    - about:: [[glutamate]], [[GABA]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The proportions are from predicted labels; the inference that glutamate inhibits assumes the sign, it does not test it.
- In a circuit from the mushroom body output neuron MBON26 to the descending neuron DNa03 through the predicted glutamatergic LAL051, the authors suspect that glutamate excites DNa03 and inhibits MBON26, so that glutamate both excites and inhibits in one circuit. ^c26
    - kind:: interpretation
    - where:: Results, "Simultaneous excitatory and inhibitory control"
    - quote:: "Therefore, combining both circuit structure and transmitter predictions, we suspect that glutamate both excites and inhibits in this circuit to steer the fly away from an aversive olfactory stimulus."
    - about:: [[glutamate]], [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A hypothesis from circuit structure and predicted labels; no recording is given.
- In the fan-shaped body, row-wise tangential input is about 84% glutamatergic, and almost all column-wise input, intrinsic and output types are predicted cholinergic (about 87%, 88% and 96%); the authors report no inhibitory local neurons in the structure. ^c27
    - kind:: observation
    - where:: Results, "An overview of neurotransmitter usage in the nervous system"
    - quote:: "Our predictions show that row-wise tangential input is overwhelmingly glutamatergic (∼84%), with no inhibitory local neurons in the structure."
    - quote:: "acetylcholine was predicted for almost all column-wise input types (∼87%), intrinsic neurons (∼88%), and output types (∼96%)"
    - about:: [[glutamate]], [[acetylcholine]], [[sign of transmission]]
    - note:: "No inhibitory local neurons" holds if glutamate is counted as not inhibitory there; the same article treats glutamate as possibly inhibitory elsewhere. HemiBrain labels in this structure were much worse than FlyWire's ([[Eckstein 2024#^c28]]).
- In the HemiBrain, 30% of hDelta neurons of the fan-shaped body were predicted cholinergic and 45% dopaminergic, and 40% of vDelta neurons glutamatergic and 35% dopaminergic, while in FlyWire they come out 83% and 85% cholinergic. ^c28
    - kind:: observation
    - where:: Method details, "Working through fan-shaped body neuron expression"
    - quote:: "However, our HemiBrain prediction results estimate 30% to be cholinergic and 45% to be dopaminergic."
    - quote:: "for which HemiBrain predictions give us neuron-level transmitter predictions that are 40% glutamatergic and 35% dopaminergic, but are predicted 85% cholinergic in FlyWire"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: The authors expect all of these to be cholinergic and call the HemiBrain labels erroneous. Two datasets give opposite signs for the same cell classes.
- GABAergic neurons have more input neurons and more downstream targets than cholinergic ones, are smaller by cable length, more local and less polarized. ^c29
    - kind:: observation
    - where:: Results, "Comparing putative inhibitory and excitatory neurons"
    - quote:: "On average, GABAergic neurons were more “local” in Euclidean space than cholinergic neurons (Figure 5E upper); they were also smaller by cable length (Figure S3A) and less polarized (Figure 5E lower). However, on average GABAergic neurons had more input neurons and downstream targets (Figure S3I)."
    - about:: [[GABA]], [[acetylcholine]], [[synapse count]]
    - note:: Predicted labels, in neurons selected as well reconstructed.
- GABAergic connections show a greater synaptic count than cholinergic ones, and sit slightly closer to the target neuron's primary branch point. ^c30
    - kind:: observation
    - where:: Results, "Comparing putative inhibitory and excitatory neurons"
    - quote:: "first, they show greater synaptic count (Figure S3F)"
    - quote:: "because they are located slightly closer to the target neuron’s primary branch point (Figure S3H)"
    - about:: [[synapse count]], [[synaptic strength per contact]], [[GABA]], [[acetylcholine]]
    - note:: No number in the text; it is in Figures S3F and S3H. For a model that gives every contact one weight, this says that the inhibitory connections carry more contacts, and the authors think inhibition from them may also be more powerful for where it sits on the dendrite.
- GABAergic neurons contain more mitochondria per volume than cholinergic or glutamatergic ones, and the authors take this as a possible sign of higher energy use and activity; they suggest that GABAergic neurons are more active and inhibit a wider array of targets, gating the output of cholinergic axons. ^c31
    - kind:: interpretation
    - where:: Results, "Comparing putative inhibitory and excitatory neurons"
    - quote:: "Additionally, GABAergic neurons had higher mitochondrial density than cholinergic or glutamatergic neurons (Figure S3C), which could indicate a higher level of energy use and neuronal activity."
    - quote:: "Together, this could mean that GABAergic neurons are more active and integrate a wider array of inputs to inhibit a wider array of downstream neurons than cholinergic neurons"
    - about:: [[GABA]], [[ongoing brain activity]], [[tonic inhibition]]
    - note:: No activity was measured; mitochondrial density is from the HemiBrain only.
- Cholinergic neurons often have large inhibitory inputs onto their axons (median excitation-inhibition balance of -0.16), while GABAergic neurons receive more excitatory than inhibitory drive onto their dendrites compared with cholinergic neurons. ^c32
    - kind:: observation
    - where:: Results, "Comparing putative inhibitory and excitatory neurons"
    - quote:: "Instead, cholinergic neurons often have large inhibitory inputs onto their axons (median, −0.16)."
    - quote:: "Lastly, GABAergic neurons received more excitatory than inhibitory drive onto their dendrites compared with cholinergic neurons (Figure S3E)."
    - about:: [[sign of transmission]], [[synapse count]]
    - note:: Balance is the share of input from acetylcholine minus the share from GABA and glutamate (Figure 5F legend), in contacts, with glutamate counted as inhibitory.
- Excitation-inhibition balance is defined as the proportion of excitatory (acetylcholine) input minus the proportion of inhibitory (GABA, glutamate) input. ^c33
    - kind:: definition
    - where:: Figure 5, legend, (F)
    - quote:: "excitation-inhibition balance (proportion of excitatory, acetylcholine, input minus the proportion of inhibitory input; GABA, glutamate)"
    - about:: [[sign of transmission]], [[glutamate]]
    - note:: Glutamate is counted as inhibitory in this measure, which is the very assumption in question for glutamate.
- Most presynapses are on the axon (median 76% in FlyWire, 70% in HemiBrain), but neurons place a large proportion of their output sites on their dendrites (median 23% and 30%). ^c34
    - kind:: measurement
    - where:: Results, "An overview of neurotransmitter usage in the nervous system"
    - quote:: "Although most presynapses are on the axon (FAFB-FlyWire: median 76%, SD, 21%; hemibrain: median 70%, SD, 21%), neurons had a large proportion of their output sites on their dendrites (FAFB-FlyWire: median 23%, SD, 21%; hemibrain: median 30%, SD, 21%)."
    - about:: [[synapse count]]
- Of the synaptic budget, axo-dendritic connections take 55% in FlyWire and 48% in HemiBrain, axo-axonic 22% and 20%, and dendro-dendritic 19% and 21%; putative inhibitory connections are two-thirds of the axo-axonic sub-budget. ^c35
    - kind:: measurement
    - where:: Results, "An overview of neurotransmitter usage in the nervous system"; Discussion, "Sign labeling across a whole-insect central nervous system"
    - quote:: "the majority of the synaptic budget is spent on axo-dendritic connections (FAFB-FlyWire: 55%; hemibrain: 48%), a large fraction is spent on axo-axonic connections (FAFB-FlyWire: 22%; HemiBrain: 20%) and a similar amount on dendro-dendritic connections (FAFB-FlyWire: 19%; hemibrain: 21%)"
    - quote:: "Putative inhibitory connections accounted for two-thirds of the axo-axonic sub-budget (Figure 5D)"
    - about:: [[synapse count]], [[sign of transmission]]
    - note:: In synaptic contacts. A model that treats each connection as a neuron-to-neuron weight does not tell a dendritic from an axonic contact.
- All presynapses of a ground-truth neuron were assumed to use the one small-molecule transmitter reported for the cell type in the literature. ^c36
    - kind:: model
    - where:: Results, "Assembling ground-truth neurotransmisson data"
    - quote:: "All presynapses for each neuronal reconstruction were assumed to use the single small-molecule transmitter reported in the literature (Figure 1B)."
    - about:: [[sign of transmission]], [[cotransmission]]
- A neuron's transmitter was taken as the most common synapse-level prediction among its presynapses; confidence is the mean over presynapses of the confusion-matrix value of the winning transmitter for each presynapse's prediction. ^c37
    - kind:: model
    - where:: Method details, "Neuron level transmitter prediction confidence"
    - quote:: "To calculate neuron-level transmitter predictions, we determined which synapse-level transmitter prediction was most common for each neuron."
    - about:: [[sign of transmission]]
- For conservative use, a neuron-level confidence threshold of about 0.62 for FlyWire and 0.53 for HemiBrain is suggested, one standard deviation below the mean among concurring matches. ^c38
    - kind:: interpretation
    - where:: Method details, "Advice for resource users"
    - quote:: "we suggest that if users wish to be conservative they could use a stringent neuron-level transmitter prediction confidence score threshold of $\sim$ 0.62 and $\sim$ 0.53 for FAFB-FlyWire and HemiBrain neurons respectively (1 s.d. lower than the mean score among concurring matches)"
    - about:: [[sign of transmission]]
- Of automatically detected presynapses in FAFB-FlyWire, 32% were erroneous on human review of 4,306 sampled; the chosen cleft-score threshold removes about 13% of valid and about 60% of erroneous detections. ^c39
    - kind:: measurement
    - where:: Method details, "Neuron level transmitter prediction confidence"
    - quote:: "32% of auto-detected presynapses were erroneous. Our chosen threshold eliminates $\sim$ 13% of valid presynapses and $\sim$ 60% of erroneous detections (Figure S1A)."
    - about:: [[synapse count]]
    - note:: Counts of synapses built on automatic detection carry this error; a higher share of those on the soma, primary neurite and cell body fibre were erroneous.
- After filtering, the raw number of presynapses per neuron differs between datasets: median 202 in FAFB-FlyWire and median 386 in HemiBrain. ^c40
    - kind:: measurement
    - where:: Method details, "Neuron skeletonization and axon-dendrite splits"
    - quote:: "The raw numbers of synapses after filtering can be quite different between the FAFB-FlyWire and HemiBrain datasets (FAFB-FlyWire: median 202, hemibrain: median 386)."
    - about:: [[synapse count]]
    - note:: Different animals and different synapse detectors; the neuron pools are not matched, so this is not a per-neuron comparison. Partly the cause is that HemiBrain neurons are often truncated.
- Simulating connectomes at whole-nervous-system scale may be possible with these predictions, but adding postsynaptic receptor expression can make brain models more accurate. ^c41
    - kind:: interpretation
    - where:: Discussion, "Sign labeling across a whole-insect central nervous system"
    - quote:: "Simulating connectomes directly[113] at a whole nervous system scale may be possible with our method (e.g., Shiu et al.[114]), but incorporating information on postsynaptic receptor expression can make brain models more accurate.[113]"
    - about:: [[whole-brain model]], [[glutamate receptors]], [[sign of transmission]]
- Before connection signs are accurate, the authors list as outstanding the transmitter mispredictions, other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic co-transmission, postsynaptic receptor expression and gap junctions. ^c42
    - kind:: interpretation
    - where:: Discussion, "Limitations of the study"
    - quote:: "Outstanding problems that must be solved before we have highly accurate connection signs minimally include: (1) the correction of transmitter mispredictions, (2) the prediction of other transmitters, notably histamine, tyramine, glycine, nitric oxide, and ∼53 different neuropeptides, (3) the annotation of monoaminergic co-transmission, (4) the annotation of peptidergic (co-)transmission, (5) the annotation of postsynaptic receptor expression, and (6) the annotation of gap junctions."
    - about:: [[sign of transmission]], [[cotransmission]], [[glutamate receptors]], [[electrical synapses]]
    - note:: No gap-junction result is given: electrical synapses are absent from every label and count in the article.
- Beyond the fast transmitters, the synaptic budget spent on axo-axonic connections and the skew of excitation to inhibition on axons suggest different circuit logic around axons and dendrites. ^c43
    - kind:: interpretation
    - where:: Discussion, "Sign labeling across a whole-insect central nervous system"
    - quote:: "This suggests that the nervous system may employ different circuit logic around axons compared with dendrites."
    - about:: [[sign of transmission]], [[synaptic strength per contact]]

## Leads

- Glutamate as an inhibitory transmitter through GluClAlpha in the olfactory system and the central complex: Liu WW, Wilson RI. Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system. Proc Natl Acad Sci USA 110:10294-10299 (2013); Lu J et al. Transforming representations of movement from body- to world-centric space. Nature 601:98-104 (2022); the article's references 89 to 92 and 115. Excitatory central glutamate: references 93, 95, 116 and 117. Neuromuscular junction: reference 94. For [[Q031 where glutamate excites|Q031]].
- The postsynaptic receptor expression the article says would improve sign: Kondo S et al. Neurochemical organization of the Drosophila brain visualized by endogenously tagged neurotransmitter receptors. Cell Rep 30:284-297 (2020); reference 177 and 124 in the article for receptors in the fan-shaped body; and the article's reference 119 for receptor localisation at the recipient sites.
- Single-cell RNA sequencing giving 44-45% cholinergic, 14-15% glutamatergic and 10-15% GABAergic neurons in the central brain: references 21 and 22 (Davie K et al., Cell 174:982-998 (2018); Croset V, Treiber CD, Waddell S. eLife 7 (2018)). The authors' own calculation of GluClAlpha expression uses reference 118.
- Acetylcholine, glutamate and GABA largely mutually exclusive in a neuron, and one of the three per hemilineage in the ventral nerve cord: Lacin H et al. Neurotransmitter identity is acquired in a lineage-restricted manner in the Drosophila CNS. eLife 8 (2019).
- Co-transmission of GABA and glutamate in a subset of lLN1 antennal lobe neurons to effect plasticity, and about 3% of the brain with mRNA for both machineries: references 104 and 21.
- A leaky integrate-and-fire model of the whole brain using these predictions as sign: Shiu PK et al. (2023 preprint, the article's reference 114); see [[Shiu 2024]] if its note is read for this.
- Co-transmission of nitric oxide, serotonin and glutamate in particular cell types (Mi15, Mi9, Mi4, C3, most octopaminergic neurons, PPL1 subsets): the article's references 21, 39, 78, 150 and 163. The sign of the effect of axo-axonic and dendritic compartments on connection strength: Liu TX et al. Connectomic features underlying diverse synaptic connection strengths and subcellular computation. Curr Biol 32:559-569 (2022), and reference 80.
- Supplementary: Data S1 (the ground-truth transmitter per cell type with its source), Data S7 (predictions against the literature per cell type) and the Zenodo files are in `data/` and were not read here.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cell.2024.03.016
- Directory: paper/
    - `PMC11106717.xml`: the full text as JATS XML, from Europe PMC (`https://www.ebi.ac.uk/europepmc/webservices/rest/PMC11106717/fullTextXML`). It is the publisher's version ("Elsevier Sponsored Documents"), open access, CC BY.
    - `PMC11106717.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. All 140 formulas (22 displayed) are written as LaTeX from the XML's MathML, and every one parses. Citation numbers are in square brackets. It has the legends of the 13 figures, the key resources table and the list of supplements; it has no pictures.
    - `neurotransmitter-classification-…-melanogaster.pdf`: the journal's PDF (45 pages), fetched by the user in a browser. It is here for the figures. It was not transcribed: this journal's PDFs carry text that gets maths wrong, and the XML does not. Of 448 sentences of the transcription (60 letters or more, no formula), 425 are in the PDF's text letter for letter; the two of the rest that were looked at are sentences the PDF's text interrupts with a page foot or with lettering from a figure.

### Data and code

- Link: https://doi.org/10.5281/zenodo.10593546 ("Supplemental Files for Eckstein and Bates et al., Cell (2024)", version 2.0.0, 2024-05-09, CC BY 4.0)
- Directory: data/zenodo-10593546/ (12 files, 12.53 GB; each file's md5 compared with the record's)
    - `supplemental_data_1.csv` to `supplemental_data_4.csv`, `supplemental_data_6.csv`, `supplemental_data_7.csv`, `supplemental_data_5.zip`, `supplemental_data_8.tar.gz`: taken to be the paper's Data S1 to S8, by their numbers and by the columns of the first (`cell_type, known_nt, known_nt_source, evidence`, which is how the paper describes Data S1: the ground truth by cell type with its source). Data S7 is the predictions against known transmitters by cell type. The two archives were not unpacked (pictures, by the paper's description).
    - `synister_fw_mat571_t11_synapses.feather` (7.7 GB): the prediction for every synapse of FAFB-FlyWire.
    - `hemibrain-v1.2-tbar-neurotransmitters.feather.bz2` (443 MB): the same for the hemibrain.
    - `Neuprint_Synapses_manc_v1.ftr` (3.9 GB): the same for MANC.
    - `synister-master.zip`: the code of the classifier.
- Not there to fetch: six files of the record (`gt_2021-12-08_…csv`) are empty, 0 bytes, by the record's own listing.
- Not fetched from the article page: Document S1 (supplemental references; the XML's reference list is in the transcription) and the journal's own copies of Data S1 to S8.
