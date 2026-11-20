---
kind: source
key: molina-obando-2019
title: "ON selectivity in the Drosophila visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition"
authors: Molina-Obando S, Vargas-Fique JF, Henning M, Gür B, Schladt TM, Akhtar J, Berger TK, Silies M
year: 2019
journal: eLife 8:e49373
doi: 10.7554/eLife.49373
stage: partial
text: paper/PMC6845231.md
conditions: Adult female Drosophila melanogaster, 2 to 5 days old (8 to 10 days for the cell-type-specific GluClα experiments), imaging at room temperature (20 °C); head-fixed in vivo two-photon calcium imaging (GCaMP6f) and glutamate imaging (iGluSnFR) in visual neurons Mi1, Tm3, L1 and T4/T5 under full-field light flashes and moving edges, with picrotoxin or MPEP bath-applied, or with GluClα or Rdl mutated; GluClα currents recorded in Xenopus oocytes (22 to 25 °C).
read: 2026-11-20, for the model's footing; the whole text (Abstract, Introduction, Results, Discussion, Materials and methods and the figure legends) from the publisher's XML. The supplementary files were not read.
---
Calcium and glutamate imaging in the optic lobe of the fly with drugs that block chloride channels (picrotoxin) or metabotropic glutamate receptors (MPEP), with picrotoxin-insensitive alleles of the GABA receptor Rdl and the glutamate-gated chloride channel GluClα, and with GluClα knocked out or knocked down in all neurons or only in Mi1 or Tm3. The question is how the sign of the light response is inverted between the glutamatergic lamina neuron L1 and its targets. It bears on the model's footing through the sign of glutamate, the receptor that makes it inhibitory, and the lack of a single transmitter that sets the sign.

## Conditions

- Animal: *Drosophila melanogaster*, females. Imaging flies 2 to 5 days old; 8 to 10 days old for the cell-type-specific GluClα disruption. Immunostaining on females 3 to 5 days after eclosion. Strains are in the key resources table of the article.
- Raised at 25 °C, 55% humidity, 12:12 hr light:dark. Imaging "at room temperature (20°C)".
- Preparation: ice-anaesthetised, glued to a holder, cuticle at the back of the head removed, perfused with carboxygenated saline (103 mM NaCl, 3 mM KCl, 1.5 mM CaCl2, 4 mM MgCl2, pH near 7.3). Two-photon imaging at 920 nm, about 10 to 15 frames a second.
- Signals are fluorescence changes (ΔF/F0) of GCaMP6f (calcium) or iGluSnFR (extracellular glutamate), not membrane voltage. No electrophysiology in the fly.
- Stimuli: 5 s full-field ON and OFF flashes (about 7 trials) and moving ON and OFF edges at 20°/s in eight directions. Screen 8 cm by 8 cm.
- Drugs bath applied, 10 min to penetrate. Picrotoxin (PTX) at 1, 2.5, 5, 25, 50 and 100 µM; MPEP at 100 µM.
- Numbers of animals are given in the legends as number of flies and, in brackets, number of cells; typically 4 to 10 flies a condition.
- A step response is the peak ΔF/F0 in the stimulus epoch minus the mean of the 500 ms before it; a plateau response is the mean of the last 500 ms minus the same baseline; an integrated response is the sum over the 5 s of the ON epoch.
- Oocyte recordings: *Xenopus laevis* oocytes with GluClα (isoform O) or GluClα S278T, two-electrode voltage clamp at −70 mV, 22 to 25 °C, glutamate for 20 s.
- Not a model of the brain. Nothing here measures resting potential, spike rate or time constants of a neuron.
- GluClα FlpStop null flies "eclosed but showed locomotor deficits"; larvae "failed to crawl out of the food" and adults were obtained after saving pupae.

## Claims

- In the medulla layers M1 and M5, the dendrites of Mi1 and Tm3 see glutamate rise when the light goes off and fall when it comes on. ^c01
    - kind:: observation
    - where:: Results, "ON pathway medulla neurons receive graded, glutamatergic input"; Figure 1C, D
    - quote:: "both Mi1 and Tm3 neurons showed an increase in iGluSnFR signal in response to light OFF and a decrease in iGluSnFR signal in response to light ON"
    - about:: [[glutamate]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Extracellular glutamate by iGluSnFR on the dendrites, in response to 5 s full-field flashes.
- The glutamate signal on Mi1 and Tm3 dendrites in M1 and M5 has the same polarity as the calcium signal in the L1 axon terminals and the opposite polarity to the calcium signal in Mi1 and Tm3 in the same layers. ^c02
    - kind:: observation
    - where:: Results, "ON pathway medulla neurons receive graded, glutamatergic input"; Figure 1B to D
    - quote:: "These signals were of the same polarity as intracellular calcium signals recorded within the presynaptic L1 axon terminals, and of the opposite polarity to calcium signals in the same layers of Mi1 and Tm3"
    - about:: [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Calcium in L1 falls on light ON and rises on OFF; in Mi1 and Tm3 it rises on ON. This is the sign inversion between L1 and its targets that the article sets out to explain.
- In the proximal medulla (layer M9/10) the glutamate signals on Mi1 and Tm3 are weak and rise to both light ON and OFF. ^c03
    - kind:: observation
    - where:: Results, "ON pathway medulla neurons receive graded, glutamatergic input"; Figure 1C, D
    - quote:: "In the proximal medulla (layer M9/10), Mi1 and Tm3 neurons showed weak iGluSnFR signals that increased in response to both light ON and OFF"
    - about:: [[glutamate]]
- The glutamate input to Mi1 and Tm3 carries both ON and OFF information, which the authors take to fit a graded signal from L1. ^c04
    - kind:: interpretation
    - where:: Results, "ON pathway medulla neurons receive graded, glutamatergic input"
    - quote:: "which is in line with graded inputs coming from the L1 input to the ON pathway"
    - about:: [[graded transmission]], [[glutamate]]
    - note:: Inferred from extracellular glutamate imaging; L1's voltage was not recorded in this article.
- Blocking metabotropic glutamate receptors with MPEP does not reduce the light responses of Mi1. ^c05
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2—figure supplement 1A, B
    - quote:: "a selective blocker of metabotropic glutamate receptors, to the same flies did not reduce the responses to visual light flashes in Mi1 neurons"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - conditions:: MPEP 100 µM, same cells imaged before and after
- Blocking metabotropic glutamate receptors with MPEP does not affect the light responses of Tm3. ^c06
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2—figure supplement 1C, D
    - quote:: "Similar to Mi1, Tm3 responses were not affected by MPEP application"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Picrotoxin at 100 µM abolishes all visual responses of Mi1. ^c07
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2A, B
    - quote:: "Upon bath application of 100 μM PTX, visual responses were completely abolished in Mi1 neurons"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - note:: Picrotoxin blocks both GABA-A receptors and glutamate-gated chloride channels; see [[Molina-Obando 2019#^c24]].
- Picrotoxin at 2.5 µM, a concentration used to block GABA-A receptors, also abolishes the ON responses of Mi1. ^c08
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2A, B
    - quote:: "when we tested the effect of low concentrations (2.5 μM) of PTX, ON responses were also lost in Mi1"
    - quote:: "observed a loss of visual responses at concentrations ranging from 2.5 μM to 100 μM PTX in Mi1"
    - about:: [[glutamate receptors]], [[GABA]], [[sign of transmission]]
- In Tm3 all ON responses are eliminated by 100 µM picrotoxin and strongly reduced at low concentrations. ^c09
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2C, D
    - quote:: "we again found all ON responses to be eliminated in 100 μM PTX and strongly reduced at low concentrations of PTX"
    - about:: [[glutamate receptors]], [[GABA]], [[sign of transmission]]
- At the highest picrotoxin concentrations the dendritic regions of Mi1 and Tm3 show a small fall in calcium in response to light. ^c10
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2—figure supplement 2A to D
    - quote:: "Dendritic Mi1 and Tm3 regions even showed a small decrease in calcium in response to light at the highest PTX concentrations"
    - about:: [[sign of transmission]]
- L1 still responds to visual stimuli at the highest picrotoxin concentrations used, and the glutamate signal on Mi1 and Tm3 dendrites is largely unchanged or slightly increased, at concentrations at which all calcium responses of Mi1 and Tm3 are abolished. ^c11
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2G, H; Figure 2—figure supplement 3
    - quote:: "the L1 input still responded to visual stimuli even at the highest PTX concentrations used"
    - quote:: "the iGluSnFR signal on the dendrites of Mi1 or Tm3 were largely unaltered, or even slightly increased at concentrations at which all Mi1 and Tm3 calcium responses were abolished"
    - about:: [[glutamate]], [[glutamate receptors]], [[sign of transmission]]
    - note:: The release of glutamate by L1 is intact; what is lost is the response of the receiving cell.
- In T4/T5 axon terminals, 2.5 µM picrotoxin turns a nearly absent response to full-field flashes into an increase in calcium to both light ON and OFF. ^c12
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2E, F
    - quote:: "Upon bath application of 2.5 μM PTX, these flash responses were disinhibited, and T4/T5 neurons responded with an increase in calcium signal to both light ON and OFF"
    - about:: [[GABA]], [[sign of transmission]]
    - note:: The authors say the weak response before the drug is "due to surround inhibition". The result is release from inhibition in a target of Mi1 and Tm3.
- In T4/T5, raising picrotoxin from 2.5 to 100 µM in the same fly abolishes all ON responses and leaves the OFF responses unchanged. ^c13
    - kind:: observation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"; Figure 2E, F
    - quote:: "After increasing the concentration of PTX to 100 μM within the same fly, all ON responses were abolished"
    - quote:: "OFF responses were unaffected relative to the 2.5 μM phenotype"
    - about:: [[glutamate receptors]], [[sign of transmission]]
- T4/T5 still show ON responses at 2.5 µM picrotoxin when the responses of their main inputs Mi1 and Tm3 are gone, which the authors take to mean other neurons and a lack of local inhibition contribute to T4 responses. ^c14
    - kind:: interpretation
    - where:: Results, "ON responses are lost at PTX concentrations affecting GABAAR s and GluCls"
    - quote:: "T4/T5 neurons still show flash responses under conditions in which all responses of their predominant Mi1 and Tm3 inputs are abolished"
    - about:: [[synapse count]], [[sign of transmission]]
    - note:: A target cell's response is not set by its largest input alone. See the lead on Takemura et al. 2017.
- The only glutamate-gated chloride channel in the fly genome is encoded by the gene GluClα. ^c15
    - kind:: anatomy
    - where:: Results, "Glutamate- and GABA-gated chloride channels are broadly expressed in the visual system"
    - quote:: "The only glutamate-gated chloride channel in the fly genome is encoded by the"
    - about:: [[glutamate receptors]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- A GFP-tagged GluClα protein is widely expressed in the visual system, in the lamina, medulla, lobula and lobula plate, and more strongly in some proximal medulla layers. ^c16
    - kind:: anatomy
    - where:: Results, "Glutamate- and GABA-gated chloride channels are broadly expressed in the visual system"; Figure 3A
    - quote:: "was found to be widely expressed in the visual system, including the lamina, medulla, lobula and lobula plate"
    - quote:: "Expression was stronger in some proximal medulla layers"
    - about:: [[glutamate receptors]]
- GluClα mRNA is strongly expressed in all the major ON-pathway medulla neurons Mi1, Tm3, Mi4 and Mi9, and also in the OFF-pathway neurons Tm1, Tm2, Tm4 and Tm9, more weakly in Tm9. ^c17
    - kind:: anatomy
    - where:: Results, "Glutamate- and GABA-gated chloride channels are broadly expressed in the visual system"; Figure 3B and its supplement
    - quote:: "mRNA was strongly expressed in all major ON pathway medulla neurons: Mi1, Tm3, Mi4, and Mi9"
    - quote:: "was also expressed in OFF pathway neurons (Tm1, Tm2, Tm4, and Tm9), albeit weaker in Tm9"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Bulk RNA sequencing of sorted cell types (Davis 2018; Konstantinides 2018), read as transcripts per million. Expression of the channel does not say that every cell of the type inhibits in response to glutamate.
- The metabotropic glutamate receptor mGluR is not expressed in all ON-pathway medulla neurons. ^c18
    - kind:: anatomy
    - where:: Results, "Glutamate- and GABA-gated chloride channels are broadly expressed in the visual system"; Figure 3B
    - quote:: "The metabotropic glutamate receptor mGluR did not show expression in all ON pathway medulla neurons"
    - about:: [[glutamate receptors]]
- Of the three GABA-A receptor genes, Rdl is strongly expressed in all major ON and OFF medulla interneurons, Lcch3 only weakly, and Grd is not detectable. ^c19
    - kind:: anatomy
    - where:: Results, "Glutamate- and GABA-gated chloride channels are broadly expressed in the visual system"; Figure 3B
    - quote:: "mRNA was not detectable in medulla neurons and"
    - quote:: "was strongly expressed in all major ON and OFF pathway medulla interneurons"
    - about:: [[GABA]], [[sign of transmission]]
- With a picrotoxin-insensitive Rdl allele as the only GABA-A subunit, the Mi1 response to light ON is partially rescued at 2.5 µM picrotoxin, and the sustained part of the response is present. ^c20
    - kind:: observation
    - where:: Results, "A PTX-insensitive GABAAR allele partially rescues ON responses"; Figure 4A to C
    - quote:: "Mi1 responses were partially rescued and the sustained component of the response was present"
    - about:: [[GABA]], [[sign of transmission]], [[synaptic time constant]]
    - note:: The peak rescue was significant only in layer M1; the integrated and plateau responses were also rescued in other layers.
- The same picrotoxin-insensitive Rdl allele partially rescues Tm3 ON responses at 2.5 µM picrotoxin, most strongly in layer M1. ^c21
    - kind:: observation
    - where:: Results, "A PTX-insensitive GABAAR allele partially rescues ON responses"; Figure 4D to F
    - quote:: "This response was partially rescued by the presence of the PTX insensitive"
    - quote:: "This effect was again strongest in layer M1"
    - about:: [[GABA]], [[sign of transmission]]
- The Rdl rescue is only partial, which the authors take to mean picrotoxin also acts on GluClα at 2.5 µM, and that responses of Mi1 and Tm3 are mediated at least in part by the GABA-A receptor Rdl. ^c22
    - kind:: interpretation
    - where:: Results, "A PTX-insensitive GABAAR allele partially rescues ON responses"
    - quote:: "our findings argue that responses in medulla neurons Mi1 and Tm3 are indeed mediated at least in part by the GABA"
    - about:: [[GABA]], [[glutamate receptors]], [[sign of transmission]]
- L1 expresses high levels of genes for glutamate synthesis and no GABA-synthesis enzymes, and shows no anti-GABA signal in its terminals or cell bodies, while C2 and C3 are GABA positive. ^c23
    - kind:: anatomy
    - where:: Results, "A PTX-insensitive GABAAR allele partially rescues ON responses"; Figure 4—figure supplement 2
    - quote:: "L1 expresses high levels of genes involved in glutamate synthesis and does not express any GABA synthesis enzymes"
    - quote:: "GABA immunostaining is not visible in the terminals or cell bodies of L1 neurons, but can be seen in C2/C3 neurons"
    - about:: [[glutamate]], [[GABA]], [[cotransmission]]
    - note:: The article adds that the vesicular GABA transporter dVGAT is highly expressed in all neurons and could be non-specific, and that L1 does not express the plasma-membrane GABA transporter Gat.
- There is no evidence that L1 releases GABA together with glutamate. ^c24
    - kind:: interpretation
    - where:: Results, "A PTX-insensitive GABAAR allele partially rescues ON responses"
    - quote:: "Thus, there is no evidence for L1 co-releasing GABA in addition to glutamate."
    - about:: [[cotransmission]], [[GABA]], [[glutamate]]
    - supports:: [[Molina-Obando 2019#^c23]]
    - note:: Absence of evidence by RNA sequencing and antibody staining, not a test of release.
- The Mi1 and Tm3 responses to light ON do not arise through the connection from L1 alone, but a GABAergic synapse involving Rdl is likely involved upstream of Mi1 and Tm3. ^c25
    - kind:: interpretation
    - where:: Results, "A PTX-insensitive GABAAR allele partially rescues ON responses"; Figure 4G
    - quote:: "do not arise solely through a monosynaptic connection with the L1 inputs as previously thought"
    - quote:: "a GABAergic synapse involving Rdl is likely involved in circuitry upstream of Mi1 and Tm3"
    - about:: [[sign of transmission]], [[GABA]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: What sets the sign of the response of a cell is here not the transmitter of its largest input alone.
- In oocytes, wild-type GluClα gives fast activating, rapidly inactivating glutamate-induced currents that are sensitive to picrotoxin. ^c26
    - kind:: measurement
    - where:: Results, "A PTX-insensitive GluClα partially rescues ON responses"; Figure 5C, E
    - quote:: "revealed fast activating and rapidly inactivating glutamate-induced currents"
    - quote:: "This current was sensitive to PTX (Figure 5C,E)."
    - about:: [[glutamate receptors]], [[synaptic time constant]]
    - conditions:: Xenopus oocytes, two-electrode voltage clamp at −70 mV, 22 to 25 °C, glutamate for 20 s
    - note:: No time constant is given in the text. Heterologous expression, not a fly neuron.
- The GluClα S278T mutant gives glutamate-induced currents in oocytes that are less inactivating than wild type and not sensitive to picrotoxin. ^c27
    - kind:: measurement
    - where:: Results, "A PTX-insensitive GluClα partially rescues ON responses"; Figure 5D, E
    - quote:: "led to glutamate-induced currents that were less inactivating compared to wild-type"
    - quote:: "the glutamate-induced currents in the"
    - about:: [[glutamate receptors]], [[synaptic time constant]]
    - note:: The second quote is cut short by markup in the transcription; the sentence goes on "mutant were insensitive to PTX (Figure 5D,E)".
- With picrotoxin-insensitive GluClα as the only GluClα, the step response of Mi1 to light ON at 2.5 µM picrotoxin is partially rescued, specifically the step response, in all medulla layers. ^c28
    - kind:: observation
    - where:: Results, "A PTX-insensitive GluClα partially rescues ON responses"; Figure 6A to C; Figure 6—figure supplement 1A to C
    - quote:: "the ON responses were partially rescued. The rescue was specifically prominent for the step response"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- With picrotoxin-insensitive GluClα, the ON response of Tm3 is also partially rescued at 2.5 µM picrotoxin. ^c29
    - kind:: observation
    - where:: Results, "A PTX-insensitive GluClα partially rescues ON responses"; Figure 6D to F
    - quote:: "also partially mediates ON responses in Tm3"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- In vivo, GluClα is blocked by picrotoxin at lower concentrations than previously thought, so that no concentration blocks Rdl alone. ^c30
    - kind:: interpretation
    - where:: Discussion, "ON selectivity is mediated by both glutamatergic and GABAergic inhibition"; Results
    - quote:: "is already blocked by PTX at lower concentrations than previously thought"
    - quote:: "arguing that there is no specific concentrations to only block Rdl"
    - about:: [[glutamate receptors]], [[GABA]]
    - note:: Bears on how to read any picrotoxin experiment as a test of GABA alone.
- At 100 µM picrotoxin the picrotoxin-insensitive GluClα does not rescue ON responses of Mi1 or Tm3, but does rescue T4/T5 ON responses to full-field flashes. ^c31
    - kind:: observation
    - where:: Results, "A PTX-insensitive GluClα partially rescues ON responses"; Figure 6G to I; Figure 6—figure supplement 1G to L
    - quote:: "allele did not rescue ON responses in either Mi1 or Tm3"
    - quote:: "ON responses to full-field light flashes in 100 μM PTX were rescued"
    - about:: [[glutamate receptors]], [[sign of transmission]]
- The authors conclude that glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl together mediate ON responses, and that GluClα is likely the receptor on all neurons postsynaptic to L1. ^c32
    - kind:: interpretation
    - where:: Abstract; Results, "A PTX-insensitive GluClα partially rescues ON responses"
    - quote:: "A pharmacogenetics approach demonstrates that both glutamatergic inhibition through GluClα and GABAergic inhibition through Rdl mediate ON responses."
    - quote:: "is likely to be the receptor on all neurons postsynaptic to L1"
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]], [[GABA]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The evidence is pharmacogenetic and by calcium imaging; no voltage or current was recorded from Mi1 or Tm3.
- Removing GluClα from Mi1 alone by inverting a FlpStop exon leaves the Mi1 ON response present and not different from controls. ^c33
    - kind:: observation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"; Figure 7B, C
    - quote:: "visual responses to ON flashes were still present in Mi1 neurons and did not differ from controls"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Knocking down GluClα by RNAi in Mi1 or in Tm3 alone leaves the ON responses present and not significantly different from controls. ^c34
    - kind:: observation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"; Figure 7E, F
    - quote:: "ON responses were again not abolished and did not differ significantly from controls"
    - quote:: "mRNA to 16.4 ± 7.4% of controls"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - note:: The second quote is the pan-neuronal knockdown with the same RNAi line, checked by qRT-PCR; the knockdown in Mi1 or Tm3 alone was not measured that way.
- A GluClα FlpStop null mutant has 3.7 ± 0.6% of wild-type GluClα mRNA, and heterozygotes about half (40.1 ± 2.2%), the same as a deficiency (40.2 ± 8.2%). ^c35
    - kind:: measurement
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"; Figure 7G
    - quote:: "transcription was fully disrupted in"
    - quote:: "(3.7 ± 0.6% mRNA compared to wild type, Figure 7G)"
    - about:: [[glutamate receptors]]
    - note:: A check on the mutant, not a result about the fly's physiology.
- In a full GluClα null, Mi1 and Tm3 light responses are dramatically affected: no increase in calcium is detectable and responses are largely absent in all layers. ^c36
    - kind:: observation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"; Figure 7H, I
    - quote:: "Mi1 and Tm3 responses were both dramatically affected in full"
    - quote:: "light responses were largely absent in all layers"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- In the GluClα null Mi1 shows a small, transient fall in calcium on light ON, which the authors suggest could come from excitatory glutamate receptors or from OFF-pathway inputs. ^c37
    - kind:: interpretation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"; Figure 7H
    - quote:: "Mi1 even showed a small and transient decrease in calcium signal in response to light ON, which could potentially be attributed to the additional presence of excitatory glutamate receptors or reveal inputs from the OFF pathway"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: A suggestion, not tested. Names no receptor.
- GluClα null flies eclose but have locomotor deficits. ^c38
    - kind:: observation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"
    - quote:: "mutant flies eclosed but showed locomotor deficits"
    - about:: [[glutamate receptors]], [[spontaneous behaviour]]
    - note:: Not described further.
- In the GluClα null all T4/T5 responses to moving ON edges are abolished in every direction, while responses to OFF edges remain, with amplitude and direction selectivity unchanged. ^c39
    - kind:: observation
    - where:: Results, "GluClα mediates all ON but not OFF responses in direction-selective cells"; Figure 8A to D
    - quote:: "Responses to ON edges were completely abolished for motion in all directions"
    - quote:: "T4/T5 neurons still responded to OFF edges moving in different directions"
    - quote:: "Both response amplitude and direction selectivity of the OFF response were unaffected in"
    - about:: [[glutamate receptors]], [[sign of transmission]]
- In the GluClα null T4/T5 axon terminals show a fall in calcium to the ON flash, and T4 dendrites a fall on ON and a rise during OFF. ^c40
    - kind:: observation
    - where:: Results, "GluClα mediates all ON but not OFF responses in direction-selective cells"; Figure 8E to H
    - quote:: "the calcium signal even decreased, indicating inhibition"
    - quote:: "T4 dendrites also show a negative calcium signal in response to ON"
    - quote:: "there was an increase in calcium signal during OFF in T4 dendrites"
    - about:: [[sign of transmission]], [[glutamate receptors]], [[tonic inhibition]]
    - note:: Inhibition shown to be revealed when the excitation from Mi1 and Tm3 is lost.
- The authors take the fall in T4 calcium in the GluClα null to be GABAergic inhibition onto T4 dendrites, masked in the intact fly. ^c41
    - kind:: interpretation
    - where:: Results; Discussion, "GluClα mutants reveal GABAergic inhibition onto T4 dendrites"
    - quote:: "revealing that this inhibition is present in T4 neurons but masked in the presence of"
    - quote:: "Since glutamatergic inhibition via GluClα was disrupted in this experimental context, our data suggests that this is due to GABAergic inhibition."
    - about:: [[GABA]], [[sign of transmission]], [[tonic inhibition]]
    - note:: The article also gives, as an alternative, a lack of excitatory input in the mutant.
- ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses. ^c42
    - kind:: interpretation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"
    - quote:: "Taken together, these results demonstrate that ON selectivity is a multisynaptic computation that is robust to perturbations at individual synapses."
    - about:: [[sign of transmission]], [[glutamate receptors]], [[synapse count]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Against a rule in which the sign of a cell's response follows the transmitter of its largest input: the response of Mi1 or Tm3 survives loss of GluClα in the cell itself and is lost only when it is lost in the whole visual system.
- Mi1 and Tm3 ON responses are lost whenever GluClα is disrupted in the whole visual system and kept when it is disrupted in one cell type. ^c43
    - kind:: interpretation
    - where:: Results, "The sign inversion in the ON pathway is a multisynaptic computation that depends on GluClα"
    - quote:: "Thus, normal ON responses are lost whenever"
    - quote:: "function is disrupted in the entire visual system, but not when it is disrupted in a cell-type-specific manner"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - note:: The quotes are separated by a markup break in the transcription (the gene name in italics).
- GluClα rescues mainly the peak part of the ON response and Rdl mainly the plateau, which the authors relate to GluClα desensitising fast while GABA receptors stay open as long as transmitter is present. ^c44
    - kind:: interpretation
    - where:: Discussion, "ON selectivity is mediated by both glutamatergic and GABAergic inhibition"
    - quote:: "predominantly rescued the peak response in all medulla layers"
    - quote:: "mainly rescued the plateau response"
    - quote:: "GluClα is fast desensitizing"
    - about:: [[synaptic time constant]], [[glutamate receptors]], [[GABA]]
    - note:: The statement about GABA receptors is attributed in the article to Ffrench-Constant 1993 and not shown here; see Leads.
- Both GluClα and Rdl are ionotropic ligand-gated chloride channels, and the authors argue ionotropic inhibition suits fast processing in insects. ^c45
    - kind:: interpretation
    - where:: Discussion, "Evolutionary advantages of glutamatergic ionotropic inhibition"
    - quote:: "Both GluClα and Rdl are ionotropic ligand-gated receptors."
    - about:: [[glutamate receptors]], [[synaptic time constant]]
    - note:: The time scales the authors give for ionotropic and metabotropic receptors are from other sources; see Leads.

## Leads

What the article reports of other sources, to be read there and not cited from here.

- Takemura et al. 2011 and Davis et al. 2018: that L1 is glutamatergic and L2 and L3 cholinergic ("Previous work suggested that the L1 input to the ON pathway is glutamatergic, whereas L2 and L3 ... are cholinergic").
- Clark et al. 2011; Laughlin 1989; Silies et al. 2013; Uusitalo et al. 1995: that lamina neurons receiving photoreceptor input depolarize to the offset of light and hyperpolarize to its onset; Behnia et al. 2014: Mi1 and Tm3 depolarize to ON (voltage), and most OFF-pathway medulla neurons keep the polarity.
- Takemura et al. 2013: that L1 makes the most synapses with Mi1 and Tm3, and also with L5 and the GABAergic C2 and C3; connectomics reading of parallel pathways.
- Takemura et al. 2017: Mi4 and Mi9 added to the ON pathway; Meier and Borst 2019: Mi4, C3, CT1 and TmY15 are GABAergic and give direct input to T4.
- Cully et al. 1996; Etter et al. 1999; Liu and Wilson 2013: picrotoxin blocks glutamate-gated chloride channels at high concentration; Takeuchi and Takeuchi 1969; Wilson and Laurent 2005; Fisher et al. 2015b: at 1 to 5 µM it blocks GABA-A receptors.
- Liu and Wilson 2013 (olfactory system): glutamate-gated chloride channels mediate glutamatergic inhibition there. Not read here; for the sign of glutamate it should be read.
- Ffrench-Constant et al. 1993: the Rdl MDRR allele is insensitive to picrotoxin; GABA receptors stay open as long as transmitter is present.
- Barbara et al. 2005: inhibitory glutamate currents recorded in vivo in honeybees, fast desensitizing like GluClα.
- Ludmerer et al. 2002: heteropentameric channels of Rdl and GluClα subunits suggested biochemically.
- Betz 1990; Shiells 1994: ionotropic receptors act in under a millisecond, metabotropic ones in milliseconds to minutes.
- Gruntman et al. 2018: electrophysiological recordings showing inhibition in T4 when the trailing edge is stimulated.
- Chalasani et al. 2007 (C. elegans): glutamate-gated chloride channels mediate the ON response; Masu et al. 1995 and Koike et al. 2010 (mammalian retina): mGluR6 inverts the sign on ON bipolar cells.
- Supplementary files in `data/supplementary/` (source data tables per figure, and a code file) were not read.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.7554/eLife.49373
- By Europe PMC's record: ON selectivity in the <i>Drosophila</i> visual system is a multisynaptic process involving both glutamatergic and GABAergic inhibition. *eLife*, 2019. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC6845231.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC6845231.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures set inside another figure, set after it: 7
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `elife-49373-v2.pdf`: the journal's PDF, from https://cdn.elifesciences.org/articles/49373/elife-49373-v2.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 45 files, 2.7 MB. 32 are images (the article's figures among them).
- The other files: `elife-49373-code1.pdf`, `elife-49373-fig2-data1.docx`, `elife-49373-fig2-figsupp1-data1.docx`, `elife-49373-fig2-figsupp2-data1.docx`, `elife-49373-fig2-figsupp3-data1.docx`, `elife-49373-fig4-data1.docx`, `elife-49373-fig4-figsupp1-data1.docx`, `elife-49373-fig5-data1.docx`, `elife-49373-fig6-data1.docx`, `elife-49373-fig6-figsupp1-data1.docx`, `elife-49373-fig7-data1.docx`, `elife-49373-fig8-data1.docx`, `elife-49373-transrepform.pdf`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityAll data generated or analyzed during this study are included in the manuscript and supporting files.The following previously published datasets were used:KonstantinidesNKapuralinKFadilCBarbozaLSatijaRDesplanC2018RNA sequencing of Drosophila melanogaster optic lobe cell types.NCBI Gene Expression OmnibusGSE10377210.1016/j.cell.2018.05.021PMC608216829909983DavisFPNernAPicardSReiserMBRubinGMEddySRHenryGL2019A genetic, genomic, and computational resource for exploring neural circuit functionNCBI Gene Expression OmnibusGSE11696910.7554/eLife.50901PMC703497931939737"
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE103772: named in the statement; not fetched.
- https://www.ncbi.nlm.nih.gov/geo/query/acc.cgi?acc=GSE116969: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/elife-49373-code1.pdf` → `elife-49373-code1.md` beside it: 127,608 characters from 72 pages; 370 places to settle against the page.
- `data/supplementary/elife-49373-fig2-data1.docx` → `elife-49373-fig2-data1.md` beside it: 6,689 characters.
- `data/supplementary/elife-49373-fig2-figsupp1-data1.docx` → `elife-49373-fig2-figsupp1-data1.md` beside it: 719 characters.
- `data/supplementary/elife-49373-fig2-figsupp2-data1.docx` → `elife-49373-fig2-figsupp2-data1.md` beside it: 1,552 characters.
- `data/supplementary/elife-49373-fig2-figsupp3-data1.docx` → `elife-49373-fig2-figsupp3-data1.md` beside it: 3,321 characters.
- `data/supplementary/elife-49373-fig4-data1.docx` → `elife-49373-fig4-data1.md` beside it: 2,034 characters.
- `data/supplementary/elife-49373-fig4-figsupp1-data1.docx` → `elife-49373-fig4-figsupp1-data1.md` beside it: 4,335 characters.
- `data/supplementary/elife-49373-fig5-data1.docx` → `elife-49373-fig5-data1.md` beside it: 595 characters.
- `data/supplementary/elife-49373-fig6-data1.docx` → `elife-49373-fig6-data1.md` beside it: 3,439 characters.
- `data/supplementary/elife-49373-fig6-figsupp1-data1.docx` → `elife-49373-fig6-figsupp1-data1.md` beside it: 6,039 characters.
- `data/supplementary/elife-49373-fig7-data1.docx` → `elife-49373-fig7-data1.md` beside it: 2,301 characters.
- `data/supplementary/elife-49373-fig8-data1.docx` → `elife-49373-fig8-data1.md` beside it: 3,662 characters.
- `data/supplementary/elife-49373-transrepform.pdf` → `elife-49373-transrepform.md` beside it: 6,663 characters from 3 pages.
