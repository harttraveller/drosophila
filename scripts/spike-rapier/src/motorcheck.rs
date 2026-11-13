//! Diagnostic for Q3: one link on a revolute joint (hinge about Z), held horizontal against
//! gravity by a position motor. Expected static sag = m*g*L / k for a force-based motor.
//! Run at human scale and at fly scale (mm-mg-s) to separate "motor model" from "scale".
use crate::common::*;
use rapier3d::prelude::*;
use serde_json::json;

fn run(multibody: bool, model: MotorModel, mass: f32, len: f32, g: f32, k: f32, c: f32, dt: f32, length_unit: f32, chain: usize) -> (f32, f32, bool) {
    let mut world = PhysicsWorld::new();
    world.gravity = Vector::new(0.0, -g, 0.0);
    world.integration_parameters.dt = dt;
    world.integration_parameters.length_unit = length_unit;
    let mut parent = world.insert_body(RigidBodyBuilder::fixed());
    let mut links = Vec::new();
    for i in 0..chain {
        // Link i spans x in [i*len, (i+1)*len]; its body frame sits at its centre.
        let (link, _) = world.insert(
            RigidBodyBuilder::dynamic().translation(Vector::new((i as f32 + 0.5) * len, 0.0, 0.0)).can_sleep(false),
            ColliderBuilder::capsule_x(len * 0.5, len * 0.05).mass(mass).collision_groups(InteractionGroups::none()),
        );
        let anchor1 = if i == 0 { Vector::ZERO } else { Vector::new(len * 0.5, 0.0, 0.0) };
        let joint = RevoluteJointBuilder::new(Vector::Z)
            .local_anchor1(anchor1)
            .local_anchor2(Vector::new(-len * 0.5, 0.0, 0.0))
            .motor_model(model)
            .motor_position(0.0, k, c);
        if multibody {
            world.insert_multibody_joint(parent, link, joint).unwrap();
        } else {
            world.insert_impulse_joint(parent, link, joint);
        }
        if multibody {
            // Remove Rapier's hard-coded 0.1 joint damping.
            let (mb, _) = world.multibody_joints.get_mut(MultibodyJointHandle(link.0)).unwrap();
            for d in mb.damping_mut().iter_mut() {
                *d = 0.0;
            }
        }
        links.push(link);
        parent = link;
    }
    let steps = (1.0 / dt) as usize;
    let mut max_abs = 0.0f32;
    for _ in 0..steps {
        world.step();
        let [_, _, z, w] = world.bodies[links[0]].rotation().to_array();
        max_abs = max_abs.max((2.0 * z.atan2(w)).abs());
    }
    let [_, _, z, w] = world.bodies[links[0]].rotation().to_array();
    (2.0 * z.atan2(w), max_abs, all_finite(&world.bodies))
}

pub fn main(_args: &Args) {
    let mut rows = Vec::new();
    // (label, mass, len, g, k_force, c_force, k_accel, c_accel, dt, length_unit)
    let scales = [
        ("human: 1 kg, 1 m link, SI", 1.0f32, 1.0f32, 9.81f32, 1.0e4f32, 1.0e2f32, 1.0e4f32, 2.0e2f32, 1.0e-3f32, 1.0f32),
        ("fly femur: 0.008 mg, 0.7 mm link, mm-mg-s", 8.0e-3, 0.7, 9810.0, 1.0e6, 2.0e3, 1.0e7, 6.0e3, 1.0e-4, 1.0),
    ];
    for (label, mass, len, g, kf, cf, ka, ca, dt, lu) in scales {
        for chain in [1usize, 3] {
            for multibody in [false, true] {
                for (model, name, k, c) in [(MotorModel::ForceBased, "force", kf, cf), (MotorModel::AccelerationBased, "accel", ka, ca)] {
                    let (angle, max_abs, finite) = run(multibody, model, mass, len, g, k, c, dt, lu, chain);
                    // Torque about the first hinge from the whole chain hanging horizontally.
                    let n = chain as f32;
                    let torque = mass * g * len * n * n / 2.0;
                    rows.push(json!({
                        "scale": label, "links_in_chain": chain,
                        "formulation": if multibody { "multibody" } else { "impulse" },
                        "motor_model": name, "stiffness": k, "damping": c, "dt": dt,
                        "first_joint_angle_after_1s_rad": angle,
                        "max_abs_angle_rad": max_abs,
                        "expected_force_model_sag_rad": if name == "force" { json!(-torque / k) } else { json!(null) },
                        "finite": finite,
                    }));
                }
            }
        }
    }
    println!("{}", json!({"cmd": "motorcheck", "arch": std::env::consts::ARCH, "features": features(), "rapier": rapier3d::VERSION, "rows": rows}));
}
