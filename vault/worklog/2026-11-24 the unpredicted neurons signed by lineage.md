The user returned after a few days, agreed the next step (turn the runaway result into a model variant, reading the evidence for the eight cell types first), left the choice about the receptors' spontaneous firing to the agent, and went to fetch the optic lobe receptor data.

- **Decided for the user, at their word ("use your best judgement"):** the receptors' spontaneous firing will be built as a declared stand-in that can be switched off, and is on in no preset for now, since the published model runs away from it. Not yet built.
- **Told the user where the optic lobe data are:** opticlobe.com and GEO GSE116969 for [[Davis 2020]], to go in `vault/source/davis-2020/data/`.
- **The eight cell types in the datasets' own tables** ([[fidelity]], section [[fidelity#27. The unpredicted neurons signed by their lineage, and what is then left|27]]): [[GLNO]]'s lineage is glutamatergic by ground truth; AN07B004 and WEDPN16_d are of cholinergic lineages, against FlyWire's label; five have no lineage. The articles the ground-truth table cites were not read.
- **A rule from lineage in place of FlyWire's labels**, as experiments (seven files): unpredicted neurons take their lineage's sign, the rest of them have no effect, counts per receiving cell. It accounts for MaleCNS's part of the runaway and answers sugar more strongly than `settled`. [[findings#41. The neurons with no transmitter prediction are mostly inhibitory by lineage; signed that way, the whole runaway comes down to one cell type of the antennal lobe|Finding 41]].
- **What is left is [[Q012 lln1 bc sign|Q012]]**: one cell type of the antennal lobe, whose sign the predictions and the network's stability disagree on.

Not done: no preset was added and no decision note written, because the candidate does nothing for the antennal lobe without the one override that has no source. The lists of lineages were made by a scratch script and are written into the experiment files; a kept generator goes with the variant when it is built. Sugar on the legs does not reach the proboscis under any stable candidate.

## Later the same day: the optic lobe's receptor data

The user fetched the deposit of [[Davis 2020]] from GEO. From it: [[glutamate receptor calls by cell type]] (made by `scripts/receptor-calls/table.py`), one experiment ([[fidelity]], section [[fidelity#28. Glutamate by the receiving cell, in the eye|28]]) and [[findings#42. Where the eye's glutamate can be signed from receptors it is excitatory, and in the model it makes no difference|finding 42]]. The inhibitory glutamate channel is transcribed in most cell types beside excitatory receptors, so transcripts give a sign only for the few cell types that lack it; those are in the eye, and reversing the model's sign there changes nothing while the cells are silent. [[Q031 where glutamate excites|Q031]] and [[glutamate receptors]] say so. Not done: the deposit's tables were not compared with the article's figures; the other receptor families (GABA, acetylcholine, histamine) were not tabulated.

## Later still: the antennal lobe

- **Run on FlyWire** (`uv run validate flywire-smell`, extended): the saturation after smell is carried by the local neurons' signs. 166 of 429 excite in the published files; with all of them inhibitory the projection neurons follow the drive. One type made inhibitory is not enough there.
- **Read, by helpers, for the local neurons of the antennal lobe:** [[Chou 2010]] (34 claims, from the publisher's XML), [[Seki 2010]] (31, from a PDF, numbers looked at on pages 6 and 9) and [[Yaksi 2010]] (81, from a PDF, pages 2 and 9 looked at). The claims cited in the records were opened by the agent. Listed for [[Q012 lln1 bc sign|Q012]] and not read, having no text here: Olsen 2008, Liu 2013, Huang 2010, Shang 2007.
- **Two experiments on MaleCNS** ([[fidelity]], section [[fidelity#29. The antennal lobe: its local neurons' signs, on FlyWire and on MaleCNS|29]]; [[findings#43. The antennal lobe saturates because a third of its local neurons are predicted to excite; in the fly nearly all inhibit, and the few that excite do it through electrical synapses|finding 43]]): with the local neurons predicted cholinergic made inhibitory, the lobe is quiet at rest and silent after every sense.
- **Where it leaves the runaway:** accounted for, in three parts, each with a source or data behind it. [[Q014 cause of runaway|Q014]]'s next step is the variant that replaces `settled`; nothing was made a preset today.

## Last: the preset `lineage`

The user said to go ahead with the variant that replaces `settled`.

- **Built:** a third preset the core carries, `lineage` (`crates/drosophila-core/presets/lineage.json`), written by `uv run validate lineage` from the published graph file's own neuron table. The bench has it by name and the app lists it. The default is unchanged: the published model.
- **Its six rules and the evidence for each:** [[D002 the lineage preset|D002]]. What each departs from and what would replace it: [[deviations#9. The lineage preset|deviations, section 9]]. What it measures: [[fidelity]], section [[fidelity#30. The preset lineage|30]]; [[findings#44. A preset with a reason for each of its signs is as stable as the settled preset and answers sugar half as strongly; how the counts are corrected decides that answer|finding 44]]. Its limits: [[limitations#^C7|limitation C7]].
- **Changed on the way:** the count correction. The table by pair of cell types, used in the experiments of 2026-11-21 and of this morning, is not in the preset: some of its scales are in the hundreds, from cell types split differently in the two datasets, and it makes MaleCNS's wiring FlyWire's. The preset uses one factor, 0.609, from the matched pairs with at least 20 contacts in both animals. A table by pair of superclasses was tried and does no better than the one factor (`uv run validate counts` writes all three).
- **Every claim on the decision's two subjects is weighed**: 601 rows. Twenty-three by the agent; 578 drafted by three helpers from each claim's statement, of which 132 are marked as bearing on a rule and 446 set aside with a reason. The claims the helpers flagged as cutting hardest against a rule were opened by the agent and are written into the decision under "What cuts against it". The set-aside reasons were not read one by one.
- **Checked:** the five standing experiments with their base changed give the same verdict on all 22 expectations as under `settled`; the app's command tests pass with the three presets.
- **Not done:** the Python package's presets do not include it; no graph file is built for it; the preset was not opened in the app's window and looked at. The backlog has these ("The preset `lineage`: what is left").
- **For the user:** which preset is the default, and whether there is to be an alias `latest`. Under `lineage` the fly answers sugar about half as strongly as under `settled` and halts less at food.

## And `latest`

The user: "latest works. Latest could just be a special option that's essentially a pointer to whatever is the most recent preset."

- **Built:** `latest` is a name the core resolves to the most recent preset it carries, `lineage` now (`Variant::LATEST_IS`). It is not in the list of presets. An experiment that names it as a base is read with the preset's own name in its place, and the app's backend does the same when a simulation is opened, so nothing that is kept says `latest` ([[bench]]; [[app design#8. What is built|app design, section 8]]).
- **In the app:** an option after the presets on Simulate. Looked at in a headless browser with a real click.
- **Not changed:** which preset is used when none is named. The published model is still the model's default, and Simulate still opens under `settled`. The user's answer was read as yes to the pointer; whether `latest` is also to be what opens by default was not said, and is asked.
- The preset's description lost its last sentence about how the file is written, which is not for the app's reader.

## And the default

The user: "Yes I think latest should be what opens by default." The app's backend now opens a simulation under `latest` when no preset is named, where it opened under `settled`; the app's tests compare such a simulation with the core's fly of the same preset. Changed with it: [[D002 the lineage preset|D002]], [[deviations#9. The lineage preset|deviations, section 9]] and the app's design note, which had said it was not the default. Not changed: experiments name their own preset; the graph file that is built is the published model's; the Python package does not know the preset.

