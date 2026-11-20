---
kind: source
key: mamiya-2018
title: "Neural coding of leg proprioception in Drosophila"
authors: Mamiya A, Gurung P, Tuthill JC
year: 2018
journal: Neuron 100:636-650
doi: 10.1016/j.neuron.2018.09.009
stage: partial
text: paper/PMC6481666.md
conditions: Female Drosophila melanogaster, 1 to 5 days old, raised at 25 °C, recorded at room temperature (no number given). Head-fixed, right front leg's femur glued, tibia moved by a magnet; two-photon calcium imaging (GCaMP6f, 8.01 Hz) of leg proprioceptor axons in the ventral nerve cord. Calcium signal, not voltage or spikes.
read: 2026-11-20, for the model's footing; the Results, Discussion and STAR Methods of the transcription read whole, figure legends read, no figure looked at; from the publisher's XML.
---
Calcium imaging of the axons of the femoral chordotonal organ (FeCO), the leg's stretch and vibration sense organ, in the ventral nerve cord while the femur-tibia joint of the front leg was moved by a servo-driven magnet. The paper sorts the sensory neurons into tonic (non-adapting) and phasic (adapting) responders and into three genetic subclasses (claw, club, hook). Only what bears on resting activity, tonic and adapting responses and history dependence is written down here; the anatomy and tuning are left for when they are needed.

## Conditions

- Animal: *Drosophila melanogaster*, female, 1 to 5 days after eclosion; flies for the single-cell FlpOut imaging were heat-shocked at 1 to 3 days and imaged 5 to 7 days later. Genotypes in Table S1 (not given).
- Raised on cornmeal and molasses at 25 °C, 12:12 h light-dark. Recorded at room temperature, no number given.
- Preparation: fly cooled on ice, ventral thorax glued to a holder, head glued; right front femur glued so only the tibia moves; the other legs, and the abdomen, glued down; cuticle over the front-leg neuropil of the VNC removed, gut taken out; in saline. The fly was alive throughout, shown by spontaneous leg movements when the magnet was removed.
- Measure: GCaMP6f fluorescence change (ΔF/F), 8.01 Hz, from sensory axons. The paper itself says the calcium signal reflects the integration of electrical activity over time ("Because the amplitude of calcium signals reflects the integration of electrical activity over time"), and that GCaMP6f's slow dynamics did not permit detailed velocity analysis. No spike rates, no voltage, no synapses were measured: a limit for every claim below.
- Number of flies: stated per result, from 8 to 23 flies per recording type.
- The leg was held and moved by the apparatus; the animal did not walk or move the leg itself in these trials.

## Claims

- Responses of the leg stretch-sense neurons' axons sorted into five kinds: two that stay active for as long as the leg is held (tonic, non-adapting) and three that respond only during the movement (phasic, adapting). ^c01
    - kind:: observation
    - where:: Results, "Functional organization of FeCO axons in the fly ventral nerve cord (VNC)"; Figure 2
    - quote:: "We identified five basic subclasses of responses within the FeCO axons: two tonic (non-adapting) and three phasic (adapting)."
    - about:: [[spike-frequency adaptation]]
    - note:: GCaMP6f calcium in sensory axons, in a head-fixed female with the leg moved by a magnet. Not firing rate. The sensory neurons are not in the model's brain graph in the way a central neuron is; the finding says that one steady input (a held joint angle) gives a steady response in some neurons and a transient one in others.
- Claw neurons raised their calcium for as long as the tibia was held flexed or extended; the response held through the hold period of ramp-and-hold stimuli. ^c02
    - kind:: observation
    - where:: Results, "Claw neurons encode tibia position, club neurons encode bidirectional tibia movement, and hook neurons encode directional tibia movement."; Figure 5A
    - quote:: "Claw neurons responded to these stimuli with tonic increases in calcium during either flexion (red) or extension (blue) of the tibia (Figure 5A)."
    - about:: [[spike-frequency adaptation]]
- Hook neurons responded only at the start of a movement, the response fell away quickly, and no steady activity was seen during the hold. ^c03
    - kind:: observation
    - where:: Results, "Claw neurons encode tibia position, …"; Figure 5C
    - quote:: "Phasic responses to tibia movement decayed rapidly, and we never observed tonic activity during the hold period."
    - about:: [[spike-frequency adaptation]]
    - note:: Hook neurons are phasic and active in flexion only (Figure 5C). The decay of a GCaMP6f signal is slow, so the true decay of firing is at least this fast.
- Club neurons responded in bursts to each tibia movement, in either direction, across the joint range; a steady response during the hold was only occasional. ^c04
    - kind:: observation
    - where:: Results, "Claw neurons encode tibia position, …"; Figure 5B
    - quote:: "Club neurons responded phasically to each tibia movement, regardless of movement direction (Figure 5B)."
    - quote:: "we occasionally observed tonic responses during the hold period, possibly due to low amplitude vibrations of the tibia"
    - about:: [[spike-frequency adaptation]]
    - note:: The authors suggest the occasional steady response during the hold came from small leg vibrations too small for their camera to see (3.85 µm per pixel).
- Club neurons gave large calcium signals that lasted through a 4 s vibration of the tibia of 0.9 µm or 0.054 µm peak to peak at 100 to 2000 Hz; claw and hook neurons did not respond to the vibration. ^c05
    - kind:: observation
    - where:: Results, "Club axons respond to low amplitude vibrations of the tibia and contain a spatial map of frequency."; Figure 6C, D
    - quote:: "Club neurons exhibited large, sustained calcium signals to tibia vibration (Figure 6)."
    - quote:: "Claw and hook neurons did not respond to these stimuli (Figure 6D)."
    - about:: [[spike-frequency adaptation]]
- When the joint was held near 90°, in the middle of its range, neither the flexion-tuned nor the extension-tuned claw neurons were active. ^c06
    - kind:: observation
    - where:: Results, "Claw neurons encode tibia position, …"; Figure 5A
    - quote:: "Neither group was active in the middle of the joint range, close to 90°."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - note:: Calcium in claw sensory axons (sensory neurons, not brain neurons). The leg was driven by the apparatus, and the response is of the axon's calcium, so a low firing rate that does not move GCaMP6f would not be seen.
- A front leg of a standing fly rests with the tibia at about 90° to the femur; in straight walking the tibia flexes to about 40° and extends to about 120°. ^c07
    - kind:: observation
    - where:: Discussion, "Neural representation of tibia position"
    - quote:: "When a fly is standing still, the tibia of the front leg rests ~90° relative to the femur; during straight walking, the tibia flexes to ~40° and extends to 120° (unpublished observations)."
    - about:: [[spontaneous behaviour]]
    - note:: Reported as unpublished observations; no method or number of flies is given.
- Claw neurons are expected to be silent in a stationary fly and rhythmically active in walking, with the extension-tuned and flexion-tuned neurons taking turns. ^c08
    - kind:: interpretation
    - where:: Discussion, "Neural representation of tibia position"
    - quote:: "Thus, we predict that claw neurons are largely silent in a stationary fly, while extension and flexion-tuned neurons are rhythmically active during walking."
    - about:: [[ongoing brain activity]]
    - bears-on:: [[Q016 resting state|Q016]]
    - supports:: [[Mamiya 2018#^c06]], [[Mamiya 2018#^c07]]
    - note:: A prediction from the position tuning and the leg angles in c07, not a recording from a walking or standing fly.
- The steady response of claw neurons at one joint angle depends on the direction the joint came from: each sub-branch showed a larger steady calcium response when the tibia had moved in the direction that excites it. ^c09
    - kind:: observation
    - where:: Results, "Claw neurons encode tibia position, …"; Discussion, "Neural representation of tibia position"; Figure 5D, E
    - quote:: "both flexion and extension-tuned sub-branches of the claw showed larger steady state activity when the tibia is moved in a direction that increases their activity"
    - about:: [[spike-frequency adaptation]]
    - note:: Hysteresis of a sensory neuron's calcium signal after a leg movement. It is a history dependence, but it was not measured at a synapse. No such hysteresis was seen in the movement-tuned (club) or hook neurons (Results, "we did not observe directional hysteresis in the movement-tuned claw or hook neurons"; the sentence as printed says claw, which is probably a slip for club).
- A swing of the tibia repeated three times, 5 s apart, gave responses that were similar from one repetition to the next in the five kinds of axon in the broad line (*iav-Gal4*) and in the three specific lines. ^c10
    - kind:: observation
    - where:: STAR Methods, "Moving the tibia/pin using a magnetic control system"
    - quote:: "Responses to each repetition of the swing motion were similar, and thus we averaged the responses within each fly prior to averaging across flies."
    - about:: [[short-term plasticity]]
    - note:: Evidence of little depression or facilitation of a sensory neuron's calcium response over three trials 5 s apart; it is not about a synapse. The ratios of each response to the one before are printed in the same paragraph; most are within a few per cent of 1.
- The extension-selective tonic responses grew over the three repeated swings, to 1.099 of the first and 1.176 of the second; the flexion-selective tonic responses in the same line fell to 0.927 and then rose to 1.016 (given as ratios of each response to the one before). ^c11
    - kind:: measurement
    - where:: STAR Methods, "Moving the tibia/pin using a magnetic control system"
    - quote:: "0.927±0.043 and 1.016±0.118, respectively, for flexion selective tonic neurons, and 1.099±0.036 and 1.176±0.054, respectively, for extension selective tonic neurons"
    - about:: [[short-term plasticity]]
    - qualifies:: [[Mamiya 2018#^c10]]
    - note:: Ratios are the 2nd response over the 1st, and the 3rd over the 2nd, mean ± sem, for the iav-Gal4 population. The paper does not comment on them. Our arithmetic: 1.099 x 1.176 is about 1.29, so the third response is about 29 per cent above the first (the paper gives no value for it).
- The fly in the holder, with the leg released, moved its leg spontaneously, which the authors take to show that it was alive. ^c12
    - kind:: observation
    - where:: STAR Methods, "Fly preparation for in vivo two-photon calcium imaging of FeCO axons"
    - quote:: "The fly remained alive throughout the experiment, as indicated by the presence of spontaneous leg movements when the magnet was removed."
    - about:: [[spontaneous behaviour]]
    - note:: Qualitative; no rate or duration is given. The fly was head-fixed with the thorax, other legs and abdomen glued, and its brain and VNC partly exposed.
- Sustained bursts of calcium were seen in club axons after a ramp movement of the tibia; the authors attribute them to small spontaneous leg movements below the resolution of their camera. ^c13
    - kind:: interpretation
    - where:: Results, "Club axons respond to low amplitude vibrations of the tibia and contain a spatial map of frequency."
    - quote:: "we occasionally observed sustained bursts of axonal calcium following a ramp movement of the tibia"
    - quote:: "We hypothesized that these variable signals were caused by spontaneous leg movements below the spatial resolution of our leg imaging system (3.85 μm/ pixel)."
    - about:: [[spontaneous behaviour]]
    - note:: A hypothesis, supported by the vibration experiment (c05) and not by a direct record of the movement.

## Leads

- Wolf and Burrows 1995, J Neurosci 15:5623, "Proprioceptive sensory neurons of a locust leg receive rhythmic presynaptic inhibition during walking": the paper names it for presynaptic inhibition of FeCO axon terminals as a way active movement may be coded differently from passive movement. Not a Drosophila result.
- Mann, Gallen and Clandinin 2017, Curr Biol 27:2389, "Whole-Brain Calcium Imaging Reveals an Intrinsic Functional Network in Drosophila": cited for whole-brain activity monitoring. Bears on what a resting fly brain does.
- Patella and Wilson 2018, Curr Biol 28:1189, "Functional Maps of Mechanosensory Features in the Drosophila Brain": cited for tonic and phasic classes and direction selectivity of Johnston's organ neurons, and for their tonotopic map.
- Kamikouchi et al. 2009, Nature 458:165, and Yorozu et al. 2009, Nature 458:201: cited for tonic and phasic classes among Johnston's organ neurons.
- Mendes et al. 2013, eLife 2:e00231, and Wosnitza et al. 2013, J Exp Biol 216:480: cited for the swing (about 25 to 45 ms) and stance (30 to 140 ms) durations of the front leg in walking flies (already in the vault as [[Mendes 2013]]).
- Tuthill and Wilson 2016b, Cell 164:1046, "Parallel transformation of tactile signals in central circuits of Drosophila": the fly holder used.
- Supplementary: Figures S1 to S7 and Table S1 (genotypes) were not given. Figure S5B (velocity tuning of club and hook neurons) is in them.
- The same group's unpublished observations of the front-leg joint angle in standing and walking flies (c07) are not given.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.neuron.2018.09.009
- By Europe PMC's record: Neural Coding of Leg Proprioception in Drosophila. *Neuron*, 2018. Open access: no.
- Directory: paper/
    - `PMC6481666.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC6481666.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 1, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 8 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "Contact for reagents and resource sharingFurther information and requests for resources and reagents should be directed to and will be fulfilled by the Lead Contact John Tuthill (tuthill@uw.edu)."

### Still wanted

- the supplementary files (4 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2018.09.009): the text is in
