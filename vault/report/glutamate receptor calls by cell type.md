2026-11-24. Which of the cell types profiled by [[Davis 2020]] carry the glutamate-gated chloride channel GluClα, which inhibits, and which carry genes of ionotropic glutamate receptors, which are cation channels where they have been tested ([[Li 2016#^c22]]). Made for [[Q031 where glutamate excites|Q031]], from the article's deposit at GEO (GSE116969), fetched by the user on 2026-11-24 into `vault/source/davis-2020/data/geo-GSE116969/`.

## How it was made

- `uv run python scripts/receptor-calls/table.py vault/source/davis-2020/data/geo-GSE116969` prints the table below from two of the deposit's tables: 7b, the probability that a gene is expressed in a cell type under the article's model, and 7a, its abundance in transcripts per million (TPM).
- A gene is called on at a probability of 0.8 or more and off at 0.2 or less, the article's own thresholds ([[Davis 2020#^c03]]).
- The cell types are the deposit's 77 columns: 53 of the visual system, with Kenyon cells, cells of the central complex, muscle, glia, and six broad populations named by a marker (ChAT, Gad1, VGlut, Kdm2, Crz, NPF) ([[Davis 2020#^c01]]).
- A cell type's own transmitter is given by the four markers the article uses ([[Davis 2020#^c14]]).
- What the numbers cannot say: where on the cell a receptor sits ([[Fendl 2020#^c04]]), whether the transcript is the cell's own or carried over from its neighbours ([[Davis 2020#^c10]]), and whether a subunit that is transcribed is in a working channel.

## What it shows

- **GluClα is called on in 66 of the 77.** With it, in every one of those that is a neuron (62; the others are three kinds of glia and a muscle sample), the ionotropic glutamate receptor genes CG11155 and CG3822 are on as well, and usually more. So for most cell types the transcripts say the cell could answer glutamate either way, as [[Eckstein 2024#^c22]] says of the central brain, and they do not give a sign.
- **GluClα is called off in 10**: the lamina cell [[L1]], Dm9, Tm9, T1, the photoreceptors (R1 to R6, R7, both kinds of R8), the Crz population and one of the two muscle samples. In L4 it is unsettled (0.58). In these, glutamate has only the other receptors to act on. The article says the same of Dm9 and the photoreceptors ([[Davis 2020#^c36]], [[Davis 2020#^c33]]); for Tm9, T1 and [[L1]] it is read here from the data. The protein is not seen in T1 either ([[Fendl 2020#^c07]]).
- **The kainate-type gene Ekar is on only in the photoreceptors**, as the article says ([[Davis 2020#^c34]]).
- **For the cells where a recording exists, the call agrees with it.** T4, where glutamate was recorded as inhibitory through GluClα ([[Groschner 2022#^c01]]): on. Mi1 and Tm3, the targets of [[L1]] concluded to be inhibited through it ([[Molina-Obando 2019#^c32]]): on.

## The table

| Cell type | Its own transmitter | GluClα | GluClα, TPM | Receptor genes called on |
|---|---|---|---|---|
| C2 | GABA | on | 1630 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIE |
| C2.C3 | GABA | on | 612 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2, GluRIIE |
| C3 | GABA | on | 703 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2, GluRIIE |
| ChAT | acetylcholine | on | 2504 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Crz |  | off | 170 | CG3822, CG11155, Nmdar1, Nmdar2 |
| Dm1 | glutamate | on | 1886 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| Dm10 | GABA | on | 953 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIE |
| Dm11 | glutamate | on | 487 | CG3822, CG11155, Nmdar1, Nmdar2 |
| Dm12 | glutamate | on | 1208 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Dm3 | glutamate | on | 1653 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| Dm4 | glutamate | on | 1241 | CG3822, CG11155, Nmdar2 |
| Dm8 | glutamate | on | 319 | CG3822, CG11155, Nmdar2 |
| Dm9 | glutamate | off | 184 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Gad1 | GABA | on | 1800 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Glia_Eg |  | on | 11684 | CG11155, GluRIID |
| Glia_Mg |  | on | 5893 | CG11155 |
| Glia_Psg |  | on | 2669 | CG11155, GluRIID |
| KC_ab_c | acetylcholine | on | 1574 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| KC_ab_c.p.s | acetylcholine | on | 1017 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| KC_ab_p | acetylcholine | on | 569 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| KC_ab_s | acetylcholine | on | 1125 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| KC_gd | acetylcholine | on | 1151 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Kdm2 | acetylcholine, GABA | on | 1686 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIC |
| L1 | glutamate | off | 52 | CG3822, CG11155, Nmdar2, GluRIIE |
| L1.L2 | glutamate, acetylcholine | on | 1092 | CG3822, CG11155, Nmdar2, GluRIIE |
| L2 | acetylcholine | on | 1577 | CG3822, CG11155, Nmdar2, GluRIIE |
| L3 | acetylcholine | on | 578 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2, GluRIIE |
| L4 | acetylcholine | unsettled (0.58) | 248 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2, GluRIIE |
| L5 | acetylcholine | on | 547 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2, GluRIIE |
| Lai | glutamate | on | 408 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Lawf1 | acetylcholine | on | 1846 | CG3822, CG11155, Nmdar1, Nmdar2 |
| Lawf2 | acetylcholine | on | 682 | CG3822, CG11155, Nmdar1, Nmdar2, GluRIIE |
| LC10a | acetylcholine | on | 3580 | CG3822, CG11155, Nmdar1, Nmdar2 |
| LC10b | acetylcholine | on | 2966 | CG3822, CG11155, clumsy, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIB |
| LC16 | acetylcholine | on | 4401 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIB |
| LC4 | acetylcholine | on | 3237 | CG3822, CG11155, GluRIB, Nmdar1, Nmdar2, GluRIID |
| LC6 | acetylcholine | on | 4083 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| LLPC1 | acetylcholine | on | 2753 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| LPC1 | acetylcholine | on | 1261 | CG3822, CG11155, Nmdar1, Nmdar2 |
| LPi-34 | glutamate | on | 3235 | CG3822, CG11155, Nmdar1, Nmdar2 |
| LPLC1 | acetylcholine | on | 5136 | CG3822, CG11155, GluRIB, Nmdar1, Nmdar2 |
| LPLC2 | acetylcholine | on | 3791 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Mi1 | acetylcholine | on | 1235 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2, GluRIIE |
| Mi15 | acetylcholine | on | 1149 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Mi4 | GABA | on | 821 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIE |
| Mi9 | glutamate, GABA | on | 1729 | CG3822, CG11155, GluRIB, Nmdar1, Nmdar2, GluRIIA, GluRIIB |
| Muscles_App |  | off | 121 | clumsy, GluRIIA, GluRIIB, GluRIIC |
| Muscles_Head |  | on | 453 | CG11155, Nmdar2, GluRIIB |
| NPF | acetylcholine | on | 1122 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| PAM_1 |  | on | 2646 | CG3822, CG11155, Nmdar1, Nmdar2 |
| PAM_3 |  | on | 2257 | CG3822, CG11155, Nmdar1, Nmdar2 |
| PAM_4 |  | on | 571 | CG3822, CG11155, Nmdar2 |
| PB_1 | glutamate | on | 2255 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| PB_2 | acetylcholine | on | 10283 | CG3822, CG11155, Nmdar1, Nmdar2, GluRIIC |
| PB_3 | acetylcholine | on | 4517 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| PB_4 | acetylcholine | on | 2259 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| PB_5 | acetylcholine | on | 1635 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| Pm3 | GABA | on | 4121 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| Pm4 | GABA | on | 2833 | CG3822, CG11155, GluRIA, Nmdar2 |
| R1-6 | histamine | off | 224 | CG11155, Ekar |
| R7 | histamine | off | 121 | CG11155, Ekar |
| R8_Rh5 | acetylcholine, histamine | off | 28 | CG11155, Ekar |
| R8_Rh6 | acetylcholine, histamine | off | 24 | CG11155, Ekar |
| T1 |  | off | 14 | CG3822, CG11155, Nmdar2, GluRIIE |
| T4 | acetylcholine | on | 2193 | CG3822, CG11155, GluRIB, Nmdar2 |
| T4.T5 | acetylcholine | on | 1286 | CG3822, CG11155, GluRIB, Nmdar2 |
| T5 | acetylcholine | on | 2782 | CG3822, CG11155, GluRIA, GluRIB, Nmdar2 |
| Tm1 | acetylcholine | on | 2283 | CG3822, CG11155, Nmdar1, Nmdar2 |
| Tm2 | acetylcholine | on | 1622 | CG3822, CG11155, Nmdar2, GluRIIA, GluRIIB, GluRIID, GluRIIE |
| Tm20 | acetylcholine | on | 827 | CG3822, CG11155, GluRIA, Nmdar1, Nmdar2 |
| Tm29 | glutamate | on | 1683 | CG3822, CG11155, Nmdar1, Nmdar2 |
| Tm3 | acetylcholine | on | 1445 | CG3822, CG11155, Nmdar2, GluRIIA, GluRIIB, GluRIIE |
| Tm4 | acetylcholine | on | 545 | CG3822, CG11155, Nmdar2, GluRIIE |
| Tm9 | acetylcholine | off | 160 | CG3822, CG11155, Nmdar2, GluRIIE |
| TmY3 | acetylcholine | on | 3222 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2, GluRIIA, GluRIID |
| TmY5a | glutamate | on | 1996 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
| VGlut | glutamate | on | 1919 | CG3822, CG11155, GluRIA, GluRIB, Nmdar1, Nmdar2 |
