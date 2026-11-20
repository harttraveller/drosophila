---
kind: subject
type: quantity
---
The time after an action potential in which a neuron cannot fire another.

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c05|c05]] *model*. The refractory period is 2.2 ms.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c06|c06]] *model*. After a spike a neuron is refractory for 22 steps, 2.2 ms at a step of 0.1 ms.
- [[FPGAFly 2026#^c07|c07]] *model*. A refractory neuron holds u = g = 0 and does not take up a delivered event.

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c06|c06]] *model*. When a model neuron fires, a templated spike of 2 ms is inserted in its voltage trace, with a peak of 20 mV that is cosmetic and an undershoot to −72 mV.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c06|c06]] *model*. After a spike a neuron is refractory for 2.2 ms, and synaptic input in that time is discarded.
- [[Minnick 2026#^c17|c17]] *model*. Sensory and visual-projection neurons are driven spike for spike with no refractory period, and each Poisson event raises a driven neuron by 68.75 mV, so that it fires at every event outside its refractory period.
- [[Minnick 2026#^c18|c18]] *model*. With the refractory period, a drive of rate r gives r/(1 + 0.0022 r) spikes per second, 259 spikes per second at 600 Hz.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c04|c04]] *model*. The absolute refractory period is 2 ms.
- [[Schuecker 2017#^c09|c09]] *model*. A spike resets the potential to the reset value, where it is held for the refractory period.
- [[Schuecker 2017#^c24|c24]] *model*. The refractory period only matters at very high input, where the neuron's rate saturates at 500 spikes/s for the given parameters.
- [[Schuecker 2017#^c25|c25]] *observation*. In the runaway high-activity state of the model, neurons fire regularly and close to the reciprocal of their refractory period.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c10|c10]] *model*. The refractory period is set to 2.2 ms.
- [[Shiu 2024#^c21|c21]] *model*. After a spike the neuron's potential is reset to rest and cannot change during the refractory period.
- [[Shiu 2024#^c53|c53]] *interpretation*. Robustness to the membrane time constant, the delay and the refractory period was not tested, on the argument that they only change overall firing rates.

### [[Tobin 2017]]

Adult female D. melanogaster brain, 8 to 10 days old, one animal, fixed and cut for serial-section electron microscopy (not a recording); glomerulus DM6 of the antennal lobe on both sides, with passive compartmental models (NEURON) built on the reconstructed projection neurons and on electrophysiology of other flies from earlier studies; no temperature given.

- [[Tobin 2017#^c39|c39]] *model*. The model's ORNs were independent Poisson spike generators at 2.2 spikes a second each (12 spikes in 200 ms in a whole antenna's ORNs), with a spike rejected if it came less than 4 ms after the last one of that ORN.
