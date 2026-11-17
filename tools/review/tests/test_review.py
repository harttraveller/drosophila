"""The repairs and conversions of the review tool, on small made-up inputs."""

from xml.etree.ElementTree import fromstring

from drosophila_review import checks, dashes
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
