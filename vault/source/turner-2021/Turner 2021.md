---
kind: source
key: turner-2021
title: "The connectome predicts resting state functional connectivity across the Drosophila brain"
authors: Turner MH, Mann K, Clandinin TR
year: 2021
journal: Current Biology 31
doi: 10.1016/j.cub.2021.03.004
stage: partial
text: paper/PMC8519013.md
conditions: Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.
read: 2026-11-20, for the model's footing; the whole text (Results, Discussion, STAR Methods, figure legends); from the publisher's XML.
---
Whole-brain calcium imaging of the resting central brain gives the correlation of activity between every pair of brain regions. Those correlations are compared with the connections between the same regions counted in the hemibrain connectome, by the number of cells, the number of presynaptic T-bars, and a weighted synapse count. The work is on the scale of regions, not of neurons.

## Conditions

- Animal: *Drosophila melanogaster*, imaging flies expressing GCaMP6s and myr::tdTomato pan-neuronally (nSyb-Gal4). Sex and age: 5-day-old females, selected from mixed male/female vials. Raised on molasses medium at 25 °C, 12/12 hr light/dark.
- Preparation: flies immobilized, central brain exposed from the anterior of the head. Behavioural state during imaging: not stated beyond "in the absence of explicit sensory stimuli". Temperature during imaging: not stated.
- Apparatus: resonant scanning two-photon microscope, functional scans at 3 μm isotropic and 1.2 Hz; each brain about 500,000 voxels. Region average fluorescence, high-pass filtered at 0.01 Hz, over about 25 minutes. n=20 flies.
- Functional connectivity: the Pearson correlation of two regions' traces, Fisher z-transformed.
- Structural data: the hemibrain connectome (v1.2), most of the right half of the central brain of a single fly, about 25,000 traced cells and about 10 million presynaptic active zones. 37 regions of the Ito atlas used (295 segments of the Branson atlas for the fine scale).
- A limit of the whole method: the measure is of calcium in regions at 1.2 Hz, so it says nothing of single neurons, of spikes or of sign.

## Claims

- The hemibrain connectome holds no information on neuromodulators, the sign of each synapse or electrical synapses. ^c01
    - kind:: observation
    - where:: Results, first section
    - quote:: "the structural connectivity data in this connectome does not contain information about neuromodulators, the sign of each synapse or electrical synapses"
    - about:: [[sign of transmission]], [[electrical synapses]], [[synapse count]]
- The activity of the central brain was recorded with pan-neuronal calcium imaging in the absence of explicit sensory stimuli, in 20 brains, over about 25 minutes. ^c02
    - kind:: measurement
    - where:: Results, first section; "The connectome predicts resting state functional connectivity"
    - quote:: "pan-neuronal, *in vivo* calcium imaging of the central brain<sup>[11]</sup> in the absence of explicit sensory stimuli"
    - quote:: "over a period of approximately 25 minutes"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The fly is immobilized. The paper reports no rate or voltage, only region-average fluorescence at 1.2 Hz and the correlations between regions.
- The correlation of resting activity between two regions rises with the number of cells that connect them: Pearson r=0.74 between the functional correlation and the log-transformed cell count connectivity, over the 37 regions. ^c03
    - kind:: measurement
    - where:: Results, "The connectome predicts resting state functional connectivity"; Figure 2F
    - quote:: "This analysis reveals a positive correlation between structural and functional connectivity in the central brain (Pearson r=0.74)"
    - about:: [[ongoing brain activity]], [[synapse count]]
    - note:: Correlation of region-average calcium signals, not of neurons. The structural matrix was symmetrized for the comparison.
- Over half of the variance in the correlation of resting activity between regions is accounted for by the variance in the number of cells connecting them. ^c04
    - kind:: measurement
    - where:: Discussion; Figure S4
    - quote:: "with over half of the variance in functional correlations being accounted for by the variance in the number of cells that connect two regions"
    - about:: [[ongoing brain activity]]
- A connectivity matrix from one fly is also robustly correlated with the connectome, and the average over animals correlates better than the average of single flies, because averaging removes noise in single-fly measurements. ^c05
    - kind:: observation
    - where:: Results; STAR Methods, "Statistical analyses and graph methods"; Figure 2H
    - quote:: "a connectivity matrix from an individual animal is also robustly correlated to the structural connectivity in the connectome (Figure 2H)"
    - quote:: "averaging across animals provides a better estimate of the “true” functional connectivity by averaging out noise in single fly measurements"
    - about:: [[ongoing brain activity]]
- Connectivity metrics that include the number of synapses (T-bar count, weighted synapse count) predict the correlation of resting activity between regions no better than the cell count alone. ^c06
    - kind:: measurement
    - where:: Results, "The connectome predicts resting state functional connectivity"; Figure 2H
    - quote:: "Surprisingly, the metrics that include information about synapse number are no more predictive of functional connectivity than cell count alone (Figure 2H)."
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: At the scale of whole regions and of calcium correlations. It does not test whether one connection's strength goes with its contact count.
- Across regions, synapse count connectivity is highly correlated with cell count connectivity (r=0.86), and the T-bar connectivity matrix is very similar to the cell count matrix (r=0.86). ^c07
    - kind:: measurement
    - where:: Results; Discussion
    - quote:: "the T-Bar connectivity matrix is very similar, r=0.86"
    - quote:: "the overall synapse count connectivity is highly correlated with the cell count connectivity (r=0.86, data not shown)"
    - about:: [[synapse count]]
    - note:: The synapse count figure is stated as data not shown.
- Cell-count connectivity normalized by region size predicts functional connectivity, but less well than the raw cell counts; region size alone is predictive of functional connectivity. ^c08
    - kind:: observation
    - where:: Results, "The connectome predicts resting state functional connectivity"; Figure 2G
    - quote:: "This normalized structural connectivity measure was also able to predict functional connectivity (Figure 2G), although to a lesser degree than the raw cell counts."
    - quote:: "the region size alone can be predictive of functional connectivity"
    - about:: [[ongoing brain activity]]
- The sizes of regions and the distances between them are significantly correlated with functional connectivity but are less predictive than the connectome-derived metrics. ^c09
    - kind:: observation
    - where:: Results; Figure 2H
    - quote:: "Other anatomical features, like the sizes of each region and the physical distance between regions, are significantly correlated with functional connectivity, but are less predictive than the connectome-derived metrics (Figure 2H)."
    - about:: [[ongoing brain activity]]
- Connectome reconstruction completeness was unrelated to functional connectivity, and incompleteness did not lower cell count connectivity. ^c10
    - kind:: observation
    - where:: Results; Figure S2B
    - quote:: "connectome reconstruction completeness was unrelated to functional connectivity, and that reconstruction incompleteness did not result in lower cell count connectivity metrics (Figure S2B)"
    - about:: [[synapse count]]
- Structure and function also correspond at the finer scale of 295 comparably sized segments of the hemibrain, and within a region the correlation is typically higher for segments closer together. ^c11
    - kind:: observation
    - where:: Results; Figure S3
    - quote:: "We found a significant correlation between structural and functional connectivity at this finer spatial scale as well (Figure S3)."
    - quote:: "Within a region, correlations were typically higher for segments closer together in space."
    - about:: [[ongoing brain activity]]
- The outgoing connection strengths from every region follow a log-normal distribution, by cell count and by T-bar count, so that they span several orders of magnitude. ^c12
    - kind:: measurement
    - where:: Results, "Characterizing structural connectivity"; Figure 1C-E
    - quote:: "The outgoing connectivity strengths span several orders of magnitude for both the cell count and T-Bar metrics."
    - quote:: "the outgoing connections closely follow a log-normal distribution of connectivity strengths"
    - about:: [[synapse count]]
    - note:: Region-to-region connections (counts of cells or T-bars between regions), not neuron-to-neuron connections.
- The mesoscale structural network has a clustering coefficient 23% higher than random graphs of matched connection probability and a path length 3% longer, as in a small-world network. ^c13
    - kind:: measurement
    - where:: Results, "Graph features of structural and functional connectivity networks"; Figure 3E-F
    - quote:: "the *Drosophila* structural network has a higher clustering coefficient than equivalent random graphs (23% higher on average), but a similar path length (3% longer on average"
    - about:: [[whole-brain model]]
    - note:: The edge weight distribution follows a power law only for intermediate-strength edges (Figure 3G). The graph was thresholded at 35% of the maximum edge weight.
- Node degree and clustering coefficient of the structural graph are correlated with those of the functional graph (r=0.75 and r=0.76), with discrepancies: AVLP(R) is lower, and MBML(R) and LH(R) higher, in the functional than in the structural graph. ^c14
    - kind:: measurement
    - where:: Results, "Graph features of structural and functional connectivity networks"; Figure 3C-D
    - quote:: "the node degree (Figure 3C, Pearson r=0.75) and the node clustering coefficient, which measures how connected a node’s neighbors are (Figure 3D, Pearson r=0.76)"
    - quote:: "regions like the MBML(R) and LH(R) have relatively high degrees and clustering coefficients compared to their respective structural graphs"
    - about:: [[ongoing brain activity]]
- Mushroom body regions and regions of the lateral horn and antennal lobe have higher functional than structural connectivity than the rest of the brain; the superior, ventromedial and ventrolateral neuropils have lower. ^c15
    - kind:: observation
    - where:: Results, "Indirect pathways differentially shape structure-function relationships across the brain"; Figure 4B
    - quote:: "brain regions belonging to the mushroom body and the lateral horn"
    - quote:: "had relatively low functional connectivity to other regions given their structural connectivity"
    - about:: [[ongoing brain activity]], [[network stability]]
    - note:: A difference between z-scored functional and z-scored log cell-count connectivity.
- Regions with higher functional connectivity than the direct connections predict tend to be joined by strong indirect pathways (Spearman rho=0.55 between the indirect path factor and the function-structure difference; 0.41 with the finer segmentation, data not shown). ^c16
    - kind:: measurement
    - where:: Results, "Indirect pathways differentially shape structure-function relationships across the brain"; Figure 4E
    - quote:: "the strength of indirect pathways was positively correlated with the function-structure difference (Spearman’s rank correlation ρ=0.55)"
    - about:: [[ongoing brain activity]]
    - note:: The indirect path factor is the ratio of the direct path distance to the shortest path distance, a distance being the inverse of the connection weight.
- A regression on shortest path distance and direct connectivity explains the functional correlation better than direct connectivity alone: r2=0.60 against 0.53 with cell count, 0.59 against 0.52 with T-bars. ^c17
    - kind:: measurement
    - where:: Results; Figure S4
    - quote:: "cell count metric: r<sup>2</sup>=0.60 vs. r<sup>2</sup>=0.53 for the direct connectivity only model; T-Bars metric: r<sup>2</sup>=0.59 vs. r<sup>2</sup>=0.52 for the direct connectivity only model"
    - about:: [[ongoing brain activity]]
- The authors conclude that synapse-level connectivity does not much constrain functional connectivity at the mesoscale, though synapse count matters for smaller, functionally defined circuits. ^c18
    - kind:: interpretation
    - where:: Discussion
    - quote:: "This suggests that synapse-level connectivity does not much constrain functional connectivity at the mesoscale level, despite synapse count being very important for smaller, functionally defined circuits"
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: The stated reason is that a region mixes many neurons from different circuits whose synapse numbers differ widely.
- The authors suggest that the structure of regions that were weakly correlated given their connections (superior, ventromedial and ventrolateral neuropils) may support activity patterns that the resting fly does not show, and that other behavioural states or stimulation could show different functional connectivity. ^c19
    - kind:: interpretation
    - where:: Discussion
    - quote:: "The structural connectivity among these regions may support activity patterns not explored in the fly’s resting state, and other behavioral states or stimulation conditions may reveal different functional connectivity for regions like these."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]

## Leads

- The calcium imaging method, the preparation and the first account of the intrinsic functional network: Mann K, Gallen CL, Clandinin TR (2017). Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila. Current Biology 27, 2389-2396.
- The hemibrain connectome, its reconstruction, and the weighted synapse count: Scheffer LK et al. (2020). A connectome and analysis of the adult Drosophila central brain. eLife 9, e57443.
- A graph analysis of cell-to-cell connectivity in the hemibrain: Scheffer LK (2020). Graph Properties of the Adult Drosophila Central Brain (bioRxiv).
- Where synapse number matters for small circuits: Takemura S et al. (2017). The comprehensive connectome of a neural substrate for 'ON' motion detection in Drosophila. eLife 6, e24394.
- The supplementary file (Figures S1 to S4) was not given; Figures S2 to S4 carry numbers named above.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cub.2021.03.004
- Directory: paper/
- **Not fetched yet: it needs the user.** The journal's site refuses a plain fetch, and PMC holds the authors' manuscript (PMC8519013), which is not served as XML. Wanted from the article page: the PDF and every supplemental file.

### Data

- Link: https://doi.org/10.6084/m9.figshare.13349282 ("Drosophila central brain connectivity", version 3, 2021-02-23, MIT)
- Directory: data/figshare-13349282/ (five files, 252 MB; each md5 compared with the record's; fetched over figshare's file server without a browser)
    - `data_TurnerMannClandinin.tar.gz`, unpacked beside it (4.4 GB): for each fly, the fluorescence of each brain region at 1.2 Hz in two atlases (`ito_responses/`, `branson_responses/`), the atlas masks registered to each fly, the structural connectivity computed from the hemibrain (`connectome_connectivity/`, `hemi_2_atlas/`), the template brains and the results of a subsampling analysis.
    - `StructuralMatrix_branson.csv`, `CorrelationMatrix_branson.csv`: structural and functional connectivity in the fine atlas.
    - `body_ids.csv`: the hemibrain bodies used for the structural connectivity.
    - `registration.xform.zip`: not unpacked.
- This is the recording [[Li 2026]] fits its whole-brain model to. The pandas data frames in it are files that run code when loaded the usual way.

### Repo

- Link: https://github.com/mhturner/SC-FC
- Commit: fac372f9e12b5879c72b8aababe8af08f3e6fa3e (2021-02-22)
- Directory: repo/SC-FC/ (836 kB)
- Licence: MIT. The analysis and figure code for the data above. Not run.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2021.03.004
- By Europe PMC's record: The connectome predicts resting-state functional connectivity across the Drosophila brain. *Current biology : CB*, 2021. Open access: no.
- Directory: paper/
    - `PMC8519013.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC8519013.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 3
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 6 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "Resource AvailabilityLead ContactRequests for resources and information not made available here should be directed to and will be fulfilled by the Lead Contact, Max Turner (mhturner@stanford.edu).Materials AvailabilityThis study did not generate new unique reagents.Data and Code AvailabilityAll analysis code can be accessed at https://github.com/mhturner/SC-FC. Data from the hemibrain connectome (v1.2)4 was accessed using the Python neuPrint bindings as well as the R natverse package neuprintr (see key resources table). Functional data and derived structural connectivity measures can be accessed via figshare (https://doi.org/10.6084/m9.figshare.13349282)."
- https://doi.org/10.6084/m9.figshare.13349282: figshare record 13349282: fetched into `data/figshare-13349282/`: 5 files, 240 MB, each with the record's md5
- https://github.com/mhturner/SC-FC: cloned into `repo/SC-FC/` at fac372f9e12b5879c72b8aababe8af08f3e6fa3e (2021-02-22), 1 MB, licence file `LICENSE`. Not run.

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2021.03.004): the text is in
