---
kind: decision
id: D001
status: standing
subjects: [stance-duration, swing-duration, step-period, interleg-coordination]
---
# D001: The stepping law of the gait stand-in

How the reduced body steps its legs. The legs are a stand-in (`deviations.md`, section 7; `limitations.md`, G1): the brain's command is read as a speed, and the steps follow from the speed by four numbers.

- A foot is on the ground for `0.9328 s × (speed / 1 mm/s)^-1.025`.
- A foot is in the air for 30 ms, at every speed.
- The legs step as two tripods, exactly half a cycle apart, at every speed.
- Below 0.5 mm/s the body stands.

- code:: crates/drosophila-core/src/sim/body.rs :: 0.9328 * speed.max(self.shape.stand_below).powf(-1.025)
- code:: crates/drosophila-core/src/sim/body.rs :: swing: 0.03,
- code:: crates/drosophila-core/src/sim/body.rs :: pub(super) const TRIPOD: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];
- code:: crates/drosophila-core/src/sim/body.rs :: stand_below: 0.5,

**Standing, and inherited.** The numbers were taken from reference projects with the citations those projects gave (`plan-research/R2-body-world.md`, section 7) and none was read at its source ([[Q021-body-constants|Q021]]). They were first set against their sources on 2026-11-17, in this note. Nothing in the code was changed on the strength of it.

## Claims

| Claim | | Why |
|---|---|---|
| [[mendes-2013#^c03]] | open | |
| [[mendes-2013#^c04]] | open | |
| [[mendes-2013#^c05]] | open | |
| [[mendes-2013#^c06]] | open | |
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
