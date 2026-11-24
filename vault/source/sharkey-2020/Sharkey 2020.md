---
kind: source
key: sharkey-2020
title: "The spectral sensitivity of Drosophila photoreceptors"
authors: Sharkey CR, Blanco J, Leibowitz MM, Pinto-Benito D, Wardill TJ
year: 2020
journal: Scientific Reports
doi: 10.1038/s41598-020-74742-1
stage: partial
text: paper/PMC7588446.md
conditions: Drosophila melanogaster, sex not stated, 4 to 12 days after eclosion, flies reared at 22 °C; whole-eye electroretinogram (ERG) near the equator of the eye, wide-field light, flies with only chosen photoreceptor types able to respond (norpA rescue), dark adapted 30 min then 15 min; n = 6 flies per genotype (4 in one).
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (Introduction, Results, Discussion, Methods) and the figure legends; the supplementary file was looked at for its legends only and not quoted; from the publisher's XML.
---
Whole-eye electroretinograms (ERG) were recorded from flies lacking phototransduction (norpA) in which the response was restored in one or two chosen photoreceptor types by expressing phospholipase C under an opsin promoter. Spectral sensitivity of R1 to R6 (Rh1), R7p (Rh3), R7y (Rh4), R8p (Rh5) and R8y (Rh6) was measured with isoquantal flashes of 200 ms, with the screening pigment normal, reduced or absent and with and without dietary carotenoids. Pairs of types were restored together and compared with the sum of the single types.

The article measures colour, not time course or light level: its ERG gives a mass voltage of the retina and no membrane potential of a single cell. What it offers the matter in hand is the kinds of photoreceptor, the light each absorbs in the intact eye, the form of the stimulus-response curve, and a test whether photoreceptors interact in the retina.

## Conditions

- Animal: *Drosophila melanogaster*. Sex: not stated. Age: 4 to 12 days after eclosion. Stocks kept on a 12/12 h light/dark cycle at 22 °C, on yellow cornmeal or, for carotenoid deprivation, on yeast-glucose food.
- Genotypes: norpA[36] flies in which phospholipase C is expressed under the promoter of one opsin (Rh1, Rh3, Rh4, Rh5 or Rh6), with red eyes (normal screening pigment) or orange eyes (reduced screening pigment, by mini-white); double rescues made by crossing; white-eye flies with Rh6 expressed in R1 to R6; Oregon R-C as wild type; norpA with no rescue as the negative control.
- Recording: ERG with a broken borosilicate pipette touching the eye near its equator; the reference electrode inside the median ocellus; fly immobilised with adhesive after ice anaesthesia. Wide-field light from a xenon lamp through a monochromator, in 200 ms flashes.
- Light history: all animals dark adapted 30 min before the stimulus-response (V-log(I)) test and a further 15 min before each spectral test. Orange-eye flies of Rh1, Rh3, Rh4 and Rh5 were also lit by a deep red LED in the background.
- Number of animals: 6 for each experiment, except 4 for the Rh6 rescue flies raised two generations on yeast-glucose food. Statistics: two-sample Student's t-tests with Bonferroni correction.
- How the response was measured: [[Sharkey 2020#^c36]]. How the stimulus-response data were fitted: [[Sharkey 2020#^c37]].
- Limits of the method that the article states: the ERG is the sum of all the stimulated photoreceptors of the eye and, with wide-field light, more of them are recruited as the light grows, so saturation is harder to reach and the spectra are broader than with a single cell and a point source ([[Sharkey 2020#^c34]]); the outer-receptor ERG also contains feedback from the large monopolar cells (the lamina cells), which "modulate photoreceptor response". The inner photoreceptors cannot be recorded singly: "Direct intracellular recordings of the inner photoreceptors have not been possible".
- No time course of a single cell, no resting voltage, no gain per photon and no synaptic release is measured. The article's ERG voltages are not given in units in the text.

## Claims

- The fly's compound eye has about 800 ommatidia, each with 6 outer photoreceptors (R1 to R6) and 2 inner photoreceptors (R7 and R8) and an open rhabdom. ^c01
    - kind:: anatomy
    - where:: Introduction, paragraph 2
    - quote:: "approximately 800 ommatidial units, each comprising 6 outer (R1–6) and 2 inner photoreceptors (R7 and R8) with an open rhabdom structure"
    - about:: [[ommatidial optics]], [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Stated in the introduction as background with references; not measured here.
- Ommatidia fall into two classes, pale (p) and yellow (y), by the look of the inner photoreceptor pair in transmitted light. ^c02
    - kind:: anatomy
    - where:: Introduction, paragraph 2
    - quote:: "ommatidia can be subdivided into two major classes, ‘pale’ (p) or ‘yellow’ (y), owing to the appearance of the inner pair of photoreceptors in transmitted light"
    - about:: [[photoreceptor types]]
- Yellow ommatidia have a blue-absorbing yellow filter in R7y, beside the UV-sensitive Rh4 pigment. ^c03
    - kind:: anatomy
    - where:: Introduction, paragraph 2
    - quote:: "with the latter possessing a blue-absorbing yellow filter in the R7y receptor alongside the UV-sensitive Rh4 visual pigment"
    - about:: [[photoreceptor types]]
- All outer receptors express Rh1, a broadband blue-green pigment with peak sensitivity of 478 nm and a further UV peak given by a carotenoid sensitising pigment. ^c04
    - kind:: anatomy
    - where:: Introduction, paragraph 2
    - quote:: "In the outer receptors of all ommatidia, opsin Rh1 confers broadband blue-green sensitivity (λ<sub>max</sub> = 478 nm) with an additional peak in the UV due to an associated carotenoid-derived sensitising pigment"
    - about:: [[photoreceptor types]], [[photoreceptor response]]
    - note:: Stated as background with references. The article's own Rh1 curve peaks at 490 nm: [[Sharkey 2020#^c13]].
- R7 cells express UV-sensitive Rh3 (R7p) or Rh4 (R7y); R8 cells express blue-sensitive Rh5 (R8p) or green-sensitive Rh6 (R8y). ^c05
    - kind:: anatomy
    - where:: Introduction, paragraph 2; Figure 1a
    - quote:: "Inner receptor R7 cells express UV-sensitive Rh3 (R7p) or Rh4 (R7y) and the proximal receptor R8 cells express either blue-sensitive Rh5 (R8p) or green-sensitive Rh6 (R8y)"
    - about:: [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: Stated as background with references.
- The inner photoreceptors are small and distributed stochastically across the retina, so that they could not be recorded from singly. ^c06
    - kind:: anatomy
    - where:: Introduction, paragraph 2
    - quote:: "Direct intracellular recordings of the inner photoreceptors have not been possible due to their small size and stochastic distribution across the retina."
    - about:: [[photoreceptor types]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- The soma of the photoreceptors contains mobile pigment granules that form the fly pupil. ^c07
    - kind:: anatomy
    - where:: Figure 1 legend (c)
    - quote:: "The soma (SO) of the photoreceptors contain mobile pigment granules that form the fly pupil."
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: A description of a schematic, from earlier work.
- Rh1 rescue flies (R1 to R6 only) give on and off transients at the start and end of a 200 ms light pulse in the ERG; Rh3 to Rh6 rescue flies (inner receptors only) do not. ^c08
    - kind:: observation
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"; Figure 2
    - quote:: "Rh1 rescue flies exhibited characteristic on and off transients at the start and end of the 200 ms light pulse, absent in Rh3–Rh6 rescue flies (Fig. 2)."
    - about:: [[photoreceptor response]], [[visual interneuron responses]]
    - note:: The transients are taken by the authors to be signal of the second-order cells: [[Sharkey 2020#^c09]].
- The on and off transients are called the postsynaptic potentials of the second-order neurons, and the outer receptors are named as their origin. ^c09
    - kind:: interpretation
    - where:: Figure 2 legend
    - quote:: "Arrows indicate on and off transients in the outer receptors, the postsynaptic potentials in second-order neurons."
    - about:: [[visual interneuron responses]], [[photoreceptor response]]
    - note:: The sentence is printed so; the transients are read as the lamina cells' response to the outer receptors, with no cell named. Not tested here.
- The example ERG traces of Figure 2 were taken at a flux the article calls photoreceptor saturation, 3.60 × 10<sup>16</sup> photons cm<sup>−2</sup> s<sup>−1</sup>, in a 200 ms pulse. ^c10
    - kind:: measurement
    - where:: Figure 2 legend
    - quote:: "200 ms pulse of light at photoreceptor saturation (3.60 × 10<sup>16</sup> photons cm<sup>−2</sup> s<sup>−1</sup>)"
    - about:: [[photoreceptor response]]
    - note:: The flux is the top of the range tested for red-eye flies. Which wavelength is not stated in the legend.
- Rh3 and Rh4 rescue flies peaked in sensitivity at 330 and 355 nm in the intact eye, shorter than the 334 and 375 nm from ectopic expression in outer receptors of white-eye flies, and matching the 331 and 355 nm from pigment extracts. ^c11
    - kind:: measurement
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"
    - quote:: "Sensitivities of Rh3 and Rh4 rescue flies peaked at 330 and 355 nm, respectively, which is significantly short wave shifted from estimates of peak sensitivity with ectopic expression of Rh3 and Rh4 in outer receptors of white eye flies (334 and 375 nm<sup>[3]</sup>)."
    - about:: [[photoreceptor types]], [[photoreceptor response]]
    - note:: ERG with wide-field light, red-eye flies, n = 6. The other numbers are earlier studies' and are in Leads.
- Rh5 rescue flies (R8p) peaked at 435 nm, and the response had much higher sensitivity in the ultraviolet than the pigment alone. ^c12
    - kind:: measurement
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"
    - quote:: "The peak sensitivity of the Rh5 rescue flies (435 nm) was similar compared to previous measurements of the visual pigment (437 nm)"
    - quote:: "the response we measured had significantly boosted sensitivity in the ultraviolet range"
    - about:: [[photoreceptor types]], [[photoreceptor response]]
- The Rh1 rescue spectrum has three fluctuations around the pigment's peak, the triple-peaked UV profile of the sensitising pigment and a visual pigment curve peaking at 490 nm. ^c13
    - kind:: observation
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"; Figure 3
    - quote:: "There were notably three fluctuations in the waveform around the visual pigment peak (Fig. 3)."
    - quote:: "The spectral profile of Rh1 rescue flies also shows the characteristic triple-peaked UV spectrum of the UV-sensitising pigment coupled with the curve of the visual pigment peaking at 490 nm (Fig. 3)."
    - about:: [[photoreceptor types]], [[photoreceptor response]]
- The spectral curves of the four receptor types measured (Rh1, Rh3, Rh4, Rh5) were broader than a visual pigment template predicts. ^c14
    - kind:: observation
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"
    - quote:: "Spectral curves from all four photoreceptor cell types were broader than predicted by a visual pigment template."
    - about:: [[photoreceptor response]], [[photoreceptor types]]
    - note:: Part of the broadening is put down to wide-field light and ERG recording: [[Sharkey 2020#^c34]].
- Reducing the screening pigment (orange eyes) did not change the spectral sensitivity of Rh3 and Rh4 rescue flies. ^c15
    - kind:: measurement
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"; Figure 3
    - quote:: "The spectral sensitivities of Rh3 and Rh4 single opsin rescue flies were not affected by a reduction of screening pigment."
    - about:: [[photoreceptor response]], [[ommatidial optics]]
- Reducing the screening pigment narrowed the Rh5 rescue response and moved its peak by 20 nm to longer wavelength, from 435 to 455 nm. ^c16
    - kind:: measurement
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"; Figure 3
    - quote:: "a reduction in screening pigment led to narrowing of the Rh5 rescue response (Fig. 3, orange traces) and a bathochromic (long-wave) shift in the peak sensitivity by 20 nm, from 435 to 455 nm"
    - about:: [[photoreceptor response]], [[ommatidial optics]]
- Reducing the screening pigment raised the Rh1 rescue sensitivity at the pigment's peak relative to the UV. ^c17
    - kind:: observation
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"
    - quote:: "Screening pigment reduction in Rh1 rescue flies caused an increase in sensitivity at the visual pigment peak, reducing the relative sensitivity in the UV region."
    - about:: [[photoreceptor response]], [[ommatidial optics]]
- The overall sensitivity of the reduced-screening (orange-eye) flies fell in the stimulus-response curve; the authors put this down to adaptation of the outer receptors to the deep red background light given to those flies. ^c18
    - kind:: interpretation
    - where:: Discussion, paragraph 2; Supplementary Figure S1
    - quote:: "The decrease in overall sensitivity observed in the reduced screening pigment mutant V-log(I) can be explained by adaptation of the outer photoreceptors in response to background deep red light, used to increase photoconversion of Rh1 metarhodopsin (Supplementary Figure S1)."
    - about:: [[sensory adaptation]], [[photoreceptor response]]
    - note:: Not tested separately; the deep red background was given to orange-eye Rh1, Rh3, Rh4 and Rh5 flies only. No number is given in the text.
- Long-wavelength light assisted the recovery of the response in Rh1 and Rh5 rescue flies after bright light. ^c19
    - kind:: observation
    - where:: Methods, "Light stimulus"
    - quote:: "Preliminary testing indicated that long-wavelength light assisted in the recovery of response in Rh1 and Rh5 rescue flies."
    - about:: [[sensory adaptation]], [[photoreceptor response]]
    - note:: "Preliminary testing", no data shown. The mechanism the article names is a prolonged depolarizing afterpotential from Rh1 metarhodopsin, which is from an earlier study (Leads).
- Dietary carotenoid deprivation for one generation effectively removed the UV peak of the sensitising pigment in the Rh1 rescue response; a second generation changed nothing further. ^c20
    - kind:: measurement
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"; Figure 4
    - quote:: "The response of the UV-sensitising pigment coupled to visual pigment Rh1 was effectively removed by carotenoid deprivation after one generation on yeast-glucose food and showed no further change in spectral shape after two generations (Fig. 4)."
    - about:: [[photoreceptor response]], [[photoreceptor types]]
- Carotenoid deprivation did not change the spectrum of Rh3 rescue flies and broadened that of Rh4 rescue flies above 400 nm. ^c21
    - kind:: measurement
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"; Figure 4
    - quote:: "Carotenoid deprivation had no effect on the spectral response of Rh3 opsin rescue flies but broadened the response in Rh4 rescue flies above 400 nm (Fig. 4)."
    - about:: [[photoreceptor response]], [[photoreceptor types]]
- Carotenoid deprivation reduced the size of the Rh5 rescue response but not the shape of its sensitivity curve. ^c22
    - kind:: observation
    - where:: Results, "Single opsin rescues, Rh1, Rh3, Rh4, and Rh5"
    - quote:: "Responses of Rh5 rescue flies were reduced by carotenoid deprivation (Supplementary Figure S1) but the profile of the sensitivity curve was unchanged (Fig. 4)."
    - about:: [[photoreceptor response]]
- The Rh6 rescue flies (R8y), with normal screening pigment, had a far broader spectrum than expected and their peak sensitivity lay at 600 nm, not the 508 nm of the pigment. ^c23
    - kind:: measurement
    - where:: Results, "Single opsin rescue Rh6"; Figure 5a
    - quote:: "the spectral response was far broader than expected and considerably shifted in peak wavelength sensitivity from the previous estimate (508 nm) to 600 nm when the sensitivity was measured in vivo"
    - about:: [[photoreceptor response]], [[photoreceptor types]]
    - note:: Wide-field light and whole-eye ERG; the shift is not a property of the pigment alone ([[Sharkey 2020#^c26]]).
- Reducing the screening pigment moved the Rh6 rescue peak back by 45 nm to 555 nm. ^c24
    - kind:: measurement
    - where:: Results, "Single opsin rescue Rh6"; Figure 5a
    - quote:: "This large bathochromic shift was reversed by 45 to 555 nm by the reduction of screening pigment in orange-eye flies."
    - about:: [[photoreceptor response]], [[ommatidial optics]]
- With no screening pigment and Rh6 made in the outer receptors, the sensitivity peaked at 510 nm, close to the pigment's 508 nm. ^c25
    - kind:: measurement
    - where:: Results, "Single opsin rescue Rh6"; Figure 5a
    - quote:: "Sensitivity of white-eye mutants where screening pigment was absent and Rh6 was expressed in the outer receptors peaked close to the predicted peak wavelength of the visual pigment (508 nm), at 510 nm (Fig. 5a)."
    - about:: [[photoreceptor response]], [[photoreceptor types]]
- The 92 nm shift of R8y is put down in part to red screening pigment: light of wavelength above 520 nm leaks through the secondary pigment cells and stimulates the long-wave tail of Rh6. ^c26
    - kind:: interpretation
    - where:: Discussion, paragraph 4
    - quote:: "This long-wavelength shift of 92 nm from 508 to 600 nm can be in part explained by the absorption curve of the red screening pigment"
    - quote:: "above 520 nm, stray light is able to leak through the secondary pigment cells surrounding the R8y receptors and stimulate the long-wavelength tail of the Rh6 visual pigment"
    - about:: [[ommatidial optics]], [[photoreceptor response]]
    - note:: The light is wide-field. The authors expect point-source light on one ommatidium to give the pigment's own 508 nm: [[Sharkey 2020#^c27]].
- With point-source illumination the R8y sensitivity is expected to match the pigment's 508 nm; with wide-field light a clear effect of light leakage shifts it towards the red. ^c27
    - kind:: interpretation
    - where:: Discussion, paragraph 4
    - quote:: "We expect that the peak sensitivity of the R8y receptor measured with point-source illumination would match that of the underlying visual pigment (508 nm)."
    - quote:: "with wide-field illumination that is perhaps more indicative of the natural light environment, we show that there is a clear effect of light leakage on the sensitivity of the R8y receptor that shifts sensitivity towards the red"
    - about:: [[photoreceptor response]], [[ommatidial optics]]
    - note:: The point-source case was not measured here.
- With dietary carotenoids removed, Rh6 rescue flies show two peaks, at 508 nm and near 600 nm, so that the blue-absorbing carotenoid filter is taken to extend R8y sensitivity towards the red. ^c28
    - kind:: observation
    - where:: Results, "Single opsin rescue Rh6"; Figure 5b; Discussion, paragraph 6
    - quote:: "two peaks of sensitivity could be seen, one at the peak sensitivity of Rh6 (508 nm) and the other close to the peak of the flies raised on regular carotenoid rich diet (600 nm) (Fig. 5b)"
    - about:: [[photoreceptor response]], [[photoreceptor types]]
    - note:: The text elsewhere gives the peak after deprivation as 510 nm. Carotenoid deprivation also lowers chromophore and the response, so these flies were tested at the highest light available.
- Testing a normal-diet Rh6 rescue fly across 1.05 log units of light (0.45 below and 0.6 above the half-maximum intensity) changed its spectral curve only slightly, broadening at the higher and narrowing at the lower intensity. ^c29
    - kind:: measurement
    - where:: Results, "Single opsin rescue Rh6"; Figure 5c
    - quote:: "Spectral responses were relatively unchanged by light intensity with minor broadening and narrowing of the spectral curve occurring at higher and lower light intensities, respectively (Fig. 5c)."
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: Whole-eye ERG response within the linear part of the V-log(I) curve, n = 6.
- Rh6 rescue flies raised without carotenoids could not be made to look like normal-diet flies by changing the test intensity, so the change is due to the carotenoids. ^c30
    - kind:: interpretation
    - where:: Results, "Single opsin rescue Rh6"
    - quote:: "Importantly however, the spectral shape of carotenoid-deprived Rh6 rescue flies, specifically the peak at 510 nm could not be replicated."
    - about:: [[photoreceptor response]]
- The spectra of flies with two inner photoreceptor types active were about the sum of the single types, whether the two were in the same ommatidium (R7p with R8p) or in different ones (R7y with R8p), with the exception of the Rh3 plus Rh6 pair. ^c31
    - kind:: observation
    - where:: Results, "Double opsin rescues"; Figure 6a
    - quote:: "In both cases, highly similar responses were found and these approximately equated to the sum of the single rescues, with the exception of the Rh3 and Rh6 double rescue (Fig. 6a)."
    - about:: [[photoreceptor response]], [[photoreceptor types]]
    - note:: ERG of the whole eye. The Rh3 plus Rh6 difference disappears in the non-normalized data: [[Sharkey 2020#^c32]].
- The difference between the Rh3 plus Rh6 double rescue and the sum of the singles is no longer present in the non-normalized data. ^c32
    - kind:: observation
    - where:: Results, "Double opsin rescues"
    - quote:: "this difference is no longer present in the non-normalized data (Supplementary Figure S4)"
    - about:: [[photoreceptor response]]
    - qualifies:: [[Sharkey 2020#^c31]]
- Double rescues of an inner type together with the outer receptors differ from the sum of the singles for Rh4, Rh5 and Rh6: the response in the UV is lower than the sum predicts. ^c33
    - kind:: observation
    - where:: Results, "Double opsin rescues"; Figure 6b
    - quote:: "Significant differences in spectral shape between the expected sum of single photoreceptor responses and double opsin rescues between inner and outer receptors were observed for outer receptors in combination with Rh4, Rh5 and Rh6 (Fig. 6b)."
    - quote:: "the observed shift in the sensitivity curve is due to a lower than expected response in the UV"
    - about:: [[photoreceptor response]], [[photoreceptor types]]
    - note:: The authors call the evidence "not strongly conclusive" because the changes are subtle: [[Sharkey 2020#^c40]].
- Broadened spectra, compared with intracellular recordings, are due in part to wide-field stimulation and ERG recording; as the light grows more photoreceptors are recruited, so saturation is harder to reach and the cells are tested at higher intensity. ^c34
    - kind:: interpretation
    - where:: Discussion, paragraph 5
    - quote:: "is also due in part to the method of stimulation (wide-field) and recording (ERG)"
    - quote:: "as light intensity is increased, additional photoreceptors are stimulated (photoreceptor recruitment)"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: A limit of the whole method; it is why the article's curves are not those of a single cell.
- The sum of the mean responses of all single rescues matches the wild-type ERG response, and the authors conclude that the voltage output of the photoreceptors sums linearly at the level of the retina. ^c35
    - kind:: interpretation
    - where:: Results, "Double opsin rescues"; Discussion, paragraph 8; Supplementary Figure S5
    - quote:: "The sum of all mean responses from each photoreceptor type matches well to the response measured from wild-type flies (Supplementary Figure S5)"
    - quote:: "demonstrating that overall, the voltage output of the photoreceptors sum linearly at the level of the retina (Supplementary Figure S5)"
    - about:: [[photoreceptor response]], [[graded transmission]]
    - note:: The match is of whole-eye ERG sizes across wavelengths at the intensity chosen for each test, not of a cell's voltage.
- Photoreceptor response is defined as the change in voltage from a zero baseline (the mean of the 100 ms before the stimulus) to the lowest voltage in the last 10 ms of the flash for spectral tests, and in the last 20 ms for V-log(I) tests. ^c36
    - kind:: definition
    - where:: Methods, "Analysis"
    - quote:: "Photoreceptor response was calculated as the change in voltage between the zero baseline and minimum voltage during the 10 ms before the end of the light flash for spectral tests and 20 ms for V-log(I) tests."
    - quote:: "ERG responses were normalized to a zero baseline using the average of 100 ms prior to stimulus onset."
    - about:: [[photoreceptor response]]
    - note:: A measure of the ERG, a minimum of an extracellular voltage near the end of a 200 ms pulse, so it is a sustained level and not a peak or a time course.
- The stimulus-response function (response against the logarithm of light) was fitted by the Naka-Rushton function, with K the intensity giving half the maximum response and n the slope. ^c37
    - kind:: model
    - where:: Methods, "Analysis"
    - quote:: "V-log(I) data were fitted to the Naka–Rushton function:"
    - quote:: "\frac{V}{V_\max}=\frac{I^n}{I^n+K^n}"
    - quote:: "I is the light intensity and *K* is the light intensity required to achieve half of *V*<sub>*max*</sub>"
    - about:: [[photoreceptor response]], [[sensory adaptation]]
    - note:: No value of K or n is given in the text; the curves are in Supplementary Figure S1. A sigmoid was used where the Naka-Rushton did not fit.
- Spectral tests were set at the intensity of half the maximum response (K), to lie in the linear part of the V-log(I) curve. ^c38
    - kind:: definition
    - where:: Methods, "Analysis"
    - quote:: "The intensity at half maximum response (*K*) was used for spectral tests to ensure all testing was carried out in the linear portion of the V-log(I) curve, where possible."
    - about:: [[photoreceptor response]]
    - note:: So the spectra are at a response level near half saturation, chosen separately for each genotype, and are not at one common light level.
- The authors find at the photoreceptor soma no detectable interaction between inner R7 and R8 receptor pairs, no direct enhancement or inhibition, and put the spectral opponency of the first synapse downstream of the soma. ^c39
    - kind:: interpretation
    - where:: Discussion, paragraph 7; Introduction, last paragraph
    - quote:: "Our findings suggest that at the level of the photoreceptor soma there is no detectable interaction between inner R7/R8 receptor pairs, or inhibition"
    - quote:: "Our results indicate that the input from inner photoreceptors to downstream neuronal process is linear and provide no clear evidence for direct interactions at the photoreceptor level."
    - about:: [[photoreceptor response]], [[graded transmission]]
    - note:: By ERG of the whole eye with pairs of types restored; not an intracellular test.
- Between outer and inner receptors, the authors suggest a feedback pathway in the lamina may explain the small differences seen, but draw no strong conclusion. ^c40
    - kind:: interpretation
    - where:: Discussion, paragraph 8
    - quote:: "Our results suggest there may be interactions between outer and inner receptors, indicative of a feedback pathway in the lamina, where both inner and outer receptors interact."
    - quote:: "we are unable to draw strong conclusions from inner and outer receptor interactions"
    - about:: [[photoreceptor response]], [[visual interneuron responses]]
    - qualifies:: [[Sharkey 2020#^c33]]
    - note:: Cell types are not named in the sentence beyond the large monopolar cells in the following text.

## Leads

- Salcedo E, et al. 1999. Blue- and green-absorbing visual pigments of Drosophila: ectopic expression and physiological characterization of the R8 photoreceptor cell-specific Rh5 and Rh6 rhodopsins. J Neurosci 19:10716-10726 (DOI 10.1523/JNEUROSCI.19-24-10716.1999): the article's reference 4, cited for the lambda-max of Rh3 to Rh6 (345, 375, 437, 508 nm), the Rh1 metarhodopsin at 566 nm and the Rh1 curve with its UV peak. The article gives the Rh6 metarhodopsin as 468 nm with no reference.
- Feiler R, et al. 1992. Ectopic expression of ultraviolet-rhodopsins in the blue photoreceptor cells of Drosophila (J Neurosci 12:3862-3868; DOI 10.1523/JNEUROSCI.12-10-03862.1992): Rh3 and Rh4 peak sensitivities from outer-receptor expression, 334 and 375 nm.
- Schnaitmann C, et al. 2018. Color processing in the early visual system of Drosophila. Cell 172:318-330 (DOI 10.1016/j.cell.2017.12.018): opponent inhibition between R7 and R8 at the photoreceptor terminal, and the Dm9 pathway.
- Heath SL, et al. 2020. Circuit mechanisms underlying chromatic encoding in Drosophila photoreceptors. Curr Biol 30:264-275 (DOI 10.1016/j.cub.2019.11.075): calcium imaging of photoreceptor axons; no opponency in the soma; modulation between inner receptors only.
- Wardill TJ, et al. 2012. Multiple spectral inputs improve motion discrimination in the Drosophila visual system. Science 336:925-931 (DOI 10.1126/science.1215317): transfer between inner and outer receptors via gap junctions in the lamina as a way of improving motion discrimination; the source of the rescue lines used here.
- Zheng L, et al. 2006. Feedback network controls photoreceptor output at the layer of first visual synapses in Drosophila. J Gen Physiol 127:495-510 (DOI 10.1085/jgp.200509470): feedback from the large monopolar cells that modulates photoreceptor response.
- Shaw SR, Fröhlich A, Meinertzhagen IA. 1989. Direct connections between the R7/8 and R1-6 photoreceptor subsystems in the dipteran visual system. Cell Tissue Res 257:295-302 (DOI 10.1007/BF00261833): cited for the cross-modulation of outer and inner receptors via gap junctions in the lamina.
- Stavenga DG, Wehling MF, Belušič G. 2017. Functional interplay of visual, sensitizing and screening pigments in the eyes of Drosophila and other red-eyed dipteran flies. J Physiol 595:5481-5494 (DOI 10.1113/JP273674): screening pigments and the loss of spatial resolution from leaked red light.
- Stavenga DG. 2004. Visual acuity of fly photoreceptors in natural conditions, dependence on UV sensitizing pigment and light-controlling pupil. J Exp Biol 207:1703-1713 (DOI 10.1242/jeb.00949): the article's reference 23, cited for the pupil's short-wave shift of the outer receptors' peak at high light levels. Stavenga DG 2004, Angular and spectral sensitivity of fly photoreceptors III (J Comp Physiol A 190:115-129; DOI 10.1007/s00359-003-0477-0), is the source of its pupil data in Figure 1e.
- Supplementary Figures S1 to S6 and Supplementary Data hold the V-log(I) curves (the stimulus-response of each genotype), the non-normalized response sizes and the data values for each spectrum; the data were not given as text and were not read.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41598-020-74742-1
- By Europe PMC's record: The spectral sensitivity of Drosophila photoreceptors. *Scientific reports*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7588446.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7588446.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 2
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s41598-020-74742-1.pdf`: the journal's PDF, from https://www.nature.com/articles/s41598-020-74742-1.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 20 files, 3.6 MB. 17 are images (the article's figures among them).
- The other files: `41598_2020_74742_MOESM1_ESM.pdf`, `41598_2020_74742_MOESM2_ESM.xlsx`, `41598_2020_74742_MOESM3_ESM.xlsx`.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41598_2020_74742_MOESM1_ESM.pdf` → `41598_2020_74742_MOESM1_ESM.md` beside it: 12,160 characters from 12 pages.
