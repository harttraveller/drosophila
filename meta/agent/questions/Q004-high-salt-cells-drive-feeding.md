---
id: Q004
title: Are the cells typed "high salt" really high-salt cells, and why do they drive feeding?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---

# Q004: Are the cells typed "high salt" really high-salt cells, and why do they drive feeding?

The taste cells typed LB3d, labelled high salt, are the strongest single input to the feeding motor neuron in the model, stronger than the sweet cells. In the fly high salt is avoided. Is the label wrong, the model, or both?

## Why it matters

It decides what `taste_labellum.high_salt` should drive, and a search rewarded for feeding would find these cells before the sweet ones.

## What is known

- Model: LB3d alone gives 90 Hz in the left MN9; the sweet cells LB3c give 20 Hz and rank eleventh of 23. High salt gives a proboscis extension of 0.94 against 0.76 for sugar and also stops walking (`fidelity.md`, sections 14 and 16).
- MaleCNS does not say what a taste cell detects. The label comes from matching cell types to FlyWire's annotation (`reference-review.md`, section 3.3).
- Of the 21 neurons the published model drives as "sugar", 5 are typed high-salt today (`findings.md`, entry 2).
- Fly: low salt is attractive and high salt aversive, through different taste neurons (Zhang, Ni and Montell 2013).
- The user's framing: assume both the typing and the model are wrong.
- `LB3d` is proposed to be the high-salt cells (matched to Ir7c and ppk23 lines), glutamatergic. Its downstream wiring overlaps with that of the appetitive types, and the authors suggest that it inhibits the attractive circuits through glutamate (Tastekin et al. 2026, text read). So that these cells reach the feeding circuit is in the wiring; whether they drive or hold it depends on the sign given to their transmitter.

## Tried

- Nothing yet.

## Next step

- On FlyWire v630, drive the 9 sugar-typed and the 5 high-salt-typed neurons of the published set separately and compare MN9.
- Drive LB3d and LB3c together at graded strengths: does LB3d ever reduce MN9?
- Literature: what was recorded from the cells this type corresponds to.

## When answered, update

- `findings.md`, entries 1 and 2
- the taste entries in `tools/validate/drosophila_validate/literature.py`
- `fidelity.md`, section 14 (dated note)
