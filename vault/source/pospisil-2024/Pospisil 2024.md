---
kind: source
key: pospisil-2024
title: "The fly connectome reveals a path to the effectome"
authors: Pospisil DA, Aragon MJ, et al.
year: 2024
journal: Nature
doi: 10.1038/s41586-024-07982-0
stage: partial
text: paper/PMC11446844.md, data/supplementary/41586_2024_7982_MOESM1_ESM.md
conditions: A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.
read: 2026-11-20, for the model's footing; the whole main text including Methods and the Extended Data legends, and the Supplementary Information's section on the conductance-based model and its closing notes; from the publisher's XML (main text), the supplementary from a PDF transcription not compared with the pages
---
A proposal and test of an estimator ("IV-Bayes") for a linear dynamical model of the fly brain, the "effectome", learned from optogenetic perturbation with the connectome as a prior. In simulation, the effectome weights are set from signed synapse counts. The same matrix is then analysed by eigendecomposition for dominant circuits, two of which are simulated with a rectified rate model, and a conductance-based model is used to say what the linear estimate means.

Nothing is measured on a fly. What it gives for the matter is the assumptions a connectome-to-weights model makes, what the authors say of their limits, and a few small simulations with stated constants.

## Conditions

- Animal: none recorded. Connectome: "a reconstruction of the central nervous system of a seven-day-old adult female *Drosophilia melanogaster*", the most recent version v783 of FlyWire.
- Neuron model of the eigencircuit simulations: rectified rate model, discrete step T = 10 ms, sampling period 1 ms, membrane time constant tuned by hand to 0.5 ms ([[Pospisil 2024#^c12]], [[Pospisil 2024#^c13]]).
- Neuron model of the estimator tests: a linear first-order vector autoregression with a 1 ms interaction step, and a toy conductance model with a sigmoidal rate ([[Pospisil 2024#^c17]]).
- Inputs: a step input of hand-chosen size for 150 ms ([[Pospisil 2024#^c15]]); for the estimator tests, white-noise laser input and noise, with signal-to-noise ratio and durations hand tuned.
- Checked against: no recording. The two circuits are compared with the published account of opponent motion and with the proposal of a winner-take-all in the ring neurons ([[Pospisil 2024#^c25]]).
- Number of animals: not applicable.

## Claims

- The connectome matrix has, for each pair of neurons, the number of synapses from the sending to the receiving neuron times a sign, and any connection of fewer than five synapses is set to zero. ^c01
    - kind:: model
    - where:: Methods, "Construction of fly connectome matrix"
    - quote:: "Each entry in the connectome matrix *W*, the main object of study in our analyses, was the number of synapses multiplied by their inferred sign based on predicted neurotransmitter type"
    - quote:: "A threshold was set on the synapse count such that any connections with less than five synapses were set to zero."
    - about:: [[synapse count]], [[synaptic strength per contact]], [[whole-brain model]]
    - note:: The paper gives the reason as that manual proofreading did not extend to connections with fewer than five synapses. The threshold is on the count of a connection, not of a contact.
- Neurons with acetylcholine or dopamine as transmitter are given positive weights on their downstream neurons. ^c02
    - kind:: model
    - where:: Methods, "Construction of fly connectome matrix"
    - quote:: "neurons with neurotransmitters acetylcholine and dopamine had positive weights on their downstream neurons"
    - about:: [[sign of transmission]], [[acetylcholine]], [[dopamine]]
    - note:: Dopamine is made excitatory by this rule; the paper gives no evidence for that sign.
- Neurons with GABA, serotonin, glutamate or octopamine as transmitter are given negative weights on their downstream neurons. ^c03
    - kind:: model
    - where:: Methods, "Construction of fly connectome matrix"
    - quote:: "neurons with GABA, serotonin, glutamate and octopamine had negative weights"
    - about:: [[sign of transmission]], [[GABA]], [[serotonin]], [[glutamate]], [[octopamine]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Glutamate is made inhibitory everywhere by this rule, with no mention of receptors; the paper gives no evidence for the signs of glutamate, serotonin or octopamine.
- The transmitter of each neuron was predicted from electron microscopy images of its synapses by a classifier trained on synapses of known transmitter. ^c04
    - kind:: anatomy
    - where:: Methods, "Construction of fly connectome matrix"
    - quote:: "The neurotransmitter type was predicted directly from electron microscopy images trained on synapses with known neurotransmitter types."
    - about:: [[sign of transmission]]
    - note:: The paper takes the sign from this prediction and, in one simulation, draws the sign of a count from a binomial with the probability set by the prediction's confidence ([[Pospisil 2024#^c23]]).
- In the simulation that tests the estimator, the weights between neurons are set proportional to the synapse count, positive for excitatory and negative for inhibitory synapses. ^c05
    - kind:: model
    - where:: Fig. 2 legend, b
    - quote:: "Synaptic weights were set proportional to synapse count, with positive (negative) sign for excitatory (inhibitory) synapses."
    - about:: [[synaptic strength per contact]], [[sign of transmission]], [[whole-brain model]]
    - note:: A single scale is used for all connections; the paper does not give its value.
- The whole-brain estimator test used 121,327 connected neurons. ^c06
    - kind:: model
    - where:: Fig. 2 legend, a
    - quote:: "using all 121,327 connected neurons"
    - about:: [[whole-brain model]]
- The prior on each weight is a Gaussian with mean proportional to the signed synapse count and variance equal to the absolute value of the mean plus a small constant, so that weights of neurons with no known synapse are held near zero and the weights of connected neurons are only weakly held to the scaled count. ^c07
    - kind:: model
    - where:: Results, "The connectome as an effectome prior"
    - quote:: "The variance was equal to the absolute value of the mean plus a small constant."
    - quote:: "weights between non-anatomically connected neurons are strongly biased towards zero, whereas weights for connected neurons are weakly biased toward the scaled synapse count, allowing them to be zero if warranted by the data"
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: An assumption of the estimator, not a measurement.
- The linear estimate of a connection's effect "may have a weak relationship with the connectome" and "will probably depend on the state of the nervous system". ^c08
    - kind:: interpretation
    - where:: Results, "The connectome as an effectome prior"
    - quote:: "these effects may have a weak relationship with the connectome, and will probably depend on the state of the nervous system"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: Said of the effectome the estimator is meant to find, not shown by an experiment.
- In the whole-brain dynamics analysis the weight matrix is the scaled, signed synaptic count matrix, and activity follows a linear recurrent rule, each step the matrix times the last. ^c09
    - kind:: model
    - where:: Results, "The connectome reveals dominant circuits"; equation (1)
    - quote:: "where **r**<sub>*t*</sub> is a vector denoting the activity of all neurons at time *t* and *W* is the effectome weight matrix, which (for these analyses) we set to the scaled, signed synaptic counts extracted from the connectome"
    - about:: [[whole-brain model]], [[synapse count]]
    - note:: The matrix is "scaled for stability" (Methods), by an unstated factor.
- The matrix of signed counts is "scaled for stability" before use as the prior mean and in the eigendecomposition. ^c10
    - kind:: model
    - where:: Methods, "Construction of fly connectome matrix"
    - quote:: "The matrix *W* scaled for stability was used as the connectome prior mean in estimator simulations (Fig. 2) and our eigendecomposition analysis"
    - about:: [[network stability]], [[whole-brain model]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: The scale is not given. The unscaled matrix is therefore not shown to be stable.
- For the two simulated circuits the matrix was scaled to a maximum eigenvalue of 1, and the scale from synapse number to linear effect is said to be unknown; zero scaling would give no computation and too large a scale would make the dynamics unstable. ^c11
    - kind:: model
    - where:: Methods, "Simulations to analyse eigencircuits"
    - quote:: "The resulting *W* was scaled to have a maximum eigenvalue of 1."
    - quote:: "It is unknown what a good approximate scaling of synapse number to linear effect is in these regions but if the scaling was zero then this circuit would not perform a computation and if it was too large the dynamics would be unstable."
    - about:: [[network stability]], [[synaptic strength per contact]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- The membrane time constant of the simulated circuits was set by hand to 0.5 ms so as to reproduce the qualitative findings of earlier work. ^c12
    - kind:: model
    - where:: Methods, "Simulations to analyse eigencircuits"
    - quote:: "We tuned the membrane time constant manually to 0.5 ms to recapitulate the qualitative findings of prior work."
    - about:: [[membrane time constant]]
    - note:: A tuned value, not a measurement; the same value for every neuron of the circuit.
- The eigencircuit simulations use a discrete step of 10 ms and a sampling period of 1 ms, with a rectifying nonlinearity on the activity plus input. ^c13
    - kind:: model
    - where:: Methods, "Simulations to analyse eigencircuits"; equation (4)
    - quote:: "We set the discrete time step to *T* = 10 ms, and a sampling period of *Δ* = 1 ms"
    - quote:: "*f*(·) is a nonlinearity (here rectification)"
    - about:: [[whole-brain model]], [[membrane time constant]]
    - note:: Of 5 neurons (opponent motion circuit) and 21 neurons (ellipsoid body circuit), the neurons with the highest loadings.
- In the linear estimator tests the interaction between neurons is taken to take a fixed 1 ms. ^c14
    - kind:: model
    - where:: Discussion, "Related IVs work"
    - quote:: "the timescale of interaction is known and fixed (1 ms in our simulations)"
    - about:: [[synaptic delay]], [[synaptic time constant]]
    - note:: A step of the simulation, said to be a limit of the estimator; slower effects (the paper names peptide signalling) would not be seen by it.
- The circuit simulations are driven by a step input to chosen neurons, of a hand-tuned size and lasting 150 ms: a maximum of 0.01 in the opponent motion circuit, and 0.01 to the winner and 0.006 to the others in the ellipsoid body circuit. ^c15
    - kind:: model
    - where:: Methods, "Simulations to analyse eigencircuits"
    - quote:: "In the opponent motion circuit input maximum was 0.01 and for the ellipsoid body circuit the winner neuron receiving a larger input had input of 0.01 and other neurons had 0.006."
    - quote:: "In both cases stimulation lasted 150 ms."
    - about:: [[whole-brain model]]
    - note:: Units are not given. The inputs are held on the named neurons; they are conditions of the simulation. Nothing runs at rest.
- A toy conductance model with fixed membrane time constant 10 ms and membrane resistance 1 was used to say what the linear estimate converges to. ^c16
    - kind:: model
    - where:: Extended Data Fig. 3 legend
    - quote:: "Membrane constant $\tau =10$ ms, membrane resistance $R=1$"
    - about:: [[membrane time constant]], [[input resistance]]
    - note:: Made-up values for a toy; the legend gives no source. The text says the model's parameters "are not available" for the fly ([[Pospisil 2024#^c20]]).
- In the toy conductance model the firing rate is a sigmoidal function of membrane voltage, the reversal potential of all synapses is 0 mV so that all are excitatory, and the conductances between neurons are drawn from a uniform distribution of 0.01 to 0.02. ^c17
    - kind:: model
    - where:: Extended Data Fig. 3 legend, a, b
    - quote:: "The reversal potential of all synapses is 0 mV; thus all synapses are typically excitatory."
    - quote:: "where off-diagonals were set randomly according to a uniform distribution between 0.01 and 0.02"
    - quote:: "The firing rate as a function of membrane voltage is sigmoidal."
    - about:: [[synaptic strength per contact]], [[sign of transmission]], [[whole-brain model]]
    - note:: Conductances are random and not tied to synapse counts here.
- In the conductance-based model, the strength of a connection is a matrix of postsynaptic conductances, simplified as the product of probability of release, the number of release sites of the sender and the peak conductance per vesicle, and the sign is set by the reversal potential of the receptor, which makes a synapse inhibitory, excitatory or shunting. ^c18
    - kind:: model
    - where:: Supplementary Information, "Conductance-based neural dynamics model", equation 6
    - quote:: "is the $D \times D$ matrix of post-synaptic conductance (i.e., for a unit firing rate in the pre-synaptic neuron the change in conductance in the post-synaptic site-often simplified to the product of probability of pre-synaptic release, the number of pre-synaptic NT release sites and the peak conductivity per vesicle release)"
    - quote:: "is the $D \times D$ matrix of receptor specific reversal potentials (this determines whether a synapse is inhibitory, excitatory, or shunting)"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
    - note:: Sign by the receptor (the reversal potential per pair of neurons), not by the sender's transmitter. The same model has a conduction delay per pair and a resting potential per neuron. Supplementary transcription not compared with the pages.
- In the toy conductance model, when the average voltages of neurons are similar the linear effect between neurons is close to proportional to the conductance (r² = 0.87); when the average voltages differ widely the two are not proportional. ^c19
    - kind:: model
    - where:: Extended Data Fig. 3 legend, c and d
    - quote:: "with a strong correlation ($r^2=0.87$) and slope deviating from one indicating that approximately $J\propto W$"
    - quote:: "In contrast, Jacobian and conductance matrix are not proportional to each other when average voltages vary widely."
    - about:: [[synaptic strength per contact]], [[synapse count]], [[whole-brain model]]
    - note:: The estimate (the Jacobian) is the effect of a small change in one neuron on another at the neurons' present voltages.
- The best linear account of the nonlinear dynamics is proportional to the connectome only in a narrow set of situations; differences in voltage, reversal potential, conductance and membrane time constant between neurons can all break the proportionality. ^c20
    - kind:: interpretation
    - where:: Discussion, "A broader definition of the effectome"
    - quote:: "It is in only a narrow set of situations that the best linear approximation to these nonlinear neural dynamics would be proportional to the connectome."
    - quote:: "Variation in neural voltage across neurons, synaptic reversal potentials, synaptic conductance, membrane time constants and more can all corrupt proportionality"
    - about:: [[synaptic strength per contact]], [[synapse count]], [[membrane time constant]], [[resting membrane potential]]
    - note:: Cuts against the rule that strength is the count times one weight. Derived from the toy model, not measured on the fly.
- The parameters needed to evaluate the fly's dynamics, including average voltage, membrane time constants and postsynaptic currents of the synapse types, are not available. ^c21
    - kind:: interpretation
    - where:: Discussion, "A broader definition of the effectome"
    - quote:: "the parameters needed to evaluate the Jacobian are not available (including average voltage, membrane time constants, postsynaptic currents associated with different synapse types and morphologies)"
    - about:: [[membrane time constant]], [[resting membrane potential]], [[synaptic strength per contact]], [[whole-brain model]]
    - note:: A statement of what was lacking in 2024, not a measurement.
- In the conductance model the effect of a perturbation varies with the state of the network. ^c22
    - kind:: model
    - where:: Discussion, "A broader definition of the effectome"
    - quote:: "In the conductance model, the effect of a perturbation varies with the state of the network and the Jacobian captures this notion because it varies with respect to neuronal voltage."
    - about:: [[synaptic strength per contact]], [[whole-brain model]]
- Replacing the counts with a saturating function (tanh) of them, scaled by the largest count, degraded the dominant circuits of the matrix gradually, and early circuits were quite robust to noise added to the counts and later ones less so. ^c23
    - kind:: model
    - where:: Results, "The connectome reveals dominant circuits"; Extended Data Fig. 9 legend
    - quote:: "found that in general the early eigencircuits were quite robust, and the later ones less so"
    - about:: [[synapse count]]
    - note:: Of the matrix's own structure (eigencircuits), not of a simulated fly. The supplementary section says the saturating function was chosen because effects "will eventually saturate as postsynaptic voltage nears the synaptic reversal potential" (a fact "not accounted for by classic firing rate models").
- With every connection set to its sign alone (+1, 0 or -1) the dimensionality of the matrix's dynamics was similar to that with the counts. ^c32
    - kind:: model
    - where:: Extended Data Fig. 10 legend
    - quote:: "In an extremal case, the connectome weights were set to their sign so that all entries were either +1, 0, or −1, and dimensionality was similar (cyan overlaps black)."
    - about:: [[synapse count]], [[sign of transmission]]
    - note:: Of the eigenvalue spectrum of the matrix, not of a simulated fly; whether the counts matter for activity is not tested.
- A hand-tuned conductance simulation is kept stable by choice: the authors state that they tuned it so that dynamics are stable, and that a stronger stimulation would push it into chaotic regimes. ^c24
    - kind:: model
    - where:: Supplementary Information, closing paragraph of the conductance section
    - quote:: "It is important to note that we have hand tuned the properties of these simulations such that our estimator is efficient and neural dynamics are stable."
    - quote:: "Ameliorating this by increasing the strength of stimulation would eventually push the simulation into chaotic regimes."
    - about:: [[network stability]], [[whole-brain model]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: A toy of 5 to 10 neurons, not the connectome.
- The two circuits are checked against earlier accounts only qualitatively and by simulation; the authors say the dynamical mechanisms "remain untested" and that the recovery of known sub-circuits is "a mild confirmation" of an untested assumption. ^c25
    - kind:: interpretation
    - where:: Results, "Dominant circuits are interpretable"; Discussion, "A broader definition of the effectome"
    - quote:: "Crucially, the dynamical mechanisms of the computations indicated by our simulations remain untested and require estimating the effectome between these neurons."
    - quote:: "A mild confirmation of this untested assumption is that we do in fact recover known functional sub-circuits of the fly nervous system from an eigendecomposition of the connectome (Fig. 4)."
    - about:: [[whole-brain model]]
- The eigenvalues of the signed-count matrix decay slowly: the 1,000th has about a tenth of the magnitude of the largest. ^c26
    - kind:: model
    - where:: Results, "Global dynamics of putative effectome"; Fig. 3a
    - quote:: "the 1,000th eigenvalue has approximately 1/10 of the magnitude of the largest (Fig. 3a)"
    - about:: [[whole-brain model]], [[network stability]]
    - note:: A property of the scaled matrix; no unit.
- The first eigenvector of the matrix, the one with the largest eigenvalue, is a set of mutually inhibiting neurons (VCH, DCH, LPi15 and Am1 of the lobula plate) with a negative real eigenvalue: the linear dynamics alternate in sign at each step, and with rectified activity the neurons inactivate rapidly after activation. ^c27
    - kind:: model
    - where:: Results, "Dominant circuits are interpretable"
    - quote:: "The associated real eigenvalue was negative: thus, for linear dynamics we expect rapid oscillation, but in the more realistic case where activity is thresholded (see Methods, ‘Simulations to analyse eigencircuits’), these neurons will inactivate rapidly following activation (Fig. 4c)."
    - quote:: "All putative effects between these neurons are inhibitory, but there is a complex mix of mutual and directed inhibition"
    - about:: [[network stability]], [[sign of transmission]], [[tonic inhibition]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: The dominant mode of the matrix is mutual inhibition, and what keeps a linear model of it from oscillating is a rectification added to the model.
- Eigenvector 45 is the mutually inhibiting set of GABAergic R4d ring neurons of the ellipsoid body (99% of its synapses there), with complete mutual inhibition; with uniform drive and one neuron given more, only that neuron stays active in the simulation. ^c28
    - kind:: model
    - where:: Results, "Dominant circuits are interpretable"; Fig. 4g–k
    - quote:: "We found that eigenvector 45 contained high loadings for GABAergic (γ-aminobutyric acid-producing) R4d ring neurons in the ellipsoid body (Fig. 4g)."
    - quote:: "the synaptic weight matrix revealed complete mutual inhibition between R4d ring neurons"
    - quote:: "We found that the neuron with a stronger input indeed had a robust sustained response, whereas the other neurons’ responses quickly decayed near to baseline (Fig. 4k)."
    - about:: [[tonic inhibition]], [[GABA]], [[sign of transmission]]
    - note:: The simulation has no resting activity; the winner-take-all is of a transient input, held for 150 ms.
- In the opponent motion circuit, simulated drive of VCH and DCH from one side kept them active, and the same drive to both sides suppressed them. ^c29
    - kind:: model
    - where:: Results, "Dominant circuits are interpretable"; Fig. 4f
    - quote:: "When provided with contralateral BTF input only, we observe that VCH and DCH activity remained high throughout the stimulation period"
    - quote:: "Conversely, bilateral BTF stimulation resulted in suppression of VCH and DCH."
    - about:: [[whole-brain model]]
    - note:: Which neurons were driven was taken from prior literature ([[Pospisil 2024#^c15]]).
- Identifying biophysically realistic models of neural dynamics from the connectome and measured activity is stated to be outside what was done. ^c30
    - kind:: interpretation
    - where:: Discussion, "A broader definition of the effectome"
    - quote:: "It is beyond the scope of this work to identify biophysically realistic models of neural dynamics from the connectome and measured neural activity."
    - about:: [[whole-brain model]], [[network stability]]
    - note:: The simulated eigencircuits are of 5 and 21 neurons; no whole-brain run of the scaled matrix is reported.
- The analysis that gives the high dimension of the dynamics assumes private white-noise input to each neuron, which the authors say may correspond to a resting state with each neuron firing stochastically at a similar rate. ^c31
    - kind:: interpretation
    - where:: Results, "Global dynamics of putative effectome"
    - quote:: "This analysis implicitly assumes private white noise inputs to each neuron where all eigenvectors are equally likely to be driven—intuitively, this may correspond to a resting state with each neuron stochastically firing at a similar rate."
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]], [[whole-brain model]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Not a measurement. It is an assumption of what a resting brain is, and unlike a model with silence at rest.

## Leads

- Whole-brain imaging in the fly (ref. 12, Pacheco et al. 2021, Nat. Neurosci. 24, 93–104, auditory activity throughout the central brain; ref. 13, Brezovec et al. 2024, Curr. Biol. 34, 710–726, neural dynamics of locomotion across the brain), cited for what whole-brain activity looks like.
- "the emerging observation that the bulk of variation in global brain dynamics is unrelated to stimuli or behaviour" (refs 38–40: Stringer et al. 2019, Science 364, 255; Russo et al. 2018, Neuron 97, 953; Kobak et al. 2016, eLife 5, e10989), cited for it holding in the fly or not; on [[ongoing brain activity]].
- "The membrane time constant is often faster in sensory systems but depends on the voltage of the neuron" (ref. 42: Koch 2004, Biophysics of Computation).
- Neurotransmitter prediction from EM images (ref. 11: Eckstein et al. 2024, Cell 187, 2574–2594), the source of the signs used.
- Network statistics of the connectome (ref. 10: Lin et al. 2024, Nature, 10.1038/s41586-024-07968-y), cited for about 0.01% of neuron pairs forming a synaptic contact and for the five-synapse threshold.
- Mutual inhibition among ring neurons (refs 23 and 24: Turner-Evans et al. 2020, Neuron 108, 145; Hulse et al. 2021, eLife 10, e66039), for winner-take-all in the ellipsoid body.
- Constrained whole-brain and visual-system models (refs 31, 32: Mi et al. 2021; Lappalainen et al. 2023, Nature 10.1038/s41586-024-07939-3), for models with parameters fitted to activity.
- Supplementary Information sections not read for this matter: "Experimental approach" (voltage imaging, sparse expression), "IV estimator additional simulations" and "Additional connectome analyses" (read only where they touch the signs and counts; not fully).
- The Peer Review File and the Reporting Summary were not fetched.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-024-07982-0
- Directory: paper/
    - `PMC11446844.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC11446844.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. Its 53 formulas (11 displayed) are LaTeX written from the XML's MathML; subscripts and superscripts of the running text are kept as `<sub>` and `<sup>`; citation numbers are in square brackets. No pictures.
    - `the-fly-connectome-reveals-a-path-to-the-effectome.pdf`: the journal's PDF (24 pages, Extended Data included), fetched from https://www.nature.com/articles/s41586-024-07982-0.pdf. For the figures. Of 375 sentences of the transcription (60 letters or more, no formula), 362 are in the PDF's text letter for letter.

### Supplementary

- Page: https://www.nature.com/articles/s41586-024-07982-0
- Directory: data/supplementary/
    - `41586_2024_7982_MOESM1_ESM.pdf`: Supplementary Information (13 pages; five sections: the graphical model of the estimator, the experimental approach, the estimator under nonlinear dynamics, further simulations, further analyses of the connectome), with a transcription beside it made with `uv run transcribe pdf`. This PDF was made by LaTeX and its text gives the ligature ff as an arrow and a multiplication sign as another: 64 "ff", one "ffl", four "×" and one "≈" were put back. **Its eight numbered formulas were typed by hand from pictures of pages 3, 7 and 8 on 2026-11-17** (the converter had left nine placeholders; the ninth stood for a sentence of inline maths, which was typed too), and so was the inline maths of the paragraphs on those pages and the simple symbols elsewhere ($X_t$, $\mathbf{W}_0$): 51 inline spans. Each displayed formula has a comment line saying so and its number as a tag. A LaTeX parser reads all of them; each was read against the page once. One subscript is by rule and not read at magnification: the entry of the conductance matrix written $\mathbf{W}_{0_{i,j}}$.
- Not fetched: the Reporting Summary and the Peer Review File.

### Repo

- Link: https://github.com/dp4846/conn2eff
- Commit: 9781b03cdbadaa4e1fc95e49fb945669d75d082f (2024-10-02)
- Directory: repo/conn2eff/ (344 kB)
- The paper's code. The repository states no licence. The paper says the loadings of all eigencircuits are here; the repository as cloned holds code only, so they are made by running it (not run).

### Existing data the paper used

- FlyWire, through Codex: https://codex.flywire.ai/api/download

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7982_MOESM1_ESM.pdf` → `41586_2024_7982_MOESM1_ESM.md` beside it: 38,440 characters.
