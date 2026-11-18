# The physics comparison: one test fly, three engines

Throwaway code for plan phase 8, step 1. Each engine builds the fly of `spec.json`, runs the same tests and writes `results/<engine>.json`. The write-up is `vault/report/body physics.md`.

## The fly

A rigid body with six legs of three segments. 18 hinge joints, 24 degrees of freedom with the free body. Body frame: x forwards, y to the left, z up, origin at the body's centre of mass. World: z up, ground is the plane z = 0.

For leg `i` with hip `h` (body frame), azimuth `a` and side `s` (+1 left, -1 right), and joint angles `q1` (protract), `q2` (lift), `q3` (flex):

- **Joint 1, protract**, at the hip, about the body's z axis. The leg's outward direction in the body's horizontal plane is at azimuth `a - s*q1` from the body's x axis (counter-clockwise seen from above). So positive `q1` swings a leg forwards on both sides. Call that horizontal unit vector `o = (cos(a - s*q1), sin(a - s*q1), 0)`.
- **Coxa**: from the hip along `o`, length `coxa.length`. It stays horizontal in the body frame.
- **Joint 2, lift**, at the coxa's far end, about the horizontal axis perpendicular to `o`. The femur points along `o*cos(q2) + z*sin(q2)`: positive `q2` raises it.
- **Joint 3, flex**, at the femur's far end, about the same axis. The tibia points along `o*cos(q2 - q3) + z*sin(q2 - q3)`: `q3 = 0` is a straight leg and positive `q3` bends the tibia down.
- **Foot**: a sphere of `foot.radius` centred on the tibia's far end.

Standing (`stand` angles): the foot is 1.313 mm out from the hip and 0.690 mm below it, so the body's centre stands 0.870 mm above the ground (0.690 + 0.150 + 0.030).

Masses: the body's inertia about its own axes is given. Each segment is a uniform thin rod of its length and mass (inertia `m*L^2/12` about its middle, across; `m*r^2/2` along, with `segments.radius`). Total mass 0.984 mg.

Contact: only the six feet and the three belly spheres touch the ground. Nothing touches itself. Friction coefficient `foot.friction` for all of them.

Servo: each joint has a position servo, torque `kp*(target - q) - kd*qdot`, limited to `torque_limit` either way. How the engine applies it (as an explicit torque, an implicit motor, an actuator) is the engine's best way; say which.

## The tests

Run each at every step length in `steps`. A run **fails** if any number becomes NaN or infinite, or the body's centre goes below 0.45 mm (it is on its belly) or above 5 mm.

Start: body upright at height `0.870 + start.drop` mm, all joints at `stand`, everything at rest.

- **stand**: hold `stand` for `tests.stand_seconds`. Report, over the last second: mean and standard deviation of the body's height; the largest tilt of the body's z axis from the world's (rad); the largest joint error (rad); how far the body's centre moved horizontally over the whole run (mm); the kinetic energy at the end (mg mm^2/s^2).
- **step**: hold `stand` until `gait.starts_at`, then walk with a tripod gait until `tests.step_seconds`. For leg `i`, `p = frac(gait.frequency * (t - starts_at) + offsets[i])`, and with `A = protract_amplitude * ramp`, `H = lift_amplitude * ramp`, `ramp = min(1, (t - starts_at) / gait.ramp)`:
  - stance, `p < stance_fraction`: `q1 = A * (1 - 2*p/stance_fraction)`, `q2 = stand`, `q3 = stand`.
  - swing, otherwise: with `u = (p - stance_fraction) / (1 - stance_fraction)`: `q1 = A * (2*u - 1)`, `q2 = stand + H * sin(pi*u)`, `q3 = stand`.
  Report: distance travelled along the body's starting x axis (mm) and sideways (mm); the mean speed from `starts_at + ramp` to the end (mm/s); the standard deviation of the height and the largest tilt over that time; the mean distance a foot slides on the ground per stance (mm), counting a foot as down when its centre is below `foot.radius + 0.01`; the change of heading (rad).
- **speed**: wall time per step for the step test, one fly, single thread, as microseconds per step (best of three). Then for 10 and 100 flies stepped in one process on one thread (separate worlds or one world, say which), microseconds per step per fly.
- **repeat**: run the step test twice in one process and once in another process. Hash every body's position, orientation and velocity at the end as raw bits. Say whether the three hashes are equal.

## The result file

`results/<engine>.json`:

```json
{
  "engine": "name and version",
  "how": "the integrator, the joint model, how the servo and the contacts are done, anything overridden",
  "runs": [
    {"dt": 0.0002, "stand": {"failed": false, "height_mean": 0.0, "height_sd": 0.0, "tilt_max": 0.0, "joint_error_max": 0.0, "drift": 0.0, "kinetic_end": 0.0},
     "step": {"failed": false, "forward": 0.0, "sideways": 0.0, "speed": 0.0, "height_sd": 0.0, "tilt_max": 0.0, "slip_per_stance": 0.0, "heading_change": 0.0},
     "speed": {"us_per_step_1": 0.0, "us_per_step_per_fly_10": 0.0, "us_per_step_per_fly_100": 0.0},
     "repeat": {"same_process": true, "other_process": true}}
  ],
  "notes": ["anything a reader must know: what failed and why, what had to be tuned"]
}
```

A failed test has `"failed": true` and a `"why"`. Do not tune the fly to make an engine pass: change only what the engine itself offers (its solver settings), and write down every setting changed.
