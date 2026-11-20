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

## Next step

- **The table H2 needs:** which cell types express GluClα and which the excitatory receptors. The index lists sources for it under limitation B5 that were not on the footing's reading list; they are now marked for this question. [[Davis 2020]], [[Ozel 2021]], [[Davie 2018]], [[Fendl 2020]] and [[Cachero 2026]] have text on this machine; Kondo 2020 does not; Kurmangaliyev 2020 was added to the index on 2026-11-20 and is not fetched. What each holds is known here only from its title and from memory. Read them for this: for each cell type that sends or receives glutamate in the optic lobe, which glutamate receptors it expresses and by what evidence. The numbers are likely in their data files and not in their text.
- Liu 2013 when its text is on this machine: the antennal lobe is the one central brain region with a direct test (by its title).
- An experiment through the eye waits on a resting level for [[L1]] and its targets ([[Q016 resting state|Q016]], [[Q023 photoreceptor columns|Q023]]): with a silent, spiking [[L1]] no sign of its glutamate can pass light on.
- Where a whole sending cell type's sign is established (Dm8, if a recording confirms it), an arm that gives that type its sign, against the published rule.

## When answered, update

- [policy.rs:177](../../crates/drosophila-core/src/data/policy.rs#L177) `pub struct SignPolicy` and the two built-in policies
- [[sign policy explained]], "Are the signs for the other transmitters certain?"
- [[limitations#^B5|limitation B5]]
- [[glutamate]]
- [[deviations]], if a policy by receiving cell or region becomes a departure from the published model
