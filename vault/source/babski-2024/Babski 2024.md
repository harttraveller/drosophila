---
kind: source
key: babski-2024
title: "Octopaminergic descending neurons in Drosophila: Connectivity, tonic activity and relation to locomotion"
authors: Babski H, Codianni M, Bhandawat V
year: 2024
journal: Heliyon 10:e29952
doi: 10.1016/j.heliyon.2024.e29952
stage: partial
text: paper/PMC11064449.md
conditions: Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.
read: 2026-11-20, for the model's footing; the Abstract, Results, Discussion and Methods read whole (the reference list not read); from the publisher's XML.
---
Whole-cell recordings in the brain of living, head-fixed female flies from the octopaminergic neurons that descend to the nerve cord (clusters VMmd, VMlb and VL), with the fly's leg movement or ball speed filmed at the same time. Spike rate and regularity at rest, and the relation of firing to locomotor bouts, are reported cell type by cell type; the neurons are matched to the female FAFB electron-microscopy volume and their inputs and outputs compared.

## Conditions

- Animal: female *Drosophila melanogaster*, 2 to 3 days old; "tdc2-Gal4" driving mCD8GFP, which also labels tyraminergic neurons (the authors cite 100 % of the VL cluster and 78 to 100 % of the VM cluster as octopaminergic). Reared at 25 °C on a 12 h light, 12 h dark cycle. Starved group: 18 to 26 h in a vial with a damp wipe, after 2 days on food.
- Preparation: anaesthetised on ice, waxed in a chamber, head rotated, trachea and perineuronal sheath removed; for the VMmd cluster the proboscis was removed, which the authors say may have altered activity. Bath saline of 103 mM NaCl, 5 mM KCl, 1.5 mM CaCl2, 4 mM MgCl2 and others, at pH 7.1 to 7.4. Temperature of the recording: not stated.
- Recording: whole-cell, 5 to 10 MΩ electrodes with K-aspartate internal solution, voltage sampled at 10 kHz, low-pass 5 kHz. At least two separate 300 s recordings per cell, for most cells over 20 minutes in all.
- **Selection of cells**: only cells with input resistance 400 MΩ to 1.5 GΩ, membrane potential between −40 and −20 mV, at least 600 s recorded and an identity confirmed by neurobiotin fill were kept ([[Babski 2024#^c21]], [[Babski 2024#^c22]]). Any value of these two quantities in this note is therefore within the range chosen.
- Behaviour: VL cluster recordings with the legs free in the air (total leg movement from the change of pixel intensity in video at 30 Hz). VMmd and VMlb recordings with the fly on an air-floating ball, speed from FicTrac (ball radius 3 mm, 30 Hz). Locomotor bouts: for VL, leg-movement peaks of at least 1.5 times the mean lasting at least 1.5 s; for VUMd and VPM, speed above 0.012 for at least 1.5 s. The unit of the 0.012 threshold is not given. A fly sitting still in a head-fixed preparation is a state of the recording, not a fly left alone.
- Numbers: VMmd, 16 neurons, 7 descending (4 VPM1, 3 VPM2) and 9 ascending VUMa; VMlb, 19 neurons, 11 descending VUMd; VL, 3 VL1 and 3 VL2 for the movement analysis, 16 VL cells recorded in all. Samples per cell type are small because cells were targeted at random.
- Connectome: female FAFB (Flywire release 630); synapse counts from braincircuits.io; presynaptic partners with 5 or more synapses, postsynaptic partners with 10 or more.

## Claims

- Two cell types of octopaminergic descending neurons, VPM1 and VPM2, fire tonically as single spikes with no bursts. ^c01
    - kind:: observation
    - where:: Results 2.1; Figure 3A, B
    - quote:: "VPM1 and VPM2 neurons fire tonically with single spikes and no bursts"
    - about:: [[spontaneous firing rate]], [[octopamine]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The mean rates are in Figure 3C, which the text does not give in numbers.
- The firing rate of VPM1 and VPM2 neurons rises during locomotor bouts. ^c02
    - kind:: observation
    - where:: Results 2.1; Figure 3
    - quote:: "both neurons' firing rate increases during locomotor bouts"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
- Firing rate was correlated with speed in 2 of the 4 VPM1 neurons and 1 of the 3 VPM2 neurons recorded. ^c03
    - kind:: measurement
    - where:: Results 2.1; Figure 3A, B, upper left graphs
    - quote:: "An increase in activity is correlated to movement, and most particularly speed for 2 out of the 4 recorded VPM1 neurons and 1 out of the 3 recorded VPM2 neurons"
    - about:: [[ongoing brain activity]]
    - note:: The cross-covariance is of instantaneous firing rate with ball speed over the whole recording.
- In one VPM1 and one VPM2 recording the fly was immobile throughout, and there was no correlation with speed. ^c04
    - kind:: observation
    - where:: Results 2.1
    - quote:: "In one case for VPM1 and VPM2, the flies were immobile throughout the recording, thus explaining the absence of correlation with speed."
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: The authors' "thus explaining" is their reading. Whether those cells fired at the same rate in the immobile fly is not given in the text.
- Peak cross-covariance between VPM firing and speed in locomotor bouts was larger than for shuffled firing, for VPM1 (103 bouts) and VPM2 (77 bouts). ^c05
    - kind:: measurement
    - where:: Results 2.1; Figure 3 legend
    - quote:: "found that the observed correlations are significant"
    - quote:: "(N = 103 bouts of locomotion)"
    - quote:: "(N = 77 bouts of locomotion)"
    - about:: [[ongoing brain activity]]
    - note:: Wilcoxon signed-rank test, p below 0.0001 for both, as the text states. The bouts are pooled across cells.
- No specific correlation of VPM firing was seen with slip or thrust of the ball. ^c06
    - kind:: observation
    - where:: Results 2.1
    - quote:: "No specific correlation was visible with other locomotion parameters, such as slip and thrust (data not shown)."
    - about:: [[ongoing brain activity]]
- All octopaminergic VUMd descending neurons recorded spiked spontaneously, as single spikes with no bursts. ^c07
    - kind:: observation
    - where:: Results 2.2; Figure 5
    - quote:: "all VUMd neurons we recorded spike spontaneously, with defined single spikes and no bursts"
    - about:: [[spontaneous firing rate]], [[octopamine]]
    - bears-on:: [[Q016 resting state|Q016]]
- Octopaminergic descending neurons of the VMlb cluster (VUMd) fire at 4.12 ± 3.12 Hz (n = 11 cells). ^c08
    - kind:: measurement
    - where:: Results 2.2; Figure 5E
    - quote:: "DNs in this cluster fired at 4.12±3.12 Hz (n = 11)"
    - about:: [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The spread is not named (standard deviation or error). The rate is taken over whole recordings, which include locomotor bouts. Head-fixed, whole-cell.
- The coefficient of variation of the interspike intervals of VUMd neurons is 0.43 ± 0.23 (n = 11 cells). ^c09
    - kind:: measurement
    - where:: Results 2.2; Figure 5F
    - quote:: "had an interspike interval coefficient of variation (ISI CV) of 0.43±0.23 (n = 11)"
    - about:: [[spontaneous firing rate]]
- The spontaneous rate and the regularity of spiking differ from one VUMd cell to another. ^c10
    - kind:: observation
    - where:: Results 2.2
    - quote:: "Both the spontaneous spike rate and the regularity of spiking varied across cells."
    - about:: [[spontaneous firing rate]]
    - note:: Relevant to a model that gives every neuron the same constants.
- Most VUMd cells have an interspike-interval coefficient of variation below 1, so are more regular than a random (Poisson) process, whose value is 1. ^c11
    - kind:: observation
    - where:: Results 2.2
    - quote:: "Most cells have a coefficient of variation below 1 and are therefore more regular than what would be expected from a random process which has a CV of 1."
    - about:: [[spontaneous firing rate]]
    - note:: A neuron in a model driven only by noise would give a value near 1.
- VUMd neurons are less regular than VL neurons: their voltage autocorrelation lacks the multiple peaks that VL neurons show. ^c12
    - kind:: observation
    - where:: Results 2.2; Figure 7S1 against Figure 7E
    - quote:: "these neurons are less regular than the VL population (see next result section), as shown by the absence of the multiple peaks in the auto-correlation of the voltage"
    - about:: [[spontaneous firing rate]]
- The four VUMd types have different average spike shapes; VUMd3 and VUMd4 have smaller and wider spikes than VUMd1 and VUMd2. ^c13
    - kind:: observation
    - where:: Results 2.2; Figure 5G, 5S1
    - quote:: "VUMd neurons have clearly distinct and significantly different average spike shapes"
    - quote:: "VUMd3 and VUMd4 have smaller and wider spikes"
    - about:: [[spike threshold]]
    - note:: No subject for spike shape exists; the nearest is used. No numbers in the text. Half-width is defined as the time from the spike's maximum to 50 % of that maximum.
- The activity of VUMd1, VUMd2 and VUMd3 neurons did not change during locomotor bouts. ^c14
    - kind:: observation
    - where:: Results 2.2; Figure 5A to C
    - quote:: "The activity of all VUMd1, VUMd2, and VUMd3 neurons recorded in this study was unchanged during the fly locomotion bouts"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: The authors say a larger sample is needed, especially for VUMd3 (9 bouts).
- The activity of VUMd4 seems to be at least partly altered during locomotor bouts. ^c15
    - kind:: observation
    - where:: Results 2.2; Figure 5D
    - quote:: "The activity of VUMd4 seems to be at least partially altered during locomotor bouts"
    - about:: [[ongoing brain activity]]
- One of two recorded VUMa1 (ascending octopaminergic) neurons showed altered activity in locomotor bouts. ^c16
    - kind:: observation
    - where:: Results 2.1; Figure 3 S1B-D
    - quote:: "1 out of the 2 recorded VUMa1 neurons displayed altered activity during locomotor bouts"
    - about:: [[ongoing brain activity]]
- The two octopaminergic descending neurons of the VL cluster, VL1 and VL2, fire rhythmically with clock-like regularity, shown by a low interspike-interval coefficient of variation. ^c17
    - kind:: observation
    - where:: Results 2.3; Figure 7A, B, D
    - quote:: "they both display rhythmic, highly regular clock-like activity (Fig. 7A and B), as shown by the low coefficient of variation of their inter-spike interval"
    - about:: [[spontaneous firing rate]], [[octopamine]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Values for the coefficient are in Figure 7D, not in the text.
- In the example recordings the autocorrelation of VL voltage implies a spike every 100 ms for VL1 and every 125 ms for VL2 (about 10 and 8 spikes per second). ^c18
    - kind:: measurement
    - where:: Figure 7 legend, panel E
    - quote:: "oscillations imply there is a spike every 100 ms for VL1 and every 125 ms for OA-VL2"
    - about:: [[spontaneous firing rate]]
    - note:: One representative 300 s recording of each. The rates are our arithmetic (1 / 0.1 s and 1 / 0.125 s).
- No VUMd or VPM neuron shows the oscillatory autocorrelation seen in VL neurons. ^c19
    - kind:: observation
    - where:: Results 2.3; Figure 7S1
    - quote:: "none of the VUMd neurons or VPMs neurons display such oscillatory auto-correlation"
    - about:: [[spontaneous firing rate]]
    - note:: The text says "some VL1 and VL2" fire this regularly, so not every VL cell does.
- VL1 and VL2 firing rate rises during spontaneous leg movement without support, and correlates significantly with it in 3 of 3 VL1 and 2 of 3 VL2 neurons. ^c20
    - kind:: measurement
    - where:: Results 2.3; Figure 7A, B
    - quote:: "VL1 and VL2 firing rate increases during spontaneous leg movements without physical support"
    - quote:: "significantly correlated in 3 out of 3 VL1 recorded neurons and 2 out of 3 recorded VL2 neurons"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: The VL2 neuron without a correlation came from a fly that stayed immobile throughout.
- Cells were accepted only if their input resistance was between 400 MΩ and 1.5 GΩ; octopaminergic descending neurons with smaller cell bodies typically had 1 to 1.5 GΩ, the others lower. ^c21
    - kind:: measurement
    - where:: Methods 5.1
    - quote:: "Input resistance was between 400MΩ and 1.5GΩ"
    - quote:: "OA-DNs with smaller cell bodies typically had resistance ranging from 1 to 1.5GΩ while the other OA-DNs had lower resistance"
    - about:: [[input resistance]]
    - note:: An inclusion criterion, so the range is chosen. No mean or distribution is given. Whole-cell in vivo, female, 2 to 3 days.
- Cells were accepted only if their membrane potential was between −40 and −20 mV. ^c22
    - kind:: measurement
    - where:: Methods 5.1
    - quote:: "Membrane potential between −40 and −20 mV."
    - about:: [[resting membrane potential]]
    - note:: An inclusion criterion, so it is not a measurement of the distribution. It is far more depolarised than resting values a model would take from other preparations; the authors say it is typical of fly neurons.
- Fly neurons typically have membrane potential in the range of −40 to −20 mV, which the authors attribute to a persistent sodium conductance. ^c23
    - kind:: interpretation
    - where:: Methods 5.1
    - quote:: "Note that fly neurons typically have membrane potential in this range due to a persistent Na<sup>+</sup> conductance."
    - about:: [[resting membrane potential]]
    - note:: Stated without a reference or a measurement.
- VL neurons recorded in starved flies did not fire less than in fed flies. ^c24
    - kind:: observation
    - where:: Results 2.3; Figure 7C; Discussion 3.3
    - quote:: "Our results do not recapitulate the decrease in VL neuron activity under starvation (Fig. 7C)"
    - quote:: "we did not observe a decrease in the firing rate of the VL neurons in starved flies"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - note:: Starved 18 to 26 h. The authors offer the difference in method (whole-cell with free legs, against cell-attached with clipped legs in an earlier report) as a possible reason. Rates are in Figure 7C, not in the text.
- VL neurons from starved flies had statistically thinner spikes of smaller amplitude than those from fed flies. ^c25
    - kind:: observation
    - where:: Results 2.3; Figure 7F, 5S1
    - quote:: "VL neurons recorded from starved flies having statistically thinner spikes with smaller amplitude"
    - about:: [[ongoing brain activity]]
    - note:: Internal state changed the spike shape and not the rate.
- VL neurons occasionally show large depolarisations lasting over a minute (4 events in 16 cells), flanked by their regular activity; none were seen in the 26 other neurons recorded. ^c26
    - kind:: observation
    - where:: Results 2.3; Figure 7G
    - quote:: "The OA-DNs in the VL cluster occasionally show large, long-lasting depolarizations (Fig. 7G)"
    - quote:: "These depolarizations were only observed in OA-DNs in the VL cluster"
    - quote:: "(4 events in 16 cells recorded – data not shown)"
    - about:: [[ongoing brain activity]]
    - note:: The duration is given in the text as over one minute. Not an artefact, by the authors' judgement.
- The long time scale of these depolarisations is consistent with peptidergic input to VL neurons. ^c27
    - kind:: interpretation
    - where:: Results 2.3
    - quote:: "The long-time scale of these potentials is consistent with peptidergic input into OA-VL."
    - about:: [[ongoing brain activity]]
- Octopaminergic descending neurons of the VL and VMmd clusters make synapses inside the brain, onto mostly central interneurons, while VUMd neurons make few. ^c28
    - kind:: anatomy
    - where:: Results 2.4; Figure 8A, 8 S1A
    - quote:: "This lack of output is certainly true for the VUMd neurons but is not true for the other two clusters of neurons, which output within the brain (Fig. 8A) onto a majority of central, non-projecting interneurons"
    - about:: [[synapse count]]
    - note:: Counts are in Figure 8A, not in the text. Only partners with 10 or more synapses were counted as outputs.
- Neurons of the same type and similar shape can receive quite different inputs: the two VUMd2 neurons receive highly different inputs, and VL1 and VL2 differ strikingly, whereas the two VUMd1 neurons share similar inputs. ^c29
    - kind:: observation
    - where:: Results 2.4; Figure 8B, C
    - quote:: "while others, like the two VUMd2 neurons, receive highly different inputs (Fig. 8B and C)"
    - quote:: "VL1 and VL2 appear similar on the basis of anatomy and yet have strikingly different connectivity"
    - about:: [[synapse count]]
    - note:: In one dataset (FAFB, female), by cosine similarity of synapse-count vectors over presynaptic partners with 5 or more synapses. Bears on whether cells grouped as one type can share one set of parameters and weights.
- The input partners of VL neurons are less than 2 % similar to those of the VMmd and VMlb neurons. ^c30
    - kind:: measurement
    - where:: Results 2.4; Figure 8C
    - quote:: "similarity of input partners &lt;2 %"
    - about:: [[synapse count]]
    - note:: Cosine similarity of synapse-count vectors over presynaptic partners with 5 or more synapses, FAFB female.
- Both VL1 neurons receive about half of their input from ascending neurons, more than the other octopaminergic descending neurons. ^c31
    - kind:: measurement
    - where:: Results 2.4; Figure 8 S3A
    - quote:: "both VL1 neurons stand out from the other OA-DNs by the amount of ascending input they receive (around 50 %)"
    - about:: [[synapse count]]

## Leads

- Octopamine in the brain is released during and required for flight and promotes arousal and wakefulness; reference numbers 4, 10, 11, 15 to 18 in the paper (not looked at).
- VL neurons and starvation: Ledue et al. (the paper's reference 27), cell-attached recordings in clipped-leg flies found a fall in VL activity on starvation; set against [[Babski 2024#^c24]].
- Octopaminergic descending dorsal unpaired median neurons of the locust (reference 23) and stick insect (reference 24, Stolz et al.) are active in leg movement or walking; the paper says moth neurons (reference 38) resemble the spontaneously spiking VUMd neurons.
- Calcium imaging of DNg34 (VPM1) and forward velocity (reference 34).
- Membrane potentials of fly neurons and the persistent sodium conductance: no reference is given by the paper.
- 137 octopaminergic neurons in the brain, 10 to 12 of them descending (reference 19, Busch et al. 2009, and references 20, 21).
- The supplementary figures (Figure 3 S1, 4 S1, 5 S1, 7 S1, 8 S1 to S3, mmc files) hold the VUMa, VPM4 recordings, per-cell rates and spike-shape statistics and were not given for this reading. Figures 3C, 3D, 5E, 5F, 7C and 7D hold the per-cell rates and coefficients of variation that the text does not state.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.heliyon.2024.e29952
- By Europe PMC's record: Octopaminergic descending neurons in <i>Drosophila</i>: Connectivity, tonic activity and relation to locomotion. *Heliyon*, 2024. Open access: yes, licence cc by-nc.
- Directory: paper/
    - `PMC11064449.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC11064449.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 26 files, 96.4 MB. 16 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc10.mp4`, `mmc2.pdf`, `mmc3.pdf`, `mmc4.pdf`, `mmc5.pdf`, `mmc6.pdf`, `mmc7.pdf`, `mmc8.mp4`, `mmc9.mp4`.

### Data and code

- The article's own statement, as the file has it: "4.1.Contact for reagent and resource sharingFurther information and requests for resources and reagents should be directed to and will be fulfilled by the lead contact, Dr. Vikas Bhandawat (vb468@drexel.edu). Data availabilitySource data are available upon request. Data Availability StatementSource data are available upon request."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 1,744 characters from 1 pages.
- `data/supplementary/mmc2.pdf` → `mmc2.md` beside it: 786 characters from 1 pages.
- `data/supplementary/mmc3.pdf` → `mmc3.md` beside it: 679 characters from 1 pages.
- `data/supplementary/mmc4.pdf` → `mmc4.md` beside it: 520 characters from 1 pages.
- `data/supplementary/mmc5.pdf` → `mmc5.md` beside it: 412 characters from 1 pages; 2 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: the one page, by a helper. Two equals signs in a legend: all right as they stood; nothing changed.
- `data/supplementary/mmc6.pdf` → `mmc6.md` beside it: 544 characters from 1 pages; 3 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: the one page, by a helper. Three equals signs in a legend: all right as they stood; nothing changed.
- `data/supplementary/mmc7.pdf` → `mmc7.md` beside it: 460 characters from 1 pages.
