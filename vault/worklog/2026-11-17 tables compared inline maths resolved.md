The user asked for three things across the ticked folders: compare the tables with their pages, resolve the inline maths, and type the formulas of [[Pospisil 2024]]'s Supplementary Information. [[Pugliese 2026]] stays on its preprint: the user found no other copy. Nothing was reviewed.

## How it was done

- **A structured source where there is one.** That settles maths exactly, and it was looked for first.
    - The three arXiv preprints ([[Guan 2026]], [[Minnick 2026]], Özdil 2025) were converted from the authors' LaTeX with pandoc: inline maths, equations and tables are the authors' own text. Each has a `<id>.source.md` beside the PDF's transcription.
    - The three earliest papers ([[Zhao 2025]], [[Nern 2025]], [[Lappalainen 2024]]) had been transcribed from PDFs before the XML route was known. All three are open in Europe PMC; each now has a transcription from the publisher's XML. **For Lappalainen this also tested the hand-typing**: the 21 equations typed from the pages earlier are the same as the XML's, all 21.
    - No such source exists for [[Beiran 2025]], [[Li 2026]], [[Liu 2022]], or the supplements of [[Vaxenburg 2025]] and [[Pospisil 2024]] (Europe PMC, arXiv and the journals' pages were tried).
- **Pages read by helper agents, in parallel, where there is none.** Seven agents, each given a few files, a strict brief (edit only maths, or only tables; change only what is seen on the page; report every correction) and the scratch scripts for cropping pages. Their output was not taken on trust:
    - a program compared the prose of each file before and after, word for word: no agent changed anything but maths and tables;
    - a LaTeX parser reads every span they wrote;
    - a sample of what each reported was looked at on the page;
    - where the PDF's text allows it, rows were compared with it by program (the thesis's 132 statistics rows are letter for letter lines of the PDF).
- **[[Pospisil 2024]]'s supplement** was done by hand: eight numbered formulas (the ninth placeholder was a sentence of inline maths) and 51 inline spans.

## Two additions to `tools/review`

- `transcribe tex MAIN.tex`: pandoc over a LaTeX source, with what pandoc does not do: citations written as the bibliography's numbers, and figures, tables and equations numbered as LaTeX numbers them through a supplement's restart (pandoc counts straight through, so its "Figure 8" would have been the paper's "Figure S3"). Checked on the three preprints against their PDFs: the captions' numbers and the citation numbers agree, and every number in the result is in the PDF's text.
- `transcribe tables PAPER.pdf`: lists the table rows of a transcription whose words are not together on a line of the PDF. It is a list of places to look at and includes harmless ones (wrapped cells, headers, text the PDF gives without its underscores).
- Nine tests added (35 in the package). `uv run check python` passes. A slip on the way: `uv sync` without `--all-extras` took pytest out of the environment; it was put back with `uv sync --all-extras --all-groups`.

## What the comparison of tables found

The converter's usual faults, in about half the tables looked at: a table that continues over a page cut in pieces, with a data row turned into a header; neighbouring rows run together; a row merged into the next; cells shifted a column. No agent reported a wrong digit: every error was of structure. Rebuilt or mended: [[Liu 2022]] Tables S1 and S3 (40 rows typed again), [[Pugliese 2026]] Supplementary Tables 1, 9, 10, [[Vaxenburg 2025]] (twelve of 21 tables), [[Peek 2018]] (nine statistics tables, set sideways on the page and transposed), [[Azevedo 2024]] Tables A1 and A4, [[Lin 2014]]'s table of strains, [[An 2026]] (two), [[Kuo 2026]] (two), [[Li 2026]] Supplementary Table 2.

**[[Robie 2017]]'s supplemental tables were the largest case and were rebuilt from the PDF itself, not mended:**

- Table S1, the GAL4 lines of the screen: 197 pairs of rows had been run together. Rebuilt from the PDF's text, one printed row to a row: 2,206 rows, holding exactly the cells the converter's tables held.
- Table S6, the behaviour statistics: rows run together, and the PDF's text has a space wherever the page has an underscore in a name. Rebuilt by where each character stands on the page: 872 rows (871 distinct; the page prints one twice), the names with their underscores. One row was set by hand, where two names overprint on the page.
- Tables S2 to S5 and S7 are with a helper agent as this is written; see below.

## Corrections of substance found on the way

- [[Beiran 2025]]: three square roots lost by the text ("variance 2.4/ N" is 2.4/√N).
- [[Li 2026]]'s supplement: four more powers of ten ("∼ 1021" is ∼10^21).
- [[Robie 2017]]: four exponents in the count of bootstrap samples ("2; 205 2;205" is 2,205^2,205).
- [[Kuo 2026]]: a cell that had lost its end ("Δy = -0.15229").
- [[Nern 2025]]'s method for the eye's columns reads properly only in the XML transcription ("∑ σ l = i i lat 2" was σ_lat = √(Σ_i l_i²)).

## Left as it is, and said so in the READMEs

- [[An 2026]], [[Zhao 2025]] and one formula of [[Brezovec 2024]] print their maths as plain text on the page; nothing to restore.
- [[Azevedo 2024]]'s Table A2 is three pictures; not transcribed.
- Genotype superscripts in [[Lin 2014]]'s table are written with a space.

## Later: Robie 2017's Tables S2 to S5 and S7

- The helper agent finished. Table S2 (116 feature definitions): 95 entries had been run together inside code fences; all are separate, with 100 equations as LaTeX and the names' underscores back. Tables S3 to S5 compared, S4's second page and S5 mended. Table S7, printed sideways, rebuilt.
- Checked afterwards: Tables S1 and S6 are as they were rebuilt; every formula parses; each of S7's rows agrees with the PDF's text in its name and its last cell.
- **Several of Table S2's equations are printed with what look like slips**, and are typed as printed. The one looked at again: the speed of the body's centre, `velmag_ctr`, is printed as the root of a *difference* of two squares. If these definitions are ever used, take the sum.
