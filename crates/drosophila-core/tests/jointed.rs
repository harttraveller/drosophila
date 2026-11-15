//! The body with jointed legs: what it is made of, what its muscles do, what
//! it reports, and that a scenario can put a fly in it.
//!
//! Nothing here has a brain. The last test but one closes a loop in the test
//! itself, a reflex on the body's own senses, to show that the muscles and
//! the senses are enough to stand with; whether the fly's nervous system does
//! so is a question for an experiment, not for these tests.

use drosophila_core::harness::Layout;
use drosophila_core::sim::body::{Body, Flat};
use drosophila_core::sim::{BodyKind, Clock, FlyBody, JointedBody, Scenario};

const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
/// A muscle group, the joint whose angle it changes, and which way.
const GROUPS: [(&str, &str, f64); 6] = [
    ("protract", "coxa", 1.0),
    ("retract", "coxa", -1.0),
    ("lift", "femur", 1.0),
    ("depress", "femur", -1.0),
    ("flex", "tibia", 1.0),
    ("extend", "tibia", -1.0),
];

struct Rig {
    layout: Layout,
    actuators: Vec<f64>,
    sensors: Vec<f64>,
}

impl Rig {
    fn new() -> Self {
        let layout = Layout::new();
        Self {
            actuators: vec![0.0; layout.actuator_count()],
            sensors: vec![0.0; layout.sensor_count()],
            layout,
        }
    }

    fn drive(&mut self, leg: &str, group: &str, value: f64) {
        let slot = self
            .layout
            .slot("leg_muscle", &format!("{leg}.{group}"))
            .unwrap();
        self.actuators[slot] = value;
    }

    fn sensed(&mut self, body: &JointedBody, channel: &str, element: &str) -> f64 {
        self.sensors.fill(0.0);
        body.sense(&mut self.sensors);
        self.sensors[self.layout.slot(channel, element).unwrap()]
    }

    fn run(&self, body: &mut JointedBody, ms: f64, ticks: u32) {
        for _ in 0..ticks {
            body.act(&self.actuators, ms, &Flat(0.0));
        }
    }
}

#[test]
fn it_is_the_flybody_models_legs_standing() {
    let rig = Rig::new();
    let body = JointedBody::new(&rig.layout, [3.0, -2.0, 0.0], 0.5);
    let mechanism = body.engine().mechanism();
    assert_eq!((mechanism.links.len(), mechanism.pads.len()), (48, 28));
    // The whole fly weighs what the flybody model's does.
    assert!(
        (mechanism.mass() - 0.9846).abs() < 1e-4,
        "{}",
        mechanism.mass()
    );
    // Its lightest part is a tarsal segment of a twentieth of a microgram.
    let lightest = mechanism
        .links
        .iter()
        .map(|link| link.mass)
        .fold(f64::INFINITY, f64::min);
    assert!((4.0e-5..6.0e-5).contains(&lightest), "{lightest}");
    assert!(
        mechanism
            .links
            .iter()
            .all(|link| link.joint.armature == 0.0)
    );
    // It stands where it was put, facing as it was turned, its centre a
    // millimetre up and every foot within a few hundredths of the floor.
    let state = body.state();
    assert_eq!(state.position, [3.0, -2.0, 0.0]);
    assert!(
        (state.yaw - 0.5).abs() < 1e-12 && state.pitch.abs() < 1e-12 && state.roll.abs() < 1e-12
    );
    assert!(
        (1.1..1.3).contains(&body.engine().position()[2]),
        "{}",
        body.engine().position()[2]
    );
    let anatomy = body.anatomy();
    for foot in anatomy.feet {
        assert!((0.015..0.06).contains(&foot[2]), "{foot:?}");
    }
    // Left feet are to its left and front feet ahead, turned as it is.
    let (sin, cos) = 0.5_f64.sin_cos();
    let ahead = |foot: [f64; 3]| (foot[0] - 3.0) * cos + (foot[1] + 2.0) * sin;
    let left = |foot: [f64; 3]| (foot[1] + 2.0) * cos - (foot[0] - 3.0) * sin;
    assert!(ahead(anatomy.feet[0]) > 0.5 && ahead(anatomy.feet[2]) < -0.5);
    assert!(
        (0..3).all(|foot| left(anatomy.feet[foot]) > 0.5 && left(anatomy.feet[foot + 3]) < -0.5)
    );
    let said = body.engineered().join("\n");
    assert!(
        said.contains("muscles") && said.contains("does not carry out"),
        "{said}"
    );
}

#[test]
fn with_no_muscle_driven_it_settles_on_its_joints_stops_and_its_abdomen() {
    let mut rig = Rig::new();
    let mut body = JointedBody::new(&rig.layout, [0.0; 3], 0.0);
    rig.run(&mut body, 2.0, 500);
    // A second on it has sunk by a third of a millimetre and lies still, tail
    // down. Nothing holds its joints, so they have given until something
    // stopped them: its legs carry most of it on the stops at the ends of
    // their joints' ranges and on their springs, and the tip of its abdomen
    // carries the rest. (Measured: 0.29 mm; legs 0.74 of its weight.)
    let state = body.state().clone();
    assert!(
        (-0.4..-0.2).contains(&state.position[2]),
        "{}",
        state.position[2]
    );
    assert!(body.engine().sound());
    assert!(
        state.velocity.iter().all(|speed| speed.abs() < 0.05),
        "{:?}",
        state.velocity
    );
    let carried: f64 = state.load.iter().sum();
    assert!(
        (0.6..0.9).contains(&carried),
        "its legs carry {carried} of its weight"
    );
    let on_the_floor: Vec<&str> = (6..28)
        .filter(|pad| body.engine().pressed(*pad)[2] > 0.0)
        .map(|pad| body.engine().mechanism().pads[pad].name.as_str())
        .collect();
    assert!(
        on_the_floor.iter().any(|name| name.starts_with("abdomen")),
        "{on_the_floor:?}"
    );
    assert_eq!(rig.sensed(&body, "leg_phase", "LF"), 0.0);
}

#[test]
fn each_muscle_group_turns_its_joint_the_way_it_is_named() {
    for leg in LEGS {
        for (group, joint, way) in GROUPS {
            // Held up clear of the floor, so that nothing but the muscle
            // moves the leg in the hundredth of a second it is driven for.
            // It is compared with the same fly with nothing driven, whose
            // joints also move a little, on their springs.
            let mut rig = Rig::new();
            let mut body = JointedBody::new(&rig.layout, [0.0, 0.0, 5.0], 0.0);
            let mut limp = body.clone();
            let foot = LEGS.iter().position(|name| *name == leg).unwrap();
            Rig::new().run(&mut limp, 2.0, 5);
            rig.drive(leg, group, 1.0);
            rig.run(&mut body, 2.0, 5);
            let read = |rig: &mut Rig, body: &JointedBody, channel: &str, leg: &str| {
                rig.sensed(body, channel, &format!("{leg}.{joint}"))
            };
            let angle = read(&mut rig, &body, "leg_joint_angle", leg)
                - read(&mut rig, &limp, "leg_joint_angle", leg);
            assert!(angle * way > 0.05, "{leg} {group}: {angle}");
            // The other legs' joints have not been driven.
            for other in LEGS.iter().filter(|other| **other != leg) {
                let theirs = read(&mut rig, &body, "leg_joint_angle", other)
                    - read(&mut rig, &limp, "leg_joint_angle", other);
                assert!(theirs.abs() < 0.01, "{leg} {group} moved {other}: {theirs}");
            }
            // What the names mean for the foot, seen from the body.
            let from_body = |body: &JointedBody| {
                let (foot, centre) = (body.anatomy().feet[foot], body.engine().position());
                [
                    foot[0] - centre[0],
                    foot[1] - centre[1],
                    foot[2] - centre[2],
                ]
            };
            let (driven, undriven) = (from_body(&body), from_body(&limp));
            let moved: [f64; 3] = std::array::from_fn(|axis| driven[axis] - undriven[axis]);
            match group {
                "protract" => assert!(moved[0] > 0.02, "{leg}: {moved:?}"),
                "retract" => assert!(moved[0] < -0.02, "{leg}: {moved:?}"),
                "lift" => assert!(moved[2] > 0.02, "{leg}: {moved:?}"),
                "depress" => assert!(moved[2] < -0.02, "{leg}: {moved:?}"),
                _ => {}
            }
        }
    }
}

#[test]
fn a_reflex_on_its_own_senses_holds_it_standing() {
    // Not the fly's nervous system: a rule in this test that drives each
    // muscle pair against its joint's angle and speed, with both a little
    // tensed. It shows that what the body reports and what its muscles can do
    // are enough to stand with, at a tick of 2 ms.
    let mut rig = Rig::new();
    let mut body = JointedBody::new(&rig.layout, [0.0; 3], 0.0);
    for _ in 0..1000 {
        rig.sensors.fill(0.0);
        body.sense(&mut rig.sensors);
        for leg in LEGS {
            for pair in GROUPS.chunks(2) {
                let (with, joint, _) = pair[0];
                let against = pair[1].0;
                let angle = rig.sensors[rig
                    .layout
                    .slot("leg_joint_angle", &format!("{leg}.{joint}"))
                    .unwrap()];
                let speed = rig.sensors[rig
                    .layout
                    .slot("leg_joint_velocity", &format!("{leg}.{joint}"))
                    .unwrap()];
                let push = -1.5 * angle - 0.01 * speed;
                rig.drive(leg, with, (0.2 + push).clamp(0.0, 1.0));
                rig.drive(leg, against, (0.2 - push).clamp(0.0, 1.0));
            }
        }
        body.act(&rig.actuators, 2.0, &Flat(0.0));
    }
    let state = body.state().clone();
    assert!(
        state.position[2].abs() < 0.15,
        "it stands at {}",
        state.position[2]
    );
    assert!(
        state.pitch.abs() < 0.1 && state.roll.abs() < 0.1,
        "{} {}",
        state.pitch,
        state.roll
    );
    let carried: f64 = state.load.iter().sum();
    assert!(
        (0.9..1.1).contains(&carried),
        "its legs carry {carried} of its weight"
    );
    assert!(
        state.contact.iter().all(|share| *share > 0.9),
        "{:?}",
        state.contact
    );
    assert!(
        state.position[0].hypot(state.position[1]) < 0.3,
        "{:?}",
        state.position
    );
    assert!(body.engine().sound());
}

#[test]
fn a_scenario_can_put_its_flies_in_it_and_the_world_can_move_it() {
    let json = r#"{"name": "legs", "seconds": 0.1, "body": "jointed",
        "flies": [{"position": [1.0, 2.0, 0.0], "yaw": 1.0}], "primary": "path"}"#;
    let scenario = Scenario::from_json(json).unwrap();
    assert_eq!(scenario.body, BodyKind::Jointed);
    // The kind of body is written back; a scenario that does not name one has
    // the reduced body and says nothing of it.
    assert!(scenario.to_json().contains(r#""body": "jointed""#));
    let plain = Scenario::from_json(&json.replace(r#""body": "jointed","#, "")).unwrap();
    assert!(plain.body.is_reduced() && !plain.to_json().contains("body"));

    let run = || {
        let mut simulation = scenario.stage(vec![Clock::still(2.0)], 0).unwrap();
        for _ in 0..25 {
            simulation.tick().unwrap();
        }
        simulation
    };
    let simulation = run();
    let FlyBody::Jointed(body) = simulation.creatures()[0].body() else {
        panic!("the fly has the reduced body");
    };
    assert!(
        body.engine().sound() && body.state().position[2] < 0.0,
        "limp, it has begun to sink"
    );
    assert!(
        simulation
            .engineered()
            .iter()
            .any(|line| line.contains("muscles"))
    );
    assert_eq!(run().state_hash(), simulation.state_hash());

    // Moved by the world, its legs come with it.
    let rig = Rig::new();
    let mut body = JointedBody::new(&rig.layout, [0.0; 3], 0.0);
    let before = body.anatomy().feet;
    body.state_mut().position[0] += 4.0;
    rig.run(&mut body, 0.1, 1);
    let after = body.anatomy().feet;
    for foot in 0..6 {
        assert!(
            (after[foot][0] - before[foot][0] - 4.0).abs() < 0.01,
            "{:?} {:?}",
            before[foot],
            after[foot]
        );
    }
}
