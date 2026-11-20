---
kind: source
key: mccarthy-2011
title: "Synchronized bilateral synaptic inputs to Drosophila melanogaster neuropeptidergic rest/arousal neurons"
authors: McCarthy EV, Wu Y, deCarvalho T, Brandt C, Cao G, Nitabach MN
year: 2011
journal: The Journal of Neuroscience 31(22):8181-8193
doi: 10.1523/JNEUROSCI.2017-10.2011
stage: partial
text: paper/PMC3125135.md
conditions: Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.
read: 2026-11-20, for the model's footing; the whole text (abstract, methods, results, discussion, figure legends and the supplementary figure legend), from the publisher's XML. Figures and Supplementary Figure 2 not seen.
---
Whole-cell recordings, singly and in pairs, from the large PDF-secreting ventrolateral clock neurons (lLNv) of the adult brain explant. Their resting rhythmic bursting, its synchrony across and between hemispheres, and the effect on it of agonists and blockers of nicotinic ACh, GABA-A and glutamate-gated chloride receptors, with the reversal potential of the currents each drug evoked under TTX.

## Conditions

- Animal: *Drosophila melanogaster*, `pdf-Gal4;UAS-DsRedII`; for lLNv with non-lLNv pairs, `pdf-Gal4/201Y-Gal4;UAS-dsRED`. Female, 3 to 7 days after eclosion. Raised at 25 °C in a 12 h : 12 h light:dark cycle.
- Preparation: whole-brain explant, ventral side up, perfused with saline (in mM: 101 NaCl, 3 KCl, 1 CaCl2, 4 MgCl2, 1.25 NaH2PO4, 5 glucose, 20.7 NaHCO3; pH 7.2) bubbled with 95% O2 / 5% CO2 at room temperature, 22 °C. The area round the cells was digested with protease XIV. Recorded in the light phase; paired recordings between ZT22 and ZT3, chosen to maximise the number of bursting cells.
- Recording: whole-cell, pipettes 8 to 12 MΩ, potassium gluconate internal solution; a cell was used only if a 40 mV hyperpolarising pulse from -80 mV gave an inward leak under 100 pA. Resting potential was taken at the trough of the oscillation. Firing rate was counted over 5 minutes after going to current clamp. Membrane resistance was measured with -20 pA, but no value is reported in the text.
- Drug concentrations as the text gives them; TTX 2 μM for voltage-clamp work. Numbers of cells are given beside each claim where the text gives them; the numbers differ between text and legends in places (noted).
- Limits the authors state: the synchrony could be widespread (epileptiform) activity of the explant, which they do not favour; a role for GABA-B receptors is not excluded; no specific GluCl blocker exists, so the need for glutamatergic input to synchrony was not tested.
- Not a resting state of the intact fly: an explant in saline with no body, no sensory input and the cell bodies' surroundings partly digested.

## Claims

- Two lLNv neurons in one hemisphere that were bursting fired in step: the depolarised and hyperpolarised phases of the two cells coincided, with a peak correlation of 0.8395 ± 0.059 (SEM), n = 8 pairs. ^c01
    - kind:: measurement
    - where:: Results, "lLNvs Receive Synchronous Synaptic Inputs"; Figure 1
    - quote:: "This synchrony was exhibited in all pairs from the same hemisphere that exhibited strong burst firing (Peak correlation of 0.8395 ± 0.059 (SEM), n=8)"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Peak of the cross-correlation of the two cells' membrane potential after low-pass filtering of 100 s of recording.
- Bursting lLNv pairs in opposite hemispheres were as tightly synchronous: peak correlation 0.9112 ± 0.044 (SEM), n = 5 pairs. ^c02
    - kind:: measurement
    - where:: Results, "lLNvs Receive Synchronous Synaptic Inputs"; Figure 1
    - quote:: "all of the pairs of bursting neurons also exhibited tight synchrony of electrical activity (Peak correlation of 0.9112 ± 0.044 (SEM), n=5)"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- The membrane activity of lLNv in the explant rises and falls with a period of about 5 to 10 seconds. ^c03
    - kind:: measurement
    - where:: Abstract
    - quote:: "synchronous rhythmic membrane activity with a periodicity of about 5 to 10 seconds"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
- One representative lLNv oscillated in resting potential between -55 and -40 mV, with a burst of six to eight action potentials in the depolarised phase. ^c04
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 3A
    - quote:: "exhibits oscillations in resting membrane potential (RMP) between −55 and −40 mV with a burst of six to eight action potentials during the depolarized phase"
    - about:: [[resting membrane potential]], [[spontaneous firing rate]]
    - note:: One cell shown as representative, not a mean.
- Two lLNv pairs that fired tonically showed no rhythmic membrane activity, so their synchrony could not be measured. ^c05
    - kind:: observation
    - where:: Results, "lLNvs Receive Synchronous Synaptic Inputs"; Figure 1E
    - quote:: "two pairs of lLNvs that were tonically firing did not show rhythmic membrane activity, and therefore synchrony could not be detected"
    - about:: [[ongoing brain activity]]
- A lLNv can change between bursting and tonic firing independently of its partner, and its synchrony with the partner is seen only while it bursts. ^c06
    - kind:: observation
    - where:: Results, "lLNvs Receive Synchronous Synaptic Inputs"
    - quote:: "each member of the pair can switch firing modes, from burst to tonic and vice versa, independently, but exhibit synchrony only in the burst firing mode"
    - about:: [[ongoing brain activity]]
- The mean resting potential of lLNv before glutamate was added was -57.0 ± 2.43 mV (n = 5). ^c07
    - kind:: measurement
    - where:: Results, "Glutamate-gated Cl- Channels Mediate Inhibitory Input to lLNvs"; Figure 6B
    - quote:: "The mean baseline resting membrane potential before addition of glutamate was −57.0 ± 2.43 mV"
    - about:: [[resting membrane potential]]
    - note:: By the Methods the resting potential of a cell with oscillating potential is its trough, so this is the lowest part of the oscillation, not a mean over time. Error is SEM as the legends use it (the text does not say here).
- In the cells later given muscarine, the baseline firing rate was 1.925 ± 0.248 Hz (n = 4 by the legend). ^c08
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Supplementary Figure 1
    - quote:: "Mean baseline AP firing rate 1.925 ± 0.248 Hz"
    - about:: [[spontaneous firing rate]]
    - note:: Rate over the 5 minutes after break-in, bursting and tonic cells not separated.
- In the cells later given picrotoxin, the baseline firing rate was 1.7 ± 0.474 Hz and the baseline burst rate 0.346 ± 0.114 Hz. ^c09
    - kind:: measurement
    - where:: Results, "GABAA Receptors Mediate Inhibitory Synaptic Inputs to lLNvs"; Figure 5E
    - quote:: "Mean baseline AP firing 1.7 ± 0.474 Hz"
    - quote:: "Mean baseline burst frequency 0.346 ± 0.114 Hz"
    - about:: [[spontaneous firing rate]]
    - note:: n is 9 in the legend of Figure 5D; the text does not say which cells the means are over.
- Blocking sodium channels with TTX abolished the action potentials and the rhythmic membrane activity of lLNv. ^c10
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 4B
    - quote:: "When TTX was added to the bath solution, action potential firing and rhythmic membrane activity were blocked"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- In normal saline lLNv fire spontaneously, tonically or in bursts, and often oscillate in resting potential. ^c11
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 4A
    - quote:: "In normal bath solution, lLN<sub>v</sub>s exhibit spontaneous action potential firing, tonic or bursting, and often oscillations in RMP"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
- Blocking nicotinic ACh receptors (curare, or alpha-bungarotoxin) removed the oscillation in lLNv membrane potential. ^c12
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 3C, D
    - quote:: "Importantly, curare or α-BuTX blockade of nACh-R each resulted in loss of rhythmic oscillation in membrane potential"
    - about:: [[ongoing brain activity]], [[acetylcholine]]
    - bears-on:: [[Q016 resting state|Q016]]
- The rhythmic oscillation of lLNv is concluded not to be a pacemaker of the cell but to come from synchronised synaptic input, excitatory and inhibitory. ^c13
    - kind:: interpretation
    - where:: Discussion; Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"
    - quote:: "indicating that these oscillations are not intrinsic pacemaker potentials, but rather are imposed by synchronized synaptic inputs"
    - quote:: "the rhythmic oscillation in membrane activity seen in these neurons is most like not due to intrinsic pacemaking, but instead arises from synchronized synaptic inputs, both excitatory and inhibitory"
    - about:: [[ongoing brain activity]], [[network stability]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Drawn from drug block and from current injection into one cell of a pair, in an explant.
- In voltage clamp at -80 mV, lLNv showed rhythmic large inward currents of about 100 pA, taken to be action-potential-dependent excitatory synaptic input. ^c14
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 4A, B
    - quote:: "lLN<sub>v</sub>s exhibit rhythmic large inward currents of approximately 100 pA, corresponding to AP-dependent excitatory synaptic inputs"
    - about:: [[synaptic strength per contact]], [[ongoing brain activity]]
    - note:: A compound current from many inputs at once, not one synapse; no more detail given.
- Between bursts, at -80 mV, lLNv showed small inward currents of 2 to 10 pA. ^c15
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 4A
    - quote:: "also showed small inward currents, ranging in amplitude from 2 pA to 10 pA, during the resting phase"
    - about:: [[synaptic strength per contact]]
- With TTX present, small transient depolarisations remained in current clamp and small inward currents in voltage clamp, taken to be miniature postsynaptic currents from spontaneous vesicle release. ^c16
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 4C
    - quote:: "small TTX-resistant transient depolarizations could still be observed in current clamp"
    - quote:: "It is reasonable to conclude that the TTX-resistant small inward currents are miniature postsynaptic currents (mPSCs), mediated by spontaneous vesicle release by presynaptic neurons with input into lLN<sub>v</sub>s"
    - about:: [[synaptic strength per contact]], [[ongoing brain activity]]
    - note:: The identification as miniatures is the authors' reasoning; no amplitude is given for the current-clamp events.
- Injecting negative or positive current into one lLNv of a pair changed that cell's membrane potential and did not change the other's, in all 9 pairs (5 ipsilateral, 4 contralateral). ^c17
    - kind:: observation
    - where:: Results, "lLNvs Receive Synchronous Synaptic Inputs"; Figure 2
    - quote:: "We observed no effect on the membrane activity of one lLN<sub>v</sub> by injecting negative current into another in all pairs examined (n=9, 5 ipsilateral pairs, 4 contralateral pairs)"
    - quote:: "We observed similar results with all pairs injected with positive current (n=9, 5 ipsilateral pairs, 4 contralateral pairs)"
    - about:: [[electrical synapses]], [[synaptic strength per contact]]
    - note:: The legend gives n = 6 for the same experiment. Current was 20 pA for 30 s. The authors read this as no direct electrical or chemical coupling between lLNv; 8 lLNv per brain make a perturbation of one cell small, which they argue against with a cut of the contralateral tract (data not shown).
- Action potentials fired by one lLNv were not followed by a postsynaptic response in the other lLNv of the pair. ^c18
    - kind:: observation
    - where:: Figure 2 legend (panel C)
    - quote:: "it is clear that there is no postsynaptic response of the second lLN<sub>v</sub> to the action potential firing in the first"
    - about:: [[electrical synapses]], [[synaptic strength per contact]]
- A neuron labelled by the 201Y driver and lying dorsal to the lLNv shared one rhythm with the lLNv and had a second rhythm of another phase that the lLNv did not have, and was less synchronous with lLNv than lLNv were with each other. ^c19
    - kind:: observation
    - where:: Results, "lLNvs Receive Synchronous Synaptic Inputs"; Figure 1C, E, F
    - quote:: "the 201Y+ neurons all demonstrated an additional peak of rhythmic membrane activity of a different phase, not seen in the lLNvs"
    - quote:: "the 201Y+ neurons also receive unique inputs, and are less synchronized with lLNvs than lLNvs are to each other"
    - about:: [[ongoing brain activity]]
    - note:: n = 5 pairs. The second sentence is the authors' reading of the first; the synchrony difference is ANOVA p = 0.02.
- Bath-applied 1 mM acetylcholine depolarised lLNv strongly and drove a burst of action potentials lasting tens of seconds (4 cells, p = 0.004). ^c20
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 3A, E
    - quote:: "the membrane dramatically depolarized and experienced a burst of action potentials (APs), lasting tens of seconds"
    - quote:: "(p=0.004, n=4)"
    - about:: [[sign of transmission]], [[acetylcholine]]
- Nicotine depolarised lLNv to a plateau of -20 to -6 mV (mean -10.97 ± 1.31 mV) lasting 14 to 200 s, n = 8. ^c21
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 3B
    - quote:: "The depolarized plateau ranged from −20mV to −6 mV (mean −10.97 mV ± 1.31 mV) with a duration of 14 sec to 200 sec (n=8)"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: The text gives 2 μM nicotine; the Figure 3 legend says 2mM for 10 s. The effect was only partly reversible.
- Curare (200 μM) stopped lLNv action potentials almost at once without changing membrane potential, fully reversible in 4 of 6 cells. ^c22
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 3C
    - quote:: "Bath application of 200 μM curare eliminated AP firing almost immediately, but did not change membrane potential"
    - about:: [[sign of transmission]], [[acetylcholine]], [[spontaneous firing rate]]
    - note:: In the explant the resting firing of this cell depends on nicotinic input from the rest of the network; the membrane potential measured is the trough, as in the Methods.
- Alpha-bungarotoxin (0.5 μM) stopped action potentials in ten of fourteen lLNv and partly blocked them in the other four, without changing membrane potential, and was not reversible in six of fourteen. ^c23
    - kind:: observation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 3D
    - quote:: "Out of the fourteen neurons tested, α-BuTX caused complete cessation of AP firing in ten lLN<sub>v</sub>s, and partial block of AP firing in the other four."
    - about:: [[sign of transmission]], [[acetylcholine]], [[spontaneous firing rate]]
- Muscarine (10 μM) raised the firing rate of lLNv from 1.925 ± 0.248 Hz to 4.1 ± 0.414 Hz, with no significant change in membrane potential or in the interval between bursts. ^c24
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Supplementary Figure 1
    - quote:: "mean muscarine AP firing rate 4.1 ± 0.414 Hz"
    - quote:: "This treatment induced no significant depolarization or change in interval between bursts of APs"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: Muscarinic (metabotropic) receptors; n = 4 by the legend.
- ACh-evoked current reversed at -8.9 ± 1.4 mV (SEM) and nicotine-evoked current at -14.9 ± 1.4 mV, in TTX, n = 7 cells for ACh; the authors take both as near the reversal of a non-selective monovalent cation channel. ^c25
    - kind:: measurement
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"; Figure 4D, E
    - quote:: "The reversal potential for the ACh-induced current was −8.9 mV ± 1.4 mV (SEM)"
    - quote:: "the reversal potential for the nicotine-induced current to be −14.9 mV ± 1.4 mV"
    - about:: [[sign of transmission]], [[acetylcholine]]
    - note:: The reversal was found by assuming a straight line through currents at a few holding potentials. The number of cells for nicotine is not stated.
- The lLNv carry nicotinic ACh receptors that mediate excitatory input; the authors say the voltage-clamp data confirm this. ^c26
    - kind:: interpretation
    - where:: Results, "Nicotinic Acetylcholine Receptors Mediate Excitatory Inputs to lLNvs"
    - quote:: "These data confirm that nACh-Rs are present in lLN<sub>v</sub>s and mediate excitatory synaptic input."
    - about:: [[sign of transmission]], [[acetylcholine]]
- Bath-applied 1 mM GABA rapidly blocked lLNv action potentials (n = 5) without significantly changing membrane potential, and removed the oscillation in resting potential; reversible. ^c27
    - kind:: observation
    - where:: Results, "GABAA Receptors Mediate Inhibitory Synaptic Inputs to lLNvs"; Figure 5A, B
    - quote:: "AP firing was rapidly blocked (n=5)"
    - quote:: "This activation of GABA receptors also resulted in a loss of oscillations in resting membrane potential in lLN<sub>v</sub>s."
    - about:: [[sign of transmission]], [[GABA]]
- Picrotoxin (100 μM), a GABA-A receptor blocker, raised the lLNv firing rate to 5.94 ± 1.09 Hz and the burst rate to 0.9 ± 0.057 Hz, reversibly. ^c28
    - kind:: measurement
    - where:: Results, "GABAA Receptors Mediate Inhibitory Synaptic Inputs to lLNvs"; Figure 5D, E
    - quote:: "Mean Picrotoxin AP Firing Rate 5.94 ± 1.09 Hz"
    - quote:: "Mean picrotoxin burst frequency 0.9 ± 0.057"
    - about:: [[tonic inhibition]], [[GABA]], [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: From baseline 1.7 ± 0.474 Hz and 0.346 ± 0.114 Hz ([[McCarthy 2011#^c09]]). The burst-rate unit is not printed after 0.9; Hz by the baseline. Picrotoxin is called both a GABA-A and a chloride-channel antagonist in the source, and it also blocks glutamate-gated chloride channels in many systems (from memory), which the paper does not discuss. In the explant, GABA input holds the lLNv's resting firing down.
- Picrotoxin made the trough of the rhythmic membrane activity more depolarised and added action potentials to each burst, with no significant change in mean resting potential. ^c29
    - kind:: observation
    - where:: Figure 5 legend (D, E)
    - quote:: "Picrotoxin causes the trough of rhythmic membrane activity to be more depolarized and increases the number of action potentials in each burst (top)."
    - about:: [[tonic inhibition]], [[GABA]]
    - note:: The legend says no significant change in RMP (p>0.05) while also saying the trough is more depolarised; RMP is taken at the trough by the Methods. Left as the source has it.
- The GABA-evoked current in lLNv reversed at -48 ± 0.6 mV (n = 5), against a calculated chloride equilibrium potential of -48.1 mV. ^c30
    - kind:: measurement
    - where:: Results, "GABAA Receptors Mediate Inhibitory Synaptic Inputs to lLNvs"; Figure 5C
    - quote:: "to be −48 mV ± 0.6 mV (n=5, Supp Fig. 2)"
    - quote:: "calculated equilibrium potential for Cl<sup>−</sup>, −48.1 mV"
    - about:: [[sign of transmission]], [[GABA]]
    - note:: In TTX, with the recording solutions of the Conditions. This reversal is positive to the trough potential of -57 mV ([[McCarthy 2011#^c07]]) and to the lowest part of the oscillation in [[McCarthy 2011#^c04]] (our arithmetic: 9 mV above the mean trough), so a GABA-A current at the trough is a depolarising one by this measure; GABA nevertheless blocked firing.
- Bath-applied 1 mM glutamate blocked lLNv action potentials at once and held the membrane potential at around -40 mV; reversible (n = 5). ^c31
    - kind:: observation
    - where:: Results, "Glutamate-gated Cl- Channels Mediate Inhibitory Input to lLNvs"; Figure 6A
    - quote:: "glutamate application immediately blocked AP firing, and stabilized membrane potential at around −40 mV, which was reversed upon washout"
    - about:: [[glutamate receptors]], [[glutamate]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Glutamate raised the lLNv membrane potential from -57.0 ± 2.43 mV to -40.8 ± 1.97 mV (p = 0.0008) while it stopped firing. ^c32
    - kind:: measurement
    - where:: Results, "Glutamate-gated Cl- Channels Mediate Inhibitory Input to lLNvs"; Figure 6B
    - quote:: "depolarized to −40.8 ±1.97 mV after glutamate treatment (p=0.0008)"
    - about:: [[glutamate receptors]], [[glutamate]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The cell is inhibited though it is depolarised, a shunt by a chloride conductance at a chloride equilibrium potential above the trough; spike threshold is not given.
- In TTX, glutamate evoked an inward current at -45 mV or below and an outward one at -40 mV or above, with a reversal potential of -44.1 ± 0.6 mV (n = 8), close to the chloride equilibrium potential. ^c33
    - kind:: measurement
    - where:: Results, "Glutamate-gated Cl- Channels Mediate Inhibitory Input to lLNvs"; Figure 6C
    - quote:: "Glutamate induces an inward current at holding potentials of −45 mV or below and an outward current at −40 mV or above"
    - quote:: "we determined the reversal potential to be −44.1 mV ± 0.6 mV"
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Lowering the chloride concentration of the bath moved the reversal potential of the glutamate-evoked current to more depolarised values, tracking the predicted chloride equilibrium potential (p < 0.001, ANOVA). ^c34
    - kind:: measurement
    - where:: Results, "Glutamate-gated Cl- Channels Mediate Inhibitory Input to lLNvs"; Figure 6D
    - quote:: "the reversal potential of the current became significantly more depolarized"
    - quote:: "closely tracked the predicted Cl<sup>−</sup> equilibrium potentials"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Values of the reversal potentials are in Supplementary Figure 2 and Figure 6D, not in the text.
- Glutamate-gated chloride channels are concluded to be present in lLNv and to contribute to their synaptic inhibition. ^c35
    - kind:: interpretation
    - where:: Results, "Glutamate-gated Cl- Channels Mediate Inhibitory Input to lLNvs"
    - quote:: "Together, these data indicate that Cl<sup>−</sup> is the primary ionic basis for the glutamate-induced current and that GluCl channels in lLN<sub>v</sub>s contribute to their synaptic inhibition."
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The authors say a chloride channel opened through a metabotropic glutamate receptor is a formal alternative, which they think less likely; no channel-specific blocker was used. The glutamate was bath applied at 1 mM, not released by a neuron, so it is not shown that any neuron's glutamate does this to lLNv.
- No specific blocker of glutamate-gated chloride channels is available, so whether endogenous glutamate input matters for lLNv synchrony was not tested. ^c36
    - kind:: observation
    - where:: Results, "Cholinergic Inputs, but not GABAergic Inputs, Are Required for lLNv Synchrony"
    - quote:: "Due to the lack of a specific GluCl antagonist, we could not directly test the necessity of endogenous glutamatergic input in lLNv synchrony."
    - about:: [[glutamate receptors]], [[glutamate]]
- ACh or curare decreased the synchrony of lLNv pairs during treatment in every pair (n = 5 and 6); six of eleven pairs regained synchrony on washout. ^c37
    - kind:: observation
    - where:: Results, "Cholinergic Inputs, but not GABAergic Inputs, Are Required for lLNv Synchrony"; Figure 7
    - quote:: "showed a dramatic decrease in synchrony during treatment (Fig. 7, n=5 and n=6 respectively)"
    - quote:: "Upon washout, six out of eleven pairs regained synchronous membrane activity"
    - about:: [[ongoing brain activity]], [[acetylcholine]]
- Glutamate abolished the synchronous membrane activity of lLNv pairs (n = 5); in 4 of 5 pairs synchronised bursting returned on washout. ^c38
    - kind:: observation
    - where:: Results, "Cholinergic Inputs, but not GABAergic Inputs, Are Required for lLNv Synchrony"; Figure 8
    - quote:: "all synchronous membrane activity between lLNv pairs was lost (Fig. 8, n=5)"
    - quote:: "synchronized burst firing returned upon washout (4 out of 5 pairs)"
    - about:: [[ongoing brain activity]], [[glutamate]]
- Picrotoxin did not remove the synchrony of lLNv pairs (n = 5), and two tonically firing pairs began to burst and became more synchronous. ^c39
    - kind:: observation
    - where:: Results, "Cholinergic Inputs, but not GABAergic Inputs, Are Required for lLNv Synchrony"; Figure 9
    - quote:: "did not lead to loss of synchrony between the two neurons (Fig. 9A–B, n=5)"
    - quote:: "began burst firing and became more synchronized with picrotoxin treatment"
    - about:: [[tonic inhibition]], [[ongoing brain activity]], [[GABA]]
    - note:: Release from GABA-A inhibition moved tonic cells into bursting.
- Endogenous cholinergic input is concluded to be needed for lLNv synchrony, GABAergic input not to be needed but to modulate firing. ^c40
    - kind:: interpretation
    - where:: Results, "Cholinergic Inputs, but not GABAergic Inputs, Are Required for lLNv Synchrony"
    - quote:: "endogenous cholinergic input is essential for lLNv synchronous membrane activity, while GABAergic input is not required, but can modulate the neurons’ firing properties"
    - about:: [[ongoing brain activity]], [[acetylcholine]], [[GABA]]

## Leads

- Whether lLNv fire in bursts or tonically at different times of day, and the role of voltage-gated calcium channels in switching: Sheeba VA, et al. 2008 (Sheeba et al., 2008a, in the text's reference list).
- Synchrony in the mushroom body: Rosay P, et al. 2001; miniature currents of Kenyon cells of similar size: Su H, O'Dowd DK 2003; nicotinic receptors mediating fast transmission in Kenyon cells: Gu H, O'Dowd DK 2006.
- GABA-A receptors of lLNv and sleep: Parisky KM, et al. 2008; Chung BY, et al. 2009 (GABA currents in dissociated PDF neurons); GABA-B and picrotoxin in larval PDF neurons: Hamasaka Y, et al. 2005.
- Glutamatergic clock neurons and metabotropic glutamate receptors in lLNv: Hamasaka Y, et al. 2007; Daniels DA et al. 2008 (as the text cites them).
- GluCl cloned in Drosophila and its properties in vitro: Cully DF, et al. 1994, 1996.
- Excitatory glutamate at the neuromuscular junction, for contrast: Jan LY, Jan YN 1976; Ultsch A, et al. 1992.
- Supplementary Figure 2 (reversal potentials of every cell) and the Supplementary Figure 1 panels were not seen; the figures themselves were not seen.


## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1523/JNEUROSCI.2017-10.2011
- By Europe PMC's record: Synchronized bilateral synaptic inputs to Drosophila melanogaster neuropeptidergic rest/arousal neurons. *The Journal of neuroscience : the official journal of the Society for Neuroscience*, 2011. Open access: no, licence cc by-nc-sa.
- Directory: paper/
    - `PMC3125135.xml`: the full text as JATS XML, from PubMed Central's public data set (the pmc-oa-opendata bucket).
    - `PMC3125135.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 9 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1523/JNEUROSCI.2017-10.2011): the text is in
