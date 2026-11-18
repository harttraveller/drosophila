---
id: Q001
title: Which MaleCNS neuron is Foxglove?
status: open
opened: 2026-11-14
kind: experiment
raised-by: agent
---
Sapkal et al. (2024) name a GABAergic neuron, Foxglove, that stops forward walking during feeding. Which neuron of MaleCNS is it?

## Why it matters

Silencing it is the decisive test of the "feeding stops walking" result: in the article's model, the walking neurons are released when Foxglove is silenced. The harness's halting entry cannot be put right without it.

## What is known

- Foxglove and Bluebell are GABAergic neurons of the lower brain that descend to the front of the nerve cord. They are downstream of the sugar pathway and connect directly to the Fdg neurons. Foxglove strongly inhibits BDN2 and, with P9 active, oDN1 (Sapkal et al. 2024, full text; [[references]]).
- MaleCNS's neuron table carries the article's names for Bluebell (DNg60), BDN2 ([[DNg100]]) and oDN1 ([[DNg97]]) in its `synonyms` column. It has no entry for Foxglove.
- In the model, sugar silences [[DNg100]] and [[DNg97]] while their current is still on, and DNg60 fires at 4 Hz ([[fidelity]], section [[fidelity#16. The walking drive and the fly's actions|16]]). Bluebell firing so little suggests most of the suppression comes by another route, which would be Foxglove.
- Foxglove takes input from the ascending neuron [[AN01B004]] directly, and from the interneurons the authors call Rattle and Fdg; it inhibits BDN2 and oDN1 (Tastekin et al. 2026, text read). The text does not give its MaleCNS type. That is a test: a GABAergic neuron downstream of [[AN01B004]] and upstream of [[DNg100]] and [[DNg97]].

## Tried

- 2026-11-14: searched the `synonyms`, `flywireType` and `hemibrainType` columns for "foxglove". Not there.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[1 connectomes|docs/literature-sources/1-connectomes.md]], "Notes for the reviewer"): the identifier table Sapkal et al. 2024 give (their Supplementary Table 3: FlyWire, FANC and MANC IDs) is in the article's PubMed Central record as a spreadsheet, not opened; the text is said to name Foxglove's driver line as SS40909; the supplementary files of [[Sturner 2025|Stürner 2025]] list the descending neurons of FAFB, FANC and MANC, which may carry those IDs to MaleCNS.

## Next step

- An ablation screen: under `walk_drive` 0.5 and sugar, silence in turn each inhibitory cell type with strong input to [[DNg100]], and rank them by how far the forward command recovers.
- Check candidates against the article's description: lower brain, descends only to the front of the cord, input from the sugar pathway.
- The article's supplementary identifier table would answer it directly ([[Q019 sapkal name correspondence|Q019]]).

## When answered, update

- [[findings]], entry [[findings#6. Feeding stops walking|6]]
- [[backlog]], the Foxglove bullet under "Harness"
- the `walk_halt` source text in `tools/validate/drosophila_validate/literature.py`
- [[references]], the Sapkal entry
- [[plan]], phase 11's first entries
