---
id: Q029
title: Which animal is the body, and how far is it from the male the connectome is of?
status: open
opened: 2026-11-15
kind: literature
raised-by: agent
needs: the flybody article read in full; the literature review planned after phase 8's first half
---
The connectome is an adult male (MaleCNS). Both bodies take their mass from the flybody model, and the jointed body takes its legs from it segment by segment. It is not known to this project what animal that model was made from, and so not known how wrong its sizes and masses are for the male whose motor neurons are to drive it.

## Why it matters

Leg lengths, segment masses and the weight the legs carry set what torque a muscle needs, how fast a leg swings and where a foot lands. If the body is a larger animal's, a brain that is right would still step wrongly, and a strength fitted on this body would be wrong for the fly. The user asked on 2026-11-15 for this to be recorded as a limitation ([[limitations]], [[limitations#^A2|A2]]).

## What is known

- The flybody model is "an anatomically detailed biomechanical representation" of *Drosophila melanogaster* ([[Vaxenburg 2025|Vaxenburg et al. 2025]], abstract read through PubMed on 2026-11-15). The abstract does not give the sex, the strain or how the body was measured. The repository's front page does not either. One of its example notebooks names a file of walking data "female-only", which is about the tracked flies and not about the body.
- **From memory, not found at a source:** the model was made from microscope images of a female.
- **From memory:** a female fly is larger and heavier than a male. A male's front legs carry sex combs.
- MaleCNS's front legs have male-specific taste cells ([[LgLG5]] to [[LgLG8]]; Tastekin et al. 2026, text read), so the nervous system expects a male's legs in at least that respect.
- The reduced body's mass, 0.98 mg, is the flybody model's as well ([[Q021 body constants|Q021]]).

## Hypotheses

- **H1. The body is a female's**, and is larger and heavier than the MaleCNS male by an amount that matters for stepping.
- **H2. The difference is within what scaling the model by one factor would put right**, the proportions of the legs being close between the sexes.
- **H3. The MaleCNS animal's own body was imaged** along with its nervous system, in enough of it to measure leg segments.

## Tried

- 2026-11-15: searched the flybody repository's front page and documents for the sex; read the article's abstract. Neither says.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[5 legs and body|docs/literature-sources/5-legs-and-body.md]], "Notes for the reviewer"): this looks answered, and is to be confirmed on the articles before the ticket is closed. The flybody article's text, read through a summarising fetch, is said to give the body as an adult female (w1118 backcrossed to Canton-S, five to six days old), its part masses as weighed on 52 females and summing to 0.983 mg, and its joint limits as set by hand and refined by fitting, not measured. NeuroMechFly is also from a female. The MaleCNS preprint's methods are said to give the animal as a five-day-old male of a Canton S × w1118 cross of which only the dissected nervous system was imaged, so there are no images of its body (H3: no). David 2003 gives female to male length ratios of 1.15 to 1.16. No measured male mass or male leg segment lengths were found.

## Next step

Read the article's methods for the animal imaged (sex, strain, age, how segments were measured and how masses were assigned). Find measured male and female body masses and leg segment lengths. Find whether the MaleCNS release describes or holds images of the animal's body. Then decide between a scale factor on the body's description and leaving it, and record the choice in [[deviations]].

## When answered, update

- [[limitations]], [[limitations#^A2|A2]] and [[limitations#^H7|H7]].
- [[deviations]], section [[deviations#8. The jointed body: stand-ins|8]], the row for the rest of the leg and the body.
- `crates/drosophila-core/bodies/NOTICE.md` and the generator's text (`tools/bodyref/drosophila_bodyref/model.py`), if a scale is applied.
- [[references]], the entry for [[Vaxenburg 2025|Vaxenburg et al. 2025]] (how far it was read).
- [[Q021 body constants|Q021]], for the reduced body's mass; [[Q028 leg motor neurons|Q028]], for muscle strength.
