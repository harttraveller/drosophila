---
kind: source
key: zheng-2006
title: "Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila"
authors: Zheng L, de Polavieja GG, Wolfram V, Asyali MH, Hardie RC, Juusola M
year: 2006
journal: The Journal of general physiology
doi: 10.1085/jgp.200509470
stage: partial
text: paper/PMC2151524.md, data/supplementary/jgenphysiol_jgp.200509470_1.md
conditions: Adult Drosophila melanogaster, wild-type red-eyed Oregon, and the mutants ort P306, ebony and shibire TS1; 1 to 12 days old for recordings in vivo, a few hours old for dissociated photoreceptors. Sharp-electrode intracellular recordings from R1-R6 photoreceptors (in the retina, and a few axons in the lamina) and from large monopolar cells (LMCs) of the lamina, in vivo at 25.0 ± 0.5 °C unless stated; whole-cell patch clamp of dissociated photoreceptors at 20 °C. Stimulus: a green LED (525 nm) subtending 5° at the cell's receptive-field centre, pulses of 10 ms or a 1 s naturalistic pattern.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (abstract, introduction, methods, results, discussion) and the supplementary file's legends and Table I, from the publisher's XML (the supplement from a PDF transcription compared with the pages on 2026-11-18). Figures not looked at.
---
Intracellular voltage recordings from photoreceptors and large monopolar cells (LMCs) of wild-type and mutant fruit flies, to light pulses, current pulses and a naturalistic light pattern. The mutants (ort P306, ebony, shibire TS1) weaken or stop transmission from photoreceptors to the lamina's interneurons, and the changes in the photoreceptors are used to argue that the interneurons feed back to the photoreceptor terminals through excitatory synapses. Read here for what it gives on the resting level, the response and the graded transfer of photoreceptors and LMCs, not for the feedback model's information-theoretic analysis.

## Conditions

- Animal: *Drosophila melanogaster*, wild-type red-eyed Oregon; mutants red-eyed ort P306 (a hypomorph of the histamine receptor), ebony (faulty histamine recycling), temperature-sensitive shibire TS1. Raised at 19 °C, 12:12 light:dark. Sex: not stated.
- Age: 1 to 12 days for recordings in vivo (some ort P306 recordings within 12 h of eclosion); dissociated photoreceptors within 2 h of eclosion.
- In vivo: sharp quartz microelectrodes (120 to 200 MΩ), 3 M KCl for photoreceptors and 3 M potassium acetate with 0.5 mM KCl for LMCs, current clamp, at 25.0 ± 0.5 °C; for temperature tests, 18 to 20 °C and then 28 to 32 °C with a Peltier element. Recordings from photoreceptors and from LMCs were made separately, not in pairs.
- Photoreceptors were recorded mostly in the retina (somata) and a few axons in the lamina. LMCs were recorded in the lamina and "possibly" amacrine cells too; no attempt was made to sort LMCs into subtypes (L1 to L5).
- Cells kept only if good: photoreceptors with a dark resting potential below -60 mV and a maximum response over 40 mV (over 30 mV for shibire TS1); WT LMCs with a resting potential below -40 mV and a maximum response over 40 mV. All values are relative to the retina's intercellular space (0 mV).
- Stimulus: a green LED (peak 525 nm) subtending 5° as seen by the fly, at the centre of the cell's receptive field; 10 ms pulses (dim 18.5, mid 6,000, bright 18,500 photons on average) or a 1 s naturalistic pattern repeated 25 to 150 times; intensities from about 600 to 6 × 10^6 photons/s. Cells were dark adapted for 30 s before the pattern.
- Numbers of cells are given with each figure legend (for example 5 to 7 photoreceptors per group); not stated for every result.
- Dissociated ommatidia: whole-cell voltage clamp, bath at 20 °C, green LED up to about 2 × 10^5 photons/s per photoreceptor, 1 ms impulses; photon counts calibrated by counting quantum bumps.
- A limit the article states: the second class of lamina interneuron, the amacrine cell, was not recorded, and the sign of its response is an assumption of the model.

## Claims

- In the dark, the resting potential of a Drosophila photoreceptor recorded in the retina typically lies between -60 and -77 mV. ^c01
    - kind:: measurement
    - where:: Materials and Methods, In Vivo Experiments
    - quote:: "Typically, the resting potentials of photoreceptors varied from −60 to −77 mV"
    - about:: [[resting membrane potential]], [[photoreceptor response]]
    - note:: In vivo, wild-type, 25 °C, sharp electrode, relative to the intercellular space of the retina (0 mV). Cells with a resting potential above -60 mV were not kept (see Conditions).
- Bright light pulses make a photoreceptor in the retina depolarise fast, by more than 40 mV. ^c02
    - kind:: measurement
    - where:: Materials and Methods, In Vivo Experiments
    - quote:: "Photoreceptors produced fast depolarizations of &gt;40 mV"
    - about:: [[photoreceptor response]]
    - note:: The same criterion (maximum response over 40 mV) is also how photoreceptors were chosen for the study.
- The resting potential of a photoreceptor axon in the lamina varies from -65 to -80 mV, and a bright pulse gives a rapid pre-spike or an enhanced rise followed by a depolarisation of 10 to 40 mV. ^c03
    - kind:: measurement
    - where:: Materials and Methods, In Vivo Experiments
    - quote:: "The resting potential of photoreceptor axons varied from −65 to −80 mV"
    - quote:: "voltage responses of photoreceptor axons showed a rapid prespike ([Juusola and Hardie, 2001a]) or an enhanced rise (Fig. 9) followed by 10–40 mV depolarization"
    - about:: [[resting membrane potential]], [[photoreceptor response]]
    - note:: Axon recordings deteriorated easily and were not analysed further. The photoreceptor recorded at the axon has a smaller response than at the soma (10 to 40 mV against more than 40 mV).
- A photoreceptor begins to depolarise 9 ms after the onset of a bright 10 ms pulse (18,500 photons); the large monopolar cell then starts a transient hyperpolarisation. ^c04
    - kind:: measurement
    - where:: Figure 9 legend
    - quote:: "The photoreceptor begins to depolarize 9 ms after the light onset (marked by dotted line at a) followed by initiation of a transient hyperpolarization in the LMC (b)."
    - about:: [[photoreceptor response]], [[visual interneuron responses]]
    - note:: WT, photoreceptor axon and LMC recorded separately in the lamina at 25 °C; one pair of traces shown as typical. The latency is called an absolute delay of phototransduction in the Discussion.
- LMCs of wild-type flies respond to photoreceptor depolarisation with a graded and phasic (transient) hyperpolarisation. ^c05
    - kind:: observation
    - where:: Results, ort P306 Photoreceptors Show Enhanced Responsiveness; Figure 2 E
    - quote:: "LMCs of WT *Drosophila* responded to photoreceptor depolarizations with a graded and phasic hyperpolarization (Fig. 2 E)"
    - about:: [[visual interneuron responses]], [[graded transmission]], [[sign of transmission]]
    - note:: The hyperpolarisation to light is the sign inversion of the first synapse (histamine).
- A bright pulse makes an LMC hyperpolarise transiently by up to 45 mV. ^c06
    - kind:: measurement
    - where:: Materials and Methods, In Vivo Experiments
    - quote:: "LMCs responded to light pulses with transient hyperpolarizations that could reach values of 45 mV"
    - about:: [[visual interneuron responses]]
    - note:: WT, in the lamina; the cell's type (L1 to L5) was not determined.
- The resting potential of LMCs in the lamina varies from -40 to -70 mV. ^c07
    - kind:: measurement
    - where:: Materials and Methods, In Vivo Experiments
    - quote:: "and LMCs were from −40 to −70 mV"
    - about:: [[resting membrane potential]], [[visual interneuron responses]]
    - note:: Relative to the intercellular space of the retina (0 mV); the lamina's own intercellular space was at -20 to -40 mV by the same text, so the figure is not relative to the lamina's extracellular space.
- As the light grows brighter, a photoreceptor's response becomes faster and larger, and the LMC's output becomes more transient and peaks before the photoreceptor's voltage does. ^c08
    - kind:: observation
    - where:: Results, ort P306 Photoreceptors Show Enhanced Responsiveness; Figure 2 D, H
    - quote:: "As the speed and amplitude of presynaptic responses increased with the brightening stimulus (Fig. 2 D), the LMC output became increasingly transient, peaking before photoreceptor voltages (Fig. 2 H)."
    - about:: [[photoreceptor response]], [[visual interneuron responses]], [[sensory adaptation]]
    - note:: WT, 10 ms pulses of dim, medium and bright intensity.
- The size of the wild-type LMC response to light pulses is relatively constant across the intensities tested, while that of ort P306 LMCs grows with brightness and stays smaller. ^c09
    - kind:: observation
    - where:: Results, ort P306 Photoreceptors Show Enhanced Responsiveness; Figure 2 I
    - quote:: "While the responses of *ort**<sup>P306</sup>* and WT LMCs (Fig. 2 I, red circles) both increased with brighter stimulation, *ort**<sup>P306</sup>* responses remained smaller than the relatively constant-size WT responses (Fig. 2 I, black circles)."
    - about:: [[visual interneuron responses]], [[graded transmission]]
    - note:: The text says WT responses were "relatively constant-size" and also that they "both increased"; the wording leaves the WT trend unclear (the figure was not looked at). Measured as maximum voltage response to a naturalistic stimulus of different intensities.
- Whole-cell voltage-clamp recordings of dissociated wild-type photoreceptors, at 20 °C, give a light-impulse response with time to peak 43.9 ± 3.0 ms and amplitude 390 ± 88 pA. ^c10
    - kind:: measurement
    - where:: Supplement, Table I, row WT
    - quote:: "43.9 ± 3.0 (n = 8)"
    - quote:: "390 ± 88 (n = 9)"
    - about:: [[photoreceptor response]]
    - note:: Mean ± SD of recordings of the light-induced current, not of voltage. Dissociated ommatidia of flies a few hours old; the light impulse lasted 1 ms (Figure 4 legend); the table's units are ms and pA.
- A quantum bump (the response to one photon) of a dissociated wild-type photoreceptor, at 20 °C, is 9.7 ± 1.2 pA in amplitude and has a life time of 19.5 ± 3.2 ms. ^c11
    - kind:: measurement
    - where:: Supplement, Table I, row WT
    - quote:: "9.7 ± 1.2 (n = 29)"
    - quote:: "19.5 ± 3.2 (n = 29)"
    - about:: [[photoreceptor response]]
    - note:: Mean ± SD of 29 bumps; "Recordings of bumps consisted of 17-72 responses to single photons". The table does not define "life time". A column "Quantum efficiency rate" (2.4 ± 0.3, n = 8) is given with no unit or definition.
- Whole-cell recordings of dissociated ort P306 photoreceptors show a phototransduction machinery and membrane conductances indistinguishable from wild type. ^c12
    - kind:: observation
    - where:: Results, Evidence that Synaptic Feedback Modulates Photoreceptor Output; Figure 4; Table S1
    - quote:: "their transduction machineries ([Hardie, 1991b]) (Fig. 4, B and C) and membrane conductances ([Hardie, 1991a]) (Fig. 4 D) were indistinguishable from WT (Table S1)"
    - about:: [[photoreceptor response]]
    - note:: Dissociated photoreceptors have no axon terminals and so no synaptic feedback; this is why the in vivo difference is attributed to the network.
- In vivo, dark-adapted wild-type and ort P306 photoreceptors have similar resting potentials and similar membrane impedances, the impedance being read from the voltage to a -0.01 nA step. ^c13
    - kind:: observation
    - where:: Results, Evidence that Synaptic Feedback Modulates Photoreceptor Output; Figure 5 C, D
    - quote:: "their resting potentials (Fig. 5 C) and membrane impedances (Fig. 5 D), measured from voltage responses to a small hyperpolarizing current step, were similar"
    - about:: [[input resistance]], [[resting membrane potential]]
    - note:: n = 7 each. The numerical values are in the figure, not in the text.
- The peak membrane impedance of photoreceptors is typically over 100 MΩ at 20 °C, and warming to 30 °C more than halves it. ^c14
    - kind:: measurement
    - where:: Supplement, Figure 5 legend (G, H)
    - quote:: "The peak membrane impedances (V/I) of the cells were typically &gt;100"
    - quote:: "but in both cases warming to 30°C more than halved them"
    - about:: [[input resistance]], [[photoreceptor response]]
    - note:: In vivo, WT and shibire TS1 photoreceptors; "in both cases" refers to these two.
- A light-evoked response of ebony photoreceptors is virtually identical to that of ort P306 photoreceptors and 40% faster than that of wild type. ^c15
    - kind:: observation
    - where:: Results, Evidence that Synaptic Feedback Modulates Photoreceptor Output; Figure 5 F
    - quote:: "voltage responses of *ebony* photoreceptors were virtually identical to those of *ort**<sup>P306</sup>*, and 40% faster than WT responses"
    - about:: [[photoreceptor response]]
    - note:: A mutant with faulty histamine recycling, not a wild-type fly. Which feature of the response is 40% faster (time to peak or rise) is not stated in the sentence.
- Photoreceptors of ort P306 produce faster and larger responses than wild type at every luminance except the brightest, where the maximum amplitude saturates. ^c16
    - kind:: observation
    - where:: Results, ort P306 Photoreceptors Show Enhanced Responsiveness; Figure 2 H, I
    - quote:: "*ort**<sup>P306</sup>* photoreceptors generated faster (Fig. 2 H; red squares) and larger responses (Fig. 2 I) than WT photoreceptors (black squares) at all tested luminances apart from the brightest stimulation where the maximum amplitude of the responses saturated"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: A mutant whose LMCs respond poorly to histamine. It shows that a photoreceptor's response depends on what the cells after it do, and that it saturates at the brightest light.
- Warming shibire TS1 flies above 27 °C hyperpolarises their photoreceptors 10 to 15 mV below the resting potential of wild-type photoreceptors. ^c17
    - kind:: measurement
    - where:: Results, shibire TS1 Shows that Synaptic Feedback Comes via Excitatory Conductances; Figure 6 E
    - quote:: "warming resulted in 10–15 mV hyperpolarization of *shibire**<sup>TS1</sup>* photoreceptors below the resting potential of WT photoreceptors"
    - about:: [[resting membrane potential]], [[photoreceptor response]]
    - note:: n = 8 in Figure 6 E. The supplement's Figure 5 legend gives the drop on warming (20 to 30 °C) as -3.0 ± 5.2 mV for wild type and -17.5 ± 6.2 mV for shibire TS1, a different comparison (each against its own cool resting potential).
- On warming from 20 to 30 °C the dark resting potential of a wild-type photoreceptor drops by 3.0 ± 5.2 mV (n = 8) and that of a shibire TS1 photoreceptor by 17.5 ± 6.2 mV (n = 8). ^c18
    - kind:: measurement
    - where:: Supplement, Figure 5 legend
    - quote:: "Warming also hyperpolarized the dark resting potential of the cells, WT: -3.0 ± 5.2 mV (n = 8) and shibire TS1 : -17.5 ±. 6.2 mV (n = 8)."
    - about:: [[resting membrane potential]]
    - note:: The text prints "±." with a stray full stop. The main text's figure for the temperatures is 18 and 28 °C.
- At 18 °C the responses of wild-type and shibire TS1 photoreceptors to a saturating pulse are virtually identical; at 28 °C the shibire TS1 responses have marginally slower rising phases and end significantly sooner. ^c19
    - kind:: observation
    - where:: Results, shibire TS1 Shows that Synaptic Feedback Comes via Excitatory Conductances; Figure 6 C, D
    - quote:: "At the cooler temperature, the responses of WT and *shibire**<sup>TS1</sup>* photoreceptors were virtually identical"
    - quote:: "the responses of *shibire**<sup>TS1</sup>* cells had marginally slower rising phases but terminated significantly more quickly"
    - about:: [[photoreceptor response]]
    - note:: Warming also accelerated the voltage responses of both. Between the two cell types the sensitivity to light stayed similar (Fig. S5 E).
- The difference between wild-type and shibire TS1 photoreceptor responses at 28 °C, taken as the waveform of the feedback, shows very little delay and resembles an inverted LMC response, adding to the rising and decaying phases of the photoreceptor's response. ^c20
    - kind:: observation
    - where:: Results, shibire TS1 Shows that Synaptic Feedback Comes via Excitatory Conductances; Figure 6 F
    - quote:: "The time course of this estimate shows very little delay and resembles that of an inverted LMC response (compare Fig. 2), enhancing the rising and decaying phases of the photoreceptor output"
    - about:: [[photoreceptor response]], [[visual interneuron responses]], [[graded transmission]]
    - note:: The estimate is a subtraction of voltages, valid only where the membrane impedances of the two cell types are similar (the authors' stated condition).
- The photoreceptor's more depolarised resting potential and faster voltage responses in wild type than in shibire TS1 at 28 °C are attributed at least partly to excitatory feedback from the lamina's interneurons, active in the dark as well as in light. ^c21
    - kind:: interpretation
    - where:: Results, shibire TS1 Shows that Synaptic Feedback Comes via Excitatory Conductances
    - quote:: "the more depolarized resting potential and faster voltage responses of WT photoreceptors result at least partly from excitatory feedback to WT photoreceptor terminals"
    - about:: [[resting membrane potential]], [[graded transmission]], [[photoreceptor response]]
    - note:: Bears on whether cells after the photoreceptor release at rest: the feedback must include "a maintained, tonic component". Rests on shibire blocking all vesicle release above 27 °C, which the article takes from other work.
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The model assumes that the feedback from the lamina's interneurons to photoreceptor terminals is fast, depends on voltage and has a maintained, tonic component. ^c22
    - kind:: model
    - where:: Results, Key Elements of a Feedback Model, assumption (2)
    - quote:: "The feedback from the interneurons to photoreceptor terminals is fast, voltage dependent, and includes a maintained, tonic component"
    - about:: [[graded transmission]], [[visual system model]]
    - note:: Supported by the shibire experiment and by the ribbon structure of the feedback synapses, which the authors associate with a high rate of release (from cited work).
- The model assumes that the feedback uses a transmitter that opens depolarising conductances on the photoreceptor terminals, possibly glutamate and/or acetylcholine. ^c23
    - kind:: model
    - where:: Results, Key Elements of a Feedback Model, assumption (3)
    - quote:: "The feedback uses transmitter(s) that activate depolarizing conductances on photoreceptor terminals"
    - quote:: "possibly glutamatergic, as both LMCs and ACs show glutamate-like immunoreactivity"
    - about:: [[glutamate]], [[acetylcholine]], [[sign of transmission]], [[visual system model]]
    - note:: An inference from the sign of the effect, not a measurement of the receptors. If the transmitter is glutamate, its effect on the photoreceptor terminal is excitatory.
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- The model's sign rule: light depolarises the photoreceptor, the LMCs hyperpolarise because the first (histaminergic) synapses invert the sign, their release falls, and so the excitatory feedback to the photoreceptor terminal falls. ^c24
    - kind:: model
    - where:: Results, Key Elements of a Feedback Model; Introduction
    - quote:: "When light depolarizes a photoreceptor, LMCs hyperpolarize, because of the sign inversion at the first (histaminergic) synapses. As the voltage drops in LMCs so does their synaptic transmission."
    - about:: [[sign of transmission]], [[graded transmission]], [[histamine]], [[visual system model]]
    - note:: The photoreceptor-to-LMC step is graded, not spiking; the more depolarised an LMC the more transmitter it is said to release.
- The more depolarised the interneurons are, the more transmitter they are taken to release onto the photoreceptor terminals, raising the excitatory conductance there. ^c25
    - kind:: model
    - where:: Results, Function of the Feedback: (1) Rapid Gain Control
    - quote:: "the more transmitter they release onto photoreceptor terminals, causing an increase in excitatory conductance"
    - about:: [[graded transmission]], [[visual interneuron responses]]
    - note:: No release-against-voltage curve is given; the text calls the feedback synapses' "transmission gain characteristics" "fairly uncertain".
- The assumption that amacrine cells hyperpolarise to light increments (sign-inverting) is held likely to be correct, but it was not measured. ^c26
    - kind:: interpretation
    - where:: Discussion, Model of Synaptic Signal Transfer
    - quote:: "There are four reasons why we believe that our assumption of sign inverting amacrine cells, which hyperpolarize to light increments, is likely to be correct."
    - about:: [[visual interneuron responses]], [[sign of transmission]]
    - note:: Cuts against a simple account: an earlier recording from amacrine cells of another fly (see Leads) found small depolarisations, and the authors state that if those were the whole output, amacrine cells would give a weaker, tonic feedback and monopolar cells (L2, possibly L4) the fast modulation.
- Recordings from the lamina of dipteran flies have given no compelling evidence for graded depolarising responses beyond those of photoreceptor axons and slower field potentials. ^c27
    - kind:: observation
    - where:: Discussion, Model of Synaptic Signal Transfer
    - quote:: "yet these studies have provided no compelling evidence for graded depolarizing responses beyond those attributed to photoreceptor axons and slower laminal field potentials"
    - about:: [[visual interneuron responses]]
    - note:: A statement about the literature of recordings in the lamina, given as the authors' reason; the studies are listed in the article's Discussion.
- The photoreceptor's noise variance follows the LMC potential, peaking when LMCs hyperpolarise the most. ^c28
    - kind:: observation
    - where:: Results, Function of the Feedback: (2) Regulation of the Signal Quality; Figure 7 E
    - quote:: "The dynamics of noise variance mirror the LMC potential with clear peaks appearing when LMCs hyperpolarize the most"
    - about:: [[photoreceptor response]], [[graded transmission]]
    - note:: Four wild-type photoreceptors, naturalistic stimulus repeated more than 100 times. Read as evidence that LMC activity reaches the photoreceptor.
- In a bright pulse, the rate of LMC hyperpolarisation is fastest when the rate of photoreceptor depolarisation is at a local minimum, and the photoreceptor depolarises fastest soon after the LMC begins to depolarise. ^c29
    - kind:: observation
    - where:: Figure 9 legend
    - quote:: "When the rate of LMC hyperpolarization is at its fastest (c), the rate of photoreceptor depolarization reaches its local minimum. The photoreceptor depolarizes at its fastest rate (d) soon after LMC has begun to depolarize."
    - about:: [[photoreceptor response]], [[visual interneuron responses]]
    - note:: Time scale in milliseconds (a 10 ms pulse, with an axis break); no number given for "soon". Read by the authors as the feedback acting at once.
- A WT LMC conveys six times more information than a photoreceptor at dim naturalistic stimulation and only two times at bright stimulation, as the channel capacity nears its limit. ^c30
    - kind:: measurement
    - where:: Figure 8 legend
    - quote:: "Summing input from six photoreceptors, WT LMCs (n = 3) convey six times more information than a photoreceptor at dim naturalistic stimulation, but only two times at bright stimulation as the channel capacity approaches its limit."
    - about:: [[visual interneuron responses]], [[photoreceptor response]], [[sensory adaptation]]
    - note:: Rate of information transfer from the triple-extrapolation method; the explanation (summing six photoreceptors) is the authors'.
- Information transfer rates of photoreceptors and LMCs rise with brightening of the stimulus. ^c31
    - kind:: observation
    - where:: Results, Function of the Feedback: (2) Regulation of the Signal Quality; Figure 8 C
    - quote:: "Fig. 8 C shows that brightening, i.e., increasing the stimulus SNR, generates a concomitant increase in information transfer rates of photoreceptors and LMCs."
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: The Discussion also says the feedback makes the rate "almost independent of the intensity (Fig. 8 C)"; the two statements are in tension and the figure was not looked at.
- The mean membrane potential of LMCs changed less than 5 mV when stimulation was switched from darkness to naturalistic light of different luminance, so mean light intensity had only a small influence on the mean LMC output. ^c32
    - kind:: observation
    - where:: Supplement, Figure 3 legend
    - quote:: "Since the mean LMC voltage remained practically unchanged when the stimulation was repeatedly altered from darkness to naturalistic stimulation (NS) of different luminance, the mean light intensity had only a small influence on the mean LMC output."
    - quote:: "changed &lt;5 mV over the experiments"
    - about:: [[visual interneuron responses]], [[sensory adaptation]], [[resting membrane potential]]
    - note:: WT LMCs; the mean potential drifted by about 20 mV between two series from the same cell 20 min apart, which did not reduce the responses. The LMC's resting level is the same in the dark and under a mean light: it signals change, not mean level.
- In a schematic account with no feedback, phototransduction alone gives a 45 mV response from a resting potential of -85 mV (peaking near -40 mV); with feedback, the wild-type resting potential is -75 mV and the response peaks at -25 mV. ^c33
    - kind:: model
    - where:: Discussion, Dissecting the Feedback Model; Figure 10
    - quote:: "Phototransduction alone generates a 45-mV response superimposed on a −85 mV resting potential, i.e., the response peaks around −40 mV."
    - quote:: "Background feedback causes a −75-mV resting potential."
    - quote:: "allows the presynaptic potential to reach −25 mV"
    - about:: [[resting membrane potential]], [[photoreceptor response]], [[visual system model]]
    - note:: The authors call Figure 10 "Schematic and qualitative" and add voltages that in reality conductances do not do. The -85 mV is taken from shibire TS1 warmed (Fig. 6 D).
- Feedback conductances at the photoreceptor terminal shorten the photoreceptor's membrane time constant and so make its response faster; without them the time constant is large and the rise slow. ^c34
    - kind:: interpretation
    - where:: Results, Function of the Feedback: (1) Rapid Gain Control; Discussion, Dissecting the Feedback Model
    - quote:: "The enhanced synaptic feedback increases their membrane conductances, thus giving them a smaller membrane time constant"
    - quote:: "The lack of feedback conductances makes the membrane time constant large and so the rise of the response to a light flash relatively slow."
    - about:: [[membrane time constant]], [[photoreceptor response]]
    - note:: No time constant is given as a number.
- The naturalistic light pattern used the response ranges of the cells fully: 30 to 60 mV in amplitude and 2 to 200 Hz in frequency. ^c35
    - kind:: observation
    - where:: Materials and Methods, Light Stimulation and Data Collection
    - quote:: "used fully the response ranges of the cells (30–60 mV, 2–200 Hz)"
    - about:: [[photoreceptor response]], [[visual interneuron responses]]
    - note:: Photoreceptors and LMCs are not told apart in the sentence.
- A stimulus of 1° gave the same photoreceptor response as one of 5°, so that lateral interactions were minimal during stimulation at the centre of the receptive field. ^c36
    - kind:: observation
    - where:: Materials and Methods, Light Stimulation and Data Collection; Supplement, Figure 1 A
    - quote:: "The responsiveness of photoreceptors remained unchanged when stimulated with a small field light source that extended only 1°, as seen by the fly"
    - about:: [[ommatidial optics]], [[photoreceptor response]]
    - note:: n = 20 responses; supplement: "no significant differences between the responses to 1° and 5° stimuli". The receptive-field half-width of 5° to 6° is from cited work (see Leads).
- The ERG of a wild-type fly to a bright pulse shows prominent on- and off-transients on a slower background signal. The transients disappear in shibire TS1 flies warmed to 28 °C or above. ^c37
    - kind:: observation
    - where:: Results, ort P306 Photoreceptors Show Enhanced Responsiveness; Supplement, Figure 4 legend
    - quote:: "ERGs of WT flies have prominent on- and off-transients superimposed on a slower background signal"
    - quote:: "disappear from the ERG of shibire TS1 when these mutants are warmed to ≥28°C"
    - about:: [[photoreceptor response]], [[visual interneuron responses]]
    - note:: The authors take the transients to reflect transmission from photoreceptors to the lamina's neurons and the background to reflect photoreceptors' graded responses; they say this had not been tested in Drosophila before.

## Leads

- Anatomy of one lamina cartridge, as the article gives it from Meinertzhagen and O'Neil 1991 and Meinertzhagen and Sorra 2001: terminals of R1 to R6, one from each of six neighbouring ommatidia, each make about 50 tetrad output synapses, 283 in one complete reconstruction, which release histamine onto two LMCs and a finger of an amacrine cell; the photoreceptor terminal receives 48 synapses from amacrine cells and 25 from LMCs (amacrine cells about 65% of its synapses). Read there.
- Histamine release and a histamine-gated chloride channel at the photoreceptor-LMC synapse: Hardie 1989 (Nature 339:704-706); Gengs et al. 2002 (J. Biol. Chem. 277:42113-42120); ort P306 lowers LMC histamine sensitivity at least 10-fold, in vitro (Gengs 2002).
- Photoreceptor-to-LMC transfer at the graded synapse, tonic release and rate of information transfer: Juusola, Uusitalo and Weckström 1995 (J. Gen. Physiol. 105:117-148); Uusitalo et al. 1995 (J. Neurophysiol. 74:470-473); Juusola et al. 1996 (Trends Neurosci. 19:292-297); de Ruyter van Steveninck and Laughlin 1996 (Nature 379:642-645).
- Light adaptation and response dynamics of Drosophila photoreceptors at 25 °C and with temperature: Juusola and Hardie 2001 a and b (J. Gen. Physiol. 117:3-25 and 27-42).
- Receptive field of a Drosophila photoreceptor, half-width estimated at 5 to 6 degrees: Gotz 1964; Heisenberg and Buchner 1977; Stavenga 2003 (J. Comp. Physiol. A 189:189-202).
- Six photoreceptors that look at the same visual field summed into one LMC (neural superposition): Kirschfeld 1967 (Exp. Brain Res. 3:248-270) and Kirschfeld 1976.
- Intracellular recordings from three amacrine cells in Phaenicia, small depolarisations (under 5 mV) to light increments, slower than photoreceptors: Douglass and Strausfeld 2005 (Vis. Neurosci. 22:345-358). Contrasts with the sign this article assumes.
- Chemical neuroanatomy of the fly's movement detection pathway, glutamate-like immunoreactivity in LMCs and amacrine cells: Sinakevitch and Strausfeld 2004 (J. Comp. Neurol. 468:6-23); choline acetyltransferase: Yasuyama et al. 1996 (J. Neurobiol. 30:205-218).
- Matched filtering and predictive coding in LMCs of the fly: Srinivasan, Laughlin and Dubs 1982; Srinivasan, Pinter and Osorio 1990; van Hateren 1992 (J. Comp. Physiol. A 171:157-170).
- Supplementary Figures S1 to S5 and Table S2 (extrapolation parameters) not read as figures; Figure 6 and Figure 9 voltages and times are read only from the text and legends.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1085/jgp.200509470
- By Europe PMC's record: Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila. *The Journal of general physiology*, 2006. Open access: yes, licence cc by-nc-sa.
- Directory: paper/
    - `PMC2151524.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC2151524.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 22 files, 2.4 MB. 20 are images (the article's figures among them).
- The other files: `jgenphysiol_jgp.200509470_1.pdf`, `jgenphysiol_jgp.200509470_index.html`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/jgenphysiol_jgp.200509470_1.pdf` → `jgenphysiol_jgp.200509470_1.md` beside it: 14,715 characters from 4 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 4 of 4, by a helper, and one place of page 2 by the agent that ran the check. The six formulas of Table II, which the converter had garbled, written as maths; Table I right; four colons, in references, right as they stood; '(?22°C)' corrected to (∼22°C).
