//! Times the physics engine on its test bodies.
//!
//! ```text
//! cargo run --release -p drosophila-core --example bench_body
//! ```
//!
//! Prints, for the six-legged test fly with and without tarsal segments, the
//! time one step takes while it walks, and what that makes a 20 ms tick cost
//! at steps of 0.2 and 0.1 ms. The figures are recorded in
//! `meta/agent/docs/benchmarks.md`.

use std::time::Instant;

use drosophila_core::harness::{Direction, Layout};
use drosophila_core::physics::{Drive, Engine, Hexapod};
use drosophila_core::sim::JointedBody;
use drosophila_core::sim::body::{Body, Flat};

/// The servo targets of the tripod gait of the physics comparison, `since`
/// seconds into the walk.
fn drives(fly: &Hexapod, since: f64) -> Vec<Drive> {
    const OFFSETS: [f64; 6] = [0.0, 0.5, 0.0, 0.5, 0.0, 0.5];
    let mut out = Vec::new();
    for offset in OFFSETS {
        let mut target = fly.stand;
        let phase = (10.0 * since + offset).fract();
        if phase < 0.6 {
            target[0] = 0.35 * (1.0 - 2.0 * phase / 0.6);
        } else {
            let swing = (phase - 0.6) / 0.4;
            target[0] = 0.35 * (2.0 * swing - 1.0);
            target[1] += 0.25 * (std::f64::consts::PI * swing).sin();
        }
        out.extend(target.map(|target| Drive {
            target,
            stiffness: 6.0e4,
            damping: 100.0,
            limit: 2.0e4,
            torque: 0.0,
        }));
        out.extend(fly.tarsal.iter().map(|_| Drive::default()));
    }
    out
}

fn main() {
    println!("| Body | Joints | Microseconds a step | 20 ms at 0.2 ms, ms | 20 ms at 0.1 ms, ms |");
    println!("|---|---|---|---|---|");
    for (name, fly) in [
        ("test fly", Hexapod::simple()),
        ("test fly with tarsi", Hexapod::with_tarsi()),
    ] {
        let dt = 2e-4;
        let steps = 20_000_u32;
        // The targets are worked out beforehand, so that only the engine is timed.
        let schedule: Vec<Vec<Drive>> = (0..500)
            .map(|step| drives(&fly, f64::from(step) * dt))
            .collect();
        let mut best = f64::INFINITY;
        for _ in 0..5 {
            let mut engine = Engine::new(fly.build()).expect("the test fly is a sound mechanism");
            engine
                .place(
                    [0.0, 0.0, fly.standing_height()],
                    [1.0, 0.0, 0.0, 0.0],
                    &fly.standing(),
                )
                .expect("one angle for each joint");
            let start = Instant::now();
            for step in 0..steps {
                engine.step(dt, &schedule[step as usize % schedule.len()]);
            }
            best = best.min(start.elapsed().as_secs_f64() * 1e6 / f64::from(steps));
            assert!(engine.sound() && engine.position()[2] > 0.45, "it fell");
        }
        println!(
            "| {name} | {} | {best:.2} | {:.2} | {:.2} |",
            6 * (3 + fly.tarsal.len()),
            best * 100.0 / 1000.0,
            best * 200.0 / 1000.0
        );
    }

    // The fly's jointed body as the simulation uses it: a 20 ms tick is 200
    // steps of 0.1 ms, with every muscle group a little driven so that it
    // stands on its legs.
    let layout = Layout::new();
    let mut actuators = vec![0.0; layout.actuator_count()];
    for (index, name) in layout.names(Direction::Actuator).iter().enumerate() {
        if name.starts_with("leg_muscle.") {
            actuators[index] = 0.2;
        }
    }
    let mut best = f64::INFINITY;
    for _ in 0..5 {
        let mut body = JointedBody::new(&layout, [0.0; 3], 0.0);
        let start = Instant::now();
        for _ in 0..50 {
            body.act(&actuators, 20.0, &Flat(0.0));
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e3 / 50.0);
    }
    let joints = JointedBody::new(&layout, [0.0; 3], 0.0)
        .engine()
        .mechanism()
        .links
        .len();
    println!(
        "| the jointed fly | {joints} | {:.2} | | {best:.2} |",
        best * 1000.0 / 200.0
    );
}
