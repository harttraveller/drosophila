2026-11-15. After finding that the jointed body could hardly lift a front foot ([[findings|findings.md]], entry [[findings#31. The jointed body can hardly lift a front foot behind where it stands|31]]) I recommended giving its legs the flybody model's joints before any motor neuron is connected. The user: "If you think that's the way to go then definitely restore the flybody's joints."

## Done

- **The body** (`crates/drosophila-core/bodies/fly-legs.json`, written by `uv run body-model`): eleven hinges to a leg where there were eight. The three hinges the model puts on the coxa and the two it puts on the femur are there, with its axes, ranges, springs and dampers, in its order. The hand-set upright axis at the body is gone. 66 joints, the same 28 pads, the same 0.9846 mg.
- **A joint of several hinges is a chain of links at one place**, of which all but the last are only joints: no mass, no inertia. The engine has one hinge to a link and needed nothing but to be allowed such a link (`Mechanism::check`); the articulated-body algorithm does not care.
- **The tool checks its own work against MuJoCo**: each time it writes the body it places the links as the core places them, at twenty poses drawn at random within the hinges' ranges, and compares every segment's centre of mass with where MuJoCo puts the model's. Within 4e-12 mm. That is what shows that a chain turns in the order MuJoCo turns a body's hinges.
- **The channel list is at version 4**: `leg_hinge_angle` and `leg_hinge_velocity` for the three hinges `leg_joint_angle` has no element for (`coxa_abduct`, `coxa_twist`, `femur_twist`), and `leg_hinge_muscle` with a `_pos` and a `_neg` group for each of those and for `coxa`. Added at the end, as the list's rule says, so no slot moved: 71 channels, 3,100 sensor values, 144 actuator values.
- **The jointed body** drives six hinges a leg with twelve groups: `lift`, `depress`, `flex` and `extend` as before, and the eight new ones. `protract` and `retract` are read by nothing.
- **The drawn figure** was written again (`uv run body-figure`): the same 63 surfaces on links with new names. A body is drawn as 67 parts.
- **The picture of the reduced body's gait** turns six hinges to put a foot where the gait has it, where it turned three.
- **Tests**: the body is the model's (66 links, 18 of them only joints); each of the 72 groups turns its hinge its way; `protract` moves nothing; the test's reflex still holds the fly standing at a tick of 2 ms; a joint of two hinges with nothing between them keeps its energy (2.7 parts in ten thousand at 0.1 ms, half that at half the step) and moves as one with a part of a billionth of a milligram between; every foot can be lifted clear anywhere along a step. Counts in the backend's, the window's and the Python tests.
- **Looked at** in a headless browser (both bodies, a walking reduced fly, the limp jointed fly), and the window's self-test run: 67 parts.

## Why the new groups are named after hinges and not after movements

I read from the model, at its standing pose, which way each hinge moves the foot. It differs between the pairs of legs: the `coxa` hinge swings a front foot forwards and up, and a middle or hind foot mostly up and out; `coxa_twist` is what swings a middle foot forwards. So no hinge of the coxa is "protraction" in all legs, and naming a group `protract` would have been a claim that is false for two pairs of legs out of three. The groups are `coxa_abduct_pos`, `coxa_twist_neg` and so on, in the model's own sign. `lift`/`depress` and `flex`/`extend` keep their names, which are true of their hinges in every leg, and the tests check it.

This makes the next step harder, and says why: a promotor or a rotator of the fly is not one group here but some share of three hinges, different in each pair of legs ([[Q028 leg motor neurons|Q028]]).

## Measured

- **Lifting a foot**: a front foot 0.45 mm behind where it stands can be lifted about half a millimetre (0.03 mm before); every foot 2 mm or more elsewhere along a step. [[limitations|limitations.md]], [[limitations#^H14|H14]], lifted.
- **Limp**, the fly sinks further and more slowly than it did: 0.45 mm in a second, 0.52 in three, 0.54 in six, creeping and leaning to its right, 60% of its weight on its legs (0.29 mm and 74% before). It has more joints to give at.
- **Cost**: 15.5 microseconds a step, 3.1 ms for a 20 ms tick (11.0 and 2.2 before). [[benchmarks|benchmarks.md]].
- **A film** of six seconds is 1.7 MB (469 numbers a tick).

## Not done, and said

- **No run of this body is compared with MuJoCo.** The golden files are of the test fly, whose joints are single hinges. Kinematics is checked against MuJoCo; dynamics with links of no mass rests on the test above ([[limitations|limitations.md]], [[limitations#^H16|H16]]; backlog).
- **The tarsus's four outer joints** are four sprung hinges; the model drives them together through a tendon ([[limitations#^H17|H17]]).
- **Each hinge has a pair of muscle groups of its own**, which is not how a fly's muscles pull ([[limitations#^H5|H5]]; backlog).
- **Nothing is connected to the new muscle channels.** Plan phase 8, step 3, is next, and has not been started.

## Checks

`uv run check`: all 14 steps pass. `uv run body-model --check` and `uv run body-figure --check`: same. `bench_body` run and recorded. The window's self-test passes.
