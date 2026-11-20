---
kind: source
key: dallmann-2026
title: "A dedicated brain circuit controls forward walking in Drosophila"
authors: Dallmann CJ, Iqbal FM, Liebscher S, Erginkaya M, Liessem S, Sauer EL, Soyka H, Cascino-Milani F, Goldammer J, Ito K, Ache JM
year: 2026
journal: bioRxiv (preprint, posted 2026-01-04)
doi: 10.64898/2026.01.04.697356
stage: partial
text: paper/a-dedicated-brain-circuit-controls-forward-walking-in-drosophila.md
conditions: Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.
read: 2026-11-20, for the model's footing; the Results on RRN activity (section "RRN activity represents a walking drive"), the connectome parts of the Results and the Methods (electrophysiology, connectome analysis); from a PDF, numbers looked at on the page (page 12, the spike rates).
---
Whole-cell recordings from the two Roadrunner neurons (RRN), a cholinergic pair of central brain neurons that drive forward walking when activated, were made in tethered flies at rest, walking, walking against a held ball and flying. The connectome (FAFB/FlyWire) was used to find the circuit from RRN to descending neurons, with a sign rule by transmitter to estimate net excitation over two hops.

## Conditions

- Animal: *Drosophila melanogaster*, raised on standard cornmeal and molasses medium at 25 °C, 60% humidity, 12:12 h light:dark. Genotypes are in Supplementary Table 2 (not read).
- Electrophysiology: females 2 to 5 days old; cold-anaesthetised, head glued to a pyramid-shaped holder, proboscis glued, posterior head opened; collagenase to the RRN soma; patch electrodes 7 to 12 MΩ; recorded at 20 kHz. Intracellular saline: 40 mM potassium aspartate, 10 mM HEPES, 1 mM EGTA, 4 mM MgATP, 0.5 mM Na3 GTP, 1 mM KCl, 260 to 275 mOsm, pH 7.3. Temperature of the recording: not stated.
- Behaviour on an air-supported ball (tracked at 50 Hz), side video at 150 Hz; flight induced by gentle air puffs, wingbeat by a tachometer. Walking was scored from ball speed (above 0.3 mm/s or 10 deg/s) with smoothing and hysteresis.
- Spikes detected by shape and amplitude with a threshold set by hand for each recording; spike rate is the spike train convolved with a Gaussian (sigma 150 ms).
- Numbers: 13 cells from 13 flies for rest against walking and for flight (11 for the flight transitions); 7 to 8 cells for walking attempts.
- Connectome: FAFB/FlyWire v783 (Connections Princeton No Threshold; neurotransmitter predictions; classification), MANC, BANC. Connections of fewer than five synapses excluded.
- Optogenetic and chemogenetic experiments are conditions of an experiment and are not taken as claims.

## Claims

- Roadrunner neurons (RRN) fired at about 6 Hz in stationary head-fixed female flies and at about 12 Hz while the flies walked on a ball. ^c01
    - kind:: measurement
    - where:: Results, "RRN activity represents a walking drive"; Figure 4b; page 12 looked at
    - quote:: "RRN had a baseline spike rate of about 6 Hz in stationary flies, which significantly increased to about 12 Hz when flies were walking"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Whole-cell recordings, 13 cells from 13 flies; tethered flies, so the walking is on a ball. The resting rate is of a cell that is not silent at rest.
- The spike rate of RRN rose before walking began, and changes in spike rate preceded changes in translational and angular speed by about 100 ms. ^c02
    - kind:: measurement
    - where:: Results, "RRN activity represents a walking drive"; Figure 4c,d
    - quote:: "Changes in spike rate preceded changes in translational and angular speed by about 100 ms"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
- RRN fired more during the fastest fifth of a fly's walking than during the slowest fifth. ^c03
    - kind:: measurement
    - where:: Results, "RRN activity represents a walking drive"; Figure 4e
    - quote:: "the spike rate was significantly higher during faster walking"
    - about:: [[spontaneous firing rate]]
    - note:: No rates are given in the text for the two groups; 13 cells from 13 flies.
- At the start of tethered flight the spike rate and the membrane potential of RRN fell strongly and stayed low throughout flight. ^c04
    - kind:: measurement
    - where:: Results, "RRN activity represents a walking drive"; Figure 4f,h
    - quote:: "The spike rate and membrane potential of RRN decreased strongly at the beginning of flight and remained low throughout flight"
    - about:: [[spontaneous firing rate]], [[resting membrane potential]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: 13 cells from 13 flies. No values of voltage or rate in flight are given in the text.
- The fall in RRN activity in flight is read as inhibition of RRN during flight. ^c05
    - kind:: interpretation
    - where:: Results, "RRN activity represents a walking drive"
    - quote:: "The decrease in spike rate and hyperpolarization demonstrate that RRNs are inhibited during flight"
    - about:: [[ongoing brain activity]], [[tonic inhibition]]
- When flies pushed against a held ball (walking attempts), the spike rate and membrane potential of RRN rose, to a spike rate of 16.4 ± 1.3 Hz against 11.8 ± 0.7 Hz in actual walking. ^c06
    - kind:: measurement
    - where:: Results, "RRN activity represents a walking drive"; Figure 4g,h; page 12 looked at
    - quote:: "the spike rate and membrane potential increased significantly"
    - quote:: "walking: 11.8 ± 0.7 Hz; walking attempts: 16.4 ± 1.3 Hz"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
    - note:: 7 cells from 7 flies for the rise; 8 to 13 flies for the comparison. The plus-minus is not stated as s.e.m. in the text.
- RRN activity is read as an internal walking drive that does not come from walking-related sensory feedback. ^c07
    - kind:: interpretation
    - where:: Results, "RRN activity represents a walking drive"
    - quote:: "RRN activity is not driven by walking-related sensory feedback signals from ascending pathways"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
- RRN is predicted from the neurotransmitter classification of the connectome to be cholinergic, which the authors take to mean it excites its targets. ^c08
    - kind:: interpretation
    - where:: Results, "RRN is part of a forward-walking circuit"
    - quote:: "RRNs are predicted to be cholinergic 39 , suggesting they have an excitatory effect on their postsynaptic partners."
    - about:: [[sign of transmission]], [[acetylcholine]]
- Of the output synapses of the two RRNs, 15% are directly onto descending neurons and 85% onto intermediate neurons, of whose output 31% is onto descending neurons. ^c09
    - kind:: anatomy
    - where:: Results, "RRN is part of a forward-walking circuit"; Figure 2b
    - quote:: "only a small fraction of RRN output (15%) is directly onto DNs. Most output synapses (85%) are formed with intermediate neurons, which in turn have outputs (31%) onto DNs."
    - about:: [[synapse count]]
    - note:: FAFB/FlyWire v783, connections of fewer than five synapses excluded.
- In the public FlyWire release v783 one of the two RRNs lacked its contralateral branch and a fraction of its input synapses. ^c10
    - kind:: anatomy
    - where:: Methods, "Connectome analysis"
    - quote:: "one of the RRNs is missing its contralateral branch and a fraction of its input synapses"
    - about:: [[synapse count]]
    - note:: Reported as fixed in the production dataset of the connectome. A case of a synapse count in one dataset differing from the cell as it is.
- Connections of fewer than five synapses were left out of the connectome analyses, in FlyWire and in MANC. ^c11
    - kind:: model
    - where:: Methods, "Connectome analysis"
    - quote:: "Connections between neurons with fewer than five synapses were excluded from connectivity analyses."
    - about:: [[synapse count]]
- The net excitation of a descending neuron from RRN was computed by normalising all synapse weights to input fractions, so that the inputs to each cell sum to 1, then multiplying the matrix by itself and adding it to the original matrix, giving a 2-hop effective connectivity. ^c12
    - kind:: model
    - where:: Methods, "Connectome analysis"
    - quote:: "normalized all synapse weights to input fractions (sum of inputs to each postsynaptic neuron equals 1)"
    - quote:: "multiplied the matrix with itself and added it to the original matrix, yielding a 2-hop effective connectivity strength"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: An analysis of the connectome; no neuron model was run and nothing was simulated.
- In that analysis GABAergic and glutamatergic neurons were given negative weights, on the ground that they are frequently inhibitory in Drosophila, and neurons whose transmitter prediction was unreliable were given weight zero. ^c13
    - kind:: model
    - where:: Methods, "Connectome analysis"
    - quote:: "Synapse weights from GABAergic and glutamatergic intermediate neurons were given negative values, reflecting their frequent inhibitory effect in Drosophila 80 ."
    - quote:: "Connections from intermediate neurons with an unreliable neurotransmitter prediction"
    - about:: [[sign of transmission]], [[glutamate]], [[GABA]], [[acetylcholine]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The cut-off is a prediction score below 0.62 (ref. 39, Eckstein 2024). The other transmitters are not stated in this passage to be given positive values; acetylcholine is read as excitatory elsewhere (c08).
- The descending neurons predicted to receive the most net excitation were the same whether glutamatergic intermediate neurons were taken as inhibitory or as excitatory. ^c14
    - kind:: observation
    - where:: Methods, "Connectome analysis"
    - quote:: "The top DNs predicted to receive net excitation were the same when we assumed glutamatergic intermediate neurons to have an excitatory effect rather than an inhibitory effect."
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A result of the sign assumption not mattering for this circuit's top targets; it is no evidence about the sign of glutamate.

## Leads

- Glutamate as an inhibitory transmitter, the stated basis for the negative sign: Liu WW, Wilson RI. Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system. PNAS 110, 10294-10299 (2013).
- The transmitter predictions: Eckstein N, et al. Neurotransmitter classification from electron microscopy images at synaptic sites in Drosophila melanogaster. Cell 187, 2574-2594 (2024).
- Starvation for 24 h raises baseline walking activity (the text's ref. 37); not read here.
- The effective connectivity measure over hops: Cheong HS, et al. Transforming descending input into motor output (the text's ref. 46) and the text's ref. 81; not read here.
- Supplementary Fig. 4 (RRN in flight and walking attempts) was not given as a figure with numbers; the text carries the values.
- The behavioural and electrophysiology data are "will be available for download at the time of publication"; membrane potential values per state would be there.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.64898/2026.01.04.697356 (bioRxiv, "this version posted January 4, 2026", by the PDF's margin)
- Directory: paper/
    - `a-dedicated-brain-circuit-controls-forward-walking-in-drosophila.pdf`: the preprint's PDF (41 pages, Supplementary Figs. 1 to 5 with their legends included), fetched by the user in a browser, 2026-11-17 (bioRxiv refuses a plain fetch, and the preprint is not in PMC).
    - The transcription beside it was made with `uv run transcribe pdf`. No dash was dropped and no formula left out; every number in it is in the PDF's text, and the PDF's text has no lost sign. Its millimetres are millimetres (the ball, the platforms, the gap, light power per mm²), by a reading of the 13 the tool lists.
- Not compared with the pages: the figure legends and the reference list.

### Supplementary tables

- Directory: data/, fetched by the user from the preprint's page, 2026-11-17:
    - `table-1.xlsx`: one sheet, 197 rows under the headings `connectome_dataset`, `connectome_id`, `cell_type`, `community_name`, `super_class`, `motor_program`, `motor_function`: **the neurons of the forward-walking circuit with their identifiers in the connectomes**.
    - `table-2.xlsx`: the genotypes, their sources, and which figure uses which (two sheets).
    - `table-3.xlsx`: sample sizes by figure and panel.
  Only the headings and the row counts were looked at.
- Not in the folder: Supplementary Videos 1 to 7.

### Repo

- Link: https://github.com/chrisjdallmann/roadrunner
- Commit: 58669cfea002c6bc0e02504d06de2e08a351aea5 (2026-05-15)
- Directory: repo/roadrunner/ (9.6 MB)
- Licence: MIT. By the paper, the code to recreate the figures (MATLAB and Python). Not run.

### Named and not fetched

- The behavioural and electrophysiology data: "will be available for download at the time of publication".
- https://zenodo.org/records/14872850: the VVD Viewer, version 1.7.4 (software the authors used to overlay skeletons; not data).
- The connectomes the paper used: FAFB/FlyWire version 783 from Codex, and MANC version 1.2.1 from neuPrint.
