//! Q3: one fly-like articulated body (thorax + 6 legs x 3 segments, revolute joints with
//! PD position motors) at true fly scale, in several unit systems, with both of Rapier's
//! joint formulations.
//!
//! All quantities below are written in SI and multiplied by the unit system's scale factors
//! when they enter Rapier; all reported metrics are converted back to mm / mm/s / rad.
use crate::common::*;
use rapier3d::prelude::*;
use serde_json::{json, Value};

#[derive(Clone, Copy)]
struct Units {
    l: f64, // world length units per metre
    m: f64, // world mass units per kilogram
    t: f64, // world time units per second
}

fn units(name: &str) -> Units {
    match name {
        "si" => Units { l: 1.0, m: 1.0, t: 1.0 },
        "mm-mg-ms" => Units { l: 1e3, m: 1e6, t: 1e3 },
        "mm-mg-s" => Units { l: 1e3, m: 1e6, t: 1.0 },
        "mm-g-s" => Units { l: 1e3, m: 1e3, t: 1.0 },
        // "custom:<l>,<m>,<t>": arbitrary scale factors, for bisecting which dimension matters.
        other if other.starts_with("custom:") => {
            let f: Vec<f64> = other[7..].split(',').map(|x| x.parse().expect("scale")).collect();
            Units { l: f[0], m: f[1], t: f[2] }
        }
        other => panic!("unknown units {other}"),
    }
}

#[derive(Clone)]
struct Cfg {
    units_name: String,
    u: Units,
    formulation: String, // "impulse" | "multibody"
    dt: f64,             // seconds
    naive: bool,         // leave every Rapier parameter at its default (only gravity converted)
    length_unit_m: f64,  // Rapier `length_unit`, expressed in metres (typical object size)
    solver_iters: usize,
    pgs_iters: usize,
    stab_iters: usize,
    warmstart_joints: bool,
    contact_hz: f64,        // contact natural frequency, Hz (Rapier default 30)
    static_contact_hz: f64, // against fixed bodies (Rapier default 60)
    motor_model: String,    // "force" | "accel"
    kp: f64,                // force: N*m/rad; accel: 1/s^2
    kd: f64,                // force: N*m*s/rad; accel: 1/s
    armature: f64,          // multibody only, kg*m^2 per joint dof
    // Multibody only. Rapier hard-codes a joint damping of 0.1 (in world units!) on every
    // free angular dof, the free root included. None keeps that default; Some(d) overwrites
    // it with d N*m*s/rad on the joint dofs and 0 on the root.
    mb_damping: Option<f64>,
    // Multibody only: "motor" = PD as a motor constraint (same API as impulse joints);
    // "spring" = Rapier's implicit joint spring (kp) + implicit joint damping (kd),
    // the closest analogue of a MuJoCo position actuator.
    mb_drive: String,
    coulomb: bool,
    gait_hz: f64,
    swing_amp: f64,
    lift_amp: f64,
    flies: usize,
    threads: usize,
    // Diagnostic: thorax is a fixed body held 1 mm higher, so the legs hang free of the
    // ground. Isolates joints + motors from contact.
    hang: bool,
}

const LEG_R: f64 = 0.04e-3; // leg capsule radius
const SEG_LEN: [f64; 3] = [0.7e-3, 0.7e-3, 0.6e-3];
const SEG_ELEV_DEG: [f64; 3] = [30.0, -70.0, -60.0];
const SEG_MASS: [f64; 3] = [8.0e-9, 4.0e-9, 1.5e-9]; // 8, 4, 1.5 micrograms
const THORAX_MASS: f64 = 0.919e-6; // total fly = 1 mg
const HIP_DROP: f64 = 0.2e-3;
const HIP_Z: f64 = 0.35e-3;
const HIP_X: [f64; 3] = [0.6e-3, 0.0, -0.6e-3];
const HIP_YAW_DEG: [f64; 3] = [30.0, 0.0, -30.0];

struct Leg {
    side: f64,      // +1: +Z side, -1: -Z side
    tripod: usize,  // 0 or 1
    bodies: [RigidBodyHandle; 3],
    // (parent, child, axis, anchor in parent frame, anchor in child frame)
    joints: [(RigidBodyHandle, RigidBodyHandle, Vector, Vector, Vector); 3],
    impulse: [Option<ImpulseJointHandle>; 3],
    multibody: [Option<MultibodyJointHandle>; 3],
    tip_local: Vector, // tarsus tip in the tarsus body frame
}

struct Fly {
    thorax: RigidBodyHandle,
    legs: Vec<Leg>,
}

fn v(u: &Units, x: f64, y: f64, z: f64) -> Vector {
    Vector::new((x * u.l) as f32, (y * u.l) as f32, (z * u.l) as f32)
}

fn fly_groups() -> InteractionGroups {
    InteractionGroups::new(Group::GROUP_1, Group::GROUP_2, InteractionTestMode::And)
}

fn motor_gains(cfg: &Cfg) -> (MotorModel, f32, f32) {
    let u = &cfg.u;
    match cfg.motor_model.as_str() {
        // torque units: mass * length^2 / time^2
        "force" => (
            MotorModel::ForceBased,
            (cfg.kp * u.m * u.l * u.l / (u.t * u.t)) as f32,
            (cfg.kd * u.m * u.l * u.l / u.t) as f32,
        ),
        "accel" => (
            MotorModel::AccelerationBased,
            (cfg.kp / (u.t * u.t)) as f32,
            (cfg.kd / u.t) as f32,
        ),
        other => panic!("unknown motor model {other}"),
    }
}

fn build_fly(world: &mut PhysicsWorld, cfg: &Cfg, x0: f64, z0: f64) -> Fly {
    let u = &cfg.u;
    // Foot tips touch the ground exactly at start.
    let mut drop = HIP_DROP + LEG_R;
    for k in 0..3 {
        drop -= SEG_LEN[k] * SEG_ELEV_DEG[k].to_radians().sin();
    }
    if cfg.hang {
        drop += 1.0e-3;
    }
    let c = [x0, drop, z0]; // thorax centre (SI)
    let thorax_body = if cfg.hang { RigidBodyBuilder::fixed() } else { RigidBodyBuilder::dynamic() };
    let (thorax, _) = world.insert(
        thorax_body.translation(v(u, c[0], c[1], c[2])).can_sleep(false),
        ColliderBuilder::capsule_x((0.85e-3 * u.l) as f32, (0.4e-3 * u.l) as f32)
            .mass((THORAX_MASS * u.m) as f32)
            .friction(1.0)
            .collision_groups(fly_groups()),
    );
    let (model, kp, kd) = motor_gains(cfg);
    let mut legs = Vec::new();
    for li in 0..6 {
        let pos = li / 2;
        let side = if li % 2 == 0 { 1.0 } else { -1.0 };
        let tripod = (pos + li % 2) % 2;
        let yaw = HIP_YAW_DEG[pos].to_radians();
        let d = [yaw.sin(), 0.0, side * yaw.cos()]; // outward direction of the leg plane
        let axis_knee = Vector::new(yaw.cos() as f32, 0.0, (-side * yaw.sin()) as f32);
        let mut p = [c[0] + HIP_X[pos], c[1] - HIP_DROP, c[2] + side * HIP_Z];
        let mut parent = thorax;
        let mut parent_c = c;
        let mut bodies = [thorax; 3];
        let mut joints = [(thorax, thorax, Vector::Y, Vector::ZERO, Vector::ZERO); 3];
        let mut impulse = [None; 3];
        let mut multibody = [None; 3];
        let mut tip_local = Vector::ZERO;
        for k in 0..3 {
            let e = SEG_ELEV_DEG[k].to_radians();
            let dir = [e.cos() * d[0], e.sin(), e.cos() * d[2]];
            let q = [p[0] + SEG_LEN[k] * dir[0], p[1] + SEG_LEN[k] * dir[1], p[2] + SEG_LEN[k] * dir[2]];
            let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0, (p[2] + q[2]) / 2.0];
            let a_local = v(u, p[0] - mid[0], p[1] - mid[1], p[2] - mid[2]);
            let b_local = v(u, q[0] - mid[0], q[1] - mid[1], q[2] - mid[2]);
            let (body, _) = world.insert(
                RigidBodyBuilder::dynamic().translation(v(u, mid[0], mid[1], mid[2])).can_sleep(false),
                ColliderBuilder::capsule_from_endpoints(a_local, b_local, (LEG_R * u.l) as f32)
                    .mass((SEG_MASS[k] * u.m) as f32)
                    .friction(1.0)
                    .collision_groups(fly_groups()),
            );
            let axis = if k == 0 { Vector::Y } else { axis_knee };
            let anchor1 = v(u, p[0] - parent_c[0], p[1] - parent_c[1], p[2] - parent_c[2]);
            let anchor2 = a_local;
            let joint = RevoluteJointBuilder::new(axis)
                .local_anchor1(anchor1)
                .local_anchor2(anchor2)
                .contacts_enabled(false);
            let spring_drive = cfg.formulation == "multibody" && cfg.mb_drive == "spring";
            let joint = if spring_drive { joint } else { joint.motor_model(model).motor_position(0.0, kp, kd) };
            match cfg.formulation.as_str() {
                "impulse" => impulse[k] = Some(world.insert_impulse_joint(parent, body, joint)),
                "multibody" => {
                    multibody[k] = Some(world.insert_multibody_joint(parent, body, joint).expect("multibody joint"))
                }
                other => panic!("unknown formulation {other}"),
            }
            bodies[k] = body;
            joints[k] = (parent, body, axis, anchor1, anchor2);
            tip_local = b_local;
            parent = body;
            parent_c = mid;
            p = q;
        }
        legs.push(Leg { side, tripod, bodies, joints, impulse, multibody, tip_local });
    }
    Fly { thorax, legs }
}

fn make_world(cfg: &Cfg) -> (PhysicsWorld, Vec<Fly>) {
    let u = &cfg.u;
    let mut world = PhysicsWorld::new();
    set_threads(&mut world, cfg.threads);
    world.gravity = Vector::new(0.0, (-9.81 * u.l / (u.t * u.t)) as f32, 0.0);
    let ip = &mut world.integration_parameters;
    ip.dt = (cfg.dt * u.t) as f32;
    if !cfg.naive {
        ip.length_unit = (cfg.length_unit_m * u.l) as f32;
        // Everything Rapier expresses "per second" must be converted to the world's time unit.
        let t = u.t as f32;
        ip.contact_softness.natural_frequency = cfg.contact_hz as f32 / t;
        ip.static_contact_softness.natural_frequency = cfg.static_contact_hz as f32 / t;
        ip.normalized_max_corrective_velocity /= t;
        ip.normalized_max_linear_velocity /= t;
        ip.min_ccd_dt *= t;
    }
    ip.num_solver_iterations = cfg.solver_iters;
    ip.num_internal_pgs_iterations = cfg.pgs_iters;
    ip.num_internal_stabilization_iterations = cfg.stab_iters;
    ip.warmstart_joints = cfg.warmstart_joints;
    if cfg.coulomb {
        ip.friction_model = FrictionModel::Coulomb;
    }
    // Ground: top face at y = 0.
    world.insert(
        RigidBodyBuilder::fixed().translation(v(u, 0.0, -1.0e-3, 0.0)),
        ColliderBuilder::cuboid((0.5 * u.l) as f32, (1.0e-3 * u.l) as f32, (0.5 * u.l) as f32)
            .friction(1.0)
            .collision_groups(InteractionGroups::new(Group::GROUP_2, Group::ALL, InteractionTestMode::And)),
    );
    let side = (cfg.flies as f64).sqrt().ceil() as usize;
    let mut flies = Vec::new();
    for i in 0..cfg.flies {
        let x0 = (i % side) as f64 * 5.0e-3;
        let z0 = (i / side) as f64 * 5.0e-3;
        flies.push(build_fly(&mut world, cfg, x0, z0));
    }
    if cfg.formulation == "multibody" {
        // Generalized coordinates: 6 free root dofs first, then one dof per revolute joint.
        let arm = (cfg.armature * u.m * u.l * u.l) as f32;
        let spring = cfg.mb_drive == "spring";
        let (_, kp, kd) = motor_gains(cfg);
        for fly in &flies {
            let h = fly.legs[0].multibody[0].unwrap();
            let (mb, _) = world.multibody_joints.get_mut(h).unwrap();
            let n = mb.armature().len();
            let root = n - 18; // 6 free root dofs (0 once a fixed root has settled)
            for i in root..n {
                mb.armature_mut()[i] = arm;
            }
            if spring || cfg.mb_damping.is_some() {
                let d = if spring { kd } else { (cfg.mb_damping.unwrap() * u.m * u.l * u.l / u.t) as f32 };
                for i in 0..n {
                    mb.damping_mut()[i] = if i < root { 0.0 } else { d };
                }
            }
            if spring {
                assert_eq!(cfg.motor_model, "force", "the implicit spring is force-based");
                for leg in &fly.legs {
                    for k in 0..3 {
                        let (mb, id) = world.multibody_joints.get_mut(leg.multibody[k].unwrap()).unwrap();
                        mb.link_mut(id).unwrap().joint.set_spring(JointAxis::AngX as usize, kp, 0.0);
                    }
                }
            }
        }
    }
    (world, flies)
}

fn set_targets(world: &mut PhysicsWorld, cfg: &Cfg, fly: &Fly, targets: &[[f32; 3]; 6]) {
    let (_, kp, kd) = motor_gains(cfg);
    for (li, leg) in fly.legs.iter().enumerate() {
        for k in 0..3 {
            if let Some(h) = leg.impulse[k] {
                let j = world.impulse_joints.get_mut(h, false).unwrap();
                j.data.set_motor_position(JointAxis::AngX, targets[li][k], kp, kd);
            }
            if let Some(h) = leg.multibody[k] {
                let (mb, id) = world.multibody_joints.get_mut(h).unwrap();
                let link = mb.link_mut(id).unwrap();
                if cfg.mb_drive == "spring" {
                    link.joint.set_spring(JointAxis::AngX as usize, kp, targets[li][k]);
                } else {
                    link.joint.data.set_motor_position(JointAxis::AngX, targets[li][k], kp, kd);
                }
            }
        }
    }
}

/// Alternating tripod: hip yaw swings the leg fore/aft, the knee flexes during swing.
fn gait_targets(cfg: &Cfg, fly: &Fly, t: f64) -> [[f32; 3]; 6] {
    let ramp = (t / 0.2).min(1.0);
    let mut out = [[0.0f32; 3]; 6];
    for (li, leg) in fly.legs.iter().enumerate() {
        let phi = 2.0 * std::f64::consts::PI * cfg.gait_hz * t + leg.tripod as f64 * std::f64::consts::PI;
        // Swing (foot moving forward) while sin(phi) > 0.
        out[li][0] = (leg.side * (-cfg.swing_amp * ramp * phi.cos())) as f32;
        out[li][1] = (-leg.side * cfg.lift_amp * ramp * phi.sin().max(0.0)) as f32;
        out[li][2] = 0.0;
    }
    out
}

fn joint_angle(world: &PhysicsWorld, parent: RigidBodyHandle, child: RigidBodyHandle, axis: Vector) -> f32 {
    let q = world.bodies[parent].rotation().inverse() * *world.bodies[child].rotation();
    let [x, y, z, w] = q.to_array();
    let s = Vector::new(x, y, z).dot(axis);
    let mut a = 2.0 * s.atan2(w);
    if a > std::f32::consts::PI {
        a -= 2.0 * std::f32::consts::PI;
    }
    if a < -std::f32::consts::PI {
        a += 2.0 * std::f32::consts::PI;
    }
    a
}

#[derive(Default)]
struct Stats {
    finite: bool,
    quarantined: usize,
    first_bad_step: Option<usize>,
    start: [f64; 3],
    end: [f64; 3],
    at_settle: [f64; 3],
    min_h: f64,
    max_h: f64,
    max_drift_mm: f64,
    late_drift_mm: f64,
    max_tilt_deg: f64,
    late_max_tilt_deg: f64,
    max_joint_err_rad: f64,
    late_max_joint_err_rad: f64,
    late_mean_joint_err_rad: f64,
    max_anchor_err_mm: f64,
    late_max_speed_mm_s: f64,
    min_tip_y_mm: f64,
    wall_s: f64,
    steps: usize,
    final_hash: u64,
}

fn mm(u: &Units, p: Vector) -> [f64; 3] {
    [p.x as f64 / u.l * 1e3, p.y as f64 / u.l * 1e3, p.z as f64 / u.l * 1e3]
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Runs `seconds` of simulated time. `walk` drives the tripod gait, otherwise all motor
/// targets stay at the initial pose. Metrics are measured on fly 0 (all flies are checked
/// for finiteness). "late" means after the first 0.25 s (settling excluded).
fn simulate(cfg: &Cfg, seconds: f64, walk: bool, measure: bool) -> Stats {
    let u = cfg.u;
    let (mut world, flies) = make_world(cfg);
    let steps = (seconds / cfg.dt).round() as usize;
    let settle_step = (0.25 / cfg.dt).round() as usize;
    let mut st = Stats { finite: true, min_h: f64::MAX, max_h: f64::MIN, min_tip_y_mm: f64::MAX, steps, ..Default::default() };
    st.start = mm(&u, world.bodies[flies[0].thorax].translation());
    st.at_settle = st.start;
    let mut late_err_sum = 0.0;
    let mut late_err_n = 0usize;
    let mut targets = [[0.0f32; 3]; 6];
    let t0 = std::time::Instant::now();
    for step in 0..steps {
        let t = step as f64 * cfg.dt;
        if walk {
            for fly in &flies {
                targets = gait_targets(cfg, fly, t);
                set_targets(&mut world, cfg, fly, &targets);
            }
        }
        world.step();
        if !world.quarantine().is_empty() {
            st.quarantined += world.quarantine().bodies().len();
            st.first_bad_step.get_or_insert(step);
        }
        if !measure {
            continue;
        }
        let fly = &flies[0];
        let rb = &world.bodies[fly.thorax];
        let p = mm(&u, rb.translation());
        if !(p[0].is_finite() && p[1].is_finite() && p[2].is_finite()) || p[1].abs() > 100.0 {
            st.finite = false;
            st.first_bad_step.get_or_insert(step);
            break;
        }
        let late = step >= settle_step;
        if step == settle_step {
            st.at_settle = p;
        }
        st.min_h = st.min_h.min(p[1]);
        st.max_h = st.max_h.max(p[1]);
        st.max_drift_mm = st.max_drift_mm.max(dist(p, st.start));
        let up = *rb.rotation() * Vector::Y;
        let tilt = (up.y as f64).clamp(-1.0, 1.0).acos().to_degrees();
        st.max_tilt_deg = st.max_tilt_deg.max(tilt);
        if late {
            st.late_drift_mm = st.late_drift_mm.max(dist(p, st.at_settle));
            st.late_max_tilt_deg = st.late_max_tilt_deg.max(tilt);
            let speed = rb.linvel().length() as f64 / u.l * u.t * 1e3;
            st.late_max_speed_mm_s = st.late_max_speed_mm_s.max(speed);
        }
        for (li, leg) in fly.legs.iter().enumerate() {
            for k in 0..3 {
                let (parent, child, axis, a1, a2) = leg.joints[k];
                let err = (joint_angle(&world, parent, child, axis) - targets[li][k]).abs() as f64;
                st.max_joint_err_rad = st.max_joint_err_rad.max(err);
                if late {
                    st.late_max_joint_err_rad = st.late_max_joint_err_rad.max(err);
                    late_err_sum += err;
                    late_err_n += 1;
                }
                let w1 = world.bodies[parent].position().transform_point(a1);
                let w2 = world.bodies[child].position().transform_point(a2);
                st.max_anchor_err_mm = st.max_anchor_err_mm.max((w1 - w2).length() as f64 / u.l * 1e3);
            }
            let tip = world.bodies[leg.bodies[2]].position().transform_point(leg.tip_local);
            st.min_tip_y_mm = st.min_tip_y_mm.min(tip.y as f64 / u.l * 1e3 - LEG_R * 1e3);
        }
    }
    st.wall_s = t0.elapsed().as_secs_f64();
    if std::env::var("SPIKE_DEBUG").is_ok() {
        for (li, leg) in flies[0].legs.iter().enumerate() {
            let a: Vec<f32> = (0..3).map(|k| joint_angle(&world, leg.joints[k].0, leg.joints[k].1, leg.joints[k].2)).collect();
            let w: Vec<f32> = (0..3).map(|k| world.bodies[leg.bodies[k]].angvel().length()).collect();
            eprintln!("leg {li} side {} angles {:?} target {:?} |angvel| {:?}", leg.side, a, targets[li], w);
        }
    }
    if !all_finite(&world.bodies) {
        st.finite = false;
    }
    st.end = mm(&u, world.bodies[flies[0].thorax].translation());
    st.late_mean_joint_err_rad = if late_err_n > 0 { late_err_sum / late_err_n as f64 } else { 0.0 };
    st.final_hash = state_hash(&world.bodies, false);
    st
}

fn r(x: f64) -> Value {
    if x.is_finite() {
        json!((x * 1e5).round() / 1e5)
    } else {
        Value::Null
    }
}

fn stats_json(st: &Stats, seconds: f64) -> serde_json::Map<String, Value> {
    let mut m = serde_json::Map::new();
    m.insert("finite".into(), json!(st.finite));
    m.insert("quarantined_body_reports".into(), json!(st.quarantined));
    m.insert("first_bad_step".into(), json!(st.first_bad_step));
    m.insert("start_height_mm".into(), r(st.start[1]));
    m.insert("end_height_mm".into(), r(st.end[1]));
    m.insert("min_height_mm".into(), r(st.min_h));
    m.insert("max_height_mm".into(), r(st.max_h));
    m.insert("dx_mm".into(), r(st.end[0] - st.start[0]));
    m.insert("dz_mm".into(), r(st.end[2] - st.start[2]));
    m.insert("max_drift_from_start_mm".into(), r(st.max_drift_mm));
    m.insert("late_drift_mm".into(), r(st.late_drift_mm));
    m.insert("max_tilt_deg".into(), r(st.max_tilt_deg));
    m.insert("late_max_tilt_deg".into(), r(st.late_max_tilt_deg));
    m.insert("max_joint_err_rad".into(), r(st.max_joint_err_rad));
    m.insert("late_max_joint_err_rad".into(), r(st.late_max_joint_err_rad));
    m.insert("late_mean_joint_err_rad".into(), r(st.late_mean_joint_err_rad));
    m.insert("max_anchor_err_mm".into(), r(st.max_anchor_err_mm));
    m.insert("late_max_speed_mm_s".into(), r(st.late_max_speed_mm_s));
    m.insert("min_foot_clearance_mm".into(), r(st.min_tip_y_mm));
    m.insert("wall_s_per_sim_s".into(), r(st.wall_s / seconds));
    m.insert("us_per_step".into(), r(st.wall_s / st.steps as f64 * 1e6));
    m.insert("final_hash".into(), json!(hex(st.final_hash)));
    m
}

pub fn main(args: &Args) {
    let units_name = args.str("units", "si");
    let cfg = Cfg {
        u: units(&units_name),
        units_name,
        formulation: args.str("formulation", "multibody"),
        dt: args.f64("dt", 1e-3),
        naive: args.flag("naive"),
        length_unit_m: args.f64("length-unit-m", 1e-3),
        solver_iters: args.usize("solver-iters", 4),
        pgs_iters: args.usize("pgs-iters", 1),
        stab_iters: args.usize("stab-iters", 1),
        warmstart_joints: args.flag("warmstart-joints"),
        contact_hz: args.f64("contact-hz", 30.0),
        static_contact_hz: args.f64("static-contact-hz", 60.0),
        motor_model: args.str("motor", "force"),
        kp: args.f64("kp", 1e-6),
        kd: args.f64("kd", 2e-9),
        armature: args.f64("armature", 0.0),
        mb_damping: match args.str("mb-damping", "0").as_str() {
            "default" => None,
            v => Some(v.parse().expect("mb-damping")),
        },
        mb_drive: args.str("mb-drive", "motor"),
        coulomb: args.flag("coulomb"),
        gait_hz: args.f64("gait-hz", 10.0),
        swing_amp: args.f64("swing-amp", 0.25),
        lift_amp: args.f64("lift-amp", 0.35),
        flies: args.usize("flies", 1),
        threads: args.usize("threads", 1),
        hang: args.flag("hang"),
    };
    let seconds = args.f64("seconds", 2.0);
    let mode = args.str("mode", "both");
    let mut out = serde_json::Map::new();

    if mode == "both" || mode == "stand" {
        let st = simulate(&cfg, seconds, false, true);
        let mut m = stats_json(&st, seconds);
        // Verdict thresholds: stays finite, does not creep more than 0.05 mm or tilt more
        // than 5 degrees after settling, is at rest (< 1 mm/s), and has not collapsed.
        let stable = st.finite
            && st.quarantined == 0
            && st.late_drift_mm < 0.05
            && st.late_max_tilt_deg < 5.0
            && st.late_max_speed_mm_s < 1.0
            && st.end[1] > 0.7 * st.start[1]
            && st.max_anchor_err_mm < 0.05;
        m.insert("stable".into(), json!(stable));
        out.insert("stand".into(), Value::Object(m));
    }
    if mode == "both" || mode == "walk" {
        let st = simulate(&cfg, seconds, true, true);
        let mut m = stats_json(&st, seconds);
        let upright = st.finite
            && st.quarantined == 0
            && st.max_tilt_deg < 30.0
            && st.min_h > 0.5 * st.start[1]
            && st.max_h < 1.5 * st.start[1]
            && st.max_anchor_err_mm < 0.1;
        m.insert("upright_and_finite".into(), json!(upright));
        m.insert("moves_forward".into(), json!(upright && st.end[0] - st.start[0] > 1.0));
        m.insert("mean_speed_mm_s".into(), r((st.end[0] - st.start[0]) / seconds));
        out.insert("walk".into(), Value::Object(m));
    }
    if mode == "cost" {
        // Walking, no per-step measurement overhead beyond the motor target updates.
        let st = simulate(&cfg, seconds, true, false);
        out.insert(
            "cost".into(),
            json!({
                "flies": cfg.flies,
                "sim_seconds": seconds,
                "wall_s_per_sim_s": st.wall_s / seconds,
                "us_per_step": st.wall_s / st.steps as f64 * 1e6,
                "realtime_factor": seconds / st.wall_s,
                "finite": st.finite,
                "quarantined_body_reports": st.quarantined,
                "final_hash": hex(st.final_hash),
            }),
        );
    }

    let out = json!({
        "cmd": "fly",
        "arch": std::env::consts::ARCH,
        "features": features(),
        "rapier": rapier3d::VERSION,
        "config": {
            "units": cfg.units_name, "formulation": cfg.formulation, "dt_s": cfg.dt,
            "naive_defaults": cfg.naive, "length_unit_m": cfg.length_unit_m,
            "solver_iters": cfg.solver_iters, "pgs_iters": cfg.pgs_iters, "stab_iters": cfg.stab_iters,
            "warmstart_joints": cfg.warmstart_joints,
            "contact_hz": cfg.contact_hz, "static_contact_hz": cfg.static_contact_hz,
            "motor": cfg.motor_model, "kp": cfg.kp, "kd": cfg.kd, "armature": cfg.armature,
            "mb_damping": cfg.mb_damping.map(|d| json!(d)).unwrap_or(json!("rapier default 0.1 world units")),
            "mb_drive": cfg.mb_drive,
            "coulomb": cfg.coulomb, "gait_hz": cfg.gait_hz, "flies": cfg.flies, "threads": cfg.threads,
            "seconds": seconds, "hang": cfg.hang,
        },
        "results": Value::Object(out),
    });
    println!("{out}");
}
