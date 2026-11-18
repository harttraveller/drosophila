2026-11-15. The user said to go ahead with the leg model.

## Done

- **`uv run body-model`** (`tools/bodyref/drosophila_bodyref/model.py`): reads the flybody model's file as data with MuJoCo, in its default, standing pose, and writes `crates/drosophila-core/bodies/fly-legs.json`: 48 joints, 28 pads, 0.9846 mg. `bodies/NOTICE.md` says what was taken and what was changed.
- **`sim/jointed.rs`**: `JointedBody`, a second implementation of the body interface, on the project's physics engine. Six muscle groups to a leg drive three joints; joint angles and speeds, contact and load are reported on the channels the list already had. Everything that is not legs (the proboscis, the reserves) is kept by the reduced body's own code.
- **`FlyBody`** and **`BodyKind`**: a fly's body is one or the other; a scenario chooses with `"body": "jointed"`, and one that does not is as it was, byte for byte.
- **Engine**: a floor at any height, and a root that something outside can move.
- **Tests** (`tests/jointed.rs`, five): what it is made of; what it does limp; each of the 36 muscle groups against its name; a reflex written in the test that holds it standing; a scenario that uses it, and the world moving it.
- **Docs**: [[deviations|deviations.md]] section [[deviations#8. The jointed body: stand-ins|8]], [[Q028 leg motor neurons|Q028]], [[plan|plan.md]], [[benchmarks|benchmarks.md]], [[backlog|backlog.md]], [[references|references.md]], `AGENTS.md`.

## Found

- **Limp, the body does not collapse.** It settles 0.29 mm and rests with 74% of its weight on its legs, because the joint between coxa and femur is 0.15 rad from its stop in the flybody model's pose and the stop takes the load. So standing is not evidence of anything with this body; the tests say so.
- **A reflex in a test holds it standing at a tick of 2 ms.** At 20 ms, the tick used so far, feedback through the brain is slower than a leg ([[Q028 leg motor neurons|Q028]], H3).
- **MaleCNS's leg motor neurons** are 381 in 38 types; 19 of the types, 41 neurons, are named only by number. The three pairs of legs are not copies of each other.

## Decisions, all declared in `deviations.md`

- A muscle group is a torque with a top speed, with no stiffness: nothing in the body holds a posture.
- One upright axis at the body.
- The tarsus's first joint held by a spring as stiff as flybody's servo.
- The reading of motor neuron names onto muscle groups is from memory and is not used yet: no harness entry was written.

## Not done

- The harness's `leg_muscle` entries and the unmodified brain's baseline: step 3.
- What is in [[backlog|backlog.md]], "The jointed body: what is left": the app does not draw the legs; no tether; no adhesion; no bench measures of a leg.

## Note, 2026-11-15, later the same day

Asked whether the joints are the fly's, I compared the body's file with the flybody model's joint list and found a departure that was in the generator but not in the records: the flybody model has two hinges between coxa and femur (`femur`, `femur_twist`) and the generator takes only the first. A leg has 8 hinges where the model's has 11 (two fewer at the body, one fewer at the femur). Now recorded in [[deviations|deviations.md]] section [[deviations#8. The jointed body: stand-ins|8]], `bodies/NOTICE.md`, the generator's text and `sim/jointed.rs`. No code or data changed.
