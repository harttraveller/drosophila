---
kind: subject
type: body-part
aliases: [GluClα, GluCl, glutamate-gated chloride channel]
---
The receptors through which glutamate acts on a neuron or a muscle: the chloride channel GluClα, which inhibits, and the receptors that excite (of the AMPA, kainate and NMDA kinds, and the metabotropic one). Which a cell carries decides the sign of glutamate at it.

## What the sources say

*2026-11-20, from 20 sources.*

- **Where they agree: glutamate inhibits through GluClα in the cells where it was recorded.** In a living fly, a glutamate puff on T4 dendrites hyperpolarised the cell and lowered its input resistance, and RNAi against GluClα removed both effects ([[Groschner 2022#^c01]], [[Groschner 2022#^c02]], [[Groschner 2022#^c03]]). In a brain explant, glutamate on the large ventrolateral clock neurons (lLNv) gave a current that reversed near the chloride equilibrium potential and followed the bath chloride ([[McCarthy 2011#^c33]], [[McCarthy 2011#^c34]], [[McCarthy 2011#^c35]]). GluClα is the only glutamate-gated chloride channel gene in the genome ([[Molina-Obando 2019#^c15]]).
- **What was measured in a fly neuron is one cell type each, and the two differ in detail.** In T4, glutamate hyperpolarised by 3.72 ± 0.61 mV ([[Groschner 2022#^c01]]). In lLNv, with firing blocked, the membrane potential moved from -57.0 to -40.8 mV, that is, it rose, and the reversal potential was -44.1 ± 0.6 mV ([[McCarthy 2011#^c32]], [[McCarthy 2011#^c33]]). The effect is called inhibitory because it stopped firing and clamped the cell near the chloride potential, not because it hyperpolarised ([[McCarthy 2011#^c31]], [[McCarthy 2011#^c35]]). The lLNv work is in an explant at 22 °C; whether endogenous glutamate input matters there was not tested ([[McCarthy 2011#^c36]]).
- **GluClα can hold a cell down at rest.** Silencing GluClα in T4 depolarised the resting potential by 11.94 mV in the dark ([[Groschner 2022#^c04]]), and raised baseline input resistance to the wild-type peak ([[Groschner 2022#^c28]]). The authors read this as persistent glutamate release onto T4 ([[Groschner 2022#^c07]]). That is an interpretation. The model they used took the glutamate reversal potential as -71 mV ([[Groschner 2022#^c19]]).
- **In visual neurons, GluClα carries ON signals.** In a GluClα null, Mi1 and Tm3 calcium responses to light were largely absent and all T4/T5 ON-edge responses were abolished, with OFF responses kept ([[Molina-Obando 2019#^c36]], [[Molina-Obando 2019#^c39]]). Removing it from one cell type left Mi1 and Tm3 responses present ([[Molina-Obando 2019#^c33]], [[Molina-Obando 2019#^c34]]). Blocking metabotropic receptors did not reduce Mi1 or Tm3 light responses ([[Molina-Obando 2019#^c05]], [[Molina-Obando 2019#^c06]]). These are calcium signals, not voltages. The authors conclude that glutamate and GABA inhibition together mediate the ON responses ([[Molina-Obando 2019#^c32]]), and read a small fall in Mi1 calcium in the null as possibly coming from excitatory glutamate receptors ([[Molina-Obando 2019#^c37]]).
- **Excitatory receptors are expressed, with one case of fast excitation proposed.** About 80% of central-brain neurons express RNA for GluClα and for at least one excitatory ionotropic receptor, by the authors' calculation from single-cell RNA sequencing ([[Eckstein 2024#^c22]]). Tm5c expresses four kainate-type subunits and no GluClα or metabotropic receptor, so it is said to get fast excitatory input from Dm8 ([[Karuppudurai 2014#^c12]], [[Karuppudurai 2014#^c13]]). That conclusion rests on expression and a phototaxis assay, with no recording. Knocking down Clumsy alone reduced UV preference; the other three subunits did so only together ([[Karuppudurai 2014#^c14]], [[Karuppudurai 2014#^c15]]). Motor neurons express GluClα and a set of kainate, AMPA, NMDA and metabotropic receptors ([[Sustar 2026#^c11]]).
- **Expression-system work gives channel properties, not signs in the fly.** Of six fly ionotropic glutamate receptors tried in HEK cells and oocytes, only the kainate receptor DKaiR1D and the AMPA receptor DGluR1A gave glutamate-gated currents, and both were cation channels ([[Li 2016#^c01]], [[Li 2016#^c22]]). Glutamate is a very low affinity agonist of DKaiR1D, EC50 10.7 ± 0.5 mM ([[Li 2016#^c09]]); of DGluR1A with Apis stargazin, EC50 136 ± 8 µM ([[Li 2016#^c17]]). DKaiR1D desensitizes by 94 ± 1.5% ([[Li 2016#^c03]]). NMDA blocks it instead of activating it ([[Li 2016#^c11]]). The fly receptors differ in pharmacology from vertebrate ones ([[Li 2016#^c21]]). No fly neuron was recorded there. No GluCl was tested ([[Li 2016#^c22]]).
- **Muscle is a separate matter.** Adult leg and flight muscle express GluClα broadly, around the fibre edges and not at active zones ([[Sustar 2026#^c12]], [[Sustar 2026#^c14]]); it is the top glutamate receptor gene in leg muscle in single-nucleus RNA-seq ([[Sustar 2026#^c13]]). Indirect flight muscle showed none of the five GluRII subunits, but Clumsy is found broadly ([[Sustar 2026#^c03]], [[Sustar 2026#^c07]]). No junction was recorded ([[Sustar 2026#^c19]]). Proposed roles for muscle GluClα, tonic hyperpolarisation by ambient glutamate or negative feedback, are hypotheses ([[Sustar 2026#^c17]], [[Sustar 2026#^c18]]). Knocking down GluClα or GABA-A receptors in the flight motoneurons raised their firing rates ([[Hurkey 2023#^c21]]).

**How the models sign glutamate**

| Source | What it is | Rule for glutamate | Claim |
|---|---|---|---|
| Shiu 2024 | LIF model, FlyWire brain | inhibitory by default, though "can be excitatory or inhibitory" | [[Shiu 2024#^c32]] |
| An 2026 | LIF model, FlyWire brain | weight times -1 | [[An 2026#^c09]] |
| Minnick 2026 | LIF model, BANC | inhibitory, citing the earlier model and an antennal lobe measurement | [[Minnick 2026#^c12]] |
| Ozdil 2026 | leaky-integrator network | inhibitory | [[Ozdil 2026#^c09]] |
| Lappalainen 2024 | non-spiking optic-lobe model | hyperpolarizing; a few signs changed from receptor expression | [[Lappalainen 2024#^c12]], [[Lappalainen 2024#^c14]] |
| Kakaria 2017 | LIF ring model | Pintr inhibitory, as glutamatergic and by connectivity | [[Kakaria 2017#^c15]] |
| Lin 2024 | graph analysis | inhibitory in motif analysis | [[Lin 2024#^c08]] |

- **Where they differ: the sign of glutamate between neurons is called unsettled by the sources that looked.** The sign depends on the receptor subtype, unknown for most connections ([[Braun 2024#^c12]]), and may depend on receptor position and ratio at the receiving site ([[Eckstein 2024#^c23]]). In a MBON26 to DNa03 circuit through the predicted glutamatergic LAL051, the authors suspect glutamate excites DNa03 and inhibits MBON26 ([[Eckstein 2024#^c26]]). Tastekin 2025 gives a similar reading for CB0041, as an explanation, not a test ([[Tastekin 2025#^c06]]). Shiu 2022 takes Scapula as inhibiting because glutamate is "often inhibitory" ([[Shiu 2022#^c08]]); Liu 2015 did not test the sign of its glutamatergic local neurons ([[Liu 2015#^c18]]).
- **Not settled by these.** Brainwide prediction of the sign of one glutamatergic connection is not possible at present ([[Shiu 2024#^c33]]). Postsynaptic receptor expression is listed as outstanding, and may make brain models more accurate ([[Eckstein 2024#^c41]], [[Eckstein 2024#^c42]]); more receptor information is named as a possible later version ([[Shiu 2024#^c79]]). No source gives which receptor a given central connection uses. Fly-neuron recordings cover T4 and lLNv only.

**For the model's assumption (glutamate inhibits)**

- Both recordings of glutamate on a fly neuron found inhibition through a chloride channel ([[Groschner 2022#^c01]], [[McCarthy 2011#^c35]]). Every model in the table signs it inhibitory.
- In one test, the descending neurons predicted to receive the most net excitation were the same whether glutamatergic intermediate neurons were taken as inhibitory or excitatory ([[Dallmann 2026#^c14]]). This is a model result for one analysis.

**Against the model's assumption**

- Sources say glutamate can excite or inhibit in the fly ([[Eckstein 2024#^c23]], [[Lin 2024#^c08]], [[Shiu 2024#^c32]]). Tm5c is proposed as an excitatory glutamate target ([[Karuppudurai 2014#^c13]]), and the MBON26 to DNa03 circuit as one ([[Eckstein 2024#^c26]]). All of these rest on expression or suspicion, not on a recorded excitatory glutamate response in a fly neuron.
- A fixed negative sign gives no cell-type dependence. About 80% of central-brain neurons express both GluClα RNA and an excitatory ionotropic receptor RNA ([[Eckstein 2024#^c22]]), so most neurons could in principle respond either way.

*Added 2026-11-20, later, from three more sources read for which cells carry which receptors ([[Davis 2020]], [[Fendl 2020]], [[Davie 2018]]); written by the agent from their claims.*

- **Transcripts by cell type exist for the optic lobe.** One study profiled 67 cell types, 53 of them of the visual system, and calls each gene on or off in each type by a model with a stated threshold: on at a probability of 0.8 or more ([[Davis 2020#^c01]], [[Davis 2020#^c02]], [[Davis 2020#^c03]]). Transcript carried over from neighbouring cells can give a false call ([[Davis 2020#^c10]], [[Davis 2020#^c13]]).
- **Most cell types carry receptors for most transmitters**, glutamate among them ([[Davis 2020#^c29]]). GluClα is called on in most but not all profiled types ([[Davis 2020#^c31]]); it is predicted absent from the photoreceptors ([[Davis 2020#^c33]]) and from Dm9 ([[Davis 2020#^c36]]), and the protein is not seen in T1 ([[Fendl 2020#^c07]]).
- **Predicted excitation by glutamate, from receptors, in three places; none recorded.** Dm8 onto Dm9, because Dm9 is predicted to lack the chloride channel ([[Davis 2020#^c36]]). The lamina's Lai cells onto their several targets, where one cell's glutamate is predicted to act differently by target ([[Davis 2020#^c37]]); a kainate-type subunit is found only in the photoreceptors ([[Davis 2020#^c34]]) and another is enriched in Lai itself ([[Davis 2020#^c35]]). With Dm8 onto Tm5c ([[Karuppudurai 2014#^c13]]), both targets of Dm8 for which a prediction exists are predicted to be excited.
- **Where on the cell the receptor sits matters.** The tagged GluClα protein is at the distal tips of T4's dendrites, one cluster to each synapse from Mi9 by the count ([[Fendl 2020#^c04]], [[Fendl 2020#^c05]]), and in the axon terminals of T4 and T5, and it is absent from T5's dendrites ([[Fendl 2020#^c01]], [[Fendl 2020#^c02]], [[Fendl 2020#^c03]]). So one cell type has the channel at one of its inputs and at its output and not at another. The authors conclude that transcripts alone can mislead about a connection's sign ([[Fendl 2020#^c27]]).
- **A whole-brain atlas of single cells gives the transmitter of a cluster and not its receptors in its text**: 23.4% of 56,902 cells are called glutamatergic by *VGlut* ([[Davie 2018#^c01]]).
- **Not settled by these:** the calls for each gene in each cell type are in the sources' data and figures and not in their text ([[Davis 2020]], under Leads: the article's website, its deposit at GEO and Figure 7). Two more sources read for this say nothing of receptors ([[Ozel 2021]], whose expression tables are in its supplementary files, and [[Cachero 2026]]).

**Against the model's assumption, added:** three predicted cases of excitation, all from receptor transcripts ([[Davis 2020#^c36]], [[Davis 2020#^c37]], [[Karuppudurai 2014#^c13]]). **For it, added:** GluClα is on in most profiled cell types ([[Davis 2020#^c31]]) and sits at the synapse where the one recorded inhibition by glutamate in the living fly takes place ([[Fendl 2020#^c05]], [[Groschner 2022#^c01]]).

*Added 2026-11-24, from the data of [[Davis 2020]]:* the calls for every profiled cell type are in [[glutamate receptor calls by cell type]]. GluClα is called on in 66 of 77 cell types and off in 10, among them [[L1]], Dm9, Tm9, T1 and the photoreceptors; wherever it is on in a neuron, genes of excitatory glutamate receptors are on as well.

## In the project

- The model has no receptors: the sending neuron's transmitter gives the sign ([[sign of transmission]]).
- Which cell types carry which glutamate receptors is the table [[Q031 where glutamate excites|Q031]] lacks. [[glutamate]] has what was measured in the model on 2026-11-20.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c09|c09]] *model*. A connection's weight is the number of synapses from one neuron to the other, multiplied by -1 if the sending neuron is predicted GABAergic or glutamatergic.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c12|c12]] *interpretation*. Whether glutamate excites or inhibits is unclear, because it depends on the receptor subtype, which is unknown for most connections.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c14|c14]] *observation*. The descending neurons predicted to receive the most net excitation were the same whether glutamatergic intermediate neurons were taken as inhibitory or as excitatory.

### [[Davis 2020]]

Adult Drosophila melanogaster, 4 to 7 days old, sex not sorted (anatomy done in females), reared at 25 °C; nuclei pulled from heads with INTACT or TAPIN using split-GAL4 drivers, RNA-seq (Illumina HiSeq 2500), transcripts in TPM; a two-state mixture model turns TPM into a probability that a gene is on in a cell type. Optic lobe, mushroom body, central complex and muscle cell types.

- [[Davis 2020#^c29|c29]] *observation*. Neurotransmitter receptors are in general broadly expressed, so that each cell type can detect several transmitters; nearly all cells expressed receptors for acetylcholine, GABA and glutamate, and with the exception of histamine most cells express receptors or subunits for nearly all transmitters.
- [[Davis 2020#^c31|c31]] *observation*. The glutamate-gated chloride channel GluClα, thought to be the main mediator of inhibitory glutamatergic transmission in flies, is expressed in most but not all of the cell types profiled.
- [[Davis 2020#^c32|c32]] *observation*. GluClα tagged with GFP is seen in the optic lobe in many lamina neurons and in proximal satellite, epithelial and marginal glia.
- [[Davis 2020#^c33|c33]] *observation*. The transcripts predict that GluClα is absent from some cell types, including photoreceptors, and strongly expressed in epithelial glia.
- [[Davis 2020#^c34|c34]] *observation*. The kainate receptor subunit EKAR (Ekar) was detected only in photoreceptor neurons (R1-6, R7 and R8).
- [[Davis 2020#^c35|c35]] *observation*. The kainate-type subunit CG3822 was strongly enriched in the lamina interneurons Lai, the only known source of vesicular glutamate release in the lamina.
- [[Davis 2020#^c36|c36]] *interpretation*. Dm9 is predicted to lack GluClα, so that glutamatergic input to Dm9 from Dm8 may be excitatory; Dm9 and Lai are both glutamatergic and express the histamine receptor ort.
- [[Davis 2020#^c37|c37]] *interpretation*. The same glutamate released by Lai is predicted to have very different effects on different targets, because of the receptors they carry; glutamate may be inhibitory or excitatory depending on them.
- [[Davis 2020#^c59|c59]] *interpretation*. The reduced glutamate secretion that follows is thought to depolarise L1 targets such as Mi1, through closing of GluClα channels.
- [[Davis 2020#^c63|c63]] *interpretation*. A proposed depolarising feedback from photoreceptor targets lets photoreceptors operate over a very wide range of light levels, from moonlight to bright sunlight; the article suggests that Lai cells, which express ort and so are thought to hyperpolarise in light, release more glutamate and give this feedback through EKAR in the photoreceptors.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c22|c22]] *measurement*. About 80% of central brain neurons express RNA for GluClAlpha and for at least one excitatory ionotropic glutamate receptor, by the authors' calculation from single-cell RNA sequencing.
- [[Eckstein 2024#^c23|c23]] *interpretation*. In the fly glutamate can excite or inhibit, whereas acetylcholine excites and GABA inhibits; the sign of a glutamatergic connection may depend on the position and ratio of receptors at the receiving site.
- [[Eckstein 2024#^c26|c26]] *interpretation*. In a circuit from the mushroom body output neuron MBON26 to the descending neuron DNa03 through the predicted glutamatergic LAL051, the authors suspect that glutamate excites DNa03 and inhibits MBON26, so that glutamate both excites and inhibits in one circuit.
- [[Eckstein 2024#^c41|c41]] *interpretation*. Simulating connectomes at whole-nervous-system scale may be possible with these predictions, but adding postsynaptic receptor expression can make brain models more accurate.
- [[Eckstein 2024#^c42|c42]] *interpretation*. Before connection signs are accurate, the authors list as outstanding the transmitter mispredictions, other transmitters (histamine, tyramine, glycine, nitric oxide, about 53 neuropeptides), monoaminergic and peptidergic co-transmission, postsynaptic receptor expression and gap junctions.

### [[Fendl 2020]]

Drosophila melanogaster, sex and age not stated, raised at 25 °C; fixed brains imaged by confocal microscopy (GFP-tagged receptor subunits, by overexpression in T4/T5 under Gal4 or by a conditional tag in the gene itself); pupae heat-shocked for sparse labelling of single cells.

- [[Fendl 2020#^c01|c01]] *observation*. GluClα, the glutamate-gated chloride channel subunit, is found in the dendrites of T4 neurons in the medulla, as discrete puncta, when a tagged copy is expressed in T4/T5.
- [[Fendl 2020#^c02|c02]] *observation*. T5 neurons have no GluClα in their dendrites in the lobula.
- [[Fendl 2020#^c03|c03]] *observation*. Both T4 and T5 neurons carry GluClα in their axon terminals in the lobula plate.
- [[Fendl 2020#^c04|c04]] *observation*. In single T4 dendrites GluClα sits mostly at the distal tips, in all four T4 subtypes.
- [[Fendl 2020#^c05|c05]] *measurement*. A T4 dendrite carries on average 20.5 GluClα puncta (SD 4.98, n = 8 dendrites), against 23.0 glutamatergic input synapses from Mi9 per T4 cell in electron microscopy (SD 9.34, n = 20); the two do not differ (t-test, p = 0.37).
    - supported by [[Fendl 2020#^c06]]
- [[Fendl 2020#^c06|c06]] *interpretation*. The GluClα puncta are taken to be single postsynaptic receptor clusters, each at one Mi9 to T4 synapse.
    - supports [[Fendl 2020#^c05]]
- [[Fendl 2020#^c07|c07]] *observation*. GluClα protein is not detected in T1, a cell type said by an RNA-sequencing study to lack GluClα transcripts.
- [[Fendl 2020#^c08|c08]] *observation*. Endogenous GluClα, tagged in the gene (FlpTag), has the same distribution as the overexpressed copy: in T4 dendrites, not in T5 dendrites, and in the axon terminals of both.
- [[Fendl 2020#^c09|c09]] *observation*. Pan-neuronally, GluClα is seen in all neuropils of the optic lobe.
- [[Fendl 2020#^c10|c10]] *interpretation*. T4 is concluded to receive an inhibitory glutamatergic input from Mi9, through GluClα.
- [[Fendl 2020#^c11|c11]] *interpretation*. GluClα in T4 and T5 axon terminals is suggested to be a place where lobula plate intrinsic neurons (LPi) inhibit T4 and T5 presynaptically.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c01|c01]] *measurement*. Puffing glutamate on T4 dendrites hyperpolarised the cell by 3.72 ± 0.61 mV (mean ± s.e.m.), in a 100 ms pulse, in a living fly.
- [[Groschner 2022#^c02|c02]] *measurement*. The same glutamate puff lowered the input resistance of T4 by 25.27%, fully reversible, and repeated puffs switched the cell between high and low resistance.
- [[Groschner 2022#^c03|c03]] *measurement*. RNAi against the glutamate-gated chloride channel gene GluClα in T4 blocked the glutamate-gated whole-cell currents and abolished the effect of glutamate on membrane potential and input resistance, and left the cell's shape intact at the light-microscope level.
- [[Groschner 2022#^c04|c04]] *measurement*. In the dark, silencing GluClα in T4 depolarised the resting membrane potential by 11.94 mV on average.
    - supported by [[Groschner 2022#^c05]]
    - supported by [[Groschner 2022#^c07]]
- [[Groschner 2022#^c07|c07]] *interpretation*. Glutamate is released persistently in the dark onto T4, which keeps GluClα channels open and holds the cell's membrane potential near the chloride equilibrium potential, so that excitation is curtailed unless the glutamatergic Mi9 neurons are switched off first.
    - supports [[Groschner 2022#^c04]]
    - supported by [[Groschner 2022#^c27]]
- [[Groschner 2022#^c19|c19]] *model*. The reversal potentials used for the model were −71 mV for glutamate, −21 mV for acetylcholine and −68 mV for GABA, with a leak reversal potential of −65.0 mV.
- [[Groschner 2022#^c28|c28]] *measurement*. With GluClα silenced, the baseline input resistance of T4 was already equal to the peak values reached by wild-type cells.
    - supports [[Groschner 2022#^c05]]
- [[Groschner 2022#^c29|c29]] *measurement*. The peak voltage response of T4 to the ON edge was 18.10 ± 0.77 mV in wild type (53 cells) and 13.63 ± 1.05 mV with GluClα silenced (30 cells, P = 0.0008).

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c21|c21]] *observation*. Knocking down GABA-A receptors or the glutamate-gated chloride channel in the motoneurons raises their firing rates and leaves the phase relationships similar.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c15|c15]] *model*. The Pintr neurons are taken as inhibitory because they are glutamatergic and their connectivity resembles that of other inhibitory local neurons.

### [[Karuppudurai 2014]]

Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.

- [[Karuppudurai 2014#^c12|c12]] *observation*. Tm5c expresses four kainate-type ionotropic glutamate receptor subunits: Clumsy, DKaiRIC, DKaiRID and CG11155.
- [[Karuppudurai 2014#^c13|c13]] *interpretation*. Tm5c was found to express kainate-type receptors but not the glutamate-gated chloride channel GluClα or metabotropic receptors, and on that ground Tm5c is said to receive fast excitatory glutamate input from Dm8.
- [[Karuppudurai 2014#^c14|c14]] *observation*. Of the four kainate subunits in Tm5c, knocking down Clumsy alone reduces the UV preference; knocking down any one of the other three does not.
- [[Karuppudurai 2014#^c15|c15]] *observation*. Knocking down the other three subunits together reduces UV preference to about the level of the Clumsy knockdown, which is taken to show that those three are redundant with each other.
- [[Karuppudurai 2014#^c16|c16]] *interpretation*. Chloride ions are noted as a known modulator of kainate receptors, and the photoreceptor input to Tm5c acts through a chloride channel.

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c11|c11]] *model*. The sign of each cell-type connection was set from the transmitter and the receptors the receiving cell is known to express.
- [[Lappalainen 2024#^c12|c12]] *model*. The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing.
- [[Lappalainen 2024#^c14|c14]] *model*. In a few cases the predicted sign was changed on the basis of known patterns of neurotransmitter receptor expression.

### [[Li 2016]]

Two Drosophila central-nervous-system ionotropic glutamate receptors (the kainate receptor DKaiR1D and the AMPA receptor DGluR1A) made in HEK293 cells and Xenopus oocytes; outside-out patches and two-electrode voltage clamp at -60 mV, temperature not stated; no fly neuron was recorded.

- [[Li 2016#^c01|c01]] *observation*. Of six Drosophila central-nervous-system ionotropic glutamate receptors tried, only the kainate receptor DKaiR1D and the AMPA receptor DGluR1A gave glutamate-activated currents in HEK293 cells or oocytes.
- [[Li 2016#^c02|c02]] *measurement*. Glutamate applied for 1 ms to DKaiR1D in outside-out patches from HEK cells opened the channel with a 10-90% rise time of 217 ± 6 μs (n = 9) and the response deactivated with a rate constant of 2523 ± 218 s<sup>-1</sup> (n = 9).
- [[Li 2016#^c03|c03]] *measurement*. DKaiR1D desensitizes by 94 ± 1.5 % (n = 9) during a long glutamate application, the decay fitting two exponentials with rate constants of 1317 ± 105 s<sup>-1</sup> (fast, 90 ± 2.5 % of the amplitude) and 107 ± 22 s<sup>-1</sup> (slow).
- [[Li 2016#^c04|c04]] *measurement*. Recovery of DKaiR1D from desensitization was complete within a second, described by two exponentials with rate constants of 122 s<sup>-1</sup> (fast, 88 % of the amplitude) and 9.9 ± 22 s<sup>-1</sup> (slow).
- [[Li 2016#^c05|c05]] *observation*. DKaiR1D is calcium permeable: with 2 mM extracellular Ca<sup>2+</sup> the glutamate response in oocytes had a large transient inward current (from the oocyte's own calcium-activated chloride channels), which was abolished by Ba<sup>2+</sup> or by 50 μM Ca<sup>2+</sup>, and by the Q604R mutation of the pore.
- [[Li 2016#^c06|c06]] *observation*. Current through DKaiR1D rectifies inward, blocked by cytoplasmic polyamines at positive potentials; the Q604R mutant does not rectify.
- [[Li 2016#^c07|c07]] *observation*. Wild-type DKaiR1D responses to glutamate were blocked by extracellular philanthotoxin, with several minutes needed for full recovery; the Q604R mutant was not blocked.
- [[Li 2016#^c08|c08]] *measurement*. Glutamate, kainate and quisqualate, but not AMPA, aspartate or NMDA, activated DKaiR1D; at 10 mM the responses to kainate and quisqualate were 0.37 ± 0.03 and 0.78 ± 0.03 of that to glutamate (n = 7).
- [[Li 2016#^c09|c09]] *measurement*. Glutamate is a very low affinity agonist of DKaiR1D, with an EC50 of 10.7 ± 0.5 mM (n = 8).
- [[Li 2016#^c10|c10]] *measurement*. Kainate is a potent but weak partial agonist of DKaiR1D, EC50 39 ± 1 μM (n = 8), reaching only 16 % of the glutamate response at saturation.
- [[Li 2016#^c11|c11]] *measurement*. NMDA, which activates vertebrate NMDA receptors, does not activate DKaiR1D and instead blocks it: 10 mM NMDA blocked 79.2 ± 2.2 % (n = 6) of the response to 10 mM glutamate, with an IC50 of 0.9 mM.
- [[Li 2016#^c12|c12]] *measurement*. Both D-AP5 and L-AP5 inhibit DKaiR1D; at 10 mM D-AP5 blocked 16.6 ± 1.0 % (n = 5) of the response to 10 mM glutamate and 22.7 ± 0.8 % (n = 8) of the response to 1 mM glutamate.
- [[Li 2016#^c13|c13]] *measurement*. DKaiR1D responses to glutamate are not strongly modulated by sodium: the peak amplitude in 150 mM CsCl was 88.1 ± 2.8 % of that in 150 mM NaCl (5 patches), unlike the vertebrate GluK2, and the rate of onset of desensitization did not change much with CsCl or with NaMeSO<sub>3</sub> for chloride.
- [[Li 2016#^c14|c14]] *observation*. The Drosophila AMPA receptor DGluR1A gave no current when expressed alone in oocytes, and responded to glutamate and kainate only when coexpressed with Drosophila or Apis stargazin.
- [[Li 2016#^c15|c15]] *observation*. DGluR1A responses to glutamate activate very slowly with Drosophila stargazin and faster with Apis stargazin.
- [[Li 2016#^c16|c16]] *observation*. DGluR1A with stargazin shows strong biphasic inward rectification, and outward current stays strongly inhibited at positive potentials, unlike vertebrate AMPA receptors with stargazin.
- [[Li 2016#^c17|c17]] *measurement*. DGluR1A with Apis stargazin is activated by glutamate with an EC50 of 136 ± 8 μM (n = 6) and by kainate with an EC50 of 125 ± 4 μM (n = 8); kainate responses were 4.1 ± 0.3 times larger than glutamate responses (n = 4).
- [[Li 2016#^c18|c18]] *measurement*. AMPA and quisqualate are weak agonists of DGluR1A: 40 ± 4 % and 41 ± 3 % of the glutamate response (n = 4); NMDA does not activate it and aspartate gives 28 ± 8 %.
- [[Li 2016#^c19|c19]] *anatomy*. The ligand-binding domain of DGluR1A, in a glutamate complex, has a structure nearly identical to that of the vertebrate GluA2, but a tyrosine (Tyr792) in the binding pocket where vertebrate AMPA receptors have a threonine, and all seven insect AMPA receptor subunits compared have the tyrosine.
- [[Li 2016#^c20|c20]] *interpretation*. The Drosophila genome has fourteen ionotropic glutamate receptor genes, and Q/R-site RNA editing is absent from Drosophila iGluR mRNAs, so most insect iGluRs are likely to be calcium permeable and inhibited by cytoplasmic polyamines.
- [[Li 2016#^c21|c21]] *interpretation*. Sequence and structure similarity do not give vertebrate-like pharmacology: the fly ionotropic glutamate receptors tested show agonist and antagonist selectivity very different from the vertebrate ones.
- [[Li 2016#^c22|c22]] *observation*. Every channel formed by the two fly receptors that worked was a cation channel opened by glutamate (inward current at -60 mV); no glutamate-gated chloride channel was among the six tried, and none was tested.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c08|c08]] *interpretation*. The authors state that in the fly acetylcholine is excitatory and GABA is inhibitory, and take glutamate as inhibitory in their motif analysis; they write that glutamate "can be either excitatory or inhibitory".

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c18|c18]] *interpretation*. The glutamatergic local neurons were taken to be inhibitory, with GABA and glutamate named as the two main inhibitory transmitters of the brain; the authors did not test the sign of the glutamatergic neurons' output in this paper.

### [[Matulis 2020]]

Female Drosophila, 24 to 48 h after eclosion, reared at 25 or 29 °C (room temperature for tetanus toxin flies); head-fixed in vivo; calcium imaging (GCaMP6f, two-photon, about 13 Hz) in most cell types and whole-cell current clamp in Mi1 (3 cells); green light (565/24 nm), mean 100 cd/m2, binary flicker alternating 0.2 and 0.9 contrast in 5 s epochs. Temperature of recording not stated.

- [[Matulis 2020#^c32|c32]] *observation*. Picrotoxin at 100 micromolar, which blocks GABA-A receptors and glutamate-gated chloride channels, greatly reduced the Mi1 filter amplitudes, and most cells became sensitive to contrast decrements.
    - supported by [[Matulis 2020#^c33]]
- [[Matulis 2020#^c37|c37]] *interpretation*. Mi1 is thought to receive glutamate through a glutamate-gated chloride channel, which would invert the sign of the signal from L1 and make Mi1 ON.
- [[Matulis 2020#^c41|c41]] *interpretation*. Saturation at the glutamate transduction step, filtered in time to give the membrane voltage, is one possible place for the LNL model's saturation.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c31|c31]] *observation*. Bath-applied 1 mM glutamate blocked lLNv action potentials at once and held the membrane potential at around -40 mV; reversible (n = 5).
- [[McCarthy 2011#^c32|c32]] *measurement*. Glutamate raised the lLNv membrane potential from -57.0 ± 2.43 mV to -40.8 ± 1.97 mV (p = 0.0008) while it stopped firing.
- [[McCarthy 2011#^c33|c33]] *measurement*. In TTX, glutamate evoked an inward current at -45 mV or below and an outward one at -40 mV or above, with a reversal potential of -44.1 ± 0.6 mV (n = 8), close to the chloride equilibrium potential.
- [[McCarthy 2011#^c34|c34]] *measurement*. Lowering the chloride concentration of the bath moved the reversal potential of the glutamate-evoked current to more depolarised values, tracking the predicted chloride equilibrium potential (p < 0.001, ANOVA).
- [[McCarthy 2011#^c35|c35]] *interpretation*. Glutamate-gated chloride channels are concluded to be present in lLNv and to contribute to their synaptic inhibition.
- [[McCarthy 2011#^c36|c36]] *observation*. No specific blocker of glutamate-gated chloride channels is available, so whether endogenous glutamate input matters for lLNv synchrony was not tested.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c12|c12]] *model*. Glutamate is signed as inhibitory, on the grounds of the earlier brain model and a measurement in the fly's antennal lobe.

### [[Molina-Obando 2019]]

Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).

- [[Molina-Obando 2019#^c05|c05]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not reduce the light responses of Mi1.
- [[Molina-Obando 2019#^c06|c06]] *observation*. Blocking metabotropic glutamate receptors with MPEP does not affect the light responses of Tm3.
- [[Molina-Obando 2019#^c07|c07]] *observation*. Picrotoxin at 100 µM abolishes all visual responses of Mi1.
- [[Molina-Obando 2019#^c08|c08]] *observation*. Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1.
- [[Molina-Obando 2019#^c09|c09]] *observation*. In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations.
- [[Molina-Obando 2019#^c11|c11]] *observation*. L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished.
- [[Molina-Obando 2019#^c13|c13]] *observation*. In T4/T5, raising picrotoxin from 2.5 to 100 µM in the same fly abolishes all ON responses and leaves the OFF responses unchanged.
- [[Molina-Obando 2019#^c15|c15]] *anatomy*. The only glutamate-gated chloride channel in the fly genome is encoded by the gene GluClα.
- [[Molina-Obando 2019#^c16|c16]] *anatomy*. A GFP-tagged GluClα protein is widely expressed in the visual system, in the lamina, medulla, lobula and lobula plate, and more strongly in some proximal medulla layers.
- [[Molina-Obando 2019#^c17|c17]] *anatomy*. GluClα mRNA is strongly expressed in all the major ON-pathway medulla neurons Mi1, Tm3, Mi4 and Mi9, and also in the OFF-pathway neurons Tm1, Tm2, Tm4 and Tm9, more weakly in Tm9.
- [[Molina-Obando 2019#^c18|c18]] *anatomy*. The metabotropic glutamate receptor mGluR is not expressed in all ON-pathway medulla neurons.
- [[Molina-Obando 2019#^c22|c22]] *interpretation*. The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl.
- [[Molina-Obando 2019#^c26|c26]] *measurement*. In oocytes, wild-type GluClα gives fast activating, rapidly inactivating glutamate-induced currents that are sensitive to picrotoxin.
- [[Molina-Obando 2019#^c27|c27]] *measurement*. The GluClα S278T mutant gives glutamate-induced currents in oocytes that are less inactivating than wild type and not sensitive to picrotoxin.
- [[Molina-Obando 2019#^c28|c28]] *observation*. With picrotoxin-insensitive GluClα as the only GluClα, the step response of Mi1 to light ON at 2.5 µM picrotoxin is partially rescued, specifically the step response, in all medulla layers.
- [[Molina-Obando 2019#^c29|c29]] *observation*. With picrotoxin-insensitive GluClα, the ON response of Tm3 is also partially rescued at 2.5 µM picrotoxin.
- [[Molina-Obando 2019#^c30|c30]] *interpretation*. In vivo, GluClα is blocked by picrotoxin at lower concentrations than previously thought, so that no concentration blocks Rdl alone.
- [[Molina-Obando 2019#^c31|c31]] *observation*. At 100 µM picrotoxin the picrotoxin-insensitive GluClα does not rescue ON responses of Mi1 or Tm3, but does rescue T4/T5 ON responses to full-field flashes.
- [[Molina-Obando 2019#^c32|c32]] *interpretation*. The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1.
- [[Molina-Obando 2019#^c33|c33]] *observation*. Removing GluClα from Mi1 alone by inverting a FlpStop exon leaves the Mi1 ON response present and not different from controls.
- [[Molina-Obando 2019#^c34|c34]] *observation*. Knocking down GluClα by RNAi in Mi1 or in Tm3 alone leaves the ON responses present and not significantly different from controls.
- [[Molina-Obando 2019#^c35|c35]] *measurement*. A GluClα FlpStop null mutant has 3.7 ± 0.6% of wild-type GluClα mRNA, and heterozygotes about half (40.1 ± 2.2%), the same as a deficiency (40.2 ± 8.2%).
- [[Molina-Obando 2019#^c36|c36]] *observation*. In a full GluClα null, Mi1 and Tm3 light responses are dramatically affected: no increase in calcium is detectable and responses are largely absent in all layers.
- [[Molina-Obando 2019#^c37|c37]] *interpretation*. In the GluClα null Mi1 shows a small, transient fall in calcium on light ON, which the authors suggest could come from excitatory glutamate receptors or from OFF-pathway inputs.
- [[Molina-Obando 2019#^c38|c38]] *observation*. GluClα null flies eclose but have locomotor deficits.
- [[Molina-Obando 2019#^c39|c39]] *observation*. In the GluClα null all T4/T5 responses to moving ON edges are abolished in every direction, while responses to OFF edges remain, with amplitude and direction selectivity unchanged.
- [[Molina-Obando 2019#^c40|c40]] *observation*. In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF.
- [[Molina-Obando 2019#^c42|c42]] *interpretation*. ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses.
- [[Molina-Obando 2019#^c43|c43]] *interpretation*. Mi1 and Tm3 ON responses are lost whenever GluClα is disrupted in the whole visual system and kept when it is disrupted in one cell type.
- [[Molina-Obando 2019#^c44|c44]] *interpretation*. GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present.
- [[Molina-Obando 2019#^c45|c45]] *interpretation*. Both GluClα and Rdl are ionotropic ligand-gated chloride channels, and the authors argue ionotropic inhibition suits fast processing in insects.

### [[Nern 2025]]

Male Drosophila melanogaster, 5 days old, Canton S G1 x w1118; the right optic lobe of one fixed, stained brain, imaged by FIB-SEM at 20 µm slabs; anatomy only (no recording), neurotransmitters predicted from the EM images and checked against FISH and the literature.

- [[Nern 2025#^c41|c41]] *interpretation*. The sign of a connection depends mainly on the presynaptic transmitter and on the receptors of the postsynaptic cell.

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c09|c09]] *model*. The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c08|c08]] *interpretation*. Scapula is predicted (by the same classifier) to release glutamate, and the authors take this to mean it inhibits Roundup and Rounddown, since glutamate is often inhibitory in the fly.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c32|c32]] *model*. Glutamate is assumed inhibitory by default, though glutamate can be excitatory or inhibitory in the fly.
- [[Shiu 2024#^c33|c33]] *interpretation*. Whether a particular glutamatergic connection excites or inhibits cannot at present be predicted at brainwide scale.
- [[Shiu 2024#^c79|c79]] *interpretation*. The model is described as a tool for perturbations that are easily interpreted, and further versions might add more complete transmitter or receptor information and neuron morphology.

### [[Sustar 2026]]

Third-instar larvae and adult Drosophila (2 to 4 days after eclosion; whole females for the adult hemisections), raised at 25 °C. Expression of glutamate receptor genes in muscle and motor neurons by GAL4 reporters, antibody staining, tagged proteins and published single-nucleus RNA-seq; fixed tissue, no electrophysiology.

- [[Sustar 2026#^c01|c01]] *anatomy*. All five GluRII subunits (GluRIIA to GluRIIE) are found at the neuromuscular junctions of larval body wall muscle.
- [[Sustar 2026#^c02|c02]] *anatomy*. Adult abdominal muscle shows the larval pattern of the five GluRII subunits, with weaker labelling of GluRIIB and GluRIIE than in the larva.
- [[Sustar 2026#^c03|c03]] *anatomy*. In adult indirect flight muscle none of the five GluRII subunits was detected by antibody staining or endogenous tagging; the GAL4 reporters were undetectable, or for GluRIIE extremely faint.
- [[Sustar 2026#^c04|c04]] *anatomy*. Leg coxa muscles express subsets of the GluRII subunits that differ between muscle subtypes, and the pattern is the same across flies.
- [[Sustar 2026#^c05|c05]] *anatomy*. In the adult front-leg femur, GluRIIB is found at the neuromuscular junctions of the tibia extensor but not of the accessory tibia flexors, and GluRIIC at the accessory tibia flexors but not at the more proximal muscles.
- [[Sustar 2026#^c06|c06]] *anatomy*. Within the tibia extensor, GluRIIB is found in proximal fibers, which the fast extensor motor neuron (FETi) innervates, and not in the distal fibers, which the slow extensor motor neuron (SETi) innervates.
- [[Sustar 2026#^c07|c07]] *anatomy*. The kainate-type receptor Clumsy is the one iGluR found broadly through adult muscle (leg, proboscis, neck, haltere, direct and indirect flight muscle); it was not detected in larval muscle and only weakly in abdominal muscle.
- [[Sustar 2026#^c08|c08]] *anatomy*. Neto, the auxiliary subunit that iGluR function needs, is expressed at all adult neuromuscular junctions examined, including those of indirect flight muscle and all femur muscles.
- [[Sustar 2026#^c09|c09]] *interpretation*. From Neto at every adult neuromuscular junction, glutamate is concluded to be the main transmitter at all adult NMJs, with some adult muscles perhaps using a receptor composition not yet characterised.
- [[Sustar 2026#^c10|c10]] *measurement*. The single-nucleus RNA-seq of adult muscle clusters shows low transcription of the GluRII genes in leg and indirect flight muscle and only slightly higher in abdominal muscle, and high transcription of GluClα and Clumsy in all three.
- [[Sustar 2026#^c11|c11]] *anatomy*. Motor neurons express GluClα, and a set of kainate, AMPA, NMDA and metabotropic receptors that does not overlap with what muscle expresses.
- [[Sustar 2026#^c12|c12]] *anatomy*. The glutamate-gated chloride channel GluClα is found broadly in adult leg and flight muscles, but not in larval body wall muscle or adult abdominal muscle.
- [[Sustar 2026#^c13|c13]] *measurement*. GluClα is the glutamate receptor gene with the highest expression in leg muscle in the single-nucleus RNA-seq data.
- [[Sustar 2026#^c14|c14]] *anatomy*. GluClα protein in adult leg and indirect flight muscle lies around the edges of the muscle fibres and not at the synaptic active zones.
- [[Sustar 2026#^c15|c15]] *interpretation*. The function of the extrasynaptic GluClα in muscle is unknown; the finding is consistent with older recordings in other invertebrates (locust, beetle, lobster) of hyperpolarising responses to glutamate put on the muscle outside the synapse.
- [[Sustar 2026#^c16|c16]] *interpretation*. GluClα is unlikely to carry fast, target-specific inhibition at the neuromuscular junction, because it is extrasynaptic and not apposed to active zones.
- [[Sustar 2026#^c17|c17]] *interpretation*. Ambient glutamate in the hemolymph is hypothesised to activate extrasynaptic GluClα and so to hyperpolarise muscle tonically, raising the threshold for contraction.
- [[Sustar 2026#^c18|c18]] *interpretation*. GluClα is also proposed as a negative-feedback controller: glutamate built up in intense motor activity would activate it and lower muscle excitability.
- [[Sustar 2026#^c19|c19]] *observation*. No recording from an adult neuromuscular junction was made; the functional result of the receptor patterns, and the transmission properties of these junctions, are not tested.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c06|c06]] *interpretation*. The authors say a glutamatergic neuron may act as an inhibitory or an excitatory one depending on the glutamate receptors of its targets, so silencing it could have complex consequences; they offer this to explain why silencing CB0041 lengthens bursts although its dorsal taste-peg inputs are excitatory and silencing those inputs shortens them.
