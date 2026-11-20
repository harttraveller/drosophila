---
kind: source
key: tainton-heap-2020
title: "A paradoxical kind of sleep in Drosophila melanogaster"
authors: Tainton-Heap LAL, Kirszenblat LC, Notaras ET, Grabowska MJ, Jeans R, Feng K, Shaw PJ, van Swinderen B
year: 2021
journal: Current Biology
doi: 10.1016/j.cub.2020.10.081
stage: partial
text: paper/PMC8993047.md
conditions: Female D. melanogaster, 3 to 5 days old, reared at 25 °C; pan-neuronal nuclear GCaMP6f (nlsGCaMP6f), two-photon imaging of 18 slices of the central brain at 3.3 Hz in tethered flies on an air-supported ball, brain bathed in extracellular fluid at room temperature; spontaneous sleep after 24 h of sleep deprivation (n=7 flies), and optogenetic activation of R23E10 (dorsal fan-shaped body) neurons; a neuron is "active" by a calcium-signal criterion, not by spikes.
read: 2026-11-20, for the model's footing; Summary, Results (all sections), Discussion and the STAR Methods (imaging analysis, convolution of calcium signals) read; the figures were not seen and the supplementary figures are not in the text; from the publisher's XML.
---
Calcium imaging of thousands of neuronal cell bodies across the central brain of tethered flies over hours, in spontaneous wake and sleep and during sleep induced by optogenetic activation of dorsal fan-shaped body neurons. The share of neurons counted as active, their pairwise correlations and the overlap of the sets of active neurons are compared between states. The fraction of cells counted active is a property of a threshold on calcium fluorescence, not a firing rate.

## Conditions

- Animal: *Drosophila melanogaster*, adult females, 3 to 5 days old, reared at 25 °C and 50% humidity on a 12:12 light/dark cycle.
- Two-photon imaging (920 nm) of nuclear-localised GCaMP6f under a pan-neuronal driver (Nsyb-LexA), 18 z-slices 6 μm apart over about 100 μm depth from the top of the brain, 3.3 Hz volume rate, ROIs 15 pixels or smaller (one neuron's soma); field 667 x 667 μm.
- Flies tethered on an air-supported ball, behaviour filmed; sleep defined as more than 5 min of immobility. Brain bathed in oxygenated extracellular fluid at room temperature after the cuticle and perineural sheath were removed; one hour of recovery before recording.
- Spontaneous sleep: flies sleep deprived for 24 h beforehand; recordings of 2 to 2.8 h; n=7 flies (n=9 for the waking-average baseline).
- dFB activation: R23E10-Gal4 > CsChrimson, flies fed all-trans retinal; 617 nm light; n=9 to 11 flies depending on the experiment.
- A neuron is "active" when its z-scored trace exceeds 3 standard deviations in 7 of any 10 consecutive frames: [[Tainton-Heap 2020#^c01]].
- Not stated: the sex ratio is all female; the room temperature has no number.
- Limit the authors state: the imaging is of cell bodies, and it is unclear what aspect of signalling the calcium peaks represent.

## Claims

- A neuron is counted as active in a recording when its z-scored fluorescence exceeds 3 standard deviations of its mean in at least 7 of any 10 consecutive frames. The "% active" figures in this article are the share of ROIs meeting this rule. ^c01
    - kind:: definition
    - where:: STAR Methods, Imaging analysis
    - quote:: "If the value of any of these summing events was greater or equal to seven (indicating a fluorescent change of > 3 standard deviations in 7/10 time frames), a neuron was deemed to be active."
    - about:: [[ongoing brain activity]]
    - note:: A threshold on a nuclear calcium signal at 3.3 Hz. It is not a spike count and not a firing rate, and the authors say the criterion limits the overlap they find between epochs.
- About a quarter of the imaged neurons were active in waking flies, and the share was not different between wake and sleep when all sleep was pooled: 24.05 ± 4.25 % in wake and 23.21 ± 9.790 % in sleep (n=7, p = 0.6875, Mann-Whitney U test). ^c02
    - kind:: measurement
    - where:: Results, "Wake and sleep both include epochs of high and low neural activity"
    - quote:: "average % active wake = 24.05 ± 4.25, average % active sleep = 23.21% ± 9.790; n=7, p = 0.6875, Mann–Whitney U test"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Female flies tethered on a ball, after 24 h of sleep deprivation. "Active" is the calcium criterion of ^c01.
- Within a sleep bout the share of active neurons varied from bout to bout and fell as sleep went on: early sleep (0 to 5 min) resembled average waking activity, and in late sleep (more than 10 min) activity was typically lowest. ^c03
    - kind:: observation
    - where:: Results, "Wake and sleep both include epochs of high and low neural activity"; Figure 1J,K
    - quote:: "After the last detected movement, neural activity reverts to average wake-like levels during early (0–5 min) sleep and then decreases as sleep progresses"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: No percentages are given in the text for the sleep stages; they are in Figure 1K, which was not seen.
- Activity falls in the 5 minutes before a fly stops moving, while the fly is still behaviourally awake, and returns to average waking levels once it wakes. ^c04
    - kind:: observation
    - where:: Results, "Wake and sleep both include epochs of high and low neural activity"; Figure 1J,K
    - quote:: "in the 5 minutes immediately preceding sleep, activity levels drop even though the fly is still behaviorally ‘awake’"
    - quote:: "Once a fly wakes up, neural activity resembles average wakefulness again"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- Connectivity among active neurons, taken as the mean degree of a graph of significant pairwise correlations, followed the activity level across sleep stages, and over all sleep epochs combined it was lower in sleep than in wake. ^c05
    - kind:: observation
    - where:: Results, "Wake and sleep both include epochs of high and low neural activity"; Figure 1L,M
    - quote:: "found that they mirrored neural activity levels (Figure 1L)"
    - quote:: "we found significantly decreased connectivity among active neurons during sleep compared to wake (Figure 1M)"
    - about:: [[ongoing brain activity]]
    - note:: An edge is a correlation above the 99th percentile of correlations among temporally shuffled traces (STAR Methods). No numbers are given in the text.
- Neurons active in one 5-minute waking epoch were active again in another waking epoch only to a limited degree: the overlap between three successive 5 min waking epochs was 23% on average. ^c06
    - kind:: measurement
    - where:: Results, "Wake and sleep both include epochs of high and low neural activity"; Figure 2D,F
    - quote:: "found that this was 23% on average (Figure 2D, F)"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The authors say this is partly a consequence of the activity criterion and of the calcium signal properties, so it is not a measure of how many cells fire.
- The few neurons that stayed active in late sleep were largely cells that were also active in wake (60%, more than the waking average), while early and late sleep shared almost none (5%). ^c07
    - kind:: measurement
    - where:: Results, "Wake and sleep both include epochs of high and low neural activity"; Figure 2F
    - quote:: "the fewer neurons that remained active during late sleep were largely comprised of cells that were also observed to be active during wake (60%, significantly more than the waking average, Figure 2F)"
    - quote:: "early and late sleep were almost completely non-overlapping (5%)"
    - about:: [[ongoing brain activity]]
    - note:: The authors add that overlap may be less likely between epochs with fewer active neurons.
- Bouts of immobility of 1 to 5 min, shorter than the 5-minute sleep criterion, showed wake-like levels of neural activity, preceded by lower activity. ^c08
    - kind:: observation
    - where:: Results, "Short bouts of immobility (1–5min) are active sleep bouts"; Figure 3E
    - quote:: "1–5min bouts of immobility resembled early ‘active’ sleep, with wake-like levels of neural activity immediately preceded by lower levels of neural activity"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- Freely walking flies in glass tubes accumulated about 30 minutes a day of 1 to 5 min immobility bouts during the day and 20 minutes at night. ^c09
    - kind:: measurement
    - where:: Results, "Short bouts of immobility (1–5min) are active sleep bouts"; Figure 3H
    - quote:: "flies display a cumulative total of ~30 minutes of 1–5 min short sleep bouts during the day and 20 minutes at night"
    - about:: [[spontaneous behaviour]]
    - note:: Measured with the DART system in a different group of freely walking flies; sex, number and temperature are not given in the text beyond the Methods (virgin females, 3 to 5 days, 65 mm tubes).
- Behavioural responsiveness to a vibration was already significantly lower within the first 5 minutes of quiescence in freely walking flies. ^c10
    - kind:: observation
    - where:: Results, "Short bouts of immobility (1–5min) are active sleep bouts"; Figure 3I
    - quote:: "average behavioral responsiveness is already significantly lower within the first 5 minutes of quiescence"
    - about:: [[spontaneous behaviour]]
- Optogenetic activation of dorsal fan-shaped body neurons (R23E10) made flies quiescent and unresponsive to air puffs, with responsiveness lowest after five minutes of activation, and flies woke rapidly when the activation stopped. ^c11
    - kind:: observation
    - where:: Results, "dFB-induced sleep resembles wakefulness"; Figure 4E,F
    - quote:: "reaching a nadir of non-responsiveness after five minutes of dFB activation"
    - quote:: "When optogenetic activation was stopped, flies rapidly awakened"
    - about:: [[spontaneous behaviour]]
    - note:: An experimenter's input (a driver of neurons), not a spontaneous state; the result is labelled as one obtained with activation.
- During optogenetic activation of the dFB, with flies quiescent and unresponsive, average neural activity (% active neurons) did not change from wake, and neither did the mean degree of connectivity; this stayed so after 15 minutes of activation. ^c12
    - kind:: observation
    - where:: Results, "dFB-induced sleep resembles wakefulness"; Figure 4G,H; Figure S3D,E
    - quote:: "was not associated with any significant change in average neural activity levels in the brain (Figure 4G)"
    - quote:: "neural activity levels remained no different from waking even after 15 minutes of induced sleep"
    - quote:: "There was also no change in the connectivity of active neurons during induced sleep, compared to baseline waking"
    - about:: [[ongoing brain activity]]
    - note:: Experimenter's input: held optogenetic drive of R23E10 neurons. The authors caution that longer recordings might show decreased activity, as in their attention experiments, and that cell-body calcium may not reflect other compartments.
- The sets of active neurons turned over almost completely between wake and dFB-induced sleep: 2 to 3% overlap between 5 minutes of induced sleep and wake, and 21% between induced sleep and the 5 minutes of wake after it. ^c13
    - kind:: measurement
    - where:: Results, "dFB-induced sleep resembles wakefulness"; Figure 4K
    - quote:: "We found little overlap (2–3%) between 5min of dFB-induced sleep and wake, but more overlap between induced sleep and the 5 min of wake post-sleep (recovery, 21%)"
    - about:: [[ongoing brain activity]]
    - note:: Experimenter's input. A waking baseline for this experiment was taken from separate flies imaged for 15 min of wake.
- Neurons that responded to a flickering 405 nm stimulus in wake almost never responded to the same stimulus during dFB-induced sleep, while the total share of active neurons did not fall. ^c14
    - kind:: observation
    - where:: Results, "dFB-induced sleep results in a loss of responses in visually-responsive neurons"; Figure 6E
    - quote:: "neurons that responded to the UV stimulus during wakefulness almost never responded to the UV stimulus during dFB-induced sleep"
    - quote:: "dFB-induced sleep did not decrease neural activity in the fly brain"
    - about:: [[ongoing brain activity]]
    - note:: Experimenter's input. The loss of response was not a red-light effect (control flies without retinal responded).
- Visually responsive neurons in the central brain kept a low level of spontaneous activity in wake and in dFB sleep, so they were not silenced. ^c15
    - kind:: observation
    - where:: Results, "dFB-induced sleep results in a loss of responses in visually-responsive neurons"; Figure 6E (right)
    - quote:: "Visually responsive neurons nevertheless maintained a low level of spontaneous activity during wakefulness and dFB sleep"
    - about:: [[ongoing brain activity]]
- Of the neurons responsive to the visual stimulus, 40% were also active under dFB activation, against 5% overlap with the neurons spontaneously active in wake. ^c16
    - kind:: measurement
    - where:: Results, "dFB-induced sleep results in a loss of responses in visually-responsive neurons"; Figure 6G
    - quote:: "40% of visually responsive neurons were also dFB-active neurons (Figure 6G, and see example in Figure 6D, bottom trace), which was significantly more than the average overlap with wake-active neurons (5%)"
    - about:: [[ongoing brain activity]]
    - note:: Experimenter's input.
- Spontaneous sleep in the fly is dynamic, with an early wake-like active stage and a later less active deep stage, and wake-like sleep is often preceded by sleep-like wake, so a behavioural state can be confounded with brain activity. ^c17
    - kind:: interpretation
    - where:: Discussion
    - quote:: "We uncovered different sleep stages, including an early ‘wake-like’ active stage and a later less active ‘deep’ sleep stage."
    - quote:: "‘wake-like sleep’ is often preceded by ‘sleep-like wake’"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- Whether dFB-induced sleep has the physiology of spontaneous sleep is uncertain: flies wake almost immediately when activation stops, and are deeply unresponsive at once, unlike the progression after spontaneous sleep onset. ^c18
    - kind:: interpretation
    - where:: Discussion
    - quote:: "These discrepancies with spontaneous sleep highlight that current optogenetic approaches to activating circuits may not always be physiologically accurate"
    - about:: [[spontaneous behaviour]]
- Drug-induced deep sleep in flies shows decreased neural activity, which the authors take to suggest a GABA-driven mechanism holding the brain quiet. ^c19
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Decreased neural activity during drug-induced ‘deep’ sleep in flies [[21], [26]] suggests a conserved GABA-driven regulatory mechanism that promotes prolonged neural quiescence"
    - about:: [[tonic inhibition]], [[GABA]]
    - note:: The decrease is reported from other studies (refs 21 and 26), not measured here; kept as the authors' interpretation.
- A kernel of the nuclear GCaMP6f response was built from 70 activity events in 10 flies and convolved with trains of action potentials at 1, 0.5, 0.2 and 0.1 Hz, giving the calcium signal a neuron firing at those rates might produce, for comparison with the recorded traces. ^c20
    - kind:: model
    - where:: STAR Methods, Convolution of calcium signals
    - quote:: "four binary vectors were created, spanning 120 seconds with action potential events incorporated from 30–60s, with the firing rates 1Hz, 0.5Hz, 0.2Hz and 0.1Hz"
    - quote:: "This convolved signal represents potential GCaMP6f dynamics, based on the kinematics of the GCaMP6f response and the likely firing rates of a given neuron."
    - about:: [[spontaneous firing rate]]
    - note:: The four rates are the inputs of an illustration, not measured firing rates; the text gives no result of the comparison (it is in a supplementary figure, not seen).

## Leads

- Local field potential recordings in the fly brain showing distinct electrical activity in sleep (the article's references 26, 30 and 31), to be read there.
- Arousal thresholds of freely walking flies already higher after 1 minute of immobility (reference 31), and the DART system (reference 34).
- Decreased neural activity during drug-induced (THIP) sleep (references 21 and 26) and dFB neurons' membrane potential setting a sleep threshold (references 23 to 25).
- The dFB producing theta-like (7 to 10 Hz) oscillation when activated (references 26 and 35).
- The article's supplementary figures (S1 to S6, including S2C-F on the calcium signal properties, S3D,E on 15-minute activation) and three supplementary files were not given.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2020.10.081
- By Europe PMC's record: A Paradoxical Kind of Sleep in Drosophila melanogaster. *Current biology : CB*, 2021. Open access: no.
- Directory: paper/
    - `PMC8993047.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC8993047.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "Resource AvailabilityLead ContactFurther information and requests for resources can be directed and fulfilled by the Lead Contact, Bruno van Swinderen (b.vanswinderen@uq.edu.au). Materials AvailabilityThis study did not generate new unique reagents. Data and Code AvailabilityThe data underpinning the publication is stored in the University of Queensland Research Data Management (UQRDM) via UQ eSpace, the institutional data storage repository of the University of Queensland (UQ).The metadata in UQ eSpace is indexed by common search engines (e.g., Google) as well as by Research Data Australia (the national data discovery platform) and also by Data Citation Index. Matlab analysis scripts used in this study are available from the Lead Contact upon request."

### Still wanted

- the supplementary files (3 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2020.10.081): the text is in
