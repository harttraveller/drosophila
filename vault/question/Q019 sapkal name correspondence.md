---
id: Q019
title: Do the MaleCNS types match the neurons named in Sapkal et al. 2024?
status: open
opened: 2026-11-14
kind: literature
raised-by: agent
---
The walking drive and several comparisons rest on BDN2 being [[DNg100]], oDN1 being [[DNg97]], Bluebell being DNg60 and the Brake neurons being [[AN19A018]]. The first three come from MaleCNS's `synonyms` column and the fourth is inferred. Does the article's own identifier table agree?

## Why it matters

Everything in [[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]] that is compared with the article depends on it.

## What is known

- The article's supplement includes a table of FlyWire, FANC and MANC identifiers for every neuron it names (Sapkal et al. 2024, full text). It was not available through PubMed Central.
- [[AN19A018]] has six neurons per side, and the article numbers its Brake neurons 1 to 6.
- A second article uses the names BDN2, oDN1, Foxglove and Bluebell for MaleCNS neurons, in its figure 7 (Tastekin et al. 2026, text read). Its text gives no type names for them; its Table S1 was not read.

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[1 connectomes|docs/literature-sources/1-connectomes.md]], "Notes for the reviewer"): the identifier table of Sapkal et al. 2024 (Supplementary Table 3: FlyWire, FANC and MANC IDs) is in the article's PubMed Central record as a spreadsheet, not opened; [[Sturner 2025|Stürner 2025]]'s supplementary files match descending neurons across FAFB, FANC and MANC; Zung 2025 (a preprint) is said to key published descending neuron lines to connectome types.

## Next step

- Obtain the supplementary table and match its identifiers to MaleCNS through the neuron table's `mancBodyid` and `flywireType` columns.
- It would also name Foxglove ([[Q001 find foxglove|Q001]]).

## When answered, update

- [[references]], the Sapkal entry
- [[deviations]], section [[deviations#3. The walking drive|3]]
- the `walk_drive` and `walk_halt` sources in `tools/validate/drosophila_validate/literature.py`
- [[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]] (dated note)
