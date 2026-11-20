---
kind: source
key: fpgafly-2026
title: "FPGAFly: A 166.7k-Neuron Fruit-Fly Connectome on One FPGA via Deferred Spike Expansion and Shared-Codeword States"
authors: not given in the transcription
year: 2026
journal: arXiv:2610.38118 (submitted to IEEE, by its own footnote)
doi: 10.48550/arXiv.2610.38118
stage: partial
text: paper/2610.38118.source.md
conditions: A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.
read: 2026-11-20, for the model's footing; the whole text (abstract, model, methods, results, discussion, both tables) from the authors' LaTeX. Nothing on the fly was measured, so the claims are about the model's assumptions and its checks.
---
A hardware paper. A leaky integrate-and-fire model of the male central nervous system connectome (brain and nerve cord) is fitted onto one FPGA by queueing one descriptor for each spike and by packing each neuron's state into 24 bits. What is said of the model itself is a few lines of constants and update rules; the rest is about memory, timing and how little the compressed state changes the model's own output.

## Conditions

- Not an animal. Network: "derived from MaleCNS v1.0", 166.7k neurons, 25.6M neuron-pair connections, brain and ventral nerve cord.
- Neuron model: leaky integrate-and-fire with a synaptic state, in fixed-point arithmetic; one step is 0.1 ms.
- Inputs: lamina neurons get a constant background drive; a pulse encoder maps 16x16 grayscale MNIST images onto 3335 visual input neurons. Value of the drive I: not stated.
- Readout: a linear readout trained offline on 50k MNIST images over 554 selected neurons. Accuracy 86.91% with the uncompressed state format.
- What it was compared with: the same network in an uncompressed 41-bit state format, and other state formats, in software. Never with fly recordings. The reference is the model itself.
- Hardware: Gowin GW5AST-LV138 at 80 MHz; windows of 100 ms (1000 steps).
- How counts of synaptic contacts become the 18-bit weights, and how the sign is set, is not stated in the text.

## Claims

- The neuron is a frozen fixed-point leaky integrate-and-fire model with a membrane state u and a synaptic state g, built on the MaleCNS v1.0 connectome. ^c01
    - kind:: model
    - where:: Model and Architecture, Neuron Model
    - quote:: "The network is a frozen fixed-point leaky integrate-and-fire model derived from MaleCNS v1.0 [2]."
    - about:: [[whole-brain model]]
- A non-refractory neuron is updated each step by u' = u + R(1307(I-u) + 2588g) and g' = g + R(-5191g), where R is a rounding and I is the input drive. ^c02
    - kind:: model
    - where:: Neuron Model, equation (1)
    - quote:: "u'=u+R(1307(I-u)+2588g),\;\; g'=g+R(-5191g)"
    - about:: [[whole-brain model]], [[membrane time constant]], [[synaptic time constant]]
    - note:: The membrane relaxes toward the drive I, so with I = 0 it relaxes toward 0 and the model has no separate resting potential. The value of I for any neuron other than the lamina is not stated.
- Every neuron has the same membrane time constant, 20 ms. ^c03
    - kind:: model
    - where:: Neuron Model
    - quote:: "$\tau_m=20$ ms"
    - about:: [[membrane time constant]], [[whole-brain model]]
    - note:: The text says the constants of equation (1) are exponential integration factors for this value at a step of 0.1 ms; one value is used for all neurons.
- Every neuron has the same synaptic time constant, 5 ms. ^c04
    - kind:: model
    - where:: Neuron Model
    - quote:: "$\tau_g=5$ ms"
    - about:: [[synaptic time constant]], [[whole-brain model]]
- A neuron spikes when its membrane state u' exceeds 896 (a fixed-point number with seven fractional bits), and is then reset to u = g = 0. ^c05
    - kind:: model
    - where:: Neuron Model
    - quote:: "If $u'>896$, the neuron spikes, resets $u=g=0$"
    - about:: [[spike threshold]], [[whole-brain model]]
    - note:: No unit is given for u. Our arithmetic: 896 / 2^7 = 7 in the units of the drive I. The reset value is 0, the same as the value the membrane relaxes to when I = 0.
- After a spike a neuron is refractory for 22 steps, 2.2 ms at a step of 0.1 ms. ^c06
    - kind:: model
    - where:: Neuron Model; Introduction
    - quote:: "remains refractory for 22 steps"
    - quote:: "Uniform 18-step source delays and 22-step refractoriness"
    - about:: [[refractory period]], [[whole-brain model]]
    - note:: Our arithmetic for 2.2 ms. The text gives the step as 0.1 ms.
- A refractory neuron holds u = g = 0 and does not take up a delivered event. ^c07
    - kind:: model
    - where:: Neuron Model; Shared-Codeword State Encoding
    - quote:: "Each due event adds its weight $w$ to a nonrefractory target’s $g$"
    - quote:: "Refractory neurons hold $u=g=0$"
    - about:: [[refractory period]], [[whole-brain model]]
- All synapses share one delay of 18 steps, 1.8 ms. ^c08
    - kind:: model
    - where:: Neuron Model
    - quote:: "All synapses share an 18-step (1.8 ms) delay."
    - about:: [[synaptic delay]], [[whole-brain model]]
- A delivered event adds the connection's weight w to the target's synaptic state g, so a connection's effect is one fixed amount for each presynaptic spike. ^c09
    - kind:: model
    - where:: Neuron Model
    - quote:: "Each due event adds its weight $w$ to a nonrefractory target’s $g$, followed by saturation, encoding, and immediate writeback."
    - about:: [[synaptic strength per contact]], [[whole-brain model]]
    - note:: The synaptic state then drives u through the term 2588g of equation (1); there is no change of w with use.
- The connections are stored as 25.6M neuron-pair connections, each with a signed 18-bit weight. ^c10
    - kind:: model
    - where:: Neuron Model
    - quote:: "A compressed sparse row (CSR) table stores its 25.6M neuron-pair connections with signed 18-bit weights."
    - about:: [[sign of transmission]], [[synapse count]], [[whole-brain model]]
    - note:: The text does not say how the weights come from synapse counts or what sets the sign.
- Neurons receive input only from spikes through weights and, for the lamina, a constant background drive I; a pulse encoder drives 3335 visual input neurons from an image. ^c11
    - kind:: model
    - where:: Neuron Model
    - quote:: "For stimulus input, lamina neurons receive constant background drive $I$, and a pulse encoder maps $16\times16$ grayscale images to 3335 visual input neurons."
    - about:: [[whole-brain model]], [[ongoing brain activity]]
    - note:: The text does not say what drives the rest of the network when no image is shown, nor whether it is silent. No firing rate of the model at rest is given.
- The model saturates and quantizes each neuron's states on every delivered event, so that the order in which events arrive changes the trajectories. ^c12
    - kind:: model
    - where:: Introduction
    - quote:: "our model saturates and quantizes states on each delivered event, so queueing spikes in parallel lane completion order alters trajectories"
    - about:: [[network stability]], [[whole-brain model]]
- The range of u and g treated as normal is u from -4096 to 896 and g from -1024 to 1023; states outside it can occur and are clipped or quantized. ^c13
    - kind:: model
    - where:: Shared-Codeword State Encoding; State Formats
    - quote:: "$\mathcal N$ denotes $u\in[-4096,896]$ and $g\in[-1024,1023]$"
    - quote:: "out-of-range clipping and quantization cause the state trajectories to diverge [29]"
    - about:: [[network stability]], [[whole-brain model]]
    - note:: The text does not say how often, or in which neurons, states leave the range.
- The largest fan-out of a neuron in the network is 11.2 thousand connections, and fan-out is heavy-tailed. ^c14
    - kind:: anatomy
    - where:: Introduction
    - quote:: "which is heavy-tailed in fly connectomes [23] and reaches 11.2k here"
    - about:: [[synapse count]]
- Compressing each neuron's state to a shared 24-bit code keeps the compressed model close to the uncompressed one: population correlation in 5 ms bins 0.9904 to 0.9995 and firing-rate mean absolute error over active neurons 0.0709 to 0.231 Hz, with an exact spike match of 42.17%. ^c15
    - kind:: model
    - where:: Table 1; Discussion and Conclusion
    - quote:: "Shared 24-bit (proposed)</strong></td>"
    - quote:: "keeping 0.9904–0.9995 population correlation and 0.0709–0.231 Hz rate error"
    - about:: [[whole-brain model]], [[network stability]]
    - note:: Not about the fly: both runs are the same model in two number formats, on the four test streams (all-black, MNIST, all-white, alternating). The ranges are minimum to maximum over those streams.
- A model in which independent fixed-point fields of 24 bits hold the states suppresses 62.6% of spikes and loses its population dynamics (correlation as low as -0.0017). ^c16
    - kind:: model
    - where:: Results, State Formats; Table 1
    - quote:: "The independent 24-bit format failed routing, suppressed 62.6% of spikes, and altered 987 predictions despite accuracy tuning, severely distorting network dynamics."
    - about:: [[network stability]], [[whole-brain model]]
    - note:: A result about number precision, not about the fly. It shows the model's output can fall silent in part from how its states are rounded.
- The model, run on the readout task, classifies 16x16 MNIST images at 86.91% accuracy from 554 selected neurons by a linear readout. ^c17
    - kind:: model
    - where:: Table 1; Evaluation Methods
    - quote:: "a linear readout trained offline on 50k MNIST images accumulates ten class scores across 554 selected neurons"
    - quote:: "<td style="text-align: center;">86.91%</td>"
    - about:: [[whole-brain model]]
    - note:: The only check of the model against something other than itself, and it is a task of images, not a comparison with the fly. The text gives no firing rates or activity of identified neurons.

## Leads

- Software simulations of whole-brain fly models: "Software simulations of whole-brain Drosophila models still run 4.4–14$\times$ slower than real time in Brian 2 [3, 12, 13]". Among those cited: Shiu et al. 2024, *Nature* 634:210-219, "A Drosophila computational brain model reveals sensorimotor processing" [3]. The text does not say whether its own constants were taken from that model; read that source for its constants.
- F. Wang et al. 2025, "Neuromorphic simulation of Drosophila melanogaster brain connectome on Loihi 2", arXiv:2508.16792 [13]: the same kind of brain model on 12 Loihi 2 chips, with activity-dependent run times.
- Lin et al. 2024, "Network statistics of the whole-brain connectome of Drosophila", *Nature* 634:153-165 [23]: the heavy-tailed fan-out.
- Berg et al. 2026, "Sexual dimorphism in the complete Drosophila male central nervous system connectome", *Cell* 189:5504-5526.e15 [2]: the MaleCNS v1.0 the network is built from.
- Lappalainen et al. 2024, *Nature* 634:1132-1140 [4], and Nanami et al. 2024, *Front. Neurosci.* 18:1384336 [22] (a data-driven spiking model of the olfactory system): other connectome-based networks, not read here.
- Anything on how counts become weights, the sign rule, and the value of the drive I may be in the authors' code at https://github.com/ZiyangYE/FPGAFLY_ISCAS2027, which was not given.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://arxiv.org/abs/2610.38118
- Directory: paper/
    - `2610.38118.pdf`: arXiv's PDF, from https://arxiv.org/pdf/2610.38118
    - `2610.38118.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **Not compared with the pages**: a PDF's text can give signs, tables and formulas wrongly.
    - `source/2610.38118.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2610.38118, unpacked in `source/unpacked/` (5 files). Nothing in it was run.
    - `2610.38118.source.md`: **the transcription to read for maths and tables**, made from the authors' LaTeX (`main.tex`) with `uv run transcribe tex`. Its maths and tables are the authors' own text, not read from the page. What the tool reported:
        - citations written as numbers: 33
        - citation keys that no bibliography has: 0
        - references to figures, tables and equations written as numbers: 12
        - figures: 3; tables: 2; numbered equations: 2
        - HTML left in the Markdown (tables with spanning cells): 2
        - maths that does not parse as LaTeX: 0
