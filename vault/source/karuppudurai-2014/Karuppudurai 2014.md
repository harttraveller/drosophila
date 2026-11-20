---
kind: source
key: karuppudurai-2014
title: "A hard-wired glutamatergic circuit pools and relays UV signals to mediate spectral preference in Drosophila"
authors: Karuppudurai T, Lin TY, Ting CY, Pursley R, Melnattur KV, Diao F, White BH, Macpherson LJ, Gallio M, Pohida T, Lee CH
year: 2014
journal: Neuron
doi: 10.1016/j.neuron.2013.12.010
stage: partial
text: paper/PMC3920195.md
conditions: Adult Drosophila melanogaster, sex, age and temperature of the tests not stated (stocks kept at 23 to 25 °C). Cell-type identity and transmitter by GRASP, immunostaining and single-cell RT-PCR of isolated cells; function by tetanus toxin, shibire-ts and RNAi in a T-maze phototaxis assay. No electrophysiology.
read: 2026-11-20, for the model's footing; the whole text (Results, Discussion, Experimental Procedures and the figure legends); from the publisher's XML
---
Single Dm8 and Tm5c neurons of the medulla were studied with a single-cell GRASP method, single-cell transcript profiling and cell-type-specific knockdown, with the flies' phototactic preference for UV over green light as the readout. The article asks which transmitter and which receptor carry the signal from the R7 photoreceptors through Dm8 to Tm5c. Nothing is recorded from a neuron: the sign of each connection is inferred from which transporters and receptors a cell expresses.

## Conditions

- Animal: *Drosophila melanogaster*; sex and age not stated. Stocks kept on standard medium at 23 to 25 °C. The temperature-sensitive *shibire* test was done at 22 °C (permissive) and 33 °C (non-permissive).
- Preparation: fixed, immunostained adult brains for GRASP and staining; single GFP-labelled cells picked by hand from dissociated adult medulla for RT-PCR and real-time PCR; intact flies in a T-maze for behaviour.
- Measure of function: relative attractiveness of UV over green light, from the UV/green intensity ratio at which equal numbers of flies choose each. Behaviour is an indirect readout of synaptic function.
- Numbers of animals: not stated in the text; the supplementary figures and table are not given.
- A limit of the method, in the authors' words, is that signs are not measured: electrophysiology is named as what is still needed.

## Claims

- Single Dm8 neurons form clustered synaptic puncta with Tm5c in the centre of the Dm8 dendritic field, and only sparse puncta in the periphery. ^c01
    - kind:: observation
    - where:: Results, "Dm8 Provides Input for Tm5c in the Center of its Dendritic Field"; Figure 4D
    - quote:: "we observed clustered GRASP/Brp puncta at the center of the Dm8 dendritic field but only sparse puncta in the periphery"
    - about:: [[synapse count]]
    - note:: Puncta are fluorescence from a reconstituted split-GFP and an active-zone marker, not counted synapses; no number is given.
- The Dm8 dendritic field spans about 16 medulla columns, while the region with clustered synaptic puncta covers about one column. ^c02
    - kind:: measurement
    - where:: Results, "Dm8 Provides Input for Tm5c in the Center of its Dendritic Field"; Figures 4D′ and 4D″
    - quote:: "The dendritic field of Dm8 spans approximately 16 medulla columns but the area with clustered GRASP/Brp puncta corresponds to approximately one medulla column"
    - about:: [[synapse count]]
    - note:: The legend of Figure 4 gives "about 14 medulla columns" for the single Dm8 shown there.
- Most GRASP puncta between a single Dm8 and Tm5c neurons coincide with the active-zone marker of Dm8, and some active-zone puncta have no GRASP signal. ^c03
    - kind:: observation
    - where:: Results, "Dm8 Provides Input for Tm5c in the Center of its Dendritic Field"; Figure 4D
    - quote:: "Most GRASP puncta co-localized with Brp::mCherry signals"
    - quote:: "There were however some Brp::mCherry puncta devoid of GRASP signals"
    - about:: [[synapse count]]
    - note:: The authors read the second as a sign that Dm8 has other partners that do not share its sites with Tm5c.
- Each Dm8 neuron has multiple synaptic contacts to one Tm5c neuron, or at most a few, in the centre of its dendritic field, and sparse contacts in the periphery. ^c04
    - kind:: interpretation
    - where:: Discussion, "Establishing the Neuronal Connectivity and Synaptic Mechanisms Underlying UV Preference by Single-cell GRASP and Transcript Profiling"
    - quote:: "each Dm8 neuron has multiple synaptic contacts to one (or, at most a few) Tm5c neuron in the center of its dendritic field but sparse synaptic contacts in the periphery"
    - about:: [[synapse count]]
    - note:: No number of contacts is given.
- A Dm8 neuron receives input from about 16 R7 photoreceptors, and a single Tm5c is present in most medulla columns and receives retinotopic input from R8. ^c05
    - kind:: interpretation
    - where:: Discussion, "A Hard-wired Pooling Circuit Is Superimposed on a Retinotopic Circuit to Mediate UV Preference"
    - quote:: "Each Dm8 amacrine neuron has a large dendritic field that receives ~16 R7 inputs"
    - quote:: "a single Tm5c is present in most, if not all, medulla columns and receives direct retinotopic inputs from R8s"
    - about:: [[synapse count]]
    - note:: The count of 16 is credited to an earlier electron-microscopy study (Gao 2008), not measured here.
- Pooling 16 R7 inputs into one Tm5c could raise UV sensitivity up to 16-fold at some cost in spatial resolution. ^c06
    - kind:: interpretation
    - where:: Discussion, "A Hard-wired Pooling Circuit Is Superimposed on a Retinotopic Circuit to Mediate UV Preference"
    - quote:: "By pooling 16 R7 inputs to a single Tm5c, Dm8 could increase UV sensitivity by up to 16-fold at some cost in spatial resolution."
    - about:: [[synapse count]]
    - note:: A suggestion; no response was measured.
- Of all the diagnostic genes for known transmitters, only the vesicular glutamate transporter transcript was detected in isolated Dm8 and Tm5c cells. ^c07
    - kind:: observation
    - where:: Results, "Glutamatergic Output of Dm8 and Tm5c Is Required for UV Preference"
    - quote:: "only the transcript of the vesicular glutamate transporter (*VGlut*) was detected in Dm8 and Tm5c"
    - about:: [[glutamate]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Dm8 and Tm5c cells carry about 5,800 and 6,100 copies of VGlut transcript per cell, close to the level of a ribosomal protein gene. ^c08
    - kind:: measurement
    - where:: Results, "Glutamatergic Output of Dm8 and Tm5c Is Required for UV Preference"; Figures S4B to S4E
    - quote:: "Dm8 and Tm5c expressed high levels of *VGlut* transcript (5,805 ± 1054 and 6,122 ± 1031 copies per cell, respectively), comparable to those of *Rp49*, a ribosomal protein"
    - about:: [[glutamate]]
    - note:: Real-time PCR on single isolated cells, in an unstated number of cells.
- Tm5a and Tm5b stain for choline acetyltransferase and not for VGlut. ^c09
    - kind:: observation
    - where:: Results, "Glutamatergic Output of Dm8 and Tm5c Is Required for UV Preference"; Figure S5
    - quote:: "both Tm5a and Tm5b express choline acetyltransferase (ChAT) but not VGlut, as assessed by immunohistochemistry"
    - about:: [[acetylcholine]], [[sign of transmission]]
- Dm8 and Tm5c are concluded to be glutamatergic, and Tm5a and Tm5b cholinergic, from the presence of the transporter or the synthetic enzyme. ^c10
    - kind:: interpretation
    - where:: Results, "Glutamatergic Output of Dm8 and Tm5c Is Required for UV Preference"
    - quote:: "Thus, Dm8 and Tm5c express *VGlut* and therefore are likely glutamatergic while Tm5a and Tm5b are likely cholinergic."
    - about:: [[glutamate]], [[acetylcholine]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Knocking down VGlut in Dm8 reduces the UV preference of flies, and knocking it down in Tm5c reduces it but does not abolish it. ^c11
    - kind:: observation
    - where:: Results, "Glutamatergic Output of Dm8 and Tm5c Is Required for UV Preference"; Figures 5C and 5D
    - quote:: "RNAi-mediated knockdown of *VGlut* in Dm8 neurons significantly reduced UV preference"
    - quote:: "RNAi-mediated knockdown of VGlut in Tm5c significantly reduced but did not completely abolish the UV preference seen in controls"
    - about:: [[glutamate]]
    - note:: Behaviour only. The knockdown cut VGlut transcript by about 60%, and weaker effects than tetanus toxin are put down to that.
- Tm5c expresses four kainate-type ionotropic glutamate receptor subunits: Clumsy, DKaiRIC, DKaiRID and CG11155. ^c12
    - kind:: observation
    - where:: Results, "Tm5c Expresses Kainate Receptors to Receive Excitatory Glutamate Input"; Figure 6A
    - quote:: "Single cell transcript profiling revealed that Tm5c expresses four Kainate iGluR subunits, *Clumsy, DKaiRIC, DKaiRID*, and *CG11155*"
    - about:: [[glutamate receptors]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
- Tm5c was found to express kainate-type receptors but not the glutamate-gated chloride channel GluClα or metabotropic receptors, and on that ground Tm5c is said to receive fast excitatory glutamate input from Dm8. ^c13
    - kind:: interpretation
    - where:: Results, "Tm5c Expresses Kainate Receptors to Receive Excitatory Glutamate Input"
    - quote:: "Insofar as Tm5c expressed Kainate-type iGluR but not GluClα or metabotropic receptors, we concluded that Tm5c receives fast excitatory glutamatergic inputs from Dm8."
    - about:: [[glutamate receptors]], [[sign of transmission]], [[glutamate]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: The sign is inferred from transcripts; no current or voltage was recorded. The article says further assembly and electrophysiological studies are needed to settle the subunit composition of the receptors.
- Of the four kainate subunits in Tm5c, knocking down Clumsy alone reduces the UV preference; knocking down any one of the other three does not. ^c14
    - kind:: observation
    - where:: Results, "Tm5c Expresses Kainate Receptors to Receive Excitatory Glutamate Input"; Figures 6B and S7A
    - quote:: "We found that knocking down *Clumsy*, but not the other three subunits, significantly reduced UV preference"
    - about:: [[glutamate receptors]]
    - note:: Behaviour only; the effect of the knockdown on the Dm8 to Tm5c synaptic current was not measured.
- Knocking down the other three subunits together reduces UV preference to about the level of the Clumsy knockdown, which is taken to show that those three are redundant with each other. ^c15
    - kind:: observation
    - where:: Results, "Tm5c Expresses Kainate Receptors to Receive Excitatory Glutamate Input"; Figures 6C and S7B
    - quote:: "simultaneous RNAi knockdown of these three iGluRs (*DKaiRIC, DKaiRID, and CG11155*) in Tm5c reduced UV preference"
    - about:: [[glutamate receptors]]
- Chloride ions are noted as a known modulator of kainate receptors, and the photoreceptor input to Tm5c acts through a chloride channel. ^c16
    - kind:: interpretation
    - where:: Discussion, "A Hard-wired Pooling Circuit Is Superimposed on a Retinotopic Circuit to Mediate UV Preference"
    - quote:: "Notably, chloride ions are a known modulator for kainate receptor"
    - about:: [[glutamate receptors]], [[sign of transmission]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]
    - note:: Raised as a possibility only; the article says that telling the possibilities apart must await single-unit recording or new genetic techniques.
- Tm5c expresses the histamine-gated chloride channel Ort. ^c17
    - kind:: observation
    - where:: Discussion, "Establishing the Neuronal Connectivity and Synaptic Mechanisms Underlying UV Preference by Single-cell GRASP and Transcript Profiling"; Results, "Tm5c Receives Direct R8 Input to Mediate Phototaxis toward Green Light"
    - quote:: "Tm5c expresses the histamine-gated chloride channel Ort"
    - about:: [[histamine]], [[sign of transmission]]
- A GRASP signal is found at R8 terminals on Tm5c, and none at R7 terminals. ^c18
    - kind:: observation
    - where:: Results, "Tm5c Receives Direct R8 Input to Mediate Phototaxis toward Green Light"; Figures 3B to 3C′
    - quote:: "Strong GRASP signal was observed at R8, but not R7, terminals, suggesting a functional synaptic connection between R8 and Tm5c"
    - about:: [[histamine]], [[synapse count]]
- Restoring Ort in Tm5c in ort mutant flies strengthens their preference for green light. ^c19
    - kind:: observation
    - where:: Results, "Tm5c Receives Direct R8 Input to Mediate Phototaxis toward Green Light"; Figures 3D and 3E
    - quote:: "We found that expressing HA-tagged Ort in Tm5c enhanced green preference, as compared with the corresponding *ort* mutants"
    - about:: [[histamine]], [[sign of transmission]]
    - note:: Behaviour in mutant backgrounds; taken as evidence that R8 input to Tm5c is functional.
- Tm5c is said to receive inhibitory histamine input directly from R8, and both the direct R8 path and the indirect R7, Dm8, Tm5c path are said to give sign-inverting signals to Tm5c. ^c20
    - kind:: interpretation
    - where:: Discussion, "A Hard-wired Pooling Circuit Is Superimposed on a Retinotopic Circuit to Mediate UV Preference"
    - quote:: "Tm5c neurons also receive inhibitory histaminergic inputs directly from R8 photoreceptors"
    - quote:: "pathways transduce sign-inverting signals to Tm5c"
    - about:: [[histamine]], [[sign of transmission]]
    - note:: The sign is taken from the receptor being a chloride channel; no recording.
- Dm8 receives inhibitory histamine input from about 16 R7 photoreceptors and gives excitatory glutamate input to one Tm5c neuron, or at most a few. ^c21
    - kind:: interpretation
    - where:: Figure 7 legend
    - quote:: "The amacrine neuron Dm8 receives inhibitory histaminergic inputs from approximately 16 R7 photoreceptors and provides excitatory glutamatergic inputs to one (or at most a few) Tm5c projection neurons."
    - about:: [[sign of transmission]], [[glutamate]], [[histamine]], [[synapse count]]
    - bears-on:: [[Q031 where glutamate excites|Q031]]

## Leads

- Gao SY, Takemura SY, Ting CY et al. The neural substrate of spectral preference in Drosophila. Neuron 60:328-342 (2008): the electron-microscopy count of about 16 R7 inputs to each Dm8, and Dm8 as required for UV preference.
- Takemura SY, Bharioke A, Lu Z et al. A visual motion detection circuit suggested by Drosophila connectomics. Nature 500:175-181 (2013): Tm5 neurons as postsynaptic to Dm8.
- Takemura SY, Lu Z, Meinertzhagen IA. Synaptic circuits of the Drosophila optic lobe: the input terminals to the medulla. J Comp Neurol 509:493-513 (2008): R8 presynaptic sites in medulla layers M1 to M3.
- Chaudhry C, Plested AJ, Schuck P, Mayer ML. Energetics of glutamate receptor ligand binding domain dimer assembly are modulated by allosteric ions. PNAS 106:12329-12334 (2009): chloride as a modulator of kainate receptors.
- Supplementary figures S1 to S7 and Table S1 (diagnostic transcripts, per-cell copy numbers, knockdown efficacy), not given.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.neuron.2013.12.010
- By Europe PMC's record: A hard-wired glutamatergic circuit pools and relays UV signals to mediate spectral preference in Drosophila. *Neuron*, 2014. Open access: no.
- Directory: paper/
    - `PMC3920195.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC3920195.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 1
        -     Figure 4
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2013.12.010): the text is in
