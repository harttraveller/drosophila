---
kind: source
key: gouwens-2009
title: "Signal propagation in Drosophila central neurons"
authors: Gouwens NW, Wilson RI
year: 2009
journal: The Journal of Neuroscience
doi: 10.1523/JNEUROSCI.0764-09.2009
stage: partial
text: paper/PMC2709801.md
conditions: Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.
read: 2026-11-20, for the model's footing; the whole text (abstract, introduction, methods, results, discussion, figure legends and both tables); from the publisher's XML. No figure was looked at, so values that appear only in a figure (firing rates, Figure 7B) are not here.
---
Whole-cell and cell-attached recordings from olfactory projection neurons of the adult fly, with a passive compartmental model of one projection neuron (glomerulus DM1) fitted to the responses to small current pulses. The model is used to ask where spikes start, how far synaptic potentials spread, and how big a unitary input is at its source. Then the resting potential is estimated from the firing rate with the cell intact, and the ionic currents behind it are tested.

## Conditions

- Animal: *Drosophila melanogaster*, adult females, 2 to 10 days after eclosion. Raised on standard cornmeal agar. Temperature of recording: not stated.
- Lines: *NP5221-Gal4, UAS-CD8GFP* for DM1 projection neurons; *GH146-Gal4, UAS-CD8GFP* or *NP3062-Gal4, UAS-CD8GFP* for the others.
- Preparation: whole-cell patch clamp (current clamp, voltage clamp) and cell-attached recording, in vivo, at the soma of antennal lobe projection neurons. The antennae were removed for all experiments except Figure 1C and Figure 7, so olfactory receptor neuron input was cut in the others.
- Saline (mM): 103 NaCl, 3 KCl, 1.5 CaCl2, 4 MgCl2 and others; internal: 140 potassium aspartate. All traces corrected for a measured liquid junction potential of +13 mV ([[Gouwens 2009#^c18]]).
- Model: a passive compartmental cell in NEURON 6.2 with 3,693 segments (Morphology 2), membrane resistance, capacitance and intracellular resistivity uniform over the cell, fitted to the averaged responses (507 sweeps) to 0.5 ms current pulses of four sizes, then checked against responses to white-noise current ([[Gouwens 2009#^c10]]). The dendritic tuft's fine branches are synthetic: "the fine structure is necessarily arbitrary". Morphology and electrophysiology come from different cells.
- Numbers of cells: 14 for input resistance, 13 for seal resistance, 12 for the resting potential estimate, 27 for the whole-cell versus cell-attached comparison, 3 for the fits of Table 1. Data are mean ± s.e.m.

## Claims

- Antennal lobe projection neurons have an input resistance of 598.0 ± 69.3 MΩ (mean ± s.e.m., n = 14 cells, whole-cell, antennae removed). ^c01
    - kind:: measurement
    - where:: Results, "Determining the resting membrane potential"
    - quote:: "high input resistances (598.0 ± 69.3 MΩ, *n* = 14, measured with antennae removed)"
    - about:: [[input resistance]]
    - note:: Measured at the soma, so it is the resistance of the whole cell (tuft, neurite, axon) as seen from there.
- The resistance of the seal between pipette and membrane was 10.1 ± 1.6 GΩ (n = 13 cells). ^c02
    - kind:: measurement
    - where:: Results, "Determining the resting membrane potential"
    - quote:: "seal resistance (10.1 ± 1.6 GΩ, *n* = 13)"
    - about:: [[input resistance]]
    - note:: A fact about the recording, not the fly. It matters because the seal is only about 17 times the cell's own resistance (our arithmetic, 10.1 GΩ over 0.598 GΩ), which is why whole-cell values read depolarized ([[Gouwens 2009#^c19]]).
- A model projection neuron fitted to one cell (Cell 3) has a specific membrane resistance of 20.8 kΩ cm², a specific membrane capacitance of 0.8 μF cm⁻² and an intracellular resistivity of 266.1 Ω cm. ^c03
    - kind:: model
    - where:: Table 1, Cell 3; Results, "Attenuation of somatic voltage changes"
    - quote:: "Cell 3 |"
    - quote:: "20.8 |"
    - quote:: "266.1 |"
    - about:: [[membrane capacitance]], [[membrane time constant]], [[input resistance]]
    - note:: Fit to passive responses to 0.5 ms current pulses with the parameters taken as uniform over the cell. This fit was used for the rest of the paper. Resistance times capacitance, 16.6 ms, is the membrane time constant (our arithmetic); the paper prints no time constant. With the morphology used (Dendrite 2, Table 2) the fit is 20.8 kΩ cm², 0.79 μF cm⁻² and 266 Ω cm.
- Two other cells fitted with the same morphology gave a specific membrane resistance of 8.3 and 20.4 kΩ cm², a specific membrane capacitance of 2.6 and 1.5 μF cm⁻², and an intracellular resistivity of 163.9 and 102.5 Ω cm (Cells 1 and 2). ^c04
    - kind:: model
    - where:: Table 1, Cells 1 and 2
    - quote:: "Cell 1 |"
    - quote:: "8.3 |"
    - quote:: "163.9 |"
    - quote:: "Cell 2 |"
    - quote:: "102.5 |"
    - about:: [[membrane capacitance]], [[membrane time constant]], [[input resistance]]
    - note:: Time constants of 21.6 ms and 30.6 ms (our arithmetic, resistance times capacitance), against 16.6 ms for Cell 3: a spread of about two-fold in each constant among cells of one type.
- The fits to three cells of one type converged to somewhat different values and gave somewhat different electrotonic structures, though all fitted parameters were in a physiologically realistic range. ^c05
    - kind:: observation
    - where:: Results, "Attenuation of somatic voltage changes"
    - quote:: "The fits of these three data sets converged to somewhat different values (Table 1)"
    - quote:: "all fitted membrane parameters were in a physiologically realistic range (Table 1)"
    - about:: [[membrane time constant]], [[membrane capacitance]]
    - note:: The authors say the variability "could arise from either biological or experimental factors".
- Enlarging the model's dendritic tuft (511, 1,023 or 2,047 branches) raised the fitted specific membrane resistance (19.2, 20.8, 26.4 kΩ cm²), lowered the capacitance (0.80, 0.79, 0.61 μF cm⁻²) and raised the intracellular resistivity (224, 266, 311 Ω cm), with little effect on the overall electrotonic structure. ^c06
    - kind:: model
    - where:: Table 2; Results, "Attenuation of somatic voltage changes"
    - quote:: "| *R*<sub>m</sub> (kΩ cm<sup>2</sup>)  |         19.2 |         20.8 |         26.4 |"
    - quote:: "However, these changes had little impact on the overall electrotonic structure of the cell (Fig. 4B)."
    - about:: [[membrane time constant]], [[membrane capacitance]], [[input resistance]]
    - note:: The tuft's fine branches are synthetic and "necessarily arbitrary", so the fitted constants depend on a guess about the unseen fine anatomy.
- The model gives the whole cell one value each of specific membrane resistance, capacitance and intracellular resistivity, passive and uniform, fitted to the cell's responses. ^c07
    - kind:: model
    - where:: Materials and Methods, "Modeling the electrotonic structure"; Results, "Modeling the morphology"
    - quote:: "The membrane parameters were assumed to be uniform across the cell."
    - quote:: "assumed to be passive and uniform throughout the cell"
    - about:: [[membrane time constant]], [[whole-brain model]]
    - note:: The authors state that without this assumption the many free parameters would make it impossible to pick one model. They cannot rule out that synaptic potentials are amplified by voltage-gated conductances ([[Gouwens 2009#^c40]]).
- Fitted to responses to small current pulses, the same models also predicted the responses to white-noise current injection. ^c08
    - kind:: model
    - where:: Results, "Fitting the membrane parameters of the model"; Figure 3E, F
    - quote:: "The models produced from fitting to square current pulses also accurately predicted the responses to white-noise current injection (Fig. 3F)."
    - about:: [[membrane time constant]]
    - note:: The check is on the cell's passive, linear behaviour near rest; the white-noise stimulus has a mean of zero so voltage-gated conductances stay unused. The authors also report the error had a distinct minimum at the best-fit values (supplemental Figure 2, not read).
- Values of specific membrane resistance, capacitance and intracellular resistivity can trade off against each other to give the same time constant and electrotonic distances, which are therefore better determined than the three raw values. ^c09
    - kind:: interpretation
    - where:: Discussion, "Model assumptions and caveats"
    - quote:: "because raw properties can trade-off with each other to generate the same core properties, the core properties tend to be more resilient"
    - about:: [[membrane time constant]], [[membrane capacitance]]
    - note:: The authors name the membrane time constant a "core property". Fits to glomerulus VM2 projection neurons gave an intracellular resistivity above 800 Ω cm, against 30 to 400 Ω cm in the literature they cite, and were not pursued.
- Antennal lobe projection neurons typically fire spontaneously in vivo when their olfactory receptor neuron input is intact. ^c10
    - kind:: observation
    - where:: Results, "Determining the resting membrane potential"; Figure 1C, Figure 7A
    - quote:: "these neurons typically fire spontaneously *in vivo* when ORN inputs are intact, reflecting ongoing synaptic input from receptor neurons"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The text gives no firing rate; the rates are in Figure 7B (n = 27 cells, not looked at). Antennae intact only in Figures 1C and 7.
- The spontaneous excitatory input from olfactory receptor neurons onto the dendritic tuft drives the spontaneous spikes of projection neurons. ^c11
    - kind:: interpretation
    - where:: Results, first section; Figure 1C
    - quote:: "this drives spontaneous action potentials in PNs (Fig. 1C)"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: The cause is the sensory neurons' own ongoing firing, with no odour given; with the antennae removed the cell rests more hyperpolarized ([[Gouwens 2009#^c17]]).
- Holding the soma below −70 mV typically does not completely stop spontaneous firing of a projection neuron. ^c12
    - kind:: observation
    - where:: Results, first section; Figure 1C
    - quote:: "Hyperpolarizing the soma below −70 mV typically does not completely suppress spontaneous firing (Fig. 1C)."
    - about:: [[spontaneous firing rate]], [[spike threshold]]
    - note:: Read by the authors as showing that the site of spike initiation is far from the soma and the soma's voltage cannot be controlled well there.
- Action potentials recorded at the soma of a projection neuron are only 5 to 15 mV in amplitude, while somatic spikes of antennal lobe local neurons are over 40 mV. ^c13
    - kind:: measurement
    - where:: Results, first section; "Attenuation of action potentials"; Figure 1B
    - quote:: "Action potentials recorded at the soma in current-clamp mode are only 5 to 15 mV in amplitude (Fig. 1B)."
    - quote:: "(e.g., antennal lobe local neurons) reveal action potentials &gt;40 mV in amplitude"
    - about:: [[spike threshold]]
    - note:: Subject missing: spike amplitude and shape. For projection neurons the authors assume, without a direct test, that spikes are over 40 mV at the spike initiation zone. Local neurons differ presumably in having a shorter electrotonic distance between the initiation zone and the soma.
- Unitary synaptic potentials from olfactory receptor neurons and action potentials have roughly comparable amplitudes in somatic recordings of projection neurons. ^c14
    - kind:: observation
    - where:: Results, first section; Figure 1B
    - quote:: "action potentials are so small and unitary synaptic potentials are so large that their amplitudes at the soma are roughly comparable (Fig. 1B)"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
    - note:: Subject partly missing (size of one connection's effect on the receiving cell). The authors give no single unitary EPSP amplitude in the text.
- Firing rates of projection neurons generally rose immediately after the membrane patch was ruptured to go from cell-attached to whole-cell recording. ^c15
    - kind:: observation
    - where:: Results, "Determining the resting membrane potential"; Figure 7A, B
    - quote:: "PN firing rates generally increased immediately after rupturing the membrane patch beneath the pipette (Fig. 7A, B)"
    - about:: [[spontaneous firing rate]], [[resting membrane potential]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Antennae intact. The authors read it as the whole-cell resting potential being more depolarized than the resting potential of the intact cell.
- In current-clamp whole-cell mode, projection neurons with no injected current had a resting potential of −47.8 ± 1.6 mV (mean ± s.e.m.), and had to be held at −57.8 ± 1.5 mV to fire at the rate they had cell-attached (n = 12 cells). ^c16
    - kind:: measurement
    - where:: Results, "Determining the resting membrane potential"; Figure 7C, D
    - quote:: "hyperpolarize the membrane from −47.8 ± 1.6 mV to −57.8 ± 1.5 mV in order to recapitulate the cell-attached firing rate (*n*=12"
    - about:: [[resting membrane potential]], [[spontaneous firing rate]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Somatic potentials, antennae intact, corrected for the +13 mV junction potential. The firing rate is that of the intact cell, so the −57.8 mV is an estimate of the resting potential of the cell with its input in place; the potential in the dendrite and spike initiation zone is closer to rest than the soma's during a whole-cell recording.
- The resting potential of projection neurons, after correcting for the seal conductance, is estimated at about −55 to −60 mV with spontaneous input from olfactory receptor neurons intact and about −65 mV with that input removed. ^c17
    - kind:: measurement
    - where:: Discussion, "Resting membrane potential"
    - quote:: "the true resting potential of these neurons is about −55 to −60 mV when spontaneous synaptic input from ORNs is intact and about −65 mV when input from ORNs is removed"
    - about:: [[resting membrane potential]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: An estimate from firing rate and an equivalent-circuit model, not a direct recording. The same text says the potential is "still well above" the potassium reversal potential. The quiet value, −65 mV, is the one a model neuron with no input would sit at.
- A junction potential of +13 mV was measured between the potassium aspartate internal solution and the saline, and subtracted from all membrane potentials. ^c18
    - kind:: measurement
    - where:: Materials and Methods, "Electrophysiology"
    - quote:: "The measured potential was observed to increase to +13 mV. Therefore, this potential was subtracted from all our measured intracellular membrane potentials."
    - about:: [[resting membrane potential]]
    - note:: Values in other papers on Drosophila neurons may not be corrected this way.
- An equivalent-circuit model predicts that going from cell-attached to whole-cell recording depolarizes a projection neuron by several millivolts through the seal conductance, by an amount that depends on the input resistance, the seal resistance and the ongoing synaptic current. ^c19
    - kind:: model
    - where:: Results, "Determining the resting membrane potential"; Materials and Methods, "Modeling the seal conductance"; Figure 7E, F
    - quote:: "this model predicts that the transition to a whole-cell configuration will depolarize a PN by several millivolts, with the exact magnitude of this effect depending on the input resistance and the level of ongoing synaptic input to the cell (Fig. 7F)"
    - quote:: "*E*<sub>cell</sub> was set to −65 mV, *E*<sub>seal</sub> to 0 mV, and spontaneous synaptic input was represented by a constant −15 pA current when incorporated"
    - about:: [[resting membrane potential]], [[input resistance]]
    - note:: The model uses a resting potential of −65 mV for the cell and a spontaneous synaptic current of −15 pA (inward).
- The difference between whole-cell and cell-attached firing is attributed to the seal conductance, and the authors say this partly accounts for the depolarized resting potentials consistently reported for Drosophila neurons. ^c20
    - kind:: interpretation
    - where:: Results, "Determining the resting membrane potential"
    - quote:: "This partially accounts for why depolarized resting potentials are consistently reported in *Drosophila* literature."
    - about:: [[resting membrane potential]]
    - note:: The reasons given: Drosophila neurons are extremely small, with high input resistance, so the seal's leak matters more than in larger cells.
- Projection neurons rest well above the potassium reversal potential, which is −97 mV in the solutions used, even after correction for the seal conductance. ^c21
    - kind:: observation
    - where:: Results, "Ionic mechanisms underlying the resting potential"
    - quote:: "Even after correcting for the seal conductance, PNs rest substantially depolarized to the potassium reversal potential (*E*<sub>K</sub>, equal to −97 mV for our solutions)."
    - about:: [[resting membrane potential]]
- Lowering external sodium hyperpolarized the resting potential of projection neurons by about 10 mV (voltage-clamp ramp estimate). ^c22
    - kind:: measurement
    - where:: Results, "Ionic mechanisms underlying the resting potential"; Figure 8A, B
    - quote:: "the resting potential was hyper-polarized by about 10 mV (Fig. 8B)"
    - about:: [[resting membrane potential]]
    - note:: Estimated from slow voltage ramps (25 mV/s), as the potential where net current is zero ([[Gouwens 2009#^c39]]). p = 1.25×10<sup>−5</sup>, paired t-test (Figure 8 legend). Read by the authors as a resting sodium current helping to depolarize the cell.
- The hyperpolarization produced by lowering external sodium was partially blocked by tetrodotoxin and so is carried partly by TTX-sensitive and partly by TTX-insensitive channels. ^c23
    - kind:: observation
    - where:: Results, "Ionic mechanisms underlying the resting potential"; Figure 8C
    - quote:: "The effect of lowering [Na<sup>+</sup>]<sub>e</sub> was partially blocked by TTX (Fig. 8C)."
    - quote:: "This implies that TTX-sensitive and TTX-insensitive channels both contribute to the resting sodium conductance."
    - about:: [[resting membrane potential]]
    - note:: The difference between the effect in TTX and without it was significant (p = 8.21×10<sup>−4</sup>, unpaired t-test, Figure 8 legend).
- Lowering external chloride did not change the resting potential, and the authors conclude there is little chloride current at rest. ^c24
    - kind:: observation
    - where:: Results, "Ionic mechanisms underlying the resting potential"; Figure 8D
    - quote:: "Lowering [Cl<sup>−</sup>]<sub>e</sub> did not change the resting membrane potential (Fig. 8D)"
    - about:: [[resting membrane potential]]
    - note:: p = 0.0514, paired t-test (Figure 8 legend).
- Lowering external sodium still hyperpolarized the membrane when the sodium-potassium pump was blocked with digoxin, so the effect is unlikely to come from a change in pump current. ^c25
    - kind:: observation
    - where:: Results, "Ionic mechanisms underlying the resting potential"; Figure 8E
    - quote:: "Lowering [Na<sup>+</sup>]<sub>e</sub> still hyperpolarized the membrane potential (Fig. 8E)"
    - about:: [[resting membrane potential]]
    - note:: n = 5 cells (Figure 8 legend).
- Assuming that only sodium and potassium are permeant, the sodium-to-potassium permeability ratio of projection neurons at rest is estimated at 0.080, and a candidate for the sodium leak is the Drosophila homolog of the NALCN channel. ^c26
    - kind:: interpretation
    - where:: Discussion, "Resting membrane potential"
    - quote:: "we estimate the sodium-to-potassium permeability ratio to be 0.080"
    - quote:: "A possible candidate channel is the *Drosophila* homolog of NALCN"
    - about:: [[resting membrane potential]]
    - note:: Two statements here: the estimate comes from the Goldman-Hodgkin-Katz voltage equation with two permeant ions; the channel is a candidate only, untested here.
- In the passive model, the best fit to the shape of the somatic action potential was found when the spike starts near the beginning of the axon, just beyond where the primary neurite divides into dendrite and axon. ^c27
    - kind:: model
    - where:: Results, "Attenuation of action potentials"; Figure 5
    - quote:: "The best fit was obtained when the spike initiated near the start of the axon, just distal to the location where the primary neurite bifurcates into the axonal and dendritic branches."
    - about:: [[spike threshold]]
    - note:: Subject missing: where spikes start. The model is passive and a recorded local-neuron spike, sped up 16-fold and doubled in height, was clamped at sites along the axon and its arrival at the soma compared with real projection neuron spikes. The authors assume spikes are large at the initiation zone and cannot test it.
- In the model, a voltage step at the soma falls to about 40 to 70% of its size at the predicted spike initiation zone, and the dendritic tuft sees 50 to 80% of it. ^c28
    - kind:: model
    - where:: Discussion, "Implications of the electrotonic model"
    - quote:: "a voltage step at the soma declines to approximately 40–70% of its original amplitude at the predicted spike initiation zone"
    - quote:: "the dendritic tuft only experiences a voltage change 50–80% of that imposed at the soma"
    - about:: [[input resistance]], [[spike threshold]]
    - note:: Subject missing: electrotonic extent. Bears on whether a single-compartment neuron stands for a cell of this size. The authors say the large electrotonic size of the neuron is comparable to that of neurons of larger invertebrates, and expect the results to hold for other Drosophila neurons of similar size and form.
- In the model, a unitary synaptic potential from a conductance at one dendritic branch decays to 10% of its size at the soma, and even a dendritic potential at the reversal potential gives a somatic potential only half the recorded unitary one. ^c29
    - kind:: model
    - where:: Results, "Attenuation of synaptic potentials"; Figure 6A, B
    - quote:: "The resulting unitary EPSP decayed to 10% of its original amplitude when it reached the soma"
    - quote:: "the amplitude of the EPSP in the soma was only half that observed experimentally"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: Single-branch conductance: rise time constant 0.01 ms, decay time constant 0.6 ms, maximum 0.1 nS ([[Gouwens 2009#^c32]]).
- A unitary connection from one olfactory receptor neuron to a projection neuron is best matched in the model by 25 equal conductances spread over 25 terminal dendritic branches, and the authors conclude a single axon spreads its release sites over many branches. ^c30
    - kind:: model
    - where:: Results, "Attenuation of synaptic potentials"; Figure 6C, D
    - quote:: "we were able to tune the amplitudes and kinetics of these 25 conductances to generate a somatic EPSP that matched the kinetics and amplitude of an experimentally measured EPSP"
    - quote:: "This result argues that a single ORN axon distributes release sites onto multiple dendritic branches of each postsynaptic PN."
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: The authors say the model does not give the number of release sites, only that they are spread. How many contacts there are per connection, and what one contact does at the soma, are linked by this: one synaptic contact's strength depends on where on the tree it sits.
- The simulated EPSPs for the 25-site model used a reversal potential of −10 mV, a rise time constant of 0.2 ms, a decay time constant of 1.1 ms and a maximum conductance of 2.7×10<sup>−4</sup> S for each of the 25 branches. ^c31
    - kind:: model
    - where:: Materials and Methods, "Modeling synaptic inputs"
    - quote:: "The reversal potential for the synaptic conductances was set to −10 mV."
    - quote:: "the rise time constant was 0.2 ms, the decay time constant was 1.1 ms, and the maximum synaptic conductance was 2.7×10<sup>−4</sup> S"
    - about:: [[synaptic time constant]], [[synaptic strength per contact]]
    - note:: The unit and exponent are as printed; 2.7×10⁻⁴ S would be 270 μS, which is implausible per branch, and is perhaps a misprint of nS (our doubt, not the authors'). The conductance is a double exponential (the "sum of two exponentials").
- The one-site model used a rise time constant of 0.01 ms, a decay time constant of 0.6 ms and a maximum conductance of 0.1 nS. ^c32
    - kind:: model
    - where:: Materials and Methods, "Modeling synaptic inputs"
    - quote:: "When the synaptic conductance was only at a single site, the time constant of the rise was 0.01 ms, the time constant of decay was 0.6 ms, and the maximum synaptic conductance was 0.1 nS."
    - about:: [[synaptic time constant]]
- From the 25-site model, a single quantal conductance should give a miniature EPSC at the soma (held at −65 mV) of about 1.5 pA with a rise time of about 1 ms, which the authors say matches measured miniature EPSCs in TTX. ^c33
    - kind:: model
    - where:: Results, "Attenuation of synaptic potentials"
    - quote:: "The model predicted that mEPSCs should have an amplitude of ~1.5 pA and a rise time of ~1 ms."
    - about:: [[synaptic strength per contact]], [[synaptic time constant]]
    - note:: The match is reported against measured mEPSCs and fluctuation-analysis estimates in another paper (Kazama and Wilson 2008), not shown in this one.
- With 25 dendritic events of about 15 mV each making a unitary EPSP, the model gives about 6 mV at the spike initiation zone; with rest at about −60 mV and a threshold at the zone near −40 mV (assumed), three nearly synchronous receptor neuron spikes would drive a projection neuron spike if unitary EPSPs summed linearly. ^c34
    - kind:: interpretation
    - where:: Discussion, "Implications of the electrotonic model"
    - quote:: "the summed unitary EPSP will decay to about 6 mV by the time it reaches the SIZ"
    - quote:: "assuming a spike threshold at the SIZ near −40 mV, this implies that three nearly-synchronous ORN spikes should be sufficient to drive a PN spike if unitary EPSPs summed linearly"
    - about:: [[spike threshold]], [[synaptic strength per contact]], [[synapse count]]
    - note:: The −40 mV threshold is assumed, not measured. A rough count of how many strong connections' inputs it takes to fire the cell. Nothing in the paper tests linear summation.
- Synaptic potentials arriving at the dendrites do not change the voltage at the axon terminals substantially, so action potentials are needed for output, and spikes are called a good measure of projection neuron output. ^c35
    - kind:: model
    - where:: Results, "Attenuation of synaptic potentials"; Discussion
    - quote:: "EPSPs still did not cause substantial voltage changes at the axon terminals, implying that action potentials are indeed necessary for synaptic output in PNs"
    - quote:: "it is almost certain that action potentials are necessary for signaling to higher brain regions and consequently are a good measure of PN output"
    - about:: [[graded transmission]], [[spike threshold]]
    - note:: For this neuron type, by a passive model, not measured at the terminals. The authors expect the results to generalize to other Drosophila neurons of similar size and form, so the claim cannot be taken to hold for neurons with different anatomy.
- In recordings with the pipette in place, a membrane potential for the sweeps of Figure 7 is defined as the trace low-pass filtered at 20 Hz to remove spikes and averaged over the four-second sweep. ^c36
    - kind:: definition
    - where:: Materials and Methods, "Electrophysiology"
    - quote:: "To measure the membrane potential, recordings were low-pass filtered with a cutoff frequency of 20 Hz to remove spikes and then averaged over the four-second sweep."
    - about:: [[resting membrane potential]]
    - note:: So the "membrane potential" here is a mean over spiking and subthreshold fluctuation, not a resting value measured in silence.
- The cell-attached membrane potential was estimated as the whole-cell potential at which the cell's firing rate equalled its cell-attached rate. ^c37
    - kind:: definition
    - where:: Materials and Methods, "Electrophysiology"
    - quote:: "We estimated the true cell-attached membrane potential by finding the *x*-value of the point on the gray trace that corresponded to the cell-attached firing rate."
    - about:: [[resting membrane potential]], [[spontaneous firing rate]]
    - note:: It assumes the firing rate depends on the membrane potential in the same way before and after break-in.
- The resting potential from voltage ramps is the potential at which a straight-line fit of the current-voltage curve crosses zero, fitted below the range where large inward currents and escaping spikes begin. ^c38
    - kind:: definition
    - where:: Materials and Methods, "Electrophysiology"
    - quote:: "estimated by fitting the current-voltage relationship with a straight line in a range below the activation of the large inward currents and escaping action potentials, then determining where this line crossed"
    - about:: [[resting membrane potential]]
    - note:: Ramp 25 mV/s from −93 mV to +7 mV in voltage clamp.
- Resting potentials estimated from the zero-current point of voltage ramps were used to test ion dependence, and the antennae were removed in those experiments. ^c39
    - kind:: definition
    - where:: Results, "Ionic mechanisms underlying the resting potential"; Materials and Methods, "Electrophysiology"
    - quote:: "We recorded from PNs in voltage clamp and used slow voltage ramp commands to estimate the resting potential by determining the potential at which zero net current flows (Fig. 8A)."
    - about:: [[resting membrane potential]]
    - note:: The text says antennae were removed for all experiments except Figures 1C and 7, so Figure 8 was recorded without receptor neuron input.
- The model assumes synaptic potentials are not amplified by voltage-gated conductances on the way to the soma and the spike initiation zone, and the authors say they cannot rule out active amplification. ^c40
    - kind:: model
    - where:: Discussion, "Model assumptions and caveats"
    - quote:: "our model assumes that synaptic potentials are not amplified by voltage-gated conductances as they propagate to the soma and to the SIZ"
    - quote:: "However, we cannot rule out the possibility that EPSPs are actively amplified."
    - about:: [[synaptic strength per contact]], [[membrane time constant]]
    - note:: If amplified, the synaptic conductances might not need to be as spread out as the model says, or the unitary quantal EPSPs might be smaller.

## Leads

- Resting potentials of −50 to −60 mV reported for Drosophila neurons in situ, which the authors argue are too depolarized because of the seal: Rohrbough J, Broadie K. J Neurophysiol 88:847–860 (2002); Choi JC, Park D, Griffith LC. J Neurophysiol 91:2353–2365 (2004); Jiang SA, Campusano JM, Su H, O'Dowd DK. J Neurophysiol 94:491–500 (2005); Gu H, O'Dowd DK. J Neurosci 26:265–272 (2006); Park D, Griffith LC. J Neurophysiol 95:3955–3960 (2006); Sheeba V et al. J Neurophysiol 99:976–988 (2008a); Sheeba V et al. J Neurosci 28:217–227 (2008b). Range across the literature from −25 mV (Wu CF, Suzuki N, Poo MM. J Neurosci 3:1888–1899, 1983) to −70 mV (Byerly L, Leung HT. J Neurosci 8:4379–4393, 1988).
- Kazama H, Wilson RI. Homeostatic matching and nonlinear amplification at identified central synapses. Neuron 58:401–413 (2008): the source of the unitary ORN-PN EPSP, 10 to 50 release sites per ORN axon, miniature EPSC amplitude and quantal size, and spontaneous input from receptor neurons.
- Olsen SR, Bhandawat V, Wilson RI. Neuron 54:89–103 (2007): that ORN inputs are the only large, fast EPSPs in projection neurons, and lateral excitation.
- Borst A, Haag J. J Comput Neurosci 3:313–336 (1996): intracellular resistivity of 30 to 400 Ω cm, and passive properties of fly lobula plate cells.
- Lear BC et al. Neuron 48:965–976 (2005) and Lu B et al. Cell 129:371–383 (2007): the NALCN channel as a resting sodium leak.
- Six supplementary files (supplemental Figure 1 and 2 and Images 1 to 4, per the text) were not given; supplemental Figure 2 (the error surface of the fit) bears on the uniqueness of the fitted constants. ModelDB entry 118662 (https://modeldb.science/118662) holds the model; not looked at.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1523/JNEUROSCI.0764-09.2009
- By Europe PMC's record: Signal propagation in Drosophila central neurons. *The Journal of neuroscience : the official journal of the Society for Neuroscience*, 2009. Open access: no, licence cc by-nc-sa.
- Directory: paper/
    - `PMC2709801.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC2709801.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 2, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- No statement on data or code was found in the text.
- https://modeldb.science/118662: not a kind of address the program fetches.

### Still wanted

- the supplementary files (6 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1523/JNEUROSCI.0764-09.2009): the text is in
- https://modeldb.science/118662: to be looked at by hand
