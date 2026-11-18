---
id: Q013
title: Which neurons make a left turn in flight?
status: open
opened: 2026-11-14
kind: literature
raised-by: agent
---
The harness reads turns in flight from DNa15 and DNb01, adding the two of a side. DNb01 is inhibitory. Which combination signals which turn?

## Why it matters

The decoder's sign may be wrong, and it is the only rotational control in flight the harness reads.

## What is known

- Each turn direction has a unit of one excitatory neuron (DNae014) and one inhibitory neuron (DNb01); a pair of interneurons (VES041) inhibits all four (Ros et al. 2024, abstract).
- MaleCNS predicts DNb01 glutamatergic and DNa15 cholinergic, which fits. That DNa15 is the article's DNae014 is assumed from the MaleCNS authors' table, which cites the article for DNa15 and DNb01.
- Not known: whether the two neurons of one unit are on the same side.

## Tried

- 2026-11-14: abstract only.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[6 flight|docs/literature-sources/6-flight.md]], "Notes for the reviewer"): PubMed lists the preprint of Ros et al. with a PubMed Central number, so its text can be read for which neuron is which.

## Next step

- Read the full text (it is in PubMed Central) for the make-up of each unit and its side.
- Confirm the DNa15 and DNae014 correspondence from the neuron table's `flywireType` column or the article.

## When answered, update

- the `flight_yaw` entry in `tools/validate/drosophila_validate/literature.py`
- [[backlog]], the flight turn bullet under "Harness"
- [[findings]], entry [[findings#18. What the literature check changed|18]]
- [[references]], the Ros entry
