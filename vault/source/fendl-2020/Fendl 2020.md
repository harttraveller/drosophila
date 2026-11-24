---
kind: source
key: fendl-2020
title: "Conditional protein tagging methods reveal highly specific subcellular distribution of ion channels in motion-sensing neurons"
authors: Fendl S, Vieira RM, Borst A
year: 2020
journal: eLife 2020
doi: 10.7554/eLife.62953
stage: partial
text: paper/PMC7655108.md
conditions: Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.
read: 2026-11-20, for which cells carry which receptors; Abstract, Introduction, Results, Discussion, Table 1 and figure legends, and the methods on fly strains; from the publisher's XML. The supplementary transcription (transparent reporting form) holds nothing on the matter. Read again 2026-11-20, for the eye, from light to the motion detectors: the Introduction, the FlpTag results on para and Ih, and the Discussion, for the detector mechanism and the signs and delays of T4/T5 inputs; from the publisher's XML.
---
GFP-tagged receptor subunits (GluClα, Rdl, Dα7, Gaba-b-r1) were put in the motion-sensing neurons T4 and T5 of the fly's optic lobe, either by overexpression from a UAS line or, for GluClα and Gaba-b-r1, from a conditional tag in the gene itself (FlpTag), and imaged by confocal microscopy. The article reports which cells and which parts of a cell carry the tagged protein, and compares puncta counts with the synapse counts of an electron microscopy reconstruction (Shinomiya 2019). It is the optic lobe, not the central brain; only T4 and T5 (and, as controls, L1, T1 and Mi1) were examined.

## Conditions

- Animal: *Drosophila melanogaster*, raised at 25 °C and 60% humidity on cornmeal agar, 12 h light and dark. Sex and age of the animals imaged: not stated.
- Cells: T4 and T5 neurons (driver R42F06-Gal4 for both, split-Gal4 lines for T4 or T5 alone); controls in L1, T1 and Mi1. Pan-neuronal driver R57C10-Gal4.
- Protein seen by native GFP fluorescence on a Leica SP8 confocal microscope (anti-Dα7 antibody only in one control). Single cells labelled by heat-shocking pupae (5 to 8 min at 37 °C).
- Two kinds of tag: overexpression from a UAS line (GluClα, Rdl, Dα7), which can mislocalise, and the conditional tag in the gene (FlpTag; GluClα and Gaba-b-r1 worked; the FlpTag lines for Rdl and Dα7 showed no GFP). The Rdl and Dα7 results are therefore from overexpression alone.
- Numbers: puncta counts per dendrite with n of 5 to 18 dendrites (given in each claim); EM synapse counts are n = 20 and a personal communication from K. Shinomiya, May 2020.
- Presence of a protein is read from where GFP is seen; there is no threshold or probability, and the article gives no rate of error.

## Claims

- GluClα, the glutamate-gated chloride channel subunit, is found in the dendrites of T4 neurons in the medulla, as discrete puncta, when a tagged copy is expressed in T4/T5. ^c01
    - kind:: observation
    - where:: Results, "Subcellular localization of the inhibitory glutamate receptor GluClα in T4/T5 neurons"; Figure 2A; Table 1
    - quote:: "We found GluClα in T4 dendrites of the medulla, where it is distributed in discrete puncta"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Overexpression from a UAS line, confirmed in the endogenous gene by FlpTag (see the claim on FlpTag).
- T5 neurons have no GluClα in their dendrites in the lobula. ^c02
    - kind:: observation
    - where:: Results, "Subcellular localization of the inhibitory glutamate receptor GluClα in T4/T5 neurons"; Figure 2A and 2C
    - quote:: "Conversely, T5 dendrites are completely devoid of GluClα signal"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The same article counts T5 as getting no glutamatergic input on its dendrites (a result of electron microscopy, in its Leads).
- Both T4 and T5 neurons carry GluClα in their axon terminals in the lobula plate. ^c03
    - kind:: observation
    - where:: Results, "Subcellular localization of the inhibitory glutamate receptor GluClα in T4/T5 neurons"; Figure 2B and 2C; Table 1
    - quote:: "with these specific driver lines, both T4 and T5 neurons express the glutamate receptor in their axon terminals in the lobula plate"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: So a cell with GluClα at one place need not have it at another; the same cell type is receptive to glutamate at its terminals and not at its dendrites (T5).
- In single T4 dendrites GluClα sits mostly at the distal tips, in all four T4 subtypes. ^c04
    - kind:: observation
    - where:: Results, "Subcellular localization of the inhibitory glutamate receptor GluClα in T4/T5 neurons"; Figure 2D and 2E
    - quote:: "GluClα was predominantly localized to the distal tips, which holds true for all four T4 subtypes"
    - about:: [[glutamate receptors]]
    - note:: Place on the dendrite, not a count of receptors.
- A T4 dendrite carries on average 20.5 GluClα puncta (SD 4.98, n = 8 dendrites), against 23.0 glutamatergic input synapses from Mi9 per T4 cell in electron microscopy (SD 9.34, n = 20); the two do not differ (t-test, p = 0.37). ^c05
    - kind:: measurement
    - where:: Results; Figure 2F legend
    - quote:: "The number of GluClα-puncta per T4 cell dendrite (mean: 20.5 puncta) matches closely the number of glutamatergic input synapses made by Mi9 onto one T4 cell"
    - quote:: "(mean ± SD = 20.5, 4.98 [n = 8])"
    - about:: [[glutamate receptors]], [[synapse count]]
    - note:: The EM numbers are a personal communication from K. Shinomiya, May 2020, not published in this article.
- The GluClα puncta are taken to be single postsynaptic receptor clusters, each at one Mi9 to T4 synapse. ^c06
    - kind:: interpretation
    - where:: Results; Figure 2F
    - quote:: "This suggests that every GluClα-punctum resolved by confocal microscopy in individually labeled T4 dendrites represents one postsynaptic GluClα receptor cluster corresponding to one Mi9-T4 synapse."
    - about:: [[glutamate receptors]], [[synapse count]]
    - supports:: [[Fendl 2020#^c05]]
- GluClα protein is not detected in T1, a cell type said by an RNA-sequencing study to lack GluClα transcripts. ^c07
    - kind:: observation
    - where:: Results; Figure 2 supplement 1E
    - quote:: "we could not detect significant levels of GluClα::GFP protein in T1"
    - about:: [[glutamate receptors]]
    - note:: A control for the overexpression line: the protein is not seen where the transcript is not. The RNA-sequencing result is from Davis 2020 (see Leads).
- Endogenous GluClα, tagged in the gene (FlpTag), has the same distribution as the overexpressed copy: in T4 dendrites, not in T5 dendrites, and in the axon terminals of both. ^c08
    - kind:: observation
    - where:: Results, "FlpTag line for GluClα"; Figure 5B to 5D
    - quote:: "GluClα is localized to T4 dendrites, the T5 dendrite area is devoid of GluClα signal, and T4/T5 axon terminals in the lobula plate co-localize with GluClα"
    - about:: [[glutamate receptors]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The strongest evidence in the article, since it reads the receptor at its own gene.
- Pan-neuronally, GluClα is seen in all neuropils of the optic lobe. ^c09
    - kind:: observation
    - where:: Results; Figure 2 supplement 1A and 1B
    - quote:: "We observed broad expression of GluClα throughout all neuropils of the optic lobe in both genotypes"
    - about:: [[glutamate receptors]]
    - note:: Both genotypes are the MiMIC protein trap in the gene and the pan-neuronal UAS line.
- T4 is concluded to receive an inhibitory glutamatergic input from Mi9, through GluClα. ^c10
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "Here, we found that T4 cells receive an inhibitory, glutamatergic input from Mi9 via GluClα"
    - about:: [[sign of transmission]], [[glutamate receptors]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The sign is inferred from GluClα being a chloride channel and being placed where Mi9 makes synapses; no recording of Mi9 to T4 is in this article. The authors add that if the preferred direction enhancement they discuss is not real, the role of Mi9 and GluClα must be reconsidered.
- GluClα in T4 and T5 axon terminals is suggested to be a place where lobula plate intrinsic neurons (LPi) inhibit T4 and T5 presynaptically. ^c11
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "LPi neurons could also inhibit T4/T5 neurons presynaptically at their axon terminals via GluClα in order to further sharpen the flow-field selectivity of lobula plate tangential cells"
    - about:: [[sign of transmission]], [[glutamate receptors]]
    - note:: A suggestion; not tested.
- The GABA-A receptor subunit Rdl is found in the dendrites of both T4 and T5, and not in their axon terminals, when a tagged copy is expressed in T4/T5. ^c12
    - kind:: observation
    - where:: Results, "Rdl localizes to T4/T5 dendritic compartments receiving GABAergic input"; Figure 3A; Table 1
    - quote:: "revealed Rdl expression in both T4/T5 dendrites, but not in the axon terminals"
    - about:: [[GABA]], [[sign of transmission]]
    - note:: From overexpression only: the FlpTag line for Rdl showed no GFP, and an anti-HA staining of an older Rdl::HA line was too weak. The other ionotropic GABA subunits, Lcch3 and Grd, were not examined.
- On single T4 and T5 dendrites Rdl is at the proximal base, mostly in strong clusters, and less in the central area and toward the tips. ^c13
    - kind:: observation
    - where:: Results, "Rdl localizes to T4/T5 dendritic compartments receiving GABAergic input"; Figure 3B to 3D
    - quote:: "We found Rdl on the proximal base and in the central area of both T4 and T5 dendrites across all four subtypes"
    - quote:: "On the proximal base most of the Rdl-signal was arranged in strong discrete clusters, whereas sparse puncta localized to the central area and toward the distal tips."
    - about:: [[GABA]], [[sign of transmission]]
- A T4 dendrite carries on average 40.4 Rdl puncta (SD 12.17, n = 18) and a T5 dendrite 42.2 (SD 8.88, n = 10), against 40.5 (SD 7.67) and 37.0 (SD 8.05) GABAergic input synapses per T4 and T5 cell in electron microscopy (n = 20 each); neither pair differs (t-test, p = 0.99 and p = 0.13). ^c14
    - kind:: measurement
    - where:: Figure 3E legend; Results
    - quote:: "T4 (mean ± SD = 40.4, 12.17 [n = 18]) and T5 dendrites (mean ± SD = 42.2, 8.88 [n = 10])"
    - quote:: "T4 (mean ± SD = 40.5, 7.67 [n = 20]) and T5 (mean ± SD = 37.0, 8.05 [n = 20])"
    - quote:: "(p=0.99 and p=0.13 respectively, t-test)"
    - about:: [[GABA]], [[synapse count]]
    - note:: EM numbers are a personal communication, K. Shinomiya, May 2020.
- Overexpressed Rdl is not detectable in the dendrites of the lamina neuron L1, a cell said by RNA sequencing not to express Rdl; the protein stays in the cell body. ^c15
    - kind:: observation
    - where:: Results; Figure 3 supplement 1
    - quote:: "Rdl signal is not detectable in L1 dendrites"
    - about:: [[GABA]]
    - note:: A control for the line. The RNA-sequencing result is from Davis 2020 (see Leads).
- T4 and T5 are concluded to receive GABAergic inhibition through Rdl on their dendrites. ^c16
    - kind:: interpretation
    - where:: Results, "Rdl localizes to T4/T5 dendritic compartments receiving GABAergic input"
    - quote:: "Taken together, both T4 and T5 neurons receive GABAergic inhibition via Rdl receptors on their dendrites."
    - about:: [[sign of transmission]], [[GABA]]
    - note:: Inferred from Rdl being a chloride channel (a result of another study, in Leads); no recording is shown.
- The nicotinic subunit Dα7, expressed from a UAS line in T4/T5, is found in the dendrites of both T4 and T5 and not in their axon terminals. ^c17
    - kind:: observation
    - where:: Results, "Dα7 localizes to T4/T5 dendritic compartments receiving cholinergic input"; Figure 4A; Table 1
    - quote:: "revealed the distribution of Dα7 to both T4 and T5 dendrites while their axon terminals remained devoid"
    - about:: [[acetylcholine]], [[sign of transmission]]
    - note:: From overexpression only; the FlpTag line for Dα7 showed no GFP.
- On single T4 and T5 dendrites Dα7 is along the central area and the distal tips, and absent from the proximal base. ^c18
    - kind:: observation
    - where:: Results; Figure 4B to 4D
    - quote:: "Dα7 was distributed along the central area and distal tips of both T4 and T5 dendrites whereas the proximal base of the dendrite was completely devoid of Dα7 signal"
    - about:: [[acetylcholine]]
- A T4 dendrite carries on average 92.67 Dα7 puncta (SD 18.67, n = 6) and a T5 dendrite 110.6 (SD 21.53, n = 5), against 86.45 (SD 14.37) and 160.50 (SD 26.93) cholinergic input synapses per T4 and T5 cell in electron microscopy (n = 20 each); the T4 pair does not differ (p = 0.46) and the T5 pair does (p = 2.1e-4, t-test). ^c19
    - kind:: measurement
    - where:: Figure 4E legend
    - quote:: "T4 (mean ± SD = 92.67, 18.67 [n = 6]) and T5 dendrites (mean ± SD = 110.6, 21.53 [n = 5])"
    - quote:: "T4 (mean ± SD = 86.45, 14.37 [n = 20]) and T5 (mean ± SD = 160.50, 26.93 [n = 20])"
    - quote:: "(p=0.46 and p=2.1e-4 respectively, t-test)"
    - about:: [[acetylcholine]], [[synapse count]]
    - note:: The running text gives 88.4 puncta against 86.9 synapses for T4 and "60 synapses less" for T5; the legend's numbers differ slightly and are the ones kept here.
- T5 dendrites have about 60 cholinergic input synapses (from Tm9, at the distal tips) with no matching Dα7 puncta; they are suggested to act through other receptors, such as muscarinic ones. ^c20
    - kind:: interpretation
    - where:: Results, "Dα7 localizes to T4/T5 dendritic compartments receiving cholinergic input"
    - quote:: "These 60 synapses could potentially be formed via different cholinergic receptors other than Dα7, for instance muscarinic ACh receptors"
    - about:: [[acetylcholine]], [[sign of transmission]]
    - note:: A suggestion, not tested.
- Dα7 overexpressed in Mi1, a cell said by RNA sequencing not to express Dα7, goes to medulla layers 1 and 5, where Mi1 receives cholinergic input. ^c21
    - kind:: observation
    - where:: Results; Figure 4 supplement 1D
    - quote:: "When UAS-Dα7::GFP was overexpressed in Mi1, Dα7 localized to layers 1 and 5 of the medulla, where the dendrites of Mi1 neurons arborize and receive cholinergic input from L3 and L5"
    - about:: [[acetylcholine]]
    - note:: So the overexpressed Dα7 shows where a cell has cholinergic synapses and not whether that cell makes Dα7.
- The tagged Dα7 line marks nicotinic acetylcholine receptors in general and cannot show which subunits a synapse has. ^c22
    - kind:: interpretation
    - where:: Results, "Dα7 localizes to T4/T5 dendritic compartments receiving cholinergic input"
    - quote:: "the UAS-Dα7::GFP line cannot be used to define the exact composition of ACh receptor subunits of cholinergic synapses, but labels (nicotinic) ACh receptors in general"
    - about:: [[acetylcholine]]
    - note:: A limit of the method, and so of claims c17 to c19: they show cholinergic sites on T4 and T5, not Dα7 as such.
- Overexpressed Dα7 is stronger in medulla layer 10 and lobula layer 1 than the endogenous protein, as judged by an antibody and by a Trojan-Gal4 line. ^c23
    - kind:: observation
    - where:: Results; Figure 4 supplement 1A to 1C
    - quote:: "under UAS-driven overexpression, the levels of Dα7 are increased compared to endogenous Dα7 levels in M10 and Lo1"
    - about:: [[acetylcholine]]
    - note:: Qualitative; shows that the endogenous Dα7 signal in T4/T5 layers is weak.
- The GABA-B receptor subunit Gaba-b-r1, tagged in the gene (FlpTag), is not seen in T4/T5 dendrites or axons, although it is seen across the optic lobe. ^c24
    - kind:: observation
    - where:: Results, "FlpTag lines for Gaba-b-r1, para and Ih"; Figure 6A and 6B; Table 1
    - quote:: "we could not observe any Gaba-b-r1::GFP signal in T4/T5 dendrites or axons"
    - quote:: "Gaba-b-r1 is expressed throughout all neuropils with strongest signal in the outer distal layers of the medulla and the medial part of the lobula"
    - about:: [[GABA]]
    - note:: A negative result; the article does not give a detection limit.
- Gaba-b-r1 transcripts were reported in T4/T5 by RNA sequencing, and the protein could not be confirmed there. ^c25
    - kind:: observation
    - where:: Results, "FlpTag lines for Gaba-b-r1, para and Ih"
    - quote:: "Although RNAseq studies detected Gaba-b-r1 mRNA in T4/T5 neurons"
    - quote:: "we could not confirm this result at the protein level"
    - about:: [[GABA]]
    - contradicts:: [[Fendl 2020#^c24]]
    - note:: Not a contradiction in the strict sense: it records that the transcript and the tagged protein disagree for this cell type. The RNA-sequencing studies are Pankova 2016 and Davis 2020 (see Leads).
- RNA sequencing is judged not to settle which receptors a cell uses at which input: transcript and protein levels are not tied, and transcripts carry no place in the cell. ^c26
    - kind:: interpretation
    - where:: Introduction
    - quote:: "RNA-sequencing studies do not unambiguously answer the above question for two reasons"
    - quote:: "standard RNA-sequencing techniques cannot provide spatial information about receptor localizations"
    - about:: [[sign of transmission]], [[whole-brain model]]
    - note:: The point matters for reading any table of transcripts by cell type as a table of receptors.
- A receptor's place on a cell is said to be able to change which input is excited or inhibited, so that transcripts alone can mislead about the sign of a connection. ^c27
    - kind:: interpretation
    - where:: Outlook
    - quote:: "recent RNAseq studies lacked information about spatial distributions of transmitter receptors which can change the whole logic of wiring patterns and underlying synaptic signs"
    - about:: [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Mi9 is said to turn an OFF signal into an ON signal in T4 by an inhibitory glutamatergic synapse: Mi9, with an OFF-center receptive field, inverts the polarity from Mi9-OFF to T4-ON. ^c28
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "this glutamatergic synapse will invert the polarity from Mi9-OFF to T4-ON"
    - about:: [[motion detection]], [[visual interneuron responses]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The OFF-center receptive field of Mi9 is a result of other studies (Leads); no recording is in this article.
- In darkness Mi9 is expected to inhibit T4 through glutamate and GluClα, and the inhibition is released when an ON edge moves into the receptive field. ^c29
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "Theoretically, in darkness, Mi9 inhibits T4 via glutamate and GluClα, and this inhibition is released upon an ON-edge moving into its receptive field."
    - about:: [[motion detection]], [[visual interneuron responses]], [[graded transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Implies that Mi9 releases glutamate at rest, in the dark. Reasoning from the receptor's place, not measured here.
- Closing the chloride channels when Mi9's inhibition is released raises T4's input resistance and so is said to amplify a following excitatory input from Mi1 and Tm3, a mechanism a modelling study (Borst 2018) found able to account for preferred direction enhancement in T4. ^c30
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "The concomitant closure of chloride channels and subsequent increased input resistance in T4 cells results in an amplification of a subsequent excitatory input signal from Mi1 and Tm3."
    - about:: [[motion detection]], [[input resistance]], [[visual system model]]
    - note:: The authors add that some studies found no preferred direction enhancement in T4/T5, the enhancement seen with GCaMP possibly coming from a non-linear calcium-to-voltage step; if so, the role of Mi9 and GluClα must be reconsidered (Gruntman 2018 and 2019, Wienecke 2018, as cited).
- Rdl on the proximal base of T4 and T5 dendrites, on the null side, is said to be the synaptic basis of null direction suppression. ^c31
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "T4 and T5 neurons possess the inhibitory GABA receptor subunit Rdl mainly on the proximal base on the null side of their dendrites, providing the synaptic basis for null direction suppression"
    - about:: [[motion detection]], [[GABA]], [[sign of transmission]]
    - note:: The simulations the authors cite (Arenz 2017, Borst 2018, Strother 2017) are said to show that direction selectivity falls without this inhibition (Leads).
- The Dα7 sites in the centre of T4 and T5 dendrites are taken to be the cholinergic input of the central, fast, excitatory arm of the motion detector model: from Mi1 and Tm3 for T4, and from Tm1, Tm2 and Tm4 for T5. ^c32
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "the Dα7 signal in the center of T4/T5 dendrites discovered here, corresponds to ionotropic, cholinergic input from Mi1 and Tm3 for T4, and Tm1, Tm2 and Tm4 for T5"
    - quote:: "These signals correspond to the central, fast, excitatory arm of the motion detector model."
    - about:: [[motion detection]], [[acetylcholine]], [[sign of transmission]]
    - note:: The tagged line marks nicotinic receptors in general (see the claim on that limit).
- The receptors found, GluClα, Rdl and Dα7, are ionotropic and fast and are presumed to add no temporal delay at the synapse; the slow, sustained signals of the two outer arms of the detector are said to be intrinsic to the input neurons. ^c33
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "all of the receptor subunits GluClα, Rdl and Dα7 investigated here are ionotropic, fast receptors, which presumably do not add a temporal delay at the synaptic level"
    - quote:: "such properties are already intrinsic properties of these input neurons"
    - about:: [[motion detection]], [[synaptic delay]], [[synaptic time constant]], [[visual interneuron responses]]
    - note:: No delay was measured. The intrinsic slowness of the outer-arm input neurons is cited to Arenz 2017 and Serbe 2016 (Leads).
- Slow metabotropic receptors for acetylcholine or GABA (for example Gaba-br2) are present in T4/T5 by RNA sequencing and could add a delay at the synapse; this cannot be excluded. ^c34
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "we cannot exclude that slow, metabotropic receptor subunits for acetylcholine or GABA (e.g. Gaba-br2) which are also present in T4/T5 and could induce additional delays at the synaptic level"
    - about:: [[synaptic delay]], [[synaptic time constant]], [[motion detection]]
    - note:: A caveat to the claim above; not tested.
- The voltage-gated sodium channel para is strongly present in the axonal fibres joining dendrite and axon terminal of T4 and T5. ^c35
    - kind:: observation
    - where:: Results, "FlpTag lines for Gaba-b-r1, para and Ih"; Figure 6D
    - quote:: "para is strongly expressed in the axonal fibers connecting dendrites and axon terminals in T4/T5 neurons"
    - about:: [[visual interneuron responses]], [[spike threshold]]
    - note:: Tagged in the gene (FlpTag), so the endogenous protein. Not a recording of spikes.
- Pan-neuronally, para is sparse in the optic lobe: some bundles across the serpentine layer of the medulla and fibres in the chiasm between medulla, lobula and lobula plate. ^c36
    - kind:: observation
    - where:: Results, "FlpTag lines for Gaba-b-r1, para and Ih"; Figure 6C
    - quote:: "the pan-neuronal expression pattern is rather sparse with some bundles labeled in the medulla across the serpentine layer and axonal fibers in the chiasm between medulla, lobula and lobula plate"
    - about:: [[visual interneuron responses]], [[spike threshold]]
    - note:: The authors call it surprising. Whether other optic lobe cells spike is not asked.
- Whether T4 and T5 fire action potentials is left open: para, needed for sodium action potentials, lies in their axonal fibres, and functional studies are called for. ^c37
    - kind:: interpretation
    - where:: Discussion, "Functional relevance of transmitter receptors and voltage-gated channels for Drosophila motion-sensitive neurons"
    - quote:: "it will be interesting for future functional studies to investigate, if T4/T5 really fire action potentials and how this shapes their direction-selective response"
    - about:: [[visual interneuron responses]], [[motion detection]], [[spike threshold]]
    - note:: So the article does not say whether T4/T5 spike or signal by graded voltage.
- Ih, a hyperpolarisation-activated channel, is found in the dendrite area of T4 and T5 (medulla layer 10 and lobula plate layer 1, as the article writes it). ^c38
    - kind:: observation
    - where:: Results, "FlpTag lines for Gaba-b-r1, para and Ih"; Figure 6F
    - quote:: "Ih is localized to the T4 and T5 dendrite area in medulla layer 10 and lobula plate layer 1"
    - about:: [[visual interneuron responses]], [[resting membrane potential]]
    - note:: Pan-neuronally Ih is strongest in medulla layers M1 and M5, the lobula plate and Lo1. The channel's role in T4/T5 is not tested; its voltage dependence is from other studies (Leads).

## Leads

- Eye matter, read 2026-11-20 (the optic lobe, from light to the motion detectors). The article has no measurement of a photoreceptor, a lamina cell or the optics, and no voltage or calcium recording. What it says of the matter is cited from others: T4 dendrites in medulla layer 10 compute the direction of moving bright edges (ON) and T5 dendrites in lobula layer 1 of moving dark edges (OFF), the four subtypes a to d projecting to four lobula plate layers, each preferring one cardinal direction (Maisak 2013, as cited); T4 and T5 are the first cells to respond to motion in a direction-selective way (Maisak 2013, Behnia 2014, Fisher 2015a, Arenz 2017, Strother 2017); the dendrites span around eight columns, each input sampling space retinotopically (Haag 2016, Shinomiya 2019); the three-arm detector model compares three neighbouring points by delay-and-compare, the central arm giving fast excitation, one flanking arm amplifying it for the preferred direction and the other inhibiting it for the null direction (Arenz 2017, Haag 2017); Mi9 has an OFF-center receptive field (Arenz 2017, Richter 2018, Drews 2020); the two outer arms provide slow, sustained signals intrinsic to their input neurons (Arenz 2017, Serbe 2016); Ih is activated below -50 mV, passes sodium and potassium and can depolarise a cell after hyperpolarisation (Magee 1999, Littleton and Ganetzky 2000, George 2009); LPi neurons receive cholinergic excitation from T4/T5 in one layer and inhibit tangential cells in the adjacent oppositely tuned layer through GluClα, giving a motion-opponent response (Mauss 2015); the optic lobe has parallel ON and OFF pathways (Joesch 2010, Borst and Helmstaedter 2015). The functional papers on T4/T5 inputs (Behnia 2014, Ammer 2015, Fisher 2015a and b, Serbe 2016, Arenz 2017, Strother 2017 and 2018, Drews 2020) are to be read there. The legend of Figure 1C and 1D (from Shinomiya 2019) places the inputs along the dendrite: T4, proximal base GABAergic CT1, Mi4 and C3, central area GABAergic TmY15 and cholinergic Mi1 and Tm3, distal tips cholinergic T4 of the same subtype and glutamatergic Mi9; T5, proximal base GABAergic CT1, central area GABAergic TmY15 and cholinergic Tm1, Tm2 and Tm4, distal tips cholinergic Tm9 and T5 of the same subtype. Gruntman 2018 and 2019 and Wienecke 2018 (as cited) found no preferred direction enhancement in T4/T5 voltage or calcium and propose a non-linear calcium-to-voltage step; Borst 2018 (as cited) is the biophysical model of preferred direction enhancement by Mi9 inhibition.

- Takemura 2017 and Shinomiya 2019 (as the article cites them): the connectome of the medulla and the synapses onto T4 and T5 dendrites, by input cell type and by place on the dendrite. The article's Figure 1C and 1D (from Shinomiya 2019) give the transmitter of each input: Mi9 glutamatergic; CT1, Mi4, C3 and TmY15 GABAergic; Mi1, Tm3, Tm1, Tm2, Tm4, Tm9 and T4 or T5 of the same subtype cholinergic. T4 dendrites get glutamate, GABA and acetylcholine; T5 dendrites only GABA and acetylcholine.
- Davis 2020 (Davis FP et al., a single-cell transcriptome atlas of the optic lobe, as the article cites it): RNA sequencing by cell type. As the article reports it, GluClα is the most highly expressed glutamate receptor in T4; T1 lacks GluClα, L1 lacks Rdl and Mi1 lacks Dα7; T4 and T5 express almost every nicotinic subunit except Dα6 and Dß3; T4 is cholinergic. To be read there, with its tables of expression by cell type.
- Pankova and Borst 2016 (as cited): RNA sequencing of T4/T5; Rdl the most highly expressed ionotropic GABA subunit, and Gaba-b-r1 the next most highly expressed GABA subunit after Rdl.
- Konstantinides 2018, Hörmann 2020 (as cited): further RNA-sequencing studies of optic lobe cell types, said to include T4/T5.
- Mauss 2015 (as cited): LPi neurons are glutamatergic and inhibit lobula plate tangential cells through GluClα.
- Strother 2017 (as cited): knocking down GluClα in T4/T5 by RNAi changes turning responses.
- Bielopolski 2019 (as cited): acetylcholine acting on the muscarinic mAChR-A receptor may inhibit in Drosophila.
- Liu 2007 (as cited): three ionotropic GABA subunits in the genome (Rdl, Lcch3, Grd). Ffrench-Constant 1993 (as cited): Rdl subunits form a homomeric chloride channel. Lansdell 2004 and 2012 (as cited): the ten nicotinic subunits and which form homomers.
- Kondo 2020 (as cited): T2A-Gal4 and tag insertions in 75 neurotransmitter receptor genes, a possible way to read receptors by cell type.
- Where the numbers are: the source data for Figures 2, 3 and 4 are xlsx files in `data/supplementary/` (`elife-62953-fig2-data1.xlsx`, `elife-62953-fig3-data1.xlsx`, `elife-62953-fig4-data1.xlsx`), not read. They hold the intensity along the dendrite and puncta counts of GluClα, Rdl and Dα7 for T4 and T5. The EM synapse counts per input type are a personal communication and in Shinomiya 2019.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.62953
- By Europe PMC's record: Conditional protein tagging methods reveal highly specific subcellular distribution of ion channels in motion-sensing neurons. *eLife*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7655108.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7655108.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 3
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `elife-62953-v3.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/62953/elife-62953-v3.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 35 files, 5.1 MB. 20 are images (the article's figures among them).
- The other files: `elife-62953-fig2-data1.xlsx`, `elife-62953-fig3-data1.xlsx`, `elife-62953-fig4-data1.xlsx`, `elife-62953-supp1.gbk`, `elife-62953-supp10.avi.zip`, `elife-62953-supp11.avi.zip`, `elife-62953-supp2.gbk`, `elife-62953-supp3.gbk`, `elife-62953-supp4.gbk`, `elife-62953-supp5.gbk`, `elife-62953-supp6.gbk`, `elife-62953-supp7.gbk`, `elife-62953-supp8.gbk`, `elife-62953-supp9.avi.zip`, `elife-62953-transrepform.docx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll data generated or analysed during this study are included in the manuscript and supporting files. Source data files have been provided for Figures 2, 3 and 4. Instructions on accessing the seven medulla column connectome data are available at https://github.com/janelia-flyem/ConnectomeHackathon2016/wiki/Accessing%20Optic%20Lobe%20Dataset%20using%20Google%20Cloud.The following previously published dataset was used:Shinomiya K. 2019. Seven medulla column connectome. https://emdata.janelia.org/ 3b548 Data Availability StatementAll data generated or analysed during this study are included in the manuscript and supporting files. Source data files have been provided for Figures 2, 3 and 4. Instructions on accessing the seven medulla column connectome data are available at https://github.com/janelia-flyem/ConnectomeHackathon2016/wiki/Accessing%20Optic%20Lobe%20Dataset%20using%20Google%20Cloud.The following previously published dataset was used:Shinomiya K. 2019. Seven medulla column connectome. https://emdata.janelia.org/ 3b548"
- https://github.com/janelia-flyem/ConnectomeHackathon2016/wiki/Accessing%20Optic%20Lobe%20Dataset%20using%20Google%20Cloud: cloned into `repo/ConnectomeHackathon2016/` at 7249748ae198ef85a9252d2347799722c38b1bb7 (2016-03-04), 0 MB, no licence file. Not run.
- https://github.com/janelia-flyem/ConnectomeHackathon2016/wiki/Accessing%20Optic%20Lobe%20Dataset%20using%20Google%20Cloud.The: cloned into `repo/ConnectomeHackathon2016/` at 7249748ae198ef85a9252d2347799722c38b1bb7 (2016-03-04), 0 MB, no licence file. Not run.
- https://emdata.janelia.org/: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-62953-transrepform.docx` → `elife-62953-transrepform.md` beside it: 4,929 characters.
