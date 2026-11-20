---
kind: source
key: azevedo-2020
title: "A size principle for recruitment of Drosophila leg motor neurons"
authors: Azevedo AW, Dickinson ES, Gurung P, Venkatasubramanian L, Mann RS, Tuthill JC
year: 2020
journal: eLife 9:e56754
doi: 10.7554/eLife.56754
stage: partial
text: paper/PMC7347388.md
conditions: Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.
read: 2026-11-20, for the model's footing; abstract, introduction, results, discussion, methods and the decision letter and author response searched for the matter; figures not looked at (numbers taken as printed in the publisher's XML text, none read from a plot); from the publisher's XML. The supplementary file (eLife's transparent reporting form) holds nothing on the matter.
---
Whole-cell recordings in the living fly from three genetically identified motor neurons that bend the front leg's tibia: one fast, one intermediate and one slow, named by their force and intrinsic properties. Their resting potential, resting firing, input resistance, response to current and to passive leg movement were measured, and the force each produces by spiking, and their order of recruitment, during spontaneous leg movements. Only what bears on the model's footing is written down below; the mechanics of force and the walking experiments are not.

## Conditions

- Animal: *Drosophila melanogaster*. Sex: female for the electrophysiology and imaging ("We used female flies, 1–4 days post eclosion"); both sexes, dark-reared, 2 to 10 days, for the tethered walking experiments. Strain of the wild-type background: not stated (Gal4 lines from the Janelia FlyLight collection; genotypes in the article's table).
- Rearing: cornmeal agar, 14 hr dark / 10 hr light, 25 °C, 70% relative humidity. Fed all-trans-retinal for 24 hr before experiments with optogenetic reagents.
- Preparation: anaesthetised on ice for two minutes, fixed ventral side up with head and thorax glued, front legs glued to a holder with the femur at a right angle to the body, the tibia free to wave. A window cut in the ventral thorax cuticle, the perineural sheath ruptured near the midline, anterior to the T1 neuromeres, and debris cleared from the path to the cell body. Perfused with saline at 2 to 3 mL/min, bubbled with 95% O2 / 5% CO2.
- Temperature of the recordings: "room temperature", no number. Tethered walking: chamber held at 26 to 28 °C.
- Saline (mM): 103 NaCl, 3 KCl, 5 TES, 8 trehalose, 10 glucose, 26 NaHCO3, 1 NaH2PO4, 4 MgCl2, 1.5 CaCl2; pH 7.2, 270 to 275 mOsm.
- Internal solution (mM): 140 KOH, 140 aspartic acid, 10 HEPES, 2 EGTA, 1 KCl, 4 MgATP, 0.5 Na3GTP, 13 neurobiotin; pH 7.2, 268 mOsm. Pipettes about 12 MΩ after polishing; seal resistance over 50 GΩ, so that the seal conductance changed the resting potential by under 1 mV. Voltages are corrected for a liquid junction potential of −13 mV: [[Azevedo 2020#^c01]].
- Cells: three identified types. Fig. 3 numbers: fast n = 15, intermediate n = 11, slow n = 14 (the number of flies is not stated). The fly was at rest (not moving the leg) for the intrinsic properties: [[Azevedo 2020#^c02]]. The fly "tended not to move its leg" in the dark and struggled when the blue epifluorescent light came on ([[Azevedo 2020#^c16]]); in some recordings 0.5 mM caffeine was bath applied to prolong struggling (Figure 5 only: two fast cells, about half of their trials). Caffeine did not raise leg-electrode activity at rest.
- Recording: current clamp, Multiclamp 700A, digitised at 50 kHz; bridge balanced before the seal. Spikes found by a template routine on the filtered first derivative, checked by eye.
- Not a model: nothing here is simulated.
- Limits the article states: the fast and intermediate neurons' spikes cannot be triggered by current at the soma, so no spike threshold could be measured there ([[Azevedo 2020#^c07]]); spikes in the slow neuron became very small in large depolarisations and were hard to detect ([[Azevedo 2020#^c19]]); the preparation is dissected and fixed, and the leg is loaded only by a force probe or hangs free.

## Claims

- Liquid junction potential: the membrane voltages are corrected by subtracting 13 mV, so the reported resting potentials are 13 mV more negative than the raw record. ^c01
    - kind:: definition
    - where:: Materials and methods, "Whole-cell patch clamp electrophysiology"; Figure 2 legend
    - quote:: "The liquid junction potential for the whole cell recordings was −13 mV"
    - quote:: "We corrected the membrane voltages reported in the paper by post hoc subtraction of the junction potential."
    - about:: [[resting membrane potential]]
    - note:: The sign of the correction is not spelled out; it is the junction potential of the potassium aspartate internal solution against the saline, which the source gives as −13 mV ([[Azevedo 2020#^c01]] as printed). The correction is a subtraction of a number the text gives as negative.
- The intrinsic properties of the three motor neurons (resting potential, spontaneous firing rate, input resistance) were calculated from periods when the fly was not moving. ^c02
    - kind:: definition
    - where:: Figure 3 legend
    - quote:: "All intrinsic properties in C-E) were calculated from periods when the fly was not moving."
    - about:: [[resting membrane potential]], [[spontaneous firing rate]], [[input resistance]]
    - note:: "Not moving" is the fly not moving its leg, in a fly fixed in a holder; it is a rest of the leg, not a state of the whole brain.
- Resting membrane potential differs between the three tibia flexor motor neurons: −68 mV for the fast one, −60 mV for the intermediate one and −48 mV for the slow one. ^c03
    - kind:: measurement
    - where:: Results, "A gradient of electrophysiological and anatomical properties"; Figure 3C
    - quote:: "The average resting potential of fast motor neurons was lower (−68 mV) than that of intermediate (−60 mV) and slow (−48 mV) motor neurons (Figure 3C)."
    - about:: [[resting membrane potential]]
    - note:: Averages over n = 15 fast, 11 intermediate and 14 slow neurons; after the junction-potential correction of [[Azevedo 2020#^c01]]. Female flies, in vivo, room temperature.
    - bears-on:: [[Q016 resting state|Q016]]
- The fast and the intermediate tibia flexor motor neurons were silent at rest. ^c04
    - kind:: observation
    - where:: Results, "A gradient of electrophysiological and anatomical properties"; Figure 3D
    - quote:: "While the fast and intermediate neurons were silent at rest"
    - about:: [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
- The slow tibia flexor motor neuron fired about 30 Hz at rest. ^c05
    - kind:: measurement
    - where:: Results, "A gradient of electrophysiological and anatomical properties"; Figure 3D
    - quote:: "the slow neuron had a resting spike rate of approximately 30 Hz (Figure 3D)"
    - about:: [[spontaneous firing rate]], [[tonic inhibition]]
    - note:: Average over n = 14 slow neurons, in periods when the fly was not moving ([[Azevedo 2020#^c02]]). The figure's own range across cells was not looked at.
    - bears-on:: [[Q016 resting state|Q016]]
- Input resistance, from the response to a small hyperpolarising current of −5 pA before each trial, is 150 MΩ for the fast, 300 MΩ for the intermediate and 700 MΩ for the slow tibia flexor motor neuron. ^c06
    - kind:: measurement
    - where:: Results, "A gradient of electrophysiological and anatomical properties"; Figure 3E
    - quote:: "which we calculated from the voltage responses to small hyperpolarizing current injections before each trial (−5 pA)"
    - quote:: "The input resistance was 150 MΩ for fast motor neurons, 300 MΩ for intermediate motor neurons, and 700 MΩ for slow motor neurons."
    - about:: [[input resistance]]
    - note:: Whole-cell recording at the cell body, so the resistance includes the cell's own compartment as seen from the soma, with a patch pipette of about 12 MΩ ([[Azevedo 2020#^c02]]). Spans a factor of about 4.7 between the neurons (our arithmetic).
- Current injected at the cell body of the fast and the intermediate motor neuron failed to reliably trigger action potentials, whether the spikes were looked for at the cell body or at the axon. ^c07
    - kind:: observation
    - where:: Results, "A gradient of electrophysiological and anatomical properties"
    - quote:: "Current injection in the fast and intermediate neurons failed to reliably trigger action potentials, based on recordings from both the cell body (whole-cell) and axon (EMG)."
    - about:: [[spike threshold]]
    - note:: So no spike threshold or current-to-rate curve is given for these two neurons. Their spikes were evoked instead by light on Chrimson in their dendrites ([[Azevedo 2020#^c09]]).
- The authors attribute the failure of current to fire the fast and intermediate neurons to intrinsic features that electrically isolate the cell body from the spike initiation zone. ^c08
    - kind:: interpretation
    - where:: Results, "A gradient of electrophysiological and anatomical properties"
    - quote:: "This is likely because of intrinsic morphological or electrophysiological properties that electrically isolate the soma from the spike initiation zone"
    - about:: [[spike threshold]], [[input resistance]]
    - note:: The text says "likely"; it is not tested. A consequence for a point model: a cell body recording need not say where the spike is made.
- Light on Chrimson in the dendrites of the fast and intermediate motor neurons, in 10 to 20 ms flashes of increasing intensity, produced increasing numbers of spikes. ^c09
    - kind:: observation
    - where:: Results, "A gradient of force per spike across motor neurons"
    - quote:: "Brief (10–20 ms) flashes of increasing intensity produced increasing numbers of spikes, corresponding spikes in the EMG, and movement of the tibia"
    - about:: [[spike threshold]]
    - note:: An experimenter's input (optogenetic), not the fly at rest.
- Injected current in the slow motor neuron effectively modulated its spike rate. ^c10
    - kind:: observation
    - where:: Results, "A gradient of electrophysiological and anatomical properties"; Figure 3B
    - quote:: "By contrast, injecting current into the slow neuron effectively modulated the spike rate (Figure 3B)."
    - about:: [[spontaneous firing rate]], [[spike-frequency adaptation]]
    - note:: The text gives no current-to-rate numbers and no statement about adaptation to a steady current; Figure 4C shows rates for several steps, not looked at.
- Bath-applied 1 μM MLA, an antagonist of nicotinic acetylcholine receptors, lowered the spontaneous firing rate of slow motor neurons and reduced the resting force on the probe by about 1.5 μN, about 15% of the fly's weight. ^c11
    - kind:: measurement
    - where:: Results, "A gradient of force per spike across motor neurons"; Figure 4C
    - quote:: "Bath application of 1 μM MLA, an antagonist of nicotinic acetylcholine receptors, led to a decrease in the spontaneous firing rate and reduced the resting force on the probe by ~1.5 μN, or ~15% of the fly’s weight (Figure 4C)."
    - about:: [[spontaneous firing rate]], [[acetylcholine]]
    - note:: The text gives no new rate. MLA is also described as acting on the whole VNC: "to block cholinergic transmission in the VNC" (Methods), so the drug is not specific to input to this neuron.
    - bears-on:: [[Q016 resting state|Q016]]
- The authors conclude that the spontaneous firing of slow motor neurons is set by excitatory synaptic input. ^c12
    - kind:: interpretation
    - where:: Results, "A gradient of force per spike across motor neurons"
    - quote:: "This suggests that the spontaneous firing rate in slow motor neurons is set by excitatory synaptic input."
    - about:: [[spontaneous firing rate]], [[acetylcholine]], [[tonic inhibition]]
    - note:: From MLA ([[Azevedo 2020#^c11]]); it does not exclude intrinsic pacemaking in the part not blocked, since the rate fell but its end value is not given in the text.
    - bears-on:: [[Q016 resting state|Q016]]
- Hyperpolarising slow motor neurons made the fly let go of the force probe, that is, lowered the applied force; zero spikes in the fast and the intermediate neurons did not move the probe. ^c13
    - kind:: observation
    - where:: Figure 4 legend, (F)
    - quote:: "zero spikes in fast (n = 7) and intermediate neurons (n = 6) does not cause probe movement, but that hyperpolarization in slow motor neurons (n = 9) causes the fly to let go of the probe, that is, decreases the applied force"
    - about:: [[tonic inhibition]], [[spontaneous firing rate]]
    - note:: What the fast and the intermediate neurons' silence at rest holds, and what the slow neuron's firing holds up, in the leg.
- No fly kept a resting force on the probe for longer than 5 s that would need sustained firing of the fast or the intermediate neurons. ^c14
    - kind:: observation
    - where:: Results, "A gradient of force per spike across motor neurons"
    - quote:: "we did not observe that flies maintained sufficient resting force on the probe (>5 s) to require sustained firing of fast or intermediate neurons (Figure 1E)"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
    - note:: Stated about the force probe preparation and muscle imaging, not about the recorded neurons' rates.
- The membrane potential of each tibia flexor motor neuron followed the probe's movement, including in periods with no spikes, so neurons that are not spiking still receive synaptic input. ^c15
    - kind:: observation
    - where:: Results, "Motor neurons are recruited in a temporal sequence from weakest to strongest"; Figure 5A–C
    - quote:: "The membrane potential of each tibia flexor motor neuron reflected probe movement, even during periods of purely subthreshold activity (Figure 5A–C)."
    - quote:: "This shows that motor neurons that are not currently spiking are receiving synaptic input that, if shared across the motor pool, could drive other motor neurons to spike"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - note:: The second quote is the authors' reading; the first is the observation. The input may be premotor or proprioceptive (their words).
- In the dark the fly tended not to move its leg, and it began to struggle and move its leg as soon as the blue light for the calcium sensor came on. ^c16
    - kind:: observation
    - where:: Materials and methods, "Calcium imaging"
    - quote:: "In the dark, the fly tended not to move its leg. However, the fly began to struggle and move its leg as soon as the blue epifluorescent light turned on to excite the calcium sensor."
    - about:: [[spontaneous behaviour]]
    - note:: A fixed fly with the thorax opened or the leg glued; the leg movements recorded as "spontaneous" were evoked by the imaging light (and in some trials by caffeine).
- The slow motor neuron was silent only when the tibia was extending or fully extended; otherwise it was firing. ^c17
    - kind:: observation
    - where:: Results, "Motor neurons are recruited in a temporal sequence from weakest to strongest"
    - quote:: "the only period during which slow motor neurons were silent was when the tibia was extending (negative probe velocity) or fully extended (zero probe position)"
    - about:: [[spontaneous firing rate]], [[tonic inhibition]]
    - note:: In flies pulling on the force probe, nine slow neurons.
- A small share of intermediate-neuron spikes were not preceded by a spike in the slow neuron: 110 of 3082 spikes. ^c18
    - kind:: measurement
    - where:: Figure 5—figure supplement 1 legend, (C)
    - quote:: "We found that a small number of intermediate neurons were not preceded by slow neuron spikes (N = 110/3082 spikes)."
    - about:: [[spontaneous firing rate]], [[tonic inhibition]]
    - note:: "Preceded" is within the 30 ms before the spike, from paired recordings. 3.6% (our arithmetic).
- Where the order of recruitment was broken, it happened when the leg was unloaded and waving quickly, and the slow motor neuron's spike rate appeared to be held down by inhibition. ^c19
    - kind:: interpretation
    - where:: Results, "Motor neurons are recruited in a temporal sequence from weakest to strongest"; Figure 5—figure supplement 1D
    - quote:: "The exceptions occurred when the fly was rapidly waving its leg, rather than pulling on the force probe. In these cases, the slow motor neuron spike rate appeared to be suppressed by inhibition."
    - about:: [[tonic inhibition]], [[spontaneous firing rate]]
    - note:: Inhibition is inferred from the rate, not measured as an inhibitory potential in the text.
    - bears-on:: [[Q016 resting state|Q016]]
- Spikes in the slow motor neuron became very small and hard to identify during large current injections and the depolarisation they caused; the authors do not think the neurons entered depolarisation block. ^c20
    - kind:: observation
    - where:: Materials and methods, "Spike detection from whole-cell recordings and EMG recordings"
    - quote:: "during large current injections and the resulting depolarization, the spikes became very small and difficult to identify (Figure 4). High frequency spikes were clear in the raw voltage, and the leg moved, so we do not believe the neurons entered depolarization block."
    - about:: [[spike threshold]], [[network stability]]
    - note:: Subject nearest: no note on spike amplitude or depolarisation block.
- Prolonged self-generated flexion could depolarise slow motor neurons enough to make spikes hard to detect, which the authors suppose is from large synaptic conductances that lowered input resistance. ^c21
    - kind:: interpretation
    - where:: Materials and methods, "Spike detection from whole-cell recordings and EMG recordings"
    - quote:: "prolonged self-generated flexion could also depolarize slow motor neurons to the point that spike detection was difficult, we speculate because of large synaptic conductances that decreased input resistance"
    - about:: [[input resistance]], [[synaptic strength per contact]]
    - note:: A speculation, not tested in the text; it says synaptic drive can lower the input resistance, which the model fixes as constant.
- Passive extension of the tibia caused excitatory postsynaptic potentials in all three flexor motor neurons, largest in slow and smallest in fast motor neurons. ^c22
    - kind:: observation
    - where:: Results, "A gradient of sensory input to motor neurons"; Figure 6C–D
    - quote:: "Passive extension of the tibia caused excitatory postsynaptic potentials (PSPs) in all three flexor motor neurons, a response known as a resistance reflex. PSP amplitude was largest in slow motor neurons and smallest in fast neurons (Figure 6C–D)."
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
    - note:: Subject nearest: no note on the amplitude of a sensory input. The amplitude of a response is not a per-contact quantity: the number of contacts is not given. The text gives no mV values for the three cells.
- The slope of the rising phase of the PSP grew with the rate of extension. ^c23
    - kind:: observation
    - where:: Results, "A gradient of sensory input to motor neurons"
    - quote:: "The slope of the rising phase of the PSP increased with the rate of extension."
    - about:: [[synaptic time constant]]
    - note:: No time constants are given.
- In the fast and the intermediate neurons the sensory-evoked PSPs typically did not make them spike, while the firing rate of slow motor neurons was significantly modulated; feedback-evoked spikes were never seen in fast motor neurons. ^c24
    - kind:: observation
    - where:: Results, "A gradient of sensory input to motor neurons"
    - quote:: "In the fast and intermediate neurons, sensory-evoked PSPs typically failed to elicit spikes, whereas the firing rate of slow motor neurons was significantly modulated."
    - quote:: "but we never observed feedback-evoked spikes in fast motor neurons"
    - about:: [[spike threshold]], [[spontaneous firing rate]]
- The slow motor neuron's firing rate changed significantly for a 1° change in tibia angle. ^c25
    - kind:: measurement
    - where:: Results, "A gradient of sensory input to motor neurons"; Figure 6F
    - quote:: "Slow motor neurons were exceptionally sensitive to passive tibia movement: a 1° change in tibia angle resulted in a significant change in firing rate (Figure 6F)."
    - about:: [[spontaneous firing rate]], [[spike-frequency adaptation]]
    - note:: The size of the change in Hz is not in the text.
- Fast and slow motor neurons hyperpolarised slightly at the onset of flexion, while intermediate neurons depolarised once the flexion event ended. ^c26
    - kind:: observation
    - where:: Results, "A gradient of sensory input to motor neurons"; Figure 6E
    - quote:: "Fast and slow motor neurons both hyperpolarized slightly at flexion onset, while intermediate neurons depolarized once the flexion event ceased (Figure 6E)."
    - about:: [[sign of transmission]]
- Occasionally the sign of the proprioceptive PSP reversed: extension, usually exciting, produced an inhibitory PSP, typically when the fly was actively moving as the stimulus came. ^c27
    - kind:: observation
    - where:: Results, "A gradient of sensory input to motor neurons"; Figure 6—figure supplement 1C
    - quote:: "In most instances, tibia extension led to excitatory responses in flexor motor neurons. But occasionally, typically when the fly was actively moving as the stimulus was delivered, extension produced an inhibitory PSP."
    - about:: [[sign of transmission]]
    - note:: The same connection changes sign with the state of the animal; a sign set by the sending neuron's transmitter alone cannot give this. The text gives no mechanism.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- A recording from a motor neuron in the R81A06-Gal4 line rested at −67 mV; passive flexion hyperpolarised it and extension caused an 8 mV EPSP. ^c28
    - kind:: measurement
    - where:: Figure 4—figure supplement 1 legend, (C)
    - quote:: "The neuron rests at −67 mV. Passive flexion of the leg (60 μm = 8°) hyperpolarizes the intermediate neuron in R81A06-Gal4. Extension causes an 8 mV EPSP."
    - about:: [[resting membrane potential]], [[sign of transmission]]
    - note:: A single example trial of one cell.
- Other flexor motor neurons, one example each, rested at −55 mV and did not spike at rest; at about −53 mV with a spontaneous rate of 12 Hz; at about −51 mV with 28 Hz and an input resistance of 486 MΩ. ^c29
    - kind:: measurement
    - where:: Figure 4—figure supplement 1 legend, (E), (H), (K)
    - quote:: "This neuron rested at −55 mV and did not spike at rest."
    - quote:: "This neuron rested around −53 mV, with a spontaneous spike rate of 12 Hz."
    - quote:: "This neuron rested around −51 mV, with a spontaneous spike rate of 28 Hz, an input resistance of 486 MΩ"
    - about:: [[resting membrane potential]], [[spontaneous firing rate]], [[input resistance]]
    - note:: Three single cells, not averages. The −55 mV cell did not spike at rest and could be made to spike by current, unlike the fast and intermediate cells of [[Azevedo 2020#^c07]].
- The other tibia flexor neurons recorded had no more extreme properties than the fast and the slow neurons shown, and showed the same relation of morphology, intrinsic properties and force. ^c30
    - kind:: observation
    - where:: Results, "A gradient of force per spike across motor neurons"
    - quote:: "We recorded from several other motor neurons controlling tibia flexion, none of which had more extreme properties than the fast and slow motor neurons in Figure 4."
    - about:: [[resting membrane potential]], [[spontaneous firing rate]], [[input resistance]]
    - note:: The number of those other cells is not given in the text.
- Each of the three motor neurons was stereotyped across flies in its anatomy, physiology and function. ^c31
    - kind:: observation
    - where:: Discussion, "Organization of motor pools controlling the Drosophila tibia"
    - quote:: "Each of these motor neurons was stereotyped across flies in its anatomy, physiology, and function."
    - about:: [[resting membrane potential]], [[spontaneous firing rate]]
    - note:: No measure of the spread between flies is given in the text.
- The authors conclude that a systematic relationship holds between a motor neuron's anatomy, input resistance, resting potential and spontaneous firing rate. ^c32
    - kind:: interpretation
    - where:: Results, "A gradient of electrophysiological and anatomical properties"
    - quote:: "Overall, our electrophysiological characterization of tibia flexor motor neurons (Figures 2, 3) revealed a systematic relationship between motor neuron anatomy, input resistance, resting membrane potential, and spontaneous firing rate."
    - about:: [[resting membrane potential]], [[input resistance]], [[spontaneous firing rate]]
    - note:: Three identified cells and a few others in a motor pool of about 15 for the tibia flexor; it is a result for leg motor neurons, and nothing says that the same holds for interneurons. The model's giving every neuron the same constants cuts against this gradient.
- The authors find no GABAergic axons in the fly leg: a Gad1-Gal4 line for GABAergic neurons does not label any axons there, so the motor neurons do not inhibit the leg muscles directly. ^c33
    - kind:: observation
    - where:: Discussion, "Organization of motor pools controlling the Drosophila tibia"
    - quote:: "we found that a transgenic line for GABAergic neurons (*Gad1-Gal4*; [Diao et al., 2015]) does not label any axons in the *Drosophila* leg (data not shown)"
    - about:: [[GABA]], [[sign of transmission]]
    - note:: Data not shown; stated again as "we saw no expression in the leg" in the author response. The statement is about motor neuron axons only.

## Leads

- Sasaki and Burrows 1998 (as cited): the locust tibia flexor motor neurons, whose soma is electrically isolated from the spike initiation zone, and a gradient of intrinsic properties.
- Gouwens and Wilson 2009 (as cited): the liquid junction potential of −13 mV used here.
- Gabriel and Büschges 2007 (as cited): subthreshold input shared across a motor pool in the stick insect.
- Mamiya et al. 2018 (as cited): femoral chordotonal neurons that encode position, movement and vibration of the femur-tibia joint, the source of the proprioceptive input here.
- Baek and Mann 2009, Brierley et al. 2012 (as cited): the number of tibia flexor motor neurons and their development; Schmid et al. 1999 and Witten and Truman 1998 (as cited): holometabolous insects have no inhibitory motor neurons.
- Tuthill and Wilson 2016b (as cited): the preparation for in vivo whole-cell recording in the VNC.
- Menelaou and McLean 2012 (as cited): slow motor neurons dropping out in fast swimming in zebrafish, as the inhibition of [[Azevedo 2020#^c19]].
- Dryad data of the article, https://doi.org/10.5061/dryad.76hdr7stb, not fetched: the individual cells' resting potentials, rates and input resistances behind Figure 3C to E, and the traces of Figures 2 to 6.
- Not put as claims, outside the matter: force per spike, the saturation of force with spike number, the time to half force (about 8.5 ms), the calcium imaging of muscles, and the optogenetic walking experiments (activating the intermediate neuron made stationary flies start walking, and the control's laser light also raised the chance of starting).

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.56754
- By Europe PMC's record: A size principle for recruitment of <i>Drosophila</i> leg motor neurons. *eLife*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7347388.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7347388.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 1, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 10
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC7347388.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `elife-56754-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/56754/elife-56754-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 51 files, 448.0 MB. 34 are images (the article's figures among them).
- The other files: `elife-56754-transrepform.pdf`, `elife-56754-video1-pmcvs_normal.mp4`, `elife-56754-video1.mp4`, `elife-56754-video2-pmcvs_normal.mp4`, `elife-56754-video2.mp4`, `elife-56754-video3-pmcvs_normal.mp4`, `elife-56754-video3.mp4`, `elife-56754-video4-pmcvs_normal.mp4`, `elife-56754-video4.mp4`, `elife-56754-video5-pmcvs_normal.mp4`, `elife-56754-video5.mp4`, `elife-56754-video6-pmcvs_normal.mp4`, `elife-56754-video6.mp4`, `elife-56754-video7-pmcvs_normal.mp4`, `elife-56754-video7.mp4`, `elife-56754-video8-pmcvs_normal.mp4`, `elife-56754-video8.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data and software availabilityData will be made available from the authors website. Acquisition code is available at https://github.com/tony-azevedo/FlySound. Analysis code is available at https://github.com/tony-azevedo/FlyAnalysis. Data availabilityAll data is publicly available on Dryad https://doi.org/10.5061/dryad.76hdr7stb.The following dataset was generated:Azevedo AW, Dickinson ES, Gurung P, Venkatasubramanian L, Mann R, Tuthill JC. 2020. Data for: A size principle for recruitment of Drosophila leg motor neurons. Dryad Digital Repository. Data Availability StatementData will be made available from the authors website. Acquisition code is available at https://github.com/tony-azevedo/FlySound. Analysis code is available at https://github.com/tony-azevedo/FlyAnalysis.All data is publicly available on Dryad https://doi.org/10.5061/dryad.76hdr7stb.The following dataset was generated:Azevedo AW, Dickinson ES, Gurung P, Venkatasubramanian L, Mann R, Tuthill JC. 2020. Data for: A size principle for recruitment of Drosophila leg motor neurons. Dryad Digital Repository."
- https://github.com/tony-azevedo/FlySound: cloned into `repo/FlySound/` at d9f18ffa3b2a13c7c8434450191e08be436d6d08 (2026-08-21), 641 MB, licence file `LICENSE`. Not run.
- https://github.com/tony-azevedo/FlyAnalysis: cloned into `repo/FlyAnalysis/` at c68159f1f7a4ecc957c708ae8411fd2550482f63 (2026-05-14), 8 MB, licence file `LICENSE`. Not run.
- https://doi.org/10.5061/dryad.76hdr7stb: not fetched: Dryad hands files out to a browser only

### Still wanted

- https://doi.org/10.5061/dryad.76hdr7stb: not fetched: Dryad hands files out to a browser only

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-56754-transrepform.pdf` → `elife-56754-transrepform.md` beside it: 5,215 characters from 2 pages.
