---
kind: transmitter
---
A fast transmitter whose effect in the fly depends on the receptor of the cell that receives it (from memory; see below). The model gives it one sign.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 29,443 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 2,375.
- The types with most such neurons: `L1` (1,776), `Mi9` (1,775), `TmY5a` (1,364), `Dm3a` (1,204), `Dm3b` (1,137), `Mi2` (986), `Mi13` (910), `Dm3c` (787), `Tm5c` (750), `Dm8a` (572).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. What the project's notes say of it is not from a source read here:

- [[sign policy explained]] says it inhibits in most of the central brain, excites at the muscles, and that some central neurons carry excitatory glutamate receptors. [[limitations#^B5|limitation B5]] says the effect depends on the receptor and that it excites some targets. Both from memory.
- **The user, 2026-11-17: glutamate appears to be excitatory in some brain regions and inhibitory in others.** Not checked at a source.
- Listed in the index (`source/index.md`) for this and not yet fetched, by their titles as listed there: Liu 2013, "Glutamate is an inhibitory neurotransmitter in the Drosophila olfactory system"; Li 2016, "Novel Functional Properties of Drosophila CNS Glutamate Receptors"; Molina-Obando 2019, "ON selectivity in the Drosophila visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition"; Sustar 2026, on glutamate receptors at neuromuscular junctions. A title is not a claim: each is to be read.
- Where it excites, where it inhibits, and what one sign costs the model is [[Q031 where glutamate excites|Q031]].

## In the project

- **Inhibitory for every target**, in both built-in policies: [policy.rs:203](../../crates/drosophila-core/src/data/policy.rs#L203) `glutamate: Effect::Inhibitory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- [[limitations#^B5|limitation B5]]; [[limitations#^A3|limitation A3]].
- The cell types with most glutamate neurons are columnar cells of the visual system (above). A reference project traced the failure of vision from the photoreceptors to this: [[L1]] is predicted glutamatergic, so under the sign rule it can only inhibit, and a silent cell cannot be inhibited further ([[reference review]]).
- One predicted glutamate cell agrees with a published inhibitory identity, DNb01: [[findings#18. What the literature check changed|finding 18]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c12|c12]] *model*. Glutamate is signed as inhibitory, on the grounds of the earlier brain model and a measurement in the fly's antennal lobe.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c01|c01]] *observation*. In the medulla layers M1 and M5, the dendrites of Mi1 and Tm3 see glutamate rise when the light goes off and fall when it comes on.
- [[Molina-Obando 2019#^c02|c02]] *observation*. The glutamate signal on Mi1 and Tm3 dendrites in M1 and M5 has the same polarity as the calcium signal in the L1 axon terminals and the opposite polarity to the calcium signal in Mi1 and Tm3 in the same layers.
- [[Molina-Obando 2019#^c03|c03]] *observation*. In the proximal medulla (layer M9/10) the glutamate signals on Mi1 and Tm3 are weak and rise to both light ON and OFF.
- [[Molina-Obando 2019#^c04|c04]] *interpretation*. The glutamate input to Mi1 and Tm3 carries both ON and OFF information, which the authors take to fit a graded signal from L1.
- [[Molina-Obando 2019#^c11|c11]] *observation*. L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished.
- [[Molina-Obando 2019#^c23|c23]] *anatomy*. L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive.
    - supported by [[Molina-Obando 2019#^c24]]
- [[Molina-Obando 2019#^c24|c24]] *interpretation*. There is no evidence that L1 releases GABA together with glutamate.
    - supports [[Molina-Obando 2019#^c23]]
- [[Molina-Obando 2019#^c25|c25]] *interpretation*. The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
