---
kind: source
key: brezovec-2024
title: "Mapping the neural dynamics of locomotion across the Drosophila brain"
authors: Brezovec BE, Berger AB, Hao YA, Chen F, Druckmann S, Clandinin TR
year: 2024
journal: Current Biology 34:710-726
doi: 10.1016/j.cub.2023.12.063
stage: partial
text: paper/mapping-the-neural-dynamics-of-locomotion-across-the-drosophila-brain.md
conditions: Female D. melanogaster, 3-4 days after eclosion, pan-neuronal GCaMP6f, head-fixed on an air-suspended ball in darkness, posterior head cuticle removed, saline at 30 °C, whole-brain two-photon volumes at 1.8 Hz for 30 min, 9 flies; calcium signal, not voltage.
read: 2026-11-20, for the model's footing; the summary, Results, Discussion and STAR Methods of the article, and the supplementary legends in data/document-s1.md for context; from a PDF, numbers looked at on the page (pages 4 and 8).
---
Whole-brain calcium imaging of head-fixed flies walking on a ball, correlated voxel by voxel with forward and rotational velocity, with the timing of the correlations in each brain region. The signals were then registered to the hemibrain connectome to name candidate neurons for the maps.

It reports a calcium indicator's signal and the fly's walking, not spikes or voltages. It says what fraction of the brain's volume changes with walking and when, and nothing of rates, electrical constants or synaptic strength.

## Conditions

- Animal: *Drosophila melanogaster*, genotype w+/w+;UAS-myr::tdTomato/UAS-GCaMP6f;nSyb-Gal4/+; females 3-4 days after eclosion, housed with males (so mated), 25 °C, 12/12 h light/dark, molasses medium.
- Preparation: head-fixed, posterior head cuticle opened, fat and trachea removed, carbogen-bubbled saline heated to 30 °C perfused over the brain.
- Apparatus: resonant-scanning two-photon (Bruker Ultima IV), 920 nm, volume rate 1.8 Hz, voxels 2.6 × 2.6 × 5 μm (256 × 128 × 49), 30 min a fly; fly walking on a 9 mm air-suspended foam ball, tracked at 50 Hz with FicTrac, ball velocity smoothed with a Savitzky-Golay filter (500 ms window, order 3).
- Fly in darkness; no stimulus stated. 9 flies.
- The signal is GCaMP6f ΔF/F, high-pass filtered (Gaussian, 2 min sigma) and Z-scored per voxel; GCaMP6f's kinetics were modelled as ΔF/F = (1-e-t/4)*(-e-t/8) (the printed formula gives no unit for t), and deconvolved from the cross-correlation filters.
- Limit stated by the authors: GCaMP6f favours depolarising signals, so fast hyperpolarising signals would not be seen; faster timescales such as single steps would likely be missed.
- Voxels hold neurites of about 10 neurons each, so no signal is assigned to one neuron.
- Correlation is not activity level: every claim below is a correlation of calcium signal with walking velocity.

## Claims

- Head-fixed flies in darkness started walking bouts of their own accord, with periods of quiescence and grooming lasting tens of seconds between them. ^c01
    - kind:: observation
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"; Figure S1
    - quote:: "In darkness, tethered flies naturally initiate walking bouts, which include changes in angular velocity and forward velocity, and are interspersed between periods of quiescence and grooming (lasting tens of seconds)"
    - about:: [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: No fraction of time spent walking, still or grooming is given in the text.
- Neural activity that correlated with at least one of forward, left-turning or right-turning velocity was found in 39% of the brain's volume. ^c02
    - kind:: measurement
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"; Figure 1D
    - quote:: "with 39% of the brain volume correlating with at least one of the three behavioral variables"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Calcium signal in 9 walking, head-fixed flies; a correlation with velocity, so not the fraction of brain that is active.
- Voxels that correlated only with forward velocity filled 15% of the brain volume. ^c03
    - kind:: measurement
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"
    - quote:: "consisted of voxels that correlated only to VF (15% brain volume)"
    - about:: [[ongoing brain activity]]
- Voxels that correlated with forward velocity and with other variables filled 20% of the brain volume. ^c04
    - kind:: measurement
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"
    - quote:: "as well as voxels that correlated with multiple variables (20% brain volume)"
    - about:: [[ongoing brain activity]]
- Voxels that correlated with turning also correlated with forward velocity in 20% of the brain volume, and with turning alone in 4%. ^c05
    - kind:: measurement
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"
    - quote:: "Most voxels that correlated with VR or VL also correlated with VF (20% brain volume), with relatively few correlating only with turning (4% brain volume)"
    - about:: [[ongoing brain activity]]
- Of the voxels that correlated with behaviour, 90% had a preference among the velocity components and 10% responded to all of them. ^c06
    - kind:: measurement
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"
    - quote:: "In all, 90% of brain voxels that correlated with behavior displayed a tuning"
    - quote:: "preference in velocity space, with only 10% of voxels responding indiscriminately to all velocity components"
    - about:: [[ongoing brain activity]]
- Turning correlated with activity on the side of the brain on the same side as the turn, with far fewer correlated voxels on the other side. ^c07
    - kind:: observation
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"
    - quote:: "with high levels of correlation on the side of the brain that is ipsilateral to the direction of the turn, with significantly fewer correlated voxels on the contralateral side"
    - about:: [[ongoing brain activity]]
- Almost every neuropil held signals correlated with walking, but how much of each velocity type it held differed greatly from region to region. ^c08
    - kind:: observation
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"; Figure S2
    - quote:: "Although almost all neuropils contained signals that were correlated with behavior, their velocity preferences were highly non-uniform across brain regions"
    - about:: [[ongoing brain activity]]
- Some regions with substantial innervation by descending neurons were not strongly correlated with walking. ^c09
    - kind:: observation
    - where:: Results, "Neural encoding of velocity space is widespread across the brain"
    - quote:: "other regions that also include significant DN innervation are not strongly correlated with walking"
    - about:: [[ongoing brain activity]]
    - note:: The authors suggest they serve other motor behaviours such as flying or grooming; not tested.
- Peak correlation between a region's signal and a change in walking came as early as about 300 ms before the change in behaviour in some neuropils and more than 1 s after it in others. ^c10
    - kind:: measurement
    - where:: Results, "The temporal relationship between neural activity and behavior varies across brain regions"; Figure 3
    - quote:: "the earliest peak correlations between neural activity and behavior emerged in specific neuropils approximately 300 ms before the change in behavior, with the latest peak correlations emerging more than 1 s after the change in behavior"
    - about:: [[ongoing brain activity]]
    - note:: Peak times of correlation filters, deconvolved for GCaMP6f kinetics, not first times of significance; the authors call this a conservative estimate.
- For forward velocity, the earliest peaks appeared together in the lateral horn, the superior intermediate protocerebrum, the mushroom body and the antennal lobe. ^c11
    - kind:: observation
    - where:: Results, "The temporal relationship between neural activity and behavior varies across brain regions"; Figure 3B
    - quote:: "the earliest peak correlations appeared simultaneously in the LH, the superior intermediate protocerebrum (SIP), the MB, and the AL"
    - about:: [[ongoing brain activity]]
- In the medulla, lobula and lobula plate, peak correlations with forward velocity came only after the change in velocity, in some cases lasting more than a second. ^c12
    - kind:: observation
    - where:: Results, "The temporal relationship between neural activity and behavior varies across brain regions"
    - quote:: "in sensory areas like the visual system, including the MED and the LO, as well as the lobula plate (LP), emerged only after the change in velocity, and persisted in some cases for more than a second"
    - about:: [[ongoing brain activity]]
- For angular velocity, the peak correlation came first in the hemisphere on the side of the turn in nearly all regions. ^c13
    - kind:: observation
    - where:: Results, "The temporal relationship between neural activity and behavior varies across brain regions"
    - quote:: "across nearly all brain regions, the time of peak correlation with angular velocity emerged first in the ipsilateral hemisphere relative to the contralateral hemisphere"
    - about:: [[ongoing brain activity]]
- Signals that came later than the behaviour had a broad temporal kernel and signals that came before it had a narrow one. ^c14
    - kind:: observation
    - where:: Results, "The temporal relationship between neural activity and behavior varies across brain regions"; Figure S3
    - quote:: "supervoxels that contain delayed information about behavior displayed a broad temporal kernel, whereas supervoxels that contain anticipatory information about behavior displayed narrow temporal kernels"
    - about:: [[ongoing brain activity]]
- Temporal gradients of correlation, taken to be wave-like sequences of change that spread across a region, were common across the brain. ^c15
    - kind:: interpretation
    - where:: Discussion, "Different locomotor movements engage distinct spatiotemporal neural networks"; Figure 7
    - quote:: "temporal gradients of correlation that presumably reflect wave-like sequences of changes in neural activity that propagate across specific regions are a common organizational principle in this system"
    - about:: [[ongoing brain activity]]
    - note:: Gradients of peak-correlation time were measured; waves of activity were not seen directly.
- Walking and not walking were told apart by a velocity threshold of 0.75 SD, which is 1.8 mm/s for forward velocity and 60°/s for rotation, and using it changed the filters little. ^c16
    - kind:: definition
    - where:: Results, "The temporal relationship between neural activity and behavior varies across brain regions"; Figure 5 legend
    - quote:: "thresholding behavior to 0.75 SD (1.8 mm/s for VF and 60°/s for VR) had little effect on the observed filters"
    - quote:: "we set a velocity threshold to approximate the speed at which a fly transitions between walking and not walking"
    - about:: [[spontaneous behaviour]]
    - note:: Speed of the ball under the fly, in a head-fixed fly.
- When the fly was below the walking threshold, the mean signals of all three regions picked out by the velocity maps correlated strongly with velocity. ^c17
    - kind:: observation
    - where:: Results, "Demixing the unique contribution of each velocity component to neural activity"; Figures 5B-5C, S5
    - quote:: "we found that all three regions were highly correlated when the fly was stopped (below the threshold)"
    - about:: [[ongoing brain activity]]
    - note:: The text gives no number; "stopped" means below the velocity threshold of ^c16.
- The authors read this as a widespread rise of neural activity at the start of movement. ^c18
    - kind:: interpretation
    - where:: Results, "Demixing the unique contribution of each velocity component to neural activity"
    - quote:: "strongly arguing for a widespread increase in neural activity associated with the initiation of movement"
    - about:: [[ongoing brain activity]]
    - qualifies:: [[Brezovec 2024#^c17]]
- Whether the fly was walking or stopped explained no voxel's activity that forward and turning velocities did not also explain. ^c19
    - kind:: observation
    - where:: Results, "Demixing the unique contribution of each velocity component to neural activity"; Figure 5A
    - quote:: "locomotor state was not encoded uniquely anywhere in the brain"
    - about:: [[ongoing brain activity]]
    - note:: From ridge-regression models of calcium signal from four behaviour variables; a linear model's result.
- The network picked out for forward velocity contained thirteen mushroom body output neurons, four dopaminergic neurons, five crepine, five SMP and three lateral horn neurons, and no descending neurons. ^c20
    - kind:: anatomy
    - where:: Results, "Identifying specific candidate neurons for circuit dissection"; Discussion
    - quote:: "The forward velocity network contained thirteen MBONs, four DANs, five crepine neurons (CRE), five SMP neurons, and three LH neurons"
    - quote:: "the forward velocity network contained no DNs"
    - about:: [[dopamine]]
    - note:: Candidates from overlap of connectome synapse positions with a behaviour map, not neurons recorded.
- The forward-velocity network included an octopaminergic neuron, OA-VPM3. ^c21
    - kind:: anatomy
    - where:: Results, "Identifying specific candidate neurons for circuit dissection"
    - quote:: "we identified an octopaminergic neuron, OA-VPM3, consistent with octopamine release during walking"
    - about:: [[octopamine]]
    - note:: The "consistent with" is the authors' reading; release was not measured.
- The forward-velocity network was enriched for mushroom body output and dopaminergic neurons of negative valence, which the authors take to reflect the state of the fly, motivated to escape. ^c22
    - kind:: interpretation
    - where:: Results, "Identifying specific candidate neurons for circuit dissection"; Discussion
    - quote:: "our network is enriched for aversive MBONs, presumably reflecting the state of the fly during imaging"
    - quote:: "suggesting that in the context of our experiments, the animals were motivated to escape"
    - about:: [[ongoing brain activity]]
- Connectivity between two regions of the connectome was defined as the number of pre-synapses of a neuron in one times its post-synapses in the other, summed over neurons and divided by the two regions' volumes. ^c23
    - kind:: definition
    - where:: STAR Methods, "Connectivity of functional regions"
    - quote:: "Here we defined connectivity as the number of pre-synapses in a given cluster, multiplied by the number of post-synapses in a second given cluster"
    - about:: [[synapse count]]
    - note:: Hemibrain clusters of about 1,000 μm³; a product of synapse counts, not a weight. The division by volume is stated in the Methods in a part of the text our quote does not span.
- Pairs of clusters 5 μm apart had an average normalised connection strength of 0.71 and pairs 100 μm apart 0.01. ^c24
    - kind:: measurement
    - where:: Results, "Registering functional signals to the connectome"; Figure S6
    - quote:: "voxels that were 5 μm apart displayed an average normalized connection strength of 0.71"
    - quote:: "whereas voxels that were 100 μm apart have an average normalized connection strength of 0.01"
    - about:: [[synapse count]]
    - note:: Unit as normalised by the authors; hemibrain, all voxels. Not about the fly's activity.

## Leads

- Whole-brain imaging of walking and state-dependent activity in adult flies, "recent work" (refs 32-36 as the article gives them) and ref 35 and 68, named as finding locomotor signals in about 40% of the brain: to be read there.
- Ref 79 (BIFROST and the Functional Drosophila Atlas), the registration used: to be read there.
- Refs 69, 72, 88: dopaminergic neurons and MBONs carry walking-related signals.
- Refs 62-64: efference-copy signals that hyperpolarise visual interneurons during locomotion.
- Ref 66: locomotion-evoked octopamine raises the gain of visual processing.
- Video S1 and Figure S1D-E (histograms of velocity and traces of ball movement for the nine flies) show what the flies did in 30 min; not given as numbers in the text.
- Figure S5 (the correlations below the movement threshold, by region); not in the text as numbers.
- The DANDI recording (data/dandi-000727/) holds the raw activity, which would give a resting-brain account directly; not analysed here.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cub.2023.12.063
- Directory: paper/
- Fetched by the user in a browser (the journal's site refuses a plain fetch; PMC holds the authors' manuscript, PMC13747254, not served as XML). 22 pages.
- The transcription was made with `uv run transcribe pdf` (five dashes put back). **The text this PDF carries misreads its symbol font**, as [[Liu 2022]]'s does, and 16 places were corrected from pictures of the pages:
    - a mu had come out as "m" and a multiplication sign as "3": the voxel is 2.6 × 2.6 × 5 μm (not "2.6 3 2.6 3 5 mm"), the anatomical scan 0.6 × 0.6 × 1 μm per voxel, and so "15 μm", "5 μm", "100 μm", "10μm";
    - a degree sign had come out as a character with no meaning: 60°/s (twice), 25 °C, 30 °C;
    - two powers of ten: 1x10^-4, 1x10^-8.
  Seen on the page: both voxel sizes (in the text and in the Methods), 5 μm and 100 μm apart, 10μm, 60°/s, 30 °C, 1x10^-8. Real millimetres were left: the walking threshold of 1.8 mm/s, the 9 mm ball, the 100 mm lens.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser.
- Directory: data/
    - `document-s1.pdf`: the supplemental figures and Table S1 (12 pages), with a transcription beside it. Table S1, the names and hemibrain body IDs of the neurons of the "turning" network (59) and the "forward" network (54), had come through with cells of neighbouring rows run together; it was rebuilt from the PDF's text, each entry put in its column by where it stands on the page, and holds the same 112 distinct IDs as before. On 2026-11-17 every row was compared by a program with the lines of the PDF's text: all 113 are there. Five names stand in the PDF's text without their underscore ("PS016R"); the page has it, as the table does (looked at).
    - `document-s2.pdf`: the article followed by the supplemental information (34 pages). Not transcribed again.

### Repos

- https://github.com/bellabrez/brezovec_topography, commit bc5b65c32721993e8133c6e28a05386052a37f3b (2023-08-16): repo/brezovec_topography/ (276 kB), cloned by the user. The paper's analysis code; no licence file. Not run.
- https://github.com/VirtualFlyBrain/DrosAdultHalfBRAINdomains, commit 116a2eef9988d3925b0f7dae9bc507c1d272b5f6 (2026-11-12): repo/DrosAdultHalfBRAINdomains/ (4.9 GB), cloned by the user. The neuropil atlas of Ito et al. that the paper names; CC BY 4.0.

### Data: DANDI dandiset 000727

- Link: https://doi.org/10.48324/dandi.000727/0.240106.0043 (CC BY 4.0; nine female flies, one NWB file each of about 67 GB, and a video of each; 609.6 GB in all)
- **Only part of each file was taken**, read over the network from DANDI's storage without fetching the rest:
    - `processing/behavior`: the ball tracker's traces (FicTrac; 90,000 samples a fly: position, heading, speed, rotation);
    - `processing/ophys/TwoPhotonSeriesFunctionalGreenProcessed`: the processed functional recording (3,384 volumes of 314 × 146 × 91 voxels, about 17.4 GB a fly), copied chunk by chunk as stored;
    - the `general` metadata.
- Not taken, about 50 GB a fly: the two anatomical scans (36 GB) and the raw functional recording in two channels (15 GB), which serve to redo the registration; and the videos.
- Directory: data/dandi-000727/, one file a fly, `sub-fly-<n>.h5` (HDF5 with the same internal paths as the NWB file, but not a complete NWB file).
- Status: see the list at the end of this file.

### Not fetched: the JRC2018 templates

- Link: https://www.janelia.org/open-science/jrc-2018-brain-templates (the files are on figshare)
- The paper names them as a resource. None is needed for a comparison by named brain region, which is what is planned; they would be needed to compare voxel by voxel. If that comes: the three central-brain templates, the Unisex-Female and Unisex-Male transforms (h5), and JRC2018 Male to FlyEM Male CNS (the same file as `transforms/MaleCNS_JRC2018M.h5` in the bucket `flyem-optic-lobe`, 16 GB).

### What of the DANDI files is in the folder

- sub-fly-087: behaviour and the processed recording (17,428,787,115 bytes of stored chunks, equal to the source's count; 5,733 chunks).
- sub-fly-089: the same, 17,631,367,732 bytes.
- sub-fly-094: the same, 16,847,623,449 bytes.
- sub-fly-097: the same, 15,970,884,120 bytes.
- sub-fly-098: the same, 16,556,548,743 bytes.
- sub-fly-099: the same, 17,212,579,948 bytes.
- sub-fly-100: the same, 17,545,820,513 bytes.
- sub-fly-101: the same, 16,756,147,055 bytes.
- sub-fly-105: the same, 18,295,922,570 bytes.

Fetched 2026-11-17. For every fly the bytes of stored chunks written equal the count the source reports, and the count of chunks is 5,733. Each file was then opened: the recording has the shape 3,384 × 314 × 146 × 91 (32-bit floats), the first and the last volume read, and the behaviour group holds 30 datasets. The nine files are 154.4 GB together.

### Tables, compared later (2026-11-17)

- The key resources table of the article matches the page (compared cell by cell by a helper agent). "DF/F" in the Methods was a misread ΔF/F and is corrected; the formula it stands in is printed flat on the page ("(1-e-t/4)*(-e-t/8)") and is left so.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/document-s1.pdf` → `document-s1.md` beside it: 12,636 characters.
- `data/document-s2.pdf` → `document-s2.md` beside it: 125,679 characters from 34 pages; pages with almost no text: 30, 32; 5 places to settle against the page. Compared with the pages: 2026-11-18. Pages 4, 5, 7, 8, 19, 20, 21 and 34 of 34, by a helper: every place the checker listed. The document is the article with its STAR Methods. Corrected: μm where the text had mm in eleven places (2.6 × 2.6 × 5 μm, 15 μm, 100 μm apart), × where it had 3, '20×' for '203', five degree signs, 1x10⁻⁸ and 1x10⁻⁴, the subscripts of the salts. One degree sign (the legend of Figure 5) was written without its page being looked at. Not compared: the other 26 pages. Table S1's rows are merged in places; its values are right. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
