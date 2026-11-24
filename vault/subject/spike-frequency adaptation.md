---
kind: subject
type: behaviour
aliases: [adaptation, slow currents]
---
A neuron firing less for the same input the longer the input lasts, and the slow currents inside the cell that do it. Adaptation of a sense organ to a steady stimulus goes here too, said as such.

## What the sources say

*2026-11-20, from 5 sources.*

The claims here are thin. No source in the fly measured spike-frequency adaptation of a neuron as such (a fall in firing during a constant current step, with its time course). What the page holds is adaptation at the level of sense organs and circuits, a few remarks on sustained firing, and one model's note on what it lacks.

- **Adaptation of the response to a steady stimulus is common in the fly.** In the leg's stretch-sense neurons, two kinds stay active for as long as the leg is held (tonic, non-adapting) and three respond only during movement (phasic, adapting) ([[Mamiya 2018#^c01]]). Claw neurons held their calcium response through the hold ([[Mamiya 2018#^c02]]); hook neurons responded only at the start of a movement and the response fell away quickly ([[Mamiya 2018#^c03]]); club neurons responded in bursts to each movement ([[Mamiya 2018#^c04]]). This is a calcium signal in axons, not voltage or spikes, and it is the response of a sense organ and its axon, not of a cell's own current.
- **Temperature-sensing projection neurons adapt, by type.** The baseline firing rate of every projection neuron type adapted almost completely, within a few minutes, to a change in bath temperature within 23 to 25 °C ([[Liu 2015#^c06]]). Fast-cool neurons adapted strongly to a sustained decrease and slow-cool neurons little ([[Liu 2015#^c28]]). Warm neurons adapted to prolonged increases, and warm-cool neurons adapted strongly to sustained stimuli ([[Liu 2015#^c29]]). Slow-cool neurons adapt little to large steps, yet their responses to small steps adapt strongly ([[Liu 2015#^c30]]). These are whole-cell recordings in the fly, but the stimulus acted on the antenna, so the adaptation may lie in the sense organ, in the synapses, or in the cell; the claims do not say which.
- **A slower and a faster process are told apart in the antennal lobe.** The authors distinguish a slower effect of a receptor, on the scale of seconds, from the faster intrinsic transience of the local neurons (hundreds of milliseconds), and describe a slow presynaptic depression over tens of seconds in olfactory receptor neurons ([[Rozenfeld 2019#^c25]]). This is an interpretation, not a measurement in the claim itself.
- **Current injection gave no clear sign of adaptation in the cells tested.** Flight motoneurons respond to a constant injected current with slow tonic firing ([[Hurkey 2023#^c09]]). Constant light activation of the same cells gave a few spikes and then silence, which the authors think was a depolarization block, not adaptation ([[Hurkey 2023#^c23]]). Evoked spiking in compass (EPG) neurons did not rise overall after sleep deprivation, but was higher at 100 pA ([[Ho 2022#^c04]]); the authors read this as no change in the cell's own excitability ([[Ho 2022#^c08]]). That bears on excitability, not on adaptation, and no values are in the claims.
- **What a model assumes.** A spiking model of macaque visual cortex has no short-term synaptic plasticity, synaptic scaling or spike-frequency adaptation, and its authors suggest these may keep a real network out of the high-activity state ([[Schuecker 2017#^c37]]). This is a model of another animal and a suggestion, not a result.

**Not settled by these:**
- How much a fly neuron's firing falls under a constant current, and over what time. No claim gives it.
- Whether the slow adaptation in projection neurons ([[Liu 2015#^c06]]) is a property of the cell or of its inputs.
- Which fly neurons have slow currents at all.

**Against the model's assumption of no adaptation.** The fly's sense organs and some second-order neurons adapt to steady stimuli ([[Mamiya 2018#^c01]], [[Liu 2015#^c06]], [[Liu 2015#^c29]]), so a steady input does not stay steady further in. The evidence is for sensory and circuit adaptation, not for adaptation inside a neuron. Weak evidence that adaptation could bear on runaway activity comes only from a model of a macaque ([[Schuecker 2017#^c37]]).

**For it.** Flight motoneurons gave slow tonic firing to constant current ([[Hurkey 2023#^c09]]), and claw stretch neurons held their response ([[Mamiya 2018#^c02]]). Neither shows a fall over time, but neither is a test for one.

## In the project

- The model has none: a neuron under steady input fires at a steady rate.
- [[limitations#^B6|limitation B6]], [[limitations#^B10|limitation B10]]; hypothesis H7 of [[saturation]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c10|c10]] *observation*. Injected current in the slow motor neuron effectively modulated its spike rate.
- [[Azevedo 2020#^c25|c25]] *measurement*. The slow motor neuron's firing rate changed significantly for a 1° change in tibia angle.

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c04|c04]] *observation*. The spiking evoked by injected current in EPG neurons did not rise overall after sleep deprivation, but was higher at 100 pA.
    - qualified by [[Ho 2022#^c08]]

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c09|c09]] *observation*. Flight motoneurons respond to a constant injected current with slow tonic firing.
- [[Hurkey 2023#^c23|c23]] *observation*. Constant red-light activation with CsChrimson in the motoneurons gave a few spikes followed by silence, which the authors think was a depolarization block.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c06|c06]] *observation*. The baseline firing rate of every projection neuron type adapted almost completely, within a few minutes, to a change of the bath temperature within 23 to 25 °C.
- [[Liu 2015#^c28|c28]] *observation*. Fast-cool projection neurons showed strong adaptation to a sustained temperature decrease, and slow-cool projection neurons showed little.
- [[Liu 2015#^c29|c29]] *observation*. Warm projection neurons adapted to prolonged temperature increases, and warm-cool projection neurons responded to fast but not slow changes and adapted strongly to sustained stimuli.
- [[Liu 2015#^c30|c30]] *observation*. Slow-cool projection neurons adapt little to large temperature steps, yet their responses to small steps adapt strongly, as in the other projection neuron types.

### [[Mamiya 2018]]

Female Drosophila melanogaster, 1 to 5 days old, raised at 25 °C, recorded at room temperature (no number given). Head-fixed, right front leg's femur glued, tibia moved by a magnet; two-photon calcium imaging (GCaMP6f, 8.01 Hz) of leg proprioceptor axons in the ventral nerve cord. Calcium signal, not voltage or spikes.

- [[Mamiya 2018#^c01|c01]] *observation*. Responses of the leg stretch-sense neurons' axons sorted into five kinds: two that stay active for as long as the leg is held (tonic, non-adapting) and three that respond only during the movement (phasic, adapting).
- [[Mamiya 2018#^c02|c02]] *observation*. Claw neurons raised their calcium for as long as the tibia was held flexed or extended; the response held through the hold period of ramp-and-hold stimuli.
- [[Mamiya 2018#^c03|c03]] *observation*. Hook neurons responded only at the start of a movement, the response fell away quickly, and no steady activity was seen during the hold.
- [[Mamiya 2018#^c04|c04]] *observation*. Club neurons responded in bursts to each tibia movement, in either direction, across the joint range; a steady response during the hold was only occasional.
- [[Mamiya 2018#^c05|c05]] *observation*. Club neurons gave large calcium signals that lasted through a 4 s vibration of the tibia of 0.9 µm or 0.054 µm peak to peak at 100 to 2000 Hz; claw and hook neurons did not respond to the vibration.
- [[Mamiya 2018#^c09|c09]] *observation*. The steady response of claw neurons at one joint angle depends on the direction the joint came from: each sub-branch showed a larger steady calcium response when the tibia had moved in the direction that excites it.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c25|c25]] *interpretation*. A slower effect of the receptor, on the scale of seconds, is distinguished by the authors from the faster intrinsic transience of iLNs (hundreds of milliseconds); a slow presynaptic depression over tens of seconds in ORNs is also described.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c37|c37]] *interpretation*. The model has no short-term synaptic plasticity, synaptic scaling or spike-frequency adaptation, and the authors suggest these may prevent a real network entering the high-activity state.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c14|c14]] *measurement*. Spike adaptation, as the ratio of spikes in the first 500 ms to spikes in the first 1 s, is 60.5 ± 5.0% in Krasavietz class 1, 62.3 ± 9.0% in class 2, 96.1 ± 7.2% in NP1227 class 1 and 88.3 ± 8.4% in NP2426 class 1; values near 50% are less adapting and near 100% highly adapting.
- [[Seki 2010#^c15|c15]] *observation*. In Krasavietz class 1 and class 2 LNs the firing frequency rose linearly with the injected current and adapted moderately during the pulse.
- [[Seki 2010#^c16|c16]] *observation*. All 18 neurons recorded from GAL4-NP1227 fired in bursts.
- [[Seki 2010#^c17|c17]] *measurement*. NP1227 class 1 bursts held 7.4 ± 3.1 spikes at a mean frequency of 43.7 ± 22.3 Hz (n = 16), and a slow depolarizing potential lasting a few hundred milliseconds underlay several spikes of a burst.
- [[Seki 2010#^c18|c18]] *observation*. In NP1227 class 1 LNs the burst pattern became tonic as the injected current rose, and the firing frequency rose abruptly even at low current.
- [[Seki 2010#^c19|c19]] *observation*. NP2426 class 1 LNs fired tonically with fast adaptation and stopped spiking after a few action potentials; they could be made to fire through the whole pulse at about 10 mV above threshold.
- [[Seki 2010#^c20|c20]] *observation*. The strong adaptation of NP2426 class 1 LNs is most marked at 10 to 20 Hz, the range of the odour-evoked oscillation reported in the fly (about 10 Hz); no oscillatory response was seen in these LNs.
- [[Seki 2010#^c21|c21]] *observation*. Ten NP2426 neurons could not be put in a class: seven (group 1) were nearly inactive, with one spike or irregular spikes and a high threshold, and three (group 2) had dense arbors in almost all glomeruli, one firing tonically and two not spiking.
