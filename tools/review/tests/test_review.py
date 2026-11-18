"""The repairs and conversions of the review tool, on small made-up inputs."""

import re
import zipfile
from pathlib import Path
from xml.etree.ElementTree import fromstring

import pytest
from drosophila_review import checks, dashes, intake, jats, tables, tex, textlayer
from drosophila_review.mathml import Converter

MML = 'xmlns="http://www.w3.org/1998/Math/MathML"'


def test_an_en_dash_at_a_line_end_is_put_back() -> None:
    text = "Salience modulates 20\u2013 \n30 Hz brain activity"
    markdown, restored = dashes.restore(text, "Salience modulates 2030 Hz brain activity")
    assert markdown == "Salience modulates 20-30 Hz brain activity"
    assert [(r.joined, r.restored) for r in restored] == [("2030", "20-30")]


def test_a_hyphenation_is_left_joined() -> None:
    text = "the lumi\ufffenance pathway and luminance again"
    markdown, restored = dashes.restore(text, "the luminance pathway and luminance again")
    assert markdown == "the luminance pathway and luminance again"
    assert restored == []


def test_a_compound_is_restored_when_the_pdf_writes_it_hyphenated_elsewhere() -> None:
    text = "a forward\ufffedirected graph; the forward-directed paths"
    markdown, _ = dashes.restore(text, "a forwarddirected graph; the forward-directed paths")
    assert markdown == "a forward-directed graph; the forward-directed paths"


def test_a_doi_keeps_its_letters() -> None:
    text = "https://doi.org/10.1038/s41586- \n024-07953-5."
    markdown, _ = dashes.restore(text, "https://doi.org/10.1038/s41586024-07953-5.")
    assert markdown == "https://doi.org/10.1038/s41586-024-07953-5."


def test_a_citation_range_set_against_a_word() -> None:
    text = "OFF sensitivity53\u2013 \n55 is consistent"
    markdown, _ = dashes.restore(text, "OFF sensitivity 5355 is consistent")
    assert markdown == "OFF sensitivity 53-55 is consistent"


def test_image_lines_are_not_touched() -> None:
    text = "pages 20\u2013\n30"
    line = "![Image](paper_artifacts/image_2030.png)"
    markdown, _ = dashes.restore(text, f"pages 2030\n{line}")
    assert markdown == f"pages 20-30\n{line}"


def test_a_number_the_pdf_lacks_is_reported() -> None:
    assert checks.numbers_absent("there were 123 flies", "there were 128 flies") != []
    assert checks.numbers_absent("there were 1,234 flies", "there were 1,234 flies") == []


def test_a_missing_line_is_reported() -> None:
    line = "The quick brown fox jumps over the lazy dog again"
    assert checks.lines_missing(line, "nothing of it") == [line]
    assert checks.lines_missing(line, "The quick brown fox jumps over the lazy dog again.") == []


def test_the_signs_of_a_misread_maths_font_are_listed() -> None:
    found = checks.suspects(
        "p ≤ 0:1 and πab 3 =2 with SSres=SStot at (h0; v0), below 10- 6 .\n\n<!-- formula-not-decoded -->"
    )
    assert found.formulas_left_out == 1
    assert len(found.colon_between_digits) == 1
    assert len(found.equals_between_letters) == 1
    assert len(found.semicolon_in_brackets) == 1
    assert len(found.power_of_ten) == 1


def test_the_signs_of_a_misread_symbol_font_are_listed() -> None:
    found = checks.suspects(
        "p = 3.3 3 10 \ufffd13 ), set to \ufffd55mV, capacitance (0.6 mF/cm 2 ), "
        "resistance (17.2 kU cm 2 ), resistivity (350 U cm), about \x1860 mm away."
    )
    assert len(found.lost_character) == 3
    assert len(found.three_for_times) == 1
    assert len(found.unit_with_m_or_u) == 4
    assert checks.suspects("Pech, U., Kreft, L. measured 3 ms and 5 mV in U.S. labs").total() == 0


def test_a_character_of_the_pdf_that_stands_for_nothing_is_reported() -> None:
    assert len(checks.unreadable_in_pdf("spanned an \x0110-fold range, lumi\ufffenance")) == 1


def test_maths_already_written_as_latex_is_not_a_suspect() -> None:
    assert checks.suspects("the ratio $a=b$ and a link https://x.org/a=b").total() == 0


def test_mathml_becomes_latex() -> None:
    converter = Converter()
    fraction = fromstring(
        f"<math {MML}><mi>c</mi><mo>=</mo><mfrac><mn>1</mn><msub><mi>S</mi><mi>n</mi></msub></mfrac>"
        f"<munder><mo>∑</mo><mrow><mi>s</mi><mo>∈</mo><mi>S</mi></mrow></munder>"
        f'<mover accent="true"><mi>y</mi><mo>ˆ</mo></mover></math>'
    )
    assert converter.latex(fraction) == r"c=\frac{1}{S_n}\sum_{s\in S}\hat{y}"
    greek = fromstring(f"<math {MML}><msub><mo>∫</mo><mi>α</mi></msub><mi>p</mi></math>")
    assert converter.latex(greek) == r"\int_\alpha p"
    assert converter.unknown == set()


def test_mathml_it_cannot_write_is_kept_as_unknown() -> None:
    converter = Converter()
    converter.latex(fromstring(f"<math {MML}><mglyph/><mi>ⅇ</mi></math>"))
    assert converter.unknown == {"<mglyph>", "ⅇ"}


def test_a_jats_article_keeps_its_formulas_and_brackets_its_citations(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<!DOCTYPE article PUBLIC "-//NLM//DTD JATS//EN" "JATS.dtd">\n'
        '<article xmlns:mml="http://www.w3.org/1998/Math/MathML"><body><p>about 53 hormones'
        '<xref ref-type="bibr" rid="b24"><sup>24</sup></xref> with value <inline-formula>'
        "<mml:math><mml:msub><mml:mi>x</mml:mi><mml:mi>i</mml:mi></mml:msub></mml:math>"
        '</inline-formula> as:<disp-formula id="fd1"><label>(Equation 1)</label><mml:math>'
        "<mml:mi>y</mml:mi><mml:mo>=</mml:mo><mml:mn>2</mml:mn></mml:math></disp-formula></p>"
        "</body></article>"
    )
    work = tmp_path / "work"
    work.mkdir()
    done = jats.convert(article, work, lambda copy: re.sub(r"<[^>]+>", "", copy.read_text()))
    assert "hormones[24]" in done.markdown
    assert "with value $x_i$ as:" in done.markdown
    assert r"$$y=2 \tag{Equation 1}$$" in done.markdown
    assert (done.formulas, done.displayed, done.tokens_lost, done.unknown) == (2, 1, [], [])
    assert (done.floats_moved, done.captions_missing) == (0, [])


def test_a_jats_file_that_declares_entities_is_refused(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<!DOCTYPE article [<!ENTITY x "y">]>\n<article><body><p>&x;</p></body></article>'
    )
    try:
        jats.convert(article, tmp_path, lambda copy: copy.read_text())
    except ValueError as error:
        assert "entities" in str(error)
    else:
        raise AssertionError("an entity declaration was accepted")


def test_a_jats_file_with_no_doctype_is_given_one(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<?xml version="1.0" encoding="UTF-8"?><article><body><p>text</p></body></article>'
    )
    work = tmp_path / "work"
    work.mkdir()
    jats.convert(article, work, lambda copy: copy.read_text())
    assert "<!DOCTYPE article PUBLIC" in (work / "article.xml").read_text()


def test_a_formula_set_between_paragraphs_is_kept(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<article xmlns:mml="http://www.w3.org/1998/Math/MathML"><body><sec><p>before</p>'
        '<disp-formula id="Equ1"><label>1</label><mml:math><mml:mover accent="true"><mml:mrow>'
        "<mml:mi>X</mml:mi></mml:mrow><mml:mrow><mml:mo>ˆ</mml:mo></mml:mrow></mml:mover>"
        "</mml:math></disp-formula><p>after</p></sec></body></article>"
    )
    work = tmp_path / "work"
    work.mkdir()
    done = jats.convert(article, work, lambda copy: re.sub(r"<[^>]+>", " ", copy.read_text()))
    assert r"$$\hat{X} \tag{1}$$" in done.markdown
    assert (done.tokens_lost, done.unknown) == ([], [])


def test_subscripts_and_superscripts_of_the_text_are_kept(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        "<article><body><p>below 10<sup>\u22126</sup> at <italic>r</italic><sub><italic>t</italic>"
        '</sub> in cm<sup>2</sup>, as shown<xref ref-type="bibr" rid="b1"><sup>1</sup></xref>'
        '<sup>,</sup><xref ref-type="bibr" rid="b2"><sup>2</sup></xref></p></body></article>'
    )
    work = tmp_path / "work"
    work.mkdir()
    done = jats.convert(article, work, lambda copy: re.sub(r"<[^>]+>", "", copy.read_text()))
    assert (
        "below 10<sup>\u22126</sup> at r<sub>t</sub> in cm<sup>2</sup>, as shown[1],[2]"
        in done.markdown
    )


def test_the_ligatures_of_a_latex_font_are_listed() -> None:
    found = checks.suspects("the e↵ectome, shu✏ed, of a D ⇥ D matrix")
    assert len(found.tex_font_symbol) == 3
    swapped = checks.suspects("| a | de昀椀ned from the 昀氀y's side |\n\nWritten by 王 and Li.")
    assert len(swapped.tex_font_symbol) == 2


def test_a_power_of_ten_with_no_gap_is_listed() -> None:
    found = checks.suspects(
        "about 1.5 × 107 synapses, p = 2 × 10-3, a rate of 10-3 and 10-15 mV, 10-20%"
    )
    assert len(found.power_of_ten) == 3
    assert checks.suspects("about $1.5 \\times 10^{7}$ and 10^-3").power_of_ten == []


def test_the_numbers_of_a_line_numbered_manuscript_are_taken_off() -> None:
    text = "1 A title\n2 with ratios of 0.59\u2013\n3 1.24, and held\ufffe4 out data\n5 and 12 flies\n6 end"
    plain = textlayer.without_line_numbers(text)
    assert (
        plain
        == "A title\nwith ratios of 0.59\u2013\n1.24, and held\ufffeout data\nand 12 flies\nend"
    )
    markdown, _ = dashes.restore(plain, "with ratios of 0.591.24, and heldout data")
    assert markdown == "with ratios of 0.59-1.24, and heldout data"


def test_a_text_that_is_not_line_numbered_is_left_alone() -> None:
    text = "12 flies were used\nin 3 groups\nof 4"
    assert textlayer.without_line_numbers(text) == text


def test_runs_of_line_numbers_in_the_markdown_are_taken_out() -> None:
    markdown = "1\n\n2\n\n3\n\n4\n\n5\n\n## Title\n\nText with 7 flies.\n\n42\n\nMore."
    cleaned, gone = textlayer.without_number_lines(markdown)
    assert cleaned == "## Title\n\nText with 7 flies.\n\n42\n\nMore."
    assert gone == 5


def test_a_range_of_decimal_numbers_is_put_back_whole() -> None:
    text = "ratios of 0.59\u2013\n1.24, and 591 elsewhere"
    markdown, _ = dashes.restore(text, "ratios of 0.591.24, and 591 elsewhere")
    assert markdown == "ratios of 0.59-1.24, and 591 elsewhere"


def test_figures_set_apart_from_the_text_are_moved_into_it(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<article xmlns:mml="http://www.w3.org/1998/Math/MathML"><body><p>text</p></body>'
        '<floats-group><fig id="F1"><label>Figure 1:</label><caption><p>Direct numerical '
        "simulations of the nerve cord at <inline-formula><mml:math><mml:mi>n</mml:mi></mml:math>"
        "</inline-formula> = 3.</p></caption></fig></floats-group></article>"
    )
    work = tmp_path / "work"
    work.mkdir()

    def body_only(copy: Path) -> str:
        text = copy.read_text()
        return re.sub(r"<[^>]+>", " ", text[text.index("<body>") : text.index("</body>")])

    done = jats.convert(article, work, body_only)
    assert jats.FLOATS_TITLE in done.markdown
    assert "simulations of the nerve cord at $n$ = 3." in done.markdown
    assert (done.floats_moved, done.captions_missing, done.tokens_lost) == (1, [], [])


def test_a_caption_that_does_not_come_through_is_listed(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<article><body><p>text</p><fig id="F2"><label>Fig. 2</label><caption><p>A legend the '
        "converter passes over entirely.</p></caption></fig></body></article>"
    )
    work = tmp_path / "work"
    work.mkdir()
    done = jats.convert(article, work, lambda copy: "text")
    assert done.captions_missing == ["Fig. 2"]


def test_an_accent_given_as_an_identifier_is_an_accent() -> None:
    math = fromstring(
        f"<math {MML}><mover><mrow><mi>w</mi></mrow><mi>ˆ</mi></mover><mo>⟂</mo><mi>v</mi></math>"
    )
    converter = Converter()
    assert converter.latex(math) == r"\hat{w}\perp v"
    assert converter.unknown == set()


def test_a_figure_inside_a_figure_is_set_after_it(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<article><body><sec><fig id="f1"><label>Figure 1.</label><caption><p>The parent legend '
        'of the figure.</p></caption><p><fig id="f1s1"><label>Figure 1-figure supplement 1.</label>'
        "<caption><p>The first supplement of the figure.</p></caption></fig>"
        '<fig id="f1s2"><label>Figure 1-figure supplement 2.</label><caption><p>The second '
        "supplement of the figure.</p></caption></fig></p></fig><p>after</p></sec></body></article>"
    )
    work = tmp_path / "work"
    work.mkdir()

    def top_level_only(copy: Path) -> str:
        root = fromstring(copy.read_text())
        section = root.find("body/sec")
        assert section is not None
        return " | ".join("".join(child.itertext()) for child in section)

    done = jats.convert(article, work, top_level_only)
    assert done.figures_unnested == 2
    assert done.captions_missing == []
    order = [done.markdown.index(word) for word in ("parent", "first", "second", "after")]
    assert order == sorted(order)


def test_latex_floats_are_numbered_through_a_supplement() -> None:
    source = (
        r"\begin{figure}\caption{One.}\label{fig:a}\end{figure}"
        r"\begin{equation}x=1\label{eq:a}\end{equation}"
        r"\appendix\setcounter{figure}{0}\setcounter{equation}{0}"
        r"\renewcommand{\thefigure}{S\arabic{figure}}\renewcommand{\theequation}{S\arabic{equation}}"
        r"\captionsetup[figure]{name=Supplementary Fig.,labelsep=bar}"
        r"\begin{figure}\caption{Two.}\label{fig:b}\end{figure}"
        r"\begin{equation}y=2\label{eq:b}\end{equation}"
        r"\begin{table}\caption*{\textbf{Supplementary Table 3.} Written by hand.}\end{table}"
    )
    numbering = tex.number_floats(source)
    assert numbering.labels == {
        "fig:a": ("figure", "1"),
        "eq:a": ("equation", "1"),
        "fig:b": ("figure", "S1"),
        "eq:b": ("equation", "S1"),
    }
    assert numbering.figures == ["Figure 1", "Supplementary Fig. S1"]
    assert numbering.equations == ["1", "S1"]
    assert numbering.tables == [""]


def test_latex_citations_and_references_become_numbers() -> None:
    numbering = tex.Numbering(labels={"fig:b": ("figure", "S1"), "eq:a": ("equation", "2")})
    numbers = tex.bibliography_numbers([
        (r"\bibitem{smith} A. \bibitem[x]{jones} B.", ""),
        (r"\bibitem{lee} C.", "S"),
    ])
    assert numbers == {"smith": "1", "jones": "2", "lee": "S1"}
    prepared, citations, missing, references = tex.prepare(
        r"As shown~\citep{jones,lee} and \cite{nobody} in \autoref{fig:b}B and \eqref{eq:a}, "
        r"\resizebox{\textwidth}{!}{%"
        "\n"
        r"\begin{tabular}{l}a\end{tabular}}",
        numbers,
        numbering,
    )
    assert "As shown [2, S1] and [?nobody] in Figure S1B and (2)," in prepared
    assert (citations, missing, references) == (2, ["nobody"], 2)
    assert r"\resizebox" not in prepared and prepared.rstrip().endswith(r"\end{tabular}")


def test_pandoc_output_is_finished_with_the_numbers() -> None:
    numbering = tex.Numbering(
        equations=["S1"], figures=["Fig. 2"], tables=["Supplementary Table 1", ""]
    )
    markdown = (
        "Text $`x_i`$ with a citation \\[3, S1\\].\n\n"
        "\\begin{equation}\n\\label{eq:a} F = m a\n\\end{equation}\n\n"
        '<figure id="fig:x">\n<img src="figures/a.png" />\n'
        "<figcaption><strong>A title.</strong> And <em>more</em>.</figcaption>\n</figure>\n\n"
        "| a | b |\n|---|---|\n| 1 | 2 |\n\nA caption that pandoc sets after its table.\n\n"
        "<table>\n<caption><strong>Supplementary Table 9.</strong> By hand.</caption>\n"
        "<tr><td>1</td></tr>\n</table>\n\nThe text goes on.\n"
    )
    done = tex.finish(markdown, numbering)
    assert "Text $x_i$ with a citation [3, S1]." in done
    assert r"$$F = m a \tag{S1}$$" in done
    assert "![Fig. 2](figures/a.png)\n\nFig. 2: **A title.** And *more*." in done
    assert "Supplementary Table 1: A caption that pandoc sets after its table." in done
    assert "<caption><strong>Supplementary Table 9.</strong> By hand.</caption>" in done
    assert "\n\nThe text goes on.\n" in done


def test_a_table_row_is_found_on_a_line_of_the_pdf_or_listed() -> None:
    lines = [
        tables.Line(1, "Driver line Cells Pairs"),
        tables.Line(1, "SS01562 DNg02 12"),
        tables.Line(1, "R42B02 DNg02, DNg03 36*"),
        tables.Line(1, "SS02624 DNg02 8"),
        tables.Line(1, "A caption that wraps over"),
        tables.Line(1, "two lines 7"),
    ]
    markdown = (
        "| Driver line | Cells | Pairs |\n|---|---|---|\n"
        "| SS01562 R42B02 | DNg02 DNg02, DNg03 | 12 36* |\n"
        "| SS02624 | DNg02 | 8 |\n"
        "| A caption that wraps over two lines | | 7 |\n"
    )
    (report,) = tables.compare(lines, markdown)
    assert report.rows == 4
    # the merged row is still "found" over two lines; the check that catches it is by count
    assert [r.markdown_line for r in report.not_found] == []
    good = "| SS01562 | DNg02 | 12 |\n| SS02625 | DNg02 | 8 |\n"
    (report,) = tables.compare(lines, good)
    assert [(r.markdown_line, round(r.found, 2)) for r in report.not_found] == [(2, 0.67)]
    assert [line.text for line in report.unaccounted] == []


def test_a_line_of_the_pdf_that_no_row_accounts_for_is_listed() -> None:
    lines = [
        tables.Line(2, "alpha 1 2"),
        tables.Line(2, "beta 3 4"),
        tables.Line(2, "gamma 5 6"),
    ]
    (report,) = tables.compare(lines, "| alpha | 1 | 2 |\n| gamma | 5 | 6 |\n")
    assert report.not_found == []
    assert [line.text for line in report.unaccounted] == ["beta 3 4"]


def test_a_latex_article_keeps_its_title_and_abstract(tmp_path: Path) -> None:
    main = tmp_path / "main.tex"
    main.write_text(
        r"\title{How much of \textit{fly} walking?}\begin{document}\maketitle"
        r"\begin{abstract}Short.\end{abstract}Body~\cite{a}."
        r"\begin{thebibliography}{9}\bibitem{a} A.\end{thebibliography}\end{document}"
    )
    seen: list[str] = []

    def fake_pandoc(latex: str) -> str:
        seen.append(latex)
        return "# Abstract\n\nShort.\n\nBody \\[1\\].\n"

    done = tex.convert(main, [], fake_pandoc)
    assert r"\section*{Abstract}Short." in seen[0] and "Body [1]." in seen[0]
    assert done.markdown.startswith(
        "# How much of fly walking?\n\n# Abstract\n\nShort.\n\nBody [1]."
    )
    assert (done.citations, done.keys_missing) == (1, [])


def test_what_would_make_docling_take_a_jats_file_for_xhtml_is_left_out(tmp_path: Path) -> None:
    article = tmp_path / "a.xml"
    article.write_text(
        '<!DOCTYPE article PUBLIC "-//NLM//DTD JATS" "JATS-archivearticle1-3.dtd">\n'
        '<article><processing-meta table-model="xhtml"/><body><p>Text.</p></body></article>'
    )
    work = tmp_path / "work"
    work.mkdir()
    seen: list[str] = []
    jats.convert(article, work, lambda copy: seen.append(copy.read_text()) or "Text.")
    assert "xhtml" not in seen[0]
    assert "<p>Text.</p>" in seen[0]


INDEX = """# Sources

#### [ ] Dorkenwald 2024

Dorkenwald S et al. Neuronal wiring diagram of an adult brain. *Nature*, 2024.

- **Link:** [doi:10.1038/s41586-024-07558-y](https://doi.org/10.1038/s41586-024-07558-y) · open (PMC11446842)
- **Data and code:** <https://github.com/seung-lab/FlyConnectome> (tutorials)
- **Also fetch, into the same folder:** **FlyWire.** *Zenodo*, 2024. [doi:10.5281/zenodo.10676866](https://doi.org/10.5281/zenodo.10676866)
  - A · dataset · open
- **Folder:** `dorkenwald-2024`
- A · article
- For: A1

#### [x] Stürner 2025, Table 3

A citation.

- **Link:** [a page](https://example.org/page) · open
- **Folder:** `sturner-2025`
- B · dataset

## Another section
"""


def test_the_index_is_read_and_a_source_is_ticked_or_given_what_is_wanted() -> None:
    first, second = intake.entries(INDEX)
    assert (first.name, first.mark, first.folder, first.kind, first.grade) == (
        "Dorkenwald 2024",
        " ",
        "dorkenwald-2024",
        "article",
        "A",
    )
    assert (first.doi, first.pmcid) == ("10.1038/s41586-024-07558-y", "PMC11446842")
    assert first.extra == [
        "https://github.com/seung-lab/FlyConnectome",
        "10.5281/zenodo.10676866",
        "https://doi.org/10.5281/zenodo.10676866",
    ]
    assert (second.mark, second.doi, second.link) == ("x", "", "https://example.org/page")
    assert intake.note_name(second.name) == "Sturner 2025 Table 3"
    wanted = intake.update_index(INDEX, first, ["the data: 9.9 GB", "a PDF."], "2026-11-18")
    assert "#### [ ] Dorkenwald 2024\n" in wanted
    line = "- **Still wanted (2026-11-18, after an unattended fetch):** the data: 9.9 GB; a PDF."
    assert f"(PMC11446842)\n{line}\n- **Data and code:**" in wanted
    done = intake.update_index(wanted, first, [], "2026-11-19")
    assert "#### [x] Dorkenwald 2024\n" in done
    assert "Still wanted" not in done
    assert done.endswith("## Another section\n")


def test_where_a_pdf_is_served_and_what_an_archive_may_hold(tmp_path: Path) -> None:
    assert intake.pdf_addresses("10.7554/eLife.231", "")[0].endswith("/00231/elife-00231-v3.pdf")
    assert intake.pdf_addresses("10.1038/s41586-024-07558-y", "") == [
        "https://www.nature.com/articles/s41586-024-07558-y.pdf"
    ]
    assert intake.pdf_addresses("10.1016/j.cell.2026.08.016", "") == []
    assert intake.pdf_addresses("10.48550/arxiv.2611.09930", "") == [
        "https://arxiv.org/pdf/2611.09930"
    ]
    good = tmp_path / "good.zip"
    with zipfile.ZipFile(good, "w") as made:
        made.writestr("figures/fig1.jpg", b"picture")
        made.writestr("table.xlsx", b"table")
    assert intake.safe_unzip(good, tmp_path / "out", 1000) == [
        ("figures/fig1.jpg", 7),
        ("table.xlsx", 5),
    ]
    bad = tmp_path / "bad.zip"
    with zipfile.ZipFile(bad, "w") as made:
        made.writestr("../outside.txt", b"x")
    with pytest.raises(ValueError, match="leaves the folder"):
        intake.safe_unzip(bad, tmp_path / "out2", 1000)
    assert not (tmp_path / "outside.txt").exists()


def test_the_availability_statement_of_an_article_and_its_addresses() -> None:
    xml = (
        b'<article xmlns:xlink="http://www.w3.org/1999/xlink"><body><sec><title>Results</title>'
        b"<p>See https://example.org/not-data.</p></sec></body><back>"
        b'<sec sec-type="data-availability"><title>Data availability</title><p>Data are at '
        b'<ext-link xlink:href="https://doi.org/10.5281/zenodo.123">Zenodo</ext-link> and code at '
        b"https://github.com/a/b.</p></sec>"
        b'<supplementary-material><media xlink:href="mmc1.pdf"/></supplementary-material>'
        b"</back></article>"
    )
    statement, links, files = intake.statement_and_links(xml)
    assert statement.startswith("Data availability")
    assert links == ["https://doi.org/10.5281/zenodo.123", "https://github.com/a/b"]
    assert files == ["mmc1.pdf"]
    assert intake.statement_and_links(b"not xml") == ("", [], [])


def test_an_address_is_read_without_what_ran_into_it() -> None:
    assert intake.clean_link("https://doi.org/10.5281/zenodo.19424913.The") == (
        "https://doi.org/10.5281/zenodo.19424913"
    )
    assert intake.clean_link("https://data.mendeley.com/datasets/dh4vghvtpm/1.•All") == (
        "https://data.mendeley.com/datasets/dh4vghvtpm/1"
    )
    assert intake.clean_link("https://github.com/a/b.") == "https://github.com/a/b"
    assert intake.clean_link("https://example.org/Data.zip") == "https://example.org/Data.zip"


def test_a_note_a_reader_wrote_is_kept_and_the_index_links_each_note(tmp_path: Path) -> None:
    report = (
        "## Sources\n\nFetched: 2026-11-18, by `uv run intake`, unattended. More.\n\n### Paper\n"
    )
    assert intake.written("", report) == report
    assert intake.written(report.replace("18", "17"), report) == report
    mine = "---\nkind: source\n---\nWhat a reader wrote.\n\n## Claims\n"
    once = intake.written(mine, report)
    assert once.startswith(mine.rstrip("\n"))
    assert "## Unattended fetch\n\nFetched: 2026-11-18" in once
    assert intake.written(once, report) == once
    (tmp_path / "a-2020").mkdir()
    (tmp_path / "a-2020" / "A 2020.md").write_text("x")
    index = "- **Folder:** `a-2020`\n- **Folder:** `b-2021`\n"
    linked = intake.with_notes(index, tmp_path)
    assert linked == "- **Folder:** `a-2020` \u00b7 [[A 2020]]\n- **Folder:** `b-2021`\n"
    assert intake.with_notes(linked, tmp_path) == linked


def test_what_is_still_wanted_is_listed_by_site() -> None:
    index = (
        "## Sources\n\n#### [ ] A 2020\n\nA. Title. 2020.\n\n"
        "- **Link:** [doi:10.1016/j.cub.2020.01.001](https://doi.org/10.1016/j.cub.2020.01.001)\n"
        "- **Still wanted (2026-11-18, after an unattended fetch):** the article itself "
        "(https://doi.org/10.1016/j.cub.2020.01.001): it is not in Europe PMC's open set and its "
        "publisher does not serve a plain fetch; https://doi.org/10.5061/dryad.x: not fetched: "
        "Dryad hands files out to a browser only.\n"
        "- **Folder:** `a-2020`\n- A · article\n\n"
        "#### [x] B 2021\n\nB. Title. 2021.\n\n- **Folder:** `b-2021`\n- B · article\n"
    )
    listed = intake.wanted_list(index)
    assert "## cell.com and sciencedirect.com (Elsevier) (1)" in listed
    assert "- A · A 2020 · `a-2020` · the article · https://doi.org/10.1016/j.cub.2020.01.001" in (
        listed
    )
    assert "Dryad hands files out to a browser only" in listed
    assert "B 2021" not in listed


def test_supplementary_documents_and_what_a_note_says_of_them(tmp_path: Path) -> None:
    folder = tmp_path / "a-2020"
    (folder / "data" / "supplementary" / "x").mkdir(parents=True)
    (folder / "data" / "zenodo-1").mkdir()
    one = folder / "data" / "mmc1.pdf"
    two = folder / "data" / "supplementary" / "x" / "s1.docx"
    for file in (one, two, folder / "data" / "zenodo-1" / "manual.pdf"):
        file.write_bytes(b"x")
    assert intake.documents(folder) == [one, two]
    assert intake.transcribed_section(folder) == ""
    one.with_suffix(".md").write_text("text " * 10)
    one.with_suffix(".report.txt").write_text(
        "wrote x\npages: 3; characters of text: 50; lines of Markdown: 1\n"
        "places to settle against the page: 2\n"
    )
    assert intake.by_product(one.with_suffix(".md"))
    assert intake.by_product(one.with_suffix(".report.txt"))
    assert not intake.by_product(one)
    section = intake.transcribed_section(folder)
    assert "- `data/mmc1.pdf` \u2192 `mmc1.md` beside it: 50 characters from 3 pages; 2 places" in (
        section
    )
    note = "## Sources\n\nText.\n"
    once = intake.with_transcribed(note, section)
    assert once.startswith("## Sources\n\nText.\n\n## Supplementary documents transcribed\n")
    assert intake.with_transcribed(once, section) == once
    assert intake.with_transcribed(once, "") == note


def test_a_comment_line_is_no_paragraph_break_and_a_font_command_is_no_citation(
    tmp_path: Path,
) -> None:
    main = tmp_path / "main.tex"
    main.write_text(
        "\\caption*{%\n    % a note to self\n    \\textbf{Shown:} a fly.}\n"
        "One line % with a remark\n\nNext paragraph, 5\\% of it.\n"
    )
    expanded = tex.expand(main)
    assert "\\caption*{\n    \\textbf{Shown:} a fly.}" in expanded
    assert "One line \n\nNext paragraph, 5\\% of it." in expanded
    source = "\\bibitem[{\\citenamefont{Fry et~al.}(2003)}]{Fry:03} Fry. See \\cite{Fry:03}."
    numbers = tex.bibliography_numbers([(source, "")])
    prepared, citations, missing, _ = tex.prepare(source, numbers, tex.Numbering())
    assert (citations, missing) == (1, [])
    assert "\\citenamefont{Fry et~al.}" in prepared
