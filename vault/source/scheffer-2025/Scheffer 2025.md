---
kind: source
key: scheffer-2025
title: "Synapse Detection Efficiency in EM Drosophila Connectomics"
authors: Scheffer LK
year: 2025
journal: bioRxiv preprint (not peer reviewed)
doi: 10.1101/2025.10.16.682869
stage: partial
text: paper/synapse-detection-efficiency-in-em-drosophila-connectomics.md
conditions: Comparison of published raw synapse counts (not new measurements on animals) of the adult Drosophila EM reconstructions FAFB, FAFB2, hemibrain, MANC, male CNS, BANC, FANC and small optic-lobe samples; female and male, 1 to 7 days old; serial-section TEM against FIB-SEM; counts corrected to "human-visible" synapses with each data set's published recall and precision.
read: 2026-11-20, for the model's footing; the whole text (abstract, sections 1 to 4, appendices 1 to 3, tables 1 to 9) read; the pages with Figure 4 and the Mi1 and synapse-count paragraphs (pages 11 and 12 of the PDF) looked at on the page for the numbers; from a PDF.
---
The number of synapses found in the same kind of circuit differs between the Drosophila EM reconstructions. Raw detected synapse counts are turned into estimates of the synapses a skilled human could see (detected times precision over recall), and pairs of reconstructions are compared over the compartments they share. Candidate causes of the differences (sex, false detections, sample size, sample preparation, imaging method) are examined, and a model of the chance that a connection of a given true synapse count is reported is built.

## Conditions

- Animals: as in the paper's Table 1, all *Drosophila melanogaster* adults; FAFB, hemibrain, FIB19, 7C, CNS, MANC and BANC are Canton S (1C is Oregon R; FANC genotype given in Table 1); ages 1 to 7 days (FAFB 7 days, hemibrain and CNS and MANC 5 days, BANC 5 to 6 days, FANC 1 to 2 days); females for FAFB, hemibrain, FANC, BANC, FIB19; males for MANC and CNS.
- Rearing: the FAFB fly was raised in 24 h light in the EM facility (21 to 22 °C), the CNS fly on a 12 h light, 12 h dark schedule in the fly core (24 °C); stated in Appendix 1 (the temperatures from a personal communication).
- Imaging: SS-TEM about 4 x 4 x 40 nm (FAFB 40 nm sections, FANC and BANC 45 nm); FIB-SEM about 8 nm isotropic.
- Method: counts taken from the data sets' own synapse tables, autapses removed; no proofreading dependence; sizes compared by 2 micron cubes touched by synapses. The text itself says an unambiguous comparison "is not possible from the data given" (very small N, different rearing and staining).
- Compartment correspondence for the nerve cord from a personal communication (Stuart Berg).
- Nothing here is a measurement of a connection's strength; it bears on how far synapse counts differ between datasets.

## Claims

- Isotropic FIB-SEM reconstructions show more human-visible synapses than microtome-sliced (SS-TEM) reconstructions of the same kind of volume, typically by more than 40%. ^c01
    - kind:: measurement
    - where:: Abstract
    - quote:: "isotropic FIB-SEM reconstructions show more human-visible synapses than microtome sliced reconstructions, typically by more than 40%"
    - about:: [[synapse count]]
    - note:: "Human-visible" is an estimate made from published recall and precision ([[Scheffer 2025#^c11]]). The author says the evidence "strongly suggests, but does not conclusively prove" that synapses are easier to see in FIB-SEM.
- Across the pairs of large reconstructions in which both imaging methods were used, the ratio of estimated human-visible synapse counts (FIB-SEM over SS-TEM) ran from 0.89 to 1.95, with a mean of 1.44 and a geometric mean of 1.49. ^c02
    - kind:: measurement
    - where:: Section 3 Analysis; Table 4
    - quote:: "The ratios ranging from 0.89 (from one since superceded synapse detection) to 1.95, with a mean of 1.44 (geometric mean of 1.49)."
    - about:: [[synapse count]]
    - note:: The 0.89 is FAFB (original synapses) against the hemibrain, a synapse set the author calls superseded. Looked at on the page.
- Over the compartments in common, the male CNS has 1.49 times the estimated human-visible synapses of FAFB2 (the new synapse set), with individual compartments scattered about that value. ^c03
    - kind:: measurement
    - where:: Section 1.1; Figure 3; Table 4
    - quote:: "The global average is 1.49, and the individual compartments are centered around this value, though with considerable variation."
    - about:: [[synapse count]]
- Table 4 gives the ratio of estimated human-visible synapse counts over common compartments as 1.26 for FAFB (original synapses) against the male CNS, and 1.34 for the hemibrain (internal compartments) against the male CNS. ^c04
    - kind:: measurement
    - where:: Table 4
    - quote:: "| M  | FAFB             |                 |                 | 1               | 0.87             | 0.89            |            1.26 | -                |"
    - quote:: "| F  | HBI              |                 |                 |                 |                  | 1               |            1.34 | -                |"
    - about:: [[synapse count]]
    - note:: The table says the order within each technology is arranged so that ratios are in general greater than one; so these are most likely the CNS count over the other, which the paper does not state outright for each cell (the FAFB to hemibrain cell is 0.89, below one).
- Flies of the hemibrain, male CNS and MANC data sets, raised and prepared identically by the same researcher, differ in synapse count by up to 30%. ^c05
    - kind:: measurement
    - where:: Section 3 Analysis
    - quote:: "All were raised and prepared identically by the same researcher following the same protocals. Yet they have different synapse counts by up to 30%."
    - about:: [[synapse count]]
    - note:: Looked at on the page (page 11). These are three different animals (a female brain and two male samples), so it mixes animal and imaging differences.
- The number of Mi1 cells differs by about 12% between samples: 1580 in FAFB (both sides), 1773 in the male CNS (both sides) and 1654 in BANC (twice the 827 of one proofread side). ^c06
    - kind:: anatomy
    - where:: Section 2 Sizes of samples
    - quote:: "There are 1580 Mi1s in FAFB (both sides), 1773 Mi1s in CNS (both sides), and 1654 Mi1s in BANC (extrapolating from 827 Mi1s in one proodread side)."
    - about:: [[synapse count]]
    - note:: The paper's own estimate is "roughly a 12% span". Used there as a test of fly size.
- The estimated human-visible output synapse count of Mi1 cells is much higher in the male CNS (FIB-SEM) than in FAFB (SS-TEM) and FAFB2: the histograms in Figure 4 peak at about 2300 (FAFB2), 2500 (FAFB) and 3300 (CNS) estimated PSDs per cell. ^c07
    - kind:: measurement
    - where:: Figure 4
    - quote:: "Comparison of synapse counts for Mi1 in three samples."
    - about:: [[synapse count]]
    - note:: Peak positions read by eye from the figure on page 12; the text gives no numbers for the peaks. FIB19 (7 cells): see the next claim.
- Seven fully reconstructed Mi1 cells of the female FIB19 sample have 3398 plus or minus 256 estimated human-visible PSDs, and their counts are identical, within the limits of that small sample, to those of the 1773 Mi1 cells of the male CNS. ^c08
    - kind:: measurement
    - where:: Section 3 Analysis; Figure 4 caption
    - quote:: "FIB19 has only 7 fully reconstructed Mi1s, and hence is shown as a range (3398 ± 256) rather than a histogram."
    - quote:: "we find the counts are identical within the limits of the small sample size of FIB19"
    - about:: [[synapse count]]
    - note:: Female FIB-SEM against male FIB-SEM. Seven cells only, in the central columns that are most completely reconstructed.
- Mi1 is not sexually dimorphic in synapse count, so the difference between FAFB and the male CNS cannot be put down to sex. ^c09
    - kind:: interpretation
    - where:: Section 3 Analysis
    - quote:: "We therefore believe that Mi1 is not sexually dimorphic, and the difference in synapse counts between FAFB and CNS, as shown in Fig. 4, cannot be attributed to sexual dimorphism."
    - about:: [[synapse count]]
    - supports:: [[Scheffer 2025#^c08]]
- Where one optic-lobe column was reconstructed by SS-TEM (1C) and seven by FIB-SEM (7C) from samples prepared identically, the FIB-SEM reconstruction showed roughly 1.5 times more synapses. ^c10
    - kind:: measurement
    - where:: Section 3 Analysis
    - quote:: "The FIBSEM reconstruction showed roughly 1.5x more synapses, consistent with the results of newer and larger reconstructions."
    - about:: [[synapse count]]
    - note:: The paper takes this from another study's analysis (Takemura 2015), as the author states; it is not an own measurement. See also Leads.
- The number of human-visible synapses is estimated as the number detected times precision over recall, where recall is the fraction of all human-visible synapses the software finds and precision the fraction of found synapses that are real, both measured on subvolumes annotated by humans. ^c11
    - kind:: definition
    - where:: Section 1 Comparing synapse counts
    - quote:: "Then human visible = #detected ∗ precision/recall"
    - quote:: "the recall of synapse detection, which is the fraction of all humanly visible synapses that are found by the software, and the precision, which is the fraction of found synapses that are real"
    - about:: [[synapse count]]
- The first synapse set for FAFB has 130.1 million detected synapses with recall 0.65 and precision 0.95, giving 190.1 million estimated human-visible synapses; the second set (FAFB2) has 187.9 million detected, recall 0.95, precision 0.82, giving 162.2 million. ^c12
    - kind:: measurement
    - where:: Table 3
    - quote:: "| FAFB       | 130.1M     |     0.65 |        0.95 | 190.1M    |"
    - quote:: "| FAFB2      | 187.9M     |     0.95 |        0.82 | 162.2M    |"
    - about:: [[synapse count]]
    - note:: Recall and precision are those published for each set. Autapses removed.
- The hemibrain (64.1 million detected), MANC (74.5 million) and male CNS (311.8 million) synapse sets are each given recall 0.80 and precision 0.80, so their detected and estimated human-visible counts are equal. ^c13
    - kind:: measurement
    - where:: Table 3
    - quote:: "| Hemibrain  | 64.1M      |     0.80 |        0.80 | 64.1M     |"
    - quote:: "| MANC       | 74.5M      |     0.80 |        0.80 | 74.5M     |"
    - quote:: "| CNS        | 311.8M     |     0.80 |        0.80 | 311.8M    |"
    - about:: [[synapse count]]
- The FANC set has 45.1 million detected synapses (recall 0.73, precision 0.71, 43.9 million human-visible) and the BANC set 213.8 million (recall 0.95, precision 0.68, 153.0 million human-visible). ^c14
    - kind:: measurement
    - where:: Table 3
    - quote:: "| FANC       | 45.1M      |     0.73 |        0.71 | 43.9M     |"
    - quote:: "| BANC       | 213.8M     |     0.95 |        0.68 | 153.0M    |"
    - about:: [[synapse count]]
- The two FAFB synapse sets, run on the same images, differ by 46% in detected synapses but are much closer after the human-visible estimate, except for a few small compartments such as OCG and LA. ^c15
    - kind:: observation
    - where:: Section 1 Comparing synapse counts; Figure 1
    - quote:: "Even though the new synapse set detects 46% more synapses, the estimated human-visible synapse counts are much closer, except for a few smaller compartments (such as OCG and LA)"
    - about:: [[synapse count]]
- Over all Mi1 cells, the mean number of synapses from two detection algorithms on the same FAFB images differs by 34% in raw detected counts and by 8% in estimated human-visible counts. ^c16
    - kind:: measurement
    - where:: Section 1; Figure 2
    - quote:: "the means are much closer for the human-visible estimates (8% different), compared to the raw numbers of detected synapses (34% different)"
    - about:: [[synapse count]]
- Synapse counts are divided into three equal-area bands by angle between the pre-to-post vector and the cutting plane; in the ellipsoid body, FIB-SEM (hemibrain) gives 35%, 35% and 30% of 729298 synapses in the three bands, nearly isotropic. ^c17
    - kind:: measurement
    - where:: Appendix 2; Table 9
    - quote:: "| HB count HB %        | 258135 35%         | 255990 35%                 | 215173 30%         |  729298 |"
    - about:: [[synapse count]]
    - note:: Equal bands would be 33% each (our arithmetic). Band 1 is below 19.5 degrees from the cut plane, band 3 above 41.5 degrees.
- In the ellipsoid body of FAFB (SS-TEM) 78%, 19% and 2.3% of 447892 detected synapses fall in the three angle bands, strongly concentrated in the cutting plane. The human-made ground truth used to train the FAFB detector gives 71.5%, 18.7% and 9.9%. ^c18
    - kind:: measurement
    - where:: Appendix 2; Table 9
    - quote:: "| FAFB count FAFB %    | 350934 78%         | 86830 19%                  | 10128 2.3%         |  447892 |"
    - quote:: "| Ground truth percent | 62513 71.5%        | 16325 18.7%                | 8650 9.9%          |   87488 |"
    - about:: [[synapse count]]
- Synapses are found less often perpendicular to the cutting plane in SS-TEM data, and this is the explanation preferred for the lower counts in SS-TEM reconstructions. ^c19
    - kind:: interpretation
    - where:: Section 3 Analysis
    - quote:: "Overall, the most parsimonious explanation of synapse count differences is the greater ability of FIB-SEM to see synapses, in particular those in the direction perpendicular to the cutting plane"
    - about:: [[synapse count]]
    - qualifies:: [[Scheffer 2025#^c01]]
    - note:: The author notes that the directions of reported synapses depend on how the pre and post points are placed, so reported anisotropy is not proof of detection anisotropy.
- Sample size differences, measured with 2 micron cubes touched by synapses and CT-calibrated voxel sizes, are not enough to account for the differences in synapse count. ^c20
    - kind:: interpretation
    - where:: Section 2 Sizes of samples
    - quote:: "Altogether, although size differences cannot be ignored, they are not enough to account for the difference in synapse count."
    - about:: [[synapse count]]
- The additional PSDs found with FIB-SEM are judged real and not machine-learning artefacts: they correlate with synapses already known, and in the hemibrain the nearest mitochondrion is closer and bigger as the putative PSD count rises. ^c21
    - kind:: interpretation
    - where:: Section 3 Analysis
    - quote:: "as the putative PSD count increases, the nearest mitochondrion is both closer and bigger. The straightforward explanation is that these additional PSDs are real, and consuming energy."
    - about:: [[synapse count]]
    - note:: The mitochondrion result is from Rivlin 2024 (Figure 5 of this paper reproduces it); see Leads.
- In FIB-SEM reconstructions one presynaptic T-bar is explicitly linked to several postsynaptic densities (PSDs), the number being its fanout; in FAFB each PSD is linked to its own point in the presynaptic neurite and the T-bars are not identified. ^c22
    - kind:: anatomy
    - where:: Appendix 1
    - quote:: "We refer to the number of PSDs for a single TBar as the fanout. In the FIB-SEM reconstructions this structure is explicit, with a single TBar linked to multiple partners. In the FAFB reconstruction the structure is implicit."
    - about:: [[synapse count]]
    - note:: What is counted as "a synapse" thus differs between SS-TEM and FIB-SEM data sets: a PSD in FAFB, a T-bar with its PSDs in the FIB-SEM ones.
- The missing synapses of each method appear to be randomly selected from all synapses, so sufficiently strong paths in one reconstruction almost always appear in another, although their absolute strength is unknown. ^c23
    - kind:: interpretation
    - where:: Section 3 Analysis
    - quote:: "it appears the missing synapses for each method are randomly selected from the set of all synapses. Therefore, sufficiently strong paths in one reconstruction will almost always appear in another."
    - quote:: "while their absolute strength is unknown, for many analyses a constant scale factor has little effect"
    - about:: [[synapse count]]
    - note:: Supported by comparing reconstructions of differing completeness of one sample and two synapse sets of FAFB; the paper does not give the numbers.
- The completion rate (share of synapses with both sides in proofread neurons) is 41.90% for FAFB, 40.95% for FAFB2, 35.25% for the hemibrain, 40.10% for the male CNS, 44.43% for MANC and 13.67% for BANC (16.02% for BANC without the optic lobes). ^c24
    - kind:: measurement
    - where:: Table 6
    - quote:: "| FAFB       | 41.90%  | Both sides in 'neuron_annotations.tsv'      |"
    - quote:: "| BANC       | 13.67%  | Both sides in 'neurons.csv'                 |"
    - about:: [[synapse count]]
    - note:: Defined by the condition in the table's last column, which differs by data set.
- Model of reporting a connection: the visibility of each synapse is independent, giving a binomial distribution of reported counts; the best data set is assumed to find only 0.9 of all synapses (an arbitrary factor); a connection is built of N independent fragments (N from 1 to 5, mostly shown for N = 2) with a constant number of synapses each; and the completion rates of Table 6 give the chance each fragment is connected. ^c25
    - kind:: model
    - where:: Section 3 Analysis
    - quote:: "Assuming the visibility of each synapse is independent, we compute a binomial distribution of expected synapse counts."
    - quote:: "We arbitrarily assign this a factor of 0.9 ."
    - quote:: "We then use the connection percentage as shown in Table 6 to estimate the odds that each segment is connected."
    - about:: [[synapse count]]
    - note:: The author says the numerical results "should be treated with suspicion, but comparative results are more likely true". Not a model of the fly.
- By that model a connection with 20 true synapses is seen at all in 48.69% of cases in BANC, 91.51% in FAFB, 95.31% in the hemibrain, 97.46% in the male CNS and 98.48% in MANC. ^c26
    - kind:: model
    - where:: Table 7
    - quote:: "|         20 | 48.69% | 54.59%   | 91.51% | 90.18%  | 95.31% | 97.46% | 98.48%  |"
    - about:: [[synapse count]]
- By that model a connection with 20 true synapses is reported as strong (5 or more synapses) in 1.90% of cases in BANC, 33.45% in FAFB, 48.52% in the hemibrain, 62.11% in the male CNS and 70.55% in MANC. ^c27
    - kind:: model
    - where:: Table 8
    - quote:: "|         20 | 1.90%  | 2.92%    | 33.45% | 31.42%  | 48.52% | 62.11% | 70.55% |"
    - about:: [[synapse count]]
    - note:: Looks at the same synapse count as the previous claim; a connection's reported weight in these data sets is therefore much below its true count, and differently so between data sets.
- Reconstructions with completion rates much below 40% are, by that model, quite likely to miss connections of biological strength 20 to 50 synapses. ^c28
    - kind:: interpretation
    - where:: Section 3 Analysis
    - quote:: "Reconstructions with low completion rates (much less than 40%), at least according to the model proposed here, are quite likely to miss paths with biological strengths in the range of 20-50 synapses."
    - about:: [[synapse count]]
- Differences in rearing between the FAFB and CNS flies (sex, light schedule, temperature, food, age) are all known to affect connectivity, but the author argues the temperature difference predicts more synapses in FAFB than in the CNS, the opposite of what is observed. ^c29
    - kind:: interpretation
    - where:: Appendix 1
    - quote:: "However, this is unlikely to account for the observed FAFB ⇔ FIB-SEM synapse count differences, as the temperature difference predicts more synapses in FAFB than CNS, but fewer are observed."
    - about:: [[synapse count]]
    - note:: The effect of temperature, light and age on synapse counts is taken from other studies (see Leads).

## Leads

- The effect of rearing temperature on synapse count, a factor of two between 18 and 25 °C, in the optic lobe and the olfactory system: Kiral et al. 2021, "Brain connectivity inversely scales with developmental temperature in Drosophila", Cell Reports 37(12); Züfle et al. 2025, "Impact of developmental temperature on neural growth, connectivity, and function", Science Advances 11(3), eadp9587.
- Circadian rhythm and synapse count: Pyza and Meinertzhagen 1993, Proc R Soc B 254(1340), 97-105 (housefly lamina). Age and synapse elimination: Jay et al. 2025, "Developmental and age-related synapse elimination is mediated by glial croquemort", bioRxiv.
- Protein deprivation raises Kenyon cell numbers: Lin et al. 2013, "Extremes of lineage plasticity in the Drosophila brain", Current Biology 23(19), 1908-1913.
- Single against seven column synapse counts per neuron (about 1.5 times): Takemura et al. 2015, PNAS 112(44), 13711-13716, supplementary material.
- Mitochondria near synapses: Rivlin et al. 2024, "Connectomic analysis of mitochondria in the central brain of Drosophila", bioRxiv (Figure 5).
- Synapse detection recall and precision of each data set: Buhmann et al. 2021 (FAFB), Yu et al. 2025 (FAFB2), Scheffer et al. 2020 (hemibrain), Phelps et al. 2021 (FANC), Takemura et al. 2023 (MANC), Berg et al. 2025 (male CNS), Bates et al. 2025 (BANC); full references in the paper's reference list.
- Reconstructions compared by region in Schlegel et al. 2024, Nature 634, 139-152, Extended Data Figure 2(e) (the paper's explanation of three regions with fewer synapses in the hemibrain).
- Nothing on this paper's matter in a supplementary file: it has none.

## Files

### Paper

- Link: https://doi.org/10.1101/2025.10.16.682869 (bioRxiv, one version, posted 2025-10-19, CC BY)
- Directory: paper/
- Fetched by the user in a browser (bioRxiv refuses a plain fetch). 27 pages.
- The transcription was made with `uv run transcribe pdf` (one dash put back). Its report lists nothing to settle, and the lines that carry numbers with units were read once by eye. The three tables that carry the paper's results were compared with pictures of pages 8, 9 and 25:
    - the two tables of ratios between data sets agree with the page, cell for cell. In the second (the size comparison) the header reads "FANC, BANC, …" while the rows run "BANC, FANC, …": that is how the paper prints it, not a slip of the transcription;
    - in the table of bands by angle, the last row had been split over two lines; it was put on one.
  The other tables were compared with the page on 2026-11-17 by a helper agent (edits checked: only table rows changed): all ten match, but for a dagger given as another sign in Table 1 and its caption, an underscore lost in a file name of Table 6, and the underscores of the 20 region names of Table 10 (`AMNp_L`, `mVAC_T1_L`).
- The paper says nothing of supplementary files, and has no data or code of its own.

### Existing data the paper used

All of it is other sources' data, each with its own entry in the index; nothing here is to be fetched for this paper.

- FAFB-FlyWire, version 783: https://github.com/flyconnectome/flywire_annotations (index: Schlegel 2024; the project has a copy in `.local/reference/flywire_annotations/`) and https://zenodo.org/records/10676866 (index: Dorkenwald 2024).
- Through neuPrint, https://neuprint.janelia.org: the hemibrain (index: Scheffer 2020), MANC (index: Takemura 2024), the male optic lobe (in `nern-2025/data/`), the male CNS (in `berg-2026/data/`), and the FIB19 data set of part of an optic lobe (no entry in the index).
- BANC: https://codex.flywire.ai/banc (index: Bates 2026).
- The CREMI challenge data: https://cremi.org/data/ (no entry in the index: image volumes with hand-marked synapses, for testing synapse detectors).
- Not public: the full synapse set of "FAFB2" (given to the author by Sven Dorkenwald) and of FANC (by Jasper Phelps).
