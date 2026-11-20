---
kind: source
key: aimon-2019
title: "Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior"
authors: Aimon S, Katsuki T, Jia T, Grosenick L, Broxton M, Deisseroth K, Sejnowski TJ, Greenspan RJ
year: 2019
journal: PLoS Biology 17(2):e2006732
doi: 10.1371/journal.pbio.2006732
stage: partial
text: paper/PMC6395010.md
conditions: Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.
read: 2026-11-20, for the model's footing; the abstract, Results, Discussion, Methods and the supporting-information legends; from the publisher's XML. The supplementary figures and movies themselves were not seen.
---
Near-whole-brain fluorescence (calcium, GCaMP6; voltage, ArcLight) recorded at high speed in head-fixed adult flies on a ball, at rest, walking, grooming, and when puffed with odour or flashed with light. Activity is compared between behaviours voxel by voxel, and unmixed by PCA and ICA into components that match brain regions.

## Conditions

- Animal: adult *Drosophila melanogaster*, GAL4/UAS lines (nsyb-Gal4 pan-neuronal, Cha-Gal4, TH-Gal4, DDC-Gal4, GMR57C10-Gal4; a *norpA* mutant for one control). Sex and age: not stated. Reared at 25 °C on a 24 hour light/dark cycle.
- Preparation: chilled on ice about 1 minute, head glued, tilted 45 degrees or more about the transverse axis, cuticle at the back of the head removed, bathed in saline; eyes, antennae and legs kept intact. Head, proboscis and thorax immobilised; legs, abdomen and, a little, wings free. Walking on an air-supported ball (or a small ball held). Temperature at the microscope: not stated.
- Imaging: upright epifluorescence microscope with a microlens array; 20x 1.0 NA (or 40x 0.8 NA) objective; 490 nm excitation, up to 4 mW at the sample (20x); GCaMP6 up to 100 Hz, ArcLight up to 200 Hz. Excitation light reaches the eyes by scatter. About one continuous minute a recording; the first 5 seconds were often discarded.
- Numbers of flies: from 4 to 12 by analysis (N = 6 for the walking correlation; N = 12 GCaMP6 and N = 6 ArcLight recordings for component counts). Behaviour was scored by hand and by the ball's optic flow.
- What is measured is fluorescence (ΔF/F), with a probe rise time of about 0.1 to 0.15 s; spikes and voltages are not resolved. Components are mixtures of neurites, not neurons, except where the authors say a type is likely.

## Claims

- The whole brain was more active when the fly walked than when it rested or groomed, in head-fixed flies on a ball. ^c01
    - kind:: observation
    - where:: Results, "Global activity during response to stimuli and behavior"; Fig 2A
    - quote:: "Most strikingly, the brain was more active on a global scale when the fly walked than when it rested or groomed"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Fluorescence of a pan-neuronal calcium probe, not firing rate.
- Average ΔF/F over the near-whole brain was correlated with walking: R² of 0.37, standard deviation 0.19, across 6 flies. ^c02
    - kind:: measurement
    - where:: Results, "Global activity during response to stimuli and behavior"
    - quote:: "R<sup>2</sup> = 0.37 +/− 0.19, average +/− STD, *N* = 6"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- A visually impaired *norpA* mutant also showed a global rise during walking against rest, so the rise was not due to optic flow from the ball. ^c03
    - kind:: observation
    - where:: Results, "Global activity during response to stimuli and behavior"; S5A Fig, S4 Movie
    - quote:: "we repeated the experiment with a visually impaired *norpA* mutant fly and again found a global increase during walking in comparison with rest"
    - about:: [[ongoing brain activity]]
- During grooming, activity rose only locally, in the saddle, wedge and antennal mechanosensory and motor center, in four of five flies. ^c04
    - kind:: observation
    - where:: Results, "Global activity during response to stimuli and behavior"
    - quote:: "we found only local activation in the region of the saddle, wedge, and antennal mechanosensory and motor center (in four out of five flies) during grooming"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- GCaMP6f in cholinergic neurons (Cha-Gal4) also showed a global rise with walking, with R² of 0.49 for average ΔF/F against walking. ^c05
    - kind:: measurement
    - where:: Results, "Global activity during response to stimuli and behavior"; S5A Fig
    - quote:: "We also found a global increase when GCaMP6f was expressed in cholinergic neurons"
    - quote:: "R<sup>2</sup> = 0.49 for the correlation of average ΔF/F with walk"
    - about:: [[ongoing brain activity]], [[acetylcholine]]
    - note:: The number of flies for the 0.49 is not given in the text.
- In dopamine neurons (TH-Gal4) activity rose strongly over a large part of the brain, tightly locked with walking. ^c06
    - kind:: observation
    - where:: Results, "Global activity during response to stimuli and behavior"; Fig 2A, Fig 6A
    - quote:: "we observed a strong large-scale increase of activity tightly locked with walking"
    - quote:: "most components were tightly correlated with the fly walking"
    - about:: [[ongoing brain activity]], [[dopamine]]
- Dopamine neurons showed surprisingly little activity while the fly rested or groomed, apart from the mushroom body area. ^c07
    - kind:: observation
    - where:: Results, "Global activity during response to stimuli and behavior"; Discussion
    - quote:: "We also found surprisingly little activity during resting or grooming, apart from the mushroom body area."
    - quote:: "most dopamine neurons had low activity during resting or grooming but that many of these neurons, distributed over the whole brain, were strongly active during walking"
    - about:: [[ongoing brain activity]], [[dopamine]], [[tonic inhibition]]
    - note:: Filed also under tonic inhibition only because it is a class that is quiet at rest; the source says nothing of inhibition.
- With a driver for both dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4) the walking-locked rise was also seen, along with more background activity unrelated to behaviour. ^c08
    - kind:: observation
    - where:: Results, "Global activity during response to stimuli and behavior"; S7 Movie
    - quote:: "we also observed more background activity unrelated to behavior"
    - about:: [[ongoing brain activity]], [[dopamine]], [[serotonin]]
- The global increase with walking may be mediated by neuromodulators. ^c09
    - kind:: interpretation
    - where:: Discussion
    - quote:: "The global activation during walking could be mediated by neuromodulators"
    - about:: [[ongoing brain activity]], [[dopamine]]
- Regions in the lateral protocerebrum, posterior slope, antennal mechanosensory and motor center, saddle and protocerebral bridge were strongly active when the fly walked. ^c10
    - kind:: observation
    - where:: Results, "Extracted sources' time series…"; S17 Fig
    - quote:: "regions in the lateral protocerebrum, the posterior slope, the antennal mechanosensory and motor center (AMMC), the saddle, and the protocerebral bridge were strongly active when the fly walked"
    - about:: [[ongoing brain activity]]
- Some walking-related components correlated with turning left or right: Pearson's R of 0.63 (SD 0.16, 12 components) and 0.59 (SD 0.20, 8 components). ^c11
    - kind:: measurement
    - where:: Results, "Extracted sources' time series…"; Fig 5
    - quote:: "Pearson’s R = 0.63 ± 0.16, mean ± SD, *N* = 12 cyan or yellow components, and Pearson’s R = 0.59 ± 0.20, mean ± SD, *N* = 8 blue or red components"
    - about:: [[ongoing brain activity]], [[turning]]
- Of two components correlated with turning toward one side, the V-shaped one led the other: the peak of the cross-correlation was at 68 ms for GCaMP6F (SEM 11 ms, 6 pairs), and about 80 ms with a Cha-Gal4 driver. ^c12
    - kind:: measurement
    - where:: Results, "Extracted sources' time series…"; S18 Fig
    - quote:: "the peak of the cross-correlation function was at 68 ms for GCaMP6F (SEM = 11 ms, *N* = 6 pairs of components)"
    - quote:: "average cross-correlation peak time was 80 ms"
    - about:: [[turning]], [[ongoing brain activity]]
    - note:: Of the order of the probe's own rise time (about 0.15 s), so a lag in the fluorescence, not a synaptic delay.
- Components likely from antennal lobe projection neurons were spontaneously active with no odour, and some became more active with odour. ^c13
    - kind:: observation
    - where:: Results, "Extracted sources' time series…"; S14C, S16A Figs
    - quote:: "Components likely representing the activity of antennal projection neurons were spontaneously active in the absence of odor, but some of them became more active when the odor was presented"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
- In ArcLight (voltage) recordings, components in a nodulus and the contralateral part of the protocerebral bridge switched slowly and spontaneously between up and down levels of activity. They were found in all flies examined, with the fly not walking, and not in GFP controls. ^c14
    - kind:: observation
    - where:: Results, "Components from pan-neuronal voltage recordings"; Fig 8, S24 Fig
    - quote:: "slow, spontaneous switches between the up and down levels of activity for components in a nodulus and contralateral part of the protocerebral bridge"
    - quote:: "We detected these components in all flies examined"
    - quote:: "Note that the flies were not walking in those experiments."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Other spontaneous patterns in ArcLight recordings were oscillations in the antennal lobe and lateral horn and fast, ongoing activity in the ellipsoid body and protocerebral bridge. The authors say the conditions and consistency of these patterns still need work. ^c15
    - kind:: observation
    - where:: Results, "Components from pan-neuronal voltage recordings"; S25 Fig
    - quote:: "Other patterns of spontaneous activity included oscillations in the antennal lobe and lateral horn and fast, ongoing activity in the ellipsoid body and the protocerebral bridge"
    - quote:: "More work is necessary to establish the conditions and consistency of these patterns of activity."
    - about:: [[ongoing brain activity]]
- In one experiment the slow antennal lobe and lateral horn oscillations peaked at 1.6 Hz in the power spectrum. The cumulative power reached 80% at 3.6 Hz for those components and at 8.6 Hz for components with faster ongoing activity (protocerebral bridge, ellipsoid body). ^c16
    - kind:: measurement
    - where:: Supporting information, S25 Fig legend
    - quote:: "peak frequency of the average power spectrum smoothed over 50 points is 1.6 Hz"
    - quote:: "The cumulative power spectrum reaches 80% at 3.6 Hz for those components but only at 8.6 Hz for components with faster ongoing activity"
    - about:: [[ongoing brain activity]]
    - note:: Fluorescence of ArcLight, so filtered by the probe's response (about 0.1 s). The legend does not say how many flies; the main text calls S25 "an experiment".
- Single-trial time series were good enough to show graded potentials (optic lobe components, with light onset and offset) and spike-like signals possibly of several action potentials (antennal lobe, mushroom body, lateral horn; spontaneous activity and odour responses). ^c17
    - kind:: observation
    - where:: Results, "Components from pan-neuronal voltage recordings"
    - quote:: "graded potentials (e.g., components in the optic lobe in response to the onset and/or offset of flashes of light) and spike-like signals, possibly containing several action potentials"
    - about:: [[graded transmission]], [[ongoing brain activity]]
    - note:: By the probe, at the level of a component, not of an identified cell.
- Spike-like signals were particularly clear with the more restricted driver for dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4). ^c18
    - kind:: observation
    - where:: Results, "Components from pan-neuronal voltage recordings"; S26 Fig
    - quote:: "Spike-like signals were particularly clear in a more restricted driver for dopamine and serotonin neurons"
    - about:: [[ongoing brain activity]], [[dopamine]], [[serotonin]]
- The time response of the probes limits what fast activity can be seen: rise time to spike peak of about 0.15 s for GCaMP6f and about 0.1 s for ArcLight. ^c19
    - kind:: measurement
    - where:: Discussion, "Temporal resolution"
    - quote:: "rise time to spike peak of approximately 0.15 seconds for GCaMP6f and approximately 0.1 seconds for ArcLight in our hands"
    - about:: [[ongoing brain activity]]
    - note:: About the method, not the fly. It bounds every timing claim in this note.
- From pan-neuronal recordings an average of 174 activity-related components (SD 68, 12 flies) came out with GCaMP6 and 54 (SD 14, 6 flies) with ArcLight. ^c20
    - kind:: measurement
    - where:: Results, "Components from pan-neuronal voltage recordings"
    - quote:: "we extracted an average 174 (STD = 68, *N* = 12) activity-related components"
    - quote:: "54 (STD = 14, *N* = 6) from ArcLight recordings"
    - about:: [[ongoing brain activity]]
    - note:: A count of unmixed components, not of neurons. The authors attribute the lower ArcLight count to the probe's lower signal-to-noise ratio.
- At most several hundred activity-related components were recorded, far from all of the brain's roughly 10⁵ neurons. One reason the authors give is that some neurons might be silent and so invisible to an algorithm that looks for change in time. ^c21
    - kind:: interpretation
    - where:: Discussion, "Detection of neuropil regions and neurons"
    - quote:: "First, some neurons might be silent and thus undetectable by our algorithm, which is based on temporal changes."
    - about:: [[ongoing brain activity]]
    - note:: One of three reasons given (the others: poor signal-to-noise, and several neurons in one component). Not tested.
- After removing activity below 10 Hz, all seven GCaMP6f data sets kept some activity-related components, and four of seven ArcLight flies had at least one. ^c22
    - kind:: observation
    - where:: Results, "Comparison of light field imaging to other techniques…"; S28 Fig
    - quote:: "All GCaMP6f data sets (*N* = 7) maintained some activity-related components"
    - quote:: "four out of seven flies had at least one activity-related component"
    - about:: [[ongoing brain activity]]
    - note:: The authors subtracted data smoothed over 100 ms.
- The excitation light reaches the eyes by scatter, and activity rises in the first seconds of each recording. The first 5 seconds were often discarded. ^c23
    - kind:: observation
    - where:: Methods, "Fly rearing and preparation for imaging", "Analysis"
    - quote:: "the light scattered by the brain can still activate the eye’s receptors for blue light, as the transient activity in the first few seconds of each experiment demonstrates"
    - about:: [[ongoing brain activity]]
    - note:: A limit on what "rest" means in this preparation: the brain is lit throughout.
- Sudden discharges in medulla columns projecting to lobula layers, and large oscillating waves propagating onto the medulla and along the lobula, were seen. The authors say these are likely due to the excitation light but could be intrinsic. ^c24
    - kind:: observation
    - where:: Methods, "Fly rearing and preparation for imaging"; Fig 7
    - quote:: "First, we observed sudden discharges in medulla columns projecting to lobula layers"
    - quote:: "we observed large oscillating waves propagating onto the medulla and along the lobula"
    - quote:: "likely due to the excitation light (in particular when the ommatidia were not completely protected by the black tape) but that could also be intrinsic activity"
    - about:: [[ongoing brain activity]]
- Flies expressing ArcLight pan-neuronally were usually less active after dissection than before. ^c25
    - kind:: observation
    - where:: Discussion, "Effect of the preparation on the state of the fly"
    - quote:: "flies expressing ArcLight pan-neuronally were usually less active after dissection than they were before"
    - about:: [[spontaneous behaviour]]
- In the head-fixed preparation the fly seemed to alternate between grooming and walking as free flies do, though it sometimes pushed the ball away or touched the holder. ^c26
    - kind:: observation
    - where:: Discussion, "Effect of the preparation on the state of the fly"
    - quote:: "We observed a seemingly natural behavior in this configuration (with alternations between grooming and walking as free flies do)"
    - quote:: "we sometimes found the fly displaying unnatural behaviors, such as pushing the ball away"
    - about:: [[spontaneous behaviour]]
    - note:: No durations or rates of behaviours are given in the text.
- The widespread pattern during walking suggests that coordination between different brain areas is involved. ^c27
    - kind:: interpretation
    - where:: Discussion, "Conclusion"
    - quote:: "the widespread activity patterns observed here during walking suggest that coordination between different brain areas is involved"
    - about:: [[ongoing brain activity]]

## Leads

- Kazama H, Wilson RI. Origins of correlated activity in an olfactory circuit. Nat Neurosci 2009;12:1136-1144, doi 10.1038/nn.2376: cited for antennal projection neurons being spontaneously active (reference 22).
- Wilson RI. Early olfactory processing in Drosophila: mechanisms and principles. Annu Rev Neurosci 2013;36:217-241, doi 10.1146/annurev-neuro-062111-150533 (reference 21): physiology of the olfactory responses.
- Mann K, Gallen CL, Clandinin TR. Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila. Curr Biol 2017;27:2389-2396, doi 10.1016/j.cub.2017.06.076: two-photon whole-brain imaging at 1 Hz in the absence of stimuli or behaviour (reference 26); the authors reran their pipeline on its data (S27 Fig).
- Robie AA et al. Mapping the Neural Substrates of Behavior. Cell 2017;170:393-406, doi 10.1016/j.cell.2017.06.032: optogenetic manipulation of many regions altered walking, only the saddle altered grooming (reference 29).
- Chiappe ME et al. Walking modulates speed sensitivity in Drosophila motion vision. Curr Biol 2010;20:1470-1475, doi 10.1016/j.cub.2010.06.072: walking changes gain (reference 30).
- Namiki S et al. Information flow through neural circuits for pheromone orientation. Nat Commun 2014;5:5919, doi 10.1038/ncomms6919: flip-flop pattern in moth lateral accessory lobe neurons (reference 33).
- Gouwens NW, Wilson RI. Signal propagation in Drosophila central neurons. J Neurosci 2009;29:6239-6249, doi 10.1523/JNEUROSCI.0764-09.2009: cell-body patch recordings may not represent activity in the processes (reference 37).
- Supplementary figures S5, S8, S9, S17, S22, S24, S25 and S28 (per-fly maps, per-region numbers, power spectra) and S1 Data hold the values behind these claims; not read here.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pbio.2006732
- By Europe PMC's record: Fast near-whole-brain imaging in adult Drosophila during responses to stimuli and behavior. *PLoS biology*, 2019. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6395010.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6395010.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `journal.pbio.2006732-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/plosbiology/article/file?id=10.1371/journal.pbio.2006732&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 54 files, 332.9 MB. 45 are images (the article's figures among them).
- The other files: `pbio.2006732.s001.avi`, `pbio.2006732.s002.avi`, `pbio.2006732.s003.avi`, `pbio.2006732.s004.avi`, `pbio.2006732.s005.avi`, `pbio.2006732.s006.avi`, `pbio.2006732.s007.avi`, `pbio.2006732.s037.xlsx`, `pbio.2006732.s038.stl`.

### Data and code

- The article's own statement, as the file has it: "Code availabilityThe MATLAB and Python code for preprocessing, PCA/ICA, and sorting of the components is available at https://github.com/sophie63/FlyLFM. Data AvailabilityReconstructed volumes, preprocessed data, and behavioral movies are available from the CRCNS database (accession number http://dx.doi.org/10.6080/K01J97ZN). Data Availability StatementReconstructed volumes, preprocessed data, and behavioral movies are available from the CRCNS database (accession number http://dx.doi.org/10.6080/K01J97ZN)."
- https://github.com/sophie63/FlyLFM: cloned into `repo/FlyLFM/` at bd25fcf49cab49a668227d2619ca4c85d23e4301 (2023-04-26), 2,252 MB, licence file `LICENSE`. Not run.
