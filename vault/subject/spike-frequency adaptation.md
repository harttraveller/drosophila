---
kind: subject
type: behaviour
aliases: [adaptation, slow currents]
---
A neuron firing less for the same input the longer the input lasts, and the slow currents inside the cell that do it. Adaptation of a sense organ to a steady stimulus goes here too, said as such.

## What the sources say

Not yet written.

## In the project

Not yet written.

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
