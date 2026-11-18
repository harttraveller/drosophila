---
id: Q021
title: Are the reduced body's physical constants right at their sources?
status: open
opened: 2026-11-14
kind: literature
raised-by: agent
---
The reduced body's numbers (mass, [[walking speed]], the stepping law, turning rates, jump speed, flight speed) are the ones the reference projects quote, with the citations they give. None was read at its source.

## Why it matters

The plan's physical checks compare the body with "the real range". If a quoted number is wrong, the check passes on a wrong body, and every scenario built on it inherits that.

## What is known

- The values and who quotes them are in [[R2 body world]], section [[R2 body world#7. Real-fly numbers quoted with a source|7]], each marked as quoted and unchecked.
- In the body (`crates/drosophila-core/src/sim/body.rs`, `Shape`):
  - mass 0.98 mg, from the flybody model;
  - top [[walking speed]] 30 mm/s and the stance law `0.9328 s * (v / 1 mm/s)^-1.025`, cited to [[DeAngelis 2019]];
  - swing 30 ms, constant with speed, cited to [[Mendes 2013]];
  - walking turn rate 400 degrees per second, from one project; the real range is quoted as plus or minus 800;
  - jump speed 0.6 m/s (quoted range 0.5 to 1, no citation), at 45 degrees;
  - flight turn rate 500 degrees per second and free-flight speed 0.3 to 1 m/s, both quoted without a citation.
- Hand-set, with no source at all: sideways speed, the lags, air drag (chosen so that cruise speed falls in the quoted range), the take-off numbers, and the energy costs.
- Hand-set since stage 3, with no source: where the eyes, antennae, feet and proboscis sit on the body and how far the proboscis reaches (`Frame` in `body.rs`); how an odour thins with distance, how fast food is taken in, the size of the crop, the wind that bends an antenna fully and how far a song carries (`crates/drosophila-core/src/sim/world.rs`). The eye's lattice is [[Q023 photoreceptor columns|Q023]].
- The flybody model is published ([[Vaxenburg 2025|Vaxenburg et al. 2025]], *Nature*, "Whole-body physics simulation of fruit fly locomotion"), found in a search on 2026-11-14 and not read.

## Tried

- Nothing yet.
- 2026-11-16: sources listed for the review (`meta/research/review/index.md`). Leads from their abstracts as a search agent read them, none yet read by the project ([[5 legs and body|docs/literature-sources/5-legs-and-body.md]], "Notes for the reviewer"): the abstract of [[Strauss 1990|Strauss and Heisenberg 1990]] says [[step length]] increases with step frequency and [[swing duration]] increases with [[step period]] up to about 110 ms. Both are against what the gait stand-in assumes ([[limitations|limitations.md]], [[limitations#^G7|G7]]).
- 2026-11-17: [[Strauss 1990|Strauss and Heisenberg 1990]] could not be had (behind the publisher's paywall, no open copy; the user). The abstract, as the search returned it, stays the only part seen, and it is not to be cited for more. Fetched in its place for the same measurements, and not yet read: [[Mendes 2013]] and [[DeAngelis 2019]] ([[Mendes 2013|meta/research/review/mendes-2013/]], [[DeAngelis 2019|deangelis-2019/]]).
- 2026-11-17: [[Mendes 2013]] and [[DeAngelis 2019]] read in full and written into the vault claim by claim ([[Mendes 2013]], 36 claims; [[DeAngelis 2019]], 94). The stepping numbers are set against them in [[D001 the stepping law of the gait stand-in|D001]]. **The stance law is at its source**: [[DeAngelis 2019]] gives 932.8 ms and -1.025 (R² = 0.59), for females at 34 °C, with stance decided by a leg's speed and not by contact. **The 30 ms swing is not in [[Mendes 2013]]**, whose own fit is 36 ms less 0.13 ms for each mm/s. The top [[walking speed]] of 30 mm/s is close to the 97.5th percentile of [[walking speed|forward velocity]] in [[DeAngelis 2019]] (30.4 mm/s); [[Mendes 2013]] filmed straight walks averaging up to 44.7 mm/s. [[Mendes 2013]] also gives a law for stance of its own, which meets DeAngelis's at about 7 mm/s, its slowest walk, and is longer above that (46 ms against 29 ms at 30 mm/s, our arithmetic). Nothing in the code was changed ([[limitations#^G8|limitation G8]]; [[backlog]], "The gait stand-in after its sources were read"). Still unread: the sources for mass, turning rates, jump and flight.

## Next step

- Read the cited articles (PubMed, full text where it is open) for each number, and the flybody article for mass and flight.
- Find sources for the uncited ones: jump speed, flight speed, flight turning.
- Replace the hand-set energy costs if a starvation time and a meal size can be found; the research report found neither.

## When answered, update

- `crates/drosophila-core/src/sim/body.rs`: `Shape::default`, `Frame::default` and their comments
- `crates/drosophila-core/src/sim/world.rs`: the constants at its head
- `crates/drosophila-core/tests/body.rs`: the ranges the checks use
- [[references]]
- [[plan]], phase 5, the body
