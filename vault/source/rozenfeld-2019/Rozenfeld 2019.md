---
kind: source
key: rozenfeld-2019
title: "Muscarinic Modulation of Antennal Lobe GABAergic Local Neurons Shapes Odor Coding and Behavior"
authors: Rozenfeld E, Lerner H, Parnas M
year: 2019
journal: Cell Reports (2019)
doi: 10.1016/j.celrep.2019.10.125
stage: partial
text: paper/PMC6900217.md
conditions: Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.
read: 2026-11-20, for the model's footing; the whole of the main text and STAR Methods; the supplementary files not read; from the publisher's XML
---
Calcium imaging and a few whole-cell recordings in the antennal lobe, with drugs that block or activate the metabotropic muscarinic receptor mAChR-A, and a knock-down of that receptor in GABAergic local neurons (iLNs). The receptor excites the iLNs and holds up the ORN to iLN synapse against short-term depression; a small model of that synapse (depressing input into a leaky integrate-and-fire cell) asks why iLNs depress more than projection neurons (ePNs). Read for what bears on the sign of acetylcholine, depression, ongoing activity and the model's constants; the odour coding and valence results are left out.

## Conditions

- Animal: *Drosophila melanogaster*, both sexes ("Both male and female flies were used in all experiments"); strains are GAL4 lines (GH146 for ePNs, GH298, NP3056, LN674 and LN2 for iLNs, Orco for ORNs, MZ699 for iPNs, krasavietz for eLNs), mAChR-A-MiMIC-GAL4, and UAS-mAChR-A RNAi (TRiP.JF02725). Age: 2 to 4 days for the patch recordings, not stated otherwise. Raised on cornmeal agar, 12 h light/12 h dark, 25 °C.
- Imaging: two-photon, 30 Hz, GCaMP6f (GCaMP3 with GH146-QF in one experiment), a single plane of the whole antennal lobe or cell bodies; the signal is change in fluorescence over baseline (ΔF/F), a calcium signal, not voltage or spikes. Flies fixed with wax, cuticle and trachea removed, brain superfused with saline (95% O2, 5% CO2; 3 mM KCl, 1.5 mM CaCl2, 4 mM MgCl2, pH 7.3).
- Drugs applied from a pipette by pico injector: muscarine 10 μM, atropine 100 μM, tetrodotoxin 1 μM (as in the legends); some experiments used a 30 minute bath.
- Odours at 10^-1 dilution, about 5 x 10^-2 final (imaging); the odours were isoamyl acetate, 4-methylcyclohexanol, 3-octanol, linalool and apple cider vinegar, and 15 others for the iLN categories.
- Antennal nerve stimulation: 150 to 230 mA (as printed), each shock 50 μs, delivered through a suction pipette; 20 s trains at 1, 2 or 3 Hz.
- Patch: whole-cell current clamp of GH298-GAL4 iLN somata, pipettes 9 to 12 MΩ, 50 kHz sampling, 1 kHz filter; current steps from -40 pA to 100 pA, six trials per condition; a small constant hyperpolarizing current kept the membrane near -60 mV. No resting potential, input resistance or firing rate at rest is given as a number in the text.
- Numbers of flies are in each claim. Fits are two-exponent fits of peak ΔF/F against stimulus number; statistics are in Table S1 (not read).
- Behaviour: 5 to 10 flies post eclosion, starved 48 h (water only), ACV-fed for 2 days; open field arena 90 mm for 30 minutes, and a one-dimensional chamber at 25 °C.
- Model: after Nagel 2015 (see Leads); the parameters and equations are not in the text ("see source code").

## Claims

- Local application of the muscarinic antagonist atropine, which blocks mAChR-A, raised the resting (pre-stimulus) calcium signal of ePNs in the whole antennal lobe, in flies left unstimulated. ^c01
    - kind:: observation
    - where:: Results, "Blocking mAChR-A Increases ePN Odor Response"; Figure 1D
    - quote:: "These results were accompanied by an increase in the pre-stimulus basal activity (Figure 1D)."
    - about:: [[ongoing brain activity]], [[acetylcholine]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: GCaMP6f ΔF/F from GH146-GAL4 neurons, not spikes. The legend gives n = 19-29 flies, p < 0.01.
- A 30 minute bath of the mAChR-A agonist muscarine lowered both the baseline activity and the odour responses of ePNs, while a local puff of muscarine had no significant effect on either. ^c02
    - kind:: observation
    - where:: Results, "Blocking mAChR-A Increases ePN Odor Response"; Figures 1B-1D, S1A, S1B
    - quote:: "Local application of muscarine to the AL had no significant effect on ePN odor responses or on the basal fluorescence level (Figures 1B–1D). In contrast, 30 min of exposure to muscarine significantly reduced both baseline activity and odor responses (Figures S1A and S1B)."
    - about:: [[ongoing brain activity]], [[acetylcholine]]
    - note:: Calcium imaging of ePNs; the legend of Figure S1B (not given) is in the supplement. The authors say muscarine acts more slowly than acetylcholine.
- Atropine raised ePN odour responses in the whole antennal lobe, and the change differed between glomeruli and odours: for apple cider vinegar some ePN types (VA2, VA3) rose markedly more than others. ^c03
    - kind:: observation
    - where:: Results, "Blocking mAChR-A Increases ePN Odor Response"; Figure 1E
    - quote:: "In all of the odors examined, atropine application resulted in an overall increase in odor responses in the different glomeruli."
    - quote:: "for apple cider vinegar (ACV), atropine application generated a strong differential increase between ePN activities (Figure 1E), with some ePNs demonstrating a marked increase in neural activity compared to the other ePNs (e.g., VA2, VA3; Figure 1E)"
    - about:: [[acetylcholine]], [[tonic inhibition]]
- Blocking the muscarinic receptor therefore releases ePNs from a standing inhibition: the authors read the rise in ePN baseline and odour response as loss of inhibition by local neurons that the receptor keeps excited, and conclude the effect is a general ePN inhibition by mAChR-A. ^c04
    - kind:: interpretation
    - where:: Results, "Blocking mAChR-A Increases ePN Odor Response"
    - quote:: "mAChR-A is expressed in the AL and plays a functional role in both baseline activity and odor responses. It also differentially affects individual ePN activity while causing a general ePN inhibition."
    - about:: [[tonic inhibition]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Indirect: the evidence is imaging of ePNs plus knock-down in iLNs (^c09); inhibitory neurons were not recorded at rest.
- The mAChR-A-MiMIC-GAL4 driver labelled neurons throughout the brain, and no expression was seen in ePNs, iPNs or ORNs. ^c05
    - kind:: anatomy
    - where:: Results, "mAChR-A Is Expressed in a Subgroup of GABAergic iLNs"; Figure S2A
    - quote:: "mAChR-A-MiMIC-GAL4 drove GFP expression throughout the brain"
    - quote:: "No expression was detected in ePNs, iPNs, and ORNs (Figure S2A)"
    - about:: [[acetylcholine]], [[sign of transmission]]
- An average of 50.83 cells (STD 23.9, n = 6 flies) of the GABA-positive neurons in the lateral cluster of the antennal lobe were labelled by the mAChR-A driver; 20.2 antennal-lobe cells (STD 8.16, n = 5) that stained for choline acetyltransferase, and only 3.4 (STD 1.14, n = 5) that stained for the vesicular glutamate transporter, were also labelled. ^c06
    - kind:: anatomy
    - where:: Results, "mAChR-A Is Expressed in a Subgroup of GABAergic iLNs"; Figure 2A
    - quote:: "an average of 50.83 ± 23.9 cells (mean, STD, n = 6 flies) of the GABA<sup>+</sup> neurons in the AL lateral cluster co-localized with MiMIC-mAChR-A-GAL4"
    - quote:: "an average of 20.2 ± 8.16 AL cells (mean, STD, n = 5 flies) were also co-localized with neurons covered by the MiMIC-mAChR-A-GAL4 driver line"
    - quote:: "only an average of 3.4 ± 1.14 AL cells (mean, STD, n = 5 flies) were also co-localized with cells expressing MiMIC-mAChR-A-GAL4"
    - about:: [[GABA]], [[acetylcholine]], [[glutamate]]
    - note:: Antibody staining against GABA, ChAT and dvGlut. The cholinergic labelled cells are not in the typical ePN cluster.
- With action potentials blocked by tetrodotoxin (1 μM), muscarine raised the baseline calcium signal of two of four local-neuron driver lines tested (GH298-GAL4 and NP3056-GAL4), and of Orco-GAL4, and did not of iPNs (MZ699-GAL4), ePNs (GH146-GAL4) or eLNs (krasavietz-GAL4). ^c07
    - kind:: observation
    - where:: Results, "mAChR-A Is Expressed in a Subgroup of GABAergic iLNs"; Figure 2B, 2C
    - quote:: "Of 4 iLN driver lines tested—GH298-GAL4, NP3056-GAL4, LN674-GAL4, and LN2-GAL4—a significant increase in basal fluorescence level was observed for GH298-GAL4 and NP3056-GAL4 (Figure 2C). A significant effect was also observed for Orco-GAL4. No effect was observed for iPNs (MZ699-GAL4), ePNs (GH146-GAL4), or eLNs (krasavietz-GAL4) (Figure 2C)."
    - about:: [[acetylcholine]], [[sign of transmission]]
    - note:: n = 5-6 flies. The effect on Orco-GAL4 (ORNs) sits with the finding of no mAChR-A driver expression in ORNs (^c05); the text does not discuss it. Calcium rise in the cell body region under TTX shows a direct action on the cell, not that the cell fires.
- Knock-down of mAChR-A (to about 30% of its level) in GH298-GAL4 local neurons reduced the muscarine-induced calcium rise in those neurons. ^c08
    - kind:: observation
    - where:: Results, "mAChR-A Is Expressed in a Subgroup of GABAergic iLNs"; Figure S2D
    - quote:: "Knock down (KD) of mAChR-A in GH298-GAL4 using UAS-mAChR-A RNAi, which brings the mAChR-A level down to ∼30% of the original level ([Bielopolski et al., 2019]), reduced the effect of muscarine on those iLN Ca<sup>2+</sup>signals (Figure S2D)."
    - about:: [[acetylcholine]]
    - note:: The 30% figure is from another study (Bielopolski 2019).
- Knock-down of mAChR-A in GABAergic local neurons increased ePN odour responses, as atropine did; knock-down in ORNs or in ePNs had no significant effect on their own odour responses. ^c09
    - kind:: observation
    - where:: Results, "Knock Down of mAChR-A in iLNs Increases ePN Odor Response"; Figure 3
    - quote:: "KD of mAChR-A in iLNs increased ePN odor responses (Figure 3B)."
    - quote:: "KD of mAChR-A in ORNs or ePNs and imaging odor responses in ORNs or ePNs, respectively, had no significant effect on their odor responses (Figures 3C–3F)."
    - about:: [[acetylcholine]], [[tonic inhibition]]
    - note:: n = 10 (iLN), 7 (ORN), 7 (ePN) flies.
- The same receptor, mAChR-A, excites the GABAergic local neurons of the antennal lobe, where in Kenyon cells the authors had found it inhibitory. ^c10
    - kind:: interpretation
    - where:: Results, "Knock Down of mAChR-A in iLNs Increases ePN Odor Response"
    - quote:: "contrary to the inhibitory role we previously described for mAChR-A in Kenyon cells ([Bielopolski et al., 2019]), mAChR-A contributes to iLN activation"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: Bears on a rule that gives a connection its sign from the sender's transmitter alone: here one transmitter acting at one receptor type is excitatory in one cell class and inhibitory in another, by the authors' account. The Kenyon cell result is in the other paper (see Leads).
- The authors conclude that the iLNs act on ePNs through the ORNs rather than directly: iLNs most likely inhibit ORNs. ^c11
    - kind:: interpretation
    - where:: Results, "Knock Down of mAChR-A in iLNs Increases ePN Odor Response"
    - quote:: "these results do not suggest that iLNs act directly on ePNs, but rather it is most likely that iLNs inhibit ORNs"
    - about:: [[GABA]], [[sign of transmission]]
    - note:: Cites Olsen and Wilson 2008 and Root 2008 for this.
- Atropine decreased the peak amplitude of both ON and OFF odour responses of iLN cell bodies, though not uniformly across odours. ^c12
    - kind:: observation
    - where:: Results, "Pharmacologically Blocking mAChR-A Reduces iLN Odor Response"; Figure 5B, S5B
    - quote:: "When factored across all of the odors, blocking mAChR-A activity decreased the peak amplitudes of both ON and OFF neurons (Figure 5B)."
    - quote:: "The decreases seen were not uniform, with some odors being more susceptible to the reduction in mAChR-A activity (Figure S5B)."
    - about:: [[acetylcholine]], [[sign of transmission]]
    - note:: GCaMP6f in GH298-GAL4 somata; n = 991-1,049 peaks from 34 flies.
- Knock-down of mAChR-A in iLNs reduced iLN ON responses and had little or no effect on OFF responses, except for one odour (hexyl acetate). ^c13
    - kind:: observation
    - where:: Results, "KD of mAChR-A in iLNs Reduces iLN Odor Response"; Figures 5C, 5D
    - quote:: "Analysis of the ON and OFF responses revealed a reduction of iLN ON odor responses, but little or no effect on OFF odor responses (except in the case of hexyl acetate; Figures 5C and 5D)."
    - about:: [[acetylcholine]]
- Local neurons of the antennal lobe differ in their odour responses: about 789 iLN cell bodies were imaged, all 10 previously described response categories were found, and the share of cells in each category was similar between odours (average pairwise correlation 0.6). ^c14
    - kind:: observation
    - where:: Results, "iLN Odor Response Profile Is Heterogeneous and Odor Dependent"; Figure S4
    - quote:: "In total, ∼60 iLNs were tested for each odor, with 789 neurons tested across all of the odors."
    - quote:: "the proportion of cells in each category was conserved between odors, with an average pairwise correlation of 0.6 (Figure S4D)"
    - about:: [[ongoing brain activity]]
    - note:: Evoked responses (calcium), not rest. Included for how one cell class is not uniform; the categories (ON, OFF, inhibited, oscillatory, non-responding) are from earlier work.
- Stimulating the antennal nerve at 2 Hz for 20 s produced a depression of the iLN calcium response, and atropine made it larger; at 1 Hz the depression was only slightly changed. ^c15
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs and Increases the Excitability of iLNs"; Figures 6A, S6A
    - quote:: "Stimulation at 1 Hz elicited a decrease in the iLN responses, which was only slightly affected by atropine (Figure S6A). However, stimulation at 2 Hz produced a larger depression that was increased even further following atropine application (Figure 6A)."
    - about:: [[short-term plasticity]]
    - note:: ORN to iLN synapse inferred from the response of iLNs to nerve stimulation. n = 10 flies. Calcium imaging, not postsynaptic potentials.
- The depression of the iLN response over a train needed two exponentials to fit, and atropine changed only the slower component. ^c16
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figure 6A; Table S1
    - quote:: "2 exponents with different coefficients (Table S1) were required to best fit the kinetics of the STD. Atropine affected and reduced only the slower component (Figure 6A)."
    - about:: [[short-term plasticity]]
    - note:: The time constants are in Table S1, which was not read.
- Atropine at 3 Hz acted like at 2 Hz, and knock-down of mAChR-A in iLNs deepened the depression at 2 Hz. ^c17
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figures S6B, S6C
    - quote:: "we also examined atropine effects at 3-Hz stimulation, which produced similar results to those obtained for 2 Hz (Figure S6B)"
    - quote:: "mAChR-A KD in iLNs caused a strong depression when we stimulated ORNs at 2 Hz (Figure S6C)."
    - about:: [[short-term plasticity]]
    - note:: n = 10 flies for the 3 Hz atropine experiment (supplementary legend), 9 for the knock-down.
- Muscarine made the ORN to iLN response more stable at 2 and 3 Hz; at 1 Hz it had only a slight effect. ^c18
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figures 6B, S6D, S6E
    - quote:: "At stimulations of 2 and 3 Hz, muscarine caused an increase in the stability of the ORN to iLN synapse (Figures 6B and S6E). Although a depression of the ORN to iLN synapse was observed at 1 Hz, the addition of muscarine had only a slight effect (Figure S6D)."
    - about:: [[short-term plasticity]]
- Knock-down of mAChR-A reduced the iLN response to a single antennal-nerve shock at high stimulus intensities and not at a low one. ^c19
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figure S6F
    - quote:: "Whereas for high-stimulation intensities mAChR-A KD reduced iLN response, mAChR-A KD had no effect at a low-stimulation intensity (Figure S6F)."
    - about:: [[acetylcholine]], [[short-term plasticity]]
    - note:: The authors suggest the receptor needs stronger ORN input to be recruited.
- The drug effects on depression run opposite at the ORN to ePN synapse: atropine increased the depression of the ORN to iLN response and decreased that of the ORN to PN response; muscarine did the reverse. ^c20
    - kind:: observation
    - where:: Figure 6 legend (A to D)
    - quote:: "Application of the mAChR-A antagonist, atropine, increases the STD of the ORN to iLN synapse (A), but decreases the STD of the ORNs to PNs synapse (C). In contrast, the mAChR-A agonist, muscarine, decreases the STD of the ORN to iLN synapse (B), but increases the STD of the ORN to ePN synapse (D)."
    - about:: [[short-term plasticity]]
    - note:: n = 8-10 flies each. The authors take the ePN change to follow from the change in iLN inhibition, and so not to be a property of the ORN to ePN synapse.
- Muscarine increased the calcium response of iLNs to a single short antennal-nerve stimulation, and did not when mAChR-A was knocked down in iLNs. ^c21
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figures 6E, S6G
    - quote:: "Muscarine increased the excitability of iLNs to a single stimulation (Figure 6E), but not when mAChR-A was KD in iLNs (Figure S6G)."
    - about:: [[acetylcholine]]
    - note:: n = 9 flies.
- In whole-cell current clamp recordings of iLNs, muscarine raised the baseline firing and the firing in response to injected current; the maximum firing rate was not changed. ^c22
    - kind:: measurement
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figure 6F
    - quote:: "Following muscarine application, a clear increase in baseline activity and in response to current injection is observed (Figure 6F). The maximal firing rate was not affected (Figure 6F)."
    - about:: [[spontaneous firing rate]], [[acetylcholine]]
    - note:: n = 13 cells. The text gives no firing rate in Hz; the values are in Figure 6F, not looked at. The cell was held by a small hyperpolarizing current near -60 mV. Saline alone did not change firing (Figure S6H).
- Application of saline in place of muscarine did not change iLN firing rates. ^c23
    - kind:: observation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Figure S6H
    - quote:: "Using the same protocol with saline application did not change iLN firing rates (Figure S6H)."
    - about:: [[spontaneous firing rate]]
    - note:: A control for ^c22; n = 10 in the supplementary legend.
- The authors conclude that muscarinic activation raises iLN excitability, which may counter the depression of the synapse from ORNs, and that the receptor acts in the iLN itself and not through the circuit. ^c24
    - kind:: interpretation
    - where:: Results, "mAChR-A Stabilizes the Synapse between ORNs and iLNs..."; Discussion
    - quote:: "Taken together, mAChR-A activation increases iLN excitability, and the effect of mAChR-A is mainly monosynaptic in iLNs."
    - about:: [[short-term plasticity]], [[acetylcholine]]
    - note:: "monosynaptic" is the authors' word for an effect in the iLN itself.
- A slower effect of the receptor, on the scale of seconds, is distinguished by the authors from the faster intrinsic transience of iLNs (hundreds of milliseconds); a slow presynaptic depression over tens of seconds in ORNs is also described. ^c25
    - kind:: interpretation
    - where:: Discussion
    - quote:: "The intrinsic properties of iLNs were shown to affect odor responses at the scale of hundreds of milliseconds ([Nagel and Wilson, 2016]), whereas the effects of mAChR-A on iLNs occur on the timescale of seconds (Figure 6)."
    - about:: [[short-term plasticity]], [[spike-frequency adaptation]]
    - note:: The hundreds-of-milliseconds figure is from Nagel and Wilson 2016, not measured here; see Leads.
- Model: ORN firing rates are passed through the depression function of Nagel 2015, summed over 20 simulated ORNs into one input, and fed into a leaky integrate-and-fire neuron; the same depression rule is used for ePNs and iLNs, which differ only in their input. ^c26
    - kind:: model
    - where:: Results, "iLNs Are More Susceptible to Depression Due to Asynchronous ORN Input"; Figure 7A legend; STAR Methods, "Computational model"
    - quote:: "ORN firing rates were first convolved with a previously described depression (A(t)) model ([Nagel et al., 2015]), summed across 20 simulated ORNs, g(t), and then fed into a simple leaky integrate and fire model neuron (Vm(t))."
    - quote:: "but with the same depression rule for both neuron types (Figure 7A)"
    - about:: [[short-term plasticity]], [[synaptic strength per contact]]
    - note:: No value of threshold, membrane time constant, reset or depression constant is printed ("For detailed model parameters and equations see source code"). 100 repetitions averaged per condition.
- Model input values: the ePN received ORN input at 140 Hz with a maximal jitter of onset of 10 ms; the iLN received ORN input at rates from 45 to 140 Hz, jitter 10 ms; in a second case rates for iLN ranged 85 to 180 Hz (mean 132.5); in a third case both at 140 Hz with jitter 10 ms or 30 ms. ^c27
    - kind:: model
    - where:: Figure 7 legend (B, C, D)
    - quote:: "ePN Hz<sub>1</sub> was 140 Hz and Φ(t) was 10 ms. iLN Hz<sub>i</sub> ranged from 45 to 140 Hz and Φ(t) was 10 ms."
    - quote:: "iLN Hz<sub>i</sub> ranged from 85 to 180, with an average of 132.5"
    - quote:: "Φ(t) was 10 ms and in the second case, Φ(t) was 30 ms"
    - about:: [[short-term plasticity]]
    - note:: The first quote is the legend for panel B and the second for panel C.
- Model result: with the same depression rule, iLNs fed ORN input of differing and asynchronous rates depressed more than ePNs fed uniform input; matching the average input rate removed the difference, and raising onset asynchrony at equal rates greatly increased the depression. ^c28
    - kind:: model
    - where:: Results, "iLNs Are More Susceptible to Depression Due to Asynchronous ORN Input"; Figures 7B-7D
    - quote:: "iLNs that receive input from ORNs with asynchronous firing rates (Figure 7A, right) are more susceptible to STD than are ePNs (Figure 7B)."
    - quote:: "Forcing the average firing rate of the ORN input to iLNs to be similar to that of the ORN input to ePNs results in no difference in STD (Figure 7C)."
    - quote:: "Using ORN input of the same class to the post-synaptic neuron (i.e., with identical firing rate) but with increased asynchrony of ORN response onset dramatically increases STD (Figure 7D)."
    - about:: [[short-term plasticity]], [[synapse count]]
    - note:: A property of the model; the model was not checked against recordings of postsynaptic cells in this article.
- Model assumption stated about wiring: each ePN is usually uniglomerular and receives input from all or most ORNs of one class, while iLNs are multiglomerular and sample fewer ORNs of the same class, so ePNs receive a more homogeneous input. ^c29
    - kind:: anatomy
    - where:: Results, "iLNs Are More Susceptible to Depression Due to Asynchronous ORN Input"
    - quote:: "Each ePN is usually uniglomerular and receives synaptic input from all or most ORNs belonging to the same class. iLNs, in contrast, are multiglomerular and sample fewer ORNs of the same class (Figure 7A)"
    - about:: [[synapse count]], [[short-term plasticity]]
    - note:: The text cites others for this (Berck 2016, Chou 2010 and more); it is the premise of the model, not measured here. Whether the number of contacts is what makes a synapse depress is a hypothesis of the model.
- Knock-down of mAChR-A in iLNs did not change the walking velocity of flies in the one-dimensional chambers in the absence of odour. ^c30
    - kind:: observation
    - where:: Results, "Knock Down of mAChR-A in iLNs Affects Odor Valence"; Figure S3C
    - quote:: "we tested the walking velocity of the flies in the absence of odor in the 1D chambers and found no effect (Figure S3C)"
    - about:: [[spontaneous behaviour]]
    - note:: n = 42-52 flies (supplementary legend). No number for the velocity is in the text. A control, not a result about what a fly alone does.

## Leads

- Nagel KI, Hong EJ, Wilson RI. Synaptic and circuit mechanisms promoting broadband transmission of olfactory stimulus dynamics. Nat Neurosci 18:56-65 (2015). The depression model of the ORN synapse the model here is built on, and the report that iLNs are more intrinsically depressible than ePNs: "iLNs have been shown to be more intrinsically depressible than ePNs".
- Nagel KI, Wilson RI. Mechanisms underlying population response dynamics in inhibitory interneurons of the Drosophila antennal lobe. J Neurosci 36:4325-4338 (2016). Electrophysiology of iLN response types and their intrinsic transience (hundreds of milliseconds).
- Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. Neuron 58:401-413 (2008); Martelli C, Fiala A. Slow presynaptic mechanisms that mediate adaptation in the olfactory pathway of Drosophila. eLife 8:e43735 (2019). Strong short-term depression at ORN synapses; the slow presynaptic depression over tens of seconds.
- Bielopolski N et al. Inhibitory muscarinic acetylcholine receptors enhance aversive olfactory learning in adult Drosophila. eLife 8:e48264 (2019). mAChR-A inhibitory in Kenyon cells, against excitatory in iLNs here (^c10).
- Collin C et al. Two types of muscarinic acetylcholine receptors in Drosophila and other arthropods. Cell Mol Life Sci 70:3231-3242 (2013). mAChR-A coupled to Gq, mAChR-B (Gi/o) 1,000-fold less sensitive to muscarine.
- Liu WW, Wilson RI. Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system. PNAS 110:10294-10299 (2013), cited for glutamatergic iLNs; bears on the sign of glutamate (Q031).
- Olsen SR, Wilson RI. Lateral presynaptic inhibition mediates gain control in an olfactory circuit. Nature 452:956-960 (2008); Root CM et al. Neuron 59:311-321 (2008). GABAergic iLNs inhibit ORN terminals.
- Egea-Weiss A et al. iScience 4:76-83 (2018): precision of spike timing across ORNs, cited for the less synchronised ORN input to iLNs.
- Supplementary files not read for this note: Table S1 (the two-exponent fit coefficients of the depression, and all statistics) and Tables S2 and S3 (overlap counts; iLN category percentages), in `data/supplementary/mmc1.md` and `mmc4.md`. The GitHub code (https://github.com/Eyal-ro) holds the model's parameters; not fetched.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.celrep.2019.10.125
- By Europe PMC's record: Muscarinic Modulation of Antennal Lobe GABAergic Local Neurons Shapes Odor Coding and Behavior. *Cell reports*, 2019. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC6900217.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6900217.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 20 files, 27.8 MB. 16 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc2.xlsx`, `mmc3.mp4`, `mmc4.pdf`.

### Data and code

- The article's own statement, as the file has it: "Lead Contact and Materials AvailabilityFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact, Moshe Parnas (mparnas@tauex.tau.ac.il). Flies generated for this paper will be available upon request. Data and Code AvailabilityThe data and code used to generate Figures 1, 2, 3, 4, 5, and 6 are available from the Lead Contact on request.The code used to generate the computational model and the details regarding the generation of the mAChR-A-MiMIC-GAL4 driver line is available on GitHub (https://github.com/Eyal-ro)."
- https://github.com/Eyal-ro: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 20,723 characters from 13 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 6, 12 and 13 of 13, by a helper. One unit and Tables S2 and S3, cell by cell: all right as they stood; nothing changed.
- `data/supplementary/mmc4.pdf` → `mmc4.md` beside it: 115,166 characters from 31 pages; 14 places to settle against the page. Compared with the pages: 2026-11-18. Pages 3 to 5, 7 to 11, 15 to 18, 30 and 31 of 31, by a helper, and two quantities a second time by the agent that ran the check. The document is the article with its STAR Methods and supplement. Corrected: μM where the text had mM for the drugs (TTX 1 μM, muscarine 10 μM, atropine 100 μM), 50 μs for 50 ms, 1 μm for 1 mm, 9-12 MΩ, −40 pA, −60 mV, four tildes, three degree signs, 10⁻¹ and 5X10⁻², the charges of the ions. Tables S2 and S3 right in every cell. Not compared: pages 19 to 29 (Figures S1 to S6 and their legends), whose text has its units right. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
