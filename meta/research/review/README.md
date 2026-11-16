# Literature Review

## PDF to Text

To convert a pdf to text, use docling (which is installed in the project environment):

```sh
docling --pipeline vlm --vlm-model granite_docling --to md --image-export-mode referenced paper-name-here.pdf
```

Args:

- `--vlm-model granite_docling`: granite_docling is already the default preset whenever --pipeline vlm is set, so naming it is only for explicitness.
- `--image-export-mode referenced`: without this flag, images are embedded in the Markdown, as base64 as far as I know, which wastes an agent’s context. referenced writes image files next to the Markdown, and placeholder drops them. 
- Equations and tables: Granite Docling produces these itself; the model catalog gives DocTags as its output format, which Docling then converts to Markdown.

Note that docling vlm was added on mac with (seems to have installed a metal backend, so may not work on other architectures):

```sh
uv add 'docling[vlm]'
```