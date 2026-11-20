---
kind: source
key: tastekin-2025
title: "Connectomics Reveals a Feed-Forward Swallowing Circuit Driving Protein Appetite"
authors: Tastekin I, de Haan Vicente I, Beresford RJ, Otto N, Dempsey G, Waddell S, Ribeiro C
year: 2025
journal: bioRxiv preprint
doi: 10.1101/2025.08.25.671815
stage: partial
text: paper/PMC12407811.md
conditions: Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.
read: 2026-11-20, for the model's footing; the whole text of the transcription (the publisher's XML), including the Extended Data legends. No figure looked at, and the supplementary PDF (media-1.pdf) was not read.
---
The pathway from taste-peg gustatory neurons to the swallowing motor neurons was mapped in the FlyWire female brain, and a neuron named Sustain was silenced (Kir2.1) or activated (TrpA1) while feeding was measured. The article records no electrophysiology, so it bears on the model's footing only through the counts, the transmitter predictions, the sign of glutamate, and what a connectome-derived prediction did against silencing experiments.

## Conditions

- Animal: *Drosophila melanogaster*, females. Flies for holidic-diet experiments were 1 to 4 days old when collected, with 5 Canton-S males per 15 females for mating; yeast-deprived flies were 2 to 6 days old, mated, deprived 5 days on sucrose. Strains of the drivers: Split-Gal4 lines (Supplementary Table 3, not given).
- Reared at 22 °C, 70% relative humidity, 12 h light, 12 h dark. flyPAD at 25 °C, 70% humidity, for one hour; Kir2.1 flies moved to 30 °C 24 h before; TrpA1 activation at 30 °C.
- Pharyngeal pumping: flies glued dorsally on a coverslip, filmed from below at 60 Hz, feeding on 10% yeast solution from a capillary, 25 °C.
- Numbers of animals are in the figures and are not stated in the text.
- Connectome: FlyWire FAFB, version 783; synapses from Buhmann et al, transmitters from Eckstein et al, cell types from Schlegel et al (as the article says). Cleft threshold 50; partners with fewer than two synapses excluded.
- Silencing and activation of single neuron types are conditions of experiments, not the resting fly.

## Claims

- Every downstream cell type of the taste-peg gustatory neurons that was examined was predicted to release acetylcholine, glutamate or GABA, except one that was predicted to release serotonin. ^c01
    - kind:: anatomy
    - where:: Results, "Downstream connectivity of tpGRNs…"; Extended Data Figure 6
    - quote:: "Except one SEZON, which is predicted to express serotonin, each downstream cell type was predicted to express one of the fast-acting neurotransmitter types: acetylcholine, glutamate or GABA"
    - about:: [[sign of transmission]], [[acetylcholine]], [[glutamate]], [[GABA]], [[serotonin]]
    - note:: A prediction from the images (Eckstein et al, as the Methods say), not a measurement of the transmitter. SEZON is a subesophageal output neuron.
- Dorsal taste-peg gustatory neurons are putatively cholinergic. ^c02
    - kind:: interpretation
    - where:: Results, "The tpGRN swallow hub…"
    - quote:: "they receive excitatory inputs from putatively cholinergic dtpGRNs"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: No evidence for the transmitter is given at this place; the text elsewhere relies on the predictions of the claim above.
- The neuron type CB0041 is a putative glutamatergic neuron, one cell per hemisphere. ^c03
    - kind:: anatomy
    - where:: Results, "The tpGRN swallow hub…"; Extended Data Figure 6
    - quote:: "CB0041 (Figure 4h) is a putative glutamatergic neuron (Extended Data Figure 6)"
    - quote:: "CB0041 is a ‘singleton’ cell type consisting of one cell per hemisphere"
    - about:: [[glutamate]], [[sign of transmission]]
- The two CB0041 cells are strongly connected to each other: 59 synapses from left to right and 43 from right to left. ^c04
    - kind:: anatomy
    - where:: Results, "The tpGRN swallow hub…"
    - quote:: "left-to-right: 59 synapses, right-to-left: 43 synapses"
    - about:: [[synapse count]]
    - note:: FlyWire v783 counts, cleft threshold 50.
- Silencing the putatively glutamatergic neuron CB0041 slightly lengthened yeast feeding bursts in yeast-deprived flies (p = 0.06, not significant) and significantly lengthened them in fully fed flies, with no change in sucrose burst length. ^c05
    - kind:: observation
    - where:: Results, "The tpGRN swallow hub…"; Extended Data Figure 12b, c
    - quote:: "Silencing CB0041 led to a slight and almost significant increase in the length of yeast feeding bursts in yeast deprived flies (p= 0.06, Figure 4j)"
    - quote:: "silencing CB0041 in fully fed flies, increased the length of yeast feeding bursts significantly without affecting the length of sucrose feeding bursts"
    - about:: [[glutamate]], [[sign of transmission]]
    - conditions:: Kir2.1 expressed by a Split-Gal4 line; an experimenter's manipulation.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- The authors say a glutamatergic neuron may act as an inhibitory or an excitatory one depending on the glutamate receptors of its targets, so silencing it could have complex consequences; they offer this to explain why silencing CB0041 lengthens bursts although its dorsal taste-peg inputs are excitatory and silencing those inputs shortens them. ^c06
    - kind:: interpretation
    - where:: Results, "The tpGRN swallow hub…"
    - quote:: "As glutamate can also be inhibitory in *Drosophila*"
    - quote:: "silencing CB0041 could have complex consequences depending on the nature of the glutamate receptors (i.e., excitatory or inhibitory) expressed in CB0041 neurons and their downstream partners"
    - about:: [[glutamate receptors]], [[glutamate]], [[sign of transmission]]
    - note:: No receptor was examined. The sign of CB0041's output is not shown; it is an explanation put forward for one behavioural result.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Silencing the taste-peg gustatory neurons shortened yeast feeding bursts in mated flies deprived of yeast for five days, and did not shorten them in fully fed flies. ^c07
    - kind:: observation
    - where:: Results, "Modulation of feeding microstructure parameters…"; Figure 1f, g
    - quote:: "silencing only taste peg GRNs (tpGRNs) using R57F03-Gal4 driver line led to a decrease in the length of yeast feeding bursts in mated flies deprived of yeast for five days"
    - quote:: "tpGRNs were dispensable for modulating the length of the yeast feeding bursts in fully fed flies"
    - about:: [[spontaneous behaviour]]
    - note:: How a neuron's contribution depends on the internal state of the fly; an experimenter's manipulation, not the resting fly.
- Flies sip at about 5 Hz in rhythmic bursts, and the peak frequency of pharyngeal pumping on liquid food was also about 5 Hz at 25 °C. ^c08
    - kind:: observation
    - where:: Introduction; Results, "Sustain controls pharyngeal pumping"; Figure 1b, Figure 7g
    - quote:: "which occurs in rapid (~5 Hz), highly rhythmic bursts"
    - quote:: "the peak ingestion frequency is around 5 Hz at 25 ° C"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: A rate of the behaviour, not of any neuron. Of the fly while feeding.
- Deprivation of amino acids changes how a fly feeds: bursts on yeast become longer and more frequent while individual sips stay unchanged. ^c09
    - kind:: observation
    - where:: Introduction; Extended Data Figure 1
    - quote:: "the bursts become longer and more frequent, yet individual sips remain unchanged"
    - about:: [[spontaneous behaviour]]
    - note:: The text gives the time course: the interval between bursts falls after 24 hours of yeast deprivation, burst length is stable until deprivation passes 48 hours, and then both plateau.
- Silencing the neuron Sustain (CB0302) shortened yeast feeding bursts in yeast-deprived flies and left basal burst length unchanged in fully fed flies. ^c10
    - kind:: observation
    - where:: Results, "A 3rd order dtpGRN-specific cell type (Sustain)…"; Figure 5d, e
    - quote:: "CB0302-silenced, yeast-deprived flies could not sustain yeast feeding bursts to the level of the corresponding genetic control"
    - quote:: "the basal length of yeast feeding bursts remained unaffected upon silencing CB0302 in fully fed flies"
    - about:: [[spontaneous behaviour]]
    - note:: An experimenter's manipulation. Shows a neuron whose effect depends on internal state.
- Silencing single neuron types of the proboscis-extension pathway, or the motor neuron MN9, mostly left yeast feeding unchanged, which is read as the feeding circuit being robust to the loss of single parts. ^c11
    - kind:: interpretation
    - where:: Results, "The tpGRN PER hub is dispensable…"
    - quote:: "the feeding microstructure in freely behaving animals is highly adaptable and that its underlying circuit is surprisingly robust to perturbations"
    - quote:: "suggesting high level of redundancy within the PER pathway in freely behaving flies"
    - about:: [[network stability]]
    - note:: Robustness of behaviour to silencing single cell types by Kir2.1; not a measure of the stability of activity in a network.
- Sustain-silenced flies reached the same total number of sips in an hour in the fully fed state, and slightly more in the yeast-deprived state, as controls. ^c12
    - kind:: observation
    - where:: Results, "A 3rd order dtpGRN-specific cell type (Sustain)…"; Figure 5d, e
    - quote:: "Sustain-silenced flies were able to reach the same amount of total number of sips as the genetic controls within the duration of the experiment (1 hour) in the fully fed condition, and they even had slightly higher total number of sips in the yeast-deprived condition"
    - about:: [[spontaneous behaviour]]
- A neuron's synaptic weight is the number of synapses between a pair in FlyWire v783 as counted with a cleft threshold of 50; partners with fewer than two synapses were left out of the analysis. ^c13
    - kind:: definition
    - where:: Materials and Methods, "Connectome analysis"
    - quote:: "For synaptic connectivity predictions we used a cleft threshold = 50."
    - quote:: "Synaptic partners that have less than two synapses were excluded from the analysis."
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: "Synaptic weight" is used in the text as a number of synapses ("absolute synaptic weights"); the percentage form is a share of the sender's outputs or of the receiver's inputs.
- One cell type receives 8% (219 of 2678) of its total inputs from CB0041, and another 2.8% (184 of 6490). ^c14
    - kind:: anatomy
    - where:: Results, "A 3rd order dtpGRN-specific cell type (Sustain)…"; Extended Data Figure 14c
    - quote:: "CB0302 receives 8% (219 of 2678) of its total inputs from CB0041"
    - quote:: "CB0874 receiving only 2.8% (184 of 6490) of its total inputs from CB0041"
    - about:: [[synapse count]]
    - note:: Our arithmetic: CB0302 total inputs 2678 and CB0874 6490 are counts of synapses in FlyWire v783; the first is about 8.2% and the second 2.8%.
- The tpGRN types were found to number 37 per hemisphere in the FlyWire brain, against 42 ± 4 per labial palp by light and transmission electron microscopy. ^c15
    - kind:: anatomy
    - where:: Results, "Taste peg gustatory receptor neurons in a female connectome."
    - quote:: "revealing 37 tpGRNs on each hemisphere"
    - about:: [[synapse count]]
    - note:: A count of neurons, not synapses; kept for the difference between the EM count and the count by older methods. One tpGRN on the left and two on the right could not be completed.
- The number of claw taste-peg gustatory neurons is higher in females than in males, by an accompanying study of the male CNS. ^c16
    - kind:: anatomy
    - where:: Results, "Downstream connectivity of tpGRNs…"
    - quote:: "the number of ctpGRNs is higher in females"
    - about:: [[synapse count]]
    - note:: A difference between datasets or sexes, reported from the accompanying study; the numbers are there (see Leads).
- Effective connectivity, the measure used to predict which motor neurons a neuron reaches, counts monosynaptic and polysynaptic connections normalised by the total flux through the neurons, over at most 8 layers; the set of neurons downstream of the tpGRNs stops growing after 6 to 9 hops at a synapse threshold of 5. ^c17
    - kind:: definition
    - where:: Results, "Connectivity of tpGRN postsynaptic partners…"
    - quote:: "effective connectivity computes the connectivity strength of any given pair of neurons in the connectome, including monosynaptic as well as polysynaptic connections, normalized by the total flux through these neurons"
    - quote:: "tpGRN downstream partners reach a plateau for the number of neurons they can be connected to after 6-9 hops (synapse threshold = 5, data not shown)"
    - about:: [[whole-brain model]]
    - note:: An analysis of the wiring, with no neuron model and no signs: it is not a simulation. The article says the algorithm follows Cheong et al.
- The effective-connectivity prediction was borne out in a known case: it gave the neuron Rattle (CB0499) a high connectivity with MN9 and MN2D, which are involved in rostrum movement for proboscis extension, as earlier work found. ^c18
    - kind:: observation
    - where:: Results, "Connectivity of tpGRN postsynaptic partners…"
    - quote:: "As expected, CB0499 has high effective connectivity with MN9 and MN2D (Figure 4c)"
    - quote:: "This finding suggests that the effective connectivity approach was successful in predicting known functional roles of specific gustatory circuit neurons."
    - about:: [[whole-brain model]]
    - note:: A wiring-only prediction checked against behaviour; there is no simulated activity.
- The circuit analysis predicted the swallowing hub, not the proboscis-extension hub, to control the length of yeast feeding bursts, contrary to the authors' expectation, and silencing experiments agreed. ^c19
    - kind:: interpretation
    - where:: Discussion
    - quote:: "our circuit analysis predicted, contrary to what we would have hypothesized, that the length of the yeast-feeding burst would be determined by modulating ingestion rather than by the PER control arm"
    - about:: [[whole-brain model]]
    - note:: The prediction is from the wiring, with effective connectivity; the check is behavioural.

## Leads

- Ly et al. (mouse brainstem prolactin-releasing hormone neurons, the article's reference 30) on neurons setting the length of a licking bout: not on the matter.
- Cheong et al., the effective connectivity algorithm (reference 85), and the accompanying paper on the male CNS (reference 33, Tastekin et al.) for the number of claw tpGRNs in females and males, and the full account of the algorithm.
- Eckstein et al. (reference 44), the transmitter prediction used; Buhmann et al. (reference 40), the synapse detection; Dorkenwald et al. (reference 41), FlyWire.
- Reference 87, cited for "glutamate can also be inhibitory in Drosophila": read there for the evidence on the sign of glutamate.
- McKellar et al. (reference 17) and Manzo et al. (reference 15) for the motor neurons' function; not on the matter.
- Supplementary Table 3 (the drivers) and the supplementary PDF `data/supplementary/media-1.pdf` were not read.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1101/2025.08.25.671815
- By Europe PMC's record: Connectomics Reveals a Feed-Forward Swallowing Circuit Driving Protein Appetite **, 2025. Open access: no, licence cc by-nc-nd.
- Directory: paper/
    - `PMC12407811.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC12407811.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 15 files, 5.4 MB. 14 are images (the article's figures among them).
- The other files: `media-1.pdf`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/media-1.pdf` → `media-1.md` beside it: 2,311 characters from 19 pages; pages with almost no text: 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, .
