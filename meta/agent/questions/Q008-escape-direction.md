---
id: Q008
title: Does the model's escape carry a direction?
status: open
opened: 2026-11-14
kind: both
raised-by: agent
---

# Q008: Does the model's escape carry a direction?

A loom on the left turns the fly to the right and fires the take-off neurons. Is the direction of the escape in the wiring, as it is in the fly?

## Why it matters

The plan assumed the jump direction would have to be engineered. If it is in the model, the body can read it.

## What is known

- Model: loom on the left gives a walking turn of -0.84 and a full turn in flight to the right; none of it on a rewired graph (`fidelity.md`, section 16).
- Fly: two neurons downstream of a loom-detecting cell type promote opposite take-off directions (Dombrovski et al. 2023, abstract). The abstract does not name them; the MaleCNS authors' table cites the article for DNp02, DNp04 and DNp11.
- The harness pools those three into one `takeoff` event.
- In a world the fly leaves the ground 0.22 s after a ball appears at its side, on every run, also with its sides crossed. Played back, the leap is the gentle take-off, which the take-off neurons command 40 ms before the Giant Fiber fires (`fidelity.md`, section 21): the order of the two escape paths is the reverse of the fly's. The body sends a leap the way it faces, since nothing gives it a direction (`fidelity.md`, section 17; `deviations.md`, section 7).

## Tried

- Nothing yet.

## Next step

- Read the article's full text for which neuron promotes which direction.
- Crossed sides. A loom from the front and from behind, reading DNp02, DNp04 and DNp11 separately.

## When answered, update

- `findings.md`, entry 7
- the `takeoff` entry in `tools/validate/drosophila_validate/literature.py`
- `backlog.md`, the take-off bullet under "Harness"
- `plan.md`, section 2, the take-off row
- `references.md`, the Dombrovski entry
