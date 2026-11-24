---
kind: source
key: matsliah-2024
title: "Neuronal parts list and wiring diagram for a visual system"
authors: Matsliah A, Yu S-c, Kruk K, Bland D, Burke AT, Gager J, Hebditch J, Silverman B, Willie KP, Willie R, Sorek M, Sterling AR, Kind E, Garner D, Sancer G, Wernet MF, Kim SS, Murthy M, Seung HS, and the FlyWire Consortium
year: 2024
journal: Nature
doi: 10.1038/s41586-024-07981-1
stage: partial
text: paper/PMC11446827.md
conditions: One adult female Drosophila brain, electron microscopy, FlyWire connectome version 783 (proofreading to 30 September 2023); right optic lobe analysed, left optic lobe typed afterwards. Synapses detected automatically. A connectome, not a recording of activity.
read: 2026-11-20, for the eye, from light to the motion detectors; the Main text, the Methods on reconstruction, intrinsic and boundary cells, columnar neurons, Dm, DmDRA, Dm8 and Tm5, and the legends of the figures; the three supplementary transcriptions looked at and hold nothing on the matter (a reporting summary, a list of annotators and the reviewers' correspondence, the last not read through); from the publisher's XML
---
A wiring diagram of the cell types inside the optic lobe of one female fly, from the FlyWire connectome: 227 intrinsic types, grouped by their connections into clusters. From the clusters and the known responses of the numerous types the authors propose ON, OFF and luminance channels and subsystems for motion, objects, colour and polarization. The article reports no recording of a cell's voltage or of light; what bears on the eye is anatomy (counts, columns, the cells upstream of T4 and T5) and the authors' reading of it, with the physiology of other studies named but not shown.

## Conditions

- Animal: *Drosophila melanogaster*, one adult female brain. Strain, age, temperature: not stated in the text read.
- Preparation: electron-microscopy volume, reconstructed and proofread by the FlyWire Consortium (version 783); about 38,500 intrinsic neurons proofread in the right optic lobe.
- Synapses were detected by an automated detector. The article states that "outgoing photoreceptor synapses are markedly underdetected", so every photoreceptor connection in it is qualitative ([[Matsliah 2024#^c04]]).
- Weak connections: the predicates use a threshold of two synapses; the central brain paper used five.
- Transmitters are predicted from the images (the article's reference to the classification of Eckstein and colleagues), not measured; where a sign is said to be excitatory or inhibitory it is from that prediction. See [[Matsliah 2024#^c18]].
- Nothing is recorded in a living fly. Statements about ON, OFF, sustained and transient responses are taken by the authors from other studies; they are listed under Leads where they are not a result of this article.

## Claims

- The right optic lobe holds about 38,500 intrinsic neurons, which the authors reduce to 227 types. ^c01
    - kind:: anatomy
    - where:: Main, "Here we exhaustively enumerate all cell types intrinsic to the optic lobe"
    - quote:: "We effectively collapse 38,500 intrinsic neurons onto just 227 types, a reduction of more than 150×."
    - about:: [[visual system model]]
- The compound eye has roughly 800 ommatidia, each sending photoreceptor axons to the lamina, where about 800 L1 cells connect with about 800 Mi1 cells. ^c02
    - kind:: anatomy
    - where:: Main
    - quote:: "the roughly 800 ommatidia in the compound eye send photoreceptor axons to roughly 800 L1 cells in the lamina, which in turn connect with around 800 Mi1 cells"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Stated as a simple rule of type-to-type connection, not as a count made in this reconstruction.
- Photoreceptors R1 to R6 project retinotopically to the lamina and R7 and R8 to the distal medulla; the medulla is divided into columns presumed to match ommatidia one to one. ^c03
    - kind:: anatomy
    - where:: Results, "The ‘numerous’ cell types"
    - quote:: "Photoreceptor axons project retinotopically from the eye to the lamina (R1–6) and distal medulla (R7–8). The medulla is divided into columns, which are presumed to be in one-to-one correspondence with ommatidia of the compound eye."
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: "Presumed": the correspondence is not tested here. The Methods say a test needs the locations of the cells, "left for future work" ([[Matsliah 2024#^c06]]).
- The automatic synapse detector misses the output synapses of photoreceptors, so the connection from photoreceptors to other types is qualitative and not quantitative, and the input fractions of other connections may be affected. ^c04
    - kind:: observation
    - where:: Methods, "Reconstruction accuracy and completeness"
    - quote:: "outgoing photoreceptor synapses are markedly underdetected"
    - quote:: "the connectivity from photoreceptors to other cell types in this paper is only qualitative and not quantitative"
    - about:: [[photoreceptor types]], [[synapse count]]
    - note:: A limit of the method. It means that no synapse count from a photoreceptor in this article can be used as a weight. The authors give a reason (dark cytoplasm not in the detector's training images) and a fix promised for a later release.
- The inner photoreceptors R7 and R8 are each about 650 cells and R1 to R6 together about 3,400 in the reconstruction; these are lower than the number of columns because photoreceptors are especially hard to proofread here. ^c05
    - kind:: anatomy
    - where:: Methods, "Reconstruction accuracy and completeness"
    - quote:: "The inner photoreceptors R7 and R8 are about 650 cells each, and the outer photoreceptors R1–6 total about 3,400 in version 783 of the FlyWire connectome."
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - note:: Counts of proofread cells, not of cells in the fly. Six outer cells for each of about 800 ommatidia would be about 4,800, with 3,400 recovered (our arithmetic). The same sentence in the Methods gives left-lobe counts of "5,000 photoreceptor cells".
- Whether the types of about 800 cells are truly one to one with columns is not shown: a real test needs the locations of the cells, and the authors call the types numerous without committing to modularity. ^c06
    - kind:: interpretation
    - where:: Methods, "Reconstruction accuracy and completeness"
    - quote:: "A genuine analysis of modularity requires going beyond simple cell counts, and analysing locations to check the idea of one-to-one correspondence."
    - about:: [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- Under-recovery of columnar cells is estimated at 10% at most, from the numerous types containing 720 to 800 cells, and about 800 is probably the true number of columns in this optic lobe. ^c07
    - kind:: interpretation
    - where:: Methods, "Reconstruction accuracy and completeness"
    - quote:: "The top end (800) of this range is probably the true number of columns in this optic lobe. The lower end of this range is 720, suggesting that under-recovery is 10% at most, and typically less than that."
    - about:: [[retinotopic map]], [[ommatidial optics]]
- Some types in the reconstruction exceed 800 cells (T2a, Tm3, T4c and T3), which is more than one cell a column; T4 is unusual in that T4c is above 800 and the other T4 types are below. ^c08
    - kind:: anatomy
    - where:: Methods, "Reconstruction accuracy and completeness"
    - quote:: "some of our types (T2a, Tm3, T4c and T3) contain more than 800 proofread cells (Fig. 1d), which violates the definition of modularity"
    - about:: [[retinotopic map]], [[motion detection]]
    - note:: The authors say counts "could still creep upward with further proofreading".
- The connection counts between the numerous types agree with an earlier reconstruction of seven medulla columns, with correlation 0.952 for the centre column and its six neighbours and 0.954 for the average of 100 columns and their neighbours. ^c09
    - kind:: measurement
    - where:: Extended Data Fig. 9
    - quote:: "Correlation coefficients are 0.952 for the centre + 6 columns and 0.954 for the average."
    - about:: [[synapse count]], [[retinotopic map]]
    - note:: The types compared are C2, C3, L1, L2, L3, L4, L5, Mi1, Mi4, Mi9, R7, R8, T1, T2, T2a, T3, Tm1, Tm2, Tm20 and Tm9 (the figure's legend). Each point is a pair of types. The photoreceptor synapses are under-detected here ([[Matsliah 2024#^c04]]), so the agreement for R7 and R8 pairs is not shown separately.
- T1 cells lack output synapses; the few outgoing T1 synapses found in the data were taken as false positives and discarded. ^c10
    - kind:: anatomy
    - where:: Methods, "Reconstruction accuracy and completeness"; "Columnar neurons"
    - quote:: "T1 cells lack output synapses"
    - quote:: "we typically regarded the few outgoing T1 synapses in our data as false positives and discarded them"
    - about:: [[visual interneuron responses]], [[synapse count]]
    - note:: The statement that T1 has no output is taken from other work; here the data was changed to agree with it.
- The cells of cluster 10 (L2, L4, Tm1, Tm2, Tm4) are proposed as an OFF channel and the cells of cluster 11 (L5, Mi1, Tm3, and L1) as an ON channel, because both clusters receive strong input from R1 to R6; the clustering did not use sign. ^c11
    - kind:: interpretation
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "Cluster 10 and cluster 11 (Fig. 2c) both receive strong input from photoreceptors R1–6 (Extended Data Fig. 11), and we propose that they are regarded as OFF and ON channels, respectively, carrying information about light decrements (OFF stimuli) and light increments (ON stimuli)."
    - quote:: "Cluster 10 contains the OFF cells L2, L4, Tm1, Tm2 and Tm4. Cluster 11 contains the ON cells L5, Mi1 and Tm3, and also the OFF cell L1."
    - about:: [[visual interneuron responses]]
    - note:: A proposal from connectivity and from the types' known responses, which are not shown here. L1 is called an OFF cell (its response to light) and placed with the ON cluster for its effect on its targets ([[Matsliah 2024#^c12]]).
- L1 is placed in the ON channel although it is an OFF cell, because L1 is inhibitory (glutamatergic), so its effect on downstream cells is like that of an excitatory ON cell. ^c12
    - kind:: interpretation
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "It makes sense to assign L1 to the ON channel even though it is an OFF cell, because L1 is inhibitory/glutamatergic, so its effects on downstream partners are similar to those of an ON excitatory cell."
    - about:: [[visual interneuron responses]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Inhibition by glutamate here is taken from the prediction of the transmitter and the known glutamate-gated chloride channel; the article shows no recording. It bears on a sign rule that reads the sign from the sending neuron's transmitter: it is a case where the rule must give an inhibitory sign for an OFF cell that is nonetheless grouped with ON cells.
- C2 and C3 are expected to be ON cells because their top inputs are L1 and L5. ^c13
    - kind:: interpretation
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "Cluster 11 also contains C2 and C3, which are expected to be ON cells because their top inputs are L1 and L5."
    - about:: [[visual interneuron responses]]
    - note:: An inference from the top input, not a measurement of C2 or C3.
- The ON motion pathway, directly upstream of T4, is taken to include Mi1, Mi4, Mi9 and Tm3, and the OFF motion pathway, directly upstream of T5, to include Tm1, Tm2, Tm4 and Tm9; T4 and T5 compute the direction of moving ON and OFF stimuli. ^c14
    - kind:: anatomy
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "The ON motion pathway is directly upstream from T4 and includes Mi1, Mi4, Mi9 and Tm3. The OFF motion pathway is directly upstream from T5 and includes Tm1, Tm2, Tm4 and Tm9."
    - quote:: "T4 and T5 motion detectors, which respectively compute the directions of moving ON and OFF stimuli"
    - about:: [[motion detection]]
    - note:: The pathways were "traditionally defined by working backwards from the T4 and T5 motion detectors". No delays, signs or weights are given here.
- The types of the ON and OFF motion pathways have strong targets besides T4 and T5, so they do not appear to be solely or chiefly dedicated to motion. ^c15
    - kind:: observation
    - where:: Results, "ON, OFF and luminance channels"; Figure 4
    - quote:: "Figure 4 shows that these cell types have other strong targets besides T4/T5, so they do not seem to be solely or chiefly dedicated to motion"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: The exception named is Tm9 ([[Matsliah 2024#^c17]]).
- Mi4 has T4 cells only as weak outputs; its strongest output is Mi9, and it has strong partners in the colour and object subsystems. ^c16
    - kind:: anatomy
    - where:: Results, "Colour and polarization"
    - quote:: "Mi4 was traditionally regarded as part of the ON motion pathway, but T4 cells are relatively weak outputs."
    - quote:: "Its strongest output is Mi9, which we have assigned to the luminance channel"
    - about:: [[motion detection]], [[visual interneuron responses]]
    - note:: A case that cuts against a simple account of Mi4 as a T4 input.
- 80% of the output synapses of Tm9 are onto CT1 or T5, so Tm9 is regarded as dedicated to the motion subsystem rather than to a general OFF channel. ^c17
    - kind:: anatomy
    - where:: Results, "Motion"
    - quote:: "It makes sense to regard Tm9 as dedicated to the motion subsystem rather than part of a general-purpose OFF channel, as 80% of its output synapses are onto CT1 or T5."
    - about:: [[motion detection]], [[visual interneuron responses]]
- Connections are predicted to be excitatory or inhibitory from the neurotransmitter predicted for the sending cell; most Dm types are predicted glutamatergic or GABAergic, all 14 Pm types GABAergic, and the existing Tm types generally cholinergic except three glutamatergic Tm5 types. ^c18
    - kind:: anatomy
    - where:: Methods, "Dm" and "Pm"; Results, "Colour and polarization"
    - quote:: "Most types are predicted to secrete glutamate or GABA, but there are also a few cholinergic types (Supplementary Data 1)."
    - quote:: "All are predicted GABAergic."
    - quote:: "predicted to be cholinergic (exceptions are the three glutamatergic Tm5 types)"
    - about:: [[sign of transmission]], [[acetylcholine]], [[GABA]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The "All are predicted GABAergic" sentence is about the Pm types. Predictions, not measurements.
- Tm5c is glutamatergic and Tm5a and Tm5b cholinergic, by the molecular and morphological studies the authors correspond with. ^c19
    - kind:: anatomy
    - where:: Methods, "Tm5"
    - quote:: "Tm5a is cholinergic, the majority of the cells extend one dendrite from M6 to M3, and often has a ‘hook’ at the end of its lobula axon. Tm5b is cholinergic"
    - quote:: "Tm5c is glutamatergic and extends its dendrites up to the surface of the distal medulla."
    - about:: [[sign of transmission]], [[acetylcholine]], [[glutamate]]
    - note:: The descriptions come from earlier studies, and are used as the definition of the types here.
- L3 forms a cluster of its own, with the only sustained response among the L types, and Mi9 is its strongest output and also sustained; cluster 7 with L3 is proposed as a luminance channel. ^c20
    - kind:: interpretation
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "L3 connectivity is sufficiently unique that it stands apart from all of the other cell types as a cluster containing only the single type L3 (Fig. 2c)."
    - quote:: "We therefore propose that cluster 7 should be lumped with L3 in a hypothetical luminance channel."
    - about:: [[visual interneuron responses]], [[sensory adaptation]]
    - note:: The sustained responses of L3 and Mi9 and the coding of luminance are taken from other studies, named under Leads, not shown.
- Cluster 7 (Dm4, Dm9, Dm12, Dm20, Mi9) all have L3 as their strongest input. ^c21
    - kind:: anatomy
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "Cluster 7 includes Dm4, Dm9, Dm12, Dm20 and Mi9, which all have L3 as their strongest input."
    - about:: [[visual interneuron responses]]
- Lai, thought to mediate lateral inhibition in the lamina, has Lawf2 as a strong input and L3, T1, R1 to R6 and L2 as targets of cluster 8 (Lai and Lawf1); pathways R1-6 to Lai to R1-6 and R1-6 to Lai to L3 are named. ^c22
    - kind:: anatomy
    - where:: Results, "ON, OFF and luminance channels"
    - quote:: "Lai and Lawf1, the two types in cluster 8, have similar targets (L3, T1, R1–6 and L2)."
    - quote:: "Lai (Fig. 4), which is thought to mediate lateral inhibition in the lamina<sup>[43]</sup> through pathways such as R1–6→Lai→R1–6 and R1–6→Lai→L3<sup>[26]</sup>"
    - about:: [[visual interneuron responses]], [[graded transmission]]
    - note:: Two claims are folded here that should be read apart: the targets of cluster 8 are anatomy of this article; that Lai mediates lateral inhibition is the authors' report of other work. The first quote is the anatomy.
- All LPi types receive input from T4/T5 cells with a single preferred direction, but LPi07, which receives T4/T5 of two preferred directions (c and d). ^c23
    - kind:: anatomy
    - where:: Results, "Motion"
    - quote:: "All LPi types receive input from T4/T5 cells with a single preferred direction (Fig. 5a and Supplementary Data 5). The only exception is LPi07, which receives inputs from T4/T5 cells with preferred directions *c* and *d* (Supplementary Data 5)."
    - about:: [[motion detection]]
- LPi types synapse onto other LPi types and onto visual projection neurons; T4 and T5 synapse onto visual projection neurons that leave the optic lobe. ^c24
    - kind:: anatomy
    - where:: Results, "Motion"
    - quote:: "T4/T5 neurons synapse onto VPNs that exit the optic lobe and enter the central brain"
    - quote:: "LPi types synapse onto other LPi types and onto VPNs"
    - about:: [[motion detection]]
- Three Y types and all Tlp types are predicted glutamatergic and reciprocally connected with T4/T5 of particular preferred directions; the LPi family is proposed to mediate opponent interactions between cells activated by different directions of motion. ^c25
    - kind:: anatomy
    - where:: Results, "Motion"; Discussion
    - quote:: "All of these are predicted to be glutamatergic, and are reciprocally connected with T4/T5 of particular preferred directions."
    - about:: [[motion detection]], [[sign of transmission]], [[glutamate]]
    - note:: The opponency is a hypothesis the article cites from other work (see Leads).
- The motion-related types do not have high perplexity: the most connected hub is TmY5a, and types in the lamina and distal medulla are the least hub-like. ^c26
    - kind:: observation
    - where:: Results, "Perplexity as a measure of degree of connectivity"
    - quote:: "then TmY5a is the most connected hub, and various types in the lamina and distal medulla are the least hub-like. Motion-related cell types generally do not have high perplexity."
    - about:: [[motion detection]], [[visual system model]]
    - note:: Perplexity is the exponential of the entropy of a type's synapse counts normalised as a distribution; it reduces to the number of partners when counts are uniform.
- Early types (R7, R8, L3, L5, many Dm and Pm types) have output perplexity above input perplexity (divergent connectivity), and many Sm types the reverse. ^c27
    - kind:: observation
    - where:: Results, "Perplexity as a measure of degree of connectivity"; Extended Data Fig. 8
    - quote:: "the top of the list includes early types like the inner photoreceptors R7 and R8, L3 and L5, and many Dm and Pm interneuron types"
    - about:: [[visual system model]]
- R7 prefers ultraviolet light and R8 blue or green, and their responses are more narrowly tuned to wavelength than those of R1 to R6. ^c28
    - kind:: observation
    - where:: Results, "Colour and polarization"
    - quote:: "R7 prefers ultraviolet light, whereas R8 prefers blue or green light"
    - about:: [[photoreceptor types]], [[photoreceptor response]]
    - note:: Stated with a citation to earlier work, not shown here; kept because it is the article's only statement of the light the photoreceptors prefer. It is a lead as much as a claim.
- Tm5a and Tm5b receive R7 input and Tm5c receives R8 input, and three further types, Tm5d, Tm5e and Tm5f, receive little or no photoreceptor input although their layering is like the others. ^c29
    - kind:: anatomy
    - where:: Results, "Colour and polarization"
    - quote:: "Tm5a and Tm5b receive R7 input, while Tm5c receives R8 input."
    - quote:: "Tm5d, Tm5e and Tm5f, that receive little or no photoreceptor input"
    - about:: [[photoreceptor types]]
    - note:: Qualitative ([[Matsliah 2024#^c04]]).
- Tm20 and Tm5c receive R8 input and strong L3 input; Mi15 and Dm2 receive direct input from R8. ^c30
    - kind:: anatomy
    - where:: Results, "ON, OFF and luminance channels"; "Colour and polarization"
    - quote:: "Tm5c receives R8 input<sup>[42],[50]</sup>, and also strong L3 input"
    - quote:: "Tm20 has been implicated in colour vision because it receives R8 input"
    - quote:: "Mi15 and Dm2 are known to receive direct input from inner photoreceptor R8"
    - about:: [[photoreceptor types]], [[visual interneuron responses]]
- Dm8a and Dm8b, which are about equal in number, strongly prefer to synapse onto Tm5a and Tm5b respectively; they correspond only speculatively to yDm8 and pDm8, whose main dendrites meet R7 in yellow and pale columns. ^c31
    - kind:: anatomy
    - where:: Methods, "Dm8"
    - quote:: "Dm8a and Dm8b strongly prefer to synapse onto Tm5a and Tm5b, respectively."
    - quote:: "Dm8a and Dm8b cells are roughly equal in number, while the yDm8:pDm8 ratio is expected to be substantially greater than one"
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - note:: The classification of inner photoreceptors as yellow and pale is "postponed until the future release".
- The dorsal rim area differs from the rest of the retina in its inner photoreceptors: DRA-R7 connects with DmDRA1 and DRA-R8 with DmDRA2, in contrast to non-DRA photoreceptors. ^c32
    - kind:: anatomy
    - where:: Methods, "DmDRA"
    - quote:: "Specifically, DRA-R7 connects with DmDRA1, whereas DRA-R8 connects to DmDRA2"
    - quote:: "R7-DRA and R8-DRA are incompletely annotated at present"
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - note:: The connection is from earlier studies, cited. DRA photoreceptors are incompletely annotated.
- The cells of a type collectively cover all columns with fairly uniform density, as a general rule, which the authors use as a test of whether a type is real; some types cover only part of the visual field (the dorsal hemifield, the ventral hemifield, the dorsal rim, the anterior and posterior rim). ^c33
    - kind:: observation
    - where:: Results, "Spatial coverage"; Figure 9
    - quote:: "As a general rule, the cells of a cell type collectively cover all columns of the optic lobe with a density that is fairly uniform across the visual field."
    - quote:: "Sm05 covers the dorsal hemifield. d, Sm01 covers the ventral hemifield."
    - about:: [[retinotopic map]]
- The columns of the optic lobe form a hexagonal lattice, and the connections of a type are the same at each column, like a feature map of a convolutional net; the FlyWire Codex maps a number of types to locations in the hexagonal lattice of columns and ommatidia. ^c34
    - kind:: interpretation
    - where:: Discussion, "Artificial intelligence"; "Spatial organization of connectivity"
    - quote:: "The columns of the optic lobe form a hexagonal lattice, rather than the square lattice used in computer vision, but it is a highly regular lattice nonetheless"
    - quote:: "the FlyWire Codex maps a number of cell types to locations in the hexagonal lattice of columns and ommatidia"
    - about:: [[retinotopic map]], [[visual system model]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The mapping of types to ommatidia is in Codex, not in the article; no coordinates are given in the text.
- Connectivity depends on the location of the neurons in the retinotopic maps as well as on type, but location was not needed to classify types. ^c35
    - kind:: interpretation
    - where:: Discussion, "Spatial organization of connectivity"
    - quote:: "Connectivity also depends on the locations of the neurons in the retinotopic maps of the optic lobe."
    - about:: [[retinotopic map]]

## Leads

- The responses of the numerous types (ON, OFF, sustained, transient, motion, object) are taken from "Visual processing in the fly, from photoreceptors to behavior" (Currier, Pang, Clandinin, *Genetics* 224, iyad064, 2023), reference 4 of the article, for the numbers and signs the project needs.
- L3 sustained and encoding luminance: references 38 to 40 of the article (the article's numbering; the entries are in its reference list). Mi9 sustained: reference 41.
- T4 and T5 compute the direction of moving ON and OFF stimuli: Borst and colleagues' reviews (references 4 and 5), Joesch, Schnell, Raghu, Reiff & Borst, *Nature* 468, 300-304 (2010), and Takemura and colleagues, *Nature* 500, 175-181 (2013) (a visual motion detection circuit suggested by connectomics).
- Seven-column reconstruction of the medulla: Takemura and colleagues, *Proc. Natl Acad. Sci. USA* 112, 13711-13716 (2015); and reference 27.
- The R1 to R6 connection to Lai and L3 and the claim that T1 has no output synapses: Meinertzhagen & O'Neil, *J. Comp. Neurol.* 305, 232-263 (1991) and the article's references 26 and 78.
- Opponent interactions between LPi cells: reference 8 and reference 57 (LPi09 and LPi11, also named LPi3-4 and LPi4-3).
- Inner photoreceptor synapses onto Tm5, Dm8, Mi15 and Dm2: Kind and colleagues, *eLife* 10, e71858 (2021).
- Spectral responses of the colour cells: Karuppudurai and colleagues, *Neuron* 81, 603-615 (2014), and references 20, 52 and 89.
- Companion paper on normalisation by the Dm types and on orientation selectivity in cluster 2: references 37 and 60.
- The Supplementary Data files named in the text (types, cards, predicates, input and output fractions, Supplementary Data 5) and the repository `repo/visual-system-parts-list/` hold the type-to-type counts and are not read here. The three supplementary transcriptions in `data/supplementary/` hold nothing on the matter, but the reviewers' correspondence (`41586_2024_7981_MOESM3_ESM.md`) was not read through.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07981-1
- By Europe PMC's record: Neuronal parts list and wiring diagram for a visual system. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11446827.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11446827.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 8, of which displayed: 8
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41586-024-07981-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07981-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 63 files, 1,284.5 MB. 54 are images (the article's figures among them).
- The other files: `41586_2024_7981_MOESM1_ESM.docx`, `41586_2024_7981_MOESM2_ESM.pdf`, `41586_2024_7981_MOESM3_ESM.pdf`, `41586_2024_7981_MOESM4_ESM.xlsx`, `41586_2024_7981_MOESM5_ESM.zip`, `41586_2024_7981_MOESM6_ESM.zip`, `41586_2024_7981_MOESM7_ESM.zip`, `41586_2024_7981_MOESM8_ESM.zip`, `41586_2024_7981_MOESM9_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe present work is based on version 783 of the FlyWire connectome, which incorporates proofreading up to 30 September 2023 (stats are shown in Extended Data Table 3). A static snapshot of the data used in this work is available in a dedicated repository at GitHub (https://github.com/murthylab/visual-system-parts-list). This repository contains the proofread cell IDs, their types, connectivity (broken up by regions), as well as aggregate information such as type summary table, type connectivity table and raw data used to make the figures, including CSV files for each of the wiring diagrams. Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai). Codex will also provide access to future releases of the FlyWire connectome, incorporating updated proofreading and annotations. Pre-release annotations can be downloaded directly from the Codex download portal (https://codex.flywire.ai/api/download). Pre-release proofread cells are available through CAVEclient24,91. Code availabilityCode for making the figures along with additional data analysis tools are also included/linked in GitHub repositories (https://github.com/murthylab/visual-system-parts-list and https://github.com/hsseung/OpticLobe.jl). Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai). Data Availability StatementThe present work is based on version 783 of the FlyWire connectome, which incorporates proofreading up to 30 September 2023 (stats are shown in Extended Data Table 3). A static snapshot of the data used in this work is available in a dedicated repository at GitHub (https://github.com/murthylab/visual-system-parts-list). This repository contains the proofread cell IDs, their types, connectivity (broken up by regions), as well as aggregate information such as type summary table, type connectivity table and raw data used to make the figures, including CSV files for each of the wiring diagrams. Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai). Codex will also provide access to future releases of the FlyWire connectome, incorporating updated proofreading and annotations. Pre-release annotations can be downloaded directly from the Codex download portal (https://codex.flywire.ai/api/download). Pre-release proofread cells are available through CAVEclient24,91.Code for making the figures along with additional data analysis tools are also included/linked in GitHub repositories (https://github.com/murthylab/visual-system-parts-list and https://github.com/hsseung/OpticLobe.jl). Most up to date information can be browsed, searched and downloaded at the FlyWire Codex (https://codex.flywire.ai)."
- https://github.com/murthylab/visual-system-parts-list: cloned into `repo/visual-system-parts-list/` at 0d8574d46627ce7fadd968a3c5d602e837325373 (2025-03-30), 200 MB, licence file `LICENSE`. Not run.
- https://codex.flywire.ai: named in the statement; not fetched.
- https://codex.flywire.ai/api/download: named in the statement; not fetched.
- https://github.com/hsseung/OpticLobe.jl: cloned into `repo/OpticLobe.jl/` at 3352e97c37b0f96ab08f27b70b4420f3d4ac2726 (2025-10-22), 1 MB, licence file `LICENSE`. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7981_MOESM1_ESM.docx` → `41586_2024_7981_MOESM1_ESM.md` beside it: 403 characters.
- `data/supplementary/41586_2024_7981_MOESM2_ESM.pdf` → `41586_2024_7981_MOESM2_ESM.md` beside it: 5,450 characters from 3 pages.
- `data/supplementary/41586_2024_7981_MOESM3_ESM.pdf` → `41586_2024_7981_MOESM3_ESM.md` beside it: 104,920 characters from 41 pages. Compared with the pages: 2026-11-18. In part: page 17 of 41, by a helper. The document is the correspondence with the reviewers and has no formula or table. Nothing changed: the nine numbers the checker listed are inside the address of one link, which the Markdown repeats five times. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
