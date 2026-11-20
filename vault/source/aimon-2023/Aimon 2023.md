---
kind: source
key: aimon-2023
title: "Global change in brain state during spontaneous and forced walk in Drosophila"
authors: Aimon S, Cheng KY, Gjorgjieva J, Grunwald Kadow IC
year: 2023
journal: eLife 12:e85202
doi: 10.7554/eLife.85202
stage: partial
text: paper/PMC10168698.md
conditions: Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.
read: 2026-11-20, for the model's footing; the abstract, introduction, results, discussion and methods of the transcription (from the publisher's XML); Tables 1 and 2 and the figure legends. The supplementary file was not read; no figure was looked at.
---
Fast light field imaging of the whole brain of head-fixed adult flies that walk, groom or flail on a ball, or are made to walk on a treadmill. Calcium signal of each brain region, and of components found by PCA/ICA, is regressed on walk and turn. Pan-neuronal lines and lines for acetylcholine, GABA, glutamate, dopamine, octopamine and serotonin neurons are compared, and spontaneous walk with forced walk and with walk after the connection between brain and nerve cord is cut.

## Conditions

- Animal: *Drosophila melanogaster*, female, 1 to 4 days old, raised at 25 °C. Strain background not stated. 84 flies in all; 58 for spontaneous walk and turn (of several genotypes), 26 for forced walk and turn.
- Most flies were starved 24 or 48 h with water only; wings clipped at least a day before. Experiments in the evening peak of activity (ZT0 or ZT11); the room was heated to about 28 °C.
- Preparation: head fixed to a holder, the posterior head capsule opened, saline bathing the brain (103 mM NaCl, 3 mM KCl, 5 mM TES), legs free.
- Measure: GCaMP (6s, 6m, 6f, 7s, 7f; also synaptically tethered sytGCaMP6) expressed with Gal4 lines (nsyb, GMR57C10, Cha, Vglut, Gad1, TH, DDC, Tdc2, Trh), imaged by light field microscopy at 2 to 98 Hz; this is calcium in neuropil, at about 5 µm, a proxy of activity. The authors say GCaMP dynamics and signal-to-noise "rarely permitted us to resolve single action potentials". Activity averaged over a neuropil region can hide different patterns of single neurons (their limits section).
- Behaviour: walk, flail and groom from the optic flow of the ball or of the legs; turning from rotation of the ball (0.4 to 2 rad/s). Forced walk on a motor-driven rod at 1.5 to 6 mm/s, forced turn at 0.3 to 2 rad/s. Substrate: air-supported ball (33 experiments) or Styrofoam ball (54).
- Walk is a regressor in a linear fit of each region's change in fluorescence; the regressor is convolved with the GCaMP impulse response. R-squared is the share of variance explained; the coefficient has the sign and strength. The statement of what a coefficient or R-squared is of is in each claim.
- Flies with no spontaneous activity detected, or with front legs not touching the substrate, were counted as low quality.
- Spontaneous behaviour is that of a head-fixed fly on a ball; what a free fly does with its time is not measured.

## Claims

- The activity of the whole brain rises strongly during bouts of walking compared with resting or grooming. ^c01
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1B, C
    - quote:: "We observed a strong increase in neuronal activity across the brain during bouts of walking compared to during resting or grooming"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: Calcium in neuropil, pan-neuronal, head-fixed fly on a ball.
    - bears-on:: [[Q016 resting state|Q016]]
- The first principal component of whole-brain activity is strongly correlated with walk, in experiments in which the fly both walked and rested. ^c02
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1D
    - quote:: "the first principal component (PC1) of the whole brain activity data was strongly correlated to walk"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Walking explains about 20% of the variance of regional activity across the experiments (median R-squared 0.194), so most of the variance is not explained by walk. ^c03
    - kind:: measurement
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1E
    - quote:: "using walking behavior we were able to explain ~20% of all variances observed in the experiments (*R*<sup>2</sup> median = 0.194"
    - about:: [[ongoing brain activity]]
    - note:: R-squared of a linear fit of each region's change in fluorescence on the walk regressor, regions pooled, pan-neuronal GCaMP. Limited by the calcium reporter's speed and noise.
    - bears-on:: [[Q016 resting state|Q016]]
- Every brain region was significantly positively correlated with walking. ^c04
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1E, G, H
    - quote:: "all brain regions were significantly positively correlated with walking"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Grooming raised activity only in ventral regions (AMMC, GNG, IPS, IVLP and SAD), not across the brain. ^c05
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1 figure supplement 1F, H
    - quote:: "only the ventral regions (AMMC, GNG, IPS, IVLP, and SAD"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- Flailing the legs in the air, with no substrate, raised activity in many regions but less consistently than walking. ^c06
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1E, G
    - quote:: "Flailing represents an intermediate state with many brain regions activated but less consistently as compared to walk"
    - about:: [[ongoing brain activity]]
- The rise in activity follows movement bouts closely in time, which the authors take to rule out slow arousal as its cause. ^c07
    - kind:: interpretation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1B, C
    - quote:: "Neuronal activation followed movement bouts at high temporal precision (limited by the temporal resolution of the calcium reporter) inconsistent with activity generated by slower general arousal such as wake and sleep"
    - about:: [[ongoing brain activity]]
    - note:: Sleep itself was not recorded.
- The global activity correlates with walk itself and not with its start or its end. ^c08
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1F
    - quote:: "the global activity correlated primarily with walk and not with the start or end of walk"
    - about:: [[ongoing brain activity]]
- With the eyes painted over, the global activity pattern during walk was still similar, so vision contributes at best little to it. ^c09
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1 figure supplement 1B
    - quote:: "we still observed a similar, global activity pattern indicating that visual input is at best a minor contributor to our observed wide brain activity"
    - about:: [[ongoing brain activity]]
    - note:: Five flies with the eyes covered and five with them free; R-squared difference p = 0.34 (figure legend).
- On an air-supported ball and on a Styrofoam ball the walk R-squared of global activity differed significantly, but its distribution over regions was alike. ^c10
    - kind:: observation
    - where:: Results, "Whole brain imaging reveals broad activation during walk"; Figure 1 figure supplement 1I, J
    - quote:: "The comparison of the two datasets revealed a significant difference in *R*<sup>2</sup> for global brain activity"
    - quote:: "While the *R*<sup>2</sup> was globally different, distribution across brain regions was similar between the two substrate types (cosine similarity = 0.98"
    - about:: [[ongoing brain activity]]
    - note:: The authors suggest surface material or erratic movement of the air-supported ball.
- Lines for excitatory (cholinergic) and inhibitory (GABAergic) neurons both show an increase in global activity during walk. ^c11
    - kind:: observation
    - where:: Results, "Inhibitory and excitatory neurons, as well as aminergic neurons are recruited during walk"; Figure 2A, B
    - quote:: "we detected an increase in global brain activity for excitatory and inhibitory types of neurons"
    - about:: [[ongoing brain activity]], [[GABA]], [[acetylcholine]], [[tonic inhibition]]
    - note:: GCaMP6 in Gad1-Gal4, Vglut-Gal4 and Cha-Gal4 neurons, 5 flies each. Regional neuropil signal; a subset of neurons could dominate a region.
    - bears-on:: [[Q016 resting state|Q016]]
- Glutamatergic (Vglut-Gal4) neurons also increase in activity during walk, in all regions. ^c12
    - kind:: observation
    - where:: Results, "Inhibitory and excitatory neurons, as well as aminergic neurons are recruited during walk"; Figure 2
    - quote:: "All regions significantly responded to walk for all genotypes"
    - about:: [[ongoing brain activity]], [[glutamate]]
    - note:: Says nothing on whether glutamate excites or inhibits its targets: the signal is the sender's calcium.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- The maps of walk-related activity of cholinergic, glutamatergic and GABAergic neurons are very alike (cosine similarity 0.98 to 0.99). ^c13
    - kind:: measurement
    - where:: Results, "Inhibitory and excitatory neurons, as well as aminergic neurons are recruited during walk"; Figure 2
    - quote:: "(cosine similarity: Cha vs. Vglut: 0.98, Cha vs. Gad: 0.99, Vglut vs. Gad: 0.98)"
    - about:: [[ongoing brain activity]], [[GABA]], [[acetylcholine]], [[glutamate]]
    - note:: Cosine similarity of the regional coefficient maps, 5 flies per genotype.
- That inhibitory neurons are also broadly active during walk is, in the authors' words, inconsistent with a global disinhibition as the cause of the broad rise in activity. ^c14
    - kind:: interpretation
    - where:: Discussion, "Origin of broad activation during ongoing behavior"
    - quote:: "our data that inhibitory neurons are also broadly activated is inconsistent with the idea that broad brain activation arises due to a global disinhibition during periods of walking"
    - about:: [[tonic inhibition]], [[GABA]], [[ongoing brain activity]]
    - note:: The authors add that activity in a region could be dominated by a small subset of activated neurons among inhibited ones.
- Serotonergic (Trh-Gal4) neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic neurons. ^c15
    - kind:: observation
    - where:: Results, "Inhibitory and excitatory neurons, as well as aminergic neurons are recruited during walk"; Figure 3A
    - quote:: "were significantly less globally activated than dopaminergic"
    - about:: [[serotonin]], [[dopamine]], [[octopamine]], [[ongoing brain activity]]
    - note:: Bonferroni-adjusted p: TH vs Trh 0.032, Trh vs TDC 0.040, TH vs TDC not significant (Figure 3 legend). 9 (TH/DDC), 7 (Tdc2) and 6 (Trh) flies.
- Maps of walk-related activity of the aminergic lines are distinctly patterned, unlike the pan-neuronal and the GABA, glutamate and acetylcholine lines. ^c16
    - kind:: measurement
    - where:: Results, "Inhibitory and excitatory neurons, as well as aminergic neurons are recruited during walk"; Figure 3B, C
    - quote:: "(cosine similarity: TH-DDC vs. Trh: 0.69, Tdc vs. Trh: 0.69, Tdc vs. TH-DDC: 0.93"
    - about:: [[dopamine]], [[serotonin]], [[octopamine]], [[ongoing brain activity]]
- The strongest correlation of serotonergic neurons with walk is negative and lies in the anterior ventrolateral protocerebrum (AVLP): these neurons are inhibited during walk. ^c17
    - kind:: observation
    - where:: Results, "Inhibitory and excitatory neurons, as well as aminergic neurons are recruited during walk"; Figure 3B, E, F
    - quote:: "the strongest correlation for serotoninergic neurons was negative and mapped to the anterior ventrolateral protocerebrum (AVLP) region"
    - about:: [[serotonin]], [[ongoing brain activity]]
- Some serotonergic neurons are activated during walk, so serotonin neurons are not uniform in how they respond. ^c18
    - kind:: observation
    - where:: Discussion, "Walk elicits differential activities in neuromodulatory neurons"
    - quote:: "we also found some serotoninergic neurons activated during walk"
    - about:: [[serotonin]], [[ongoing brain activity]]
- Almost every functional component found by PCA/ICA from the activity matches an anatomical structure without subdivision or blurring of its boundaries. ^c19
    - kind:: observation
    - where:: Results, "Unsupervised method extracts functional maps matching anatomical structures"
    - quote:: "almost all functional components derived from recorded neuronal activity matches anatomical structures without further subdivisions or blurring of anatomical boundaries"
    - about:: [[ongoing brain activity]]
    - note:: The one exception is the AVLP, which the functional data split into subregions.
- The authors read this as activity being more homogeneous within a brain region than between neighbouring regions. ^c20
    - kind:: interpretation
    - where:: Results, "Unsupervised method extracts functional maps matching anatomical structures"
    - quote:: "This suggests that the activity within brain regions was more homogenous as compared to the activity in neighboring regions."
    - about:: [[ongoing brain activity]]
- A component in the AVLP, named AVLPshell and found mostly with Trh-Gal4, is negatively correlated with walk. ^c21
    - kind:: observation
    - where:: Results, "Unsupervised method extracts functional maps matching anatomical structures"; Figure 4B
    - quote:: "was negatively correlated (i.e., inhibited) with walk"
    - about:: [[serotonin]], [[ongoing brain activity]]
    - note:: Most components with a significant R-squared were positively correlated with walk (same section).
- The AVLPshell component falls clearly in activity as soon as the fly starts to walk, while the anterior and medial AVLP components rise. ^c22
    - kind:: observation
    - where:: Results, "Brain dynamics at transitions between rest and walk"; Figure 6
    - quote:: "the AVLP component that resembled the shape of a shell (AVLPshell) displayed a very clear decrease in neuronal activity as soon as the fly started to walk"
    - about:: [[serotonin]], [[ongoing brain activity]]
- Some components rose significantly before walk onset: regions around the oesophagus (posterior slope IPS-Y and SPS), the dopaminergic M-Omega component and the WED-DA-like component. ^c23
    - kind:: observation
    - where:: Results, "Brain dynamics at transitions between rest and walk"; Figure 6
    - quote:: "In particular, we found that regions around the esophagus, such as the posterior slope (IPS-Y, SPS) and the dopaminergic M-Omega component (corresponding to two posterior neuropil regions), as well as the WED-DA-like component showed activity that began to increase significantly before walk onset"
    - about:: [[ongoing brain activity]], [[dopamine]], [[spontaneous behaviour]]
    - note:: Datasets recorded at 30 Hz or faster, 30 flies; timing error up to 30 ms between behaviour and brain.
- Most central complex components were activated at walk onset and not before. ^c24
    - kind:: observation
    - where:: Results, "Brain dynamics at transitions between rest and walk"; Figure 6
    - quote:: "Most components that mapped to the CX (comprising the protocerebral bridge (PB), fan-shaped body (FB), ellipsoid body (EB), and noduli (NO)) were activated at walk onset but not before"
    - about:: [[ongoing brain activity]]
- Some dopaminergic neurons (WE-DA, the M-Omega pattern, MB gamma 1 to 3) are activated hundreds of milliseconds before walk onset in some trials. ^c25
    - kind:: observation
    - where:: Discussion, "Walk elicits differential activities in neuromodulatory neurons"; Figure 6
    - quote:: "some dopaminergic neurons are activated hundreds of milliseconds before the onset of walk in some trials"
    - about:: [[dopamine]], [[ongoing brain activity]], [[spontaneous behaviour]]
- The rise in whole-brain activity is elicited at walk onset and maintained afterwards. ^c26
    - kind:: interpretation
    - where:: Discussion, "Role of broad activation during ongoing behavior"; Figure 6
    - quote:: "Our data indicate that the increase whole brain activity is elicited at walk onset and maintained afterwards"
    - about:: [[ongoing brain activity]]
- Activity in the posterior-slope components that began before walk was delayed in forced walk and began only once the fly moved. ^c27
    - kind:: observation
    - where:: Discussion, "Origin of broad activation during ongoing behavior"; Figure 7G
    - quote:: "This activity was delayed in forced walk and started only when the fly had started to move."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: The authors suggest a role in initiating walk, or preparatory movements not scored as walk.
- When a fly is forced to walk on a treadmill, brain-wide activity rises across regions as in spontaneous walk (cosine similarity of the maps 0.993 for R-squared, 0.985 for the coefficients). ^c28
    - kind:: measurement
    - where:: Results, "Forced walk recapitulates most activity while forced turning reveals differences"; Figure 7C, D
    - quote:: "forced walk induced a change in brain state, with brain-wide activity increases across regions"
    - quote:: "cosine similarity: 0.993 for *R*<sup>2</sup> and 0.985 for the coefficients"
    - about:: [[ongoing brain activity]]
    - note:: Forced walk at 1.5 to 6 mm/s with a motor turned on and off; 26 flies.
- In flies with the connection between brain and nerve cord cut, forced walking on the treadmill went with hardly any activity in the brain. ^c29
    - kind:: observation
    - where:: Results, "Forced walk recapitulates most activity while forced turning reveals differences"; Figure 7D
    - quote:: "flies with a surgically severed connection between the brain and VNC walked on the treadmill while showing hardly any activity in the brain"
    - about:: [[ongoing brain activity]]
    - note:: These flies did not walk spontaneously (Video 8 legend).
- Forced turns gave different activity signatures from spontaneous turns; some components changed sign (IPS-Y). ^c30
    - kind:: observation
    - where:: Results, "Forced walk recapitulates most activity while forced turning reveals differences"; Figure 7F
    - quote:: "forced turns elicited different activity signatures from spontaneous turns"
    - quote:: "We found that some components switched sign (i.e., IPS-Y)"
    - about:: [[ongoing brain activity]]
- Synaptically tethered GCaMP shows walk-related activity very strong in the GNG, AMMC and AVLP, regions that receive input from the ventral nerve cord. ^c31
    - kind:: observation
    - where:: Results, "Forced walk recapitulates most activity while forced turning reveals differences"; Figure 7A
    - quote:: "Compared to cellular-GCaMP, sytGCaMP activity was very strong in the GNG, AMMC, and AVLP"
    - about:: [[ongoing brain activity]]
- The authors propose that walk activates the brain by sending movement and proprioceptive information to regions such as the GNG, from where it spreads to all regions and neuron classes. ^c32
    - kind:: interpretation
    - where:: Discussion
    - quote:: "we propose that locomotion activates the brain by sending movement and proprioceptive information to specific regions (e.g., GNG) from where it activates all brain regions and neuron classes"
    - about:: [[ongoing brain activity]]
    - note:: Rests on timing and on the similarity of forced and spontaneous walk; imaging of silenced or activated proprioceptive or ascending neurons is named as the test still to do.
- The global rise in activity is not larger in forced than in spontaneous walk, so it is not generally an error between predicted and actual feedback. ^c33
    - kind:: interpretation
    - where:: Discussion, "Role of broad activation during ongoing behavior"
    - quote:: "Since the overall increase in brain activity is not larger during forced walk as compared to spontaneous walk, our data also suggest that global brain activity does not generally represent a mismatch, or error signal"
    - about:: [[ongoing brain activity]]
- Some components have an R-squared indistinguishable from zero, taken to be ongoing activity not related to walk or not captured by a linear fit with a binary walk regressor. ^c34
    - kind:: interpretation
    - where:: Discussion, "Advantages and limitations of the method"
    - quote:: "others had an *R*<sup>2</sup> indistinguishable from zero thus likely representing ongoing activity unrelated to walk"
    - about:: [[ongoing brain activity]]
    - note:: What this activity is was not examined.
    - bears-on:: [[Q016 resting state|Q016]]

## Leads

- Aimon et al. 2019, "Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior", PLOS Biology 17:e2006732, doi 10.1371/journal.pbio.2006732: the earlier whole-brain walk and rest imaging; behaviour-related activity in most regions, independent of vision or smell.
- Schaffer et al. 2021 and Mann et al. 2021 (reference list of the article): whole-brain imaging of behaviour-related activity; Schaffer et al. is also cited for ongoing activity unrelated to walk.
- Chen et al. 2023 and Tsubouchi et al. 2017 (reference list): ascending neurons that carry behavioural state and leg movement from the nerve cord to the AVLP and GNG.
- Siju et al. 2020; Zolin et al. 2021; Cohn et al. 2015: dopaminergic neurons of the mushroom body active in walk.
- Fisher et al. 2022: dopaminergic ellipsoid body neurons and walk, with a timing said to agree with Figure 6.
- Benjamin et al. 2010: the idea of global disinhibition during locomotion, which [[Aimon 2023#^c14]] cuts against.
- Supplementary file 1 (`data/elife-85202-supp1-v2.md`, components and candidate neurons) and the Dryad time series (`data/dryad-3bk3j9kpb/`) were not read for this matter; the Dryad data would give the regional traces.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.7554/eLife.85202
- Directory: paper/
    - `PMC10168698.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC10168698.md`: **the transcription to read**, made from that XML with `uv run transcribe jats` (six inline formulas; the legends of the figures and of their supplements; four tables). No pictures. Made again on 2026-11-17: the first conversion had passed over the eight figure supplements, which in eLife's files stand inside their parent figure; the tool now sets them after it and reports any caption that does not come through. Nothing else in the file changed.
    - `global-change-in-brain-state-…-drosophila.pdf`: the journal's PDF, version 2 (33 pages), from https://cdn.elifesciences.org/articles/85202/elife-85202-v2.pdf. For the figures. Of 334 sentences of the first transcription (the one without the figure supplements), 299 are in the PDF's text letter for letter; the difference was not looked into.

### Data

#### Supplementary file

- `data/elife-85202-supp1-v2.docx`: Supplementary file 1, "Description of components and putative underlying neurons", from the journal's file server.

#### Time series of regional activity (Dryad)

- Link: https://doi.org/10.5061/dryad.3bk3j9kpb (CC0; five files, 963 MB: `Additional_data.zip` 599 MB, `Walk_anatomical_regions.zip` 176 MB, `Walk_components.zip` 187 MB, `GoodICsdf.pkl`, `README.md`)
- Fetched by the user in a browser, 2026-11-17 (Dryad's API answers "Unauthorized, must have current bearer token" to a plain fetch, and the site's own download goes through a browser's check; no account is needed in a browser), and unpacked.
- Directory: data/dryad-3bk3j9kpb/ (1.5 GB unpacked; the three zips themselves were not kept, so no checksum was compared):
    - `Walk_anatomical_regions/`: 314 files (313 `.npy`, one `.txt`), the ΔF/F time series by brain region with the walk and turn regressors, by the dataset's README the data of Figs. 1 to 3;
    - `Walk_components/`: 260 `.npy` files, the time series of the PCA/ICA components (Figs. 4 to 7);
    - `Additional_data/`: 771 files (706 `.mat`, 63 `.npy`, one `.nii`, one `.png`) in four folders, which the README calls less well curated;
    - `GoodICsdf.pkl`, the table of component identities, and the dataset's own `README.md`.
- The files are named "GAL4 line _ GCaMP version _ frame rate _ experiment ID". None was opened. `GoodICsdf.pkl` is a pickled pandas table: it is not to be opened with `pickle.load` or `pandas.read_pickle` as it is, since both run code from the file; the `.npy` files are to be loaded with `allow_pickle=False`.
- The paper says the original recordings are tens of terabytes and are had by asking the authors.

### Repos

- https://github.com/sophie63/Aimon2022, commit 944c8367d5eed1a4ef477c702e31f31997762d34 (2023-04-26): repo/Aimon2022/ (544 MB). The analysis notebooks and the small processed tables behind the figures. No licence file.
- https://github.com/sophie63/FlyLFM, commit bd25fcf49cab49a668227d2619ca4c85d23e4301 (2023-04-26): repo/FlyLFM/ (3.6 GB). The light-field imaging pipeline. BSD-2-Clause.
- None of the code was run. `.pkl` and `.npy` files there are not to be opened with a loader that runs code from the file.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/elife-85202-supp1-v2.docx` → `elife-85202-supp1-v2.md` beside it: 37,999 characters.
