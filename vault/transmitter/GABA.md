---
kind: transmitter
aliases:
  - gaba
---
A fast transmitter. The sign a neuron's connections get in the model follows from the transmitter predicted for it.

## In the connectome

<!-- Written by `uv run vault` from the dataset's tables. Not edited by hand. -->

- Dataset: MaleCNS v1.0 (`body-neurotransmitters-male-cns-v1.0.feather`, for the neurons of `body-annotations-male-cns-v1.0-minconf-0.5.feather`).
- Neurons the table settles on it (`consensus_nt`): 22,186 of the 187,016 that have a row; 211,577 neurons are annotated.
- Cell types predicted to use it (`celltype_predicted_nt`): 2,767.
- The types with most such neurons: `C3` (1,779), `Mi4` (1,772), `C2` (1,745), `Dm10` (626), `Cm3` (323), `Pm1` (246), `Li22` (232), `Pm2a` (219), `Cm5` (214), `Cm6` (211).

## What the sources say

*2026-11-17.* No source on it has been read into the vault, so it has no claims yet. [[Eckstein 2024]] (how the transmitters were predicted) and [[Transmitter ground truth]] are fetched and unread.

## In the project

- Inhibitory for every target, in both built-in policies: [policy.rs:202](../../crates/drosophila-core/src/data/policy.rs#L202) `gaba: Effect::Inhibitory,`
- The two sign policies built into the core are `shiu` (the published rule) and `cautious`; [[sign policy explained]] sets them side by side.
- One sign for every target is a simplification ([[limitations#^B5|limitation B5]]), and the transmitter is a prediction ([[limitations#^A3|limitation A3]]).
- Two predicted GABA cells agree with published identities, [[APL]] and DNg60: [[findings#18. What the literature check changed|finding 18]].

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c18|c18]] *observation*. The correlation between spikes of two projection neurons of one glomerulus is largely unaffected by 5 µM picrotoxin, a blocker of GABA-A receptors.
- [[Kazama 2009#^c35|c35]] *observation*. No odour-evoked oscillations were seen in the antennal lobe in these recordings, and the correlations found are non-oscillatory and not GABA-A dependent.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c11|c11]] *model*. The sign of a neuron's output is +1 for acetylcholine, dopamine, serotonin, octopamine and tyramine and −1 for GABA, glutamate and histamine.
- [[Minnick 2026#^c30|c30]] *anatomy*. The antennal-lobe local neurons are, by predicted transmitter, 161 glutamatergic, 146 GABAergic, 105 cholinergic, 14 serotonergic and 3 octopaminergic.
- [[Minnick 2026#^c31|c31]] *model*. Both APL neurons are predicted cholinergic, so in the model they excite the Kenyon cells, while the connectome's own annotation lists GABA as verified for the APL.
- [[Minnick 2026#^c32|c32]] *model*. Silencing the labelled APL lowers the share of Kenyon cells active from 68% to 61%; signing both APL cells GABAergic lowers it from 68% to 42%, as does applying every verified sign.
- [[Minnick 2026#^c52|c52]] *model*. The valence that sets approach or avoidance is the spike count of the approach-driving MBONs minus that of the avoidance-driving MBONs; of the 104 MBONs, 75 drive approach, 25 avoidance, 4 unsigned.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c08|c08]] *observation*. Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1.
- [[Molina-Obando 2019#^c09|c09]] *observation*. In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations.
- [[Molina-Obando 2019#^c12|c12]] *observation*. In T4/T5 axon terminals, 2.5 µM picrotoxin turns a nearly absent response to full-field flashes into an increase in calcium to both light ON and OFF.
- [[Molina-Obando 2019#^c19|c19]] *anatomy*. Of the three GABA-A receptor genes, Rdl is strongly expressed in all major ON and OFF medulla interneurons, Lcch3 only weakly, and Grd is not detectable.
- [[Molina-Obando 2019#^c20|c20]] *observation*. With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present.
- [[Molina-Obando 2019#^c21|c21]] *observation*. The same picrotoxin-insensitive Rdl allele partially rescues Tm3 ON responses at 2.5 µM picrotoxin, most strongly in layer M1.
- [[Molina-Obando 2019#^c22|c22]] *interpretation*. The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl.
- [[Molina-Obando 2019#^c23|c23]] *anatomy*. L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive.
    - supported by [[Molina-Obando 2019#^c24]]
- [[Molina-Obando 2019#^c24|c24]] *interpretation*. There is no evidence that L1 releases GABA together with glutamate.
    - supports [[Molina-Obando 2019#^c23]]
- [[Molina-Obando 2019#^c25|c25]] *interpretation*. The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3.
- [[Molina-Obando 2019#^c30|c30]] *interpretation*. In vivo, GluClα is blocked by picrotoxin at lower concentrations than previously thought, so that no concentration blocks Rdl alone.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
- [[Molina-Obando 2019#^c41|c41]] *interpretation*. The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly.
- [[Molina-Obando 2019#^c44|c44]] *interpretation*. GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present.
