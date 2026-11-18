## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://doi.org/10.1016/j.cub.2025.12.024
- By Europe PMC's record: A neural connectivity atlas for fly flight control. *Current biology : CB*, 2026. Open access: no.
- Directory: paper/
    - `PMC12872070.xml`: the full text as JATS XML, from PubMed Central by NCBI's E-utilities.
    - `PMC12872070.md`: **the transcription to read**, made from that XML with `uv run transcribe jats`. What the tool reported:
        - formulas: 1, of which displayed: 1
        - formulas lost in the conversion: 0
        - figures and tables set apart from the text in the file, moved to its end: 7 (under the heading "Figures and tables (set apart from the text in the source file)")
        - figures and tables whose caption is not in the Markdown: 1
        -     Figure 1
        - MathML with no LaTeX: 0
        - maths that does not parse as LaTeX: 0

### Data and code

- The article's own statement, as the file has it: "RESOURCE AVAILABILITYLead contact:Correspondence should be addressed to Lead Contact, Bradley Dickerson (bdicker@princeton.edu).Materials availabilityThe genotypes of the driver lines generated in this study are listed in Fig 2. The parental genotypes used to generate the split-GAL4 lines can be found in the Key Resources Table. Data and code availabilityThe data presented in the paper were analyzed from CAVE materialization version 840 (v.840). Annotated connectivity matrices are available as Python Pandas data frames (https://pandas.pydata.org/) at GitHub (https://github.com/serene-da1/Dhawan-et-al-2025-). Links to public preMN and MN segmentations are available in a document in the GitHub repository. Scripts to recreate the analyses and figures in the paper, as well as scripts to recreate the connectivity matrices, are available at the GitHub repository for users authorized to interact with the CAVEclient. All analysis was performed in Python 3.9 using custom code, making extensive use of CAVEclient (https://github.com/seung-lab/CAVEclient) and CloudVolume to interact with data infrastructure, and the libraries Matplotlib, Numpy, Pandas, Scikit-learn, Scipy, statsmodel and VTK for general computation, machine learning and data visualization. Additional code is available at https://github.com/htem/FANC_auto_recon, providing additional tutorials, documentation for interaction with FANC and instructions for joining the FANC community."
- https://pandas.pydata.org/: named in the statement; not fetched.
- https://github.com/serene-da1/Dhawan-et-al-2025-: cloned into `repo/Dhawan-et-al-2025-/` at 970feb58f6ab28435340958df1c429fbc031758e (2025-06-02), 75 MB, no licence file. Not run.
- https://github.com/seung-lab/CAVEclient: cloned into `repo/CAVEclient/` at c57c15f55b6fe9c6dff5e8c6199df57b77b59c2d (2026-07-10), 8 MB, licence file `LICENSE`. Not run.
- https://github.com/htem/FANC_auto_recon: cloned into `repo/FANC_auto_recon/` at 80e61af5aa010b35fd80aa506c014bf481282d50 (2026-10-19), 372 MB, licence file `LICENSE`. Not run.

### Still wanted

- the supplementary files (1 listed in the article's XML)
- the article's PDF, for its figures (https://doi.org/10.1016/j.cub.2025.12.024): the text is in
