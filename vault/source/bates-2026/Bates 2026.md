## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1038/s41586-026-10735-w
- By Europe PMC's record: Distributed control circuits across a brain-and-cord connectome. *Nature*, 2026. Open access: yes, licence cc by.
- Directory: paper/
    - `PMC13518251.xml`: the full text as JATS XML, from Europe PMC.
    - `PMC13518251.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 22, of which displayed: 14
        - formulas lost in the conversion: 0
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0
    - `PMC13518251.pdf`: PubMed Central's PDF of the article, from its public data set.
    - `s41586-026-10735-w.pdf`: the journal's PDF, from https://www.nature.com/articles/s41586-026-10735-w.pdf

### Figures and supplementary files

- Directory: data/supplementary/, Europe PMC's archive for the article, unpacked: 45 files, 100.7 MB. 16 are images (the article's figures among them).
- The other files: `41586_2026_10735_Fig10_ESM.webp`, `41586_2026_10735_Fig11_ESM.webp`, `41586_2026_10735_Fig12_ESM.webp`, `41586_2026_10735_Fig13_ESM.webp`, `41586_2026_10735_Fig14_ESM.webp`, `41586_2026_10735_Fig15_ESM.webp`, `41586_2026_10735_Fig16_ESM.webp`, `41586_2026_10735_Fig1_HTML.webp`, `41586_2026_10735_Fig2_HTML.webp`, `41586_2026_10735_Fig3_HTML.webp`, `41586_2026_10735_Fig4_HTML.webp`, `41586_2026_10735_Fig5_HTML.webp`, `41586_2026_10735_Fig6_HTML.webp`, `41586_2026_10735_Fig7_ESM.webp`, `41586_2026_10735_Fig8_ESM.webp`, `41586_2026_10735_Fig9_ESM.webp`, `41586_2026_10735_MOESM10_ESM.txt`, `41586_2026_10735_MOESM11_ESM.txt`, `41586_2026_10735_MOESM12_ESM.txt`, `41586_2026_10735_MOESM13_ESM.pdf`, `41586_2026_10735_MOESM1_ESM.pdf`, `41586_2026_10735_MOESM2_ESM.pdf`, `41586_2026_10735_MOESM3_ESM.txt`, `41586_2026_10735_MOESM4_ESM.txt`, `41586_2026_10735_MOESM5_ESM.txt`, `41586_2026_10735_MOESM6_ESM.txt`, `41586_2026_10735_MOESM7_ESM.txt`, `41586_2026_10735_MOESM8_ESM.txt`, `41586_2026_10735_MOESM9_ESM.txt`.

### Data and code

- The article's own statement, as the file has it: "Data availabilityData are freely accessible through multiple platforms. A general overview of the resource and links to these tools are available at the BANC portal (https://banc.community). FlyWire Codex319 (https://codex.flywire.ai/banc) provides an interactive web interface for exploring the BANC connectome, which enables users to search for neurons, visualize morphology, traverse synaptic pathways and download metadata such as cell-type annotations, neurotransmitter predictions and connectivity matrices. Volumetric EM data, including 3D neuron meshes and annotations, can be viewed at the BANC portal (https://ng.banc.community/view) or accessed programmatically via CAVE28. We used CAVE materialization v.626 (21 July 2025) for our preprint, and v.888 (17 April 2026) for the final print version. Static data and code dumps are also available for download from a DOI-minting repository, the Harvard Dataverse (10.7910/DVN/7WTH1N) and on a Google Storage Bucket (console.cloud.google.com/storage/browser/lee-lab_brain-and-nerve-cord-fly-connectome/). Note that this Harvard Dataverse version supersedes our previous Harvard Dataverse for the preprint216, v.626 (10.7910/DVN/8TFGGB). Direct downloads from the Harvard Dataverse and Google Storage Bucket include the following resources: the synaptic connectivity edgelist, NBLAST results of BANC neurons against hemibrain, FAFB, FANC and MANC as well as BANC all-by-all; neuronal L2 skeletons (made using: https://github.com/CAVEconnectome/pcg_skel); neuronal colorMIPs; influence scores; our aligned BANC metadata; template registrations; behavioural data for the BANC fly; and snapshots of our code. Ground-truth labels are available for neurotransmitters210 (10.5281/zenodo.20818141) and neuropeptides211 (10.5281/zenodo.20818143). Aligned image data and flat segmentation data for cells, nuclei and mitochondria are available on BossDB (DOI: 10.60533/boss-2025-941r, or URL: https://bossdb.org/project/bates_phelps_kim_yang2025). Schematics are available as vector graphics from GitHub (https://github.com/wilson-lab/schematics?tab=readme-ov-file). Please see Supplementary Information for a full list of the data and code resources we have made available, along with their web addresses. Code availabilityA comprehensive collection of community tools and software packages for working with the BANC dataset can be found at the project hub (https://banc.community) and the FlyWire Apps portal (https://flywire.ai/apps). All code developed for this project is open-source, publicly available and archived on the Harvard Dataverse repository (10.7910/DVN/7WTH1N). This archive contains the following repositories, also hosted on GitHub or Zenodo: the specific code used to perform the analyses and generate the figures for this manuscript (BANC-Project, 10.5281/zenodo.20350642)320; our data pre-processing pipeline post-proofreading for BANC, including skeletonization, neuron matching pipeline, neuron matching algorithms, metadata manag"
- https://github.com/htem/BANC-project: cloned into `repo/BANC-project/` at , 635 MB, no licence file. Not run.
- 10.7910/dvn/7wth1n: Dataverse (dataverse.harvard.edu): not fetched: 379 files, 499.2 GB, over the limit of 15 GB for one deposit
- https://banc.community: named in the statement; not fetched.
- https://codex.flywire.ai/?dataset=banc: named in the statement; not fetched.
- https://ng.banc.community/view: named in the statement; not fetched.
- http://console.cloud.google.com/storage/browser/lee-lab_brain-and-nerve-cord-fly-connectome/: named in the statement; not fetched.
- https://github.com/CAVEconnectome/pcg_skel: cloned into `repo/pcg_skel/` at d0178be10a5a037e5fc64b8f754ef560f7466ee3 (2025-04-14), 16 MB, licence file `LICENSE`. Not run.
- https://urldefense.proofpoint.com/v2/url?u=https-3A__bossdb.org_project_bates-5Fphelps-5Fkim-5Fyang2025&d=DwMGaQ&c=WO-RGvefibhHBZq3fL85hQ&r=05CZNFMizRthoqFifTbE5jUpMoumJjV40DQodPJ0Tr8&m=0sTP3wKkE0-xEeet1nhSHdRSv704wfZtKhngRVYIPBVHo-teqHuAJJjpgWZjhHzB&s=JteUoybGQSHuaKyXIwIHtCs-i2WIZdH9dfgEKLaaiEc&e=: named in the statement; not fetched.
- https://github.com/wilson-lab/schematics?tab=readme-ov-file: cloned into `repo/schematics/` at 6d1e167fc92363c8dd0b0a405a5e6bd91258cebe (2025-07-24), 36 MB, no licence file. Not run.
- https://codex.flywire.ai/banc: named in the statement; not fetched.
- 10.7910/DVN/8TFGGB: Dataverse (dataverse.harvard.edu): not fetched: 489 files, 251.9 GB, over the limit of 15 GB for one deposit
- 10.5281/zenodo.20818141: Zenodo record 20818142: fetched into `data/zenodo-20818142/`: 1 files, 11 MB, each with the record's md5
- 10.5281/zenodo.20818143: Zenodo record 20818144: fetched into `data/zenodo-20818144/`: 1 files, 8 MB, each with the record's md5
- https://bossdb.org/project/bates_phelps_kim_yang2025: named in the statement; not fetched.
- https://flywire.ai/apps: named in the statement; not fetched.
- https://pypi.org/project/banc/: named in the statement; not fetched.
- https://github.com/sjcabs/fly_connectome_data_tutorial: cloned into `repo/fly_connectome_data_tutorial/` at 85c66244cfb2c02b2442905c4428b42a0d8e6656 (2026-06-07), 598 MB, licence file `LICENSE`. Not run.
- 10.5281/zenodo.20350642: Zenodo record 20350642: fetched into `data/zenodo-20350642/`: 1 files, 1,335 MB, each with the record's md5
- 10.5281/zenodo.20350572: Zenodo record 20350572: fetched into `data/zenodo-20350572/`: 1 files, 2 MB, each with the record's md5
- 10.5281/zenodo.15999929: Zenodo record 21282630: fetched into `data/zenodo-21282630/`: 1 files, 2 MB, each with the record's md5
- 10.5281/zenodo.20350564: Zenodo record 20350564: fetched into `data/zenodo-20350564/`: 1 files, 2 MB, each with the record's md5
- 10.5281/zenodo.20350570: Zenodo record 20350570: fetched into `data/zenodo-20350570/`: 1 files, 0 MB, each with the record's md5
- 10.5281/zenodo.20350648: Zenodo record 20350648: fetched into `data/zenodo-20350648/`: 1 files, 66 MB, each with the record's md5
- 10.5281/zenodo.20350566: Zenodo record 20350566: fetched into `data/zenodo-20350566/`: 1 files, 14 MB, each with the record's md5

### Still wanted

- 10.7910/dvn/7wth1n: Dataverse (dataverse.harvard.edu): not fetched: 379 files, 499.2 GB, over the limit of 15 GB for one deposit
- 10.7910/DVN/8TFGGB: Dataverse (dataverse.harvard.edu): not fetched: 489 files, 251.9 GB, over the limit of 15 GB for one deposit

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2026_10735_MOESM13_ESM.pdf` → `41586_2026_10735_MOESM13_ESM.md` beside it: 205,780 characters from 48 pages. Compared with the pages: 2026-11-18. In part: pages 29, 44, 46 and 47 of 48, by a helper. The document is the correspondence with the reviewers. One formula written in (page 29) and the symbols of the paragraph before it; eight powers of ten written as printed (4.53x10⁻¹⁰ and the like). Not compared: the other pages. The helper's changes were compared with a copy kept from before: the prose is the same but for what is named here, every word it added is in the PDF's own text, and every formula parses.
- `data/supplementary/41586_2026_10735_MOESM1_ESM.pdf` → `41586_2026_10735_MOESM1_ESM.md` beside it: 35,938 characters from 10 pages.
- `data/supplementary/41586_2026_10735_MOESM2_ESM.pdf` → `41586_2026_10735_MOESM2_ESM.md` beside it: 0 characters.
