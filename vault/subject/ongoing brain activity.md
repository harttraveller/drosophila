---
kind: subject
type: behaviour
aliases: [spontaneous brain activity, resting-state activity, brain-wide activity]
---
What the nervous system as a whole does with no stimulus given: how much of it is active, how the activity is organised across regions, and how it changes with what the fly is doing (walking, flying, grooming, sleeping).

## What the sources say

Not yet written.

## In the project

Not yet written.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Kazama 2009]]

Adult female Drosophila melanogaster, 2-5 days after eclosion, raised at 25 °C on a 12 h light/12 h dark cycle. In vivo recordings from antennal lobe projection neurons (cell-attached for spikes, whole-cell for currents and voltages) and from olfactory receptor neurons (extracellular, from the sensillum); room temperature during recording not stated. A simple model of ORN-to-PN synaptic transmission driven by recorded ORN spike trains.

- [[Kazama 2009#^c01|c01]] *measurement*. Projection neurons fire spontaneously, typically 1 to 5 spikes a second, when there is no odour.
- [[Kazama 2009#^c04|c04]] *measurement*. Spontaneous excitatory synaptic currents in DM4 projection neurons arrive at 74.9 Hz (s.e.m. 8.6, 8 neurons) with one antenna removed.
- [[Kazama 2009#^c05|c05]] *observation*. The spontaneous synaptic current rate in a DM4 projection neuron is not substantially different from the mean ORN rate multiplied by the number of DM4 ORNs, as expected if every ORN contacts every PN.
- [[Kazama 2009#^c06|c06]] *observation*. Projection neurons in a glomerulus receive "an ongoing barrage of large, fast, spontaneous" excitatory synaptic currents with no odour.
- [[Kazama 2009#^c07|c07]] *observation*. Olfactory receptor neurons fire spontaneously in an irregular way, with many short intervals between spikes.
- [[Kazama 2009#^c08|c08]] *observation*. Two ORNs of the same type recorded together spike independently of each other.
- [[Kazama 2009#^c09|c09]] *observation*. Spontaneous spikes of projection neurons in the same glomerulus are synchronised, on the same side and across the two sides of the brain, and are not correlated between projection neurons of different glomeruli.
- [[Kazama 2009#^c10|c10]] *observation*. The peak of the spontaneous cross-correlation is higher for projection neurons in one glomerulus on the same side than for those on opposite sides.
- [[Kazama 2009#^c11|c11]] *measurement*. Of the spikes of a projection neuron, 13 per cent (s.e.m. 1.0) fall within 1.6 ms of a spike of its partner in the same glomerulus on the same side at rest, and 16.7 per cent (s.e.m. 1.3) during an odour.
- [[Kazama 2009#^c12|c12]] *measurement*. During an odour, 7.0 per cent (s.e.m. 1.8, 7 pairs) of spikes of projection neurons in one glomerulus on opposite sides are synchronous, and 0.9 per cent (s.e.m. 0.7, 15 pairs) of spikes of projection neurons in different glomeruli.
- [[Kazama 2009#^c13|c13]] *observation*. Weak odours that raise the projection neurons' rate by only 10 to 30 spikes a second raise their correlation as much as strong odours that raise it by over 150 spikes a second.
- [[Kazama 2009#^c15|c15]] *observation*. After the antennae's ORN input to a palp glomerulus was removed by taking off the maxillary palps, pairs of projection neurons of that glomerulus still show correlated membrane-potential fluctuations, with and without odour.
- [[Kazama 2009#^c16|c16]] *observation*. Without direct ORN input the membrane-potential fluctuations of a palp projection neuron are much smaller than with it, and the correlated fluctuations from central input are much smaller than those driven by ORNs.
- [[Kazama 2009#^c17|c17]] *observation*. In a fly with palps and antennae intact, a palp projection neuron shows large spontaneous excitatory potentials, some of which trigger spontaneous action potentials.
- [[Kazama 2009#^c18|c18]] *observation*. The correlation between spikes of two projection neurons of one glomerulus is largely unaffected by 5 µM picrotoxin, a blocker of GABA-A receptors.
- [[Kazama 2009#^c35|c35]] *observation*. No odour-evoked oscillations were seen in the antennal lobe in these recordings, and the correlations found are non-oscillatory and not GABA-A dependent.

### [[Minnick 2026]]

A model, not an animal. The BANC connectome of an adult female brain and ventral nerve cord (172,433 neurons, 35.7 million synapses) run as leaky integrate-and-fire units with the parameters of Shiu et al. 2023, in Brian 2 at 0.1 ms, alone and inside the NeuroMechFly body (MuJoCo); driven by Poisson spike trains; sign by the predicted transmitter of the sending neuron. No recordings from flies.

- [[Minnick 2026#^c20|c20]] *model*. The network has no spontaneous activity, no neuromodulation, only chemical synapses, point neurons with one sign each, and one animal as its source.
- [[Minnick 2026#^c21|c21]] *interpretation*. Each of these omissions is known to matter, by the authors' account.
- [[Minnick 2026#^c22|c22]] *model*. The network with no input is silent: the as-read network fires none of its Kenyon cells when started from silence.
- [[Minnick 2026#^c23|c23]] *model*. With no receptor input, after a warm-up, the as-read network still fires 67% of its Kenyon cells, and 5 Hz of receptor input switches the activity on so that it stays on once the input is removed.
- [[Minnick 2026#^c41|c41]] *model*. With no background activity, a neuron cannot lower a rate that is already zero, so inhibitory-signed pathways show nothing: seven regions evoke no response elsewhere, three of them (noduli, protocerebral bridge, rest of the central complex) because 71 to 100% of their output synapses come from cells signed inhibitory.
- [[Minnick 2026#^c42|c42]] *interpretation*. The steering neurons act on a silent network only by excitation of the driven side, and the authors attribute the misses to the absence of ongoing activity.
- [[Minnick 2026#^c43|c43]] *model*. Adding independent Poisson input of 2 to 10 Hz to every neuron keeps LPLC2 driving the giant fibre (24.5, 14.2 and 5.2 Hz above control at 2, 5 and 10 Hz) and lets the steering neurons act by suppression.
- [[Minnick 2026#^c44|c44]] *model*. On a 2 Hz background, DNp09 and MDN act by suppression of leg drive, the opposite of the sign measured in the animal for DNp09.
- [[Minnick 2026#^c46|c46]] *model*. Driving each region alone at 40 Hz makes 139 of the 552 region pairs respond at 0.1 Hz per neuron or more, a sparser map than the 358 pairs joined by synapses.
- [[Minnick 2026#^c47|c47]] *model*. In the body, the intact network's mushroom body fires 1.93 spikes per neuron per 50 ms step with 77% of its neurons active, and the lateral horn 1.30, while the receptor neurons are driven at about 5.9 spikes per step.
- [[Minnick 2026#^c54|c54]] *model*. In the network as read the depression is not associative, because the as-read Kenyon cells fire without the odour (67% at 0 Hz receptor input).
