# Literature Review

This directory serves as a repository for relevant literature for research purposes.

## Structure

- Each subdirectory has an author-year (E.G. `zhao-2025`).
- Each directory has up to three subdirectories:
    - `paper`: For the original paper, and the markdown transcription.
    - `data`: Any datasets associated with the paper (gitignored).
    - `repo`: Any repositories associated with the paper (gitignored).

The research is listed in the `index.md` file.

## PDF to Text

### Dependency

Note that docling vlm was added on mac with (seems to have installed a metal backend, so may not work on other architectures):

```sh
uv add 'docling[vlm]'
```

### Conversion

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