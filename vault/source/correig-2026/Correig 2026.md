## Sources

Fetched: 2026-11-18, by `uv run intake`, unattended. **Nothing here was looked at by a reader.** This is what the program fetched and what its checks reported.

### Paper

- Link: https://arxiv.org/abs/2610.10023
- By Europe PMC's record: Reply to Letter to the Editor: "Critical Appraisal of Caval Valve Implantation Procedure in 7 Cases of Torrential Tricuspid Regurgitation". *Anatolian journal of cardiology*, 2025. Open access: no.
- Directory: paper/
    - `2610.10023.pdf`: arXiv's PDF, from https://arxiv.org/pdf/2610.10023
    - `2610.10023.md`: the transcription, made from the PDF with `uv run transcribe pdf`. **Not compared with the pages**: a PDF's text can give signs, tables and formulas wrongly.
    - `source/2610.10023.eprint`: **the authors' TeX source**, from https://arxiv.org/e-print/2610.10023, unpacked in `source/unpacked/` (6 files). Nothing in it was run.
    - `2610.10023.source.md`: **the transcription to read for maths and tables**, made from the authors' LaTeX (`main.tex`) with `uv run transcribe tex`. Its maths and tables are the authors' own text, not read from the page. What the tool reported:
        - citations written as numbers: 41
        - citation keys that no bibliography has: 40
        -     SupplementalMaterial
        -     aso_mushroom_2014
        -     atanas_brain-wide_2023
        -     barabasi_genetic_2020
        -     bengochea_numerical_2023
        -     bullmore_economy_2012
        -     chen_data_based_2022

### Data and code

- The article's own statement, as the file has it: "The primary connectivity data used in this study are from the FlyWire FAFB v783 whole-brain connectome release [39]. The neuron annotations correspond to FlyWire annotations release v2.1.0, available at https://github.com/flyconnectome/flywire\_annotatio ns/releases/tag/v2.1.0. Supporting processed biological and randomized connectome graphs, the retinal-neuron coordinate mapping, trial-level prediction files, and numericaldiscrimination source-data tables are available on Zenodo [40] under a CC BY 4.0 license. No human or sensitive data were used. The custom code used in this study is publicly available without access restrictions. The exact version of the study-specific training, analysis, and figure-generation pipeline is available at https://github.com/eudald-seeslab/connectome/tree/93476a27692cc5a 2e8e4c0ea0f1ec398ab5ae50d. The exact version of the core connectome model and training infrastructure is available at https://github.com/eudald-seeslab/train-your-fly/t ree/733a8bdb80cb68089d63f8af803a6180c0c67405. The stimulus-generation tools are available at https://github.com/eudald-seeslab/cogstim/tree/3979e2b0377a17df32 9fbdb369f0012c23d7c222. - [1] L. K. Scheffer and I. A. Meinertzhagen, A connectome is not enough - what is still needed to understand the brain of drosophila?, Journal of Experimental Biology 224, jeb242740 (2021), https://journals.biologists.com/jeb/article-pdf/224/21/jeb242740/2110424/jeb242740.pdf. - [2] A. A. Atanas, J. Kim, Z. Wang, E. Bueno, M. Becker, D. Kang, J. Park, T. S. Kramer, F. K. Wan, S. Baskoylu, U. Dag, E. Kalogeropoulou, M. A. Gomes, C. Estrem, N. Cohen, V. K. Mansinghka, and S. W. Flavell, Brain-wide representations of behavior spanning multiple timescales and states in c. elegans, Cell 186, 4134 (2023), publisher: Elsevier. - [3] S. Dorkenwald, A. Matsliah, A. R. Sterling, P. Schlegel, S.-c. Yu, C. E. McKellar, A. Lin, M. Costa, K. Eichler, Y. Yin, W. Silversmith, C. Schneider-Mizell, C. S. Jordan, D. Brittain, A. Halageri, K. Kuehner, O. Ogedengbe, R. Morey, J. Gager, K. Kruk, E. Perlman, R. Yang, D. Deutsch, D. Bland, M. Sorek, R. Lu, T. Macrina, K. Lee, J. A. Bae, S. Mu, B. Nehoran, E. Mitchell, S. Popovych, J. Wu, Z. Jia, M. A. Castro, N. Kemnitz, D. Ih, A. S. Bates, N. Eckstein, J. Funke, F. Collman, D. D. Bock, G. S. X. E. Jefferis, H. S. Seung, and M. Murthy, Neuronal wiring diagram of an adult brain, Nature 634, 124 (2024), publisher: Nature Publishing Group. - [4] P. Schlegel, Y. Yin, A. S. Bates, S. Dorkenwald, K. Eichler, P. Brooks, D. S. Han, M. Gkantia, M. dos Santos, E. J. Munnelly, G. Badalamente, L. Serratosa Capdevila, V. A. Sane, A. M. C. Fragniere, L. Kiassat, M. W. Pleijzier, T. Stürner, I. F. M. Tamimi, C. R. Dunne, I. Salgarella, A. Javier, S. Fang, E. Perlman, T. Kazimiers, S. R. Jagannathan, A. Matsliah, A. R. Sterling, S.-c. Yu, C. E. McKellar, M. Costa, H. S. Seung, M. Murthy, V. Hartenstein, D. D. Bock, and G. S. X. E. Jefferis, Whole-brain annotation and multi-connectome cell ty"
- https://github.com/flyconnectome/flywire_annotatio: not cloned (it may be private or gone): https://github.com/flyconnectome/flywire_annotatio
- https://github.com/eudald-seeslab/connectome/tree/93476a27692cc5a: cloned into `repo/connectome/` at d6e6f101ad1c7c0cf3609d83c295755a696258c9 (2026-09-14), 105 MB, licence file `LICENSE`. Not run.
- https://github.com/eudald-seeslab/train-your-fly/t: cloned into `repo/train-your-fly/` at fec9439ae330c5838fe4301ceda1a9a6f4fab362 (2026-09-14), 6 MB, licence file `LICENSE`. Not run.
- https://github.com/eudald-seeslab/cogstim/tree/3979e2b0377a17df32: cloned into `repo/cogstim/` at 7eb4f13c717a171b1ce62b78945a6d1db47b8606 (2026-10-18), 2 MB, licence file `LICENCE`. Not run.
- https://journals.biologists.com/jeb/article-pdf/224/21/jeb242740/2110424/jeb242740.pdf: named in the statement; not fetched.

### Still wanted

- https://github.com/flyconnectome/flywire_annotatio: not cloned (it may be private or gone): https://github.com/flyconnectome/flywire_annotatio
