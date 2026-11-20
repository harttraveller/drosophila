---
kind: source
key: gauthey-2026
title: "High-speed whole-brain imaging in Drosophila"
authors: Gauthey W, Lemaire A, Ahmed O, Leifer AM, Murthy M, Thiberge SY
year: 2026
journal: Nature Communications
doi: 10.1038/s41467-026-72437-1
stage: partial
text: paper/PMC13328740.md, data/supplementary/41467_2026_72437_MOESM5_ESM.md
conditions: Female D. melanogaster, 3 to 6 days old, pan-neuronal cytoplasmic GCaMP6f (28 volumes/s, whole brain) or GCaMP8m (60 volumes/s, central brain); head-fixed on an air-supported ball, walking, with courtship-song pulse trains played to one side; two-photon light beads microscopy; temperature not stated.
read: 2026-11-20, for the model's footing; the whole of the main text (Results, Discussion, Methods) and, in the reviewers' correspondence (MOESM5), the reply on locomotion and sound; the reporting summary (MOESM3) for animal details; from the publisher's XML.
---
A microscope method paper. The authors built a light beads (LBM) two-photon microscope for the adult fly brain and imaged calcium in cytoplasmic GCaMP across the whole brain at 28 volumes per second (60 for the central brain only), in head-fixed female flies on a ball that were played artificial courtship song. The biology is a demonstration: which regions of the brain follow a sound stimulus, and how fast. It reports no spontaneous activity, no firing rates and no electrophysiology, so it bears on the model's footing only through what a brain-wide calcium signal shows about the timescale and spread of activity driven by sound, and through how far a head-fixed, walking fly's behaviour held steady.

## Conditions

- Animal: *Drosophila melanogaster*, females, 3 to 6 days old, "virgin" by the reporting summary. Strain: the "+" chromosomes from NM91 wild type (reporting summary).
- Genotypes: *norp36A/+; UAS-GCaMP6f, UAS-myr::tdTomato/+; nsyb-gal4/+* for the 28 volumes/s whole-brain and the conventional two-photon runs; *+/+; UAS-GCaMP8m/+; nsyb-gal4/+* for the 60 volumes/s central-brain runs. Pan-neuronal, cytoplasmic.
- Preparation: head fixed with UV glue at an 80 degree tilt, arista exposed so the fly could hear, cuticle at the back of the head removed, fat and trachea removed, saline bath (composition in the Methods). Held at 4 °C only during mounting; temperature during imaging: not stated.
- The fly walked on an air-supported foam ball 9 mm across, tracked at 100 Hz (FicTrac). Sound through a tube 2 mm from the head, in front and to the right, at 50 degrees.
- Stimulus: artificial pulse trains with the species interpulse interval of 36 ms; 13 blocks of 10 s (a continuous train, then trains repeated at 0.25 to 5 Hz); 2 s blocks for the 60 volumes/s runs.
- Numbers: LBM 28 volumes/s, 3 flies each in six 5 min trials; conventional piezo two-photon at 2.2 volumes/s, 2 flies in four 5 min trials; 60 volumes/s, 2 flies. The reporting summary says only flies that first showed auditory-evoked responses were recorded from.
- Measure: fluorescence change (z-scored ΔF/F) of regions of interest (ROIs) made by clustering about 60 voxels each, 48,000 per brain; an ROI is not a neuron.
- No data from the lab's own recording of the fly at rest, without sound, are reported.

## Claims

- Brain-wide calcium signals that follow the sound stimulus are found throughout the volume imaged, not in one region. ^c01
    - kind:: observation
    - where:: Results, "Capturing fast dynamics across the entire brain"; Supplementary Fig. 5
    - quote:: "We found that auditory ROIs were widespread, covering the entire brain volume"
    - about:: [[ongoing brain activity]]
    - note:: Evoked by sound in a head-fixed walking female, not activity at rest. The ROIs were chosen by correlation with the stimulus and by a shuffle test (p under 0.05); no fraction of ROIs is given in the main text.
- The stimulus-correlated ROIs showed a variety of response timescales. ^c02
    - kind:: observation
    - where:: Results, "Capturing fast dynamics across the entire brain"
    - quote:: "comprised a diversity of response timescales, consistent with previous work"
    - about:: [[ongoing brain activity]]
- The 0.5% of ROIs most correlated with the stimulus were mostly in the antennal mechanosensory and motor center and the wedge, the neuropils that receive the auditory receptor neurons, in the deepest planes imaged. ^c03
    - kind:: observation
    - where:: Results, "Capturing fast dynamics across the entire brain"; Supplementary Fig. 6
    - quote:: "This subgroup of ROIs is primarily concentrated in the AMMC and wedge (WED) neuropils"
    - about:: [[ongoing brain activity]]
- Stimulus-responsive ROIs lie mainly at depth, in anterior regions such as the wedge and the antennal mechanosensory and motor center. ^c04
    - kind:: observation
    - where:: Results, "Capturing fast dynamics across the entire brain"; Supplementary Fig. 8
    - quote:: "We found that stimulus-responsive ROIs are found primarily at depth (e.g., in anterior brain regions like the WED and AMMC)"
    - about:: [[ongoing brain activity]]
    - note:: The imaging reached about 250 µm in depth, and the top plane was set 70 µm below the posterior surface, so the sampling is not uniform in brightness across planes (Discussion, Supplementary Fig. 11).
- With the whole-brain calcium signal sampled at 28 volumes per second, the mean activity of the most stimulus-correlated ROIs followed the sound at every train repetition rate presented, from 0.25 to 5 Hz. ^c05
    - kind:: observation
    - where:: Results, "Capturing fast dynamics across the entire brain"; Figure 3C
    - quote:: "Mean activity of ROIs with the highest stimulus-correlated activity extracted from LBM imaging tracked the auditory stimulus at all frequencies presented"
    - about:: [[ongoing brain activity]]
    - note:: The signal is GCaMP6f, with a 50 ms rise and 140 ms decay as the Methods give it, so it follows the envelope of a train and not the single pulses.
- With the conventional two-photon method at 2.2 volumes per second, the mean activity of the most stimulus-correlated ROIs did not follow the stimulus above 1 Hz. ^c06
    - kind:: observation
    - where:: Results, "Capturing fast dynamics across the entire brain"; Figure 3D, E
    - quote:: "the mean activity of the most stimulus correlated ROIs extracted from piezo-driven 2 P imaging failed to time lock to stimuli above 1 Hz"
    - about:: [[ongoing brain activity]]
    - note:: A limit of the method, not of the fly: brain-wide recordings at a few volumes per second cannot show dynamics faster than about 1 Hz.
- Some ROIs in the central brain showed a peak at 27 to 28 Hz in the Fourier spectrum of their GCaMP8m signal within a block of pulse trains with a 36 ms interval, and the mean spectrum of the selected ROIs peaked at 27 Hz when sound was on and not when it was off or the activity was shuffled. ^c07
    - kind:: observation
    - where:: Results, "Resolving neural activity underlying individual song pulses"; Figure 4B to F
    - quote:: "We found that the activity of some ROIs within a single stimulus block showed a peak in the 27-28 Hz range in their Fourier spectrum"
    - quote:: "We found that the mean Fourier spectrum across all ROIs during stimulus presentation showed a peak at the expected frequency of 27 Hz, which was absent when activity was shuffled or when there was no stimulus"
    - about:: [[ongoing brain activity]]
    - note:: The ROIs shown are the top 20% of ROIs by power at 27 to 28 Hz that also correlate positively with the stimulus, picked from 3085 ROIs of two flies, so a peak is expected in the selection; the shuffled and no-sound controls are what show it is tied to the sound. Calcium, not voltage.
- ROIs selected for 27 to 28 Hz power spanned all 24 imaged planes. ^c08
    - kind:: observation
    - where:: Results, "Resolving neural activity underlying individual song pulses"; Figure 4A
    - quote:: "These ROIs spanned all 24 imaged planes (Fig. 4A)."
    - about:: [[ongoing brain activity]]
- Rebuilt from samples within 18 ms either side of each song pulse, the pulse-triggered average of the selected ROIs' GCaMP8m signal peaked about 9 ms after a pulse, and not when the activity was shuffled. ^c09
    - kind:: measurement
    - where:: Results, "Resolving neural activity underlying individual song pulses"; Figure 4H to J
    - quote:: "the reconstructed activity peaked at *∼*9 ms following each pulse"
    - about:: [[synaptic delay]], [[ongoing brain activity]]
    - note:: Not a synaptic or neural latency. It is the peak of a calcium indicator's signal reconstructed in 0.9 ms bins from samples taken at 60 volumes per second, and GCaMP8m's own half-rise is about 58 ms (a value the source takes from another study). Pulse peak, not pulse start, is the zero.
- Whole-brain cytoplasmic GCaMP imaging cannot separate individual neurons; the signal in an ROI is that of neuropil, axons and dendrites together. ^c10
    - kind:: interpretation
    - where:: Introduction
    - quote:: "While one cannot unambiguously distinguish signals from individual neurons, cytoplasmic GCaMP is chosen to reveal activity at all relevant temporal scales."
    - about:: [[ongoing brain activity]]
    - note:: The authors' reply to the reviewers (MOESM5) adds that an ROI of about 5 µm may stand for one cell type or for many neurons, and that they make no claim about activity at the scale of single neurons.
- Over 40 minutes of imaging with the multi-focus beam (about 47 mW in total), the walking speed of the head-fixed flies stayed consistent across trials, with no significant difference between the first and last trial. ^c11
    - kind:: observation
    - where:: Results, "Animal behavior is stable across recording sessions"; Supplementary Fig. 10B
    - quote:: "We found that the walking speed remained consistent across time"
    - quote:: "there were no significant differences in this metric between the first and last trial, even over 40 min imaging sessions"
    - about:: [[spontaneous behaviour]]
    - note:: Walking on a ball, head-fixed, with intermittent sound; this says nothing about how a fly left alone spends its time, and no figures for how much the flies walked are in the main text.
- In the same experiments some ROIs were modulated by the sound and some by the fly's locomotion; a model fitted to the 48,000 ROIs of one fly gave, for each ROI, the part of its variance explained by each. ^c12
    - kind:: observation
    - where:: Reply to the reviewers (MOESM5), reply to Reviewer 2, point 3
    - quote:: "We do find ROIs that are modulated by the auditory stimulus as well as ROIs that are modulated by locomotion"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: One fly and one set of stimuli; the authors say that telling locomotion from sound needs cell-type-specific lines and is outside the paper. No fractions are given in the text.
- Fluorescence of the green channel fell by about 25% over about 45 minutes of imaging at the multi-focus power. ^c13
    - kind:: measurement
    - where:: Reply to the reviewers (MOESM5), Supplementary Fig. 9
    - quote:: "During this period, the fluorescence only decayed by 25%."
    - about:: [[ongoing brain activity]]
    - note:: A limit on reading slow changes in a long recording, in the central brain, plane 10; seven trials over about 45 minutes, as the reply gives it.
- The authors conclude that the fly brain encodes high-frequency sound reliably and resolves single song pulses at the natural rate of 27 Hz. ^c14
    - kind:: interpretation
    - where:: Discussion
    - quote:: "We demonstrated that the fly brain can reliably encode high-frequency auditory stimuli and resolve single song pulses that occur in natural song at a rate of 27 Hz."
    - about:: [[ongoing brain activity]]
    - note:: Shown by a calcium indicator in selected ROIs of two flies; the main text itself says that it did not tell which neurons these are.

## Leads

- Earlier electrophysiology in early auditory neurons: "Previous electrophysiological recordings of early auditory neurons in the *Drosophila* brain reveal that some single neurons can track individual song pulses" (ref. 42, Tootoonian et al. 2012, J Neurosci 32: 787-798). Read there for what single auditory neurons do.
- Auditory activity is diverse and widespread through the central brain (ref. 24, Pacheco et al. 2021, Nat Neurosci 24: 93-104), and the whole-brain maps of locomotion (ref. 6, Brezovec et al. 2024, Curr Biol 34: 710-726) and of intrinsic functional networks (ref. 8, Mann et al. 2017, Curr Biol 27: 2389-2396; ref. 7, Schaffer et al. 2023, Nat Commun 14), and brain state in spontaneous and forced walk (ref. 23, Aimon et al. 2023, eLife 12: e85202): all on the matter of what the whole brain does with the fly's state; read there.
- Only a minority of somas have recordable calcium signals (ref. 24, with ref. 35, Someya et al. 2025, Cell 188: 6892-6906 as the exception), as the Introduction puts it.
- Faster dynamics in the visual system (ref. 47, Wu and Wong 1977, J Gen Physiol 69: 705-724) and the olfactory system (refs. 48, Wilson 2013, Annu Rev Neurosci 36: 217-241; 49, Anmo et al. 2015, eLife 4: e06651), and a voltage sensor compatible with two-photon imaging (ref. 32, Lin and Schnitzer 2016, Nat Neurosci 19: 1142-1153, as the reference list gives it).
- GCaMP8m kinetics, "~58 ms half-rise and ~137 ms half-decay times" (ref. 44, Zhang et al. 2023, Nature 615: 884-891), and GCaMP6f kinetics (ref. 39, Chen et al. 2013, Nature 499: 295-300).
- The Supplementary Figs. 5, 6, 8 and 10 (fractions of ROIs that were stimulus-correlated, depth, walking speeds) are pictures in the supplementary files and were not read.
- The recorded data (Zenodo 10.5281/zenodo.17613016 and 10.5281/zenodo.17618684) were not fetched; they hold the calcium and walking traces, in which locomotion-related activity could be examined.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-026-72437-1
- By Europe PMC's record: High-speed whole-brain imaging in Drosophila. *Nature communications*, 2026. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC13328740.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13328740.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC13328740.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41467-026-72437-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-026-72437-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 14 files, 30.1 MB. 8 are images (the article's figures among them).
- The other files: `41467_2026_72437_MOESM1_ESM.pdf`, `41467_2026_72437_MOESM2_ESM.pdf`, `41467_2026_72437_MOESM3_ESM.pdf`, `41467_2026_72437_MOESM4_ESM.xlsx`, `41467_2026_72437_MOESM5_ESM.pdf`, `41467_2026_72437_MOESM6_ESM.xlsx`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityThe raw data for a representative trial generated in this study have been deposited in the following repository 10.5281/zenodo.17613016 and the preprocessed data for all trials can be found at 10.5281/zenodo.17618684. Both can also be found at 10.34770/s5hx-1x75. The code and preprocessed data to generate Figs. 3, 4, and Supplementary Figs. 6–8, 10 were made available. The Source data for Supplementary Figs. 2 and 11 are also provided with this paper. Source data are provided in this paper. Code availabilityThe auditory stimulus was presented using the FlyVR software package, available on GitHub: https://github.com/murthylab/fly-vr. Image analysis, signal extraction, and neural data processing were performed using custom Python code available at https://github.com/murthylab/lightbead-analysis. Data Availability StatementThe raw data for a representative trial generated in this study have been deposited in the following repository 10.5281/zenodo.17613016 and the preprocessed data for all trials can be found at 10.5281/zenodo.17618684. Both can also be found at 10.34770/s5hx-1x75. The code and preprocessed data to generate Figs. 3, 4, and Supplementary Figs. 6–8, 10 were made available. The Source data for Supplementary Figs. 2 and 11 are also provided with this paper. Source data are provided in this paper.The auditory stimulus was presented using the FlyVR software package, available on GitHub: https://github.com/murthylab/fly-vr. Image analysis, signal extraction, and neural data processing were performed using custom Python code available at https://github.com/murthylab/lightbead-analysis."
- 10.5281/zenodo.17613016: Zenodo record 17613016: not fetched: 3 files, 34.5 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.17618684: Zenodo record 17618684: not fetched: 1 files, 45.4 GB, over the limit of 15 GB for one deposit
- https://github.com/murthylab/fly-vr: cloned into `repo/fly-vr/` at 1a8705e9d9dd9b94d25addee484f2d966ccefa69 (2024-02-12), 172 MB, no licence file. Not run.
- https://github.com/murthylab/lightbead-analysis: cloned into `repo/lightbead-analysis/` at 55570f4ad028bfd19ab63d5b9b13430803cb277c (2026-04-06), 16 MB, no licence file. Not run.

### Still wanted

- 10.5281/zenodo.17613016: Zenodo record 17613016: not fetched: 3 files, 34.5 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.17618684: Zenodo record 17618684: not fetched: 1 files, 45.4 GB, over the limit of 15 GB for one deposit

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2026_72437_MOESM1_ESM.pdf` → `41467_2026_72437_MOESM1_ESM.md` beside it: 184 characters from 1 pages.
- `data/supplementary/41467_2026_72437_MOESM2_ESM.pdf` → `41467_2026_72437_MOESM2_ESM.md` beside it: 19,282 characters from 15 pages; 9 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1 to 3 of 15, by a helper. Supplementary methods on the microscope. Nine places: all right as they stood; nothing changed. Page 1 prints f-ϑ where the Markdown has f-θ.
- `data/supplementary/41467_2026_72437_MOESM3_ESM.pdf` → `41467_2026_72437_MOESM3_ESM.md` beside it: 8,276 characters from 3 pages.
- `data/supplementary/41467_2026_72437_MOESM5_ESM.pdf` → `41467_2026_72437_MOESM5_ESM.md` beside it: 99,073 characters from 37 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. In part: pages 25 and 34 of 37, by a helper. The document is the correspondence with the reviewers. One formula written in (page 34). Not compared: the other pages. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
