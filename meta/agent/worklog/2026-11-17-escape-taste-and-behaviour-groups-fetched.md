# The last three groups of "Start here" fetched (2026-11-17)

The user asked to move on while a download ran. Everything a plain fetch could get for "Escape and flight", "Taste and the antenna" and "What a real fly does" (eleven sources) was fetched, transcribed and written up. Nothing was reviewed.

## What was learnt about fetching

- **Europe PMC serves an article's figures and supplementary files as one zip**: `https://www.ebi.ac.uk/europepmc/webservices/rest/<PMCID>/supplementaryFiles`. For an article transcribed from XML with no PDF to be had (a bioRxiv preprint, an author's manuscript) this is where its figures come from as pictures: used for Kuo 2026 and Lin 2014. For Namiki 2022 the zip came back with one empty file, so it is not to be relied on without looking inside.
- Europe PMC's search by DOI (`…/rest/search?query=DOI:"…"&format=json`) says in one call whether a source is in PMC and open; an author's manuscript marked open (Namiki 2022, Lin 2014) does give XML, one marked not open (Iyengar 2014) does not.
- PLoS serves the PDF and each supplementary file to a plain fetch; a university's thesis repository did too (its page names the PDF in `citation_pdf_url`).
- Mendeley Data and Princeton's data repository do not: the first lists no files, the second asks for a browser.

## The eleven sources

- **Ticked (five):** Peek 2018 (the thesis, 144 pages; its 21 displayed formulas typed by hand from the pages), Kuo 2026, Jaeger 2018, Lin 2014, Hampel 2020. The last four are from the publisher's or PMC's XML, with supplementary files, and Kuo's repository.
- **In place but for something the user must fetch:** Namiki 2022 (text from XML; the PDF, the supplemental file and the Mendeley dataset are wanted), McKenzie-Smith 2025 (article, supplement and code in; the data deposit, which is the thing wanted, is behind a browser check), von Reyn 2014 (the journal's Supplementary Information in; the article is for subscribers), Robie 2017 (the BABAM data files and repository in, the 26 GB anatomy archive being fetched; the article is wanted).
- **Nothing to be had by a plain fetch:** Iyengar 2014, Dallmann 2026.
- 35 boxes ticked, one marked not obtainable.

## Later: what the user fetched

- **von Reyn 2014**: the journal's PDF. Its eight displayed formulas (the looming stimulus, the threshold model) were typed by hand from the pages. Ticked: 36 boxes.
- **Iyengar 2014**: the authors' manuscript from PMC, transcribed, clean. It refers to supplementary material on its PMC page, which is not in the folder. Not ticked.
- **Namiki 2022**: the journal's PDF and the Mendeley dataset. The PDF's text has the symbol-font defect of its journal, and the transcription from PMC's XML does not, so the PDF is kept for its figures only and its own transcription was not kept. The supplemental file is still wanted. Not ticked.
- **McKenzie-Smith 2025**: the deposit is handed out file by file through Globus and is over 100 GB. The user asked what it is wanted for. One of the three files that had arrived was opened: the behaviour labels, which are what a time budget needs, are 0.7 MB of a 2.15 GB file; the rest is the body-point tracks. The user was advised to stop at three flies, and asked for one file's download address to try reading the labels of the others remotely. For the record of that first look only (one fly, 80 hours, not a result): idle 37%, locomotion 13%, fore-leg grooming 15%.
