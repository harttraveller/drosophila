---
kind: source
key: beiran-2025
title: "Prediction of neural activity in connectome-constrained recurrent networks"
authors: Beiran M, Litwin-Kumar A
year: 2025
journal: Nature Neuroscience 28(12):2561-2574
doi: 10.1038/s41593-025-02080-4
stage: partial
text: paper/prediction-of-neural-activity-in-connectome-constrained-recurrent-networks.md
conditions: A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.
read: 2026-11-20, for the model's footing; the Results, Discussion, Methods (network models, teacher RNNs and training parameters, statistics) and the Extended Data legends, from a PDF (the authors' manuscript as PMC holds it), numbers looked at on the page (pages 13, 18, 19, 20). The Supplementary Note was not read.
---
Firing-rate recurrent networks in which a student with the same synaptic weights as a teacher is trained to reproduce the teacher's activity, to ask how far a connectome fixes neural activity when single-neuron gains and biases are unknown. The teachers are synthetic networks and three networks built from connectomes, two of them from the fly. Written down here is what the networks assume and what the authors say of the limits of such models; none of it is a measurement of a fly.

## Conditions

- Not an experiment on animals. Every activity trace is produced by a teacher network that the authors built; none was recorded.
- Neurons are firing-rate units with a gain and a bias, a softplus or tanh activation, one time constant for the network, and a weight matrix J given by the connectome. The external input and initial state are taken as known and the same for teacher and student.
- Adult fly teacher: the central complex in the hemibrain, trained so that E-PG neurons hold a bump of activity. Larval fly teacher: the premotor-motor circuit of Zarin et al. 2019, trained to give forward and backward crawling sequences.
- Time is in units of the single-neuron time constant; no real time or voltage is given.
- Student networks "whose activity diverged during training were retrained with a different random seed until convergence".
- Stated by the text: the Reporting Summary and the Supplementary Note were not read here.

## Claims

- All neurons of the networks share one time constant, which is set to one so that other times are in units of it. ^c01
    - kind:: model
    - where:: Methods, "Recurrent network models"
    - quote:: "We assume the same $\tau$ for all neurons and set it equal to one, unless specified otherwise, such that all other timescales are given in units of $\tau$."
    - about:: [[membrane time constant]], [[whole-brain model]]
- A neuron's input follows a leaky first-order equation with the weighted rates of the other neurons, an external input and, optionally, private white noise; the rate is a function of the input. ^c02
    - kind:: model
    - where:: Methods, "Recurrent network models", Eq. (6)
    - quote:: "-x_i + \sum_{j=1}^{N} J_{ij} r_j + I_i(t) + \eta_i(t)"
    - about:: [[whole-brain model]]
    - note:: A rate model: there are no spikes, no resting potential and no threshold in it.
- Firing rates are a non-negative smooth function of the input current, and the unknown single-neuron parameters are a gain and a bias for each neuron. ^c03
    - kind:: model
    - where:: Results, "Student network constrained by task output"
    - quote:: "In the network, firing rates are a non-negative smooth function of the input currents, and the unknown single-neuron parameters are the gains and biases"
    - about:: [[whole-brain model]]
- The element of the weight matrix is a signed synaptic strength from one neuron to another. ^c04
    - kind:: model
    - where:: Methods, "Recurrent network models"
    - quote:: "with each element $J_{ij}$ indicating the signed synaptic strength of the connection from neuron $j$ to neuron $i$"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
- In the adult fly central-complex teacher, the sign of each connection is given by the transmitter predicted for the sending neuron in the hemibrain connectome. ^c05
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila adult (central complex)
    - quote:: "The signs of the synaptic weights, based on the hemibrain connectome, were given by the predicted neurotransmitter"
    - about:: [[sign of transmission]]
- In the same teacher, the strength of each connection is proportional to its number of synapses. ^c06
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila adult (central complex)
    - quote:: "the strength of each connection was set proportional to the number of synapses"
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The central-complex teacher has 153 neurons of four types: E-PG, P-EN and P-EG taken as excitatory ("putatively") and Delta7 taken as inhibitory ("putatively"). ^c07
    - kind:: model
    - where:: Results, "Teacher networks constrained by empirical connectomes"
    - quote:: "comprising 153 neurons grouped into four cell types: the putatively excitatory E-PG, P-EN, and P-EG neurons, and the putatively inhibitory Delta7 neurons"
    - about:: [[sign of transmission]]
    - note:: The sign is an assumption written as "putative" by the source.
- The overall scale of the central-complex weight matrix was set so that the largest eigenvalue has real part 0.8, and only then were gains and biases trained. ^c08
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila adult (central complex)
    - quote:: "The overall scaling of the synaptic weight matrix was set such that the largest eigenvalue has real part of 0.8, and then gains and biases were trained."
    - about:: [[network stability]], [[synaptic strength per contact]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: The weight scale is a free choice made for stability; it is not a measured value. Softplus with beta = 5 is the activation function there.
- In the larval fly premotor-motor teacher, weights come from existing synapses, signed by transmitter identity where it is known, and normalised by the percent of input received by the receiving neuron. ^c09
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila larva
    - quote:: "The synaptic weights were fixed based on existing synapses, using neurotransmitter identity when available, and normalizing based on the percent input received by the postsynaptic target"
    - about:: [[synapse count]], [[sign of transmission]], [[synaptic strength per contact]]
- In that teacher a different tonic input is given for each kind of motion, and the time constant of premotor and motor neurons is 0.2 (in the units of the study). ^c10
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila larva
    - quote:: "There is a different tonic input for each motion type."
    - quote:: "The single-neuron time constant in premotor and motor neurons is 0.2"
    - about:: [[membrane time constant]], [[whole-brain model]]
    - note:: Larva, not adult. The 0.2 is a number in time units set by the model; the text gives no value in seconds.
- Gains were bounded to lie between 0.5 and 5 when the larval teacher was trained. ^c11
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila larva
    - quote:: "Gains were bounded during training to be between 0.5 and 5."
    - about:: [[whole-brain model]]
- In the synthetic teacher (300 neurons) 70 percent of neurons are made excitatory and the rest inhibitory, and each neuron's outgoing weights are held to that sign after every training step. ^c12
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figures 1 and 2
    - quote:: "A fraction $p_E = 0.7$ of neurons selected randomly is set to be excitatory"
    - quote:: "Synapses are rectified to their assigned sign after each training epoch."
    - about:: [[sign of transmission]]
    - note:: Neurons are chosen at random, with no relation to any fly cell type.
- In the same teacher half of the weights are set to zero at random and are not trained (fraction p = 0.5), and the rest start as Gaussian draws. ^c13
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figures 1 and 2
    - quote:: "The sparse weights (fraction $p = 0.5$) are randomly chosen, set to zero, and not trained."
    - about:: [[synapse count]]
    - note:: The text does not say whether 0.5 is the fraction zeroed or the fraction kept; Extended Data Fig. 1 calls f the fraction of non-zero weights.
- The step of the simulation was 0.1 of the single-neuron time constant, and noise of standard deviation 0.002 was injected at each step. ^c14
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters"
    - quote:: "we used $\Delta t = 0.1$ in units of the single-neuron time constant"
    - quote:: "We injected noise at each timestep of the dynamics with standard deviation 0.002."
    - about:: [[whole-brain model]]
- The noise of the teacher is zero and that of the students is weak, which is said to give the students stability in training. ^c15
    - kind:: model
    - where:: Methods, "Teacher-student: setup and training"
    - quote:: "The noise intensity is chosen to be zero in the teacher"
    - quote:: "The noise intensity in the students is weak, to provide additional stability over training."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- For linear networks the dynamics are stable only if the real parts of all eigenvalues of the weight matrix are below one; this is assumed. ^c16
    - kind:: model
    - where:: Methods, "Prediction in linear recurrent networks"
    - quote:: "We assume that the real part of all eigenvalues of the connectivity matrix $J$ are smaller than unity, so that the linear dynamics are stable."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Student networks whose activity diverged in training were retrained from a new random seed until they converged; none else was excluded. ^c17
    - kind:: model
    - where:: Methods, "Statistics & Reproducibility"
    - quote:: "Student networks whose activity diverged during training were retrained with a different random seed until convergence."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- A small L2 penalty on the loss was added when training the larval students, to reduce instabilities in the solutions. ^c18
    - kind:: model
    - where:: Methods, "Teacher RNNs and training parameters", Figure 5, Drosophila larva
    - quote:: "We added a small L2-regularization penalty to the loss function to reduce instabilities in the solutions."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Students for the central complex, with the right weights but gains and biases that did not come from the teacher, did not behave as ring attractors: the connectivity alone does not give a stable attractor. ^c19
    - kind:: model
    - where:: Results, "Teacher networks constrained by empirical connectomes"
    - quote:: "these students did not behave as ring attractors, demonstrating that the central complex connectivity alone does not guarantee stable attractor dynamics"
    - about:: [[whole-brain model]], [[network stability]]
    - note:: A result in a rate model with unknown gains; no measurement of a fly.
- Recording a handful of neurons was enough to put the central-complex student in the right dynamical regime and to predict the unrecorded neurons. ^c20
    - kind:: model
    - where:: Results, "Teacher networks constrained by empirical connectomes"
    - quote:: "recording from a handful of neurons was enough to place the system in the correct dynamical regime and accurately predict the activity of unrecorded neurons"
    - about:: [[whole-brain model]]
- With the same weights but unknown gains and biases, a student trained on the teacher's task readout alone does not reproduce the teacher's single-neuron activity. ^c21
    - kind:: model
    - where:: Results, "Student network constrained by task output"
    - quote:: "knowledge of synaptic weights and task output is not always enough to predict the activity of single neurons in recurrent networks"
    - about:: [[whole-brain model]]
- In the synthetic network of 300 neurons the error for unrecorded neurons falls to the level of recorded ones when more than 30 neurons are recorded. ^c22
    - kind:: model
    - where:: Results, "Student network constrained by activity recordings"
    - quote:: "the error for unrecorded neurons is reduced to values comparable to the error for recorded neurons when more than $M^* = 30$ neurons are recorded"
    - about:: [[whole-brain model]]
- In the larval premotor teacher the error for unrecorded neurons falls when about 10 neurons are recorded. ^c23
    - kind:: model
    - where:: Results, "Teacher networks constrained by empirical connectomes"
    - quote:: "We found that the error in unrecorded activity is reduced when approximately 10 neurons are recorded"
    - about:: [[whole-brain model]]
- Even when the activity of unrecorded neurons is well predicted, the gains and biases are not recovered. ^c24
    - kind:: model
    - where:: Results, summary of "Student network constrained by activity recordings"
    - quote:: "the unknown parameters are never precisely recovered, suggesting that multiple sets of biophysical parameters lead to the same neural activity"
    - about:: [[whole-brain model]]
    - note:: In a rate model, with the weights known exactly.
- The predictive result held when Gaussian noise was added to the weights and spurious connections were added, the error rising smoothly with the noise. ^c25
    - kind:: model
    - where:: Results, "Robustness to model mismatch"
    - quote:: "Trained students exhibit smooth increases of the error in recorded and unrecorded activity as this noise is increased"
    - quote:: "this qualitative behavior is not overly sensitive to connectome reconstruction errors"
    - about:: [[synapse count]], [[whole-brain model]]
    - note:: The noise is added by the authors; the source reports no measurement of how far real synapse counts differ.
- A mismatch in the shape of the activation function raises the error, strongest when the student's function has hardly any rectification. ^c26
    - kind:: model
    - where:: Results, "Robustness to model mismatch"
    - quote:: "Larger mismatch increases the error in both recorded and unrecorded activity"
    - about:: [[whole-brain model]]
- A connectome gives the structure, the transmitter identities and a count-based or volume-based strength, but leaves unset the neuromodulatory environment, electrical synapses and the properties of single neurons and synapses. ^c27
    - kind:: interpretation
    - where:: Introduction
    - quote:: "However, other biological processes are undetermined, such as the neuromodulatory environment, existence of electrical synapses, and functional properties of individual neurons and synapses"
    - about:: [[electrical synapses]], [[synapse count]], [[sign of transmission]]
- Systems driven largely by neuropeptides or gap-junction coupling may be too far from the model for it to work. ^c28
    - kind:: interpretation
    - where:: Discussion, "Challenges for connectome-constrained neural networks"
    - quote:: "Such systems likely include those largely driven by unmodeled processes such as the effects of neuropeptides or gap junction couplings"
    - about:: [[electrical synapses]], [[whole-brain model]]
- Systems that rely on spike synchrony, on compartmentalised interactions or on specific ion channels are said to be out of reach of a rate model. ^c29
    - kind:: interpretation
    - where:: Discussion, "Challenges for connectome-constrained neural networks"
    - quote:: "such as systems that operate based on spike synchrony rather than rate codes 48 , highly compartmentalized interactions 49 , or dynamics of specific ion channels 50 , may be out of reach of the present approach"
    - about:: [[whole-brain model]], [[graded transmission]]
- All results assume that the time-varying external input and the initial state are known; connectomes are not expected to constrain strongly input-driven activity when the input is not controlled. ^c30
    - kind:: interpretation
    - where:: Discussion, "Challenges for connectome-constrained neural networks"
    - quote:: "We do not expect connectomes to provide substantial constraints on strongly input-driven neural activity when inputs are not controlled."
    - about:: [[whole-brain model]], [[ongoing brain activity]]
- The gains and biases are said not to stand for one biophysical process but for the combined effect of several. ^c31
    - kind:: interpretation
    - where:: Discussion, "Challenges for connectome-constrained neural networks"
    - quote:: "In our networks, gains and biases do not necessarily account for a single biophysical process but rather the coordinated effects of multiple processes."
    - about:: [[whole-brain model]]
- Because gains and biases may reflect state-dependent modulation, parameters inferred in one state may not hold in another behavioural state. ^c32
    - kind:: interpretation
    - where:: Discussion, "Challenges for connectome-constrained neural networks"
    - quote:: "this state-dependence may also imply that the inferred parameters do not generalize to new behavioral states"
    - about:: [[ongoing brain activity]], [[whole-brain model]]

## Leads

- Changes in neuromodulatory and single-neuron parameters "produce dramatic alterations in network activity": refs 24 to 27 (Marder 2012, Neuron 76:1; Gutierrez, O'Leary, Marder 2013, Neuron 77:845; Stroud et al. 2018, Nat Neurosci 21:1774; Ferguson and Cardin 2020, Nat Rev Neurosci 21:80).
- Predictions in fly models with uniform or random parameters: ref 14 (Shiu et al. 2024, Nature 634:210; motor-neuron responses predicted with no adjustment of single-neuron parameters) and ref 19 (Lappalainen et al. 2024, Nature 634:1132; training single-neuron parameters improved predictions in the visual system). Read Shiu 2024 and Lappalainen 2024.
- Failure of a related approach in C. elegans, blamed on peptidergic interactions and on chemical synapses not predicting functional interactions: ref 13 (Randi et al. 2023, Nature 623:406).
- Connectome and resting-state functional connectivity in the fly brain: ref 12 (Turner, Mann, Clandinin 2021, Curr Biol 31:2386).
- Synaptic counts approximate synaptic contact area: ref 21 (Barnes, Bonnery, Cardona 2022, PLOS ONE 17:e0266064).
- Transmitter classification from EM: ref 20 (Eckstein et al. 2024, Cell 187:2574).
- Larval premotor-motor circuit model: ref 16 (Zarin et al. 2019, eLife 8:e51781); central-complex ring attractor: ref 40 (Turner-Evans et al. 2021, Neuron 109:1582).
- Animal-to-animal variability in circuits: ref 39 (Hamood, Marder 2014, CSH Symp Quant Biol 79:21).
- The Supplementary Note (system identification on the linear model) was not read.

## Files

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1038/s41593-025-02080-4
- Directory: paper/
- Fetched by the user in a browser. **It is the authors' manuscript as PMC holds it** (PMC12648571; every page is headed "Author Manuscript"; 45 pages), not the journal's typeset article, which is behind a subscription. The wording and numbering of the journal's version may differ.
- The transcription was made with `uv run transcribe pdf` (eight dashes put back). The six colons between digits that the report lists are volume and issue numbers in the reference list.
- **Its 31 numbered equations were typed by hand** from pictures of pages 3, 9, 10, 16 to 19 and 21 to 26, on 2026-11-17 (the converter had left 30 out, and had kept equation (3) as a picture with its number three lines further on). Each has a comment line saying so, and its number as the paper gives it. `latex2mathml` parses all of them; they were read once against the page while typing and not a second time.
- Written as printed. One thing a reader may trip on: equation (21) ends with a second transpose, "(b_0 − b*)^T", where a column vector would be expected.
- **The inline maths was typed on 2026-11-17** by a helper agent reading pictures of the pages, whose edits were then checked: the prose is word for word what it was, and a LaTeX parser reads every span: 302 spans in the article (Results, Discussion, Methods, the figure and Extended Data legends) and 86 in the supplementary note. Every page from 3 to 26 and every legend page was looked at. Found on the way, and put right from the page: three square roots the text had lost ("variance 2.4/ N" is 2.4/√N, and so 1.7/√N and 1.4/√N), and sums and brackets lost in eight places. Typed as printed, though they look like slips of the authors: "g₁* = 1.2 and g₁* = 1.5" (line 308), A^(t) where (l) is expected (line 426), "D > M = 10 and D < M = 160" (line 693). The displayed equations write vectors upright bold where the page has bold italic; the inline maths follows the page.

### Supplementary

- `data/supplementary/41593_2025_2080_MOESM1_ESM.pdf`: Supplementary Information (4 pages), from the journal's public file server, with a transcription beside it. Its eight numbered equations (the state-space system, the observability and controllability matrices, the system split into recorded and unrecorded neurons) were typed by hand from its pages the same day; two had been set down together ahead of the words between them and were put in their place. Inline maths is as the PDF's text gives it. As printed, one figure reference in it is broken ("Fig. ??D").
- Not fetched: the Reporting Summary.

### Code and data

- Zenodo: https://doi.org/10.5281/zenodo.16618353 ("Dataset and code for generating the figures", 2025, CC BY 4.0)
    - `data/zenodo-16618353/Code_NN.zip` (238 MB), fetched over Zenodo's API, md5 as the record gives it.
    - `data/Code_NN/`: the same archive unpacked by the user (128 files; names and sizes equal to the archive's). Python scripts by figure, with `.npz`, `.pt`, `.mat` and `.h5` data.
- GitHub: https://github.com/emebeiran/connconstr, commit f5f397b88f8dd5c2a5c13558ce6039194a284586 (2025-07-30): repo/connconstr/ (996 kB), cloned by the user. No licence file.
- None of the code was run. `.pt` and `.npz` files are not to be opened with a loader that runs code from the file.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41593_2025_2080_MOESM1_ESM.pdf` → `41593_2025_2080_MOESM1_ESM.md` beside it: 11,085 characters.
