//! The body with jointed legs: what it is made of, what its muscles do, what
//! it reports, and that a scenario can put a fly in it.
//!
//! Nothing here has a brain. The last test but one closes a loop in the test
//! itself, a reflex on the body's own senses, to show that the muscles and
//! the senses are enough to stand with; whether the fly's nervous system does
//! so is a question for an experiment, not for these tests.

use drosophila_core::harness::Layout;
use drosophila_core::sim::body::{Body, Flat};
use drosophila_core::sim::{BodyKind, Clock, Figure, FlyBody, JointedBody, ReducedBody, Scenario};

const LEGS: [&str; 6] = ["LF", "LM", "LH", "RF", "RM", "RH"];
/// A muscle group (its channel and its name), the hinge whose angle it
/// changes (the channel that is read back on, and its name), and which way.
type Group = (&'static str, &'static str, &'static str, &'static str, f64);
const MORE: (&str, &str) = ("leg_hinge_muscle", "leg_hinge_angle");
const FIRST: (&str, &str) = ("leg_muscle", "leg_joint_angle");
const GROUPS: [Group; 12] = [
    (MORE.0, "coxa_abduct_pos", MORE.1, "coxa_abduct", 1.0),
    (MORE.0, "coxa_abduct_neg", MORE.1, "coxa_abduct", -1.0),
    (MORE.0, "coxa_twist_pos", MORE.1, "coxa_twist", 1.0),
    (MORE.0, "coxa_twist_neg", MORE.1, "coxa_twist", -1.0),
    (MORE.0, "coxa_pos", FIRST.1, "coxa", 1.0),
    (MORE.0, "coxa_neg", FIRST.1, "coxa", -1.0),
    (MORE.0, "femur_twist_pos", MORE.1, "femur_twist", 1.0),
    (MORE.0, "femur_twist_neg", MORE.1, "femur_twist", -1.0),
    (FIRST.0, "lift", FIRST.1, "femur", 1.0),
    (FIRST.0, "depress", FIRST.1, "femur", -1.0),
    (FIRST.0, "flex", FIRST.1, "tibia", 1.0),
    (FIRST.0, "extend", FIRST.1, "tibia", -1.0),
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

    fn drive(&mut self, channel: &str, leg: &str, group: &str, value: f64) {
        let slot = self
            .layout
            .slot(channel, &format!("{leg}.{group}"))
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
    // Eleven hinges to a leg, of which five are only joints: the first two
    // of the three where the coxa meets the body and the first of the two
    // where the femur meets the coxa have no part of their own.
    assert_eq!((mechanism.links.len(), mechanism.pads.len()), (66, 28));
    assert_eq!(
        mechanism
            .links
            .iter()
            .filter(|link| link.mass == 0.0)
            .count(),
        18
    );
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
        .filter(|mass| *mass > 0.0)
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
    rig.run(&mut body, 2.0, 1500);
    // Three seconds on it has sunk by half a millimetre and all but lies
    // still, tail down. Nothing holds its joints, so they have given until
    // something stopped them: its front legs carry over half of it, on the
    // stops at the ends of their joints' ranges and on their springs, and
    // the tip of its abdomen carries the rest. (Measured: 0.45 mm after one
    // second, 0.52 after three, 0.54 after six, still creeping at a few
    // thousandths of a millimetre a second and leaning to its right; its
    // legs carry 0.60 of its weight, the front pair 0.55.)
    let state = body.state().clone();
    assert!(
        (-0.6..-0.45).contains(&state.position[2]),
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
        (0.5..0.7).contains(&carried),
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
        for (channel, group, read_on, joint, way) in GROUPS {
            // Held up clear of the floor, so that nothing but the muscle
            // moves the leg in the hundredth of a second it is driven for.
            // It is compared with the same fly with nothing driven, whose
            // joints also move a little, on their springs.
            let mut rig = Rig::new();
            let mut body = JointedBody::new(&rig.layout, [0.0, 0.0, 5.0], 0.0);
            let mut limp = body.clone();
            let foot = LEGS.iter().position(|name| *name == leg).unwrap();
            Rig::new().run(&mut limp, 2.0, 5);
            rig.drive(channel, leg, group, 1.0);
            rig.run(&mut body, 2.0, 5);
            let read = |rig: &mut Rig, body: &JointedBody, leg: &str| {
                rig.sensed(body, read_on, &format!("{leg}.{joint}"))
            };
            let angle = read(&mut rig, &body, leg) - read(&mut rig, &limp, leg);
            assert!(angle * way > 0.05, "{leg} {group}: {angle}");
            // The other legs' joints have not been driven.
            for other in LEGS.iter().filter(|other| **other != leg) {
                let theirs = read(&mut rig, &body, other) - read(&mut rig, &limp, other);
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
                "lift" => assert!(moved[2] > 0.02, "{leg}: {moved:?}"),
                "depress" => assert!(moved[2] < -0.02, "{leg}: {moved:?}"),
                _ => {}
            }
        }
    }
    // The first channels' `protract` and `retract` are of no one hinge of
    // this body, and it does not read them.
    let mut rig = Rig::new();
    let mut body = JointedBody::new(&rig.layout, [0.0, 0.0, 5.0], 0.0);
    let mut limp = body.clone();
    Rig::new().run(&mut limp, 2.0, 5);
    for leg in LEGS {
        rig.drive("leg_muscle", leg, "protract", 1.0);
        rig.drive("leg_muscle", leg, "retract", 0.5);
    }
    rig.run(&mut body, 2.0, 5);
    assert_eq!(body.hash(), limp.hash());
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
                let (channel, with, read_on, joint, _) = pair[0];
                let against = pair[1].1;
                let angle =
                    rig.sensors[rig.layout.slot(read_on, &format!("{leg}.{joint}")).unwrap()];
                let speed = rig.sensors[rig
                    .layout
                    .slot(
                        &read_on.replace("angle", "velocity"),
                        &format!("{leg}.{joint}"),
                    )
                    .unwrap()];
                let push = -1.5 * angle - 0.01 * speed;
                rig.drive(channel, leg, with, (0.2 + push).clamp(0.0, 1.0));
                rig.drive(channel, leg, against, (0.2 - push).clamp(0.0, 1.0));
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

/// A turn (a unit quaternion, scalar first) applied to a point.
fn turn(q: [f64; 4], v: [f64; 3]) -> [f64; 3] {
    let [w, x, y, z] = q;
    let u = [x, y, z];
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let t = cross(u, v).map(|part| 2.0 * part);
    let s = cross(u, t);
    std::array::from_fn(|axis| v[axis] + w * t[axis] + s[axis])
}

#[test]
fn the_figure_is_drawn_on_this_bodys_parts() {
    let figure = Figure::fly();
    let stance = JointedBody::stance();
    assert_eq!(stance.links.len(), 66);
    // Every surface is on the root or on a link the body has, and is sound.
    let mut lowest = f64::INFINITY;
    let mut drawn = std::collections::BTreeSet::new();
    let mut triangles = 0;
    for part in &figure.parts {
        let origin = if part.link.is_empty() {
            [0.0; 3]
        } else {
            stance
                .links
                .iter()
                .find(|(name, _)| *name == part.link)
                .unwrap_or_else(|| panic!("the body has no link {}", part.link))
                .1
        };
        assert!(
            figure.materials.contains_key(&part.material),
            "{}",
            part.material
        );
        assert_eq!(part.vertices.len() % 3, 0);
        assert_eq!(part.triangles.len() % 3, 0);
        let corners = part.vertices.len() / 3;
        assert!(
            part.triangles
                .iter()
                .all(|&corner| (corner as usize) < corners)
        );
        triangles += part.triangles.len() / 3;
        match part.moved_by.as_deref() {
            None => {
                assert!(part.places.is_empty());
                drawn.insert(part.link.clone());
                for corner in part.vertices.chunks(3) {
                    lowest = lowest.min(origin[2] + f64::from(corner[2]) * figure.unit);
                }
            }
            Some(by) => {
                assert!(by == "wings" || by == "proboscis", "{by}");
                assert!(
                    part.places.len() >= 2,
                    "{} has places to be between",
                    part.name
                );
                for place in &part.places {
                    let length: f64 = place[3..].iter().map(|part| part * part).sum();
                    assert!((length - 1.0).abs() < 1e-4, "a turn is a unit quaternion");
                }
            }
        }
    }
    // Every link that carries a segment is drawn, and the root. The links
    // that are only joints have nothing to draw.
    assert_eq!(drawn.len(), 49);
    assert!(
        triangles > 20_000 && triangles < 80_000,
        "{triangles} triangles"
    );
    // The figure stands where the body does: its lowest point, a claw, is at
    // the floor when the root is at the height the body stands at.
    assert!(
        (lowest + stance.height).abs() < 0.03,
        "the figure's lowest point is {lowest} mm below the root, which stands {} mm up",
        stance.height
    );

    // The proboscis reaches further down the further out it is, and a wing
    // lies nearer the body's middle line folded than spread.
    let place_of = |name: &str, which: usize| {
        let part = figure.parts.iter().find(|part| part.name == name).unwrap();
        part.places[which.min(part.places.len() - 1)]
    };
    assert!(place_of("haustellum", usize::MAX)[2] < place_of("haustellum", 0)[2] - 0.2);
    let tip = |which: usize| {
        let part = figure
            .parts
            .iter()
            .find(|part| part.name == "wing_left")
            .unwrap();
        let place = part.places[which];
        // The corner of the wing furthest from its hinge.
        let far = part
            .vertices
            .chunks(3)
            .map(|corner| {
                corner
                    .iter()
                    .map(|&value| f64::from(value) * figure.unit)
                    .collect::<Vec<_>>()
            })
            .max_by(|a, b| {
                let size = |v: &Vec<f64>| v.iter().map(|part| part * part).sum::<f64>();
                size(a).total_cmp(&size(b))
            })
            .unwrap();
        let turned = turn(
            [place[3], place[4], place[5], place[6]],
            [far[0], far[1], far[2]],
        );
        [
            place[0] + turned[0],
            place[1] + turned[1],
            place[2] + turned[2],
        ]
    };
    let (folded, spread) = (tip(0), tip(1));
    assert!(
        spread[1] > 2.0,
        "spread, the left wing reaches out to the left: {spread:?}"
    );
    assert!(
        folded[1].abs() < 1.0 && folded[0] < -1.0,
        "folded, it lies back over the abdomen: {folded:?}"
    );
}

#[test]
fn a_body_says_where_its_parts_are_for_a_picture() {
    let layout = Layout::new();
    // The jointed body, as it is made, stands as its stance says.
    let stance = JointedBody::stance();
    let mut body = JointedBody::new(&layout, [3.0, -2.0, 0.0], 0.0);
    let mut poses = Vec::new();
    body.poses(&mut poses);

    // The reduced body has no parts. What it gives for a picture is the
    // jointed body's parts, and while it stands they are where that body's
    // are when it is made.
    let mut drawn = Vec::new();
    ReducedBody::new(&layout, [3.0, -2.0, 0.0], 0.0).poses(&mut drawn);
    assert_eq!(drawn.len(), poses.len());
    for (one, other) in drawn.iter().zip(&poses) {
        assert!(one.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-12));
    }
    assert_eq!(poses.len(), 67);
    assert!((poses[0][0] - 3.0).abs() < 1e-12 && (poses[0][1] + 2.0).abs() < 1e-12);
    assert!((poses[0][2] - stance.height).abs() < 1e-12);
    for (pose, (name, at)) in poses[1..].iter().zip(&stance.links) {
        for axis in 0..3 {
            assert!(
                (pose[axis] - poses[0][axis] - at[axis]).abs() < 1e-9,
                "{name}"
            );
        }
        assert!(
            (pose[3] - 1.0).abs() < 1e-9,
            "{name} is not turned while it stands"
        );
    }

    // Facing another way, every part is turned with it: a quarter turn to
    // the left puts what was ahead of the root to its left.
    let quarter = std::f64::consts::FRAC_PI_2;
    let turned = JointedBody::new(&layout, [0.0; 3], quarter);
    let mut placed = Vec::new();
    turned.poses(&mut placed);
    for (pose, (name, at)) in placed[1..].iter().zip(&stance.links) {
        assert!(
            (pose[0] + at[1]).abs() < 1e-9 && (pose[1] - at[0]).abs() < 1e-9,
            "{name}"
        );
        let q = [pose[3], pose[4], pose[5], pose[6]];
        let ahead = turn(q, [1.0, 0.0, 0.0]);
        assert!(
            ahead[0].abs() < 1e-9 && (ahead[1] - 1.0).abs() < 1e-9,
            "{name}: {ahead:?}"
        );
    }

    // With a muscle driven, a leg's parts move and the others stay.
    let slot = layout.slot("leg_muscle", "LF.lift").unwrap();
    let mut actuators = vec![0.0; layout.actuator_count()];
    actuators[slot] = 1.0;
    for _ in 0..10 {
        body.act(&actuators, 2.0, &Flat(0.0));
    }
    let mut after = Vec::new();
    body.poses(&mut after);
    let lift = stance
        .links
        .iter()
        .position(|(name, _)| name == "LF.femur")
        .unwrap()
        + 1;
    assert!(
        (after[lift][3] - 1.0).abs() > 1e-3,
        "the lifted femur has turned"
    );
}

/// Where the middle of each foot's pad is in the world, from a body's parts.
fn feet_of(poses: &[[f64; 7]], pads: &[(usize, [f64; 3], f64)]) -> [[f64; 3]; 6] {
    std::array::from_fn(|foot| {
        let (body, at, _) = pads[foot];
        let pose = poses[body];
        let moved = turn([pose[3], pose[4], pose[5], pose[6]], at);
        std::array::from_fn(|axis| pose[axis] + moved[axis])
    })
}

/// The reduced body has no legs, and its gait stand-in is drawn on the
/// jointed body's (`sim/stepping.rs`). The picture is held to what the
/// stand-in says: a foot it has down does not move over the ground, a foot
/// it has up is off the ground, and with the stand-in off nothing steps.
#[test]
fn the_reduced_bodys_gait_is_drawn_with_feet_that_stay_where_they_are_put() {
    let layout = Layout::new();
    let pads: Vec<(usize, [f64; 3], f64)> = JointedBody::new(&layout, [0.0; 3], 0.0)
        .engine()
        .mechanism()
        .pads[..6]
        .iter()
        .map(|pad| (pad.body, pad.at, pad.radius))
        .collect();
    let forward = layout.slot("walk_forward", "").unwrap();
    let turning = layout.slot("walk_turn", "").unwrap();

    // Straight, at a third of top speed and at top speed; then on a curve,
    // where a foot's path under the body is an arc and is drawn as a line.
    for (command, turn_command, allowed) in [(0.33, 0.0, 1e-6), (1.0, 0.0, 1e-6), (0.6, 0.15, 0.02)]
    {
        let mut body = ReducedBody::new(&layout, [0.0; 3], 0.3);
        let mut actuators = vec![0.0; layout.actuator_count()];
        actuators[forward] = command;
        actuators[turning] = turn_command;
        // Up to speed, a millisecond at a time.
        for _ in 0..1500 {
            body.act(&actuators, 1.0, &Flat(0.0));
        }
        let mut poses = Vec::new();
        let mut put: [Option<[f64; 3]>; 6] = [None; 6];
        let (mut slid, mut highest) = ([0.0_f64; 6], [0.0_f64; 6]);
        let mut steps = [0_u32; 6];
        for _ in 0..1000 {
            body.act(&actuators, 1.0, &Flat(0.0));
            poses.clear();
            body.poses(&mut poses);
            assert_eq!(poses.len(), 67);
            let feet = feet_of(&poses, &pads);
            for foot in 0..6 {
                let under = feet[foot][2] - pads[foot].2;
                assert!(under > -1e-9, "{}: below the floor by {under}", LEGS[foot]);
                if body.state().contact[foot] == 1.0 {
                    let at = *put[foot].get_or_insert_with(|| {
                        steps[foot] += 1;
                        feet[foot]
                    });
                    let moved = (feet[foot][0] - at[0]).hypot(feet[foot][1] - at[1]);
                    slid[foot] = slid[foot].max(moved);
                    assert!(under < 0.03, "{}: down, and {under} up", LEGS[foot]);
                } else {
                    put[foot] = None;
                    highest[foot] = highest[foot].max(under);
                }
            }
        }
        for foot in 0..6 {
            assert!(
                steps[foot] >= 2,
                "{} took {} steps",
                LEGS[foot],
                steps[foot]
            );
            assert!(
                slid[foot] < allowed,
                "{} slid {} at a command of {command}",
                LEGS[foot],
                slid[foot]
            );
            assert!(
                highest[foot] > 0.05,
                "{} was lifted {} at most",
                LEGS[foot],
                highest[foot]
            );
        }
    }

    // With the stand-in off the body still goes forward and nothing steps:
    // every part keeps its place on the root.
    let mut body = ReducedBody::new(&layout, [0.0; 3], 0.0);
    body.parts.gait = false;
    let mut actuators = vec![0.0; layout.actuator_count()];
    actuators[forward] = 1.0;
    let mut before = Vec::new();
    body.poses(&mut before);
    for _ in 0..50 {
        body.act(&actuators, 20.0, &Flat(0.0));
    }
    let mut after = Vec::new();
    body.poses(&mut after);
    let gone = after[0][0] - before[0][0];
    assert!(gone > 10.0, "it went {gone} mm");
    for (one, other) in before.iter().zip(&after) {
        assert!((other[0] - one[0] - gone).abs() < 1e-9 && (other[2] - one[2]).abs() < 1e-12);
        assert!((3..7).all(|part| (other[part] - one[part]).abs() < 1e-12));
    }
}
