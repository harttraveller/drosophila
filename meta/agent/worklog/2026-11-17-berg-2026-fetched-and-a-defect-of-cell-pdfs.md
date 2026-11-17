# Berg 2026 fetched, and a defect of Cell's PDFs found (2026-11-17)

The user asked for the next source, Berg 2026 (the article that describes the MaleCNS connectome), to be taken as far as possible without them, and then fetched what was left. Nothing was reviewed.

## Done without the user

- **Repositories.** `flyconnectome/2025malecns` at commit `67767d2` (2026-08-07, 648 MB), the same commit as the project's copy in `.local/reference/2025malecns/`; `funkelab/synister_malecns` at `5381502` (2025-02-14). No code run.
- **The release bucket `gs://flyem-male-cns` is public** and was listed and read over https. Fetched:
  - all eleven tables of `v1.0/connectome-data/flat-connectome/`, 31,318,683,398 bytes, every size equal to the bucket's listing. The three the project builds its graph from are byte for byte the same as the copies in `~/.drosophila/` (`cmp`). The other eight are new to the project: the two filtered graphs, the per-segment statistics, every synapse as a pair of points (three forms), every synapse point with its region (13 GB), and the transmitter prediction for every presynaptic site (2.65 GB).
  - the three synapse ground-truth CSV files, the five tables of best matches by shape (within MaleCNS mirrored, and against FlyWire 783) with their README, the neuPrint neuron table (4.65 GB) and the two column-pin tables, the bucket's two guides and two scene files.
  - for Hoeller 2026, the table of presynapses with receptive-field centres that paper points to (`auxiliary-data/retinotopy-tbars/`, 106.5 MB), into that source's folder.
- **Left in the bucket, with the reason, in the folder's README:** the rest of the neuPrint load tables (102 GB) and the neo4j database, the eight full shape-score matrices (81.5 GB), the image and segmentation volumes, the earlier releases, `versions-special/`. Not looked into: `fruitless-clones/`, `dsx-clones/`, the `…2mcns_meshes/` folders.
- **The project site's pages** saved as they were today. The release notes there date v1.0 to 2026-06-08 and give the licence as CC BY.
- The article is not in PMC and cell.com refuses a plain fetch; the preprint (doi:10.1101/2025.10.09.680999) was left, the journal's version being the one to read.

## After the user fetched the article and the supplemental files

- **The article** (39 pages): standard transcription in 9 seconds. 29 dashes restored. Six displayed equations were placeholders; all six were read from pictures of pages 34 and 36 and typed by hand (the two for the pseudo-layering of the flow graph, the four for the t statistic), a sentence the converter had moved was put back before the last of them, and the symbols in the sentences around them were typed as maths. `latex2mathml` parses all 18 maths spans. After the repairs every number of two or more characters is in the PDF's text.
- **The supplements:** `document-s1.pdf` is Figures S1 to S8 with legends (12 pages), `data-s1.pdf` is Data S1 (12 pages), `document-s2.pdf` is the article followed by the same 12 pages as `document-s1.pdf`. The first two were transcribed; what is in the PDFs' text and not in the transcriptions is lettering inside the figures. The paper names no supplemental table; Videos S1 to S3 were not fetched.
- Berg 2026 is ticked: five boxes now.

## A defect of Cell's PDFs: the text layer misreads the maths font

Found while reading the equations. In the text that a Cell PDF carries, characters set in the maths font come out as other characters:

- a decimal point as a colon: "p ≤ 0:1" for p ≤ 0.1 (checked against the page in Berg 2026, page 36, and Hoeller 2026, page 11);
- a comma as a semicolon: "(i = 1;…;8)", "(h0; v0)" (seen in Hoeller 2026; not yet checked against the page);
- a division slash as an equals sign: "SSres=SStot", "v = y= ̅3 √" (seen in Hoeller 2026; not yet checked against the page);
- a root sign after its argument, with a run of overline characters.

The standard pipeline copies the text layer, so the transcription has these too, and **the check of numbers against the text layer cannot see them**: both sides are wrong in the same way. A real ratio ("1:1 match", "1:200") has a real colon, so a blind replacement is not safe.

- Berg 2026: three decimal points corrected ("p ≤ 0:1" twice, "p ≤ 0:01"). No other sign of it was found there.
- Hoeller 2026, ticked yesterday, has it throughout the Methods and in a dozen p-values and effect sizes in the text: "Neff = 3:2 vs. Neff = 4:1", "p = 4:4× 10- 55", "πab 3 =2" for an area. **Its transcription is not right yet.** The next step is the same reading by eye as was done for Lappalainen 2024.
- Nern 2025 and Zhao 2025 are Nature PDFs; their colons are ratios ("1:200"), and Lappalainen 2024's inline maths was a different disorder, already corrected.

For the tool: after a Cell paper is transcribed, list every `digit:digit`, every `;` and `=` between symbols and every overline run, and settle each against the page.

No code changed; checks not run.

## Later the same day: Hoeller 2026's maths corrected

Nine places on pages 5, 11, 22, 26, 27, 28 and 30 of Hoeller 2026 were cut out as pictures and read. Every one bore the rule out, the two that had only been seen in the text included: the comma ("(i = 1,…,8)", "(h0, v0)", "(a, b)") and the slash ("v = y/√3", "πab√3/2", "R² = 1 − SS_res/SS_tot", "σ_i = FWHM_i/(2√(2 log 2))").

- **62 places corrected** in the transcription, each written as maths: 26 by exact match, once each (the coordinate definitions, the sums for the feature vector and for N_eff, the fit parameters, the area of a receptive field, R², the conversion from a width at half maximum, the medians and effect size of the Mann-Whitney test, the saturation value in a legend), and 36 by pattern (eight p-values with a power of ten of which one was in the exact matches, three "p = 0.0039", ten thresholds such as 5 × 10^-4, seven 10^-6, nine R²). Each pattern's matches were printed in context and read before and after.
- After it, no `digit:digit`, no overline run, no stray root sign and no "10- n" is left in the file, and `latex2mathml` parses all the maths spans.
- Not every p-value was looked at on its page: two were (pages 11 and 30), and the rest follow the same rule.
- What this changes for the review: the numbers of this paper that the earlier transcription gave with a colon were wrong as text though recognisable; the formula for the size of a receptive field was unrecognisable.
- The supplemental figures' transcription (a PDF made by another program) has no such places.

