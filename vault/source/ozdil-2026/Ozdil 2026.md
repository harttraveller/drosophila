---
kind: source
key: ozdil-2026
title: "Centralized brain networks controlling antennal grooming coordination"
authors: Özdil PG, Arreguit J, C.S., F.H., Ijspeert AJ, Ramdya P (the text gives only initials for C.S. and F.H.)
year: 2026
journal: Nature Communications
doi: 10.1038/s41467-026-72152-x
stage: partial
text: paper/PMC13314972.md, data/supplementary/41467_2026_72152_MOESM20_ESM.md
conditions: Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.
read: 2026-11-20, for the model's footing; Results (the sections on the network and its simulation), Discussion and Methods (connectome-constrained modelling, adjacency matrix, model parameters, screens), and the authors' reply to the reviewers (the passage on free parameters); from the publisher's XML. The behavioural and biomechanical sections were skimmed and left out.
---
Flies were made to groom their antennae (by light on Johnston's organ neurons, or by an air puff) and the movements of head, antennae and forelegs were measured. From the female brain connectome the authors built a network of 827 neurons around the antennal grooming neurons and made it a leaky-integrator model with the sign set by the predicted transmitter and the strength by the log of the synapse count. They trained it to reproduce head and antennal movement, screened it by activating and silencing neurons, and tested one prediction (the inhibitory neurons c23) in flies.

## Conditions

- Animal: female adult *Drosophila melanogaster*, raised at 25 °C and 50% humidity on a 12 h light-dark cycle; 3 to 5 days after eclosion; tested between Zeitgeber times 4 and 10. Fed all-trans-retinal for two days before the optogenetic experiments.
- Behaviour: tethered by a wire to the thorax, on an air-supported foam ball, in the dark at 25 °C, at least about 30 minutes after tethering. Antennal grooming elicited by 2 to 3 s of 617 nm light (about 6.0 mW/mm²) on *aJO-GAL4-1 > CsChrimson* flies, or by an air puff (70 mL/min). No neuron was recorded from; the only experiment on the fly's neurons is the activation of c23 (*SS35281-splitGAL4 > UAS-CsChrimson*, n = 5; controls n = 4).
- Model: built on the FlyWire adult female brain (FAFB, snapshot 783, synapse predictions of Buhmann 2021), with the neurotransmitter of each neuron taken as the one most often predicted. Trained on head and antennal pitch from 10 leg-amputated flies, about 22 trials each, 412 trials in all, with stimuli of 0.5 to 3 s steps and 5, 10 and 20 Hz pulses; simulated at 1 ms resolution; 30 random seeds.
- The model's numbers are in a trained, not a measured, form: the source's text gives their initial values and ranges, and not the trained values.
- The sections on grooming kinematics, the biomechanical replay and the amputation experiments are not claimed here.

## Claims

- Each neuron of the network is a leaky integrator whose voltage is driven by its resting potential, by the weighted rectified voltages of its presynaptic neurons, by an external input and by noise. ^c01
    - kind:: model
    - where:: Results, "Simulating a connectome-derived antennal grooming network"; Methods, "Model parameters and training", Eq. 5
    - quote:: "each neuron is modeled as a leaky integrator"
    - quote:: "\sum_{i=0}^Nw_{i,j}f(v_i(t))+I_j^{ext}(t)+\xi (t) \tag{5}"
    - about:: [[whole-brain model]], [[membrane time constant]]
    - note:: The model is the flyvis one (Lappalainen 2024) taken over to the grooming network. It has no spikes, no refractory period and no synaptic time course of its own.
- The only neurons that receive an external input are the Johnston's organ neurons JO-C, JO-E and JO-F (the optogenetic stimulus and fictive sensory feedback); every other neuron has none, so nothing drives it but the network and noise. ^c02
    - kind:: model
    - where:: Methods, "Model parameters and training"
    - quote:: "Mechanosensory neurons JO-C/E/F receive an external input"
    - quote:: "for other neurons in the network external input is zero"
    - about:: [[whole-brain model]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Each neuron has intrinsic noise drawn from a normal distribution with mean 0 and the second parameter 0.01 (as the source writes it, N(0,0.01)). ^c03
    - kind:: model
    - where:: Methods, "Model parameters and training"
    - quote:: "Each neuron also has an intrinsic noise $\xi \sim \mathcal{N}(0,0.01)$"
    - about:: [[whole-brain model]], [[ongoing brain activity]]
    - note:: The source does not say whether 0.01 is a variance or a standard deviation, nor the unit.
- A neuron's release is its voltage rectified at zero, f(x) = max(0, x): a graded output, with no spike. ^c04
    - kind:: model
    - where:: Methods, "Model parameters and training"
    - quote:: "We used rectified-linear unit (ReLU) to model neurotransmitter release *f*(*x*) = *max*(0, *x*)."
    - about:: [[graded transmission]], [[spike threshold]]
    - note:: A neuron whose voltage is above zero releases, so a neuron resting above zero is not silent. The source's resting potential starts at 40 (see the next claims).
- Resting potentials are first drawn from a normal distribution with mean 40 mV and standard deviation 5 mV, with a floor of 0 mV, and are then trained; neurons of the same cluster share one. ^c05
    - kind:: model
    - where:: Methods, "Model parameters and training"
    - quote:: "v_j^{rest}\sim \mathcal{N}(\mu =40\;mV,\sigma =5\;mV)$, clamped to a minimum of 0 mV to prevent excessive positive bias in neurons"
    - quote:: "shared among neurons of the same cell-type"
    - about:: [[resting membrane potential]], [[whole-brain model]]
    - note:: The mV are the source's own unit for the model's voltage; the text does not say they correspond to a measured potential. No trained value is given in the text.
- The membrane time constant is set to 30 ms for every neuron at the start of training, is trained, and is kept between 0 and 150 ms. ^c06
    - kind:: model
    - where:: Methods, "Model parameters and training"
    - quote:: "The membrane time constant was uniformly initialized to 30 ms for all neurons and constrained to remain within the range [0, 150 ms]."
    - about:: [[membrane time constant]], [[whole-brain model]]
    - note:: Shared within a cluster, as the resting potential is. No trained value is given in the text.
- The weight of a connection is the sign of the sending neuron's transmitter, times a trained non-negative strength, times the natural logarithm of the average synapse count between the two cell types. ^c07
    - kind:: model
    - where:: Methods, "Model parameters and training", Eq. 6
    - quote:: "w_{i,j}=\sigma_{i,j}\alpha_iN_{i,j}^{\mathrm{syn}\_\mathrm{count}} \tag{6}"
    - quote:: "is the natural logarithm of the average synaptic count between cell types *i* to *j*"
    - about:: [[synaptic strength per contact]], [[synapse count]], [[whole-brain model]]
    - note:: The count enters as a logarithm and as a cell-type average, not as a number of contacts; the trained strength then scales it.
- The strength starts at 0.1 divided by the log synapse count, so that each connection's weight starts at 0.1 times its sign, whatever its count. ^c08
    - kind:: model
    - where:: Methods, "Model parameters and training", Eq. 7
    - quote:: "\sigma_{i,j}=\frac{0.1}{N_{i,j}^{\mathrm{syn}\_\mathrm{count}}} \tag{7}"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: Our arithmetic: the product of Eq. 6 and Eq. 7 at the start is 0.1 for every connection, so that the synapse count has no effect on the initial weights; it matters only once the strengths are trained.
- The sign rule: GABA and glutamate neurons are inhibitory, acetylcholine and dopamine neurons excitatory. ^c09
    - kind:: model
    - where:: Methods, "Model parameters and training"
    - quote:: "We assigned both GABA and Glutamate to be inhibitory"
    - quote:: "We assigned Acetylcholine and Dopamine to be excitatory."
    - about:: [[sign of transmission]], [[glutamate]], [[GABA]], [[acetylcholine]], [[dopamine]], [[glutamate receptors]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Serotonin, octopamine and histamine are not assigned in the text. The authors cite Liu and Wilson 2013 for glutamate as inhibitory, in the olfactory system; they do not test it here.
- The transmitter of a neuron is the one most often predicted for it, and is used for all its connections. ^c10
    - kind:: model
    - where:: Methods, "Connectivity analysis"
    - quote:: "we assigned the most commonly predicted neurotransmitter to each neuron and applied it uniformly to all of its connections"
    - about:: [[sign of transmission]], [[cotransmission]]
    - note:: One transmitter to a neuron, so cotransmission is not represented. The text says the rule did not apply to neurons without axon terminals in the brain.
- Neurons of a cluster are all excitatory or all inhibitory; the clustering was chosen so that this holds. ^c11
    - kind:: model
    - where:: Methods, "Adjacency matrix preparation"; "Identifying network motifs"
    - quote:: "to ensure that the resulting clusters are biologically meaningful (i.e., each cluster is either excitatory or inhibitory)"
    - about:: [[sign of transmission]], [[whole-brain model]]
- The 827 neurons are grouped by the similarity of their connections into 104 clusters, and the neurons of a cluster share every neuron parameter and every synaptic strength. ^c12
    - kind:: model
    - where:: Methods, "Adjacency matrix preparation"; Reply to the reviewers
    - quote:: "In total, we obtained 104 clusters, reducing the number of node type 8-fold (from 852)."
    - quote:: "Neurons within a group share all neuronal parameters, including synaptic strengths."
    - about:: [[whole-brain model]], [[synaptic strength per contact]]
    - note:: The count is 827 neurons in Results and 852 in Methods; the text does not reconcile them (the 852 may include the extra pairs added in the symmetrised network).
- The trained model has 208 parameters for neuron dynamics (a resting potential and a time constant for each of 104 clusters) and 624 for weights, 832 in all; it is trained by backpropagation through time with AMSGrad, learning rate 10⁻⁴, batch size 16, 5000 iterations, at a 1 ms time step. ^c13
    - kind:: model
    - where:: Methods, "Model parameters and training"; "Preparing the training dataset"
    - quote:: "104 × 2 = 208 open parameters for neuronal dynamics and 624 (number of unique connections between cell types) open parameters for weights, giving a total of 832 parameters"
    - quote:: "learning rate of 10<sup>−4</sup> and batch size of 16 over 5000 iterations"
    - quote:: "Since the model was simulated at a 1 ms resolution"
    - about:: [[whole-brain model]]
- The model is trained so that the movement read from motor-neuron voltages matches measured head and antennal pitch; the measured data are from flies being stimulated, and the loss counts only the stimulus periods. ^c14
    - kind:: model
    - where:: Methods, "Preparing the training dataset"
    - quote:: "To ensure that the loss was calculated only during optogenetic stimulation, we constructed a “mask” to indicate the start and end of stimulation"
    - about:: [[whole-brain model]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: So what the model does when nothing drives it is not constrained by the training.
- The model was checked against measured head and antennal movement on held-out trials; training converged to small loss values in all 30 seeds. ^c15
    - kind:: model
    - where:: Results, "Simulating a connectome-derived antennal grooming network"
    - quote:: "We performed training across thirty random seeds and confirmed convergence in all cases to small loss values"
    - about:: [[whole-brain model]]
    - note:: The text gives no number for the loss or the correlation in the sections read; the figures (Supplementary Fig. 10D) were not looked at.
- Networks with the connection counts symmetrised to the larger of each left-right pair, or shuffled in their targets, had the smallest test errors; the network with the smaller count of each pair did worst; the unsymmetrised connectome was in between. ^c16
    - kind:: model
    - where:: Methods, "Adjacency matrix preparation"; Supplementary Fig. 10C
    - quote:: "the shuffled and maximum connection networks, which had the highest number of open parameters, achieved the smallest test errors"
    - quote:: "the network with the minimum number of connections, and thus the fewest open parameters, performed the worst"
    - quote:: "Notably, the original connectome network’s performance was between the maximum and minimum connection networks"
    - about:: [[whole-brain model]], [[synapse count]]
    - note:: A network with its connections shuffled (transmitter identity kept) fits the training data as well as the real wiring, so the fit does not show that the particular wiring is what is needed. The authors read the result as a trade-off of model complexity.
- The left and right brain hemispheres differ in synapse counts for neurons that are paired, which the authors attribute to biological variability and to imperfections of the dataset. ^c17
    - kind:: anatomy
    - where:: Results; Methods, "Adjacency matrix preparation"
    - quote:: "we observed differences in synaptic connectivity between the left and right hemispheres, likely due to biological variability and imperfections in the connectome dataset"
    - about:: [[synapse count]]
    - note:: No size of the difference is given in the text read.
- The antennal grooming network has 827 neurons and 2195 connected pairs, a sparsity of 0.3%. ^c18
    - kind:: anatomy
    - where:: Results, "A centralized brain network links multiple motor modules"
    - quote:: "Our final antennal grooming network consists of 827 neurons with sparse connectivity (2195 connected neuron pairs or 0.3% sparsity)"
    - about:: [[synapse count]], [[whole-brain model]]
    - note:: A network picked out of the brain around a set of neurons, not the whole brain. The wiring is included for neuron types having at least 5% of the input or output in the network.
- By the predicted transmitter, about 77% of the neurons of the network are excitatory but they give about 55% of its synapses, so inhibitory neurons give more synapses each. ^c19
    - kind:: anatomy
    - where:: Results, "A centralized brain network links multiple motor modules"; Figure 4F
    - quote:: "of neurons are excitatory, they contribute only  ~ 55% of synapses"
    - about:: [[sign of transmission]], [[synapse count]], [[tonic inhibition]]
    - note:: In a network selected around grooming neurons; the authors say it agrees with a previous finding (their reference 53).
- The fictive sensory feedback to JO-C and JO-E is the antennal movement delayed by 40 ms, to stand for the sensorimotor delay. ^c20
    - kind:: model
    - where:: Methods, "Preparing the training dataset"
    - quote:: "we introduced a 40 ms time delay to emulate the sensorimotor delay between the creation of motor commands and their reception by mechanosensory neurons"
    - about:: [[synaptic delay]]
    - note:: A delay of the loop through the body, not of a synapse. The model's synapses have no delay of their own in the text.
- In 6 of the 30 trained models (10, 11, 13, 16, 22, 23) the motor neuron aMN4 responded on the side opposite to the more strongly stimulated antenna; the other models were not used for the screen. ^c21
    - kind:: model
    - where:: Results, "A computational perturbation screen identifies key neurons for grooming"
    - quote:: "because in six models aMN4 neurons consistently exhibited contralateral responses to asymmetric JO-F input (models 10, 11, 13, 16, 22, and 23"
    - about:: [[whole-brain model]]
    - note:: The models differ in their trained parameters, so the behaviour of the network depends on the trained values, which the text does not list.
- In the three models studied further (11, 16 and 22), a slight asymmetry of the left and right JO-F input gave a fully unilateral aMN4 response, and equal input gave no aMN4 activity. ^c22
    - kind:: model
    - where:: Results, "A computational perturbation screen identifies key neurons for grooming"
    - quote:: "even slight input asymmetries nevertheless result in fully unilateral aMN4 responses"
    - quote:: "no aMN4 activity during bilaterally symmetric JO-F input"
    - about:: [[whole-brain model]], [[network stability]]
    - note:: The authors choose these three models because they show this; a winner-take-all behaviour of the network that they interpret as action selection.
- The input to JO-F in the screens is a pair of current values (left, right), for instance (1.5, 1.5) for symmetric input, (3, 5) for the silencing screen, and (10, 0) added to one neuron in the activation screen, for 2 s. ^c23
    - kind:: model
    - where:: Methods, "Computational neural activation and silencing experiments"
    - quote:: "we simultaneously delivered bilaterally symmetric input (left: 1.5, right: 1.5) to the JO-F neurons and unilateral input (left: 10, right: 0) to each neuron in the network for 2 s"
    - quote:: "An bilaterally asymmetric step input (left: 3, right: 5) was then given to JO-F neurons."
    - about:: [[whole-brain model]]
    - note:: No unit is given. An input held on named neurons is a condition of an experiment on the model, not part of the model.
- A neuron is silenced in the model by setting all its postsynaptic connections to zero. ^c24
    - kind:: model
    - where:: Methods, "Computational neural activation and silencing experiments"
    - quote:: "we bilaterally silenced neurons by setting all of their post-synaptic connections to zero"
    - about:: [[whole-brain model]]
- Global network activity after a silencing is the number of neurons whose activity during stimulation is more than five times its value in the intact network; neurons that decreased are not counted. ^c25
    - kind:: definition
    - where:: Methods, "Computational neural activation and silencing experiments"; Figure 6F legend
    - quote:: "Neurons with mean activity more than five times the intact network activity during stimulation were labeled as ‘highly active.’"
    - quote:: "this metric did not account for neurons that decreased global network activity after silencing"
    - about:: [[network stability]]
- In the model, silencing the inhibitory clusters WED and c6 amplified network activity more widely, in all seeds. ^c26
    - kind:: model
    - where:: Results, "A computational perturbation screen identifies key neurons for grooming"; Figure 6F
    - quote:: "silencing the inhibitory neurons/clusters WED and c6 also more globally amplified network activity"
    - about:: [[network stability]], [[tonic inhibition]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: Inhibition holds the activity of the driven network down; no runaway or saturation of the whole network is reported, and the text does not say whether any inhibitory neuron is active without input.
- Some neurons or clusters of the model (the inhibitory DN52 and c62, and the neck premotor cluster c64) are inactive in the intact network during JO-F stimulation, and others were not effective when silenced, which the authors put down to redundancy or to inactivity. ^c27
    - kind:: model
    - where:: Results, "A computational perturbation screen identifies key neurons for grooming"; "Coupled circuit motifs enable robust unilateral coordination"
    - quote:: "because they are normally inactive during JO-F stimulation"
    - quote:: "This may be due to redundancy in the network or inactivity during JO-F stimulation in the unperturbed network."
    - about:: [[ongoing brain activity]], [[whole-brain model]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: A part of the model is silent even while its inputs are driven; what it does with no input is not shown.
- The authors say that grooming evoked by an air puff typically went on after the puff ended, in the flies without light on c23. ^c28
    - kind:: observation
    - where:: Results, "Coupled circuit motifs enable robust unilateral coordination"; Figure 7D, E
    - quote:: "in the absence of optogenetic stimulation, antennal grooming typically persisted beyond the duration of the air puff"
    - about:: [[spontaneous behaviour]], [[ongoing brain activity]]
    - note:: A 1 s puff; the duration of the persistence is not given in the text read. A leaky integrator with a time constant of 30 ms, as the model starts, would not by itself go on after its input.
- Activating the c23 neurons (inhibitory in the model) with light for 3 s in flies already grooming made the antenna-foreleg distance rise and held it so, which means that grooming was suppressed, in some cases with a change to other behaviours such as foreleg rubbing. ^c29
    - kind:: measurement
    - where:: Results, "Coupled circuit motifs enable robust unilateral coordination"; Figure 7D, E
    - quote:: "optogenetic neuronal activation produced a sustained increase in antenna-foreleg distance, indicating a suppression of antennal grooming"
    - about:: [[sign of transmission]], [[tonic inhibition]]
    - conditions:: SS35281-splitGAL4 > UAS-CsChrimson, n = 5 flies; negative control UAS-CsChrimson only, n = 4; 1 s air puff, then 3 s light.
    - note:: The check of one model prediction against the fly. The text does not name the transmitter of c23 in the passages read; the sign in the model is from its predicted transmitter.
- The authors take c23 ('asteroid') neurons to inhibit one another reciprocally, and to inhibit their ipsilateral excitatory circuit and the targeted antenna's aMN4. ^c30
    - kind:: interpretation
    - where:: Results, "Coupled circuit motifs enable robust unilateral coordination"
    - quote:: "c23 neurons across the brain also reciprocally inhibit one another, a competitive inhibition motif commonly associated with decision-making and action selection"
    - about:: [[sign of transmission]], [[tonic inhibition]]
    - note:: The wiring is from the connectome, the strengths and the dynamics from the trained model; the motif is the authors' reading of the model, tested only by the c23 activation.
- The authors designed the free parameters so that they start in plausible ranges, to keep any group of neurons from dominating the network by abnormally high activity at the start. ^c31
    - kind:: model
    - where:: Reply to the reviewers (Supplementary, peer review file)
    - quote:: "This prevents single neuronal groups from dominating network dynamics by, for instance, having initially abnormally high neural activity."
    - about:: [[network stability]], [[whole-brain model]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
    - note:: A measure the authors took against runaway activity; they report no runaway they had to correct.

## Leads

- Liu and Wilson 2013, "Glutamate is an inhibitory neurotransmitter in the *Drosophila* olfactory system", PNAS 110, 10294-10299: the authors' basis for glutamate as inhibitory.
- Lappalainen JK et al. 2024, "Connectome-constrained networks predict neural activity across the fly visual system", Nature 634, 1132-1140: the model, the weights (sign times log count) and the initial values the authors took over; read there for what is the model's and what is theirs.
- Shiu PK et al. 2024, "A *Drosophila* computational brain model reveals sensorimotor processing", Nature 634, 210-219 (their reference 48): the other connectome model they name.
- Lin A et al. 2024, "Network statistics of the whole-brain connectome of *Drosophila*", Nature 634, 153-165 (their reference 53), for the share of synapses given by inhibitory neurons; and Schlegel P et al. 2024 or Dorkenwald S et al. 2024 (their reference 22) for the statement that connections giving more than 1.1% of a neuron's inputs are 90% more likely to be preserved across brains.
- Eckstein N et al. 2024, "Neurotransmitter classification from electron microscopy images at synaptic sites in *Drosophila melanogaster*", Cell 187, 2574-2594: the source of the transmitter predictions the model uses.
- Syed DS, Ravbar P, Simpson JH 2026, "Inhibitory circuits control leg movements during *Drosophila* grooming", eLife 14, RP106446: inhibitory circuits in grooming.
- Sterne GR et al. 2021 (their reference 65), for the c23 neurons called asteroid.
- Supplementary Information (MOESM1) was not quoted: Supplementary Fig. 10C, D (test errors), Supplementary Fig. 11 (activity traces of the intact network) and Supplementary Fig. 13 (the unsymmetrised network, which they say is biased to one side under symmetric input) hold results on the matter that are in pictures.
- The trained parameter values (time constants, resting potentials, weights) are in the authors' repository (`repo/antennal-grooming/`) and the Dataverse set (`data/dataverse-n8ittg/`), not in the text.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41467-026-72152-x
- By Europe PMC's record: Centralized brain networks controlling antennal grooming coordination. *Nature communications*, 2026. Open access: yes, licence cc by-nc-nd.
- Directory: paper/
    - `PMC13314972.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13314972.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 27, of which displayed: 11
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC13314972.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41467-026-72152-x.pdf`: the journal's PDF, from https://www.nature.com/articles/s41467-026-72152-x.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 34 files, 198.1 MB. 14 are images (the article's figures among them).
- The other files: `41467_2026_72152_MOESM10_ESM.mp4`, `41467_2026_72152_MOESM11_ESM.mp4`, `41467_2026_72152_MOESM12_ESM.mp4`, `41467_2026_72152_MOESM13_ESM.mp4`, `41467_2026_72152_MOESM14_ESM.mp4`, `41467_2026_72152_MOESM15_ESM.mov`, `41467_2026_72152_MOESM16_ESM.mov`, `41467_2026_72152_MOESM17_ESM.mp4`, `41467_2026_72152_MOESM18_ESM.xlsx`, `41467_2026_72152_MOESM19_ESM.pdf`, `41467_2026_72152_MOESM1_ESM.pdf`, `41467_2026_72152_MOESM20_ESM.pdf`, `41467_2026_72152_MOESM2_ESM.pdf`, `41467_2026_72152_MOESM3_ESM.mp4`, `41467_2026_72152_MOESM4_ESM.mp4`, `41467_2026_72152_MOESM5_ESM.mp4`, `41467_2026_72152_MOESM6_ESM.mp4`, `41467_2026_72152_MOESM7_ESM.mp4`, `41467_2026_72152_MOESM8_ESM.mp4`, `41467_2026_72152_MOESM9_ESM.mp4`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are available at: (https://dataverse.harvard.edu/dataverse/ozdil_2024_antennal_grooming). This repository includes behavioral recordings used in Fig. 1, Fig. 3, Fig. 7, Supplementary Fig. 1, Supplementary Fig. 2, Supplementary Fig. 3, Supplementary Fig. 6, Supplementary Fig. 12; trained DeepLabCut networks to perform 2D pose estimation; a table representing the antennal grooming network used in Fig. 4. Raw behavioral videos are available upon request from the authors and are omitted here due to storage limitations. Code availabilityCode is available at: https://github.com/NeLy-EPFL/antennal-grooming. Data Availability StatementData are available at: (https://dataverse.harvard.edu/dataverse/ozdil_2024_antennal_grooming). This repository includes behavioral recordings used in Fig. 1, Fig. 3, Fig. 7, Supplementary Fig. 1, Supplementary Fig. 2, Supplementary Fig. 3, Supplementary Fig. 6, Supplementary Fig. 12; trained DeepLabCut networks to perform 2D pose estimation; a table representing the antennal grooming network used in Fig. 4. Raw behavioral videos are available upon request from the authors and are omitted here due to storage limitations.Code is available at: https://github.com/NeLy-EPFL/antennal-grooming."
- https://github.com/NeLy-EPFL/antennal-grooming: cloned into `repo/antennal-grooming/` at 65787ac7fa35aa5520addb6d3e4ac27887bbaf60 (2026-05-04), 72 MB, licence file `LICENSE`. Not run.
- 10.7910/DVN/N8ITTG: Dataverse (dataverse.harvard.edu): fetched into `data/dataverse-n8ittg/`: 74 files, 5,243 MB, sizes as recorded
- https://dataverse.harvard.edu/dataverse/ozdil_2024_antennal_grooming: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41467_2026_72152_MOESM19_ESM.pdf` → `41467_2026_72152_MOESM19_ESM.md` beside it: 10,515 characters from 4 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 1 and 3 of 4, by a helper. The journal's reporting form. One sentence the Markdown lacked put in ('Blinding was not implemented in this study.'); one dilution right as it stood.
- `data/supplementary/41467_2026_72152_MOESM1_ESM.pdf` → `41467_2026_72152_MOESM1_ESM.md` beside it: 26,325 characters from 19 pages. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 6 of 19, by a helper. '1.6 × 10-4' written as 1.6 × 10⁻⁴.
- `data/supplementary/41467_2026_72152_MOESM20_ESM.pdf` → `41467_2026_72152_MOESM20_ESM.md` beside it: 145,312 characters from 45 pages; 1 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 8, 27 and 45 of 45, by a helper. The correspondence with the reviewers. One colon, in a reference: all right as they stood; nothing changed.
- `data/supplementary/41467_2026_72152_MOESM2_ESM.pdf` → `41467_2026_72152_MOESM2_ESM.md` beside it: 9,815 characters from 5 pages.
