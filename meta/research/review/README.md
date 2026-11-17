# Literature Review

This directory serves as a repository for relevant literature for research purposes.

## Structure

- Each subdirectory has an author-year (E.G. `zhao-2025`).
- Each directory has up to three subdirectories:
    - `paper`: For the original paper, and the markdown transcription (gitignored).
    - `data`: Any datasets associated with the paper (gitignored).
    - `repo`: Any repositories associated with the paper (gitignored).

- Each directory has a `README.md` (tracked) that says where each thing came from: the date fetched, the paper's DOI link, each repository's link and commit, each dataset's link and directory, and what was left out and why. `zhao-2025/README.md` is the pattern.

The research is listed in the `index.md` file.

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
```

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