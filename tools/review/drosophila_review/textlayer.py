"""The text a PDF carries, page by page."""

from pathlib import Path

import pypdfium2 as pdfium


def page_texts(pdf: Path) -> list[str]:
    """The text layer of each page, in page order. A scanned page gives an empty string."""
    document = pdfium.PdfDocument(pdf)
    try:
        return [document[i].get_textpage().get_text_range() for i in range(len(document))]
    finally:
        document.close()


def joined(pages: list[str]) -> str:
    return "\n".join(pages)
