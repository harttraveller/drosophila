//! The protocol's tests: the kinematic checks, stand, step, speed and repeat.
use crate::fly::*;
use crate::spec::Spec;
use rapier3d::prelude::*;
use serde_json::{json, Map, Value};
use std::time::Instant;

fn pos(world: &PhysicsWorld, h: RigidBodyHandle) -> [f64; 3] {
    let p = world.bodies[h].translation();
    [p.x as f64, p.y as f64, p.z as f64]
}

/// Tilt of the body's z axis from the world's, and heading of its x axis about the world's
/// z, both from the quaternion in f64 (acos of an f32 near 1 would lose the small angles).
fn tilt_and_heading(world: &PhysicsWorld, h: RigidBodyHandle) -> (f64, f64) {
    let [x, y, z, w] = world.bodies[h].rotation().to_array().map(|c| c as f64);
    let zx = 2.0 * (x * z + w * y);
    let zy = 2.0 * (y * z - w * x);
    let zz = 1.0 - 2.0 * (x * x + y * y);
    let xx = 1.0 - 2.0 * (y * y + z * z);
    let xy = 2.0 * (x * y + w * z);
    (zx.hypot(zy).atan2(zz), xy.atan2(xx))
}

/// The protocol's failure rule, checked after every step.
fn failure(world: &PhysicsWorld, fly: &Fly, t: f64) -> Option<String> {
    // Rapier disables and rolls back a body whose state went non-finite, so a NaN shows up
    // here and not in the body's state.
    let q = world.quarantine();
    if !q.is_empty() {
        return Some(format!(
            "non-finite state at t = {t:.4} s: Rapier quarantined {} bodies",
            q.bodies().len()
        ));
    }
    if !all_finite(world, fly) {
        return Some(format!("non-finite state at t = {t:.4} s"));
    }
    let z = pos(world, fly.body)[2];
    if z < 0.45 {
        return Some(format!("body centre at {z:.3} mm, below 0.45 mm (on its belly), at t = {t:.4} s"));
    }
    if z > 5.0 {
        return Some(format!("body centre at {z:.3} mm, above 5 mm, at t = {t:.4} s"));
    }
    None
}

#[derive(Default)]
struct MeanSd {
    n: f64,
    sum: f64,
    sum2: f64,
}

impl MeanSd {
    fn add(&mut self, x: f64) {
        self.n += 1.0;
        self.sum += x;
        self.sum2 += x * x;
    }
    fn mean(&self) -> f64 {
        self.sum / self.n
    }
    fn sd(&self) -> f64 {
        (self.sum2 / self.n - self.mean().powi(2)).max(0.0).sqrt()
    }
}

/// Largest joint error against `targets`, and the largest torque the servo law asks for
/// (before the limit), over all 18 joints.
fn joint_error_and_demand(world: &PhysicsWorld, spec: &Spec, fly: &Fly, targets: &[[f64; 3]; 6]) -> (f64, f64) {
    let mut err: f64 = 0.0;
    let mut demand: f64 = 0.0;
    for leg in 0..6 {
        for k in 0..3 {
            let (q, qdot) = joint_state(world, fly, leg, k);
            err = err.max((q - targets[leg][k]).abs());
            demand = demand.max((spec.kp * (targets[leg][k] - q) - spec.kd * qdot).abs());
        }
    }
    (err, demand)
}

fn failed(why: String) -> Value {
    json!({"failed": true, "why": why})
}

/// Rounds for the result file: 7 significant digits is all f32 state carries.
fn r(x: f64) -> Value {
    if !x.is_finite() {
        return Value::Null;
    }
    if x == 0.0 {
        return json!(0.0);
    }
    let digits = 7 - 1 - x.abs().log10().floor() as i32;
    let scale = 10f64.powi(digits);
    json!((x * scale).round() / scale)
}

/// Stand: hold `stand` for `stand_seconds`.
pub fn stand(spec: &Spec, eng: &Engine, dt: f64) -> Value {
    let (mut world, flies) = make_world(spec, eng, dt, &[[0.0, 0.0]]);
    let fly = &flies[0];
    let n = (spec.stand_seconds / dt).round() as usize;
    let last = n - (1.0 / dt).round() as usize; // samples after step `last` are the last second
    let targets = [spec.stand; 6];
    let start = pos(&world, fly.body);
    let mut height = MeanSd::default();
    let (mut tilt_max, mut err_max, mut demand_max, mut drift_max): (f64, f64, f64, f64) = (0.0, 0.0, 0.0, 0.0);
    let mut foot_min = f64::MAX;
    let mut speed_max: f64 = 0.0;
    for k in 0..n {
        apply_servo(&mut world, spec, eng, fly, &targets);
        world.step();
        let t = (k + 1) as f64 * dt;
        if let Some(why) = failure(&world, fly, t) {
            return failed(why);
        }
        let p = pos(&world, fly.body);
        drift_max = drift_max.max((p[0] - start[0]).hypot(p[1] - start[1]));
        let (err, demand) = joint_error_and_demand(&world, spec, fly, &targets);
        demand_max = demand_max.max(demand);
        if k + 1 > last {
            height.add(p[2]);
            tilt_max = tilt_max.max(tilt_and_heading(&world, fly.body).0);
            err_max = err_max.max(err);
            speed_max = speed_max.max(world.bodies[fly.body].linvel().length() as f64);
            for leg in 0..6 {
                foot_min = foot_min.min(foot_position(&world, spec, fly, leg)[2]);
            }
        }
    }
    let end = pos(&world, fly.body);
    let mut m = Map::new();
    m.insert("failed".into(), json!(false));
    m.insert("height_mean".into(), r(height.mean()));
    m.insert("height_sd".into(), r(height.sd()));
    m.insert("tilt_max".into(), r(tilt_max));
    m.insert("joint_error_max".into(), r(err_max));
    m.insert("drift".into(), r((end[0] - start[0]).hypot(end[1] - start[1])));
    m.insert("kinetic_end".into(), r(kinetic_energy(&world, fly)));
    // Not asked for by the protocol; kept because they say how the fly stood.
    m.insert(
        "extra".into(),
        json!({
            "drift_largest_during_run": r(drift_max),
            "body_speed_max_last_second": r(speed_max),
            "foot_sink_max_last_second": r(spec.foot_radius - foot_min),
            "servo_torque_demand_max": r(demand_max),
            "asleep_at_end": world.bodies[fly.body].is_sleeping(),
        }),
    );
    Value::Object(m)
}

/// Step: hold `stand` until `starts_at`, then the tripod gait until `step_seconds`.
/// Returns the result and the hash of the final state.
pub fn step(spec: &Spec, eng: &Engine, dt: f64) -> (Value, Option<u64>) {
    let (mut world, flies) = make_world(spec, eng, dt, &[[0.0, 0.0]]);
    let fly = &flies[0];
    let n = (spec.step_seconds / dt).round() as usize;
    let from = ((spec.starts_at + spec.ramp) / dt).round() as usize; // the window starts after this many steps
    let start = pos(&world, fly.body);
    let heading_start = tilt_and_heading(&world, fly.body).1;
    let mut at_window = start;
    let mut height = MeanSd::default();
    let (mut tilt_max, mut err_max, mut demand_max): (f64, f64, f64) = (0.0, 0.0, 0.0);
    let mut foot_min = f64::MAX;
    let mut body_min = f64::MAX;
    // Slip: horizontal path of each foot's centre between consecutive samples at both of
    // which it is down (centre below foot radius + 0.01).
    let down_below = spec.foot_radius + 0.01;
    let mut prev_foot = [[0.0f64; 3]; 6];
    let mut prev_down = [false; 6];
    let mut slide = 0.0;
    let mut slide_in_stance = 0.0; // the part of it while the leg is commanded to be in stance
    let mut episodes = 0usize;
    let (mut stance_n, mut stance_down, mut swing_n, mut swing_down) = (0usize, 0usize, 0usize, 0usize);
    for k in 0..n {
        let targets = spec.gait_targets(k as f64 * dt);
        apply_servo(&mut world, spec, eng, fly, &targets);
        world.step();
        let t = (k + 1) as f64 * dt;
        if let Some(why) = failure(&world, fly, t) {
            return (failed(why), None);
        }
        let (err, demand) = joint_error_and_demand(&world, spec, fly, &targets);
        demand_max = demand_max.max(demand);
        if k + 1 < from {
            continue;
        }
        let p = pos(&world, fly.body);
        let feet: Vec<[f64; 3]> = (0..6).map(|leg| foot_position(&world, spec, fly, leg)).collect();
        if k + 1 == from {
            at_window = p;
            for leg in 0..6 {
                prev_foot[leg] = feet[leg];
                prev_down[leg] = feet[leg][2] < down_below;
            }
            continue;
        }
        height.add(p[2]);
        body_min = body_min.min(p[2]);
        tilt_max = tilt_max.max(tilt_and_heading(&world, fly.body).0);
        err_max = err_max.max(err);
        for leg in 0..6 {
            let f = feet[leg];
            let down = f[2] < down_below;
            foot_min = foot_min.min(f[2]);
            if down && prev_down[leg] {
                let d = (f[0] - prev_foot[leg][0]).hypot(f[1] - prev_foot[leg][1]);
                slide += d;
                if spec.in_stance(leg, t) {
                    slide_in_stance += d;
                }
            }
            if down && !prev_down[leg] {
                episodes += 1;
            }
            if spec.in_stance(leg, t) {
                stance_n += 1;
                stance_down += down as usize;
            } else {
                swing_n += 1;
                swing_down += down as usize;
            }
            prev_foot[leg] = f;
            prev_down[leg] = down;
        }
    }
    let end = pos(&world, fly.body);
    let window = spec.step_seconds - (spec.starts_at + spec.ramp);
    // Each leg is commanded one stance per gait cycle.
    let stances = 6.0 * spec.gait_frequency * window;
    let mut m = Map::new();
    m.insert("failed".into(), json!(false));
    m.insert("forward".into(), r(end[0] - start[0]));
    m.insert("sideways".into(), r(end[1] - start[1]));
    m.insert("speed".into(), r((end[0] - at_window[0]) / window));
    m.insert("height_sd".into(), r(height.sd()));
    m.insert("tilt_max".into(), r(tilt_max));
    m.insert("slip_per_stance".into(), r(slide / stances));
    m.insert("heading_change".into(), r(tilt_and_heading(&world, fly.body).1 - heading_start));
    m.insert(
        "extra".into(),
        json!({
            "height_mean": r(height.mean()),
            "body_height_min": r(body_min),
            "commanded_stances_in_window": stances,
            "contact_episodes_in_window": episodes,
            "slip_per_contact_episode": r(slide / (episodes.max(1) as f64)),
            "slip_per_stance_counting_only_commanded_stance": r(slide_in_stance / stances),
            "fraction_of_commanded_stance_with_foot_down": r(stance_down as f64 / stance_n.max(1) as f64),
            "fraction_of_commanded_swing_with_foot_down": r(swing_down as f64 / swing_n.max(1) as f64),
            "foot_sink_max": r(spec.foot_radius - foot_min),
            "joint_error_max": r(err_max),
            "servo_torque_demand_max": r(demand_max),
        }),
    );
    (Value::Object(m), Some(state_hash(&world, &flies)))
}

pub struct Timing {
    pub us_per_step_per_fly: f64,
    pub hash: u64,
    /// Every fly finite and with its centre between 0.45 and 5 mm at the end.
    pub all_up: bool,
}

/// The first `steps` steps of the step test for `flies` flies with nothing measured, best of
/// `reps` runs, timing only the loop that sets the servo targets and steps the world(s).
/// `one_world`: all the flies in one Rapier world on a 10 mm grid over one ground; otherwise
/// one world per fly, stepped in turn.
pub fn time_step_test(spec: &Spec, eng: &Engine, dt: f64, flies: usize, one_world: bool, steps: usize, reps: usize) -> Timing {
    let n = steps;
    let mut best = f64::MAX;
    let mut hash: u64 = 0;
    let mut all_up = true;
    for _ in 0..reps {
        let side = (flies as f64).sqrt().ceil() as usize;
        let grid: Vec<[f64; 2]> = (0..flies).map(|i| [(i % side) as f64 * 10.0, (i / side) as f64 * 10.0]).collect();
        let mut worlds: Vec<(PhysicsWorld, Vec<Fly>)> = if one_world {
            vec![make_world(spec, eng, dt, &grid)]
        } else {
            (0..flies).map(|_| make_world(spec, eng, dt, &[[0.0, 0.0]])).collect()
        };
        let t0 = Instant::now();
        for k in 0..n {
            let targets = spec.gait_targets(k as f64 * dt);
            for (world, in_world) in worlds.iter_mut() {
                for fly in in_world.iter() {
                    apply_servo(world, spec, eng, fly, &targets);
                }
                world.step();
            }
        }
        let wall = t0.elapsed().as_secs_f64();
        best = best.min(wall);
        hash = 0;
        for (world, in_world) in &worlds {
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3) ^ state_hash(world, in_world);
            for fly in in_world {
                let z = pos(world, fly.body)[2];
                all_up &= all_finite(world, fly) && (0.45..=5.0).contains(&z);
            }
        }
    }
    Timing { us_per_step_per_fly: best / n as f64 / flies as f64 * 1e6, hash, all_up }
}

/// Number of steps of the whole step test at step length `dt`.
pub fn step_test_steps(spec: &Spec, dt: f64) -> usize {
    (spec.step_seconds / dt).round() as usize
}

/// The step test for one fly with nothing measured; the hash of the final state.
pub fn step_hash(spec: &Spec, eng: &Engine, dt: f64) -> u64 {
    let (mut world, flies) = make_world(spec, eng, dt, &[[0.0, 0.0]]);
    let n = (spec.step_seconds / dt).round() as usize;
    for k in 0..n {
        let targets = spec.gait_targets(k as f64 * dt);
        apply_servo(&mut world, spec, eng, &flies[0], &targets);
        world.step();
    }
    state_hash(&world, &flies)
}

/// The checks the task asks for before any test: the standing geometry and the sign of each
/// joint, read from Rapier's own bodies after Rapier's own forward kinematics, against the
/// protocol's formulas. Panics if any is wrong.
pub fn kinematic_checks(spec: &Spec, eng: &Engine) -> Value {
    const TOL: f64 = 2e-5; // mm; f32 arithmetic on lengths of about 1 mm
    let z0 = 0.870 + spec.drop;
    let far_end = |world: &PhysicsWorld, h: RigidBodyHandle, len: f64| -> [f64; 3] {
        let p = world.bodies[h]
            .position()
            .transform_point(Vector::new(0.5 * len as Real, 0.0, 0.0));
        [p.x as f64, p.y as f64, p.z as f64]
    };
    // 1. Standing geometry, from the formulas and from Rapier.
    let (mut world, flies) = make_world(spec, eng, 1e-3, &[[0.0, 0.0]]);
    forward_kinematics(&mut world, &flies);
    let fly = &flies[0];
    let mut legs = Vec::new();
    let mut worst: f64 = 0.0;
    for leg in 0..6 {
        let want = spec.leg_points(leg, spec.stand);
        let hip = spec.legs[leg].hip;
        let got = foot_position(&world, spec, fly, leg);
        let out = (got[0] - hip[0]).hypot(got[1] - hip[1]);
        let below = z0 + hip[2] - got[2];
        for k in 0..3 {
            let end = far_end(&world, fly.links[leg][k], spec.seg_len[k]);
            for c in 0..3 {
                let w = want[k + 1][c] + if c == 2 { z0 } else { 0.0 };
                worst = worst.max((end[c] - w).abs());
            }
        }
        assert!((out - 1.313).abs() < 5e-4, "leg {leg}: foot {out} mm out from the hip, not 1.313");
        assert!((below - 0.690).abs() < 5e-4, "leg {leg}: foot {below} mm below the hip, not 0.690");
        legs.push(json!({"leg": spec.legs[leg].name, "foot_out_from_hip": r(out), "foot_below_hip": r(below)}));
    }
    assert!(worst < TOL, "Rapier's standing pose is {worst} mm from the protocol's");
    let lowest_foot = (0..6)
        .map(|leg| foot_position(&world, spec, fly, leg)[2])
        .fold(f64::MAX, f64::min);
    let centre_when_feet_touch = z0 - (lowest_foot - spec.foot_radius);
    assert!((centre_when_feet_touch - 0.870).abs() < 5e-4, "stands at {centre_when_feet_touch}, not 0.870");
    // Rapier fills in a body's mass on the first step; a step of zero length moves nothing.
    let (mut w0, f0) = make_world(spec, eng, 0.0, &[[0.0, 0.0]]);
    w0.step();
    let mass: f64 = f0[0].bodies().iter().map(|h| w0.bodies[*h].mass() as f64).sum();
    let inertia = w0.bodies[f0[0].body].mass_properties().local_mprops.principal_inertia();
    for c in 0..3 {
        assert!((inertia.to_array()[c] as f64 - spec.body_inertia[c]).abs() < 1e-7, "body inertia");
    }
    assert_eq!(pos(&w0, f0[0].body), pos(&world, fly.body), "a zero-length step moved the body");
    assert!((mass - 0.984).abs() < 1e-6, "total mass {mass}, not 0.984");
    assert!((spec.total_mass() - 0.984).abs() < 1e-12);

    // The servo's damping sits on the 18 hinge coordinates and nowhere else.
    {
        let (mb, _) = world.multibody_joints.get(fly.joints[0][0]).unwrap();
        let base = if eng.default_damping { 0.1 } else { 0.0 };
        let kd = if eng.servo == Servo::Spring { spec.kd as Real } else { 0.0 };
        for (i, d) in mb.damping().iter().enumerate() {
            // Rapier's default is on angular coordinates only: 3..6 of the root, and the hinges.
            let want = if i < 3 { 0.0 } else if i < 6 { base } else { base + kd };
            assert_eq!(*d, want, "damping of generalized coordinate {i}");
        }
    }

    // 2. Signs: move one joint of one leg by +0.1 rad from `stand` and look at Rapier's bodies.
    let delta = 0.1;
    let mut signs = Vec::new();
    for leg in 0..6 {
        let before_foot = foot_position(&world, spec, fly, leg);
        let before_femur = far_end(&world, fly.links[leg][1], spec.seg_len[1]);
        let mut row = Map::new();
        row.insert("leg".into(), json!(spec.legs[leg].name));
        for k in 0..3 {
            let (mut w2, f2) = make_world(spec, eng, 1e-3, &[[0.0, 0.0]]);
            let (mb, id) = w2.multibody_joints.get_mut(f2[0].joints[leg][k]).unwrap();
            mb.link_mut(id).unwrap().joint.apply_displacement(&[delta as Real]);
            forward_kinematics(&mut w2, &f2);
            let mut q = spec.stand;
            q[k] += delta;
            assert!((joint_state(&w2, &f2[0], leg, k).0 - q[k]).abs() < 1e-6);
            let want = spec.leg_points(leg, q);
            let foot = foot_position(&w2, spec, &f2[0], leg);
            let femur = far_end(&w2, f2[0].links[leg][1], spec.seg_len[1]);
            for c in 0..3 {
                let w = want[3][c] + if c == 2 { z0 } else { 0.0 };
                assert!((foot[c] - w).abs() < TOL, "leg {leg} joint {k}: foot off the protocol's formula");
            }
            match k {
                0 => {
                    let dx = foot[0] - before_foot[0];
                    assert!(dx > 0.0, "leg {leg}: +protract moved the foot backwards");
                    row.insert("protract_plus_0p1_moves_foot_x_by".into(), r(dx));
                }
                1 => {
                    let dz = femur[2] - before_femur[2];
                    assert!(dz > 0.0, "leg {leg}: +lift lowered the femur");
                    row.insert("lift_plus_0p1_moves_femur_end_z_by".into(), r(dz));
                }
                _ => {
                    let dz = foot[2] - before_foot[2];
                    assert!(dz < 0.0, "leg {leg}: +flex raised the tibia");
                    assert!((femur[2] - before_femur[2]).abs() < TOL);
                    row.insert("flex_plus_0p1_moves_foot_z_by".into(), r(dz));
                }
            }
        }
        signs.push(Value::Object(row));
    }
    json!({
        "stand_pose_largest_difference_from_protocol_formulas_mm": r(worst),
        "body_centre_height_when_feet_touch": r(centre_when_feet_touch),
        "body_centre_height_exact_from_formulas": r(spec.stand_height()),
        "start_height": r(z0),
        "total_mass": r(mass),
        "legs": legs,
        "signs": signs,
    })
}

/// Debugging aid: prints the body height, the lowest and highest foot and the joint angles of
/// leg 0 every `every` steps of the step test.
pub fn trace(spec: &Spec, eng: &Engine, dt: f64, seconds: f64, every: usize) {
    let (mut world, flies) = make_world(spec, eng, dt, &[[0.0, 0.0]]);
    let fly = &flies[0];
    let n = (seconds / dt).round() as usize;
    for k in 0..n {
        let targets = spec.gait_targets(k as f64 * dt);
        apply_servo(&mut world, spec, eng, fly, &targets);
        world.step();
        if (k + 1) % every == 0 {
            let p = pos(&world, fly.body);
            let feet: Vec<f64> = (0..6).map(|leg| foot_position(&world, spec, fly, leg)[2]).collect();
            let q: Vec<String> = (0..3).map(|j| format!("{:+.4}", joint_state(&world, fly, 0, j).0)).collect();
            let (err, demand) = joint_error_and_demand(&world, spec, fly, &targets);
            let contacts = world.contact_pairs().filter(|c| c.has_any_active_contact()).count();
            println!(
                "t {:.4} body ({:+.4} {:+.4} {:.4}) feet z {:.4}..{:.4} q0 [{}] err {:.4} demand {:.0} ke {:.3e} contacts {}",
                (k + 1) as f64 * dt, p[0], p[1], p[2],
                feet.iter().cloned().fold(f64::MAX, f64::min), feet.iter().cloned().fold(f64::MIN, f64::max),
                q.join(" "), err, demand, kinetic_energy(&world, fly), contacts
            );
        }
    }
}
