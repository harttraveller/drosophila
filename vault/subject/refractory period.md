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

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c06|c06]] *model*. After a spike a neuron is refractory for 2.2 ms, and synaptic input in that time is discarded.
- [[Minnick 2026#^c17|c17]] *model*. Sensory and visual-projection neurons are driven spike for spike with no refractory period, and each Poisson event raises a driven neuron by 68.75 mV, so that it fires at every event outside its refractory period.
- [[Minnick 2026#^c18|c18]] *model*. With the refractory period, a drive of rate r gives r/(1 + 0.0022 r) spikes per second, 259 spikes per second at 600 Hz.
