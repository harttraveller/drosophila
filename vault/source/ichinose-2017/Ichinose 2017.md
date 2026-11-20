---
kind: source
key: ichinose-2017
title: "Behavioral Modulation by Spontaneous Activity of Dopamine Neurons"
authors: Ichinose T, Tanimoto H, Yamagata N
year: 2017
journal: Frontiers in Systems Neuroscience 11:88
doi: 10.3389/fnsys.2017.00088
stage: partial
text: paper/PMC5732226.md
conditions: A review, no new measurements. It reports mainly work on adult Drosophila dopamine neurons (calcium imaging in head-fixed flies, behaviour, some electrophysiology) and some work in rodents; the conditions are those of the studies it cites and are not given here.
read: 2026-11-20, for the model's footing; the whole text (abstract to conclusion, figure legends; the reference list not read) from the publisher's XML. No figure looked at.
---
A review of the ongoing ("spontaneous") activity of dopamine neurons and how it goes with sleep, locomotion, learning, feeding and sex drive, with the main weight on the fly. Almost every result in it is another study's, so under the rule that a report of another source is not a claim it is listed under Leads; the claims are the review's own definition and its own conclusions.

## Conditions

- Not an experiment: a narrative review. No animals, numbers or temperatures of its own.
- Every measurement it describes (calcium imaging of dopamine neurons, electrophysiology of fan-shaped body neurons, behaviour) is another study's and must be read there for animal, age, preparation and temperature.

## Claims

- Spontaneous activity is defined as ongoing neural activity without overt external stimuli, whatever its pattern (tonic or burst firing), and activity reflecting the animal's own locomotion is counted as spontaneous. ^c01
    - kind:: definition
    - where:: Introduction
    - quote:: "We define the spontaneous activity as the ongoing neural activity without overt external stimuli, regardless of the properties of the activity, like tonic or burst firing. Activity reflecting self-locomotion is also defined as spontaneous activity in this article."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: A wider use than "a brain with no input and no movement": self-generated locomotion-related activity is included.
- Spontaneous activity of the dopamine neurons that drive wakefulness is said to regulate present and future sleep/wake balance, depending on the animal's sleep need. ^c02
    - kind:: interpretation
    - where:: Sleep and locomotion, "The dorsal fan-shaped body circuit"
    - quote:: "Therefore, spontaneous activity of these DANs regulates present and future sleep/wake balance, depending on the animal's sleep need."
    - about:: [[ongoing brain activity]], [[dopamine]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Drawn from the studies of Liu 2012, Donlea 2014 and Pimentel 2016 that the review cites; see Leads.
- Different internal states (hunger, sleep need, sexual drive) are said to be represented by different but partly overlapping types of dopamine neurons, and the activity pattern of the types together to bias which behaviour is chosen. ^c03
    - kind:: interpretation
    - where:: Conclusion
    - quote:: "different internal animal states, e.g., hunger, sleep need, or sexual drive, are represented by different yet partially overlapping DAN cell types"
    - quote:: "spontaneous DAN activity patterns seem to represent both the past and present states of the animal thereby biasing behavior selection"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]], [[dopamine]]
- One major function of spontaneous dopamine-neuron activity is said to be to represent motivational states and to shape behaviour by changing the excitability of key behaviour-executing neurons, such as P1 (courtship) or the dorsal fan-shaped body (sleep). ^c04
    - kind:: interpretation
    - where:: Sex drive
    - quote:: "one of the major functions of spontaneous DAN activity is to represent distinct motivational states and to shape corresponding behavior by modulating the activity of key behavior-executing neurons, such as P1 or dFB"
    - about:: [[ongoing brain activity]], [[dopamine]], [[spontaneous behaviour]]
- Dopamine's sign at a receiving cell is said to depend on the cell: the receptor DopR2 can be excitatory or inhibitory depending on cell type, probably by engaging different G proteins. ^c05
    - kind:: interpretation
    - where:: Detection of spontaneous DAN activity
    - quote:: "suggest that the nature of DopR2—excitatory or inhibitory—can be variable among cell types and imply recruitment of different Gα proteins through forming heteromeric receptor complexes"
    - about:: [[sign of transmission]], [[dopamine]]
    - note:: The review's reading of Pimentel 2016 (hyperpolarisation of fan-shaped body neurons through Gαo and potassium channels) set against Reale 1997 (excitatory in Xenopus oocytes). Dopamine acts through G-protein-coupled receptors, so a sign rule by transmitter alone does not hold for it.
- The affinities of the four fly dopamine receptors have been measured in vitro in different cell lines and never compared directly, so the threshold at which each detects dopamine is not known. ^c06
    - kind:: observation
    - where:: Detection of spontaneous DAN activity
    - quote:: "Affinity of these four receptors to dopamine has been respectively measured *in vitro* but with different cell lines, and never been directly compared."
    - about:: [[dopamine]], [[sign of transmission]]

## Leads

All of these are what the review reports of other studies; none was read here. Reference as the review gives it.

- Dopamine neurons innervating the mushroom body (MV1, PPL1-γ2α'1; also γ3) are more active during walking bouts of a head-fixed fly, and those of γ4 and γ5 are suppressed during walking: Berry et al. 2015, Cell 161:1656, 10.1016/j.cell.2015.05.027; Cohn et al. 2015, Cell 163:1742, 10.1016/j.cell.2015.11.019. For state-dependent ongoing activity.
- Dopamine neurons of the dorsal fan-shaped body are more active in wakefulness; dFB neurons are inhibited by dopamine, and sleep loss lowers their spike threshold; sustained dopamine moves them from excitable to quiet: Liu et al. 2012; Donlea et al. 2014, Neuron 81:860, 10.1016/j.neuron.2013.12.013; Pimentel et al. 2016.
- MP1 and MV1 show slow calcium oscillations (about 0.1 Hz) without stimulus, regular after spaced training in fed flies and absent in starved flies: Plaçais et al. 2012; Plaçais and Preat 2013. Ongoing activity, internal state.
- PAM-γ3 has fluctuating baseline activity, suppressed by sugar ingestion through Allatostatin A and the receptor DAR-1: Yamagata et al. 2016.
- TH-VUM spontaneous activity goes up with starvation, OA-VL (octopamine) goes down: Marella et al. 2012; LeDue et al. 2016. PPM2 neurons increase with protein deprivation: Liu et al. 2017. aSP4 neurons decrease with repeated mating: Zhang et al. 2016.
- Flies sleep (more than 90% quiescence in a 12:12 dark period; raised sensory threshold; rebound): Hendricks et al. 2000; Shaw et al. 2000. What a fly left alone does with its time.
- Mushroom body of about 2,000 Kenyon cells and about 20 output-neuron types, with about 20 dopamine-neuron types: Aso et al. 2009; Aso et al. 2014a, eLife 3:e04577. Anatomy, not on the matter.
- In mammals, inhibitory D2-type receptors have higher dopamine affinity and are suggested to detect slow tonic dopamine-neuron activity: Grace et al. 2007. Mammalian, not fly.
- No supplementary file was given; the figures are modified from Berry 2015, Cohn 2015, Yamagata 2016 and Plaçais and Preat 2013, where the numbers are.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.3389/fnsys.2017.00088
- By Europe PMC's record: Behavioral Modulation by Spontaneous Activity of Dopamine Neurons. *Frontiers in systems neuroscience*, 2017. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5732226.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5732226.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `fnsys.2017.00088.pdf`: the journal's PDF, from https://www.frontiersin.org/articles/10.3389/fnsys.2017.00088/pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 8 files, 0.4 MB. 8 are images (the article's figures among them).
