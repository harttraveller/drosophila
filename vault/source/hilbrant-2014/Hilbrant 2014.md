---
kind: source
key: hilbrant-2014
title: "Sexual dimorphism and natural variation within and among species in the Drosophila retinal mosaic"
authors: Hilbrant M, Almudi I, Leite DJ, Kuncheria L, Posnien N, Nunes MDS, McGregor AP
year: 2014
journal: BMC Evolutionary Biology
doi: 10.1186/s12862-014-0240-x
stage: partial
text: paper/PMC4268811.md
conditions: Drosophila melanogaster (Oregon-R, Zi372), D. simulans and D. mauritiana, both sexes, 9 to 13 days after eclosion for retinas, raised at 25 °C; dissected retinas stained with antibodies against rhodopsins and mapped by hand from confocal scans; head mRNA by qPCR at 14 to 15 days. No physiology.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (abstract, background, results, discussion, methods), from the publisher's XML. Supplementary files not read.
---
Anatomy and gene expression only: the proportions and positions of the ommatidium types (distinguished by which rhodopsins their R7 and R8 express) in whole retinas of three Drosophila species, with the counts of ommatidia, and the relative amounts of rhodopsin mRNA in heads. Nothing is said of voltage, light responses, the lamina, the medulla or motion detection, so the claims bear on the photoreceptor types and the layout of the eye only.

## Conditions

- Animals: *D. melanogaster* Oregon-R (lab strain), Zi86 and Zi372 (collected in Zambia in 2010); *D. simulans* ZOM4, Kib32, Tana10; *D. mauritiana* TAM16, MAV1. Both sexes. Raised on cornmeal diet at 25 °C.
- Retinas: 22 adult retinas (males and females of TAM16, ZOM4, Oregon-R and Zi372), one retina per fly, 9 to 13 days after eclosion, from non-crowded bottles at a 12 hours light cycle. Number of flies per strain and sex: see the article's Table S1 (not read).
- Staining: antibodies against Rh3 and Rh4 (and, for ZOM4, Rh3 and Rh6), phalloidin for the rhabdomeres; confocal scans, retinas mapped by hand on a hexagonal grid.
- qPCR: heads of flies collected at 14 and 15 days after eclosion, two biological replicates, four technical replicates each; flies raised in darkness.
- No electrophysiology, no connectivity, no stimulus.

## Claims

- Retinas of Oregon-R females had 761.9 ± 10.8 ommatidia, the lowest number among the female strains studied (D. mauritiana TAM16 females 923.8 ± 29.8). ^c01
    - kind:: measurement
    - where:: Results, "Variation in total ommatidium number between sexes, strains and species"
    - quote:: "had the highest (923.8 ± 29.8) and lowest (761.9 ± 10.8) number of ommatidia respectively"
    - about:: [[ommatidial optics]]
    - note:: Mean ± an error the text does not name, per retina, in females. The text does not give the Oregon-R male count; Additional file 1 and 2 hold it and were not read.
- Males had fewer ommatidia per retina than females, by 60.2 ± 11.5 (SE) across the strains studied. ^c02
    - kind:: measurement
    - where:: Results, "Variation in total ommatidium number between sexes, strains and species"
    - quote:: "Males had significantly fewer ommatidia than females (−60.2 ± 11.5(SE), F<sub>(1,17)</sub> = 27.56, p =6.52e<sup>−05</sup>)"
    - about:: [[ommatidial optics]]
- The number of dorsal rim area ommatidia was 40.0 ± 3.4 across all retinas examined, and did not depend on species, strain, sex or the total number of ommatidia. ^c03
    - kind:: measurement
    - where:: Results, "Variation in total ommatidium number between sexes, strains and species"
    - quote:: "the number of DRA ommatidia varied very little (40.0 ± 3.4) among all of the retinas examined and was not correlated with species, strain or sex"
    - about:: [[photoreceptor types]], [[ommatidial optics]]
    - note:: Counted from the retinal maps, for 22 retinas of four strains in three species, not for D. melanogaster alone.
- In Oregon-R males about 70% of ommatidia were of the y type and about 30% of the p or odd-coupled types. ^c04
    - kind:: measurement
    - where:: Results, "Natural variation in the frequency of ommatidium types"; Figure 2A
    - quote:: "were composed of approximately 70% y ommatidia and 30% p + OC ommatidia"
    - about:: [[photoreceptor types]]
    - note:: By antibody staining for Rh3 and Rh4 in R7. The y count includes the Dy type, which was not separated from y ([[Hilbrant 2014#^c10]]).
- Oregon-R females had 61.7% ± 2.2 y ommatidia and 38.3% ± 2.2 p or odd-coupled ommatidia, more of the latter than males. ^c05
    - kind:: measurement
    - where:: Results, "Natural variation in the frequency of ommatidium types"
    - quote:: "had fewer y ommatidia (61.7% ±2.2) and more p + OC ommatidia compared to males (38.3% ±2.2)"
    - about:: [[photoreceptor types]]
- In the isofemale line Zi372 (D. melanogaster, collected in Africa) the p or odd-coupled ommatidia were 40.5% ± 0.2 of ommatidia in females and 31.5% in a male. ^c06
    - kind:: measurement
    - where:: Results, "Natural variation in the frequency of ommatidium types"
    - quote:: "(40.5% ±0.2 versus 31.5%)"
    - about:: [[photoreceptor types]]
    - note:: The male figure has no error: the text speaks of "a male specimen", so one male.
- Across the sexes and species the proportion of p or odd-coupled ommatidia rose with the total number of ommatidia, weakly (R² = 0.26, p = 0.01), and D. mauritiana TAM16 males did not follow it. ^c07
    - kind:: measurement
    - where:: Results, "Variation in total ommatidium number between sexes, strains and species"; Figure 2B
    - quote:: "(R<sup>2</sup> = 0.26, F<sub>(1,20)</sub> =7.11, p =0.01)"
    - quote:: "For example, *D. mauritiana* TAM16 males do not appear to conform to this pattern."
    - about:: [[photoreceptor types]], [[ommatidial optics]]
- Ommatidium types were scored by the rhodopsins in R7 and R8: DRA by Rh3 in both R7 and R8, p or odd-coupled by Rh3 in R7 only, y by Rh4 in R7 only. ^c08
    - kind:: definition
    - where:: Methods, "Retinal mosaic maps: construction and analysis"
    - quote:: "Distinction was made between DRA (Rh3 expression in both R7 and R8 cells), p + OC (Rh3 expression in R7 cells only) and y (Rh4 expression in R7 cells only) ommatidia."
    - about:: [[photoreceptor types]]
- The dorsal rim ommatidia lay at the dorsal rim of all retinas, with a few exceptions in the ventral eye in one retina. ^c09
    - kind:: observation
    - where:: Results, "Spatial distribution of ommatidium types over the retina"; Figure 3A
    - quote:: "all DRA ommatidia are located at the dorsal rim of all retinas, with the odd exception where a few DRA ommatidia were found in the ventral eye (e.g. retina ID: 25, Figure 3A)"
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
- Ommatidia with Rh3 and Rh4 together in R7 (the dorsal-yellow type) could not always be told from y ommatidia, because the Rh4 signal was generally the stronger, so they were scored as y. ^c10
    - kind:: observation
    - where:: Methods, "Retinal mosaic maps: construction and analysis"
    - quote:: "co-expression of Rh3 and Rh4 in R7 cells (indicative of Dy ommatidia, Figure 1), could not always be distinguished unambiguously, and hence these ommatidia were conservatively scored as y"
    - about:: [[photoreceptor types]]
- A small share of ommatidia could not be given a type: 2.3% in one retina, typically lower. ^c11
    - kind:: measurement
    - where:: Methods, "Retinal mosaic maps: construction and analysis"
    - quote:: "A small percentage (2.3% in one case, but typically lower, see Additional file 1: Table S1) of all ommatidia could not be assigned to any of these types"
    - about:: [[photoreceptor types]]
- Although p and y ommatidia are thought to be scattered at random, local clusters of each type were seen in distinct areas of some retinas. ^c12
    - kind:: observation
    - where:: Results, "Spatial distribution of ommatidium types over the retina"
    - quote:: "we observed local clustering of p + OC and y ommatidium types in distinct areas of some retinas"
    - quote:: "although p + OC and y ommatidia are thought to be distributed stochastically"
    - about:: [[photoreceptor types]], [[retinotopic map]]
    - note:: Cuts against a model that places the types at random. The clearest case was D. simulans ZOM4 (a dorsal-posterior patch of Rh3 ommatidia), not D. melanogaster.
- In D. melanogaster Oregon-R (three retinas) and Zi372 (one retina) y ommatidia showed moderate clustering over the whole retina, and p or odd-coupled ommatidia did not. ^c13
    - kind:: observation
    - where:: Results, "Spatial distribution of ommatidium types over the retina"
    - quote:: "exhibited moderate clustering of y ommatidia, but not of p + OC ommatidia"
    - about:: [[photoreceptor types]], [[retinotopic map]]
- Most retinas had a slight rise in the density of p or odd-coupled ommatidia near the ventral rim, in both sexes. ^c14
    - kind:: observation
    - where:: Results, "Spatial distribution of ommatidium types over the retina"; Figure 3B
    - quote:: "most of the retinas studied exhibited a slight elevation of p + OC density near the ventral rim of the retina"
    - about:: [[photoreceptor types]], [[retinotopic map]]
- The y type was denser in the anterior retina of males in particular. ^c15
    - kind:: observation
    - where:: Results, "Spatial distribution of ommatidium types over the retina"; Figure 3B
    - quote:: "an increase in the density of the y type in the anterior retinas of males in particular"
    - about:: [[photoreceptor types]], [[retinotopic map]]
- The share of p or odd-coupled ommatidia in the dorsal half did not differ from that of the whole retina, but for Zi372 females, whose ventral half had more of them. ^c16
    - kind:: observation
    - where:: Results, "Spatial distribution of ommatidium types over the retina"; Figure 4A
    - quote:: "The percentage of p + OC ommatidia in the dorsal did not deviate significantly from the average across the whole retina, with the exception of the *D. melanogaster* Zi372 female retinas, in which the ventral region was more enriched in p + OC ommatidia than the dorsal region"
    - about:: [[photoreceptor types]], [[retinotopic map]]
- The equator of a retina was found at its centre by phalloidin staining of the rhabdomeres, and extrapolated forwards and backwards to give the anterior and posterior halves, with the centre-most dorsal-ventral row as the dividing line. ^c17
    - kind:: definition
    - where:: Methods, "Retinal mosaic maps: construction and analysis"
    - quote:: "The equator was identified in the centre of each retina via phalloidin (actin) staining of ommatidium rhabdomeres"
    - quote:: "the position of the equator was extrapolated anteriorly and posteriorly, and the centre-most dorsal-ventral row was marked"
    - about:: [[retinotopic map]], [[ommatidial optics]]
    - note:: The equator is a landmark in the retina, not a measured direction in the world; no angle is given.
- Ommatidia were recorded on a hexagonal grid, and each (away from the edge) has six neighbours. ^c18
    - kind:: anatomy
    - where:: Methods, "Retinal mosaic maps: construction and analysis"
    - quote:: "retinal mosaics were interpreted manually from the CLSM scans and recorded on a hexagonal grid"
    - quote:: "each ommatidium has six neighbouring ommatidia - edges excluded"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - note:: The second quote is the authors' stated rule for their neighbour analysis; the first is how the maps were made.
- In Oregon-R heads the mRNA of rh3 was 29.2% ± 5.6 (males) and 29.0% ± 1.1 (females) of rh3 plus rh4, and the mRNA of rh5 was 23.8% ± 2.7 (males) and 20.7% ± 2.0 (females) of rh5 plus rh6. ^c19
    - kind:: measurement
    - where:: Results, "Variation in rhodopsin mRNA levels"
    - quote:: "we found values of the *rh3* index of 29.2% ±5.6 and 29.0% ±1.1 for males and females respectively"
    - quote:: "The values of the *rh5* index for *D. melanogaster* Oregon-R males and females were slightly lower at 23.8% ±2.7 and 20.7% ±2.0"
    - about:: [[photoreceptor types]]
    - note:: Whole-head qPCR, not cells. The authors call these broadly consistent with the antibody counts (males 29.3%, females 38.3% p + OC).
- In other strains the mRNA indexes ran higher than the ommatidium counts; in Zi372 the rh3 index was 50.6% ± 4.1 in females and 42.9% ± 2.8 in males against p + OC counts of 40.5% and 31.5%. ^c20
    - kind:: measurement
    - where:: Results, "Variation in rhodopsin mRNA levels"
    - quote:: "the relative abundance of both *rh3* (females: 50.6% ±4.1; males: 42.9% ±2.8)"
    - about:: [[photoreceptor types]]
    - note:: Shows that the share of a rhodopsin's mRNA is not the share of ommatidia that express it.
- The authors state that the share of mRNA does not translate directly into the share of ommatidium types, because p ommatidia may express less Rh3 than y ommatidia express Rh4, and the other types affect the totals. ^c21
    - kind:: interpretation
    - where:: Discussion
    - quote:: "p ommatidia might not express as much Rh3 as y ommatidia express Rh4, and DRA, OC and Dy types are likely to have a complex influence on relative rhodopsin levels"
    - about:: [[photoreceptor types]]
- Females had higher rh3 and rh5 indexes than males, in a mixed model over strains. ^c22
    - kind:: measurement
    - where:: Results, "Variation in rhodopsin mRNA levels"
    - quote:: "with females having higher values than males in both cases"
    - about:: [[photoreceptor types]]
- The authors suggest that the difference in the mosaic between the sexes could mean that male and female vision differ; they have not tested it. ^c23
    - kind:: interpretation
    - where:: Discussion, "Sexual dimorphism in rhodopsin expression"
    - quote:: "This could mean that overall the vision of male *Drosophila* is different from that of females."
    - quote:: "the potential functional consequences of the more subtle variation in the retinal mosaic that we have found in the case of *Drosophila* requires further testing"
    - about:: [[photoreceptor types]]

## Leads

Things the text reports of other work, not claims here; read them at their sources.

- Lab strains of *D. melanogaster* have 700 to 800 ommatidia in each eye: Wolff T, Ready DF. Pattern Formation in the Drosophila Retina. In: The Development of Drosophila Melanogaster. CSHL Press; 1993. pp. 1277–1326.
- Each ommatidium has eight photoreceptors R1 to R8, the six outer ones around R7 (above) and R8; the folded rhabdomeres hold the rhodopsins (Wolff and Ready 1993; Hardie RC, Functional Organization of the fly Retina, Progress in Sensory Physiology, Springer, 1985).
- All outer photoreceptors express Rh1, which "enables motion detection, facilitates vision in dim light, and contributes to colour vision": Zuker CS, Cowman AF, Rubin GM, Cell 1985;40:851–858; Schnaitmann C et al., Curr Biol 2013;23:2375–2382.
- y ommatidia 60 to 70% (Rh4 in R7, Rh6 in R8); p ommatidia 30 to 40% (Rh3 in R7, Rh5 in R8); Dy about 10%; odd-coupled about 6%; DRA with Rh3 in R7 and R8 for linearly polarised UV light: Bell ML, Earl JB, Britt SG, J Comp Neurol 2007;502:75–85; Chou WH et al., Development 1999;126:607–616; Fortini ME, Rubin GM, Genes Dev 1990;4:444–463 and Cell Tissue Res 1991;265:185–191; Mazzoni EO et al., PLoS Biol 2008;6:e97.
- The stochastic choice of p or y: Wernet MF et al., Nature 2006;440:174–180; Thanawala SU et al., Dev Cell 2013;25:93–105.
- Sexual dimorphism in photoreceptors of the housefly *Musca*, with higher spatial and temporal resolution in the male: Franceschini N, Hardie RC, Ribi W, Kirschfeld K, Nature 1981;291:241–244; Hardie RC, Cell Tissue Res 1983;233:1–21.
- Wavelength preference by photoreceptor subtype: Yamaguchi S, Desplan C, Heisenberg M, PNAS 2010;107:5634–5639.
- Not read: the supplementary tables (Additional file 1: counts of all ommatidia per retina; file 2: ommatidium number per strain and sex; files 3 to 6: the retinal mosaic maps; file 9: dorsal-ventral and anterior-posterior tests). The Scanning electron micrograph (Figure 6B) relating the equator to landmarks on the head capsule is a figure and was not looked at.

## Unattended fetch

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1186/s12862-014-0240-x
- By Europe PMC's record: Sexual dimorphism and natural variation within and among species in the Drosophila retinal mosaic. *BMC evolutionary biology*, 2014. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC4268811.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC4268811.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `s12862-014-0240-x.pdf`: the journal's PDF, from https://link.springer.com/content/pdf/10.1186/s12862-014-0240-x.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 29 files, 8.9 MB. 15 are images (the article's figures among them).
- The other files: `12862_2014_240_MOESM10_ESM.pdf`, `12862_2014_240_MOESM11_ESM.csv`, `12862_2014_240_MOESM12_ESM.pdf`, `12862_2014_240_MOESM13_ESM.pdf`, `12862_2014_240_MOESM15_ESM.pdf`, `12862_2014_240_MOESM16_ESM.pdf`, `12862_2014_240_MOESM1_ESM.pdf`, `12862_2014_240_MOESM2_ESM.pdf`, `12862_2014_240_MOESM3_ESM.pdf`, `12862_2014_240_MOESM4_ESM.pdf`, `12862_2014_240_MOESM5_ESM.pdf`, `12862_2014_240_MOESM6_ESM.pdf`, `12862_2014_240_MOESM8_ESM.pdf`, `12862_2014_240_MOESM9_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Availability of supporting dataAll supporting data are included as additional files."

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/12862_2014_240_MOESM10_ESM.pdf` → `12862_2014_240_MOESM10_ESM.md` beside it: 128 characters from 1 pages; pages with almost no text: 1.
- `data/supplementary/12862_2014_240_MOESM12_ESM.pdf` → `12862_2014_240_MOESM12_ESM.md` beside it: 9,438 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM13_ESM.pdf` → `12862_2014_240_MOESM13_ESM.md` beside it: 6,622 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM15_ESM.pdf` → `12862_2014_240_MOESM15_ESM.md` beside it: 714 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM16_ESM.pdf` → `12862_2014_240_MOESM16_ESM.md` beside it: 619 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM1_ESM.pdf` → `12862_2014_240_MOESM1_ESM.md` beside it: 2,770 characters from 1 pages. Compared with the pages: 2026-11-18. The one page, by a helper: one value (541) moved to the row it belongs to; every other cell right. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/12862_2014_240_MOESM2_ESM.pdf` → `12862_2014_240_MOESM2_ESM.md` beside it: 102 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM3_ESM.pdf` → `12862_2014_240_MOESM3_ESM.md` beside it: 154 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM4_ESM.pdf` → `12862_2014_240_MOESM4_ESM.md` beside it: 190 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM5_ESM.pdf` → `12862_2014_240_MOESM5_ESM.md` beside it: 159 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM6_ESM.pdf` → `12862_2014_240_MOESM6_ESM.md` beside it: 126 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM8_ESM.pdf` → `12862_2014_240_MOESM8_ESM.md` beside it: 8,033 characters from 1 pages.
- `data/supplementary/12862_2014_240_MOESM9_ESM.pdf` → `12862_2014_240_MOESM9_ESM.md` beside it: 1,276 characters from 1 pages.
