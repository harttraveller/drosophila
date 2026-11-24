---
id: Q032
title: Where does a graded cell sit in the dark, and what does it release there?
status: open
opened: 2026-11-24
kind: both
raised-by: agent
needs: the stand-in for the outer photoreceptors that the dataset lacks, to see single columns
---
The model can now have neurons that do not spike ([[graded neurons]]). Their release is set by four numbers that are the same for every cell and that no source measures. With them, the cells of the lamina and medulla are pushed in the dark to where their release stops, and light then reaches Tm3 and not Mi1. What sets each cell's working point in the fly is not known to the project.

## Why it matters

Everything the eye does after the photoreceptor depends on each cell being inside its range before light changes: a cell at the floor of its release cannot signal a fall, and its targets cannot be released from it. The first run shows the model's cells are not inside theirs ([[findings#45. With cells that do not spike, light reaches the medulla, and the lamina moves as the fly's does; one rule of release for every cell leaves most of them below where their release stops|finding 45]]). Until this is settled the graded cells stay out of every preset.

## What is known

- **No source read in full gives release against voltage** for a photoreceptor, a lamina cell or a medulla cell, or the amount released in the dark ([[graded transmission]], [[photoreceptor response]]).
- **Three abstracts say it has been measured at the first synapse of larger flies** ([[references]], "The eye's first synapse"; abstracts only, read on 2026-11-24). Release is tonic in the dark and stops about 12 mV below the photoreceptor's resting potential (Uusitalo et al. 1995). The lamina cell's response against the photoreceptor's is a steep sigmoid, an e-fold change of postsynaptic conductance for 1.5 to 1.9 mV, and the curve is kept centred on the mean response to the background, so that the synapse works in its middle at a gain of about 6 (Laughlin et al. 1987). With more light the transfer goes from low-pass to band-pass and the overall gain falls (Juusola et al. 1995). If the articles bear their abstracts out, the design's constants are wrong in three ways at this synapse: a floor 12 mV below rest and not 20, a range of a few millivolts and not 40, and a gain of about 6 and not 1. And the curve moves with the mean, which is hypothesis H2. Release in the dark is supposed by two of them ([[Dau 2016#^c28]], [[Fendl 2020#^c29]]), and a third takes a fall of voltage to mean less release ([[Pang 2024#^c24]]); all three are interpretations.
- **Read in full on 2026-11-24, the first synapse of the blowfly** ([[Juusola 1995a]], recordings on both sides at backgrounds over six decades; *Calliphora*, not *Drosophila*):
    - The gain is not one number. At the dimmest background the synapse amplifies slow signals about 13-fold, falling to fourfold at 60 Hz ([[Juusola 1995a#^c45]]); at the brightest the gain at 1 Hz is about one and rises with frequency ([[Juusola 1995a#^c46]]). The design's unit gain is what the bright, steady end looks like.
    - The lamina cell's mean potential goes down in dim light and comes back to its dark level, or past it, in bright light ([[Juusola 1995a#^c12]]): the working point is restored as the light level rises.
    - Release in the dark is inferred from the lamina cell's noise ([[Juusola 1995a#^c54]]), and cutting it off could depolarise the cell by less than 10 mV ([[Juusola 1995a#^c34]], an interpretation). The article gives no resting potential, no reversal potential and no curve of release against voltage.
- **Read in full, the lamina cells of *Drosophila*** ([[Zheng 2009]], voltage recordings to repeated natural contrast):
    - The relation between the photoreceptor's voltage and the lamina cell's is not a single curve ([[Zheng 2009#^c13]]); its gain is steepest in dim light and lowest in bright ([[Zheng 2009#^c14]]) and goes on changing over the seconds after a light level is set ([[Zheng 2009#^c15]]).
    - The lamina cell's output grows over repeated presentations with a time constant of 1.4 s in bright light, 3.7 s in middle and 5.4 s in dim ([[Zheng 2009#^c18]]), while its whole range grows only from about 30 to about 40 mV over the light levels tested ([[Zheng 2009#^c09]]).
    - No release, threshold or reversal potential is measured there either.
- **Read in full, what that re-setting needs in *Drosophila*** ([[Nikolaev 2009]], the companion):
    - With a histamine receptor of low sensitivity the gain hardly changes with the light level and not at all over 20 s ([[Nikolaev 2009#^c10]], [[Nikolaev 2009#^c11]]).
    - With the feedback from L2 reduced the gain stays practically unchanged over the stimulation ([[Nikolaev 2009#^c23]]); the photoreceptor's mean voltage is then 3.0 mV lower and the lamina cell's 11.0 mV higher than wild type ([[Nikolaev 2009#^c24]], [[Nikolaev 2009#^c25]]).
    - So the re-setting is the work of the loop, the receptor and the feedback together, not of the synapse alone. The model has the feedback connections and the receptor's sign; it has nothing that changes either with time.
    - A lamina cell answers a dim pulse with a larger response than a pulse a thousand times brighter ([[Nikolaev 2009#^c04]]).
- **Read in full, the housefly** ([[Mansour 2026]]; *Musca*, recordings with a model): the cells kept for study rested below −60 mV (photoreceptors) and below −30 mV (lamina cells), which are limits for keeping a recording and not means ([[Mansour 2026#^c01]], [[Mansour 2026#^c02]]). Large photoreceptor responses are said to leave "the operational range" of the synapse, with no number for that range ([[Mansour 2026#^c28]], an interpretation). Its model has release follow the photoreceptor's voltage tonically and clip ([[Mansour 2026#^c33]], [[Mansour 2026#^c42]]); the model's numbers are in a supplementary note that was not read.
- **So hypothesis H2 has measurements behind it, in the fly itself**: the first synapse re-sets its gain and its working point with the light level, within seconds. A fixed curve, as built, is the one thing both articles rule out. They do not give the rule to replace it with.
- **For L2** ([[Freifeld 2013]], calcium, not voltage): its depolarising answer to a decrement is nearly gone without GABA from other cells ([[Freifeld 2013#^c31]]). A fall passed on by withdrawal of histamine alone, as the model has it, is not the whole of it.
- **The lamina cells' mean voltage hardly moves between dark and light**: under 5 mV ([[Zheng 2006#^c32]]), and their responses are transient ([[Zheng 2006#^c05]]). In the model they fall by 20 mV and stay there for as long as the light is on.
- **Models set the working point by hand or by fitting.** One gives L1 to L3 a leak level of −20 mV where every other cell has −50, with release above −50 ([[Borst 2025#^c09]], [[Borst 2025#^c10]]), and fits an input and an output gain for each of 65 cell types ([[Borst 2025#^c08]]); it could not match the lamina's step responses as well without a current that pulls the cell back ([[Borst 2025#^c22]], [[Borst 2025#^c28]]). Another fits a threshold for each cell type ([[Groschner 2022#^c20]]).
- **In the model** ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]): a photoreceptor's release at rest alone holds an L1 that has the median 123 contacts 20.6 mV down, at the floor; L2, Mi1, Tm1 and Tm2 are below it on average with every optic lobe cell graded; halving and doubling the rate does not change which cells answer light.
- **The model's cells have no floor to their voltage.** A fly's cell cannot go below the reversal potential of the channel that inhibits it; here L2 reaches 82 mV below rest.

## Hypotheses

- **H1 (agent): each cell type has its own resting level**, high enough that the release it receives in the dark leaves it in range. What would show it: a resting potential by cell type recorded in the dark, set beside the wiring. Against it as a way forward: it is one free number for each cell type, which is how a behaviour gets tuned in.
- **H2 (agent): release follows change.** A cell's release goes back towards its resting amount while its voltage is held, by adaptation of the synapse or of the receptor (one source raises inactivation of the histamine receptor, [[Borst 2025#^c40]]). The lamina's transient responses and steady mean fit this. It needs a time constant, and the sources give several for different things: 2 to 3 s and 15 to 20 s in the photoreceptor ([[Dau 2016#^c24]], [[Dau 2016#^c23]]), 4 s for L2's calcium ([[Clark 2011#^c09]]).
- **H3 (agent): the gain was set too high by fitting it on a response to a bright pulse.** The one synapse measured on both sides gives like-sized peak responses ([[Zheng 2006#^c02]], [[Zheng 2006#^c06]]); a steady gain could be much lower if the lamina's response is transient. Halving it did not change the pattern, so this alone is not it.
- **H4 (agent): a floor to the voltage**, from the reversal potential of the inhibiting channel, would keep cells nearer their range. It changes the published unit for every neuron that is inhibited, not only graded ones.

## Tried

- 2026-11-24: the first run, with the constants as designed and `release_rate` halved and doubled ([[fidelity]], section [[fidelity#32. Light through graded cells: the first run|32]]). Nothing was changed after seeing it.
- 2026-11-24, later: the user found Laughlin 1987 and Uusitalo 1995a behind paywalls, and a public index of works lists no open copy of either. Six open sources were listed in their place from the works that cite them (Weckström 2010, Uusitalo 2000, Rusanen 2016, Mansour 2026, Kashef 2026a and 2026b). Only [[Mansour 2026]] could be fetched by a program and was read (48 claims); it gives no curve of release. The others are free to read and are for the user to save: Weckström 2010 first, which by its abstract is about what re-sets the synapse's working range.
- 2026-11-24: PubMed searched for recordings of the first synapse; thirteen sources added to the index, three abstracts read. Four that are open access were fetched and read into the vault the same day: [[Juusola 1995a]] (74 claims), [[Zheng 2009]] (50), [[Nikolaev 2009]] (47), [[Freifeld 2013]] (36).

## Next step

1. Build the stand-in for the outer photoreceptors the dataset lacks ([[graded neurons]], section 11), so that every column is lit and a single column can be read. Half of what the first run measures is cells light cannot reach.
2. Read, once the user has saved them, the sources listed in [the index of sources](../../vault/source/index.md) on 2026-11-24 in place of the two that cannot be had: Weckström 2010 and Uusitalo 2000 first, for where release stops and what re-sets the working range. Nothing is to be set from an abstract. The curve of release against voltage itself (Laughlin 1987) may stay out of reach; a second-hand report of it in a source that is read goes under that source's leads and is said to be second-hand wherever it is used.
3. Write H2 as an arm before any code for it: what a release that forgets a steady level would have to do to the first table of section 32.

## When answered, update

- [[graded neurons]], sections 4 and 11
- [[deviations]], section [[deviations#10. Neurons that do not spike|10]]
- [[limitations]], entries [[limitations#^B2|B2]], [[limitations#^B10|B10]] and [[limitations#^E3|E3]]
- [[Q023 photoreceptor columns|Q023]], step 3
- `crates/drosophila-core/src/kernel/graded.rs`: `Release::proposed`
- `crates/drosophila-core/experiments/light-through-graded-cells.json`
