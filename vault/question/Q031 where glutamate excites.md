---
id: Q031
title: Where in the fly does glutamate excite and where does it inhibit, and what does giving it one sign cost the model?
status: open
opened: 2026-11-17
kind: both
raised-by: user
---
The model makes every [[glutamate]] neuron inhibitory at every target. The user: in the fly [[glutamate]] appears to be excitatory in some brain regions and inhibitory in others. Which regions, or which receiving cells, is not written anywhere in the project with a source.

## Why it matters

- It is not a small set: the connectome's tables settle on [[glutamate]] for 29,443 neurons, and the cell types with most of them are columnar cells of the visual system ([[glutamate]], "In the connectome").
- A wrong sign is not noise. A cell that should excite and is made to inhibit removes a pathway and can make another look like the cause.
- It is already suspected of one failure: a reference project traced the failure of vision from the photoreceptors to [[L1]] being glutamatergic and so only able to inhibit ([[reference review]]).

## What is known

- Model: inhibitory for every target in both built-in sign policies ([policy.rs:203](../../crates/drosophila-core/src/data/policy.rs#L203) `glutamate: Effect::Inhibitory,`). A policy can override the sign for a whole cell type and cannot make it depend on the receiving cell.
- Read into the vault on 2026-11-20 ([[glutamate]], [[glutamate receptors]], [[sign of transmission]]):
    - **Recorded as inhibitory, through a chloride channel, in two cell types:** T4 of the optic lobe in the living fly ([[Groschner 2022#^c01]]) and the large lateral clock neurons of the central brain in an explant ([[McCarthy 2011#^c31]], [[McCarthy 2011#^c33]]).
    - **Concluded inhibitory at the outputs of [[L1]]**, onto Mi1 and Tm3, through GluClα ([[Molina-Obando 2019#^c32]]).
    - **Recorded as excitatory in the fly: nowhere, in what was read.** It is inferred for Dm8 onto Tm5c from the receptors Tm5c expresses ([[Karuppudurai 2014#^c13]]) and concluded for adult muscle ([[Sustar 2026#^c09]]). The fly's kainate-type receptors are cation channels when expressed in other cells ([[Li 2016#^c22]]).
    - **Most central brain neurons could answer either way:** about 80% carry RNA for both the chloride channel and an excitatory receptor ([[Eckstein 2024#^c22]]).
    - **The model's authors call the one sign an assumption** that cannot at present be replaced per connection ([[Shiu 2024#^c32]], [[Shiu 2024#^c33]]), and report that making glutamate excitatory loses a result ([[Shiu 2024#^c34]]).
    - **A neuron's glutamate label may itself be wrong:** glutamate and GABA are the predictor's commonest confusion ([[Eckstein 2024#^c06]]).
- One predicted [[glutamate]] cell agrees with a published inhibitory identity, DNb01 ([[findings#18. What the literature check changed|finding 18]]).
- Listed in the index for this and not read, having no text on this machine: Liu 2013 (glutamate as an inhibitory transmitter in the antennal lobe).

## Hypotheses

- **H1 (the user, 2026-11-17). [[glutamate|Glutamate]] is excitatory in some brain regions and inhibitory in others.** If the rule is by region, a sign policy by region would be nearer the fly than one sign. *The user's design for it, 2026-11-20:* a transmitter name for each group of sending neurons ("glutamate-optic", "glutamate-motor"), each with its own sign, so that the code's rule of a sign per transmitter stays as it is.
    - *Status, 2026-11-20:* against it as a rule by region, from the optic lobe, where the sources have both signs in one region (inhibition at [[L1]]'s and Mi9's targets, likely excitation at Dm8's). For it as a rule by group of senders where a whole cell type's sign is known: the mechanism fits, and the bench can already state it (a sign rule on `transmitter` and any other column).
- **H2 (agent). The rule is by receiving cell, not by region**: which [[glutamate]] receptors the cell carries. Then a region is at best a stand-in for it, and the connectome's tables alone cannot give the sign.
    - *Status, 2026-11-20:* every source read that gives a reason for a sign gives the receiving cell's receptors. It cannot yet be built: no table of which cell types express which glutamate receptors is in the vault.

## Tried

- 2026-11-17: opened when the transmitters were given notes. Nothing read.

- 2026-11-20: Li 2016, Molina-Obando 2019 and Sustar 2026 were read, with every other source of the model's footing that speaks of glutamate (21 in all; [[glutamate]]). H1 was run as arms ([[fidelity]], section [[fidelity#23. The footing: the weight carried over, the nose's own firing, and the sign of glutamate by group|23]]; [[findings#36. The model's taste result needs glutamate to inhibit in the central brain, and does not care what it does elsewhere|finding 36]]): the glutamate neurons of one group at a time made excitatory. The model's result that bitter stops the answer to sugar survives a change of sign in the optic lobes, the nerve cord, the ascending and descending neurons and the motor neurons, and is lost, with the network running away, when the central brain's glutamate excites.
- 2026-11-20, later: the five receptor sources with text on this machine were read for which cells carry which receptors ([[glutamate receptors]], the addition of that date). [[Davis 2020]] has what H2 needs for the optic lobe: transcripts of 53 visual cell types with a call, on or off, for each receptor gene, though the calls are in its figures and data and not in its text. From its text: GluClα is on in most profiled types and predicted off in Dm9 and the photoreceptors; the lamina's Lai cells are predicted to act with either sign by target. [[Fendl 2020]] shows the channel's protein at one input of T4 and not on T5's dendrites: the sign goes with the synapse, not only with the cell. [[Ozel 2021]], [[Davie 2018]] and [[Cachero 2026]] give no receptor by cell type in their text.
    - *For the user's design (H1 as a rule by sending cell type):* both targets of Dm8 for which a prediction exists, Tm5c and Dm9, are predicted to be excited ([[Karuppudurai 2014#^c13]], [[Davis 2020#^c36]]). A sign for Dm8 as a sender would hold what is known of it.
    - *Against it as the general rule:* Lai, one sender with both signs by target ([[Davis 2020#^c37]]); T4, one receiver with the channel at some synapses and not others ([[Fendl 2020#^c04]]).
- 2026-11-24: the user fetched the deposit of [[Davis 2020]] and the table H2 needed was made from it ([[glutamate receptor calls by cell type]]; [[fidelity]], section [[fidelity#28. Glutamate by the receiving cell, in the eye|28]]; [[findings#42. Where the eye's glutamate can be signed from receptors it is excitatory, and in the model it makes no difference|finding 42]]).
    - *What transcripts can give:* a sign only where the inhibitory channel is absent. That is 10 of 77 profiled cell types: [[L1]], Dm9, Tm9, T1, the four kinds of photoreceptor, a population of peptide neurons and a muscle sample. Everywhere else both kinds of receptor are transcribed.
    - *H2 stands, and is narrower than hoped:* the sign goes with the receiving cell, and for most cells no data on this machine says which way.
    - *Run:* the model's sign reversed onto those types changes nothing, because the cells are silent.
- 2026-11-30: tested those same optic-lobe excitatory glutamate calls (`L1`, `Dm9`, `Tm9`, `T1`, `R1-R6`, `R7*`, `R8*`, plus `Tm5c` from [[Karuppudurai 2014#^c13]]) on **live** graded ON/OFF visual pathways (`crates/drosophila-core/experiments/rectified-optic-lobe.json`, [[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]; [[findings#48. Half-wave rectifying medulla and lobula graded outputs cuts the dark spiking flood by 120× while preserving ON/OFF pathways and testing Q031 excitatory glutamate|finding 48]]).
    - *Run:* reversing glutamate onto those receiving types is no longer silent — it reduces dark whole-brain firing by 26% (`8,400` vs `11,400 spikes/s`; dark VPNs `0.337` vs `0.442 Hz`), strengthens ON hyperpolarisation in `Tm9` (peak −2.38 vs −1.50 mV) and `T5` (peak −3.31 vs −1.76 mV), increases `Tm5c` OFF rebound 2.9× (+3.13 vs +1.08 mV), sustains `Dm9` OFF depolarisation (+14 to +21 mV), and leaves `L1`/`Mi1`/`Tm3` intact.

## Next step

- **Done 2026-11-30 (first live eye test):** [[glutamate receptor calls by cell type]] tested on active graded ON/OFF pathways ([[fidelity]], section [[fidelity#35. Rectified graded release in the optic lobe and Q031 excitatory glutamate|35]]). Next visual test: chromatic/UV-green stimuli on `R7`/`R8` -> `Dm8`/`Dm9`/`Tm5c` once the real eye geometry and photoreceptor transduction ([[Q023 photoreceptor columns|Q023]]) are connected.
- For the rest of the brain, something other than transcripts: tagged receptors seen at synapses (Kondo 2020, not fetched; [[Fendl 2020]] for T4 and T5) or recordings.
- Liu 2013 when its text is on this machine: the antennal lobe is the one central brain region with a direct test (by its title).
- Where a whole sending cell type's sign is established (Dm8, if a recording confirms it), an arm that gives that type its sign, against the published rule.

## When answered, update

- [policy.rs:177](../../crates/drosophila-core/src/data/policy.rs#L177) `pub struct SignPolicy` and the two built-in policies
- [[sign policy explained]], "Are the signs for the other transmitters certain?"
- [[limitations#^B5|limitation B5]]
- [[glutamate]]
- [[deviations]], if a policy by receiving cell or region becomes a departure from the published model
