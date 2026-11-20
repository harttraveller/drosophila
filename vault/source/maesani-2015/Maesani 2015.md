---
kind: source
key: maesani-2015
title: "Fluctuation-Driven Neural Dynamics Reproduce Drosophila Locomotor Patterns"
authors: Maesani A, Ramdya P, Cruchet S, Gustafson K, Benton R, Floreano D
year: 2015
journal: PLoS Computational Biology 11(11):e1004577
doi: 10.1371/journal.pcbi.1004577
stage: partial
text: paper/PMC4657918.md
conditions: Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.
read: 2026-11-20, for the model's footing; Abstract, Results, Discussion, Materials and Methods and the supporting-information legends; from the publisher's XML. The figures were not looked at.
---
Flies were tracked walking alone in a small arena, with and without a puff of acetic acid, and each frame was classed as walking or stationary. Small continuous-time recurrent neural networks (1 to 5 rate neurons, with noise) were then fitted by particle swarm optimisation so that a thresholded output neuron gave walking and stationary bouts of the same lengths as those of Canton-S flies. The networks are not meant to map onto fly anatomy; no neuron of the fly was recorded.

## Conditions

- Animal: adult female *Drosophila melanogaster*, Canton-S (basal locomotion and the first odor experiment) and 98 inbred strains of the Drosophila Genetic Reference Panel (DGRP), reared at 25 °C on a 12 h light:12 h dark cycle, 2 to 5 days after eclosion, starved 4 to 6 h in humidified 25 °C incubators before the experiment.
- Apparatus: arenas 50 mm x 10 mm with a height of 1.3 mm, backlit in far-red light; 20 frames a second; position tracked with Ctrax; air or 10% acetic acid at 500 mL/min.
- Basal locomotion for fitting: ten Canton-S flies, 30 min each, 5 h in total, at 25 °C under low red light with no air flow.
- Odor experiments: 1 min of acclimation, then 60 s of air, 30 s of 10% acetic acid and 90 s of air. 225 Canton-S flies in Figure 1F; 98 DGRP strains with 131 to 242 flies each (median 205), 20,223 animals in all.
- Walking is defined by [[Maesani 2015#^c01]]. Flies were alone in the arena.
- Temperature for the DGRP screen and the time of day: only "either the morning or late afternoon Zeitgeber Time".
- Model: inputs and data as in the claims below; fitted to the durations of walking and stationary intervals of the ten Canton-S flies, then, with the network fixed, to the odor-evoked time course of three DGRP strains. Nothing of the fly's brain was used. Units of the time constants are not stated.

## Claims

- A fly counts as walking from the moment its speed exceeds 1 mm/s, and as stopped when its speed falls below 0.5 mm/s (a hysteresis threshold); the 0.5 mm/s value was chosen to reduce the effect of measurement noise. ^c01
    - kind:: definition
    - where:: Materials and Methods, "Drosophila behavioral analysis"
    - quote:: "we considered a fly to have begun walking when its speed exceeded 1 mm/s"
    - quote:: "we considered locomotion to have terminated when the speed decreased below 0.5 mm/s"
    - about:: [[spontaneous behaviour]]
- Locomotor frequency is the proportion of flies walking at a given time, from 0 when none walk to 1 when all walk. ^c02
    - kind:: definition
    - where:: Materials and Methods, "Drosophila behavioral analysis"
    - quote:: "we obtained a ‘Locomotor frequency’: the proportion of active flies at a given time point ranging from 0 when no flies are walking, to 1 when all flies are walking"
    - about:: [[spontaneous behaviour]]
- Before any odor, many Canton-S flies walked in the arena: the walking frequency was high without any salient sensory cue. ^c03
    - kind:: observation
    - where:: Results, "Measuring Drosophila basal and odor-evoked locomotor patterns"; Figure 1F
    - quote:: "flies exhibited a high basal locomotor frequency: many animals walked in the absence of salient sensory cues"
    - about:: [[spontaneous behaviour]]
    - note:: No number is given in the text. Flies were alone, starved 4 to 6 h and in a small flat arena.
    - bears-on:: [[Q016 resting state|Q016]]
- The basal walking of one fly was unpredictable: bursts of walking separated by longer periods of inactivity. ^c04
    - kind:: observation
    - where:: Results, "Measuring Drosophila basal and odor-evoked locomotor patterns"; Figure 1E
    - quote:: "basal locomotor behaviors for individual flies were unpredictable (Fig 1E) and characterized by bursts of locomotor activity separated by longer intervening periods of inactivity"
    - about:: [[spontaneous behaviour]]
- Some Canton-S flies stayed stationary for more than 20 minutes at a time. ^c05
    - kind:: observation
    - where:: Results, "Data-driven generation of dynamical neural network models"
    - quote:: "some flies could remain stationary for over 20 min"
    - about:: [[spontaneous behaviour]]
    - note:: Stated as an observation in initial experiments; no count of flies or of such periods is given.
- The lengths of walking and of stationary periods were only weakly related to where in the arena they began and ended: distance correlation about 0.18 for walking periods and about 0.08 for stationary periods. ^c06
    - kind:: measurement
    - where:: Results, "Data-driven generation of dynamical neural network models"; Figure S2
    - quote:: "~0.18 and ~0.08 for walking and stationary intervals, respectively"
    - quote:: "locomotor patterns in our sensory-deprived environment were largely uncoupled from the arena geometry"
    - about:: [[spontaneous behaviour]]
    - note:: Ten Canton-S flies, 5 h in all. Flies spent more time near the arena edges.
- After a 30 s odor puff, the walking frequency of Canton-S flies fell back and went on falling to a level well below the one before the odor, not to the pre-odor level. ^c07
    - kind:: observation
    - where:: Results, "Measuring Drosophila basal and odor-evoked locomotor patterns"; Figure 1F
    - quote:: "basal locomotor frequency did not simply return to the pre-odor rate but continued decaying to a substantially lower level"
    - about:: [[spontaneous behaviour]]
    - note:: 225 flies, 10% acetic acid. The brain's state is changed for a long time by a brief stimulus; the text offers no cause from the fly's neurons.
- Across 98 DGRP strains, the decay of walking after the odor lasted from short to long periods spanning an order of magnitude, and in most strains the basal walking after the odor was lower than before it. ^c08
    - kind:: observation
    - where:: Results, "Measuring odor-evoked locomotor patterns across 98 Drosophila strains"; Figure 2A to 2C
    - quote:: "post-odor decay of locomotion for periods ranging over an order of magnitude"
    - quote:: "in most strains, reductions in post-odor basal locomotion (Fig 2A and 2C, post-/pre-odor frequency &lt; 1)"
    - about:: [[spontaneous behaviour]]
- Basal walking frequency was highly consistent within a strain and differed between strains. ^c09
    - kind:: observation
    - where:: Results, "Measuring odor-evoked locomotor patterns across 98 Drosophila strains"; Figure 2D, 2E
    - quote:: "average basal locomotion was highly consistent for each strain"
    - about:: [[spontaneous behaviour]]
    - note:: Groups of 65 flies sampled 100 times per strain.
- Strains that walked more before the odor also showed greater median aversion to the odor across the 98 strains (Pearson R = 0.65, P below 10 to the power -4). ^c10
    - kind:: measurement
    - where:: Results, "Measuring odor-evoked locomotor patterns across 98 Drosophila strains"; Figure 2G
    - quote:: "median odor aversion (Fig 2F) was significantly correlated with basal locomotor frequency across all strains"
    - about:: [[spontaneous behaviour]]
    - note:: The text gives the coefficient as R = 0.65 and P &lt; 10^-4 in the same sentence; the claim's numbers are from there.
- Several DGRP strains (RAL371, RAL642) showed little or no rise in walking during the odor, yet walked less after it than before. ^c11
    - kind:: observation
    - where:: Results, "Dynamical mechanisms for reproducing Drosophila locomotor patterns"; Figure S7
    - quote:: "several DGRP strains showed little (S7 Fig, RAL371) to no (S7 Fig, RAL642) odor-evoked increases in locomotion but still exhibited reductions in locomotor frequency following odor presentation"
    - about:: [[spontaneous behaviour]], [[short-term plasticity]]
    - note:: The authors use this to argue that the lowered walking after an odor need not come from depression through over-stimulation.
- The networks are continuous-time recurrent neural networks, which do not model ionic conductances or action potentials but are said to keep the dynamical character of neural circuits. ^c12
    - kind:: model
    - where:: Results, "Data-driven generation of dynamical neural network models"
    - quote:: "CTRNNs are an intermediate representation of neural circuits that do not model precise ionic conductances or action-potential generation but retain the dynamical characteristics of neural circuits"
    - about:: [[network stability]]
- The networks are not intended to correspond to the anatomy of the fly's action-selection circuits; they are meant as predictions about emergent dynamics. ^c13
    - kind:: model
    - where:: Introduction; Discussion
    - quote:: "We emphasize that the resulting neural networks are not intended to map directly onto the anatomy of *Drosophila* AS circuits."
    - quote:: "The resulting models, while not intended to inform the topology of *Drosophila* AS circuits, represent predictions about their emergent dynamics"
    - about:: [[network stability]], [[whole-brain model]]
- Each neuron's state follows a first-order equation: the state decays with time constant tau, and is driven by the sigmoid outputs of all neurons weighted by w, plus an input I. ^c14
    - kind:: model
    - where:: Materials and Methods, "Neural network modeling framework"
    - quote:: "\frac{1}{\tau_i}(-x_i+\sum_{j=1}^{M}w_{ji}\cdot \sigma (x_j+b_j)+I_i)"
    - about:: [[network stability]]
    - note:: There is no spike, no refractory period and no separate synaptic time course; the sigmoid acts on state plus a bias b.
- A neuron's output is the logistic sigmoid of its state plus a constant bias. ^c15
    - kind:: model
    - where:: Materials and Methods, "Neural network modeling framework"
    - quote:: "evaluating a sigmoid transfer function $\sigma (x)=\frac{1}{(1+e^{-x})}$ on the state *x* <sub>*i*</sub> added to a constant bias *b* <sub>*i*</sub>"
    - about:: [[network stability]]
- The time constant tau of each neuron was allowed to range from 0.05 to 50. ^c16
    - kind:: model
    - where:: Materials and Methods, "Neural network modeling framework"
    - quote:: "*τ* <sub>*i*</sub> ∈[0.05,50]"
    - about:: [[membrane time constant]]
    - note:: No unit is printed. The integration step of 10 ms is said to be five times smaller than the smallest neuron time constant (see the claim on integration), so tau is in seconds here (our arithmetic: 0.05 s is 50 ms, five times 10 ms is 50 ms). Not a measured membrane time constant.
- The bias of each neuron was allowed to range from -10 to 10, and each connection weight from -20 to 20. ^c17
    - kind:: model
    - where:: Materials and Methods, "Neural network modeling framework"
    - quote:: "*b* <sub>*i*</sub> ∈ [−10,10]"
    - quote:: "*w* <sub>*ij*</sub> ∈ [−20,20]"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
    - note:: Weights are free parameters of any sign, fitted to behaviour; not derived from synapse counts or transmitters.
- The networks were fully connected, with recurrent and reciprocal connections, and each neuron had a bias input that constitutively drives its activity. ^c18
    - kind:: model
    - where:: Results, "Data-driven generation of dynamical neural network models"
    - quote:: "Our CTRNN models were fully connected with recurrent and reciprocal connections between neurons, an intrinsic tau defining the time-scale of activity, and a bias input that constitutively drives the activity of each neuron."
    - about:: [[tonic inhibition]], [[network stability]]
- One neuron was chosen in advance as the output neuron; the virtual fly walked when that neuron's output was at or above a threshold between 0 and 1, and was otherwise stationary. ^c19
    - kind:: model
    - where:: Results, "Data-driven generation of dynamical neural network models"; Materials and Methods
    - quote:: "one neuron was selected prior to parameter optimization as the output neuron"
    - quote:: "*THR* ∈ (0,1)"
    - about:: [[spontaneous behaviour]], [[network stability]]
    - note:: The threshold was a fitted parameter. The decision to walk is a threshold on one neuron of the model, not a rule outside it.
- Each neuron in a fluctuation-driven model received Gaussian noise whose standard deviation was a fitted parameter of that neuron; the noise stood for ongoing fluctuations from both network dynamics and stochastic neuronal noise. ^c20
    - kind:: model
    - where:: Results; Materials and Methods, "Neural network modeling framework"
    - quote:: "each neuron receives Gaussian noise with standard deviation *w* <sub>*NOISE*</sub>,<sub>*i*</sub>"
    - quote:: "representing ongoing fluctuations in neural activity arising from both deterministic network dynamics as well as stochastic neuronal noise"
    - about:: [[ongoing brain activity]], [[network stability]]
- The noise value was drawn every T_NOISE seconds (a fitted parameter between 0.01 and 1 s) and interpolated between draws. ^c21
    - kind:: model
    - where:: Materials and Methods, "Neural network modeling framework"
    - quote:: "the noise value *G* was generated every *T* <sub>*NOISE*</sub> ∈[0.01,1] s"
    - about:: [[ongoing brain activity]]
- The equations were integrated with a fourth-order Runge-Kutta method at a constant step of 10 ms, and each simulation first ran 5 min of model time that was discarded. ^c22
    - kind:: model
    - where:: Materials and Methods, "Neural network modeling framework"
    - quote:: "Runge-Kutta 4<sup>th</sup>-order method at a constant integration time-step of 10 ms"
    - quote:: "we integrated the model for 5 min of real time"
    - about:: [[network stability]]
- Networks of 1 to 5 neurons were generated, 50 for each size, with and without noise, and their parameters (weights, tau, biases, noise strengths, threshold, noise step) were fitted by particle swarm optimisation with 50 solutions and at most 200 iterations. ^c23
    - kind:: model
    - where:: Results; Materials and Methods, "Neural network model parameter optimization"
    - quote:: "We generated models 50 times for each network size (1–5 neurons) either in the absence or presence of neural activity fluctuations."
    - quote:: "T = 200 is the maximum number of iterations"
    - about:: [[network stability]]
- The data the networks were fitted to were the lengths of walking and of stationary bouts from 5 h of Canton-S basal locomotion (ten flies, 30 min each), not any neural recording. ^c24
    - kind:: model
    - where:: Results, "Data-driven generation of dynamical neural network models"; Materials and Methods
    - quote:: "we aimed to generate network models that could reproduce the duration of walking and stationary intervals rather than exact walking trajectories"
    - quote:: "we acquired 5 h of basal locomotor sequences from *Canton-S* strain flies"
    - about:: [[spontaneous behaviour]], [[ongoing brain activity]]
- The fit was scored by a normalised cost that is 0 for a perfect match and 1 for a virtual fly that is always walking or always stationary. ^c25
    - kind:: model
    - where:: Materials and Methods, "Measuring cost function values"
    - quote:: "A value of 0 corresponds to a perfect match, a value of 1 corresponds to the score of a virtual fly that is always walking or always stationary."
    - about:: [[whole-brain model]]
    - note:: The check is of walking and stationary bout lengths only. Values above 1 are said to come from models oscillating at very high frequency.
- Noise and network dynamics were both needed to match the basal bout lengths: models without noise, and a threshold on noise with no network, did not do as well. ^c26
    - kind:: model
    - where:: Results, "Small, fluctuation-driven models reproduce Drosophila locomotor patterns"; Figure 4A; Figure S4
    - quote:: "fluctuations and network dynamics were both required by models to match these *in vivo* data"
    - quote:: "nor a threshold applied to fluctuations in the absence of a network—the simplest, feed-forward AS model—performed as well"
    - about:: [[ongoing brain activity]], [[spontaneous behaviour]]
    - note:: Wilcoxon rank sum P below 0.001 for 250 models with 1 to 5 neurons without noise against with noise.
- Networks of as few as two neurons with noise reproduced both the short and the long walking and stationary bouts. ^c27
    - kind:: model
    - where:: Results, "Small, fluctuation-driven models reproduce Drosophila locomotor patterns"
    - quote:: "Fluctuation-driven networks with as few as two neurons accurately reproduced long and short time-scale *Drosophila* locomotor intervals"
    - about:: [[spontaneous behaviour]]
- Two-neuron fluctuation-driven models had two stable equilibria, both below the walking threshold; walking happened when fluctuations lifted activity near the upper equilibrium above the threshold. ^c28
    - kind:: model
    - where:: Results, "Small, fluctuation-driven models reproduce Drosophila locomotor patterns"; Figure S5
    - quote:: "both equilibrium points were below the threshold for walking"
    - quote:: "walking bouts were engaged when activity fluctuations caused neural activity near the Up state to rise above the threshold for walking"
    - about:: [[network stability]], [[spontaneous behaviour]]
    - bears-on:: [[Q016 resting state|Q016]]
- In the best fluctuation-driven model with the noise removed, activity stayed trapped at stable equilibria below the walking threshold, so the model never walked; with noise it moved between equilibria and sometimes crossed the threshold. ^c29
    - kind:: model
    - where:: Results, "Dynamical mechanisms for reproducing Drosophila locomotor patterns"; Figure 5A
    - quote:: "in the absence of fluctuations or sensory input, network activity remained trapped within stable equilibria below the threshold for walking"
    - quote:: "in the presence of fluctuations, neural trajectories could periodically and unpredictably transit between stable equilibria and sometimes exceed the activity threshold for walking"
    - about:: [[network stability]], [[ongoing brain activity]]
    - note:: A network silent without noise is what the footing's "silent when nothing drives it" gives; here the noise is the drive and it is fitted to the behaviour.
- Two-neuron multistable models fell in three classes by how often activity switched between the two stable points in 30 simulated minutes: Class 1 many times, Class 2 rarely, Class 3 never. ^c30
    - kind:: model
    - where:: Materials and Methods, "Network model classification"
    - quote:: "Trajectories of Class 1 models switched many times during each 30 min period while Class 2 models switched more rarely. Trajectories of Class 3 models did not switch equilibrium points."
    - about:: [[network stability]]
- The best Class 1 model reproduced the odor-evoked walking of all three DGRP strains with only the odor input strength and the output threshold refitted; the best Class 2 model did not (RMSE above 0.08). ^c31
    - kind:: model
    - where:: Results, "Small, fluctuation-driven models reproduce Drosophila locomotor patterns"; Figure 4E; Figure S6
    - quote:: "we left all network parameters fixed for the best performing network of each dynamical class (S5 Fig) while optimizing odor input strength and the locomotor output threshold"
    - quote:: "the best Class 2 model failed to replicate odor-response dynamics (S6 Fig, Root-Mean-Square Error or RMSE &gt; 0.08)"
    - about:: [[network stability]]
- The best Class 1 model could also match strain A when driven by power-law or Ornstein-Uhlenbeck noise instead of Gaussian noise. ^c32
    - kind:: model
    - where:: Results, "Small, fluctuation-driven models reproduce Drosophila locomotor patterns"; Figure S6C, S6D
    - quote:: "our best Class 1 model could also match DGRP strain A locomotor patterns when driven by fluctuations with Power law, or Ornstein-Uhlenbeck (OU) statistics"
    - about:: [[ongoing brain activity]]
- In the model, the odor turned the multistable network into one with a single subthreshold stable point; after the odor, activity stayed near that point and returned slowly to the original equilibria, which gave the lowered walking after the odor. ^c33
    - kind:: model
    - where:: Results, "Dynamical mechanisms for reproducing Drosophila locomotor patterns"; Figure 5
    - quote:: "odor stimulation caused a dramatic shift in network dynamics: the multistable network became monostable with a single subthreshold stable equilibrium point"
    - quote:: "neural activity remained trapped near the odor-induced equilibrium point and took a long time to return to the original, basal equilibria"
    - about:: [[network stability]], [[short-term plasticity]]
- The authors propose that the lowered walking after an odor may be explained by the changed trajectories of a fixed network, with no change in synaptic strength and no physiological depression. ^c34
    - kind:: interpretation
    - where:: Results; Discussion
    - quote:: "Since our models could reproduce post-odor reductions in locomotor frequency without physiological depression"
    - quote:: "without any modifications of synaptic strength"
    - about:: [[short-term plasticity]], [[network stability]]
    - note:: What the model shows is that it is possible, not that the fly does it.
- In the model, noise made the relation between odor strength and walking more linear. ^c35
    - kind:: model
    - where:: Discussion; Figure 6
    - quote:: "we observed that activity fluctuations linearize an otherwise nonlinear relationship between sensory drive and behavioral output (Fig 6B)"
    - about:: [[ongoing brain activity]]
- Fluctuations in central circuits may arise largely from deterministic signals inside the highly interconnected network, unlike those in peripheral sensory circuits. ^c36
    - kind:: interpretation
    - where:: Discussion
    - quote:: "fluctuations in central circuits may largely arise from deterministic signals that occur naturally within highly interconnected networks of neurons"
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- The authors state that the anatomy and physiology of the fly's action-selection circuits are not yet well enough known to build detailed models, and that relying on one type of network model is a limit. ^c37
    - kind:: interpretation
    - where:: Discussion
    - quote:: "One limitation of our study is the reliance upon one type of neural network model."
    - quote:: "the anatomy and physiology of *Drosophila* AS circuits are not sufficiently well-characterized to build such detailed models"
    - about:: [[whole-brain model]]

## Leads

- Walking and resting in animals follow random-walk statistics, and the power-law distribution of walking intervals relates to the ellipsoid body: Martin JR, Faure P, Ernst R. The power law distribution for walking-time intervals correlates with the ellipsoid-body in *Drosophila*. J Neurogenet. 2001;15: 205-219; Cole BJ. Fractal time in animal behaviour: the movement activity of *Drosophila*. Animal Behaviour. 1995;50: 1317-1324; Martin JR, Ernst R, Heisenberg M. Temporal pattern of locomotor activity in *Drosophila melanogaster*. J Comp Physiol A. 1999;184: 73-84. On what a fly left alone does with its time.
- A spike-timing mechanism for action selection: Reyn von CR, et al. Nat Neurosci. 2014;17: 962-970. And Ohyama T, et al. A multilevel multimodal circuit enhances action selection in *Drosophila*. Nature. 2015;520: 633.
- A model of the origin of behavioural bursts: Sorribes A, et al. The Origin of Behavioral Bursts in Decision-Making Circuitry. PLoS Comput Biol. 2011;7: e1002075.
- Supplementary Table S1 (an xlsx, strain identities) and the Zenodo code and data (doi 10.5281/zenodo.32143) were not given.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pcbi.1004577
- By Europe PMC's record: Fluctuation-Driven Neural Dynamics Reproduce Drosophila Locomotor Patterns. *PLoS computational biology*, 2015. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC4657918.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4657918.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 21, of which displayed: 9
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 3
        -     Ι
        -     ⋮
        -     ⋱
        - maths that does not parse as LaTeX: 0
    - `journal.pcbi.1004577-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/ploscompbiol/article/file?id=10.1371/journal.pcbi.1004577&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 44 files, 12.2 MB. 41 are images (the article's figures among them).
- The other files: `pcbi.1004577.s009.xlsx`, `pcbi.1004577.s010.mov`, `pcbi.1004577.s011.mov`.

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityCode and data are available at http://dx.doi.org/10.5281/zenodo.32143. Data Availability StatementCode and data are available at http://dx.doi.org/10.5281/zenodo.32143."
- https://doi.org/10.5281/zenodo.32143: Zenodo record 32143: fetched into `data/zenodo-32143/`: 1 files, 35 MB, each with the record's md5
