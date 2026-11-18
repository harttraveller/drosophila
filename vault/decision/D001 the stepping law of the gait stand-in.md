---
kind: decision
id: D001
status: standing
subjects:
  - "[[stance-duration]]"
  - "[[swing-duration]]"
  - "[[step-period]]"
  - "[[interleg-coordination]]"
---
# D001: The stepping law of the gait stand-in

How the reduced body steps its legs. The legs are a stand-in ([[deviations#7. The reduced body: stand-ins and supplied behaviours|deviations, section 7]]; [[limitations#^G1|limitation G1]]): the brain's command is read as a speed, and the steps follow from the speed by four numbers.

- A foot is on the ground for 0.9328 s × (speed / 1 mm/s)^−1.025: [body.rs:688](../../crates/drosophila-core/src/sim/body.rs#L688) `0.9328 * speed.max(self.shape.stand_below).powf(-1.025)`
- A foot is in the air for 30 ms, at every speed: [body.rs:355](../../crates/drosophila-core/src/sim/body.rs#L355) `swing: 0.03,`
- The legs step as two tripods, exactly half a cycle apart, at every speed: [body.rs:38](../../crates/drosophila-core/src/sim/body.rs#L38) `pub(super) const TRIPOD: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];`
- Below 0.5 mm/s the body stands: [body.rs:354](../../crates/drosophila-core/src/sim/body.rs#L354) `stand_below: 0.5,`

**Standing, and inherited.** The numbers were taken from reference projects with the citations those projects gave ([R2-body-world.md](../../meta/agent/docs/plan-research/R2-body-world.md), section 7) and none was read at its source ([[Q021-body-constants|Q021]]). They were first set against their sources on 2026-11-17, in this note. Nothing in the code was changed on the strength of it.

## What reading the sources showed (2026-11-17)

- **The stance law is at its source, number for number** ([[deangelis-2019#^c11]]): 932.8 ms and −1.025, with R² = 0.59.
- **It was measured in females at 34 °C, and its "stance" is not a foot on the ground**: it is a leg point moving slower than 20 mm/s ([[deangelis-2019#^c15]]). The stand-in uses it as the time a foot is down.
- **A second law for stance exists and was never weighed** ([[mendes-2013#^c06]]): from feet seen touching glass, at room temperature, it meets the code's law at about 7 mm/s, the slowest walk it measured, and gives longer stances above that (106 ms against 88 ms at 10 mm/s, 46 ms against 29 ms at 30 mm/s, by our arithmetic).
- **The 30 ms swing is in neither source.** It is cited to Mendes 2013, which says swing is "largely constant" ([[mendes-2013#^c03]]) and whose own fit is 36 ms less 0.13 ms for each mm/s ([[mendes-2013#^c05]]). The two sources disagree on which way swing changes with speed ([[deangelis-2019#^c10]]).
- **Stance and swing are taken from two studies that decide them by different rules**, so the period the stand-in steps at is a sum of two quantities that were not measured alike.
- **Two tripods at every speed is right for fast walking only.** Left and right legs are half a cycle apart at every speed ([[mendes-2013#^c21]], [[deangelis-2019#^c24]]), but the legs of one side reach the tripod's phases only as speed rises ([[deangelis-2019#^c25]], [[deangelis-2019#^c28]], [[mendes-2013#^c12]]), and there is no gait the fly switches into ([[mendes-2013#^c17]], [[deangelis-2019#^c34]]).
- **Standing below 0.5 mm/s** matches the speed under which DeAngelis 2019 left flies out of its leg analyses (in that note's Conditions). That is a cut-off of an analysis, not a measurement of when a fly stands.

What to do about any of this is not decided here. [[stance-duration]], [[swing-duration]] and [[interleg-coordination]] say what the sources say together.

## Claims

| Claim | | Why |
|---|---|---|
| [[mendes-2013#^c03]] | used | What the constant swing is cited to. The article says "largely constant" and gives no 30 ms. |
| [[mendes-2013#^c04]] | open | |
| [[mendes-2013#^c05]] | open | The article's own number for swing: 36 ms less 0.13 ms for each mm/s. Not what the code has. |
| [[mendes-2013#^c06]] | open | A second law for stance: equal to the code's at about 7 mm/s and longer above. |
| [[mendes-2013#^c09]] | open | |
| [[mendes-2013#^c11]] | open | |
| [[mendes-2013#^c12]] | open | |
| [[mendes-2013#^c13]] | open | |
| [[mendes-2013#^c14]] | open | |
| [[mendes-2013#^c15]] | open | |
| [[mendes-2013#^c16]] | open | |
| [[mendes-2013#^c17]] | open | |
| [[mendes-2013#^c18]] | open | |
| [[mendes-2013#^c19]] | open | |
| [[mendes-2013#^c20]] | open | |
| [[mendes-2013#^c21]] | open | |
| [[mendes-2013#^c22]] | open | |
| [[mendes-2013#^c23]] | open | |
| [[mendes-2013#^c29]] | open | |
| [[mendes-2013#^c31]] | open | |
| [[mendes-2013#^c32]] | open | |
| [[mendes-2013#^c33]] | open | |
| [[mendes-2013#^c35]] | open | |
| [[mendes-2013#^c36]] | open | |
| [[deangelis-2019#^c02]] | open | |
| [[deangelis-2019#^c10]] | open | Swing rises with speed here, falls in Mendes. |
| [[deangelis-2019#^c11]] | used | It is the law in the code. |
| [[deangelis-2019#^c12]] | open | |
| [[deangelis-2019#^c13]] | open | |
| [[deangelis-2019#^c14]] | open | |
| [[deangelis-2019#^c15]] | open | Says what the law's "stance" is: not contact with the ground. The stand-in treats it as contact. |
| [[deangelis-2019#^c16]] | open | |
| [[deangelis-2019#^c17]] | open | |
| [[deangelis-2019#^c18]] | open | |
| [[deangelis-2019#^c19]] | open | |
| [[deangelis-2019#^c20]] | open | |
| [[deangelis-2019#^c21]] | open | |
| [[deangelis-2019#^c22]] | open | |
| [[deangelis-2019#^c23]] | open | |
| [[deangelis-2019#^c24]] | open | |
| [[deangelis-2019#^c25]] | open | The legs of one side are not at a tripod's phases on average. |
| [[deangelis-2019#^c26]] | open | |
| [[deangelis-2019#^c27]] | open | |
| [[deangelis-2019#^c28]] | open | |
| [[deangelis-2019#^c29]] | open | |
| [[deangelis-2019#^c30]] | open | |
| [[deangelis-2019#^c31]] | open | |
| [[deangelis-2019#^c32]] | open | |
| [[deangelis-2019#^c33]] | open | |
| [[deangelis-2019#^c34]] | open | |
| [[deangelis-2019#^c35]] | open | |
| [[deangelis-2019#^c36]] | open | |
| [[deangelis-2019#^c37]] | open | |
| [[deangelis-2019#^c38]] | open | |
| [[deangelis-2019#^c39]] | open | |
| [[deangelis-2019#^c40]] | open | |
| [[deangelis-2019#^c41]] | open | |
| [[deangelis-2019#^c42]] | open | |
| [[deangelis-2019#^c43]] | open | |
| [[deangelis-2019#^c44]] | open | |
| [[deangelis-2019#^c45]] | open | |
| [[deangelis-2019#^c46]] | open | |
| [[deangelis-2019#^c47]] | open | |
| [[deangelis-2019#^c48]] | open | |
| [[deangelis-2019#^c49]] | open | |
| [[deangelis-2019#^c51]] | open | |
| [[deangelis-2019#^c53]] | open | |
| [[deangelis-2019#^c54]] | open | |
| [[deangelis-2019#^c55]] | open | |
| [[deangelis-2019#^c56]] | open | |
| [[deangelis-2019#^c57]] | open | |
| [[deangelis-2019#^c58]] | open | |
| [[deangelis-2019#^c59]] | open | |
| [[deangelis-2019#^c60]] | open | |
| [[deangelis-2019#^c61]] | open | |
| [[deangelis-2019#^c62]] | open | |
| [[deangelis-2019#^c63]] | open | |
| [[deangelis-2019#^c64]] | open | |
| [[deangelis-2019#^c65]] | open | |
| [[deangelis-2019#^c71]] | open | |
| [[deangelis-2019#^c72]] | open | |
| [[deangelis-2019#^c73]] | open | |
| [[deangelis-2019#^c74]] | open | |
| [[deangelis-2019#^c76]] | open | |
| [[deangelis-2019#^c77]] | open | |
| [[deangelis-2019#^c79]] | open | |
| [[deangelis-2019#^c80]] | open | |
| [[deangelis-2019#^c81]] | open | |
| [[deangelis-2019#^c82]] | open | |
| [[deangelis-2019#^c83]] | open | |
| [[deangelis-2019#^c84]] | open | |
| [[deangelis-2019#^c85]] | open | |
| [[deangelis-2019#^c90]] | open | |
| [[deangelis-2019#^c91]] | open | |
| [[deangelis-2019#^c92]] | open | |
| [[deangelis-2019#^c93]] | open | |
| [[deangelis-2019#^c94]] | open | |
| [[mendes-2013#^c37]] | open | |
