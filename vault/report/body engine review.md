2026-11-15. A follow-up to [[body physics|body-physics.md]], asked for by the user: MuJoCo is to be avoided (it would bring C++ into the project), Rapier measured far too slow, so the remaining path is an engine of our own. Before taking it: what would we be giving up, what would we have to find out again, and might an engine that is fast now grow slow as it grows?

The sources of MuJoCo and of Rapier were read for this (`.local/reference/mujoco`, `.local/reference/rapier`), as were the two published fly bodies. Section 9 has the recommendation.

**Decided by the user on 2026-11-15: an engine of our own.** Its scope is in [[plan|plan.md]], phase 8. Its first version is in the core (`crates/drosophila-core/src/physics`), checked against MuJoCo by `tools/bodyref`. The text below is as it was written before the decision.

## Contents

1. The answer in short
2. How this was done
3. What a fly's body asks of an engine
4. What is in MuJoCo, and what of it we would have to find again
5. Why Rapier is slow, and what is in it
6. Our solver, pressed harder
7. Will it grow slow as it grows?
8. The risks, and what contains each
9. Recommendation
10. What this review did not do

## 1. The answer in short

- **A walking fly needs about a tenth of a general engine.** Both published fly bodies are a tree of hinges on a free body, driven by position servos, with soft contact against the ground and adhesion at the feet. Neither uses muscles, closed loops, ball joints or tendons that wrap.
- **Rapier's slowness is its design for jointed bodies, not a setting.** 78% of its time goes to rebuilding and factorising a dense mass matrix in every substep. Its own source calls that path unoptimised.
- **MuJoCo holds real knowledge that is dear to find again, and most of it can be read.** It is in three places: soft contact with a solver that converges, taking the contact and the servo forces together at the end of the step, and the bookkeeping of which forces are taken that way. Its documentation describes all three, and its licence allows the ideas and the code to be reused.
- **One of those ideas, tried here in about thirty lines, removed our solver's main weakness.** On a fly with tarsal segments as light as a real one's (a body 18,000 times its lightest part), our solver went from needing a 0.05 ms step to running cleanly at 0.2 ms, with none of the artificial inertia both published bodies rely on.
- **MuJoCo does not promise the same result on two machines.** Its documentation says so. This project needs that, and an engine of our own can give it.
- **So: write our own, to a narrow declared scope, taking MuJoCo's documented designs where it has them, and with MuJoCo as a reference run from Python that the tests are compared against.** No C++ enters the repository. This is how the kernel stands to Brian2.
- **What is given up** is a contact solver with years behind it, a muscle and tendon library, and the published bodies ready to load. **The main risk** is a quiet error in the physics. It is contained by comparing against MuJoCo, not by care alone.

## 2. How this was done

- **Three sub-agents read sources**, each told to cite files and lines, to mark what was read against what was inferred, and not to argue for either answer: one on MuJoCo's engine, one on Rapier's, one on what the two fly bodies ask of an engine. Their reports are where sections 3 to 5 come from. I checked seven of their quotations at the lines given and all were there; I did not read the sources through myself.
- **I ran new tests on our own solver** (`scripts/spike-articulated/own`) and profiled the Rapier arm. Those figures are measured.
- Where something is an inference, a sub-agent's or mine, it says so.

## 3. What a fly's body asks of an engine

From the two published bodies, read as data: flybody (Vaxenburg et al.; 67 bodies, 102 hinges, 108 degrees of freedom) and NeuroMechFly as flygym 2.1 builds it (69 segments, 66 hinges, 72 degrees of freedom). For walking only.

| | Both need it | One needs it, or it is a convenience | Neither uses it |
|---|---|---|---|
| Joints | Hinges on a tree, with a free body at the root. Each leg has 11 hinges: three at the body, two at the femur, one each at the tibia and the tarsus, and four between tarsal segments | Joint limits: flybody on every hinge, NeuroMechFly on none | Ball joints, sliding joints, closed loops, any constraint between joints |
| What moves a joint | A position servo with a gain and no damping term; a spring, a damper and an added inertia on the joint | A first-order lag on the command (flybody, added in its code). One servo driving four tarsal hinges through a fixed coupling (flybody) | Muscles. The only muscle model is a one-leg demonstration in flygym. Tendons that wrap around anything |
| Contact | The ground, soft, with its softness tuned. Adhesion at the feet. A reading of the force at each foot | Capsules for leg segments, and legs touching each other and the body, without friction (flybody). Meshes against the ground (flygym, which offers capsules in their place) | Boxes, but as terrain |
| Solver | | Each uses a different friction cone, and both walk. Both switch on a "no slip" pass that MuJoCo's documentation calls ad hoc | Fully implicit integration; fluid forces |

Three things in those bodies say how hard the real problem is:

- **The lightest parts are very light.** A tarsal segment is 0.00005 mg against a thorax of 0.34 mg: 6,900 to 1. MuJoCo's own guide says ratios over 1,000 to 1 across a joint or a contact degrade its solver. The test fly of [[body physics|body-physics.md]] was 225 to 1, so that measurement was kinder than a real leg.
- **Both bodies stay stable by adding inertia that is not there.** flybody adds to every hinge an inertia about ten times that of the whole leg and a hundred thousand times that of a tarsal segment. NeuroMechFly raises the mass of 29 of its 30 tarsal segments to a floor, up to fifteen times what they weigh.
- **Their own notes say what was hard:** leg tips going through the floor, the time step (at 1 ms "much less stable"), adhesion (flygym's flybody tutorial switches it off because "somehow it leads to the fly rearing"), and a comment that how a fly lifts a foot that sticks "is not well understood".

So the scope for walking is small and known. What it does not include yet is muscles, which this project wants and neither body has: there is no published fly to copy that from.

## 4. What is in MuJoCo, and what of it we would have to find again

MuJoCo's engine is 77,000 lines of C. The model compiler, the file reader and the drawing are another 75,000. The sub-agent's estimate of what a hinge tree with simple contacts, limits and servos uses is 9,000 to 12,000 lines.

**What a fly's engine can leave out:** soft bodies, signed-distance and mesh collision (about 9,000 lines); islands and sleeping (1,900); inverse dynamics and derivatives by differences (1,200); the drawing, printing and model files; tendons (840) if muscles act on joints; closed loops (480).

**What holds knowledge that is dear to find again**, most costly first:

1. **Soft contact with a solver that converges.** Contact is posed as a convex problem with a softness given as a time constant and a damping ratio, and solved by Newton's method. Years of design are in it. The alternative is what we have: a spring, whose stiffness we choose.
2. **Taking contact and servo forces together at the end of the step** (the `discrete` integrator, September 2026). This is what let MuJoCo take a 1 ms step on our test fly. For a servo on a hinge, the term it adds is the one our solver already adds; what ours lacked was the same treatment of the contact. Its own documentation calls it new and subject to change.
3. **The bookkeeping of what is taken implicitly.** Eight fixes over four years were for this: a servo at its limit, a switched-off actuator, a muscle beside a plain actuator. Each gave motion that looked right and was wrong.
4. **Light parts and servos at their limit.** MuJoCo has not solved this. A servo at its force limit is integrated plainly, and the documented answer is to add inertia and damping to the joint.
5. **Simple shapes in awkward positions.** Capsules nearly parallel, boxes deep in each other: five fixes.
6. **A muscle model** (145 lines) with its automatic length range (170). Small, but its choices would otherwise be made blind.
7. **Tendons that wrap** (840 lines, three fixes), if muscles are ever routed over joints.
8. **The fluid model for wings** (about 1,000 lines with its derivatives), for flight.

**The changelog as a count of what goes wrong.** Of 143 recorded fixes since 2021, about 50 are in dynamics, integration, contact, actuators or collision. Most describe plausible but wrong motion, not a crash. That is the honest size of the debt: tens of subtle errors over five years in a mature engine, and we would make our own share.

**Two things MuJoCo does not give.**

- **The same bits on another machine.** "Exact reproducibility is only guaranteed within a single version, on the same architecture." It uses the platform's maths library and hand-written vector code.
- **Good behaviour at this scale by default.** In ordinary units a tibia's inertia is below its smallest allowed number and the model will not compile; its default contact is a hundred times too soft for a fly.

**Reuse.** The source is under Apache 2.0 and the documentation under CC BY 4.0. Writing the documented algorithms again in Rust is not restricted; translating a file is allowed with its notices kept. (A reading of the licence, not legal advice.)

## 5. Why Rapier is slow, and what is in it

**Measured:** a profile of the Rapier arm. Building the dense mass matrix takes 65% of the time and factorising it 13%. Contacts and collision detection together are under 5%.

**From the source:**

- What Rapier calls solver iterations are substeps, and each one works out the whole jointed body again: its kinematics, a dense Jacobian for each of 19 bodies, two dense 24 by 24 mass matrices, and two factorisations on fresh copies. The comments in the code ask for sparse matrices and for the allocation to go.
- The cost fits 15 microseconds a step plus 52 for each substep. The 15 is the machinery of a general engine (collision, islands, graphs) and is itself four times our whole step.
- There is no articulated-body algorithm in it. Its contact rows against a jointed body are solved one at a time, outside the fast path, with the comment that this path has not been optimised "since it relies on multibodies which are already much slower than regular bodies".
- **Not fixable by us at a fair price.** Settings reach 67 microseconds. A modest patch might halve what is left. Reaching MuJoCo's speed means replacing the mass-matrix algorithm in the part its maintainers are still repairing: 9 of its 12 fixes for jointed bodies came in the five months before this version.

**A warning worth keeping.** Rapier's documentation says of the algorithm our solver uses that it is "extremely unstable in practice". Our tests below do not show that, on this body. It is one more reason to test against a reference and not to trust agreement on one gait.

**What is in Rapier that we would need:**

- **Its list of what must be pinned down for the same bits everywhere.** This is the most useful thing in it for us: the maths functions from a library in plain Rust; no fused multiply-add; a fixed vector width; containers that iterate in a fixed order; signed zeros made one; no flush-to-zero flag; every ordering fixed by a rule; and care on restoring a snapshot. Several of these do not show on one machine.
- **Its collision library, `parry`**, which can be used without Rapier: exact contact between balls, capsules, cylinders, boxes and planes, and ray casts, under Apache 2.0, with the same determinism switch. It is 80,000 lines and would be a dependency of the core. Not needed for feet on a floor; worth it when shapes rest on faces or legs touch legs.

## 6. Our solver, pressed harder

New tests on `scripts/spike-articulated/own`, all measured. Commands are in the file's header and in section 10.

**The dynamics converge.** A fly thrown into the air, tumbling, joints swinging freely, no servo, no ground. Its energy must stay and its momentum must change only by its weight.

| Step, ms | Largest energy error, as a share of the kinetic energy at the start |
|---|---|
| 0.2 | 0.43 |
| 0.1 | 0.21 |
| 0.05 | 0.11 |
| 0.025 | 0.054 |

The error halves when the step halves, which is what this integrator should do and what a wrong term in the dynamics would not do. It also shows the integrator is of first order: limbs swinging freely at 80 rad/s are followed poorly at 0.1 ms. A fly's joints are damped and held, so this is the worst case, but it is a reason to consider a better integrator later.

**The walk settles as the step shrinks**, once the ground's stiffness is a fixed number and not set from the step: 12.226, 12.246, 12.249, 12.253 mm/s at 0.2, 0.1, 0.05 and 0.025 ms. The change with the step reported in [[body physics|body-physics.md]] was the stiffness changing, not the integration.

**The cost grows in proportion to the joints:** 3.8 microseconds a step at 18 joints, 7.1 at 36, 13.7 at 72, 20.2 at 108, 40.0 at 216.

**A fly with a real leg's far end is harder, and one borrowed idea answers it.** The test fly was given four tarsal segments of 0.00005 mg on sprung hinges, with the spring and damper of the flybody model: 42 joints, the body 18,000 times its lightest part. Ground stiffness fixed.

| Step, ms | Ground as before (force taken at the start of the step) | Ground taken at the end of the step |
|---|---|---|
| 0.2 | does not come to rest; falls when walking | at rest; walks at 12.13 mm/s |
| 0.1 | does not come to rest; walks with six times the slip and veers | at rest; walks at 11.99 |
| 0.05 | at rest; walks at 12.03 | at rest; walks at 12.01 |

- "Taken at the end of the step" is the idea of MuJoCo's new integrator applied to a spring: the force is what it will be after the step, and the rest becomes an inertia added to the foot. It is about thirty lines, and it costs nothing a step.
- With the old ground, an added joint inertia of 0.01 mg mm² (a tenth of flybody's) also gives a clean walk at 0.1 ms. The new ground needs none.
- **Not yet understood:** on the simple fly the new ground stands at rest even at 1 ms, but the walk fails at 0.5 and 1 ms, where a foot slides. The sliding part is still taken at the start of the step. This is the next thing to look at, and it is the kind of thing section 4 warned of.

## 7. Will it grow slow as it grows?

The user's worry: an engine that is fast because it does little may slow as it is asked for more. Taking each thing it may be asked for:

| What is added | What it does to the cost | Why |
|---|---|---|
| More joints (a full leg, a head, an abdomen, wings) | In proportion | Measured above. 108 joints at 0.1 ms is 4 ms for a 20 ms tick, against 29 ms for the brain |
| More feet and shapes touching | In proportion to the contacts | Each contact is a force, not a row in a system to be solved. This is where a constraint solver's cost grows faster |
| More flies | In proportion, and each fly can have its own thread | Flies touch each other rarely |
| Many things in the world | Finding which pairs are near needs a grid once there are hundreds | A known, small piece of work |
| Something stiff: a hard floor, a stiff tendon, a strong muscle on a light segment | **This is the real risk.** A stiffer thing needs a shorter step, and the cost rises as the step falls | Answered thing by thing by taking that force at the end of the step, as now for servos and the ground. Each needs its own derivation and its own test |
| Closed loops (a leg model with a four-bar linkage, a wing hinge) | Does not fit this algorithm; would need a constraint solver beside it | Neither published body has one. If the research needs one, that is the moment to think again |
| A better contact (true stiction, rolling, a cone solved exactly) | Would mean a small solver over the feet in contact, perhaps 20 rows | Possible on top of what there is; MuJoCo's design is the guide |

So the cost does not creep with size. It jumps with stiffness, and it would jump with closed loops. Both are visible in advance.

## 8. The risks, and what contains each

| Risk | How likely, how bad | What contains it |
|---|---|---|
| A quiet error in the physics: motion that looks right and is not | Likely at some point; bad, because the project's findings rest on the body | A reference: the same body and commands run in MuJoCo from Python, stored as golden files, compared in the core's tests. Conservation and convergence tests like those above, kept. Three engines agreeing within 10% is where this starts |
| Stiffness forcing the step down as muscles and adhesion arrive | Likely | Take each stiff force at the end of the step; measure the longest clean step after every addition and record it in [[benchmarks\|benchmarks.md]] |
| Scope growing into a general engine | Possible | A written scope (section 9) and a rule: nothing is added that no body in the repository uses |
| Results differing between machines | Certain unless designed for | Rapier's list (section 5), from the start: the kernel's exact functions extended to sine, cosine and square root; fixed orders; a golden hash checked on a second machine before it is relied on |
| Maintenance | Certain, modest | The engine is small (the spike is 800 lines; a first real version perhaps 3,000) and has one user |
| The research needing what was left out | Possible | The body is an interface. A second body on MuJoCo, behind that interface, remains possible and is not closed off by any of this |

## 9. Recommendation

**Write our own, as a domain-specific engine for an articulated animal, in the core, in plain Rust.**

Four things make this more than "from scratch":

1. **A scope written down first.** A tree of hinges on a free body. Servos, springs, dampers and limits on joints. Contact of points and capsules with the ground and with simple shapes, soft, with friction and adhesion. Forces read back at each foot. Nothing else until a body needs it.
2. **MuJoCo's documented designs taken where it has them**, with attribution: forces taken at the end of the step; softness given as a time constant and a damping ratio, scaled by the inertia at the contact; its muscle curves when muscles come; its list of what goes wrong (section 4) as a checklist of tests.
3. **MuJoCo as the reference.** A tool in `tools/`, like the one for Brian2, that builds the same body from the same description, runs the same commands in MuJoCo through its Python package, and stores what happened. No C++ in the repository and nothing for the core to link. This is what answers "an established engine has already fixed the bugs": we do not get its fixes, but we find out when we differ from it.
4. **Rapier's determinism list applied from the first day**, and `parry` kept in mind for the day shapes need exact contact.

**When to think again** (written down so that it is not argued away later):

- The research needs a body with closed loops or wrapped tendons.
- After muscles and adhesion are in, the longest clean step is under 0.02 ms, so that a fly's body costs more than its brain.
- Our engine and the reference disagree in a way two attempts do not explain.
- The engine passes about 6,000 lines without a new body having needed the growth.

**What this costs against linking MuJoCo:** the published bodies cannot simply be loaded (their segments, masses and joint ranges can be taken as data, with notices); muscles and tendons are ours to write when the time comes; and the contact model will be simpler than MuJoCo's for some time.

**On whether it could end up better than the general engines for this job:** on the evidence here, for this narrow job, it is already cheaper per step than both, exact to repeat, and with one borrowed idea it handled real mass ratios without the artificial inertia the published models need. That is one body and one gait. It is a reason to go on, not a result.

## 10. What this review did not do

- I did not read MuJoCo's or Rapier's source through. Sections 3 to 5 rest on sub-agents' reading, spot-checked at seven places.
- Neither sub-agent read the whole of its changelog; the counts are from keyword search and first lines.
- Nothing here tests muscles, adhesion, flight, capsules, or two flies.
- The walk failing at 0.5 and 1 ms with the new ground was not run down.
- One machine.
- Other physics engines in Rust were not surveyed.

The new tests, from `scripts/spike-articulated/own`: `cargo run --release -- physics` (free fall), `-- size` (cost against joints), `-- walk <step>` (one walk), with `GROUND_K=400000` for a fixed ground, `TARSI=1` for the light tarsal segments, `ARMATURE=0.01` for added joint inertia and `IMPLICIT_GROUND=1` for the ground taken at the end of the step.
