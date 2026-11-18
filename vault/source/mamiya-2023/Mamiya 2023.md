## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.neuron.2023.07.009
- By Europe PMC's record: Biomechanical origins of proprioceptor feature selectivity and topographic maps in the Drosophila leg. *Neuron*, 2023. Open access: no.
- Directory: paper/
    - `PMC10644877.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC10644877.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 3, of which displayed: 1
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 9 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 0
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "RESOURCE AVAILABILITYLead contactFurther information and requests for resources and reagents should be directed to and will be fulfilled by the lead contact, John Tuthill (tuthill@uw.edu).Materials availabilityThe split-Gal4 driver lines generated in this study are available upon request from the lead contact. The underlying AD and DBD lines are listed in the key resource table and are available from the Bloomington Stock center.Data and code availabilitySingle-cell RNA-seq data for the FeCO cells have been deposited at GEO and are publicly available as of the date of publication. Accession numbers are listed in the key resource table. Calcium imaging data can be downloaded from the Tuthill lab website (www.tuthill.casa). The x-ray nanotomgraphy dataset can be downloaded from the Lee lab website (www.lee.hms.harvard.edu/resources) Analysis code used in this study is available at github.com/Tuthill-lab and a version of record can be found at DOI: 10.5281/zenodo.8137125. Any additional information required to reanalyze the data reported in this work paper is available from the Lead Contact upon request."
- http://www.tuthill.casa/: named in the statement; not fetched.
- http://www.lee.hms.harvard.edu/resources: named in the statement; not fetched.
- http://www.github.com/Tuthill-lab/: named in the statement; not fetched.
- 10.5281/zenodo.8137125: Zenodo record 8137125: fetched into `data/zenodo-8137125/`: 1 files, 4 MB, each with the record's md5

### Still wanted

- the supplementary files (7 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.neuron.2023.07.009): the text is in
