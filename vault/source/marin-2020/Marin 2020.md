## Sources

Fetched: 2026-11-17, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2020.06.028
- By Europe PMC's record: Connectomics Analysis Reveals First-, Second-, and Third-Order Thermosensory and Hygrosensory Neurons in the Adult Drosophila Brain. *Current biology : CB*, 2020. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC7443704.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC7443704.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 0, of which displayed: 0
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 20 files, 70.5 MB. 14 are images (the article's figures among them).
- The other files: `mmc1.pdf`, `mmc2.csv`, `mmc3.csv`, `mmc4.csv`, `mmc5.zip`, `mmc6.pdf`.

### Data and code

- The article's own statement, as the file has it: "Resource AvailabilityLead ContactAll queries regarding EM reconstructions, software and algorithms should be directed to the Lead Contact, Gregory Jefferis (jefferis@mrc-lmb.cam.ac.uk).Materials AvailabilityAll plasmids and fly strains generated in this study are freely available upon request. Please contact Paul A. Garrity (pgarrity@brandeis.edu).Data and Code AvailabilityAll neuron reconstructions described in this study will be uploaded to a public CATMAID instance hosted by Virtual Fly Brain (https://fafb.catmaid.virtualflybrain.org/) following publication. Additionally, the skeletons and meshes have been deposited in Zenodo: https://doi.org/10.5281/zenodo.3879033. The full source code and documentation for natverse packages is available at https://github.com/natverse/ and http://natverse.org/."
- https://fafb.catmaid.virtualflybrain.org: named in the statement; not fetched.
- https://doi.org/10.5281/zenodo.3879033: Zenodo record 3879033: fetched into `data/zenodo-3879033/`: 1 files, 24 MB, each with the record's md5
- https://github.com/natverse/: named in the statement; not fetched.
- http://natverse.org/: named in the statement; not fetched.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/mmc1.pdf` → `mmc1.md` beside it: 26,688 characters from 21 pages. Compared with the pages: 2026-11-18. In part: pages 12 and 14 to 20 of 21, by a helper: 22 rows of Table S1 rebuilt, their cells having been shifted; one merged row of Table S2 split; Table S3 right. Not compared: the other pages (figures). The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/mmc6.pdf` → `mmc6.md` beside it: 146,045 characters from 42 pages. Compared with the pages: 2026-11-18. In part: pages 7, 8, 12, 15, 18, 19, 20 and 38 of 42, by a helper: every place the checker listed. Corrected: two tildes (∼80%, ∼20%), five degree signs, 1 μm where the text had 1 mm, the primes of 5′ and 3′, one merged row of Table S2. Table 1 and Table S2 right. Not compared: the other pages. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
