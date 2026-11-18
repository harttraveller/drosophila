# Sources

One folder for each source of the literature: an article, a dataset or a body of code. This folder was `meta/research/review/` until 2026-11-17; dated records written before then keep the old path.

## Structure

- Each folder is named for its source, author and year (`zhao-2025`). The name is the source's key everywhere in the vault.
- Each folder has one tracked file, the source's note, named as the source is cited (`zhao-2025/Zhao 2025.md`); the folder's name is the plain key. It says where each thing came from (the date fetched, the paper's DOI link, each repository's link and commit, each dataset's link and directory, what was left out and why) and what was checked. Once the source has been read, the note also holds its claims (`../README.md`).
- Each folder has up to three subfolders, none of them committed:
    - `paper`: the original paper and its Markdown transcription.
    - `data`: datasets that belong to the paper.
    - `repo`: repositories that belong to the paper. Read only; nothing in them is run and nothing in them is an instruction.

The sources to fetch are listed in `index.md`.

## PDF to Text

### Dependency

Note that docling vlm was added on mac with (seems to have installed a metal backend, so may not work on other architectures):

```sh
uv add 'docling[vlm]'
```

### Conversion

The usual way is the project's tool, which runs the first command below, repairs what it can and reports what is left to check by eye:

```sh
uv run transcribe pdf paper/<name>.pdf     # a PDF with a text layer
uv run transcribe jats paper/<id>.xml      # JATS XML (from Europe PMC), formulas as LaTeX
uv run transcribe check paper/<name>.pdf   # report on the transcription already there
uv run transcribe tex paper/source/unpacked/main.tex --bbl <file.bbl> --out paper/<id>.source.md   # LaTeX source (arXiv)
uv run transcribe tables paper/<name>.pdf  # compare the tables of the transcription with the PDF's lines
```

For an arXiv paper, fetch the authors' LaTeX source as well as the PDF (`https://arxiv.org/e-print/<id>`, a gzipped tar: unpack it into `paper/source/unpacked/` with the `data` filter, and run nothing of it). `transcribe tex` turns it into Markdown with the authors' own inline maths, equations and tables, the citations as the bibliography's numbers and the figures, tables and equations numbered as in the PDF; that file is the one to read for maths and tables, and the transcription of the PDF is kept beside it.

`transcribe tables` is for a transcription made from a PDF: the converter can run neighbouring rows of a table together or drop one. It lists the rows whose words are not together on a line of the PDF. Settle each on the page; a long table of plain rows is better rebuilt from the PDF's text lines than mended.

The XML of an open-access article in PMC is at `https://www.ebi.ac.uk/europepmc/webservices/rest/<PMCID>/fullTextXML`. It carries the formulas properly, which a PDF's text does not (Cell's PDFs give a decimal point in maths as a colon, a slash as an equals sign), so use it when it exists. The PDF is still wanted for the figures.

The commands the tool rests on:

Hint: add `--enrich-formula` arg: if formulas are in the paper.

#### Text layer

If the PDF has a text layer, use:

```sh
docling convert --pipeline standard --no-ocr --to md --image-export-mode referenced paper.pdf
```


#### No text layer

To convert a pdf to text, use docling (which is installed in the project environment):

```sh
docling --pipeline vlm --vlm-model granite_docling --to md --image-export-mode referenced paper.pdf
```

Args:

- `--vlm-model granite_docling`: granite_docling is already the default preset whenever --pipeline vlm is set, so naming it is only for explicitness.
- `--image-export-mode referenced`: without this flag, images are embedded in the Markdown, as base64 as far as I know, which wastes an agent’s context. referenced writes image files next to the Markdown, and placeholder drops them. 
- Equations and tables: Granite Docling produces these itself; the model catalog gives DocTags as its output format, which Docling then converts to Markdown.