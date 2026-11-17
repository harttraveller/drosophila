# An 2026, Brunton 2026, Beiran 2025; and manuscripts with numbered lines (2026-11-17)

The user fetched the three papers, cloned their repositories, and asked whether the three can be ticked. Nothing was reviewed.

## A manuscript with a number before every line

An 2026 is set that way, as many preprints are. Two things went wrong, and the tool's report showed only the second:

- **The converter set the margin numbers down as paragraphs of their own**: 734 lines of the first transcription, of 1,721, held nothing but a line number.
- **The dash repair could not see a dash at a line end**, because in the PDF's text the next line begins with its number: "0.59–" then "263 1.24". So "0.591.24" stood for 0.59-1.24, "0.390.40" for 0.39-0.40, "348361" for 348-361: seven ranges, five of them results. The report did list them, as numbers the PDF's text lacks.

`tools/review` now takes the numbers off (`textlayer.py`), in the PDF's text before the checks and in the Markdown after the conversion:

- A line's number counts as one only if it follows on from the numbered line before it or leads on to the one after, pair by pair. The first two versions kept a running count and were put off for the rest of the paper by one stray number (a tick of an axis; a "1"), which is why the first two tries changed almost nothing.
- A text is treated as numbered only if half its lines start with a number and four fifths of those chain.
- The dash repair keeps a decimal number whole ("0.59", not "59"), or the range could not have been matched.
- Five tests. After it: 16 dashes restored in An 2026, and the only numbers the PDF's text lacks were two line numbers that had got in before tables, taken out by hand.

## The three sources

- **An 2026**: PDF (33 pages, "Preprint v2"), repository `aikian/flylite` (`cba2afa`, MIT). No data of its own. Ticked.
- **Brunton 2026**: PDF (6 pages, no formulas), repository `Brunton-Lab/DigitalSphinx2026` (`fd40f45`, GPL-3.0), which holds the one supplementary item, a video. Ticked.
- **Beiran 2025**: the PDF is the authors' manuscript from PMC, by its page heads; the README says so. The Zenodo record (doi:10.5281/zenodo.16618353) was fetched as its zip with the md5 checked, and the user's unpacked copy has the same 128 names and sizes. Repository `emebeiran/connconstr` (`f5f397b`). **Its 30 displayed formulas, and the 8 of its supplementary information, are not transcribed**; the README says to read them from the PDF. Ticked, on the ground that everything is in the folder; the typing is left for the review of that paper.
- Fourteen boxes ticked.

`uv run check python` run after the changes to the tool.

## Later: Beiran 2025's equations typed after all

The user confirmed that the PMC manuscript is the only version to be had, and asked for the equations now, "otherwise it will be forgotten". Done.

- A band of each page around every equation number was cut out as a picture (found by the number standing on a line of its own in the PDF's text) and read: 18 pictures for the article, 5 for the supplement.
- **Article: 31 numbered equations**, where the transcription had 30 placeholders. The thirty-first was equation (3), which the converter had kept as a picture; its number stood on a line of its own after the following sentence. All typed, each with its number as a tag.
- **Supplementary information: 8 numbered equations**, of which two matrices had been set down together before the words that separate them.
- `latex2mathml` parses all 40 maths spans. Each was read against the page as it was typed, once.
- As printed, and left so: equation (21) has a transpose on its last factor; the supplement has a broken figure reference.
- Not done: the inline maths of both files, which has its subscripts on the line.

