## Sources

Fetched: 2026-11-17

The index entry is for one table of this article, Supplementary Table 3. The article and the rest of what a plain fetch could get are here with it.

### The table

- `data/supplementary/41586_2024_7854_MOESM4_ESM.xlsx`: **Supplementary Table 3, "Connectome identities"** (26 kB), from the article page. Two sheets:
    - `FlyWire`: `ID_left`, `ID_right`, `Flywire Community Labels`, `cell type`, `Name in this study`;
    - `FANC+MANC`: `FANC_ID_left`, `FANC_ID_right`, `MANC_ID_left`, `MANC_ID_right`, `MANC_type`, `Name in this study`.
  Only the headings and the first three rows of each sheet were looked at.

### Paper

- Link: https://doi.org/10.1038/s41586-024-07854-7 (Sapkal et al., Neural circuit mechanisms underlying context-specific halting in Drosophila, Nature 2024)
- Directory: paper/
    - `PMC11446846.xml`: the full text as JATS XML, from Europe PMC. Open access, CC BY.
    - `PMC11446846.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. No formulas; the legends of all 16 figures (Extended Data among them); no pictures. Every caption of the XML is in it.
    - `s41586-024-07854-7.pdf`: the journal's PDF (33 pages), from https://www.nature.com/articles/s41586-024-07854-7.pdf. For the figures.
- Not compared with the PDF.

### Other supplementary files (the journal's)

- Directory: data/supplementary/, named as the article page names them:
    - `…MOESM2_ESM.xlsx`: Supplementary Table 1, experimental genotypes and sample sizes.
    - `…MOESM3_ESM.xlsx`: Supplementary Table 2, the source of all transgenic flies.
    - `…MOESM16_ESM.xlsx` to `…MOESM21_ESM.xlsx`: Source Data for Figs. 1 to 6.
    - `…MOESM22_ESM.xlsx` to `…MOESM31_ESM.xlsx`: Source Data for Extended Data Figs. 1 to 10.
    - `…MOESM1_ESM.pdf`: the Reporting Summary (4 pages). Not transcribed.
- Not fetched: Supplementary Videos 1 to 11 (`MOESM5` to `MOESM15`).
- None of these files was opened.

### Repo

- Link: https://github.com/bidaye-lab/Sapkal_et_al_2024
- Commit: 9393c33bc573000a4446cfc7ae1eb41885773aab (2024-06-17)
- Directory: repo/Sapkal_et_al_2024/ (48 MB)
- Licence: MIT. Not run.

### Data: the article's figure data on Edmond

- Link: https://doi.org/10.17617/3.OIX8RZ (CC0; version 2 of 2024-08-10; eight zip files, 210.9 GB)
- **One of the eight was taken**: `spiking_neural_network_model-1.0.0_(Fig-3,Fig-5,Ext_Fig_9,Ext_Fig_10).zip` (5,683,155,498 bytes), the paper's simulations with the connectome model, into `data/edmond-3.OIX8RZ/spiking_neural_network_model-1.0.0.zip`. Fetched 2026-11-17; its md5 is the one Edmond gives, `1d89c55f992dc5aad054dd2e7486df1f`. Not unpacked. By its listing: 3,615 entries, 7.9 GB unpacked; the model (`model.py`, notebooks, `environment.yml`), the connectivity and completeness tables of FlyWire version 630, 1,698 `.parquet` files of results and 1,684 `.pickle` files. The `.pickle` files are not to be opened with `pickle.load`, which runs code from the file.
- Not taken, 205 GB: `Figure-1.zip` (1.6 GB), `Figure-2.zip` (3.8 GB), `Figure-3.zip` (13.2 GB), `Figure-4.zip` (33.0 GB), `Figure-5.zip` (9.7 GB), `Figure-6.zip` (97.7 GB) and `Extended_Data_Figs.zip` (46.2 GB): the recordings and videos behind the figures. They are served to a plain fetch (`https://edmond.mpg.de/api/access/datafile/<id>`), so any of them can be had on request.

## Supplementary documents transcribed

By `uv run intake --supplementary`. **Not compared with the pages** unless its line says so: a PDF's text can give signs, tables and formulas wrongly, and a page that is a picture has no text. Each has its report beside it (`.report.txt`).

- `data/supplementary/41586_2024_7854_MOESM1_ESM.pdf` → `41586_2024_7854_MOESM1_ESM.md` beside it: 12,874 characters from 4 pages; 4 places to settle against the page. Compared with the pages: 2026-11-18. The places the checker listed, and no other page: page 3 of 4, by a helper. The journal's reporting form. Four dilutions: all right as they stood; nothing changed.
