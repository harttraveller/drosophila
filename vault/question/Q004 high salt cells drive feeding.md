---
id: Q004
title: Are the cells typed "high salt" really high-salt cells, and why do they drive feeding?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---
The taste cells typed [[LB3d]], labelled high salt, are the strongest single input to the feeding motor neuron in the model, stronger than the sweet cells. In the fly high salt is avoided. Is the label wrong, the model, or both?

## Why it matters

It decides what `taste_labellum.high_salt` should drive, and a search rewarded for feeding would find these cells before the sweet ones.

## What is known

- Model: [[LB3d]] alone gives 90 Hz in the left [[MN9]]; the sweet cells [[LB3c]] give 20 Hz and rank eleventh of 23. High salt gives a proboscis extension of 0.94 against 0.76 for sugar and also stops walking ([[fidelity]], sections [[fidelity#14. Phase 4: the input-output atlas|14]] and [[fidelity#16. The walking drive and the fly's actions|16]]).
- MaleCNS does not say what a taste cell detects. The label comes from matching cell types to FlyWire's annotation ([[reference review]], section 3.3).
- Of the 21 neurons the published model drives as "sugar", 5 are typed high-salt today ([[findings]], entry [[findings#2. The published "sugar" neurons are a mixture|2]]).
- Fly: low salt is attractive and high salt aversive, through different taste neurons (Zhang, Ni and Montell 2013).
- The user's framing: assume both the typing and the model are wrong.
- [[LB3d]] is proposed to be the high-salt cells (matched to Ir7c and ppk23 lines), glutamatergic. Its downstream wiring overlaps with that of the appetitive types, and the authors suggest that it inhibits the attractive circuits through [[glutamate]] (Tastekin et al. 2026, text read). So that these cells reach the feeding circuit is in the wiring; whether they drive or hold it depends on the sign given to their transmitter.

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[7 chemical senses and touch|docs/literature-sources/7-chemical-senses-and-touch.md]], "Notes for the reviewer"): [[Jaeger 2018]] and McDowell 2022 say the high-salt cells are glutamatergic Ppk23 cells carrying IR7c, that they drive avoidance, and that their effect depends on how much salt the fly has had. If so the label is probably right, and the model's result is about the sign given to [[glutamate]] at their targets ([[limitations|limitations.md]], [[limitations#^B5|B5]]) and a state the model lacks ([[limitations#^D2|D2]]).

## Next step

- On FlyWire v630, drive the 9 sugar-typed and the 5 high-salt-typed neurons of the published set separately and compare [[MN9]].
- Drive [[LB3d]] and [[LB3c]] together at graded strengths: does [[LB3d]] ever reduce [[MN9]]?
- Literature: what was recorded from the cells this type corresponds to.

## When answered, update

- [[findings]], entries [[findings#1. Sweet taste is not the strongest single input to feeding|1]] and [[findings#2. The published "sugar" neurons are a mixture|2]]
- the taste entries in `tools/validate/drosophila_validate/literature.py`
- [[fidelity]], section [[fidelity#14. Phase 4: the input-output atlas|14]] (dated note)
