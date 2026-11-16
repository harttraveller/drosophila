//! The physics engine on the bodies it is tested with: a loose thing, a
//! pendulum, and the six-legged test fly of the physics comparison.
//!
//! These check the engine against physics (what must be conserved, what a
//! spring must settle to, that a shorter step changes little). That it agrees
//! with another engine is checked in `physics_reference.rs`.

use std::path::Path;

use drosophila_core::physics::{Drive, Engine, Hexapod, Hinge, Link, Mechanism, Pad, Root};
use serde_json::{Value, json};

const DIAGONAL: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn scaled(by: f64) -> [[f64; 3]; 3] {
    DIAGONAL.map(|row| row.map(|value| value * by))
}

/// The servo of the test fly's joints.
const SERVO: Drive = Drive {
    target: 0.0,
    stiffness: 6.0e4,
    damping: 100.0,
    limit: 2.0e4,
    torque: 0.0,
};

/// The drives that hold the test fly standing, or walk it with the tripod
/// gait of the physics comparison once `since` is not negative: seconds since
/// the walk began.
fn drives(fly: &Hexapod, since: f64) -> Vec<Drive> {
    const OFFSETS: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];
    let per = 3 + fly.tarsal.len();
    let mut out = Vec::with_capacity(6 * per);
    for offset in OFFSETS {
        let mut target = fly.stand;
        if since >= 0.0 {
            let ramp = (since / 0.2).min(1.0);
            let phase = (10.0 * since + offset).fract();
            if phase < 0.6 {
                target[0] = 0.35 * ramp * (1.0 - 2.0 * phase / 0.6);
            } else {
                let swing = (phase - 0.6) / 0.4;
                target[0] = 0.35 * ramp * (2.0 * swing - 1.0);
                target[1] += 0.25 * ramp * (std::f64::consts::PI * swing).sin();
            }
        }
        out.extend(target.map(|target| Drive { target, ..SERVO }));
        out.extend(fly.tarsal.iter().map(|_| Drive::default()));
    }
    out
}

/// The test fly placed standing, a twentieth of a millimetre above where its
/// feet touch.
fn standing(fly: &Hexapod) -> Engine {
    let mut engine = Engine::new(fly.build()).unwrap();
    engine
        .place(
            [0.0, 0.0, fly.standing_height() + 0.05],
            [1.0, 0.0, 0.0, 0.0],
            &fly.standing(),
        )
        .unwrap();
    engine
}

/// Stands for half a second and walks until `seconds`. Returns the engine and
/// its mean speed from when the gait is at full size.
fn walk(fly: &Hexapod, dt: f64, seconds: f64) -> (Engine, f64) {
    let mut engine = standing(fly);
    let mut from = None;
    for step in 0..(seconds / dt).round() as u64 {
        let time = step as f64 * dt;
        engine.step(dt, &drives(fly, time - 0.5));
        assert!(
            engine.sound() && engine.position()[2] > 0.45,
            "fell at {time} s"
        );
        if from.is_none() && engine.time() >= 0.7 {
            from = Some(engine.position());
        }
    }
    let from = from.unwrap();
    let to = engine.position();
    let speed = (to[0] - from[0]).hypot(to[1] - from[1]) / (seconds - 0.7);
    (engine, speed)
}

#[test]
fn a_mechanism_is_written_and_read_back_the_same_and_a_wrong_one_is_refused() {
    let fly = Hexapod::with_tarsi().build();
    assert_eq!((fly.links.len(), fly.pads.len()), (42, 9));
    assert!((Hexapod::simple().build().mass() - 0.984).abs() < 1e-12);
    assert_eq!(fly.link("RH.tarsus5"), Some(41));
    assert_eq!(Mechanism::from_json(&fly.to_json()).unwrap(), fly);

    let mut wrong = fly.clone();
    wrong.links[3].parent = 9;
    assert!(
        Engine::new(wrong)
            .unwrap_err()
            .to_string()
            .contains("comes after it")
    );
    let mut wrong = fly.clone();
    wrong.links[0].joint.axis = [0.0, 0.0, 2.0];
    assert!(wrong.check().is_err());
    let mut wrong = fly.clone();
    wrong.links[5].mass = 0.0;
    assert!(wrong.check().is_err());
    let mut wrong = fly;
    wrong.pads[0].body = 99;
    assert!(Mechanism::from_json(&wrong.to_json()).is_err());
}

#[test]
fn a_loose_thing_falls_as_it_should_and_comes_to_rest_on_the_ground() {
    // A ball of 5 mg and half a millimetre: a mechanism with no joint.
    let ball = Mechanism {
        name: "ball".to_owned(),
        about: String::new(),
        root: Root {
            mass: 5.0,
            inertia: scaled(0.5),
        },
        links: Vec::new(),
        pads: vec![Pad {
            name: "ball".to_owned(),
            body: 0,
            at: [0.0; 3],
            radius: 0.5,
        }],
    };
    let mut engine = Engine::new(ball).unwrap();
    engine
        .place([0.0, 0.0, 10.0], [1.0, 0.0, 0.0, 0.0], &[])
        .unwrap();
    let dt = 1e-4;
    // In the air it falls by the rule of this integration exactly:
    // g * dt^2 * n * (n + 1) / 2 after n steps.
    for _ in 0..400 {
        engine.step(dt, &[]);
    }
    let fallen = 9810.0 * dt * dt * 400.0 * 401.0 / 2.0;
    assert!(
        (engine.position()[2] - (10.0 - fallen)).abs() < 1e-9,
        "{}",
        engine.position()[2]
    );
    assert_eq!(engine.pressed(0), [0.0; 3]);
    // It lands, and settles where the ground's spring carries its weight.
    for _ in 0..40_000 {
        engine.step(dt, &[]);
    }
    let rest = 0.5 - 5.0 * 9810.0 / engine.ground.stiffness;
    assert!(
        (engine.position()[2] - rest).abs() < 1e-6,
        "{} against {rest}",
        engine.position()[2]
    );
    assert!(engine.energy().0 < 1e-9, "{}", engine.energy().0);
    assert!((engine.pressed(0)[2] - 5.0 * 9810.0).abs() < 1e-3);
    assert!(engine.position()[0].abs() < 1e-12 && engine.position()[1].abs() < 1e-12);
}

#[test]
fn energy_and_momentum_are_kept_better_as_the_step_shrinks() {
    // The test fly thrown into the air, tumbling, its joints swinging freely:
    // no servo, no ground. Its energy must stay, and its momentum must change
    // only by its weight.
    let fly = Hexapod::simple();
    // Without the stops at the ends of the joints' ranges, whose dampers take
    // energy out, as they should.
    let mut loose = fly.build();
    for link in &mut loose.links {
        link.joint.range = None;
    }
    let thrown = |dt: f64| {
        let mut engine = Engine::new(loose.clone()).unwrap();
        engine
            .place([0.0, 0.0, 1000.0], [1.0, 0.0, 0.0, 0.0], &fly.standing())
            .unwrap();
        let speeds: Vec<f64> = (0..18)
            .map(|joint| 40.0 * ((joint * 7 % 5) as f64 - 2.0))
            .collect();
        engine
            .set_moving([3.0, -7.0, 5.0], [20.0, -10.0, 30.0], &speeds)
            .unwrap();
        let (kinetic, potential) = engine.energy();
        let before = engine.momentum();
        let free = vec![Drive::default(); 18];
        let mut worst = 0.0_f64;
        for _ in 0..(0.1 / dt).round() as u64 {
            engine.step(dt, &free);
            let (k, p) = engine.energy();
            worst = worst.max((k + p - kinetic - potential).abs());
        }
        let after = engine.momentum();
        let weight = engine.mechanism().mass() * -9810.0 * engine.time();
        let off = [
            after[0] - before[0],
            after[1] - before[1],
            after[2] - before[2] - weight,
        ];
        let off = (off[0] * off[0] + off[1] * off[1] + off[2] * off[2]).sqrt();
        (worst / kinetic, off / weight.abs())
    };
    let (coarse, coarse_momentum) = thrown(1e-4);
    let (fine, fine_momentum) = thrown(5e-5);
    let (finer, _) = thrown(2.5e-5);
    // First order: half the step, half the error.
    assert!((1.6..2.6).contains(&(coarse / fine)), "{coarse} {fine}");
    assert!((1.6..2.6).contains(&(fine / finer)), "{fine} {finer}");
    assert!(finer < 0.08, "{finer}");
    assert!(
        coarse_momentum < 5e-3 && fine_momentum < coarse_momentum,
        "{coarse_momentum} {fine_momentum}"
    );
}

#[test]
fn the_test_fly_stands_at_rest_and_walks_the_same_at_a_shorter_step() {
    let fly = Hexapod::simple();
    let mut engine = standing(&fly);
    for _ in 0..10_000 {
        engine.step(2e-4, &drives(&fly, -1.0));
    }
    // It has settled a little under where rigid servos would hold it, and
    // does not move.
    let height = engine.position()[2];
    assert!((0.850..0.858).contains(&height), "{height}");
    assert!(engine.energy().0 < 1e-12, "{}", engine.energy().0);
    let carried: f64 = (0..6).map(|foot| engine.pressed(foot)[2]).sum();
    assert!((carried - 0.984 * 9810.0).abs() < 1e-3, "{carried}");
    assert!((6..9).all(|belly| engine.pressed(belly) == [0.0; 3]));

    let (_, coarse) = walk(&fly, 2e-4, 2.5);
    let (walked, fine) = walk(&fly, 1e-4, 2.5);
    assert!((12.5..13.5).contains(&fine), "{fine}");
    assert!((coarse - fine).abs() / fine < 0.01, "{coarse} {fine}");
    // It went the way it faces, and stayed on its feet.
    let position = walked.position();
    assert!(
        position[0] > 20.0 && position[1].abs() < 2.0,
        "{position:?}"
    );
}

#[test]
fn the_same_run_gives_the_same_bits() {
    let fly = Hexapod::simple();
    let (first, _) = walk(&fly, 2e-4, 1.0);
    let (second, _) = walk(&fly, 2e-4, 1.0);
    assert_eq!(first.hash(), second.hash());
    // Pinned, so that another machine or a later change that moves a single
    // bit is noticed. If the engine is changed on purpose, this changes.
    assert_eq!(format!("{:016x}", first.hash()), PINNED);
}

/// The hash of the test fly after one second (half standing, half walking)
/// at a step of 0.2 ms.
const PINNED: &str = "a039538e4d40cf8c";

#[test]
fn a_fly_with_tarsi_as_light_as_a_real_ones_stands_and_walks() {
    // Its lightest parts are 0.00005 mg, an eighteen-thousandth of its body,
    // and no inertia is added to any joint.
    let fly = Hexapod::with_tarsi();
    let mut engine = standing(&fly);
    for _ in 0..10_000 {
        engine.step(2e-4, &drives(&fly, -1.0));
    }
    assert!(engine.energy().0 < 1e-10, "{}", engine.energy().0);
    let (_, coarse) = walk(&fly, 2e-4, 2.5);
    let (_, fine) = walk(&fly, 1e-4, 2.5);
    assert!((11.5..12.6).contains(&fine), "{fine}");
    assert!((coarse - fine).abs() / fine < 0.03, "{coarse} {fine}");
}

/// A heavy block with one light arm on a hinge, with nothing to fall under.
fn pendulum(joint: Hinge) -> Engine {
    let arm = Link {
        name: "arm".to_owned(),
        parent: 0,
        joint,
        mass: 0.01,
        centre: [0.5, 0.0, 0.0],
        inertia: scaled(0.001),
    };
    let mechanism = Mechanism {
        name: "pendulum".to_owned(),
        about: String::new(),
        root: Root {
            mass: 1000.0,
            inertia: scaled(1000.0),
        },
        links: vec![arm],
        pads: Vec::new(),
    };
    let mut engine = Engine::new(mechanism).unwrap();
    engine.gravity = [0.0; 3];
    engine
}

/// A part on a joint that turns two ways: two hinges at one place, the first
/// with a link of this mass and inertia about each axis, the second carrying
/// the part.
fn two_way(between: f64) -> Mechanism {
    let hinge = |axis: [f64; 3]| Hinge {
        at: [0.0; 3],
        axis,
        range: None,
        spring: 0.0,
        rest: 0.0,
        damper: 0.0,
        armature: 0.0,
    };
    let first = Link {
        name: "first".to_owned(),
        parent: 0,
        joint: Hinge {
            at: [0.2, 0.0, 0.0],
            ..hinge([0.0, 0.0, 1.0])
        },
        mass: between,
        centre: [0.0; 3],
        inertia: scaled(between),
    };
    let arm = Link {
        name: "arm".to_owned(),
        parent: 1,
        joint: hinge([0.0, 1.0, 0.0]),
        mass: 0.01,
        centre: [0.5, 0.1, -0.2],
        inertia: scaled(0.001),
    };
    Mechanism {
        name: "two-way".to_owned(),
        about: String::new(),
        root: Root {
            mass: 1.0,
            inertia: scaled(0.5),
        },
        links: vec![first, arm],
        pads: Vec::new(),
    }
}

#[test]
fn a_joint_of_two_hinges_needs_no_part_between_them() {
    // The jointed fly's joints of several hinges are hinges one after
    // another at one place, and the links between them are only joints: no
    // mass, no inertia. Thrown, tumbling and swinging freely, such a body
    // keeps its energy as well as any other, and moves as the same body does
    // with a part of next to no mass between the hinges.
    let thrown = |mechanism: Mechanism, dt: f64| {
        let mut engine = Engine::new(mechanism).unwrap();
        // With no weight, so that the energy is all in the swinging.
        engine.gravity = [0.0; 3];
        engine
            .place([0.0, 0.0, 100.0], [1.0, 0.0, 0.0, 0.0], &[0.3, -0.4])
            .unwrap();
        engine
            .set_moving([2.0, -3.0, 1.0], [5.0, 0.0, 10.0], &[30.0, -20.0])
            .unwrap();
        let (kinetic, potential) = engine.energy();
        let free = [Drive::default(); 2];
        let mut worst = 0.0_f64;
        for _ in 0..(0.1 / dt).round() as u64 {
            engine.step(dt, &free);
            let (k, p) = engine.energy();
            worst = worst.max((k + p - kinetic - potential).abs());
        }
        assert!(engine.sound());
        (worst / kinetic, engine.angles().to_vec(), engine.position())
    };
    let (coarse, angles, place) = thrown(two_way(0.0), 1e-4);
    let (fine, _, _) = thrown(two_way(0.0), 5e-5);
    // First order: half the step, half the error.
    assert!((1.6..2.6).contains(&(coarse / fine)), "{coarse} {fine}");
    // (Measured: 2.7 parts in ten thousand at a step of 0.1 ms, 1.3 at half.)
    assert!(fine < 1e-3, "{fine}");
    // Both hinges have swung from where they started (0.3 and -0.4), and to
    // where they swing with a part of a billionth of a milligram between
    // them.
    assert!(
        (angles[0] - 0.3).abs() > 1.0 && (angles[1] + 0.4).abs() > 0.2,
        "{angles:?}"
    );
    let (_, light, light_place) = thrown(two_way(1e-9), 1e-4);
    for joint in 0..2 {
        assert!(
            (angles[joint] - light[joint]).abs() < 1e-5,
            "{angles:?} {light:?}"
        );
    }
    for axis in 0..3 {
        assert!((place[axis] - light_place[axis]).abs() < 1e-6);
    }

    // A link with no mass is a joint only if something hangs from it, and
    // only if it has no inertia either.
    let mut bare = two_way(0.0);
    bare.links.pop();
    assert!(
        bare.check()
            .unwrap_err()
            .to_string()
            .contains("only a joint")
    );
    let mut odd = two_way(0.0);
    odd.links[0].inertia = scaled(0.001);
    assert!(odd.check().is_err());
    assert!(two_way(0.0).check().is_ok());
    let again = Mechanism::from_json(&two_way(0.0).to_json()).unwrap();
    assert_eq!(again, two_way(0.0));
}

#[test]
fn a_joint_pushed_past_its_range_is_held_by_its_stop() {
    let hinge = Hinge {
        at: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        range: Some([-0.5, 0.5]),
        spring: 0.0,
        rest: 0.0,
        damper: 1.0,
        armature: 0.0,
    };
    let mut engine = pendulum(hinge);
    let push = Drive {
        torque: 1000.0,
        ..Drive::default()
    };
    for _ in 0..10_000 {
        engine.step(1e-4, &[push]);
    }
    // Where the stop's spring meets the push.
    let held = 0.5 + 1000.0 / engine.stops.stiffness;
    assert!(
        (engine.angles()[0] - held).abs() < 1e-4,
        "{}",
        engine.angles()[0]
    );
    assert!(engine.speeds()[0].abs() < 1e-3);
}

#[test]
fn a_servo_at_its_limit_gives_its_limit_and_no_more() {
    let hinge = Hinge {
        at: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        range: None,
        spring: 1000.0,
        rest: 0.0,
        damper: 5.0,
        armature: 0.0,
    };
    let mut engine = pendulum(hinge);
    // A stiff servo that wants a radian and may give a torque of 100: it is
    // at its limit all the way, and the joint's own spring meets 100 at a
    // tenth of a radian.
    let servo = Drive {
        target: 1.0,
        stiffness: 1.0e5,
        damping: 10.0,
        limit: 100.0,
        torque: 0.0,
    };
    for _ in 0..20_000 {
        engine.step(1e-4, &[servo]);
    }
    assert!(
        (engine.angles()[0] - 0.1).abs() < 1e-4,
        "{}",
        engine.angles()[0]
    );
    // With room to give what it wants it holds the target against the spring:
    // 1e5 * (1 - a) = 1000 * a.
    let servo = Drive {
        limit: f64::INFINITY,
        ..servo
    };
    for _ in 0..20_000 {
        engine.step(1e-4, &[servo]);
    }
    assert!(
        (engine.angles()[0] - 1.0e5 / 1.01e5).abs() < 1e-4,
        "{}",
        engine.angles()[0]
    );
}

/// The case the reference tool is given: the body, where it starts, what
/// drives it and for how long. `tools/bodyref` runs it in MuJoCo.
fn case(name: &str, fly: &Hexapod) -> String {
    let per = 3 + fly.tarsal.len();
    let roles: Vec<Value> = (0..6 * per)
        .map(|index| {
            if index % per < 3 {
                json!([index / per, index % per])
            } else {
                Value::Null
            }
        })
        .collect();
    let case = json!({
        "name": name,
        "about": "Stands for half a second, then walks with the tripod gait of the physics comparison. Written by the core's tests; not to be edited by hand.",
        "body": fly.build(),
        "start": {"position": [0.0, 0.0, fly.standing_height() + 0.05], "angles": fly.standing()},
        "stand": fly.stand,
        "roles": roles,
        "servo": {"stiffness": SERVO.stiffness, "damping": SERVO.damping, "limit": SERVO.limit},
        "gait": {"frequency": 10.0, "stance": 0.6, "offsets": [0.0, 0.5, 0.0, 0.5, 0.0, 0.5],
                 "protract": 0.35, "lift": 0.25, "ramp": 0.2, "starts_at": 0.5},
        "friction": 1.0,
        "gravity": -9810.0,
        "seconds": 2.5,
        "dt": 1.0e-4,
    });
    serde_json::to_string_pretty(&case).unwrap() + "\n"
}

/// FNV-1a over a text's bytes, as the reference tool computes it.
fn fnv(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// What a walk is summed up as, here and in the reference: the height it
/// stands at, its speed, where it ends and how far it has turned.
fn summary(fly: &Hexapod, dt: f64, seconds: f64) -> [f64; 5] {
    let mut engine = standing(fly);
    let (mut height, mut count) = (0.0, 0.0);
    let mut from = [0.0; 3];
    for step in 0..(seconds / dt).round() as u64 {
        let time = step as f64 * dt;
        engine.step(dt, &drives(fly, time - 0.5));
        let now = (step + 1) as f64 * dt;
        if (0.3..0.5).contains(&now) {
            height += engine.position()[2];
            count += 1.0;
        }
        if now < 0.7 {
            from = engine.position();
        }
    }
    let to = engine.position();
    let [w, x, y, z] = engine.orientation();
    let heading = (2.0 * (w * z + x * y)).atan2(1.0 - 2.0 * (y * y + z * z));
    let speed = (to[0] - from[0]).hypot(to[1] - from[1]) / (seconds - 0.7);
    [height / count, speed, to[0], to[1], heading]
}

#[test]
fn the_engine_agrees_with_mujoco_on_the_test_fly() {
    // The golden files are MuJoCo's account of the same body under the same
    // commands (`uv run body-golden`). They are evidence from another engine:
    // never edited by hand, and never changed to make this pass.
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/body");
    let flies = [
        ("test-fly", Hexapod::simple()),
        ("test-fly-tarsi", Hexapod::with_tarsi()),
    ];
    if std::env::var_os("DROSOPHILA_WRITE_CASES").is_some() {
        for (name, fly) in &flies {
            std::fs::write(folder.join(format!("{name}.case.json")), case(name, fly)).unwrap();
        }
    }
    for (name, fly) in flies {
        let text = case(name, &fly);
        let path = folder.join(format!("{name}.case.json"));
        assert_eq!(
            std::fs::read_to_string(&path).unwrap(),
            text,
            "{name}: the case file is not what the test makes. Write it again with \
             DROSOPHILA_WRITE_CASES=1 and run `uv run body-golden`."
        );
        let golden: Value = serde_json::from_str(
            &std::fs::read_to_string(folder.join(format!("{name}.golden.json"))).unwrap(),
        )
        .unwrap();
        assert_eq!(
            golden["case"],
            fnv(&text),
            "{name}: the golden file is of another case"
        );
        let theirs = |key: &str| golden["summary"][key].as_f64().unwrap();
        let [height, speed, forward, sideways, heading] = summary(&fly, 1e-4, 2.5);
        // How close two engines with different models of contact come was
        // measured before this was written (`body-physics.md`): within 0.03 mm
        // standing and a tenth walking. With tarsal segments as light as a
        // real fly's, MuJoCo's own answer moves by more than that with its
        // settings, so that case is a weaker check and is given more room;
        // what holds this engine to account there is that its walk does not
        // change with the step (the test of the fly with tarsi, above).
        let room = if fly.tarsal.is_empty() { 0.10 } else { 0.15 };
        assert!(
            (height - theirs("standing_height")).abs() < 0.03,
            "{name}: {height}"
        );
        assert!(
            (speed / theirs("speed") - 1.0).abs() < room,
            "{name}: {speed} against {}",
            theirs("speed")
        );
        assert!(
            (forward / theirs("forward") - 1.0).abs() < room,
            "{name}: {forward}"
        );
        assert!(
            (sideways - theirs("sideways")).abs() < 2.0,
            "{name}: {sideways}"
        );
        assert!(
            (heading - theirs("heading")).abs() < 0.15,
            "{name}: {heading}"
        );
    }
}
