---
kind: source
key: sustar-2026
title: "Glutamate receptor composition at Drosophila neuromuscular junctions depends on developmental stage and muscle identity"
authors: Sustar A, Qiu C, Xiong Y, Dickman DK, Tuthill JC
year: 2026
journal: eLife
doi: 10.7554/eLife.111371
stage: partial
text: paper/PMC13722416.md
conditions: Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.
read: 2026-11-20, for the model's footing. Abstract, Introduction, Results, Discussion, Limitations and Materials and methods of the transcription (the publisher's XML); the MDAR checklist transcription not read for claims. From the publisher's XML.
---
Which glutamate receptor genes are expressed in muscles and motor neurons of larval and adult flies, found with GAL4 reporter lines, antibodies, endogenously tagged proteins and the Fly Cell Atlas single-nucleus RNA-seq. The matter for the model is the receptors that glutamate from motor neurons meets at the muscle, and the glutamate-gated chloride channel GluClα, which is the inhibitory glutamate receptor, found extrasynaptically in adult muscle. No electrical recording was made.

## Conditions

- Animal: *Drosophila melanogaster*; third-instar larvae and adults 2 to 4 days after eclosion. For adult hemisections "whole female flies" were fixed; sex of other adult preparations not stated. Very young (0 to 2 h) and old (20 days) flies were also imaged where no GAL4 signal was seen.
- Raised at 25 °C on cornmeal, agar and molasses food. Fixed tissue; staining at room temperature.
- Methods: GAL4 (T2A gene trap lines for 15 of the 16 GluR genes) driving GFP; antibodies to GluRIIB, GluRIIC, GluRIID, GluRIIE; endogenously tagged GluRIIA, GluRIIB, Neto-β, Neto-α, GluClα (V5); Brp for active zones; phalloidin for muscle; confocal imaging.
- Numbers: at least six animals per genotype for the tables; two stacks from two representative flies per genotype for GAL4 patterns; at least four image stacks per staining and tissue; 10 femurs per experiment for the femur.
- Expression was scored by eye: three levels of intensity (undetected, weak, strong) and five levels of fraction of muscles. No statistics.
- RNA-seq: Fly Cell Atlas data (Li et al. 2022) through SCope, tissues as that atlas annotates them. Not re-sequenced.
- No recording of any muscle or neuron voltage or current.
- A limit the article states: "not detected" is used throughout instead of "absent"; every method can give false negatives.

## Claims

- All five GluRII subunits (GluRIIA to GluRIIE) are found at the neuromuscular junctions of larval body wall muscle. ^c01
    - kind:: anatomy
    - where:: Results, "Larval and adult muscles express distinct GluRs"; Figure 2C
    - quote:: "confirmed that all five GluRII subunits are expressed at NMJs throughout larval body wall muscle"
    - about:: [[glutamate receptors]]
    - note:: Larvae, not adults. Included as the larval reference against which the adult is compared.
- Adult abdominal muscle shows the larval pattern of the five GluRII subunits, with weaker labelling of GluRIIB and GluRIIE than in the larva. ^c02
    - kind:: anatomy
    - where:: Results, "Larval and adult muscles express distinct GluRs"; Figure 2C; Discussion, "Adult abdominal muscles are similar to larvae"
    - quote:: "We observed a similar expression pattern in the adult abdomen"
    - quote:: "the labeling of *GluRIIB* and *GluRIIE* was weaker than in the larva"
    - about:: [[glutamate receptors]]
- In adult indirect flight muscle none of the five GluRII subunits was detected by antibody staining or endogenous tagging; the GAL4 reporters were undetectable, or for GluRIIE extremely faint. ^c03
    - kind:: anatomy
    - where:: Results, "Larval and adult muscles express distinct GluRs"; Figure 2C, Figure 2 supplements 3 and 5 to 8
    - quote:: "in adult indirect flight muscles we did not detect any of the five GluRII subunits by antibody staining or endogenous tagging, and GAL4 reporters for these subunits were either undetectable or, in the case of GluRIIE, extremely faint"
    - about:: [[glutamate receptors]]
    - note:: "Not detected", not "absent"; the article says the faint GluRIIE reporter signal is probably a false positive, since antibody and RNA-seq did not detect it. In the same preparations Brp, Neto-β::sfGFP and GluClα::V5 were detected.
- Leg coxa muscles express subsets of the GluRII subunits that differ between muscle subtypes, and the pattern is the same across flies. ^c04
    - kind:: anatomy
    - where:: Results, "Larval and adult muscles express distinct GluRs"; Figure 2 supplement 9
    - quote:: "Leg coxa muscles expressed subsets of GluRII subunits that varied across specific muscle subtypes"
    - quote:: "though this expression was consistent across flies"
    - about:: [[glutamate receptors]]
- In the adult front-leg femur, GluRIIB is found at the neuromuscular junctions of the tibia extensor but not of the accessory tibia flexors, and GluRIIC at the accessory tibia flexors but not at the more proximal muscles. ^c05
    - kind:: anatomy
    - where:: Results, "Different leg muscles express distinct iGluRs"; Figure 3C to F
    - quote:: "GluRIIB was expressed at NMJs of tibia extensor muscles but was not detected in other muscles, including the accessory tibia flexors"
    - quote:: "GluRIIC was expressed at NMJs of the more distal accessory tibia flexor muscles but was not detected in the more proximal muscles"
    - about:: [[glutamate receptors]]
- Within the tibia extensor, GluRIIB is found in proximal fibers, which the fast extensor motor neuron (FETi) innervates, and not in the distal fibers, which the slow extensor motor neuron (SETi) innervates. ^c06
    - kind:: anatomy
    - where:: Results, "Different leg muscles express distinct iGluRs"; Figure 3C, D
    - quote:: "GluRIIB is expressed in proximal fibers of the tibia extensor but was not detected in the more distal fibers"
    - about:: [[glutamate receptors]]
    - note:: The innervation by FETi and SETi is taken from Azevedo et al. 2024, not shown here.
- The kainate-type receptor Clumsy is the one iGluR found broadly through adult muscle (leg, proboscis, neck, haltere, direct and indirect flight muscle); it was not detected in larval muscle and only weakly in abdominal muscle. ^c07
    - kind:: anatomy
    - where:: Results, "Larval and adult muscles express distinct GluRs"; Figure 2C, Figure 2 supplement 10
    - quote:: "the one iGluR that was broadly expressed throughout the adult (e.g., leg, proboscis, neck, haltere, and indirect/direct flight muscles) was the kainate-type iGluR *Clumsy*"
    - quote:: "We did not detect *Clumsy* expression in larval muscles, and it was expressed only weakly in abdominal muscles."
    - about:: [[glutamate receptors]]
- Neto, the auxiliary subunit that iGluR function needs, is expressed at all adult neuromuscular junctions examined, including those of indirect flight muscle and all femur muscles. ^c08
    - kind:: anatomy
    - where:: Results, "Different leg muscles express distinct iGluRs"; Discussion; Figures 2D and 3B
    - quote:: "all larval and adult muscles expressed *Neto-β*"
    - quote:: "We also confirmed that all femur NMJs express the obligate auxiliary subunit Neto"
    - about:: [[glutamate receptors]]
- From Neto at every adult neuromuscular junction, glutamate is concluded to be the main transmitter at all adult NMJs, with some adult muscles perhaps using a receptor composition not yet characterised. ^c09
    - kind:: interpretation
    - where:: Discussion, "Adult leg and flight muscles lack expression of canonical larval glutamate receptors"
    - quote:: "This result suggests that glutamate is indeed the primary neurotransmitter at all adult NMJs"
    - quote:: "some adult muscles may use an alternative glutamate receptor composition that has yet to be characterized"
    - about:: [[glutamate]], [[glutamate receptors]], [[sign of transmission]]
- The single-nucleus RNA-seq of adult muscle clusters shows low transcription of the GluRII genes in leg and indirect flight muscle and only slightly higher in abdominal muscle, and high transcription of GluClα and Clumsy in all three. ^c10
    - kind:: measurement
    - where:: Results, "RNA-seq data are consistent with adult muscle expression patterns"; Figure 3 supplements 1 to 3
    - quote:: "transcription of all GluRII genes was relatively low in clusters annotated as adult leg"
    - quote:: "GluClα and Clumsy were both highly expressed in all three muscle clusters"
    - about:: [[glutamate receptors]]
    - note:: Fly Cell Atlas data (Li et al. 2022). Ukar and Grik were also elevated in several muscle clusters by RNA-seq though their GAL4 lines showed nothing (the Ukar line may not work).
- Motor neurons express GluClα, and a set of kainate, AMPA, NMDA and metabotropic receptors that does not overlap with what muscle expresses. ^c11
    - kind:: anatomy
    - where:: Results, "Motor neurons express a distinct set of GluR genes compared to muscle"; Figure 3 supplement 4
    - quote:: "motor neurons expressed GluClα"
    - quote:: "a subset of kainate, AMPA, NMDA, and mGluRs that was nonoverlapping with the expression patterns we observed in muscle"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - note:: By GAL4 reporters, in the central nervous system and motor axons of larvae and adults. Which motor neurons, and where on the cell, is not stated.
- The glutamate-gated chloride channel GluClα is found broadly in adult leg and flight muscles, but not in larval body wall muscle or adult abdominal muscle. ^c12
    - kind:: anatomy
    - where:: Results, "Extrasynaptic glutamate-gated chloride channels in adult muscle"; Figure 2C
    - quote:: "the broad expression of the glutamate-gated chloride channel, GluClα, in adult leg and flight muscles, but not in larval body wall or adult abdomen"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- GluClα is the glutamate receptor gene with the highest expression in leg muscle in the single-nucleus RNA-seq data. ^c13
    - kind:: measurement
    - where:: Results, "Extrasynaptic glutamate-gated chloride channels in adult muscle"; Figure 4A
    - quote:: "GluClα was also the GluR gene with the highest level of expression in leg muscles based on the single-nucleus RNA-seq data"
    - about:: [[glutamate receptors]]
- GluClα protein in adult leg and indirect flight muscle lies around the edges of the muscle fibres and not at the synaptic active zones. ^c14
    - kind:: anatomy
    - where:: Results, "Extrasynaptic glutamate-gated chloride channels in adult muscle"; Figure 4C, D, Figure 4 supplement 1
    - quote:: "puncta in leg and flight muscle did not cluster at synaptic active zones"
    - quote:: "the protein is distributed around the edges of the muscle fibers"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Antibody to endogenously V5-tagged GluClα; negative controls in wild-type flies showed no signal. Labelling in larval muscle is thought to come from motor neurons.
- The function of the extrasynaptic GluClα in muscle is unknown; the finding is consistent with older recordings in other invertebrates (locust, beetle, lobster) of hyperpolarising responses to glutamate put on the muscle outside the synapse. ^c15
    - kind:: interpretation
    - where:: Results, "Extrasynaptic glutamate-gated chloride channels in adult muscle"
    - quote:: "Although the function of extrasynaptic GluClα in muscle remains unclear, this result is consistent with classical electrophysiological studies in other invertebrates"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- GluClα is unlikely to carry fast, target-specific inhibition at the neuromuscular junction, because it is extrasynaptic and not apposed to active zones. ^c16
    - kind:: interpretation
    - where:: Discussion, "Extrasynaptic glutamate-gated chloride channels in adult muscle"
    - quote:: "Because GluClα is extrasynaptic rather than apposed to active zones, it is unlikely to support fast, target-specific inhibitory transmission."
    - about:: [[glutamate receptors]], [[sign of transmission]]
- Ambient glutamate in the hemolymph is hypothesised to activate extrasynaptic GluClα and so to hyperpolarise muscle tonically, raising the threshold for contraction. ^c17
    - kind:: interpretation
    - where:: Discussion, "Extrasynaptic glutamate-gated chloride channels in adult muscle"
    - quote:: "We hypothesize that ambient glutamate in the hemolymph, released either from synaptic spillover or from non-neuronal sources, could activate these channels to modulate muscle excitability and tone."
    - quote:: "By providing tonic hyperpolarization, extrasynaptic GluClα could increase the threshold for muscle activation"
    - about:: [[tonic inhibition]], [[glutamate receptors]]
    - note:: A hypothesis with no recording behind it. The glutamate concentrations it uses are from other studies (see Leads).
- GluClα is also proposed as a negative-feedback controller: glutamate built up in intense motor activity would activate it and lower muscle excitability. ^c18
    - kind:: interpretation
    - where:: Discussion, "Extrasynaptic glutamate-gated chloride channels in adult muscle"
    - quote:: "excess glutamate built up during periods of intense motor activity could activate GluClα to reduce muscle excitability"
    - about:: [[glutamate receptors]], [[network stability]]
    - note:: A hypothesis; no test shown.
- No recording from an adult neuromuscular junction was made; the functional result of the receptor patterns, and the transmission properties of these junctions, are not tested. ^c19
    - kind:: observation
    - where:: Discussion, "Limitations"
    - quote:: "electrophysiological recordings from adult NMJs and GluR mutant characterization will be essential to more directly assess synaptic transmission properties"
    - about:: [[glutamate receptors]], [[synaptic strength per contact]]
    - note:: Whether adult muscles without GluRII subunits keep presynaptic homeostatic potentiation, or have fixed synaptic properties, is asked and not answered.

## Leads

- Larval iGluR subtypes: "two subtypes mediate excitatory synaptic transmission"; GluRIIA-containing receptors give large, stable currents and GluRIIB complexes desensitise rapidly (DiAntonio 2006; Thomas and Sigrist 2012). Larval presynaptic homeostasis: lower postsynaptic GluRs raise release (He and Dickman 2025). Read there for the sign and the short-term behaviour of the larval junction.
- GluClα works as an inhibitory glutamate receptor in the central nervous system (Liu and Wilson 2013), and presynaptically in larval motor neurons for presynaptic homeostatic depression (Li et al. 2021). For where glutamate inhibits in the brain, which is Q031.
- Locust leg muscle has fast depolarising glutamate currents of 1 to 2 ms at synaptic sites (D-receptors) and slower hyperpolarising chloride currents of 20 to 50 ms spread over the muscle surface (H-receptors): Cull-Candy 1976; Dudel et al. 1989; Lea and Usherwood 1973; also beetle coxa (Saito and Kawai 1985) and lobster gastric muscle (Lingle and Marder 1981).
- Drosophila, as other holometabolous insects, has no GABAergic motor neurons that inhibit leg muscle directly (Witten and Truman 1998).
- Larval hemolymph glutamate is 1 to 3 mM (Augustin et al. 2007); GluClα saturates in oocytes at about 100 µM glutamate (Kane et al. 2000).
- Indirect flight muscle motor neurons spike at about 6 Hz while the muscle contracts at more than 200 Hz (Dickinson and Tu 1997). Walking at 5 to 20 Hz (Pratt et al. 2024).
- Reconstituted receptors of GluRIIA and GluRIIE alone were functional without GluRIIC or GluRIID (Han et al. 2015); Neto required for gating and clustering (Han et al. 2024; Kim et al. 2012).
- Physiological recordings from adult flight and proboscis muscles exist (Mahoney et al. 2014; Trimarchi and Murphey 1997); an earlier survey of adult thoracic NMJs (Rivlin et al. 2004).
- Supplementary files not read for claims: the figure panels (Figure 2C table of GAL4 and antibody results for every GluR gene in larval and adult muscle; Figure 3 supplement 4, the motor neuron table) are images only.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.111371
- By Europe PMC's record: Glutamate receptor composition at &lt;i&gt;Drosophila&lt;/i&gt; neuromuscular junctions depends on developmental stage and muscle identity. *eLife*, 2026. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC13722416.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13722416.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 15
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `elife-111371-v1.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/111371/elife-111371-v1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 39 files, 3.6 MB. 19 are images (the article's figures among them).
- The other files: `elife-111371-fig1.webp`, `elife-111371-fig2-figsupp1.webp`, `elife-111371-fig2-figsupp10.webp`, `elife-111371-fig2-figsupp2.webp`, `elife-111371-fig2-figsupp3.webp`, `elife-111371-fig2-figsupp4.webp`, `elife-111371-fig2-figsupp5.webp`, `elife-111371-fig2-figsupp6.webp`, `elife-111371-fig2-figsupp7.webp`, `elife-111371-fig2-figsupp8.webp`, `elife-111371-fig2-figsupp9.webp`, `elife-111371-fig2.webp`, `elife-111371-fig3-figsupp1.webp`, `elife-111371-fig3-figsupp2.webp`, `elife-111371-fig3-figsupp3.webp`, `elife-111371-fig3-figsupp4.webp`, `elife-111371-fig3.webp`, `elife-111371-fig4-figsupp1.webp`, `elife-111371-fig4.webp`, `elife-111371-mdarchecklist1.docx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityFly stocks generated in this study have been deposited at the Bloomington Drosophila Stock Center (BDSC). Confocal microscopy imaging data, including raw Z-stacks, have been deposited in the EMBL-EBI BioImage Archive (http://www.ebi.ac.uk/bioimage-archive) under accession number S-BIAD4232. Single-nucleus RNA-seq data analyzed in this study are from the publicly available Fly Cell Atlas dataset (Li et al., 2022), accessible through SCope (https://scope.aertslab.org). Antibodies generated for this study are available upon request from the corresponding author.The following dataset was generated: SustarA 2026Glutamate receptor composition at Drosophila neuromuscular junctions depends on developmental stage and muscle identityBioImage Archive10.6019/S-BIAD4232PMC1372241642961978"
- http://www.ebi.ac.uk/bioimage-archive: named in the statement; not fetched.
- https://scope.aertslab.org: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-111371-mdarchecklist1.docx` → `elife-111371-mdarchecklist1.md` beside it: 20,499 characters.
