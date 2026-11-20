---
kind: source
key: kazama-2009
title: "Origins of correlated activity in an olfactory circuit"
authors: Kazama H, Wilson RI
year: 2009
journal: Nature Neuroscience 12:1136-1144
doi: 10.1038/nn.2376
stage: partial
text: paper/PMC2751859.md, data/pmc/NIHMS131153-supplement-1.md
conditions: Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.
read: 2026-11-20, for the model's footing; the whole main text, the figure legends and the supplementary methods and legends (supplement transcribed from a PDF, not compared with the pages; the quoted words are from its text only); from the publisher's XML for the main text.
---
Pairs of projection neurons (PNs) of the antennal lobe were recorded at the same time, with and without odour, to find where their correlated spikes come from. Spontaneous spikes and spontaneous synaptic currents were counted, the coupling between PNs of one glomerulus was tested, and a short model of the synapse from olfactory receptor neurons (ORNs) onto PNs (binomial release and short-term depression) was run on recorded ORN spike trains.

## Conditions

- Animal: *Drosophila melanogaster*, adult female, 2-5 days after eclosion. Raised on cornmeal agar, 12 h light/12 h dark, 25 °C. Stocks: NP3062-Gal4 and NP7217-Gal4 (PNs), Or59b-Gal4 (DM4 ORNs), UAS-CD8:GFP, UAS-nls:GFP.
- Preparation: in vivo. PN recordings from somata, whole-cell (cesium aspartate internal in voltage clamp with QX-314, potassium internal in current clamp) or cell-attached. ORN recordings extracellular from a sensillum. Fly held in a trimmed pipette tip for ORN recordings.
- Temperature during recording: not stated.
- Voltages are "uncorrected for liquid junction potential of 13 mV" ([[Kazama 2009#^c19]]). In current clamp the cell was held by injected current, not left at rest ([[Kazama 2009#^c19]]).
- Cells: PNs of glomeruli DM6 (at least 3 PNs labelled), DM4 (1 PN), DL5 (1 PN) and VM7 (at least 3 PNs); ORNs of DM4. Numbers of pairs are given in each claim where they matter; most experiments recorded one pair of neurons per brain.
- Odours (500 ms, every 40 s, 10 to 80 trials, typically 15 to 20): benzaldehyde, butyric acid, ethyl acetate, linalool, methyl salicylate, 1-octanol, pentyl acetate (and 1-butanol in the figures). Spontaneous activity was taken from an 8 s period before the stimulus.
- Antennae or maxillary palps were removed in some experiments to lower the rate of spontaneous synaptic events or to remove ORN input to palp glomeruli; each claim says when.
- Model: ORN-to-PN synapse, inputs recorded DM4 ORN spike trains; parameters from the authors' earlier work and from a least-squares fit to antennal-nerve stimulation at the ORNs' mean spontaneous rate ([[Kazama 2009#^c25]] to [[Kazama 2009#^c28]]).
- Not read for this matter: the information-coding discussion and the axonal projections in the mushroom body and lateral horn (Figure 8).

## Claims

- Projection neurons fire spontaneously, typically 1 to 5 spikes a second, when there is no odour. ^c01
    - kind:: measurement
    - where:: Discussion, "Modulation of correlated activity"
    - quote:: "In the absence of odors, PNs fire spontaneously (typically 1–5 spikes/sec)"
    - about:: [[spontaneous firing rate]], [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Antennal lobe projection neurons of glomeruli DM6, DM4, DL5 and VM7 in a fly with ORN input intact; stated as a typical range, with no mean or number of cells.
- Spontaneous spikes of DM4 olfactory receptor neurons come at a mean of 3.44 Hz (s.e.m. 0.16, 11 neurons). ^c02
    - kind:: measurement
    - where:: Results, "Divergent receptor neuron connectivity"
    - quote:: "the mean firing rate of DM4 ORNs (3.44 ± 0.16 Hz"
    - about:: [[spontaneous firing rate]]
    - note:: Extracellular recordings from the sensillum, antenna intact, no odour.
- There are 17.4 DM4 olfactory receptor neurons per antenna (s.e.m. 0.9, 5 antennae). ^c03
    - kind:: anatomy
    - where:: Results, "Divergent receptor neuron connectivity"; Figure 4f
    - quote:: "the mean number of DM4 ORNs (17.4 ± 0.9 per antenna"
    - about:: [[synapse count]]
    - note:: Counted as GFP-positive cell bodies linked to expression of Or59b. This is a count of receptor neurons, not of synaptic contacts.
- Spontaneous excitatory synaptic currents in DM4 projection neurons arrive at 74.9 Hz (s.e.m. 8.6, 8 neurons) with one antenna removed. ^c04
    - kind:: measurement
    - where:: Results, "Divergent receptor neuron connectivity"
    - quote:: "the rate of spontaneous EPSCs in DM4 PNs (74.9 ± 8.6 Hz"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - note:: Whole-cell voltage clamp, with one antenna removed to lower the rate; the rate with both antennae is not given. Our arithmetic: 3.44 Hz times 17.4 neurons is 59.9 Hz.
- The spontaneous synaptic current rate in a DM4 projection neuron is not substantially different from the mean ORN rate multiplied by the number of DM4 ORNs, as expected if every ORN contacts every PN. ^c05
    - kind:: observation
    - where:: Results, "Divergent receptor neuron connectivity"
    - quote:: "This predicts that the rate of spontaneous EPSCs in a PN should equal the mean firing rate of its cognate ORNs multiplied by the number of those ORNs."
    - quote:: "is not substantially different from the mean firing rate of DM4 ORNs"
    - about:: [[synapse count]], [[ongoing brain activity]]
- Projection neurons in a glomerulus receive "an ongoing barrage of large, fast, spontaneous" excitatory synaptic currents with no odour. ^c06
    - kind:: observation
    - where:: Results, "Divergent receptor neuron connectivity"; Figure 4a to d
    - quote:: "These recordings reveal an ongoing barrage of large, fast, spontaneous excitatory postsynaptic currents (EPSCs; Fig. 4a–d)."
    - about:: [[ongoing brain activity]]
    - note:: Whole-cell recordings, antennae intact in Figure 4a and b.
- Olfactory receptor neurons fire spontaneously in an irregular way, with many short intervals between spikes. ^c07
    - kind:: observation
    - where:: Results, "Synaptic dynamics correlate synchronous EPSC amplitudes"; Figure 5c
    - quote:: "ORNs fire spontaneously in an irregular fashion that includes many short inter-spike intervals (Fig. 5c)"
    - about:: [[ongoing brain activity]], [[spontaneous firing rate]]
    - note:: DM4 ORNs, 11 neurons.
- Two ORNs of the same type recorded together spike independently of each other. ^c08
    - kind:: observation
    - where:: Results, "Divergent receptor neuron connectivity"; Figure 4g, h
    - quote:: "paired extracellular recordings from homotypic ORNs demonstrate that they spike independently (Fig. 4g,h)"
    - about:: [[ongoing brain activity]]
    - note:: 6 pairs of DM4 ORNs, 500 ms window after the start of an odour pulse (1-butanol or ethyl acetate); the legend gives that window, not a window at rest.
- Spontaneous spikes of projection neurons in the same glomerulus are synchronised, on the same side and across the two sides of the brain, and are not correlated between projection neurons of different glomeruli. ^c09
    - kind:: observation
    - where:: Results, "Correlated spontaneous activity"; Figure 2
    - quote:: "We found that the timing of spontaneous spikes is correlated in both ipsilateral and contralateral homotypic pairs and is uncorrelated in heterotypic pairs (Fig. 2a)."
    - about:: [[ongoing brain activity]]
    - note:: 15 ipsilateral and 7 contralateral pairs in the same glomerulus, 8 pairs in different glomeruli on one side. Cell-attached recordings.
- The peak of the spontaneous cross-correlation is higher for projection neurons in one glomerulus on the same side than for those on opposite sides. ^c10
    - kind:: observation
    - where:: Results, "Correlated spontaneous activity"; Figure 2b
    - quote:: "The peak of the cross-correlation function is higher for ipsilateral pairs than for contralateral pairs, indicating that spikes are more tightly correlated (Fig. 2b)."
    - about:: [[ongoing brain activity]]
- Of the spikes of a projection neuron, 13 per cent (s.e.m. 1.0) fall within 1.6 ms of a spike of its partner in the same glomerulus on the same side at rest, and 16.7 per cent (s.e.m. 1.3) during an odour. ^c11
    - kind:: measurement
    - where:: Results, "Correlated activity during olfactory stimulation"
    - quote:: "16.7 ± 1.3% versus 13 ± 1.0% of spikes occur within a 1.6-ms window of a spike in the other cell"
    - about:: [[ongoing brain activity]]
    - note:: 15 pairs; the difference has p = 0.03 (t-test). The first figure belongs to odour, the second to rest, by the sentence's order ("olfactory stimulation significantly increases the percentage").
- During an odour, 7.0 per cent (s.e.m. 1.8, 7 pairs) of spikes of projection neurons in one glomerulus on opposite sides are synchronous, and 0.9 per cent (s.e.m. 0.7, 15 pairs) of spikes of projection neurons in different glomeruli. ^c12
    - kind:: measurement
    - where:: Results, "Correlated activity during olfactory stimulation"
    - quote:: "In these PNs, 7.0 ± 1.8% of spikes occur synchronously during odor-evoked activity"
    - quote:: "In these PNs, only 0.9 ± 0.7% of spikes are synchronous during odor-evoked activity"
    - about:: [[ongoing brain activity]]
- Weak odours that raise the projection neurons' rate by only 10 to 30 spikes a second raise their correlation as much as strong odours that raise it by over 150 spikes a second. ^c13
    - kind:: observation
    - where:: Discussion, "Modulation of correlated activity"; Figure 3d
    - quote:: "Odors that elicit only a modest increase in firing rate (10–30 spikes/sec above spontaneous firing rates) increase correlations just as much as odors that elicit a powerful increase in firing rate (&gt;150 spikes/sec)."
    - about:: [[spike threshold]], [[ongoing brain activity]]
- The authors read the rise of correlation at weak drive as a sign of a mechanism near spike threshold: correlation between two cells that share part of their input is low while threshold crossings are unreliable, rises as they become reliable, and saturates well above threshold. ^c14
    - kind:: interpretation
    - where:: Discussion, "Modulation of correlated activity"
    - quote:: "This is suggestive of a mechanism that is engaged in the regime near spike threshold."
    - quote:: "spike correlations between these neurons will be relatively low in the firing rate regime where threshold crossings are unreliable"
    - about:: [[spike threshold]]
    - note:: Rests on a published argument (de la Rocha and colleagues, 2007), not on a measurement of threshold here.
- After the antennae's ORN input to a palp glomerulus was removed by taking off the maxillary palps, pairs of projection neurons of that glomerulus still show correlated membrane-potential fluctuations, with and without odour. ^c15
    - kind:: observation
    - where:: Results, "Central circuits contribute to correlated noise"; Figure 6
    - quote:: "reveal correlated fluctuations in their membrane potential in both the absence and presence of odors"
    - about:: [[ongoing brain activity]]
    - note:: Glomerulus VM7, 5 pairs each of same-side and opposite-side; whole-cell current clamp.
- Without direct ORN input the membrane-potential fluctuations of a palp projection neuron are much smaller than with it, and the correlated fluctuations from central input are much smaller than those driven by ORNs. ^c16
    - kind:: observation
    - where:: Results, "Central circuits contribute to correlated noise"; Supplementary Figure 3
    - quote:: "these fluctuations are much smaller than the correlated membrane potential fluctuations driven by ORNs"
    - quote:: "Note that the magnitude of fluctuations is much smaller without direct ORN input."
    - about:: [[ongoing brain activity]]
- In a fly with palps and antennae intact, a palp projection neuron shows large spontaneous excitatory potentials, some of which trigger spontaneous action potentials. ^c17
    - kind:: observation
    - where:: Supplementary Figure 3a
    - quote:: "Note large spontaneous EPSPs, some of which trigger spontaneous action potentials."
    - about:: [[ongoing brain activity]], [[spike threshold]]
    - note:: Glomerulus VM7, whole-cell current clamp. No voltage or size of the potentials is given in the text.
- The correlation between spikes of two projection neurons of one glomerulus is largely unaffected by 5 µM picrotoxin, a blocker of GABA-A receptors. ^c18
    - kind:: observation
    - where:: Supplementary Figure 4
    - quote:: "Spike correlation is largely unaffected by 5 µM picrotoxin (n = 3; p = 0.66, paired t-test)."
    - about:: [[GABA]], [[ongoing brain activity]], [[tonic inhibition]]
    - note:: Three pairs in DM6, in an odour trial. It speaks of the correlation between two cells, not of their firing rate, which is not reported here. The main text says the correlations are "insensitive to a GABA receptor antagonist".
- In current clamp the projection neurons were held at about −50 or −60 mV by injected current of −10 to −40 pA, and the voltages were not corrected for a 13 mV liquid junction potential. ^c19
    - kind:: definition
    - where:: Methods, "PN recordings"
    - quote:: "In current-clamp recordings, the membrane potential was held at around −50 or −60 mV by injecting current ranging from −10 to −40 pA."
    - quote:: "Voltages were uncorrected for liquid junction potential of 13 mV."
    - about:: [[resting membrane potential]]
    - note:: Not a measurement of the resting potential: the holding potential was set by the experimenter. No resting potential is reported.
- Between 96 and 99.6 per cent of the spontaneous synaptic currents of a projection neuron have a time-locked partner in another projection neuron of the same glomerulus: 99.6 per cent (s.e.m. 0.1) in DM4 (3 pairs, all on opposite sides) and 96.1 per cent in DM6 (2 pairs). ^c20
    - kind:: measurement
    - where:: Results, "Divergent receptor neuron connectivity"
    - quote:: "the probability of observing a time-locked EPSC in the other PN is 99.6 ± 0.1% for glomerulus DM4"
    - quote:: "The probability of observing a time-locked EPSC was 96.1% for glomerulus DM6"
    - about:: [[synapse count]]
    - note:: The DM6 recordings were noisier, so small currents may have been missed, or the connections may be less precise in DM6, as the text says.
- Each ORN axon is concluded to contact every projection neuron in its glomerulus. ^c21
    - kind:: interpretation
    - where:: Results, "Divergent receptor neuron connectivity"; Discussion
    - quote:: "Taken together, these results argue that each ORN axon is likely to synapse onto every PN in its target glomerulus."
    - about:: [[synapse count]]
    - note:: Inferred from synchronous currents and not from anatomy; the glomerulus is the unit, so the count of contacts per pair is not given.
- A synaptic current in one projection neuron arrives 0.3 ms (s.e.m. 0.10, 3 recordings) before or after its twin in the projection neuron on the other side, measured with one antenna removed. ^c22
    - kind:: measurement
    - where:: Results, "Divergent receptor neuron connectivity"
    - quote:: "this time lag is small (0.3 ± 0.10 ms"
    - about:: [[synaptic delay]]
    - note:: This is the difference between the arrival times at the two sides, from the axon's conduction, and not the delay of one synapse. The text calls it "the delay imposed by axonal conduction".
- Each spontaneous ORN spike gives an excitatory current in the projection neuron whose size shrinks when the ORN has spiked a moment before: the synapse depresses when ORNs spike rapidly. ^c23
    - kind:: observation
    - where:: Results, "Synaptic dynamics correlate synchronous EPSC amplitudes"; Figure 5b
    - quote:: "ORN-PN synapses depress when ORNs spike rapidly (Fig. 5b)"
    - quote:: "A short inter-pulse interval (0.25 s) produces short-term depression (bottom)."
    - about:: [[synaptic strength per contact]]
    - note:: Antennal nerve stimulated electrically, at 30 s and 0.25 s between pulses.
- The unitary current of a single ORN axon onto a DM4 projection neuron depressed smoothly and rapidly during 4 Hz stimulation (3 cells). ^c24
    - kind:: measurement
    - where:: Supplementary Figure 2a
    - quote:: "The unitary EPSC amplitude depressed smoothly and rapidly during 4 Hz stimulation (n = 3, error bars are s.e.m.)."
    - about:: [[synaptic strength per contact]]
    - note:: The size of the unitary current is not given in the text.
- The amplitudes of synchronous spontaneous currents in two projection neurons of one glomerulus are correlated (Pearson's r = 0.64 in the example pair). ^c25
    - kind:: observation
    - where:: Results, "Synaptic dynamics correlate synchronous EPSC amplitudes"; Figure 5a
    - quote:: "Amplitude of synchronous EPSCs is correlated in a typical homotypic PN pair"
    - quote:: "Pearson’s r = 0.64"
    - about:: [[synaptic strength per contact]]
    - note:: One pair, DM4, opposite sides, one antenna removed; a "typical" pair, not an average over pairs.
- In the model of the ORN-to-PN synapse the size of each current is B(N,p) times q times A(t): release sites drawn from a binomial, times the quantal size, times a depression factor that falls to a fraction α of its value at each ORN spike and recovers with time constant τ. ^c26
    - kind:: model
    - where:: Methods, "Model of synaptic transmission"; equations 4 and 5
    - quote:: "$$\mathrm{EPSC}(t)=B(N,p)qA(t) \tag{4}$$"
    - quote:: "$$\tau \frac{dA(t)}{dt}=1-A(t) \tag{5}$$"
    - about:: [[synaptic strength per contact]], [[synaptic time constant]]
    - note:: A model of one synapse type, ORN to PN, not of a neuron or a network. The current's own time course is not modelled; each event is a size.
- The model's release parameters are N = 51 release sites per ORN axon, release probability p = 0.79 and quantal size q = 1.05 pA, taken from an earlier study. ^c27
    - kind:: model
    - where:: Methods, "Model of synaptic transmission"
    - quote:: "*N* = 51, *p* = 0.79, and *q* = 1.05 pA"
    - about:: [[synaptic strength per contact]]
    - note:: Data are from DM4 projection neurons. The text names the earlier study as its reference 32 (Kazama and Wilson 2008). Our arithmetic: N times p times q is 42 pA before depression.
- The model's depression parameters are α = 0.72 (the fraction left after each spike) and τ = 2.4 s (the recovery time constant), from a least-squares fit to stimulation at the ORNs' mean spontaneous rate. ^c28
    - kind:: model
    - where:: Methods, "Model of synaptic transmission"; Supplementary Figure 2
    - quote:: "The parameters *α* = 0.72 and *τ* = 2.4 s were obtained from a least-squares regression using these data."
    - about:: [[synaptic time constant]], [[synaptic strength per contact]]
    - note:: The recovery is of release, over seconds, and is not the time course of the postsynaptic current.
- In the model the number of release sites differs from ORN axon to ORN axon (Gaussian, mean 51, standard deviation 11), and 22 ORN fibres were given to each projection neuron, the result not depending on that number. ^c29
    - kind:: model
    - where:: Methods, "Model of synaptic transmission"
    - quote:: "a different value for *N* was chosen randomly from a Gaussian distribution with mean 51 and standard deviation 11"
    - quote:: "The number of ORN fibers per PN was set at 22 but the result of the simulation was insensitive to this number."
    - about:: [[synaptic strength per contact]], [[synapse count]]
    - note:: The strength of a connection differs between axons by about a fifth of its mean (11 against 51; our arithmetic). The 22 fibres sit beside the count of 17.4 per antenna in [[Kazama 2009#^c03]], which the text does not reconcile.
- The model, fed with recorded spontaneous ORN spike trains, gives a degree of correlation between simultaneous synaptic current sizes similar to that recorded, and the correlation goes if depression is switched off or if the spike trains are made perfectly regular. ^c30
    - kind:: model
    - where:: Results, "Synaptic dynamics correlate synchronous EPSC amplitudes"; Figure 5d to g
    - quote:: "This model produced a degree of correlation similar to that observed experimentally"
    - quote:: "correlation disappeared if synaptic depression was turned off (Fig. 5f) or if presynaptic spike trains were modeled with a constant inter-spike interval"
    - about:: [[synaptic strength per contact]]
    - note:: The model was checked against one thing, the correlation of amplitudes; no number is given in the text for the model's correlation.
- Projection neurons of one glomerulus on the same side are electrically coupled and the coupling is always reciprocal: hyperpolarising current in one cell gives a small hyperpolarisation in the other. ^c31
    - kind:: observation
    - where:: Results, "Reciprocal electrical and chemical connections between PNs"; Figure 7a
    - quote:: "we found that hyperpolarizing current injections in one cell induce a small hyperpolarization in the other cell, and coupling was always reciprocal (Fig. 7a)"
    - about:: [[electrical synapses]]
    - note:: DM6, whole-cell, antennae removed; no coupling coefficient is given in the text.
- Coupling between projection neurons of one glomerulus is stronger for depolarising steps than for hyperpolarising steps, and cadmium (100 µM) lowers but does not abolish the transmission of depolarising steps and does not change that of hyperpolarising steps. ^c32
    - kind:: observation
    - where:: Results, "Reciprocal electrical and chemical connections between PNs"; Figure 7b to d
    - quote:: "Depolarizing current injections in one cell always depolarized the other cell, but the strength of coupling was even larger than with hyperpolarizing current injections"
    - quote:: "(100 μM Cd<sup>2+</sup>) significantly diminished but did not abolish reciprocal transmission of depolarizing steps"
    - quote:: "As expected, Cd<sup>2+</sup> did not affect the transmission of hyperpolarizing steps (Fig. 7c,d)."
    - about:: [[electrical synapses]], [[cotransmission]]
    - note:: Cadmium blocks voltage-dependent calcium channels, so it is an indirect block of chemical transmission. The text does not name the transmitter of the chemical part.
- The authors conclude that the connections between projection neurons of one glomerulus are mixed electrical and chemical synapses. ^c33
    - kind:: interpretation
    - where:: Results, "Reciprocal electrical and chemical connections between PNs"; Discussion
    - quote:: "consistent with the idea that these are mixed electrical/chemical synapses"
    - about:: [[electrical synapses]], [[cotransmission]]
    - note:: Inferred from the pattern of coupling and the cadmium result; no anatomy and no gap-junction gene is given in the text.
- Coupling between projection neurons of different glomeruli is negligible, and injected dyes did not reveal coupling between a projection neuron and any other antennal lobe neuron. ^c34
    - kind:: observation
    - where:: Figure 7b legend; Methods, "PN recordings"
    - quote:: "Coupling is negligible between heterotypic PN pairs."
    - quote:: "Biocytin and Alexa dyes did not reveal coupling between a PN and any other neurons in the antennal lobe."
    - about:: [[electrical synapses]]
- No odour-evoked oscillations were seen in the antennal lobe in these recordings, and the correlations found are non-oscillatory and not GABA-A dependent. ^c35
    - kind:: observation
    - where:: Discussion, "Comparisons with other circuits"
    - quote:: "We have not observed odor-evoked oscillations in the *Drosophila* antennal lobe"
    - quote:: "These correlations are non-oscillatory, are largely restricted to an individual glomerulus, and are insensitive to a GABA receptor antagonist (Supplementary Fig. 4)."
    - about:: [[ongoing brain activity]], [[GABA]]
    - note:: Spike recordings from single cells; oscillations are mainly looked for in field potentials, which were not recorded.

## Leads

What the article reports of other sources, to be read there and not cited from here.

- Kazama and Wilson 2008, Neuron 58:401-413, "Homeostatic matching and nonlinear amplification at identified central synapses": the source of N = 51, p = 0.79 and q = 1.05 pA, of the finding that every ORN spike reliably gives an EPSC in a PN, that ORNs are the only source of large fast EPSCs in PNs (as cited by the article, with Olsen 2007, its reference 31), and of the variation in unitary EPSC size across experiments (coefficient of variation 0.25 in DM4, as the supplement gives it).
- Olsen, Bhandawat and Wilson 2007, Neuron 54:89-103, "Excitatory interactions between olfactory processing channels in the Drosophila antennal lobe": cited for ORNs as the only source of large fast EPSCs in PNs and for central connections (reference 31 and 29 of the article).
- Gouwens and Wilson 2009, J Neurosci 29:6239-6249, "Signal propagation in Drosophila central neurons": cited with the claim on PN recordings from the soma and on how signals travel in the cell; read there for spike size, input resistance and the shape of potentials in these neurons.
- Wilson, Turner and Laurent 2004, Science 303:366-370, and Bhandawat et al. 2007, Nat Neurosci 10:1474-1482: cited for firing rates and responses of PNs and ORNs.
- de la Rocha, Doiron, Shea-Brown, Josic and Reyes 2007, Nature 448:802-806, "Correlation between neural spike trains increases with firing rate": the argument that spike correlation depends on firing rate through the spike threshold ([[Kazama 2009#^c14]]).
- Wilson and Laurent 2005, J Neurosci 25:9069-9079, "Role of GABAergic inhibition in shaping odor-evoked spatiotemporal patterns in the Drosophila antennal lobe": cited for the use of 5 µM picrotoxin as an effective GABA-A block in Drosophila neurons.
- Tanaka, Ito and Stopfer 2009, J Neurosci 29:8595-8603: reported to have seen odour-evoked oscillations in the Drosophila antennal lobe.
- Not in the files given: nothing on the matter beyond the Supplementary Methods and Figures 1 to 4 of the supplement, which were read in their transcription.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/nn.2376
- By Europe PMC's record: Origins of correlated activity in an olfactory circuit. *Nature neuroscience*, 2009. Open access: yes.
- Directory: paper/
    - `PMC2751859.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC2751859.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 6, of which displayed: 5
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC2751859.pdf`: PubMed Central's PDF of the article, from its public data set.

### Figures and supplementary files

- Directory: data/pmc/, from PubMed Central's public data set (the pmc-oa-opendata bucket): 9 files, 3.3 MB: `NIHMS131153-supplement-1.pdf`, `nihms131153f1.jpg`, `nihms131153f2.jpg`, `nihms131153f3.jpg`, `nihms131153f4.jpg`, `nihms131153f5.jpg`, `nihms131153f6.jpg`, `nihms131153f7.jpg`, `nihms131153f8.jpg`.
- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 1 files, 0.0 MB. 1 are images (the article's figures among them).

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/pmc/NIHMS131153-supplement-1.pdf` → `NIHMS131153-supplement-1.md` beside it: 11,154 characters from 7 pages; 5 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 5 and 6 of 7, by a helper. Two dilutions, one range and two units: all right as they stood; nothing changed.
