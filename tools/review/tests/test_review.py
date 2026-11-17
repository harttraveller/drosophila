"""The repairs and conversions of the review tool, on small made-up inputs."""

import re
from pathlib import Path
from xml.etree.ElementTree import fromstring

from drosophila_review import checks, dashes, jats, textlayer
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
