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

- **No source read gives release against voltage** for a photoreceptor, a lamina cell or a medulla cell, or the amount released in the dark ([[graded transmission]], [[photoreceptor response]]). Release in the dark is supposed by two of them ([[Dau 2016#^c28]], [[Fendl 2020#^c29]]), and a third takes a fall of voltage to mean less release ([[Pang 2024#^c24]]); all three are interpretations.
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

## Next step

1. Build the stand-in for the outer photoreceptors the dataset lacks ([[graded neurons]], section 11), so that every column is lit and a single column can be read. Half of what the first run measures is cells light cannot reach.
2. Read for H1 and H2: recordings of lamina cells in the dark and under steady light, and anything that gives the first synapse's release against the photoreceptor's voltage. None is in [the index of sources](../../vault/source/index.md) yet. From memory the place to look is the work on the first synapse of larger flies (Laughlin and colleagues on the blowfly; Juusola, Uusitalo and Weckström in the 1990s); they are to be found, cited in full and added to the index before anything is taken from them.
3. Write H2 as an arm before any code for it: what a release that forgets a steady level would have to do to the first table of section 32.

## When answered, update

- [[graded neurons]], sections 4 and 11
- [[deviations]], section [[deviations#10. Neurons that do not spike|10]]
- [[limitations]], entries [[limitations#^B2|B2]], [[limitations#^B10|B10]] and [[limitations#^E3|E3]]
- [[Q023 photoreceptor columns|Q023]], step 3
- `crates/drosophila-core/src/kernel/graded.rs`: `Release::proposed`
- `crates/drosophila-core/experiments/light-through-graded-cells.json`
