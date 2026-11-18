The user said to keep going and to stop and say what is needed of them. This covers the eleven sources that close the group "The model, its signs and its resting state" under "Start here". Nothing was reviewed.

## What could be fetched without the user

- **[[Pospisil 2024]]** (Nature, open): the XML from Europe PMC and its Markdown (53 formulas), the journal's PDF, the Supplementary Information, and the repository `dp4846/conn2eff` (commit `9781b03`). Complete; ticked.
- **[[Aimon 2023]]** (eLife, open): the XML and its Markdown, the journal's PDF (version 2, from eLife's file server; the article address itself returns a page for a browser), Supplementary file 1, and the two repositories `sophie63/Aimon2022` (`944c836`) and `sophie63/FlyLFM` (`bd25fcf`, 3.6 GB). Not the Dryad record: see below.
- **Shiu model code**: cloned (`91bdd1e`, the same commit as the copy in `.local/reference/`). The archive of raw simulation output the README points to (Edmond, doi:10.17617/3.CZODIW, `results.zip`, 4.5 GB) is being fetched; Edmond is a Dataverse and lists and serves files over its API without an account.
- **[[Beiran 2025]]**: only the Supplementary Information, which the journal's file server gives to anyone.

## What needs the user, and why

- **bioRxiv** ([[Scheffer 2025]], [[Li 2026]], [[An 2026]], [[Brunton 2026]]): the PDF and the XML both answer 429 to a plain fetch; bioRxiv's own API gives the metadata and the address of the XML but not the file. Europe PMC lists the four as preprints without full text.
- **[[An 2026]]** had no DOI in the index (a search service's link). Found through Europe PMC by its title: doi:10.64898/2026.09.19.752860.
- **Author manuscripts in PMC** ([[Beiran 2025]], [[Brezovec 2024]], [[Yaksi 2010]]; and [[Liu 2022]] before them): Europe PMC answers 500 for their XML, and the PDF addresses refuse a plain fetch. [[Beiran 2025]] is behind a subscription at the journal; the index had called it open.
- **[[Seki 2010]]**: not in PMC at all.
- **Dryad** ([[Aimon 2023]]'s data): the API lists the files and their checksums to anyone, but a download answers 401, "must have current bearer token". An account is asked for; that is theirs to ask, and it was not worked around.
- **DANDI 000727** ([[Brezovec 2024]]'s data, 610 GB): open, and not fetched without the user's word.

## The tool, three more things

Found by using it on these files; each has a test.

- A JATS file with no DOCTYPE (Nature's, from Europe PMC) was not known to docling as JATS, and the conversion produced nothing without an error. The copy is now given one, and a conversion that writes no Markdown is an error.
- A displayed formula set between paragraphs (Nature's files) was lost: loose text between paragraphs is dropped. It now gets a paragraph of its own. An accent wrapped in a row of its own is now read as an accent.
- Subscripts and superscripts of the running text were flattened ("rt" for r with subscript t, "10−6", "cm2"). They are now kept as `<sub>` and `<sup>`. The three XML transcriptions made so far ([[Eckstein 2024]], [[Pospisil 2024]], [[Aimon 2023]]) were made again with this.
- The report on a PDF now also lists the ligatures and signs of a LaTeX font that a PDF's text gives as arrows ("e↵ectome" for effectome), found in [[Pospisil 2024]]'s Supplementary Information.
- `uv run check python` passes.

## Left

- [[Pospisil 2024]]'s Supplementary Information has nine displayed formulas not transcribed and inline maths as its PDF's text gives it.
- [[Aimon 2023]]: 35 of 334 sentences of the XML's Markdown are not found letter for letter in the PDF's text; not looked into.
- [[Beiran 2025]]'s Supplementary Information is not transcribed (waits for the article).

## Later the same day

The archive of the Shiu model's raw output came down whole after one break: Edmond's transfer stopped at 3.8 of 4.5 GB (curl's exit 18), and `curl -C -` took it up from there; the md5 is the record's and the zip tests sound. Shiu model code is ticked: fifteen boxes.
