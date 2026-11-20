---
kind: source
key: aymanns-2022
title: "Descending neuron population dynamics during odor-evoked and spontaneous limb-dependent behaviors"
authors: Aymanns F, Chen C-L, Ramdya P
year: 2022
journal: eLife 11:e81527
doi: 10.7554/eLife.81527
stage: partial
text: paper/PMC9605690.md
conditions: Female D. melanogaster, 10 days after eclosion, starved overnight, raised at 25 °C (recording temperature not stated). Head-fixed on a spherical treadmill, thoracic cervical connective opened; two-photon imaging of GCaMP6s in the axons of descending neurons (DNs) from the brain, about 16 Hz, 5 animals.
read: 2026-11-20, for the model's footing; Abstract, Introduction, Results, Discussion and Materials and methods read; the decision letter and author response only searched; the supplementary checklist not read. From the publisher's XML.
---
Calcium imaging (GCaMP6s, two-photon) of 75 to 95 regions of interest, taken to be descending-neuron axons, in the cervical connective of tethered flies that walked, rested and groomed on a ball, with humid air, apple cider vinegar or methyl salicylate blown at them. Behaviour was classified from 3D joint angles; each ROI's fluorescence was regressed on the classified behaviour, on turning and speed, and on odour. It is a measure of which descending neurons are more active with which behaviour, not of firing rates or voltages.

## Conditions

- Animal: female *D. melanogaster*, raised at 25 °C and 50% humidity on a 12 hr light-dark cycle; 10 days after eclosion; starved overnight. Recording temperature: not stated.
- Genotype: GCaMP6s and tdTomato restricted to the brain by `otd-nls:FLPo; R57C10-GAL4, tub>GAL80>`. The line has no expression in the subesophageal zone, so descending neurons from there (at least 41) are not recorded.
- Preparation: thoracic dissection with an implant; the fly walks on a spherical treadmill; coronal (x-z) two-photon imaging of the thoracic cervical connective, so that only DN axons are seen. Frame rate about 16 Hz. At least five 9 min trials of each fly, odour stimuli alternating with humidified air.
- Numbers: 5 animals in the population data (75 to 95 ROIs each); a ROI may be one large axon or several small ones. Animals with fewer than 75 ROIs or with irregular behaviour were left out.
- The signal is a change in fluorescence of a calcium indicator with a decay time of about 1 s, so it does not give firing rates, spike times or voltages, and neither the rate at rest nor the level of activity can be read from it in spikes a second. Behaviours were classified by a network trained on the fly's joint angles (100 frames a second) with hand labels and heuristics, including a hysteresis of 50 frames.
- "Resting" is the label given to frames not walking and with motion energy below 0.3 (heuristic label, Methods).
- A limit of the whole method, as the authors state: neural data at about 16 Hz cannot follow leg movements of up to 20 Hz.

## Claims

- Over the recordings, the tethered flies spent most of their time alternating between resting, walking and head grooming, and little in front leg rubbing or in movements of the posterior limbs and abdomen. ^c01
    - kind:: observation
    - where:: Results, "Recording descending neuron population activity in tethered, behaving Drosophila"; Figure 1—figure supplement 1h
    - quote:: "Animals predominantly alternated between resting, walking, and head grooming with little time spent front leg rubbing or moving their posterior limbs and abdomen"
    - about:: [[spontaneous behaviour]]
    - note:: Tethered, starved, on a ball, with odours presented part of the time. No fractions of time are given in the text.
    - bears-on:: [[Q016 resting state|Q016]]
- Flies were more likely to walk after resting or after posterior movements, and often rubbed the front legs after head grooming. ^c02
    - kind:: observation
    - where:: Results, "Recording descending neuron population activity in tethered, behaving Drosophila"; Figure 1—figure supplement 1i
    - quote:: "flies were more likely to walk after resting or generating posterior movements"
    - quote:: "Flies also frequently performed front leg rubbing after head grooming"
    - about:: [[spontaneous behaviour]]
- An attractive odour (apple cider vinegar) decreased resting and increased walking in the tethered flies. ^c03
    - kind:: observation
    - where:: Results, "Descending neurons are active during behaviors irrespective of olfactory context"; Figure 4—figure supplement 1a
    - quote:: "an attractive odor, ACV, decreases resting and increases walking"
    - about:: [[spontaneous behaviour]]
    - note:: The text gives the effect with no numbers.
- About 60% of the recorded descending neurons encode walking: their fluorescence is best explained by a regressor for walking. ^c04
    - kind:: measurement
    - where:: Results, "Encoding of behavior in descending neuron populations"; Figure 2c
    - quote:: "The largest fraction (~60%) of DNs encode walking."
    - about:: [[ongoing brain activity]]
    - note:: "Encode" means that one neuron's fluorescence, regressed alone on a binary behaviour regressor convolved with a calcium response function, gives the largest cross-validated R2 for that behaviour among the behaviours, and R2 is at least 5%. Five animals. Brain-only DNs; those of the subesophageal zone are missing.
    - bears-on:: [[Q016 resting state|Q016]]
- About 15% of the recorded descending neurons encode head grooming, the second largest group. ^c05
    - kind:: measurement
    - where:: Results, "Encoding of behavior in descending neuron populations"; Figure 2c
    - quote:: "The second largest group of DNs encode head grooming (~15%)."
    - about:: [[ongoing brain activity]]
- Only a very small fraction of the recorded descending neurons encode resting, and none encode front leg rubbing or posterior movements. ^c06
    - kind:: measurement
    - where:: Results, "Encoding of behavior in descending neuron populations"; Figure 2c
    - quote:: "Only a very small fraction of DNs encode resting and no neurons encode front leg rubbing or posterior movements"
    - about:: [[ongoing brain activity]]
    - note:: The authors say that posterior movements were very infrequent and front leg rubbing brief, which weakens the analysis for those two.
    - bears-on:: [[Q016 resting state|Q016]]
- Some descending neurons whose fluorescence is best explained by resting lie medially, near the giant fibres, and at the lateral edges of the cervical connective. ^c07
    - kind:: anatomy
    - where:: Results, "The spatial organization of descending neuron encoding"; Figure 2e
    - quote:: "These were located medially, close to the giant fibers, as well as in the lateral extremities of the connective"
    - about:: [[ongoing brain activity]]
    - note:: The authors call finding rest-encoding neurons at all "surprising". Behaviour-triggered averages show rest-encoding neurons in less consistent places from animal to animal than the walking and head-grooming ones.
- Rest-encoding descending neurons may suppress other behaviours, or may drive the tonic muscle tone that holds a posture. ^c08
    - kind:: interpretation
    - where:: Results, "The spatial organization of descending neuron encoding"
    - quote:: "We speculate that rest-encoding DNs may suppress other behaviors or could actively drive the tonic muscle tone required to maintain a natural posture."
    - about:: [[tonic inhibition]], [[ongoing brain activity]]
    - note:: A speculation; nothing in the recordings tests it.
    - bears-on:: [[Q016 resting state|Q016]]
- No recorded descending neuron was found active in more than one behaviour, and none only at transitions between behaviours. ^c09
    - kind:: observation
    - where:: Discussion
    - quote:: "We also did not identify neurons that are active during multiple behaviors."
    - quote:: "we did not observe any DNs that are only active during transitions between multiple behaviors"
    - about:: [[ongoing brain activity]]
    - note:: The authors add that the signal-to-noise and time resolution of the imaging may not be enough to find transition neurons, and that a ROI may hold several neurons with similar encoding.
- Walk-encoding descending neurons lie throughout the dorsal cervical connective, and head-groom-encoding ones mostly in the ventral connective, two pairs of them being the most consistent across animals. ^c10
    - kind:: anatomy
    - where:: Results, "The spatial organization of descending neuron encoding"; Figure 2e, g
    - quote:: "We found that DNs encoding walking are spread throughout the dorsal connective"
    - quote:: "head groom-encoding DNs are predominantly in the ventral connective"
    - about:: [[ongoing brain activity]]
- Joint angles improve the prediction of descending-neuron activity only marginally beyond what classified behaviours give. ^c11
    - kind:: observation
    - where:: Results, "Encoding of behavior in descending neuron populations"; Figure 2—figure supplement 3
    - quote:: "joint angles can only very marginally improve the prediction of neural activity beyond simply using behavior regressors"
    - about:: [[ongoing brain activity]]
    - note:: The statement is about how the descending population's activity is organised (by behaviour, not by limb kinematics), at the 16 Hz of the imaging.
- During walking the first two principal components of the time derivative of the descending-neuron activity explain upwards of 60% of its variance, and population activity in individual walking bouts moves mainly along two directions. ^c12
    - kind:: measurement
    - where:: Results, "Descending neuron population dynamics suggest more nuanced feature encoding"; Figure 2j, k
    - quote:: "We found that the first two PCs can explain upwards of 60% of the variance in DN population activity during walking"
    - quote:: "they move primarily along two directions"
    - about:: [[ongoing brain activity]]
    - note:: The PCA is of the derivative of fluorescence (total-variation regularised), as in a study of C. elegans.
- Activity in the same principal-component space during rest just before the fly starts to walk moves along the same two directions, more clearly than during walking. ^c13
    - kind:: observation
    - where:: Results, "Descending neuron population dynamics suggest more nuanced feature encoding"; Figure 2l
    - quote:: "These directions are even more clear for resting data (embedded within the same PC space) just before the fly began to walk"
    - about:: [[ongoing brain activity]]
    - note:: The components were fitted on walking data only; resting data were embedded without refitting.
- Turning is explained by descending-neuron activity better than walking speed: about 60% of the variance in turning and about 30% of that in walking speed, using walking epochs only. ^c14
    - kind:: measurement
    - where:: Results, "Descending neurons that encode walking include spatially segregated turn-encoding clusters"; Figure 3b
    - quote:: "neural activity can uniquely explain turning to a greater extent (~60%) than it can explain walking speed (~30%)"
    - about:: [[ongoing brain activity]]
    - note:: Unique explained variance of a ridge regression on all neurons of one animal. Speed is the pitch of the treadmill. The authors caution that the speed range was small because flies accelerate quickly from rest to walking and back, which may hide speed encoding.
- Turn-encoding descending neurons are found on both sides of the cervical connective with a clear ipsilateral enrichment, and those that encode walking speed are spread evenly across it. ^c15
    - kind:: observation
    - where:: Results, "Descending neurons that encode walking include spatially segregated turn-encoding clusters"; Figure 3g to j
    - quote:: "We found both ipsi- and contralateral turn-encoding DNs on both sides of the connective"
    - quote:: "DNs encoding walking speed were more homogeneously distributed across the connective with no clear spatial enrichment"
    - about:: [[ongoing brain activity]]
- Flies accelerate rapidly from resting to walking and from walking to resting. ^c16
    - kind:: observation
    - where:: Discussion
    - quote:: "flies accelerate rapidly from resting to walking and vice versa"
    - about:: [[spontaneous behaviour]]
    - note:: In tethered flies on a ball.
- Largely the same descending neurons predict walking and head grooming whichever odour, or humidified air, the fly is given; only four of the recorded neurons differ significantly. ^c17
    - kind:: observation
    - where:: Results, "Descending neurons are active during behaviors irrespective of olfactory context"; Figure 4—figure supplement 2
    - quote:: "largely the same DNs were highly predictive of walking"
    - quote:: "Of these four DNs with different recruitment, three achieve significance because they have only a few values distinct from zero in a single trial."
    - about:: [[ongoing brain activity]]
- A few descending neurons have activity that an odour explains uniquely, beyond the behaviour: their fluorescence peaks coincided with methyl salicylate or with apple cider vinegar, and the two odours were not encoded by the same neurons within an animal. ^c18
    - kind:: observation
    - where:: Results, "Descending neurons exhibit raw odor encoding"; Figure 4b to d
    - quote:: "the activity of a few DNs could be uniquely explained by each of the odors"
    - quote:: "there appears to be no overlap between the DNs encoding MSC or ACV within individual animals"
    - about:: [[ongoing brain activity]]
- Most recorded descending neurons encode walking and fewer are active in head grooming, which the authors take to mean that the brain regulates locomotion more tightly than it does grooming. ^c19
    - kind:: interpretation
    - where:: Discussion
    - quote:: "The encoding—and presumptive control—of walking by large numbers of DNs supports the notion that the brain tightly regulates locomotion."
    - about:: [[ongoing brain activity]]
    - note:: Walking is encoded by more neurons than head grooming in a driver line that lacks the subesophageal zone; the authors expect the dichotomy to become less pronounced with those neurons added.

## Leads

- Brain-wide activity during walking but not during other behaviours, in Aimon S et al. 2019 (Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior, PLOS Biology 17:e2006732, doi 10.1371/journal.pbio.2006732), Schaffer et al. 2021 and Brezovec LE et al. 2022 (bioRxiv, doi 10.1101/2022.03.20.485047). Cited in the Discussion.
- Headless flies perform spontaneous grooming: Harris et al. 2015, cited in the Discussion.
- Ascending neurons also encode walking: Chen CL 2022 (Ascending neurons convey behavioral state to integrative sensory and action selection centers in the brain, bioRxiv, doi 10.1101/2022.02.09.479566) and Fujiwara et al. 2022 (Neuron 110:2124, doi 10.1016/j.neuron.2022.04.008).
- Optogenetic activation of most DNs drives only small changes in behaviour: Cande 2018 (eLife 7:e34275, doi 10.7554/eLife.34275).
- Calcium-indicator kinetics (GCaMP6s decay about 1 s): Chen TW et al. 2013 (Nature 499:295, doi 10.1038/nature12354).
- Recorded as electrophysiology, spike timing in a descending neuron (giant fibre): von Reyn et al. 2014 (Nature Neuroscience 17:962, doi 10.1038/nn.3741).
- The data (Harvard Dataverse, `https://dataverse.harvard.edu/dataverse/DNs`) and code were not read for this matter; the supplementary file `data/supplementary/elife-81527-mdarchecklist1.md` is a reporting checklist and was not read.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.81527
- By Europe PMC's record: Descending neuron population dynamics during odor-evoked and spontaneous limb-dependent behaviors. *eLife*, 2022. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC9605690.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC9605690.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 118, of which displayed: 4
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 10
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `elife-81527-v1.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/81527/elife-81527-v1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 41 files, 109.9 MB. 30 are images (the article's figures among them).
- The other files: `elife-81527-mdarchecklist1.pdf`, `elife-81527-video1-pmcvs_normal.mp4`, `elife-81527-video1.mp4`, `elife-81527-video2-pmcvs_normal.mp4`, `elife-81527-video2.mp4`, `elife-81527-video3-pmcvs_normal.mp4`, `elife-81527-video3.mp4`, `elife-81527-video4-pmcvs_normal.mp4`, `elife-81527-video4.mp4`, `elife-81527-video5-pmcvs_normal.mp4`, `elife-81527-video5.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at: https://dataverse.harvard.edu/dataverse/DNs. Analysis code is available at: https://github.com/NeLy-EPFL/DN_population_analysis (copy archived at swh:1:rev:7c5527dae0d6ff760ddda657d3194cc19ccda3eb).The following datasets were generated: Aymanns F, Chen C-L, Ramdya P. 2022. R65D11 two-photon recording data. Harvard Dataverse. Aymanns F, Chen C-L, Ramdya P. 2022. Brain_only_GAL4_population_data. Harvard Dataverse. Aymanns F, Chen C-L, Ramdya P. 2022. Confocal images. Harvard Dataverse. Data Availability StatementData are available at: https://dataverse.harvard.edu/dataverse/DNs. Analysis code is available at: https://github.com/NeLy-EPFL/DN_population_analysis (copy archived at swh:1:rev:7c5527dae0d6ff760ddda657d3194cc19ccda3eb).The following datasets were generated: Aymanns F, Chen C-L, Ramdya P. 2022. R65D11 two-photon recording data. Harvard Dataverse. Aymanns F, Chen C-L, Ramdya P. 2022. Brain_only_GAL4_population_data. Harvard Dataverse. Aymanns F, Chen C-L, Ramdya P. 2022. Confocal images. Harvard Dataverse."
- https://dataverse.harvard.edu/dataverse/DNs: named in the statement; not fetched.
- https://github.com/NeLy-EPFL/DN_population_analysis: cloned into `repo/DN_population_analysis/` at 2374d51722612d3250b1ac81feeedd65e13ab330 (2022-10-27), 11 MB, licence file `LICENSE`. Not run.
- https://archive.softwareheritage.org/swh:1:dir:33d032994f25ca9d123a8fd6828b3df0bcc2cfe6;origin=https://github.com/NeLy-EPFL/DN_population_analysis;visit=swh:1:snp:d78df23a50263dccb50c686dbe7bdaff200548dd;anchor=swh:1:rev:7c5527dae0d6ff760ddda657d3194cc19ccda3eb: cloned into `repo/DN_population_analysis/` at 2374d51722612d3250b1ac81feeedd65e13ab330 (2022-10-27), 11 MB, licence file `LICENSE`. Not run.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-81527-mdarchecklist1.pdf` → `elife-81527-mdarchecklist1.md` beside it: 19,420 characters from 6 pages.
