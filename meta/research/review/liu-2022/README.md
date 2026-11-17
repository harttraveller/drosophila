## Sources

Fetched: 2026-11-17

### Paper

- Link: https://doi.org/10.1016/j.cub.2021.11.056
- Directory: paper/
- Fetched by the user in a browser (the journal's site refuses a plain fetch; what PMC holds, PMC8825683, is the authors' manuscript with no open licence, so Europe PMC gives no XML for it). 17 pages.
- The transcription was made with `uv run transcribe pdf`. Six dashes dropped at a line end were put back. **The text this PDF carries misreads its symbol font**, and the transcription had copied it; 31 places were corrected from pictures of the pages:
    - a minus sign came out as a character with no meaning: −40 mV (twice), −55 mV, −10 mV, and the exponents of two p-values (3.3 × 10^-13, 1.0 × 10^-43), whose multiplication sign came out as a "3";
    - a tilde the same way, eight times ("an ∼10-fold range", "∼45 mV above rest", "∼60 μm");
    - a mu came out as "m": ∼60 μm, 5 μm, 1 μm, synapses/μm² (four times), 0.6 μF/cm²;
    - an omega came out as "U": 17.2 kΩ cm², 350 Ω cm, 0.001 Ω cm;
    - r² (five times) and one accented name in the references.
  Looked at on the page: the three voltages, the first p-value, ∼60 μm, 5 μm, 1 μm, two of the four densities, and the line with 17.2 kΩ cm², 0.6 μF/cm² and 350 Ω cm. The rest follow the same rule and were not each looked at. These are the values of the paper's model, so they are worth a second look before use.

### Supplemental

- Link: the article page, as above. Fetched by the user in a browser.
- Directory: data/
    - `document-s1.pdf`: the supplemental figures and tables as printed (14 pages), with a transcription beside it (`document-s1.md`; five powers of ten that were written on the line were corrected; this PDF's text has its symbols right).
    - `document-s2.pdf`: the article followed by the supplemental information (31 pages). Not transcribed again.
    - `table-s2.xlsx`, `data-s4.xlsx`: Table S2 and Data S4 (subcellular anatomical details of the local neurons).
    - `data-s1.zip`, unpacked in `data-s1/`: Data S1, the matched and corrected morphologies (189 files, of them the `.swc` skeletons; the Mac's own files in the archive were left out).
    - `data-s2.zip`, `data-s3.zip`, unpacked in `data-s2/`, `data-s3/`: Data S2 (mean EPSP for each connection) and Data S3 (the simulated mEPSPs of Figure 5), one MATLAB `.mat` file each.

### Repo

- Link: https://github.com/txzliu/connectome_to_function
- Commit: 19d5a00e8b094741e810aafbefd1ec6d1b2931ce (2021-12-07)
- Directory: repo/connectome_to_function/ (38 MB)
- Licence: MIT. The NEURON model files and the Python that drives them. None of it was run.

### Code deposits (Zenodo), named in the paper's key resources table

Each file's md5 was compared with the record's. All CC BY 4.0, published 2021-11-20.

- https://doi.org/10.5281/zenodo.5716323, "Code to simulate NEURON models of Drosophila neurons": data/zenodo-5716323/ (seven files; the archived form of the repository above).
- https://doi.org/10.5281/zenodo.5716321, "Code to simulate 'barbell' model of Drosophila neurons": data/zenodo-5716321/ (three MATLAB files).
- https://doi.org/10.5281/zenodo.5711439, "Code and data for identifying biocytin fills of Drosophila lateral horn neurons with corresponding hemibrain skeletons": data/zenodo-5711439/ (an R script and `nblast_data.RData`, 592 MB). An `.RData` file is not to be opened with R's `load`, which can run code from it.

### Existing data the paper used

- Hemibrain connectome v1.1, through neuPrint.
- The recordings analysed are those of Jeanne et al. (the paper's reference 25).

### Tables, compared later (2026-11-17)

- By a helper agent, every row looked at on the page; edits checked (only table rows changed), and the comparison by program then finds every row of Table S1 on a line of the PDF.
- The article's key resources table: four web addresses that wrap had a space in them.
- `data/document-s1.md`: **Table S1 (66 rows) and Table S3 (156 rows: 13 cell types by 12 projection neurons) were rebuilt.** Each had been cut at the page breaks, with a data row turned into a header, and had rows run together: nine rows of Table S1 and 31 of Table S3 were typed again from the page; the other rows agreed with the page cell for cell. In eleven rows of Table S3 the PDF's text glues a density to the zero after it ("0.00180"); the page has two cells, as the table does.
