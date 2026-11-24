---
kind: source
key: currea-2023
title: "Measuring compound eye optics with microscope and microCT images"
authors: Currea JP, Sondhi Y, Kawahara AY, Theobald J
year: 2023
journal: Communications biology
doi: 10.1038/s42003-023-04575-x
stage: partial
text: paper/PMC9992655.md
conditions: Fixed heads of Drosophila mauritiana (one micro-CT scan, 979 ommatidia counted by the program) and D. melanogaster (micrographs and scanning electron micrographs); sex, age and temperature not stated; lens counts, lens diameters and interommatidial angles measured from anatomy, with no recording from a living eye. The other species (ants, two moths, a honeybee) are not the matter.
read: 2026-11-20, for the eye, from light to the motion detectors; the whole text (Introduction, Results, Discussion, Methods, Table 1 and the figure legends) was read, and the supplementary files were searched for the fly and held nothing on it; from the publisher's XML.
---
A method paper: two programs (ODA for 2D images, ODA-3D for micro-CT stacks) that find the ommatidia of a compound eye and measure their count, lens diameter, axis skew and the angle between neighbours. It was checked on ant eye moulds, D. melanogaster micrographs and scanning electron micrographs, D. mauritiana scans, and on moth and honeybee eyes. Of the points in hand it bears only on the eye's optics: the fly numbers are for D. mauritiana, a relative of D. melanogaster, and for the count and size of lenses, not for photoreceptors, the lamina, the medulla or motion.

## Conditions

- Animal: *Drosophila mauritiana* for the micro-CT (one specimen, collected by M. Kittelmann); *D. melanogaster* for 29 light micrographs (from Currea et al. 2018) and for scanning electron micrographs (5 specimens); *D. mauritiana* scanning electron micrographs (5 specimens). Strain, sex, age, temperature: not stated.
- Preparation: heads removed and fixed in Bouin's solution, dehydrated in ethanol, critical point dried for SEM; for micro-CT stained with iodine in ethanol and scanned at the TOMCAT beamline of the Swiss Light Source with a 16 keV beam. A dead, fixed head: no light response, no living eye.
- Spherical IO angle is from lens diameter over the radius of curvature, Δφ = D/R; anatomical IO angle comes from the program's axes: [[Currea 2023#^c10]].
- Table 1 reports means with standard deviation, and IO angle and skewness as median (interquartile range), as the Statistics section says.
- Only the compound eye's lenses are measured; nothing here is about the rhabdomeres, the cartridges of the lamina or any neuron.

## Claims

- Ommatidia each direct light onto photoreceptors, and an eye does not make many small images: the light of each is averaged into one functional pixel of the transduced image. ^c01
    - kind:: interpretation
    - where:: Introduction
    - quote:: "they generally do not produce a myriad of tiny images on the retina, but average into the functional pixels of the transduced image"
    - about:: [[ommatidial optics]]
    - note:: A statement about compound eyes in general, from the introduction, not a result on the fly.
- The number of ommatidia sets the number of images an eye can form, its spatial information capacity. ^c02
    - kind:: interpretation
    - where:: Introduction
    - quote:: "The number of ommatidia therefore determines the total number of images an eye can form, or its spatial information capacity"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - note:: General, not fly-specific.
- The micro-CT scan of one D. mauritiana eye gave 979 ommatidia by the program, against 975 counted by hand on the same scan; 957 ± 22.89 and 1018 are reported by two other studies. ^c03
    - kind:: measurement
    - where:: Table 1, Count; Results, µCT
    - quote:: "| Count                       | 979"
    - quote:: "975*, 957 ± 22.89<sup>[42]</sup>, 1018<sup>[43]</sup>"
    - quote:: "Automated ommatidia counts were 100.4% of the manual count on the same *D. mauritiana* scan"
    - about:: [[ommatidial optics]]
    - note:: D. mauritiana, not D. melanogaster, and one eye. The asterisk of the second row is not explained in the text.
- Facet lens diameter in the D. mauritiana scan was 17.69 ± 0.92 µm (mean ± standard deviation), within the 95 to 115% of two earlier measurements (15.37 ± 1.89 and 18.55 ± 1.07 µm). ^c04
    - kind:: measurement
    - where:: Table 1, Lens Diameter (µm); Results, µCT
    - quote:: "Lens Diameter (µm)          | 17.69 ± 0.92"
    - quote:: "95–115% for *D. mauritiana*<sup>[42],[43]</sup>"
    - about:: [[ommatidial optics]]
    - note:: D. mauritiana, one specimen. Diameter is the distance between adjacent lens centres: [[Currea 2023#^c11]].
- The angle between neighbouring ommatidia of the D. mauritiana eye, taken from the sphere of the lenses (D/R), was 3.31° (median, interquartile range 0.26°). ^c05
    - kind:: measurement
    - where:: Table 1, Spherical IO Angle (°)
    - quote:: "Spherical IO Angle (°)      | 3.31 (0.26)"
    - about:: [[ommatidial optics]]
    - note:: IO angle is the interommatidial angle. D. mauritiana, one specimen, fixed head.
- The angle between neighbouring ommatidia of the D. mauritiana eye, taken from the axes of the crystalline cones, was 3.87° (median, interquartile range 1.64°), and 3.85° by the model. ^c06
    - kind:: measurement
    - where:: Table 1, Anatomical IO Angle and Modeled IO Angle
    - quote:: "Anatomical IO Angle (°)     | 3.87 (1.64)"
    - quote:: "Modeled IO Angle (°)        | 3.85"
    - about:: [[ommatidial optics]]
    - note:: Our arithmetic: 3.31/3.87 = 0.86, which is the 86% the text gives for the spherical against the anatomical angle. The text does not say how the modeled angle is obtained beyond equation (1) and the lens diameter.
- The spherical estimate of the angle between neighbours reached 86% of the anatomical one in D. mauritiana. ^c07
    - kind:: measurement
    - where:: Results, µCT
    - quote:: "86% in *D. mauritiana*"
    - about:: [[ommatidial optics]]
- Axes of the D. mauritiana ommatidia are skewed from the surface normal by a median of 4.55° (interquartile range 7.02°), which reduces lens diameter by 0.3% and is called a minor skew from spherical alignment. ^c08
    - kind:: measurement
    - where:: Table 1, Skewness (°); Results, µCT
    - quote:: "Skewness (°)                | 4.55 (7.02)"
    - quote:: "The fly eye and both moth eyes showed ommatidial axes with minor skew from spherical alignment"
    - quote:: "0.3% in *D. mauritiana*"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - note:: The skew is wide (interquartile range larger than the median), so some ommatidia look well off the surface normal. The honeybee, not the fly, is the eye with strong skew.
- The ODA-3D maps give the azimuth and elevation of each ommatidial axis of the D. mauritiana eye, so that where each ommatidium looks is a table in the program's output, but no value for the fly's field of view is printed in the text. ^c09
    - kind:: observation
    - where:: Results, µCT; Figure 3a legend; Measuring ommatidia using µCT
    - quote:: "we map the azimuth (along the lateral-medial axis) and elevation (along the ventral-dorsal axis) angles of ommatidia and represent lens diameter with color"
    - about:: [[ommatidial optics]], [[retinotopic map]]
    - bears-on:: [[Q023 photoreceptor columns|Q023]]
    - note:: The map is for the spherical projection; the text says that this underestimates the visual field of the oval bee eye and reports a field of view only for the bee and not for the fly. The figure was not looked at.
- The interommatidial angle of a spherical eye is the lens diameter over the radius of curvature, on the assumption that all the ommatidial axes meet at one central point. ^c10
    - kind:: definition
    - where:: Introduction
    - quote:: "For spherical eyes, the IO angle is approximately: *Δφ* = *D*/*R*, where *D* is the ommatidial lens diameter and *R* is the radius of curvature, assuming the axes of all ommatidia converge to a central point"
    - about:: [[ommatidial optics]]
    - note:: The anatomical IO angle of the micro-CT pipeline is the hypotenuse of a horizontal and a vertical angle between neighbouring clusters: [[Currea 2023#^c12]].
- Ommatidial diameter is the average distance between a cluster of crystalline cone points and its adjacent neighbours, and the count is the number of clusters. ^c11
    - kind:: definition
    - where:: Figure 6d legend
    - quote:: "Ommatidial diameter corresponds to the average distance between clusters and their adjacent neighbors. Ommatidial count corresponds to the number of clusters."
    - about:: [[ommatidial optics]]
- The anatomical interommatidial angle is the hypotenuse of a horizontal and a vertical angle subtended by a pair of neighbouring clusters, found with each axis replaced by the average of a neighbourhood of clusters (radius of 5 diameters here). ^c12
    - kind:: definition
    - where:: Methods, Measuring ommatidia using µCT
    - quote:: "The process approximates a horizontal and vertical subtended angle for each cluster pair and calculates the total angle as their hypotenuse. We call this hypotenuse the anatomical IO angle."
    - quote:: "Here we used a radius of 5."
    - about:: [[ommatidial optics]]
    - note:: The averaging skews axes near the eye's edge towards the centre and so shrinks the estimated field of view; the program therefore uses the raw axes for the field of view and the averaged ones for the angles.
- Skewness is the angle between an ommatidium's ideal axis (from the plane through three neighbouring centres) and its anatomical axis (found from the ellipsoid of its cluster). ^c13
    - kind:: definition
    - where:: Methods, Measuring ommatidia using µCT
    - quote:: "The angular difference between ideal and anatomical axes estimates anatomical skewness."
    - about:: [[ommatidial optics]]
- The program's lens counts on the D. melanogaster light micrographs were 100 ± 4% of the manual counts (29 flies), and its diameters 95 ± 2%. ^c14
    - kind:: measurement
    - where:: Results, Microscope images
    - quote:: "automated counts were 100 ± 4% and diameters 95 ± 2% of those taken by hand"
    - about:: [[ommatidial optics]]
    - note:: A result about the method, not the fly: it says how far the program's counts and diameters can be trusted. Counts are of ommatidia in one view of the eye, so the ones round the edge are partly missed. No absolute count for D. melanogaster is printed.

## Leads

- The angle between neighbouring ommatidia of D. melanogaster: "on average 4.5° and as low 3.4°", from Gonzalez-Bellido PT, Wardill TJ, Juusola M. Compound eyes and retinal information processing in miniature dipteran species match their specific ecological demands. PNAS 108:4224-4229 (2011), doi 10.1073/pnas.1014438108. The text compares its D. mauritiana value of 3.9° with it.
- D. mauritiana ommatidia counts and lens diameters: Posnien N, et al. Evolution of Eye Morphology and Rhodopsin Expression in the Drosophila melanogaster Species Subgroup. PLOS ONE 7:e37346 (2012); Torres-Oliva M, et al. Differences in orthodenticle expression promote ommatidial size variation between Drosophila species (preprint, 2021, doi 10.1101/2021.03.17.435774).
- Micrographs of the 29 D. melanogaster eyes: Currea JP, Smith JL, Theobald JC. Small fruit flies sacrifice temporal acuity to maintain contrast sensitivity. Vis. Res 149:1-8 (2018), doi 10.1016/j.visres.2018.05.007.
- The neural superposition eye and what it demands of the optics: Stavenga DG. The neural superposition eye and its optical demands (reference list; not read here), and the two-dimensional lattice of IO angles, Stavenga 1979 (cited for Fig. 3c).
- Hyperacute vision from photoreceptor microsaccades: Juusola M, et al. Microsaccadic sampling of moving image information provides Drosophila hyperacute vision. eLife 6 (2017), doi 10.7554/eLife.26117.
- Supplementary files: Supplementary Fig. 1 is a description of the program's windows; no fly data. The third supplementary file holds pictures only.

## Unattended fetch

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s42003-023-04575-x
- By Europe PMC's record: Measuring compound eye optics with microscope and microCT images. *Communications biology*, 2023. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC9992655.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC9992655.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC9992655.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s42003-023-04575-x.pdf`: the journal's PDF, from https://www.nature.com/articles/s42003-023-04575-x.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 18 files, 14.2 MB. 15 are images (the article's figures among them).
- The other files: `42003_2023_4575_MOESM1_ESM.pdf`, `42003_2023_4575_MOESM2_ESM.pdf`, `42003_2023_4575_MOESM3_ESM.pdf`.

### Data and code

- The article's own statement, as the file has it: "Code availabilityThe ODA module, written in Python, is available for download: www.github.com/jpcurrea/ODA/. The version of the package used in this paper is available in our online dataset at 10.6084/m9.figshare.2152114261. Data availabilityAll datasets and code are freely available at 10.6084/m9.figshare.2152114261. The image stack of the µCT data for the A. mellifera scan was drawn from Taylor et al. (2018)37 and is available at https://www.morphosource.org/Detail/ProjectDetail/Show/project_id/64662."
- http://www.github.com/jpcurrea/ODA/: cloned into `repo/ODA/` at f71606d6f160e97d601cb6e75a0394df1407c3cb (2024-10-09), 488 MB, licence file `LICENSE`. Not run.
- 10.6084/m9.figshare.2152114261: the figshare record did not answer (a collection, or gone)
- https://www.morphosource.org/Detail/ProjectDetail/Show/project_id/646: named in the statement; not fetched.
- https://www.morphosource.org/Detail/ProjectDetail/Show/project_id/64662: named in the statement; not fetched.

### Still wanted

- 10.6084/m9.figshare.2152114261: the figshare record did not answer (a collection, or gone)

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/42003_2023_4575_MOESM1_ESM.pdf` → `42003_2023_4575_MOESM1_ESM.md` beside it: 54,912 characters from 23 pages; 5 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: pages 12, 14, 15 and 19 of 23, by a helper. The correspondence with the reviewers. Five places: all right as they stood; nothing changed.
- `data/supplementary/42003_2023_4575_MOESM2_ESM.pdf` → `42003_2023_4575_MOESM2_ESM.md` beside it: 1,317 characters from 2 pages.
- `data/supplementary/42003_2023_4575_MOESM3_ESM.pdf` → `42003_2023_4575_MOESM3_ESM.md` beside it: 1 characters from 8 pages; pages with almost no text: 1, 2, 3, 4, 5, 6, 7, 8.
