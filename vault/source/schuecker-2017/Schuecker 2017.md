---
kind: source
key: schuecker-2017
title: "Fundamental Activity Constraints Lead to Specific Interpretations of the Connectome"
authors: Schuecker J, Schmidt M, van Albada SJ, Diesmann M, Helias M
year: 2017
journal: PLoS Computational Biology 13(2):e1005179
doi: 10.1371/journal.pcbi.1005179
stage: partial
text: paper/PMC5287462.md
conditions: A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.
read: 2026-11-20, for the model's footing; the whole text (abstract, results, discussion, methods, Table 1, figure legends), from the publisher's XML. No figure looked at.
---
A mean-field theory of a published multi-area spiking model of macaque visual cortex shows that the model's low-activity state is bistable with a high-activity state, and finds the smallest changes to connection counts that keep the low-activity state globally stable while raising the rates of silent populations. The constraints used are only that no population is silent and that the network does not run away. It is a cortical model, so it bears on the fly's model as an account of how a connectome-built network of identical integrate-and-fire neurons goes silent in some places and runs away when its drive is raised.

## Conditions

- Model, not an animal: leaky integrate-and-fire neurons with exponentially decaying postsynaptic currents; 32 areas of macaque visual cortex (FV91 parcellation), each of 4 layers (2/3, 4, 5, 6) with an excitatory and an inhibitory population (area TH has 3 layers).
- Built on: a cortical microcircuit model (Potjans and Diesmann 2014), retrograde tracing data (fraction of labelled neurons, FLN) and CoCoMac binary data; missing inputs replaced by Poisson spike trains.
- Parameters of the neuron and synapse are in Table 1; the claims below give each one.
- Spiking simulations in NEST 2.8.0 with a time step of 0.1 ms and exact integration of the subthreshold dynamics; the theory is the diffusion approximation (Fokker-Planck) for stationary rates.
- What it was checked against: the authors had "sparse" experimental data on rates in cortex; the aim was only to keep every population above 0.05 spikes/s and below 30 spikes/s. No fit to data.
- Numbers of animals: none.

## Claims

- Every neuron is a leaky integrate-and-fire neuron whose synaptic currents decay exponentially. ^c01
    - kind:: model
    - where:: Methods
    - quote:: "we model single cells as leaky integrate-and-fire model (LIF) neurons"
    - about:: [[whole-brain model]]
    - note:: The sentence in Methods reads "we model single cells as leaky integrate-and-fire model neurons with exponentially decaying postsynaptic currents".
- All neurons in one population are given identical parameters. ^c02
    - kind:: model
    - where:: Results, "Global stability in a simple network"
    - quote:: "All neurons in one population have identical parameters, so that we can describe the network activity in terms of population-averaged firing rates"
    - about:: [[whole-brain model]]
- The membrane time constant is 10 ms, the same for every neuron. ^c03
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "10 ms"
    - quote:: "membrane time constant"
    - about:: [[membrane time constant]]
- The absolute refractory period is 2 ms. ^c04
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "2 ms"
    - quote:: "absolute refractory period"
    - about:: [[refractory period]]
- The postsynaptic current has a time constant of 0.5 ms. ^c05
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "0.5 ms"
    - quote:: "postsynaptic current time constant"
    - about:: [[synaptic time constant]]
- The membrane capacity is 250 pF. ^c06
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "250 pF"
    - quote:: "membrane capacity"
    - about:: [[membrane capacitance]]
- The reset potential is -65 mV and the leak potential is -65 mV. ^c07
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "−65 mV"
    - quote:: "reset potential"
    - quote:: "leak potential"
    - about:: [[resting membrane potential]]
    - note:: Table 1 gives the same value, −65 mV, in the rows for the reset potential and the leak potential.
- The firing threshold is fixed at -50 mV. ^c08
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "−50 mV"
    - quote:: "fixed firing threshold"
    - about:: [[spike threshold]]
- A spike resets the potential to the reset value, where it is held for the refractory period. ^c09
    - kind:: model
    - where:: Methods
    - quote:: "Whenever the membrane potential *V* crosses the threshold *θ*, the neuron emits a spike and *V* is reset to the potential *V*<sub>r</sub>, where it is clamped during *τ*<sub>r</sub>."
    - about:: [[refractory period]], [[spike threshold]]
- Excitatory synaptic strength is 87.8 pA with a spread of 8.8 pA. ^c10
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "87.8 ± 8.8 pA"
    - quote:: "excitatory synaptic strength"
    - about:: [[synaptic strength per contact]]
- Inhibitory synaptic strength is given relative to the excitatory one, as a factor g of -16 in the original model and -11 after the connectivity was modified. ^c11
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "−16 (Fig 3)−11 (Fig 9)"
    - quote:: "relative inhibitory synaptic strength"
    - about:: [[synaptic strength per contact]], [[sign of transmission]]
- Local excitatory transmission delay is 1.5 ms with a spread of 0.75 ms; local inhibitory delay is 0.75 ms with a spread of 0.375 ms. ^c12
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "1.5 ± 0.75 ms"
    - quote:: "0.75 ± 0.375 ms"
    - about:: [[synaptic delay]]
- Delays between areas are the distance divided by a transmission speed of 3.5 m/s. ^c13
    - kind:: model
    - where:: Methods, Table 1
    - quote:: "3.5 m/s"
    - quote:: "transmission speed"
    - about:: [[synaptic delay]]
- Inter-area connections are assumed to come only from excitatory populations, and the changes allowed to the connectivity forbid inhibitory cortico-cortical connections because long-range connections are known to be excitatory. ^c14
    - kind:: model
    - where:: Methods, "Multi-area model"; Results, "Targeted modifications preserve global stability"
    - quote:: "assuming that only excitatory populations send inter-area connections"
    - quote:: "we also disallow inhibitory cortico-cortical connections, as the vast majority of long-range connections are known to be excitatory"
    - about:: [[sign of transmission]]
- The inflow to a population is the sum over sources of indegree times synaptic efficacy times rate, so a connection's strength is its count of connections times one efficacy. ^c15
    - kind:: model
    - where:: Methods, Eq (4)
    - quote:: "\mu_i(\boldsymbol{A})=\tau_{\mathrm{m}}\sum_{j}K_{ij}J{}_{ij}\nu_j+\tau_{\mathrm{m}}K_{\text{ext}}J_{\text{ext}}\nu_{\text{ext}}"
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: K is the number of incoming connections per neuron and J the efficacy of each (Results, "Global stability in a simple network"). Mean input depends on K times J; the fluctuation (Eq 5) on K times J squared.
- An area's indegree from a source area is defined as the number of synapses between them divided by the number of neurons in the receiving area. ^c16
    - kind:: definition
    - where:: Methods, "Multi-area model"
    - quote:: "Here, *K*<sub>*AB*</sub> is defined as the total number of synapses between *A* and *B* divided by the total number of neurons in *A*."
    - about:: [[synapse count]]
- Inputs not in the model (from subcortical and non-visual cortical areas) are replaced by Poisson spike trains whose rate is one free, global parameter. ^c17
    - kind:: model
    - where:: Methods, "Multi-area model"
    - quote:: "Missing inputs in the model, i.e., from subcortical and non-visual cortical areas, are replaced by Poissonian spike trains, whose rate *ν*<sub>ext</sub> is a free, global parameter."
    - about:: [[whole-brain model]]
- With the original external drive, excitatory populations 5E and 6E in most areas are almost or wholly silent, unlike empirical data, while layers 2/3 and 4 reach realistic activity. ^c18
    - kind:: observation
    - where:: Results, "Bistability in the multi-scale network model"; Figure 3C
    - quote:: "populations 5E and 6E of the majority of areas show vanishingly low or zero activity in contrast to empirical data"
    - about:: [[network stability]], [[whole-brain model]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
- Averaged across areas, population 5E fires at 0.09 spikes/s and 6E at 2e-5 spikes/s in the original model. ^c19
    - kind:: measurement
    - where:: Methods, "Multi-area model"
    - quote:: "0.09 spikes/s for 5E compared to 2 ⋅ 10<sup>−5</sup> spikes/s for 6E"
    - about:: [[network stability]]
    - note:: Rates of simulated populations in a model of macaque cortex, not measured in an animal.
- Raising the external drive to those populations by only a few percent drives the model into a state with unrealistically high rates, because the basin of attraction of the low-activity state shrinks. ^c20
    - kind:: observation
    - where:: Results, "Bistability in the multi-scale network model"; Figure 3D
    - quote:: "However, already a perturbation of a few percent leads to a state with unrealistically high rates (Fig 3D), caused by the reduced basin of attraction of the low-activity state similar to Fig 2D."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Excitatory-excitatory loops make the stationary rates multi-stable: a low-activity and a high-activity state exist together. ^c21
    - kind:: model
    - where:: Results, "Global stability in a simple network"
    - quote:: "In particular excitatory-excitatory loops cause the system defined by Eq (1) to exhibit multi-stable behavior in the stationary firing rates."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- Bistability needs a point of inflection in the neuron's input-output curve, which a leaky integrate-and-fire neuron has and a perfect integrate-and-fire neuron does not. ^c22
    - kind:: model
    - where:: Results, "Global stability in a simple network"
    - quote:: "A necessary condition for the bistability is that the transfer function has an inflection point. The LIF neuron model can have such an inflection point, originating from the interplay of its leak term and the threshold. Less realistic neuron models, such as the perfect integrate-and-fire model, do not have such an inflection point."
    - about:: [[network stability]]
- In the simple network, raising external drive raises the low-activity rate but shrinks its basin of attraction, and at higher drive the low-activity state loses stability. ^c23
    - kind:: model
    - where:: Results, "Global stability in a simple network"; Figure 2
    - quote:: "An increase of the drive on the one hand increases the firing rate of the LA fixed point (inset) but on the other hand reduces its basin of attraction"
    - quote:: "For even higher values of *ν*<sub>ext</sub>, the LA state loses stability."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- The refractory period only matters at very high input, where the neuron's rate saturates at 500 spikes/s for the given parameters. ^c24
    - kind:: model
    - where:: Results, "Global stability in a simple network"
    - quote:: "A finite refractory period only has an effect for very high input values where the transfer function saturates at 1/*τ*<sub>r</sub> = 500 spikes/s for the given parameters."
    - about:: [[refractory period]], [[network stability]]
- In the runaway high-activity state of the model, neurons fire regularly and close to the reciprocal of their refractory period. ^c25
    - kind:: observation
    - where:: Results, "Targeted modifications preserve global stability"
    - quote:: "at these pathologically high rates, the neurons fire regularly and close to the reciprocal of their refractory period"
    - about:: [[network stability]], [[refractory period]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- The targeted aim was for every population to fire at 0.05 spikes/s or more while avoiding a state of 30 spikes/s or more. ^c26
    - kind:: model
    - where:: Results, "Bistability in the multi-scale network model"
    - quote:: "Our aim is to improve the working point of the model such that all populations exhibit spiking activity ≳ 0.05 spikes/s while preventing the model from entering a state with unrealistically high rates of ≳ 30 spikes/s"
    - about:: [[network stability]], [[spontaneous firing rate]]
    - note:: These bounds are taken from empirical macaque data the authors cite; the authors say such data on stationary activity are sparse.
- The method needs only two weak constraints on activity, that no population is silent and that the network is globally stable, and these suffice to obtain realistic layer- and area-specific rates. ^c27
    - kind:: interpretation
    - where:: Abstract
    - quote:: "Fundamental constraints on the activity, i.e., prohibiting quiescence and requiring global stability, prove sufficient to obtain realistic layer- and area-specific activity."
    - about:: [[network stability]], [[whole-brain model]]
- Four iterations of changing connection counts keep the low-activity state stable for an increase of the external drive to 1.15 times the original. ^c28
    - kind:: model
    - where:: Results, "Targeted modifications preserve global stability"
    - quote:: "We find that four iterations (numbered by index *j*) corresponding to the four distinct unstable fixed points suffice to preserve the basin of attraction of the LA state with respect to an increase of the external drive up to *κ* = 1.15."
    - about:: [[network stability]]
- To do this the average total indegrees were changed by 11.3%, and 35 of 603 inter-area connections were removed. ^c29
    - kind:: model
    - where:: Results, "Targeted modifications preserve global stability"; "Analysis of the modifications"
    - quote:: "After all four iterations, the average total indegrees (summed over source populations) of the system are changed by 11.3%."
    - quote:: "Overall, 35 out of 603 connections were removed from the network."
    - about:: [[network stability]], [[synapse count]]
- Only small changes to the structure were needed, which the authors take to show that the network operates close to an instability. ^c30
    - kind:: interpretation
    - where:: Abstract
    - quote:: "Only small adaptations of the structure are required, showing that the network operates close to an instability."
    - about:: [[network stability]]
    - bears-on:: [[Q014 cause of runaway|Q014]]
- The instability is caused by raised rates in excitatory populations, mostly the layer 5 excitatory population, and a loop between areas 46 and FEF is critical. ^c31
    - kind:: interpretation
    - where:: Results, "Targeted modifications preserve global stability"; Discussion
    - quote:: "reflect that the instability is caused by increased rates in excitatory populations, particularly in population 5E"
    - quote:: "The loop formed by areas 46 and FEF is critical to the global stability of the network."
    - about:: [[network stability]]
- After the connectivity was changed, the model could be driven at 1.125 times the original drive with inhibition reduced to g = -11; population 5E then fires at 3.0 spikes/s on average and 6E at 0.4 spikes/s. ^c32
    - kind:: measurement
    - where:: Results, "Analysis of the modifications"; Figure 9
    - quote:: "Furthermore we find that the modified connectivity allows us to decrease the inhibition in the network to *g* = −11."
    - quote:: "from 0.09 and 2 ⋅ 10<sup>−5</sup> spikes/s to 3.0 and 0.4 spikes/s, respectively"
    - about:: [[network stability]], [[whole-brain model]]
    - note:: Rates of a simulated model.
- All populations of the modified model fire between 0.05 and 30 spikes/s, where in the original model a considerable fraction of excitatory neurons were silent. ^c33
    - kind:: measurement
    - where:: Results, "Analysis of the modifications"; Figure 9D
    - quote:: "All populations exhibit firing rates within a reasonable range of 0.05 to 30 spikes/s (Fig 9D), as opposed to the original state in which a considerable fraction of excitatory neurons is silent (Fig 3E)."
    - about:: [[network stability]], [[whole-brain model]]
- The mean-field prediction of population rates agrees closely with the full spiking simulation, apart from small differences attributed to the Poisson-statistics assumption. ^c34
    - kind:: observation
    - where:: Results, "Analysis of the modifications"; Figure 9A, 9C
    - quote:: "The theoretical prediction is in excellent agreement with the rates obtained in the simulation (Fig 9A and 9C)."
    - about:: [[whole-brain model]]
- The mean-field theory requires high indegrees and small synaptic efficacies, which the multi-area model satisfies. ^c35
    - kind:: model
    - where:: Discussion
    - quote:: "The employed theory uses the diffusion approximation to derive a self-consistency equation for the stationary population rates valid for high indegrees and small synaptic efficacies."
    - about:: [[whole-brain model]]
    - note:: Whether a fly neuron has high indegree and small efficacy is not tested here.
- The size of the changes to the structure is within the spread between individuals: the inter-individual standard deviation of the logarithmic FLN is 2.17 against an average modification of 1.34; intra-areal connection probabilities vary by 30% across experiments and were modified by 9%. ^c36
    - kind:: measurement
    - where:: Results, "Analysis of the modifications"
    - quote:: "This variability equals 2.17 while the average modification of the logarithmic *FLN* is 1.34."
    - quote:: "have an average relative standard deviation of 30% across electrophysiological experiments"
    - about:: [[synapse count]]
    - note:: Between macaque individuals, in tracer-labelled neuron fractions, and across electrophysiology experiments for the microcircuit; not synapse counts in the fly.
- The model has no short-term synaptic plasticity, synaptic scaling or spike-frequency adaptation, and the authors suggest these may prevent a real network entering the high-activity state. ^c37
    - kind:: interpretation
    - where:: Discussion
    - quote:: "short-term synaptic plasticity"
    - quote:: "may prevent the system from entering the high-activity state"
    - about:: [[short-term plasticity]], [[spike-frequency adaptation]], [[network stability]]
- The authors judge that the connectivity changes alone yield globally stable activity, so that additional stabilising mechanisms are not required. ^c38
    - kind:: interpretation
    - where:: Discussion
    - quote:: "This network yields globally stable activity, suggesting that additional stabilization mechanisms are not required to achieve this."
    - about:: [[network stability]]
    - note:: They add that such mechanisms could make the network more robust against external stimulation.
- With a conductance-based neuron model the gain falls when excitatory and inhibitory input rise together, which generally makes a system more stable, though the bistability caused by excitatory input is expected to remain. ^c39
    - kind:: interpretation
    - where:: Discussion
    - quote:: "the gain is reduced if excitatory and inhibitory inputs are increased in a balanced manner"
    - quote:: "Generally, this renders a system more stable."
    - about:: [[network stability]]
    - note:: Reasoned, not simulated; the model of this paper is current-based.
- Layer 5 excitatory cells have a critical role in the model's dynamics; the authors suggest this comes jointly from network structure and from single-neuron pacemaker properties reported in other studies. ^c40
    - kind:: interpretation
    - where:: Discussion
    - quote:: "we here find that the network architecture itself already explains the strong impact of layer 5 on the phase space of the network"
    - about:: [[network stability]], [[ongoing brain activity]]

## Leads

- Original microcircuit model and its parameters: Potjans TC, Diesmann M. The cell-type specific cortical microcircuit: relating structure and activity in a full-scale spiking network model. Cereb Cortex 2014;24(3):785-806. 10.1093/cercor/bhs358.
- The multi-area model's data integration and spiking behaviour, including bursting at increased inter-area synaptic weights (their figures 4 and 5): Schmidt M, Bakker R, Diesmann M, van Albada S. Full-density multi-scale account of structure and dynamics of macaque visual cortex. arXiv:1511.09364v4, 2016.
- Empirical rates in macaque and rat cortex used for the 0.05 to 30 spikes/s range: Swadlow HA. J Neurophysiol 1988;59(4):1162-1187. 10.1152/jn.1988.59.4.1162; de Kock CPJ, Sakmann B. Proc Natl Acad Sci USA 2009;106(38):16446-16450. 10.1073/pnas.0904143106.
- Pacemaker-like and intrinsically bursting layer 5 neurons: Le Bon-Jego M, Yuste R. Front Neurosci 2007;1(1):123-129. 10.3389/neuro.01.1.1.009.2007; Lorincz ML et al. J Neurosci 2015;35(14):5442-5458. 10.1523/JNEUROSCI.3603-14.2015.
- Brunel N. Dynamics of sparsely connected networks of excitatory and inhibitory spiking neurons. J Comput Neurosci 2000;8(3):183-208. 10.1023/A:1008925309027 (balanced networks; the source says an inhibition-dominated balance gives an asynchronous irregular state).
- Ostojic S. Two types of asynchronous activity in networks of excitatory and inhibitory spiking neurons. Nat Neurosci 2014;17:594-600. 10.1038/nn.3658 (transition to a heterogeneous bursting state).
- Rauch A et al. J Neurophysiol 2003;90:1598-1612. 10.1152/jn.00293.2003, and Jolivet R et al. J Comput Neurosci 2006;21(1):35-49. 10.1007/s10827-006-7074-5: cited for the leaky integrate-and-fire neuron reproducing in vivo like activity.
- The data (Dryad, doi 10.5061/dryad.vn342) were not fetched; nothing on the matter is known to be only there.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1371/journal.pcbi.1005179
- By Europe PMC's record: Fundamental Activity Constraints Lead to Specific Interpretations of the Connectome. *PLoS computational biology*, 2017. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC5287462.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC5287462.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 115, of which displayed: 19
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 5
        -     ≕
        -     ⊛
        -     〈
        -     〉
        -     ︸
        - maths that does not parse as LaTeX: 0
    - `PMC5287462.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `journal.pcbi.1005179-type-printable.pdf`: the journal's PDF, from https://journals.plos.org/ploscompbiol/article/file?id=10.1371/journal.pcbi.1005179&type=printable

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 199 files, 3.9 MB. 199 are images (the article's figures among them).

### Data and code

- The article's own statement, as the file has it: "Data AvailabilityAll data files are available from the Dryad Digital Repository database (DOI: 10.5061/dryad.vn342)."
- http://dx.doi.org/10.5061/dryad.vn342: not fetched: Dryad hands files out to a browser only

### Still wanted

- http://dx.doi.org/10.5061/dryad.vn342: not fetched: Dryad hands files out to a browser only
