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

use drosophila_core::physics::{Drive, Engine, Hexapod};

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
}
