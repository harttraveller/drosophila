---
kind: source
key: schaffer-2023
title: "The spatial and temporal structure of neural activity across the fly brain"
authors: Schaffer ES, Mishra N, Whiteway MR, Li W, Vancura MB, Freedman J, Patel KB, Voleti V, Paninski L, Hillman EMC, Abbott LF, Axel R
year: 2023
journal: Nature Communications
doi: 10.1038/s41467-023-41261-2
stage: partial
text: paper/PMC10495430.md
conditions: Adult female D. melanogaster, 4 to 7 days old, head-fixed on a spherical treadmill (some also with the treadmill removed), temperature not stated; panneuronal nuclear GCaMP6s (nls-GCaMP6s, nSyb-Gal4) imaged by SCAPE light-sheet microscopy at 8 to 12 volumes a second over the dorsal third of the central brain, about 1400 single-cell ROIs per fly; calcium, not voltage.
read: 2026-11-20, for the model's footing; the whole of the article text (Introduction, Results, Discussion, Methods) and the figure legends, and the supplementary figure legends and the peer-review file searched for the matter; from the publisher's XML
---
Adult flies on a spherical treadmill were imaged with SCAPE microscopy, which records a large volume of the dorsal central brain fast enough to follow single cells, using a nuclear calcium reporter in all neurons. Each cell's activity was regressed on the fly's behaviour (running, grooming, abdomen bending, flailing, quiescence), and what the regression left over was analysed by PCA and clustering. Two peptidergic cell types of the pars intercerebralis (Dilp, Dh44) and the oviDN egg-laying command neurons were imaged separately.

The article is about calcium in cell nuclei, a slow signal. It says nothing of spikes, voltages, synapses or connection strengths. What it bears on is what the brain does at rest and in motion.

## Conditions

- Animal: *Drosophila melanogaster*, female, 4 to 7 days old. Panneuronal genotype w/+; UAS-nls-GCaMP6s/+; nSyb-Gal4/UAS-nls-DsRed. Other lines: split-GAL4 oviDN-SS1, Dilp5-GAL4, Dh44-GAL4.
- Temperature, rearing and time of day: not stated.
- Preparation: head-fixed, a window opened in the head capsule, on a spherical treadmill (or with the treadmill taken away to elicit flailing). Behaviour filmed at 70 Hz. Only flies that walked for at least one minute in the first five minutes were analysed; imaging lasted up to 30 minutes, mean 18.1 minutes.
- Apparatus: SCAPE 2.0, 8 to 12 volumes a second, a volume of about 450 × 340 × 150 μm³ covering the dorsal third of the central brain; Kenyon cells left out because expression was poor.
- Numbers: 18 flies for most analyses (16 for the behaviour regression across behaviours, 10 for the flailing and the running against quiescence comparisons, 7 for oviDN, 7 and 5 for Dilp and Dh44). 1419 ± 78 stable single-cell ROIs per fly.
- What is measured: ratiometric fluorescence of nuclear GCaMP6s over nuclear dsRed. The authors say a nuclear reporter "may preclude seeing fast dynamics and small changes in neural activity"; so every number below is about a slow calcium signal, not about spikes or voltage. The peer-review file (data/supplementary/41467_2023_41261_MOESM2_ESM.md) records a reviewer's objection that nuclear calcium may not follow electrical activity, and the authors' reply that nuclear reporters have been used as a readout of synaptic input (Jung et al., Weislogel et al., both as the reply gives them); this was not taken as a claim.
- Cells are not identified by type except in the Dilp, Dh44 and oviDN lines.
- Behaviour was labelled by a semi-supervised model from tracked body points and hand labels; a "quiescent" fly is one whose tracked points do not move ([[Schaffer 2023#^c01]]). A tethered fly cannot show wing extension or proboscis extension.

## Claims

- Quiescence is a state in which none of the tracked points on the body moves. ^c01
    - kind:: definition
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"
    - quote:: "Quiescence was characterized by a lack of movement of all tracked points on the body (Methods)."
    - about:: [[spontaneous behaviour]]
    - note:: Tracked points are 8 on the body and limbs; the tethered fly may still move in ways not tracked.
- Flies on a spherical treadmill spent half their time quiescent, a fifth running and the rest grooming or bending the abdomen. ^c02
    - kind:: measurement
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"; Figure 1f
    - quote:: "Quiescent: 50%, running: 19%, front grooming: 6%, back grooming: 15%, abdomen bending: 10%, undefined: 0.2%"
    - about:: [[spontaneous behaviour]]
    - conditions:: Head-fixed females on a ball, selected for walking at least one minute in the first five; time shares averaged over flies, which differed (Figure 1f).
    - note:: Not what a free fly does: the fly is tethered and was selected for walking.
- Off the ball, with the treadmill removed from under it, a fly flailed 12% of the time. ^c03
    - kind:: measurement
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"
    - quote:: "When off the ball, flies flailed 12% of the time."
    - about:: [[spontaneous behaviour]]
- Running is a state that persists on two time scales: bouts last a few seconds, and the tendency to run lasts much longer, with autocorrelation time constants of 1 s and 40 s. ^c04
    - kind:: measurement
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"; Figure 1e legend
    - quote:: "Autocorrelation of the running state decayed on time scales of 1s and 40s (Fig. 1e), because running occurred in bouts that lasted a few seconds but the tendency to run persisted for considerably longer times."
    - quote:: "The autocorrelation of running (black) is best-fit by the sum of two exponentials, with time constants of 1s and 40s (gold)."
    - about:: [[spontaneous behaviour]]
    - note:: Tethered flies on a ball.
- The other annotated behaviours (grooming, abdomen bending, quiescence) show only a single fast correlation time. ^c05
    - kind:: observation
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"
    - quote:: "The other annotated behaviors exhibited only a single fast correlation time (Fig. S1)."
    - about:: [[spontaneous behaviour]]
    - note:: The supplementary legend (Figure S1c) gives 2 s for front grooming and 3 s for back grooming; not quoted here.
- The authors read the slow change in the tendency to run as a sign that an internal state such as arousal fluctuated during the experiment. ^c06
    - kind:: interpretation
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"
    - quote:: "Long-timescale changes in the tendency to run suggest that an underlying state, such as arousal, fluctuated over the course of our experiments."
    - about:: [[spontaneous behaviour]], [[ongoing brain activity]]
- Most of the imaged neurons in the dorsal brain show activity that is correlated with running. ^c07
    - kind:: observation
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"; Figure 1h
    - quote:: "Strikingly, most of the imaged neurons throughout the brain show a pattern of activity that is correlated with running."
    - quote:: "Rather, running is represented by the vast majority of neurons in the fly brain (Fig. 1h)."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - conditions:: Nuclear calcium, dorsal third of the central brain, Kenyon cells not included, tethered female on a ball.
    - note:: The activity is a slow calcium signal in the cell nucleus, not spikes. The authors say it shows that earlier neuropil recordings are not "the consequence of a sparse ensemble of active neurons with extensive projections".
- The mean activity of all imaged neurons in one fly follows running smoothed with a 6 s exponential filter with a correlation of 0.90. ^c08
    - kind:: measurement
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"; Figure 1i
    - quote:: "The mean activity across all the imaged neurons is highly correlated with running smoothed with an exponential filter with a decay time of 6s (*r* = 0.90, Fig. 1i)."
    - about:: [[ongoing brain activity]]
    - note:: One fly, the one that ran most (Figure 2b legend).
- Movement of the brain before registration was not correlated with running, so the brainwide correlation with running is not a motion artefact. ^c09
    - kind:: observation
    - where:: Results, "Broad-scale neural activity is highly correlated with behavior"
    - quote:: "movement of the brain before registration is not correlated with running (*r* = 0.02, Fig. S1)"
    - about:: [[ongoing brain activity]]
    - note:: A result about the method; it bears on how far [[Schaffer 2023#^c07]] can be believed. Not about the fly.
- Most neurons are positively correlated with running, and a smaller population is strongly negatively correlated with it. ^c10
    - kind:: observation
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"; Figure 2c
    - quote:: "The majority of neurons are positively correlated with running, although a smaller population show strong negative correlation with running (Fig. 2c)."
    - about:: [[ongoing brain activity]]
    - note:: So the brain does not simply rise in activity as a whole when the fly runs: some cells fall.
- Neurons negatively correlated with running are concentrated in the pars intercerebralis. ^c11
    - kind:: observation
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"; Figure 2d-f
    - quote:: "Negatively correlated neurons are highly concentrated in the Pars Intercerebralis (PI) (Fig. 2d–f)."
    - about:: [[ongoing brain activity]]
    - note:: The pars intercerebralis is described as a heterogeneous peptidergic population; some of its neurons are positively correlated with running.
- Of all imaged cells, 41% had a behavioural time constant under 4 s and 31% had one over 20 s, so the distribution of time constants is bimodal. ^c12
    - kind:: measurement
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"; Figure 2g
    - quote:: "41% of cells had small time constants (*τ* &lt; 4 seconds)"
    - quote:: "31% of all cells have *τ* greater than 20 seconds, and the overall distribution is bimodal (Fig. 2g)."
    - about:: [[ongoing brain activity]]
    - note:: The time constant is the width of the filter that best fits a cell's calcium signal to behaviour in the regression; it is not a membrane or synaptic constant.
- The temporal shifts between behaviour and neural activity were almost always positive and about as large as the filter time constants. ^c13
    - kind:: observation
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"; Figure 2h
    - quote:: "The temporal shifts in the filters were almost always positive and similar to the filter time constants, such that cells with large time constants also had large shifts (Fig. 2h)."
    - about:: [[ongoing brain activity]]
    - note:: The authors say a lag about equal to the filter width is not a true lag, only a sign of putative causality under smoothness constraints (Methods, "Regression model").
- Cells with a long behavioural time constant cluster in the pars intercerebralis and in lateral areas of the posterior and anterior surfaces; cells with a short one are spread through the brain but are most concentrated near the midline of the dorso-posterior surface. ^c14
    - kind:: anatomy
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"; Figure 2i
    - quote:: "Neurons with large *τ* cluster in the PI region and in lateral areas on the posterior and anterior surfaces (Fig. 2i)."
    - quote:: "Neurons with small *τ* are distributed throughout the brain but most concentrated near the midline on the dorso–posterior surface (Fig. 2i)."
    - about:: [[ongoing brain activity]]
- The midline dorso-posterior region where cells follow behaviour fastest is made mainly of neurons of the protocerebral bridge and fan-shaped body and of descending neurons. ^c15
    - kind:: anatomy
    - where:: Results, "Distinct neural populations represent locomotion over different timescales"; Figure 2i, Figure S2
    - quote:: "This region is primarily composed of neurons innervating the protocerebral bridge and fan-shaped body of the central complex and descending neurons innervating the ventral nerve cord"
    - about:: [[ongoing brain activity]]
    - note:: Placed by cell-body location against anatomy databases; the authors say the identity of cells in each functional region is unknown but loosely constrained so.
- During front and back grooming only 3.0% and 2.1% of all cells, respectively, had a short time constant and a regression weight above 0.02. ^c16
    - kind:: measurement
    - where:: Results, "Brainwide neural activity correlates with vigorous but not subdued behaviors"; Figure 3b-c
    - quote:: "During front and back grooming, only 3.0% and 2.1% of all cells, respectively, have *τ* &lt; 4s and a regression weight &gt; 0.02 (Fig. 3b–c)."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: Compare running, where most cells follow behaviour ([[Schaffer 2023#^c07]]).
- Per unit time, front and back grooming account for only 18% and 9% as much of the variance in neural activity of short-time-constant cells as running does. ^c17
    - kind:: measurement
    - where:: Results, "Brainwide neural activity correlates with vigorous but not subdued behaviors"; Figure 3e
    - quote:: "Front and back grooming account for only 18% and 9% as much variance per unit time as running in the neural activity of cells with *τ* &lt; 4s (Fig. 3e, Fig. S3)."
    - about:: [[ongoing brain activity]]
- Of the neurons with a short time constant and a regression weight above 0.02 during running, 59% had equally large weights during flailing. ^c18
    - kind:: measurement
    - where:: Results, "Brainwide neural activity correlates with vigorous but not subdued behaviors"; Figure 3g-h
    - quote:: "59% of neurons with regression weights &gt; 0.02 and *τ &lt;* 4s during running had equally large regression weights during flailing (Fig. 3g, h)."
    - about:: [[ongoing brain activity]]
    - conditions:: 10 flies imaged with and without the treadmill.
- Per unit time, flailing accounts for more variance in neural activity than running does: 218% for cells with a time constant over 4 s and 262% over 20 s. ^c19
    - kind:: measurement
    - where:: Results, "Brainwide neural activity correlates with vigorous but not subdued behaviors"; Figure 3e
    - quote:: "flailing accounts for more variance per unit time than running (218% and 262% for *τ* &gt; 4s and *τ* &gt; 20s, respectively. Figure 3e)"
    - about:: [[ongoing brain activity]]
    - note:: The text reads "for τ > 4s and τ > 20s" while the cells counted in the Figure 3e legend are "large τ" and "small τ" cells; as printed.
- Brainwide activity goes with behaviours that engage all limbs (running, flailing) and not with those that engage few (grooming); the authors read it as vigour or arousal and not as the kind of locomotion. ^c20
    - kind:: interpretation
    - where:: Results, "Brainwide neural activity correlates with vigorous but not subdued behaviors"
    - quote:: "This suggests that global activity does not encode the precise modality of locomotion but rather may encode locomotive vigor or arousal more generally."
    - quote:: "Collectively, our results suggest that vigorous behaviors activate global representations, whereas more subdued behaviors such as grooming do not."
    - about:: [[ongoing brain activity]]
- After the activity explained by behaviour is subtracted, the activity left over is of about the same size as the behaviour-related part: behaviour explains a mean r² of 0.39. ^c21
    - kind:: measurement
    - where:: Results, "Residual neural activity reveals ensembles of neurons with correlated activity"
    - quote:: "On average, the fraction of variance explained by behavior (mean *r*<sup>2</sup> = 0.39) is similar in magnitude to that of the residual dynamics (1−*r*<sup>2</sup>)."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Every neuron of every fly showed significant structure in its residual activity at all lags from about 1 second to about 1 minute. ^c22
    - kind:: observation
    - where:: Results, "Residual neural activity reveals ensembles of neurons with correlated activity"; Methods, "Significance of residual dynamics"
    - quote:: "with all neurons exhibiting significant residual dynamics across timescales, from seconds to minutes (*p* &lt; 1e-10, Ljung-Box test. See Methods)"
    - quote:: "Every lag and every cell from every fly yielded a p-value lower than 10<sup>−10</sup>."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Autocorrelation of a slow nuclear calcium signal; a nuclear reporter smooths, so some of this may come from the reporter.
- The residual activity is high dimensional: 41.5 ± 4.6 PCA modes could be told from noise, though the first 10 modes explain 62% of the residual variance and each later mode no more than 2%. ^c23
    - kind:: measurement
    - where:: Results, "Residual neural activity reveals ensembles of neurons with correlated activity"; Figure 4c-d
    - quote:: "On average, the first 10 modes explain 62% of the residual variance, and subsequent modes each account for no more than 2% of the variance (Fig. 4c)."
    - quote:: "many modes can be distinguished from noise (41.5 ± 4.6 modes, Fig. 4d, Methods)"
    - about:: [[ongoing brain activity]]
    - note:: 18 flies; about 1400 cells each.
- The principal modes of the residual activity are sparse, involving as few as 4 neurons; the first two involve on average 18 neurons (1.3%), and the leading modes are sparser than the later ones. ^c24
    - kind:: measurement
    - where:: Results, "Residual neural activity reveals ensembles of neurons with correlated activity"; Figure 4e-f
    - quote:: "These PCA modes are very sparse, in some cases involving as few as 4 neurons (Fig. 4e, Methods)."
    - quote:: "The average sparseness of the first two modes is 1.3%, meaning that a typical mode involves 18 neurons (Fig. 4f)."
    - quote:: "Counterintuitively, dominant modes are sparser than less dominant modes (Fig. 4f)."
    - about:: [[ongoing brain activity]]
- Small groups of bilaterally symmetric neurons dominate the largest modes, similar across flies, and the cells of a mode lie closer together than by chance. ^c25
    - kind:: observation
    - where:: Results, "Residual neural activity reveals ensembles of neurons with correlated activity"; Figure 4g-j
    - quote:: "small groups of bilaterally symmetric neurons dominate the largest PCA modes (Fig. 4g–i)"
    - quote:: "Across all flies, modes were more spatially organized than expected by chance (Fig. 4j)."
    - about:: [[ongoing brain activity]]
- Transitions from quiescence to running were on average preceded by a slight rise in residual neural activity, and no subpopulation of neurons reliably signalled a state transition. ^c26
    - kind:: observation
    - where:: Results, "Residual neural activity reveals ensembles of neurons with correlated activity"; Figure S4
    - quote:: "On average, transitions from quiescence to running were preceded by a slight increase in residual neural activity (Fig. S4)."
    - quote:: "we did not find evidence for a subpopulation of neurons that reliably encode state transitions; any neuron is equally likely to exhibit a large response during the transition from one behavior bout to another (Fig. S4)"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- The residual activity of a quiescent fly is as complex as that of a running fly: its dimensionality is 37.9 ± 6.1 modes in the quiescent state and 20.5 ± 2.0 in the running state. ^c27
    - kind:: measurement
    - where:: Results, "Residual activity is similar in running and quiescent states"; Figure 5c
    - quote:: "The dimensionality of these two subspaces is qualitatively similar, but on average the quiescent state is higher dimensional (37.9 ± 6.1) than the running state (20.5 ± 2.0, Fig. 5c)."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: A quiescent fly is not a silent brain in this recording: it has high-dimensional residual dynamics, though it is not shown here that these are spikes.
- PCA modes of the residual activity found in the quiescent state explain about 75% as much variance in the running state, and the other way round, so the two states share a subspace. ^c28
    - kind:: measurement
    - where:: Results, "Residual activity is similar in running and quiescent states"; Figure 5d
    - quote:: "PCA modes defined by activity during the quiescent state explain approximately 75% as much variance in the running state, and PCA modes of the running state explain 75% of the quiescent state (Fig. 5d)."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Pairwise correlations between the residual activity of cells are similar in the quiescent and running states, with no large outliers. ^c29
    - kind:: observation
    - where:: Results, "Residual activity is similar in running and quiescent states"; Figure 5g-h
    - quote:: "These correlations are similar with no large outliers (Fig. 5g, h)."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - conditions:: 10 flies.
- The authors conclude that the residual dynamics are largely independent of behavioural state: local activity is laid over a global state and is not strongly state dependent. ^c30
    - kind:: interpretation
    - where:: Results, "Residual activity is similar in running and quiescent states"; Discussion
    - quote:: "Thus, behavioral state and residual dynamics appear remarkably independent (Fig. 5a, model 3)."
    - quote:: "Thus, local computations appear to be superimposed upon a global behavioral state but not strongly state-dependent."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Hierarchical clustering of the residual activity found significant clusters of many sizes, one holding over half of all neurons and many holding only two neurons. ^c31
    - kind:: observation
    - where:: Results, "Cluster analysis reveals spatially segregated groups of neurons with correlated activity"; Figure 6a-b, 6e
    - quote:: "We observed significant clusters of many sizes, including one cluster comprised of more than half of all neurons but also many clusters comprised of only two neurons (Fig. 6a–b)."
    - about:: [[ongoing brain activity]]
- Neurons in a cluster defined by residual dynamics had running correlations and behavioural time constants distributed like those of all cells. ^c32
    - kind:: observation
    - where:: Results, "Cluster analysis reveals spatially segregated groups of neurons with correlated activity"; Figure 6f, S6
    - quote:: "As a population, cells within a cluster exhibit a distribution of behavioral time constants and correlations indistinguishable from the distributions across all cells (Fig. 6f, S6)."
    - about:: [[ongoing brain activity]]
- The oviDN egg-laying command neurons showed little activity in quiescent flies and reliably higher activity in bouts of running, and no egg laying was seen. ^c33
    - kind:: observation
    - where:: Results, "Egg-laying command neurons correlate with running"; Discussion; Figure 7b
    - quote:: "oviDN neurons exhibited little activity while flies were in the quiescent state. Neural activity was reliably higher during bouts of running (Fig. 7b)"
    - quote:: "Indeed, we find that egg-laying command neurons<sup>[7]</sup> increase their activity during running without eliciting egg-laying."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - conditions:: Two of the three oviDN neurons per hemisphere (split-GAL4 oviDN-SS1); 7 flies on the ball.
    - note:: A neuron whose drive starts a behaviour is active in running without starting it; the authors conclude downstream circuits "must therefore be gated by behavioral state" ([[Schaffer 2023#^c35]]).
- Many Dilp and Dh44 neurons of the pars intercerebralis showed an inverse relationship with running. ^c34
    - kind:: observation
    - where:: Results, "Genetically defined subpopulations of PI neurons are inversely correlated with running"; Figure 7d-f
    - quote:: "many Dilp and Dh44 neurons showed an inverse relationship with running (Fig. 7d–f)."
    - about:: [[ongoing brain activity]]
    - conditions:: 57 Dilp neurons in 7 flies and 20 Dh44 neurons in 5 flies with a behaviour time constant under 60 s (57 of 77 and 20 of 24).
- Because most neurons, including those of circuits for specific behaviours, are active in running, the authors conclude that downstream circuits must be gated by the fly's behavioural state. ^c35
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Downstream circuits must therefore be gated by behavioral state."
    - about:: [[ongoing brain activity]]
    - note:: Bears on any model in which the drive of a command neuron is enough to start its behaviour.
- The authors name three possible sources of the brainwide state: widespread neuromodulation, the recurrent connectivity of the fly nervous system, and diffuse input from ventral nerve cord neurons; none was tested. ^c36
    - kind:: interpretation
    - where:: Discussion
    - quote:: "For example, global activity could arise from widespread neuromodulation. Alternatively, the recurrent connectivity of the fly nervous system could provide a pathway for this global activity."
    - quote:: "One of the most plausible sources is the extensive afferent input to the brain from the ventral nerve cord"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: If the connectome alone produced the state, a model built on it should show it; the article does not test this.

## Leads

- Neuropil-level imaging of the whole brain during running, which the authors say this study extends to single cells: refs 25, 26, 39 and 40 of the article's text, which by the reference list are Aimon et al. 2019 (PLoS Biol 17:e2006732), Mann et al. 2017 (Curr Biol 27:2389), Aimon et al. 2023 (eLife 12:e85202), and Brezovec et al. (bioRxiv 2022, 10.1101/2022.03.20.485047). The source's numbers are matched to the list by position; check them there.
- Coupling of brain activity, metabolism and behaviour: Mann et al. 2021, Nature 593:244 (ref 27 in the text).
- Ascending neurons that convey behavioural state to the brain: Chen et al. 2023, Nat Neurosci 26:682 (ref 63 in the text, cited for "subsets of these neurons have recently been shown to encode behavioral states"). The article's "~2500 neurons originating in the ventral nerve cord" is cited to its ref 52.
- oviDN egg-laying command neurons: Wang et al. 2020, Nature 579:101 (ref 7). Compare ref 57, a rise-to-threshold signal for a relative value deliberation (Vijayan et al., bioRxiv 2021, 10.1101/2021.09.23.461548), for oviDN activity with running.
- Small ensembles responsible for grooming: Hampel et al. 2015, eLife 4:e08758 and Seeds et al. 2014, eLife 3:e02951 (the article's refs 53 and 54).
- Behavioural-state modulation of sensory neurons by locomotion (refs 12, 14, 15 and others in the text; Maimon et al. 2010, Chiappe et al. 2010, Suver et al. 2012, Fujiwara et al. 2017).
- Not used: the supplementary file data/supplementary/41467_2023_41261_MOESM1_ESM.md (legends of Figures S1 to S7: grooming autocorrelation times 2 s and 3 s, Figure S4 transition slopes) and MOESM2 (peer-review file, which discusses what a nuclear calcium signal reports); the article's supplementary information has a cell-count estimate "from electron microscopy" that was not given.
- The article's data (NWB files, Figshare 10.6084/m9.figshare.23749074) were not looked at.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-023-41261-2
- By Europe PMC's record: The spatial and temporal structure of neural activity across the fly brain. *Nature communications*, 2023. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC10495430.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC10495430.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 26, of which displayed: 8
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 1
        -     ⊛
        - maths that does not parse as LaTeX: 0
    - `s41467-023-41261-2.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-023-41261-2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 43 files, 8.9 MB. 40 are images (the article's figures among them).
- The other files: `41467_2023_41261_MOESM1_ESM.pdf`, `41467_2023_41261_MOESM2_ESM.pdf`, `41467_2023_41261_MOESM3_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data availabilitySource data are provided with this paper. The datasets generated during the current study are publicly available in NWB format in a Figshare database at 10.6084/m9.figshare.23749074. An accompanying source data file is named “datasets_for_each_figure.xlsx”. Code availabilityData was collected using custom Matlab software (https://github.com/schafferEvan/VIP) interfacing with Andor acquisition system (andor.oxinst.com). Analyses were performed using custom Python and Matlab code that can be found in the following Github repositiories (package versions are specified in the respective requirements.txt files in each repository): Behavioral data processing: https://github.com/themattinthehatt/daart (DOI: 10.5281/zenodo.8277452), Neural data processing: https://github.com/schafferEvan/VIP (ref. 73, DOI: 10.5281/zenodo.8263548), Analysis: https://github.com/schafferEvan/flygenvectors (ref. 74, DOI: 10.5281/zenodo.8263524)."
- 10.6084/m9.figshare.23749074: figshare record 23749074: fetched into `data/figshare-23749074/`: 48 files, 3,916 MB, each with the record's md5
- https://github.com/schafferEvan/VIP: cloned into `repo/VIP/` at 931991acb2acec2f44c7719ea1095170edaddddb (2023-09-13), 28 MB, no licence file. Not run.
- https://github.com/themattinthehatt/daart: cloned into `repo/daart/` at 314f3abef292c6f3fc53521b57207ee486daf629 (2025-09-18), 29 MB, licence file `LICENSE`. Not run.
- https://github.com/schafferEvan/flygenvectors: cloned into `repo/flygenvectors/` at e5a0480e87c5c2703c0e3280e83fcb3c70100146 (2023-08-17), 291 MB, no licence file. Not run.
- 10.5281/zenodo.8277452: Zenodo record 8277452: fetched into `data/zenodo-8277452/`: 1 files, 7 MB, each with the record's md5
- 10.5281/zenodo.8263548: Zenodo record 8263548: fetched into `data/zenodo-8263548/`: 1 files, 15 MB, each with the record's md5
- 10.5281/zenodo.8263524: Zenodo record 8263524: fetched into `data/zenodo-8263524/`: 1 files, 142 MB, each with the record's md5

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2023_41261_MOESM1_ESM.pdf` → `41467_2023_41261_MOESM1_ESM.md` beside it: 10,782 characters from 7 pages.
- `data/supplementary/41467_2023_41261_MOESM2_ESM.pdf` → `41467_2023_41261_MOESM2_ESM.md` beside it: 53,271 characters from 20 pages.
- `data/supplementary/41467_2023_41261_MOESM3_ESM.pdf` → `41467_2023_41261_MOESM3_ESM.md` beside it: 0 characters.
