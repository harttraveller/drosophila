//! The test fly as a Rapier multibody (reduced coordinates), the engine settings under
//! test, the servo, and reading the state back.
//!
//! World units are millimetres, milligrams and seconds, as in the spec, so every number of
//! the spec enters Rapier unconverted (as f32: `rapier3d` is single precision).
use crate::spec::Spec;
use rapier3d::prelude::*;
use std::f64::consts::FRAC_PI_2;

/// How the position servo `kp*(target - q) - kd*qdot`, limited to `torque_limit`, is applied.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Servo {
    /// Rapier's joint motor on the multibody joint, force-based model, with `max_force` =
    /// the torque limit. A soft constraint solved with the contacts: implicit in q and qdot.
    Motor,
    /// Rapier's implicit joint spring (kp) and implicit joint damping (kd) in the multibody's
    /// generalized dynamics. Implicit, but Rapier has no limit on a spring's torque.
    Spring,
    /// The torque computed here from the state before the step, clamped, and applied as equal
    /// and opposite torques on the two bodies of the joint. Explicit.
    Explicit,
}

impl Servo {
    pub fn parse(s: &str) -> Servo {
        match s {
            "motor" => Servo::Motor,
            "spring" => Servo::Spring,
            "explicit" => Servo::Explicit,
            other => panic!("unknown servo {other}"),
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Servo::Motor => "motor",
            Servo::Spring => "spring",
            Servo::Explicit => "explicit",
        }
    }
}

/// Every Rapier setting this measurement touches. `Engine::rapier_defaults()` leaves them all
/// as Rapier ships them; `chosen()` in `main.rs` is what the reported runs use.
#[derive(Clone, Debug)]
pub struct Engine {
    pub servo: Servo,
    /// `IntegrationParameters::static_contact_softness.natural_frequency`, Hz (default 60).
    pub static_hz: f64,
    /// `...static_contact_softness.damping_ratio` (default 10).
    pub static_zeta: f64,
    /// `num_solver_iterations` (default 4). For a multibody each one is a substep of dt/n
    /// with the mass matrix and the forces recomputed.
    pub solver_iters: usize,
    /// `num_internal_pgs_iterations` (default 1).
    pub pgs_iters: usize,
    /// `num_internal_stabilization_iterations` (default 1).
    pub stab_iters: usize,
    /// Joint limits at the spec's `low`/`high`.
    pub limits: bool,
    /// Keep Rapier's hard-coded damping of 0.1 (world units) on every free angular degree of
    /// freedom of a multibody, the free root included.
    pub default_damping: bool,
    /// `contact_recycling` (default true).
    pub recycling: bool,
    /// Bodies may fall asleep (default true).
    pub sleep: bool,
}

impl Engine {
    pub fn rapier_defaults() -> Engine {
        Engine {
            servo: Servo::Motor,
            static_hz: 60.0,
            static_zeta: 10.0,
            solver_iters: 4,
            pgs_iters: 1,
            stab_iters: 1,
            limits: true,
            default_damping: true,
            recycling: true,
            sleep: true,
        }
    }

    pub fn describe(&self) -> serde_json::Value {
        serde_json::json!({
            "servo": self.servo.name(),
            "static_contact_softness_natural_frequency_hz": self.static_hz,
            "static_contact_softness_damping_ratio": self.static_zeta,
            "num_solver_iterations": self.solver_iters,
            "num_internal_pgs_iterations": self.pgs_iters,
            "num_internal_stabilization_iterations": self.stab_iters,
            "joint_limits": self.limits,
            "multibody_default_damping_0p1_kept": self.default_damping,
            "contact_recycling": self.recycling,
            "sleeping": self.sleep,
        })
    }
}

pub struct Fly {
    pub body: RigidBodyHandle,
    /// [leg][coxa, femur, tibia]
    pub links: [[RigidBodyHandle; 3]; 6],
    /// [leg][protract, lift, flex]
    pub joints: [[MultibodyJointHandle; 3]; 6],
}

impl Fly {
    /// The 19 bodies in a fixed order: body, then each leg's coxa, femur, tibia.
    pub fn bodies(&self) -> Vec<RigidBodyHandle> {
        let mut v = vec![self.body];
        for leg in &self.links {
            v.extend_from_slice(leg);
        }
        v
    }
}

const FLY: Group = Group::GROUP_1;
const GROUND: Group = Group::GROUP_2;

fn vec(p: [f64; 3]) -> Vector {
    Vector::new(p[0] as Real, p[1] as Real, p[2] as Real)
}

fn rot_y(a: f64) -> Rotation {
    Rotation::from_rotation_y(a as Real)
}

fn rot_z(a: f64) -> Rotation {
    Rotation::from_rotation_z(a as Real)
}

/// Pose of segment `k` of leg `leg` in the body frame at joint angles `q`: origin at the
/// segment's middle (its centre of mass), local x along the segment from its near end to
/// its far end, local y horizontal.
fn segment_pose(spec: &Spec, leg: usize, k: usize, q: [f64; 3]) -> Pose {
    let l = &spec.legs[leg];
    let p = spec.leg_points(leg, q);
    let mid = [
        0.5 * (p[k][0] + p[k + 1][0]),
        0.5 * (p[k][1] + p[k + 1][1]),
        0.5 * (p[k][2] + p[k + 1][2]),
    ];
    let elevation = [0.0, q[1], q[1] - q[2]][k];
    Pose::from_parts(vec(mid), rot_z(l.azimuth - l.side * q[0]) * rot_y(-elevation))
}

/// The two frames of joint `k` of leg `leg`: in the parent and in the child. Rapier's
/// revolute joint turns about the x axis of these frames, and the child's pose relative to
/// the parent is `frame1 * Rx(q) * frame2^-1`, so they are chosen so that Rapier's joint
/// coordinate IS the protocol's angle, with its sign:
///   protract: the axis is -side * z of the body, so +q swings the leg to azimuth - side*q;
///   lift: the axis is -y of the coxa (o cross z), so +q raises the femur;
///   flex: the axis is +y of the femur, so +q bends the tibia down.
fn joint_frames(spec: &Spec, leg: usize, k: usize) -> (Pose, Pose) {
    let l = &spec.legs[leg];
    let half = |k: usize| 0.5 * spec.seg_len[k];
    match k {
        0 => {
            let r = rot_y(l.side * FRAC_PI_2); // takes x to -side * z
            (
                Pose::from_parts(vec(l.hip), rot_z(l.azimuth) * r),
                Pose::from_parts(vec([-half(0), 0.0, 0.0]), r),
            )
        }
        1 => {
            let r = rot_z(-FRAC_PI_2); // takes x to -y
            (
                Pose::from_parts(vec([half(0), 0.0, 0.0]), r),
                Pose::from_parts(vec([-half(1), 0.0, 0.0]), r),
            )
        }
        2 => {
            let r = rot_z(FRAC_PI_2); // takes x to +y
            (
                Pose::from_parts(vec([half(1), 0.0, 0.0]), r),
                Pose::from_parts(vec([-half(2), 0.0, 0.0]), r),
            )
        }
        _ => unreachable!(),
    }
}

fn build_fly(world: &mut PhysicsWorld, spec: &Spec, eng: &Engine, at: [f64; 3]) -> Fly {
    let fly_groups = InteractionGroups::new(FLY, GROUND, InteractionTestMode::And);
    let body_pose = Pose::from_translation(vec(at));
    let body = world.insert_body(
        RigidBodyBuilder::dynamic()
            .pose(body_pose)
            .additional_mass_properties(MassProperties::new(
                Vector::ZERO,
                spec.body_mass as Real,
                vec(spec.body_inertia),
            ))
            .can_sleep(eng.sleep),
    );
    for (c, r) in &spec.belly {
        world.insert_collider(
            ColliderBuilder::ball(*r as Real)
                .translation(vec(*c))
                .density(0.0)
                .friction(spec.friction as Real)
                .collision_groups(fly_groups),
            Some(body),
        );
    }
    let mut links = [[body; 3]; 6];
    let mut joints: Vec<[MultibodyJointHandle; 3]> = Vec::new();
    for leg in 0..6 {
        let mut parent = body;
        let mut handles = Vec::new();
        for k in 0..3 {
            let len = spec.seg_len[k];
            let m = spec.seg_mass[k];
            let across = m * len * len / 12.0;
            let along = 0.5 * m * spec.seg_radius * spec.seg_radius;
            let link = world.insert_body(
                RigidBodyBuilder::dynamic()
                    .pose(body_pose * segment_pose(spec, leg, k, spec.stand))
                    .additional_mass_properties(MassProperties::new(
                        Vector::ZERO,
                        m as Real,
                        vec([along, across, across]),
                    ))
                    .can_sleep(eng.sleep),
            );
            if k == 2 {
                world.insert_collider(
                    ColliderBuilder::ball(spec.foot_radius as Real)
                        .translation(vec([0.5 * len, 0.0, 0.0]))
                        .density(0.0)
                        .friction(spec.friction as Real)
                        .collision_groups(fly_groups),
                    Some(link),
                );
            }
            let (frame1, frame2) = joint_frames(spec, leg, k);
            let mut joint = GenericJointBuilder::new(JointAxesMask::LOCKED_REVOLUTE_AXES)
                .local_frame1(frame1)
                .local_frame2(frame2)
                .contacts_enabled(false);
            if eng.limits {
                joint = joint.limits(JointAxis::AngX, [spec.low[k] as Real, spec.high[k] as Real]);
            }
            if eng.servo == Servo::Motor {
                joint = joint
                    .motor_model(JointAxis::AngX, MotorModel::ForceBased)
                    .motor_position(JointAxis::AngX, spec.stand[k] as Real, spec.kp as Real, spec.kd as Real)
                    .motor_max_force(JointAxis::AngX, spec.torque_limit as Real);
            }
            let handle = world
                .insert_multibody_joint(parent, link, joint)
                .expect("multibody joint");
            handles.push(handle);
            links[leg][k] = link;
            parent = link;
        }
        joints.push([handles[0], handles[1], handles[2]]);
    }
    let joints: [[MultibodyJointHandle; 3]; 6] = joints.try_into().ok().unwrap();

    // A new multibody joint starts at coordinate 0; move each to `stand`. (The bodies were
    // created at the matching poses; Rapier recomputes them from the coordinates anyway.)
    for leg in 0..6 {
        for k in 0..3 {
            let (mb, id) = world.multibody_joints.get_mut(joints[leg][k]).unwrap();
            mb.link_mut(id).unwrap().joint.apply_displacement(&[spec.stand[k] as Real]);
        }
    }
    // Generalized coordinates: the 6 of the free root, then one per hinge.
    let (mb, _) = world.multibody_joints.get_mut(joints[0][0]).unwrap();
    assert_eq!(mb.ndofs(), 24, "6 root + 18 hinge degrees of freedom");
    if !eng.default_damping {
        mb.damping_mut().fill(0.0);
    }
    let fly = Fly { body, links, joints };
    if eng.servo == Servo::Spring {
        set_spring_damping(world, spec, &fly);
    }
    apply_servo(world, spec, eng, &fly, &[spec.stand; 6]);
    fly
}

/// Spring servo: the damping term `-kd*qdot` is the multibody's implicit joint damping.
fn set_spring_damping(world: &mut PhysicsWorld, spec: &Spec, fly: &Fly) {
    for leg in 0..6 {
        for k in 0..3 {
            let (mb, id) = world.multibody_joints.get_mut(fly.joints[leg][k]).unwrap();
            let dof = mb.link(id).unwrap().assembly_id();
            mb.damping_mut()[dof] += spec.kd as Real;
        }
    }
}

/// One world with a ground plane at z = 0 and one fly per entry of `origins` (the x, y of
/// its body's centre), each starting at height 0.870 + drop with every joint at `stand`.
pub fn make_world(spec: &Spec, eng: &Engine, dt: f64, origins: &[[f64; 2]]) -> (PhysicsWorld, Vec<Fly>) {
    let mut world = PhysicsWorld::new();
    world.gravity = vec(spec.gravity);
    let ip = &mut world.integration_parameters;
    ip.dt = dt as Real;
    // length_unit stays 1.0: the world is in millimetres and the fly is about one unit long,
    // which is the scale Rapier's normalized tolerances are written for.
    ip.static_contact_softness.natural_frequency = eng.static_hz as Real;
    ip.static_contact_softness.damping_ratio = eng.static_zeta as Real;
    ip.num_solver_iterations = eng.solver_iters;
    ip.num_internal_pgs_iterations = eng.pgs_iters;
    ip.num_internal_stabilization_iterations = eng.stab_iters;
    ip.contact_recycling = eng.recycling;

    let ground = world.insert_body(RigidBodyBuilder::fixed());
    world.insert_collider(
        ColliderBuilder::new(SharedShape::halfspace(Vector::Z))
            .friction(spec.friction as Real)
            .collision_groups(InteractionGroups::new(GROUND, FLY, InteractionTestMode::And)),
        Some(ground),
    );
    // The protocol's start height is the rounded 0.870 plus the drop.
    let z = 0.870 + spec.drop;
    let flies = origins
        .iter()
        .map(|o| build_fly(&mut world, spec, eng, [o[0], o[1], z]))
        .collect();
    (world, flies)
}

/// Sets the servo of every joint of `fly` to `targets` for the next step.
pub fn apply_servo(world: &mut PhysicsWorld, spec: &Spec, eng: &Engine, fly: &Fly, targets: &[[f64; 3]; 6]) {
    if eng.servo == Servo::Explicit {
        for h in fly.bodies() {
            world.bodies[h].reset_torques(false);
        }
    }
    for leg in 0..6 {
        let mut parent = fly.body;
        for k in 0..3 {
            let target = targets[leg][k] as Real;
            let (mb, id) = world.multibody_joints.get_mut(fly.joints[leg][k]).unwrap();
            match eng.servo {
                Servo::Motor => {
                    let link = mb.link_mut(id).unwrap();
                    link.joint
                        .data
                        .set_motor_position(JointAxis::AngX, target, spec.kp as Real, spec.kd as Real);
                }
                Servo::Spring => {
                    let link = mb.link_mut(id).unwrap();
                    link.joint.set_spring(JointAxis::AngX as usize, spec.kp as Real, target);
                }
                Servo::Explicit => {
                    let link = mb.link(id).unwrap();
                    let q = link.joint.coords()[JointAxis::AngX as usize] as f64;
                    let qdot = mb.joint_velocity(link)[0] as f64;
                    let torque = (spec.kp * (targets[leg][k] - q) - spec.kd * qdot)
                        .clamp(-spec.torque_limit, spec.torque_limit);
                    // The hinge axis in the world: x of the joint's frame in the parent.
                    let axis_local = link.joint.data.local_frame1.rotation * Vector::X;
                    let axis = *world.bodies[parent].rotation() * axis_local;
                    let child = fly.links[leg][k];
                    world.bodies[child].add_torque(axis * torque as Real, false);
                    world.bodies[parent].add_torque(-axis * torque as Real, false);
                }
            }
            parent = fly.links[leg][k];
        }
    }
}

/// Joint angle and joint velocity as Rapier holds them (its generalized coordinates).
pub fn joint_state(world: &PhysicsWorld, fly: &Fly, leg: usize, k: usize) -> (f64, f64) {
    let (mb, id) = world.multibody_joints.get(fly.joints[leg][k]).unwrap();
    let link = mb.link(id).unwrap();
    (
        link.joint.coords()[JointAxis::AngX as usize] as f64,
        mb.joint_velocity(link)[0] as f64,
    )
}

/// The foot's centre in the world: the far end of the tibia.
pub fn foot_position(world: &PhysicsWorld, spec: &Spec, fly: &Fly, leg: usize) -> [f64; 3] {
    let tip = world.bodies[fly.links[leg][2]]
        .position()
        .transform_point(vec([0.5 * spec.seg_len[2], 0.0, 0.0]));
    [tip.x as f64, tip.y as f64, tip.z as f64]
}

/// Recomputes every body pose of every multibody from the joint coordinates, as the start
/// of a step does, without stepping.
pub fn forward_kinematics(world: &mut PhysicsWorld, flies: &[Fly]) {
    for fly in flies {
        let (mb, _) = world.multibody_joints.get_mut(fly.joints[0][0]).unwrap();
        mb.forward_kinematics(&world.bodies, true);
        mb.update_rigid_bodies(&mut world.bodies, true);
    }
}

/// Kinetic energy of the fly, mg mm^2/s^2, summed in f64 from each body's velocity at its
/// centre of mass and its angular velocity with its own principal inertia.
pub fn kinetic_energy(world: &PhysicsWorld, fly: &Fly) -> f64 {
    let mut e = 0.0;
    for h in fly.bodies() {
        let rb = &world.bodies[h];
        let mp = &rb.mass_properties().local_mprops;
        let v = rb.linvel();
        let w = rb.rotation().inverse() * rb.angvel();
        let i = mp.principal_inertia();
        e += 0.5 * mp.mass() as f64 * (v.length_squared() as f64);
        e += 0.5
            * (i.x as f64 * (w.x as f64).powi(2)
                + i.y as f64 * (w.y as f64).powi(2)
                + i.z as f64 * (w.z as f64).powi(2));
    }
    e
}

/// FNV-1a over the raw bits of every body's position, orientation, linear and angular
/// velocity, flies in order, bodies in `Fly::bodies` order.
pub fn state_hash(world: &PhysicsWorld, flies: &[Fly]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: Real| {
        for b in v.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for fly in flies {
        for handle in fly.bodies() {
            let rb = &world.bodies[handle];
            rb.translation().to_array().into_iter().for_each(&mut eat);
            rb.rotation().to_array().into_iter().for_each(&mut eat);
            rb.linvel().to_array().into_iter().for_each(&mut eat);
            rb.angvel().to_array().into_iter().for_each(&mut eat);
        }
    }
    h
}

pub fn all_finite(world: &PhysicsWorld, fly: &Fly) -> bool {
    fly.bodies().into_iter().all(|h| {
        let rb = &world.bodies[h];
        rb.translation().is_finite() && rb.rotation().is_finite() && rb.linvel().is_finite() && rb.angvel().is_finite()
    })
}
