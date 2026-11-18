## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://www.epfl.ch/labs/ramdya-lab/wp-content/uploads/2026/03/WangChen_Spotlight_bioRxiv_v1.pdf
- By Europe PMC's record: Reply to Letter to the Editor: "Critical Appraisal of Caval Valve Implantation Procedure in 7 Cases of Torrential Tricuspid Regurgitation". *Anatolian journal of cardiology*, 2025. Open access: no.
- Directory: paper/
    - `WangChen_Spotlight_bioRxiv_v1.pdf`: the journal's PDF, from https://www.epfl.ch/labs/ramdya-lab/wp-content/uploads/2026/03/WangChen_Spotlight_bioRxiv_v1.pdf
    - `WangChen_Spotlight_bioRxiv_v1.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **What was compared with the pages** (`WangChen_Spotlight_bioRxiv_v1.settled.txt`): 2026-11-18. Pages 3 and 10 to 19 of 29 (the first results page and the whole of the Methods), by helpers, and equations 7 to 17 a second time by the agent that ran the check: equations 1 to 20 written in (1 to 6 agree term for term with the PDF's own text); powers and units written as printed (10⁻⁴, mm², µN mm rad⁻¹, °C); the symbols of several Methods paragraphs written as maths; every cell of Table 1 right. Not compared: pages 1, 2, 4 to 9 and the references. Inline symbols elsewhere in the Methods are still flattened in places (a subscript on the line).

### Data and code

- The article's own statement, as the file has it: "``` Hardware design for Spotlight is available at https://github.com/NeLy-EPFL/spotlight-hardware. 753 The C++ code base for Spotlight real-time control, including embedded Arduino code, is available at https: 754 //github.com/NeLy-EPFL/spotlight-control. The Python code base for Spotlight-related tools that do 755 not run in real time, including calibration models and postprocessing scripts, are available at https:// 756 github.com/NeLy-EPFL/spotlight-tools. PoseForge is available at https://github.com/NeLy-EPFL/ 757 ``` poseforge. Code used to generate specific figures and videos presented in this paper is available 758 at https://github.com/NeLy-EPFL/spotlight-poseforge-paper. Hardware design for Spotlight is 759 licensed under CERN Open Hardware Licence Version 2-Strongly Reciprocal (CERN-OHL-S-2.0). All 760 software are licensed under GNU General Public License Version 3 (GPL-3.0). 761"
- https://github.com/NeLy-EPFL/spotlight-hardware: cloned into `repo/spotlight-hardware/` at d6875770f10b3dbe49b5669cc128699e8aec3b93 (2025-04-17), 19 MB, licence file `LICENSE`. Not run.
- https://github.com/NeLy-EPFL/: named in the statement; not fetched.
- https://github.com/NeLy-EPFL/spotlight-poseforge-paper: cloned into `repo/spotlight-poseforge-paper/` at d25939ce0c8573fe5a565dbf7f752188c074d3ab (2026-03-12), 8 MB, no licence file. Not run.
