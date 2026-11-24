---
kind: source
key: correig-2026
title: "Structure alone supports efficient visual computation in the Drosophila visual system"
authors: Correig-Fraga E, Guimerà R, Sales-Pardo M
year: 2026
journal: arXiv 2610.10023 (preprint; the journal is not given in the text)
doi: not given in the text
stage: partial
text: paper/2610.10023.source.md
conditions: A model, not an experiment. FlyWire FAFB v783 connectome (139,255 neurons, 54.5 million synaptic contacts) run as a message-passing network of tanh units with an eye front end of Voronoi cells; trained on synthetic colour, shape and numerosity images.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (abstract, results, discussion, methods); from the authors' LaTeX. The Supplemental Material was not given.
---
A model of the fly's eye is coupled to the FlyWire connectome run as a message-passing network, and its accuracy on colour, shape and numerosity tasks is compared with randomized connectomes. Only the eye front end and the neuron model bear on the eye; the wiring-economy comparison is left out. It has nothing on the measured responses of photoreceptors, lamina or medulla cells, or on motion detection.

## Conditions

- Model, not an animal: FlyWire FAFB v783 (139,255 proofread neurons, 54.5 million synaptic contacts), annotations release v2.1.0; the right-eye projection and downstream circuitry unless stated.
- Input: synthetic 512 by 512 images; the eye model gives each of about 8,000 photoreceptors one number. No time course.
- Neuron model: tanh of the weighted input less a threshold, no state kept between steps, N = 3 steps by default; gains trained, thresholds not trained in the main text.
- Data the model was built on: connectome only; nothing is fitted to a measurement of the fly's eye. What it was checked against: its own accuracy on three tasks, with 5 by 1,000 test images per class.
- Temperature, age, sex and strain: not applicable.

## Claims

- The eye model supplies input to about 8,000 retinal photoreceptors, the number present in the connectome (FlyWire v783). ^c01
    - kind:: model
    - where:: Methods, Biologically faithful eye front end
    - quote:: "8,000 retinal photoreceptors present in the connectome"
    - about:: [[photoreceptor types]], [[visual system model]]
    - note:: The text gives no per-type counts.
- The layout of ommatidia is inferred from the connectome: the 3D coordinates of the photoreceptor terminals (R1 to R8) are projected onto a plane by principal component analysis. ^c02
    - kind:: model
    - where:: Methods, Ommatidial geometry
    - quote:: "The 3D coordinates of photoreceptor terminals (R1–R8) were projected onto a two-dimensional plane using principal component analysis (PCA)."
    - about:: [[ommatidial optics]], [[retinotopic map]], [[visual system model]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The positions of the R7 photoreceptors are taken as the seeds of a Voronoi tessellation that defines the ommatidial catchment regions across the visual field. ^c03
    - kind:: model
    - where:: Methods, Ommatidial geometry; Figure 1 legend
    - quote:: "We then used the positions of the R7 photoreceptors as seeds for a Voronoi tessellation, which defines putative ommatidial catchment regions across the visual field"
    - about:: [[ommatidial optics]], [[retinotopic map]], [[visual system model]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The tessellation is in the plane of the projected terminals, not in angles of the world. No angle between ommatidia, acceptance angle or field of view is given.
- Each Voronoi cell is taken to be the angular region sampled by one ommatidium. ^c04
    - kind:: model
    - where:: Methods, Ommatidial geometry
    - quote:: "Each Voronoi cell therefore represents the angular region sampled by one ommatidium."
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: An assumption of the model; the text gives no angle and no check against the fly's optics.
- A single visual signal per ommatidium is made by averaging the pixel intensities within its Voronoi cell. ^c05
    - kind:: model
    - where:: Methods, Ommatidial geometry
    - quote:: "pixel intensities were averaged within every Voronoi cell to produce a single visual signal per ommatidium"
    - about:: [[ommatidial optics]], [[visual system model]]
    - note:: A flat average over the cell: no acceptance-angle function and no optical blur is described.
- The one signal of an ommatidium is delivered to all of its photoreceptors, which receive the same spatial input and differ only in spectral weighting. ^c06
    - kind:: model
    - where:: Methods, Ommatidial geometry; Figure 1d
    - quote:: "This signal was then delivered to all photoreceptors belonging to that ommatidium. In other words, all receptors within the same ommatidium receive the same spatial input but transform it differently according to their spectral sensitivities"
    - about:: [[photoreceptor types]], [[retinotopic map]], [[visual system model]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: So R1 to R6 of one ommatidium look at the same direction in this model. The text does not mention neural superposition.
- Photoreceptor spectral sensitivities were assigned from experimental measurements, with the response of every receptor shifted by 200 nm so that the UV-to-visible range falls on the RGB channels of the input images. ^c07
    - kind:: model
    - where:: Methods, Spectral channels
    - quote:: "Photoreceptors were assigned spectral sensitivities according to experimental measurements"
    - quote:: "we shifted the spectral response of all receptors by 200 nm so that they map the RGB channels we can work with"
    - about:: [[photoreceptor types]], [[visual system model]]
    - note:: The measurements are cited to a reference (see Leads). The 200 nm shift is a device of the model, not a property of the fly.
- In the model the shifted UV band drives R7, and R8 receptors fall into two types: R8p, shifted from blue to green, and R8y, shifted to red. ^c08
    - kind:: model
    - where:: Methods, Spectral channels
    - quote:: "the UV band was shifted to the blue and thus activated R7 receptors, whereas R8 receptors were divided into two types: R8p shifted from blue to green, and R8y shifted to red"
    - about:: [[photoreceptor types]]
    - note:: What R1 to R6 absorb is given only in the Figure 1 legend, as broad spectrum.
- Photoreceptor terminals are classed by spectral sensitivity: R1 to R6 broad spectrum, R7 UV-sensitive, R8p green-sensitive and R8y red-sensitive. ^c09
    - kind:: model
    - where:: Figure 1 legend, panel c
    - quote:: "R1-6: white, broad spectrum; R7: blue, UV-sensitive; R8p: green, green-sensitive; R8y: red, red-sensitive"
    - about:: [[photoreceptor types]]
    - note:: The R8 sensitivities are those after the 200 nm shift of the model, as claim c08 says; the legend does not say so, and its blue, green and red are display colours.
- Each ommatidium is represented by eight photoreceptors, R1 to R8, each a separate node of the connectome graph. ^c10
    - kind:: model
    - where:: Methods, Photoreceptor activations
    - quote:: "each ommatidium produces activations for its eight photoreceptors (R1–R8)"
    - quote:: "each photoreceptor is represented as an individual node in the connectome graph"
    - about:: [[photoreceptor types]], [[visual system model]]
    - note:: In the fly R7 and R8 sit one above the other in the ommatidium; the text does not discuss this.
- A yellow stimulus activates the green and red receptors (R8p and R8y) of the Voronoi cells it covers, and a blue stimulus activates only the blue receptors (R7). ^c11
    - kind:: model
    - where:: Figure 1 legend, panel d
    - quote:: "The yellow dots activate green and red receptors (R8p and R8y, respectively) in the appropriate Voronoi cells; the blue dots activate only the blue (R7) receptors."
    - about:: [[photoreceptor types]], [[visual system model]]
    - note:: Colour terms are those of the shifted model, claim c07.
- At the start of a run the retinal neurons are set to the photoreceptor activations the eye model produces, and every other neuron starts at zero activity. ^c12
    - kind:: model
    - where:: Methods, Neural network architecture and propagation
    - quote:: "retinal neurons are initialized with the photoreceptor activations produced by the eye model, while all other neurons start with zero activity"
    - about:: [[visual system model]]
    - note:: The photoreceptor activation is a number set once, not a voltage or a time course.
- The connectome is run as a message-passing network for a fixed number of discrete steps, three by default and two to six in robustness checks, each step standing for one round of synaptic transmission. ^c13
    - kind:: model
    - where:: Methods, Neural network architecture and propagation
    - quote:: "Activity then propagates through the connectome for $N$ discrete steps (default $N=3$; robustness analyses used $N=2$–$6$). Each propagation step represents one round of synaptic transmission across the network."
    - about:: [[synaptic delay]], [[visual system model]]
    - note:: No time unit is given for a step.
- Neurons keep no state between steps: each step computes a new activation only from the incoming synaptic input, as if the neuron fired and reset before the next step. ^c14
    - kind:: model
    - where:: Methods, Neural network architecture and propagation
    - quote:: "neurons do not retain their previous state between propagation steps"
    - about:: [[graded transmission]], [[visual system model]]
    - note:: There is no membrane voltage, no time constant and no adaptation in the model, and no cell of the lamina or medulla is given a response of its own.
- The input a neuron receives from a presynaptic neuron is taken to be proportional to the presynaptic activity and to the number of anatomical synapses between the two. ^c15
    - kind:: model
    - where:: Methods, Neural network architecture and propagation
    - quote:: "We further assume a linear synaptic message function in which the contribution of neuron $j$ is proportional to both its activity and the number of anatomical synapses between the two neurons."
    - about:: [[synapse count]], [[synaptic strength per contact]]
- The activation function of every neuron in the main experiments is tanh, applied to the weighted sum of inputs less a threshold. ^c16
    - kind:: model
    - where:: Methods, Neural network architecture and propagation
    - quote:: "In the main experiments, the activation function $\gamma$ is taken to be $\tanh$."
    - about:: [[spike threshold]], [[visual system model]]
    - note:: Eq. 3 subtracts a threshold, but in the edges-only configuration used in the main text the thresholds are not trained (claim c19) and the text gives no value for them.
- Each synaptic gain is the hyperbolic tangent of a learned parameter, so the effective weight lies between minus one and one times the synapse count, and a synapse can become excitatory or inhibitory during learning. ^c17
    - kind:: model
    - where:: Methods, Neural network architecture and propagation
    - quote:: "so that the learned parameters $\theta_{ji}$ produce effective synaptic weights bounded in the interval $[-1,1]$. This allows synapses to become either excitatory or inhibitory during learning while maintaining numerical stability."
    - about:: [[sign of transmission]], [[synaptic strength per contact]]
    - note:: In the main analyses the sign of a connection is therefore learned and not taken from the transmitter.
- In an alternative configuration the sign of each connection is taken from the transmitter annotations of FlyWire, with gains kept between 0 and 1; this was explored in supplementary experiments and not used in the main analyses. ^c18
    - kind:: model
    - where:: Methods, Synaptic sign constraints
    - quote:: "we incorporate neurotransmitter annotations from the refined FlyWire dataset"
    - quote:: "These variants are explored in supplementary experiments but are not used in the main analyses."
    - about:: [[sign of transmission]]
    - note:: The results of that variant are in the Supplemental Material, which was not given.
- The experiments of the main text train only one gain for each connection (edges-only), with neuronal thresholds fixed and a linear decision layer trained as well. ^c19
    - kind:: model
    - where:: Methods, Synaptic and neuronal plasticity
    - quote:: "Unless otherwise stated, all experiments reported in the main text use the *edges-only* configuration"
    - about:: [[synaptic strength per contact]], [[visual system model]]
- The model has no cell-type-specific dynamics: the same unit and the same rule are used for photoreceptors, lamina, medulla and every other neuron, and a decision is read from the Kenyon cells. ^c20
    - kind:: interpretation
    - where:: Results, A connectome-only model; Methods, Readout locus
    - quote:: "no additional computational units are introduced"
    - about:: [[visual system model]]
    - note:: Our reading of the model as described, not a statement the text makes in these words. The quote is the authors' statement that nothing is added to the graph and the eye geometry.
- With the weights set from measured synapse counts alone and no training, the biological connectome classified a blue or a yellow circle with 92% accuracy. ^c21
    - kind:: model
    - where:: Results, Color discrimination
    - quote:: "even without training, i.e., from measured synapses alone, the accuracy of the biological connectome was $92\%$."
    - about:: [[whole-brain model]], [[visual system model]]
    - note:: Chance is 50%. A check of the model, not of any cell of the eye.
- After training, all five connectome models reach 100% accuracy on colour discrimination. ^c22
    - kind:: model
    - where:: Figure 3 legend, panel a
    - quote:: "all five models reach 100% accuracy"
    - about:: [[visual system model]]
- Shape classification (circle against star) is substantially harder: the biological connectome reaches 64% accuracy, and 70% in the unconstrained random ensemble. ^c23
    - kind:: model
    - where:: Results, Shape discrimination
    - quote:: "the biological model has $64\%$ accuracy, which increases to $70\%$ for models in the unconstrained ensembles"
    - about:: [[visual system model]]
    - note:: Chance is 50%.
- Accuracy at choosing the colour with more dots rises with the ratio of the two numbers, for the biological connectome from 64% at a ratio of 1.5 to 85% at a ratio of 5.0. ^c24
    - kind:: model
    - where:: Results, Numerosity
    - quote:: "for the biological model accuracy increases from $64\%$ at $r=1.5$ to $85\%$ at $r=5.0$"
    - about:: [[visual system model]]
    - note:: Area-controlled condition. Chance is 50%.
- In the biological connectome, activity spreads from the eye to the rest of the brain gradually over the propagation steps, though a large share of neurons (about 80%) is reached in very few steps. ^c25
    - kind:: model
    - where:: Results, Randomized connectome ensembles; Figure 2 legend
    - quote:: "in the biological connectome and in the more biologically plausible randomizations, activity propagates through the network more gradually"
    - quote:: "even though they reach large amounts ( ∼ 80%) of neurons in very few steps"
    - about:: [[network stability]], [[visual system model]]
    - note:: The 80% in the legend is said of the constrained networks as a group, the biological one among them, read from the legend and not from a table. A neuron counts as active when its activation exceeds a small tolerance whose value is not given in the text.
- The input images for the tasks are 512 by 512 pixels, rendered according to the eye's retinotopic sampling. ^c26
    - kind:: model
    - where:: Methods, Computational tasks and stimuli
    - quote:: "synthetic $512\times512$ images rendered according to the eye’s retinotopic sampling"
    - about:: [[retinotopic map]], [[visual system model]]
    - note:: No luminance scale, contrast or time course of the stimulus is given.

## Leads

- Spectral sensitivities of the photoreceptors, taken from Paulk et al. 2013 (cited in the text as paulk_vision_2013; Methods, Spectral channels) and the ommatidial layout (Wernet et al. 2004, wernet_building_2004): to be read there.
- The eye model itself, "a realistic model of the compound eye" (Nern et al. 2025, nern_connectome-driven_2025): the source of the eye geometry, to be read there.
- Spectral channel and colour vision (Rister et al. 2007; Schnaitmann et al. 2018): cited for angular and spectral resolution, to be read there.
- Variants with other nonlinearities, thresholds learned and transmitter signs, and the number of propagation steps: in the Supplemental Material, not given.
- Future models with "graded responses, firing-rate dynamics, relaxation times" are named in the Discussion as an extension; no such model is given here.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://arxiv.org/abs/2610.10023
- Directory: paper/
    - `2610.10023.pdf`: arXiv's PDF, from https://arxiv.org/pdf/2610.10023
    - `2610.10023.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **Not compared with the pages**: a PDF's text can give signs, tables and formulas wrongly.
    - `source/2610.10023.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2610.10023, unpacked in `source/unpacked/` (6 files). Nothing in it was run.
    - `2610.10023.source.md`: **the transcription to read for maths and tables**, made from the authors' LaTeX (`main.tex`) with `uv run transcribe tex`. Its maths and tables are the authors' own text, not read from the page. What the tool reported:
        - citations written as numbers: 41
        - citation keys that no bibliography has: 40
        -     SupplementalMaterial
        -     aso_mushroom_2014
        -     atanas_brain-wide_2023
        -     barabasi_genetic_2020
        -     bengochea_numerical_2023
        -     bullmore_economy_2012
        -     chen_data_based_2022

### Data and code

- The article's own statement, as the file has it: "The primary connectivity data used in this study are from the FlyWire FAFB v783 whole-brain connectome release [39]. The neuron annotations correspond to FlyWire annotations release v2.1.0, available at https://github.com/flyconnectome/flywire\_annotatio ns/releases/tag/v2.1.0. Supporting processed biological and randomized connectome graphs, the retinal-neuron coordinate mapping, trial-level prediction files, and numericaldiscrimination source-data tables are available on Zenodo [40] under a CC BY 4.0 license. No human or sensitive data were used. The custom code used in this study is publicly available without access restrictions. The exact version of the study-specific training, analysis, and figure-generation pipeline is available at https://github.com/eudald-seeslab/connectome/tree/93476a27692cc5a 2e8e4c0ea0f1ec398ab5ae50d. The exact version of the core connectome model and training infrastructure is available at https://github.com/eudald-seeslab/train-your-fly/t ree/733a8bdb80cb68089d63f8af803a6180c0c67405. The stimulus-generation tools are available at https://github.com/eudald-seeslab/cogstim/tree/3979e2b0377a17df32 9fbdb369f0012c23d7c222. - [1] L. K. Scheffer and I. A. Meinertzhagen, A connectome is not enough - what is still needed to understand the brain of drosophila?, Journal of Experimental Biology 224, jeb242740 (2021), https://journals.biologists.com/jeb/article-pdf/224/21/jeb242740/2110424/jeb242740.pdf. - [2] A. A. Atanas, J. Kim, Z. Wang, E. Bueno, M. Becker, D. Kang, J. Park, T. S. Kramer, F. K. Wan, S. Baskoylu, U. Dag, E. Kalogeropoulou, M. A. Gomes, C. Estrem, N. Cohen, V. K. Mansinghka, and S. W. Flavell, Brain-wide representations of behavior spanning multiple timescales and states in c. elegans, Cell 186, 4134 (2023), publisher: Elsevier. - [3] S. Dorkenwald, A. Matsliah, A. R. Sterling, P. Schlegel, S.-c. Yu, C. E. McKellar, A. Lin, M. Costa, K. Eichler, Y. Yin, W. Silversmith, C. Schneider-Mizell, C. S. Jordan, D. Brittain, A. Halageri, K. Kuehner, O. Ogedengbe, R. Morey, J. Gager, K. Kruk, E. Perlman, R. Yang, D. Deutsch, D. Bland, M. Sorek, R. Lu, T. Macrina, K. Lee, J. A. Bae, S. Mu, B. Nehoran, E. Mitchell, S. Popovych, J. Wu, Z. Jia, M. A. Castro, N. Kemnitz, D. Ih, A. S. Bates, N. Eckstein, J. Funke, F. Collman, D. D. Bock, G. S. X. E. Jefferis, H. S. Seung, and M. Murthy, Neuronal wiring diagram of an adult brain, Nature 634, 124 (2024), publisher: Nature Publishing Group. - [4] P. Schlegel, Y. Yin, A. S. Bates, S. Dorkenwald, K. Eichler, P. Brooks, D. S. Han, M. Gkantia, M. dos Santos, E. J. Munnelly, G. Badalamente, L. Serratosa Capdevila, V. A. Sane, A. M. C. Fragniere, L. Kiassat, M. W. Pleijzier, T. Stürner, I. F. M. Tamimi, C. R. Dunne, I. Salgarella, A. Javier, S. Fang, E. Perlman, T. Kazimiers, S. R. Jagannathan, A. Matsliah, A. R. Sterling, S.-c. Yu, C. E. McKellar, M. Costa, H. S. Seung, M. Murthy, V. Hartenstein, D. D. Bock, and G. S. X. E. Jefferis, Whole-brain annotation and multi-connectome cell ty"
- https://github.com/flyconnectome/flywire_annotatio: not cloned (it may be private or gone): https://github.com/flyconnectome/flywire_annotatio
- https://github.com/eudald-seeslab/connectome/tree/93476a27692cc5a: cloned into `repo/connectome/` at d6e6f101ad1c7c0cf3609d83c295755a696258c9 (2026-09-14), 105 MB, licence file `LICENSE`. Not run.
- https://github.com/eudald-seeslab/train-your-fly/t: cloned into `repo/train-your-fly/` at fec9439ae330c5838fe4301ceda1a9a6f4fab362 (2026-09-14), 6 MB, licence file `LICENSE`. Not run.
- https://github.com/eudald-seeslab/cogstim/tree/3979e2b0377a17df32: cloned into `repo/cogstim/` at 7eb4f13c717a171b1ce62b78945a6d1db47b8606 (2026-10-18), 2 MB, licence file `LICENCE`. Not run.
- https://journals.biologists.com/jeb/article-pdf/224/21/jeb242740/2110424/jeb242740.pdf: named in the statement; not fetched.

### Still wanted

- https://github.com/flyconnectome/flywire_annotatio: not cloned (it may be private or gone): https://github.com/flyconnectome/flywire_annotatio
