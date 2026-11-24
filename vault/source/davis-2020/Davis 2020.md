---
kind: source
key: davis-2020
title: "A genetic, genomic, and computational resource for exploring neural circuit function"
authors: Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL
year: 2020
journal: eLife 9:e50901
doi: 10.7554/eLife.50901
stage: partial
text: paper/PMC7034979.md
conditions: Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.
read: 2026-11-20, for which cells carry which receptors; the Results (the mixture model, its accuracy, transmitter markers, receptor expression, the three connectome examples), the Discussion and the Methods on inference and on mapping receptors onto synapses; from the publisher's XML. The supplementary Word file (key resources table) was looked at and holds no expression data.
---
Transcriptomes of 100 split-GAL4 driver lines covering 67 cell types (mostly of the visual system) were measured from purified nuclei (TAPIN-seq and INTACT-seq). A two-component mixture model turned each gene's transcript abundance into a probability of being expressed. The article uses it to assign transmitters, to survey transmitter receptors, and to read the likely sign of connections in the lamina and medulla.

## Conditions

- Animal: *Drosophila melanogaster*, adults 4 to 7 days old, reared on cornmeal/molasses food at 25 °C, entrained to 12:12 light:dark, collected at ZT8 to ZT12 under CO2. Sex: not sorted for the libraries; "We used female flies for all anatomical characterizations." Strain: not stated in the parts read (the drivers are split-GAL4 lines).
- Preparation: nuclei carrying a tagged nuclear protein (UNC84-2XGFP) were purified from frozen heads (100 to 3000) by INTACT (46 libraries) or TAPIN (196 libraries), plus eight dissected samples; RNA-seq on an Illumina HiSeq 2500, 50 bp; abundances by kallisto, in TPM.
- Libraries kept: 203, each cell type with at least two replicates, from at least 8500 genes detected, 3 µg cDNA and 0.85 correlation between replicates. They cover 100 drivers, 67 cell types, 6 broader populations and 2 dissected tissues: [[Davis 2020#^c01]].
- What is measured is nuclear RNA of whatever cells a driver labels. Contaminating cells in a driver (pigment cells in the Tm20 and Dm1 lines, a few Mi4 cells in an Mi9 line, dorsal rim R8 cells in the R7 line) give false positives: [[Davis 2020#^c11]], [[Davis 2020#^c13]], [[Davis 2020#^c16]].
- Expression is a transcript call. The article says protein can differ from mRNA through post-transcriptional regulation and tests the calls against protein only in part ([[Davis 2020#^c06]] to [[Davis 2020#^c09]]).
- Numbers of animals: not stated; hundreds to thousands of heads for each library.
- The rule for "expressed": [[Davis 2020#^c02]] and [[Davis 2020#^c03]].

## Claims

- Of 250 libraries, 203 passed the quality bar and are used: at least two replicates for each of 100 drivers, covering 67 cell types (53 visual system, 7 mushroom body, 5 central complex, 2 muscle), 6 broader populations (ChAT, Gad1, VGlut, Kdm2, Crz, NPF) and 2 dissected tissues. ^c01
    - kind:: observation
    - where:: Results, "Measuring transcriptomes with INTACT- and TAPIN-seq"
    - quote:: "These 203 libraries consist of at least two biological replicates built from 100 drivers that covered 67 cell types (53 visual system, 7 mushroom body, 5 central complex, 2 muscle), 6 broader cell populations (ChAT, Gad1, VGlut, Kdm2, Crz, and NPF), and 2 manually dissected tissues"
    - about:: [[sign of transmission]]
    - note:: Which cell types of the central brain are covered is in the article's Supplementary file 1A, not in the text read. The central complex and mushroom body types are few.
- Expression of a gene is described as a mixture of two log-normal distributions, an "off" and an "on" state, fitted for each gene over all the profiled cell types; the article calls this a simplifying assumption. ^c02
    - kind:: definition
    - where:: Results, "Interpreting transcript abundance with mixture modeling"
    - quote:: "describing the expression levels of each gene as arising from a mixture of two log-normal distributions representing binary ‘on’ and ‘off’ states"
    - quote:: "Genes can of course express in more than two states, but we show through extensive validation that this simplifying assumption is a useful one."
    - about:: [[sign of transmission]]
    - note:: Both components share one standard deviation for a gene, so that the probability of "on" rises with abundance (Methods, "Inferring expression state from transcript abundance").
- A gene is called on where the probability of expression is at least 0.8 and off where it is at most 0.2; between the two the call is ambiguous. ^c03
    - kind:: definition
    - where:: Results, "Interpreting transcript abundance with mixture modeling"
    - quote:: "we discretized them into on (p&gt;=0.8) and off (p&lt;=0.2) states, and otherwise considered them to be ambiguous (0.2 &lt; p &lt; 0.8)"
    - about:: [[sign of transmission]]
    - note:: To map receptors onto synapses the article instead calls a gene on at p of at least 0.8 and off at anything lower: [[Davis 2020#^c42]].
- Only protein-coding genes with at least 10 TPM in at least one sample were modelled: 12,377 of 13,931 coding genes. ^c04
    - kind:: definition
    - where:: Methods, "Inferring expression state from transcript abundance"
    - quote:: "We consider only protein-coding genes with at least 10 TPM abundance in at least one sample (n = 12,377 of 13,931 total coding genes)."
    - about:: [[sign of transmission]]
    - note:: A gene below 10 TPM in every sample has no call.
- Calls from replicate libraries of the same driver agree: the median concordance is 95%. ^c05
    - kind:: measurement
    - where:: Results, "Interpreting transcript abundance with mixture modeling"; Figure 3, supplement 1F
    - quote:: "The expression states inferred for replicates had a median 95% concordance"
    - about:: [[sign of transmission]]
    - note:: Concordance is the number of genes called on (p at least 0.8) or off (p at most 0.2) in both replicates, over the number called in either (figure legend).
- Against FlyBase's curated protein expression (197 gene and cell pairs, 193 positive and 4 negative, 22 cells, 69 genes), the calls agreed in 93% of pairs: 183 matched and 14 did not, all 14 from six genes, and none of the negative points disagreed. ^c06
    - kind:: measurement
    - where:: Results, "Evaluating accuracy of TAPIN-seq measurements"; Figure 3, supplement 1G
    - quote:: "We found 93% concordance (183 matches; 14 mismatches from six genes; 0 mismatches for negative benchmark points;"
    - about:: [[sign of transmission]]
    - note:: Not about the fly's receptors: the benchmark genes are those FlyBase lists for the optic lobe or photoreceptors, and only four are negative points, so false positives were hardly tested. The six genes are veli, verm, para, Syx, Rab11 and Myo61F; none is a receptor.
- Most of the benchmark's disagreements lie where the transcript level is near the boundary between the off and on components, which the authors say calls for care. ^c07
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Having observed most discrepancies between our modeling results and protein-level expression near the boundary between on and off states, it is prudent to treat these cases more carefully."
    - about:: [[sign of transmission]]
- For the transcription factor fkh, called on in 14 cell types over a 35-fold range of abundance (60 to 2,103 TPM), the protein was found in all but one of 28 cell types visualised that the calls expected; the one miss, Tm4, had 60 TPM, while Dm9 at 61 TPM had detectable protein. ^c08
    - kind:: measurement
    - where:: Results, "Evaluating accuracy of TAPIN-seq measurements"; Figure 3F,G
    - quote:: "Of 28 cell types that we visualized at the protein level, fkh was detected in all but one that we expected from TAPIN-seq"
    - quote:: "The sole exception, Tm4, has a *fkh* abundance (60 TPM) near the border between the inferred off and on states (Figure 3F). However, we did detect protein in Dm9, which had a near identical raw transcript abundance (61 TPM)."
    - about:: [[sign of transmission]]
    - note:: Not a receptor. It shows that cells near 60 TPM can go either way in protein. The tagged proteins came from BAC transgenes.
- For the transcription factor Ets65A, two of 11 cells tested disagreed with the call: protein was not detected in Tm20 (70 TPM) and epithelial glia (161 TPM) and was weakly detected in Dm3 (77 TPM). ^c09
    - kind:: measurement
    - where:: Results, "Evaluating accuracy of TAPIN-seq measurements"; Figure 3H
    - quote:: "Similarly evaluating *Ets65A* expression identified two mismatches out of 11 tested cells (Figure 3H, Figure 3—figure supplement 2B)."
    - about:: [[sign of transmission]]
    - note:: Not a receptor. The text lists three cells for two mismatches: the quoted sentence names Tm20 and epithelial glia as undetected and Dm3 as weakly detected.
- Transcript carried over from other cells shows up in cells that do not make it: the primary rhodopsin ninaE reached 2,702 TPM in a mushroom body cell type, yet the model called it on only in R1-6 photoreceptors. ^c10
    - kind:: observation
    - where:: Results, "Interpreting transcript abundance with mixture modeling"; Figure 3, supplement 1A-C
    - quote:: "the model correctly inferred that only R1-6 photoreceptors expressed the primary rhodopsin *ninaE*, although *ninaE* abundance in other cells reached as high as 2,702 TPM (the mushroom body cell type PAM\_1)"
    - about:: [[sign of transmission]]
    - note:: So a high TPM alone is not a call; the call depends on the gene's own two components.
- Imperfections of the driver lines give false positives. Tm20 and Dm1 group together in the expression tree because of shared pigment cell contamination in their drivers, from genes (lz, Pdh, bw) found only in these two lines. ^c11
    - kind:: observation
    - where:: Results, "Examining the relation between cell types using transcriptomes"
    - quote:: "These are examples of imperfections in the GAL4 driver lines. While they can lead to some false positives for the main target cell types, they can also provide additional information."
    - quote:: "this grouping is driven by shared pigment cell contamination in the GAL4-tagged patterns of these driver lines"
    - about:: [[sign of transmission]]
- Male and female expression profiles were not very different, so flies were not sorted by sex for the libraries. ^c12
    - kind:: observation
    - where:: Results, "Measuring transcriptomes with INTACT- and TAPIN-seq"; Figure 2, supplement 1F
    - quote:: "We did not sort the sex of flies when preparing TAPIN-seq libraries, as we did not observe large differences in male and female expression profiles (Figure 2—figure supplement 1F)."
    - about:: [[sign of transmission]]
    - note:: Figure 2, supplement 1F is T4.T5 only, by its legend: "T4.T5 transcriptomes of female (y-axis) and male (x-axis) flies are well correlated, but also recover known sex-specific genes". The libraries are of mixed sex, so a cell type's call is not a call for either sex.
- The Gad1 call in Mi9 (mean 276 TPM) is far lower than in Mi4 (2165 TPM) and in the predicted GABAergic cells (mean 1870 TPM); the authors judge the Mi9 Gad1 signal to come from contaminating Mi4 and other GABAergic cells, and say that FISH and antibody experiments did not detect Gad1 in Mi9. ^c13
    - kind:: interpretation
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"
    - quote:: "one assignment inferred by our model that seems unlikely and is not supported by other available data is the presence of *Gad1* in Mi9, which was not detected in the FISH or antibody experiments mentioned above"
    - quote:: "(mean 276 TPM in Mi9; 2165 TPM in Mi4; 1870 mean TPM in predicted GABAergic cells), we attribute the Mi9 *Gad1* signal to contaminating contributions from other GABAergic cells such as Mi4."
    - about:: [[GABA]], [[glutamate]]
    - note:: Mi9 is glutamatergic by VGlut by the same article ([[Davis 2020#^c38]]). A case of a probable false positive at 276 TPM, a level the model nevertheless called on.
- Transmitters are assigned from four marker genes: Hdc for histamine, Gad1 for GABA, VAChT for acetylcholine and VGlut for glutamate. ^c14
    - kind:: definition
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"
    - quote:: "We used histamine decarboxylase (*Hdc*), glutamate decarboxylase (*Gad1*), the vesicular acetylcholine transporter (*VAChT*), and the vesicular glutamate transporter (*VGlut*) to identify potential histaminergic, GABAergic, cholinergic, and glutamatergic cell types, respectively"
    - about:: [[glutamate]], [[GABA]], [[acetylcholine]], [[histamine]]
- For nearly all profiled neurons the markers indicate a single one of the four fast transmitters. ^c15
    - kind:: observation
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"; Figure 6A; Discussion
    - quote:: "Our model unambiguously inferred expression states for these genes and indicated a single transmitter (from this group) for nearly all neurons we profiled."
    - quote:: "Nearly all neuronal cell types in our catalogue appear to express exactly one of these four transmitters."
    - about:: [[cotransmission]]
- The cholinergic marker ChAT matched VAChT almost perfectly across cell types. The one exception, ChAT without VAChT in the R7 driver line, is put down to dorsal rim R8 cells labelled by that driver. ^c16
    - kind:: observation
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"
    - quote:: "matched *VAChT* expression almost perfectly (the two genes also share an exon)"
    - quote:: "The sole exception, apparent expression of *ChAT* but not *VAChT* in R7 photoreceptors, likely results from a subset of dorsal rim R8 cells labeled by the R7 driver line"
    - about:: [[acetylcholine]]
- Candidate dopaminergic neurons were those expressing ple (tyrosine hydroxylase), ddc, Vmat and DAT together; only known dopaminergic cell types and one medulla neuron, Mi15, did. ^c17
    - kind:: observation
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"; Figure 6A
    - quote:: "only known dopaminergic cell types and one medulla neuron (Mi15) expressed this combination"
    - about:: [[dopamine]]
    - note:: DAT, ple and ddc were also each expressed in several cell types without Vmat, so a single one of them is not a dopamine call.
- Vmat protein was found in Mi15, which the article calls the first identified columnar dopaminergic cell type within the optic lobe. ^c18
    - kind:: observation
    - where:: Results, "Co-expression of canonical small molecule transmitters with non-canonical transmitters is widespread"; Figure 6B
    - quote:: "We confirmed expression of Vmat protein in Mi15 (Figure 6B), the first identified columnar dopaminergic cell type within the optic lobe"
    - about:: [[dopamine]]
- Both Mi15 drivers express dopaminergic and cholinergic markers. ^c19
    - kind:: observation
    - where:: Results, "Co-expression of canonical small molecule transmitters with non-canonical transmitters is widespread"
    - quote:: "Both Mi15 drivers express dopaminergic and cholinergic markers"
    - about:: [[cotransmission]], [[dopamine]], [[acetylcholine]]
- Neuron type T1 expressed none of the markers VGlut, VAChT, Vmat and Gad1. It does not express bruchpilot, and electron microscopy has found few T1 presynaptic sites. ^c20
    - kind:: observation
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"
    - quote:: "One neuronal cell type, T1, expressed none of the neurotransmitter markers *VGlut*, *VAChT*, *Vmat,* and *Gad1* (Figure 6A)."
    - quote:: "it does not express bruchpilot (*brp*), a key component of presynaptic active zones"
    - about:: [[glutamate]], [[GABA]], [[acetylcholine]]
    - note:: Histamine was not among the markers listed for T1 in this sentence.
- Where the article's transmitter assignments differ from earlier ones made with reporter transgenes, the authors attribute the difference to unfaithful transgene expression and judge their own assignments more reliable. ^c21
    - kind:: interpretation
    - where:: Results, "Profiles identify candidate neurotransmitter output for most neuron types"
    - quote:: "we see considerable differences between our assignments and some previous work that used reporter transgenes"
    - quote:: "which we generally attribute to unfaithful transgene expression patterns. We believe our assignments to be more reliable"
    - about:: [[glutamate]], [[GABA]], [[acetylcholine]]
    - note:: The cell types and the transmitters that differ are not named in the text read (Raghu and Borst 2011; Raghu et al. 2013 are cited).
- Lim3 is expressed in the GABAergic Dm10 and not in the other Dm cell types profiled; the legend says Lim3 was not expressed in cholinergic Dm12, and also that all other Dms in the group are glutamatergic. ^c22
    - kind:: observation
    - where:: Figure 6, supplement 1C legend; Results, "Transcriptional regulation of neurotransmitter output"
    - quote:: "This example highlights a case where Lim3 expression identifies a cell type in a group of similar cells (the Dm cells profiled in this study) that is GABAergic (all other Dms in this group are glutamatergic)."
    - quote:: "The Gad1-associated gene Lim3 does not express in cholinergic Dm12 neurons, but does in the GABA-ergic Dm10 neurons."
    - about:: [[GABA]], [[glutamate]], [[acetylcholine]]
    - note:: The two sentences of the legend do not agree on Dm12 (cholinergic in one, glutamatergic by the other) and the text does not settle it. Read the table before using Dm12.
- Both R8 drivers express cholinergic and histaminergic markers; the cholinergic marker VAChT was found as tagged protein in R8 medulla terminals and not in R7. ^c23
    - kind:: observation
    - where:: Results, "Presynaptic cholinergic markers and absence of histamine receptors in some postsynaptic targets"; Figure 8A,B
    - quote:: "both R8 drivers expressed cholinergic and histaminergic markers"
    - quote:: "These experiments showed VAChT-HA labeling in medulla terminals of R8 but not R7 cells"
    - about:: [[cotransmission]], [[acetylcholine]], [[histamine]]
    - note:: The tag is HA on VAChT at its own locus, expressed after recombinase removes a stop cassette in R8 cells.
- All seven R8 targets that are in the dataset and identified by electron microscopy (Dm9, Mi1, Mi4, Mi15, R7, L1, Tm20) express one or more nicotinic subunits. ^c24
    - kind:: observation
    - where:: Results, "Presynaptic cholinergic markers and absence of histamine receptors in some postsynaptic targets"; Figure 7A, 8C
    - quote:: "Postsynaptic partners of R8 cells identified by electron microscopy reconstructions include seven cell types in our dataset: Dm9, Mi1, Mi4, Mi15, R7, L1 and Tm20"
    - quote:: "All of these express one or more nAChR subunits (Figure 7A)."
    - about:: [[acetylcholine]], [[histamine]]
    - note:: The subunits are in Figure 7A, which the transcription does not give as numbers. "At least five synapses" is the EM cutoff for target cell types in Figure 8C (legend).
- Histamine-gated chloride channel genes are selective among R8's targets. L1, Tm20 and Dm9 express ort. HisCl1 transcripts were found in the R7 and R8 driver lines. No evidence of ort or HisCl1 was found in Mi4, Mi1 and Mi15. ^c25
    - kind:: observation
    - where:: Results, "Presynaptic cholinergic markers and absence of histamine receptors in some postsynaptic targets"; Figure 8C,D
    - quote:: "L1, Tm20 and Dm9 express *ort*, consistent with previous reports"
    - quote:: "*HisCl1* transcripts were detected in the R7 as well as R8 driver lines"
    - quote:: "we did not find evidence of expression of *ort* or *HisCl1* in Mi4, Mi1 and Mi15"
    - about:: [[histamine]], [[sign of transmission]]
    - note:: Mi4, Mi1 and Mi15 are targets of a photoreceptor (R8) that makes histamine, yet carry no histamine receptor gene by this call. Whether the call fails or a second transmitter is at work is what the article concludes in [[Davis 2020#^c27]].
- At one reconstructed R8 cell's presynaptic sites, cell types with and without histamine receptor expression are often next to the same presynapse; for a reconstructed R7 cell this is not so, and all of R7's targets express a histamine receptor. ^c26
    - kind:: anatomy
    - where:: Results, "Presynaptic cholinergic markers and absence of histamine receptors in some postsynaptic targets"; Discussion; Figure 8F,G
    - quote:: "processes of cell types with and without histamine receptor expression are often located near the same R8 presynapse (Figure 8F), whereas this is not the case for a reconstructed R7 cell (Figure 8G)"
    - quote:: "In contrast, R7 only expresses the histaminergic marker *Hdc*, and all of its targets express a histamine receptor (Figure 8G)."
    - about:: [[cotransmission]], [[histamine]]
    - note:: One R8 cell (#111) and one R7 cell (#205) of the medulla EM reconstruction of Takemura 2013, by the Methods. Target cell types not profiled were scored unknown.
- From the transcripts and the targets' receptors, the authors conclude that R8 cells have a dual histaminergic and cholinergic phenotype; the spatial pattern fits either co-release or separately regulated release from different vesicles at the same sites. ^c27
    - kind:: interpretation
    - where:: Discussion; Results, "Presynaptic cholinergic markers and absence of histamine receptors in some postsynaptic targets"
    - quote:: "these findings make a strong case for a dual histaminergic and cholinergic transmitter phenotype of R8 cells"
    - quote:: "This spatial pattern is compatible with either co-release of histamine and ACh or independently regulated release from different vesicles at the same sites."
    - about:: [[cotransmission]], [[acetylcholine]], [[histamine]]
    - note:: The article says that the function of acetylcholine release by R8 needs further experiments.
- The nitric oxide synthase Nos is expressed in the lamina cell types C2, C3 and Lawf2 and the medulla cell types Mi4, Pm4, Tm4 and Mi15; Nos protein was confirmed in C3. ^c28
    - kind:: observation
    - where:: Results, "Co-expression of canonical small molecule transmitters with non-canonical transmitters is widespread"; Figure 6C
    - quote:: "We observed very specific expression of its synthesizing enzyme, nitric oxide synthase (*Nos*), in the lamina (C2, C3, and Lawf2) and medulla (Mi4, Pm4, Tm4 and Mi15)."
    - about:: [[cotransmission]]
    - note:: Mi4 is GABAergic and Mi15 dopaminergic and cholinergic by the markers above. Nitric oxide can act away from synapses, by the article.
- Neurotransmitter receptors are in general broadly expressed, so that each cell type can detect several transmitters; nearly all cells expressed receptors for acetylcholine, GABA and glutamate, and with the exception of histamine most cells express receptors or subunits for nearly all transmitters. ^c29
    - kind:: observation
    - where:: Results, "Broad and patterned expression of neurotransmitter receptors"; Figure 7A legend
    - quote:: "In general, neurotransmitter receptors are broadly expressed, qualifying each cell type to detect multiple neurotransmitters (Figure 7A)."
    - quote:: "Nearly all cells expressed receptors for acetylcholine, GABA, and glutamate, as expected from the combination of predicted transmitter phenotypes and connectomics data."
    - quote:: "With the exception of histamine, most cells express receptors or receptor subunits for nearly all neurotransmitters."
    - about:: [[sign of transmission]], [[glutamate receptors]]
    - note:: The cell-by-gene calls are in Figure 7A, a heatmap, and on opticlobe.com; the transcription holds no table of them.
- Receptors for serotonin, dopamine, octopamine and neuropeptides were widespread; octopamine receptors were expressed in broad but gene- and cell-type specific patterns, and Oamb protein was found in specific lamina neurons and glia, including Lawf2. ^c30
    - kind:: observation
    - where:: Results, "Broad and patterned expression of neurotransmitter receptors"; Figure 6D, 7C
    - quote:: "Receptors for neuromodulators such as serotonin, dopamine, octopamine, and neuropeptides in general were also widespread (Figure 6D)."
    - quote:: "We confirmed Oamb expression at the protein level in specific lamina neurons and glia, including Lawf2 cells previously shown to be octopamine sensitive"
    - about:: [[serotonin]], [[dopamine]], [[octopamine]]
    - note:: Which receptor genes and which cell types are in the figures, not in the text. Oamb protein was seen with a protein-trap GAL4 driving membrane GFP (Figure 7C legend).
- The glutamate-gated chloride channel GluClα, thought to be the main mediator of inhibitory glutamatergic transmission in flies, is expressed in most but not all of the cell types profiled. ^c31
    - kind:: observation
    - where:: Results, "Broad and patterned expression of neurotransmitter receptors"; Figure 7A,B
    - quote:: "Some receptors, such as the *GluClalpha* glutamate-gated chloride channel, thought to be the main mediator of inhibitory glutamatergic transmission in flies, were expressed in most but not all cell types (Figure 7A,B)."
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: "Thought to be" is the article's wording for the role; it is not shown here.
- GluClα tagged with GFP is seen in the optic lobe in many lamina neurons and in proximal satellite, epithelial and marginal glia. ^c32
    - kind:: observation
    - where:: Figure 7B legend
    - quote:: "The lamina pattern includes many neurons as well as proximal satellite, epithelial and marginal glia."
    - about:: [[glutamate receptors]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The legend does not name which neurons.
- The transcripts predict that GluClα is absent from some cell types, including photoreceptors, and strongly expressed in epithelial glia. ^c33
    - kind:: observation
    - where:: Results, "Diverse patterns of glutamate receptor expression in the targets of a single local interneuron type in the lamina"; Figure 7A, 9F
    - quote:: "the predicted absence of *GluClalpha*, otherwise broadly expressed in neurons, from some cell types, including photoreceptors (Figures 7A and 9F) and its strong expression in epithelial glia"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Of the cell types where GluClα is absent, the text names only the photoreceptors and Dm9 ([[Davis 2020#^c36]]). The others are in Figure 7A.
- The kainate receptor subunit EKAR (Ekar) was detected only in photoreceptor neurons (R1-6, R7 and R8). ^c34
    - kind:: observation
    - where:: Results, "Broad and patterned expression of neurotransmitter receptors"; "Diverse patterns of glutamate receptor expression…"; Figure 9F
    - quote:: "the *EKAR* glutamate receptor subunit detected only in photoreceptor neurons, consistent with previous work"
    - quote:: "*EKAR* is also expressed in R7 and R8 cells, which project to the medulla and are not postsynaptic to Lai."
    - about:: [[glutamate receptors]]
    - note:: The article writes EKAR. Whether this is the gene Ekar of the kainate family is by the article's own words "glutamate receptor subunit"; the type of channel is not stated in the sentence.
- The kainate-type subunit CG3822 was strongly enriched in the lamina interneurons Lai, the only known source of vesicular glutamate release in the lamina. ^c35
    - kind:: observation
    - where:: Results, "Diverse patterns of glutamate receptor expression in the targets of a single local interneuron type in the lamina"
    - quote:: "was strongly enriched in the lamina intrinsic Lai cells"
    - quote:: "Lai neurons are the only known source of vesicular glutamate release in the lamina"
    - about:: [[glutamate receptors]], [[glutamate]]
    - note:: The article infers that CG3822 in Lai is pre- or perhaps extrasynaptic ("function in Lai is predicted to also be pre- or perhaps extrasynaptic"), from the cell making glutamate itself.
- Dm9 is predicted to lack GluClα, so that glutamatergic input to Dm9 from Dm8 may be excitatory; Dm9 and Lai are both glutamatergic and express the histamine receptor ort. ^c36
    - kind:: interpretation
    - where:: Figure 9 legend; Results, "Comparisons of cell shape, synaptic connectivity and receptor expression…"
    - quote:: "The predicted absence of GluCl-alpha in Dm9 suggests that glutamatergic input from Dm8 to Dm9 may be excitatory."
    - quote:: "both are glutamatergic and express *ort* histamine receptors"
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]], [[histamine]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A prediction from a missing transcript, not tested. The article does not name which excitatory glutamate receptor Dm9 carries in this sentence; it says Dm9 receives "excitatory input from the photoreceptor targets L3 and Dm8".
- The same glutamate released by Lai is predicted to have very different effects on different targets, because of the receptors they carry; glutamate may be inhibitory or excitatory depending on them. ^c37
    - kind:: interpretation
    - where:: Results, "Broad and patterned expression of neurotransmitter receptors"; "Diverse patterns of glutamate receptor expression…"
    - quote:: "glutamatergic transmission in *Drosophila* may be either inhibitory or excitatory, depending on the receptors"
    - quote:: "a transmitter released by one neuron type, here Lai, is predicted to have very different effects on target cells due to the receptors they express"
    - about:: [[sign of transmission]], [[glutamate receptors]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The article states the need to measure receptors "to assign potential synaptic signs to connectomes" (Results, "Broad and patterned expression of neurotransmitter receptors"). It does not give a rule that turns the expression calls into a sign.
- The inputs to T5 (Tm1, Tm2, Tm4, Tm9) are all cholinergic, whereas the inputs to T4 are a mixture of GABAergic (C3, Mi4), cholinergic (Mi1, Tm3) and glutamatergic (Mi9) cell types, which the authors take to suggest different input signs. ^c38
    - kind:: observation
    - where:: Figure 7, supplement 1A legend
    - quote:: "all of the inputs to T5 (Tm1, Tm2, Tm4, and Tm9) are cholinergic, whereas the inputs to T4 are a mixture of GABAergic (C3, Mi4), cholinergic (Mi1, Tm3), and glutamatergic (Mi9), suggesting different input signs"
    - about:: [[sign of transmission]], [[glutamate]], [[GABA]], [[acetylcholine]]
    - note:: The sign is guessed from the transmitter alone here.
- The GABA-A subunits Rdl and Lcch3 were expressed in nearly all neurons of the dataset, whereas Grd and the predicted subunit CG8916 were expressed in a minority of cell types. ^c39
    - kind:: observation
    - where:: Results, "Potentially excitatory GABA-A receptors in lamina monopolar cells"; Figure 7A, 9A,B
    - quote:: "*Rdl* and *Lcch3* were expressed in nearly all neurons in our dataset (Figure 7A, Figure 9A,B), consistent with the general inhibitory nature of GABA signaling"
    - quote:: "*Grd* and another predicted GABA-A receptor subunit, *CG8916,* were expressed in a minority of cell types"
    - about:: [[GABA]], [[sign of transmission]]
- Photoreceptor neurons expressed none of the four GABA-A transcripts (Rdl, Lcch3, Grd, CG8916); lamina monopolar cells L1 and L2 were the only other neurons without significant Rdl, and both express Grd, Lcch3 and CG8916. ^c40
    - kind:: observation
    - where:: Results, "Potentially excitatory GABA-A receptors in lamina monopolar cells"; Figure 9B
    - quote:: "Photoreceptor neurons, for which no major GABAergic inputs have been identified by connectomics, expressed none of the four transcripts (Figure 9B)."
    - quote:: "Lamina monopolar L1 and L2 were the only neurons other than photoreceptors that did not express significant levels of *Rdl*. However, both express *Grd*, *Lcch3* and also *CG8916*."
    - about:: [[GABA]], [[sign of transmission]]
- In some other neurons, for example Dm8 and Mi4, Rdl and Grd were detected together. ^c41
    - kind:: observation
    - where:: Results, "Potentially excitatory GABA-A receptors in lamina monopolar cells"
    - quote:: "In these neurons (e.g., Dm8 or Mi4), *Rdl* and *Grd* were detected together"
    - about:: [[GABA]], [[sign of transmission]]
    - note:: The article raises as open whether the subunits are placed at different synapses or co-assemble.
- The authors suggest that some or all GABA-A receptors in L1 and L2 may be cation channels and not chloride channels, so that GABA could depolarise them; this rests on in vitro subunit findings of other studies and is not tested. ^c42
    - kind:: interpretation
    - where:: Results, "Potentially excitatory GABA-A receptors in lamina monopolar cells"
    - quote:: "this result suggests that some or all GABA-A receptors in L1 and L2 may be cation rather than chloride channels"
    - quote:: "However, the in vivo significance of this difference is unknown."
    - about:: [[GABA]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A case where one transmitter, GABA, is concluded to be possibly excitatory for one cell type (L1, L2) and inhibitory for most. Q031 is about glutamate; the matter is the same, a sign set by the receiver. The in vitro results are of Zhang 1995 and Gisselmann 2004, see Leads.
- The main GABAergic inputs to L1 and L2 are the neurons C2 and C3, by synapse counts and the article's transmitter calls. ^c43
    - kind:: anatomy
    - where:: Results, "Potentially excitatory GABA-A receptors in lamina monopolar cells"
    - quote:: "Based on synapse counts and our transmitter data, the main GABAergic inputs to L1 and L2 are C2 and C3 neurons"
    - about:: [[GABA]], [[synapse count]], [[sign of transmission]]
- At single synapses of the reconstructed C2 cell in the medulla, postsynaptic cells with different GABA-A subunit profiles (Rdl and Grd) are found at the same synapse. ^c44
    - kind:: anatomy
    - where:: Results, "Potentially excitatory GABA-A receptors in lamina monopolar cells"; Figure 9D
    - quote:: "we observed that cells with different GABA-A profiles can be postsynaptic at the same synapse (Figure 9D)"
    - about:: [[GABA]], [[sign of transmission]]
    - note:: One C2 cell (#214), by the Methods.
- To map receptor expression onto synapses, a receptor gene was called on in a target cell type at p(on) of at least 0.8 and off at anything below that; target cell types not profiled were scored as unknown. ^c45
    - kind:: definition
    - where:: Methods, "Mapping receptor expression onto synapses"
    - quote:: "we discretized their expression as either on (p(on)&gt;=0.8) or off (p(on)&lt;0.8). For cell types that we did not profile, we classified them as unknown receptor expression."
    - about:: [[sign of transmission]]
    - note:: This treats an ambiguous call (0.2 to 0.8) as off, unlike [[Davis 2020#^c03]].
- Cell types are named by the anatomy of the cells a driver labels, confirmed by layer pattern and single-cell labelling; a driver may label a group of related types, and some of the 67 types are strictly groups. ^c46
    - kind:: definition
    - where:: Results, "Genetic tools for labeling the visual system"; "Measuring transcriptomes with INTACT- and TAPIN-seq"
    - quote:: "examined anatomical features such as layer patterns in higher resolution images to identify specific cell types"
    - quote:: "We note that a few of our cell types are strictly groups of related cell types (for example, the muscle cells or, at a different level of a cell type hierarchy, the T4 and T5 cells, with four subtypes each)."
    - about:: [[sign of transmission]]
    - note:: The names are those of the optic lobe literature (Fischbach and Dittrich; Nern 2015; Wu 2016 are cited). The article does not match them to a connectome's names.
- Matched against single cell clusters of the optic lobe and the whole brain, few of the article's cell type profiles have a one-to-one cluster (T1, Tm1, Dm8, Dm9, Pm3); several match one cluster together (R1-6, R7, R8 subtypes in cluster 53; L1 to L5 in cluster 20; Lawf1 and Lawf2; T4 and T5), and others have none (Dm4, Dm11, Mi4, Tm2, Tm20, LPLC1). ^c47
    - kind:: observation
    - where:: Results, "Reference bulk transcriptomes help interpret single cell transcriptomes"; Figure 5C
    - quote:: "we observed few one-to-one matching clusters for our TAPIN-seq profiles (e.g., T1, Tm1, Dm8, Dm9, Pm3), several one-to-many matches"
    - quote:: "as well as TAPIN-seq cell types without a matching cluster (e.g., Dm4, Dm11, Mi4, Tm2, Tm20, LPLC1)"
    - about:: [[sign of transmission]]
    - note:: Cluster numbers are those of Davie 2018's whole-brain map for the clusters named. Not about receptors: it limits how far a single-cell receptor call can be carried to a named cell type.

## Leads

- The expression table by cell type and gene (probabilities and TPM): the interactive table at http://www.opticlobe.com (not fetched; "to be looked at by hand" in the fetch record below), and the raw and processed transcriptome data at NCBI GEO, accession GSE116969. The article's Supplementary file 1 holds (A) all drivers, (B) RNA-seq samples, (C) benchmark entries, (D) marker genes, (E) anatomy details, (F) buffers; none is the expression matrix. The figure 7A heatmap of receptor calls has no source-data table in the text read. The code (http://github.com/fredpdavis/opticlobe) is cloned in `repo/opticlobe/` and holds sample lists and the Stan models, not the called matrix, as far as the folder listing shows.
- Glutamate receptor calls for the lamina (Figures 7A, 9F) and a GABA-A table (Figure 9B) are only in the figures, not in the text read. A reader should take them from opticlobe.com or the GEO data.
- Kenyon cells cholinergic: Barnstedt et al. 2016; Crocker et al. 2016. ChAT, Gad1 and VGlut in Mi1, Mi4 and Mi9, by FISH and immunolabelling: Long et al. 2017; Takemura et al. 2017. Earlier transmitter assignments by reporter transgenes that this article disagrees with: Raghu and Borst 2011; Varija Raghu et al. 2011; Raghu et al. 2013.
- GABA-A subunit assembly in vitro: homomeric Rdl or heteromeric Rdl/Lcch3 form GABA-gated chloride channels (Zhang et al. 1995); Lcch3/Grd form GABA-gated cation channels (Gisselmann et al. 2004). Lamina monopolar cells of the housefly Musca depolarise to GABA and hyperpolarise to histamine (Hardie 1987).
- Histamine receptors in L1, Tm20 and Dm9 (ort): Gao et al. 2008; HisCl1 in R7 and R8: Schnaitmann et al. 2018; Tan et al. 2015. Double mutants lacking both histamine receptors are not completely blind (Gao et al. 2008); HisCl1 in light entrainment (Alejevski et al. 2019).
- EKAR in photoreceptors and reduced photoreceptor response at low light after loss of Lai output or EKAR function: Hu et al. 2015. CG3822 in presynaptic homeostatic control: Kiragasi et al. 2017.
- Synapse-level data used: Takemura et al. 2013, 2015 (medulla and lamina); Rivera-Alba et al. 2011 (lamina counts).
- The single-cell optic lobe and whole-brain maps this one is compared with: Konstantinides et al. 2018; Davie et al. 2018.

## Files

- `data/geo-GSE116969/`: the deposit's eleven data tables and their description, fetched by the user from NCBI GEO (accession GSE116969) on 2026-11-24. Tables 7a and 7b are the abundance and the probability of expression of each modelled gene in each of 77 cell types; [[glutamate receptor calls by cell type]] is read from them. They were not compared with the article's figures.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.50901
- By Europe PMC's record: A genetic, genomic, and computational resource for exploring neural circuit function. *eLife*, 2020. Open access: yes, licence cc0.
- Directory: paper/
    - `PMC7034979.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7034979.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 31, of which displayed: 13
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 12
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 2
        -     ℒ
        -     𝒩
        - maths that does not parse as LaTeX: 0
    - `PMC7034979.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `elife-50901-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/50901/elife-50901-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 45 files, 4.9 MB. 42 are images (the article's figures among them).
- The other files: `elife-50901-supp1.xlsx`, `elife-50901-supp2.docx`, `elife-50901-transrepform.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data and software availabilityAll raw and processed transcriptome data is available from NCBI GEO (accession GSE116969). The shell scripts used to process the raw RNA-seq data, and the R and Stan programs that implement the mixture model as well as generate all figures and tables in this paper are available at github (http://github.com/fredpdavis/opticlobe). The cell type-level expression table can be explored interactively at http://www.opticlobe.com. Data availabilityAll raw and processed transcriptome data is available from NCBI GEO (accession GSE116969).The following dataset was generated:Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. 2019. A genetic, genomic, and computational resource for exploring neural circuit function. NCBI Gene Expression Omnibus. GSE116969The following previously published datasets were used:Konstantinides N, Kapuralin K, Desplan C. 2018. RNA sequencing of Drosophila melanogaster optic lobe cell types. NCBI Gene Expression Omnibus. GSE103772Konstantinides N, Kapuralin K, Desplan C. 2018. Single-cell RNA sequencing of Drosophila melanogaster optic lobe cells. NCBI Gene Expression Omnibus. GSE103771Davie K, Janssens J, Koldere D, Aerts S. 2018. A single-cell transcriptome atlas of the ageing Drosophila brain. NCBI Gene Expression Omnibus. GSE107451 Data Availability StatementAll raw and processed transcriptome data is available from NCBI GEO (accession GSE116969). The shell scripts used to process the raw RNA-seq data, and the R and Stan programs that implement the mixture model as well as generate all figures and tables in this paper are available at github (http://github.com/fredpdavis/opticlobe). The cell type-level expression table can be explored interactively at http://www.opticlobe.com.All raw and processed transcriptome data is available from NCBI GEO (accession GSE116969).The following dataset was generated:Davis FP, Nern A, Picard S, Reiser MB, Rubin GM, Eddy SR, Henry GL. 2019. A genetic, genomic, and computational resource for exploring neural circuit function. NCBI Gene Expression Omnibus. GSE116969The following previously published datasets were used:Konstantinides N, Kapuralin K, Desplan C. 2018. RNA sequencing of Drosophila melanogaster optic lobe cell types. NCBI Gene Expression Omnibus. GSE103772Konstantinides N, Kapuralin K, Desplan C. 2018. Single-cell RNA sequencing of Drosophila melanogaster optic lobe cells. NCBI Gene Expression Omnibus. GSE103771Davie K, Janssens J, Koldere D, Aerts S. 2018. A single-cell transcriptome atlas of the ageing Drosophila brain. NCBI Gene Expression Omnibus. GSE107451"
- http://www.opticlobe.com: not a kind of address the program fetches.
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE116969: named in the statement; not fetched.
- http://github.com/fredpdavis/opticlobe: cloned into `repo/opticlobe/` at 3d35f04736a3747d74e2999439aeed71835f4974 (2020-02-14), 17 MB, licence file `LICENSE`. Not run.

### Still wanted

- http://www.opticlobe.com: to be looked at by hand

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-50901-supp2.docx` → `elife-50901-supp2.md` beside it: 113,003 characters.
- `data/supplementary/elife-50901-transrepform.pdf` → `elife-50901-transrepform.md` beside it: 5,323 characters from 2 pages.
