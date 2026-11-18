2026-11-15. The user ruled out MuJoCo as a dependency (C++ in the project) and, with Rapier too slow, asked for a deeper look before an engine of our own is written: what is given up, what would be found out again, and whether it would slow as it grows. They cloned MuJoCo and Rapier into `.local/reference/`.

## Done

- **Three sub-agents read sources**, read-only, with files and lines cited and reading marked apart from inference: MuJoCo's engine; Rapier's; what flybody and NeuroMechFly ask of an engine. Seven of their quotations checked at the lines given.
- **New tests on our solver** (`scripts/spike-articulated/own`): energy and momentum in free fall at shrinking steps; the walk at shrinking steps with a fixed ground; cost against the number of joints; a fly with tarsal segments of 0.00005 mg; added joint inertia; the ground taken at the end of the step.
- **A profile of the Rapier arm** (macOS `sample`).
- [[body engine review|meta/agent/docs/body-engine-review.md]]: all of it, with a recommendation and the conditions under which to think again. [[body physics|body-physics.md]] and [[plan|plan.md]] point to it.

## Found

- A walking fly's body is a tree of hinges with position servos, soft contact and adhesion. Neither published body uses muscles, closed loops or wrapped tendons. Both add inertia that is not there to stay stable.
- Rapier: 78% of its time is a dense mass matrix rebuilt and factorised in every substep.
- MuJoCo: about a tenth of its engine is what a fly would use. It does not promise the same bits on another machine.
- Our solver's dynamics converge at first order, its walk settles as the step shrinks, and its cost is in proportion to the joints.
- With real tarsal masses our contact needed a 0.05 ms step. Taking the ground's springs at the end of the step, the idea of MuJoCo's newest integrator, brought that to 0.2 ms with no added inertia.

## Not understood

With the ground taken at the end of the step, the simple fly stands at rest at 1 ms but its walk fails at 0.5 and 1 ms. Not run down.

## Not done

The decision. No code in the core. No test of muscles, adhesion, capsules, flight or two flies. Rapier's f64 crate switches on its `block-solver` by default, which the single-precision one does not: the double-precision column of [[body physics|body-physics.md]] therefore differs from the single one in that as well as in digits (the sub-agent's reading; it judged it unlikely to matter for one-point contacts).
