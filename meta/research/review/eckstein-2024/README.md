## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cell.2024.03.016
- Directory: paper/
    - `PMC11106717.xml`: the full text as JATS XML, from Europe PMC (`https://www.ebi.ac.uk/europepmc/webservices/rest/PMC11106717/fullTextXML`). It is the publisher's version ("Elsevier Sponsored Documents"), open access, CC BY.
    - `PMC11106717.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. All 140 formulas (22 displayed) are written as LaTeX from the XML's MathML, and every one parses. Citation numbers are in square brackets. It has the legends of the 13 figures, the key resources table and the list of supplements; it has no pictures.
    - `neurotransmitter-classification-…-melanogaster.pdf`: the journal's PDF (45 pages), fetched by the user in a browser. It is here for the figures. It was not transcribed: this journal's PDFs carry text that gets maths wrong, and the XML does not. Of 448 sentences of the transcription (60 letters or more, no formula), 425 are in the PDF's text letter for letter; the two of the rest that were looked at are sentences the PDF's text interrupts with a page foot or with lettering from a figure.

### Data and code

- Link: https://doi.org/10.5281/zenodo.10593546 ("Supplemental Files for Eckstein and Bates et al., Cell (2024)", version 2.0.0, 2024-05-09, CC BY 4.0)
- Directory: data/zenodo-10593546/ (12 files, 12.53 GB; each file's md5 compared with the record's)
    - `supplemental_data_1.csv` to `supplemental_data_4.csv`, `supplemental_data_6.csv`, `supplemental_data_7.csv`, `supplemental_data_5.zip`, `supplemental_data_8.tar.gz`: taken to be the paper's Data S1 to S8, by their numbers and by the columns of the first (`cell_type, known_nt, known_nt_source, evidence`, which is how the paper describes Data S1: the ground truth by cell type with its source). Data S7 is the predictions against known transmitters by cell type. The two archives were not unpacked (pictures, by the paper's description).
    - `synister_fw_mat571_t11_synapses.feather` (7.7 GB): the prediction for every synapse of FAFB-FlyWire.
    - `hemibrain-v1.2-tbar-neurotransmitters.feather.bz2` (443 MB): the same for the hemibrain.
    - `Neuprint_Synapses_manc_v1.ftr` (3.9 GB): the same for MANC.
    - `synister-master.zip`: the code of the classifier.
- Not there to fetch: six files of the record (`gt_2021-12-08_…csv`) are empty, 0 bytes, by the record's own listing.
- Not fetched from the article page: Document S1 (supplemental references; the XML's reference list is in the transcription) and the journal's own copies of Data S1 to S8.
