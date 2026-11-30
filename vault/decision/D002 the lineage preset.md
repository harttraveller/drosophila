---
kind: decision
id: D002
status: standing
subjects:
  - "[[sign of transmission]]"
  - "[[synapse count]]"
---

A third preset of the model, `lineage`, beside the published model (`shiu`) and `settled`. It is the published model with its signs and its one weight carried over to MaleCNS, each change on stated evidence. It was added as one preset among three, not as the default. On 2026-11-24 the user chose that the app opens under `latest`, a pointer to the most recent preset, which is this one; an experiment still names the preset it runs under, and the graph file `drosophila data build` writes is the published model's.

- The preset: [variant.rs:37](../../crates/drosophila-core/src/bench/variant.rs#L37) `include_str!("../../presets/lineage.json"),`
- It is written by a tool from the dataset and not by hand: `uv run validate lineage` (`tools/validate/drosophila_validate/lineage.py`), which works out which hemilineages have one clear fast transmitter.
- What it departs from in the published model, rule by rule: [[deviations#9. The lineage preset|deviations, section 9]]. What it measures: [[fidelity]], section [[fidelity#30. The preset lineage|30]].

## The rules, and what each rests on

1. **A neuron with no usable transmitter prediction takes the sign of its hemilineage**, where at least 90% of the lineage's predicted neurons, ten or more, share one fast transmitter. 539 unique neurons of the 3,177 unpredicted neurons (corrected 2026-11-30 from 569, which double-counted 30 neurons appearing in both `itoleeHl` and `trumanHl`): 386 become inhibitory (329 GABA, 57 glutamate), 126 stay excitatory, 26 of monoamine lineages and 1 conflicting neuron (`DNg66`, `LB0` GABA / `00B` octopamine) have no fast effect.
    - Neurons of one hemilineage mostly share one fast transmitter ([[Eckstein 2024#^c14]]). The dataset's own ground-truth table is built on the same principle (for [[GLNO]]'s lineage and for AN07B004's: [[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]).
    - Under the published rule a neuron inhibits only if most of its release sites are predicted GABA or glutamate ([[Shiu 2024#^c28]]), so a neuron with no prediction excites. Of those a lineage speaks for unambiguously, 329 are of GABA lineages and 57 of glutamate lineages.
2. **An unpredicted neuron that no such lineage speaks for has no effect**, as in `settled`. About 2,600 neurons, 1,237 of them sensory or motor.
    - Nothing on this machine says what they release. Giving them the published rule's excitation is what lets eleven neurons carry the runaway through the brain ([[findings#40. On MaleCNS the spread of the runaway hangs on the sign of a handful of cell types, most of them without a transmitter prediction|finding 40]]). Giving them no effect is known to cut a published pathway ([[limitations#^C3|limitation C3]]). Neither is the fly. This is the rule with least behind it.
3. **A local neuron of the antennal lobe inhibits**, if it is predicted cholinergic or has no prediction. 204 of 420.
    - By staining nearly all local neurons are GABAergic and one to four in a hundred cholinergic ([[Chou 2010#^c04]], [[Chou 2010#^c08]], [[Chou 2010#^c09]], [[Seki 2010#^c03]]); the connectome predicts a third cholinergic.
    - The excitatory ones that exist depolarise projection neurons through electrical synapses and send their cholinergic output onto inhibitory cells ([[Yaksi 2010#^c27]], [[Yaksi 2010#^c28]], [[Yaksi 2010#^c37]]). The model has no electrical synapses, so for those few the rule is wrong, and which cell types they are is not known ([[Q012 lln1 bc sign|Q012]]).
4. **Histamine inhibits.** As in `settled`. Its receptors are chloride channels ([[Oh 2013#^c23]], [[Karuppudurai 2014#^c17]]) and its input from the photoreceptors is described as inhibitory ([[Karuppudurai 2014#^c20]], [[Karuppudurai 2014#^c21]]); another model of the nervous system signs it so ([[Minnick 2026#^c11]]). Under the published rule it excites, since it is neither GABA nor glutamate, and the predictor that rule was written for cannot give histamine at all ([[Eckstein 2024#^c09]]).
5. **Dopamine, serotonin and octopamine neurons have no fast effect.** As in `settled`. The published rule makes them excitatory ([[Shiu 2024#^c29]]); its authors expect a spiking unit of one sign to fit them poorly ([[Shiu 2024#^c45]]), and the one source read on dopamine's sign says it depends on the receptor and the receiving cell ([[Ichinose 2017#^c05]]).
6. **A contact weighs 0.167 mV**: the published 0.275 mV ([[Shiu 2024#^c15]]) times 0.609, the ratio of FlyWire's contacts to MaleCNS's over the matched pairs of cell types with at least 20 contacts in both animals, compared by the contacts onto one receiving cell (`uv run validate counts`).
    - The weight was fitted on FlyWire to one motor neuron's rate ([[Shiu 2024#^c16]]). MaleCNS counts more synapses for the same connection; the dataset's authors scale by 0.79 in the article and 0.581 in its preprint ([[Berg 2026#^c13]], [[Berg 2025#^c01]]), and the two imaging methods differ by about 1.5 ([[Scheffer 2025#^c02]], [[Scheffer 2025#^c03]]).
    - 0.609 is this project's figure against the very files the weight was fitted on. By other criteria it comes out between 0.575 and 0.651 ([[fidelity]], sections [[fidelity#26. The runaway: counts pair by pair, signs carried from FlyWire, and FlyWire with its nose firing|26]] and 30).

## What was weighed and not taken

- **FlyWire's label for a cell type in place of its lineage** ([[findings#40. On MaleCNS the spread of the runaway hangs on the sign of a handful of cell types, most of them without a transmitter prediction|finding 40]]). It works, and it is another prediction: for AN07B004 and WEDPN16_d it disagrees with the lineage, and FlyWire's own later annotations disagree with the published model's files for three of the eight cell types that matter most.
- **Counts brought to FlyWire's pair of cell types by pair** in place of one factor. It gives the strongest answer to sugar (44 Hz against 11). It also makes MaleCNS's wiring FlyWire's type by type, so that what differs between the two animals is erased along with what differs between the two ways of counting; some of its scales are in the hundreds, from cell types split differently in the two datasets; and it is a file beside the graph and not part of the preset. One factor for each pair of superclasses was tried as well and does no better than one factor for all ([[fidelity]], section [[fidelity#30. The preset lineage|30]]).
- **`settled`'s weight of 0.2 mV.** It gives twice the answer to sugar. It has no source.
- **Making [[glutamate]] excitatory anywhere.** The recordings read show inhibition; the cells that lack the inhibitory channel are in the eye and are silent in this model ([[findings#42. Where the eye's glutamate can be signed from receptors it is excitatory, and in the model it makes no difference|finding 42]]). Left for the eye's work.

## What it does and does not do

- On the five standing experiments it meets the same 16 of 22 expectations as `settled`, and fails the same six.
- After every sense in turn it comes back to rest (2,969 spikes a second against the published model's 1.2 million).
- Sugar at the labellum drives the proboscis motor neuron at 11 Hz (`settled`: 22; FlyWire under the published model: 67), and bitter stops it.
- With the nose at its resting rate the projection neurons fire at 0.3 spikes a second, where the fly's fire at 1 to 5.
- Sugar on the legs does not reach the proboscis, as under `settled`.
- It is silent with no input.

## What cuts against it

Found when every claim on the two subjects was weighed against the rules (the table below; the marks and reasons of the rows after the first twenty-three were drafted by helpers from each claim's statement).

- **Rule 1 takes a lineage's transmitter as its neurons' sign, and for glutamate that is the model's assumption, not the fly's**: glutamate's sign depends on the receiving cell's receptors ([[Braun 2024#^c12]], [[Eckstein 2024#^c22]], [[Eckstein 2024#^c23]]). The 61 unpredicted neurons of glutamate lineages inherit the published rule's sign for glutamate with everything doubtful about it ([[Q031 where glutamate excites|Q031]]). And a lineage does not always share one transmitter: one of the antennal lobe's is predicted five ([[Eckstein 2024#^c18]]).
- **Rule 2 is the published rule's opposite, and other users of the model keep the published rule** ([[Minnick 2026#^c13]]).
- **Rule 3 removes an excitation the fly has.** Half of the recorded pairs of one line of local neurons and a projection neuron showed an excitatory connection, 37 of 74, against 17 inhibitory ([[Yaksi 2010#^c07]]); it is electrical ([[Yaksi 2010#^c27]]), so the model had it wrong before the rule and lacks it after. One reading of the predictions puts 18 to 27% of local neurons as cholinergic ([[Eckstein 2024#^c20]]), against one to four in a hundred by staining. Many local neurons are glutamatergic, not GABAergic ([[Chou 2010#^c05]]); the rule leaves those as the published rule has them. In another model on another connectome, every local neuron made inhibitory leaves too few Kenyon cells active ([[Minnick 2026#^c29]]).
- **Rule 4 gives histamine one sign where the fly's depends on the receiving cell**: some cells the photoreceptors reach carry no histamine receptor ([[Davis 2020#^c25]], [[Lappalainen 2024#^c15]]), and the chloride channel may excite one cell type ([[Oh 2013#^c22]]).
- **Rule 5 takes the prediction of a monoamine at its word**, and the prediction of serotonin is the least reliable there is ([[Eckstein 2024#^c04]]). On FlyWire the predictor called Kenyon cells dopaminergic and a fifth of the olfactory receptor neurons serotonergic ([[Eckstein 2024#^c07]], [[Eckstein 2024#^c08]]); in MaleCNS's table all 4,064 Kenyon cells and all 2,639 olfactory receptor neurons are cholinergic, so the rule does not silence them here. Monoamine neurons are expected to release a fast transmitter as well ([[Eckstein 2024#^c16]]).
- **Rule 6 is one number for a difference that is not one number.** Detection differs by region ([[Berg 2026#^c03]]); counts differ between individuals and between hemispheres, so that a connection of 420 synapses against 237 is not a significant difference ([[Berg 2026#^c16]], [[Berg 2026#^c22]]); and what a contact does depends on the receiving cell ([[Liu 2022#^c12]]). Another group runs the published weight unscaled on a third connectome ([[Minnick 2026#^c08]]).

*Added 2026-11-24, after 36 sources were read for the eye.* They put 152 more claims on the decision's two subjects; a helper drafted the marks and reasons from each claim's statement, 37 of them `used`; the claims cited below were each opened at their source's note. No rule is changed by them. What they add:

- **Rule 1, for, in the eye:** the glutamatergic synapse of L1 onto Mi1 and Tm3 inverts the sign, where the cholinergic one of L2 onto Tm1 and Tm2 keeps it ([[Yang 2016#^c21]], [[Yang 2016#^c24]]), and Mi1 is thought to take glutamate through a chloride channel ([[Matulis 2020#^c37]], an interpretation). This is inhibition by glutamate read from the voltages on the two sides of one synapse, not a recording of the receptor's current.
- **Rule 1, against:** the dataset's own authors say that a connection's sign depends on the receiving cell's receptors as well as on the transmitter ([[Nern 2025#^c41]]).
- **Rule 4, for:** the cells of the lamina hyperpolarise when the photoreceptors depolarise ([[Zheng 2006#^c05]], [[Pang 2024#^c01]]), and a mutant without histamine has photoreceptors resting 6 mV higher, which its authors explain by lamina cells left depolarised for want of histamine's inhibition ([[Dau 2016#^c29]], an interpretation). Another model's rule gives histamine, with every transmitter it does not name, a positive sign ([[Hoeller 2026#^c27]]); that is a convention of the model and no evidence about the fly.
- **Rule 5, against:** in the optic lobe too the predictions of the monoamines are the less reliable ones ([[Nern 2025#^c46]]).
- **Rule 6, against:** the outputs of the photoreceptors are underdetected in FlyWire ([[Matsliah 2024#^c04]]), so the one factor is wrong for the connections out of the photoreceptors in particular; and in the male's optic lobe about 97% of presynaptic sites are assigned to a neuron against about 55% of postsynaptic ones ([[Nern 2025#^c37]], [[Hoeller 2026#^c39]]), so a count is as much a measure of how far the tracing went as of the connection.

*Added later on 2026-11-24:* fifteen more claims, from five sources (the fifth, [[Mansour 2026]], on the housefly, adds one for rule 4 and three set aside). Of the first eleven, from four sources read for the eye's first synapse ([[Juusola 1995a]], [[Zheng 2009]], [[Nikolaev 2009]], [[Freifeld 2013]]), weighed by the agent with each opened. Seven bear on rule 4 and are for it: a lamina cell's voltage is the photoreceptor's inverted, recorded on both sides in the blowfly ([[Juusola 1995a#^c05]], [[Juusola 1995a#^c36]]) and seen in *Drosophila* ([[Zheng 2009#^c03]]). Two more from [[Weckstrom 2010]], the blowfly again: one for rule 4 ([[Weckstrom 2010#^c37]]) and one set aside.

## Claims

| Claim | | Why |
|---|---|---|
| [[Eckstein 2024#^c14]] | used | Rule 1: a hemilineage mostly has one fast transmitter. |
| [[Shiu 2024#^c28]] | used | The published rule this departs from: a neuron inhibits only if most of its sites are predicted GABA or glutamate. |
| [[Shiu 2024#^c29]] | used | Rule 5: the published rule counts the monoamine neurons as excitatory. |
| [[Shiu 2024#^c45]] | used | Rule 5: the authors expect a unit of one sign to fit the monoamine neurons poorly. |
| [[Ichinose 2017#^c05]] | used | Rule 5: a dopamine receptor excites one cell type and inhibits another. |
| [[Chou 2010#^c04]] | used | Rule 3: the large majority of local neurons are GABAergic. |
| [[Chou 2010#^c08]] | used | Rule 3: counts by staining for one line. |
| [[Chou 2010#^c09]] | used | Rule 3: counts by staining for a second line. |
| [[Seki 2010#^c03]] | used | Rule 3: 94.5% GABA-positive and 0.8% cholinergic in a third line. |
| [[Yaksi 2010#^c27]] | used | Rule 3, and its limit: the excitatory local neurons act on projection neurons electrically. |
| [[Yaksi 2010#^c28]] | used | The same: a gap-junction mutant abolishes the connection. |
| [[Yaksi 2010#^c37]] | used | The same: their cholinergic synapses go onto inhibitory local neurons. |
| [[Oh 2013#^c23]] | used | Rule 4: a histamine receptor is a chloride channel. |
| [[Karuppudurai 2014#^c17]] | used | Rule 4: a cell of the eye carries the histamine-gated chloride channel. |
| [[Karuppudurai 2014#^c20]] | used | Rule 4: histamine input from a photoreceptor described as inhibitory. |
| [[Karuppudurai 2014#^c21]] | used | Rule 4: the same, for Dm8. |
| [[Minnick 2026#^c11]] | used | Rule 4: another model signs histamine inhibitory, and the monoamines excitatory. |
| [[Eckstein 2024#^c09]] | used | Rule 4: the predictor the published rule was written for cannot give histamine. |
| [[Berg 2026#^c13]] | used | Rule 6: the authors' factor between male and female counts, 0.79. |
| [[Berg 2025#^c01]] | used | Rule 6: the same step in the preprint, 0.581. |
| [[Scheffer 2025#^c02]] | used | Rule 6: the two imaging methods differ by a mean of 1.44. |
| [[Scheffer 2025#^c03]] | used | Rule 6: 1.49 between the male CNS and FAFB's newer synapse set. |
| [[An 2026#^c07]] | used | Rule 6, for: the published weight of 0.275 mV per synapse that the rule scales. |
| [[An 2026#^c09]] | set aside | A model's assumption or result, not evidence about the fly. |
| [[An 2026#^c22]] | set aside | A model's assumption or result, not evidence about the fly. |
| [[An 2026#^c23]] | set aside | A model's assumption or result, not evidence about the fly. |
| [[An 2026#^c25]] | set aside | A model's assumption or result, not evidence about the fly. |
| [[An 2026#^c26]] | used | Rule 6, bears lightly: the sugar output tolerates dropping weak edges, so contact-count noise at low counts matters little to it. |
| [[An 2026#^c27]] | used | Rule 6, bears lightly: the sugar output tolerates dropping weak edges, so contact-count noise at low counts matters little to it. |
| [[An 2026#^c28]] | set aside | A model's assumption or result, not evidence about the fly. |
| [[An 2026#^c29]] | set aside | A model's assumption or result, not evidence about the fly. |
| [[An 2026#^c30]] | set aside | A model's result or a pathway's anatomy, not about the sign or the scale between datasets |
| [[An 2026#^c33]] | set aside | A model's result or a pathway's anatomy, not about the sign or the scale between datasets |
| [[An 2026#^c34]] | set aside | A model's result or a pathway's anatomy, not about the sign or the scale between datasets |
| [[An 2026#^c35]] | set aside | A model's result or a pathway's anatomy, not about the sign or the scale between datasets |
| [[Azevedo 2020#^c22]] | set aside | About the leg's motor neurons, not the brain's signs. |
| [[Azevedo 2020#^c26]] | set aside | About the leg's motor neurons, not the brain's signs. |
| [[Azevedo 2020#^c27]] | set aside | About the leg's motor neurons, not the brain's signs. |
| [[Azevedo 2020#^c28]] | set aside | About the leg's motor neurons, not the brain's signs. |
| [[Azevedo 2020#^c33]] | set aside | About the leg's motor neurons, not the brain's signs. |
| [[Babski 2024#^c28]] | set aside | About octopaminergic descending neurons' inputs, not a rule of the decision |
| [[Babski 2024#^c29]] | set aside | About octopaminergic descending neurons' inputs, not a rule of the decision |
| [[Babski 2024#^c30]] | set aside | About octopaminergic descending neurons' inputs, not a rule of the decision |
| [[Babski 2024#^c31]] | set aside | About octopaminergic descending neurons' inputs, not a rule of the decision |
| [[Beiran 2025#^c04]] | set aside | A model's choice of sign, not evidence about the fly. |
| [[Beiran 2025#^c05]] | set aside | A model's choice of sign, not evidence about the fly. |
| [[Beiran 2025#^c06]] | set aside | A model's assumption in a theory study, not evidence about the fly |
| [[Beiran 2025#^c07]] | set aside | A model's choice of sign, not evidence about the fly. |
| [[Beiran 2025#^c09]] | set aside | A model's choice of sign, not evidence about the fly. |
| [[Beiran 2025#^c12]] | set aside | A model's choice of sign, not evidence about the fly. |
| [[Beiran 2025#^c13]] | set aside | A model's assumption in a theory study, not evidence about the fly |
| [[Beiran 2025#^c25]] | set aside | A model's assumption in a theory study, not evidence about the fly |
| [[Beiran 2025#^c27]] | set aside | A model's choice of sign, not evidence about the fly. |
| [[Berg 2026#^c01]] | used | Rule 6, for: gives the detection precision and recall behind MaleCNS's contact counts. |
| [[Berg 2026#^c02]] | used | Rule 6, for: gives the detection precision and recall behind MaleCNS's contact counts. |
| [[Berg 2026#^c03]] | used | Rule 6, against: detection accuracy varies by region, so one factor for all pairs of cell types may not fit everywhere. |
| [[Berg 2026#^c04]] | used | Rule 6, against: lamina presynapse recall was poor at first, so a single contact ratio may be off in the eye. |
| [[Berg 2026#^c05]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c06]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c07]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c08]] | used | Rule 6, for: how complete the proofread contacts are bears on comparing contact counts with FlyWire's. |
| [[Berg 2026#^c09]] | used | Rule 6, for: how complete the proofread contacts are bears on comparing contact counts with FlyWire's. |
| [[Berg 2026#^c10]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c11]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c12]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c14]] | used | Rule 6, for: male synapse counts are systematically higher and were scaled down to the female (cited by the decision). |
| [[Berg 2026#^c15]] | used | Rule 6, for: the systematic count difference is put down to technical reasons, which a single factor presumes. |
| [[Berg 2026#^c16]] | used | Rule 6, against: one connection's 420 against 237 synapses is not a significant difference once hemisphere variation is allowed for, so single connections are noisy. |
| [[Berg 2026#^c17]] | used | Rule 6, against: counts vary between individuals and for weak connections, so the factor carries individual noise. |
| [[Berg 2026#^c18]] | used | Rule 6, against: counts vary between individuals and for weak connections, so the factor carries individual noise. |
| [[Berg 2026#^c19]] | used | Rule 6, for: connections below about 10 synapses are noise, which supports taking pairs of types with 20 or more contacts. |
| [[Berg 2026#^c20]] | used | Rule 6, for: connections below about 10 synapses are noise, which supports taking pairs of types with 20 or more contacts. |
| [[Berg 2026#^c21]] | used | Rule 6, for: most between-sex edge differences were due to segmentation or cell type definitions, which bears on the matched pairs of types. |
| [[Berg 2026#^c22]] | used | Rule 6, against: edge-level counts are noisy and dataset-specific, so a ratio over matched pairs rests on noisy edges. |
| [[Berg 2026#^c23]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c24]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Berg 2026#^c25]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c26]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c27]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c28]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c29]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c30]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c31]] | used | Rule 2, for: neurons under 50 presynapses or confidence below 0.5 are recorded unclear, which is how the unpredicted neurons arise. |
| [[Berg 2026#^c32]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c33]] | set aside | How the classifier was built or scored, not the sign of a connection. |
| [[Berg 2026#^c34]] | used | Rule 5, for: serotonin and octopamine results are set to unclear for want of validation, so such neurons reach the preset as unpredicted and fall to rule 2. |
| [[Berg 2026#^c35]] | used | Rule 4, for: histamine neurons are predicted right 99.5% of the time, so the rule lands on the right neurons. |
| [[Berg 2026#^c36]] | set aside | A composition of transmitters by superclass, not a sign rule. |
| [[Berg 2026#^c37]] | set aside | One cell type's interpretation, not a rule. |
| [[Berg 2026#^c38]] | set aside | One pathway's interpretation, not a rule. |
| [[Berg 2026#^c39]] | set aside | A definition or count of the dataset, not bearing on the factor or the signs |
| [[Braun 2024#^c08]] | set aside | About descending neurons' connectivity or a threshold choice, not a rule of the decision |
| [[Braun 2024#^c09]] | set aside | About descending neurons' connectivity or a threshold choice, not a rule of the decision |
| [[Braun 2024#^c10]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c11]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c12]] | used | Rule 1, against: glutamate's sign is unclear because it depends on the receptor, yet rule 1 makes glutamate lineages inhibitory. |
| [[Braun 2024#^c13]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c14]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c15]] | set aside | About descending neurons' connectivity or a threshold choice, not a rule of the decision |
| [[Braun 2024#^c16]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c17]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c18]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c19]] | set aside | A model's choice of sign or a wiring count, not evidence on the rules. |
| [[Braun 2024#^c21]] | set aside | About descending neurons' connectivity or a threshold choice, not a rule of the decision |
| [[Brezovec 2024#^c23]] | set aside | A region-level connectivity measure, not a count scale between datasets |
| [[Brezovec 2024#^c24]] | set aside | A region-level connectivity measure, not a count scale between datasets |
| [[Cachero 2026#^c04]] | set aside | About the nerve cord, not the brain. |
| [[Cachero 2026#^c07]] | used | Rule 1, for: transmitter follows the lineage and not Notch status, though in the nerve cord and not the brain. |
| [[Chou 2010#^c02]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c03]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c05]] | used | Rule 3, against: some local neurons are dopaminergic and many glutamatergic, so not nearly all are GABAergic. |
| [[Chou 2010#^c11]] | set aside | A count or description of local neurons that does not bear on the rule's sign. |
| [[Chou 2010#^c12]] | used | Rule 3, for: most local neurons of this line are GABA-positive, with counts agreed in two laboratories. |
| [[Chou 2010#^c13]] | set aside | A count or description of local neurons that does not bear on the rule's sign. |
| [[Chou 2010#^c14]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c15]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c16]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c19]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c20]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Chou 2010#^c21]] | set aside | Anatomy and counts of local neurons, not their transmitter |
| [[Dallmann 2026#^c08]] | set aside | A model's choice of sign or an interpretation of one pathway. |
| [[Dallmann 2026#^c09]] | set aside | A choice of analysis or anatomy of a descending pathway, not a rule of the decision |
| [[Dallmann 2026#^c10]] | set aside | A choice of analysis or anatomy of a descending pathway, not a rule of the decision |
| [[Dallmann 2026#^c11]] | set aside | A choice of analysis or anatomy of a descending pathway, not a rule of the decision |
| [[Dallmann 2026#^c12]] | set aside | A choice of analysis or anatomy of a descending pathway, not a rule of the decision |
| [[Dallmann 2026#^c13]] | set aside | A model's choice of sign or an interpretation of one pathway. |
| [[Dallmann 2026#^c14]] | set aside | A model's sensitivity to glutamate's sign in one analysis. |
| [[Davie 2018#^c06]] | used | Rule 4, for: receiving cells of photoreceptors are marked by the histamine receptor gene ort, a chloride channel. |
| [[Davie 2018#^c11]] | set aside | About optic lobe cell types and clusters. |
| [[Davis 2020#^c01]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c02]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c03]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c04]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c05]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c06]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c07]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c08]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c09]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c10]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c11]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c12]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c25]] | used | Rule 4, against: histamine-gated chloride channel genes are selective, with no ort or HisCl1 found in some targets of R8. |
| [[Davis 2020#^c29]] | used | Rule 4, for: histamine is the exception to broad receptor expression, so few cells carry its receptors. |
| [[Davis 2020#^c31]] | used | Rule 1, for: the inhibitory glutamate channel GluClalpha is expressed in most cell types, so glutamate mostly inhibits. |
| [[Davis 2020#^c33]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c36]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c37]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c38]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c39]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c40]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c41]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c42]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c43]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c44]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c45]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c46]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Davis 2020#^c47]] | set aside | About the optic lobe's receptors or how the expression calls were made, which the decision leaves to the eye's work. |
| [[Eckstein 2024#^c01]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c02]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c03]] | set aside | Accuracy of the predictor where it predicts, not the sign of a connection. |
| [[Eckstein 2024#^c04]] | used | Rule 5, against: serotonin was the least reliable prediction, so serotonin neurons are poorly identified for a rule that keys on them. |
| [[Eckstein 2024#^c05]] | set aside | About glutamate in the eye's cell types, which the decision leaves to the eye's work. |
| [[Eckstein 2024#^c06]] | set aside | Glutamate and GABA confusion changes no sign, as both inhibit under the rule. |
| [[Eckstein 2024#^c07]] | used | Rule 5, against: Kenyon cells are predicted dopaminergic in 99.9% of cases, so a rule silencing dopamine neurons would silence them. |
| [[Eckstein 2024#^c08]] | used | Rule 5, against: 20 to 25% of olfactory sensory neurons are mispredicted serotonergic, so the rule would silence part of the smell input. |
| [[Eckstein 2024#^c10]] | used | Rule 1, against: neurons using a transmitter outside the six are given one of the six, so a prediction can be wrong without being unclear. |
| [[Eckstein 2024#^c11]] | set aside | A count of agreement between datasets, not of the sign of a connection. |
| [[Eckstein 2024#^c12]] | set aside | A count of agreement between datasets, not of the sign of a connection. |
| [[Eckstein 2024#^c13]] | used | Rule 1, against: 14% of cell types with several members do not share one prediction among them. |
| [[Eckstein 2024#^c15]] | set aside | The predictor's assumption of one transmitter per neuron, not evidence. |
| [[Eckstein 2024#^c16]] | used | Rule 5, against: co-transmission of monoamines with fast transmitters is expected to be common, so no fast effect may be wrong for them. |
| [[Eckstein 2024#^c18]] | used | Rule 3, against: antennal lobe lineage ALl1 dorsal is predicted five transmitters, so a lineage need not share one. |
| [[Eckstein 2024#^c19]] | used | Rule 3, against: lineage ALv2 of local neurons is predicted mostly glutamatergic with 28 cholinergic, not GABAergic as staining says. |
| [[Eckstein 2024#^c20]] | used | Rule 3, against: 18 to 27% of antennal lobe local neurons may be cholinergic and excite, where rule 3 makes them all inhibit. |
| [[Eckstein 2024#^c21]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c22]] | used | Rule 1, against: most central brain neurons carry both an inhibitory and an excitatory glutamate receptor, so glutamate's sign is open. |
| [[Eckstein 2024#^c23]] | used | Rule 1, against: glutamate can excite or inhibit by receptor, yet glutamate lineages are signed inhibitory. |
| [[Eckstein 2024#^c24]] | used | Rule 1, for: glutamate may serve long-range feedforward inhibition. |
| [[Eckstein 2024#^c25]] | used | Rule 3, for: the early olfactory system is richer in GABA, with deeper neurons inhibited by glutamate. |
| [[Eckstein 2024#^c26]] | used | Rule 1, against: one circuit shows glutamate both exciting and inhibiting, so a glutamate lineage's sign is not fixed. |
| [[Eckstein 2024#^c27]] | set aside | A transmitter count in the fan-shaped body, not bearing on a rule. |
| [[Eckstein 2024#^c28]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c29]] | set aside | About transmitter classes' morphology or presynapse placement, not the sign rules or the count scale |
| [[Eckstein 2024#^c30]] | set aside | About transmitter classes' morphology or presynapse placement, not the sign rules or the count scale |
| [[Eckstein 2024#^c32]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c33]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c34]] | set aside | About transmitter classes' morphology or presynapse placement, not the sign rules or the count scale |
| [[Eckstein 2024#^c35]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c36]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c37]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c38]] | set aside | About the predictor's accuracy or a region outside the six rules. |
| [[Eckstein 2024#^c39]] | used | Rule 6, for: a third of FlyWire's automatic presynapses were wrong, which bears on the counts the weight was fitted to. |
| [[Eckstein 2024#^c40]] | used | Rule 6, for: raw presynapse counts per neuron differ about twice between FlyWire and the hemibrain, showing counts are dataset-specific. |
| [[Eckstein 2024#^c41]] | set aside | A general remark on models, not on a rule. |
| [[Eckstein 2024#^c42]] | used | Rules 4 and 5, for: histamine and co-transmission are listed as outside the predictor, which is why these rules are set by hand. |
| [[Eckstein 2024#^c43]] | set aside | About axo-axonic budget, not the sign rules. |
| [[FPGAFly 2026#^c10]] | set aside | How a model stores its weights. |
| [[FPGAFly 2026#^c14]] | set aside | About the fan-out of a hardware network, not a rule of the decision |
| [[Fendl 2020#^c01]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c02]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c03]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c05]] | set aside | About receptor puncta on T4 and T5 dendrites, in the eye's work |
| [[Fendl 2020#^c06]] | set aside | About receptor puncta on T4 and T5 dendrites, in the eye's work |
| [[Fendl 2020#^c10]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c11]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c12]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c13]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c14]] | set aside | About receptor puncta on T4 and T5 dendrites, in the eye's work |
| [[Fendl 2020#^c16]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c17]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c19]] | set aside | About receptor puncta on T4 and T5 dendrites, in the eye's work |
| [[Fendl 2020#^c20]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c26]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Fendl 2020#^c27]] | set aside | About receptors in the eye's motion circuit, which the decision leaves to the eye's work. |
| [[Gouwens 2009#^c14]] | set aside | A recorded amplitude in projection neurons, not a sign or a scale between datasets. |
| [[Gouwens 2009#^c29]] | set aside | A dendritic model of one synapse type, not a rule of the decision |
| [[Gouwens 2009#^c30]] | set aside | A dendritic model of one synapse type, not a rule of the decision |
| [[Gouwens 2009#^c34]] | set aside | A dendritic model of one synapse type, not a rule of the decision |
| [[Groschner 2022#^c01]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c02]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c03]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c07]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c18]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c19]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c24]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c25]] | set aside | About what a model of the eye left out, not a rule of the decision |
| [[Groschner 2022#^c26]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c30]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Groschner 2022#^c31]] | set aside | About glutamate and receptors in T4 of the eye, which the decision leaves to the eye's work. |
| [[Higuchi 2022#^c02]] | set aside | A model's way of making synapses, not evidence about the fly |
| [[Higuchi 2022#^c03]] | set aside | A model's way of making synapses, not evidence about the fly |
| [[Higuchi 2022#^c04]] | set aside | A model's way of making synapses, not evidence about the fly |
| [[Higuchi 2022#^c05]] | set aside | A model's way of making synapses, not evidence about the fly |
| [[Higuchi 2022#^c06]] | set aside | A model's data file and choice of source. |
| [[Higuchi 2022#^c07]] | set aside | A model's data file and choice of source. |
| [[Ho 2022#^c09]] | set aside | About the central complex's R5 neurons, not the rules' neuron classes. |
| [[Ho 2022#^c10]] | set aside | About the central complex's R5 neurons, not the rules' neuron classes. |
| [[Ho 2022#^c11]] | set aside | About the central complex's R5 neurons, not the rules' neuron classes. |
| [[Ho 2022#^c13]] | set aside | About the central complex's R5 neurons, not the rules' neuron classes. |
| [[Ho 2022#^c14]] | set aside | About the central complex's R5 neurons, not the rules' neuron classes. |
| [[Ho 2022#^c15]] | set aside | About sleep deprivation and the ring neurons, not a rule of the decision |
| [[Ho 2022#^c21]] | set aside | About sleep deprivation and the ring neurons, not a rule of the decision |
| [[Ho 2022#^c22]] | set aside | About sleep deprivation and the ring neurons, not a rule of the decision |
| [[Hurkey 2023#^c18]] | set aside | About the flight motor neurons, not the brain's signs. |
| [[Hurkey 2023#^c19]] | set aside | About motoneuron input, not a rule of the decision |
| [[Hurkey 2023#^c21]] | set aside | About the flight motor neurons, not the brain's signs. |
| [[Hurkey 2023#^c25]] | set aside | About flight motor neurons, not the antennal lobe. |
| [[Hurkey 2023#^c35]] | set aside | About flight motor neurons, not the antennal lobe. |
| [[Hurkey 2023#^c36]] | set aside | About flight motor neurons, not the antennal lobe. |
| [[Ichinose 2017#^c06]] | used | Rule 5, for: dopamine receptor affinities are not compared, so what dopamine does to a given cell is not known. |
| [[Kakaria 2017#^c09]] | set aside | A model's assumption, not evidence about the fly. |
| [[Kakaria 2017#^c11]] | set aside | A model's assumption, not evidence about the fly |
| [[Kakaria 2017#^c12]] | set aside | A model's assumption, not evidence about the fly |
| [[Kakaria 2017#^c13]] | set aside | A model's assumption, not evidence about the fly. |
| [[Kakaria 2017#^c14]] | set aside | A model's assumption, not evidence about the fly. |
| [[Kakaria 2017#^c15]] | set aside | A model's assumption, not evidence about the fly. |
| [[Kakaria 2017#^c31]] | set aside | A model's assumption, not evidence about the fly. |
| [[Kakaria 2017#^c35]] | set aside | A model's assumption, not evidence about the fly |
| [[Karuppudurai 2014#^c01]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c02]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c03]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c04]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c05]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c06]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c07]] | set aside | About eye cell types, which the decision leaves to the eye's work. |
| [[Karuppudurai 2014#^c09]] | set aside | About eye cell types, which the decision leaves to the eye's work. |
| [[Karuppudurai 2014#^c10]] | set aside | About eye cell types, which the decision leaves to the eye's work. |
| [[Karuppudurai 2014#^c13]] | set aside | About eye cell types, which the decision leaves to the eye's work. |
| [[Karuppudurai 2014#^c16]] | used | Rule 4, for: the photoreceptor input to Tm5c acts through a chloride channel, as histamine's does. |
| [[Karuppudurai 2014#^c18]] | set aside | About where Dm8 and Tm5c contact, not the sign of histamine's effect |
| [[Karuppudurai 2014#^c19]] | set aside | About eye cell types, which the decision leaves to the eye's work. |
| [[Kazama 2009#^c03]] | set aside | About how olfactory receptor neurons contact projection neurons, not the sign or count scale |
| [[Kazama 2009#^c05]] | set aside | About how olfactory receptor neurons contact projection neurons, not the sign or count scale |
| [[Kazama 2009#^c20]] | set aside | About how olfactory receptor neurons contact projection neurons, not the sign or count scale |
| [[Kazama 2009#^c21]] | set aside | About how olfactory receptor neurons contact projection neurons, not the sign or count scale |
| [[Kazama 2009#^c29]] | set aside | About how olfactory receptor neurons contact projection neurons, not the sign or count scale |
| [[Lappalainen 2024#^c08]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c09]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c10]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c11]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c12]] | used | Rule 4, for: another model signs histamine as hyperpolarizing, as the decision does. |
| [[Lappalainen 2024#^c13]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c14]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c15]] | used | Rule 4, against: R8 releases acetylcholine and histamine and its sign is set by whether the target carries ort, so histamine is not inhibitory everywhere. |
| [[Lappalainen 2024#^c16]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c23]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c24]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c30]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c32]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c33]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c34]] | set aside | A model's choice of sign or its performance, not evidence about the fly. |
| [[Lappalainen 2024#^c35]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c39]] | set aside | A model's assumption or a result of its own, not evidence about the fly |
| [[Lappalainen 2024#^c40]] | used | Rule 6, bears: synapse counts give relative and not absolute strengths, so a per-contact weight is not fixed by them. |
| [[Li 2016#^c22]] | set aside | Does not bear on any of the six rules |
| [[Li 2026#^c03]] | set aside | A model's assumption, not evidence about the fly |
| [[Li 2026#^c04]] | set aside | A model's assumption, not evidence about the fly |
| [[Li 2026#^c05]] | set aside | A model's way of giving strength, not evidence about the fly |
| [[Li 2026#^c15]] | set aside | A model's assumption, not evidence about the fly |
| [[Li 2026#^c17]] | used | Rule 6, against: a fit identifies only relative weights, so an absolute per-contact weight is not pinned down by it. |
| [[Lin 2024#^c01]] | used | Rule 6, for: counts are used as strength, which the authors call a proxy. |
| [[Lin 2024#^c02]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Lin 2024#^c03]] | used | Rule 6, against: synapse detection has a non-negligible error rate that differs between regions. |
| [[Lin 2024#^c04]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Lin 2024#^c05]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Lin 2024#^c06]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Lin 2024#^c07]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Lin 2024#^c08]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c09]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c11]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c12]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c13]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c14]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c18]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c19]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c20]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c21]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Lin 2024#^c22]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c26]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c27]] | set aside | A transmitter statistic or method, not the sign of a connection under a rule |
| [[Lin 2024#^c29]] | set aside | A thresholding or statistic of the FlyWire graph, not the count scale between datasets |
| [[Liu 2015#^c18]] | set aside | Does not bear on any of the six rules |
| [[Liu 2015#^c19]] | set aside | Does not bear on any of the six rules |
| [[Liu 2022#^c02]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c04]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c05]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c06]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c07]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c08]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c09]] | used | Rule 6, for: synapse density predicts the unitary EPSP, so counts carry strength (but density, not raw count). |
| [[Liu 2022#^c10]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c11]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c12]] | used | Rule 6, against: one connection had a much smaller EPSP than its synapse density predicts, so one weight per contact does not hold everywhere. |
| [[Liu 2022#^c15]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c16]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c18]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c31]] | set aside | About a model's synaptic parameters, not the sign rules |
| [[Liu 2022#^c32]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c35]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c36]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c37]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c40]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c45]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c46]] | set aside | About the hemibrain's PN-LHN connections or the model of them, not the scale between datasets |
| [[Liu 2022#^c47]] | set aside | About a model's synaptic parameters, not the sign rules |
| [[Maesani 2015#^c17]] | set aside | A model's parameter range |
| [[McCarthy 2011#^c20]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c21]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c22]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c23]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c24]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c25]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c26]] | set aside | About acetylcholine receptors on one clock neuron type, not a rule of the decision |
| [[McCarthy 2011#^c27]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[McCarthy 2011#^c30]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[McCarthy 2011#^c31]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[McCarthy 2011#^c32]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[McCarthy 2011#^c33]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[McCarthy 2011#^c34]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[McCarthy 2011#^c35]] | set aside | About GABA or glutamate acting on one clock neuron type; supports the not-taken glutamate item at most |
| [[Minnick 2026#^c08]] | used | Rule 6, against: another model runs the published 0.275 mV unchanged on a different connectome (BANC) without rescaling. |
| [[Minnick 2026#^c10]] | used | Rule 6, for: counts stand for contact area, the premise of a per-contact weight. |
| [[Minnick 2026#^c12]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c13]] | used | Rule 2, against: another model signs unpredicted neurons excitatory, as the published rule does and the decision departs from |
| [[Minnick 2026#^c14]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c15]] | set aside | A model's detail on another connectome, not a rule of the decision |
| [[Minnick 2026#^c16]] | used | Rule 1, for: predicted signs disagree with verified ones for 2,732 neurons, so a prediction is a weak basis and an alternative source of sign is wanted |
| [[Minnick 2026#^c19]] | set aside | A model's detail on another connectome, not a rule of the decision |
| [[Minnick 2026#^c25]] | used | Rule 3, for: the dense code comes from a loop with cholinergic local neurons read as full excitation, the failure the rule addresses |
| [[Minnick 2026#^c26]] | used | Rule 3, for: no electrical synapses, so cholinergic local neurons read as full-strength excitation, as the decision itself notes |
| [[Minnick 2026#^c29]] | used | Rule 3, against: signing every antennal-lobe local neuron inhibitory leaves too few Kenyon cells active, so a wholesale inhibitory sign is not clearly right |
| [[Minnick 2026#^c30]] | used | Rule 3, for: the predicted transmitters of the local neurons (105 cholinergic, 161 glutamatergic) show how many the rule's two conditions cover |
| [[Minnick 2026#^c31]] | used | Rule 3, for: a cell predicted cholinergic whose verified transmitter is GABA, the kind of misprediction the rule corrects |
| [[Minnick 2026#^c32]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c33]] | used | Rule 6, bears: sugar drives MN9 weakly (1.9 Hz at 200 Hz) with the published weight unscaled on BANC. |
| [[Minnick 2026#^c34]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c35]] | set aside | A model's detail on another connectome, not a rule of the decision |
| [[Minnick 2026#^c38]] | used | Rule 6, bears: whether a pathway conducts goes with its share of the target's input, which is unchanged by one factor on all counts. |
| [[Minnick 2026#^c39]] | used | Rule 6, bears: whether a pathway conducts goes with its share of the target's input, which is unchanged by one factor on all counts. |
| [[Minnick 2026#^c40]] | used | Rule 6, bears: whether a pathway conducts goes with its share of the target's input, which is unchanged by one factor on all counts. |
| [[Minnick 2026#^c41]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c42]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c44]] | set aside | A result of another model's runs, not evidence for a rule |
| [[Minnick 2026#^c48]] | set aside | A model's detail on another connectome, not a rule of the decision |
| [[Molina-Obando 2019#^c01]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c02]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c05]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c06]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c07]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c08]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c09]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c10]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c11]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c12]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c13]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c14]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c17]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c19]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c20]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c21]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c22]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c25]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c28]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c29]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c31]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c32]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c33]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c34]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c36]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c37]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c39]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c40]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c41]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c42]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Molina-Obando 2019#^c43]] | set aside | About glutamate and GABA receptors in the eye, which the decision leaves to the eye's work |
| [[Oh 2013#^c22]] | used | Rule 4, against: a chloride histamine receptor is expected to inhibit, yet in PDF neurons it may excite |
| [[Ozdil 2026#^c07]] | set aside | A model's way of weighing or an anatomy of another network, not a rule of the decision |
| [[Ozdil 2026#^c08]] | set aside | A model's way of weighing or an anatomy of another network, not a rule of the decision |
| [[Ozdil 2026#^c09]] | set aside | A model's assumption or a grooming result, not a rule of the decision |
| [[Ozdil 2026#^c10]] | set aside | A model's assumption or a grooming result, not a rule of the decision |
| [[Ozdil 2026#^c11]] | set aside | A model's assumption or a grooming result, not a rule of the decision |
| [[Ozdil 2026#^c16]] | set aside | A model's way of weighing or an anatomy of another network, not a rule of the decision |
| [[Ozdil 2026#^c17]] | set aside | A model's way of weighing or an anatomy of another network, not a rule of the decision |
| [[Ozdil 2026#^c18]] | set aside | A model's way of weighing or an anatomy of another network, not a rule of the decision |
| [[Ozdil 2026#^c19]] | set aside | A model's assumption or a grooming result, not a rule of the decision |
| [[Ozdil 2026#^c29]] | set aside | A model's assumption or a grooming result, not a rule of the decision |
| [[Ozdil 2026#^c30]] | set aside | A model's assumption or a grooming result, not a rule of the decision |
| [[Pool 2014#^c01]] | set aside | Does not bear on any of the six rules |
| [[Pool 2014#^c15]] | set aside | About one feeding neuron's targets, not a rule of the decision |
| [[Pospisil 2024#^c01]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c02]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c03]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c04]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c05]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c07]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c08]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c09]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c17]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c18]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c19]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c20]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c23]] | set aside | About a linear estimate of connection effect, not the scale between datasets |
| [[Pospisil 2024#^c27]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c28]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Pospisil 2024#^c32]] | set aside | A model's choice of sign or a mathematical property, not evidence about the fly |
| [[Rozenfeld 2019#^c05]] | set aside | About muscarinic receptors, not the sign of local neuron output |
| [[Rozenfeld 2019#^c07]] | set aside | About muscarinic receptors, not the sign of local neuron output |
| [[Rozenfeld 2019#^c10]] | set aside | About muscarinic receptors, not the sign of local neuron output |
| [[Rozenfeld 2019#^c11]] | used | Rule 3, for: the inhibitory local neurons most likely inhibit receptor neurons |
| [[Rozenfeld 2019#^c12]] | set aside | About muscarinic receptors, not the sign of local neuron output |
| [[Rozenfeld 2019#^c28]] | set aside | A model's assumption about the antennal lobe's wiring, not the sign of its local neurons |
| [[Rozenfeld 2019#^c29]] | set aside | A model's assumption about the antennal lobe's wiring, not the sign of its local neurons |
| [[Scheffer 2025#^c01]] | used | Rule 6, for: FIB-SEM shows about 1.5 times the synapses of SS-TEM, a count difference the factor stands for. |
| [[Scheffer 2025#^c04]] | used | Rule 6, for: table ratio of 1.26 between FAFB and the male CNS (cited by the decision as the 1.5 in the imaging methods). |
| [[Scheffer 2025#^c05]] | used | Rule 6, for: male CNS counts are higher than FAFB's in a way sex does not explain. |
| [[Scheffer 2025#^c06]] | set aside | A count of cells or a model of detection, not the scale between datasets |
| [[Scheffer 2025#^c07]] | used | Rule 6, for: male CNS counts are higher than FAFB's in a way sex does not explain. |
| [[Scheffer 2025#^c08]] | used | Rule 6, for: male CNS counts are higher than FAFB's in a way sex does not explain. |
| [[Scheffer 2025#^c09]] | used | Rule 6, for: male CNS counts are higher than FAFB's in a way sex does not explain. |
| [[Scheffer 2025#^c10]] | used | Rule 6, for: FIB-SEM shows about 1.5 times the synapses of SS-TEM, a count difference the factor stands for. |
| [[Scheffer 2025#^c11]] | set aside | A count of cells or a model of detection, not the scale between datasets |
| [[Scheffer 2025#^c12]] | used | Rule 6, for: how human-visible counts are estimated from detection recall and precision, so the counts of the two datasets can be compared. |
| [[Scheffer 2025#^c13]] | used | Rule 6, for: how human-visible counts are estimated from detection recall and precision, so the counts of the two datasets can be compared. |
| [[Scheffer 2025#^c14]] | used | Rule 6, for: how human-visible counts are estimated from detection recall and precision, so the counts of the two datasets can be compared. |
| [[Scheffer 2025#^c15]] | used | Rule 6, for: how human-visible counts are estimated from detection recall and precision, so the counts of the two datasets can be compared. |
| [[Scheffer 2025#^c16]] | used | Rule 6, for: how human-visible counts are estimated from detection recall and precision, so the counts of the two datasets can be compared. |
| [[Scheffer 2025#^c17]] | used | Rule 6, for: SS-TEM misses synapses oriented across the cutting plane, the explanation of the lower FlyWire counts. |
| [[Scheffer 2025#^c18]] | used | Rule 6, for: SS-TEM misses synapses oriented across the cutting plane, the explanation of the lower FlyWire counts. |
| [[Scheffer 2025#^c19]] | used | Rule 6, for: SS-TEM misses synapses oriented across the cutting plane, the explanation of the lower FlyWire counts. |
| [[Scheffer 2025#^c20]] | used | Rule 6, for: SS-TEM misses synapses oriented across the cutting plane, the explanation of the lower FlyWire counts. |
| [[Scheffer 2025#^c21]] | used | Rule 6, for: SS-TEM misses synapses oriented across the cutting plane, the explanation of the lower FlyWire counts. |
| [[Scheffer 2025#^c22]] | used | Rule 6, bears: FIB-SEM links a T-bar to several PSDs and FAFB does not, so what a synapse is counted as differs between the datasets. |
| [[Scheffer 2025#^c23]] | used | Rule 6, for: missing synapses are random, so a uniform factor on counts is a fair first model. |
| [[Scheffer 2025#^c24]] | used | Rule 6, for: completion rates of FlyWire and MaleCNS are close (41.9 and 40.1 percent). |
| [[Scheffer 2025#^c25]] | set aside | A count of cells or a model of detection, not the scale between datasets |
| [[Scheffer 2025#^c26]] | used | Rule 6, bears: how often a 20-synapse connection is seen as strong differs by dataset (33% in FAFB, 62% in the male CNS), bearing on the 20-contact cutoff. |
| [[Scheffer 2025#^c27]] | used | Rule 6, bears: how often a 20-synapse connection is seen as strong differs by dataset (33% in FAFB, 62% in the male CNS), bearing on the 20-contact cutoff. |
| [[Scheffer 2025#^c28]] | used | Rule 6, bears: how often a 20-synapse connection is seen as strong differs by dataset (33% in FAFB, 62% in the male CNS), bearing on the 20-contact cutoff. |
| [[Scheffer 2025#^c29]] | used | Rule 6, for: rearing differences are put aside as an explanation of the count difference. |
| [[Schuecker 2017#^c11]] | set aside | About a cortical model |
| [[Schuecker 2017#^c14]] | set aside | About a cortical model |
| [[Schuecker 2017#^c15]] | set aside | A model of the macaque cortex, about another animal |
| [[Schuecker 2017#^c16]] | set aside | A model of the macaque cortex, about another animal |
| [[Schuecker 2017#^c29]] | set aside | A model of the macaque cortex, about another animal |
| [[Schuecker 2017#^c36]] | set aside | A model of the macaque cortex, about another animal |
| [[Seki 2010#^c01]] | used | Rule 3, for: staining shows the local neurons are nearly all GABAergic |
| [[Seki 2010#^c02]] | used | Rule 3, for: 76.6% GABA-positive and 6.9% ChAT-positive among labelled local neurons |
| [[Seki 2010#^c04]] | used | Rule 3, for: bears on how large the cholinergic fraction of local neurons is, which the rule's cholinergic condition depends on |
| [[Seki 2010#^c05]] | used | Rule 3, for: staining shows the local neurons are nearly all GABAergic |
| [[Seki 2010#^c07]] | used | Rule 3, for: staining shows the local neurons are nearly all GABAergic |
| [[Seki 2010#^c21]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Seki 2010#^c22]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Seki 2010#^c23]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Seki 2010#^c24]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Seki 2010#^c25]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Seki 2010#^c26]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Seki 2010#^c28]] | set aside | Anatomy of local neuron classes, not their transmitter |
| [[Shiu 2022#^c01]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2022#^c02]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2022#^c03]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2022#^c04]] | used | Rule 6, bears: FlyWire counts depend on a cleft-score cutoff, and the weight was fitted on counts made with one. |
| [[Shiu 2022#^c05]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2022#^c06]] | set aside | A prediction or behaviour in the feeding circuit, not a rule of the decision |
| [[Shiu 2022#^c07]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2022#^c08]] | set aside | A prediction or behaviour in the feeding circuit, not a rule of the decision |
| [[Shiu 2022#^c09]] | set aside | A prediction or behaviour in the feeding circuit, not a rule of the decision |
| [[Shiu 2022#^c10]] | set aside | A prediction or behaviour in the feeding circuit, not a rule of the decision |
| [[Shiu 2022#^c11]] | set aside | A prediction or behaviour in the feeding circuit, not a rule of the decision |
| [[Shiu 2022#^c13]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2022#^c14]] | set aside | About taste circuits traced by hand or how a synapse was called, not a rule of the decision |
| [[Shiu 2024#^c18]] | used | Rule 6, for: a connection's strength is its synapse count times one weight, the quantity the rule rescales |
| [[Shiu 2024#^c19]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c20]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c27]] | used | Rule 1, for: the published rule makes only GABA and glutamate inhibitory, so a neuron with no prediction excites |
| [[Shiu 2024#^c30]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c32]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c33]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c34]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c35]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c48]] | used | Rule 1, for: the model's accuracy is limited by the transmitter predictions, which the rule replaces where absent |
| [[Shiu 2024#^c51]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c56]] | set aside | About whether the weights matter, not their scale between datasets |
| [[Shiu 2024#^c62]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c66]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c67]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c76]] | set aside | A result or assumption of the published model about glutamate or behaviour, not a rule of the decision |
| [[Shiu 2024#^c78]] | used | Rule 5, for: the published model failed for the neuromodulatory neuron Usnea, which it makes excitatory |
| [[Sustar 2026#^c09]] | set aside | About glutamate receptors in muscle, not a sign rule of the decision |
| [[Sustar 2026#^c11]] | set aside | About glutamate receptors in muscle, not a sign rule of the decision |
| [[Sustar 2026#^c12]] | set aside | About glutamate receptors in muscle, not a sign rule of the decision |
| [[Sustar 2026#^c14]] | set aside | About glutamate receptors in muscle, not a sign rule of the decision |
| [[Sustar 2026#^c15]] | set aside | About glutamate receptors in muscle, not a sign rule of the decision |
| [[Sustar 2026#^c16]] | set aside | About glutamate receptors in muscle, not a sign rule of the decision |
| [[Tastekin 2025#^c01]] | set aside | About taste circuit transmitters or behaviour, not a rule of the decision |
| [[Tastekin 2025#^c02]] | set aside | About taste circuit transmitters or behaviour, not a rule of the decision |
| [[Tastekin 2025#^c03]] | set aside | About taste circuit transmitters or behaviour, not a rule of the decision |
| [[Tastekin 2025#^c04]] | set aside | About taste-peg neurons or a count of cells, not a rule of the decision |
| [[Tastekin 2025#^c05]] | set aside | About taste circuit transmitters or behaviour, not a rule of the decision |
| [[Tastekin 2025#^c06]] | set aside | About taste circuit transmitters or behaviour, not a rule of the decision |
| [[Tastekin 2025#^c13]] | used | Rule 6, bears: a cleft threshold of 50 gives different FlyWire counts than the files the weight was fitted on. |
| [[Tastekin 2025#^c14]] | set aside | About taste-peg neurons or a count of cells, not a rule of the decision |
| [[Tastekin 2025#^c15]] | set aside | About taste-peg neurons or a count of cells, not a rule of the decision |
| [[Tastekin 2025#^c16]] | set aside | About taste-peg neurons or a count of cells, not a rule of the decision |
| [[Tobin 2017#^c01]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c02]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c06]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c07]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c08]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c09]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c10]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c11]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c12]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c13]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c14]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c15]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c16]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c17]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c18]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c19]] | set aside | Does not bear on any of the six rules |
| [[Tobin 2017#^c20]] | used | Rule 3, for: multiglomerular antennal-lobe profiles are probably inhibitory local neurons |
| [[Tobin 2017#^c21]] | used | Rule 6, for: the unitary EPSP rises in step with synapse number at equal conductance, the premise of a per-contact weight. |
| [[Tobin 2017#^c22]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c26]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c27]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c28]] | used | Rule 6, for: the unitary EPSP rises in step with synapse number at equal conductance, the premise of a per-contact weight. |
| [[Tobin 2017#^c29]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c30]] | used | Rule 6, for: contact size does not vary with count, so a count stands for strength. |
| [[Tobin 2017#^c37]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Tobin 2017#^c40]] | set aside | About the anatomy of one glomerulus's connections or its model, not the scale between datasets |
| [[Turner 2021#^c01]] | set aside | Does not bear on any of the six rules |
| [[Turner 2021#^c03]] | set aside | A region-level correlation measure, not a rule of the decision |
| [[Turner 2021#^c06]] | used | Rule 6, against: synapse counts predict functional connectivity no better than cell counts at the mesoscale. |
| [[Turner 2021#^c07]] | set aside | A region-level correlation measure, not a rule of the decision |
| [[Turner 2021#^c10]] | set aside | A region-level correlation measure, not a rule of the decision |
| [[Turner 2021#^c12]] | set aside | A region-level correlation measure, not a rule of the decision |
| [[Turner 2021#^c18]] | used | Rule 6, against: synapse counts predict functional connectivity no better than cell counts at the mesoscale. |
| [[Yaksi 2010#^c01]] | used | Rule 3, for: krasavietz LNs, whose excitatory ones are the few the rule gets wrong, are identified as a small set |
| [[Yaksi 2010#^c02]] | used | Rule 3, against: one LN type both excites and inhibits projection neurons, so an all-inhibitory sign does not hold |
| [[Yaksi 2010#^c03]] | used | Rule 3, against: the excitation of PNs survives chemical block, so it is electrical and the model cannot carry it |
| [[Yaksi 2010#^c04]] | used | Rule 3, against: the fast depolarising part of the LN-to-PN effect is not chemical, so the rule's inhibition misses it |
| [[Yaksi 2010#^c07]] | used | Rule 3, against: 37 of 74 LN-PN pairs excitatory against 17 inhibitory, so excitatory LN output is not rare |
| [[Yaksi 2010#^c08]] | used | Rule 3, against: excitatory LNs are found in the ventral region, so some local neurons do excite |
| [[Yaksi 2010#^c09]] | used | Rule 3, for: dorsal LNs hyperpolarise PNs, as the rule gives |
| [[Yaksi 2010#^c12]] | used | Rule 3, against: LNs with these properties always depolarised the PN, so a class of local neurons excites |
| [[Yaksi 2010#^c13]] | set aside | About how excitatory local neurons connect to projection neurons, not the count of contacts or the sign of local neurons generally |
| [[Yaksi 2010#^c19]] | used | Rule 3, against: lateral excitation of PNs is seen in all test odours, which an all-inhibitory local sign cannot give |
| [[Yaksi 2010#^c21]] | used | Rule 3, against: Cd2+ did not weaken the eLN effect on PNs, consistent with an electrical route |
| [[Yaksi 2010#^c30]] | set aside | About how excitatory local neurons connect to projection neurons, not the count of contacts or the sign of local neurons generally |
| [[Yaksi 2010#^c35]] | used | Rule 3, against: eLNs depolarise iLNs, the excitatory output the decision says the model cannot represent |
| [[Yaksi 2010#^c36]] | used | Rule 3, against: the eLN-to-iLN excitation is chemical and nicotinic, so cholinergic output exists there |
| [[Yaksi 2010#^c39]] | used | Rule 3, against: the eLN-to-iLN connection depends on gap junctions, which the model lacks |
| [[Yaksi 2010#^c42]] | used | Rule 3, for: iLNs hyperpolarise eLNs through GABA, as the rule gives |
| [[Yaksi 2010#^c45]] | used | Rule 3, for: iLNs never made excitatory chemical connections and sometimes inhibitory ones |
| [[Yaksi 2010#^c47]] | used | Rule 3, against: eLNs do not release acetylcholine onto PNs, so a cholinergic prediction does not mean chemical excitation there |
| [[Yaksi 2010#^c49]] | used | Rule 3, against: eLN output onto PNs is largely electrical and onto iLNs largely chemical, which is what the decision says it cannot model |
| [[Yaksi 2010#^c52]] | used | Rule 3, against: odour-evoked lateral excitation depends on gap junctions, which the model lacks |
| [[Yaksi 2010#^c67]] | used | Rule 3, for: eLNs recruit GABAergic inhibition through iLNs, the cholinergic output onto inhibitory cells the decision cites |
| [[Yaksi 2010#^c73]] | set aside | About how excitatory local neurons connect to projection neurons, not the count of contacts or the sign of local neurons generally |
| [[Yaksi 2010#^c74]] | set aside | About how excitatory local neurons connect to projection neurons, not the count of contacts or the sign of local neurons generally |
| [[Yaksi 2010#^c75]] | used | Rule 3, against: eLN synapses onto iLNs are stronger than onto PNs, so their excitatory output is substantial |
| [[Behnia 2014#^c13]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Behnia 2014#^c14]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Behnia 2014#^c39]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Borst 2025#^c05]] | set aside | A model's assumption, not evidence about the fly. |
| [[Borst 2025#^c06]] | set aside | A model's construction, not evidence about the fly. |
| [[Borst 2025#^c08]] | used | Rule 6, against: another model gives each cell type its own gain instead of one factor for all contacts. |
| [[Borst 2025#^c47]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Clark 2011#^c02]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Clark 2011#^c11]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Clark 2011#^c17]] | used | Rule 4, for: calcium falling with contrast in L1 and L2 fits the histamine-gated chloride channel that inhibits. |
| [[Correig 2026#^c15]] | set aside | A model's assumption, not evidence about the fly. |
| [[Correig 2026#^c17]] | set aside | How a model learns its gains. |
| [[Correig 2026#^c18]] | set aside | A model's alternative choice of sign, not evidence about the fly. |
| [[Currier 2023#^c23]] | used | Rule 4, for, as a review reports it: histamine opens chloride channels and is inhibitory. |
| [[Currier 2023#^c24]] | used | Rule 4, for, as a review reports it: ort is on most photoreceptor targets but HisCl1 only on glia and R7/R8, so the receptor varies by cell. |
| [[Currier 2023#^c27]] | used | Rule 4, for, as a review reports it: histamine makes reciprocal inhibition between R7 and R8. |
| [[Currier 2023#^c38]] | set aside | Wiring of photoreceptors, not the sign or the scale. |
| [[Currier 2023#^c42]] | used | Rule 4, for, as a review reports it: L1 to L3 get inhibitory histaminergic input and hyperpolarise to light. |
| [[Currier 2023#^c45]] | used | Rule 4, for, as a review reports it: L1 to L4 hyperpolarise to ON, though L1 is glutamatergic and L2 to L5 cholinergic. |
| [[Currier 2023#^c61]] | set aside | Who the partners of L1 to L3 are, not the sign. |
| [[Currier 2023#^c71]] | set aside | A review's table of transmitters of motion cells, left to the eye's work. |
| [[Currier 2023#^c72]] | set aside | A review's table of transmitters of motion cells, left to the eye's work. |
| [[Currier 2023#^c83]] | used | Rule 1, for, as a review reports it: silencing glutamatergic Mi9 suggests it gives inhibitory input. |
| [[Currier 2023#^c96]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Currier 2023#^c97]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Dau 2016#^c29]] | used | Rule 4, for: a mutant lacking histamine input shows lamina cells tonically depolarised, so histamine inhibits them. |
| [[Dau 2016#^c30]] | used | Rule 4, for: histamine feedforward hyperpolarises the lamina cell it reaches. |
| [[Dau 2016#^c31]] | set aside | About feedback to photoreceptors, not about the rules. |
| [[Dau 2016#^c34]] | set aside | About what the histamine mutant shows of blindness, not the sign of the connection. |
| [[Davis 2020#^c55]] | set aside | Who Dm9 contacts, not the sign or the scale. |
| [[Davis 2020#^c56]] | used | Rule 4, for: R7 and R8 hyperpolarise Dm9 through ort; Rule 1, against: excitatory input from Dm8, probably glutamatergic. |
| [[Davis 2020#^c58]] | used | Rule 4, for: photoreceptor histamine opens ort chloride channels and hyperpolarises L1. |
| [[Davis 2020#^c59]] | used | Rule 1, for: reduced glutamate from L1 closes GluCl channels and depolarises Mi1, so glutamate inhibits there. |
| [[Davis 2020#^c62]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Fendl 2020#^c28]] | used | Rule 1, for: Mi9's glutamatergic synapse onto T4 is said to be inhibitory. |
| [[Fendl 2020#^c31]] | set aside | About a GABA receptor in T4 and T5, which the rules do not cover. |
| [[Fendl 2020#^c32]] | set aside | About a cholinergic receptor in T4 and T5, which the rules do not cover. |
| [[Gao 2008#^c09]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c10]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c11]] | set aside | A cell type with a receptor but no photoreceptor input, which the decision does not weigh. |
| [[Gao 2008#^c14]] | set aside | A definition of how a synapse's direction is read. |
| [[Gao 2008#^c15]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c16]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c17]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c18]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c19]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gao 2008#^c23]] | set aside | A cell type's transmitter in the eye, left to the eye's work. |
| [[Gao 2008#^c24]] | set aside | Transmitters of L1 and L2 in the eye, left to the eye's work. |
| [[Gao 2008#^c25]] | set aside | Transmitters of Ort-expressing cells in the eye, left to the eye's work. |
| [[Gao 2008#^c27]] | set aside | Transmitters of Ort-expressing cells in the eye, left to the eye's work. |
| [[Gao 2008#^c32]] | set aside | Where a presynaptic marker lies, not the rules. |
| [[Gao 2008#^c33]] | set aside | A guess about colour opponency, not the rules. |
| [[Garner 2024#^c02]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Garner 2024#^c03]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Garner 2024#^c10]] | used | Rule 4, for: R7 gives direct inhibitory input to MeTu3b. |
| [[Garner 2024#^c14]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Gruntman 2018#^c11]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Gruntman 2018#^c25]] | set aside | A model's construction, not evidence about the fly. |
| [[Gruntman 2018#^c26]] | set aside | A model's construction, not evidence about the fly. |
| [[Gruntman 2018#^c36]] | set aside | A model's construction, not evidence about the fly. |
| [[Gruntman 2018#^c43]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Hoeller 2026#^c05]] | set aside | A pattern in counts across the eye, not the scale between datasets. |
| [[Hoeller 2026#^c07]] | set aside | What is missing in the lamina, not about the rules. |
| [[Hoeller 2026#^c08]] | set aside | Filled-in cells of the eye's dataset, not about the rules. |
| [[Hoeller 2026#^c09]] | set aside | A model's assumption for filled-in cells, not evidence about the fly. |
| [[Hoeller 2026#^c10]] | set aside | A model's method for filled-in cells, not evidence about the fly. |
| [[Hoeller 2026#^c11]] | set aside | A model's choice of weight, not evidence about the fly. |
| [[Hoeller 2026#^c16]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Hoeller 2026#^c18]] | set aside | A model's predicted sign for one cell type, not evidence about the fly. |
| [[Hoeller 2026#^c25]] | set aside | A model result on whether signs help, not evidence about the fly. |
| [[Hoeller 2026#^c26]] | set aside | A model's choice of sign for L1, not evidence about the fly. |
| [[Hoeller 2026#^c27]] | used | Rule 4, against: another model signs histamine, as any other transmitter, excitatory, by convention. |
| [[Hoeller 2026#^c39]] | used | Rule 6, against: only about 55 per cent of postsynapses are assigned against 97 per cent of outputs, so counts depend on detection. |
| [[Kind 2021#^c01]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c02]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c03]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c04]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c05]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c06]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c07]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c08]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c09]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c10]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c11]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c12]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c13]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c18]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c19]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c20]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c21]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c22]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c23]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c24]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c25]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c26]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c27]] | set aside | A definition of what a count of connections is. |
| [[Kind 2021#^c28]] | set aside | A definition of selectivity. |
| [[Kind 2021#^c29]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c30]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c31]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c32]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c33]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c34]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c35]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c36]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c37]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c38]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c39]] | set aside | A count of contacts or cells, not the sign or the scale across datasets. |
| [[Kind 2021#^c40]] | used | Rule 4, for: the photoreceptor input is read as lateral inhibition between R7 and R8 and from Dm9. |
| [[Lappalainen 2024#^c76]] | set aside | A model's cluster of signs for T4, not evidence about the fly. |
| [[Matsliah 2024#^c04]] | used | Rule 6, against: the detector misses photoreceptor outputs in FlyWire, so counts from photoreceptors are qualitative and one factor cannot hold there. |
| [[Matsliah 2024#^c09]] | used | Rule 6, for: FlyWire's counts agree closely with an earlier reconstruction of the same columns. |
| [[Matsliah 2024#^c10]] | set aside | A cell type's missing outputs, not the sign or the scale. |
| [[Matsliah 2024#^c12]] | used | Rule 1, for: L1 is glutamatergic and so inhibitory, which is how the dataset reads it. |
| [[Matsliah 2024#^c18]] | set aside | A predicted transmitter by cell type, left to the eye's work. |
| [[Matsliah 2024#^c19]] | set aside | One cell type's transmitter in the eye, left to the eye's work. |
| [[Matsliah 2024#^c25]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Matulis 2020#^c30]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Matulis 2020#^c31]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Matulis 2020#^c32]] | used | Rule 1, for: picrotoxin blocks glutamate-gated chloride channels and changes Mi1's response, so glutamate acts as an inhibitory input there. |
| [[Matulis 2020#^c33]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Matulis 2020#^c37]] | used | Rule 1, for: Mi1 receives glutamate through a chloride channel, which inverts the sign of the signal from L1. |
| [[Nern 2025#^c26]] | set aside | A count of missing cells, not of the sign or the scale. |
| [[Nern 2025#^c30]] | set aside | A count of unresolved cells, not of the sign or the scale. |
| [[Nern 2025#^c34]] | set aside | The completeness of the lamina, not about the rules. |
| [[Nern 2025#^c35]] | used | Rule 6, against: only about half of connections are complete, so a count depends on what is traced. |
| [[Nern 2025#^c36]] | set aside | A definition of what a connection count is. |
| [[Nern 2025#^c37]] | used | Rule 6, against: presynapses and postsynapses are assigned differently, so a ratio of contacts depends on method. |
| [[Nern 2025#^c38]] | set aside | A ratio of presynapses to postsynapses, not the scale across datasets. |
| [[Nern 2025#^c39]] | used | Rule 6, against: counts per presynapse differ by predicted transmitter, so a single factor is not uniform. |
| [[Nern 2025#^c41]] | used | Rule 1, against: the sign of a connection depends on the presynaptic transmitter and on the postsynaptic receptors. |
| [[Nern 2025#^c42]] | set aside | An assumption that cholinergic cells excite and the rest inhibit, not a measurement. |
| [[Nern 2025#^c43]] | set aside | An assumption about one cell type's output sign, not a measurement. |
| [[Nern 2025#^c45]] | used | Rules 1 and 5, for and against: most neurons release one dominant transmitter, but the method cannot see co-transmission. |
| [[Nern 2025#^c46]] | used | Rule 5, against: predictions of the monoamines are the less reliable ones. |
| [[Nern 2025#^c47]] | used | Rule 1, for: predicted transmitters agree between datasets in 92.5 per cent of types, and the glutamate-GABA mismatches run one way. |
| [[Nern 2025#^c49]] | set aside | Where contacts lie in the optic lobe, not the sign or the scale. |
| [[Nern 2025#^c51]] | set aside | A speculation about the motion pathway, not about the rules. |
| [[Pang 2024#^c01]] | used | Rule 4, for: L1 and L2 hyperpolarise to light, the histamine response. |
| [[Pang 2024#^c23]] | used | Rule 4, for: L1 and L2 are described as receiving inhibitory input from R1 to R6. |
| [[Vieira 2026#^c16]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Vieira 2026#^c18]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Vieira 2026#^c24]] | set aside | A model's construction, not evidence about the fly. |
| [[Yang 2016#^c15]] | set aside | About the eye's own circuit, which the decision leaves to the eye's work. |
| [[Yang 2016#^c21]] | used | Rule 1, for: the glutamatergic L1 synapse onto Mi1 and Tm3 inverts the sign, while L2's cholinergic one does not. |
| [[Yang 2016#^c23]] | used | Rule 1, for: L1's glutamatergic synapses invert the sign in layer M5 as in M1. |
| [[Yang 2016#^c24]] | used | Rule 1, for: the glutamatergic L1 synapse inverts the response, while the cholinergic L2 one preserves it. |
| [[Yang 2016#^c47]] | used | Rule 1, for: a sign inversion after L1 makes its pathway ON, consistent with glutamate inhibiting. |
| [[Zheng 2006#^c05]] | used | Rule 4, for: lamina cells hyperpolarise to photoreceptor depolarisation, the histamine response. |
| [[Zheng 2006#^c23]] | set aside | A model's assumption about feedback transmitter, not evidence about the fly. |
| [[Zheng 2006#^c24]] | set aside | A model's sign rule, not evidence about the fly. |
| [[Zheng 2006#^c26]] | set aside | An assumption stated as not measured, about amacrine cells. |
| [[Freifeld 2013#^c29]] | set aside | About what GABA does to L2's responses, in the eye, which the decision leaves to the eye's work. |
| [[Freifeld 2013#^c31]] | set aside | About what GABA does to L2's responses, in the eye, which the decision leaves to the eye's work. |
| [[Freifeld 2013#^c32]] | used | Rule 4, for: the photoreceptor's output to L2 is carried by a histamine-gated chloride channel; the claim is about what GABA adds to it. |
| [[Juusola 1995a#^c05]] | used | Rule 4, for: a lamina cell hyperpolarises when the photoreceptor depolarises, recorded on both sides, in the blowfly. |
| [[Juusola 1995a#^c29]] | used | Rule 4, for: the lamina cell's signal is the photoreceptor's inverted, in the blowfly. |
| [[Juusola 1995a#^c36]] | used | Rule 4, for: the lamina cell follows the photoreceptor at a phase of about 180 degrees, a plain inversion, in the blowfly. |
| [[Juusola 1995a#^c73]] | set aside | About how histamine's channel amplifies under tonic release, an interpretation of gain and not of sign. |
| [[Zheng 2009#^c03]] | used | Rule 4, for: lamina cells of Drosophila hyperpolarise to the photoreceptors' depolarisation; the chloride channel is the article's attribution. |
| [[Nikolaev 2009#^c02]] | used | Rule 4, for: a lamina cell of Drosophila hyperpolarises to light pulses. |
| [[Nikolaev 2009#^c26]] | used | Rule 4, for: with less histamine reaching them the lamina cells sit 11 mV higher, read as histamine hyperpolarising them; and the L2 feedback onto photoreceptors is read as excitatory, as the sign rule has acetylcholine. |
| [[Nikolaev 2009#^c44]] | set aside | An expectation about amacrine cells from the receptors they share, not a recording. |
| [[Mansour 2026#^c03]] | used | Rule 4, for: lamina cells of the housefly hyperpolarise to light increments. |
| [[Mansour 2026#^c30]] | set aside | A model's account of the feedback from the lamina to the photoreceptor, in the housefly. |
| [[Mansour 2026#^c33]] | set aside | A model's rule for histamine release and its chloride channel, not a measurement; it gives histamine the sign rule 4 does. |
| [[Mansour 2026#^c43]] | set aside | A model's result about information through one connection, not about a sign or a count. |
| [[Weckstrom 2010#^c04]] | set aside | The tetrads of a blowfly's cartridge, from a drawing after another article; a count in another animal by another method, not one the rule for counts can use. |
| [[Weckstrom 2010#^c37]] | used | Rule 4, for: the photoreceptor's synapse onto the lamina cells inverts the sign, in the blowfly. |
