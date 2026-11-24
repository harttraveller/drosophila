---
kind: subject
type: behaviour
aliases: [spontaneous brain activity, resting-state activity, brain-wide activity]
---
What the nervous system as a whole does with no stimulus given: how much of it is active, how the activity is organised across regions, and how it changes with what the fly is doing (walking, flying, grooming, sleeping).

## What the sources say

*2026-11-20, from 32 sources.*

Almost all of the fly work here is calcium imaging or field potential, with a few patch recordings. A calcium signal is slow and is not a firing rate. A field potential does not say which cells fire.

**Where they agree: the resting fly's brain is not silent.**

- Cells fire with no stimulus, in recordings of single cells. Antennal lobe projection neurons fire 1 to 5 spikes a second with no odour ([[Kazama 2009#^c01]], [[Gouwens 2009#^c10]]). They receive "an ongoing barrage" of spontaneous synaptic currents, driven by spontaneously firing olfactory receptor neurons ([[Kazama 2009#^c06]], [[Kazama 2009#^c07]], [[Gouwens 2009#^c11]]). Clock neurons (lLNv) in an explant fire tonically or in bursts ([[McCarthy 2011#^c11]]). Tonic firing of cool-pathway neurons depends partly on input from the antenna ([[Liu 2015#^c13]], [[Liu 2015#^c14]]).
- Cells that do not spike still get input. Tibia flexor motor neurons follow the probe's movement in their membrane potential in periods with no spikes ([[Azevedo 2020#^c15]]).
- Whole-brain calcium imaging at rest, with no stimulus, shows large slow excursions and structured correlations between regions ([[Mann 2017#^c01]], [[Mann 2017#^c05]], [[Turner 2021#^c02]]). The calcium fluctuations are not a single time constant: the spectrum is 1/f^alpha with alpha 1.15 ([[Mann 2021#^c02]]) and the autocorrelation halves after about 90 s ([[Mann 2021#^c03]]).
- Tetrodotoxin, which blocks spikes, markedly reduces these fluctuations and largely removes the stereotyped correlations ([[Mann 2021#^c04]], [[Mann 2021#^c05]]). So in that preparation they depend on spikes.

**Numbers for firing at rest.** Few cells have been recorded. The model rows are what a model gives, not a measurement.

| Source | Value | Of what | Preparation | Claim |
|---|---|---|---|---|
| Kazama 2009 | 1 to 5 spikes/s, "typical" | antennal lobe projection neurons, several glomeruli, no odour | in vivo fly, patch | [[Kazama 2009#^c01]] |
| Dallmann 2026 | about 6 Hz at rest; about 12 Hz walking | one cell type (Roadrunner neurons) | head-fixed fly on a ball, patch | [[Dallmann 2026#^c01]] |
| Higuchi 2022 | 3.2 Hz, spread 8.6 Hz | all 18,728 modelled neurons, noise current injected | model, not the fly | [[Higuchi 2022#^c10]] |
| An 2026 | 4.3 Hz mean; median 0; 25.5% of neurons active | whole-brain integrate-and-fire model, noise 3.5 mV | model, not the fly | [[An 2026#^c15]] |

The two fly rows are for one cell class each. Neither says what the median neuron does.

**Fraction of the brain that is active.** One study counted this by a calcium rule. About a quarter of imaged neurons were "active" in waking flies, 24.05 ± 4.25 % ([[Tainton-Heap 2020#^c02]], rule at [[Tainton-Heap 2020#^c01]]). That is a calcium threshold, not spikes. The same cells are not the same from epoch to epoch: overlap between successive 5 min waking epochs was 23% ([[Tainton-Heap 2020#^c06]]). An imaging study found at most several hundred components out of about 10^5 neurons, and gives silent neurons as one reason for the gap ([[Aimon 2019#^c20]], [[Aimon 2019#^c21]]). Nearly one-third of ascending neurons examined were unresponsive ([[Chen 2023#^c02]]), and nearly all imaged descending neurons sit at their lowest calcium level when the fly rests, apart from a few ([[Braun 2024#^c02]]).

**Activity changes with what the fly is doing.**

- Walking raises activity across most of the brain, in head-fixed flies on a ball, by calcium imaging ([[Aimon 2019#^c01]], [[Aimon 2023#^c01]], [[Aimon 2023#^c04]], [[Schaffer 2023#^c07]], [[Brezovec 2024#^c02]]). Brezovec found walking-correlated signal in 39% of brain volume ([[Brezovec 2024#^c02]]).
- Walking explains only part of it: about 20% of regional variance (median R-squared 0.194) in [[Aimon 2023#^c03]]; a mean r-squared of 0.39 in [[Schaffer 2023#^c21]], who find the remaining activity of about the same size ([[Schaffer 2023#^c21]]).
- Not vision: the rise stays in a visually impaired mutant and with painted eyes ([[Aimon 2019#^c03]], [[Aimon 2023#^c09]]). It cuts across transmitter classes: cholinergic, GABAergic and glutamatergic lines all rise, with near-identical maps ([[Aimon 2023#^c11]], [[Aimon 2023#^c12]], [[Aimon 2023#^c13]]). Aminergic lines differ, and some serotonergic neurons fall during walking ([[Aimon 2023#^c16]], [[Aimon 2023#^c17]], [[Aimon 2023#^c18]]; also [[Schaffer 2023#^c10]] for a negatively correlated minority).
- Grooming raises activity only in some regions ([[Aimon 2019#^c04]], [[Aimon 2023#^c05]]); [[Schaffer 2023#^c20]] reads the pattern as tied to arousal or vigour across limbs, not to a kind of movement. That is the authors' reading.
- In descending neurons, about 60% encode walking and about 15% head grooming; only a very small fraction encode resting ([[Aymanns 2022#^c04]], [[Aymanns 2022#^c05]], [[Aymanns 2022#^c06]]). Roadrunner neurons rise before walking starts ([[Dallmann 2026#^c02]]).
- The source of the global rise is disputed. Brain-to-nerve-cord cutting leaves hardly any brain activity in forced walking ([[Aimon 2023#^c29]]); the authors propose movement and proprioceptive input ([[Aimon 2023#^c32]]). Others suggest ascending signals ([[Chen 2023#^c18]]), neuromodulators ([[Aimon 2019#^c09]]), or recurrent connectivity ([[Schaffer 2023#^c36]], [[Lin 2024#^c30]]). None of these is tested as a cause in the fly in the claims here.
- Sleep: pooled sleep and wake had about the same share of active neurons, but the sets of active neurons differ greatly, and activity falls through a sleep bout ([[Tainton-Heap 2020#^c02]], [[Tainton-Heap 2020#^c03]], [[Tainton-Heap 2020#^c13]]). Field-potential power is lower in sleep ([[Yap 2017#^c04]]), with a 7 to 10 Hz oscillation mostly in immobile sleeping flies ([[Yap 2017#^c06]], [[Yap 2017#^c07]]). These two sleep results measure different things and differ in direction in places (activation of dorsal fan-shaped body neurons: no change in % active, [[Tainton-Heap 2020#^c12]]; raised field potential, [[Yap 2017#^c21]]).
- Ongoing structure after removing behaviour: the residual is high-dimensional and about as complex in quiescent as in running flies ([[Schaffer 2023#^c23]], [[Schaffer 2023#^c27]]); the authors conclude it is largely independent of state ([[Schaffer 2023#^c30]]). Region-to-region correlations rise only slightly in leg-movement bouts, map unchanged ([[Mann 2021#^c11]]).

**Where they differ.**

- Preparation changes the baseline. Removing the head capsule reduces background activity ([[Mann 2021#^c13]]); an immobilised, dissected fly ([[Mann 2017#^c01]]) is not a fly on a ball. Mann 2017 reads the resting brain without behaviour; Aimon, Schaffer and Brezovec have behaviour in the recording, so "rest" is defined differently ([[Li 2026#^c13]] for one definition).
- Cell-type results do not transfer. Octopaminergic VPM neurons rise in locomotor bouts; VUMd1 to 3 do not ([[Babski 2024#^c02]], [[Babski 2024#^c14]]).
- Regions that sound or visual stimuli engage are found throughout the brain ([[Gauthey 2026#^c01]]), and calcium imaging cannot tell one neuron from the neuropil it sits in ([[Gauthey 2026#^c10]], [[Lin 2022#^c04]]).

**What models assume or give.**

- Silent at rest: the Shiu et al. model has 0 Hz baseline ([[Shiu 2024#^c24]]); a BANC model has no spontaneous activity ([[Minnick 2026#^c20]]); [[An 2026#^c12]] says every neuron is silent at rest.
- Added noise or background makes models active, with different results. Membrane noise of 2.5 mV gives almost no spikes; 3.5 mV gives 25.5% active and a heavy tail, which its author allows may partly be artefact ([[An 2026#^c14]], [[An 2026#^c15]], [[An 2026#^c18]]). In the BANC model a 2 to 10 Hz Poisson background lets inhibitory-signed pathways act ([[Minnick 2026#^c43]]), but DNp09 and MDN act by suppression, "the opposite of the sign measured in the animal for DNp09" ([[Minnick 2026#^c44]]).
- Another model of the bridge and ellipsoid body needs 5 Hz Poisson background; its drift vanishes with no spike noise ([[Kakaria 2017#^c16]], [[Kakaria 2017#^c25]]). A rate model of walking bouts needs noise to ever walk ([[Maesani 2015#^c29]]). A rate model fitted to one resting fly keeps irregular activity ([[Li 2026#^c21]]); its neuropil avalanches match the recording (exponents 1.67 and 1.62, [[Li 2026#^c23]], [[Li 2026#^c24]]), while its low-frequency dominance partly comes from the calcium filter ([[Li 2026#^c40]]).
- Another thing a model gave: in the as-read BANC network, 67% of Kenyon cells fire with no receptor input after a warm-up and 5 Hz input switches activity on for good ([[Minnick 2026#^c23]]).

**Against the model's assumption of no ongoing activity.**

- In the fly, projection neurons, receptor neurons, clock neurons and a walking-related cell type fire at rest ([[Kazama 2009#^c01]], [[Kazama 2009#^c07]], [[McCarthy 2011#^c11]], [[Dallmann 2026#^c01]]). About a quarter of imaged neurons are calcium-active in waking flies ([[Tainton-Heap 2020#^c02]]).
- A silent baseline cannot lower a rate already zero, so inhibition acts only on active cells ([[Minnick 2026#^c41]]); the model authors expect poor results where basal inhibition matters ([[Shiu 2024#^c46]], [[Shiu 2024#^c60]]).
- Inhibitory neurons are broadly active during walking ([[Aimon 2023#^c11]]), which the authors say is inconsistent with global disinhibition ([[Aimon 2023#^c14]]).

**For it, or not settled.**

- Many neurons look quiet: descending neurons at rest ([[Braun 2024#^c02]]), mid-range claw neurons expected silent in a stationary fly ([[Mamiya 2018#^c06]], [[Mamiya 2018#^c08]]), only a very small fraction of descending neurons encoding rest ([[Aymanns 2022#^c06]]). These are subsets, and calcium floors are not zero spikes.
- Median firing in a resting fly is not given by any source here. The single-cell rates are for cell types likely to have input (receptors, projection neurons, a command-like type). How much of the resting brain's spontaneous firing is intrinsic, and how much comes from sensory or body input, is not settled: antennal input explains part for some cells ([[Liu 2015#^c13]], [[Kazama 2009#^c16]]).
- The noise level for a model to match the fly is not fixed by any fly measurement in these claims ([[An 2026#^c15]] has no fly number to compare).

**On Q014.** The as-read BANC network is active with no input and stays on after brief input ([[Minnick 2026#^c23]]); an integrate-and-fire model with noise gives 78 to 93% of neurons firing in stimulated runs ([[An 2026#^c16]]). The sources do not say how much activity a fly brain with no stimulus has in these terms.

## In the project

- The model has none of its own: its two states on MaleCNS are silence and a saturated state that no input changes ([[saturation]]).
- [[limitations#^B8|limitation B8]], [[limitations#^C1|limitation C1]], [[limitations#^C4|limitation C4]]; [[findings#33. Under the published model the fly stops walking and grooms without end; the user finds it more like a fly|finding 33]], [[findings#35. Given only the nose's own spontaneous firing, the settled preset rests at a low, steady rate and the published model runs away|finding 35]]; [[Q016 resting state|Q016]]. No decision has weighed these claims yet.

## Claims

<!-- Written by `uv run vault build` from the sources' notes. Not edited by hand. -->

### [[Aimon 2019]]

Adult Drosophila, sex and age not stated, reared at 25 °C; head fixed and tilted, back of the head opened, legs free on an air-supported ball; room temperature not stated. Light field microscopy of pan-neuronal or restricted-driver GCaMP6 (100 Hz) or ArcLight (200 Hz), about one minute a recording; fluorescence, not spikes or voltage in mV.

- [[Aimon 2019#^c01|c01]] *observation*. The whole brain was more active when the fly walked than when it rested or groomed, in head-fixed flies on a ball.
- [[Aimon 2019#^c02|c02]] *measurement*. Average ΔF/F over the near-whole brain was correlated with walking: R² of 0.37, standard deviation 0.19, across 6 flies.
- [[Aimon 2019#^c03|c03]] *observation*. A visually impaired *norpA* mutant also showed a global rise during walking against rest, so the rise was not due to optic flow from the ball.
- [[Aimon 2019#^c04|c04]] *observation*. During grooming, activity rose only locally, in the saddle, wedge and antennal mechanosensory and motor center, in four of five flies.
- [[Aimon 2019#^c05|c05]] *measurement*. GCaMP6f in cholinergic neurons (Cha-Gal4) also showed a global rise with walking, with R² of 0.49 for average ΔF/F against walking.
- [[Aimon 2019#^c06|c06]] *observation*. In dopamine neurons (TH-Gal4) activity rose strongly over a large part of the brain, tightly locked with walking.
- [[Aimon 2019#^c07|c07]] *observation*. Dopamine neurons showed surprisingly little activity while the fly rested or groomed, apart from the mushroom body area.
- [[Aimon 2019#^c08|c08]] *observation*. With a driver for both dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4) the walking-locked rise was also seen, along with more background activity unrelated to behaviour.
- [[Aimon 2019#^c09|c09]] *interpretation*. The global increase with walking may be mediated by neuromodulators.
- [[Aimon 2019#^c10|c10]] *observation*. Regions in the lateral protocerebrum, posterior slope, antennal mechanosensory and motor center, saddle and protocerebral bridge were strongly active when the fly walked.
- [[Aimon 2019#^c11|c11]] *measurement*. Some walking-related components correlated with turning left or right: Pearson's R of 0.63 (SD 0.16, 12 components) and 0.59 (SD 0.20, 8 components).
- [[Aimon 2019#^c12|c12]] *measurement*. Of two components correlated with turning toward one side, the V-shaped one led the other: the peak of the cross-correlation was at 68 ms for GCaMP6F (SEM 11 ms, 6 pairs), and about 80 ms with a Cha-Gal4 driver.
- [[Aimon 2019#^c13|c13]] *observation*. Components likely from antennal lobe projection neurons were spontaneously active with no odour, and some became more active with odour.
- [[Aimon 2019#^c14|c14]] *observation*. In ArcLight (voltage) recordings, components in a nodulus and the contralateral part of the protocerebral bridge switched slowly and spontaneously between up and down levels of activity. They were found in all flies examined, with the fly not walking, and not in GFP controls.
- [[Aimon 2019#^c15|c15]] *observation*. Other spontaneous patterns in ArcLight recordings were oscillations in the antennal lobe and lateral horn and fast, ongoing activity in the ellipsoid body and protocerebral bridge. The authors say the conditions and consistency of these patterns still need work.
- [[Aimon 2019#^c16|c16]] *measurement*. In one experiment the slow antennal lobe and lateral horn oscillations peaked at 1.6 Hz in the power spectrum. The cumulative power reached 80% at 3.6 Hz for those components and at 8.6 Hz for components with faster ongoing activity (protocerebral bridge, ellipsoid body).
- [[Aimon 2019#^c17|c17]] *observation*. Single-trial time series were good enough to show graded potentials (optic lobe components, with light onset and offset) and spike-like signals possibly of several action potentials (antennal lobe, mushroom body, lateral horn; spontaneous activity and odour responses).
- [[Aimon 2019#^c18|c18]] *observation*. Spike-like signals were particularly clear with the more restricted driver for dopamine and serotonin neurons (TH-Gal4 with DDC-Gal4).
- [[Aimon 2019#^c19|c19]] *measurement*. The time response of the probes limits what fast activity can be seen: rise time to spike peak of about 0.15 s for GCaMP6f and about 0.1 s for ArcLight.
- [[Aimon 2019#^c20|c20]] *measurement*. From pan-neuronal recordings an average of 174 activity-related components (SD 68, 12 flies) came out with GCaMP6 and 54 (SD 14, 6 flies) with ArcLight.
- [[Aimon 2019#^c21|c21]] *interpretation*. At most several hundred activity-related components were recorded, far from all of the brain's roughly 10⁵ neurons. One reason the authors give is that some neurons might be silent and so invisible to an algorithm that looks for change in time.
- [[Aimon 2019#^c22|c22]] *observation*. After removing activity below 10 Hz, all seven GCaMP6f data sets kept some activity-related components, and four of seven ArcLight flies had at least one.
- [[Aimon 2019#^c23|c23]] *observation*. The excitation light reaches the eyes by scatter, and activity rises in the first seconds of each recording. The first 5 seconds were often discarded.
- [[Aimon 2019#^c24|c24]] *observation*. Sudden discharges in medulla columns projecting to lobula layers, and large oscillating waves propagating onto the medulla and along the lobula, were seen. The authors say these are likely due to the excitation light but could be intrinsic.
- [[Aimon 2019#^c27|c27]] *interpretation*. The widespread pattern during walking suggests that coordination between different brain areas is involved.

### [[Aimon 2023]]

Adult female Drosophila melanogaster, 1 to 4 days old, raised at 25 °C, room at about 28 °C, most starved 24 or 48 h; head fixed, posterior head capsule opened, legs free on a ball or a motor-driven treadmill; whole-brain calcium imaging (GCaMP, light field microscopy, 2 to 98 Hz) of neuropil, regressed on walk; 84 flies.

- [[Aimon 2023#^c01|c01]] *observation*. The activity of the whole brain rises strongly during bouts of walking compared with resting or grooming.
- [[Aimon 2023#^c02|c02]] *observation*. The first principal component of whole-brain activity is strongly correlated with walk, in experiments in which the fly both walked and rested.
- [[Aimon 2023#^c03|c03]] *measurement*. Walking explains about 20% of the variance of regional activity across the experiments (median R-squared 0.194), so most of the variance is not explained by walk.
- [[Aimon 2023#^c04|c04]] *observation*. Every brain region was significantly positively correlated with walking.
- [[Aimon 2023#^c05|c05]] *observation*. Grooming raised activity only in ventral regions (AMMC, GNG, IPS, IVLP and SAD), not across the brain.
- [[Aimon 2023#^c06|c06]] *observation*. Flailing the legs in the air, with no substrate, raised activity in many regions but less consistently than walking.
- [[Aimon 2023#^c07|c07]] *interpretation*. The rise in activity follows movement bouts closely in time, which the authors take to rule out slow arousal as its cause.
- [[Aimon 2023#^c08|c08]] *observation*. The global activity correlates with walk itself and not with its start or its end.
- [[Aimon 2023#^c09|c09]] *observation*. With the eyes painted over, the global activity pattern during walk was still similar, so vision contributes at best little to it.
- [[Aimon 2023#^c10|c10]] *observation*. On an air-supported ball and on a Styrofoam ball the walk R-squared of global activity differed significantly, but its distribution over regions was alike.
- [[Aimon 2023#^c11|c11]] *observation*. Lines for excitatory (cholinergic) and inhibitory (GABAergic) neurons both show an increase in global activity during walk.
- [[Aimon 2023#^c12|c12]] *observation*. Glutamatergic (Vglut-Gal4) neurons also increase in activity during walk, in all regions.
- [[Aimon 2023#^c13|c13]] *measurement*. The maps of walk-related activity of cholinergic, glutamatergic and GABAergic neurons are very alike (cosine similarity 0.98 to 0.99).
- [[Aimon 2023#^c14|c14]] *interpretation*. That inhibitory neurons are also broadly active during walk is, in the authors' words, inconsistent with a global disinhibition as the cause of the broad rise in activity.
- [[Aimon 2023#^c15|c15]] *observation*. Serotonergic (Trh-Gal4) neurons are less activated globally during spontaneous walk than dopaminergic and octopaminergic neurons.
- [[Aimon 2023#^c16|c16]] *measurement*. Maps of walk-related activity of the aminergic lines are distinctly patterned, unlike the pan-neuronal and the GABA, glutamate and acetylcholine lines.
- [[Aimon 2023#^c17|c17]] *observation*. The strongest correlation of serotonergic neurons with walk is negative and lies in the anterior ventrolateral protocerebrum (AVLP): these neurons are inhibited during walk.
- [[Aimon 2023#^c18|c18]] *observation*. Some serotonergic neurons are activated during walk, so serotonin neurons are not uniform in how they respond.
- [[Aimon 2023#^c19|c19]] *observation*. Almost every functional component found by PCA/ICA from the activity matches an anatomical structure without subdivision or blurring of its boundaries.
- [[Aimon 2023#^c20|c20]] *interpretation*. The authors read this as activity being more homogeneous within a brain region than between neighbouring regions.
- [[Aimon 2023#^c21|c21]] *observation*. A component in the AVLP, named AVLPshell and found mostly with Trh-Gal4, is negatively correlated with walk.
- [[Aimon 2023#^c22|c22]] *observation*. The AVLPshell component falls clearly in activity as soon as the fly starts to walk, while the anterior and medial AVLP components rise.
- [[Aimon 2023#^c23|c23]] *observation*. Some components rose significantly before walk onset: regions around the oesophagus (posterior slope IPS-Y and SPS), the dopaminergic M-Omega component and the WED-DA-like component.
- [[Aimon 2023#^c24|c24]] *observation*. Most central complex components were activated at walk onset and not before.
- [[Aimon 2023#^c25|c25]] *observation*. Some dopaminergic neurons (WE-DA, the M-Omega pattern, MB gamma 1 to 3) are activated hundreds of milliseconds before walk onset in some trials.
- [[Aimon 2023#^c26|c26]] *interpretation*. The rise in whole-brain activity is elicited at walk onset and maintained afterwards.
- [[Aimon 2023#^c27|c27]] *observation*. Activity in the posterior-slope components that began before walk was delayed in forced walk and began only once the fly moved.
- [[Aimon 2023#^c28|c28]] *measurement*. When a fly is forced to walk on a treadmill, brain-wide activity rises across regions as in spontaneous walk (cosine similarity of the maps 0.993 for R-squared, 0.985 for the coefficients).
- [[Aimon 2023#^c29|c29]] *observation*. In flies with the connection between brain and nerve cord cut, forced walking on the treadmill went with hardly any activity in the brain.
- [[Aimon 2023#^c30|c30]] *observation*. Forced turns gave different activity signatures from spontaneous turns; some components changed sign (IPS-Y).
- [[Aimon 2023#^c31|c31]] *observation*. Synaptically tethered GCaMP shows walk-related activity very strong in the GNG, AMMC and AVLP, regions that receive input from the ventral nerve cord.
- [[Aimon 2023#^c32|c32]] *interpretation*. The authors propose that walk activates the brain by sending movement and proprioceptive information to regions such as the GNG, from where it spreads to all regions and neuron classes.
- [[Aimon 2023#^c33|c33]] *interpretation*. The global rise in activity is not larger in forced than in spontaneous walk, so it is not generally an error between predicted and actual feedback.
- [[Aimon 2023#^c34|c34]] *interpretation*. Some components have an R-squared indistinguishable from zero, taken to be ongoing activity not related to walk or not captured by a linear fit with a binary walk regressor.

### [[An 2026]]

A simulation, not an experiment on a fly. The leaky integrate-and-fire whole-brain model of Shiu et al. 2024 on the FlyWire female adult brain connectome (materialisation 630, 127,400 neurons, 14,687,178 edges; also v783 for a check), run in Brian2 with Poisson drive to sensory neurons, silent (no noise) or with added membrane noise, after edges were removed by six rules.

- [[An 2026#^c12|c12]] *model*. In the model every neuron is silent at rest, so weak synapses onto silent neurons do nothing.
- [[An 2026#^c13|c13]] *model*. Without added noise, the sugar stimulus makes 361 neurons fire, falling to 322 after removal of edges of one synapse and 269 after removal of edges of up to 10 synapses; the full model's MN9 rate is 68.3 ± 3.6 Hz.
- [[An 2026#^c14|c14]] *model*. Adding white noise to the membrane makes the model spontaneously active: noise of 2.5 mV gives almost no spikes (0.7% of neurons active).
- [[An 2026#^c15|c15]] *model*. With noise of 3.5 mV the full model, over 300 ms with no stimulus, has a mean rate of 4.3 Hz and 25.5% of neurons active; the median rate is 0, the 90th percentile 6.7 Hz and the 99th percentile 77 Hz.
- [[An 2026#^c16|c16]] *model*. In the 1 s stimulated simulations with noise of 3.0 or 3.5 mV, 78 to 93% of neurons fire at least once.
- [[An 2026#^c17|c17]] *model*. The noise switches the network on where the threshold distance (7 mV) is two to three times the steady-state spread of the noise-driven voltage, and at 3.5 mV the rate distribution has a heavy tail.
- [[An 2026#^c18|c18]] *interpretation*. The heavy-tailed spontaneous firing includes recurrent amplification in neurons with many inputs, and the author allows that part of the over-excitation may be an artefact of the noise.
- [[An 2026#^c19|c19]] *measurement*. With noise of 3.5 mV the sugar-evoked MN9 rate varies strongly from trial to trial: the standard deviation is 69% of the full-model mean.
- [[An 2026#^c20|c20]] *model*. In the noisy model, after weak edges are removed the sugar output stays at or above the full model's instead of falling silent.

### [[Aymanns 2022]]

Female D. melanogaster, 10 days after eclosion, starved overnight, raised at 25 °C (recording temperature not stated). Head-fixed on a spherical treadmill, thoracic cervical connective opened; two-photon imaging of GCaMP6s in the axons of descending neurons (DNs) from the brain, about 16 Hz, 5 animals.

- [[Aymanns 2022#^c04|c04]] *measurement*. About 60% of the recorded descending neurons encode walking: their fluorescence is best explained by a regressor for walking.
- [[Aymanns 2022#^c05|c05]] *measurement*. About 15% of the recorded descending neurons encode head grooming, the second largest group.
- [[Aymanns 2022#^c06|c06]] *measurement*. Only a very small fraction of the recorded descending neurons encode resting, and none encode front leg rubbing or posterior movements.
- [[Aymanns 2022#^c07|c07]] *anatomy*. Some descending neurons whose fluorescence is best explained by resting lie medially, near the giant fibres, and at the lateral edges of the cervical connective.
- [[Aymanns 2022#^c08|c08]] *interpretation*. Rest-encoding descending neurons may suppress other behaviours, or may drive the tonic muscle tone that holds a posture.
- [[Aymanns 2022#^c09|c09]] *observation*. No recorded descending neuron was found active in more than one behaviour, and none only at transitions between behaviours.
- [[Aymanns 2022#^c10|c10]] *anatomy*. Walk-encoding descending neurons lie throughout the dorsal cervical connective, and head-groom-encoding ones mostly in the ventral connective, two pairs of them being the most consistent across animals.
- [[Aymanns 2022#^c11|c11]] *observation*. Joint angles improve the prediction of descending-neuron activity only marginally beyond what classified behaviours give.
- [[Aymanns 2022#^c12|c12]] *measurement*. During walking the first two principal components of the time derivative of the descending-neuron activity explain upwards of 60% of its variance, and population activity in individual walking bouts moves mainly along two directions.
- [[Aymanns 2022#^c13|c13]] *observation*. Activity in the same principal-component space during rest just before the fly starts to walk moves along the same two directions, more clearly than during walking.
- [[Aymanns 2022#^c14|c14]] *measurement*. Turning is explained by descending-neuron activity better than walking speed: about 60% of the variance in turning and about 30% of that in walking speed, using walking epochs only.
- [[Aymanns 2022#^c15|c15]] *observation*. Turn-encoding descending neurons are found on both sides of the cervical connective with a clear ipsilateral enrichment, and those that encode walking speed are spread evenly across it.
- [[Aymanns 2022#^c17|c17]] *observation*. Largely the same descending neurons predict walking and head grooming whichever odour, or humidified air, the fly is given; only four of the recorded neurons differ significantly.
- [[Aymanns 2022#^c18|c18]] *observation*. A few descending neurons have activity that an odour explains uniquely, beyond the behaviour: their fluorescence peaks coincided with methyl salicylate or with apple cider vinegar, and the two odours were not encoded by the same neurons within an animal.
- [[Aymanns 2022#^c19|c19]] *interpretation*. Most recorded descending neurons encode walking and fewer are active in head grooming, which the authors take to mean that the brain regulates locomotion more tightly than it does grooming.

### [[Azevedo 2020]]

Female D. melanogaster, 1 to 4 days after eclosion, raised at 25 °C; ventral nerve cord of the front-leg segment (T1) exposed in a fixed, dissected fly, in saline at room temperature (no number given); in vivo whole-cell patch clamp of three identified tibia flexor motor neurons (fast, intermediate, slow) in current clamp, with extracellular leg recordings and a force probe; intrinsic properties taken from periods when the fly was not moving.

- [[Azevedo 2020#^c14|c14]] *observation*. No fly kept a resting force on the probe for longer than 5 s that would need sustained firing of the fast or the intermediate neurons.
- [[Azevedo 2020#^c15|c15]] *observation*. The membrane potential of each tibia flexor motor neuron followed the probe's movement, including in periods with no spikes, so neurons that are not spiking still receive synaptic input.

### [[Babski 2024]]

Female D. melanogaster, 2 to 3 days old, reared at 25 °C (recording temperature not stated); tdc2-Gal4 > GFP; in vivo whole-cell patch clamp (current clamp) of octopaminergic descending neurons, head-fixed, legs free (flailing) or on an air-floating ball; 16 VMmd, 19 VMlb and 6 VL neurons recorded, of which 7, 11 and 6 were confirmed descending.

- [[Babski 2024#^c02|c02]] *observation*. The firing rate of VPM1 and VPM2 neurons rises during locomotor bouts.
- [[Babski 2024#^c03|c03]] *measurement*. Firing rate was correlated with speed in 2 of the 4 VPM1 neurons and 1 of the 3 VPM2 neurons recorded.
- [[Babski 2024#^c04|c04]] *observation*. In one VPM1 and one VPM2 recording the fly was immobile throughout, and there was no correlation with speed.
- [[Babski 2024#^c05|c05]] *measurement*. Peak cross-covariance between VPM firing and speed in locomotor bouts was larger than for shuffled firing, for VPM1 (103 bouts) and VPM2 (77 bouts).
- [[Babski 2024#^c06|c06]] *observation*. No specific correlation of VPM firing was seen with slip or thrust of the ball.
- [[Babski 2024#^c14|c14]] *observation*. The activity of VUMd1, VUMd2 and VUMd3 neurons did not change during locomotor bouts.
- [[Babski 2024#^c15|c15]] *observation*. The activity of VUMd4 seems to be at least partly altered during locomotor bouts.
- [[Babski 2024#^c16|c16]] *observation*. One of two recorded VUMa1 (ascending octopaminergic) neurons showed altered activity in locomotor bouts.
- [[Babski 2024#^c20|c20]] *measurement*. VL1 and VL2 firing rate rises during spontaneous leg movement without support, and correlates significantly with it in 3 of 3 VL1 and 2 of 3 VL2 neurons.
- [[Babski 2024#^c24|c24]] *observation*. VL neurons recorded in starved flies did not fire less than in fed flies.
- [[Babski 2024#^c25|c25]] *observation*. VL neurons from starved flies had statistically thinner spikes of smaller amplitude than those from fed flies.
- [[Babski 2024#^c26|c26]] *observation*. VL neurons occasionally show large depolarisations lasting over a minute (4 events in 16 cells), flanked by their regular activity; none were seen in the 26 other neurons recorded.
- [[Babski 2024#^c27|c27]] *interpretation*. The long time scale of these depolarisations is consistent with peptidergic input to VL neurons.

### [[Beiran 2025]]

A theory and simulation study of firing-rate recurrent networks (a "teacher" and a "student" with the same weights and different single-neuron gains and biases); no animal was measured. Three teachers built from connectomes: larval Drosophila premotor-motor circuit (178 premotor, 52 motor neurons), adult Drosophila central complex (hemibrain, 153 neurons), larval zebrafish hindbrain. Teacher activity is synthetic.

- [[Beiran 2025#^c30|c30]] *interpretation*. All results assume that the time-varying external input and the initial state are known; connectomes are not expected to constrain strongly input-driven activity when the input is not controlled.
- [[Beiran 2025#^c32|c32]] *interpretation*. Because gains and biases may reflect state-dependent modulation, parameters inferred in one state may not hold in another behavioural state.

### [[Braun 2024]]

Adult female D. melanogaster, 2 to 9 days (imaging) or 4 to 8 days (behaviour) after eclosion, raised at 25 °C; two-photon calcium imaging (GCaMP6s, about 16 frames a second) of descending-neuron axons in the neck connective, flies tethered over a treadmill, with optogenetic activation of named neurons; connectome analysis of the FlyWire female brain (FAFB) snapshot 630. Room temperature during imaging is not stated.

- [[Braun 2024#^c01|c01]] *observation*. Many descending neurons of the gnathal ganglion were active during spontaneous behaviour in flies on a treadmill, without any optogenetic stimulation.
- [[Braun 2024#^c02|c02]] *observation*. When the fly is resting, nearly all the imaged neurons sit at their lowest calcium level, except a few.
- [[Braun 2024#^c03|c03]] *definition*. The activity scale used is zero at the neuron's resting level and one at the 95th percentile of its activity over the whole recording.
- [[Braun 2024#^c06|c06]] *observation*. Populations of gnathal-ganglion descending neurons were recruited both by optogenetic activation of a command-like neuron and during the corresponding natural behaviour (spontaneous forward walking, air-puff-induced grooming, spontaneous backward walking).
- [[Braun 2024#^c07|c07]] *measurement*. Activity of the imaged descending neurons during optogenetic stimulation and during the natural behaviour was correlated for backward walking, weakly for grooming and not for forward walking, in one fly each.
- [[Braun 2024#^c08|c08]] *observation*. The imaged descending neurons responded in a spatially distinct way to the three command-like neurons and with different strength: DNp09 strongest, aDN2 slightly weaker, MDN weakest.

### [[Brezovec 2024]]

Female D. melanogaster, 3-4 days after eclosion, pan-neuronal GCaMP6f, head-fixed on an air-suspended ball in darkness, posterior head cuticle removed, saline at 30 °C, whole-brain two-photon volumes at 1.8 Hz for 30 min, 9 flies; calcium signal, not voltage.

- [[Brezovec 2024#^c02|c02]] *measurement*. Neural activity that correlated with at least one of forward, left-turning or right-turning velocity was found in 39% of the brain's volume.
- [[Brezovec 2024#^c03|c03]] *measurement*. Voxels that correlated only with forward velocity filled 15% of the brain volume.
- [[Brezovec 2024#^c04|c04]] *measurement*. Voxels that correlated with forward velocity and with other variables filled 20% of the brain volume.
- [[Brezovec 2024#^c05|c05]] *measurement*. Voxels that correlated with turning also correlated with forward velocity in 20% of the brain volume, and with turning alone in 4%.
- [[Brezovec 2024#^c06|c06]] *measurement*. Of the voxels that correlated with behaviour, 90% had a preference among the velocity components and 10% responded to all of them.
- [[Brezovec 2024#^c07|c07]] *observation*. Turning correlated with activity on the side of the brain on the same side as the turn, with far fewer correlated voxels on the other side.
- [[Brezovec 2024#^c08|c08]] *observation*. Almost every neuropil held signals correlated with walking, but how much of each velocity type it held differed greatly from region to region.
- [[Brezovec 2024#^c09|c09]] *observation*. Some regions with substantial innervation by descending neurons were not strongly correlated with walking.
- [[Brezovec 2024#^c10|c10]] *measurement*. Peak correlation between a region's signal and a change in walking came as early as about 300 ms before the change in behaviour in some neuropils and more than 1 s after it in others.
- [[Brezovec 2024#^c11|c11]] *observation*. For forward velocity, the earliest peaks appeared together in the lateral horn, the superior intermediate protocerebrum, the mushroom body and the antennal lobe.
- [[Brezovec 2024#^c12|c12]] *observation*. In the medulla, lobula and lobula plate, peak correlations with forward velocity came only after the change in velocity, in some cases lasting more than a second.
- [[Brezovec 2024#^c13|c13]] *observation*. For angular velocity, the peak correlation came first in the hemisphere on the side of the turn in nearly all regions.
- [[Brezovec 2024#^c14|c14]] *observation*. Signals that came later than the behaviour had a broad temporal kernel and signals that came before it had a narrow one.
- [[Brezovec 2024#^c15|c15]] *interpretation*. Temporal gradients of correlation, taken to be wave-like sequences of change that spread across a region, were common across the brain.
- [[Brezovec 2024#^c17|c17]] *observation*. When the fly was below the walking threshold, the mean signals of all three regions picked out by the velocity maps correlated strongly with velocity.
    - qualified by [[Brezovec 2024#^c18]]
- [[Brezovec 2024#^c18|c18]] *interpretation*. The authors read this as a widespread rise of neural activity at the start of movement.
    - qualifies [[Brezovec 2024#^c17]]
- [[Brezovec 2024#^c19|c19]] *observation*. Whether the fly was walking or stopped explained no voxel's activity that forward and turning velocities did not also explain.
- [[Brezovec 2024#^c22|c22]] *interpretation*. The forward-velocity network was enriched for mushroom body output and dopaminergic neurons of negative valence, which the authors take to reflect the state of the fly, motivated to escape.

### [[Chen 2023]]

Female Drosophila melanogaster, 3 to 6 days after eclosion, kept at 25 °C and 70% humidity; head-fixed and tethered on a spherical treadmill under a two-photon microscope; calcium imaging (OpGCaMP6f, 3.7 to 4.3 frames a second) of ascending-neuron axons in the cervical connective; spontaneous behaviour plus puffs of air or CO2 to rouse sedentary animals.

- [[Chen 2023#^c01|c01]] *observation*. Of 247 axonal regions imaged, the 157 most active, from 50 driver lines, were analysed; the rest were left out because they were redundant with other lines, showed no neural activity, or had too low a signal-to-noise ratio.
- [[Chen 2023#^c02|c02]] *observation*. Nearly one-third of the ascending neurons examined were unresponsive.
- [[Chen 2023#^c03|c03]] *observation*. Some ascending neurons (SS51017 and SS38631) that were silent on the spherical treadmill became very active during leg movements when the treadmill was taken away.
- [[Chen 2023#^c04|c04]] *observation*. The activity of ascending neurons was explained by behavioural states, most often forward walking and resting; some neurons also followed eye grooming, proboscis extensions and puffs.
- [[Chen 2023#^c05|c05]] *observation*. No evidence was found that single joint angles, or the movements of single legs, explain the activity of ascending neurons.
- [[Chen 2023#^c06|c06]] *interpretation*. With this method, widespread weak joint-angle encoding in ascending neurons cannot be told apart from noise or artefact.
- [[Chen 2023#^c07|c07]] *observation*. A pair of ascending neurons (SS27485, "rest-ANs") had activity that a resting regressor predicted reliably, and a pair (SS36112, "puff-responsive-ANs") had activity that a regressor for puffs predicted reliably.
- [[Chen 2023#^c08|c08]] *observation*. The puff-responsive ascending neurons responded to gust-like puffs, not to backward walking and not to CO2 in particular: they responded equally well to puffs of air.
- [[Chen 2023#^c09|c09]] *observation*. The activity of one pair of ascending neurons (SS29579, "walk-ANs") was very well explained by the timing and onset of walking epochs.
- [[Chen 2023#^c10|c10]] *observation*. In a pair of ascending neurons (SS51046, "turn-ANs"), the neuron on the side of a turn was the more active; during forward walking both were active.
- [[Chen 2023#^c11|c11]] *observation*. Pairs of broadly tuned walk-ANs, which innervate the nerve cord on both sides, were active together; pairs of narrowly tuned turn-ANs were not.
- [[Chen 2023#^c12|c12]] *observation*. A pair of ascending neurons (SS42740, "foreleg-ANs") was active during several behaviours that use the forelegs, walking, pushing and grooming; another pair (SS25469, "eye groom-ANs") was narrowly tuned and active only during eye grooming.
- [[Chen 2023#^c14|c14]] *observation*. The activity of a cluster of ascending neurons (SS31232, "PE-ANs") rose slowly over a train of proboscis extensions and on average reached a plateau by the seventh extension.
- [[Chen 2023#^c15|c15]] *measurement*. Proboscis-extension neuron activity was best predicted by counting the extensions over a window of more than 10 s.
- [[Chen 2023#^c16|c16]] *interpretation*. A neuron's activity staying high for tens of seconds after a series of events is read by the authors as integration, possibly through recurrent connections among the neurons in the nerve cord.
- [[Chen 2023#^c18|c18]] *interpretation*. The authors suggest that ascending signals of walking may be a source of the walking-related activity seen across the brain.
- [[Chen 2023#^c19|c19]] *observation*. Calcium signals have a decay time constant of about 1 s, which does not match the time of leg movements, which can cycle every 25 ms in very fast walking.

### [[Chou 2010]]

Adult Drosophila melanogaster, mostly 0 to 14 day old females for the anatomy (reared at 25 °C), 2 to 3 day old females for whole-cell patch-clamp recordings from local neuron somata (room temperature), in vivo, with odours; transmitters by antibody staining of cells marked by 10 Gal4 lines.

- [[Chou 2010#^c22|c22]] *observation*. All 93 recorded local neurons, from Lines 5 to 9, fired spontaneous action potentials, and their spiking was always modulated by odours.

### [[Dallmann 2026]]

Female Drosophila melanogaster, 2 to 5 days old, raised at 25 °C; whole-cell patch clamp of one identified cell type (the Roadrunner neurons, RRN) in head-fixed flies on an air-supported ball (walking, resting, walking attempts) or tethered in flight. Connectome analysis in FAFB/FlyWire v783 and MANC.

- [[Dallmann 2026#^c01|c01]] *measurement*. Roadrunner neurons (RRN) fired at about 6 Hz in stationary head-fixed female flies and at about 12 Hz while the flies walked on a ball.
- [[Dallmann 2026#^c02|c02]] *measurement*. The spike rate of RRN rose before walking began, and changes in spike rate preceded changes in translational and angular speed by about 100 ms.
- [[Dallmann 2026#^c05|c05]] *interpretation*. The fall in RRN activity in flight is read as inhibition of RRN during flight.
- [[Dallmann 2026#^c06|c06]] *measurement*. When flies pushed against a held ball (walking attempts), the spike rate and membrane potential of RRN rose, to a spike rate of 16.4 ± 1.3 Hz against 11.8 ± 0.7 Hz in actual walking.
- [[Dallmann 2026#^c07|c07]] *interpretation*. RRN activity is read as an internal walking drive that does not come from walking-related sensory feedback.

### [[Eckstein 2024]]

Adult Drosophila melanogaster, female brain (FAFB-FlyWire, FAFB-Catmaid) and a partial brain (HemiBrain), male ventral nerve cord (MANC) briefly. Electron microscopy of presynaptic sites; a neural network predicts one of six transmitters per synapse, trained on cell types whose transmitter was known from the literature. Nothing about activity or physiology was measured.

- [[Eckstein 2024#^c31|c31]] *interpretation*. GABAergic neurons contain more mitochondria per volume than cholinergic or glutamatergic ones, and the authors take this as a possible sign of higher energy use and activity; they suggest that GABAergic neurons are more active and inhibit a wider array of targets, gating the output of cholinergic axons.

### [[FPGAFly 2026]]

A model, not an animal. Frozen fixed-point leaky integrate-and-fire network of the whole MaleCNS v1.0 (166.7k neurons, 25.6M connections), 0.1 ms step, run on an FPGA and in software; driven by constant drive to lamina neurons and a pulse encoding of 16x16 MNIST images. Checked against its own uncompressed-format version, not against the fly.

- [[FPGAFly 2026#^c11|c11]] *model*. Neurons receive input only from spikes through weights and, for the lamina, a constant background drive I; a pulse encoder drives 3335 visual input neurons from an image.

### [[Gauthey 2026]]

Female D. melanogaster, 3 to 6 days old, pan-neuronal cytoplasmic GCaMP6f (28 volumes/s, whole brain) or GCaMP8m (60 volumes/s, central brain); head-fixed on an air-supported ball, walking, with courtship-song pulse trains played to one side; two-photon light beads microscopy; temperature not stated.

- [[Gauthey 2026#^c01|c01]] *observation*. Brain-wide calcium signals that follow the sound stimulus are found throughout the volume imaged, not in one region.
- [[Gauthey 2026#^c02|c02]] *observation*. The stimulus-correlated ROIs showed a variety of response timescales.
- [[Gauthey 2026#^c03|c03]] *observation*. The 0.5% of ROIs most correlated with the stimulus were mostly in the antennal mechanosensory and motor center and the wedge, the neuropils that receive the auditory receptor neurons, in the deepest planes imaged.
- [[Gauthey 2026#^c04|c04]] *observation*. Stimulus-responsive ROIs lie mainly at depth, in anterior regions such as the wedge and the antennal mechanosensory and motor center.
- [[Gauthey 2026#^c05|c05]] *observation*. With the whole-brain calcium signal sampled at 28 volumes per second, the mean activity of the most stimulus-correlated ROIs followed the sound at every train repetition rate presented, from 0.25 to 5 Hz.
- [[Gauthey 2026#^c06|c06]] *observation*. With the conventional two-photon method at 2.2 volumes per second, the mean activity of the most stimulus-correlated ROIs did not follow the stimulus above 1 Hz.
- [[Gauthey 2026#^c07|c07]] *observation*. Some ROIs in the central brain showed a peak at 27 to 28 Hz in the Fourier spectrum of their GCaMP8m signal within a block of pulse trains with a 36 ms interval, and the mean spectrum of the selected ROIs peaked at 27 Hz when sound was on and not when it was off or the activity was shuffled.
- [[Gauthey 2026#^c08|c08]] *observation*. ROIs selected for 27 to 28 Hz power spanned all 24 imaged planes.
- [[Gauthey 2026#^c09|c09]] *measurement*. Rebuilt from samples within 18 ms either side of each song pulse, the pulse-triggered average of the selected ROIs' GCaMP8m signal peaked about 9 ms after a pulse, and not when the activity was shuffled.
- [[Gauthey 2026#^c10|c10]] *interpretation*. Whole-brain cytoplasmic GCaMP imaging cannot separate individual neurons; the signal in an ROI is that of neuropil, axons and dendrites together.
- [[Gauthey 2026#^c12|c12]] *observation*. In the same experiments some ROIs were modulated by the sound and some by the fly's locomotion; a model fitted to the 48,000 ROIs of one fly gave, for each ROI, the part of its variance explained by each.
- [[Gauthey 2026#^c13|c13]] *measurement*. Fluorescence of the green channel fell by about 25% over about 45 minutes of imaging at the multi-focus power.
- [[Gauthey 2026#^c14|c14]] *interpretation*. The authors conclude that the fly brain encodes high-frequency sound reliably and resolves single song pulses at the natural rate of 27 Hz.

### [[Gouwens 2009]]

Adult female Drosophila, 2 to 10 days after eclosion, temperature not stated; in vivo whole-cell patch clamp and cell-attached recording from antennal lobe projection neurons (mostly glomerulus DM1) with a Gal4-driven GFP label, antennae removed in most experiments; passive compartmental model fitted in NEURON.

- [[Gouwens 2009#^c10|c10]] *observation*. Antennal lobe projection neurons typically fire spontaneously in vivo when their olfactory receptor neuron input is intact.
- [[Gouwens 2009#^c11|c11]] *interpretation*. The spontaneous excitatory input from olfactory receptor neurons onto the dendritic tuft drives the spontaneous spikes of projection neurons.

### [[Groschner 2022]]

Female Drosophila melanogaster, 2 to 24 h after eclosion for the recordings, cold-anaesthetised and fixed in a mount; in vivo whole-cell patch clamp of T4 neurons and their columnar inputs in the left optic lobe, room temperature 21 to 23 °C, with visual stimulation, glutamate puffed on the dendrites, and GluClα knocked down by RNAi in T4; a passive single-compartment conductance model and a 2,012-compartment passive model of one T4 neuron.

- [[Groschner 2022#^c08|c08]] *interpretation*. Mi9 neurons kept a degree of continuous activity in darkness that stops abruptly when light falls on the centre of the receptive field.
- [[Groschner 2022#^c09|c09]] *observation*. The membrane potentials of Tm3, Mi1, Mi4 and C3 neurons were positively correlated with luminance and those of Mi9 neurons were anticorrelated; the Mi9 correlation was due to a fast hyperpolarisation after luminance increments, not a depolarisation after decrements.

### [[Higuchi 2022]]

A model, not an experiment. Female adult Drosophila whole brain, 18,728 neurons from FlyCircuit v1.2 (light-microscopy morphologies), multi-compartment Hodgkin-Huxley neurons, synapses placed by Peter's rule from distances, run on the supercomputer Fugaku with the NEURON K+ simulator; "Resting State" driven by Gaussian white noise current into one compartment per cell.

- [[Higuchi 2022#^c08|c08]] *model*. The "Resting State" is defined as no external input such as sensory input, and was produced by injecting Gaussian white noise current into every cell.
- [[Higuchi 2022#^c09|c09]] *model*. The noise current was injected into one compartment per cell: the centre of a local interneuron, or the end of a dendrite for other neuron types.
- [[Higuchi 2022#^c10|c10]] *model*. In the Resting State simulation the average spike firing rate was 3.2 Hz with a spread of 8.6 Hz.
    - supported by [[Higuchi 2022#^c11]]

### [[Ho 2022]]

Adult female Drosophila melanogaster, 4 to 10 days old, reared at 25 °C; ex vivo brain, perforated patch-clamp from the cell body of EPG (compass) neurons and, in pairs, R5 ring neurons, at ZT0-3, after 12 h of mechanical sleep deprivation or undisturbed sleep; recording temperature not stated.

- [[Ho 2022#^c01|c01]] *measurement*. EPG neurons fire spontaneously at about twice the rate after 12 h of sleep deprivation as after undisturbed sleep.
- [[Ho 2022#^c05|c05]] *measurement*. The frequency of spontaneous excitatory postsynaptic potentials in EPG neurons is greater after sleep deprivation.
- [[Ho 2022#^c08|c08]] *interpretation*. The authors conclude that the rise in EPG firing after sleep deprivation is largely caused by more excitatory synaptic input and not by a change in the cell's own excitability.
    - qualifies [[Ho 2022#^c04]]
- [[Ho 2022#^c24|c24]] *interpretation*. The authors propose that, at baseline, EPG neurons receive broad inhibitory inputs and weak, infrequent excitatory R5 input, and that sleep loss strengthens R5 input to more EPG neurons.

### [[Hurkey 2023]]

Adult male Drosophila melanogaster (Canton-S and split-GAL4 lines), 2 to 5 days old. Spikes of the five dorsal longitudinal flight motoneurons (MN1-5) recorded from their muscle fibres in tethered flight; paired whole-cell patch recordings of MN somata in the dissected nerve cord (2 to 3 days old, legs and wings removed); temperature of recording not stated. A single-compartment conductance-based model of one MN and of five MNs coupled by gap junctions (Brian2).

- [[Hurkey 2023#^c01|c01]] *measurement*. Each of the five flight motoneurons fires once in about every 20th to 40th wingbeat in tethered flight.
- [[Hurkey 2023#^c04|c04]] *observation*. Within one animal and one power demand, all five motoneurons fire at the same rate.
- [[Hurkey 2023#^c06|c06]] *observation*. In one animal, the firing rate of the motoneurons rises and falls in proportion to the wingbeat frequency as the fly's power demand changes.
- [[Hurkey 2023#^c07|c07]] *measurement*. Across 100 animals the firing rate is also linearly related to wingbeat frequency, with a lower correlation than within one animal.
- [[Hurkey 2023#^c08|c08]] *observation*. At the start of a flight bout the motoneurons fire faster and most irregularly; at the end of a bout their rate falls.
- [[Hurkey 2023#^c13|c13]] *observation*. With an unpatterned excitatory cholinergic drive, the five motoneurons fire in a fixed out-of-phase ("splay") arrangement: their spikes are spread through the interspike interval at about equal distances.
- [[Hurkey 2023#^c14|c14]] *observation*. The pairs of flight motoneurons all show a gap in their phase histogram around phase zero, that is, they avoid firing together.
- [[Hurkey 2023#^c15|c15]] *observation*. The order in which the motoneurons fire changes from time to time in flight, but returns to one or two preferred orders, and the same orders are preferred in different animals.
    - supported by [[Hurkey 2023#^c55]]
- [[Hurkey 2023#^c16|c16]] *observation*. Simultaneous spikes of two motoneurons occur only when the firing order is switching, not within a stable order.
- [[Hurkey 2023#^c17|c17]] *observation*. Constant optogenetic activation of the cholinergic neurons upstream of the motoneurons raises the motoneurons' firing rates and leaves their phase relationships unchanged.
- [[Hurkey 2023#^c32|c32]] *observation*. Removing ShakB electrical synapses from the motoneurons destroys the splay state without changing their firing rates.
- [[Hurkey 2023#^c55|c55]] *model*. In the model with the same coupling for every pair, no preferred firing order appears; with the pair-to-pair coupling measured in situ the model gives the preferred orders seen in the animals.
    - supports [[Hurkey 2023#^c15]]

### [[Ichinose 2017]]

A review, no new measurements. It reports mainly work on adult Drosophila dopamine neurons (calcium imaging in head-fixed flies, behaviour, some electrophysiology) and some work in rodents; the conditions are those of the studies it cites and are not given here.

- [[Ichinose 2017#^c01|c01]] *definition*. Spontaneous activity is defined as ongoing neural activity without overt external stimuli, whatever its pattern (tonic or burst firing), and activity reflecting the animal's own locomotion is counted as spontaneous.
- [[Ichinose 2017#^c02|c02]] *interpretation*. Spontaneous activity of the dopamine neurons that drive wakefulness is said to regulate present and future sleep/wake balance, depending on the animal's sleep need.
- [[Ichinose 2017#^c03|c03]] *interpretation*. Different internal states (hunger, sleep need, sexual drive) are said to be represented by different but partly overlapping types of dopamine neurons, and the activity pattern of the types together to bias which behaviour is chosen.
- [[Ichinose 2017#^c04|c04]] *interpretation*. One major function of spontaneous dopamine-neuron activity is said to be to represent motivational states and to shape behaviour by changing the excitability of key behaviour-executing neurons, such as P1 (courtship) or the dorsal fan-shaped body (sleep).

### [[Kakaria 2017]]

A model, not an experiment. 60 model neurons of the protocerebral bridge and ellipsoid body circuit (connectivity from light-microscopy morphology catalogues), leaky integrate-and-fire, MATLAB, Euler step 0.1 ms; driven by Poisson spikes upstream of the E-PG neurons. Checked only against the published calcium imaging of the same neurons in the fly.

- [[Kakaria 2017#^c16|c16]] *model*. All neurons upstream of the E-PGs are given background firing as a Poisson process at a mean rate of 5 Hz.
- [[Kakaria 2017#^c18|c18]] *model*. Gaussian noise with mean zero and a standard deviation of 3 × 10^-10 V is added to every neuron at every time step, so that the bump can move spontaneously.
- [[Kakaria 2017#^c22|c22]] *model*. In the model a single spike upstream of one E-PG is enough to start a bump of activity that lasts indefinitely with no further input spike.
- [[Kakaria 2017#^c23|c23]] *model*. In the model, activity can vanish for tens of milliseconds, with no neuron of the circuit firing, and return at the same position, which the authors take to mean it is held in subthreshold voltages.
- [[Kakaria 2017#^c24|c24]] *model*. In the dark, with only background input, the bump drifts at about one glomerulus a second, which the authors say is comparable to what is seen in vivo.
- [[Kakaria 2017#^c25|c25]] *model*. The spontaneous shifts of the bump vanish when the input neurons carry no spike noise.
- [[Kakaria 2017#^c33|c33]] *model*. Groups of model neurons fire in synchrony, and the authors suggest the synchrony follows from the circuit's topology.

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

### [[Lappalainen 2024]]

A model, not a measurement. 64 cell types (65 counting CT1 twice) of the optic lobe motion pathways, 45,669 non-spiking threshold-linear neurons on a hexagonal lattice of 721 columns, built from FIB-25 and FIB-19 electron-microscopy reconstructions of the fly optic lobe (right eye), driven only through the photoreceptors; time constants, resting potentials and one scale factor per connection trained on optic flow from Sintel films; compared with 26 published studies of neural activity.

- [[Lappalainen 2024#^c27|c27]] *model*. At the start of each training epoch the network is set to a steady state after 500 ms of grey screen, and flash and edge tests also begin from a steady state after grey.

### [[Li 2026]]

A model, not a measurement. FlyWire v783 whole brain (138,639 neurons) as a rate network, fitted by gradient descent to neuropil-level GCaMP6s recordings (1.2 volumes a second, 73 neuropils) of one head-fixed fly at rest, taken from Turner et al.; five models trained on that one fly.

- [[Li 2026#^c08|c08]] *model*. The drive is a scalar noise scale and a scalar offset, shared by all neurons, plus independent standard Gaussian noise for each neuron at each step.
- [[Li 2026#^c11|c11]] *model*. The target the model is fitted to is a deconvolution of neuropil calcium traces, with a GCaMP6s decay time constant of 1.5 s taken as a pure decay.
- [[Li 2026#^c13|c13]] *definition*. The recordings fitted are of flies at rest, which is defined as no locomotion and no prominent grooming throughout the recording.
- [[Li 2026#^c20|c20]] *model*. A model with the same number of parameters and no connectome (a gated recurrent unit) fits the training half about as well (functional connectivity r = 0.941 against 0.994) but loses the fast fluctuations on the held-out half, some neuropils decaying toward quiescence and others drifting into slow, large excursions.
- [[Li 2026#^c21|c21]] *model*. The connectome model keeps generating stable, irregular activity through the held-out segment.
- [[Li 2026#^c23|c23]] *measurement*. The recorded neuropil activity at rest has avalanches of power-law duration, with exponent 1.62 (truncated power-law fit, KS = 0.09, one fly).
- [[Li 2026#^c24|c24]] *model*. Avalanche durations in the model's neuropil rates follow a power law with exponent 1.67 (KS = 0.09), close to the recording; in single neurons of the model the exponent is steeper, 2.79 (KS = 0.01).
- [[Li 2026#^c25|c25]] *measurement*. Avalanche sizes of the recording and of the model's neuropil rates have exponents 1.30 and 1.38, and the crackling-noise ratio is 0.48 and 0.57.
- [[Li 2026#^c26|c26]] *interpretation*. The authors say the near-critical statistics are those of a resting brain and that the single-neuron steepening is expected when an avalanche is one neuron's burst.
- [[Li 2026#^c27|c27]] *definition*. An event is a trace above three times its baseline standard deviation, and the same rule is applied to the recording and to the model.
- [[Li 2026#^c39|c39]] *model*. In the model almost all simulated power is in the target cluster T1 (39 neuropils), concentrated below about 0.1 Hz.
- [[Li 2026#^c40|c40]] *interpretation*. The low-frequency dominance of the simulated activity partly reflects the calcium kernel applied to the training target, a low-pass filter of about 10 s, and the authors say so.
- [[Li 2026#^c41|c41]] *interpretation*. The authors note that internally generated activity without sensory input, quiescence gated by the dorsal fan-shaped body in sleep, and 20 to 30 Hz oscillations tracking arousal are reported for the fly.

### [[Lin 2022]]

A review of whole-brain imaging in C. elegans, adult and larval Drosophila and larval zebrafish. No data of its own; every result on the fly is reported from other studies, by calcium imaging.

- [[Lin 2022#^c01|c01]] *interpretation*. The same connectome can give rise to functional correlations between neurons and between brain regions that change dramatically with environmental context and behavioural state; the wiring diagram alone does not fix them.
- [[Lin 2022#^c04|c04]] *interpretation*. Calcium imaging that records the neuropil as volumes gives mesoscale activity, where each voxel is the sum of many fibres, which carry richer calcium dynamics than cell bodies; and imaging of nuclei alone is said likely to miss signals in the processes.

### [[Lin 2024]]

Not an experiment on a fly and not a dynamical model. Graph analysis of the FlyWire v630 snapshot of one 7-day-old adult female brain (w1118 x Canton-S G1 cross), 127,978 neurons, with a threshold of 5 synapses per connection and per-neuron transmitter predictions from a neural network.

- [[Lin 2024#^c30|c30]] *interpretation*. The authors suggest that the long-range reciprocal connections may explain widespread brain-wide neural activity, related to both sensory processing and behaviour, seen in recent whole-brain recordings in the fly and other species.

### [[Liu 2015]]

Adult female Drosophila melanogaster, 6 hours to 2 days after eclosion, raised at 25 °C; in vivo whole-cell current-clamp recordings from somata of identified central neurons, head rotated 180°, bath 23 to 25 °C; temperature steps delivered to the antenna only.

- [[Liu 2015#^c01|c01]] *observation*. Fly preparations with the head rotated 180° and the brain bathed in saline kept making spontaneous body movements throughout the recordings.
- [[Liu 2015#^c12|c12]] *interpretation*. From that, the authors conclude that warming inhibits cool projection neurons by withdrawing tonic excitation from cool thermoreceptor cells.
    - supports [[Liu 2015#^c11]]
- [[Liu 2015#^c13|c13]] *observation*. Clipping the arista reduced the tonic firing of slow-cool projection neurons at room temperature, so part of their resting firing depends on input from the antenna.
- [[Liu 2015#^c14|c14]] *measurement*. Most of the inhibitory local neurons recorded in the proximal antennal protocerebrum (14 of 17) were tonically active at room temperature, inhibited by warming and excited by cooling.
- [[Liu 2015#^c24|c24]] *interpretation*. Warming-evoked excitation of the warm and warm-cool projection neurons arises partly from the withdrawal of tonic inhibition from the cool pathway, which sums with the excitation from warm receptor cells.

### [[Liu 2022]]

Adult Drosophila melanogaster, sex, age and temperature not stated here (recordings are those of Jeanne et al. 2018); ex vivo brain explant, whole-cell current clamp of lateral horn neurons during two-photon photostimulation of single olfactory projection neurons, matched to the hemibrain EM connectome v1.1; passive single- and multi-compartment models fitted to the peak uEPSP amplitudes.

- [[Liu 2022#^c48|c48]] *interpretation*. The preparation was quiescent and the stimulation minimal (single spikes in single neurons), conditions that the authors say favour a passive regime; many network operations occur in highly active states in vivo.
- [[Liu 2022#^c49|c49]] *observation*. LHN type ML4 was left out because it sometimes showed spontaneous synaptic activity, independent of photostimulation, so that EPSPs could not be assigned to PNs.

### [[Maesani 2015]]

Behaviour of adult female Canton-S and DGRP flies, 2 to 5 days old, starved 4 to 6 h, 25 °C, walking alone in a flat arena 50 mm x 10 mm x 1.3 mm, tracked at 20 frames a second; no neurons were recorded. The model is a continuous-time recurrent network of 1 to 5 rate neurons with noise, fitted to the lengths of walking and stationary bouts.

- [[Maesani 2015#^c20|c20]] *model*. Each neuron in a fluctuation-driven model received Gaussian noise whose standard deviation was a fitted parameter of that neuron; the noise stood for ongoing fluctuations from both network dynamics and stochastic neuronal noise.
- [[Maesani 2015#^c21|c21]] *model*. The noise value was drawn every T_NOISE seconds (a fitted parameter between 0.01 and 1 s) and interpolated between draws.
- [[Maesani 2015#^c24|c24]] *model*. The data the networks were fitted to were the lengths of walking and of stationary bouts from 5 h of Canton-S basal locomotion (ten flies, 30 min each), not any neural recording.
- [[Maesani 2015#^c26|c26]] *model*. Noise and network dynamics were both needed to match the basal bout lengths: models without noise, and a threshold on noise with no network, did not do as well.
- [[Maesani 2015#^c29|c29]] *model*. In the best fluctuation-driven model with the noise removed, activity stayed trapped at stable equilibria below the walking threshold, so the model never walked; with noise it moved between equilibria and sometimes crossed the threshold.
- [[Maesani 2015#^c32|c32]] *model*. The best Class 1 model could also match strain A when driven by power-law or Ornstein-Uhlenbeck noise instead of Gaussian noise.
- [[Maesani 2015#^c35|c35]] *model*. In the model, noise made the relation between odor strength and walking more linear.
- [[Maesani 2015#^c36|c36]] *interpretation*. Fluctuations in central circuits may arise largely from deterministic signals inside the highly interconnected network, unlike those in peripheral sensory circuits.

### [[Mamiya 2018]]

Female Drosophila melanogaster, 1 to 5 days old, raised at 25 °C, recorded at room temperature (no number given). Head-fixed, right front leg's femur glued, tibia moved by a magnet; two-photon calcium imaging (GCaMP6f, 8.01 Hz) of leg proprioceptor axons in the ventral nerve cord. Calcium signal, not voltage or spikes.

- [[Mamiya 2018#^c06|c06]] *observation*. When the joint was held near 90°, in the middle of its range, neither the flexion-tuned nor the extension-tuned claw neurons were active.
    - supported by [[Mamiya 2018#^c08]]
- [[Mamiya 2018#^c08|c08]] *interpretation*. Claw neurons are expected to be silent in a stationary fly and rhythmically active in walking, with the extension-tuned and flexion-tuned neurons taking turns.
    - supports [[Mamiya 2018#^c06]]
    - supports [[Mamiya 2018#^c07]]

### [[Mann 2017]]

Female D. melanogaster, 5 days after eclosion, head-fixed and immobilised, brain dissected open, imaged at room temperature in the dark with no stimuli; pan-neuronal GCaMP6m by two-photon, 1.91 Hz volumes; 18 flies, two 17.4-minute sessions each; signals averaged over 61 atlas regions.

- [[Mann 2017#^c01|c01]] *observation*. Large calcium excursions that spanned several brain regions at once were seen in the resting brain, and regions that showed them were strongly correlated.
- [[Mann 2017#^c02|c02]] *observation*. Some pairs of regions were strongly correlated without any large calcium excursion in either.
- [[Mann 2017#^c03|c03]] *observation*. Some pairs of regions were not significantly correlated.
- [[Mann 2017#^c04|c04]] *definition*. Functional connectivity between two regions is defined as the Pearson correlation, Fisher z-transformed, of the two regions' calcium time series, each the average over all voxels of the region.
- [[Mann 2017#^c05|c05]] *measurement*. About 27% of the possible connections between 61 regions (501 of 1830) were significantly correlated at rest across 18 flies.
- [[Mann 2017#^c06|c06]] *measurement*. The pattern of correlations between regions was similar between flies: the correlation between two flies' matrices was R = 0.64 (mean, SEM 0.01).
- [[Mann 2017#^c07|c07]] *measurement*. The pattern of correlations in one fly was more alike across two imaging sessions than between flies: R = 0.88 (average, SEM 0.03).
- [[Mann 2017#^c08|c08]] *observation*. Random data with each region's mean and standard deviation, convolved with the kinetics of GCaMP6m, gave only one significant correlation, so the correlations in the real data are not produced by the imaging method or its slow indicator alone.
- [[Mann 2017#^c09|c09]] *measurement*. The correlations between regions were highest at 0.01 to 0.1 Hz, about a tenth of the imaging rate of 1.91 Hz.
- [[Mann 2017#^c10|c10]] *observation*. A region's mean correlation with the rest of the brain varied about tenfold between regions: the superior medial protocerebrum was highly connected to the rest of the brain, the gorget was significantly correlated with no part of the brain.
- [[Mann 2017#^c11|c11]] *observation*. Regions of olfactory processing (antennal lobe, lateral horn, mushroom body, superior medial and lateral protocerebrum, crepine) were highly interconnected in the functional network, and had some of the strongest correlations observed, with no olfactory input.
- [[Mann 2017#^c12|c12]] *measurement*. Correlation within a hemisphere was greater than between hemispheres, and similar in the left and the right.
- [[Mann 2017#^c13|c13]] *measurement*. Correlation between a region and its homologue in the other hemisphere was higher than for other kinds of connection.
- [[Mann 2017#^c14|c14]] *measurement*. Of the midline regions, the fan-shaped body and ellipsoid body had many significant correlations with lateral regions (31 and 18); the saddle, prow, noduli and protocerebral bridge had few (5, 7, 3 and 7) and the gnathal ganglion none.
- [[Mann 2017#^c15|c15]] *observation*. Many of the significant correlations are between regions that anatomy does not predict to be strongly connected, and the reverse: the medial lobe of the mushroom body was highly correlated with much of the brain although the anatomical connectivity predicts a moderate level.
- [[Mann 2017#^c16|c16]] *interpretation*. Functional correlation can arise without a direct anatomical connection, perhaps through indirect connections.

### [[Mann 2021]]

Adult female D. melanogaster, 5 days old (whole-brain imaging) or 5 to 10 days old (optogenetics), raised at 25 °C; head-fixed and immobilised, frontal head cuticle removed, imaged at room temperature by two-photon microscopy with calcium (GCaMP6s, jRGECO1a), pyruvate (Pyronic) and ATP (iATPSnFR) sensors in all neurons; leg movement filmed at 20 frames a second.

- [[Mann 2021#^c01|c01]] *observation*. The pairwise correlations between brain regions of the calcium signal at rest in the immobilised fly form a structured map: strong between some pairs of regions and not others, the same in form across flies.
- [[Mann 2021#^c02|c02]] *measurement*. Calcium fluctuations in the whole brain during ongoing activity have a power spectrum that falls as 1/f to the power alpha, with alpha 1.15 plus or minus 0.04 (s.e.m.), that is, with a wide range of time constants including very slow ones.
- [[Mann 2021#^c03|c03]] *measurement*. The autocorrelation of the resting calcium signal is not a single exponential: it has a long tail and falls to half its peak value only after about 90 s.
- [[Mann 2021#^c04|c04]] *measurement*. Bath application of 1 uM tetrodotoxin, which blocks voltage-gated sodium channels and so action potentials, markedly reduced the fluctuations of the calcium signal (jRGECO1a) across a wide range of frequencies.
- [[Mann 2021#^c05|c05]] *observation*. Tetrodotoxin largely eliminated the stereotyped correlations between regions in the calcium and metabolic signals.
- [[Mann 2021#^c06|c06]] *observation*. Changes in calcium activity in specific, stereotyped regions of the brain predicted the timing of bouts of leg movement, including bouts about 1 s long.
- [[Mann 2021#^c08|c08]] *measurement*. Calcium-based prediction of leg-movement bouts was good across flies, with an area under the ROC curve of 0.82.
- [[Mann 2021#^c09|c09]] *observation*. The regions whose calcium signal predicts leg movement are highly enriched for dendritic processes of descending neurons.
- [[Mann 2021#^c10|c10]] *observation*. The model that predicts movement from calcium gives positive weight to large regions of the brain and negative weight to others, so that movement is associated with large-scale changes of activity across the brain.
- [[Mann 2021#^c11|c11]] *observation*. Correlations between brain regions in the calcium signal increased slightly during leg-movement bouts without a change in the structure of the correlation map.
    - supported by [[Mann 2021#^c12]]
- [[Mann 2021#^c12|c12]] *interpretation*. The authors conclude from the unchanged structure of the correlation map that intrinsic functional connectivity is stable over short timescales.
    - supports [[Mann 2021#^c11]]
- [[Mann 2021#^c13|c13]] *observation*. Removing the head capsule substantially reduces background activity, giving a baseline of low activity; this was used for the optogenetic experiments.
- [[Mann 2021#^c14|c14]] *interpretation*. Calcium and metabolic sensors reflect neural activity only slowly: metabolic changes emerge less than 500 ms after activity and last tens of seconds, and the correlations between calcium and metabolic signals are dominated by low frequencies.

### [[McCarthy 2011]]

Adult female D. melanogaster (pdf-gal4;UAS-DsRedII), 3 to 7 days after eclosion, 12:12 light:dark at 25 °C, brain explant at 22 °C in saline, whole-cell patch clamp of large ventrolateral clock neurons (lLNv), mostly at ZT22 to ZT3; drugs bath applied, TTX for voltage clamp.

- [[McCarthy 2011#^c01|c01]] *measurement*. Two lLNv neurons in one hemisphere that were bursting fired in step: the depolarised and hyperpolarised phases of the two cells coincided, with a peak correlation of 0.8395 ± 0.059 (SEM), n = 8 pairs.
- [[McCarthy 2011#^c02|c02]] *measurement*. Bursting lLNv pairs in opposite hemispheres were as tightly synchronous: peak correlation 0.9112 ± 0.044 (SEM), n = 5 pairs.
- [[McCarthy 2011#^c03|c03]] *measurement*. The membrane activity of lLNv in the explant rises and falls with a period of about 5 to 10 seconds.
- [[McCarthy 2011#^c05|c05]] *observation*. Two lLNv pairs that fired tonically showed no rhythmic membrane activity, so their synchrony could not be measured.
- [[McCarthy 2011#^c06|c06]] *observation*. A lLNv can change between bursting and tonic firing independently of its partner, and its synchrony with the partner is seen only while it bursts.
- [[McCarthy 2011#^c10|c10]] *observation*. Blocking sodium channels with TTX abolished the action potentials and the rhythmic membrane activity of lLNv.
- [[McCarthy 2011#^c11|c11]] *observation*. In normal saline lLNv fire spontaneously, tonically or in bursts, and often oscillate in resting potential.
- [[McCarthy 2011#^c12|c12]] *observation*. Blocking nicotinic ACh receptors (curare, or alpha-bungarotoxin) removed the oscillation in lLNv membrane potential.
- [[McCarthy 2011#^c13|c13]] *interpretation*. The rhythmic oscillation of lLNv is concluded not to be a pacemaker of the cell but to come from synchronised synaptic input, excitatory and inhibitory.
- [[McCarthy 2011#^c14|c14]] *measurement*. In voltage clamp at -80 mV, lLNv showed rhythmic large inward currents of about 100 pA, taken to be action-potential-dependent excitatory synaptic input.
- [[McCarthy 2011#^c16|c16]] *observation*. With TTX present, small transient depolarisations remained in current clamp and small inward currents in voltage clamp, taken to be miniature postsynaptic currents from spontaneous vesicle release.
- [[McCarthy 2011#^c19|c19]] *observation*. A neuron labelled by the 201Y driver and lying dorsal to the lLNv shared one rhythm with the lLNv and had a second rhythm of another phase that the lLNv did not have, and was less synchronous with lLNv than lLNv were with each other.
- [[McCarthy 2011#^c37|c37]] *observation*. ACh or curare decreased the synchrony of lLNv pairs during treatment in every pair (n = 5 and 6); six of eleven pairs regained synchrony on washout.
- [[McCarthy 2011#^c38|c38]] *observation*. Glutamate abolished the synchronous membrane activity of lLNv pairs (n = 5); in 4 of 5 pairs synchronised bursting returned on washout.
- [[McCarthy 2011#^c39|c39]] *observation*. Picrotoxin did not remove the synchrony of lLNv pairs (n = 5), and two tonically firing pairs began to burst and became more synchronous.
- [[McCarthy 2011#^c40|c40]] *interpretation*. Endogenous cholinergic input is concluded to be needed for lLNv synchrony, GABAergic input not to be needed but to modulate firing.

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

### [[Ozdil 2026]]

Behaviour in tethered adult female Drosophila on an air-supported ball at 25 °C, filmed at 100 frames a second; no neural recording. A connectome-derived leaky-integrator network (827 neurons, 104 clusters, from the FlyWire female brain, snapshot 783) trained by backpropagation to head and antennal movements, then perturbed in simulation.

- [[Ozdil 2026#^c02|c02]] *model*. The only neurons that receive an external input are the Johnston's organ neurons JO-C, JO-E and JO-F (the optogenetic stimulus and fictive sensory feedback); every other neuron has none, so nothing drives it but the network and noise.
- [[Ozdil 2026#^c03|c03]] *model*. Each neuron has intrinsic noise drawn from a normal distribution with mean 0 and the second parameter 0.01 (as the source writes it, N(0,0.01)).
- [[Ozdil 2026#^c14|c14]] *model*. The model is trained so that the movement read from motor-neuron voltages matches measured head and antennal pitch; the measured data are from flies being stimulated, and the loss counts only the stimulus periods.
- [[Ozdil 2026#^c27|c27]] *model*. Some neurons or clusters of the model (the inhibitory DN52 and c62, and the neck premotor cluster c64) are inactive in the intact network during JO-F stimulation, and others were not effective when silenced, which the authors put down to redundancy or to inactivity.
- [[Ozdil 2026#^c28|c28]] *observation*. The authors say that grooming evoked by an air puff typically went on after the puff ended, in the flies without light on c23.

### [[Pool 2014]]

Adult female D. melanogaster, 3 to 5 days old for recording, live fly with the brain exposed at the suboesophageal zone; loose-patch (cell-attached) extracellular recording of DSOG1 neurons identified by GFP, temperature of the recording not stated. Behaviour by silencing (Kir2.1, TNT, shibire-ts) and activating (dTRPA1) the neurons.

- [[Pool 2014#^c03|c03]] *observation*. DSOG1 firing did not change with 1 M sucrose, 1 mM denatonium or water on the proboscis, in fed flies or in deprived flies.
- [[Pool 2014#^c04|c04]] *observation*. Baseline DSOG1 activity was not significantly different in flies that were water-deprived, food-deprived or fed.
- [[Pool 2014#^c07|c07]] *observation*. Electrical stimulation of the major nerves of the ventral nerve cord and brain, and heat activation (dTRPA1) of sugar, bitter, water or pheromone gustatory sensory neurons, produced no calcium response in DSOG1.
- [[Pool 2014#^c08|c08]] *observation*. Electrical stimulation of the recurrent nerve (10 V, 300 us at 100 Hz for 100 ms) did not raise calcium in DSOG1, while 1 M KCl did.

### [[Pospisil 2024]]

A modelling and statistics study; no animal was recorded. Built on the FlyWire connectome v783 (a seven-day-old adult female), with synapse counts and EM-predicted transmitters. Linear and rate-based simulations, a conductance-based toy model, and an eigendecomposition of the signed, thresholded synapse-count matrix.

- [[Pospisil 2024#^c31|c31]] *interpretation*. The analysis that gives the high dimension of the dynamics assumes private white-noise input to each neuron, which the authors say may correspond to a resting state with each neuron firing stochastically at a similar rate.

### [[Rozenfeld 2019]]

Adult Drosophila, both sexes, raised at 25 °C; in vivo two-photon calcium imaging (GCaMP6f) of the antennal lobe, and in vivo whole-cell current clamp of GH298-GAL4 local neurons in 2 to 4 day old flies; drugs applied locally to the exposed brain; some behaviour at 25 °C. Not a spiking record except the patch recordings.

- [[Rozenfeld 2019#^c01|c01]] *observation*. Local application of the muscarinic antagonist atropine, which blocks mAChR-A, raised the resting (pre-stimulus) calcium signal of ePNs in the whole antennal lobe, in flies left unstimulated.
- [[Rozenfeld 2019#^c02|c02]] *observation*. A 30 minute bath of the mAChR-A agonist muscarine lowered both the baseline activity and the odour responses of ePNs, while a local puff of muscarine had no significant effect on either.
- [[Rozenfeld 2019#^c04|c04]] *interpretation*. Blocking the muscarinic receptor therefore releases ePNs from a standing inhibition: the authors read the rise in ePN baseline and odour response as loss of inhibition by local neurons that the receptor keeps excited, and conclude the effect is a general ePN inhibition by mAChR-A.
- [[Rozenfeld 2019#^c14|c14]] *observation*. Local neurons of the antennal lobe differ in their odour responses: about 789 iLN cell bodies were imaged, all 10 previously described response categories were found, and the share of cells in each category was similar between odours (average pairwise correlation 0.6).

### [[Schaffer 2023]]

Adult female D. melanogaster, 4 to 7 days old, head-fixed on a spherical treadmill (some also with the treadmill removed), temperature not stated; panneuronal nuclear GCaMP6s (nls-GCaMP6s, nSyb-Gal4) imaged by SCAPE light-sheet microscopy at 8 to 12 volumes a second over the dorsal third of the central brain, about 1400 single-cell ROIs per fly; calcium, not voltage.

- [[Schaffer 2023#^c06|c06]] *interpretation*. The authors read the slow change in the tendency to run as a sign that an internal state such as arousal fluctuated during the experiment.
- [[Schaffer 2023#^c07|c07]] *observation*. Most of the imaged neurons in the dorsal brain show activity that is correlated with running.
- [[Schaffer 2023#^c08|c08]] *measurement*. The mean activity of all imaged neurons in one fly follows running smoothed with a 6 s exponential filter with a correlation of 0.90.
- [[Schaffer 2023#^c09|c09]] *observation*. Movement of the brain before registration was not correlated with running, so the brainwide correlation with running is not a motion artefact.
- [[Schaffer 2023#^c10|c10]] *observation*. Most neurons are positively correlated with running, and a smaller population is strongly negatively correlated with it.
- [[Schaffer 2023#^c11|c11]] *observation*. Neurons negatively correlated with running are concentrated in the pars intercerebralis.
- [[Schaffer 2023#^c12|c12]] *measurement*. Of all imaged cells, 41% had a behavioural time constant under 4 s and 31% had one over 20 s, so the distribution of time constants is bimodal.
- [[Schaffer 2023#^c13|c13]] *observation*. The temporal shifts between behaviour and neural activity were almost always positive and about as large as the filter time constants.
- [[Schaffer 2023#^c14|c14]] *anatomy*. Cells with a long behavioural time constant cluster in the pars intercerebralis and in lateral areas of the posterior and anterior surfaces; cells with a short one are spread through the brain but are most concentrated near the midline of the dorso-posterior surface.
- [[Schaffer 2023#^c15|c15]] *anatomy*. The midline dorso-posterior region where cells follow behaviour fastest is made mainly of neurons of the protocerebral bridge and fan-shaped body and of descending neurons.
- [[Schaffer 2023#^c16|c16]] *measurement*. During front and back grooming only 3.0% and 2.1% of all cells, respectively, had a short time constant and a regression weight above 0.02.
- [[Schaffer 2023#^c17|c17]] *measurement*. Per unit time, front and back grooming account for only 18% and 9% as much of the variance in neural activity of short-time-constant cells as running does.
- [[Schaffer 2023#^c18|c18]] *measurement*. Of the neurons with a short time constant and a regression weight above 0.02 during running, 59% had equally large weights during flailing.
- [[Schaffer 2023#^c19|c19]] *measurement*. Per unit time, flailing accounts for more variance in neural activity than running does: 218% for cells with a time constant over 4 s and 262% over 20 s.
- [[Schaffer 2023#^c20|c20]] *interpretation*. Brainwide activity goes with behaviours that engage all limbs (running, flailing) and not with those that engage few (grooming); the authors read it as vigour or arousal and not as the kind of locomotion.
- [[Schaffer 2023#^c21|c21]] *measurement*. After the activity explained by behaviour is subtracted, the activity left over is of about the same size as the behaviour-related part: behaviour explains a mean r² of 0.39.
- [[Schaffer 2023#^c22|c22]] *observation*. Every neuron of every fly showed significant structure in its residual activity at all lags from about 1 second to about 1 minute.
- [[Schaffer 2023#^c23|c23]] *measurement*. The residual activity is high dimensional: 41.5 ± 4.6 PCA modes could be told from noise, though the first 10 modes explain 62% of the residual variance and each later mode no more than 2%.
- [[Schaffer 2023#^c24|c24]] *measurement*. The principal modes of the residual activity are sparse, involving as few as 4 neurons; the first two involve on average 18 neurons (1.3%), and the leading modes are sparser than the later ones.
- [[Schaffer 2023#^c25|c25]] *observation*. Small groups of bilaterally symmetric neurons dominate the largest modes, similar across flies, and the cells of a mode lie closer together than by chance.
- [[Schaffer 2023#^c26|c26]] *observation*. Transitions from quiescence to running were on average preceded by a slight rise in residual neural activity, and no subpopulation of neurons reliably signalled a state transition.
- [[Schaffer 2023#^c27|c27]] *measurement*. The residual activity of a quiescent fly is as complex as that of a running fly: its dimensionality is 37.9 ± 6.1 modes in the quiescent state and 20.5 ± 2.0 in the running state.
- [[Schaffer 2023#^c28|c28]] *measurement*. PCA modes of the residual activity found in the quiescent state explain about 75% as much variance in the running state, and the other way round, so the two states share a subspace.
- [[Schaffer 2023#^c29|c29]] *observation*. Pairwise correlations between the residual activity of cells are similar in the quiescent and running states, with no large outliers.
- [[Schaffer 2023#^c30|c30]] *interpretation*. The authors conclude that the residual dynamics are largely independent of behavioural state: local activity is laid over a global state and is not strongly state dependent.
- [[Schaffer 2023#^c31|c31]] *observation*. Hierarchical clustering of the residual activity found significant clusters of many sizes, one holding over half of all neurons and many holding only two neurons.
- [[Schaffer 2023#^c32|c32]] *observation*. Neurons in a cluster defined by residual dynamics had running correlations and behavioural time constants distributed like those of all cells.
- [[Schaffer 2023#^c33|c33]] *observation*. The oviDN egg-laying command neurons showed little activity in quiescent flies and reliably higher activity in bouts of running, and no egg laying was seen.
- [[Schaffer 2023#^c34|c34]] *observation*. Many Dilp and Dh44 neurons of the pars intercerebralis showed an inverse relationship with running.
- [[Schaffer 2023#^c35|c35]] *interpretation*. Because most neurons, including those of circuits for specific behaviours, are active in running, the authors conclude that downstream circuits must be gated by the fly's behavioural state.
- [[Schaffer 2023#^c36|c36]] *interpretation*. The authors name three possible sources of the brainwide state: widespread neuromodulation, the recurrent connectivity of the fly nervous system, and diffuse input from ventral nerve cord neurons; none was tested.

### [[Schuecker 2017]]

A model, not an experiment, and not of the fly: a spiking network of leaky integrate-and-fire neurons for the 32 vision-related areas of macaque cortex, built from tract-tracing connectivity, simulated in NEST (0.1 ms step) and analysed with a mean-field theory of stationary population rates.

- [[Schuecker 2017#^c18|c18]] *observation*. With the original external drive, excitatory populations 5E and 6E in most areas are almost or wholly silent, unlike empirical data, while layers 2/3 and 4 reach realistic activity.
- [[Schuecker 2017#^c40|c40]] *interpretation*. Layer 5 excitatory cells have a critical role in the model's dynamics; the authors suggest this comes jointly from network structure and from single-neuron pacemaker properties reported in other studies.

### [[Seki 2010]]

Adult female Drosophila melanogaster, 2-12 days old (1-2 days for ChAT staining), reared at 25 °C; isolated brain with the antennae removed (no olfactory input, no odour); whole-cell current-clamp from cell bodies of GAL4-labelled local neurons held at about -50 mV, spikes evoked by 3 s current steps; GABA and ChAT immunostaining of the GAL4 lines. Recording temperature not stated.

- [[Seki 2010#^c20|c20]] *observation*. The strong adaptation of NP2426 class 1 LNs is most marked at 10 to 20 Hz, the range of the odour-evoked oscillation reported in the fly (about 10 Hz); no oscillatory response was seen in these LNs.

### [[Shiu 2022]]

Adult mated female Drosophila melanogaster; connectome from the FAFB electron-microscopy volume (right hemisphere, manual tracing in CATMAID, checked against Flywire); behaviour by optogenetic activation or silencing with split-Gal4 lines at 22 °C; calcium imaging (GCaMP6s, Syt::GCaMP7b) of single cell types in head-fixed flies at 14 to 21 days; no electrophysiology.

- [[Shiu 2022#^c12|c12]] *observation*. Eight of ten neural classes of the feeding circuit responded in calcium imaging to sugar on the proboscis in food-deprived flies and not to water or bitter solutions.
- [[Shiu 2022#^c15|c15]] *observation*. The second-order neuron Clavicle responded to water and to sugar in a thirsty-like state but only to sugar in a hungry state.
- [[Shiu 2022#^c16|c16]] *observation*. Optogenetic activation of sugar GRNs made proboscis extension more frequent in food-deprived flies than in fed flies, while activation of MN9 gave the same rate in both.
- [[Shiu 2022#^c17|c17]] *observation*. Activation of the second-order neurons G2N-1 and Clavicle increased proboscis extension in food-deprived flies relative to fed flies; activation of all other neural classes of the circuit did not.

### [[Shiu 2024]]

A leaky integrate-and-fire model of all 127,400 proofread neurons of the adult female FlyWire brain (materialization v.630), run in Brian2, silent unless driven; compared with calcium imaging and optogenetic activation and silencing in 3 to 21 day old flies (female) at 22 °C, proboscis-extension and antennal-grooming circuits.

- [[Shiu 2024#^c24|c24]] *model*. The baseline firing of each neuron in the model is 0 Hz.
- [[Shiu 2024#^c42|c42]] *model*. The model does not include gap junctions, non-spiking neurons, internal state or long-range neuropeptides.
- [[Shiu 2024#^c46|c46]] *interpretation*. The model is expected to simulate poorly circuits with extensive basal inhibition (because basal firing is zero) and circuits with extensive neuromodulation or extrasynaptic signalling.
- [[Shiu 2024#^c54|c54]] *model*. Of the 127,400 neurons modelled, 45 respond to 10 Hz sugar-neuron activation and 455 to 200 Hz.
- [[Shiu 2024#^c60|c60]] *observation*. The model fails to predict that the Phantom cell type activates MN9; Phantom is predicted inhibitory, and the authors suspect it acts by inhibiting an inhibitory neuron (Scapula), which cannot work in the model with zero basal firing.

### [[Tainton-Heap 2020]]

Female D. melanogaster, 3 to 5 days old, reared at 25 °C; pan-neuronal nuclear GCaMP6f (nlsGCaMP6f), two-photon imaging of 18 slices of the central brain at 3.3 Hz in tethered flies on an air-supported ball, brain bathed in extracellular fluid at room temperature; spontaneous sleep after 24 h of sleep deprivation (n=7 flies), and optogenetic activation of R23E10 (dorsal fan-shaped body) neurons; a neuron is "active" by a calcium-signal criterion, not by spikes.

- [[Tainton-Heap 2020#^c01|c01]] *definition*. A neuron is counted as active in a recording when its z-scored fluorescence exceeds 3 standard deviations of its mean in at least 7 of any 10 consecutive frames. The "% active" figures in this article are the share of ROIs meeting this rule.
- [[Tainton-Heap 2020#^c02|c02]] *measurement*. About a quarter of the imaged neurons were active in waking flies, and the share was not different between wake and sleep when all sleep was pooled: 24.05 ± 4.25 % in wake and 23.21 ± 9.790 % in sleep (n=7, p = 0.6875, Mann-Whitney U test).
- [[Tainton-Heap 2020#^c03|c03]] *observation*. Within a sleep bout the share of active neurons varied from bout to bout and fell as sleep went on: early sleep (0 to 5 min) resembled average waking activity, and in late sleep (more than 10 min) activity was typically lowest.
- [[Tainton-Heap 2020#^c04|c04]] *observation*. Activity falls in the 5 minutes before a fly stops moving, while the fly is still behaviourally awake, and returns to average waking levels once it wakes.
- [[Tainton-Heap 2020#^c05|c05]] *observation*. Connectivity among active neurons, taken as the mean degree of a graph of significant pairwise correlations, followed the activity level across sleep stages, and over all sleep epochs combined it was lower in sleep than in wake.
- [[Tainton-Heap 2020#^c06|c06]] *measurement*. Neurons active in one 5-minute waking epoch were active again in another waking epoch only to a limited degree: the overlap between three successive 5 min waking epochs was 23% on average.
- [[Tainton-Heap 2020#^c07|c07]] *measurement*. The few neurons that stayed active in late sleep were largely cells that were also active in wake (60%, more than the waking average), while early and late sleep shared almost none (5%).
- [[Tainton-Heap 2020#^c08|c08]] *observation*. Bouts of immobility of 1 to 5 min, shorter than the 5-minute sleep criterion, showed wake-like levels of neural activity, preceded by lower activity.
- [[Tainton-Heap 2020#^c12|c12]] *observation*. During optogenetic activation of the dFB, with flies quiescent and unresponsive, average neural activity (% active neurons) did not change from wake, and neither did the mean degree of connectivity; this stayed so after 15 minutes of activation.
- [[Tainton-Heap 2020#^c13|c13]] *measurement*. The sets of active neurons turned over almost completely between wake and dFB-induced sleep: 2 to 3% overlap between 5 minutes of induced sleep and wake, and 21% between induced sleep and the 5 minutes of wake after it.
- [[Tainton-Heap 2020#^c14|c14]] *observation*. Neurons that responded to a flickering 405 nm stimulus in wake almost never responded to the same stimulus during dFB-induced sleep, while the total share of active neurons did not fall.
- [[Tainton-Heap 2020#^c15|c15]] *observation*. Visually responsive neurons in the central brain kept a low level of spontaneous activity in wake and in dFB sleep, so they were not silenced.
- [[Tainton-Heap 2020#^c16|c16]] *measurement*. Of the neurons responsive to the visual stimulus, 40% were also active under dFB activation, against 5% overlap with the neurons spontaneously active in wake.
- [[Tainton-Heap 2020#^c17|c17]] *interpretation*. Spontaneous sleep in the fly is dynamic, with an early wake-like active stage and a later less active deep stage, and wake-like sleep is often preceded by sleep-like wake, so a behavioural state can be confounded with brain activity.

### [[Tastekin 2025]]

Adult female Drosophila melanogaster (mated, fed or deprived of yeast, amino acids or carbohydrate) for the behaviour, at 25 °C and 30 °C; the connectome is FlyWire FAFB (a female brain), version 783. Feeding measured with flyPAD capacitance traces and with video of the cibarium; no recording of a neuron's voltage or firing.

- [[Tastekin 2025#^c08|c08]] *observation*. Flies sip at about 5 Hz in rhythmic bursts, and the peak frequency of pharyngeal pumping on liquid food was also about 5 Hz at 25 °C.

### [[Turner 2021]]

Adult female Drosophila, 5 days old, pan-neuronal GCaMP6s, head-fixed, two-photon imaging of the central brain at 3 um isotropic and 1.2 Hz for about 25 minutes without explicit sensory stimuli (n=20); region-to-region correlations compared with counts from the hemibrain connectome (one fly, right half of the central brain). No electrophysiology, no model.

- [[Turner 2021#^c02|c02]] *measurement*. The activity of the central brain was recorded with pan-neuronal calcium imaging in the absence of explicit sensory stimuli, in 20 brains, over about 25 minutes.
- [[Turner 2021#^c03|c03]] *measurement*. The correlation of resting activity between two regions rises with the number of cells that connect them: Pearson r=0.74 between the functional correlation and the log-transformed cell count connectivity, over the 37 regions.
- [[Turner 2021#^c04|c04]] *measurement*. Over half of the variance in the correlation of resting activity between regions is accounted for by the variance in the number of cells connecting them.
- [[Turner 2021#^c05|c05]] *observation*. A connectivity matrix from one fly is also robustly correlated with the connectome, and the average over animals correlates better than the average of single flies, because averaging removes noise in single-fly measurements.
- [[Turner 2021#^c08|c08]] *observation*. Cell-count connectivity normalized by region size predicts functional connectivity, but less well than the raw cell counts; region size alone is predictive of functional connectivity.
- [[Turner 2021#^c09|c09]] *observation*. The sizes of regions and the distances between them are significantly correlated with functional connectivity but are less predictive than the connectome-derived metrics.
- [[Turner 2021#^c11|c11]] *observation*. Structure and function also correspond at the finer scale of 295 comparably sized segments of the hemibrain, and within a region the correlation is typically higher for segments closer together.
- [[Turner 2021#^c14|c14]] *measurement*. Node degree and clustering coefficient of the structural graph are correlated with those of the functional graph (r=0.75 and r=0.76), with discrepancies: AVLP(R) is lower, and MBML(R) and LH(R) higher, in the functional than in the structural graph.
- [[Turner 2021#^c15|c15]] *observation*. Mushroom body regions and regions of the lateral horn and antennal lobe have higher functional than structural connectivity than the rest of the brain; the superior, ventromedial and ventrolateral neuropils have lower.
- [[Turner 2021#^c16|c16]] *measurement*. Regions with higher functional connectivity than the direct connections predict tend to be joined by strong indirect pathways (Spearman rho=0.55 between the indirect path factor and the function-structure difference; 0.41 with the finer segmentation, data not shown).
- [[Turner 2021#^c17|c17]] *measurement*. A regression on shortest path distance and direct connectivity explains the functional correlation better than direct connectivity alone: r2=0.60 against 0.53 with cell count, 0.59 against 0.52 with T-bars.
- [[Turner 2021#^c19|c19]] *interpretation*. The authors suggest that the structure of regions that were weakly correlated given their connections (superior, ventromedial and ventrolateral neuropils) may support activity patterns that the resting fly does not show, and that other behavioural states or stimulation could show different functional connectivity.

### [[Yaksi 2010]]

Adult female Drosophila melanogaster, 1-3 days after eclosion, raised at 25 °C; in vivo whole-cell patch-clamp at the soma of local neurons and projection neurons of the antennal lobe (recording temperature not stated); wild type and the gap-junction mutant shakB2; odours for 500 ms; optogenetics (ChR2) and paired recordings.

- [[Yaksi 2010#^c10|c10]] *observation*. The LNs that depolarise PNs (eLNs) are always barraged by spontaneous inhibitory postsynaptic potentials.

### [[Yap 2017]]

Adult female D. melanogaster under 7 days old (Canton-S for the overnight recordings); tethered on an air-supported ball; local field potentials with glass electrodes (two-channel overnight, 16-channel probe, or exposed-brain single electrode); 22 to 24 °C for overnight recordings, 22 to 23 °C bath for thermogenetic runs; no single-neuron recording.

- [[Yap 2017#^c04|c04]] *measurement*. Local field potential power over 0 to 100 Hz was lower in nighttime sleep and in daytime sleep than in daytime wake.
- [[Yap 2017#^c05|c05]] *observation*. Sleep in flies is associated with overall decreased LFP activity compared with wake.
- [[Yap 2017#^c06|c06]] *observation*. A marked oscillation near 8 Hz, with harmonics, appeared in the LFP of several tethered flies, especially during sleep.
- [[Yap 2017#^c07|c07]] *observation*. The 7 to 10 Hz oscillation was largely absent in wake, and was not present in flies that were awake but immobile.
- [[Yap 2017#^c08|c08]] *definition*. The oscillation appeared intermittently, mostly in immobile sleeping flies, by day or by night, and its frequency varied among and within animals; it was therefore defined as 7 to 10 Hz.
- [[Yap 2017#^c09|c09]] *observation*. The oscillation was not an artefact of grooming or proboscis extension, and not of the fly's heartbeat.
- [[Yap 2017#^c10|c10]] *measurement*. The 7 to 10 Hz power was no different in the early third of the night's sleep than in the late third, though it was more variable early in the night.
- [[Yap 2017#^c11|c11]] *measurement*. Within a sleep bout of more than 5 minutes, 7 to 10 Hz oscillations were significantly more pronounced in early sleep and just before spontaneous waking than in the middle of the bout, by day and by night.
- [[Yap 2017#^c12|c12]] *observation*. Lower-frequency bands (2 to 6 Hz, 15 to 30 Hz) showed the same pattern across a sleep bout to some extent; the 50 to 100 Hz band did not.
- [[Yap 2017#^c14|c14]] *measurement*. Heating 104y-Gal4/UAS-TrpA1 flies above 29 °C, which activates neurons that reach the dorsal fan-shaped body and puts the fly to sleep, increased LFP power over 2 to 40 Hz in a 16-channel brain recording.
- [[Yap 2017#^c15|c15]] *measurement*. Most of the increase in LFP activity on heating 104y-Gal4/UAS-TrpA1 flies was in the central brain, and it persisted after the heat was turned off.
- [[Yap 2017#^c16|c16]] *observation*. The induced LFP activity was rarely confined to one recording site: it was often intermittent and appeared to travel from one brain location to another, sometimes reaching the optic lobes.
- [[Yap 2017#^c17|c17]] *observation*. Genetic controls showed no increase in LFP activity on average during heating.
- [[Yap 2017#^c18|c18]] *measurement*. A glass electrode in the dorsal fan-shaped body of heated 104y-Gal4/UAS-TrpA1 flies recorded oscillations whose power on average was greatest in the lower frequencies (for example 6 to 15 Hz), and significantly raised in the 7 to 10 Hz band.
- [[Yap 2017#^c19|c19]] *observation*. Heating the brain of control flies had no significant effect on LFP activity in the dorsal fan-shaped body, though the LFP varied considerably.
- [[Yap 2017#^c20|c20]] *measurement*. In optic-lobe recordings of heated 104y-Gal4/UAS-TrpA1 flies the 7 to 10 Hz power rose significantly during heating; other frequency bands did not change significantly.
- [[Yap 2017#^c21|c21]] *measurement*. Optogenetic activation of the roughly 20 neurons of 23E10-Gal4 raised LFP power in the dorsal fan-shaped body, especially at 6 to 15 Hz and 15 to 30 Hz, and the flies slept; unlike the thermogenetic case no distinct narrow-band oscillation was seen.
- [[Yap 2017#^c22|c22]] *measurement*. Perfusing the exposed brain with Gaboxadol (0.05, 0.1 or 0.2 mg/ml) made flies quiescent, and at 0.2 mg/ml the LFP power over 0 to 100 Hz fell significantly.
- [[Yap 2017#^c23|c23]] *measurement*. On Gaboxadol the LFP was not increased on average; it decreased significantly at all frequencies, including 7 to 10 Hz.
- [[Yap 2017#^c24|c24]] *observation*. About 8 Hz LFP activity was seen in two of 17 Gaboxadol experiments.
- [[Yap 2017#^c25|c25]] *measurement*. In flies already asleep on Gaboxadol, optogenetic activation of the dorsal fan-shaped body neurons no longer changed LFP power in any band, whereas before the drug it raised 2 to 6 Hz power in the same flies.
- [[Yap 2017#^c30|c30]] *interpretation*. Activation of the dorsal fan-shaped body 'sleep switch' may promote a distinct oscillatory sleep stage before other forms of sleep take over; sleep on average has lower LFP activity.
