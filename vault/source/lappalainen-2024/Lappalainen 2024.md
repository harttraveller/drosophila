---
kind: source
key: lappalainen-2024
title: "Connectome-constrained networks predict neural activity across the fly visual system"
authors: Lappalainen JK, Tschopp FD, Prakhya S, McGill M, Nern A, Shinomiya K, Takemura S, Gruntman E, Macke JH, Turaga SC
year: 2024
journal: Nature
doi: 10.1038/s41586-024-07939-3
stage: partial
text: paper/PMC11525180.md, data/supplementary/41586_2024_7939_MOESM1_ESM.md
conditions: A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.
read: 2026-11-20, for the model's footing. The Main text, the Methods and the Extended Data legends of the transcription, and Supplementary Notes 2 and 3 and Supplementary Fig. 2 and 3 of the supplementary information; not the figures themselves and not the 478-page catalogue of predictions. From the publisher's XML (the supplementary text from a PDF, quoted as printed and not looked at on the page).
---
A recurrent network of the fly's optic-lobe motion pathways, with the connectivity taken from electron-microscopy reconstructions and the rest left free. Each neuron is a passive, non-spiking point neuron with a type-wide time constant and resting potential; a connection is its synapse count times one trained scale factor per cell-type pair, with a sign from the transmitter. The free parameters were trained so that the network computes optic flow, and the resulting responses were compared with published recordings, cell type by cell type.

## Conditions

- Not an experiment on animals. The data it was built on: the electron-microscopy sets FIB-25 (seven medulla columns) and FIB-19 (the whole optic lobe) from the FlyEM project, 1,801 neurons in all, of which about 830 had a hand-annotated column; the sex, age and strain of the flies are not stated in the text read.
- Model: 45,669 neurons and 1,513,231 connections, 64 cell types on a lattice of 721 columns; 734 free parameters ([[Lappalainen 2024#^c22]]). No spikes; one electrical compartment per neuron except CT1, split into two cell types.
- Input: greyscale frames of the Sintel film added to the voltage of the photoreceptor types R1 to R8; zero external input to every other type ([[Lappalainen 2024#^c04]]). Training steps of 20 ms; flash and edge tests at 5 ms.
- Units: voltages and currents are in arbitrary units ([[Lappalainen 2024#^c21]]); the time constants are in ms.
- Ensemble: 50 models trained from the same start; the ten with the lowest task error are the ones mostly analysed.
- Checked against: the preferred contrast (ON or OFF) of 32 cell types, direction selectivity of T4 and T5 and their inputs, spatial and temporal receptive fields, from 26 earlier studies (the list is in the supplementary files).
- Nothing in it is about a resting brain, spontaneous activity, or the whole brain; the vault's subject `whole-brain model` is used as the nearest.

## Claims

- Every neuron is a passive, leaky, linear, non-spiking cell; the choice is made because many neurons in the early visual system do not spike. ^c01
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "We used passive leaky linear non-spiking voltage dynamics to model the time-varying activity of single neurons, as many neurons in the early visual system are non-spiking."
    - about:: [[graded transmission]], [[spike threshold]], [[whole-brain model]]
    - note:: The model has no spike threshold and no refractory period, by this choice; it is for the optic lobe, where the authors say many neurons do not spike.
- A neuron is one electrical compartment, on the ground that a single compartment was found a good approximation for the small neurons of the optic lobe. ^c02
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "We modelled neurons with a single electrical compartment, as this has previously been shown to be a good approximation given the small size of many neurons in the optic lobe"
    - about:: [[whole-brain model]]
- The one large cell, CT1, was split into two cell types (CT1(Lo1) and CT1(M10)) because a multi-compartment model joined by bidirectional electrical synapses often oscillated in earlier modelling attempts, and because its terminals act as independent units. ^c03
    - kind:: model
    - where:: Supplementary Note 2, "Non-columnar single CT1 cell model"
    - quote:: "Because a multi-compartment model with bidirectional electrical synapses resulted often in oscillatory dynamics in earlier modeling attempts and because CT1 terminals were found to act as functionally independent units"
    - about:: [[electrical synapses]], [[network stability]]
    - note:: The Main text says instead that CT1 "was modelled with one compartment per column in the medulla and lobula"; the supplementary note is the more exact account. What the earlier attempts were is not given.
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Each neuron's voltage follows a first-order equation: the time constant times the rate of change of voltage equals minus the voltage plus the summed synaptic input, plus a resting potential, plus an external input. The authors call it mathematically equivalent to common firing-rate models. ^c04
    - kind:: model
    - where:: Methods, "Neuronal dynamics", equation (1)
    - quote:: "using threshold-linear dynamics, mathematically equivalent to commonly used formulations of firing-rate models"
    - quote:: "Dynamic visual stimuli were delivered as external input currents *e*<sub>*i*</sub> to the photoreceptor (R1–R8), for all other cell types, *e*<sub>*i*</sub> = 0."
    - about:: [[membrane time constant]], [[resting membrane potential]], [[whole-brain model]]
    - note:: Only the photoreceptors are driven. Nothing else receives any input, so a neuron with no presynaptic drive sits at its resting potential.
- All neurons of one cell type share one time constant and one resting potential. ^c05
    - kind:: model
    - where:: Methods, "Neuronal dynamics"; Main, "DMN of the fly visual system"
    - quote:: "Neurons of the same cell type share time constants, $\tau_{t_i}$, and resting potentials, $V_{t_i}^{\text{rest}}$."
    - quote:: "We assumed that neurons of the same cell type shared the same neuron time constant and resting membrane potential."
    - about:: [[membrane time constant]], [[resting membrane potential]]
    - note:: The constants differ between cell types and are trained; the model of this project gives every neuron the same ones.
- Synaptic release is graded, a threshold-linear function of the presynaptic voltage, standing for voltage-gated transmitter release between non-spiking neurons. ^c06
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "We modelled the graded-release chemical synapses between non-spiking neurons with a threshold-linear function to approximate the nonlinear voltage-gated release of neurotransmitters."
    - about:: [[graded transmission]]
- Synaptic release is instantaneous: the model has no synaptic time course and no synaptic delay. ^c07
    - kind:: model
    - where:: Methods, "Neuronal dynamics", equation (2)
    - quote:: "In our model, instantaneous graded synaptic release from presynaptic neuron"
    - about:: [[synaptic time constant]], [[synaptic delay]]
    - note:: All delay and smoothing comes from the neuron time constants of [[Lappalainen 2024#^c05]].
- A connection's weight is proportional to its number of synapses, times a scale factor that stands for the strength of one synapse. ^c08
    - kind:: model
    - where:: Main, "DMN of the fly visual system"; Methods, "Neuronal dynamics", equation (2)
    - quote:: "We modelled synaptic weights as proportional to the discrete number of synapses as reported in the connectome"
    - quote:: "with a scale factor representing the strength of a unitary synapse."
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The scale factor and the sign are the same for every pair of neurons with the same presynaptic and postsynaptic cell types, so the strength of one synapse varies between cell-type pairs but not within one. ^c09
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "The unitary synapse scale factor and the sign of each synapse was the same for all pairs of neurons with the same pre- and postsynaptic cell type."
    - quote:: "could be stronger or weaker than five synapses between neurons of a different cell-type pair"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: This is the assumption that strength is count times one weight, with the weight free for each cell-type pair; this project uses one weight for all.
- Five synapses from an Mi1 neuron to a T4 neuron are assumed to be exactly half as strong as ten synapses between another pair of the same two types. ^c10
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "a connection of five synapses from an Mi1 (medulla intrinsic) neuron to a T4 (T-shaped) neuron is assumed to be exactly half as strong as ten synapses between another pair of neurons of the same presynaptic and postsynaptic cell types"
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The sign of each cell-type connection was set from the transmitter and the receptors the receiving cell is known to express. ^c11
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "The sign of each cell-type connection was determined by neurotransmitter and receptor expression profiling"
    - about:: [[sign of transmission]], [[glutamate receptors]]
- The sign rule: the output of histaminergic, GABAergic and glutamatergic neurons is hyperpolarizing and the output of cholinergic neurons is depolarizing. ^c12
    - kind:: model
    - where:: Methods, "Construction of spatially invariant connectome from local reconstructions"
    - quote:: "we assigned the output of histaminergic, GABAergic and glutamatergic neurons as hyperpolarizing and the output of cholinergic neurons as depolarizing."
    - about:: [[sign of transmission]], [[glutamate]], [[GABA]], [[histamine]], [[acetylcholine]], [[glutamate receptors]]
    - note:: Glutamate is treated as inhibitory throughout the optic lobe by this rule; the passage gives no measurement of glutamate receptors for it, only the transcriptomic reference for the transmitters. Whether it was adjusted for glutamate cell types is in "a few cases" the text does not name.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- The signs were mostly predicted from the transmitter markers of the cell types, mainly from cell-type-specific transcriptomic data; for some types, in a minority, no data existed and a plausible transmitter was guessed. ^c13
    - kind:: model
    - where:: Methods, "Construction of spatially invariant connectome from local reconstructions"
    - quote:: "Synaptic signs for most cell types were predicted on the basis of known expression of neurotransmitter markers"
    - quote:: "For a minority of cell types included in the model, no experimental data on transmitter phenotypes were available. For these neurons, we used guesses of plausible transmitter phenotypes."
    - about:: [[sign of transmission]]
- In a few cases the predicted sign was changed on the basis of known patterns of neurotransmitter receptor expression. ^c14
    - kind:: model
    - where:: Methods, "Construction of spatially invariant connectome from local reconstructions"
    - quote:: "In a few cases, we further modified these predictions on the basis of distinct known patterns of neurotransmitter receptor expression"
    - about:: [[sign of transmission]], [[glutamate receptors]]
- R8 photoreceptors are predicted to release both acetylcholine and histamine; their output is made depolarizing or hyperpolarizing according to whether the target cell type is known to express the histamine receptor gene ort, which encodes a histamine-gated chloride channel. ^c15
    - kind:: model
    - where:: Methods, "Construction of spatially invariant connectome from local reconstructions"
    - quote:: "output from R8 photoreceptor neurons, predicted to release both acetylcholine and histamine, was treated as hyperpolarizing or depolarizing, respectively, depending on whether a target cell type is known to express the histamine receptor gene *ort* (which encodes a histamine-gated chloride channel)"
    - about:: [[cotransmission]], [[sign of transmission]], [[histamine]], [[acetylcholine]]
    - note:: The only case the text gives of a cotransmitting type; the sign is chosen by the receiving cell's receptor and not by the sender alone.
- Synapse counts and signs were held fixed during training; the scale factor was trained and kept non-negative. ^c16
    - kind:: model
    - where:: Methods, "Neuronal dynamics"
    - quote:: "were kept fixed. The scaling factor was clamped during training to remain non-negative."
    - about:: [[synapse count]], [[sign of transmission]], [[synaptic strength per contact]]
- The scale factor of each cell-type pair starts at 0.01 divided by the average synapse count of that pair's filter. ^c17
    - kind:: model
    - where:: Methods, "Neuronal dynamics"
    - quote:: "The synapse model entails a trainable non-negative scaling factor per filter that is initialized as"
    - quote:: "with the denominator describing the average synapse count of the filter."
    - about:: [[synaptic strength per contact]]
    - note:: In the arbitrary units of the model; the numerator is 0.01 (equation printed in the Methods). The trained values are in Supplementary Fig. 3c, a figure whose numbers are not in the text.
- Resting potentials start as draws from a Gaussian with mean 0.5 and variance 0.05, in arbitrary units. ^c18
    - kind:: model
    - where:: Methods, "Neuronal dynamics"
    - quote:: "with mean $\mu_{V^{\text{rest}}}=0.5$ (a.u.) and variance $\sigma_{V^{\text{rest}}}^2=0.05$ (a.u.)"
    - about:: [[resting membrane potential]]
    - note:: Not millivolts. A resting potential here is the offset at which the unit has a given activity, not a membrane voltage.
- Time constants start at 50 ms, and all 50 models start from the same parameter values. ^c19
    - kind:: model
    - where:: Methods, "Neuronal dynamics"
    - quote:: "The time constants were initialized at $\tau_{t_i}=50\;\mathrm{ms}$."
    - quote:: "The 50 task-optimized DMNs were initialized with the same parameter values."
    - about:: [[membrane time constant]]
    - note:: The trained values are shown only in Supplementary Fig. 3b; none is given in the text.
- During training a time constant is kept at or above the integration step, so that the Euler integration stays valid. ^c20
    - kind:: model
    - where:: Methods, "Neuronal dynamics"
    - quote:: "we clamped the time constants as $\tau_i=\max \left(\tau_i,\Delta t\right)$, so that they remain above the integration time step *Δt* at all times."
    - about:: [[membrane time constant]], [[network stability]]
- Voltages and currents of the model are in arbitrary units. ^c21
    - kind:: model
    - where:: Methods, "Normalization of model neural activity for averaging across models in a cluster"
    - quote:: "Threshold-linear networks have arbitrary units for the voltages and currents."
    - about:: [[whole-brain model]]
    - note:: So the model's voltages cannot be read as millivolts nor its activity as spikes per second.
- Only two constants per cell type and one scale factor per type-to-type connection are free, which reduces 45,669 neurons and 1,513,231 connections to 734 free parameters. ^c22
    - kind:: model
    - where:: Main, "DMN of the fly visual system"; Methods, "Neuronal dynamics"
    - quote:: "The only free parameters in our model are the single-neuron time constants and resting membrane potentials (two parameters per cell type), and the unitary synapse strengths (one parameter per type-to-type connection)."
    - quote:: "65 resting potentials, 65 membrane time constants, 604 scaling factors; and connectome-determined parameters: 604 signs and 2,355 synapse counts."
    - about:: [[whole-brain model]], [[synaptic strength per contact]]
    - note:: The Main text counts 64 cell types and the Methods 65, counting CT1 twice.
- The synapse count between two neurons is taken to be the same for all pairs with the same presynaptic and postsynaptic type and the same offset on the lattice, because the circuit is tiled periodically. ^c23
    - kind:: model
    - where:: Main, "DMN of the fly visual system"
    - quote:: "By this assumption of translation invariance due to periodic tiling, the synapse count between each pair of neurons was the same across all pairs of neurons with the same presynaptic and postsynaptic cell type and relative location in retinotopic space."
    - about:: [[synapse count]]
    - note:: Differences between individual neurons, sides or animals are not modelled; no measure of them is given in the text read.
- Half of the type-to-type connections in the derived connectome have fewer than 1.6 synapses and half have 1.6 up to hundreds. ^c24
    - kind:: anatomy
    - where:: Supplementary Fig. 2c, legend
    - quote:: "Half of the connections are characterized by less than 1.6 synapses while the other half are characterized by 1.6 up to hundreds of synapses."
    - about:: [[synapse count]]
    - note:: A median over the filters' average synapse counts, as the legend reads; not per neuron pair. The text of this supplement came from a PDF and was not looked at on the page.
- Resting potentials were additionally trained, for 150,000 iterations, with a penalty on the time-averaged response of the central cell of every type, so as to give configurations with activity that is neither zero nor exploding in any neuron. ^c25
    - kind:: model
    - where:: Methods, "Model training"
    - quote:: "to encourage configurations of resting potentials that lead to non-zero and non-exploding activity in all neurons in the network."
    - about:: [[network stability]], [[resting membrane potential]], [[whole-brain model]]
    - note:: The authors needed an explicit term to keep activity from falling to zero or running away. The text reports no network that ran away or went silent without it, and does not say how often.
    - bears-on:: [[Q014 cause of runaway|Q014]]
- The penalty has weight 1 below the target mean activity and 0.01 above it, with overall weight 0.1 and a target of 5 in arbitrary units. ^c26
    - kind:: model
    - where:: Methods, "Model training"
    - quote:: "We weighted these terms independently with *γ* *=* 1, encouraging activity greater than *a*, and *δ* *=* 0.01, encouraging activity less than *a*."
    - quote:: "We chose $\lambda_V=0.1$ and *a* *=* 5 in arbitrary units."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- At the start of each training epoch the network is set to a steady state after 500 ms of grey screen, and flash and edge tests also begin from a steady state after grey. ^c27
    - kind:: model
    - where:: Methods, "Model training"; "Circular flash stimuli"
    - quote:: "we computed an initial state of the network’s voltages after 500 ms of grey stimulus presentation to initialize the network at a steady state for each minibatch during that epoch"
    - quote:: "The networks were initialized at an approximate steady state after 1 s of grey-screen stimulation."
    - about:: [[ongoing brain activity]], [[whole-brain model]]
    - note:: The model has a resting steady state under constant grey input and no activity of its own; what that state looks like is not reported in the text read.
- The voltage handed to the decoder is rectified, so that the network does not use negative values to carry information. ^c28
    - kind:: model
    - where:: Methods, "Model training"
    - quote:: "For decoding, the voltage was rectified to avoid the network finding biologically implausible solutions by encoding in negative dynamic ranges."
    - about:: [[graded transmission]], [[whole-brain model]]
- No integration step smaller than 20 ms gave better task performance or more realistic tuning. ^c29
    - kind:: model
    - where:: Methods, "Model training"
    - quote:: "We did not find that an integration time step smaller than 20 ms (that is, a frame rate of 50 Hz after resampling) yielded qualitatively superior task performance or more realistic tuning predictions."
    - about:: [[whole-brain model]], [[membrane time constant]]
- The median ensemble predicts the correct ON or OFF preference for all 32 cell types whose preference is known, and the best-performing single model gets 30 of the 32. ^c30
    - kind:: model
    - where:: Main, "DMN ensemble predicts known activity"
    - quote:: "the median flash response index (FRI) across the ensemble predicts the correct ON- and OFF-preferred contrast selectivity for all 32 cell types for which contrast selectivity has been experimentally established"
    - quote:: "which correctly predicts the preferred contrast of 30 of 32 cells"
    - about:: [[whole-brain model]], [[sign of transmission]]
    - note:: Compared with published recordings from 26 studies; the model's output is in arbitrary units, so only the sign of the preference is tested.
- The ensemble predicts that T4 cells are ON-motion selective and T5 cells OFF-motion selective, and no motion tuning in the inputs to T4 and T5. ^c31
    - kind:: model
    - where:: Main, "DMN ensemble predicts known activity"
    - quote:: "the ensemble of models correctly predicts that T4 neurons are ON-motion selective, and T5 neurons are OFF-motion selective"
    - quote:: "The ensemble also correctly predicts the lack of motion tuning in the input neurons to T4 and T5 motion detector neurons"
    - about:: [[whole-brain model]]
- The model gets the response of one cell type wrong: Tm4 is predicted to depolarize in the single-ommatidium flash test, which the authors call incorrect; the temporal response of every other tested cell type was correct. ^c32
    - kind:: model
    - where:: Main, "Predicted mechanism of T4 and T5 tuning"
    - quote:: "The temporal response properties are correctly predicted for all except the Tm4 cell in this model"
    - quote:: "Tm4 is incorrectly predicted to depolarize."
    - about:: [[whole-brain model]], [[sign of transmission]]
    - note:: The text does not say why; the sign of Tm4's connections was set by the transmitter rule of [[Lappalainen 2024#^c12]].
- Models with random cell and synapse parameters but the full connectome predict preferred contrast well and direction selectivity poorly. ^c33
    - kind:: model
    - where:: Main, "Connectome and task are both necessary"
    - quote:: "This ensemble yielded accurate predictions of preferred contrast, but poor predictions of direction selectivity and preferred direction."
    - about:: [[whole-brain model]], [[sign of transmission]]
- Accurate preferred contrast needs the connection signs to be known; with the signs given it does not need the synapse counts or strengths to be known. ^c34
    - kind:: model
    - where:: Main, "Connectome and task are both necessary"; Extended Data Fig. 2
    - quote:: "accurate predictions of contrast preference (FRI) were possible as long as measurements of the connection-signs were available"
    - about:: [[sign of transmission]], [[synapse count]]
    - note:: The sign is carried by the connectivity pattern and the signs; the parameters left to training in the other ensembles are listed in the Methods.
- Direction selectivity (not the preferred direction) was predicted from cell connectivity alone, without synapse counts. ^c35
    - kind:: model
    - where:: Main, "Connectome and task are both necessary"
    - quote:: "accurate predictions of the direction selectivity—but not preferred direction—could be achieved with measurements of cell connectivity, without the need for synapse count measurements"
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: Cuts against the claim that counts are what matter, for this circuit and this measure.
- Merging all 37 excitatory, 22 inhibitory and 4 mixed cell types into three types, with shared time constants, resting potentials and unitary synapse strengths, gave predictions as poor as those of random parameters. ^c36
    - kind:: model
    - where:: Main, "Connectome and task are both necessary"; Extended Data Fig. 2
    - quote:: "grouping all 37 excitatory cell types into a single E-type, 22 inhibitory cell types into a single I-type, and 4 mixed cell types into a single mixed type, led to poor performance on par with the random DMN."
    - about:: [[whole-brain model]], [[membrane time constant]], [[resting membrane potential]]
    - note:: The same constants for every neuron of a sign class do not do; cell-type-specific constants matter for this task. Grouping the four T4 and the four T5 subtypes into one type each made no difference.
- Models with a lower task error predict direction selectivity better. ^c37
    - kind:: model
    - where:: Main, "Connectome and task are both necessary"
    - quote:: "models with higher task performance predict the direction selectivity index of T4 and T5 cells and their inputs better"
    - about:: [[whole-brain model]]
    - note:: The Main text gives r = 0.60; the Extended Data legend prints r=-0.60, with a lower task error being the better.
- The ensemble of 50 trained models found a variety of parameter configurations, and for many cell types their predicted responses fall into clusters (for T4c, three: two direction-selective with opposite preferences and one not tuned). ^c38
    - kind:: model
    - where:: Main, "DMN ensemble predicts known activity"; "Predictions cluster across DMN ensemble"
    - quote:: "The ensemble of models found a variety of parameter configurations"
    - quote:: "For many cell types, we found that models predict strongly clustered neural responses"
    - about:: [[whole-brain model]]
    - note:: Connectome and task do not fix the parameters uniquely.
- In synthetic networks, when only which neurons connect is known, the median correlation with the true network falls from 0.85 at 10% connectivity to 0.38 at 80%; when a noisy estimate of connection strength is also known, it is above 0.9 at all connectivities. ^c39
    - kind:: model
    - where:: Main, "Sparsity leads to accurate predictions"; Fig. 5
    - quote:: "median Pearson correlations of 0.85 for 10% connectivity versus 0.38 for 80% connectivity"
    - quote:: "(median Pearson correlation of &gt;0.9 across all connectivities)"
    - about:: [[synapse count]], [[synaptic strength per contact]]
    - note:: Feedforward networks classifying handwritten digits, 25 pairs per level; not the fly. The strength estimate had multiplicative noise of up to 50% (Methods).
- Synapse counts give relative strengths between pairs of neurons of the same cell-type pair but not absolute strengths, so the fly model falls between the two synthetic cases. ^c40
    - kind:: interpretation
    - where:: Fig. 5 legend; Main, "Sparsity leads to accurate predictions"
    - quote:: "as measured synapse counts inform relative connection strengths between pairs of neurons for the same pair of cell types, but not absolute connection strength."
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The model cannot account for electrical synapses, nonlinear chemical synapses or neuromodulation. ^c41
    - kind:: interpretation
    - where:: Discussion
    - quote:: "Our reductionist model cannot, for example, account for the role played in this circuit by electrical synapses<sup>[46]</sup>, nonlinear chemical synapses<sup>[47]</sup> and neuromodulation<sup>[48]</sup>."
    - about:: [[electrical synapses]], [[short-term plasticity]], [[whole-brain model]]
    - note:: What is omitted is also what the project's model omits; plasticity and adaptation are named by the authors only as future additions.

## Leads

- Gruntman et al. (reference 27 of this article): voltage and current recordings of T4 neurons, used to check the model's mechanism, and the source for the single-compartment approximation. To be read there for membrane properties of optic-lobe neurons.
- Reference 30 of the article (not named in the passages read): the transcriptomic data of the fly optic lobe's neurotransmitters and receptors, from which the signs were taken ("cell-type-specific transcriptomics data from ref. 30"). To be read there for what decides the sign of glutamate and cholinergic cells.
- Meier and Borst, "Extreme Compartmentalization in a Drosophila Amacrine Cell", Current Biology 29, 1545-1550.e2 (2019) (reference 96 of the supplement): the evidence that CT1 terminals act as independent units.
- Reference 28 of the article (CT1 as highly electrotonically compartmentalized).
- Supplementary Fig. 3 (resting potentials, time constants and scale factors learned by the best and worst 20% of models) is a figure; its values are not in the text read, and are in the supplementary data (the 478-page predictions file) and in the pretrained models of this source's `data/`.
- The catalogue of predictions for all 64 cell types (`Lappalainen_et_al_all_cell_type_neural_activity_predictions.md`) and the table of 26 reference studies were not read.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41586-024-07939-3
- Fetched from: https://www.nature.com/articles/s41586-024-07939-3.pdf (the journal's own PDF, open access; 26 pages, the Extended Data figures included)
- Directory: paper/
- The transcription was made with the standard pipeline (the PDF has a text layer). Nine hyphenated terms that lost their hyphen at a line end were put back from the PDF's own text. Every number of two or more characters in it is in the PDF's text.
- The 21 displayed equations of the Methods were typed by hand from the pages of the PDF on 2026-11-17, and so were 49 pieces of inline maths that the PDF's text gives out of order (subscripts after their symbols, as in "Nt t ΔuΔv i j"). They are written as printed and each displayed one has a comment line saying so. A LaTeX parser reads all of them; they were not rendered and compared as pictures. A first attempt with docling's `--enrich-formula` (12 minutes) gave equations of the right shape with wrong symbols and is not what is in the file.
- `PMC11525180.xml` and `PMC11525180.md`, added 2026-11-17: the publisher's full text as JATS XML from Europe PMC (open access, CC BY) and the transcription made from it with `uv run transcribe jats`, with all 121 formulas (21 displayed) as LaTeX from the publisher's MathML. **It is now the transcription to read for the maths.** The 21 equations typed by hand were compared with it one by one: after spacing, font commands and the order of sub- and superscripts are set aside, all 21 are the same.

### Repo

- Link: https://github.com/TuragaLab/flyvis
- Commit: 0a69fa2fc8e1bfe1d837d722c252ab5f5d6fcbfa (2026-10-13)
- Directory: repo/flyvis/ (226 MB)
- Licence: MIT.
- The paper's data and code statements both point here: "Data, trained models and interactive notebooks are available at" this repository.

### Data

#### Supplementary files (the journal's)

- Page: https://www.nature.com/articles/s41586-024-07939-3#Sec43
- Directory: data/supplementary/
    - `41586_2024_7939_MOESM1_ESM.pdf`: Supplementary Information (17 pages).
    - `41586_2024_7939_MOESM3_ESM.zip`: Supplementary Data, unpacked beside it in `2023-03-04080C-Supplementary Data/`: the authors' guide to the files (`.docx`), the cell-type connectivity (`.xlsx`), the connectome's average filters (`.json`), the references for filters and signs (`.xlsx`), the references for neural activity (`.xlsx`, `.bib`), the single-neuron connectivity over 91 columns (`.parquet`), and the predictions of activity for every cell type (`.pdf`, 28 MB).
- Not fetched: the Reporting Summary (`MOESM2`) and the Peer Review File (`MOESM4`); neither is needed for the review.

#### Pretrained models

- Link: https://drive.google.com/drive/folders/15_8gPaVVJV6wGAspwkrdN8r-2NxMY4Kj (a Google Drive folder; the repository does not hold the models, its command `flyvis download-pretrained` takes them from here)
- Fetched by the user in a browser, 2026-11-17, and unpacked. Both zips have the sha256 the repository's `flyvis_cli/download_pretrained_models.py` gives (that file was read, not run), and the unpacked folders hold the same file names and sizes as the zips.
    - `results_pretrained_models.zip`, sha256 `71c78d4070556a536b13b23ee3139cd2788aa2a9d07d430a223b4edead281db1`
        - Directory: data/results_pretrained_models/flow/0000/ (50 models, `000` to `049`: for each a `_meta.yaml`, two `.h5` files and two checkpoints; 250 files, 5.3 MB)
    - `results_umap_and_clustering.zip`, sha256 `6300ec1e678cde4d95300ac88e697b75fda32f6404ebe9a50f71e9f653aa9b19`
        - Directory: data/results_umap_and_clustering/flow/0000/umap_and_clustering/ (65 `.pickle` files, one per cell type)
- Inside the zips the top folder is `results/`; here it is named after the zip.
- The checkpoints and the `.pickle` files are not to be opened with `torch.load` or `pickle.load` as they are: both run code from the file. Read them with a loader that does not (`weights_only`), or a plain parser.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/2023-03-04080C-Supplementary Data/Lappalainen_et_al_SI_Data guide.docx` → `Lappalainen_et_al_SI_Data guide.md` beside it: 2,628 characters.
- `data/supplementary/2023-03-04080C-Supplementary Data/Lappalainen_et_al_all_cell_type_neural_activity_predictions.pdf` → `Lappalainen_et_al_all_cell_type_neural_activity_predictions.md` beside it: 631,396 characters from 478 pages; pages with almost no text: 478.
- `data/supplementary/41586_2024_7939_MOESM1_ESM.pdf` → `41586_2024_7939_MOESM1_ESM.md` beside it: 30,756 characters from 17 pages. Compared with the pages: 2026-11-18. Pages 2, 3, 8 to 15 and 17 of 17, by a helper: 8 formulas written in (two had come out as blocks of code); 41 line numbers of the manuscript, which the converter had run into the sentences of pages 15 and 17, taken out, and six words they had split joined. Tables 1 and 2 right. Not compared: the cover, the figures of pages 4 to 7, page 16. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
