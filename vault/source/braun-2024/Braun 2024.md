---
kind: source
key: braun-2024
title: "Descending networks transform command signals into population motor control"
authors: Braun J, Hurtak F, Wang-Chen S, Ramdya P
year: 2024
journal: Nature
doi: 10.1038/s41586-024-07523-9
stage: partial
text: paper/PMC11186778.md
conditions: Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.
read: 2026-11-20, for the model's footing; the Main text, the figure legends, the Methods on imaging, ΔF/F, optogenetics and the connectome analysis; from the publisher's XML. The supplementary reviewer correspondence and the supplementary text were not read for claims.
---
Descending neurons (DNs) that can drive a whole behaviour when activated by light (command-like DNs: DNp09, aDN2, MDN) were activated while the calcium signal of the gnathal-ganglion DN population was imaged in the neck. The activity of other DNs rose, and was set against the DN-to-DN connections of the female brain connectome. Little of it bears on the model's footing: what the paper gives is a resting baseline for the imaging, spontaneous activity of DNs, and how the connectome's transmitter predictions were turned into signs and counts into connections.

## Conditions

- Animal: female *D. melanogaster*, raised at 25 °C and 50% humidity on a 12-h light-dark cycle; Phinney Ridge or Canton S controls; 2 to 9 days after eclosion for the imaging (experiments at ZT7 to ZT13 for Figure 2, ZT4 to ZT7 for Figure 4), 4 to 8 days for the later behaviour experiments (ZT4 to ZT7).
- Preparation: thorax and anterior head glued to a holder, wings removed, the dorsal thorax opened and the indirect flight muscles left to degrade for about 1.5 h, the fly on an air-supported spherical treadmill (a cylindrical treadmill for backwards walking); about 15 min to adapt.
- Measure: calcium (GCaMP6s, *Dfd-LexA*) in DN axons crossing a coronal section of the thoracic cervical connective, about 16 frames a second, 10,000 frames (about 10 min) a session; a calcium signal, not voltage or spikes. Only DNs of the gnathal ganglion that are *Dfd* positive were imaged; the authors say they probably under-report.
- Stimulation: CsChrimson, 640 nm, focused on the neck; 5 s on, 10 s of spontaneous behaviour between; 21 μW (41.6 μW for aDN2). An experimenter's input, not part of the resting fly.
- Numbers: Figure 2, DNp09 n = 5 flies, aDN2 n = 3, MDN n = 9, control n = 3; Figure 4, n = 5 flies.
- Connectome: FlyWire FAFB, Codex version of 3 August 2023, snapshot 630 (female adult brain). Two neurons are "connected" at five synapses or more. Neurotransmitter of a connection by majority vote of the synapse-level predictions.
- Limit stated: trials were analysed only when the fly was walking just before stimulation, to avoid laser light waking quiet flies.

## Claims

- Many descending neurons of the gnathal ganglion were active during spontaneous behaviour in flies on a treadmill, without any optogenetic stimulation. ^c01
    - kind:: observation
    - where:: Methods, "In vivo two-photon calcium imaging experiments"
    - quote:: "Many GNG DNs were active during spontaneous behaviour in the absence of optogenetic stimulation."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Calcium imaging of a subset of the descending neurons (those expressing *Dfd*), in a tethered fly with the thorax opened. No number of neurons or fraction is given in this sentence.
- When the fly is resting, nearly all the imaged neurons sit at their lowest calcium level, except a few. ^c02
    - kind:: observation
    - where:: Methods, "ΔF/F computation"
    - quote:: "When the fly is resting, nearly all neurons are at their lowest levels (aside from several<sup>[29]</sup>)"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: A statement in the Methods in support of the baseline choice, not a measurement shown. The reference [29] is the same group's earlier work on descending-neuron populations (see Leads). "Lowest level" is of fluorescence, not a firing rate.
- The activity scale used is zero at the neuron's resting level and one at the 95th percentile of its activity over the whole recording. ^c03
    - kind:: definition
    - where:: Methods, "ΔF/F computation"
    - quote:: "whenever we report absolute Δ*F*/*F*, a value of 0 refers to neural activity during resting and 1 refers to the 95% quantile of neural activity"
    - about:: [[ongoing brain activity]]
    - note:: The resting baseline is the median, over resting onsets, of the minimum fluorescence in the 2 s after the onset of prolonged rest (at least 75% of 1 s classified as resting). In flies that did not behave (ventral nerve cord cut), the 5% quantile was used instead. It follows that activity is reported relative to rest, and no rate of a resting neuron is given.
- The tethered flies were quite spontaneously active. ^c04
    - kind:: observation
    - where:: Methods, "In vivo two-photon calcium imaging experiments"
    - quote:: "Because flies were quite spontaneously active, analysing trials for which flies were previously walking instead of resting increased the data available for trial averaging."
    - about:: [[spontaneous behaviour]]
    - note:: No fraction of time walking or resting is given. The preparation is tethered, on a treadmill, with the thorax opened.
- Intact control flies without a light-sensitive channel become aroused by the laser light, and headless control flies do not. ^c05
    - kind:: observation
    - where:: Methods, "Identifying DNs to test predictions"
    - quote:: "Because intact control flies become aroused by laser illumination, but not headless control animals"
    - about:: [[spontaneous behaviour]]
    - note:: Also stated for the imaging experiments: laser light on quiescent controls often caused behaviour. A condition of the experiment, and a reminder that a fly's resting state is set by what is in its surroundings.
- Populations of gnathal-ganglion descending neurons were recruited both by optogenetic activation of a command-like neuron and during the corresponding natural behaviour (spontaneous forward walking, air-puff-induced grooming, spontaneous backward walking). ^c06
    - kind:: observation
    - where:: Results, "ComDNs recruit additional DNs"; Extended Data Fig. 2
    - quote:: "In each case, we observed that populations of GNG DNs were recruited during both optogenetic stimulation and natural behaviour."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: Each comparison in one fly for the correlations in the legend (66, 68 and 60 neurons).
- Activity of the imaged descending neurons during optogenetic stimulation and during the natural behaviour was correlated for backward walking, weakly for grooming and not for forward walking, in one fly each. ^c07
    - kind:: measurement
    - where:: Extended Data Fig. 2 legend
    - quote:: "correlation: ρ = − 0.022, p = 0.356, N = 66 neurons"
    - quote:: "correlation: ρ = 0.277, p = 0.022, N = 68 neurons"
    - quote:: "correlation: ρ = 0.746, p < 0.001, N = 60 neurons"
    - about:: [[ongoing brain activity]]
    - note:: The three values are for forward walking with DNp09, grooming with aDN2 and backward walking with MDN, in that order. Pearson correlation of single-neuron responses. The legend gives a forward-walking correlation of 0.564 (p < 0.001, 142 neurons, three flies) when the ten most strongly activated neurons are left out.
- The imaged descending neurons responded in a spatially distinct way to the three command-like neurons and with different strength: DNp09 strongest, aDN2 slightly weaker, MDN weakest. ^c08
    - kind:: observation
    - where:: Results, "ComDNs recruit additional DNs"; Figure 2
    - quote:: "DNp09 stimulation resulted in very strong recruitment of GNG DNs, aDN2 in slightly weaker recruitment and MDN the weakest."
    - about:: [[ongoing brain activity]], [[synapse count]]
    - note:: The ordering matches the ordering of the number of downstream DNs in the connectome (next claim). Calcium response, with light as the drive.
- In the female brain connectome, the command-like neurons DNp09, aDN2 and MDN have 32, 23 and 14 downstream descending neurons. ^c09
    - kind:: anatomy
    - where:: Results, "ComDNs connect to DN networks"
    - quote:: "those for forwards walking (DNp09) have the most downstream DNs (32), whereas those for antennal grooming (aDN2) have fewer (23) and those for backwards walking (MDN) have the fewest (14)"
    - about:: [[synapse count]]
    - note:: A count of partner neurons (at five synapses or more), for the set of neurons of one type taken together. A later sentence gives medians of 23, 15 and 9 connected DNs for DNp09, aDN2 and MDN and 4 for all DNs, which counts per neuron and not per set. Not a count of synapses.
- The three command-like neurons are predicted cholinergic from electron microscopy, and the authors take them therefore probably to excite their downstream descending neurons. ^c10
    - kind:: interpretation
    - where:: Results, "ComDNs connect to DN networks"
    - quote:: "our three sets of comDNs are cholinergic<sup>[7],[39]</sup>. Thus, they probably form excitatory connections with downstream DNs"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: The sign is inferred from the predicted transmitter. The recruitment seen in the imaging, of descending neurons the command-like neurons do not themselves drive, is consistent with it but is calcium, not a recorded synaptic sign. It also persisted after the ventral nerve cord was cut in the first thoracic neuromere (Extended Data Fig. 3), which the authors take to show that connections in the brain can be sufficient.
- The sign of a connection in the authors' network analysis is excitatory for the transmitter acetylcholine and inhibitory for GABA. ^c11
    - kind:: model
    - where:: Methods, "DN network visualizations and DN hierarchy"
    - quote:: "DNs are considered excitatory if they have the neurotransmitter acetylcholine and inhibitory if they have the neurotransmitter GABA."
    - about:: [[sign of transmission]], [[acetylcholine]], [[GABA]]
    - note:: An assumption of the analysis, not a test.
- Whether glutamate excites or inhibits is unclear, because it depends on the receptor subtype, which is unknown for most connections. ^c12
    - kind:: interpretation
    - where:: Methods, "DN network visualizations and DN hierarchy"
    - quote:: "Whether glutamate is excitatory or inhibitory is unclear; this depends on the receptor subtype<sup>[60]</sup>, which is unknown in most cases."
    - about:: [[glutamate]], [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Reference [60] is the source of the receptor claim (see Leads). In the network figures glutamatergic edges are drawn in a separate colour for this reason.
- In the cluster analysis glutamate is counted as inhibitory and neuromodulators are left out, for simplicity. ^c13
    - kind:: model
    - where:: Methods, "Detection of DN clusters"
    - quote:: "here glutamate is considered inhibitory and neuromodulators are disregarded for the sake of simplicity"
    - about:: [[glutamate]], [[sign of transmission]], [[dopamine]], [[serotonin]], [[octopamine]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A different rule from the drawing of the networks (previous claim), where glutamatergic edges are kept apart. The clusters' "inhibition between clusters" therefore includes every glutamatergic connection by construction.
- Between a pair of neurons the synapses of both directions are added, as positive numbers for excitatory and negative for inhibitory, and the number of synapses between two clusters is divided by the number of neurons in the receiving cluster. ^c14
    - kind:: model
    - where:: Methods, "Detection of DN clusters"
    - quote:: "we add up the number of synapses (positive if excitatory, negative if inhibitory;"
    - quote:: "we divided this number of synapses by the number of DNs in the cluster that receives the synaptic connections"
    - about:: [[synapse count]], [[sign of transmission]]
    - note:: Connections are scaled by synaptic strength and transmitter identity, with the weight being the synapse count. No weight per synapse is given.
- Two neurons are counted as connected only if they share at least five synapses, the Codex default. ^c15
    - kind:: model
    - where:: Methods, "Analysing connectivity"
    - quote:: "We only considered neurons with at least five synapses to be connected and computed the number of connected DNs based on this criterion"
    - about:: [[synapse count]]
    - note:: In the method for the shuffled network the same criterion is written "number of synapses > 5". The two are not the same; the text does not say which was used.
- The transmitter of a connection from one neuron to another is the one chosen by a majority vote over the synapses. ^c16
    - kind:: model
    - where:: Methods, "Analysing connectivity"
    - quote:: "we asserted that the neurotransmitter type would be unique using a majority vote rule"
    - about:: [[sign of transmission]], [[cotransmission]]
    - note:: Chosen "as a tradeoff between harmonizing neurotransmitters for a neuron … and avoiding the propagation of classification errors". It assigns one transmitter to a pair of neurons, and so leaves no room for cotransmission.
- Among the descending neurons downstream of the command-like neurons there is strong recurrent connectivity, including some inhibition. ^c17
    - kind:: anatomy
    - where:: Results, "ComDNs connect to DN networks"; Figure 3d
    - quote:: "among their downstream DNs, we observed strong recurrent interconnectivity, including some inhibition"
    - about:: [[sign of transmission]], [[network stability]]
    - note:: Inhibition here is by the transmitter rule above (GABA, and glutamate in some figures).
- Within clusters of descending neurons found by the Louvain method, connections are predominantly excitatory, and between clusters they are dominated by inhibition. ^c18
    - kind:: anatomy
    - where:: Results, "Network clusters correlate with behaviour"; Figure 6d
    - quote:: "Within clusters, we observed predominantly strong excitatory connections (Fig. 6d, diagonal elements). By contrast, connectivity between clusters was dominated by inhibition (Fig. 6d, off-diagonal elements)."
    - about:: [[sign of transmission]], [[tonic inhibition]]
    - note:: Signs are from predicted transmitters, with glutamate taken as inhibitory in this analysis (see above), so some of the "inhibition" is an assumption. In the shuffled network the inhibition is "weaker and more uniformly distributed".
- Four "web" descending neurons of cluster 2 (take-off and landing) inhibit large numbers of descending neurons of cluster 3 (walking): 96, 86, 45 and 41. ^c19
    - kind:: anatomy
    - where:: Results, "Network clusters correlate with behaviour"; Extended Data Fig. 9
    - quote:: "four cluster 2 ‘web’ DNs<sup>[15]</sup> inhibit a large number of cluster 3 DN targets (96, 86, 45 and 41 DNs)"
    - about:: [[sign of transmission]], [[tonic inhibition]]
    - note:: Sign by the transmitter rule; no recording of these connections is shown. The authors suggest they may contribute to action selection and the suppression of conflicting behaviours (interpretation).
- Silencing a fraction of the gnathal-ganglion descending neurons with the light-gated chloride channel GtACR1 made flies groom even at low light intensities. ^c20
    - kind:: observation
    - where:: Results, "Behavioural requirement of DN recruitment"; Extended Data Fig. 1g
    - quote:: "would inhibit only a fraction of all DNs and, when tested, caused animals to groom even at low light intensities (Extended Data Fig. 1g)"
    - about:: [[tonic inhibition]], [[spontaneous behaviour]]
    - note:: Interpreting it as release from inhibition is ours, not the authors'. It may also be an effect of the light or of the channel. Three flies, 30 trials, for each of head, neck and thorax illumination (legend).
- Cluster 3 neurons of the right and the left hemisphere fall mostly into different clusters (3 and 9), because the two sides' connectivity differs, in bilateral symmetry and in the inputs from the posterior slope and lateral accessory lobe. ^c21
    - kind:: observation
    - where:: Extended Data Fig. 7 legend
    - quote:: "This was due to differences in connectivity between the two brain hemispheres, both in terms of bilateral symmetry in the brain as well as a left-right imbalance of inputs from the inferior posterior slope (IPS), superior posterior slope (SPS) and the lateral accessory lobe (LAL) (white asterisks)."
    - about:: [[synapse count]]
    - note:: Descending neurons of the female FAFB dataset. No numbers of synapses are given. The authors also say they did not mirror the connectome before clustering because left-right pairs often cannot be matched.

## Leads

- Descending-neuron population activity during odour-evoked and spontaneous walking: Aymanns F, Chen C, Ramdya P. eLife 11, e81527 (2022), the paper's ref. [29]. The same group's imaging of the neck connective; the source of "nearly all neurons are at their lowest levels" at rest and of the report that a large fraction of cerebral-ganglion descending neurons become active in spontaneous walking.
- Synapse-level transmitter prediction, "average accuracy of 87%": ref. [39], Eckstein N et al., Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster, Cell 187, 2574-2594 (2024); needed for how reliable the sign rule is.
- Reproducibility of connections between hemispheres: "connections 'stronger than ten synapses or 1.1% of the target's inputs have a greater than 90% change to be preserved'", from ref. [38], Schlegel P et al., A consensus cell type atlas from multiple connectomes reveals principles of circuit stereotypy and variation (bioRxiv 10.1101/2023.06.27.546055, 2023); needed for how far synapse counts differ between sides and datasets.
- Glutamate's sign depends on receptor subtype: the paper's ref. [60].
- The paper's reviewer correspondence (`data/supplementary/41586_2024_7523_MOESM3_ESM.md`) reports episodes of spontaneous grooming in headless flies outside stimulation, and answers on the normalisation of ΔF/F and the activity of control animals; the supplementary text (`..._MOESM1_ESM.md`) discusses descending-neuron recruitment by ascending feedback. Not read for claims.
- The data: the Harvard Dataverse sets named under `## Unattended fetch` hold the neural time series for each fly (ΔF/F), from which resting activity and its fraction of active neurons could be read; not read.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07523-9
- By Europe PMC's record: Descending networks transform command signals into population motor control. *Nature*, 2024. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC11186778.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11186778.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC11186778.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41586-024-07523-9.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-024-07523-9.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 47 files, 141.3 MB. 34 are images (the article's figures among them).
- The other files: `41586_2024_7523_MOESM10_ESM.mp4`, `41586_2024_7523_MOESM11_ESM.xlsx`, `41586_2024_7523_MOESM12_ESM.xlsx`, `41586_2024_7523_MOESM13_ESM.xlsx`, `41586_2024_7523_MOESM1_ESM.pdf`, `41586_2024_7523_MOESM2_ESM.pdf`, `41586_2024_7523_MOESM3_ESM.pdf`, `41586_2024_7523_MOESM4_ESM.xlsx`, `41586_2024_7523_MOESM5_ESM.mp4`, `41586_2024_7523_MOESM6_ESM.mp4`, `41586_2024_7523_MOESM7_ESM.mp4`, `41586_2024_7523_MOESM8_ESM.mp4`, `41586_2024_7523_MOESM9_ESM.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at: https://dataverse.harvard.edu/dataverse/dn_networks. The DOI are: 10.7910/DVN/6IL0X3, 10.7910/DVN/K0WMM4, 10.7910/DVN/TZK8FA, 10.7910/DVN/INYAYV and 10.7910/DVN/HNGVGA. These repositories include processed data required to reproduce the figures for each fly. Owing to data storage limits, these do not include raw behaviour camera images or raw two-photon imaging files, which are available on reasonable request. This repository includes: all behavioural and neural time series required to reproduce figures describing experimental data, acquisition metadata files, confocal images and the SLEAP pose estimation model. The FAFB connectomics dataset from Codex (version hosted on Codex as of 3 August 2023, FlyWire materialization snapshot 630) can be found at: https://codex.flywire.ai/api/download. Source data are provided with this paper. Code availabilityThe analysis code is available at: https://github.com/NeLy-EPFL/dn_networks. Data Availability StatementData are available at: https://dataverse.harvard.edu/dataverse/dn_networks. The DOI are: 10.7910/DVN/6IL0X3, 10.7910/DVN/K0WMM4, 10.7910/DVN/TZK8FA, 10.7910/DVN/INYAYV and 10.7910/DVN/HNGVGA. These repositories include processed data required to reproduce the figures for each fly. Owing to data storage limits, these do not include raw behaviour camera images or raw two-photon imaging files, which are available on reasonable request. This repository includes: all behavioural and neural time series required to reproduce figures describing experimental data, acquisition metadata files, confocal images and the SLEAP pose estimation model. The FAFB connectomics dataset from Codex (version hosted on Codex as of 3 August 2023, FlyWire materialization snapshot 630) can be found at: https://codex.flywire.ai/api/download. Source data are provided with this paper.The analysis code is available at: https://github.com/NeLy-EPFL/dn_networks."
- https://dataverse.harvard.edu/dataverse/dn_networks: named in the statement; not fetched.
- https://codex.flywire.ai/api/download: named in the statement; not fetched.
- 10.7910/DVN/6IL0X3: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-6il0x3/`: 52 files, 9,501 MB, sizes as recorded
- 10.7910/DVN/K0WMM4: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-k0wmm4/`: 21 files, 1,781 MB, sizes as recorded
- 10.7910/DVN/TZK8FA: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-tzk8fa/`: 3 files, 730 MB, sizes as recorded
- 10.7910/DVN/INYAYV: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-inyayv/`: 62 files, 11,849 MB, sizes as recorded
- 10.7910/DVN/HNGVGA: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-hngvga/`: 1 files, 8 MB, sizes as recorded
- https://github.com/NeLy-EPFL/dn_networks: cloned into `repo/dn_networks/` at b9e66203ab825187e5d9bd651a63e46c2d5f0ab0 (2024-04-15), 21 MB, licence file `LICENSE`. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7523_MOESM1_ESM.pdf` → `41586_2024_7523_MOESM1_ESM.md` beside it: 42,536 characters from 15 pages.
- `data/supplementary/41586_2024_7523_MOESM2_ESM.pdf` → `41586_2024_7523_MOESM2_ESM.md` beside it: 0 characters.
- `data/supplementary/41586_2024_7523_MOESM3_ESM.pdf` → `41586_2024_7523_MOESM3_ESM.md` beside it: 95,575 characters from 32 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 4 and 19 of 32, by a helper. The correspondence with the reviewers. One range of lines: all right as they stood; nothing changed.
